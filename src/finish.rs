//! Finish service: the one place that draws shadows, glow, plate fills and outlines of the parts
//!.
//!
//! A part does not draw its own shadow. It says which box it is — a part of the style table in a
//! state ([`crate::style`]), or a lit place of the material ([`Role`]) — and the service draws it
//! from the table, the palette and the Glow setting. Shadows follow the CSS `box-shadow` model and
//! are baked (`lumora_fx::shadow`), so the window (`wgpu`) and the reference sheets (`tiny-skia`)
//! show the same pixels.

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{self, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::{Background, Border, Color, Element, Event, Length, Rectangle, Size, Vector, mouse};

pub use lumora_fx::finish::Role;
use lumora_fx::finish::{Coat, Fill, Ink, LAYERS, Tint};
use lumora_fx::shadow::Shadow;

use crate::scheme::{self as look, Look, Shape};
use crate::style::{self, Case, Part, State};

/// The palette colour a finish names.
pub fn ink(look: &Look, ink: Ink) -> Color {
    let m = &look.materials;
    match ink {
        Ink::Shadow => Color {
            a: crate::theme::shade(),
            ..Color::BLACK
        },
        Ink::IslandShade => m.island_shade,
        Ink::Glow => m.on_glow,
        Ink::Accent => look.colors.accent,
    }
}

/// The colour of a tint: the palette colour at a share of its own alpha.
pub fn tint(look: &Look, tint: Tint) -> Color {
    let colour = ink(look, tint.ink);
    Color {
        a: colour.a * tint.alpha,
        ..colour
    }
}

/// Drops the baked shadows: their numbers changed under the same keys (the live token table handed to
/// `standard::follow_shadows`).
#[cfg(feature = "inspect")]
pub fn forget_baked() {
    lumora_fx::cache::forget(lumora_fx::cache::Family::Shadow);
}

/// Shadow layers of `coat` as drawn now: colours from the palette, glow layers at the Glow setting
/// (gone at Glow 0), `light` overriding the colour of the glow layers when the part has its own
/// light colour. Outer and inset layers separately; no allocation.
pub fn layers(
    look: &Look,
    coat: &Coat,
    light: Option<Color>,
) -> ([Shadow; LAYERS], usize, [Shadow; LAYERS], usize) {
    let glow = f32::from(look.choice.glow) / 100.0;
    let none = Shadow::drop(0.0, 0.0, 0.0, 0.0, Color::TRANSPARENT);
    let (mut outer, mut inner) = ([none; LAYERS], [none; LAYERS]);
    let (mut n_outer, mut n_inner) = (0, 0);
    for layer in coat.shadows() {
        let mut colour = tint(look, layer.tint);
        let mut blur = layer.blur;
        if layer.glow {
            if glow <= 0.0 {
                continue;
            }
            if let Some(light) = light {
                colour = Color {
                    a: light.a * layer.tint.alpha,
                    ..light
                };
            }
            colour.a *= glow.min(1.0);
            blur *= glow;
        }
        let shadow = Shadow {
            x: layer.x,
            y: layer.y,
            blur,
            spread: layer.spread,
            color: colour,
            inset: layer.inset,
        };
        if layer.inset {
            inner[n_inner] = shadow;
            n_inner += 1;
        } else {
            outer[n_outer] = shadow;
            n_outer += 1;
        }
    }
    (outer, n_outer, inner, n_inner)
}

/// `bounds` with its edges on the device pixel grid at window scale `scale`, as a browser snaps a
/// box before it paints it (Chromium's pixel-snapped rect): a fill, an outline of one
/// point and the shadow then land on whole device pixels at 125 and 150 % too, with no half-tone
/// column along a straight edge. The window's renderer snaps its quads the same way (iced
/// `crisp`); the reference renderer does not, so the finish snaps for both.
pub fn snap(bounds: Rectangle, scale: f32) -> Rectangle {
    let k = scale.max(0.25);
    let (x0, y0) = ((bounds.x * k).round(), (bounds.y * k).round());
    let (x1, y1) = (
        ((bounds.x + bounds.width) * k).round(),
        ((bounds.y + bounds.height) * k).round(),
    );
    Rectangle {
        x: x0 / k,
        y: y0 / k,
        width: (x1 - x0).max(0.0) / k,
        height: (y1 - y0).max(0.0) / k,
    }
}

/// A line of one point between groups or cells (`border-l` of a browser): `length` long, whole
/// device pixels thick (`Shape::hairline`), its box snapped to the device pixel grid, so at 125
/// and 150 % it is one sharp device pixel, not two half-tone ones. `vertical` — a line
/// across a row; otherwise along it.
pub fn hairline<'a, M: 'a>(colour: Color, length: f32, vertical: bool) -> Element<'a, M> {
    Element::new(Hairline {
        colour,
        length,
        vertical,
    })
}

