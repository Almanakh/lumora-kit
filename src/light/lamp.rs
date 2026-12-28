//! Light on the canvas: a button that is on or playing, a lit step.
//! Three techniques (light from inside, a halo outward, a glow of the icon) are drawn with iced
//! canvas geometry, so they look the same in wgpu and tiny-skia.
//!
//! Soft light is built from rings: nested shapes of one colour, each next one smaller and adding
//! its share of opacity, so that every band ends up with exactly the needed strength (formula:
//! [`ladder`]). There are [`RINGS`] rings: over 20-30 px of light a band is thinner than a pixel
//! and the eye sees no steps.
//!
//! The finished geometry is cached by state (`Key`): kind, size, colour, icon, strength step,
//! flash, theme, Glow and scale. A frame with the same state does not build geometry but takes
//! the finished one, which keeps 60 frames per second while the light pulses with the sound. Each
//! lamp has its own cache (see [`LampCache`]).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::widget::canvas::{self, Fill, Frame, Geometry, Path, fill::Rule, path::Builder};
use iced::{
    Background, Border, Color, Element, Length, Point, Rectangle, Renderer, Shadow, Size, Theme,
    Vector, mouse,
};

use super::{level, step, strength};
use crate::icon::{self as icons, Icon};
use crate::motion;
use crate::scheme::{self as look, Look, Shape};
/// Gaussian and ring outlines come from the effects crate.
pub use lumora_fx::gauss::phi;
use lumora_fx::shape::add_polygon;
pub use lumora_fx::shape::rounded_into;
use lumora_fx::shape::{polygon, rounded_polygon};

/// Rings in each soft light: inner fill, halo, icon glow.
pub(crate) const RINGS: usize = 32;
/// The icon in a 30 x 30 button.
const ICON: f32 = 16.0;
/// Flash of a hit: 35 % brighter.
pub const HIT: f32 = 1.35;
/// Steps of a flash: a hit is `FLASHES`, then it fades step by step to 0. Each step is its own
/// finished geometry in the lamp's cache, so the fading builds nothing after the first round.
pub const FLASHES: u8 = 4;

/// Share of the flash at step `flash` (0..[`FLASHES`]): 0 is none, 1 is full.
pub fn flash_share(flash: u8) -> f32 {
    f32::from(flash.min(FLASHES)) / f32::from(FLASHES)
}
/// Hover over a step: 8 % brighter.
const HOVER: f32 = 1.08;
/// Finished pictures per lamp: flash steps x current step x hover do not all occur at once; the
/// oldest go first.
const SLOTS: usize = 12;

/// What is lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Kind {
    /// A button that is on: lit from inside with its own light (`on_glow`).
    On,
    /// A playing button: the same in green.
    Playing,
    /// A button lit in a signal colour (`colour`: the colour of its [`Tone`](crate::state::Tone)):
    /// the `on` backing with that light from inside and a 1.5 px ring of it.
    Signal,
    /// A step: the colour of its role.
    Step,
    /// A silent step: the `cell` backing, a shadow outline and a light cut at the top; no light.
    Rest,
}

/// A lamp: what is lit, how big and how strongly.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct LampPaint {
    /// What is lit.
    pub kind: Kind,
    /// Size of the lamp.
    pub size: Size,
    /// Role colour (step) or signal colour ([`Kind::Signal`]). Other buttons take their light
    /// from `Look`.
    pub colour: Color,
    /// Icon drawn in the middle, if any.
    pub icon: Option<Icon>,
    /// Strength of the part, 0-1 (pulse with the sound); 1 is fully lit.
    pub part: f32,
    /// Hit flash in steps: [`FLASHES`] is 35 % brighter, 0 is none.
    /// Not drawn when motion is off.
    pub flash: u8,
    /// The current step: a ring in the colour of the play line.
    pub current: bool,
    /// Under the cursor: 8 % brighter (step).
    pub hover: bool,
    /// Corner radius of the button, if not the standard one.
    pub radius: Option<f32>,
    /// Icon colour on a lit button, if not `t1` (a signal button takes its signal colour).
    pub ink: Option<Color>,
    /// A halo of its own (blur, spread, strength) instead of the one of the lamp's kind: level
    /// dots.
    pub own_halo: Option<(f32, f32, f32)>,
}

/// Diameter of a level dot.
pub(crate) const DOT_SIDE: f32 = 9.0;

impl LampPaint {
    /// A 30 x 30 button with an icon.
    pub fn key(kind: Kind, glyph: impl Into<Icon>) -> Self {
        Self {
            kind,
            size: Size::new(30.0, 30.0),
            colour: Color::TRANSPARENT,
            icon: Some(glyph.into()),
            part: 1.0,
            flash: 0,
            current: false,
            hover: false,
            radius: None,
            ink: None,
            own_halo: None,
        }
    }

    /// A step of size `size` in the role colour `colour`.
    pub fn step(size: Size, colour: Color) -> Self {
        Self {
            kind: Kind::Step,
            size,
            colour,
            icon: None,
            part: 1.0,
            flash: 0,
            current: false,
            hover: false,
            radius: None,
            ink: None,
            own_halo: None,
        }
    }

    /// A silent step of size `size`.
    pub fn rest(size: Size) -> Self {
        Self {
            kind: Kind::Rest,
            ..Self::step(size, Color::TRANSPARENT)
        }
    }

    /// Sets the strength of the part ([`LampPaint::part`]).
    #[must_use]
    pub fn part(self, part: f32) -> Self {
        Self { part, ..self }
    }

    /// A full hit (`true`) or none.
    #[must_use]
    pub fn hit(self, hit: bool) -> Self {
        self.flash(if hit { FLASHES } else { 0 })
    }

    /// A flash at step `flash` (0 is none, [`FLASHES`] is a hit).
    #[must_use]
    pub fn flash(self, flash: u8) -> Self {
        Self {
            flash: flash.min(FLASHES),
            ..self
        }
    }

