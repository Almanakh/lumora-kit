//! The look of the window as data: [`Look`] is computed
//! from a [`Palette`] (colour tokens, materials of «First light», the material of the surfaces,
//! the fonts) and the person's [`Options`] (selection colour, glow, scale…). The kit knows
//! no theme names: the application turns its own choice into a palette and hands the look in with
//! [`set`]; until it does, a thread draws with the dark sample palette.
//!
//! The look lives in a `thread_local`: a window is drawn on one thread, while tests run on many,
//! and each has its own look. That value is the look *in force*: the window's own one, set with
//! [`set`], or the look of the [`scope()`] being laid out or drawn — a panel with its own variables,
//! a window with its own scale — as a CSS custom property on a container holds for everything
//! below it. Motion and light are the `motion` and `light` services.

#![allow(
    clippy::disallowed_methods,
    reason = "the look is the only place that computes colours"
)]

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use iced::Color;

pub mod app;
pub mod place;
pub mod prefers;
pub mod scope;
pub mod seed;
pub(crate) mod worn;

pub use app::{AppColors, AppToken, Ground, Ink};
pub use place::{Dress, Place, Places, SQUARE, lying, on, on_with};
pub use prefers::{ColorScheme, Contrast, Prefers, color_scheme_changes};
pub use scope::{Scope, Vars, scope, scope_with};
pub use seed::Seed;

use self::worn::Worn;
use super::cast::Cast;
use super::fonts::Fonts;
use super::standard;
use super::theme::accent::{self, Rgb};
use super::theme::hue::{Around, Hues};
use super::theme::palette::{Materials, ScrollBar, Tokens};
use super::theme::{LightMode, NEON_IN, RECEDE_MAX, mix};

/// Glow strength in percent when the person has not changed it.
pub const DEFAULT_GLOW: u16 = 100;

/// Default dimming of inactive panels, % (`Appearance::recede`).
pub const DEFAULT_RECEDE: u8 = 12;

/// Glow steps at which the gallery and reference images look at parts with light.
pub const GLOW_STEPS: [u16; 3] = [0, 100, 200];

/// The spread of a material's background: the darkest and the lightest spot under text.
pub use lumora_fx::ground::Span;

/// Window material, numbers for each place: `lumora_fx::material`.
pub use lumora_fx::material::Material;

/// The colours, materials and fonts the look is computed from: the application's theme as data.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Palette {
    /// Theme colors.
    pub tokens: Tokens,
    /// "First light" materials: tokens, edges and shadows.
    pub materials: Materials,
    /// The application's own colour variables ([`AppToken`]); empty in the samples.
    pub app: AppColors,
    /// Surface finish and panel edge light, separate from the palette.
    pub material: Material,
    /// Fonts of the look.
    pub fonts: Fonts,
    /// The application's meaning colours (`theme::hue`): when set, `warning` and `series` of
    /// `tokens` are derived from them for this palette's panel and accent, and the values written
    /// in `tokens` are not used. `None` keeps `tokens` as they are.
    pub hues: Option<Hues>,
    /// The theme's chroma of the series derived from `hues`: 1 keeps the meanings as written, a
    /// quieter theme gives less (`calc(c * k)`).
    pub series_chroma: f32,
    /// The ground of empty room in a work area, when the theme sets its own; `None` takes it from
    /// the workspace and the panel ([`Look::empty`]).
    pub empty: Option<Color>,
    /// The fill of what is on and of what is done, a switch, a bar of progress, when the theme gives them
    /// a colour; `None` — the tone of quiet words.
    pub filled: Option<Color>,
    /// The material of the panels as one sheet of the window ([`crate::cast`]); `None` — panels are
    /// filled with their colour.
    pub cast: Option<Cast>,
    /// What lies on a panel is glass too: a display, a card, a tray let it through ([`crate::cast::laid`]). For
    /// panels with something to see behind them, which the displays would cover. It holds the darkest and the
    /// lightest spot of the panels ([`Cast::ends`]); `None` — a display is its plain colour.
    pub sheer: Option<Span>,
    /// The dresses of the places that lie apart from the panels ([`Place`]); `None` — they look as
    /// the panels do.
    pub places: Option<&'static Places>,
    /// The ground is the flat tone of the panels: no texture under it and no light across it. So
    /// it is in a [`Place`].
    pub flat: bool,
}

