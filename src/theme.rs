//! The kit's own theme values: colour getters over the current look, the colour math and
//! the styles of iced widgets the core parts use. Sizes are not here: they are in
//! [`mod@crate::standard`], each under one name. The application's theme names and
//! palettes stay with the application; it re-exports these under its own paths.
//!
//! Colour tokens are functions (`theme::text()`): they read their values from the current look
//! (`crate::scheme`).

#![allow(
    clippy::disallowed_methods,
    reason = "the theme is where colours are defined"
)]

use iced::border::Border;
use iced::widget::{button, container, rule, slider, text_input, toggler};
use iced::{Background, Color, Font, Theme};

pub mod accent;
pub mod hue;
pub mod palette;

use super::scheme as look;

/// One value from the current look (`crate::scheme`): all tokens below are wrappers over it.
pub fn tk<T>(read: impl FnOnce(&palette::Tokens) -> T) -> T {
    look::with(|look| read(&look.colors))
}

/// The value of the application's own variable `token` in the current look ([`look::AppToken`]).
/// One the palette does not set reads as the main text colour (and trips a debug assertion), so a
/// missing value shows instead of hiding.
pub fn app(token: look::AppToken) -> Color {
    look::with(|look| {
        look.app.get(token).unwrap_or_else(|| {
            debug_assert!(false, "own colour variable `{}` is not set", token.name);
            look.colors.text
        })
    })
}

// ── backgrounds and layers ───────────────────────────────────

/// Background of panels: sidebar, inspector, toolbars (`sidebar`).
pub fn panel() -> Color {
    tk(|t| t.panel)
}

/// How far the empty track of a meter or a slider stands from the grounds it lies on, at the
/// least: in silence, or at zero, a person still sees where the part is.
pub const TRACK_MIN: f32 = 1.1;

/// The empty track of every meter and slider: the material's track, moved in lightness until it
/// stands [`TRACK_MIN`] from the window's grounds (base, island, panel) — where it already does,
/// as it is. One rule, so a meter and a slider side by side keep one track.
pub fn track() -> Color {
    look::with(|look| track_of(&look.materials, look.colors.panel))
}

/// [`track`] of the materials `m` on a window whose panel is `panel`.
pub(crate) fn track_of(m: &palette::Materials, panel: Color) -> Color {
    crate::ink::fit(m.track, &[m.base, m.raise, panel], TRACK_MIN)
}

/// The window under the parts, for `iced::application(..).style(theme::window)`: `base`, a step away
/// from the panels, so that they are seen on it, and the words of [`text`]. `body` of CSS.
pub fn window<App>(_app: &App, _theme: &iced::Theme) -> iced::theme::Style {
    iced::theme::Style {
        background_color: look::with(|look| look.materials.base),
        text_color: text(),
    }
}

/// Background of work areas (editors, canvases, text fields) (`bg`): darker than panels.
pub fn workspace() -> Color {
    tk(|t| t.workspace)
}

/// The ground of empty room in a work area (`empty`): below the last row of a canvas, past the end
/// of its content, an empty list — quieter than the panel, apart from the workspace
/// ([`crate::scheme::Look::empty`]).
pub fn empty() -> Color {
    crate::scheme::with(|look| look.empty)
}

/// How much of the material shows through the veil of empty room in a theme with a material: the
/// grain keeps a spread under it.
pub const EMPTY_VEIL: f32 = 0.45;

/// The fill of empty room: [`empty`] as it is on a flat ground; on a material (its ground has a
/// spread) a veil at [`EMPTY_VEIL`] whose colour gives [`empty`] over the middle of the material,
/// so the grain shows through instead of being covered. Where displays are glass themselves it is laid as
/// they are ([`crate::cast::laid`]).
pub fn empty_fill() -> Color {
    crate::scheme::with(|look| {
        if look.sheer().is_some() {
            crate::cast::laid_in(look, look.empty)
        } else {
            empty_veil(look.empty, look.ground.dark, look.ground.light)
        }
    })
}

