//! Form standards by element kind (the numbers come from a token table,
//! `tokens.json`). The block between `@tokens-begin`
//! and `@tokens-end` below is generated from it: radii, heights, paddings, gaps, type
//! sizes and shadows, named as in Tailwind (`p-3` is `scale::SPACE_3`, `rounded-sm` is
//! `scale::ROUNDED_SM`). Parts of the kit, the theme and windows take them by name; a hand edit of the
//! block, or of the table without regenerating, turns a test red.
//!
//! The table is one for all themes: a theme changes colour, material, light and motion, while form and
//! sizes are the same. No capsules: every kind has a radius under half its height —
//! only knobs and indicator dots are round, their radius comes from their size, not the scale.

use std::borrow::Cow;
use std::cell::Cell;

use iced::{Point, Rectangle};

/// The radius scale. There is no step of 3: everything that is pressed or highlighted as a row gets
/// 4. Nesting rule: inner radius = outer radius − the padding between them, but no less than
/// [`Radius::Mark`]; that is why a tray has a padding of 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Radius {
    /// Block, mark, meter bar, scrollbar thumb, page dot.
    Mark,
    /// Button (text, icon, Use, item in a tray), field, drop-down list, chip, switch, list row,
    /// menu row, tooltip.
    Control,
    /// Tray of segments and button groups, menu, popup plate, card.
    Tray,
    /// Panel, island.
    Panel,
    /// Dialog window on top of the app.
    Dialog,
}

impl Radius {
    /// The whole scale in ascending order.
    pub const ALL: [Radius; 5] = [
        Radius::Mark,
        Radius::Control,
        Radius::Tray,
        Radius::Panel,
        Radius::Dialog,
    ];
}

impl From<Radius> for iced::border::Radius {
    /// The live radius of the role ([`Radius::live`]): a part that rounds by role follows an
    /// edited radius in the live token table.
    fn from(radius: Radius) -> Self {
        radius.live().into()
    }
}

/// [`Radius::Mark`] in pixels.
pub const R_MARK: f32 = Radius::Mark.px();
/// [`Radius::Control`] in pixels.
pub const R_CONTROL: f32 = Radius::Control.px();
/// [`Radius::Tray`] in pixels.
pub const R_TRAY: f32 = Radius::Tray.px();
/// [`Radius::Panel`] in pixels.
pub const R_PANEL: f32 = Radius::Panel.px();

// ── Whole screen pixels ──────────────────────────────────────────────────────────────────────
//
// Icons and parts are vector; blur comes from edges on fractional screen pixels: at 125 % an edge at
// point 10 lies on pixel 12.5 and smears over two half-transparent ones. So the edges of buttons,
// fields, blocks and marks, and 1 px lines, are put on whole screen pixels at any scale, here rather
// than at every call site: parts use [`snap_rect`], [`hair`] and [`snap_canvas`].

/// Window scale: screen pixels per point (system scale × zoom, `Look`).
pub fn scale() -> f32 {
    crate::scheme::with(|look| look.choice.scale).max(0.5)
}

/// A line one screen pixel wide, in points: at 125 % it is 0.8, not 1 (that would be 1.25 pixels,
/// two smeared ones).
pub fn hair() -> f32 {
    crate::scheme::Shape::hairline(scale())
}

/// The coordinate `value` (points) at the nearest screen pixel boundary.
pub fn snap(value: f32) -> f32 {
    let scale = scale();
    (value * scale).round() / scale
}

/// A rectangle with edges on screen pixel boundaries: each edge moves to the nearest one.
pub fn snap_rect(rect: Rectangle) -> Rectangle {
    let (left, top) = (snap(rect.x), snap(rect.y));
    let (right, bottom) = (snap(rect.x + rect.width), snap(rect.y + rect.height));
    Rectangle {
        x: left,
        y: top,
        width: (right - left).max(0.0),
        height: (bottom - top).max(0.0),
    }
}

thread_local! {
    /// Screen position of the canvas being drawn now ([`canvas_at`]); `None` when there is none.
    static CANVAS: Cell<Option<Point>> = const { Cell::new(None) };
}

/// A canvas is drawing while this value lives ([`canvas_at`]); dropping it restores the previous
/// origin, so the next canvas cannot pick up a foreign one (finding N6).
#[must_use = "the canvas origin holds only while this value lives: `let _canvas = canvas_at(bounds);`"]
pub struct CanvasAt(Option<Point>);

impl Drop for CanvasAt {
    fn drop(&mut self) {
        CANVAS.with(|origin| origin.set(self.0));
    }
}

/// A canvas with `bounds` starts drawing: its frame coordinates are relative to
/// `bounds.position()`. The origin itself may sit on a fractional pixel (a panel at point 275 is
/// pixel 343.75 at 125 %), so [`snap_canvas`] snaps in screen coordinates.
pub fn canvas_at(bounds: Rectangle) -> CanvasAt {
    CanvasAt(CANVAS.with(|origin| origin.replace(Some(bounds.position()))))
}

/// Where the canvas being drawn now starts on the screen, in points; the corner of the window when
/// none has been started.
pub fn canvas_origin() -> Point {
    CANVAS.with(Cell::get).unwrap_or(Point::ORIGIN)
}

/// [`snap_rect`] for a rectangle in the frame coordinates of the canvas started by [`canvas_at`].
pub fn snap_canvas(rect: Rectangle) -> Rectangle {
    let origin = CANVAS.with(Cell::get);
    debug_assert!(
        origin.is_some(),
        "snap_canvas without canvas_at: no canvas has been started"
    );
    let origin = origin.unwrap_or(Point::ORIGIN);
    let on_screen = snap_rect(Rectangle {
        x: rect.x + origin.x,
        y: rect.y + origin.y,
        ..rect
    });
    Rectangle {
        x: on_screen.x - origin.x,
        y: on_screen.y - origin.y,
        ..on_screen
    }
}

/// Measures of one kind of element: a row of the standard table.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Kind {
    /// Corner radius step.
    pub radius: Radius,
    /// Height; for a mark, at a row height of 16 (mark = row − [`MARK_SEAM`]).
    pub height: f32,
    /// Text padding from the left edge.
    pub pad_left: f32,
    /// Text padding from the right edge.
    pub pad_right: f32,
    /// Smallest room around the text: a label comes no closer to the edge at any scale.
    pub margin: f32,
    /// Gap to a neighbour of the same kind.
    pub gap: f32,
}

impl Kind {
    /// Radius in logical pixels.
    pub const fn r(self) -> f32 {
        self.radius.px()
    }

    /// This kind with `pad` on both sides: a measure of an application's own, beside the table.
    #[must_use]
    pub const fn with_pad(self, pad: f32) -> Self {
        Self {
            pad_left: pad,
            pad_right: pad,
            ..self
        }
    }

    /// This kind `height` high.
    #[must_use]
    pub const fn with_height(self, height: f32) -> Self {
        Self { height, ..self }
    }
}

/// One layer of a shadow, as CSS `box-shadow` writes it: `x y blur spread colour [inset]`.
/// The blur is the browser's: radius = 2σ of the Gaussian.
#[cfg_attr(
    not(any(test, feature = "inspect")),
    allow(
        dead_code,
        reason = "x, spread and inset are read by the live token table of the inspector build and tests"
    )
)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct ShadowLayer {
    /// Horizontal offset.
    pub x: f32,
    /// Vertical offset.
    pub y: f32,
    /// Blur radius.
    pub blur: f32,
    /// How far the shadow grows before blurring.
    pub spread: f32,
    /// Theme color of the layer.
    pub color: ShadowColor,
    /// Drawn inside the box instead of outside.
    pub inset: bool,
}

impl ShadowLayer {
    /// An outer layer `x`, `y` away with no spread.
    pub const fn new(x: f32, y: f32, blur: f32, color: ShadowColor) -> Self {
        Self {
            x,
            y,
            blur,
            spread: 0.0,
            color,
            inset: false,
        }
    }
}

/// Colour of a shadow layer: a theme variable, as in CSS `var(--…)`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum ShadowColor {
    /// Black at this opacity, times the theme's shadow strength (`theme::SHADE`): `black/60`.
    Black(f32),
    /// The island shade of the palette (`Materials::island_shade`): `island-shade`.
    IslandShade,
    /// The light of a lit part (`Materials::on_glow`) at this opacity: `on-glow/90`.
    Glow(f32),
    /// A colour of your own, the same in every look.
    Own(iced::Color),
}

