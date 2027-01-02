//! Surface: the one kit part for everything that lies on a window as a plate with
//! rounded corners: window panels (glass islands), windows over the window
//! (settings, questions, command palette, export), menus, tooltips and the
//! catalog island.
//!
//! Shape, corners, border, shadow and theme colors live only here. Corners come
//! out by construction, not by a mask: the content is laid out and clipped inside
//! a rectangle inscribed in the rounded shape ([`inset`]). Its corners lie inside
//! the arc, so a child (a canvas, a tab strip, a scrollbar) cannot draw anything
//! outside the shape or over a corner. Masking corners with a ring of the backdrop
//! color does not work: such a ring spills over the gap onto the neighboring
//! panel and, in a light theme, leaves dark lines at the edges.
//!
//! Layers: shadows and outer glow go in a layer under all surfaces (neighbors
//! cover them), fill and content in the surface's own layer, border, highlight
//! and dimming in a layer above the content; everything above the shadow lies
//! inside the shape.

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{self, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::border::Radius;
use iced::{Border, Color, Element, Event, Length, Padding, Rectangle, Size, Vector};
use iced::{mouse, touch};

use crate::layer::{Align, ZIndex};
use crate::light;
use crate::scheme::{self as look, Shape};
use crate::standard::ShadowColor;
use crate::style::{Case, Part, State};
use crate::theme::{self, LightMode};
use lumora_fx::material::{Halo, Panel};
use lumora_fx::slab::Slab;

mod blurred;
pub use blurred::modal_blurred;

/// How far inside the edge of the shape the content lies, at the sides (`x`) and
/// at the top and bottom (`y`). The corner `(x, y)` of the content rectangle lies
/// inside the arc of radius `radius`, so content never leaves the shape, and the
/// kit border (inside the shape) is drawn over it. Along straight edges content
/// does not go under the border (`x`, `y` >= `ring`). The top and bottom inset is
/// smaller (a quarter of the radius): panel height is more precious than width,
/// editor rows are counted in it. Whole points, so the edge does not blur.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inset {
    /// Inset from the left and right edges.
    pub x: f32,
    /// Inset from the top and bottom edges.
    pub y: f32,
}

/// The content inset for a corner `radius` and border width `ring`.
pub fn inset(radius: f32, ring: f32) -> Inset {
    inset_at(radius, ring, (radius / 4.0).ceil())
}

/// The inset where content lies right under the border at the top and bottom
/// (window panels, where height is tight); the sides then get more.
pub(crate) fn inset_tight(radius: f32, ring: f32) -> Inset {
    inset_at(radius, ring, 0.0)
}

fn inset_at(radius: f32, ring: f32, y: f32) -> Inset {
    let radius = radius.max(0.0);
    let ring = ring.ceil();
    let y = y.max(ring);
    let rise = (radius - y).max(0.0);
    let x = (radius - (radius * radius - rise * rise).max(0.0).sqrt())
        .ceil()
        .max(ring);
    Inset { x, y }
}

/// An outer shadow or glow: downward offset, blur, color.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Drop {
    /// How far down it is shifted.
    pub offset: f32,
    /// Blur radius.
    pub blur: f32,
    /// Shadow or glow color.
    pub color: Color,
}

/// Everything that tells one surface from another: the kit decides, not the screen.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Skin {
    /// Corner radii of the shape.
    pub radius: Radius,
    /// Fill color of the shape.
    pub fill: Color,
    /// The border inside the shape.
    pub edge: Color,
    /// Border width, logical points.
    pub ring: f32,
    /// Text color for the content; `None` leaves it as it was.
    pub text: Option<Color>,
    /// Outer shadows and glow, bottom to top.
    pub drops: Vec<Drop>,
    /// No GPU: blur is a stack of flat layers.
    pub cheap: bool,
    /// A line of light all round the shape, over its edge and with no room of its own: the edge of a
    /// panel over a floor of light (`light::world`). Transparent — there is none.
    pub rim: Color,
    /// Highlight along the top straight edge.
    pub top: Color,
    /// Light inward from the border (active panel only): neon strength and Glow.
    pub glow_in: Option<(f32, u16)>,
    /// Dimming: the share of the `veil` layer on top.
    pub dim: f32,
    /// Color of the dimming layer (black; in a light theme, the window color).
    pub veil: Color,
    /// Content lies right under the border at the top and bottom (`inset_tight`).
    pub tight: bool,
    /// The content has corners of its own that nest in the shape's (keys in a tray): it keeps off
    /// the border only, not off the curve.
    pub nested: bool,
    /// The material surface: slanted light and texture (tile), the material's numbers.
    pub panel: Panel,
    /// Cut from the sheet of the window ([`crate::cast`]), with this light and edge of its own;
    /// `None` — a plate of the colour `fill`. While there is no sheet yet it is `fill` under the
    /// same light.
    pub plate: Option<Slab>,
    /// A cold halo, outside only (active panel with a material halo): color and
    /// strength at the edge and ring counts; `None` means no halo.
    pub halo: Option<(Color, Halo)>,
    /// The height the surface lies at (`kit::layer::ZIndex`): a raised surface paints its
    /// shadow in its own frame (shape and ink overflow), a floating one paints in its own layer
    /// over the window.
    pub level: ZIndex,
}

impl Skin {
    /// The largest corner radius of the skin.
    pub fn largest(&self) -> f32 {
        let r = self.radius;
        r.top_left
            .max(r.top_right)
            .max(r.bottom_right)
            .max(r.bottom_left)
    }

    /// The content inset from the edge of the shape.
    pub fn inset(&self) -> Inset {
        if self.nested {
            Inset {
                x: self.ring.ceil(),
                y: self.ring.ceil(),
            }
        } else if self.tight {
            inset_tight(self.largest(), self.ring)
        } else {
            inset(self.largest(), self.ring)
        }
    }

    /// The ink overflow of the drops (`lumora_fx::shadow::outsets`): how far the shadow
    /// reaches past the shape on each side. Light (the halo of an active panel) is not counted: as
    /// in CSS, light spills onto the neighbours.
    pub fn room(&self) -> lumora_fx::shadow::Outsets {
        let layers: Vec<lumora_fx::shadow::Shadow> = self
            .drops
            .iter()
            .map(|drop| {
                lumora_fx::shadow::Shadow::drop(0.0, drop.offset, drop.blur, 0.0, drop.color)
            })
            .collect();
        lumora_fx::shadow::outsets(&layers)
    }

    fn plain(
        radius: impl Into<Radius>,
        fill: Color,
        edge: Color,
        drops: Vec<Drop>,
        level: ZIndex,
    ) -> Self {
        Self {
            radius: radius.into(),
            fill,
            edge,
            // A line of one point is whole device pixels, as a browser draws a 1px border.
            ring: look::with(|look| Shape::hairline(look.choice.scale)),
            text: Some(theme::text()),
            drops,
            cheap: false,
            top: Color::TRANSPARENT,
            glow_in: None,
            rim: Color::TRANSPARENT,
            dim: 0.0,
            veil: Color::BLACK,
            tight: false,
            nested: false,
            // Material is for panels only (`Paint::skin`): nested and floating ones
            // (islands, menus, tooltips) do not repeat it, or the tile is laid anew
            // and reads as a lighter cell with a seam.
            panel: Panel::SMOOTH,
            plate: None,
            halo: None,
            level,
        }
    }
}