/// [`empty_fill`] for `empty` over a ground from `dark` to `light`.
fn empty_veil(empty: Color, dark: Color, light: Color) -> Color {
    if crate::ink::contrast(dark, light) < 1.01 {
        return empty;
    }
    let middle = mix(dark, light, 0.5);
    let channel = |e: f32, m: f32| ((e - (1.0 - EMPTY_VEIL) * m) / EMPTY_VEIL).clamp(0.0, 1.0);
    Color {
        r: channel(empty.r, middle.r),
        g: channel(empty.g, middle.g),
        b: channel(empty.b, middle.b),
        a: EMPTY_VEIL,
    }
}

/// The narrow strip of icons on the left (`activity`).
pub fn activity() -> Color {
    tk(|t| t.activity)
}

/// The title and menu bar (`title`).
pub fn title() -> Color {
    tk(|t| t.title)
}

/// An inactive tab (`tab`); the active one takes the work area colour.
pub fn tab_fill() -> Color {
    tk(|t| t.tab)
}

/// Border between panels and frame of fields (`border`).
pub fn edge_color() -> Color {
    tk(|t| t.edge)
}

/// A button or field on a panel: slightly lighter than the panel, the frame sets it apart.
pub fn control() -> Color {
    tk(|t| t.control)
}

/// A button under the mouse: lighter than the button.
pub fn control_hover() -> Color {
    tk(|t| t.control_hover)
}

/// The same button in a row that is lit too: a step denser than the row, or nothing would say that
/// the press is the button's and not the row's. The step is towards the text; where `ink` would not
/// read on it (a row of a middle lightness), away from the ink.
pub(crate) fn control_hover_on_row(ink: Color) -> Color {
    /// A shade over the floor: the renderer rounds a colour to 8 bits.
    const FLOOR: f32 = crate::ink::GRAPHIC_MIN + 0.1;
    let row = control_hover();
    let denser = tint(row, text());
    if crate::ink::contrast(ink, denser) >= FLOOR {
        return denser;
    }
    let far = [Color::BLACK, Color::WHITE]
        .into_iter()
        .max_by(|a, b| crate::ink::contrast(ink, *a).total_cmp(&crate::ink::contrast(ink, *b)));
    tint(row, far.unwrap_or(row))
}

/// A selected row (`selection`): a background, the text on it stays normal.
pub fn selection() -> Color {
    tk(|t| t.selection)
}

/// How far text chosen in a field stands from the field's ground, at the least: the selection
/// is the only sign of what typing will replace (in light themes the plain selection colour stood
/// at 1.2–1.3 against a field).
pub const TEXT_SELECTION_MIN: f32 = 2.0;

/// Text chosen in a field on `ground`: the selection colour, moved in lightness until it stands
/// [`TEXT_SELECTION_MIN`] from the ground. Where the words of the look, which may have a colour of
/// their own, would not read on it, it goes the other way, off the words: on a middle ground the
/// step has room on one side only. A chosen row keeps [`selection`] itself.
pub fn text_selection(ground: Color) -> Color {
    use crate::ink::{TEXT_MIN, contrast, fit, fit_by};
    // Not the ink of the moment: a sheet drawn in another ink keeps its grounds.
    let words = fit(look::with(|look| look.neutral), &[ground], TEXT_MIN);
    let chosen = fit(selection(), &[ground], TEXT_SELECTION_MIN);
    if contrast(words, chosen) >= TEXT_MIN {
        return chosen;
    }
    fit_by(selection(), &[ground, words], &|at| {
        [TEXT_SELECTION_MIN, TEXT_MIN][at]
    })
}

/// An unavailable menu item: it shows that the command exists, but not now.
pub fn menu_off() -> Color {
    tk(|t| t.menu_off)
}

/// Shortcut keys of an unavailable menu item: even paler than its label.
pub fn menu_off_keys() -> Color {
    tk(|t| t.menu_off_keys)
}

