//! The state rule: the background of a state is a step from the resting color in a
//! chosen direction (darker, lighter, toward a color) up to the strength "quiet /
//! clear / strong". The mix share is not picked by hand: the code finds the
//! smallest one at which the contrast to the rest reaches that strength (measured
//! by the ink contrast function, on the exact color). Ink on top is then fitted
//! to the new background with `ink::fit`.
//!
//! The kit's parts follow this rule; an application can step its own colours with [`step`].

use iced::Color;
/// The strength of a state step: quiet, clear, strong.
pub use lumora_fx::material::Step;

use super::ink::{self, TEXT_MIN};
use super::oklch;
use super::scheme::{self as look, Look};
use crate::theme;

/// Where a state steps from the resting color.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Toward {
    /// Toward black.
    Darker,
    /// Toward white.
    Lighter,
    /// Toward a color: the role color of a sound, the ivory of a key.
    Hue(Color),
}

impl Toward {
    fn target(self) -> Color {
        match self {
            Self::Darker => Color::BLACK,
            Self::Lighter => Color::WHITE,
            Self::Hue(color) => color,
        }
    }
}

/// Threshold of a strength, as contrast of the state background to the rest: "quiet" is noticeable
/// (1.2), "clear" is 1.5, "strong" is the WCAG 1.4.11 graphics level (3).
pub const fn floor(strength: Step) -> f32 {
    match strength {
        Step::Off => 1.0,
        Step::Quiet => 1.2,
        Step::Clear => 1.5,
        Step::Strong => 3.0,
    }
}

/// Whether state background `lit` reaches strength `strength` against rest `rest`.
pub fn holds(lit: Color, rest: Color, strength: Step) -> bool {
    ink::contrast(lit, rest) >= floor(strength)
}

/// `rest` moved `n` / 255 of the way `toward`, in OKLCH (see [`step`]).
fn stepped(rest: Color, toward: Toward, n: u32) -> Color {
    let share = n as f32 / 255.0;
    match toward {
        Toward::Darker => oklch::toward_lightness(rest, 0.0, share),
        Toward::Lighter => oklch::toward_lightness(rest, 1.0, share),
        Toward::Hue(color) => oklch::mix(rest, color, share),
    }
}

/// State background: the smallest share of the direction over the rest (step 1/255, screen
/// precision) at which the contrast to the rest reaches the strength. If even the full share does
/// not, the direction's color: there is nothing stronger.
///
/// The step is taken in OKLCH: toward black or white it moves lightness
/// and keeps the hue, toward a colour it mixes in OKLab. A step in sRGB washed a tinted rest out and
/// turned its hue; this one looks the same size on every hue and in every theme.
pub fn step(rest: Color, toward: Toward, strength: Step) -> Color {
    if strength == Step::Off {
        return rest;
    }
    step_to(rest, toward, floor(strength))
}

/// The hover step of `rest` toward `toward`: to the look's own floor for a part under the mouse
/// (`Options::hover_floor`; [`HOVER`] by default).
pub(crate) fn hover_step(rest: Color, toward: Toward) -> Color {
    step_to(rest, toward, look::with(|look| look.choice.hover_floor))
}

/// [`step`] to the contrast `least` rather than a named strength.
fn step_to(rest: Color, toward: Toward, least: f32) -> Color {
    let target = toward.target();
    let at = |n: u32| stepped(rest, toward, n);
    let ok = |n: u32| ink::contrast(at(n), rest) >= least;
    if !ok(255) {
        let mut full = target;
        full.a = 1.0;
        return full;
    }
    // Contrast to the rest grows with the share (toward black, white or a color, each channel moves
    // one way); find the middle by binary search.
    let (mut low, mut high) = (0, 255);
    while low < high {
        let middle = (low + high) / 2;
        if ok(middle) {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    at(low)
}

// ---------------------------------------------------------------------------------------------
// The kit's parts on the rule: buttons, keys, pads, sliders, fields.
// ---------------------------------------------------------------------------------------------

/// The place on a part where its ink sits: the resting colors come from the look. A gradient has two
/// colors, and the ink must hold on both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Spot {
    /// Plate of a button with a word, and of a chosen item (`materials.plate`).
    Plate,
    /// Body of a pad, tile or card (`materials.ctl`).
    Ctl,
    /// Body of a knob (`materials.knob`).
    Knob,
    /// Recessed tray (`materials.tray`).
    Tray,
    /// A button that is on, a number plate (`materials.on`).
    On,
    /// Track of a slider or volume bar (`materials.track`).
    Track,
    /// Text input field (`colors.workspace`).
    Workspace,
    /// Fill of the main button: the selection color (`colors.accent_fill`).
    Accent,
    /// A dangerous button: the window surface, or its own plate where `danger` does not hold on the
    /// surface ([`danger`]).
    Danger,
    /// A button of a [`Tone`] that is off: the window surface, or its own plate where the signal
    /// colour does not hold on the surface ([`signal`]). A neutral one is the `Danger` place.
    Signal(Tone),
    /// No backing of its own, directly on the panel (a text tab, an unchosen chip, a list row): the
    /// spread of the material's background (`Look.ground`), also when dimmed.
    Raise,
    /// Plate of a tab group (`colors.tab`).
    Tab,
    /// A chosen chip: 16 % of the selection color on the panel.
    SelTint,
}

impl Spot {
    /// Resting colors of the place.
    pub fn rests(self, look: &Look) -> Grounds {
        let (m, c) = (&look.materials, &look.colors);
        match self {
            Self::Plate => Grounds::of(&m.plate),
            Self::Ctl => Grounds::of(&m.ctl),
            Self::Knob => Grounds::of(&m.knob),
            Self::Tray => Grounds::of(&[m.tray]),
            Self::On => Grounds::of(&[m.on]),
            Self::Track => Grounds::of(&[m.track]),
            Self::Workspace => Grounds::of(&[c.workspace]),
            Self::Accent => Grounds::of(&[main_fill(look)]),
            Self::Danger => Grounds::of(&[danger(look).under(look)]),
            Self::Signal(tone) => {
                let colour = tone.colour(look).unwrap_or(look.colors.danger);
                Grounds::of(&[signal(look, colour).under(look)])
            }
            Self::Raise => Grounds::of(&crate::scheme::ink_grounds(
                look.ground,
                look.veil,
                look.choice.recede,
            )),
            Self::Tab => Grounds::of(&[c.tab]),
            Self::SelTint => Grounds::of(&[sel_tint(look)]),
        }
    }
}

/// How a clickable part shows the mouse on its place; this decides the backgrounds of its ink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Shows {
    /// The place does not change: hover brightens the outline, halo, lift or light (light is not ink).
    Still,
    /// A highlight layer under the mouse and the press circle over it.
    Layer,
    /// The body lightens toward the text color (knob).
    Lift,
    /// A lit button: the `on` backing with light from inside (lamp, `light::lit_on`) and the press circle.
    Lamp,
    /// Layer and circle come from signal ink (`danger` of a dangerous button, [`away`]): on dark
    /// toward black, on light like [`Layer`](Shows::Layer).
    Away,
    /// Only the press circle, no hover layer: a tab (the word brightens on hover), a chosen chip.
    Circle,
    /// Only the hover layer, no circle: a list or menu row (it selects rather than acts like a
    /// button), a value field.
    Row,
}

/// Backgrounds under ink, without heap: a place has at most two colors, twice that in a state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grounds {
    colors: [Color; Self::MAX],
    len: usize,
}

impl Grounds {
    const MAX: usize = 8;

    /// Collects `colors` into a list (colors beyond the eighth are dropped).
    pub fn of(colors: &[Color]) -> Self {
        let mut out = Self {
            colors: [Color::BLACK; Self::MAX],
            len: 0,
        };
        for color in colors {
            out.push(*color);
        }
        out
    }

    /// A color beyond eight is not added: the kit's places have no more than six.
    pub fn push(&mut self, color: Color) {
        if let Some(slot) = self.colors.get_mut(self.len) {
            *slot = color;
            self.len += 1;
        }
    }

    /// The colors added so far.
    pub fn as_slice(&self) -> &[Color] {
        &self.colors[..self.len]
    }