    /// Marks the lamp as the current step.
    #[must_use]
    pub fn current(self, current: bool) -> Self {
        Self { current, ..self }
    }

    /// Marks the lamp as being under the cursor.
    #[must_use]
    pub fn hover(self, hover: bool) -> Self {
        Self { hover, ..self }
    }

    /// Overrides the standard corner radius.
    #[must_use]
    pub fn radius(self, radius: f32) -> Self {
        Self {
            radius: Some(radius),
            ..self
        }
    }

    /// A 9 x 9 level dot: a circle in the role colour with a 6 px halo of strength 0.8, scaled by
    /// Glow.
    pub fn dot(colour: Color) -> Self {
        Self {
            own_halo: Some((6.0, 0.0, 0.8)),
            ..Self::step(Size::new(DOT_SIDE, DOT_SIDE), colour).radius(DOT_SIDE / 2.0)
        }
    }

    /// Overrides the icon colour.
    #[must_use]
    pub fn ink(self, ink: Color) -> Self {
        Self {
            ink: Some(ink),
            ..self
        }
    }

    /// The flash that is visible: with motion off or Light not Full the light is steady.
    fn shown_flash(&self) -> u8 {
        let full = crate::scheme::with(|look| look.choice.light == crate::theme::LightMode::Full);
        if motion::enabled() && full {
            self.flash
        } else {
            0
        }
    }
}

/// The canvas geometry reaches beyond the lamp only by the outline and the icon glow at the edge;
/// the halo and the shadow below are iced rectangle shadows and need no canvas.
const FRAME_MARGIN: f32 = 3.0;

/// Halo: blur, (negative) spread and strength at Glow 100 %.
fn halo(lamp: &LampPaint) -> (f32, f32, f32) {
    if let Some(own) = lamp.own_halo {
        return own;
    }
    match lamp.kind {
        Kind::On | Kind::Playing => (16.0, -4.0, 0.55),
        Kind::Signal => (16.0, -4.0, 0.6),
        // The current lit step.
        Kind::Step if lamp.current => (22.0, 0.0, 1.0),
        Kind::Step => (14.0, -3.0, 0.8),
        Kind::Rest => (0.0, 0.0, 0.0),
    }
}

/// Key of a finished geometry: everything the picture depends on. Numbers are stored as bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    kind: Kind,
    size: [u32; 2],
    colour: [u32; 4],
    icon: Option<&'static str>,
    step: u8,
    radius: Option<u32>,
    ink: Option<[u32; 4]>,
    flash: u8,
    current: bool,
    hover: bool,
    /// The look's generation: a new palette is a new picture (the kit knows no theme names).
    look: u64,
    accent: Option<[u8; 3]>,
    glow: u16,
    scale: u32,
    /// GPU or tiny-skia: their geometry is not interchangeable.
    card: bool,
}

/// Cache of a lamp. It lives in the lamp's state in the widget tree, not in a shared cache: in
/// iced 0.14 with wgpu one finished mesh stores one offset, so identical lamps in one frame would
/// be drawn only at the last position.
pub struct LampCache {
    /// Finished pictures by state: a flash with the sound, its fading in steps and the current step
    /// only switch between finished geometries instead of building them (there are dozens of hits
    /// per pulse). The newest are at the end.
    slots: RefCell<Vec<(Key, canvas::Cache)>>,
}

thread_local! {
    /// Tests and measurements: how many times geometry was built.
    static BUILT: Cell<usize> = const { Cell::new(0) };
}

impl Key {
    fn of(lamp: &LampPaint, look: &Look, card: bool) -> Self {
        let choice = look.choice;
        Self {
            kind: lamp.kind,
            size: [lamp.size.width.to_bits(), lamp.size.height.to_bits()],
            colour: [lamp.colour.r, lamp.colour.g, lamp.colour.b, lamp.colour.a].map(f32::to_bits),
            icon: lamp.icon.map(|icon| icon.id),
            // The strength of a step's pulse changes only the halo (an iced shadow), not the
            // geometry: pulsing with the sound rebuilds nothing.
            step: match lamp.kind {
                Kind::Step | Kind::Rest => 0,
                Kind::On | Kind::Playing | Kind::Signal => step(lamp.part),
            },
            radius: lamp.radius.map(f32::to_bits),
            ink: lamp.ink.map(|c| [c.r, c.g, c.b, c.a].map(f32::to_bits)),
            // Motion off means no flashes: the light is steady.
            flash: lamp.shown_flash(),
            current: lamp.current,
            hover: lamp.hover,
            look: look::epoch(),
            accent: choice.accent,
            glow: choice.glow,
            scale: choice.scale.to_bits(),
            card,
        }
    }
}

/// The lamp is a widget of its own: halo and shadow below are iced rectangle shadows (computed by
/// the shader or tiny-skia per pixel in one blend, without rings), the rest is finished canvas
/// geometry from the cache.
impl<Message> Widget<Message, Theme, Renderer> for LampPaint {
    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fixed(self.size.width),
            Length::Fixed(self.size.height),
        )
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<LampCache>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(LampCache {
            slots: RefCell::new(Vec::with_capacity(2)),
        })
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(self.size)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        look::with(|look| shadows(renderer, bounds, self, look));
        let geometry = geometry(self, tree.state.downcast_ref::<LampCache>(), renderer);
        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_geometry(geometry);
        });
    }
}

impl Default for LampCache {
    fn default() -> Self {
        Self {
            slots: RefCell::new(Vec::with_capacity(2)),
        }
    }
}

/// A lamp over the `bounds` of another part (a button with the word "on"): the size follows the
/// place, finished pictures go into the part's `cache`. Shadows, halo, body and cut are the same
/// as for the lamp widget.
pub fn draw_at(renderer: &mut Renderer, bounds: Rectangle, lamp: &LampPaint, cache: &LampCache) {
    let lamp = LampPaint {
        size: bounds.size(),
        ..*lamp
    };
    look::with(|look| shadows(renderer, bounds, &lamp, look));
    let geometry = geometry(&lamp, cache, renderer);
    renderer.with_translation(on_pixel(bounds), |renderer| {
        renderer.draw_geometry(geometry);
    });
}