// ── text ─────────────────────────────────────────────────────

/// Normal text.
pub fn text() -> Color {
    tk(|t| t.text)
}

/// Secondary labels.
pub fn text_dim() -> Color {
    tk(|t| t.text_dim)
}

/// Third level: section labels, right-aligned meta data, counters, disabled text. At least 4.5 : 1
/// against the panel and the canvas, so it stays readable.
pub fn text_faint() -> Color {
    tk(|t| t.text_faint)
}

/// The one accent: selection, focus, things that are on (`accent`).
pub fn accent() -> Color {
    tk(|t| t.accent)
}

/// Fill of a lit toggle (`accentbg`): a solid, somewhat darker accent; the icon and text on it
/// are white.
pub fn accent_fill() -> Color {
    tk(|t| t.accent_fill)
}

/// Something live: running, playing, "all is well", the lit part of a level meter (`live`).
pub fn live() -> Color {
    tk(|t| t.live)
}

/// Danger: an error, something armed or recording (`danger`).
pub fn danger() -> Color {
    tk(|t| t.danger)
}

/// Warning, yellow (`warning`).
pub fn warning() -> Color {
    tk(|t| t.warning)
}

/// Colour `n` of a series (`series`), counted round: what tells one of several things from the others,
/// such as a line of a chart or a group of knobs. In a part that takes a tone it is
/// [`Tone::Series`](crate::state::Tone).
pub fn series(n: usize) -> Color {
    tk(|t| t.series[n % t.series.len()])
}

/// The stronger lines of a grid (`grid_strong`).
pub fn grid_strong() -> Color {
    tk(|t| t.grid_strong)
}

/// Size of a coloured marker dot.
pub const DOT: f32 = 8.0;

/// Highlight along the top edge of glass (`glassTop`).
pub fn glass_top() -> Color {
    tk(|t| t.glass_top)
}

/// Outline of glass (`glassEdge`).
pub fn glass_edge() -> Color {
    tk(|t| t.glass_edge)
}

/// Outline of the active panel (`neonEdge`): accent at 80 %.
pub(crate) const NEON_EDGE: f32 = 0.80;

/// Glow inward (`neonIn`) and outward (`neonOut`), as opacity fractions.
pub(crate) const NEON_IN: f32 = 0.14;

/// Opacity of the glow outward from the active panel (`neonOut`).
pub(crate) const NEON_OUT: f32 = 0.28;

/// Blur of the glow and the glint: 18 points for all three.
pub(crate) const GLOW_BLUR: f32 = 18.0;

/// How much light there is in the window: one setting on top of Glow, Neon and Light follows
/// signal, for people who find the light effects too busy. It does not erase those three, it
/// overrides them: going back to Full restores everything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum LightMode {
    /// As configured: Glow, Neon and the light following the signal apply as set.
    #[default]
    Full,
    /// Steady light: Glow no higher than [`LightMode::CALM_GLOW`], light does not follow the
    /// signal, nothing runs around the edge.
    Calm,
    /// No light: no glow, halos or flashes. Sound colours, focus and the selection mark stay.
    Off,
}

impl LightMode {
    /// All modes, in the order from most to least light.
    pub const ALL: [Self; 3] = [Self::Full, Self::Calm, Self::Off];
    /// Highest light strength under Calm, percent.
    pub const CALM_GLOW: u8 = 50;