    fn map(&self, paint: impl Fn(Color) -> Color) -> Self {
        let mut out = Self::of(&[]);
        for color in self.as_slice() {
            out.push(paint(*color));
        }
        out
    }

    fn extend(&mut self, more: &Self) {
        for color in more.as_slice() {
            self.push(*color);
        }
    }
}

/// Opaque result of color `top` (using its alpha) over `under`.
pub fn over(top: Color, under: Color) -> Color {
    let mut out = theme::mix(under, solid(top), top.a);
    out.a = 1.0;
    out
}

/// The highlight layer under the mouse over place `rests`: the highlight color of the material
/// (`materials.hover`, a direction: lighter in dark themes, darker in the light one) with the
/// smallest share at which every color of the place steps "quiet" (1.2 : 1).
pub fn hover_layer(look: &Look, rests: &Grounds) -> Color {
    layer_of(look.materials.hover, rests, look.choice.hover_floor)
}

/// Highlight layer of color `hover` over place `rests`, standing `least` from each (see
/// [`hover_layer`]).
fn layer_of(hover: Color, rests: &Grounds, least: f32) -> Color {
    let toward = solid(hover);
    let holds = |n: u32| {
        let layer = share(toward, n);
        rests
            .as_slice()
            .iter()
            .all(|rest| ink::contrast(over(layer, *rest), *rest) >= least)
    };
    let n = if holds(255) {
        let (mut low, mut high) = (0, 255);
        while low < high {
            let middle = (low + high) / 2;
            if holds(middle) {
                high = middle;
            } else {
                low = middle + 1;
            }
        }
        low
    } else {
        255
    };
    share(toward, n)
}

/// Color `color` without transparency.
fn solid(color: Color) -> Color {
    let mut out = color;
    out.a = 1.0;
    out
}

/// Color `color` at `n` / 255 alpha: a state layer over a place.
fn share(color: Color, n: u32) -> Color {
    let mut out = color;
    out.a = n as f32 / 255.0;
    out
}

/// Step strength under the mouse for the kit's parts: "quiet".
pub const HOVER: Step = Step::Quiet;
/// Strength of the pressed step: «clear», one step past hover.
pub const PRESSED: Step = Step::Clear;
/// Strength of a lit step: a part that something running lights in a colour of its own steps
/// «clear» toward it, the same in every theme and material.
pub const LIT: Step = Step::Clear;

/// The fill of a part at rest `rest` lit by `hue` (a colour of its own, such as the colour of what
/// lights it): a [`LIT`] step toward the hue. Lit is a state of the part, not a light of the
/// material: it looks the same in every theme and material, and Glow does not change it.
pub fn lit(rest: Color, hue: Color) -> Color {
    step(rest, Toward::Hue(hue), LIT)
}
/// How far a disabled part fades toward its ground, in OKLab: half way, so it is still there but
/// plainly not alive (WCAG 1.4.3 leaves disabled parts out of the contrast rule).
pub(crate) const DISABLED_SHARE: f32 = 0.5;

// ---------------------------------------------------------------------------------------------
// One state for every part: the CSS pseudo-classes `:hover`, `:active`, `:disabled` and `:checked`.
// ---------------------------------------------------------------------------------------------

/// What the mouse and the action do to a part right now, like the CSS pseudo-classes `:hover`,
/// `:active` and `:disabled`. Every part of the kit reads its state as one of these; whether it is
/// switched on (`:checked`) is the separate flag of [`Pseudo`]. There is no `:focus-visible`: the
/// kit does not draw a keyboard state of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Status {
    /// Nothing happens to it.
    #[default]
    Rest,
    /// Under the mouse (`:hover`).
    Hover,
    /// Held down (`:active`); it is under the mouse as well.
    Pressed,
    /// Without an action (`:disabled`): it does not take the mouse.
    Disabled,
}

impl Status {
    /// Every state, in the order a catalog shows them.
    pub const ALL: [Self; 4] = [Self::Rest, Self::Hover, Self::Pressed, Self::Disabled];

    /// The state of a part from what it knows: whether it has an action, whether the mouse is over
    /// it and whether it is held down. Without an action nothing else counts.
    pub const fn of(enabled: bool, hovered: bool, pressed: bool) -> Self {
        match (enabled, hovered, pressed) {
            (false, _, _) => Self::Disabled,
            (true, _, true) => Self::Pressed,
            (true, true, false) => Self::Hover,
            (true, false, false) => Self::Rest,
        }
    }

    /// Under the mouse: hovered or pressed.
    pub const fn is_hovered(self) -> bool {
        matches!(self, Self::Hover | Self::Pressed)
    }

    /// It has an action.
    pub const fn is_enabled(self) -> bool {
        !matches!(self, Self::Disabled)
    }

    /// `colour` of a part on the panel in this state: half of itself when the part is switched off. For
    /// a part painted by itself, with no row in the table of styles.
    pub(crate) fn dim(self, colour: Color) -> Color {
        if self.is_enabled() {
            colour
        } else {
            disabled(colour, crate::theme::panel())
        }
    }

    /// Its name, as a catalog column and a CSS selector say it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Rest => "rest",
            Self::Hover => "hover",
            Self::Pressed => "pressed",
            Self::Disabled => "disabled",
        }
    }
}

impl From<iced::widget::button::Status> for Status {
    fn from(status: iced::widget::button::Status) -> Self {
        use iced::widget::button::Status as Button;
        match status {
            Button::Active => Self::Rest,
            Button::Hovered => Self::Hover,
            Button::Pressed => Self::Pressed,
            Button::Disabled => Self::Disabled,
        }
    }
}

impl From<iced::widget::slider::Status> for Status {
    fn from(status: iced::widget::slider::Status) -> Self {
        use iced::widget::slider::Status as Slider;
        match status {
            Slider::Active => Self::Rest,
            Slider::Hovered => Self::Hover,
            Slider::Dragged => Self::Pressed,
        }
    }
}

impl From<Status> for iced::widget::button::Status {
    fn from(status: Status) -> Self {
        match status {
            Status::Rest => Self::Active,
            Status::Hover => Self::Hovered,
            Status::Pressed => Self::Pressed,
            Status::Disabled => Self::Disabled,
        }
    }
}

/// The whole state of a part: [`Status`] plus `:checked` — switched on, chosen, open, selected. One
/// flag for all of them, so a toggle, a chip, a tab and a segment say "on" the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Pseudo {
    status: Status,
    checked: bool,
}

impl Pseudo {
    /// A part in state `status`, switched on or not.
    pub const fn new(status: Status, checked: bool) -> Self {
        Self { status, checked }
    }

    /// Rest, hover, pressed or disabled.
    pub const fn status(self) -> Status {
        self.status
    }

    /// Switched on (`:checked`).
    pub const fn checked(self) -> bool {
        self.checked
    }

    /// The state of an iced toggler: its status and whether it is on.
    pub(crate) const fn of_toggler(status: iced::widget::toggler::Status) -> Self {
        use iced::widget::toggler::Status as Toggler;
        match status {
            Toggler::Active { is_toggled } => Self::new(Status::Rest, is_toggled),
            Toggler::Hovered { is_toggled } => Self::new(Status::Hover, is_toggled),
            Toggler::Disabled { is_toggled } => Self::new(Status::Disabled, is_toggled),
        }
    }

    /// The state of an iced checkbox: its status and whether it is ticked.
    pub(crate) const fn of_checkbox(status: iced::widget::checkbox::Status) -> Self {
        use iced::widget::checkbox::Status as Checkbox;
        match status {
            Checkbox::Active { is_checked } => Self::new(Status::Rest, is_checked),
            Checkbox::Hovered { is_checked } => Self::new(Status::Hover, is_checked),
            Checkbox::Disabled { is_checked } => Self::new(Status::Disabled, is_checked),
        }
    }
}