/// The ground under the ink of a lit button (`Kind::On`) over `under`: the inner light in the
/// middle. The limit holds up to Glow 100; above that the user asks for the light to flood the
/// button.
pub(crate) fn lit_on(look: &Look, under: Color) -> Color {
    let gk = strength(1.0, 1.0, look.choice.glow).min(1.0);
    crate::state::over(alpha(look.materials.on_glow, centre_light(gk)), under)
}

/// The fill of a lamp lit in the signal colour `colour` ([`Kind::Signal`]), at rest and under the
/// mouse: the grounds under the words of a button that is on in a tone. The tone fills the key in
/// every theme — it is on at Glow 0 too — and its light lies around it by Glow.
pub fn signal_on(_look: &Look, _under: Color, colour: Color) -> [Color; 2] {
    [1.0, HOVER].map(|by| brighter(colour, by))
}

/// The icon on a key filled with the tone `colour`: white where it reads as a graphic (3 : 1),
/// else the theme's ground, dark ink that reads as text (4.5 : 1) — a grey at the threshold
/// would read as "off" on a bright fill.
pub fn signal_ink(look: &Look, colour: Color) -> Color {
    let fills = signal_on(look, look.materials.on, colour);
    let white = fills
        .iter()
        .all(|fill| crate::ink::contrast(Color::WHITE, *fill) >= crate::ink::GRAPHIC_MIN);
    if white {
        Color::WHITE
    } else {
        crate::ink::fit(look.materials.base, &fills, crate::ink::TEXT_MIN)
    }
}

impl<'a, Message: 'a> From<LampPaint> for Element<'a, Message> {
    fn from(lamp: LampPaint) -> Self {
        Element::new(lamp)
    }
}

/// Colours and strength of a lamp, shared by shadows and geometry.
struct Tone {
    /// Strength of the whole light: Glow x strength of the part.
    gk: f32,
    /// Hit flash and hover (1 means none).
    by: f32,
    radius: f32,
    glow: Color,
    ring: f32,
}

fn tone_of(lamp: &LampPaint, look: &Look, flash: u8) -> Tone {
    let m = &look.materials;
    // Strength of the whole light: Glow x strength of the part.
    let gk = strength(1.0, level(step(lamp.part)), look.choice.glow);
    let (radius, glow, ring) = match lamp.kind {
        Kind::On => (look.shape.key, m.on_glow, 0.18 + 0.14 * gk),
        Kind::Playing => (look.shape.key, m.live, 0.18 + 0.14 * gk),
        Kind::Signal => (look.shape.key, lamp.colour, 1.0),
        Kind::Step => (look.shape.step, lamp.colour, 0.75),
        Kind::Rest => (look.shape.step, m.island_shade, m.island_shade.a),
    };
    let radius = lamp.radius.unwrap_or(radius);
    // The flash fades in steps: a hit is 35 % brighter, then evenly back to 1.
    // An empty step makes no sound, so it does not flash.
    let flash = if lamp.kind == Kind::Rest { 0 } else { flash };
    let by = 1.0 + (HIT - 1.0) * f32::from(flash.min(FLASHES)) / f32::from(FLASHES);
    Tone {
        gk,
        by: if lamp.hover { by * HOVER } else { by },
        radius,
        glow,
        ring,
    }
}

/// The halo (`box-shadow: 0 0 blur spread`) and the soft shadow below buttons (`0 1px 2px`), drawn
/// as iced rectangle shadows under the lamp.
///
/// An iced shadow is `1 - smoothstep(-b, b, d)` from the edge of the shape; it matches a Gaussian
/// (sigma = blur / 2) when `b = 2.2 sigma`. The shape of the halo is the lamp shrunk by the
/// spread; a small shape blurs weaker than a long edge (the Gaussian of a rectangle is a product
/// along x and y), so the shadow strength is chosen to match a blurred rectangle at the lamp edge.
fn shadows(renderer: &mut Renderer, bounds: Rectangle, lamp: &LampPaint, look: &Look) {
    if lamp.kind == Kind::Rest {
        return;
    }
    let t = tone_of(lamp, look, lamp.shown_flash());
    let (blur, spread, peak) = halo(lamp);
    if matches!(lamp.kind, Kind::On | Kind::Playing | Kind::Signal) {
        renderer.fill_quad(
            Quad {
                bounds,
                border: Border {
                    radius: t.radius.into(),
                    ..Border::default()
                },
                shadow: Shadow {
                    color: brighter(look.materials.island_shade, t.by),
                    offset: Vector::new(0.0, 1.0),
                    blur_radius: 2.2,
                },
                ..Quad::default()
            },
            Background::Color(Color::TRANSPARENT),
        );
    }
    if t.gk <= 0.0 {
        return;
    }
    let (blur, inset) = (blur * t.gk, -spread * t.gk);
    let core = bounds.shrink(inset);
    if core.width <= 0.0 || core.height <= 0.0 || blur <= 0.0 {
        return;
    }
    let (strength, b) = fit_halo(
        Size::new(bounds.width, bounds.height),
        blur,
        inset,
        (peak * t.gk).min(1.0),
    );
    renderer.fill_quad(
        Quad {
            bounds: core,
            border: Border {
                radius: (t.radius - inset).max(0.0).into(),
                ..Border::default()
            },
            shadow: Shadow {
                color: brighter(alpha(t.glow, strength), t.by),
                offset: Vector::ZERO,
                blur_radius: b,
            },
            ..Quad::default()
        },
        // An opaque backing under the shadow shape: tiny-skia draws the shadow under the shape
        // too, wgpu only outside; on a translucent step that would show. Buttons cover it with
        // their fill; a step lies on an island, so it gets `raise` underneath, as in the window.
        Background::Color(match lamp.kind {
            Kind::Step | Kind::Rest => look.materials.raise,
            Kind::On | Kind::Signal => look.materials.on,
            Kind::Playing => look.materials.live_fill,
        }),
    );
}