impl Default for Palette {
    /// The dark sample ([`Palette::dark`]).
    fn default() -> Self {
        Self::dark()
    }
}

impl Palette {
    /// The dark sample palette with the smooth material and iced's default font ([`Fonts::ICED`]);
    /// an application that has its own fonts names them in `fonts`.
    pub const fn dark() -> Self {
        Self {
            tokens: Tokens::dark(),
            materials: Materials::DARK,
            app: AppColors::EMPTY,
            material: Material::SMOOTH,
            fonts: Fonts::ICED,
            hues: None,
            series_chroma: 1.0,
            empty: None,
            filled: None,
            cast: None,
            sheer: None,
            places: None,
            flat: false,
        }
    }

    /// The light sample palette with the smooth material and iced's default font ([`Fonts::ICED`]).
    #[allow(
        dead_code,
        reason = "the kit's light sample; the program builds its Light from its own choice"
    )]
    pub const fn light() -> Self {
        Self {
            tokens: Tokens::light(),
            materials: Materials::LIGHT,
            app: AppColors::EMPTY,
            material: Material::SMOOTH,
            fonts: Fonts::ICED,
            hues: None,
            series_chroma: 1.0,
            empty: None,
            filled: None,
            cast: None,
            sheer: None,
            places: None,
            flat: false,
        }
    }
}

/// What the person chose besides the palette: the look is computed from it and a [`Palette`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Options {
    /// The accent, the fill of the main button; `None` means the palette's own.
    pub accent: Option<Rgb>,
    /// Glow strength, 0–200 %.
    pub glow: u16,
    /// Light follows the signal: flashes and the light of parts that carry a live level. Off means
    /// the light is steady.
    pub light_follows_signal: bool,
    /// Window scale (1.0 = 100 %): line widths depend on it, so that outlines and edges are exactly
    /// one screen pixel.
    pub scale: f32,
    /// How much darker inactive panels are, % (0 turns depth off): the layer also falls on the
    /// scrollbar, whose color is fitted to stay readable under it.
    pub recede: u8,
    /// Neon on the active panel: light from inside falls on the strip along the edge.
    pub neon: bool,
    /// How much light the window has. In this choice Glow, Neon and light-follows-signal are already
    /// overridden by it; here it is read by light they do not touch (the edge sweep, the selection
    /// mark without a core).
    pub light: LightMode,
    /// What the system asks of the window: reduced motion, colour scheme, contrast, text size.
    pub prefers: Prefers,
    /// Hover tips open (`tip::tip`, the `.tip` of parts), as `title` does on the web. An
    /// application that says everything by icons, colour and the cursor turns them off; the words
    /// stay the parts' names for MCP, tests and a screen reader.
    pub tips: bool,
    /// How far a part under the mouse stands from itself at rest, as a contrast (`state::Step::Quiet`
    /// is the kit's 1.2). An application whose parts say "this can be touched" only by the hover —
    /// no tips — raises it.
    pub hover_floor: f32,
    /// A material is drawn with its texture ([`crate::cast`]). Off — its flat tones, without a
    /// picture, a light or an edge: for a weak computer.
    pub sheets: bool,
    /// The corner of a checkbox. `Mark`, the kit's own, is a box that is told from a radio option,
    /// a circle, before a word is read. An application without radio options can take a rounder
    /// one: at `Control` the box is a circle.
    pub check: standard::Radius,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            accent: None,
            glow: DEFAULT_GLOW,
            light_follows_signal: true,
            scale: 1.0,
            recede: DEFAULT_RECEDE,
            neon: true,
            light: LightMode::Full,
            prefers: Prefers::default(),
            tips: true,
            hover_floor: super::state::floor(super::state::HOVER),
            sheets: true,
            check: standard::Radius::Mark,
        }
    }
}