/// The colour of meaning a part takes, like the CSS classes `.btn-primary`, `.btn-success`,
/// `.btn-warning`, `.btn-danger`. A tone says what the part is about, not how it is drawn: a toggle
/// that is on lights in its tone, one that is off shows the tone in its word or icon only.
///
/// `Neutral` is the plain part with no colour of its own (`.btn`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Tone {
    /// No colour of its own: the material's light (`materials.on_glow`).
    #[default]
    Neutral,
    /// The selection colour (`colors.accent`).
    Accent,
    /// Something going on now (`colors.live`).
    Live,
    /// Something that needs attention (`colors.warning`).
    Warning,
    /// Something that cannot be taken back, or a fault (`colors.danger`).
    Danger,
    /// Colour `n` of a series (`colors.series[n]`, counted round): what belongs to one of several
    /// things told apart by colour, such as a line of a chart or a group of items.
    Series(u8),
}

impl Tone {
    /// Every signal tone, in the order a catalog shows them; the series tones are not listed: they
    /// are colours of the data, not of a state.
    pub const ALL: [Self; 5] = [
        Self::Neutral,
        Self::Accent,
        Self::Live,
        Self::Warning,
        Self::Danger,
    ];

    /// The signal colour of the tone in `look`; a neutral part has none.
    pub fn colour(self, look: &Look) -> Option<Color> {
        let c = &look.colors;
        match self {
            Self::Neutral => None,
            Self::Accent => Some(c.accent),
            Self::Live => Some(c.live),
            Self::Warning => Some(c.warning),
            Self::Danger => Some(c.danger),
            Self::Series(n) => Some(c.series[usize::from(n) % c.series.len()]),
        }
    }

    /// Its name, as a catalog row and a CSS class say it (a series tone: `series`, its number is the
    /// class's argument, like `.series-3`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Accent => "accent",
            Self::Live => "live",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Series(_) => "series",
        }
    }
}

/// The state colours of a filled part, all from its rest colour by one formula: hover and pressed are lightness steps in OKLCH of strength [`HOVER`] and
/// [`PRESSED`] away from the ground — so a lit part never sinks back into where it stands, as a
/// Tailwind 4 palette steps from 500 to 600 — and disabled is the rest half way to its ground. Because the steps are found by
/// contrast, they look the same size in every theme and on every hue.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct States {
    /// The color at rest.
    pub rest: Color,
    /// The color under the mouse.
    pub hover: Color,
    /// The color while pressed.
    pub pressed: Color,
    /// The color when disabled.
    pub disabled: Color,
}

impl States {
    /// States of a part of rest colour `rest` that stands on `ground`.
    pub fn of(rest: Color, ground: Color) -> Self {
        let toward = away_from(rest, ground);
        Self {
            rest,
            hover: hover_step(rest, toward),
            pressed: step(rest, toward, PRESSED),
            disabled: disabled(rest, ground),
        }
    }

    /// The colour of state `status`: the one formula every part reads.
    pub const fn at(&self, status: Status) -> Color {
        match status {
            Status::Rest => self.rest,
            Status::Hover => self.hover,
            Status::Pressed => self.pressed,
            Status::Disabled => self.disabled,
        }
    }
}

/// The way a state step goes from `rest` on `ground`: away from the ground (lighter when the rest is
/// lighter than it), so the contrast to the ground only grows. When that end has no room for a
/// «clear» step (a rest near white on a dark ground), the other way.
pub fn away_from(rest: Color, ground: Color) -> Toward {
    // Contrast to black grows with luminance: the lighter of the two has the larger one.
    let lighter = ink::contrast(rest, Color::BLACK) >= ink::contrast(solid(ground), Color::BLACK);
    let (first, second) = if lighter {
        (Toward::Lighter, Toward::Darker)
    } else {
        (Toward::Darker, Toward::Lighter)
    };
    if holds(step(rest, first, PRESSED), rest, PRESSED) {
        first
    } else {
        second
    }
}

/// A disabled colour: `color` `DISABLED_SHARE` of the way to its `ground` in OKLab. Alpha stays.
pub fn disabled(color: Color, ground: Color) -> Color {
    let mut out = oklch::mix(color, solid(ground), DISABLED_SHARE);
    out.a = color.a;
    out
}

/// All backgrounds under the ink of a part on place `rests`: at rest, under the mouse and with the
/// press circle (the frozen circle `materials.ripple_hold`; it spreads under the finger and covers
/// part of the letters). One ink holds on all of them, so letters do not jump on hover.
pub fn grounds(look: &Look, shows: Shows, rests: &Grounds) -> Grounds {
    let m = &look.materials;
    let mut out = *rests;
    match shows {
        Shows::Still => {}
        Shows::Lift => out.extend(&lifted(look, rests)),
        Shows::Lamp => {
            out.extend(&rests.map(|rest| over(m.ripple_hold, rest)));
            out.extend(&rests.map(|rest| super::light::lit_on(look, rest)));
        }
        Shows::Away => {
            let (layer, circle) = away(look, rests);
            let lit = rests.map(|rest| over(layer, rest));
            out.extend(&lit);
            out.extend(&lit.map(|under| over(circle, under)));
        }
        Shows::Layer => {
            let layer = hover_layer(look, rests);
            let lit = rests.map(|rest| over(layer, rest));
            out.extend(&lit);
            out.extend(&lit.map(|under| over(m.ripple_hold, under)));
        }
        Shows::Circle => out.extend(&rests.map(|rest| over(m.ripple_hold, rest))),
        Shows::Row => {
            let layer = hover_layer(look, rests);
            out.extend(&rests.map(|rest| over(layer, rest)));
        }
    }
    out
}

/// How much of its tone a part that is on lays over its place: buttons are flat — the
/// tone at this share and the ink in the tone, no light at any Glow. Light is for what is live.
pub(crate) const ON_SHARE: f32 = 0.18;

/// The share of a neutral part that is on (the main text colour as its tone): a tint as light as a
/// coloured one would read as the hover layer.
pub(crate) const NEUTRAL_ON_SHARE: f32 = 0.30;

/// How far a neutral part that is on stands from the same part under the mouse, at least: on is
/// not hover.
pub const NEUTRAL_ON_APART: f32 = 1.5;

/// How far a chosen chip stands from one that is not, at least, on a plate that leaves no room for
/// [`NEUTRAL_ON_APART`] (`own_tint`). Less will do for a chip: its neighbour is beside it to compare
/// with, while a toggle is told from its own hover by memory.
pub(crate) const CHIP_ON_APART: f32 = 1.25;

/// The tone of a part that is on: the signal colour of `tone`, the main text colour of a neutral
/// one (`Look::neutral`: the same `t1`, kept out of the reference sheets' ink override).
pub(crate) fn on_colour(look: &Look, tone: Tone) -> Color {
    tone.colour(look).unwrap_or(look.neutral)
}

/// `colour` at opacity `a`: the one place the flat-toggle rule sets a share.
fn at(colour: Color, opacity: f32) -> Color {
    Color {
        a: opacity,
        ..colour
    }
}

/// The least share of the hover layer over a neutral part that is on: the step under the mouse
/// gives way first when the main text would not read on it.
pub(crate) const ON_HOVER_LEAST: f32 = 0.025;