struct Hairline {
    colour: Color,
    length: f32,
    vertical: bool,
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Hairline {
    fn size(&self) -> Size<Length> {
        let width = look::with(|look| Shape::hairline(look.choice.scale));
        if self.vertical {
            Size::new(Length::Fixed(width), Length::Fixed(self.length))
        } else {
            Size::new(Length::Fixed(self.length), Length::Fixed(width))
        }
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = <Self as Widget<M, iced::Theme, iced::Renderer>>::size(self);
        layout::Node::new(limits.resolve(size.width, size.height, Size::ZERO))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let scale = look::with(|look| look.choice.scale);
        let b = layout.bounds();
        // The line keeps its whole-pixel thickness wherever it lands: its start snaps, its
        // thickness stays one or two device pixels.
        let width = Shape::hairline(scale);
        let start = snap(b, scale);
        let bounds = if self.vertical {
            Rectangle { width, ..start }
        } else {
            Rectangle {
                height: width,
                ..start
            }
        };
        renderer.fill_quad(
            Quad {
                bounds,
                ..Quad::default()
            },
            self.colour,
        );
    }
}

/// The ink overflow of the shadows of `coat` as drawn now (`lumora_fx::shadow::outsets`): how
/// far they reach past the plate. Light (glow layers) is not counted: as in CSS, light spills
/// onto the neighbours, and it changes with the Glow setting, which must not move the layout.
pub fn overflow(look: &Look, coat: &Coat) -> lumora_fx::shadow::Outsets {
    let none = Shadow::drop(0.0, 0.0, 0.0, 0.0, Color::TRANSPARENT);
    let mut dark = [none; LAYERS];
    let mut n = 0;
    for layer in coat.shadows().filter(|l| !l.glow && !l.inset) {
        dark[n] = Shadow {
            x: layer.x,
            y: layer.y,
            blur: layer.blur,
            spread: layer.spread,
            color: tint(look, layer.tint),
            inset: false,
        };
        n += 1;
    }
    lumora_fx::shadow::outsets(&dark[..n])
}

/// How far a finish reaches past its box on each side (`lumora_fx::shadow::Outsets`).
pub type Overflow = lumora_fx::shadow::Outsets;

/// The frame a part paints its finish in: the parent's `viewport`, reaching on each side past it
/// to the box `shape` and its ink overflow `room` — where that side of the box is itself in view
///. Chromium paints a box's shadow in its ink overflow rect, which does not take layout
/// room; here, likewise, a shadow lies over the parent's padding or the gap beside it, and a
/// scroll area or panel that clips at its content does not cut it. A side of the box that is
/// scrolled out of view is cut there with its shadow, like everything else in the area.
pub fn frame(viewport: Rectangle, shape: Rectangle, room: lumora_fx::shadow::Outsets) -> Rectangle {
    let (v_right, v_bottom) = (viewport.x + viewport.width, viewport.y + viewport.height);
    let (s_right, s_bottom) = (shape.x + shape.width, shape.y + shape.height);
    // A box snapped to the pixel grid may stand a fraction of a pixel past a flush edge: that
    // side is still in view.
    const FLUSH: f32 = 1.0;
    let left = if shape.x >= viewport.x - FLUSH {
        viewport.x.min(shape.x - room.left)
    } else {
        viewport.x
    };
    let top = if shape.y >= viewport.y - FLUSH {
        viewport.y.min(shape.y - room.top)
    } else {
        viewport.y
    };
    let right = if s_right <= v_right + FLUSH {
        v_right.max(s_right + room.right)
    } else {
        v_right
    };
    let bottom = if s_bottom <= v_bottom + FLUSH {
        v_bottom.max(s_bottom + room.bottom)
    } else {
        v_bottom
    };
    Rectangle {
        x: left,
        y: top,
        width: (right - left).max(0.0),
        height: (bottom - top).max(0.0),
    }
}

/// The box a part stands on, for [`around`] and [`room`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Plate {
    /// A lit place of the material.
    Lit(Role),
    /// A part of the style table in a state.
    Part(Case, State),
}

impl From<Role> for Plate {
    fn from(role: Role) -> Self {
        Self::Lit(role)
    }
}

impl From<(Part, State)> for Plate {
    fn from((part, state): (Part, State)) -> Self {
        Self::Part(part.into(), state)
    }
}

/// The ink overflow of a plate: of every state the part can take, so the frame does not change
/// with the state.
pub fn room(look: &Look, plate: impl Into<Plate>) -> Overflow {
    match plate.into() {
        Plate::Lit(role) => overflow(look, look.material.finish.coat(role)),
        Plate::Part(case, _) => case.room(look),
    }
}

/// Shadows of an application's own box: `falls` around it or cut into it, as they are laid down, in
/// the order of the code. Their caller keeps a layer of its own over them ([`lifted`]).
pub(crate) fn cast(
    renderer: &mut iced::Renderer,
    bounds: Rectangle,
    radius: f32,
    falls: &[Shadow],
) {
    lumora_fx::shadow::draw(renderer, bounds, radius, falls, crate::standard::scale());
}

/// The square of a hue: every saturation across, every brightness up. The two grounds over one
/// another are the whole of it: white to the hue across, then nothing to black down.
pub(crate) fn shades(hue: f32) -> [Background; 2] {
    let ground = |angle, from, to| {
        Background::from(
            iced::gradient::Linear::new(iced::Degrees(angle))
                .add_stop(0.0, from)
                .add_stop(1.0, to),
        )
    };
    let full = crate::theme::accent::from_hsv(hue, 1.0, 1.0);
    [
        ground(90.0, Color::WHITE, full),
        ground(180.0, Color::TRANSPARENT, Color::BLACK),
    ]
}

/// A mark that is seen on any colour: its ink and the thin line around it.
pub(crate) fn mark_on_any() -> [Color; 2] {
    [Color::WHITE, Color::BLACK.scale_alpha(0.4)]
}

/// Puts the panel half over what is drawn in `bounds`: a picture or a part of many colours that is
/// switched off, as [`state::disabled`](crate::state::disabled) is for one colour.
pub(crate) fn veil(renderer: &mut iced::Renderer, bounds: Rectangle, radius: f32) {
    let quad = Quad {
        bounds,
        border: iced::border::rounded(radius),
        ..Quad::default()
    };
    let panel = crate::theme::panel();
    renderer.fill_quad(quad, panel.scale_alpha(crate::state::DISABLED_SHARE));
}

/// `content` under a [`veil`]: a part that is switched off, with whatever an application has put in it.
pub(crate) fn veiled<'a, M: 'a>(
    content: impl Into<iced::Element<'a, M>>,
    radius: f32,
) -> iced::Element<'a, M> {
    let veil = iced::widget::container(iced::widget::space())
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .style(crate::theme::veil(radius));
    iced::widget::stack![content.into(), veil].into()
}

/// How far `falls` reach past their box.
pub(crate) fn spread(falls: &[Shadow]) -> Overflow {
    lumora_fx::shadow::outsets(falls)
}

/// Draws shadow layers around the box `bounds` with corner `radius` — baked, in the CSS model.
/// The one way to put a soft shadow or glow on the screen; surfaces use it for their drops.
pub fn shadows(renderer: &mut iced::Renderer, bounds: Rectangle, radius: f32, layers: &[Shadow]) {
    if layers.is_empty() {
        return;
    }
    let scale = look::with(|look| look.choice.scale);
    // A surface fills itself in its own layer, above these drops.
    lumora_fx::shadow::draw_beneath(renderer, bounds, radius, layers, scale);
}

/// Runs `paint` in a layer of its own. A renderer draws the images of a layer (baked shadows)
/// after all its flat fills, so a part with a shadowed plate and something drawn over the plate (a
/// label, the parts in a tray) paints all of it in its own layer: then later siblings lie above
/// it, as in CSS painting order. The layer spans the `viewport` the parent already clips to, not
/// the plate: a layer clips, and the light of the parts on the plate (a lit button's halo) reaches
/// past it — CSS does not clip a box's children to it either.
pub fn lifted(
    renderer: &mut iced::Renderer,
    viewport: &Rectangle,
    paint: impl FnOnce(&mut iced::Renderer),
) {
    renderer.with_layer(*viewport, paint);
}