/// Whether the window draws on the GPU. With both renderers iced chooses one at start (`Primary` is
/// `wgpu`); with one renderer compiled in there is no choice.
#[allow(
    clippy::missing_const_for_fn,
    unused_variables,
    reason = "the argument is read only when both renderers are compiled in"
)]
fn on_gpu(renderer: &Renderer) -> bool {
    #[cfg(all(feature = "wgpu", feature = "tiny-skia"))]
    return matches!(renderer, Renderer::Primary(_));
    #[cfg(all(feature = "wgpu", not(feature = "tiny-skia")))]
    return true;
    #[cfg(not(feature = "wgpu"))]
    return false;
}

/// Where the geometry of a lamp in `bounds` starts: on a whole pixel, as its icon is drawn for one
/// (the finished picture is kept, whatever the place).
fn on_pixel(bounds: Rectangle) -> Vector {
    let at = crate::standard::snap_rect(bounds);
    Vector::new(at.x, at.y)
}

/// The geometry of a lamp, from its cache if this state has been seen.
fn geometry(lamp: &LampPaint, state: &LampCache, renderer: &Renderer) -> Geometry {
    look::with(|look| {
        let key = Key::of(lamp, look, on_gpu(renderer));
        let mut slots = state.slots.borrow_mut();
        // The newest goes to the end: on overflow the oldest one leaves.
        let at = match slots.iter().position(|(was, _)| *was == key) {
            Some(at) => at,
            None => {
                if slots.len() >= SLOTS {
                    slots.remove(0);
                }
                slots.push((key, canvas::Cache::new()));
                slots.len() - 1
            }
        };
        let last = slots.len() - 1;
        if at != last {
            let slot = slots.remove(at);
            slots.push(slot);
        }
        let bounds = Rectangle::new(
            Point::new(-FRAME_MARGIN, -FRAME_MARGIN),
            Size::new(
                lamp.size.width + 2.0 * FRAME_MARGIN,
                lamp.size.height + 2.0 * FRAME_MARGIN,
            ),
        );
        // Finished iced geometry (`canvas::Cache`): meshes on the GPU side, or a list of shapes
        // for tiny-skia; drawn without rebuilding.
        slots[last]
            .1
            .draw_with_bounds(renderer, bounds, |frame: &mut Frame| {
                BUILT.with(|built| built.set(built.get() + 1));
                paint(frame, lamp, look, key.flash);
            })
    })
}

thread_local! {
    /// Fitted halo shadows, by lamp size, blur, spread and strength.
    static HALOS: RefCell<HashMap<[u32; 5], (f32, f32)>> = RefCell::new(HashMap::new());
}