/// Where the shadow tokens are read live (feature `inspect`): the application's live token table, handed
/// in with [`follow_shadows`]. The kit itself reads no file.
#[cfg(feature = "inspect")]
static LIVE_SHADOWS: std::sync::OnceLock<ShadowSource> = std::sync::OnceLock::new();

/// Where a shadow token is read from: `None` — the built-in numbers.
#[cfg(feature = "inspect")]
pub type ShadowSource = fn(&str) -> Option<Vec<ShadowLayer>>;

/// With the feature `inspect` the kit takes shadow tokens from `source` before the built-in ones: `None` from it
/// means «use the built-in numbers». The first source handed in stays.
#[cfg(feature = "inspect")]
pub fn follow_shadows(source: ShadowSource) {
    let _ = LIVE_SHADOWS.set(source);
}

/// The layers of the shadow token `key` (`md`, `inset-sm`, `glow-xs`, as the table names them):
/// the generated block, or with `inspect` the live token table handed in, so an
/// edit of the table shows in the window without a rebuild. An unknown key has no
/// layers.
pub fn shadow(key: &str) -> Cow<'static, [ShadowLayer]> {
    #[cfg(feature = "inspect")]
    if let Some(live) = LIVE_SHADOWS.get().and_then(|source| source(key)) {
        return Cow::Owned(live);
    }
    SHADOWS
        .iter()
        .find(|(name, _)| *name == key)
        .map_or(Cow::Borrowed(&[]), |(_, layers)| Cow::Borrowed(*layers))
}

/// One step of type, as a `text.*` row of the table: size, leading (× size) and tracking (em).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct TextStep {
    /// Size in logical pixels.
    pub size: f32,
    /// Line height as a share of the size.
    pub leading: f32,
    /// Letter spacing in em.
    pub tracking: f32,
}

impl TextStep {
    /// A step of the type scale.
    pub const fn new(size: f32, leading: f32, tracking: f32) -> Self {
        Self {
            size,
            leading,
            tracking,
        }
    }
}

/// The numbers of the opening motion at one size, as a `motion.*` group of the table: how a body
/// opens and shuts and what the things inside it do meanwhile ([`mod@crate::unfold`]).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Pace {
    /// The spring of the height while it opens, 1/s: critically damped, 90 % of the way after
    /// `3.9 / open` seconds. 0 — the body has no spring, it appears whole.
    pub open: f32,
    /// The same while it shuts.
    pub shut: f32,
    /// The height waits this long before it starts to shut: the content leaves first.
    pub shut_wait: std::time::Duration,
    /// The content waits this long after the body has started to open…
    pub come_wait: std::time::Duration,
    /// …and appears over this long. A plate and a window are whole at once: over it comes the dimming
    /// under them.
    pub come: std::time::Duration,
    /// How far below its place the body starts, px.
    pub rise: f32,
    /// A body that comes in place of another one waits this long…
    pub swap_wait: std::time::Duration,
    /// …and the other one leaves over this long.
    pub swap: std::time::Duration,
    /// A body that shuts waits this long before it leaves (its light goes first)…
    pub leave_wait: std::time::Duration,
    /// …and leaves over this long; under a plate and a window it is the dimming that does.
    pub leave: std::time::Duration,
    /// The turn of the arrow, opening.
    pub turn_open: std::time::Duration,
    /// The turn of the arrow, shutting.
    pub turn_shut: std::time::Duration,
    /// The next thing inside starts this long after the one before it…
    pub step: std::time::Duration,
    /// …but all of them have started within this long.
    pub within: std::time::Duration,
    /// One thing appears over this long.
    pub item: std::time::Duration,
    /// How far below its place a thing starts, px.
    pub item_rise: f32,
    /// An arc or a fill starts to be drawn this long after its thing…
    pub sweep_wait: std::time::Duration,
    /// …and is drawn from its zero to the value over this long.
    pub sweep: std::time::Duration,
    /// The light of a thing waits this long after the thing has started…
    pub light_wait: std::time::Duration,
    /// …and lights up over this long, a little past its strength at first.
    pub light: std::time::Duration,
    /// The light goes out over this long when the body shuts.
    pub light_out: std::time::Duration,
    /// A line that is not lit yet is drawn at this share of its colour.
    pub unlit: f32,
}

impl Pace {
    /// The numbers as the live token table has them now.
    #[must_use]
    pub fn live(self) -> Self {
        live(|changed| {
            changed
                .paces
                .iter()
                .find(|(built, _)| *built == self)
                .map(|(_, now)| *now)
        })
        .unwrap_or(self)
    }

    /// The numbers in the order of the fields, times in milliseconds: how the application hands in
    /// its live table. A number that is not there is 0.
    #[cfg(feature = "inspect")]
    #[doc(hidden)]
    #[must_use]
    pub fn from_numbers(numbers: &[f32]) -> Self {
        let number = |at: usize| numbers.get(at).copied().unwrap_or(0.0);
        let time = |at: usize| std::time::Duration::from_millis(number(at).round().max(0.0) as u64);
        Self {
            open: number(0),
            shut: number(1),
            shut_wait: time(2),
            come_wait: time(3),
            come: time(4),
            rise: number(5),
            swap_wait: time(6),
            swap: time(7),
            leave_wait: time(8),
            leave: time(9),
            turn_open: time(10),
            turn_shut: time(11),
            step: time(12),
            within: time(13),
            item: time(14),
            item_rise: number(15),
            sweep_wait: time(16),
            sweep: time(17),
            light_wait: time(18),
            light: time(19),
            light_out: time(20),
            unlit: number(21),
        }
    }
}

/// The part tokens of the application's live token table (feature `inspect`): kinds,
/// radius roles, type steps, durations and easing curves by their table keys. The application
/// reads the file and hands them in with [`follow_tokens`]; the kit itself reads no file. A key the
/// kit does not know is left out.
#[cfg(feature = "inspect")]
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct LiveTokens {
    /// Kinds by table key (`button`, `button-in-tray`).
    pub kinds: Vec<(String, Kind)>,
    /// The radius of each role.
    pub radii: Vec<(Radius, f32)>,
    /// Type steps by table key (`sm`).
    pub text: Vec<(String, TextStep)>,
    /// Durations by table key (`180`).
    pub durations: Vec<(String, std::time::Duration)>,
    /// Easing curves by table key (`out`).
    pub eases: Vec<(String, [f32; 4])>,
    /// The opening motion by table key (`device`).
    pub paces: Vec<(String, Pace)>,
    /// Named measures by table key (`list-w`).
    pub values: Vec<(String, f32)>,
}