fn black(a: f32) -> Color {
    Color {
        a: a * theme::shade(),
        ..Color::BLACK
    }
}

/// The content inset of a window over the window from the edge of the shape.
pub(crate) fn dialog_inset() -> Inset {
    inset(crate::standard::DIALOG.live_r(), 1.0)
}

/// The content inset of a window panel from the edge of the shape.
pub fn panel_inset() -> Inset {
    inset(crate::standard::PANEL.live_r(), 1.0)
}

/// How far from the edge of a plate the things on it lie: a screen sunk into it, the cards of a
/// panel. One number, so their edges stand in one line all over the window.
pub fn plate_pad() -> f32 {
    crate::standard::live::plate_pad()
}

/// The padding of what holds a screen in a panel: [`plate_pad`] from the plate's edge at the sides
/// and at the bottom, less what the panel itself keeps ([`panel_inset`]); nothing at the top, where
/// the screen starts right under the header.
pub fn screen_inset() -> Padding {
    let (pad, inset) = (plate_pad(), panel_inset());
    let side = (pad - inset.x).max(0.0);
    Padding {
        top: 0.0,
        right: side,
        bottom: (pad - inset.y).max(0.0),
        left: side,
    }
}

/// The corner of what lies [`plate_pad`] inside a plate, a screen, a list or a card: the plate's
/// corner less that padding, so the band between them is as wide in the corner as at the sides.
pub fn screen_radius() -> f32 {
    (crate::standard::Radius::Panel.live() - plate_pad()).max(crate::standard::Radius::Mark.live())
}

/// The gap between two screens of one plate: as between two plates.
pub fn screen_gap() -> f32 {
    crate::standard::live::screen_gap()
}

/// A screen sunk into a plate: `content` on the ground of a work area, corners [`screen_radius`],
/// in the colours of [`look::Place::Well`]. As large as its content asks. A canvas that fills it
/// draws what reaches a corner with [`crate::canvas::fill_on_screen`]: nothing is laid over the
/// corners.
pub fn screen<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    look::lying(
        look::Place::Well,
        screen_radius(),
        iced::widget::container(content).style(|_| iced::widget::container::Style {
            text_color: Some(theme::text()),
            background: Some(crate::cast::laid(theme::workspace()).into()),
            border: iced::border::rounded(screen_radius()),
            ..iced::widget::container::Style::default()
        }),
    )
}

/// The tab row of a window panel: a header of 24 plus the 4 of the panel's inset at the top
/// ([`panel_inset`]), so the 24 high header keys fit in it completely.
pub const TABS_H: f32 = crate::standard::ROW_CONTROL + crate::standard::scale::SPACE_1;

/// Tab strip height inside a window panel: [`TABS_H`] without the shape
/// inset at the top, so tabs sit as far from the panel edge as the height says.
pub fn strip_h() -> f32 {
    TABS_H - panel_inset().y
}

/// The bottom panel of 0.1 when it is closed: its strip of 22 and the panel's inset at the top and bottom.
#[deprecated(since = "0.2.0", note = "`risen` over a `status_line`")]
pub const DOCK_H: f32 = TABS_H + crate::standard::scale::SPACE_0_5;

/// The strip of tabs of that panel, without its inset.
#[deprecated(since = "0.2.0", note = "`risen` over a `status_line`")]
pub fn dock_strip_h() -> f32 {
    #[allow(deprecated)]
    let whole = DOCK_H;
    whole - 2.0 * panel_inset().y
}

/// The content inset of a menu from the edge of the shape.
pub(crate) fn menu_inset() -> Inset {
    inset(crate::standard::MENU.live_r(), 1.0)
}

/// `skin` as a plate of the material of the window: cut from its sheet, with the light and the
/// edge the material gives a plate instead of the slanted light and the outline of a plain one.
fn cut(skin: Skin) -> Skin {
    let Some(cast) = look::with(|look| look.palette.cast) else {
        return skin;
    };
    Skin {
        plate: look::with(|look| look.sheet()).map(|cast| cast.plate),
        fill: crate::cast::tone(cast.slab.tone),
        panel: Panel::SMOOTH,
        edge: Color::TRANSPARENT,
        top: Color::TRANSPARENT,
        ..skin
    }
}

/// A window over the window: settings, question, palette, export, about.
pub fn dialog_skin() -> Skin {
    cut(dialog_plain())
}

/// The same before it is cut from the material of the window.
fn dialog_plain() -> Skin {
    Skin::plain(
        crate::standard::DIALOG.live_r(),
        theme::panel(),
        theme::dialog_edge(),
        drops("2xl"),
        ZIndex::Window,
    )
}

/// A window that floats over the panels and is moved by hand ([`float`](super::float)): the plate of a
/// dialog with a short shadow. A question is answered and gone; this window stands for hours, and a long
/// shadow would keep the words beside it dim all that time.
pub fn float_window_skin() -> Skin {
    Skin {
        drops: drops("float"),
        ..dialog_skin()
    }
}

/// The drops of the shadow token `key` (`shadow-md` is `"md"`, `kit::standard::shadow`): black at
/// the theme's shadow strength or the island shade, as the table names the colour. In the debug
/// build the numbers follow the live token table.
fn drops(key: &str) -> Vec<Drop> {
    crate::standard::shadow(key)
        .iter()
        .filter(|layer| !layer.inset)
        .map(|layer| Drop {
            offset: layer.y,
            blur: layer.blur,
            color: match layer.color {
                ShadowColor::Black(alpha) => black(alpha),
                ShadowColor::IslandShade => look::with(|look| look.materials.island_shade),
                // A surface has no light of its own.
                ShadowColor::Glow(_) => Color::TRANSPARENT,
                ShadowColor::Own(color) => color,
            },
        })
        .collect()
}

/// The outer shadows the style table gives `case` in `state`.
fn shadow_drops(look: &look::Look, case: Case, state: State) -> Vec<Drop> {
    case.drawn(look, state)
        .falls()
        .iter()
        .map(|shadow| Drop {
            offset: shadow.y,
            blur: shadow.blur,
            color: shadow.color,
        })
        .collect()
}

/// A menu. A menu of the menu bar has a square top left corner (it grows from its
/// title, `from_bar`); submenus and context menus are rounded everywhere.
pub fn menu_skin(from_bar: bool) -> Skin {
    menu_skin_from(from_bar.then_some(Align::Start))
}

/// The same for a menu that grows from the edge `from` of its header: the corner at that edge is
/// square. `None` — it grows from a point.
pub(crate) fn menu_skin_from(from: Option<Align>) -> Skin {
    let r = crate::standard::MENU.live_r();
    look::with(|look| {
        let case = Case::from(Part::Menu);
        let rest = State::Rest;
        Skin {
            ring: case.edge_width(look, rest),
            top: case.top(look, rest).unwrap_or(Color::TRANSPARENT),
            panel: Panel::shaded(case.drawn(look, rest).shade()),
            ..Skin::plain(
                Radius {
                    top_left: if from == Some(Align::Start) { 0.0 } else { r },
                    top_right: if from == Some(Align::End) { 0.0 } else { r },
                    bottom_right: r,
                    bottom_left: r,
                },
                case.flat(look, rest),
                case.edge(look, rest).unwrap_or(Color::TRANSPARENT),
                shadow_drops(look, case, rest),
                ZIndex::Menu,
            )
        }
    })
}