    /// Stable key of the mode, for saved layouts and programmatic control.
    pub fn id(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Calm => "calm",
            Self::Off => "off",
        }
    }

    /// The mode with this [`LightMode::id`], or `None` if there is none.
    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.id() == id)
    }

    /// The light strength that is drawn when `glow` is configured.
    pub fn glow(self, glow: u8) -> u8 {
        match self {
            Self::Full => glow,
            Self::Calm => glow.min(Self::CALM_GLOW),
            Self::Off => 0,
        }
    }

    /// Whether the active panel has an edge when `neon` is configured. Under Off it always has one,
    /// a line in the selection colour without a halo (Glow 0): it marks where the keyboard is, it
    /// is not a light effect.
    pub fn neon(self, neon: bool) -> bool {
        neon || self == Self::Off
    }

    /// Whether light follows the signal when `follows` is configured.
    pub fn follows_signal(self, follows: bool) -> bool {
        follows && self == Self::Full
    }

    /// Whether light that moves by itself is drawn (running around the edge when a panel is
    /// activated).
    pub fn runs(self) -> bool {
        self == Self::Full
    }
}

/// Line height of text of size `size`: iced's default line spacing is 1.3 times the size.
pub fn line_h(size: f32) -> f32 {
    size * 1.3
}

/// Padding of a control of height `height` with text of size `size`: above and below, whatever the
/// line of text leaves; 8 on the sides. This gives buttons, fields and lists in one row the same
/// height, although iced derives a button's height from its content.
pub fn pad(height: f32, size: f32) -> iced::Padding {
    let vertical = ((height - line_h(size)) / 2.0).max(0.0);
    iced::Padding {
        top: vertical,
        bottom: vertical,
        left: crate::standard::scale::SPACE_2,
        right: crate::standard::scale::SPACE_2,
    }
}

/// The colour between `from` (`t` = 0) and `to` (`t` = 1), per sRGB component.
pub fn mix(from: Color, to: Color, t: f32) -> Color {
    let mix = |a: f32, b: f32| a + (b - a) * t;
    Color {
        r: mix(from.r, to.r),
        g: mix(from.g, to.g),
        b: mix(from.b, to.b),
        a: mix(from.a, to.a),
    }
}

/// Frame of a dialog window.
pub fn dialog_edge() -> Color {
    tk(|t| t.dialog_edge)
}

/// Status bar: dark, the window border gives the thin line above it, the text is dim.
pub fn status(_theme: &Theme) -> container::Style {
    container::Style {
        // On a window that lies on its scene it has none of its own.
        background: (!crate::light::world::is_grounded()).then(|| Background::Color(activity())),
        text_color: Some(text_dim()),
        ..container::Style::default()
    }
}

/// Border between panels and separator within a row.
pub fn edge(_theme: &Theme) -> rule::Style {
    rule::Style {
        color: edge_color(),
        radius: 0.0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    }
}

/// Rail of an inspector slider.
pub fn slider_rail() -> Color {
    tk(|t| t.slider_rail)
}

/// Handle of an inspector slider: a light circle with an accent frame.
pub fn slider_handle() -> Color {
    tk(|t| t.slider_handle)
}

/// Fill of a slider at rest: neutral grey. Only the slider being dragged turns accent, so the eye
/// finds what is selected rather than "everything is blue".
pub fn slider_rest_fill() -> Color {
    tk(|t| t.slider_fill)
}

/// Fill of a switch that is on, at rest: the tone of quiet words, the strongest thing of the two ways,
/// so the eye finds what is on before what is off. A theme may give it a colour
/// ([`look::Palette::filled`]).
pub(crate) fn switch_on() -> Color {
    look::with(look::Look::filled).unwrap_or_else(|| {
        // At least 3 : 1 against the panel in any theme, including a custom one on a light background.
        accent::graphic(text_faint(), panel())
    })
}

/// Colour of a slider's fill and handle frame: grey at rest, accent while dragged.
fn slider_ink(status: slider::Status) -> Color {
    match status {
        slider::Status::Dragged => accent(),
        _ => slider_rest_fill(),
    }
}