/// The live values that differ from the built-in ones, by the built-in value they replace: a part
/// asks with its constant ([`Kind::live`], [`text`]), so the lookup needs no key and is empty when
/// nothing changed.
#[derive(Debug, Default)]
struct Changed {
    kinds: Vec<(Kind, Kind)>,
    radii: Vec<(Radius, f32)>,
    text: Vec<(usize, TextStep)>,
    durations: Vec<(std::time::Duration, std::time::Duration)>,
    eases: Vec<([f32; 4], [f32; 4])>,
    paces: Vec<(Pace, Pace)>,
    /// By table key: two measures may be the same number (`slider-w` and `menu-min-w`).
    values: Vec<(&'static str, f32)>,
}

#[cfg(feature = "inspect")]
thread_local! {
    /// The live part tokens of this thread (the window draws on one thread, tests on their own).
    static LIVE_TOKENS: std::cell::RefCell<Option<Changed>> = const { std::cell::RefCell::new(None) };
}

/// With the feature `inspect` the parts take their kinds, radii, type, times, curves and measures from
/// `live` before the built-in ones (`None`: the built-in numbers again). Called by the application
/// when its live token table is read; measured text is dropped, as sizes may have changed. Only
/// values that differ from the built-in ones are kept, so a table that says what the kit was built
/// with costs nothing.
#[cfg(feature = "inspect")]
pub fn follow_tokens(live: Option<LiveTokens>) {
    let changed = live.map(|live| {
        let same_key = |a: &str, b: &str| a.replace('-', " ") == b.replace('-', " ");
        let mut changed = Changed::default();
        for (key, kind) in &live.kinds {
            if let Some((_, built)) = TABLE.iter().find(|(name, _)| same_key(name, key))
                && built != kind
            {
                changed.kinds.push((*built, *kind));
            }
        }
        changed.radii = live
            .radii
            .iter()
            .copied()
            .filter(|(radius, px)| radius.px() != *px)
            .collect();
        for (key, step) in &live.text {
            if let Some(index) = TEXT_KEYS.iter().position(|name| name == key)
                && built_step(index) != *step
            {
                changed.text.push((index, *step));
            }
        }
        for (key, length) in &live.durations {
            if let Some((_, built)) = DURATIONS.iter().find(|(name, _)| name == key)
                && built != length
            {
                changed.durations.push((*built, *length));
            }
        }
        for (key, curve) in &live.eases {
            if let Some((_, built)) = EASES.iter().find(|(name, _)| name == key)
                && built != curve
            {
                changed.eases.push((*built, *curve));
            }
        }
        for (key, pace) in &live.paces {
            if let Some((_, built)) = MOTIONS.iter().find(|(name, _)| name == key)
                && built != pace
            {
                changed.paces.push((*built, *pace));
            }
        }
        for (key, now) in &live.values {
            if let Some((name, built)) = VALUES.iter().find(|(name, _)| name == key)
                && built != now
            {
                changed.values.push((name, *now));
            }
        }
        changed
    });
    LIVE_TOKENS.with(|slot| *slot.borrow_mut() = changed);
    crate::measure::forget();
    crate::text::forget();
}

/// Runs `find` on the live values of this thread; `None` without them (and always without
/// `inspect`: a build without it has the built-in numbers only).
#[cfg_attr(not(feature = "inspect"), allow(unused_variables))]
fn live<T>(find: impl FnOnce(&Changed) -> Option<T>) -> Option<T> {
    #[cfg(feature = "inspect")]
    {
        LIVE_TOKENS.with(|slot| slot.borrow().as_ref().and_then(find))
    }
    #[cfg(not(feature = "inspect"))]
    {
        None
    }
}

impl Kind {
    /// This kind with the numbers of the live token table (feature `inspect`): a part that asks
    /// here follows an edit of the table without a rebuild. The constant
    /// (`BUTTON`) stays for `const` contexts; without a live table this is the constant.
    pub fn live(self) -> Kind {
        live(|changed| {
            changed
                .kinds
                .iter()
                .find(|(built, _)| *built == self)
                .map(|(_, now)| *now)
        })
        .unwrap_or(self)
    }

    /// The radius of the live kind ([`Kind::live`]) in logical pixels.
    pub fn live_r(self) -> f32 {
        self.live().radius.live()
    }
}

impl Radius {
    /// The radius of this role in the live token table (feature `inspect`); without one, [`Radius::px`].
    pub fn live(self) -> f32 {
        live(|changed| {
            changed
                .radii
                .iter()
                .find(|(radius, _)| *radius == self)
                .map(|(_, px)| *px)
        })
        .unwrap_or_else(|| self.px())
    }
}

/// The built-in type step `index` of `TEXT_SCALE`.
fn built_step(index: usize) -> TextStep {
    TextStep {
        size: TEXT_SCALE[index],
        leading: LEADING_SCALE[index],
        tracking: 0.0,
    }
}

/// The type step `index` with the live table's numbers.
fn step(index: usize) -> TextStep {
    live(|changed| {
        changed
            .text
            .iter()
            .find(|(at, _)| *at == index)
            .map(|(_, step)| *step)
    })
    .unwrap_or_else(|| built_step(index))
}

/// The live size of the built-in type size `size` (`scale::TEXT_SM`): an edit of `text-sm` in the
/// live table shows in every part that asks here. A size that is not a step of the scale stays.
pub fn text(size: f32) -> f32 {
    match TEXT_SCALE.iter().position(|step| *step == size) {
        Some(index) => step(index).size,
        None => size,
    }
}

/// The live length of the built-in duration `length` (`scale::DURATION_180`, `motion::PRESS`);
/// a length that is not a token stays.
pub fn duration(length: std::time::Duration) -> std::time::Duration {
    live(|changed| {
        changed
            .durations
            .iter()
            .find(|(built, _)| *built == length)
            .map(|(_, now)| *now)
    })
    .unwrap_or(length)
}

/// The live number of the named measure `key`, `built` without a live table: what the generated
/// functions of [`mod@live`] ask.
fn value(key: &str, built: f32) -> f32 {
    live(|changed| {
        changed
            .values
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, now)| *now)
    })
    .unwrap_or(built)
}

/// The live curve of the built-in easing curve `curve` (`scale::EASE_OUT`); a curve that is not
/// a token stays.
pub fn ease(curve: [f32; 4]) -> [f32; 4] {
    live(|changed| {
        changed
            .eases
            .iter()
            .find(|(built, _)| *built == curve)
            .map(|(_, now)| *now)
    })
    .unwrap_or(curve)
}

// @tokens-begin
// Generated from the token table, `tokens.json`. Do not edit by hand: a test of the workspace the
// kit is developed in turns red when this block and the table disagree.
#[rustfmt::skip]
mod tokens {
    use super::{Kind, Pace, Radius, ShadowLayer};

    /// The Tailwind-named scale: `p-3` is `SPACE_3` (12 px), `rounded-sm` is `ROUNDED_SM`,
    /// `text-sm` is `TEXT_SM`, `shadow-md` is `SHADOW_MD`. Parts take their numbers from here.
    #[allow(dead_code, missing_docs, reason = "the whole scale is listed; a group is documented on its first constant")]
    pub mod scale {
        use super::super::{ShadowColor, ShadowLayer};