/// Tooltip radius.
pub const TIP_RADIUS: f32 = crate::standard::TIP.r();

/// The kit tooltip.
pub fn tip_skin() -> Skin {
    look::with(|look| {
        let m = &look.materials;
        Skin {
            text: Some(m.t1),
            ..Skin::plain(
                crate::standard::TIP.live_r(),
                m.on,
                m.hair_strong,
                drops("sm"),
                ZIndex::Tip,
            )
        }
    })
}

/// The plate of a [toast](super::toast): the ground of a tooltip, which also comes by itself, as large
/// and as high over the page as a menu. In the colour of a panel it would be lost over the panel.
pub(crate) fn toast_skin() -> Skin {
    let tip = tip_skin();
    let (radius, drops) = (crate::standard::MENU.live_r(), menu_skin(false).drops);
    Skin::plain(radius, tip.fill, tip.edge, drops, ZIndex::Tip)
}

/// A floating plate of buttons over a canvas (an action strip): `raise` fill,
/// `hair_strong` ring, a downward shadow of 6 / 18.
/// Unlike a tray (`tray`), it is not sunk but lies above what is under it.
pub fn float_skin() -> Skin {
    look::with(|look| {
        let m = &look.materials;
        Skin::plain(
            crate::standard::Radius::Tray.live(),
            m.raise,
            m.hair_strong,
            drops("sm"),
            ZIndex::Raised,
        )
    })
}

/// The plate of what goes with the hand: a row taken from a list, a head on its way to another
/// place, a piece of a wave. A floating plate ([`float_skin`]) one step lighter (darker in a light
/// theme), as a thing under the mouse: a plate of the panel's own colour is lost over the panel. It
/// is opaque, so the words it passes over do not show through.
pub fn held_skin() -> Skin {
    look::with(|look| {
        let raise = look.materials.raise;
        Skin {
            fill: crate::state::over(
                crate::state::hover_layer(look, &crate::state::Grounds::of(&[raise])),
                raise,
            ),
            ..float_skin()
        }
    })
}

/// A small hover tooltip (status bar, icons, steps): title color, thin border,
/// small corners, no shadow.
pub fn hint_skin() -> Skin {
    Skin::plain(
        crate::standard::LIST_ROW.live_r(),
        theme::title(),
        theme::edge_color(),
        Vec::new(),
        ZIndex::Tip,
    )
}

/// A tooltip `content` with padding `pad` from the edge of the shape (the surface
/// inset is included in the padding).
pub fn note<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    pad: impl Into<iced::Padding>,
) -> Element<'a, M> {
    let skin = hint_skin();
    let d = skin.inset();
    let pad = pad.into();
    let inner = iced::Padding {
        top: (pad.top - d.y).max(0.0),
        right: (pad.right - d.x).max(0.0),
        bottom: (pad.bottom - d.y).max(0.0),
        left: (pad.left - d.x).max(0.0),
    };
    surface(iced::widget::container(content).padding(inner), skin)
}

/// The catalog island: `raise` background, an outline of one screen pixel, a soft
/// downward shadow. Tests that need a clean outline turn `shadow` off.
pub fn island_skin(focused: bool, shadow: bool) -> Skin {
    look::with(|look| {
        let ring = Shape::hairline(look.choice.scale);
        let case = Case::from(Part::Island);
        let state = if focused { State::On } else { State::Rest };
        Skin {
            ring: case.edge_width(look, state),
            text: None,
            panel: Panel::shaded(case.drawn(look, state).shade()),
            ..Skin::plain(
                look.shape.island + ring,
                case.flat(look, state),
                case.edge(look, state).unwrap_or(Color::TRANSPARENT),
                if shadow {
                    shadow_drops(look, case, state)
                } else {
                    Vec::new()
                },
                ZIndex::Raised,
            )
        }
    })
}

/// The settings a window panel's edge is drawn with: light mode, neon,
/// depth, how much darker inactive panels are, glow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct PanelOptions {
    /// How much light there is in the window: overrides Glow and Neon.
    pub light: LightMode,
    /// Neon on the active panel: an accent outline and a glow.
    pub neon: bool,
    /// Depth: the active panel is "closer" (long shadow), the others "further" (short shadow and
    /// dimming).
    pub depth: bool,
    /// How much darker inactive panels are, percent (`recede`).
    pub recede: u8,
    /// Strength of the neon glow, percent of the token values.
    pub glow: u8,
}

impl Default for PanelOptions {
    fn default() -> Self {
        Self {
            light: LightMode::Full,
            neon: true,
            depth: true,
            recede: 12,
            glow: 100,
        }
    }
}

/// The row of the style table a window panel takes with the options `look`.
fn panel_case(look: PanelOptions) -> Case {
    Case::from(if look.depth {
        Part::Panel
    } else {
        Part::PanelFlat
    })
}

/// The border of a window panel active to `focus` (0..1) with the look `look`:
/// everything that depends on `focus` and `look` is here, so that tests can check
/// colors without a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Paint {
    /// The 1 px inner border: from glass to neon (80 % accent).
    pub edge: Color,
    /// Top highlight: fades out on an active panel with neon (neon replaces glass).
    pub top: Color,
    /// Inner halo at the border: accent, opacity share.
    pub glow_in: f32,
    /// Outer glow: accent, opacity share.
    pub glow_out: f32,
    /// The long "closer" shadow (`focusLift`): share.
    pub lift: f32,
    /// The default shadow: `restShadow` (with depth) or `glassOut`.
    pub rest: f32,
    /// Dimming: the share of a `veil` layer over the panel (black; in a light
    /// theme, the window color).
    pub dim: f32,
    /// Color of the dimming layer of the look (`look.veil`).
    pub veil: Color,
    /// Neon strength as a share for `kit::light` (0..1), Glow not yet applied.
    pub neon: f32,
    /// Panel Glow, %.
    pub glow: u16,
    /// Cold outer halo (material halo), opacity share at this Glow.
    pub halo: f32,
}

/// The light of an active panel: inward, outward, and the halo of a material. A halo is the
/// material's own light, outside only (drawn by `draw_halo`). Neon is the light of an outline in the
/// selection color, on both its sides: a panel whose row of the style table has no border when it is
/// on (`ring`) has none, its shadow alone lifts it.
fn ring_light(ring: bool, neon: f32, glow: u16) -> (f32, f32, f32) {
    match look::with(|look| look.material.active.halo) {
        Some(halo) => (0.0, 0.0, light::strength(halo.peak, neon, glow)),
        None if !ring => (0.0, 0.0, 0.0),
        None => (
            light::strength(theme::NEON_IN, neon, glow),
            light::strength(theme::NEON_OUT, neon, glow),
            0.0,
        ),
    }
}