/// Inspector slider: a thin rail, filled left of the handle; the handle is a light circle with a
/// frame. At rest the fill and frame are grey, under the mouse the frame gets lighter, while the
/// handle is dragged it is accent.
pub fn fader(_theme: &Theme, status: slider::Status) -> slider::Style {
    let ink = slider_ink(status);
    let edge = match status {
        slider::Status::Active => slider_rest_fill(),
        // The handle rim under the mouse is text coloured, but as graphics: 3 : 1 to knob and panel.
        slider::Status::Hovered => look::with(|look| {
            crate::ink::fit(
                look.thumb,
                &[slider_handle(), panel()],
                crate::ink::GRAPHIC_MIN,
            )
        }),
        slider::Status::Dragged => accent(),
    };
    slider::Style {
        rail: slider::Rail {
            backgrounds: (Background::Color(ink), Background::Color(slider_rail())),
            width: 4.0,
            border: Border {
                radius: crate::standard::Radius::Mark.live().into(),
                ..Border::default()
            },
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 7.0 },
            background: Background::Color(slider_handle()),
            border_width: 2.0,
            border_color: edge,
        },
    }
}

/// A slider without a change to send: the rest look of [`fader`] with every colour half way to the
/// panel — the one state formula (`crate::state::disabled`), as a disabled switch.
pub(crate) fn fader_disabled(theme: &Theme) -> slider::Style {
    let ground = panel();
    let quiet = |background: Background| match background {
        Background::Color(color) => Background::Color(crate::state::disabled(color, ground)),
        other => other,
    };
    let mut style = fader(theme, slider::Status::Active);
    style.rail.backgrounds = (
        quiet(style.rail.backgrounds.0),
        quiet(style.rail.backgrounds.1),
    );
    style.handle.background = quiet(style.handle.background);
    style.handle.border_color = crate::state::disabled(style.handle.border_color, ground);
    style
}

/// Fader and slider: the default iced shape with the colours of [`fader`]: grey at rest,
/// accent while dragged.
pub(crate) fn fader_slider(theme: &Theme, status: slider::Status) -> slider::Style {
    let mut style = slider::default(theme, status);
    let ink = slider_ink(status);
    style.rail.backgrounds = (Background::Color(ink), Background::Color(slider_rail()));
    style.handle.background = Background::Color(match status {
        slider::Status::Dragged => accent(),
        slider::Status::Hovered => text_dim(),
        slider::Status::Active => slider_rest_fill(),
    });
    style
}

/// Knob of a switch that is off, on its `track` as it is drawn now: the tone of quiet words laid over the
/// track, no more of it than a graphic has to have. Any more and "off" is louder than "on"; the
/// track's own tone made lighter would be a colour in a tinted look, and a colour has a meaning.
fn switch_knob_off(track: Color) -> Color {
    let reads = |knob: &Color| crate::ink::contrast(*knob, track) >= crate::ink::GRAPHIC_MIN;
    (1..100u8)
        .map(|share| mix(track, text_faint(), f32::from(share) / 100.0))
        .find(reads)
        .unwrap_or_else(|| crate::ink::fit(text_faint(), &[track], crate::ink::GRAPHIC_MIN))
}

/// The knob of a switch that is on: white on a track darker than the panel, the colour of the panel on
/// a lighter one (a dark window, where a track is nearly white). A track stands out from the panel by
/// 3 : 1 or more, so either knob stands out from the track as much.
fn switch_knob_on(track: Color) -> Color {
    let white = |on| crate::ink::contrast(Color::WHITE, on);
    if white(track) > white(panel()) {
        Color::WHITE
    } else {
        panel()
    }
}