/// How a neutral part that is on is painted over `rests`: the share of the main text colour and
/// the hover layer over that. The word keeps its colour (`t1`) always, it is never turned over:
/// the share is [`NEUTRAL_ON_SHARE`] (raised while it does not stand [`NEUTRAL_ON_APART`] from the
/// place under the mouse); where the word would not hold 4.5 : 1 on the hover, first the hover layer
/// thins down to [`ON_HOVER_LEAST`], then the share falls — never below [`NEUTRAL_ON_APART`] from
/// hover. The press circle gives way the same ([`on_circle`]).
fn neutral_on(look: &Look, rests: &Grounds) -> (f32, Color) {
    let t1 = look.neutral;
    // On a material with a grain of its own the word stands on veins lighter than the mean: the
    // material's text floor (5.4), as for quiet text, AA on flat fills.
    let floor = crate::scheme::text_floor(&look.material, look.palette.cast);
    let hovered = rests.map(|rest| over(hover_layer(look, rests), rest));
    let lit = |share: f32| rests.map(|rest| over(at(t1, share), rest));
    let apart = |share: f32| {
        lit(share)
            .as_slice()
            .iter()
            .zip(hovered.as_slice())
            .all(|(on, hover)| ink::contrast(*on, *hover) >= NEUTRAL_ON_APART)
    };
    let reads = |share: f32, hover: Color| {
        let lit = lit(share);
        let under = lit.map(|rest| over(hover, rest));
        [lit, under]
            .iter()
            .flat_map(|grounds| grounds.as_slice().to_vec())
            // A hundredth over: the renderer rounds the blended ground to 8 bits.
            .all(|ground| ink::contrast(t1, ground) >= floor + 0.05)
    };
    // The hover layer over the lit part, thinned in steps of 0.01 until the word reads on it.
    let hover_for = |share: f32| {
        let full = hover_layer(look, &lit(share));
        let mut a = full.a;
        loop {
            let hover = at(full, a);
            if reads(share, hover) {
                return Some(hover);
            }
            if a <= ON_HOVER_LEAST {
                return None;
            }
            a = (a - 0.01).max(ON_HOVER_LEAST);
        }
    };
    let first = (0..=20)
        .map(|n| NEUTRAL_ON_SHARE + n as f32 * 0.02)
        .find(|share| apart(*share))
        .unwrap_or(NEUTRAL_ON_SHARE + 0.4);
    let mut share = first;
    let mut last = first;
    while share > 0.0 && apart(share) {
        if let Some(hover) = hover_for(share) {
            return (share, hover);
        }
        last = share;
        share -= 0.01;
    }
    let full = hover_layer(look, &lit(last));
    (last, at(full, ON_HOVER_LEAST.min(full.a)))
}

/// How far from the middle of a plate to a vein the plate under a word gets, at most (`own_tint`): the
/// measured 0.6 and a little over, for the word that lies on a lighter piece.
const UNDER_A_WORD: f32 = 2.0 / 3.0;

/// A part whose fill is a tint of its own ink — `ink` at `share`, with that ink on it: the share and
/// the held press circle at which the words read. As with a neutral part that is on, the words keep
/// their colour: the circle gives way first, then the fill, while it stands [`NEUTRAL_ON_APART`] from
/// `off`, the same part that is off. It holds on every vein of the plate, `rests`.
///
/// On a material whose veins are far apart no fill does: over the dark ones it is no lighter than
/// `off`, over the light ones the words do not read (Cognac). Where that would turn the words over,
/// from white to black, the part is judged by the plate as it is under a word, and may come as close to
/// `off` as [`CHIP_ON_APART`]. A word covers a piece of the plate, not one vein: the lightest piece
/// measured under the chips of Cognac is some 0.6 of the way from the `middle` of the plate to its
/// lightest vein ([`UNDER_A_WORD`]).
/// `None`: that is not enough either.
pub(crate) fn own_tint(
    look: &Look,
    ink: Color,
    share: f32,
    (rests, middle): (&Grounds, Color),
    off: Color,
) -> Option<(f32, Color)> {
    own_tint_on(look, ink, share, rests.as_slice(), off, NEUTRAL_ON_APART).or_else(|| {
        let lit = rests.map(|rest| over(at(ink, share), rest));
        let grounds = self::grounds(look, Shows::Circle, &lit);
        let fitted = ink::fit(ink, grounds.as_slice(), TEXT_MIN);
        if ink::contrast(fitted, ink) < TEXT_MIN {
            return None;
        }
        let under_a_word = rests.map(|vein| over(at(vein, UNDER_A_WORD), middle));
        let lightest = under_a_word
            .as_slice()
            .iter()
            .copied()
            .min_by(|a, b| ink::contrast(ink, *a).total_cmp(&ink::contrast(ink, *b)))?;
        own_tint_on(look, ink, share, &[lightest], off, CHIP_ON_APART)
    })
}

/// [`own_tint`] over `rests`, no closer to `off` than `least`.
fn own_tint_on(
    look: &Look,
    ink: Color,
    share: f32,
    rests: &[Color],
    off: Color,
    least: f32,
) -> Option<(f32, Color)> {
    let hold = look.materials.ripple_hold;
    let reads = |share: f32, circle: f32| {
        rests.iter().all(|rest| {
            let lit = over(at(ink, share), *rest);
            [lit, over(at(hold, circle), lit)]
                .iter()
                .all(|ground| ink::contrast(ink, *ground) >= TEXT_MIN)
        })
    };
    let apart = |share: f32| {
        rests
            .iter()
            .all(|rest| ink::contrast(over(at(ink, share), *rest), over(off, *rest)) >= least)
    };
    // Steps of a hundredth, from the whole value down to nothing.
    let steps = |whole: f32| {
        let count = (whole * 100.0).ceil() as u8;
        (0..=count).map(move |n| (whole - f32::from(n) * 0.01).max(0.0))
    };
    let whole = share;
    steps(whole)
        .take_while(|share| *share >= whole || apart(*share))
        .find_map(|share| {
            let circle = steps(hold.a).find(|circle| reads(share, *circle))?;
            Some((share, at(hold, circle)))
        })
}

/// The plate of a part that is on in the tone of something going on now, and the sign on it: Play while
/// it plays, Record while it records ([`Tone::Live`], [`Tone::Danger`]).
///
/// On a dark desk there is none: the sign shines on a tint of its own. On a light one that sign would
/// be darker than its plate and read as a dark spot, not as a light, so there the plate is solid and
/// the sign on it is white, as the thumb on the track of a coloured switch. On a desk in the middle,
/// where white reads better than black, a plate darker than the desk would be all but black; there it
/// is the light one of the two, and the sign on it is black.
///
/// The plate is the hue of the tone, as near to the desk as it may be: 3 : 1 from every one of `rests`
/// and from the body of the bar (a key lies in a tray or on the body beside it, `materials.raise`), and
/// the sign reads on it as text. The tone itself is no measure for it: on a light desk it is
/// darkened already, to read as a word.
pub fn on_plate(look: &Look, tone: Tone, rests: &Grounds) -> Option<(Color, Color)> {
    if !matches!(tone, Tone::Live | Tone::Danger) {
        return None;
    }
    let mut desk = *rests;
    desk.push(look.materials.raise);
    let every = |holds: &dyn Fn(Color) -> bool| desk.as_slice().iter().all(|rest| holds(*rest));
    // A desk is dark when nothing darker stands out on any ground of it. One dark ground is not enough:
    // on a desk in the middle the tray may lie deep, and the key on the body beside it has no light to
    // spare.
    if every(&|rest| ink::contrast(rest, Color::BLACK) < ink::GRAPHIC_MIN) {
        return None;
    }
    let light = |color: Color| ink::contrast(color, Color::BLACK);
    let middle = every(&|rest| ink::contrast(rest, Color::WHITE) > light(rest));
    let sign = if middle { Color::BLACK } else { Color::WHITE };
    let (h, s, _) = theme::accent::to_hsl(solid(tone.colour(look)?));
    // From the end the sign stands on to the far one.
    let at = |n: u32| {
        let share = n as f32 / 255.0;
        theme::accent::from_hsl(h, s, if middle { share } else { 1.0 - share })
    };
    let holds = |plate: Color| {
        ink::contrast(sign, plate) >= TEXT_MIN
            && every(&|rest| {
                (light(plate) > light(rest)) == middle
                    && ink::contrast(plate, rest) >= ink::GRAPHIC_MIN
            })
    };
    if !holds(at(255)) {
        return None;
    }
    // Once a plate holds, one farther from the desk holds too.
    let (mut low, mut high) = (0, 255);
    while low < high {
        let half = (low + high) / 2;
        if holds(at(half)) {
            high = half;
        } else {
            low = half + 1;
        }
    }
    Some((at(low), sign))
}

/// How far the ground of a chosen row lies from the panel toward the main text, where a list shows
/// its choice by a lighter (on a light desk darker) row.
pub const CHOSEN_ROW: f32 = 0.14;

/// The least contrast of the fill of a chosen row to the ground of its list.
pub(crate) const CHOSEN_APART: f32 = 1.15;