impl Paint {
    /// The border of a panel active to `focus` (0..1) with the look `look`.
    pub fn of(focus: f32, look: impl Into<PanelOptions>) -> Self {
        let look: PanelOptions = look.into();
        // The light level overrides the configured Neon and Glow.
        let PanelOptions { light: level, .. } = look;
        let look = PanelOptions {
            neon: level.neon(look.neon),
            glow: level.glow(look.glow),
            ..look
        };
        let neon = if look.neon { focus } else { 0.0 };
        let depth = if look.depth { focus } else { 0.0 };
        let glow = u16::from(look.glow);
        let case = panel_case(look);
        // An outline or a line one of the two states does not have fades into the other's.
        let between = |rest: Option<Color>, on: Option<Color>| match (rest, on) {
            (Some(rest), Some(on)) => theme::mix(rest, on, neon),
            (Some(rest), None) => rest.scale_alpha(1.0 - neon),
            (None, Some(on)) => on.scale_alpha(neon),
            (None, None) => Color::TRANSPARENT,
        };
        let (edge, top, ring) = look::with(|look| {
            let ring = case.edge(look, State::On);
            (
                between(case.edge(look, State::Rest), ring),
                between(case.top(look, State::Rest), case.top(look, State::On)),
                ring.is_some(),
            )
        });
        let (glow_in, glow_out, halo) = ring_light(ring, neon, glow);
        Self {
            edge,
            top,
            glow_in,
            glow_out,
            halo,
            lift: depth,
            rest: 1.0 - depth,
            dim: if look.depth {
                f32::from(look.recede.min(theme::RECEDE_MAX)) / 100.0 * (1.0 - focus)
            } else {
                0.0
            },
            veil: look::with(|look| look.veil),
            neon,
            glow: u16::from(look.glow),
        }
    }

    /// The window panel surface with this border.
    pub fn skin(&self, look: impl Into<PanelOptions>, cheap: bool) -> Skin {
        let look: PanelOptions = look.into();
        let case = panel_case(look);
        let mut drops = Vec::new();
        for (state, share, most) in [
            (State::Rest, self.rest, usize::MAX),
            // The short shadow lies under the long one; without a GPU it is skipped.
            (State::On, self.lift, if cheap { 1 } else { usize::MAX }),
        ] {
            if share > 0.0 {
                drops.extend(
                    look::with(|look| shadow_drops(look, case, state))
                        .into_iter()
                        .take(most)
                        .map(|drop| Drop {
                            color: drop.color.scale_alpha(share),
                            ..drop
                        }),
                );
            }
        }
        if self.glow_out > 0.0 {
            drops.push(Drop {
                offset: 0.0,
                blur: theme::GLOW_BLUR,
                color: Color {
                    a: self.glow_out,
                    ..theme::accent()
                },
            });
        }
        // The state it is nearer to; its outline and its shadows are already between the two.
        let state = if self.neon.max(self.lift) > 0.5 {
            State::On
        } else {
            State::Rest
        };
        let (fill, ring, beam) = look::with(|look| {
            (
                case.flat(look, state),
                case.edge_width(look, State::Rest),
                case.drawn(look, state).shade(),
            )
        });
        cut(Skin {
            radius: crate::standard::PANEL.live_r().into(),
            fill,
            edge: self.edge,
            ring,
            text: None,
            drops,
            cheap,
            top: self.top,
            rim: look::with(|look| look.colors.rim),
            // Inner light is neon only: glass has no tint of its own.
            glow_in: (self.glow_in > 0.0).then_some((self.neon, self.glow)),
            dim: self.dim,
            veil: self.veil,
            tight: false,
            nested: false,
            // A material with a light of its own keeps it; the others take the table's.
            panel: look::with(|look| Panel::shaded(look.material.panel.shade.or(beam))),
            halo: look::with(|look| {
                look.material.active.halo.map(|halo| {
                    (
                        Color {
                            a: self.halo,
                            ..look.materials.on_glow
                        },
                        halo,
                    )
                })
            }),
            plate: None,
            level: ZIndex::Base,
        })
    }
}

/// A surface around `content` with the look `skin`.
pub fn surface<'a, M: 'a>(content: impl Into<Element<'a, M>>, skin: Skin) -> Element<'a, M> {
    padded(content, skin, Padding::ZERO)
}

/// `content` on one flat colour, with no edge and no light of its own: the ground under a group of
/// panels, words over a picture. `background-color` of CSS; a plate a person sees as a thing is a
/// [`panel`], a [`card`](super::card) or a [`surface`].
pub fn fill<'a, M>(
    content: impl Into<Element<'a, M>>,
    colour: impl Into<Option<Color>>,
) -> Fill<'a, M> {
    Fill {
        content: content.into(),
        colour: colour.into(),
        ink: None,
        radius: 0.0,
    }
}

/// A flat ground; see [`fill`]. Becomes an element with `into()`.
#[must_use]
pub struct Fill<'a, M> {
    content: Element<'a, M>,
    colour: Option<Color>,
    ink: Option<Color>,
    radius: f32,
}

impl<M> Fill<'_, M> {
    /// The colour of the words on it that have none of their own.
    pub fn ink(self, ink: Color) -> Self {
        Self {
            ink: Some(ink),
            ..self
        }
    }

    /// The corners of a control.
    pub fn rounded(self) -> Self {
        Self {
            radius: crate::standard::BUTTON.live_r(),
            ..self
        }
    }
}

impl<'a, M: 'a> From<Fill<'a, M>> for Element<'a, M> {
    fn from(part: Fill<'a, M>) -> Self {
        let (colour, ink, radius) = (part.colour, part.ink, part.radius);
        iced::widget::container(part.content)
            .style(move |_: &iced::Theme| iced::widget::container::Style {
                background: colour.map(iced::Background::Color),
                text_color: ink,
                border: iced::Border {
                    radius: radius.into(),
                    ..iced::Border::default()
                },
                ..iced::widget::container::Style::default()
            })
            .into()
    }
}

/// A surface with a padding as in CSS ([`offsets`]): `p-3` of a sample is `padded(…, 12)`.
pub fn padded<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    skin: Skin,
    pad: impl Into<Padding>,
) -> Element<'a, M> {
    let pad = pad.into();
    #[cfg(feature = "inspect")]
    let spec = crate::inspect::Spec {
        part: "surface",
        padding: pad,
        radius: Some(skin.largest()),
        shadow: skin.room(),
        ..Default::default()
    };
    let raw = Element::new(Surface {
        content: content.into(),
        skin,
        on_press: None,
        pad,
        past: 0.0,
    });
    #[cfg(feature = "inspect")]
    let raw = crate::inspect::described(raw, spec);
    raw
}

/// A window panel: `focus` is how active it is (0..1), `on_press` is the "make me
/// active" message (an active panel has none: an extra message on every click
/// means an extra redraw).
pub fn panel<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    focus: f32,
    look: impl Into<PanelOptions>,
    cheap: bool,
    on_press: Option<M>,
) -> Element<'a, M> {
    let look: PanelOptions = look.into();
    let skin = Paint::of(focus.clamp(0.0, 1.0), look).skin(look, cheap);
    Element::new(Surface {
        content: content.into(),
        skin,
        on_press: said(on_press),
        pad: Padding::ZERO,
        past: 0.0,
    })
}