/// Effect switch: when on, accent fill and a knob that reads on it (white or dark); when off, the
/// slider rail colour and a quiet knob.
///
/// Hover and disabled come from the rest colour by the one state formula
/// (`crate::state::States`): hover is a lightness step in OKLCH, disabled is half way to the panel.
pub fn switch(_theme: &Theme, status: toggler::Status) -> toggler::Style {
    use crate::state::States;
    let (on, hovered) = match status {
        toggler::Status::Active { is_toggled } => (is_toggled, false),
        toggler::Status::Hovered { is_toggled } => (is_toggled, true),
        toggler::Status::Disabled { is_toggled } => (is_toggled, false),
    };
    let disabled = matches!(status, toggler::Status::Disabled { .. });
    let ground = panel();
    let track = States::of(if on { switch_on() } else { slider_rail() }, ground);
    let background = if disabled {
        track.disabled
    } else if hovered {
        track.hover
    } else {
        track.rest
    };
    let knob = if on {
        switch_knob_on(track.rest)
    } else {
        switch_knob_off(if hovered { track.hover } else { track.rest })
    };
    let foreground = if disabled {
        crate::state::disabled(knob, track.disabled)
    } else {
        knob
    };
    toggler::Style {
        background: Background::Color(background),
        background_border_width: 0.0,
        background_border_color: Color::TRANSPARENT,
        foreground: Background::Color(foreground),
        foreground_border_width: 0.0,
        foreground_border_color: Color::TRANSPARENT,
        text_color: None,
        // Standard switch: not a capsule, but the corners of a button. iced gives the knob the same
        // radius; with a padding of 2 it is a pixel rounder than it should be.
        border_radius: Some(crate::standard::SWITCH.live_r().into()),
        padding_ratio: 0.125,
    }
}

/// A [`switch`] that lights in `colour` when it is on; off it is the plain one. The part is
/// `parts::controls::switch`: it takes its tone or colour and draws itself with this.
pub fn switch_in(theme: &Theme, status: toggler::Status, colour: Color) -> toggler::Style {
    let base = switch(theme, status);
    let (on, hovered, disabled) = match status {
        toggler::Status::Active { is_toggled } => (is_toggled, false, false),
        toggler::Status::Hovered { is_toggled } => (is_toggled, true, false),
        toggler::Status::Disabled { is_toggled } => (is_toggled, false, true),
    };
    if !on {
        return base;
    }
    // The fill is at least 3 : 1 against the panel.
    let colour = accent::graphic(colour, panel());
    let fill = if disabled {
        // About half with the panel: the value is seen, and reads "not now".
        mix(colour, panel(), 0.55)
    } else if hovered {
        // Away from the panel: darker on a light theme, lighter on a dark one; 3 : 1 holds there
        // as well.
        let contrast = |ink| accent::contrast(ink, panel());
        let toward = if contrast(Color::BLACK) >= contrast(Color::WHITE) {
            Color::BLACK
        } else {
            Color::WHITE
        };
        accent::graphic(mix(colour, toward, 0.15), panel())
    } else {
        colour
    };
    let knob = switch_knob_on(colour);
    let knob = if disabled {
        crate::state::disabled(knob, fill)
    } else {
        knob
    };
    toggler::Style {
        background: Background::Color(fill),
        foreground: Background::Color(knob),
        ..base
    }
}

/// The contrast the words of a field keep on its fill: 4.5 : 1 still holds in the thin strokes and
/// under the veil of a panel that is not active, which may be darker than the plate.
const FIELD_WORDS_MIN: f32 = 5.8;

/// The fill of a field in a state, `fill`, no nearer to its words (dark or light by the fill at
/// `rest`) than [`FIELD_WORDS_MIN`]: on a plate of a middle tone the words are black (white)
/// already, so the step of the state gives way toward the rest, not the word.
pub(crate) fn under_words(fill: Color, rest: Color) -> Color {
    const STEPS: u8 = 20;
    let words = crate::ink::extreme(rest);
    (0..=STEPS)
        .map(|step| mix(fill, rest, f32::from(step) / f32::from(STEPS)))
        .find(|fill| crate::ink::contrast(words, *fill) >= FIELD_WORDS_MIN)
        .unwrap_or(rest)
}