/// The iced shadow for a halo (`box-shadow: 0 0 blur -inset`): strength and blur `b` of the shadow
/// of the shape "lamp shrunk by `inset`".
///
/// The target is the Gaussian of a blurred rectangle: the browser's sigma = 0.577 * blur + 0.5 (as
/// Skia computes it; with sigma = blur / 2 the halo came out half as strong and narrower). The blur
/// of a small shape is the product of the blurs along x and y; the mean at the middles of the sides
/// is taken. The iced shadow is `1 - smoothstep(-b, b, d)`; `b` and the strength are fitted over
/// 25 points from the lamp edge to 3 sigma. The fit is cached: per frame it is a table lookup.
pub fn fit_halo(size: Size, blur: f32, inset: f32, a: f32) -> (f32, f32) {
    // Size is rounded to a whole pixel: a halo does not show the fraction, and blocks under smooth
    // zooming change size every frame, so without rounding every frame would be a new fit.
    let size = Size::new(size.width.round(), size.height.round());
    let key = [size.width, size.height, blur, inset, a].map(f32::to_bits);
    if let Some(found) = HALOS.with(|halos| halos.borrow().get(&key).copied()) {
        return found;
    }
    let sigma = 0.577_35 * blur + 0.5;
    let along = |x: f32, h: f32| phi((x + h) / sigma) - phi((x - h) / sigma);
    let (lx, ly) = (size.width / 2.0, size.height / 2.0);
    let (hx, hy) = (lx - inset, ly - inset);
    let model = |d: f32| {
        a * 0.5 * (along(lx + d, hx) * along(0.0, hy) + along(0.0, hx) * along(ly + d, hy))
    };
    let samples: Vec<(f32, f32)> = (0..25)
        .map(|i| {
            let d = 3.0 * sigma * i as f32 / 24.0;
            (d, model(d))
        })
        .collect();
    let smooth = |d: f32, b: f32| {
        let x = ((d + b) / (2.0 * b)).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let mut best = (0.0, sigma, f32::INFINITY);
    for k in 0..64 {
        let b = sigma * (0.5 + 0.1 * k as f32);
        let edge = (1.0 - smooth(inset, b)).max(1e-3);
        let strength = (samples[0].1 / edge).min(1.0);
        let error: f32 = samples
            .iter()
            .map(|&(d, want)| (strength * (1.0 - smooth(d + inset, b)) - want).powi(2))
            .sum();
        if error < best.2 {
            best = (strength, b, error);
        }
    }
    let found = (best.0, best.1);
    HALOS.with(|halos| {
        let mut halos = halos.borrow_mut();
        // Halos of blocks on a canvas depend on each block's size and strength step, so the table is
        // larger than buttons alone would need.
        if halos.len() >= 4096 {
            halos.clear();
        }
        halos.insert(key, found);
    });
    found
}

/// Share of a quiet dot without light: a switched-off lamp has quiet text at half strength.
pub(crate) const UNLIT: f32 = 0.5;

/// Colour of a switched-off dot made from the ink `ink`: same shape, no light, half strength.
pub fn unlit(ink: Color) -> Color {
    alpha(ink, UNLIT)
}

/// The colour with opacity `a`.
#[doc(alias("opacity", "transparent"))]
pub fn alpha(colour: Color, a: f32) -> Color {
    Color {
        a: a.clamp(0.0, 1.0),
        ..colour
    }
}

/// The colour of what takes no press (`opacity-45`): its own opacity times 0.45. One measure for
/// every part; to fade by another share — [`crate::motion::fade`].
pub fn faded(colour: Color) -> Color {
    Color {
        a: colour.a * 0.45,
        ..colour
    }
}

/// Flash: all lamp colours `by` times brighter (`filter: brightness`).
pub fn brighter(colour: Color, by: f32) -> Color {
    Color {
        r: (colour.r * by).min(1.0),
        g: (colour.g * by).min(1.0),
        b: (colour.b * by).min(1.0),
        a: colour.a,
    }
}

/// Draws the lamp into `frame` (the origin is the top left corner of the lamp).
fn paint(frame: &mut Frame, lamp: &LampPaint, look: &Look, flash: u8) {
    let m = &look.materials;
    let Tone {
        gk,
        by,
        radius,
        glow,
        ring,
    } = tone_of(lamp, look, flash);
    let tone = |colour: Color| brighter(colour, by);
    let hair = Shape::hairline(look.choice.scale);
    let size = lamp.size;

    // Outline outside (halo and shadow below are in `shadows`, under the canvas): 1 px; on the
    // current lit step 2 px in the colour of the play line.
    let (outer, width) = if lamp.kind == Kind::Step && lamp.current {
        (m.position, 2.0 * hair)
    } else if lamp.kind == Kind::Signal {
        (glow, 1.5 * hair)
    } else {
        (alpha(glow, ring), hair)
    };
    frame.fill(
        &ring_path(size, radius, width),
        Fill {
            style: canvas::Style::Solid(tone(outer)),
            rule: Rule::EvenOdd,
        },
    );

    // Fill and inner light are one radial light over a known opaque background (`radial`): the
    // button backing, the island under a step, the colour gradient of a light-theme step over
    // the island.
    let shape = (size, radius);
    match lamp.kind {
        // Silent step: an even gradient from `step[0]` to `step[1]`, no light.
        Kind::Rest => frame.fill(
            &polygon(&rounded_polygon(Rectangle::with_size(size), radius)),
            canvas::gradient::Linear::new(Point::ORIGIN, Point::new(0.0, size.height))
                .add_stop(0.0, tone(m.cell[0]))
                .add_stop(1.0, tone(m.cell[1])),
        ),
        Kind::On => radial(
            frame,
            shape,
            Base::Solid(tone(m.on)),
            Light {
                at: Point::new(0.5, 0.7),
                stop: 0.75,
                colour: tone(glow),
                alphas: (0.24 * gk, 0.05 * gk),
            },
        ),
        // A button lit in a tone is filled with the tone itself in every theme: it is on at Glow 0
        // too, and white words read on it (4.6-5.1 : 1 on the selection blue and the attention
        // orange; a highlight inside would take that away). Its light is the halo around, by Glow.
        Kind::Signal => radial(
            frame,
            shape,
            Base::Solid(tone(glow)),
            Light {
                at: Point::new(0.5, 0.3),
                stop: 0.62,
                colour: tone(glow),
                alphas: (0.0, 0.0),
            },
        ),
        Kind::Playing => radial(
            frame,
            shape,
            Base::Solid(tone(m.live_fill)),
            Light {
                at: Point::new(0.5, 0.7),
                stop: 0.8,
                colour: tone(glow),
                alphas: (0.35 + 0.3 * gk, 0.35),
            },
        ),
        // A lit step with a sheen of its own (white on a light palette): a coloured fill with the
        // highlight on top. The fill alphas .57 → .78 were chosen to match the reference shot,
        // which lies under a dimming layer of .88. The test
        // `the_light_step_matches_the_reference_shot` accounts for that layer.
        Kind::Step => match look.step_sheen {
            Some(sheen) => radial(
                frame,
                shape,
                Base::Vertical(
                    mix(m.raise, tone(glow), 0.57),
                    mix(m.raise, tone(glow), 0.78),
                ),
                Light {
                    at: Point::new(0.5, 0.3),
                    stop: 0.62,
                    colour: tone(sheen),
                    alphas: (0.4, 0.0),
                },
            ),
            // Without one, the tone's own light on the island: the step backing is transparent,
            // the island lies under it.
            None => radial(
                frame,
                shape,
                Base::Solid(m.raise),
                Light {
                    at: Point::new(0.5, 0.65),
                    stop: 0.7,
                    colour: tone(glow),
                    alphas: (0.95, 0.6),
                },
            ),
        },
    }

    // Light cut at the top inside; on the current silent step a ring in the colour of the play line
    // is drawn inside instead.
    let lip = match lamp.kind {
        Kind::Rest if lamp.current => {
            frame.fill(
                &inner_ring_path(size, radius, 1.5 * hair),
                Fill {
                    style: canvas::Style::Solid(tone(m.position)),
                    rule: Rule::EvenOdd,
                },
            );
            None
        }
        Kind::Rest => Some(m.tray_lip),
        Kind::Step if lamp.current => Some(alpha(Color::WHITE, 0.6)),
        Kind::Step => Some(alpha(Color::WHITE, 0.45)),
        _ => Some(m.lip),
    };
    if let Some(lip) = lip {
        frame.fill(&lip_path(size, radius, hair), tone(lip));
    }

    // The icon and its glow, in a second pass.
    if let Some(glyph) = lamp.icon {
        let place = Rectangle::new(
            Point::new((size.width - ICON) / 2.0, (size.height - ICON) / 2.0),
            Size::new(ICON, ICON),
        );
        let outline = icons::outline(glyph, place);
        if gk > 0.0 {
            icon_glow(frame, &outline, 2.0 * gk, tone(alpha(glow, 0.85 * gk)));
        }
        let ink = match lamp.kind {
            Kind::Playing => Color::WHITE,
            // Text-coloured icon on a lit button; the red record dot is a graphic of its own colour.
            Kind::On => icon_ink(look, lamp, glow, gk),
            // The tone fills the key: a white icon where it reads on the fill — a graphic, 3 : 1
            // (the record dot stays white on the red fill).
            Kind::Signal => signal_ink(look, glow),
            _ => lamp.ink.unwrap_or(m.t1),
        };
        if let Some(fill) = &outline.fill {
            frame.fill(fill, tone(ink));
        }
        if let Some(line) = &outline.line {
            frame.stroke(line, icons::line_stroke(tone(ink), outline.width));
        }
    }
}

/// Opacity shares of nested rings: `targets` is the strength in each band from the outer to the
/// inner one (not decreasing inwards). Ring `k` lies on top of all outer ones, so its share is the
/// one that raises the accumulated value to `targets[k]`: `1 − (1 − T_k) / (1 − T_{k−1})`.
pub fn ladder(targets: &[f32]) -> Vec<f32> {
    let mut before = 0.0_f32;
    targets
        .iter()
        .map(|&target| {
            let target = target.clamp(0.0, 0.999);
            let share = if target <= before {
                0.0
            } else {
                1.0 - (1.0 - target) / (1.0 - before)
            };
            before = before.max(target);
            share
        })
        .collect()
}

/// Smallest strength share per ring. The frame is 8 bit: the renderer rounds a ring weaker than
/// about 1/64 (4 steps of 255), wgpu to zero and tiny-skia with a hue shift, so light made of 32
/// such rings would vanish or turn grey. Hence only as many rings as keep each at least this
/// strong, but no more than [`RINGS`].
const MIN_SHARE: f32 = 1.0 / 64.0;

/// How many rings for a strength difference of `span`.
fn rings_for(span: f32) -> usize {
    ((span / MIN_SHARE).ceil() as usize).clamp(4, RINGS)
}

/// Edges of the rings of a soft light with strength `falloff(d)` (decreasing with distance `d`)
/// from `far` to `near`, and the strength in each band. Rings are spaced not by equal pixels but by
/// equal shares of strength: they are denser where the light is steeper, and neighbouring bands
/// differ by 1/32 of the whole strength everywhere, so there are no steps even at Glow 200 %, when
/// the light reaches 40 px.
fn bands(falloff: impl Fn(f32) -> f32, near: f32, far: f32) -> (Vec<f32>, Vec<f32>) {
    let (low, high) = (falloff(far), falloff(near));
    let rings = rings_for(high - low);
    let levels: Vec<f32> = (0..=rings)
        .map(|k| low + (high - low) * k as f32 / rings as f32)
        .collect();
    let edges = levels
        .iter()
        .enumerate()
        .map(|(k, &level)| match k {
            0 => far,
            k if k == rings => near,
            _ => {
                // Where the strength equals `level`: bisection, `falloff` is monotonic.
                let (mut inside, mut outside) = (near, far);
                for _ in 0..32 {
                    let mid = (inside + outside) / 2.0;
                    if falloff(mid) > level {
                        inside = mid;
                    } else {
                        outside = mid;
                    }
                }
                (inside + outside) / 2.0
            }
        })
        .collect();
    let targets = levels
        .windows(2)
        .map(|pair| (pair[0] + pair[1]) / 2.0)
        .collect();
    (edges, targets)
}

/// Opaque background under a radial light: flat, or a top to bottom gradient.
#[derive(Clone, Copy)]
enum Base {
    Solid(Color),
    Vertical(Color, Color),
}

/// Radial light (`radial-gradient(circle at …, c0, c1 stop)`): centre `at` in fractions of the
/// lamp, radius up to the far corner, strength from `alphas.0` at the centre to `alphas.1` at the
/// fraction `stop` of the radius and flat beyond.
#[derive(Clone, Copy)]
struct Light {
    at: Point,
    stop: f32,
    colour: Color,
    alphas: (f32, f32),
}

/// Opaque mix of `base` and `over` with share `t`.
fn mix(base: Color, over: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0) * over.a;
    let base = Color { a: 1.0, ..base };
    Color {
        r: base.r + (over.r - base.r) * t,
        g: base.g + (over.g - base.g) * t,
        b: base.b + (over.b - base.b) * t,
        a: 1.0,
    }
}