/// What a press anywhere on a panel says.
fn said<'a, M: Clone + 'a>(message: Option<M>) -> Option<Box<dyn Fn() -> M + 'a>> {
    message.map(|message| -> Box<dyn Fn() -> M + 'a> { Box::new(move || message.clone()) })
}

/// A panel that has risen from the last line of a window: `content` on the ground of the line itself
/// ([`status::strip`](super::status::strip)), with no edge and no gap before it. The tabs in the line
/// ([`StatusLine::tabs`](super::status_line::StatusLine::tabs)) are its foot, so it stands right on it.
/// Only its head is round, as that of the panels is. Its content lies on the desk
/// ([`Place::Desk`](crate::scheme::Place)); plain words take the ink of that place by themselves.
/// `on_press` is as in [`panel`].
///
/// In a window that lies on its scene it is a plate of glass, one with the plates of the line. In a window with
/// a picture around the panels ([`View`](lumora_fx::sheet::View)) it is a plate as they are: its words would
/// lie on the picture.
pub fn risen<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    on_press: Option<M>,
) -> Element<'a, M> {
    let skin = Skin {
        ring: 0.0,
        // Its content keeps off the round head by its own padding.
        nested: true,
        text: Some(crate::scheme::place::text_in(crate::scheme::Place::Desk)),
        ..Skin::plain(
            iced::border::top(crate::standard::PANEL.live_r()),
            theme::activity(),
            Color::TRANSPARENT,
            Vec::new(),
            ZIndex::Base,
        )
    };
    let pictured = look::with(|look| look.sheet()).is_some_and(|cast| cast.desk.view.is_some());
    let skin = if pictured { cut(skin) } else { skin };
    Element::new(Surface {
        content: content.into(),
        skin,
        on_press: said(on_press),
        pad: Padding::ZERO,
        past: crate::light::world::RISEN_FOOT,
    })
}

pub use super::dialog::{Dialog, dialog};

/// The bare window over the window: the plate of a [`dialog`] with any content and no padding.
pub fn window<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    named(content, String::new())
}

/// A bare [`window`] no bigger than `max` outside, its frame included (`max-width` and
/// `max-height` of a `<dialog>`): it keeps its own size in a large program window and shrinks
/// with a small one, its content then fitting itself (a page that scrolls).
pub fn window_within<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    max: iced::Size,
) -> Element<'a, M> {
    let d = dialog_inset();
    window(
        iced::widget::container(content)
            .max_width((max.width - 2.0 * d.x).max(0.0))
            .max_height((max.height - 2.0 * d.y).max(0.0)),
    )
}

fn named<'a, M: 'a>(content: impl Into<Element<'a, M>>, name: String) -> Element<'a, M> {
    dialog_plate(content, dialog_skin(), name)
}

fn dialog_plate<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    skin: Skin,
    name: String,
) -> Element<'a, M> {
    crate::meaning::meant(
        surface(content, skin),
        crate::meaning::Meaning::new(crate::meaning::Role::Dialog, name),
    )
}

/// A window over the window with the standard dialog padding (`DIALOG`, 16) from
/// the edge of the shape and outer width `width`: the surface inset is included
/// in the padding.
pub fn dialog_framed<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    width: Option<f32>,
) -> Element<'a, M> {
    framed(content, crate::standard::DIALOG.live().pad_left, width)
}

/// The frame of a window that is moved by hand ([`float`](super::float)): that of [`dialog_framed`],
/// with a shadow that leaves the panels around it readable.
pub fn float_framed<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    width: Option<f32>,
) -> Element<'a, M> {
    let pad = crate::standard::DIALOG.live().pad_left;
    dialog_plate(
        inner(content, pad, width),
        float_window_skin(),
        String::new(),
    )
}

/// The same for a dialog that knows what it is called.
pub(super) fn window_named<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    pad: f32,
    width: Option<f32>,
    name: String,
) -> Element<'a, M> {
    named(inner(content, pad, width), name)
}

/// A side panel over the window, where there is no room for it beside the rest: the surface of a dialog,
/// its content in one line with that of a panel that has room of its own.
///
/// Over panels of glass it is of their smoked glass all over: a clear edge would show the editors under it.
pub fn panel_over<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    let content = inner(content, super::sash::GAP + panel_inset().x, None);
    let plate = dialog_plate(content, panel_over_skin(), String::new());
    // The panels under it have a clear edge past what is smoked: it ends where their dark part does.
    match crate::light::world::glass() {
        Some(_) => iced::widget::container(plate)
            .padding(Padding::ZERO.bottom(crate::light::world::CLEAR_FOOT))
            .into(),
        None => plate,
    }
}

fn panel_over_skin() -> Skin {
    // The long shadow of a dialog would put out the words and the plates in the last line of the window:
    // the panel floats as a menu does.
    let drops = drops("float");
    match crate::light::world::glass() {
        Some(fill) => Skin {
            fill,
            drops,
            ..dialog_plain()
        },
        None => Skin {
            drops,
            ..dialog_skin()
        },
    }
}

fn framed<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    pad: f32,
    width: Option<f32>,
) -> Element<'a, M> {
    window(inner(content, pad, width))
}

fn inner<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    pad: f32,
    width: Option<f32>,
) -> iced::widget::Container<'a, M> {
    let d = dialog_inset();
    let inner =
        iced::widget::container(content).padding([(pad - d.y).max(0.0), (pad - d.x).max(0.0)]);
    match width {
        Some(width) => inner.width(Length::Fixed((width - 2.0 * d.x).max(0.0))),
        None => inner,
    }
}

/// The window of tiles (`role_pick`): a plate as a dialog's, the tiles a step lighter on it.
/// A window over the window, so it takes the dialog's corners and shadow.
pub fn tiles_skin() -> Skin {
    look::with(|look| {
        let m = &look.materials;
        Skin {
            text: Some(m.t1),
            ..Skin::plain(
                crate::standard::DIALOG.live_r(),
                look.colors.panel,
                m.hair_strong,
                drops("2xl"),
                ZIndex::Window,
            )
        }
    })
}

/// A tiles window with padding `pad` from the edge of the shape and outer width `width`.
pub fn tiles<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    pad: f32,
    width: f32,
) -> Element<'a, M> {
    let skin = tiles_skin();
    let d = skin.inset();
    surface(
        iced::widget::container(content)
            .padding([(pad - d.y).max(0.0), (pad - d.x).max(0.0)])
            .width(Length::Fixed((width - 2.0 * d.x).max(0.0))),
        skin,
    )
}

/// A menu (see [`menu_skin`]). It floats over the window: opened from a display or from the desk,
/// it still has the colours of a panel ([`look::Place::Panel`]).
pub fn menu<'a, M: 'a>(content: impl Into<Element<'a, M>>, from_bar: bool) -> Element<'a, M> {
    let content = content.into();
    menu_with(move || content, from_bar.then_some(Align::Start))
}

/// The same for content that takes its colours while it is built, as the rows of a menu do: `build`
/// runs on the plate of the menu, so the words are the ones of a panel wherever the menu opened.
pub(crate) fn menu_with<'a, M: 'a>(
    build: impl FnOnce() -> Element<'a, M> + 'a,
    from: Option<Align>,
) -> Element<'a, M> {
    look::on_with(look::Place::Panel, move || {
        crate::meaning::meant(
            surface(build(), menu_skin_from(from)),
            crate::meaning::Meaning::new(crate::meaning::Role::Menu, ""),
        )
    })
}