/// Text field on a panel (a rate): like a numeric display; when focused, an accent frame shows
/// where the keys go.
pub fn field(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    use crate::style::{Case, Part, State};
    // Typed in is "on" of the style table, as `:focus` in CSS.
    let state = match status {
        text_input::Status::Active => State::Rest,
        text_input::Status::Hovered => State::Hover,
        text_input::Status::Focused { is_hovered: false } => State::On,
        text_input::Status::Focused { is_hovered: true } => State::OnHover,
        text_input::Status::Disabled => State::Disabled,
    };
    look::with(|look| {
        let case = Case::from(Part::Field);
        let fill = under_words(case.flat(look, state), case.flat(look, State::Rest));
        let edge = case.edge(look, state);
        let quiet = case.empty_ink(look, state);
        text_input::Style {
            background: Background::Color(fill),
            border: Border {
                color: edge.unwrap_or(Color::TRANSPARENT),
                width: if edge.is_some() {
                    case.edge_width(look, state)
                } else {
                    0.0
                },
                radius: crate::standard::BUTTON.live_r().into(),
            },
            icon: quiet,
            placeholder: quiet,
            value: case.ink(look, state),
            selection: text_selection(fill),
        }
    })
}

/// [`field`] with the edge of a value that will not do (`:invalid`) when `invalid`: the danger colour,
/// seen against the field and against the panel around it.
pub(crate) fn field_of(
    theme: &Theme,
    status: text_input::Status,
    invalid: bool,
) -> text_input::Style {
    let mut style = field(theme, status);
    if invalid && status != text_input::Status::Disabled {
        let fill = match style.background {
            Background::Color(fill) => fill,
            Background::Gradient(_) => workspace(),
        };
        style.border.color = crate::ink::fit(danger(), &[fill, panel()], crate::ink::GRAPHIC_MIN);
        style.border.width = style.border.width.max(crate::standard::hair());
    }
    style
}

/// Words in the danger colour on a panel: what is wrong with a value, the mark of a value that must
/// be given.
pub(crate) fn danger_words() -> Color {
    let (grounds, floor) = look::with(|look| {
        let floor = look.choice.prefers.contrast.floor(crate::ink::TEXT_MIN);
        (crate::state::Spot::Raise.rests(look), floor)
    });
    crate::ink::fit(danger(), grounds.as_slice(), floor)
}

/// How visible silenced content is (dimmed blocks, cells and items): 40 %. The button that silences
/// it is lit next to it, and the dimming shows "off" right on the content.
const MUTED_ALPHA: f32 = 0.4;

/// The colour `color`, dimmed if `muted`: mixed into the work area down to 40 %.
/// Canvases draw over an opaque background, so the mix looks like 40 % opacity but does not depend
/// on what lies underneath.
pub fn muted(color: Color, muted: bool) -> Color {
    if muted {
        mix(workspace(), color, MUTED_ALPHA)
    } else {
        color
    }
}

/// Strength of black shadows and panel outlines: 1 as on a dark theme, weaker on a light one.
pub fn shade() -> f32 {
    tk(|t| t.shade)
}

/// A button that is only its content: no fill and no border, dim words that light up under the
/// mouse (a swatch, a card whose picture carries the look).
pub fn bare_button(_theme: &Theme, status: button::Status) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: None,
        text_color: if hovered { text() } else { text_dim() },
        border: Border {
            radius: crate::standard::BUTTON.live_r().into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

/// The look of [`crate::parts::controls::field_opener`]: a button drawn as [`field`].
pub(crate) fn field_button(theme: &Theme, status: button::Status) -> button::Style {
    let input = match status {
        button::Status::Hovered | button::Status::Pressed => text_input::Status::Hovered,
        button::Status::Disabled => text_input::Status::Disabled,
        button::Status::Active => text_input::Status::Active,
    };
    let look = field(theme, input);
    button::Style {
        background: Some(look.background),
        text_color: look.placeholder,
        border: look.border,
        ..button::Style::default()
    }
}

/// The edge of a lined choice card under the mouse: lighter, not blue, so it is not confused with
/// the selection.
pub fn choice_hover_edge() -> Color {
    mix(edge_color(), text(), 0.45)
}

/// Half of the panel over a part that is switched off, with the corner `radius` of the part.
pub(crate) fn veil(radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(panel().scale_alpha(crate::state::DISABLED_SHARE).into()),
        border: iced::border::rounded(radius),
        ..container::Style::default()
    }
}