/// Runs `paint` for a part of `bounds` cut to `viewport`. A parent that clips
/// (`container(..).clip(true)`) only narrows the viewport it hands down; a part that keeps its size
/// past it (a square of a row, half under the edge of a list) is painted in a layer of that
/// viewport, so it is cut as the rest of the row is. A part inside it paints as it is.
pub fn within(
    renderer: &mut iced::Renderer,
    bounds: Rectangle,
    viewport: &Rectangle,
    paint: impl FnOnce(&mut iced::Renderer),
) {
    if crate::chosen::fully_inside(bounds, viewport) {
        paint(renderer);
    } else {
        renderer.with_layer(*viewport, paint);
    }
}

/// One outer shadow layer `0 y blur colour` around the box `bounds` with corner `radius`, baked,
/// outside the box only (a part's own fill lies in the same layer, under the images). For the
/// halos and drops parts still describe with their own numbers until they become finish data
///.
pub fn drop(
    renderer: &mut iced::Renderer,
    bounds: Rectangle,
    radius: f32,
    y: f32,
    blur: f32,
    colour: Color,
) {
    let scale = look::with(|look| look.choice.scale);
    let layer = Shadow::drop(0.0, y, blur, 0.0, colour);
    lumora_fx::shadow::draw(renderer, bounds, radius, &[layer], scale);
}

/// A part's halo `0 0 blur spread colour` around the box `bounds` with corner `radius`, outside
/// the box only — so the part's body, drawn later as quads or a mesh, never lies under the baked
/// picture. `blur` is the sample's number; its Gaussian is the one the halos were fitted to in the
/// samples (σ = 0.577 · blur + 0.5, measured on the 414 frames), not CSS's blur / 2, so the
/// approved look of the halos stays as it was.
pub fn halo(
    renderer: &mut iced::Renderer,
    bounds: Rectangle,
    radius: f32,
    blur: f32,
    spread: f32,
    colour: Color,
) {
    if blur <= 0.0 || colour.a <= 0.0 {
        return;
    }
    let scale = look::with(|look| look.choice.scale);
    let blur = 2.0 * (0.577_35 * blur + 0.5);
    let layer = Shadow::drop(0.0, 0.0, blur, spread, colour);
    lumora_fx::shadow::draw(renderer, bounds, radius, &[layer], scale);
}

/// A fill resolved to colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Flat {
    None,
    One(Color),
    Two { angle: f32, from: Color, to: Color },
}

impl Flat {
    fn of(look: &Look, fill: Fill) -> Self {
        match fill {
            Fill::None => Self::None,
            Fill::Flat(t) => Self::One(tint(look, t)),
            Fill::Linear { angle, from, to } => Self::Two {
                angle,
                from: tint(look, from),
                to: tint(look, to),
            },
        }
    }

    /// Its two ends and the angle between them; a flat fill has both ends alike.
    const fn ends(self) -> (Option<f32>, Color, Color) {
        match self {
            Self::None => (None, Color::TRANSPARENT, Color::TRANSPARENT),
            Self::One(colour) => (None, colour, colour),
            Self::Two { angle, from, to } => (Some(angle), from, to),
        }
    }

    /// The two fills mixed end by end; of two gradients the angle is the one it goes to.
    fn mix(self, other: Self, share: f32) -> Self {
        use crate::transition::mix;
        if self == other {
            return self;
        }
        let ((a, from, to), (b, from_2, to_2)) = (self.ends(), other.ends());
        let (from, to) = (mix(from, from_2, share), mix(to, to_2, share));
        match b.or(a) {
            Some(angle) => Self::Two { angle, from, to },
            None => Self::One(from),
        }
    }
}

/// A box ready to be drawn: every colour is found. What [`crate::style`] and the finish of a
/// material say in names ends here, and two of them mix while a part goes from one state to another.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drawn {
    pub(crate) fill: Flat,
    /// Light over the fill, from a corner to the opposite one: angle and the colours of the two.
    pub(crate) light: Option<(f32, Color, Color)>,
    pub(crate) ring: Option<Color>,
    /// Width of the ring in points: whole device pixels each.
    pub(crate) ring_width: f32,
    /// Flat layers over the fill and the ring, the first at the bottom.
    pub(crate) layers: [Option<Color>; 2],
    pub(crate) outer: Shadows,
    pub(crate) inner: Shadows,
}

/// Up to [`LAYERS`] shadows, without heap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Shadows {
    all: [Shadow; LAYERS],
    len: usize,
}

impl Shadows {
    const NONE: Self = Self {
        all: [Shadow::drop(0.0, 0.0, 0.0, 0.0, Color::TRANSPARENT); LAYERS],
        len: 0,
    };

    fn push(&mut self, shadow: Shadow) {
        if let Some(slot) = self.all.get_mut(self.len) {
            *slot = shadow;
            self.len += 1;
        }
    }

    fn as_slice(&self) -> &[Shadow] {
        &self.all[..self.len]
    }

    /// Mixed one by one; where one of the two has no shadow, the other's fades.
    fn mix(&self, other: &Self, share: f32) -> Self {
        use crate::transition::mix;
        let clear = |shadow: Shadow| Shadow {
            color: Color {
                a: 0.0,
                ..shadow.color
            },
            ..shadow
        };
        let mut out = Self::NONE;
        for n in 0..self.len.max(other.len) {
            let (x, y) = match (self.as_slice().get(n), other.as_slice().get(n)) {
                (Some(x), Some(y)) => (*x, *y),
                (Some(x), None) => (*x, clear(*x)),
                (None, Some(y)) => (clear(*y), *y),
                (None, None) => continue,
            };
            out.push(Shadow {
                x: x.x + (y.x - x.x) * share,
                y: x.y + (y.y - x.y) * share,
                blur: x.blur + (y.blur - x.blur) * share,
                spread: x.spread + (y.spread - x.spread) * share,
                color: mix(x.color, y.color, share),
                inset: x.inset,
            });
        }
        out
    }
}

/// The colour a layer of a shadow names, in the colours of `look`.
pub(crate) fn shadow_ink(look: &Look, color: crate::standard::ShadowColor) -> Color {
    use crate::standard::ShadowColor;
    match color {
        ShadowColor::Black(share) => Color::BLACK.scale_alpha(share * crate::theme::shade()),
        ShadowColor::IslandShade => look.materials.island_shade,
        ShadowColor::Glow(share) => look.materials.on_glow.scale_alpha(share),
        ShadowColor::Own(color) => color,
    }
}