/// How much the window is dimmed under a window over it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Dim {
    /// The window under it is visible but not the main one (question, export).
    Full,
    /// Light dimming: the window under a palette stays readable.
    Light,
}

impl Dim {
    /// Opacity of the backdrop color.
    pub const fn alpha(self) -> f32 {
        match self {
            Self::Full => 0.45,
            Self::Light => 0.28,
        }
    }

    fn style(self) -> impl Fn(&iced::Theme) -> iced::widget::container::Style {
        move |_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(Color {
                // It comes with the window it is for, and goes after it.
                a: crate::unfold::dimmed(self.alpha()),
                ..Color::BLACK
            })),
            ..iced::widget::container::Style::default()
        }
    }
}

/// Nothing under `window` receives events, and Tab stays in it.
fn over<'a, M: 'a>(window: impl Into<Element<'a, M>>) -> Element<'a, M> {
    crate::focus::scope(iced::widget::opaque(window))
}

/// A window with dimming: `framed` in the center, nothing under it receives
/// events. One way to do "window plus backdrop".
pub fn modal<'a, M: 'a>(framed: impl Into<Element<'a, M>>) -> Element<'a, M> {
    over(iced::widget::center(framed).style(Dim::Full.style()))
}

/// A window with dimming whose top edge stays where it opened: centered the first time, then
/// rows that come and go (a form whose rows depend on a choice) grow and shrink it downward, so
/// what is under the mouse does not move. It moves up only if it would leave the window, and is
/// centered again when the application window changes size.
pub fn modal_steady<'a, M: 'a>(framed: impl Into<Element<'a, M>>) -> Element<'a, M> {
    over(
        iced::widget::container(Element::new(Steady {
            content: framed.into(),
        }))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(Dim::Full.style()),
    )
}

/// Where a steady window stands: its top for the space it was placed in.
#[derive(Debug, Default)]
struct Kept {
    top: Option<f32>,
    space: Size,
}

/// The content of [`modal_steady`], centered across and kept at its first top.
struct Steady<'a, M> {
    content: Element<'a, M>,
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Steady<'_, M> {
    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<Kept>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(Kept::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let space = limits.max();
        let Some(child_tree) = tree.children.first_mut() else {
            return layout::Node::new(space);
        };
        let child = self.content.as_widget_mut().layout(
            child_tree,
            renderer,
            &layout::Limits::new(Size::ZERO, space),
        );
        let size = child.size();
        let kept = tree.state.downcast_mut::<Kept>();
        if kept.top.is_none() || kept.space != space {
            kept.top = Some(((space.height - size.height) / 2.0).max(0.0));
            kept.space = space;
        }
        let top = kept
            .top
            .unwrap_or_default()
            .min(space.height - size.height)
            .max(0.0);
        let left = ((space.width - size.width) / 2.0).max(0.0);
        layout::Node::with_children(space, vec![child.move_to(iced::Point::new(left, top))])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        if let (Some(child_tree), Some(child)) =
            (tree.children.first_mut(), layout.children().next())
        {
            self.content
                .as_widget_mut()
                .operate(child_tree, child, renderer, operation);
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
        if let (Some(child_tree), Some(child)) =
            (tree.children.first_mut(), layout.children().next())
        {
            self.content.as_widget_mut().update(
                child_tree, event, child, cursor, renderer, clipboard, shell, viewport,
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
        match (tree.children.first(), layout.children().next()) {
            (Some(child_tree), Some(child)) => self
                .content
                .as_widget()
                .mouse_interaction(child_tree, child, cursor, viewport, renderer),
            _ => mouse::Interaction::None,
        }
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
        if let (Some(child_tree), Some(child)) = (tree.children.first(), layout.children().next()) {
            self.content
                .as_widget()
                .draw(child_tree, renderer, theme, style, child, cursor, viewport);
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
        let child_tree = tree.children.first_mut()?;
        let child = layout.children().next()?;
        self.content
            .as_widget_mut()
            .overlay(child_tree, child, renderer, viewport, translation)
    }
}

/// The same with padding `pad` from the edge of the application window (a large
/// dialog shrinks but not right up to the edge).
pub fn modal_inset<'a, M: 'a>(framed: impl Into<Element<'a, M>>, pad: f32) -> Element<'a, M> {
    over(
        iced::widget::center(framed)
            .padding(pad)
            .style(Dim::Full.style()),
    )
}

/// A window over the window that does not dim it, with padding `pad` from its edge: the person is
/// choosing how the window under it looks. Nothing under it receives events, as under
/// [`modal_inset`].
pub fn modal_clear<'a, M: 'a>(framed: impl Into<Element<'a, M>>, pad: f32) -> Element<'a, M> {
    over(iced::widget::center(framed).padding(pad))
}

/// The room a window of a [`scrim`] leaves under itself: a status line may lie over the scrim at the
/// bottom, and the window ends above it.
const SCRIM_FOOT: f32 = super::status::HEIGHT + crate::standard::scale::SPACE_4;

/// A window at the top edge with a light backdrop, never lower than the bottom edge; a click outside
/// it sends `on_close` (command and color palettes).
pub fn scrim<'a, M: Clone + 'a>(
    card: impl Into<Element<'a, M>>,
    top: f32,
    on_close: M,
) -> Element<'a, M> {
    let inner = iced::widget::mouse_area(
        iced::widget::container(iced::widget::opaque(card))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .padding(iced::Padding {
                top,
                bottom: SCRIM_FOOT,
                ..iced::Padding::ZERO
            }),
    )
    .on_press(on_close);
    crate::focus::scope(
        iced::widget::container(inner)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(Dim::Light.style()),
    )
}

struct Surface<'a, M> {
    content: Element<'a, M>,
    skin: Skin,
    /// A message on any press inside; a closure rather than `M: Clone`, so that a
    /// surface without it does not require messages to be cloneable.
    on_press: Option<Box<dyn Fn() -> M + 'a>>,
    /// The padding the surface's owner gives it, as in CSS: the content lies that far from the
    /// edge of the form, and the room off the rounded corner (`inset`) is part of it, not added
    /// to it. Zero — the content lies right at the corner's room.
    pad: Padding,
    /// How far under its lower edge the plate goes on for the scene under it ([`risen`]).
    past: f32,
}

/// Where the content lies from the edge of a form with corner room `inset` and padding `pad`:
/// the larger of the two on each side (the CSS model: the padding already holds the corner).
pub fn offsets(inset: Inset, pad: Padding) -> Padding {
    Padding {
        top: pad.top.max(inset.y),
        right: pad.right.max(inset.x),
        bottom: pad.bottom.max(inset.y),
        left: pad.left.max(inset.x),
    }
}

fn rounded(bounds: Rectangle, radius: Radius) -> Quad {
    Quad {
        bounds,
        border: Border {
            radius,
            ..Border::default()
        },
        ..Quad::default()
    }
}

impl<M> Surface<'_, M> {
    /// The shape on the layout's `bounds`, its edges on the device pixel grid (`finish::snap`, as
    /// a browser snaps a box).
    fn shape(&self, bounds: Rectangle) -> Rectangle {
        let b = crate::finish::snap(bounds, look::with(|look| look.choice.scale));
        Rectangle {
            height: b.height + self.lap(),
            ..b
        }
    }

    /// A plate that goes on under its lower edge laps over what it stands on by a device pixel, or a pixel both of
    /// them have a part of would be a line between them.
    fn lap(&self) -> f32 {
        if self.past > 0.0 {
            1.0 / look::with(|look| look.choice.scale)
        } else {
            0.0
        }
    }

    /// What a scene knows of the plate `b`: one that goes on under its lower edge has no edge there.
    fn ground(&self, b: Rectangle) -> Rectangle {
        Rectangle {
            height: b.height - self.lap() + self.past,
            ..b
        }
    }

    /// The content rectangle: wholly inside the shape and inside the border.
    fn safe(&self, bounds: Rectangle) -> Rectangle {
        let d = self.skin.inset();
        Rectangle {
            x: bounds.x + d.x,
            y: bounds.y + d.y,
            width: (bounds.width - 2.0 * d.x).max(0.0),
            height: (bounds.height - 2.0 * d.y).max(0.0),
        }
    }
}

/// The drawing of a skin: what a surface paints around its content (also a plate a part
/// that is not a surface lays under something it lifts).
impl Skin {
    /// Outside, in the layer under all surfaces: shadows and glow show in the gaps and at the
    /// window edge, neighbouring panels cover them. The drops are baked by the finish service in
    /// the CSS model (`kit::finish::shadows`), outside the shape only, so they look the same with
    /// and without a graphics card.
    fn draw_outside(&self, renderer: &mut iced::Renderer, b: Rectangle) {
        let skin = self;
        let mut layers = [lumora_fx::shadow::Shadow::drop(0.0, 0.0, 0.0, 0.0, Color::TRANSPARENT);
            lumora_fx::shadow::MAX_LAYERS];
        let mut n = 0;
        for drop in skin.drops.iter().take(lumora_fx::shadow::MAX_LAYERS) {
            layers[n] =
                lumora_fx::shadow::Shadow::drop(0.0, drop.offset, drop.blur, 0.0, drop.color);
            n += 1;
        }
        crate::finish::shadows(renderer, b, skin.largest(), &layers[..n]);
        self.draw_halo(renderer, b);
    }

    /// The cold halo, only outside the shape: rings of one point, each fainter.
    /// It cannot be drawn as an iced shadow: that goes under the shape too and
    /// would tint the whole panel. The rings come from the
    /// effects crate (`lumora_fx::glow::halo_rings`).
    fn draw_halo(&self, renderer: &mut iced::Renderer, b: Rectangle) {
        if let Some((colour, halo)) = self.halo {
            lumora_fx::glow::halo_rings(
                renderer,
                b,
                self.largest(),
                colour,
                halo.blur,
                halo.spread,
                halo.rings,
            );
        }
    }

    /// Over the content and inside the shape: dimming, inner light, highlight and
    /// border. The layer does not catch the mouse, it is only drawn.
    /// The dimming leaves the places on the panel, `spots`, their own grounds.
    fn draw_over(
        &self,
        renderer: &mut iced::Renderer,
        b: Rectangle,
        spots: &[crate::recede::Spot],
    ) {
        let skin = self;
        if skin.dim > 0.0 {
            // The dark layer is black with the strength of the theme shadow; the
            // light one is exactly the window color, matching `Recede`.
            let veil = if skin.veil == Color::BLACK {
                black(skin.dim)
            } else {
                Color {
                    a: skin.dim,
                    ..skin.veil
                }
            };
            if spots.is_empty() {
                renderer.fill_quad(rounded(b, skin.radius), veil);
            } else {
                let (places, scale) =
                    look::with(|look| (look.palette.places.is_some(), look.choice.scale));
                let plate = crate::recede::Spot {
                    area: b,
                    radius: skin.largest(),
                    seen: b,
                    // Without places the plate dims as it does with nothing lit on it.
                    ground: if places {
                        skin.veil
                    } else {
                        veil.scale_alpha(1.0 / skin.dim)
                    },
                };
                crate::recede::veil(renderer, plate, spots, skin.dim, scale);
            }
        }
        if let Some((neon, glow)) = skin.glow_in {
            light::edge_in(
                b.size(),
                skin.largest(),
                theme::accent(),
                theme::NEON_IN,
                neon,
                glow,
                |ring| renderer.fill_quad(light::ring_quad(b, ring), Color::TRANSPARENT),
            );
        }
        if skin.top.a > 0.0 {
            // Only along the straight part of the top: past it the border is on the arc.
            let r = skin.radius.top_left.max(skin.radius.top_right);
            renderer.fill_quad(
                Quad {
                    bounds: Rectangle {
                        x: b.x + r,
                        width: (b.width - 2.0 * r).max(0.0),
                        height: skin.ring,
                        ..b
                    },
                    ..Quad::default()
                },
                skin.top,
            );
        }
        renderer.fill_quad(
            Quad {
                border: Border {
                    color: skin.edge,
                    width: skin.ring,
                    radius: skin.radius,
                },
                ..rounded(b, skin.radius)
            },
            Color::TRANSPARENT,
        );
        if skin.rim.a > 0.0 {
            renderer.fill_quad(
                Quad {
                    border: Border {
                        color: skin.rim,
                        width: light::world::RIM,
                        radius: skin.radius,
                    },
                    ..rounded(b, skin.radius)
                },
                Color::TRANSPARENT,
            );
        }
    }

    /// Shape fill and material light, under the content. `seen` is the part of `b` that
    /// shows.
    fn draw_fill(&self, renderer: &mut iced::Renderer, b: Rectangle, seen: Rectangle) {
        let skin = self;
        if let Some(plate) = &skin.plate {
            let sheet = crate::cast::shown();
            // A plate that sticks out of the window has no picture there.
            if !sheet
                .as_ref()
                .is_some_and(|(_, window)| b.is_within(window))
            {
                renderer.fill_quad(rounded(b, skin.radius), skin.fill);
            }
            if let Some((sheet, window)) = sheet {
                lumora_fx::slab::cut(renderer, &sheet, window, b, skin.radius);
            }
            let scale = look::with(|look| look.choice.scale);
            // Over the picture: within one layer a renderer draws fills first.
            renderer.with_layer(seen, |renderer| {
                lumora_fx::slab::light(renderer, b, skin.largest(), plate, scale);
            });
            return;
        }
        renderer.fill_quad(rounded(b, skin.radius), skin.fill);
        // Slanted material light: material numbers, drawn by the effects crate.
        lumora_fx::surface::panel(renderer, b, skin.radius, &skin.panel);
    }
}

/// A plate of `skin` on `bounds` under what `paint` draws, from a part that is not a surface (a
/// row `reorder` lifts): its shadow in a frame of its own, the fill and the content cut to
/// the plate, the edge over them — as a surface paints itself. `paint` gets the part of the plate
/// that is seen: its viewport, so words past the plate are not drawn either.
pub(crate) fn plate(
    renderer: &mut iced::Renderer,
    skin: &Skin,
    bounds: Rectangle,
    viewport: &Rectangle,
    paint: impl FnOnce(&mut iced::Renderer, &Rectangle),
) {
    let b = crate::finish::snap(bounds, look::with(|look| look.choice.scale));
    let frame = crate::finish::frame(*viewport, b, skin.room());
    renderer.with_layer(frame, |renderer| skin.draw_outside(renderer, b));
    let Some(seen) = b.intersection(viewport) else {
        return;
    };
    renderer.with_layer(seen, |renderer| {
        skin.draw_fill(renderer, b, seen);
        paint(renderer, &seen);
    });
    renderer.with_layer(seen, |renderer| skin.draw_over(renderer, b, &[]));
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Surface<'_, M> {
    // In the tree the surface is transparent, like `container`: its state is the
    // state of the content (a menu looks for its rows right in it).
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

    /// Content of a given size keeps it and the shape is larger by the inset;
    /// stretched (`Fill`) content shrinks inside the shape.
    fn size(&self) -> Size<Length> {
        let o = offsets(self.skin.inset(), self.pad);
        let grow = |length: Length, by: f32| match length {
            Length::Fixed(v) => Length::Fixed(v + by),
            other => other,
        };
        let size = self.content.as_widget().size();
        Size::new(
            grow(size.width, o.left + o.right),
            grow(size.height, o.top + o.bottom),
        )
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        // Own layout rather than `layout::padded`: that one shrinks the padding
        // when room is short, and content would reach the corner.
        let o = offsets(self.skin.inset(), self.pad);
        let size = self.size();
        let limits = limits.width(size.width).height(size.height);
        let inner = self.content.as_widget_mut().layout(
            tree,
            renderer,
            &limits.shrink(Size::new(o.left + o.right, o.top + o.bottom)),
        );
        // The shape is exactly around the content: stretched content has already
        // taken all the room, and limited content (a `max_width` dialog) does not
        // stretch the shape.
        let outer = Size::new(
            inner.size().width + o.left + o.right,
            inner.size().height + o.top + o.bottom,
        );
        layout::Node::with_children(outer, vec![inner.move_to((o.left, o.top))])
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
        // A press on the panel, even one a widget inside took: the panel becomes
        // active on any click. The press itself is not taken.
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        if pressed
            && cursor.is_over(layout.bounds())
            && let Some(message) = &self.on_press
        {
            shell.publish(message());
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
        // The plate of a menu, of a window or of a list over its place that comes brings its things in
        // turn, on its own colour.
        let stage = crate::unfold::take_plate().map(|stage| crate::unfold::Stage {
            ground: if self.skin.fill.a < 1.0 {
                stage.ground
            } else {
                self.skin.fill
            },
            ..stage
        });
        if self.skin.level.floats() {
            // A menu, a window or a tip paints in a layer of its own over the whole window: no
            // panel or scroll area it is declared in clips it or its shadow (`z-30`+). The
            // renderers cut a layer to the window themselves.
            let window = Rectangle::new(iced::Point::ORIGIN, Size::new(FLOAT_SPAN, FLOAT_SPAN));
            renderer.with_layer(window, |renderer| {
                self.paint(tree, renderer, theme, style, layout, cursor, &window, stage);
            });
        } else {
            self.paint(
                tree, renderer, theme, style, layout, cursor, viewport, stage,
            );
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

/// Side of the layer a floating surface paints in, logical points: larger than any window; the
/// renderers intersect a layer with the window.
const FLOAT_SPAN: f32 = 65_536.0;

impl<M> Surface<'_, M> {
    #[allow(clippy::too_many_arguments)]
    fn paint(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        stage: Option<crate::unfold::Stage>,
    ) {
        let b = self.shape(crate::unfold::as_seen(layout.bounds()));
        // A panel of glass has no plate and no shadow of its own: the scene under it draws them.
        crate::light::world::panel(self.ground(b), self.skin.largest(), |glass| {
            self.paint_at(
                b, glass, tree, renderer, theme, style, layout, cursor, viewport, stage,
            );
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_at(
        &self,
        b: Rectangle,
        glass: bool,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        stage: Option<crate::unfold::Stage>,
    ) {
        if glass {
            self.skin.draw_halo(renderer, b);
        } else if self.skin.level == ZIndex::Raised {
            // A raised surface paints its shadow in its own frame — the shape and the shadow's
            // ink overflow — so the scroll area or panel it lies in does not cut it.
            let frame = crate::finish::frame(*viewport, b, self.skin.room());
            renderer.with_layer(frame, |renderer| self.skin.draw_outside(renderer, b));
        } else {
            self.skin.draw_outside(renderer, b);
        }
        // The content's own box, not the snapped shape's inner box: snapping must not cut a
        // fraction of a pixel off what lies flush against the content's edge.
        let safe = layout
            .children()
            .next()
            .map_or_else(|| self.safe(b), |inner| inner.bounds());
        let style = renderer::Style {
            text_color: self.skin.text.unwrap_or(style.text_color),
        };
        // The surface has its own layer: layers are drawn in the order they start,
        // so neighbor shadows (in a lower layer) do not cover it. The content has
        // one more layer, clipped to the rectangle inside the shape.
        // A renderer does not cut a layer to the layer it starts in, so the surface's own layers
        // are cut to the parent's `viewport` here: a surface scrolled out of a scroll area is
        // hidden there like everything else. A floating one gets the window as `viewport`.
        let Some(b_seen) = b.intersection(viewport) else {
            return;
        };
        let inside = |renderer: &mut iced::Renderer| {
            renderer.with_layer(b_seen, |renderer| {
                if !glass {
                    self.skin.draw_fill(renderer, b, b_seen);
                }
                if let Some(inner) = layout.children().next()
                    && let Some(clip) = safe.intersection(viewport)
                {
                    renderer.with_layer(clip, |renderer| {
                        crate::unfold::on_plate(stage, || {
                            self.content
                                .as_widget()
                                .draw(tree, renderer, theme, &style, inner, cursor, &clip);
                        });
                    });
                }
            });
        };
        let inside = |renderer: &mut iced::Renderer| {
            crate::light::world::plate(self.ground(b), self.skin.largest(), || inside(renderer));
        };
        let spots = if self.skin.dim > 0.0 {
            let mut spots = crate::recede::gather(|| inside(renderer));
            if look::with(|look| look.palette.places.is_none()) {
                spots.retain(|spot| spot.ground == crate::recede::NO_VEIL);
            }
            spots
        } else {
            inside(renderer);
            Vec::new()
        };
        // The border is a layer over the content: within one layer iced draws
        // quads before text, and the text would lie over the border.
        if glass {
            // The edge of glass is the scene's; what a panel says by its light is said of its dark part.
            if let Some((b, radius)) = crate::light::world::smoked(self.ground(b))
                && let Some(seen) = b.intersection(viewport)
            {
                let skin = Skin {
                    radius: radius.into(),
                    top: Color::TRANSPARENT,
                    edge: Color::TRANSPARENT,
                    rim: Color::TRANSPARENT,
                    ..self.skin.clone()
                };
                renderer.with_layer(seen, |renderer| skin.draw_over(renderer, b, &spots));
            }
            return;
        }
        renderer.with_layer(b_seen, |renderer| self.skin.draw_over(renderer, b, &spots));
    }
}

#[cfg(test)]
mod tests;