/// Fill of a lamp with a radial light over the opaque background `base`.
///
/// Nested circles clipped to the lamp (Sutherland-Hodgman), each drawn with its final opaque
/// colour: the background already mixed with the light of its band's strength. A pixel takes the
/// colour of the innermost circle, one blend without accumulated rounding: with a translucent ring
/// ladder tiny-skia lost about 0.4 of a level per ring, and the white highlight of a light-theme
/// step came out half as strong as intended. There are [`RINGS`] rings: neighbouring bands differ
/// by 1/32 of the range, so there are no steps.
fn radial(frame: &mut Frame, (size, radius): (Size, f32), base: Base, light: Light) {
    let centre = Point::new(size.width * light.at.x, size.height * light.at.y);
    let far = [0.0, size.width]
        .into_iter()
        .flat_map(|x| [0.0, size.height].map(|y| centre.distance(Point::new(x, y))))
        .fold(0.0_f32, f32::max);
    let end = (far * light.stop).max(0.01);
    let (inner, outer) = light.alphas;
    let shape = rounded_polygon(Rectangle::with_size(size), radius);
    let paint = |frame: &mut Frame, points: &[Point], strength: f32| {
        let path = polygon(points);
        match base {
            Base::Solid(colour) => frame.fill(&path, mix(colour, light.colour, strength)),
            Base::Vertical(top, bottom) => frame.fill(
                &path,
                canvas::gradient::Linear::new(Point::ORIGIN, Point::new(0.0, size.height))
                    .add_stop(0.0, mix(top, light.colour, strength))
                    .add_stop(1.0, mix(bottom, light.colour, strength)),
            ),
        }
    };
    // The flat part beyond the end of the gradient: the whole lamp.
    paint(frame, &shape, outer);
    for i in 0..RINGS {
        let r = end * (1.0 - i as f32 / RINGS as f32);
        let mid = r - end / RINGS as f32 / 2.0;
        let points = clip(&disc(centre, r), &shape);
        if points.len() >= 3 {
            paint(frame, &points, inner + (outer - inner) * mid / end);
        }
    }
}