/// `layers` as a shadow of letters (`text-shadow`): they have no inside and do not grow, so an inset
/// layer is left out and a spread is not counted.
pub(crate) fn letter_shadows(
    layers: &[crate::standard::ShadowLayer],
) -> impl Iterator<Item = iced::Shadow> {
    (layers.iter().filter(|layer| !layer.inset)).map(|layer| iced::Shadow {
        color: crate::scheme::with(|look| shadow_ink(look, layer.color)),
        offset: iced::Vector::new(layer.x, layer.y),
        blur_radius: layer.blur,
    })
}

/// How far the shadow `layer` in `color` reaches past the box it falls from.
pub(crate) fn reach(layer: &crate::standard::ShadowLayer, color: Color) -> Overflow {
    lumora_fx::shadow::outsets(&[Shadow {
        x: layer.x,
        y: layer.y,
        blur: layer.blur,
        spread: layer.spread,
        color,
        inset: false,
    }])
}

impl Drawn {
    /// Nothing at all.
    pub(crate) const NOTHING: Self = Self {
        fill: Flat::None,
        light: None,
        ring: None,
        ring_width: 1.0,
        layers: [None; 2],
        outer: Shadows::NONE,
        inner: Shadows::NONE,
    };

    /// `coat` in the colours of `look`; `light` is the part's own colour of its glow.
    fn of(look: &Look, coat: &Coat, light: Option<Color>) -> Self {
        let (outer, n_outer, inner, n_inner) = layers(look, coat, light);
        Self {
            fill: Flat::of(look, coat.fill),
            ring: coat.ring.map(|t| tint(look, t)),
            outer: Shadows {
                all: outer,
                len: n_outer,
            },
            inner: Shadows {
                all: inner,
                len: n_inner,
            },
            ..Self::NOTHING
        }
    }

    /// Adds a shadow of the shape of the token layer `shape` in `colour`. Light follows the Glow
    /// setting, as in [`layers`].
    pub(crate) fn shadow(
        &mut self,
        look: &Look,
        shape: &crate::standard::ShadowLayer,
        mut colour: Color,
    ) {
        let mut blur = shape.blur;
        if matches!(shape.color, crate::standard::ShadowColor::Glow(_)) {
            let glow = f32::from(look.choice.glow) / 100.0;
            if glow <= 0.0 {
                return;
            }
            colour.a *= glow.min(1.0);
            blur *= glow;
        }
        let shadow = Shadow {
            x: shape.x,
            y: shape.y,
            blur,
            spread: shape.spread,
            color: colour,
            inset: shape.inset,
        };
        if shape.inset {
            self.inner.push(shadow);
        } else {
            self.outer.push(shadow);
        }
    }

    /// Its shadows outside the box.
    pub(crate) fn falls(&self) -> &[Shadow] {
        self.outer.as_slice()
    }

    /// Its shadows inside the box.
    pub(crate) fn sinks(&self) -> &[Shadow] {
        self.inner.as_slice()
    }

    /// Its light from a corner, as a surface with a material takes it.
    pub(crate) fn shade(&self) -> Option<lumora_fx::material::Shade> {
        let rgba = |colour: Color| lumora_fx::material::Rgba {
            r: colour.r,
            g: colour.g,
            b: colour.b,
            a: colour.a,
        };
        self.light
            .map(|(angle, from, to)| lumora_fx::material::Shade {
                angle,
                light: rgba(from),
                mid: 0.5,
                dark: rgba(to),
            })
    }

    /// What the box is `share` of the way to `other` (`transition-colors`).
    pub(crate) fn mix(self, other: Self, share: f32) -> Self {
        use crate::transition::mix;
        if self == other || share >= 1.0 {
            return other;
        }
        if share <= 0.0 {
            return self;
        }
        let maybe = |a: Option<Color>, b: Option<Color>| match (a, b) {
            (None, None) => None,
            (a, b) => Some(mix(
                a.unwrap_or(Color::TRANSPARENT),
                b.unwrap_or(Color::TRANSPARENT),
                share,
            )),
        };
        Self {
            fill: self.fill.mix(other.fill, share),
            light: match (self.light, other.light) {
                (None, None) => None,
                (a, b) => {
                    let clear = |(angle, from, to): (f32, Color, Color)| {
                        (angle, from.scale_alpha(0.0), to.scale_alpha(0.0))
                    };
                    let (x, y) = match (a, b) {
                        (Some(x), Some(y)) => (x, y),
                        (Some(x), None) => (x, clear(x)),
                        (None, Some(y)) => (clear(y), y),
                        (None, None) => return other,
                    };
                    Some((y.0, mix(x.1, y.1, share), mix(x.2, y.2, share)))
                }
            },
            ring: maybe(self.ring, other.ring),
            ring_width: self.ring_width + (other.ring_width - self.ring_width) * share,
            layers: std::array::from_fn(|n| maybe(self.layers[n], other.layers[n])),
            outer: self.outer.mix(&other.outer, share),
            inner: self.inner.mix(&other.inner, share),
        }
    }

    /// Draws the box on `bounds`: outer shadows, fill, inset shadows, ring, layers — in the order a
    /// browser paints them. `corners` may differ (a tab is rounded at the top); the shadows take
    /// the top left one.
    pub(crate) fn paint(
        &self,
        renderer: &mut iced::Renderer,
        look: &Look,
        bounds: Rectangle,
        corners: iced::border::Radius,
    ) {
        self.paint_as_laid(renderer, look, snap(bounds, look.choice.scale), corners);
    }

    /// Paints the `head` of a card in the shape of the card itself: `below` of it is under the head
    /// now, and its lower corners are round only as far as they reach into the head. So the head
    /// has the corners of the card also while the card opens or shuts.
    pub(crate) fn paint_head(
        &self,
        renderer: &mut iced::Renderer,
        look: &Look,
        head: Rectangle,
        below: f32,
        corner: f32,
    ) {
        if below >= corner {
            self.paint(renderer, look, head, iced::border::top(corner));
        } else if below > 0.0 {
            let card = Rectangle {
                height: head.height + below,
                ..head
            };
            renderer.with_layer(head, |renderer| {
                self.paint(renderer, look, card, corner.into());
            });
        } else {
            self.paint(renderer, look, head, corner.into());
        }
    }