/// The fill of a chosen row of a list on `ground`, where `selection` is made for another one: the same
/// where it is seen, else [`CHOSEN_ROW`] from the ground toward `text`.
pub(crate) fn chosen_on(ground: Color, selection: Color, text: Color) -> Color {
    if crate::ink::contrast(over(selection, ground), ground) < CHOSEN_APART {
        crate::theme::mix(ground, text, CHOSEN_ROW)
    } else {
        selection
    }
}

/// The least contrast of the plate of a bare button that is on (`bare_plate`) to its row, chosen or
/// not. The step under the mouse stands about 1.2 to 1.4 from it: the two are not taken for each other.
pub const BARE_ON_APART: f32 = 1.9;

/// The plate and the sign of a button that has no plate at rest and is on in `tone`. Its neighbours in
/// the column are bare letters, so nothing but this plate tells that it is on: it stands
/// [`BARE_ON_APART`] from the panel and from a chosen row ([`CHOSEN_ROW`]).
///
/// The tone goes over the panel, as strong as it takes; where the tone itself is too near to the
/// panel, it moves on from it toward white or black. The sign is the tone on its own side of the plate,
/// light on a dark plate; the step under the mouse and the press circle go away from it ([`away`]), and
/// it reads under the dimming of an inactive panel too.
///
/// A neutral button has no colour to raise: its plate is the one of any button that is on
/// ([`on_layer`]), its sign the main text.
pub(crate) fn bare_plate(look: &Look, tone: Tone) -> (Color, Color) {
    let Some(colour) = tone.colour(look).map(solid) else {
        let rests = Spot::Plate.rests(look);
        let rest = rests.as_slice().first().copied();
        let layer = on_layer(look, tone, &rests, true);
        return (
            over(layer, rest.unwrap_or(look.materials.raise)),
            look.materials.t1,
        );
    };
    let panels = [look.materials.raise, look.colors.panel];
    let rows = panels.map(|panel| crate::theme::mix(panel, look.materials.t1, CHOSEN_ROW));
    let apart = |plate: Color| {
        panels
            .iter()
            .chain(&rows)
            .all(|row| ink::contrast(plate, *row) >= BARE_ON_APART)
    };
    let dim = f32::from(look.choice.recede.min(crate::theme::RECEDE_MAX)) / 100.0;
    let dimmed = |colour: Color| crate::theme::mix(colour, look.veil, dim);
    let sign_on = |plate: Color| {
        let under = grounds(look, Shows::Away, &Grounds::of(&[plate]));
        // The dimming takes a part of the contrast of the two: the sign is fitted with that to spare.
        (0..=10u8)
            .map(|n| ink::fit_near(colour, &[plate], TEXT_MIN + f32::from(n) * 0.2))
            .find(|sign| {
                // A shade over the floor: a drawn colour is rounded to 8 bits.
                ink::contrast(dimmed(*sign), dimmed(plate)) >= TEXT_MIN + 0.1
                    && under
                        .as_slice()
                        .iter()
                        .all(|ground| ink::contrast(*sign, *ground) >= TEXT_MIN)
            })
    };
    let far = ink::extreme(panels[0]);
    let steps = |from: Color, to: Color| {
        (0..=50u8).map(move |n| crate::theme::mix(from, to, f32::from(n) / 50.0))
    };
    let mut apart_only = None;
    for plate in steps(panels[0], colour)
        .chain(steps(colour, far))
        .filter(|plate| apart(*plate))
    {
        if let Some(sign) = sign_on(plate) {
            return (plate, sign);
        }
        apart_only.get_or_insert((plate, ink::extreme(plate)));
    }
    apart_only.unwrap_or((far, panels[0]))
}

/// The step under the mouse and the held press circle over [`bare_plate`]: away from the sign on it; a
/// neutral button takes the ones of any button that is on.
pub(crate) fn bare_steps(look: &Look, tone: Tone) -> (Color, Color) {
    if tone.colour(look).is_none() {
        let rests = Spot::Plate.rests(look);
        return (on_hover(look, tone, &rests), on_circle(look, tone, &rests));
    }
    away(look, &Grounds::of(&[bare_plate(look, tone).0]))
}

/// The share of the tone of a part that is on over its place `rests`: [`ON_SHARE`] for a coloured
/// tone; for a neutral one [`NEUTRAL_ON_SHARE`], moved as `neutral_on` says.
pub(crate) fn on_share(look: &Look, tone: Tone, rests: &Grounds) -> f32 {
    if tone.colour(look).is_some() {
        return ON_SHARE;
    }
    neutral_on(look, rests).0
}

/// The hover layer over a part that is on in `tone` over its place `rests`: the usual quiet step
/// over the lit place; for a neutral one thinner where the main text would not read on it
/// (`neutral_on`).
pub fn on_hover(look: &Look, tone: Tone, rests: &Grounds) -> Color {
    if tone.colour(look).is_some() {
        return hover_layer(look, &on_rests(look, tone, rests));
    }
    neutral_on(look, rests).1
}

/// How far a part that is on with no action stands from the same part off, at least.
pub const ON_QUIET_APART: f32 = 1.2;

/// The tone layer of a part that is on over `rests`: `on_colour` at `on_share`. With no action
/// (`enabled` false) "on" still shows, quieter: half the share, raised until it stands
/// [`ON_QUIET_APART`] from the place off, no more than the whole share. Off a dark desk what goes
/// on now has a solid plate instead ([`on_plate`]).
pub fn on_layer(look: &Look, tone: Tone, rests: &Grounds, enabled: bool) -> Color {
    if let Some((plate, _)) = on_plate(look, tone, rests).filter(|_| enabled) {
        return plate;
    }
    let share = on_share(look, tone, rests);
    let colour = on_colour(look, tone);
    let layer = |a: f32| at(colour, a);
    if enabled {
        return layer(share);
    }
    let apart = |a: f32| {
        rests
            .as_slice()
            .iter()
            .all(|rest| ink::contrast(over(layer(a), *rest), *rest) >= ON_QUIET_APART)
    };
    let quiet = (0..=20)
        .map(|n| share / 2.0 + n as f32 * share / 40.0)
        .find(|a| apart(*a))
        .unwrap_or(share);
    layer(quiet)
}

/// The resting colours of a part that is on in `tone` over its place `rests`: the tone layer over
/// each.
pub fn on_rests(look: &Look, tone: Tone, rests: &Grounds) -> Grounds {
    let layer = on_layer(look, tone, rests, true);
    rests.map(|rest| over(layer, rest))
}

/// The ink of a part that is on in `tone` over its place `rests`: a coloured tone fitted at `floor`
/// to the lit place, the hover layer over it and the press circle, so it does not jump on hover; a
/// neutral one is the main text colour as it is — the fill gives way to it, not the other way
/// (`neutral_on`); a solid plate has a sign of its own ([`on_plate`]).
pub fn on_ink(look: &Look, tone: Tone, rests: &Grounds, floor: f32) -> Color {
    if tone.colour(look).is_none() {
        return look.materials.t1;
    }
    if let Some((_, sign)) = on_plate(look, tone, rests) {
        return sign;
    }
    let mut grounds = on_grounds(look, tone, rests);
    if matches!(tone, Tone::Live | Tone::Danger) {
        // The key of a bar lies on its body, beside the tray; on a desk near the middle they differ.
        grounds.push(over(
            on_layer(look, tone, rests, true),
            look.materials.raise,
        ));
    }
    ink::fit_near(on_colour(look, tone), &grounds, floor)
}

/// The ink of a part that is on in `tone` over `rests` with no action: such a part has no solid plate
/// ([`on_layer`]), so its ink is the tone fitted to the quiet tint, on a light desk too.
pub fn on_ink_quiet(look: &Look, tone: Tone, rests: &Grounds, floor: f32) -> Color {
    if on_plate(look, tone, rests).is_none() {
        return on_ink(look, tone, rests, floor);
    }
    let layer = on_layer(look, tone, rests, false);
    let quiet = rests.map(|rest| over(layer, rest));
    ink::fit_near(on_colour(look, tone), quiet.as_slice(), floor)
}