/// The look of a window: the person's choice and the colors computed from it.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Look {
    /// What the person chose besides the palette.
    pub choice: Options,
    /// The palette as the application handed it in, before the selection colour and the ink fit.
    pub palette: Palette,
    /// Whether the theme is light (judged by the canvas): the selection shades depend on it.
    pub light: bool,
    /// The highlight of a lit step: a colour of its own over the tone's fill (white on a light
    /// palette, where the reference shot has it), or none — the tone's own light on the island
    /// (a white one reads as milk on a dark island and puts the tone out).
    pub step_sheen: Option<Color>,
    /// Color of the layer that dims an inactive panel: the window color `base` in every theme
    /// (`#e6e8ec` for Light). A panel fades towards the window.
    pub veil: Color,
    /// The ground of empty room in a work area — below the last row of a canvas, past the end of
    /// its content, an empty list: the workspace three quarters of the way to the panel, then
    /// away from the workspace until it stands `EMPTY_MIN` apart from it. A theme may set its own
    /// (`Palette::empty`).
    pub empty: Color,
    /// Theme colors; the person's accent is already put into `accent_fill`, the fill of the one main
    /// button.
    pub colors: Tokens,
    /// "First light" materials: tokens, edges and shadows.
    pub materials: Materials,
    /// The application's own colour variables, after their contrast fit.
    pub app: AppColors,
    /// Corner radii and outline widths of the shapes.
    pub shape: Shape,
    /// Fonts of the look.
    pub fonts: Fonts,
    /// The kit's scrollbar: the resting thumb has 3:1 against the track and the panels.
    pub bar: ScrollBar,
    /// Surface finish and panel edge light, separate from the palette. Parts read it like colors,
    /// so window code never has to check which theme is on.
    pub material: Material,
    /// Spread of the material's background over the palette: text and icons are fitted to both of
    /// its ends.
    pub ground: Span,
    /// Handle of a slider and of the volume bar: the text color, but graphics (3:1 against what it
    /// sits on), not a glyph, so the test ink override does not replace it.
    pub thumb: Color,
    /// The 0 dB tick of the volume bar: the quiet `t3`, but graphics, so the test ink override does
    /// not replace it.
    pub mark: Color,
    /// The fill tone of a neutral part that is on (`state::on_colour`): the main text colour `t1`,
    /// but a fill, so the test ink override does not replace it.
    pub neutral: Color,
}

/// The kit's corner radii by kind of part, in logical pixels (the scale is in `kit::standard`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Shape {
    /// Radius of a panel (island).
    pub island: f32,
    /// Radius of a tray.
    pub tray: f32,
    /// Radius of a key (button).
    pub key: f32,
    /// Radius of the large 36 × 36 button of the icon rail on the left.
    pub rail: f32,
    /// Radius of a pad.
    pub pad: f32,
    /// Radius of a block.
    pub block: f32,
    /// Radius of a grid cell.
    pub step: f32,
    /// Radius of a small mark.
    pub mark: f32,
    /// Width of outlines and dividers.
    pub ring: f32,
}

impl Default for Shape {
    /// [`Shape::STANDARD`].
    fn default() -> Self {
        Self::STANDARD
    }
}

impl Shape {
    /// The width of a one-point line in logical pixels at scale `scale`: whole device pixels,
    /// at least one, rounded down — as a browser snaps a 1px border (Chromium: 1 device pixel at
    /// 125 and 150 %, 2 at 200 %). Rounded to nearest it was 2 at 150 %, a line half again
    /// as thick as at 125 %.
    pub fn hairline(scale: f32) -> f32 {
        let scale = scale.max(0.5);
        (scale.floor().max(1.0)) / scale
    }

    /// Radii taken from the standard scale (`kit::standard`): the kit has no numbers of its own.
    pub const STANDARD: Self = Self {
        island: standard::PANEL.r(),
        tray: standard::TRAY.r(),
        key: standard::ICON_KEY.r(),
        rail: standard::ICON_KEY.r(),
        pad: standard::R_PANEL,
        block: standard::BLOCK.r(),
        step: standard::R_CONTROL,
        mark: standard::MARK.r(),
        ring: 1.0,
    };