/// Frame of a key cap (`crate::keys::cap`): a `hair_strong` outline without a background, so the
/// frame matches the surface it sits on.
pub(crate) fn key_cap(_theme: &Theme) -> container::Style {
    let (hair, quiet) = look::with(|look| (look.materials.hair_strong, look.materials.t3));
    container::Style {
        text_color: Some(quiet),
        border: Border {
            color: hair,
            width: crate::standard::hair(),
            radius: crate::standard::Radius::Control.live().into(),
        },
        ..container::Style::default()
    }
}

/// `ground` a step towards `colour`: the step that is seen beside the plain ground.
fn tint(ground: Color, colour: Color) -> Color {
    mix(ground, colour, 0.12)
}

/// The colours of a plate tinted by `colour` (a badge): its fill and its edge.
pub(crate) fn tinted(colour: Color) -> (Color, Color) {
    (tint(workspace(), colour), mix(workspace(), colour, 0.45))
}

/// `colour` as it is if it reads on `ground` with a contrast of `min`, otherwise moved towards the
/// text colour just far enough — a yellow word on a light yellow tint would not be read.
pub(crate) fn readable(colour: Color, ground: Color, min: f32) -> Color {
    const STEPS: u8 = 20;
    let toward = text();
    (0..=STEPS)
        .map(|step| mix(colour, toward, f32::from(step) / f32::from(STEPS)))
        .find(|ink| crate::ink::contrast(*ink, ground) >= min)
        .unwrap_or(toward)
}

/// Upper limit for dimming inactive panels, % (the range is 0-40 %).
pub const RECEDE_MAX: u8 = 40;

/// Text font of the window, taken from the look (`Look::fonts`): parts do not name fonts themselves.
pub fn font() -> Font {
    look::with(|look| look.fonts.body)
}

/// Semibold text font of the window, taken from the look (`Look::fonts`).
pub fn font_bold() -> Font {
    look::with(|look| look.fonts.body_strong)
}

#[cfg(test)]
mod empty_tests {
    use super::*;

    /// Both plain sliders, lying and standing: grey at rest and under the mouse, the accent only
    /// while dragged.
    #[test]
    fn the_plain_sliders_are_grey_until_dragged() {
        for style in [fader, fader_slider] {
            let fill = |status| style(&Theme::Dark, status).rail.backgrounds.0;
            let lit = Background::Color(accent());
            assert_ne!(fill(slider::Status::Active), lit);
            assert_ne!(fill(slider::Status::Hovered), lit);
            assert_eq!(fill(slider::Status::Dragged), lit);
        }
    }

    /// On a flat ground the fill is `empty` itself; on a material it is a veil that gives `empty`
    /// over the middle of the material.
    #[test]
    fn the_empty_fill_is_empty_over_the_middle_of_the_ground() {
        let empty = mix(Color::BLACK, Color::WHITE, 0.2);
        let flat = mix(Color::BLACK, Color::WHITE, 0.15);
        assert_eq!(empty_veil(empty, flat, flat), empty);
        let (dark, light) = (
            mix(Color::BLACK, Color::WHITE, 0.12),
            mix(Color::BLACK, Color::WHITE, 0.18),
        );
        let veil = empty_veil(empty, dark, light);
        assert!((veil.a - EMPTY_VEIL).abs() < 1e-6);
        let seen = crate::state::over(veil, mix(dark, light, 0.5));
        for (got, want) in [(seen.r, empty.r), (seen.g, empty.g), (seen.b, empty.b)] {
            assert!((got - want).abs() < 1e-3, "{got} != {want}");
        }
    }
}