/// The held press circle over a part that is on in `tone` over `rests`: `materials.ripple_hold`; over
/// a neutral one thinned in steps of 0.01 until the main text holds 4.5 : 1 on it — the word keeps
/// its colour, the circle gives way. Over a coloured one it gives way where no ink of that colour
/// would read, up to white or black: on a plate of a middle tone. The running ripple scales by the
/// same share.
pub(crate) fn on_circle(look: &Look, tone: Tone, rests: &Grounds) -> Color {
    let hold = look.materials.ripple_hold;
    let (inks, floor) = if tone.colour(look).is_some() {
        ([Color::WHITE, Color::BLACK], ink::TEXT_MIN)
    } else {
        let floor = crate::scheme::text_floor(&look.material, look.palette.cast);
        ([look.neutral; 2], floor)
    };
    let lit = on_rests(look, tone, rests);
    let under = lit.map(|rest| over(on_hover(look, tone, rests), rest));
    let reads = |a: f32| {
        inks.iter().any(|ink| {
            // One ink for the lit place, the mouse over it and the circle.
            under.as_slice().iter().all(|rest| {
                ink::contrast(*ink, over(at(hold, a), *rest)) >= floor
                    && ink::contrast(*ink, *rest) >= floor
            }) && lit
                .as_slice()
                .iter()
                .all(|rest| ink::contrast(*ink, *rest) >= floor)
        })
    };
    let mut a = hold.a;
    while a > 0.0 && !reads(a) {
        a = (a - 0.01).max(0.0);
    }
    at(hold, a)
}

/// All backgrounds under the ink of a part that is on in `tone` over `rests`: the lit place, the
/// hover layer over it ([`on_hover`]) and the press circle over that (`on_circle`).
pub fn on_grounds(look: &Look, tone: Tone, rests: &Grounds) -> Vec<Color> {
    let lit = on_rests(look, tone, rests);
    let under = lit.map(|rest| over(on_hover(look, tone, rests), rest));
    let circle = on_circle(look, tone, rests);
    let pressed = under.map(|rest| over(circle, rest));
    [lit, under, pressed]
        .iter()
        .flat_map(|grounds| grounds.as_slice().to_vec())
        .collect()
}

/// Fill of a chosen chip: 16 % of the selection color on the panel.
pub fn sel_tint(look: &Look) -> Color {
    let m = &look.materials;
    crate::theme::mix(m.raise, m.sel, 0.16)
}

/// Ink of the words on the main button: white where it reads (4.5 : 1), else the dark
/// `text_on_accent` (black if even that does not read) — so a bright fill keeps its colour and
/// gets dark letters, not a barely readable gray.
pub fn main_ink(look: &Look) -> Color {
    let fill = look.colors.accent_fill;
    [Color::WHITE, look.colors.text_on_accent]
        .into_iter()
        .find(|ink| ink::contrast(*ink, fill) >= TEXT_MIN)
        .unwrap_or(Color::BLACK)
}

/// Fill of the main button: the selection color; if the letters ([`main_ink`]) do not hold
/// 4.5 : 1 under the "quiet" layer and the press circle, the fill moves away from them by the
/// smallest step of the same hue, using the plate rule `plate_for`.
pub fn main_fill(look: &Look) -> Color {
    let m = &look.materials;
    let fill = look.colors.accent_fill;
    plate_for(
        [fill, fill],
        main_ink(look),
        m.hover,
        m.ripple_hold,
        look.choice.hover_floor,
    )[0]
}

/// Hover layer and press circle of a place whose ink is a signal: the state step goes away from the
/// ink, not toward the light. The signal does not move; the background moves where contrast grows:
/// on a dark place a "quiet" layer of the same strength and a circle of the same opacity toward
/// black; on a light one toward gray, as everywhere else.
pub fn away(look: &Look, rests: &Grounds) -> (Color, Color) {
    let m = &look.materials;
    // No ground: nothing to compare with, the darker layer is the safe one.
    let rest = rests.as_slice().first().copied().unwrap_or(Color::BLACK);
    if ink::contrast(Color::WHITE, rest) > ink::contrast(Color::BLACK, rest) {
        let mut circle = Color::BLACK;
        circle.a = m.ripple_hold.a;
        (
            layer_of(Color::BLACK, rests, look.choice.hover_floor),
            circle,
        )
    } else {
        (hover_layer(look, rests), m.ripple_hold)
    }
}

/// A dangerous button: `danger` is a signal color, not a material.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Danger {
    /// Its own plate, only where `danger` does not reach the threshold on the window surface.
    pub plate: Option<Color>,
    /// Word: `danger`, darker in the same hue on a light surface (4.5 : 1).
    pub ink: Color,
    /// Border: `danger`, darker in the same hue on a light surface (3 : 1).
    pub edge: Color,
}

impl Danger {
    /// What lies under the word: its own plate or the window surface (`colors.panel`).
    pub fn under(&self, look: &Look) -> Color {
        self.plate.unwrap_or(look.colors.panel)
    }
}

/// A dangerous button of a question dialog on the window surface (`colors.panel`): word and border
/// are `danger` as is; it is not lightened toward white and no plate color is mixed into it. On a
/// light surface `danger` darkens by the smallest step of the same hue; on a dark one where it does
/// not hold 4.5 : 1, the button gets its own plate: the surface darkened by the `plate_for` rule
/// together with the "quiet" layer and the press circle. The same as [`signal`] of `danger`.
pub fn danger(look: &Look) -> Danger {
    signal(look, look.colors.danger)
}

/// A button whose word and border are signal colour `record` (a [`Tone`] of a part that is off):
/// the rule of [`danger`] for any signal colour.
pub fn signal(look: &Look, record: Color) -> Danger {
    let surface = look.colors.panel;
    let all = |under: Color| grounds(look, Shows::Away, &Grounds::of(&[under]));
    let light = ink::contrast(Color::BLACK, surface) > ink::contrast(Color::WHITE, surface);
    if light {
        let grounds = all(surface);
        return Danger {
            plate: None,
            ink: darker_until(record, grounds.as_slice(), TEXT_MIN),
            edge: darker_until(record, grounds.as_slice(), ink::GRAPHIC_MIN),
        };
    }
    // A step away from a signal on dark only darkens, so the plate of its own is the same surface,
    // darker by the smallest step of the same hue, until the signal holds the threshold with its
    // steps.
    let holds = |under: Color| {
        all(under)
            .as_slice()
            .iter()
            .all(|g| ink::contrast(record, *g) >= TEXT_MIN)
    };
    let plate = if holds(surface) {
        None
    } else {
        let (h, s, l) = theme::accent::to_hsl(surface);
        Some(
            (1..=255)
                .map(|n| theme::accent::from_hsl(h, s, (l - n as f32 / 255.0).max(0.0)))
                .find(|plate| holds(*plate))
                .unwrap_or(Color::BLACK),
        )
    };
    Danger {
        plate,
        ink: record,
        edge: record,
    }
}

/// `color` darkened by the smallest lightness step of the same hue until it holds `min` on all
/// `grounds`; a color that already passes is kept bit for bit.
fn darker_until(color: Color, grounds: &[Color], min: f32) -> Color {
    let holds = |ink: Color| grounds.iter().all(|g| ink::contrast(ink, *g) >= min);
    if holds(color) {
        return color;
    }
    let (h, s, l) = theme::accent::to_hsl(color);
    (1..=255)
        .map(|n| theme::accent::from_hsl(h, s, (l - n as f32 / 255.0).max(0.0)))
        .find(|ink| holds(*ink))
        .unwrap_or(Color::BLACK)
}