    /// [`Shape::STANDARD`] with the radii of the live token table (feature `inspect`): the
    /// look is built with it, so an edited radius role shows at the next rebuild of the look.
    pub fn live() -> Self {
        Self {
            island: standard::PANEL.live_r(),
            tray: standard::TRAY.live_r(),
            key: standard::ICON_KEY.live_r(),
            rail: standard::ICON_KEY.live_r(),
            pad: standard::Radius::Panel.live(),
            block: standard::BLOCK.live_r(),
            step: standard::Radius::Control.live(),
            mark: standard::MARK.live_r(),
            ring: 1.0,
        }
    }
}

/// Whether a palette is light, judged by the workspace lightness, like the selection shades.
pub fn is_light(tokens: &Tokens) -> bool {
    accent::contrast(tokens.workspace, Color::WHITE) < 2.0
}

#[cfg(any(test, feature = "testing"))]
thread_local! {
    static INK: Cell<Option<Color>> = const { Cell::new(None) };
}

/// Makes every text and icon ink the single color `ink`, for reference image sheets drawn twice
/// (transparent gives the true background under a glyph, white and black give each pixel's
/// coverage); `None` leaves inks as they are. Tests only.
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn set_sheet_ink(ink: Option<Color>) {
    INK.with(|cell| cell.set(ink));
}

/// The ink [`set_sheet_ink`] put in place of every other; always `None` outside of tests. An ink that
/// is made from another (moved toward the text to read) asks here, or half of it stays on the sheet
/// where the letters should be clear.
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn sheet_ink() -> Option<Color> {
    #[cfg(any(test, feature = "testing"))]
    if let Some(ink) = INK.with(Cell::get) {
        return Some(ink);
    }
    None
}

/// The inks of the look, text and icons (`t1`–`t3`, `icon`, the `text*` tokens and key labels):
/// what reference sheets capture and replace. Backgrounds, roles and light are left alone.
fn paint_ink(colors: &mut Tokens, materials: &mut Materials, ink: Color) {
    for token in [
        &mut colors.text,
        &mut colors.text_dim,
        &mut colors.text_faint,
        &mut colors.text_on_accent,
        &mut materials.icon,
        &mut materials.t1,
        &mut materials.t2,
        &mut materials.t3,
    ] {
        *token = ink;
    }
}