    /// [`Drawn::paint`] exactly where the layout put it: the renderer of a window moves the fill to
    /// whole pixels itself, as it does for any container.
    pub(crate) fn paint_as_laid(
        &self,
        renderer: &mut iced::Renderer,
        look: &Look,
        bounds: Rectangle,
        corners: iced::border::Radius,
    ) {
        let scale = look.choice.scale;
        let radius = corners.top_left;
        lumora_fx::shadow::draw(renderer, bounds, radius, self.outer.as_slice(), scale);
        let width = Shape::hairline(scale) * self.ring_width;
        let quad = |renderer: &mut iced::Renderer, ring: Option<Color>, background: Background| {
            renderer.fill_quad(
                Quad {
                    bounds,
                    border: Border {
                        radius: corners,
                        width: if ring.is_some() { width } else { 0.0 },
                        color: ring.unwrap_or(Color::TRANSPARENT),
                    },
                    ..Quad::default()
                },
                background,
            );
        };
        // A flat fill and its ring are one quad where nothing lies between them: their round
        // corners meet without a second edge.
        let whole =
            self.inner.len == 0 && self.light.is_none() && !matches!(self.fill, Flat::Two { .. });
        match self.fill {
            Flat::None => {}
            Flat::One(colour) if whole => quad(renderer, self.ring, colour.into()),
            Flat::One(colour) => quad(renderer, None, colour.into()),
            Flat::Two { angle, from, to } => quad(
                renderer,
                None,
                iced::gradient::Linear::new(iced::Degrees(angle))
                    .add_stop(0.0, from)
                    .add_stop(1.0, to)
                    .into(),
            ),
        }
        if let Some((angle, from, to)) = self.light {
            quad(
                renderer,
                None,
                iced::gradient::Linear::new(iced::Degrees(angle))
                    .add_stop(0.0, from)
                    .add_stop(0.5, Color::TRANSPARENT)
                    .add_stop(1.0, to)
                    .into(),
            );
        }
        if self.inner.len > 0 {
            // Inset shadows lie in the padding box, inside the outline, as in CSS.
            let (inside, r) = if self.ring.is_some() {
                (bounds.shrink(width), (radius - width).max(0.0))
            } else {
                (bounds, radius)
            };
            lumora_fx::shadow::draw(renderer, inside, r, self.inner.as_slice(), scale);
        }
        if self.ring.is_some() && !(whole && matches!(self.fill, Flat::One(_))) {
            quad(renderer, self.ring, Color::TRANSPARENT.into());
        }
        for layer in self.layers.iter().flatten().filter(|layer| layer.a > 0.0) {
            quad(renderer, None, (*layer).into());
        }
    }
}

/// Paints `coat` on `bounds`.
pub fn paint(
    renderer: &mut iced::Renderer,
    look: &Look,
    bounds: Rectangle,
    radius: f32,
    coat: &Coat,
    light: Option<Color>,
) {
    Drawn::of(look, coat, light).paint(renderer, look, bounds, radius.into());
}

/// `content` on `plate` with corner `radius`: a box that wraps its content, as a `div` with a class
/// does. Layout, events and focus belong to the content.
pub fn around<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    radius: f32,
    plate: impl Into<Plate>,
) -> Element<'a, M> {
    let plate = plate.into();
    let room = look::with(|look| room(look, plate));
    around_in(content, radius, plate, room)
}

/// [`around`] with the ink overflow `room` around the plate: the plate's own overflow and the
/// overflow of what it holds past its padding (a tray and its chosen plate).
pub(crate) fn around_in<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    radius: f32,
    plate: impl Into<Plate>,
    room: Overflow,
) -> Element<'a, M> {
    Element::new(Plated {
        content: content.into(),
        plate: Some((radius, plate.into())),
        lift: false,
        room,
    })
}

/// `content` above the shadows of the boxes around it, as `position: relative; z-index: 1` lifts
/// a block in CSS. Shadows are drawn under the parent's own fills only where they are painted
/// later; a bar the panels below must not shade (the title bar) is lifted with this.
pub fn above<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    Element::new(Plated {
        content: content.into(),
        plate: None,
        lift: true,
        room: lumora_fx::shadow::Outsets::ZERO,
    })
}