/// The plate under letters `ink`: if the letters do not hold 4.5 : 1 on the plate, under the
/// highlight and under the press circle on top of it (`hover`, `ripple_hold`), the plate moves away
/// from the letters (darker under light ones, lighter under dark ones) by the smallest lightness
/// step of the same hue. The circle does not change. A plate that passes is kept bit for bit (in
/// practice only light themes of an application move: a gray plate under white text).
pub(crate) fn plate_for(
    plate: [Color; 2],
    ink: Color,
    hover: Color,
    ripple_hold: Color,
    hover_floor: f32,
) -> [Color; 2] {
    let holds = |plate: [Color; 2]| {
        let rests = Grounds::of(&plate);
        let layer = layer_of(hover, &rests, hover_floor);
        let lit = rests.map(|rest| over(layer, rest));
        let mut all = rests;
        all.extend(&lit);
        all.extend(&lit.map(|under| over(ripple_hold, under)));
        all.as_slice()
            .iter()
            .all(|ground| ink::contrast(ink, *ground) >= TEXT_MIN)
    };
    if holds(plate) {
        return plate;
    }
    let darker = ink::contrast(ink, Color::BLACK) >= ink::contrast(ink, Color::WHITE);
    let hsl = plate.map(theme::accent::to_hsl);
    let at = |shift: f32| {
        hsl.map(|(h, s, l)| {
            let l = if darker { l - shift } else { l + shift };
            theme::accent::from_hsl(h, s, l.clamp(0.0, 1.0))
        })
    };
    // Step 1/255 is screen precision; there is nowhere to go past the ends of lightness.
    (1..=255)
        .map(|n| at(n as f32 / 255.0))
        .find(|plate| holds(*plate))
        .unwrap_or_else(|| at(1.0))
}

/// Body of a knob under the mouse: a "quiet" step toward the text color.
pub fn lifted(look: &Look, rests: &Grounds) -> Grounds {
    rests.map(|rest| {
        step_to(
            rest,
            Toward::Hue(look.materials.t1),
            look.choice.hover_floor,
        )
    })
}

/// Ink of a part: the wanted color `want`, fitted (`ink::fit`) to all backgrounds of place `spot`
/// ([`grounds`]); the threshold is 4.5 for text or 3 for graphics. A passing color is kept bit for bit.
pub fn ink(look: &Look, spot: Spot, shows: Shows, want: Color, floor: f32) -> Color {
    ink::fit(
        want,
        grounds(look, shows, &spot.rests(look)).as_slice(),
        look.choice.prefers.contrast.floor(floor),
    )
}

#[cfg(test)]
#[allow(
    clippy::disallowed_methods,
    reason = "the tests take rests and directions as colours, not from the theme"
)]
mod tests {
    use super::*;
    use crate::theme;

    fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color::from_rgb8(r, g, b)
    }

    /// A series tone is the series colour of its number, counted round, and is named `series`.
    #[test]
    fn a_series_tone_is_its_series_colour() {
        crate::scheme::with(|look| {
            let series = look.colors.series;
            for (n, colour) in series.iter().enumerate() {
                let n = u8::try_from(n).unwrap_or(u8::MAX);
                assert_eq!(Tone::Series(n).colour(look), Some(*colour));
                assert_eq!(
                    Tone::Series(n + 6).colour(look),
                    Some(*colour),
                    "counted round"
                );
                assert_eq!(Tone::Series(n).name(), "series");
            }
            assert!(!Tone::ALL.iter().any(|t| matches!(t, Tone::Series(_))));
        });
    }

    /// A lit part steps toward its own colour and holds the lit strength against its rest, or
    /// reaches the colour itself; it is lighter or darker the way the colour lies.
    #[test]
    fn a_lit_part_steps_toward_its_colour() {
        let role = rgb(0x4f, 0x8c, 0xff);
        for rest in [
            rgb(0x1a, 0x1c, 0x22),
            rgb(0xe8, 0xe8, 0xe4),
            rgb(0x60, 0x60, 0x60),
        ] {
            let lit = lit(rest, role);
            assert!(
                holds(lit, rest, LIT) || lit.into_rgba8() == role.into_rgba8(),
                "{rest:?} → {lit:?}"
            );
            assert_ne!(lit, rest);
        }
        assert_eq!(
            lit(role, role).into_rgba8(),
            role.into_rgba8(),
            "already there"
        );
    }

    /// Public functions do not panic on an empty list of grounds.
    #[test]
    fn no_grounds_is_not_a_panic() {
        crate::scheme::with(|look| {
            let _ = away(look, &Grounds::of(&[]));
        });
    }

    /// Rests from black to white and colored ones; all directions and strengths.
    fn cases() -> Vec<(Color, Toward, Step)> {
        let rests = [
            rgb(0, 0, 0),
            rgb(0x16, 0x12, 0x0e),
            rgb(0x40, 0x38, 0x2f),
            rgb(0x80, 0x80, 0x80),
            rgb(0x9c, 0x95, 0x86),
            rgb(0xbd, 0xb4, 0xa1),
            rgb(0xf6, 0xef, 0xe0),
            rgb(255, 255, 255),
            rgb(0x3b, 0x4a, 0x7a),
        ];
        let towards = [
            Toward::Darker,
            Toward::Lighter,
            Toward::Hue(rgb(0x3d, 0xf2, 0xa0)),
            Toward::Hue(rgb(0xe0, 0x4a, 0x5f)),
            Toward::Hue(rgb(0x1e, 0x50, 0x34)),
        ];
        let mut out = Vec::new();
        for rest in rests {
            for toward in towards {
                for strength in [Step::Quiet, Step::Clear, Step::Strong] {
                    out.push((rest, toward, strength));
                }
            }
        }
        out
    }

    /// The step holds its strength (or reached the direction's color) and is the smallest: 1/255
    /// less no longer holds.
    #[test]
    fn a_step_holds_its_strength_and_is_the_smallest() {
        for (rest, toward, strength) in cases() {
            let lit = step(rest, toward, strength);
            if !holds(lit, rest, strength) {
                assert_eq!(
                    lit,
                    toward_full(toward),
                    "{rest:?} → {toward:?} {strength:?}"
                );
                continue;
            }
            let share = (0..=255)
                .find(|n| stepped(rest, toward, *n) == lit)
                .expect("the step is a share of the direction");
            if share > 0 {
                let less = stepped(rest, toward, share - 1);
                assert!(
                    !holds(less, rest, strength),
                    "{rest:?} → {toward:?} {strength:?}: share {share} is not the smallest"
                );
            }
        }
    }

    /// The full direction color: where a step ends when the strength cannot be reached.
    fn toward_full(toward: Toward) -> Color {
        let mut c = toward.target();
        c.a = 1.0;
        c
    }

    /// Stronger goes farther from the rest: "quiet" < "clear" < "strong" (so hover is quieter than
    /// pressed).
    #[test]
    fn stronger_steps_go_further() {
        for (rest, toward, _) in cases() {
            let quiet = ink::contrast(step(rest, toward, Step::Quiet), rest);
            let clear = ink::contrast(step(rest, toward, Step::Clear), rest);
            let strong = ink::contrast(step(rest, toward, Step::Strong), rest);
            assert!(
                quiet <= clear && clear <= strong,
                "{rest:?} → {toward:?}: {quiet:.2} {clear:.2} {strong:.2}"
            );
        }
    }

    /// The plate holds white letters together with the highlight and the press circle: the gray
    /// plate of a light theme darkens in the same hue, a passing one is kept bit for bit.
    #[test]
    fn the_plate_holds_its_letters_under_the_circle() {
        let white = rgb(0xf4, 0xf5, 0xf7);
        let hover = Color::from_rgba8(0xff, 0xff, 0xff, 0.06);
        let hold = Color::from_rgba8(0xff, 0xff, 0xff, 0.11);
        let grey = [rgb(0x61, 0x61, 0x61), rgb(0x4d, 0x4d, 0x4d)];
        let plate = plate_for(grey, white, hover, hold, floor(HOVER));
        assert_ne!(plate, grey, "the gray plate darkens");
        let rests = Grounds::of(&plate);
        let lit = rests.map(|rest| over(layer_of(hover, &rests, floor(HOVER)), rest));
        for ground in lit.as_slice() {
            assert!(ink::contrast(white, over(hold, *ground)) >= TEXT_MIN);
        }
        for (before, after) in grey.iter().zip(plate) {
            assert!(theme::accent::to_hsl(after).2 < theme::accent::to_hsl(*before).2);
        }
        let dark = [rgb(0x2a, 0x2a, 0x2a), rgb(0x22, 0x22, 0x22)];
        assert_eq!(
            plate_for(dark, white, hover, hold, floor(HOVER)),
            dark,
            "a passing one is kept bit for bit"
        );
    }

    /// The look's hover floor (`Options::hover_floor`): by default a layer under the mouse stands
    /// the kit's 1.2 from each ground of its place; an application that raises it to 1.25 gets
    /// 1.25 on every ground, in every sample.
    #[test]
    fn the_hover_layer_holds_the_look_s_floor() {
        for (name, choice) in crate::testing::themes() {
            for least in [floor(HOVER), 1.25] {
                let mut look = crate::testing::build(choice);
                look.choice.hover_floor = least;
                for spot in [Spot::Tray, Spot::Plate, Spot::Workspace] {
                    let rests = spot.rests(&look);
                    let layer = hover_layer(&look, &rests);
                    for rest in rests.as_slice() {
                        let ratio = ink::contrast(over(layer, *rest), *rest);
                        assert!(
                            ratio >= least - 0.005,
                            "{name} {spot:?} at {least}: {ratio:.3}"
                        );
                    }
                }
            }
        }
    }

    /// One formula, the same size everywhere: hover holds «quiet» and
    /// pressed «clear» to the rest, and neither goes much past it (the smallest step, not a hand
    /// share that is loud in one theme and lost in another). A tinted rest keeps its hue.
    #[test]
    fn the_states_of_a_colour_are_steps_of_the_same_size() {
        let ground = rgb(0x1a, 0x1b, 0x1e);
        let rests = [
            rgb(0x3b, 0x82, 0xf6),
            rgb(0x22, 0xc5, 0x5e),
            rgb(0xef, 0x44, 0x44),
            rgb(0x2a, 0x2c, 0x31),
            rgb(0xdd, 0xe0, 0xe5),
            rgb(0x8b, 0x5c, 0xf6),
            rgb(0xf5, 0x9e, 0x0b),
        ];
        for rest in rests {
            let states = States::of(rest, ground);
            let hover = ink::contrast(states.hover, rest);
            let pressed = ink::contrast(states.pressed, rest);
            assert!(
                (floor(HOVER)..floor(HOVER) + 0.05).contains(&hover),
                "{rest:?}: hover {hover:.3}"
            );
            assert!(
                (floor(PRESSED)..floor(PRESSED) + 0.05).contains(&pressed),
                "{rest:?}: pressed {pressed:.3}"
            );
            let hue = oklch::lch(rest);
            if hue.c > 0.05 {
                for lit in [states.hover, states.pressed] {
                    let turn = (oklch::lch(lit).h - hue.h).abs();
                    assert!(turn < 0.05, "{rest:?} → {lit:?}: hue turns {turn:.3}");
                }
            }
            let rest_shows = ink::contrast(rest, ground);
            let off_shows = ink::contrast(states.disabled, ground);
            assert!(
                off_shows < rest_shows || rest_shows < 1.01,
                "{rest:?}: disabled is quieter"
            );
        }
    }

    /// WCAG 1.4.11 in every theme: the on switch is a graphic of 3 : 1 to the panel at rest and
    /// under the mouse (its hover steps away from the panel, never back into it); its knob reads on
    /// it. Disabled is quieter than rest and still differs from the panel.
    #[test]
    fn the_switch_states_hold_wcag_in_every_theme() {
        use iced::widget::toggler::Status;
        const RED: Color = Color::from_rgb(0.8, 0.2, 0.2);
        let theme = iced::Theme::Dark;
        let fill = |style: iced::widget::toggler::Style| match style.background {
            iced::Background::Color(color) => color,
            iced::Background::Gradient(_) => unreachable!("the switch is flat"),
        };
        for (name, choice) in crate::testing::themes() {
            crate::testing::update(|now| *now = choice);
            let panel = theme::panel();
            let rest = fill(theme::switch(&theme, Status::Active { is_toggled: true }));
            let hover = fill(theme::switch(&theme, Status::Hovered { is_toggled: true }));
            let off = fill(theme::switch(&theme, Status::Disabled { is_toggled: true }));
            for (what, color) in [("rest", rest), ("hover", hover)] {
                let shows = ink::contrast(color, panel);
                assert!(shows >= ink::GRAPHIC_MIN, "{name}: {what} {shows:.2}");
            }
            assert!(holds(hover, rest, HOVER), "{name}: hover is seen");
            // The knob says which way it is, on and off, in its own colour and in one of the program's.
            let own = [Color::WHITE, Color::from_rgb(0.79, 0.69, 0.34), RED];
            for is_toggled in [true, false] {
                for status in [
                    Status::Active { is_toggled },
                    Status::Hovered { is_toggled },
                ] {
                    let styles = std::iter::once(theme::switch(&theme, status))
                        .chain(own.map(|colour| theme::switch_in(&theme, status, colour)));
                    for style in styles {
                        let iced::Background::Color(knob) = style.foreground else {
                            unreachable!("the knob is flat")
                        };
                        let shows = ink::contrast(knob, fill(style));
                        assert!(
                            shows >= ink::GRAPHIC_MIN,
                            "{name}: the knob on its track, {status:?}: {shows:.2}"
                        );
                    }
                }
            }
            assert!(
                ink::contrast(off, panel) < ink::contrast(rest, panel),
                "{name}: disabled is quieter"
            );
            assert!(
                ink::contrast(off, panel) > 1.05,
                "{name}: disabled is there"
            );
        }
        crate::testing::update(|now| *now = crate::testing::Choice::default());
    }

    /// One way to switch a part off: `.disabled(true)`. Every part that has an action then takes no
    /// press, and `.disabled(false)` leaves the action as it was.
    #[test]
    fn a_disabled_part_takes_no_press() {
        use crate::parts::{check, chips, controls, field, key, knob, lamp, menu, slider, word};
        use crate::testing::touch::{press, release, run, wheel};
        use iced::{Element, Length, Point, Size};

        type Make = fn(bool) -> Element<'static, ()>;
        const RED: Color = Color::from_rgb(0.8, 0.2, 0.2);
        let parts: [(&str, Make); 10] = [
            ("word", |off| {
                word::word("Go").on_press(()).disabled(off).into()
            }),
            ("key", |off| {
                key::key(crate::icon::Icon::ADD)
                    .on_press(())
                    .disabled(off)
                    .into()
            }),
            ("chip", |off| {
                chips::chip("Drums", true).on_press(()).disabled(off).into()
            }),
            ("lamp", |off| {
                lamp::lamp(true, RED).on_press(()).disabled(off).into()
            }),
            ("check", |off| {
                check::check(true, "Auto", |_| ()).disabled(off).into()
            }),
            ("switch", |off| {
                controls::switch(true)
                    .on_toggle(|_| ())
                    .disabled(off)
                    .into()
            }),
            ("knob", |off| {
                knob::knob(0.5, RED).on_change(|_| ()).disabled(off).into()
            }),
            ("slider", |off| {
                slider::slider(0.5, RED)
                    .on_change(|_| ())
                    .disabled(off)
                    .into()
            }),
            ("plain slider", |off| {
                controls::slider(0..=10, 5, |_: i32| ())
                    .disabled(off)
                    .into()
            }),
            ("field with a clear key", |off| {
                field::field("", "a")
                    .on_input(|_| ())
                    .clear(())
                    .disabled(off)
                    .width(Length::Fixed(24.0))
                    .into()
            }),
        ];
        let at = Point::new(10.0, 8.0);
        for (name, make) in parts {
            let sent = |off: bool| {
                run(
                    make(off),
                    Size::new(200.0, 40.0),
                    &[press(at), release(at), wheel(at, 1.0)],
                )
            };
            assert!(!sent(false).is_empty(), "{name}: it answers");
            assert_eq!(sent(true), [], "{name}: disabled, it does not");
        }
        // A menu's item and a form's row are values, not parts under the mouse.
        assert!(matches!(
            menu::Entry::item("A", "", ()).disabled(true),
            menu::Entry::Item(item) if item.message.is_none()
        ));
    }

    /// With no step, the rest.
    #[test]
    fn off_keeps_the_rest() {
        let rest = rgb(0xbd, 0xb4, 0xa1);
        assert_eq!(step(rest, Toward::Darker, Step::Off), rest);
    }
}