impl Look {
    /// The look of `palette` with the person's `choice`.
    pub fn build(palette: Palette, choice: Options) -> Self {
        let mut colors = palette.tokens;
        let light = is_light(&colors);
        if let Some(rgb) = choice.accent {
            // The person's accent is for the one main button of a window: an open tab, a button that
            // is on and the selection keep the theme's own tone.
            colors.accent_fill = accent::shades(rgb, light).fill;
        }
        // Meaning colours follow the final accent: the chosen one, if any.
        if let Some(hues) = palette.hues {
            let derived = hues.derive(&Around::of(&colors, palette.series_chroma));
            colors.warning = derived.warning;
            colors.series = derived.series;
        }
        let mut materials = palette.materials;
        // The bar lies on a panel; the thumb must also read on the window and the islands, and
        // under the layers a panel lays on top: the dimming of an inactive panel and the neon light
        // along the edge of the active one. The veil goes toward the palette's own ground in every
        // theme, as the veil of a panel does; on a dark palette that is near black.
        let veil = materials.base;
        let material = palette.material;
        // Spread of the material background: text and icons hold both of its ends, on any palette
        // under the material. `fit` leaves good inks alone: pairs that already held the floor look
        // the same bit for bit. This comes before the scrollbar, which is fitted to `t1`.
        let ground = if let Some(cast) = &palette.cast {
            cast.ends()
        } else if palette.flat {
            Span {
                dark: colors.panel,
                light: colors.panel,
            }
        } else {
            let ground =
                material.ground_span(&lumora_fx::ground::Under::new(colors.panel, colors.title));
            if material.panel.shade.is_none() {
                lit(ground, &colors)
            } else {
                ground
            }
        };
        let grounds = ink_grounds(ground, veil, choice.recede);
        let contrast = choice.prefers.contrast;
        let floor = contrast.floor(text_floor(&material, palette.cast));
        let given = materials.t1;
        [materials.t1, materials.t2, materials.t3] =
            fit_text([materials.t1, materials.t2, materials.t3], &grounds, floor);
        [colors.text, colors.text_dim, colors.text_faint] = fit_text(
            [colors.text, colors.text_dim, colors.text_faint],
            &grounds,
            floor,
        );
        let graphic = contrast.floor(super::ink::GRAPHIC_MIN);
        materials.icon = super::ink::fit(materials.icon, &grounds, graphic);
        firm(contrast, &mut colors, &mut materials);
        // The button plate keeps its letters readable together with the press circle.
        materials.plate = super::state::plate_for(
            materials.plate,
            materials.t1,
            materials.hover,
            materials.ripple_hold,
            choice.hover_floor,
        );
        let mut veils = Vec::with_capacity(2);
        if choice.recede > 0 {
            veils.push((veil, f32::from(choice.recede) / 100.0));
        }
        if choice.neon {
            let glow = super::light::edge_peak(NEON_IN, choice.glow);
            veils.push((colors.accent, glow));
        }
        let bar = ScrollBar::fit(
            colors.panel,
            materials.t1,
            colors.accent,
            &[
                colors.panel,
                colors.workspace,
                materials.raise,
                materials.base,
            ],
            &veils,
        );
        let (thumb, mark) = (colors.text, materials.t3);
        // On smoked glass what is on has the warmth the theme gave the main text: made lighter to stand off the
        // second one, that text is nearly white, and its fill is cold beside the glass.
        let neutral = if colors.glass > 0.0 {
            given
        } else {
            materials.t1
        };
        // The sheet ink override comes after the scrollbar: it is fitted to
        // the real colors, and only the glyphs and icons themselves are replaced.
        if let Some(ink) = sheet_ink() {
            paint_ink(&mut colors, &mut materials, ink);
        }
        let empty = palette
            .empty
            .unwrap_or_else(|| empty_of(colors.workspace, colors.panel));
        let mut look = Self {
            choice,
            palette,
            light,
            step_sheen: light.then_some(Color::WHITE),
            veil,
            empty,
            colors,
            materials,
            app: AppColors::EMPTY,
            bar,
            shape: Shape::live(),
            fonts: palette.fonts,
            material,
            ground,
            thumb,
            mark,
            neutral,
        };
        // Own variables are fitted to the final general colours, then share the sheet override.
        look.app = palette.app.fitted(&look);
        if let Some(ink) = sheet_ink() {
            look.app.paint_text(ink);
        }
        look
    }

    /// The colour the theme gives to what is on and done ([`Palette::filled`]), seen on the panels.
    pub(crate) fn filled(&self) -> Option<Color> {
        let filled = self.palette.filled?;
        Some(accent::graphic(filled, self.colors.panel))
    }

    /// The part of a bar that is done: [`Look::filled`], else the tone of the thumb of a scroll bar.
    pub(crate) fn done(&self) -> Color {
        self.filled().unwrap_or(self.bar.rest)
    }

    /// The cast panels are cut from now; `None` — they are flat.
    pub fn sheet(&self) -> Option<Cast> {
        self.palette.cast.filter(|_| self.choice.sheets)
    }

    /// [`Palette::sheer`] as it is now: with materials off there is nothing behind a display to see.
    pub(crate) fn sheer(&self) -> Option<Span> {
        self.palette.sheer.filter(|_| self.choice.sheets)
    }
}

/// The lines round the parts and between them, seen from afar where more contrast is asked for.
fn firm(contrast: Contrast, colors: &mut Tokens, materials: &mut Materials) {
    let grounds = [
        colors.panel,
        colors.workspace,
        materials.raise,
        materials.base,
    ];
    let mut soft = colors.soft_rule.unwrap_or(colors.edge_soft);
    for line in [
        &mut materials.hair,
        &mut materials.hair_strong,
        &mut materials.plate_edge,
        &mut colors.edge,
        &mut colors.edge_soft,
        &mut colors.dialog_edge,
        &mut soft,
    ] {
        if let Some(seen) = contrast.line(*line, &grounds) {
            *line = seen;
        }
    }
    colors.soft_rule = colors.soft_rule.map(|_| soft);
}