struct Plated<'a, M> {
    content: Element<'a, M>,
    /// Corner radius of the plate under the content, and which it is.
    plate: Option<(f32, Plate)>,
    /// Content and plate in a layer of their own, over the parent's shadows.
    lift: bool,
    /// Ink overflow around the plate: the finish and the content paint in the frame the
    /// parent's viewport and this overflow make ([`frame`]), so the parent does not cut it.
    room: lumora_fx::shadow::Outsets,
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Plated<'_, M> {
    fn tag(&self) -> widget::tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> widget::tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let inner = self.content.as_widget_mut().layout(tree, renderer, limits);
        layout::Node::with_children(inner.size(), vec![inner])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        if let Some(inner) = layout.children().next() {
            self.content
                .as_widget_mut()
                .operate(tree, inner, renderer, operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        if let Some(inner) = layout.children().next() {
            self.content.as_widget_mut().update(
                tree, event, inner, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        layout
            .children()
            .next()
            .map_or(mouse::Interaction::None, |inner| {
                self.content
                    .as_widget()
                    .mouse_interaction(tree, inner, cursor, viewport, renderer)
            })
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        // The plate's frame: the parent's viewport and the ink overflow of the plate and of what
        // it holds, so a tray flush against a scroll area's edge keeps its lip and the shadow of
        // its chosen plate.
        let frame = frame(*viewport, layout.bounds(), self.room);
        let whole = |renderer: &mut iced::Renderer| {
            let content = |renderer: &mut iced::Renderer| {
                if let Some(inner) = layout.children().next() {
                    self.content
                        .as_widget()
                        .draw(tree, renderer, theme, style, inner, cursor, viewport);
                }
            };
            if let Some((radius, plate)) = self.plate {
                let bounds = crate::unfold::as_seen(layout.bounds());
                match plate {
                    Plate::Lit(role) => look::with(|look| {
                        let coat = look.material.finish.coat(role);
                        paint(renderer, look, bounds, radius, coat, None);
                    }),
                    Plate::Part(case, state) => style::paint(renderer, bounds, radius, case, state),
                }
                // The content goes into a layer above the coat. Within one layer a renderer draws
                // flat fills, then meshes, then images: the baked corners of the coat's inset shade
                // would lie over the content's meshes (a lit key's lamp) while its stretched middle,
                // flat fills, lies under them — a seam where they meet. In CSS an
                // inset shadow is always under the children.
                let lift = |renderer: &mut iced::Renderer| lifted(renderer, &frame, content);
                match plate {
                    Plate::Part(case, _) if case.part == style::Part::Card => {
                        crate::unfold::on_card(|| lift(renderer));
                    }
                    _ => lift(renderer),
                }
            } else {
                content(renderer);
            }
        };
        match self.plate {
            Some(_) => lifted(renderer, &frame, whole),
            None if self.lift => lifted(renderer, viewport, whole),
            None => whole(renderer),
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, iced::Theme, iced::Renderer>> {
        let inner = layout.children().next()?;
        self.content
            .as_widget_mut()
            .overlay(tree, inner, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::{self, ShadowColor, ShadowLayer};
    use crate::testing as look;
    use iced::Size;
    use lumora_fx::finish::{self, Finish, Layer};

    /// A finish layer has the shape of its token: x, y, blur, spread and inset as in the table.
    fn same_shape(layer: &Layer, token: &[ShadowLayer]) -> bool {
        token.iter().any(|t| {
            t.x == layer.x
                && t.y == layer.y
                && t.blur == layer.blur
                && t.spread == layer.spread
                && t.inset == layer.inset
        })
    }

    #[test]
    fn finish_layers_are_tokens_of_the_table() {
        assert!(same_shape(&finish::SHADOW_2XS, standard::scale::SHADOW_2XS));
        assert!(same_shape(&finish::SHADOW_XS, standard::scale::SHADOW_XS));
        assert!(same_shape(
            &finish::INSET_SHADOW_2XS,
            standard::scale::INSET_SHADOW_2XS
        ));
        assert!(same_shape(
            &finish::INSET_SHADOW_SM,
            standard::scale::INSET_SHADOW_SM
        ));
        assert!(same_shape(&finish::GLOW_XS, standard::scale::GLOW_XS));
        // Default colours of the tokens: black at the shadow strength, the glow of a lit part.
        for (layer, token) in [
            (finish::SHADOW_XS, standard::scale::SHADOW_XS),
            (finish::SHADOW_2XS, standard::scale::SHADOW_2XS),
        ] {
            let ShadowColor::Black(alpha) = token[0].color else {
                panic!("black token")
            };
            assert_eq!(layer.tint.alpha, alpha);
        }
        // Every layer of the built-in finish is one of the tokens.
        let tokens = [
            standard::scale::SHADOW_2XS,
            standard::scale::SHADOW_XS,
            standard::scale::INSET_SHADOW_2XS,
            standard::scale::INSET_SHADOW_SM,
            standard::scale::GLOW_XS,
        ];
        let f = Finish::BASE;
        for coat in [f.dot, f.lit] {
            for layer in coat.shadows() {
                assert!(
                    tokens.iter().any(|t| same_shape(layer, t)),
                    "a layer outside the token table: {layer:?}"
                );
            }
        }
    }

    #[test]
    fn glow_layers_follow_glow_and_vanish_at_zero() {
        let coat = Finish::BASE.dot;
        let at = |glow: u16| {
            let mut look = crate::testing::build(crate::testing::Choice::default());
            look.choice.glow = glow;
            let (outer, n, _, _) = layers(&look, &coat, None);
            (n, outer[0])
        };
        assert_eq!(at(0).0, 0);
        let (n, full) = at(100);
        assert_eq!(n, 1);
        assert_eq!(full.blur, finish::GLOW_XS.blur);
        let (_, double) = at(200);
        assert_eq!(double.blur, 2.0 * full.blur);
        assert_eq!(double.color.a, full.color.a, "strength caps at 100 %");
    }

    /// A long side of a large shadow is even along its length on both renderers: the stretched
    /// middle piece lands like the rest, and the pieces meet without seams.
    #[test]
    fn a_long_shadow_is_even_on_both_renderers() {
        use crate::parts::surface;
        use iced::widget::{container, space};
        let size = Size::new(600.0, 200.0);
        for scale in [1.0_f32, 1.5] {
            look::update(|choice| choice.scale = scale);
            let view = || -> Element<'static, ()> {
                container(surface::surface(
                    space().width(500.0).height(60.0),
                    surface::dialog_skin(),
                ))
                .padding(50)
                .into()
            };
            for backend in ["tiny-skia", "wgpu"] {
                let Some(pixels) = crate::testing::pixels_on(view(), size, scale, backend) else {
                    continue;
                };
                let width = (size.width * scale).round() as usize;
                // Left of the box: the shadow is darkest at the box and fades outwards.
                let mid = (90.0 * scale) as usize;
                let left = |x: f32| pixels[(mid * width + (x * scale) as usize) * 4];
                assert!(
                    left(46.0) < left(30.0) && left(30.0) < left(10.0),
                    "{backend} @{scale}: the left side does not fade outwards: {} {} {}",
                    left(46.0),
                    left(30.0),
                    left(10.0)
                );
                // Rows below the box: 110 + 4 .. 110 + 40 logical, from x 150 to 450.
                for y in [114.0_f32, 124.0, 140.0] {
                    let y = (y * scale) as usize;
                    let at = |x: f32| pixels[(y * width + (x * scale) as usize) * 4];
                    let first = at(150.0);
                    for x in (150..450).step_by(7) {
                        let here = at(x as f32);
                        assert!(
                            here.abs_diff(first) <= 2,
                            "{backend} @{scale}: row {y} uneven at {x}: {here} vs {first}"
                        );
                    }
                }
            }
        }
        look::update(|choice| *choice = crate::testing::Choice::default());
    }

    /// Shadow layers alone, drawn by `lumora_fx::shadow::draw` (pieces) on a box `bounds`.
    struct ShadowOnly {
        bounds: Rectangle,
        layers: Vec<Shadow>,
        radius: f32,
    }

    impl<M> Widget<M, iced::Theme, iced::Renderer> for ShadowOnly {
        fn size(&self) -> Size<Length> {
            Size::new(Length::Fill, Length::Fill)
        }

        fn layout(
            &mut self,
            _tree: &mut Tree,
            _renderer: &iced::Renderer,
            limits: &layout::Limits,
        ) -> layout::Node {
            layout::Node::new(limits.max())
        }

        fn draw(
            &self,
            _tree: &Tree,
            renderer: &mut iced::Renderer,
            _theme: &iced::Theme,
            _style: &renderer::Style,
            _layout: Layout<'_>,
            _cursor: mouse::Cursor,
            _viewport: &Rectangle,
        ) {
            renderer.fill_quad(
                Quad {
                    bounds: Rectangle::new(iced::Point::ORIGIN, Size::new(2000.0, 2000.0)),
                    ..Quad::default()
                },
                Color::WHITE,
            );
            let scale = look::with(|look| look.choice.scale);
            lumora_fx::shadow::draw(renderer, self.bounds, self.radius, &self.layers, scale);
        }
    }

    /// The pieces drawn on screen are the CSS reference picture: the same alpha everywhere around
    /// a large box (both renderers, 100 % and 150 %).
    #[test]
    fn the_pieces_on_screen_are_the_reference_picture() {
        let layers = vec![
            Shadow::drop(
                0.0,
                14.0,
                36.0,
                0.0,
                Color {
                    a: 0.75,
                    ..Color::BLACK
                },
            ),
            Shadow::drop(
                0.0,
                4.0,
                10.0,
                0.0,
                Color {
                    a: 0.6,
                    ..Color::BLACK
                },
            ),
        ];
        let size = Size::new(700.0, 500.0);
        let (bx, by, bw, bh) = (100.0_f32, 80.0_f32, 480.0_f32, 300.0_f32);
        for scale in [1.0_f32, 1.5] {
            look::update(|choice| choice.scale = scale);
            let reference = lumora_fx::shadow::reference(bw, bh, 8.0, &layers, 80.0, scale);
            let pad = (80.0 * scale).ceil() as usize;
            for backend in ["tiny-skia", "wgpu"] {
                let view: Element<'static, ()> = Element::new(ShadowOnly {
                    bounds: Rectangle::new(iced::Point::new(bx, by), Size::new(bw, bh)),
                    layers: layers.clone(),
                    radius: 8.0,
                });
                let Some(pixels) = crate::testing::pixels_on(view, size, scale, backend) else {
                    continue;
                };
                let width = (size.width * scale).round() as usize;
                let (ox, oy) = (
                    (bx * scale).round() as usize - pad,
                    (by * scale).round() as usize - pad,
                );
                let mut worst = (0u8, 0usize, 0usize);
                let r = reference.pixels();
                for y in 0..reference.height as usize {
                    for x in 0..reference.width as usize {
                        let a = f32::from(r[(y * reference.width as usize + x) * 4 + 3]) / 255.0;
                        let want = (255.0 * (1.0 - a)).round() as u8;
                        let got = pixels[((oy + y) * width + ox + x) * 4];
                        if got.abs_diff(want) > worst.0 {
                            worst = (got.abs_diff(want), x, y);
                        }
                    }
                }
                assert!(
                    worst.0 <= if backend == "wgpu" { 6 } else { 3 },
                    "{backend} @{scale}: off by {} at {} {} of the reference",
                    worst.0,
                    worst.1,
                    worst.2
                );
            }
        }
        look::update(|choice| *choice = crate::testing::Choice::default());
    }
    /// The same at the edge of a window: the picture of a corner starts left of the window and above
    /// it, and still meets the stretched side with no seam and no overlap.
    #[test]
    fn the_pieces_meet_where_the_shadow_leaves_the_window() {
        let shade = Color {
            a: 0.5,
            ..Color::BLACK
        };
        let layers = vec![Shadow::drop(0.0, 8.0, 24.0, 0.0, shade)];
        let size = Size::new(400.0, 440.0);
        let (bx, by, bw, bh) = (4.0_f32, 12.0_f32, 240.0_f32, 320.0_f32);
        for scale in [1.0_f32, 1.25, 1.5] {
            look::update(|choice| choice.scale = scale);
            let reference = lumora_fx::shadow::reference(bw, bh, 12.0, &layers, 80.0, scale);
            let pad = (80.0 * scale).ceil() as usize;
            for backend in ["tiny-skia", "wgpu"] {
                let view: Element<'static, ()> = Element::new(ShadowOnly {
                    bounds: Rectangle::new(iced::Point::new(bx, by), Size::new(bw, bh)),
                    layers: layers.clone(),
                    radius: 12.0,
                });
                let Some(pixels) = crate::testing::pixels_on(view, size, scale, backend) else {
                    continue;
                };
                let width = (size.width * scale).round() as usize;
                // How far the picture starts before the window.
                let cut = [bx, by].map(|at| pad - (at * scale).round() as usize);
                let mut worst = (0u8, 0usize, 0usize);
                for y in 0..reference.height as usize - cut[1] {
                    for x in 0..reference.width as usize - cut[0] {
                        let i = (y + cut[1]) * reference.width as usize + x + cut[0];
                        let a = f32::from(reference.pixels()[i * 4 + 3]) / 255.0;
                        let want = (255.0 * (1.0 - a)).round() as u8;
                        let off = pixels[(y * width + x) * 4].abs_diff(want);
                        if off > worst.0 {
                            worst = (off, x, y);
                        }
                    }
                }
                assert!(
                    worst.0 <= if backend == "wgpu" { 6 } else { 3 },
                    "{backend} @{scale}: off by {} at {} {} of the window",
                    worst.0,
                    worst.1,
                    worst.2
                );
            }
        }
        look::update(|choice| *choice = crate::testing::Choice::default());
    }

    /// A narrow plate's inset lip and inset shade are the reference picture too, whatever the
    /// width and the fraction of the position (the lip broke halfway along).
    #[test]
    fn narrow_inset_pieces_are_the_reference_picture() {
        let layers = vec![
            Shadow::inset(
                0.0,
                1.0,
                0.0,
                0.0,
                Color {
                    a: 0.5,
                    ..Color::BLACK
                },
            ),
            Shadow::inset(
                0.0,
                2.0,
                3.0,
                0.0,
                Color {
                    a: 0.4,
                    ..Color::BLACK
                },
            ),
        ];
        let size = Size::new(200.0, 80.0);
        for scale in [1.0_f32, 1.5, 2.0] {
            look::update(|choice| choice.scale = scale);
            let boxes = [
                (24.0_f32, 60.0_f32),
                (25.0, 60.5),
                (48.0, 60.25),
                (80.0, 61.0),
            ];
            let (by, bh) = (20.0_f32, 20.0_f32);
            for backend in ["tiny-skia", "wgpu"] {
                // All boxes of a scale on one renderer: many wgpu devices in a row crash the
                // test process in the driver.
                let views = boxes.map(|(bw, bx)| -> Element<'static, ()> {
                    Element::new(ShadowOnly {
                        bounds: Rectangle::new(iced::Point::new(bx, by), Size::new(bw, bh)),
                        layers: layers.clone(),
                        radius: 4.0,
                    })
                });
                let Some(shots) = crate::testing::pixels_each(views, size, scale, backend) else {
                    continue;
                };
                for ((bw, bx), pixels) in boxes.into_iter().zip(shots) {
                    let reference = lumora_fx::shadow::reference(bw, bh, 4.0, &layers, 8.0, scale);
                    let pad = (8.0 * scale).ceil() as usize;
                    let width = (size.width * scale).round() as usize;
                    let (ox, oy) = (
                        (bx * scale).round() as usize - pad,
                        (by * scale).round() as usize - pad,
                    );
                    let mut worst = (0u8, 0usize, 0usize);
                    let r = reference.pixels();
                    for y in 0..reference.height as usize {
                        for x in 0..reference.width as usize {
                            let a =
                                f32::from(r[(y * reference.width as usize + x) * 4 + 3]) / 255.0;
                            let want = (255.0 * (1.0 - a)).round() as u8;
                            let got = pixels[((oy + y) * width + ox + x) * 4];
                            if got.abs_diff(want) > worst.0 {
                                worst = (got.abs_diff(want), x, y);
                            }
                        }
                    }
                    assert!(
                        worst.0 <= if backend == "wgpu" { 6 } else { 3 },
                        "{backend} @{scale} {bw} at {bx}: off by {} at {} {} of the reference",
                        worst.0,
                        worst.1,
                        worst.2
                    );
                }
            }
        }
        look::update(|choice| *choice = crate::testing::Choice::default());
    }
    /// A chosen plate alone on a dark ground (`plate`, the whole coat: shadow, fill, lip, ring).
    struct PlateOnly {
        bounds: Rectangle,
    }

    impl<M> Widget<M, iced::Theme, iced::Renderer> for PlateOnly {
        fn size(&self) -> Size<Length> {
            Size::new(Length::Fill, Length::Fill)
        }

        fn layout(
            &mut self,
            _tree: &mut Tree,
            _renderer: &iced::Renderer,
            limits: &layout::Limits,
        ) -> layout::Node {
            layout::Node::new(limits.max())
        }

        fn draw(
            &self,
            _tree: &Tree,
            renderer: &mut iced::Renderer,
            _theme: &iced::Theme,
            _style: &renderer::Style,
            _layout: Layout<'_>,
            _cursor: mouse::Cursor,
            _viewport: &Rectangle,
        ) {
            renderer.fill_quad(
                Quad {
                    bounds: Rectangle::new(iced::Point::ORIGIN, Size::new(2000.0, 2000.0)),
                    ..Quad::default()
                },
                Color::BLACK,
            );
            style::paint(
                renderer,
                self.bounds,
                crate::standard::Radius::Control.live(),
                Part::Segment,
                State::On,
            );
        }
    }

    /// A chosen plate on the pixel grid is the same on its left and right half, at every width
    /// (the lip of narrow plates broke halfway along — the right half took
    /// another plate's piece). All widths are drawn in one run, so the cache is shared as in the
    /// window.
    #[test]
    fn a_chosen_plate_is_symmetric_at_every_width() {
        let size = Size::new(120.0, 60.0);
        for scale in [1.0_f32, 2.0] {
            look::update(|choice| choice.scale = scale);
            for width in 16..64 {
                let (bx, by, bw, bh) = (20.0_f32, 16.0_f32, width as f32, 24.0_f32);
                let view: Element<'static, ()> = Element::new(PlateOnly {
                    bounds: Rectangle::new(iced::Point::new(bx, by), Size::new(bw, bh)),
                });
                let pixels = crate::testing::pixels(view, size, scale);
                let stride = (size.width * scale).round() as usize;
                let (left, right) = ((bx * scale) as usize, ((bx + bw) * scale) as usize);
                let (top, bottom) = (
                    ((by - 4.0) * scale) as usize,
                    ((by + bh + 6.0) * scale) as usize,
                );
                let mut worst = (0u8, 0usize, 0usize);
                for y in top..bottom {
                    // From one pixel in: the anti-aliased edge column is the renderer's own.
                    for i in 1..(right - left) / 2 {
                        let a = pixels[(y * stride + left + i) * 4];
                        let b = pixels[(y * stride + right - 1 - i) * 4];
                        if a.abs_diff(b) > worst.0 {
                            worst = (a.abs_diff(b), i, y);
                        }
                    }
                }
                // Three levels of 255: the renderer's own anti-aliasing of a round corner.
                assert!(
                    worst.0 <= 3,
                    "@{scale} width {width}: halves differ by {} at {} px in, row {}",
                    worst.0,
                    worst.1,
                    worst.2
                );
            }
        }
        look::update(|choice| *choice = crate::testing::Choice::default());
    }
    /// A canvas filled with one colour.
    struct Solid;

    impl iced::widget::canvas::Program<()> for Solid {
        type State = ();

        fn draw(
            &self,
            _state: &(),
            renderer: &iced::Renderer,
            _theme: &iced::Theme,
            bounds: Rectangle,
            _cursor: mouse::Cursor,
        ) -> Vec<iced::widget::canvas::Geometry> {
            let mut frame = iced::widget::canvas::Frame::new(renderer, bounds.size());
            frame.fill_rectangle(iced::Point::ORIGIN, bounds.size(), Color::WHITE);
            vec![frame.into_geometry()]
        }
    }

    /// What a tray holds lies over the whole tray coat, meshes included (a lit
    /// key's lamp, a mesh, had the baked corners of the tray's inset shade over it and the
    /// stretched middle under it — a seam across the key).
    #[test]
    fn the_coat_lies_under_the_content() {
        let size = Size::new(240.0, 60.0);
        for scale in [1.0_f32, 1.5] {
            look::update(|choice| choice.scale = scale);
            let radius = look::with(|look| look.shape.tray);
            let tray = around(
                iced::widget::canvas(Solid).width(200.0).height(28.0),
                radius,
                (Part::Tray, State::Rest),
            );
            let view: Element<'static, ()> = iced::widget::container(tray).padding(16).into();
            let pixels = crate::testing::pixels(view, size, scale);
            let stride = (size.width * scale).round() as usize;
            let (x0, x1) = ((17.0 * scale).ceil() as usize, (215.0 * scale) as usize);
            let (y0, y1) = ((17.0 * scale).ceil() as usize, (43.0 * scale) as usize);
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = (y * stride + x) * 4;
                    let got = [pixels[i], pixels[i + 1], pixels[i + 2]];
                    assert!(
                        got.iter().all(|&c| c >= 254),
                        "@{scale}: the tray coat lies over its content at {x} {y}: {got:?}"
                    );
                }
            }
        }
        look::update(|choice| *choice = crate::testing::Choice::default());
    }
}