        /// `p-0`, `gap-0`, `h-0`: 0px.
        pub const SPACE_0: f32 = 0.0;
        /// `p-px`, `gap-px`, `h-px`: 1px.
        pub const SPACE_PX: f32 = 1.0;
        /// `p-0.5`, `gap-0.5`, `h-0.5`: 2px.
        pub const SPACE_0_5: f32 = 2.0;
        /// `p-1`, `gap-1`, `h-1`: 4px.
        pub const SPACE_1: f32 = 4.0;
        /// `p-1.5`, `gap-1.5`, `h-1.5`: 6px.
        pub const SPACE_1_5: f32 = 6.0;
        /// `p-2`, `gap-2`, `h-2`: 8px.
        pub const SPACE_2: f32 = 8.0;
        /// `p-2.5`, `gap-2.5`, `h-2.5`: 10px.
        pub const SPACE_2_5: f32 = 10.0;
        /// `p-3`, `gap-3`, `h-3`: 12px.
        pub const SPACE_3: f32 = 12.0;
        /// `p-3.5`, `gap-3.5`, `h-3.5`: 14px.
        pub const SPACE_3_5: f32 = 14.0;
        /// `p-4`, `gap-4`, `h-4`: 16px.
        pub const SPACE_4: f32 = 16.0;
        /// `p-5`, `gap-5`, `h-5`: 20px.
        pub const SPACE_5: f32 = 20.0;
        /// `p-6`, `gap-6`, `h-6`: 24px.
        pub const SPACE_6: f32 = 24.0;
        /// `p-7`, `gap-7`, `h-7`: 28px.
        pub const SPACE_7: f32 = 28.0;
        /// `p-8`, `gap-8`, `h-8`: 32px.
        pub const SPACE_8: f32 = 32.0;
        /// `p-9`, `gap-9`, `h-9`: 36px.
        pub const SPACE_9: f32 = 36.0;
        /// `p-10`, `gap-10`, `h-10`: 40px.
        pub const SPACE_10: f32 = 40.0;
        /// `p-14`, `gap-14`, `h-14`: 56px.
        pub const SPACE_14: f32 = 56.0;
        /// `p-16`, `gap-16`, `h-16`: 64px.
        pub const SPACE_16: f32 = 64.0;
        /// `p-24`, `gap-24`, `h-24`: 96px.
        pub const SPACE_24: f32 = 96.0;
        /// `p-64`, `gap-64`, `h-64`: 256px.
        pub const SPACE_64: f32 = 256.0;
        /// `p-72`, `gap-72`, `h-72`: 288px.
        pub const SPACE_72: f32 = 288.0;
        /// `rounded-xs`: 2px.
        pub const ROUNDED_XS: f32 = 2.0;
        /// `rounded-sm`: 7px.
        pub const ROUNDED_SM: f32 = 7.0;
        /// `rounded-md`: 9px.
        pub const ROUNDED_MD: f32 = 9.0;
        /// `rounded-lg`: 14px.
        pub const ROUNDED_LG: f32 = 14.0;
        /// `rounded-xl`: 16px.
        pub const ROUNDED_XL: f32 = 16.0;
        /// `text-xs`: 10px, leading 1.3, tracking 0 em.
        pub const TEXT_XS: f32 = 10.0;
        pub const LEADING_XS: f32 = 1.3;
        pub const TRACKING_XS: f32 = 0.0;
        /// `text-sm`: 11px, leading 1.3, tracking 0 em.
        pub const TEXT_SM: f32 = 11.0;
        pub const LEADING_SM: f32 = 1.3;
        pub const TRACKING_SM: f32 = 0.0;
        /// `text-base`: 13px, leading 1.3, tracking 0 em.
        pub const TEXT_BASE: f32 = 13.0;
        pub const LEADING_BASE: f32 = 1.3;
        pub const TRACKING_BASE: f32 = 0.0;
        /// `text-lg`: 18px, leading 1.3, tracking 0 em.
        pub const TEXT_LG: f32 = 18.0;
        pub const LEADING_LG: f32 = 1.3;
        pub const TRACKING_LG: f32 = 0.0;
        /// `text-xl`: 26px, leading 1.3, tracking 0 em.
        pub const TEXT_XL: f32 = 26.0;
        pub const LEADING_XL: f32 = 1.3;
        pub const TRACKING_XL: f32 = 0.0;
        /// `shadow-2xs`: `0px 1px 0px 0px rgb(0 0 0 / calc(0.05 * var(--shade, 1)))`.
        pub const SHADOW_2XS: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: ShadowColor::Black(0.05), inset: false }];
        /// `shadow-xs`: `0px 1px 3px 0px rgb(0 0 0 / calc(0.5 * var(--shade, 1)))`.
        pub const SHADOW_XS: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 1.0, blur: 3.0, spread: 0.0, color: ShadowColor::Black(0.5), inset: false }];
        /// `shadow-sm`: `0px 2px 6px 0px rgb(0 0 0 / calc(0.35 * var(--shade, 1))), 0px 12px 32px 0px rgb(0 0 0 / calc(0.4 * var(--shade, 1)))`.
        pub const SHADOW_SM: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 2.0, blur: 6.0, spread: 0.0, color: ShadowColor::Black(0.35), inset: false }, ShadowLayer { x: 0.0, y: 12.0, blur: 32.0, spread: 0.0, color: ShadowColor::Black(0.4), inset: false }];
        /// `shadow-md`: `0px 2px 6px 0px rgb(0 0 0 / calc(0.35 * var(--shade, 1))), 0px 14px 36px 0px rgb(0 0 0 / calc(0.4 * var(--shade, 1)))`.
        pub const SHADOW_MD: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 2.0, blur: 6.0, spread: 0.0, color: ShadowColor::Black(0.35), inset: false }, ShadowLayer { x: 0.0, y: 14.0, blur: 36.0, spread: 0.0, color: ShadowColor::Black(0.4), inset: false }];
        /// `shadow-lg`: `0px 10px 28px 0px rgb(0 0 0 / calc(0.6 * var(--shade, 1)))`.
        pub const SHADOW_LG: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 10.0, blur: 28.0, spread: 0.0, color: ShadowColor::Black(0.6), inset: false }];
        /// `shadow-xl`: `0px 14px 36px 0px rgb(0 0 0 / calc(0.75 * var(--shade, 1))), 0px 4px 10px 0px rgb(0 0 0 / calc(0.6 * var(--shade, 1)))`.
        pub const SHADOW_XL: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 14.0, blur: 36.0, spread: 0.0, color: ShadowColor::Black(0.75), inset: false }, ShadowLayer { x: 0.0, y: 4.0, blur: 10.0, spread: 0.0, color: ShadowColor::Black(0.6), inset: false }];
        /// `shadow-2xl`: `0px 18px 48px 0px rgb(0 0 0 / calc(0.6 * var(--shade, 1)))`.
        pub const SHADOW_2XL: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 18.0, blur: 48.0, spread: 0.0, color: ShadowColor::Black(0.6), inset: false }];
        /// `shadow-float`: `0px 4px 12px 0px rgb(0 0 0 / calc(0.5 * var(--shade, 1)))`.
        pub const SHADOW_FLOAT: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 4.0, blur: 12.0, spread: 0.0, color: ShadowColor::Black(0.5), inset: false }];
        /// `inset-shadow-2xs`: `inset 0px 1px 0px 0px rgb(0 0 0 / calc(0.05 * var(--shade, 1)))`.
        pub const INSET_SHADOW_2XS: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: ShadowColor::Black(0.05), inset: true }];
        /// `inset-shadow-sm`: `inset 0px 2px 3px 0px rgb(0 0 0 / calc(0.5 * var(--shade, 1)))`.
        pub const INSET_SHADOW_SM: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 2.0, blur: 3.0, spread: 0.0, color: ShadowColor::Black(0.5), inset: true }];
        /// `glow-xs`: `0px 0px 5px 0px color-mix(in srgb, var(--on-glow) 90%, transparent)`.
        pub const GLOW_XS: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 0.0, blur: 5.0, spread: 0.0, color: ShadowColor::Glow(0.9), inset: false }];
        /// `duration-50`: 50 ms.
        pub const DURATION_50: std::time::Duration = std::time::Duration::from_millis(50);
        /// `duration-75`: 75 ms.
        pub const DURATION_75: std::time::Duration = std::time::Duration::from_millis(75);
        /// `duration-100`: 100 ms.
        pub const DURATION_100: std::time::Duration = std::time::Duration::from_millis(100);
        /// `duration-120`: 120 ms.
        pub const DURATION_120: std::time::Duration = std::time::Duration::from_millis(120);
        /// `duration-150`: 150 ms.
        pub const DURATION_150: std::time::Duration = std::time::Duration::from_millis(150);
        /// `duration-180`: 180 ms.
        pub const DURATION_180: std::time::Duration = std::time::Duration::from_millis(180);
        /// `duration-200`: 200 ms.
        pub const DURATION_200: std::time::Duration = std::time::Duration::from_millis(200);
        /// `duration-220`: 220 ms.
        pub const DURATION_220: std::time::Duration = std::time::Duration::from_millis(220);
        /// `duration-300`: 300 ms.
        pub const DURATION_300: std::time::Duration = std::time::Duration::from_millis(300);
        /// `duration-380`: 380 ms.
        pub const DURATION_380: std::time::Duration = std::time::Duration::from_millis(380);
        /// `duration-500`: 500 ms.
        pub const DURATION_500: std::time::Duration = std::time::Duration::from_millis(500);
        /// `duration-550`: 550 ms.
        pub const DURATION_550: std::time::Duration = std::time::Duration::from_millis(550);
        /// `ease-in`: `cubic-bezier(0.4, 0, 1, 1)`.
        pub const EASE_IN: [f32; 4] = [0.4, 0.0, 1.0, 1.0];
        /// `ease-in-out`: `cubic-bezier(0.4, 0, 0.2, 1)`.
        pub const EASE_IN_OUT: [f32; 4] = [0.4, 0.0, 0.2, 1.0];
        /// `ease-light`: `cubic-bezier(0.3, 1.6, 0.5, 1)`.
        pub const EASE_LIGHT: [f32; 4] = [0.3, 1.6, 0.5, 1.0];
        /// `ease-linear`: `cubic-bezier(0, 0, 1, 1)`.
        pub const EASE_LINEAR: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
        /// `ease-out`: `cubic-bezier(0, 0, 0.2, 1)`.
        pub const EASE_OUT: [f32; 4] = [0.0, 0.0, 0.2, 1.0];
        /// `ease-sweep`: `cubic-bezier(0.16, 1, 0.3, 1)`.
        pub const EASE_SWEEP: [f32; 4] = [0.16, 1.0, 0.3, 1.0];
    }

    /// Spacing a window may write as a number in `.padding` / `.spacing` (`kit::guard`): `0`, `px`, `0.5`, `1`, `2`, `3`, `4`, `6`.
    pub const SPACE_SCALE: [f32; 8] = [0.0, 1.0, 2.0, 4.0, 8.0, 12.0, 16.0, 24.0];
    /// Row `list`: `h-5`.
    pub const ROW_LIST: f32 = 20.0;
    /// Row `control`: `h-6`.
    pub const ROW_CONTROL: f32 = 24.0;
    /// Row `track`: `h-8`.
    pub const ROW_TRACK: f32 = 32.0;
    /// Row `tall`: `h-14`.
    pub const ROW_TALL: f32 = 56.0;
    /// All row heights, ascending (the density guard checks rows against it).
    #[cfg(any(test, feature = "testing"))]
    #[doc(hidden)]
    pub const ROW_SCALE: [f32; 4] = [ROW_LIST, ROW_CONTROL, ROW_TRACK, ROW_TALL];
    /// All type sizes, ascending.
    pub const TEXT_SCALE: [f32; 5] = [10.0, 11.0, 13.0, 18.0, 26.0];
    /// Leading of each type size, in the order of `TEXT_SCALE`.
    pub const LEADING_SCALE: [f32; 5] = [1.3, 1.3, 1.3, 1.3, 1.3];
    /// The table key of each type size, in the order of `TEXT_SCALE`.
    #[cfg(any(test, feature = "testing", feature = "inspect"))]
    #[doc(hidden)]
    pub const TEXT_KEYS: [&str; 5] = ["xs", "sm", "base", "lg", "xl"];
    /// Every duration by its table key (`180`).
    #[cfg(any(test, feature = "testing", feature = "inspect"))]
    #[doc(hidden)]
    pub const DURATIONS: [(&str, std::time::Duration); 12] = [("50", scale::DURATION_50), ("75", scale::DURATION_75), ("100", scale::DURATION_100), ("120", scale::DURATION_120), ("150", scale::DURATION_150), ("180", scale::DURATION_180), ("200", scale::DURATION_200), ("220", scale::DURATION_220), ("300", scale::DURATION_300), ("380", scale::DURATION_380), ("500", scale::DURATION_500), ("550", scale::DURATION_550)];
    /// Every easing curve by its table key (`out`).
    #[cfg(any(test, feature = "testing", feature = "inspect"))]
    #[doc(hidden)]
    pub const EASES: [(&str, [f32; 4]); 6] = [("in", scale::EASE_IN), ("in-out", scale::EASE_IN_OUT), ("light", scale::EASE_LIGHT), ("linear", scale::EASE_LINEAR), ("out", scale::EASE_OUT), ("sweep", scale::EASE_SWEEP)];
    /// The opening motion at the size `device`.
    pub const MOTION_DEVICE: Pace = Pace { open: 15.0, shut: 24.0, shut_wait: std::time::Duration::from_millis(110), come_wait: std::time::Duration::from_millis(60), come: std::time::Duration::from_millis(200), rise: 6.0, swap_wait: std::time::Duration::from_millis(70), swap: std::time::Duration::from_millis(110), leave_wait: std::time::Duration::from_millis(70), leave: std::time::Duration::from_millis(160), turn_open: std::time::Duration::from_millis(320), turn_shut: std::time::Duration::from_millis(200), step: std::time::Duration::from_millis(34), within: std::time::Duration::from_millis(400), item: std::time::Duration::from_millis(240), item_rise: 6.0, sweep_wait: std::time::Duration::from_millis(90), sweep: std::time::Duration::from_millis(520), light_wait: std::time::Duration::from_millis(330), light: std::time::Duration::from_millis(380), light_out: std::time::Duration::from_millis(100), unlit: 0.45 };
    /// The opening motion at the size `rows`.
    pub const MOTION_ROWS: Pace = Pace { open: 30.0, shut: 40.0, shut_wait: std::time::Duration::from_millis(0), come_wait: std::time::Duration::from_millis(0), come: std::time::Duration::from_millis(100), rise: 0.0, swap_wait: std::time::Duration::from_millis(0), swap: std::time::Duration::from_millis(75), leave_wait: std::time::Duration::from_millis(0), leave: std::time::Duration::from_millis(75), turn_open: std::time::Duration::from_millis(150), turn_shut: std::time::Duration::from_millis(100), step: std::time::Duration::from_millis(12), within: std::time::Duration::from_millis(100), item: std::time::Duration::from_millis(120), item_rise: 4.0, sweep_wait: std::time::Duration::from_millis(0), sweep: std::time::Duration::from_millis(200), light_wait: std::time::Duration::from_millis(100), light: std::time::Duration::from_millis(150), light_out: std::time::Duration::from_millis(75), unlit: 0.45 };
    /// The opening motion at the size `plate`.
    pub const MOTION_PLATE: Pace = Pace { open: 0.0, shut: 0.0, shut_wait: std::time::Duration::from_millis(0), come_wait: std::time::Duration::from_millis(0), come: std::time::Duration::from_millis(120), rise: 0.0, swap_wait: std::time::Duration::from_millis(0), swap: std::time::Duration::from_millis(75), leave_wait: std::time::Duration::from_millis(0), leave: std::time::Duration::from_millis(75), turn_open: std::time::Duration::from_millis(100), turn_shut: std::time::Duration::from_millis(75), step: std::time::Duration::from_millis(8), within: std::time::Duration::from_millis(60), item: std::time::Duration::from_millis(75), item_rise: 4.0, sweep_wait: std::time::Duration::from_millis(0), sweep: std::time::Duration::from_millis(100), light_wait: std::time::Duration::from_millis(25), light: std::time::Duration::from_millis(100), light_out: std::time::Duration::from_millis(75), unlit: 0.45 };
    /// The opening motion at the size `window`.
    pub const MOTION_WINDOW: Pace = Pace { open: 0.0, shut: 0.0, shut_wait: std::time::Duration::from_millis(0), come_wait: std::time::Duration::from_millis(0), come: std::time::Duration::from_millis(150), rise: 0.0, swap_wait: std::time::Duration::from_millis(0), swap: std::time::Duration::from_millis(100), leave_wait: std::time::Duration::from_millis(0), leave: std::time::Duration::from_millis(100), turn_open: std::time::Duration::from_millis(150), turn_shut: std::time::Duration::from_millis(100), step: std::time::Duration::from_millis(34), within: std::time::Duration::from_millis(100), item: std::time::Duration::from_millis(100), item_rise: 4.0, sweep_wait: std::time::Duration::from_millis(0), sweep: std::time::Duration::from_millis(150), light_wait: std::time::Duration::from_millis(0), light: std::time::Duration::from_millis(150), light_out: std::time::Duration::from_millis(100), unlit: 0.45 };
    /// The opening motion at the size `sash`.
    pub const MOTION_SASH: Pace = Pace { open: 28.0, shut: 30.0, shut_wait: std::time::Duration::from_millis(0), come_wait: std::time::Duration::from_millis(0), come: std::time::Duration::from_millis(0), rise: 0.0, swap_wait: std::time::Duration::from_millis(0), swap: std::time::Duration::from_millis(0), leave_wait: std::time::Duration::from_millis(0), leave: std::time::Duration::from_millis(0), turn_open: std::time::Duration::from_millis(0), turn_shut: std::time::Duration::from_millis(0), step: std::time::Duration::from_millis(0), within: std::time::Duration::from_millis(0), item: std::time::Duration::from_millis(0), item_rise: 0.0, sweep_wait: std::time::Duration::from_millis(0), sweep: std::time::Duration::from_millis(0), light_wait: std::time::Duration::from_millis(0), light: std::time::Duration::from_millis(0), light_out: std::time::Duration::from_millis(0), unlit: 0.45 };
    /// The opening motion at the size `shelf`.
    pub const MOTION_SHELF: Pace = Pace { open: 16.25, shut: 16.25, shut_wait: std::time::Duration::from_millis(0), come_wait: std::time::Duration::from_millis(0), come: std::time::Duration::from_millis(0), rise: 0.0, swap_wait: std::time::Duration::from_millis(0), swap: std::time::Duration::from_millis(0), leave_wait: std::time::Duration::from_millis(0), leave: std::time::Duration::from_millis(0), turn_open: std::time::Duration::from_millis(0), turn_shut: std::time::Duration::from_millis(0), step: std::time::Duration::from_millis(0), within: std::time::Duration::from_millis(0), item: std::time::Duration::from_millis(0), item_rise: 0.0, sweep_wait: std::time::Duration::from_millis(0), sweep: std::time::Duration::from_millis(0), light_wait: std::time::Duration::from_millis(0), light: std::time::Duration::from_millis(0), light_out: std::time::Duration::from_millis(0), unlit: 0.45 };
    /// Every size of the opening motion by its table key.
    #[cfg(any(test, feature = "testing", feature = "inspect"))]
    #[doc(hidden)]
    pub const MOTIONS: [(&str, Pace); 6] = [("device", MOTION_DEVICE), ("rows", MOTION_ROWS), ("plate", MOTION_PLATE), ("window", MOTION_WINDOW), ("sash", MOTION_SASH), ("shelf", MOTION_SHELF)];
    /// Every shadow by its table key (`md`, `inset-sm`, `glow-xs`): `standard::shadow` finds it here.
    pub const SHADOWS: [(&str, &[ShadowLayer]); 11] = [("2xs", scale::SHADOW_2XS), ("xs", scale::SHADOW_XS), ("sm", scale::SHADOW_SM), ("md", scale::SHADOW_MD), ("lg", scale::SHADOW_LG), ("xl", scale::SHADOW_XL), ("2xl", scale::SHADOW_2XL), ("float", scale::SHADOW_FLOAT), ("inset-2xs", scale::INSET_SHADOW_2XS), ("inset-sm", scale::INSET_SHADOW_SM), ("glow-xs", scale::GLOW_XS)];

    impl Radius {
        /// Radius in logical pixels.
        pub const fn px(self) -> f32 {
            match self {
                Radius::Mark => 2.0, // rounded-xs
                Radius::Control => 7.0, // rounded-sm
                Radius::Tray => 9.0, // rounded-md
                Radius::Panel => 14.0, // rounded-lg
                Radius::Dialog => 16.0, // rounded-xl
            }
        }
    }

    /// `block-seam`: `px`.
    #[doc(hidden)]
    pub const BLOCK_SEAM: f32 = 1.0;
    /// `dialog-l-w`: `72 + 72 + 24 + 24 + 8 + 5`.
    #[doc(hidden)]
    pub const DIALOG_L_W: f32 = 820.0;
    /// `dialog-m-w`: `72 + 24 + 24 + 10 + 5`.
    #[doc(hidden)]
    pub const DIALOG_M_W: f32 = 540.0;
    /// `dialog-w`: `10 + 10 + 10 + 10 + 10 + 10 + 10 + 10 + 10 + 10 + 5`.
    pub const DIALOG_W: f32 = 420.0;
    /// `field-short-w`: `24 + 1`.
    #[doc(hidden)]
    pub const FIELD_SHORT_W: f32 = 100.0;
    /// `form-label-w`: `10 + 10 + 10 + 7 + 0.5`.
    pub const FORM_LABEL_W: f32 = 150.0;
    /// `icon`: `4`.
    pub const ICON: f32 = 16.0;
    /// `list-w`: `24 + 24 + 14 + 0.5`.
    pub const LIST_W: f32 = 250.0;
    /// `mark-round-min-h`: `1 + px`.
    #[doc(hidden)]
    pub const MARK_ROUND_MIN_H: f32 = 5.0;
    /// `mark-round-min-w`: `1`.
    #[doc(hidden)]
    pub const MARK_ROUND_MIN_W: f32 = 4.0;
    /// `mark-seam`: `px`.
    #[doc(hidden)]
    pub const MARK_SEAM: f32 = 1.0;
    /// `menu-min-w`: `10 + 10 + 10 + 10 + 10`.
    pub const MENU_MIN_W: f32 = 200.0;
    /// `nav-w`: `24 + 16 + 4`.
    #[doc(hidden)]
    pub const NAV_W: f32 = 176.0;
    /// `plate-pad`: `2`.
    pub const PLATE_PAD: f32 = 8.0;
    /// `screen-gap`: `1`.
    pub const SCREEN_GAP: f32 = 4.0;
    /// `select-w`: `24 + 5 + 0.5`.
    #[doc(hidden)]
    pub const SELECT_W: f32 = 118.0;
    /// `settings-h`: `72 + 72 + 14`.
    #[doc(hidden)]
    pub const SETTINGS_H: f32 = 632.0;
    /// `settings-w`: `72 + 72 + 72 + 14`.
    #[doc(hidden)]
    pub const SETTINGS_W: f32 = 920.0;
    /// `slider-label-w`: `16 + 4`.
    #[doc(hidden)]
    pub const SLIDER_LABEL_W: f32 = 80.0;
    /// `slider-w`: `24 + 16 + 10`.
    #[doc(hidden)]
    pub const SLIDER_W: f32 = 200.0;
    /// `tray-pad`: `0.5`.
    pub const TRAY_PAD: f32 = 2.0;
    /// `value-w`: `14 + 0.5`.
    #[doc(hidden)]
    pub const VALUE_W: f32 = 58.0;

    /// Every named measure by its table key (`list-w`).
    #[cfg(any(test, feature = "inspect"))]
    #[doc(hidden)]
    pub const VALUES: [(&str, f32); 22] = [("block-seam", BLOCK_SEAM), ("dialog-l-w", DIALOG_L_W), ("dialog-m-w", DIALOG_M_W), ("dialog-w", DIALOG_W), ("field-short-w", FIELD_SHORT_W), ("form-label-w", FORM_LABEL_W), ("icon", ICON), ("list-w", LIST_W), ("mark-round-min-h", MARK_ROUND_MIN_H), ("mark-round-min-w", MARK_ROUND_MIN_W), ("mark-seam", MARK_SEAM), ("menu-min-w", MENU_MIN_W), ("nav-w", NAV_W), ("plate-pad", PLATE_PAD), ("screen-gap", SCREEN_GAP), ("select-w", SELECT_W), ("settings-h", SETTINGS_H), ("settings-w", SETTINGS_W), ("slider-label-w", SLIDER_LABEL_W), ("slider-w", SLIDER_W), ("tray-pad", TRAY_PAD), ("value-w", VALUE_W)];

    /// The named measures as the live token table has them (feature `inspect`): a place that asks
    /// `live::list_w()` follows an edit of the table without a rebuild. The constant (`LIST_W`)
    /// stays for `const` contexts; without a live table the function is the constant.
    pub mod live {
        use super::super::value;

        /// `block-seam` now ([`BLOCK_SEAM`](super::BLOCK_SEAM)).
        #[doc(hidden)]
        pub fn block_seam() -> f32 { value("block-seam", super::BLOCK_SEAM) }

        /// `dialog-l-w` now ([`DIALOG_L_W`](super::DIALOG_L_W)).
        #[doc(hidden)]
        pub fn dialog_l_w() -> f32 { value("dialog-l-w", super::DIALOG_L_W) }

        /// `dialog-m-w` now ([`DIALOG_M_W`](super::DIALOG_M_W)).
        #[doc(hidden)]
        pub fn dialog_m_w() -> f32 { value("dialog-m-w", super::DIALOG_M_W) }

        /// `dialog-w` now ([`DIALOG_W`](super::DIALOG_W)).
        pub fn dialog_w() -> f32 { value("dialog-w", super::DIALOG_W) }

        /// `field-short-w` now ([`FIELD_SHORT_W`](super::FIELD_SHORT_W)).
        #[doc(hidden)]
        pub fn field_short_w() -> f32 { value("field-short-w", super::FIELD_SHORT_W) }

        /// `form-label-w` now ([`FORM_LABEL_W`](super::FORM_LABEL_W)).
        pub fn form_label_w() -> f32 { value("form-label-w", super::FORM_LABEL_W) }

        /// `icon` now ([`ICON`](super::ICON)).
        pub fn icon() -> f32 { value("icon", super::ICON) }

        /// `list-w` now ([`LIST_W`](super::LIST_W)).
        pub fn list_w() -> f32 { value("list-w", super::LIST_W) }

        /// `mark-round-min-h` now ([`MARK_ROUND_MIN_H`](super::MARK_ROUND_MIN_H)).
        #[doc(hidden)]
        pub fn mark_round_min_h() -> f32 { value("mark-round-min-h", super::MARK_ROUND_MIN_H) }

        /// `mark-round-min-w` now ([`MARK_ROUND_MIN_W`](super::MARK_ROUND_MIN_W)).
        #[doc(hidden)]
        pub fn mark_round_min_w() -> f32 { value("mark-round-min-w", super::MARK_ROUND_MIN_W) }

        /// `mark-seam` now ([`MARK_SEAM`](super::MARK_SEAM)).
        #[doc(hidden)]
        pub fn mark_seam() -> f32 { value("mark-seam", super::MARK_SEAM) }

        /// `menu-min-w` now ([`MENU_MIN_W`](super::MENU_MIN_W)).
        pub fn menu_min_w() -> f32 { value("menu-min-w", super::MENU_MIN_W) }

        /// `nav-w` now ([`NAV_W`](super::NAV_W)).
        #[doc(hidden)]
        pub fn nav_w() -> f32 { value("nav-w", super::NAV_W) }

        /// `plate-pad` now ([`PLATE_PAD`](super::PLATE_PAD)).
        pub fn plate_pad() -> f32 { value("plate-pad", super::PLATE_PAD) }

        /// `screen-gap` now ([`SCREEN_GAP`](super::SCREEN_GAP)).
        pub fn screen_gap() -> f32 { value("screen-gap", super::SCREEN_GAP) }

        /// `select-w` now ([`SELECT_W`](super::SELECT_W)).
        #[doc(hidden)]
        pub fn select_w() -> f32 { value("select-w", super::SELECT_W) }

        /// `settings-h` now ([`SETTINGS_H`](super::SETTINGS_H)).
        #[doc(hidden)]
        pub fn settings_h() -> f32 { value("settings-h", super::SETTINGS_H) }

        /// `settings-w` now ([`SETTINGS_W`](super::SETTINGS_W)).
        #[doc(hidden)]
        pub fn settings_w() -> f32 { value("settings-w", super::SETTINGS_W) }

        /// `slider-label-w` now ([`SLIDER_LABEL_W`](super::SLIDER_LABEL_W)).
        #[doc(hidden)]
        pub fn slider_label_w() -> f32 { value("slider-label-w", super::SLIDER_LABEL_W) }

        /// `slider-w` now ([`SLIDER_W`](super::SLIDER_W)).
        #[doc(hidden)]
        pub fn slider_w() -> f32 { value("slider-w", super::SLIDER_W) }

        /// `tray-pad` now ([`TRAY_PAD`](super::TRAY_PAD)).
        pub fn tray_pad() -> f32 { value("tray-pad", super::TRAY_PAD) }

        /// `value-w` now ([`VALUE_W`](super::VALUE_W)).
        #[doc(hidden)]
        pub fn value_w() -> f32 { value("value-w", super::VALUE_W) }
    }

    /// `block`: `rounded-xs`, `h-block`, `pl-2`, `pr-2`, `gap-px`, text inset `2`, `text-sm`, `font-semibold`.
    pub const BLOCK: Kind = Kind { radius: Radius::Mark, height: 31.0, pad_left: 8.0, pad_right: 8.0, margin: 8.0, gap: 1.0 };
    /// `button`: `rounded-sm`, `h-6`, `pl-2.5`, `pr-2.5`, `gap-1`, text inset `2`, `text-sm`, `font-medium`.
    pub const BUTTON: Kind = Kind { radius: Radius::Control, height: 24.0, pad_left: 10.0, pad_right: 10.0, margin: 8.0, gap: 4.0 };
    /// `button-in-tray`: `rounded-sm`, `h-6`, `pl-2`, `pr-2`, `gap-0.5`, text inset `2`, `text-sm`, `font-medium`.
    pub const BUTTON_IN_TRAY: Kind = Kind { radius: Radius::Control, height: 24.0, pad_left: 8.0, pad_right: 8.0, margin: 8.0, gap: 2.0 };
    /// `chip`: `rounded-sm`, `h-6`, `pl-2`, `pr-2`, `gap-1`, text inset `2`, `text-sm`, `font-medium`.
    pub const CHIP: Kind = Kind { radius: Radius::Control, height: 24.0, pad_left: 8.0, pad_right: 8.0, margin: 8.0, gap: 4.0 };
    /// `dialog`: `rounded-xl`, `h-10`, `pl-4`, `pr-4`, `gap-2`, text inset `0`, `text-base`, `font-semibold`.
    pub const DIALOG: Kind = Kind { radius: Radius::Dialog, height: 40.0, pad_left: 16.0, pad_right: 16.0, margin: 0.0, gap: 8.0 };
    /// `field`: `rounded-sm`, `h-6`, `pl-2`, `pr-2`, `gap-2`, text inset `2`, `text-sm`, `font-medium`.
    pub const FIELD: Kind = Kind { radius: Radius::Control, height: 24.0, pad_left: 8.0, pad_right: 8.0, margin: 8.0, gap: 8.0 };
    /// `form-row`: `rounded-sm`, `h-8`, `pl-6`, `pr-6`, `gap-3`, text inset `0`.
    pub const FORM_ROW: Kind = Kind { radius: Radius::Control, height: 32.0, pad_left: 24.0, pad_right: 24.0, margin: 0.0, gap: 12.0 };
    /// `icon-key`: `rounded-sm`, `h-6`, `pl-1`, `pr-1`, `gap-1`, text inset `0`.
    pub const ICON_KEY: Kind = Kind { radius: Radius::Control, height: 24.0, pad_left: 4.0, pad_right: 4.0, margin: 0.0, gap: 4.0 };
    /// `list-row`: `rounded-sm`, `h-6`, `pl-3`, `pr-3`, `gap-px`, text inset `3`, `text-sm`, `font-medium`.
    pub const LIST_ROW: Kind = Kind { radius: Radius::Control, height: 24.0, pad_left: 12.0, pad_right: 12.0, margin: 12.0, gap: 1.0 };
    /// `list-row-tall`: `rounded-sm`, `h-9`, `pl-3`, `pr-3`, `gap-px`, text inset `3`, `text-base`, `font-medium`.
    pub const LIST_ROW_TALL: Kind = Kind { radius: Radius::Control, height: 36.0, pad_left: 12.0, pad_right: 12.0, margin: 12.0, gap: 1.0 };
    /// `mark`: `rounded-xs`, `h-mark`, `pl-1`, `pr-1`, `gap-px`, text inset `0`, `text-xs`, `font-medium`.
    pub const MARK: Kind = Kind { radius: Radius::Mark, height: 15.0, pad_left: 4.0, pad_right: 4.0, margin: 0.0, gap: 1.0 };
    /// `menu`: `rounded-md`, `h-menu`, `pl-2`, `pr-3`, `gap-menu-gap`, text inset `2`, `text-sm`, `font-medium`.
    pub const MENU: Kind = Kind { radius: Radius::Tray, height: 22.0, pad_left: 8.0, pad_right: 12.0, margin: 8.0, gap: 9.0 };
    /// `menu-row`: `rounded-sm`, `h-5`, `pl-2`, `pr-3`, `gap-0`, text inset `2`, `text-sm`, `font-medium`.
    pub const MENU_ROW: Kind = Kind { radius: Radius::Control, height: 20.0, pad_left: 8.0, pad_right: 12.0, margin: 8.0, gap: 0.0 };
    /// `panel`: `rounded-lg`, `h-10`, `pl-2`, `pr-2`, `gap-1`, text inset `0`, `text-xs`, `font-semibold`.
    pub const PANEL: Kind = Kind { radius: Radius::Panel, height: 40.0, pad_left: 8.0, pad_right: 8.0, margin: 0.0, gap: 4.0 };
    /// `row-button`: `rounded-sm`, `h-4`, `pl-2`, `pr-2`, `gap-2`, text inset `2`, `text-sm`, `font-medium`.
    pub const ROW_BUTTON: Kind = Kind { radius: Radius::Control, height: 16.0, pad_left: 8.0, pad_right: 8.0, margin: 8.0, gap: 8.0 };
    /// `switch`: `rounded-sm`, `h-4`, `pl-2`, `pr-0`, `gap-2`, text inset `0`, `text-sm`, `font-medium`.
    pub const SWITCH: Kind = Kind { radius: Radius::Control, height: 16.0, pad_left: 8.0, pad_right: 0.0, margin: 0.0, gap: 8.0 };
    /// `tip`: `rounded-sm`, `h-4`, `pl-2`, `pr-2`, `gap-0`, text inset `0`, `text-sm`, `font-medium`.
    pub const TIP: Kind = Kind { radius: Radius::Control, height: 16.0, pad_left: 8.0, pad_right: 8.0, margin: 0.0, gap: 0.0 };
    /// `tray`: `rounded-md`, `h-7`, `pl-0.5`, `pr-0.5`, `gap-0.5`, text inset `0`.
    pub const TRAY: Kind = Kind { radius: Radius::Tray, height: 28.0, pad_left: 2.0, pad_right: 2.0, margin: 0.0, gap: 2.0 };

    /// The whole table of kinds: name and measure (tests of form, the reference check, live tokens).
    #[cfg(any(test, feature = "testing", feature = "inspect"))]
    #[doc(hidden)]
    pub const TABLE: [(&str, Kind); 18] = [("block", BLOCK), ("button", BUTTON), ("button in tray", BUTTON_IN_TRAY), ("chip", CHIP), ("dialog", DIALOG), ("field", FIELD), ("form row", FORM_ROW), ("icon key", ICON_KEY), ("list row", LIST_ROW), ("list row tall", LIST_ROW_TALL), ("mark", MARK), ("menu", MENU), ("menu row", MENU_ROW), ("panel", PANEL), ("row button", ROW_BUTTON), ("switch", SWITCH), ("tip", TIP), ("tray", TRAY)];
}
pub use tokens::*;
// @tokens-end