/// A circle of radius `r` around `centre`, clipped to the rounded shape of a button `size` /
/// `radius` (the press ripple): the circle does not stick out past the rounded corners, like
/// `overflow: hidden`.
pub fn disc_in(size: Size, radius: f32, centre: Point, r: f32) -> Option<Path> {
    let shape = rounded_polygon(Rectangle::with_size(size), radius);
    let points = clip(&disc(centre, r), &shape);
    (points.len() >= 3).then(|| polygon(&points))
}

/// [`disc_in`] for an ellipse of the half axes `reach`: light that lies along a wide part.
pub fn ellipse_in(size: Size, radius: f32, centre: Point, reach: Size) -> Option<Path> {
    let shape = rounded_polygon(Rectangle::with_size(size), radius);
    let points = clip(&ellipse(centre, reach), &shape);
    (points.len() >= 3).then(|| polygon(&points))
}

fn disc(centre: Point, r: f32) -> Vec<Point> {
    ellipse(centre, Size::new(r, r))
}

fn ellipse(centre: Point, reach: Size) -> Vec<Point> {
    const SEGMENTS: usize = 64;
    (0..SEGMENTS)
        .map(|i| {
            let angle = std::f32::consts::TAU * i as f32 / SEGMENTS as f32;
            centre + Vector::new(reach.width * angle.cos(), reach.height * angle.sin())
        })
        .collect()
}

/// Glow of an icon (`drop-shadow(0 0 2σ)`): the same lines and fills in a second pass, each ring
/// wider and more transparent.
///
/// A ring is not a wide stroke but one fill (NonZero rule) of "capsules" along every segment of a
/// line plus the fills themselves: on the GPU, overlapping parts of a wide stroke (two arrows
/// close together) would blend twice, while a union by filling looks the same in wgpu and
/// tiny-skia.
pub(super) fn icon_glow(frame: &mut Frame, outline: &icons::Outline, sigma: f32, colour: Color) {
    let line = outline.width;
    let far = 3.0 * sigma;
    // Share of the blurred icon at `d` beyond its edge: for a line of width `line` a blurred band
    // (distance from the middle `line / 2 + d`), for a fill its edge.
    let profile = |d: f32| {
        if outline.lines.is_empty() {
            phi(-d / sigma)
        } else {
            let r = line / 2.0 + d;
            phi((r + line / 2.0) / sigma) - phi((r - line / 2.0) / sigma)
        }
    };
    let (edges, targets) = bands(|d| colour.a * profile(d), 0.0, far);
    for (reach, share) in edges.iter().copied().zip(ladder(&targets)) {
        if share <= 0.0 || reach <= 0.0 {
            continue;
        }
        let mut path = Builder::new();
        for poly in &outline.lines {
            capsules(&mut path, poly, line / 2.0 + reach);
        }
        for poly in &outline.fills {
            add_polygon(&mut path, &oriented(poly.points.clone()));
            capsules(&mut path, poly, reach);
        }
        frame.fill(
            &path.build(),
            Fill {
                style: canvas::Style::Solid(alpha(colour, share)),
                rule: Rule::NonZero,
            },
        );
    }
}

/// A polygon wound one way (signed area > 0): with NonZero such shapes add up instead of cutting
/// holes in each other.
fn oriented(mut points: Vec<Point>) -> Vec<Point> {
    let area: f32 = points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum();
    if area < 0.0 {
        points.reverse();
    }
    points
}

/// Capsules of radius `r` along every segment of a polyline (a circle at a single point).
fn capsules(path: &mut Builder, poly: &icons::Polyline, r: f32) {
    const HALF: usize = 8;
    let points = &poly.points;
    let mut pairs: Vec<(Point, Point)> = points.windows(2).map(|w| (w[0], w[1])).collect();
    if poly.closed && points.len() > 2 {
        pairs.push((points[points.len() - 1], points[0]));
    }
    if pairs.is_empty()
        && let Some(&p) = points.first()
    {
        pairs.push((p, p));
    }
    for (p, q) in pairs {
        let (dx, dy) = (q.x - p.x, q.y - p.y);
        let angle = if dx.abs() + dy.abs() < 1e-6 {
            0.0
        } else {
            dy.atan2(dx)
        };
        let mut cap = Vec::with_capacity(2 * (HALF + 1));
        for (centre, from) in [
            (q, angle - std::f32::consts::FRAC_PI_2),
            (p, angle + std::f32::consts::FRAC_PI_2),
        ] {
            for i in 0..=HALF {
                let a = from + std::f32::consts::PI * i as f32 / HALF as f32;
                cap.push(centre + Vector::new(r * a.cos(), r * a.sin()));
            }
        }
        add_polygon(path, &oriented(cap));
    }
}

/// Outline outside, `width` thick.
fn ring_path(size: Size, radius: f32, width: f32) -> Path {
    let lamp = Rectangle::with_size(size);
    let mut path = Builder::new();
    rounded_into(&mut path, lamp.expand(width), radius + width);
    rounded_into(&mut path, lamp, radius);
    path.build()
}