/// How far the ground of empty room ([`Look::empty`]) stands from the workspace at least: it
/// reads as "nothing here", not as a strip of the panel.
pub(crate) const EMPTY_MIN: f32 = 1.12;

/// The ground of empty room over the workspace `field` next to the panel `panel`: three quarters
/// of the way to the panel, then away from the field (toward white on a dark one, black on a light
/// one, by its contrast, not by a light/dark theme) until [`EMPTY_MIN`] apart from it.
pub(crate) fn empty_of(field: Color, panel: Color) -> Color {
    let base = mix(field, panel, 0.75);
    let away = super::ink::contrast_color(field);
    (0..=40)
        .map(|n| mix(base, away, n as f32 * 0.005))
        .find(|ground| super::ink::contrast(*ground, field) >= EMPTY_MIN)
        .unwrap_or_else(|| mix(base, away, 0.2))
}

/// The span of a panel's ground under the light that crosses a panel (`light` of `Part::Panel` in the
/// style table): the lightest spot under its white, the darkest under its shade. A material with a
/// light of its own has it in its span already.
fn lit(span: Span, colors: &Tokens) -> Span {
    use crate::style::{self, Name, Part, State};
    let mut out = span;
    let beams = [State::Rest, State::On].map(|state| style::style(Part::Panel, state).light);
    for beam in beams.into_iter().flatten() {
        for tint in [beam.from, beam.to] {
            let over = |ground: Color, top: Color, share: f32| mix(ground, top, share);
            match tint.name {
                Name::White => {
                    let spot = over(span.light, Color::WHITE, tint.share);
                    if accent::contrast(spot, Color::BLACK)
                        > accent::contrast(out.light, Color::BLACK)
                    {
                        out.light = spot;
                    }
                }
                Name::Shade => {
                    let spot = over(span.dark, Color::BLACK, tint.share * colors.shade);
                    if accent::contrast(spot, Color::BLACK)
                        < accent::contrast(out.dark, Color::BLACK)
                    {
                        out.dark = spot;
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// Text backgrounds on a material: both ends of the spread, and the same under the dimming layer of
/// an inactive panel (`Recede`), which the view lays over the panel (`kit::parts::surface`); the
/// pixel test of color pairs measures the background under it.
pub fn ink_grounds(span: Span, veil: Color, recede: u8) -> Vec<Color> {
    let mut grounds = vec![span.dark, span.light];
    let dim = f32::from(recede.min(RECEDE_MAX)) / 100.0;
    if dim > 0.0 {
        grounds.extend([span.dark, span.light].map(|g| mix(g, veil, dim)));
    }
    grounds
}

/// The floor of quiet text on a material with a ground of its own (a sheet, the light of a panel): above 4.5 : 1, since the span is the mean of a few pixels and a letter can stand on a
/// lighter vein, on the working area between panels or under the shadow of an open menu, which the
/// span does not hold.
pub(crate) const QUIET_ON_MATERIAL: f32 = super::ink::QUIET_MIN;

/// The floor text is fitted to: [`QUIET_ON_MATERIAL`] on a material with a ground of its own, AA
/// (4.5 : 1) on flat fills, where the span is the fills themselves.
pub(crate) fn text_floor(material: &Material, cast: Option<Cast>) -> f32 {
    if cast.is_none() && material.panel.is_plain() {
        super::ink::TEXT_MIN
    } else {
        QUIET_ON_MATERIAL
    }
}

/// Three text levels against the backgrounds `grounds` with the smallest change
/// (`ink::fit::keep_text`): a good level stays as is, one below `floor` is fitted, keeping the
/// hierarchy steps.
fn fit_text(three: [Color; 3], grounds: &[Color], floor: f32) -> [Color; 3] {
    super::ink::fit::keep_text(three, grounds, floor)
}

thread_local! {
    /// The look in force: the window's own one, or the look of the scope being walked now. Shared,
    /// so that entering a scope swaps a pointer and a reader may hold it while a scope is entered.
    static LOOK: RefCell<Rc<Worn>> = RefCell::new(Worn::new(first()));
    /// Number of the look in force. Every look a thread builds — a [`set`] that changes it, a
    /// [`reset`], a scope with new values — takes the next number, so two looks never share one.
    /// Caches of ready geometry that recognise themselves by their own key (size, content edit)
    /// take it too; otherwise they would draw an old look after a theme change, or the look of
    /// another panel.
    static EPOCH: Cell<u64> = const { Cell::new(0) };
    /// The last number given out.
    static ISSUED: Cell<u64> = const { Cell::new(0) };
    /// How many scopes are entered now.
    static DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// The look before the application puts its own in: the dark sample.
fn first() -> Look {
    #[cfg(any(test, feature = "testing"))]
    crate::testing::fonts::only_own();
    // The kit's own tests begin with the font of the tests: iced's default one is another on every
    // machine, and so would be the widths.
    #[cfg(test)]
    let palette = Palette {
        fonts: crate::testing::palette(crate::testing::Theme::Dark).fonts,
        ..Palette::dark()
    };
    #[cfg(not(test))]
    let palette = Palette::dark();
    Look::build(palette, Options::default())
}

/// The number of the look in force: a different number means another look, and ready geometry
/// has to be built again. Inside a [`scope()`] it is the number of the scope's look, which stays
/// the same from frame to frame while its values do; a cache owned by one part sees one number.
pub fn epoch() -> u64 {
    EPOCH.with(Cell::get)
}

/// The next number of a look.
fn issue() -> u64 {
    ISSUED.with(|issued| {
        let next = issued.get().wrapping_add(1);
        issued.set(next);
        next
    })
}

/// Reads the look in force without copying it: [`Look`] is several kilobytes.
pub fn with<T>(read: impl FnOnce(&Look) -> T) -> T {
    // The pointer is taken out first: `read` may enter a scope (draw a child) while it reads.
    let look = LOOK.with(|look| Rc::clone(&look.borrow()));
    read(&look.look)
}

/// Puts `look` in for this thread as the window's own; nothing happens when it is the same. The
/// next number tells the caches of ready geometry to build anew. Call it from the application's
/// `view` or `update`, outside any scope.
pub fn set(look: Look) {
    debug_assert_eq!(depth(), 0, "scheme::set inside a scope");
    LOOK.with(|cell| {
        if cell.borrow().look != look {
            *cell.borrow_mut() = Worn::new(look);
            EPOCH.with(|epoch| epoch.set(issue()));
        }
    });
}

/// Puts `look` in for this thread and moves to the next number even when it is the same: values
/// behind it changed (for example a material values file).
pub fn reset(look: Look) {
    debug_assert_eq!(depth(), 0, "scheme::reset inside a scope");
    LOOK.with(|cell| *cell.borrow_mut() = Worn::new(look));
    EPOCH.with(|epoch| epoch.set(issue()));
}

/// How many scopes are entered now: 0 while the application builds its view.
pub fn depth() -> u32 {
    DEPTH.with(Cell::get)
}

/// A scope's look is in force while this value lives; dropping it brings the look before it back.
#[must_use = "the look holds only while this value lives"]
struct Entered {
    look: Rc<Worn>,
    epoch: u64,
}

/// Puts the shared `look` numbered `epoch` in force until the returned value is dropped.
fn enter(look: &Rc<Worn>, epoch: u64) -> Entered {
    let before = LOOK.with(|cell| cell.replace(Rc::clone(look)));
    let number = EPOCH.with(|cell| cell.replace(epoch));
    DEPTH.with(|depth| depth.set(depth.get() + 1));
    Entered {
        look: before,
        epoch: number,
    }
}

impl Drop for Entered {
    fn drop(&mut self) {
        LOOK.with(|cell| *cell.borrow_mut() = Rc::clone(&self.look));
        EPOCH.with(|cell| cell.set(self.epoch));
        DEPTH.with(|depth| depth.set(depth.get().saturating_sub(1)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Which tab of a tray is open is seen by its plate, not only by the tone of its word.
    #[test]
    fn the_open_tab_stands_apart_from_its_tray() {
        use crate::style::{Case, Part, State};
        for palette in [Palette::dark(), Palette::light()] {
            let look = Look::build(palette, Options::default());
            let tray = look.materials.tray;
            let plate = Case::from(Part::Segment).flat(&look, State::On);
            let ratio = super::super::ink::contrast(crate::state::over(plate, tray), tray);
            assert!(ratio >= 1.25, "{ratio:.2}");
        }
    }

    /// On smoked glass what is on, a key or a tab, is as warm as the main text of the theme was asked to be; on
    /// a plain panel it is a tint of that text as it is read.
    #[test]
    fn what_is_on_is_warm_on_smoked_glass() {
        use crate::style::{Case, Part, State};
        let warm = Color::from_rgb8(0xff, 0xe4, 0xc4);
        let tab = |glass: f32| {
            let mut palette = Palette::dark();
            palette.materials.t1 = warm;
            palette.tokens.glass = glass;
            let look = Look::build(palette, Options::default());
            let tab = Case::from(Part::Segment).flat(&look, State::On);
            (
                look.neutral,
                look.materials.t1,
                tab.scale_alpha(1.0 / tab.a),
            )
        };
        let (key, _, plate) = tab(1.0);
        assert_eq!((key, plate), (warm, warm));
        let (key, text, plate) = tab(0.0);
        assert_eq!((key, plate), (text, text));
    }

    /// Asked for more contrast, the look has its words, icons and lines further from their grounds; the
    /// grounds stay, and so does everything where nothing is asked for.
    #[test]
    fn more_contrast_is_seen() {
        use super::super::ink::contrast;
        use crate::style::{Case, Part, State};
        let of = |palette, contrast| {
            let mut choice = Options::default();
            choice.prefers.contrast = contrast;
            Look::build(palette, choice)
        };
        for palette in [Palette::dark(), Palette::light()] {
            let plain = of(palette, Contrast::NoPreference);
            let more = of(palette, Contrast::More);
            let (m, c) = (&more.materials, &more.colors);
            for ground in [m.raise, c.panel] {
                for words in [m.t1, m.t2, m.t3, c.text, c.text_dim, c.text_faint] {
                    assert!(contrast(words, ground) >= 7.0, "{words:?} on {ground:?}");
                }
                assert!(contrast(m.icon, ground) >= 4.5);
                for line in [m.hair, m.hair_strong, m.plate_edge, c.edge, c.edge_soft] {
                    assert!(contrast(line, ground) >= 3.0, "{line:?} on {ground:?}");
                }
            }
            assert_eq!(
                (m.raise, m.base),
                (plain.materials.raise, plain.materials.base)
            );
            assert!(contrast(plain.materials.t3, c.panel) < contrast(m.t3, c.panel));
            for part in [Part::Field, Part::Button, Part::Select, Part::Menu] {
                let edge = Case::from(part).edge(&more, State::Rest);
                let edge = edge.expect("an edge");
                assert!(Case::from(part).edge_width(&more, State::Rest) > 0.0);
                let seen = edge.a == 1.0 && contrast(edge, c.panel) >= 3.0;
                assert!(seen, "{part:?}: {edge:?}");
            }
            let less = of(palette, Contrast::Less);
            assert_eq!(less.materials, plain.materials);
            assert_eq!(less.colors, plain.colors);
        }
    }

    /// The ground of empty room stands apart from the workspace on a dark and a light palette alike,
    /// quieter than the panel; a palette's own value is taken as it is.
    #[test]
    fn the_empty_ground_stands_apart_from_the_workspace() {
        for palette in [Palette::dark(), Palette::light()] {
            let look = Look::build(palette, Options::default());
            let field = look.colors.workspace;
            assert!(
                super::super::ink::contrast(look.empty, field) >= EMPTY_MIN - 1e-3,
                "{:?} on {field:?}",
                look.empty
            );
            assert_ne!(look.empty, look.colors.panel);
        }
        let own = Color::from_rgb8(0x20, 0x30, 0x40);
        let look = Look::build(
            Palette {
                empty: Some(own),
                ..Palette::dark()
            },
            Options::default(),
        );
        assert_eq!(look.empty, own);
    }
}