/// Leading of a type size from the table (`text.*.leading`): the step whose size is
/// nearest. Every text — parts, the measure and canvases — takes its line height here, so a
/// canvas word stands in the same line as the same word in a part (iced's canvas default is 1.2,
/// its widgets' 1.3).
pub fn leading(size: f32) -> f32 {
    // The steps as they are now: a live `text-sm` of 12 px still finds its own leading.
    let mut best = step(0);
    for index in 1..TEXT_SCALE.len() {
        let now = step(index);
        if (now.size - size).abs() < (best.size - size).abs() {
            best = now;
        }
    }
    best.leading
}

/// Line height of a type size for iced text (`leading` × size).
pub fn line_height(size: f32) -> iced::widget::text::LineHeight {
    iced::widget::text::LineHeight::Relative(leading(size))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live part tokens: a part asks with its constant and gets the table's number; only
    /// what differs is kept; `None` is the built-in numbers again. Without `inspect` there is no
    /// live table at all, and every accessor is the constant.
    #[test]
    fn a_live_table_changes_what_the_parts_ask_for() {
        assert_eq!(BUTTON.live(), BUTTON);
        assert_eq!(text(scale::TEXT_SM), scale::TEXT_SM);
        assert_eq!(duration(scale::DURATION_180), scale::DURATION_180);
        #[cfg(feature = "inspect")]
        {
            let live = LiveTokens {
                kinds: vec![
                    (
                        "button".to_owned(),
                        Kind {
                            height: 28.0,
                            ..BUTTON
                        },
                    ),
                    ("button-in-tray".to_owned(), BUTTON_IN_TRAY),
                ],
                radii: vec![(Radius::Control, 5.0)],
                text: vec![(
                    "sm".to_owned(),
                    TextStep {
                        size: 12.0,
                        leading: 1.5,
                        tracking: 0.0,
                    },
                )],
                durations: vec![("180".to_owned(), std::time::Duration::from_millis(90))],
                eases: vec![("out".to_owned(), [0.1, 0.2, 0.3, 0.4])],
                values: vec![("slider-w".to_owned(), 240.0)],
                ..LiveTokens::default()
            };
            follow_tokens(Some(live));
            assert_eq!(BUTTON.live().height, 28.0);
            assert_eq!(BUTTON_IN_TRAY.live(), BUTTON_IN_TRAY, "unchanged");
            assert_eq!(
                (Radius::Control.live(), Radius::Tray.live()),
                (5.0, Radius::Tray.px())
            );
            assert_eq!(BUTTON.live_r(), 5.0);
            assert_eq!(text(scale::TEXT_SM), 12.0);
            assert_eq!(leading(12.0), 1.5, "the live step finds its own leading");
            assert_eq!(text(scale::TEXT_BASE), scale::TEXT_BASE);
            assert_eq!(duration(scale::DURATION_180).as_millis(), 90);
            assert_eq!(ease(scale::EASE_OUT), [0.1, 0.2, 0.3, 0.4]);
            assert_eq!(iced::border::Radius::from(Radius::Control).top_left, 5.0);
            assert_eq!(
                MENU_MIN_W, SLIDER_W,
                "the same number, told apart by the key"
            );
            assert_eq!(
                (super::live::slider_w(), super::live::menu_min_w()),
                (240.0, MENU_MIN_W)
            );
            follow_tokens(None);
            assert_eq!(super::live::slider_w(), SLIDER_W);
            assert_eq!(
                (BUTTON.live(), text(scale::TEXT_SM)),
                (BUTTON, scale::TEXT_SM)
            );
        }
    }

    /// Every kind differs from every other: a part asks with its constant, so two kinds with the
    /// same numbers could not follow the table apart (the generator would have to name them).
    #[test]
    fn every_kind_is_its_own() {
        for (i, (a, x)) in TABLE.iter().enumerate() {
            for (b, y) in &TABLE[i + 1..] {
                assert_ne!(x, y, "{a} and {b}: the same numbers");
            }
        }
    }

    /// Leading comes from the table by the nearest size step.
    #[test]
    fn leading_is_the_nearest_steps() {
        for (size, leading) in TEXT_SCALE.iter().zip(LEADING_SCALE) {
            assert_eq!(super::leading(*size), leading);
        }
        assert_eq!(super::leading(12.0), super::leading(11.0));
        assert_eq!(super::leading(40.0), *LEADING_SCALE.last().expect("scale"));
    }

    #[test]
    fn the_steps_of_the_radius_scale() {
        let px: Vec<f32> = Radius::ALL.iter().map(|r| r.px()).collect();
        assert_eq!(px, [2.0, 7.0, 9.0, 14.0, 16.0]);
    }

    #[test]
    fn no_kind_is_a_capsule() {
        for (name, kind) in TABLE {
            assert!(
                kind.r() * 2.0 < kind.height,
                "{name}: radius {} at height {} is a capsule",
                kind.r(),
                kind.height
            );
        }
    }

    #[test]
    fn inner_radius_is_outer_minus_the_pad() {
        assert_eq!(TRAY.r() - TRAY_PAD, BUTTON_IN_TRAY.r());
        assert_eq!(TRAY.height, 28.0);
    }

    #[test]
    fn the_numbers_of_the_document() {
        assert_eq!(BLOCK.height, 31.0);
        assert_eq!(MARK.height, 15.0);
        assert_eq!(ROW_BUTTON.height, 16.0);
        const { assert!(ROW_BUTTON.height <= LIST_ROW.height - 4.0) };
        assert_eq!((BUTTON.pad_left, BUTTON.pad_right), (10.0, 10.0));
        assert_eq!((ROW_BUTTON.pad_left, ROW_BUTTON.pad_right), (8.0, 8.0));
        assert_eq!(CHIP.height, 24.0);
    }

    fn at(x: f32) -> Rectangle {
        Rectangle {
            x,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        }
    }

    /// The origin holds while the guard lives; a nested one restores the previous.
    #[test]
    fn the_canvas_origin_lasts_while_the_guard_lives() {
        let origin = || CANVAS.with(Cell::get);
        assert_eq!(origin(), None);
        {
            let _outer = canvas_at(at(3.0));
            {
                let _inner = canvas_at(at(7.0));
                assert_eq!(origin(), Some(Point::new(7.0, 0.0)));
            }
            assert_eq!(origin(), Some(Point::new(3.0, 0.0)));
        }
        assert_eq!(origin(), None);
    }

    /// Snapping without a started canvas is a programming error: it panics in debug builds.
    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "canvas_at")]
    fn snapping_outside_a_canvas_is_caught() {
        // A canvas that has already finished drawing does not count.
        drop(canvas_at(at(3.0)));
        let _ = snap_canvas(at(0.0));
    }
}