/// Light cut at the top (`inset 0 1px 0`): the upper half of the lamp edge minus the same shifted
/// down by `width`.
pub fn lip_path(size: Size, radius: f32, width: f32) -> Path {
    let all = rounded_polygon(Rectangle::with_size(size), radius);
    let half = size.height / 2.0;
    // The polygon runs clockwise from the bottom left corner: the upper half is the points above
    // the middle, in order from left to right over the top.
    let mut top: Vec<Point> = Vec::new();
    let start = all
        .iter()
        .position(|p| p.y < half && p.x <= radius + 0.01)
        .unwrap_or(0);
    for i in 0..all.len() {
        let p = all[(start + i) % all.len()];
        if p.y < half {
            top.push(p);
        } else if !top.is_empty() {
            break;
        }
    }
    let mut band = top.clone();
    band.extend(
        top.iter()
            .rev()
            .map(|p| Point::new(p.x, (p.y + width).min(half))),
    );
    polygon(&band)
}

/// Intersection of the polygon `subject` with the convex `clip` (Sutherland-Hodgman).
fn clip(subject: &[Point], window: &[Point]) -> Vec<Point> {
    // Winding sign of the window: the inner side of an edge is the side of the centre.
    let area: f32 = window
        .iter()
        .zip(window.iter().cycle().skip(1))
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum();
    let side = |a: Point, b: Point, p: Point| {
        ((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)) * area.signum()
    };
    let mut out = subject.to_vec();
    for (&a, &b) in window.iter().zip(window.iter().cycle().skip(1)) {
        if (b.x - a.x).abs() < 1e-6 && (b.y - a.y).abs() < 1e-6 {
            continue;
        }
        let input = std::mem::take(&mut out);
        let Some(&last) = input.last() else {
            break;
        };
        let mut prev = last;
        for &cur in &input {
            let (sp, sc) = (side(a, b, prev), side(a, b, cur));
            if sc >= 0.0 {
                if sp < 0.0 {
                    out.push(cross(prev, cur, sp, sc));
                }
                out.push(cur);
            } else if sp >= 0.0 {
                out.push(cross(prev, cur, sp, sc));
            }
            prev = cur;
        }
    }
    out
}

fn cross(p: Point, q: Point, sp: f32, sq: f32) -> Point {
    let t = sp / (sp - sq);
    Point::new(p.x + (q.x - p.x) * t, p.y + (q.y - p.y) * t)
}

/// Tests: how many times geometry was built.
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn built() -> usize {
    BUILT.with(Cell::get)
}

/// Outline inside, `width` thick (`inset 0 0 0 width`).
fn inner_ring_path(size: Size, radius: f32, width: f32) -> Path {
    let lamp = Rectangle::with_size(size);
    let mut path = Builder::new();
    rounded_into(&mut path, lamp, radius);
    rounded_into(&mut path, lamp.shrink(width), (radius - width).max(0.0));
    path.build()
}

/// Tests: how many halos have been fitted (`fit_halo`).
#[cfg(test)]
pub fn halos() -> usize {
    HALOS.with(|halos| halos.borrow().len())
}

/// Share of the icon glow (`icon_glow`, 0.85 x Glow) under the core of a stroke: the blur puts
/// about a quarter of its strength under a letter (measured: `#515c67` becomes `#657581`).
const HALO_UNDER_STROKE: f32 = 0.25;

/// Light in the middle of a lit button (`radial` of `Kind::On`, `Light::alphas.0`).
fn centre_light(gk: f32) -> f32 {
    0.24 * gk
}

/// Icon of a lit button: the ink is fitted to the ground of a lit button (`Shows::Lamp`: the `on`
/// backing, the press circle on it, the inner light) and to the icon's own glow under the stroke. A
/// colour that already passes stays exactly; where `t1` is too weak on the light, it is lightened
/// to 4.5 : 1.
fn icon_ink(look: &Look, lamp: &LampPaint, glow: Color, gk: f32) -> Color {
    use crate::state::{self, Shows, Spot};
    let m = &look.materials;
    let want = lamp.ink.unwrap_or(m.t1);
    // The model goes no higher than Glow 100, so the icon does not flip to dark at Glow 200.
    let gk = gk.min(1.0);
    let mut grounds = state::grounds(look, Shows::Lamp, &Spot::On.rests(look));
    let halo = state::over(
        alpha(glow, HALO_UNDER_STROKE * 0.85 * gk),
        lit_on(look, m.on),
    );
    grounds.push(halo);
    crate::ink::fit(want, grounds.as_slice(), crate::ink::TEXT_MIN)
}

#[cfg(test)]
mod signal_tests {
    use super::*;
    use crate::state::Tone;
    use crate::testing::{self as kit, Choice, Theme};

    /// The icon on a key filled with its tone: white where it reads as a graphic, else dark ink
    /// that reads as text — never a grey at the threshold, which reads as "off".
    #[test]
    fn the_icon_on_a_tone_reads_as_on() {
        for theme in Theme::EVERY {
            kit::update(|c| {
                *c = Choice {
                    theme,
                    ..Choice::default()
                }
            });
            look::with(|look| {
                for tone in [Tone::Accent, Tone::Warning, Tone::Danger] {
                    let colour = tone.colour(look).expect("a tone of its own");
                    let ink = signal_ink(look, colour);
                    for fill in signal_on(look, look.materials.on, colour) {
                        let ratio = crate::ink::contrast(ink, fill);
                        let floor = if ink == Color::WHITE {
                            crate::ink::GRAPHIC_MIN
                        } else {
                            crate::ink::TEXT_MIN
                        };
                        assert!(ratio >= floor - 0.005, "{theme:?} {tone:?}: {ratio:.2}");
                    }
                }
            });
        }
        kit::update(|c| *c = Choice::default());
    }

    /// A lit step: a sheen of its own on a light palette, the tone's own light on a dark one.
    #[test]
    fn a_lit_step_has_a_sheen_only_on_a_light_palette() {
        for (theme, sheen) in [(Theme::Light, true), (Theme::Dark, false)] {
            kit::update(|c| {
                *c = Choice {
                    theme,
                    ..Choice::default()
                }
            });
            assert_eq!(
                look::with(|look| look.step_sheen.is_some()),
                sheen,
                "{theme:?}"
            );
        }
        kit::update(|c| *c = Choice::default());
    }
}
