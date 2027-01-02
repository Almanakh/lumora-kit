//! A theme from a few colours. A [`Palette`] names about a hundred of them; a [`Seed`] is the panel, and what
//! else is yours to say: the accent, the ink, the window around. The rest is counted from the sample of the
//! same side, dark or light: every ground stands from your panel as far as the sample's stands from its own,
//! the words are moved until they read, and the meanings (live, a warning, danger, the colours of a chart)
//! are fitted to the panel too. So a theme of two lines is as readable as the samples.
//!
//! ```
//! use lumora_kit::scheme::{self, Look, Options, Seed};
//!
//! const FOREST: Seed = Seed::new([0x1b, 0x2a, 0x21]).accent([0xa8, 0xd8, 0x6e]);
//! scheme::set(Look::build(FOREST.palette(), Options::default()));
//! ```
//!
//! What the formula gives is a [`Palette`] as any other: change a colour of it that you want otherwise. Ready
//! seeds are in [`crate::themes`].

use iced::Color;

use super::Palette;
use crate::ink::{self, GRAPHIC_MIN, QUIET_MIN, TEXT_MIN};
use crate::oklch::{self, Lab, Lch};
use crate::theme::accent::{self, Rgb};
use crate::theme::hue::{Hue, Hues};

/// The floor of a sign, a line or a fill of the accent: that of graphics, with the margin quiet text has over
/// the floor of text. The veil of an inactive panel and the light of an active one lie over it.
const SIGN_MIN: f32 = GRAPHIC_MIN * QUIET_MIN / TEXT_MIN;

/// How much of the accent is in the row that is chosen: enough to know the theme by it, and the words on it
/// read as on any other step of the panel.
const CHOSEN_TINT: f32 = 0.14;
/// The chroma of that row, as a share of the accent's, when it takes the hue of the accent alone.
const CHOSEN_CHROMA: f32 = 0.22;

/// The most colour the second and the quiet text take from the ink: more of it is a coloured word.
const TEXT_CHROMA: f32 = 0.035;

/// The meanings of a theme made from a seed: those of the kit, but a warning that is too near to danger or to
/// the accent goes toward amber. Toward red, as in the samples, it would become a second danger on a tinted
/// light panel, where danger itself is darker.
const MEANINGS: Hues =
    Hues::STANDARD.with_warning(Hue::new(0.78, 0.155, 59.0).corridor(50.0, 95.0));

/// A few colours a whole [`Palette`] is counted from. See the [module](self).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Seed {
    /// The panels. It decides the side too: a theme is dark when white words read better on it.
    pub panel: Rgb,
    /// The window around the panels; `None` — as far from the panel as in the sample.
    pub base: Option<Rgb>,
    /// The ground of fields, lists and canvases; `None` — as far from the panel as in the sample.
    pub workspace: Option<Rgb>,
    /// The main text, whose tint the second and the quiet one take; `None` — that of the sample with a
    /// little of the panel in it.
    pub ink: Option<Rgb>,
    /// The main button, the focus, what is on; `None` — the ink of the sample: black, white and grey.
    pub accent: Option<Rgb>,
    /// Something live, all is well; `None` — the green of the sample.
    pub live: Option<Rgb>,
    /// What a warning and the colours of a chart mean, fitted to the panel; [`Hues::STANDARD`] with a
    /// warning that may go as far as amber.
    pub hues: Hues,
    /// How much colour the series of a chart have, 1 for `hues` as written.
    pub series_chroma: f32,
}

impl Seed {
    /// A theme with panels of this colour.
    pub const fn new(panel: Rgb) -> Self {
        Self {
            panel,
            base: None,
            workspace: None,
            ink: None,
            accent: None,
            live: None,
            hues: MEANINGS,
            series_chroma: 1.0,
        }
    }

    /// The window around the panels.
    #[must_use]
    pub const fn base(mut self, base: Rgb) -> Self {
        self.base = Some(base);
        self
    }

    /// The ground of fields, lists and canvases.
    #[must_use]
    pub const fn workspace(mut self, workspace: Rgb) -> Self {
        self.workspace = Some(workspace);
        self
    }

    /// The main text.
    #[must_use]
    pub const fn ink(mut self, ink: Rgb) -> Self {
        self.ink = Some(ink);
        self
    }

    /// The main button, the focus, what is on.
    #[must_use]
    pub const fn accent(mut self, accent: Rgb) -> Self {
        self.accent = Some(accent);
        self
    }

    /// Something live.
    #[must_use]
    pub const fn live(mut self, live: Rgb) -> Self {
        self.live = Some(live);
        self
    }

    /// What a warning and the colours of a chart mean. An accent near the orange of the kit's warning asks for
    /// another one: `Hues::STANDARD.with_warning(…)`.
    #[must_use]
    pub const fn hues(mut self, hues: Hues) -> Self {
        self.hues = hues;
        self
    }

    /// How much colour the series of a chart have: below 1 they are quieter.
    #[must_use]
    pub const fn series_chroma(mut self, share: f32) -> Self {
        self.series_chroma = share;
        self
    }

    /// Whether the theme is light: black words read better on its panels.
    pub fn is_light(&self) -> bool {
        ink::extreme(accent::color(self.panel)) == Color::BLACK
    }

    /// The whole palette: smooth panels, iced's default font, as in the samples.
    pub fn palette(&self) -> Palette {
        let sample = if self.is_light() {
            Palette::light()
        } else {
            Palette::dark()
        };
        let mut palette = sample;
        palette.hues = Some(self.hues);
        palette.series_chroma = self.series_chroma;
        self.grounds(&sample, &mut palette);
        self.words(&mut palette);
        self.signs(&mut palette);
        palette
    }

    /// Every ground, as far from ours as that of the sample is from its own.
    fn grounds(&self, sample: &Palette, palette: &mut Palette) {
        let (from, own) = (&sample.tokens, &sample.materials);
        let panel = accent::color(self.panel);
        let ramp = Ramp::new(panel, self.base.map(accent::color));
        // White or black, the way the words of the window go.
        let end = ink::extreme(panel);
        let (t, m) = (&mut palette.tokens, &mut palette.materials);
        // Nearer to the middle, where a step toward the words would take one under its floor, the steps go
        // away from them.
        let worded = [
            t.card,
            t.control,
            t.selection,
            t.hover,
            m.tray,
            m.on,
            m.plate[0],
            m.knob[0],
            m.ctl[0],
        ];
        let away = worded
            .iter()
            .any(|of| ink::contrast(end, ramp.step([from.panel, *of], panel, None)) < QUIET_MIN);
        let back = away.then_some(end);
        let at = |of: Color| ramp.step([from.panel, of], panel, back);
        // A line or a rail carries no word: it goes toward the words, as in the sample.
        let line = |of: Color| ramp.step([from.panel, of], panel, None);

        let canvas = self
            .workspace
            .map_or_else(|| at(from.workspace), accent::color);
        for rule in [&mut t.grid, &mut t.grid_strong, &mut t.grid_faint] {
            *rule = ramp.step([from.workspace, *rule], canvas, None);
        }
        for cell in &mut m.cell {
            *cell = ramp.step([from.workspace, *cell], canvas, back);
        }
        (t.panel, t.workspace, m.raise, t.tab) = (panel, canvas, panel, panel);

        let base = self.base.map_or_else(|| at(own.base), accent::color);
        for ground in [&mut t.activity, &mut t.title, &mut t.panel_well] {
            *ground = ramp.step([own.base, *ground], base, None);
        }
        (m.base, m.status) = (base, base);

        for rule in [
            &mut t.edge,
            &mut t.edge_soft,
            &mut t.trough,
            &mut t.slider_rail,
            &mut m.track,
        ] {
            *rule = line(*rule);
        }
        t.soft_rule = t.soft_rule.map(line);
        for ground in [
            &mut t.control,
            &mut t.control_hover,
            &mut t.hover,
            &mut t.selection,
            &mut t.menu_off,
            &mut t.menu_off_keys,
            &mut t.tip_bg,
            &mut t.card,
            &mut t.dialog_edge,
            &mut m.tray,
            &mut m.on,
        ]
        .into_iter()
        .chain(&mut m.knob)
        .chain(&mut m.ctl)
        .chain(&mut m.plate)
        {
            *ground = at(*ground);
        }
        // The film under the mouse and of a press goes the way of the steps.
        if away {
            let film = ink::extreme(end);
            for layer in [&mut m.hover, &mut m.ripple, &mut m.ripple_hold] {
                *layer = Color { a: layer.a, ..film };
            }
        }
    }

    /// The three levels of text and the icons, in the tint of the ink, moved until they read on every
    /// ground a word lies on.
    fn words(&self, palette: &mut Palette) {
        let (t, m) = (&mut palette.tokens, &mut palette.materials);
        let tint = self.ink.map_or_else(
            || {
                let Lch { c, h, .. } = oklch::lch(t.panel);
                (c * 0.3, h)
            },
            |ink| {
                let Lch { c, h, .. } = oklch::lch(accent::color(ink));
                (c, h)
            },
        );
        let tinted = |of: Color, times: f32| {
            let c = (tint.0 * times).min(TEXT_CHROMA);
            oklch::on_screen(oklch::from_lch(Lch {
                l: oklch::lch(of).l,
                c,
                h: tint.1,
            }))
        };
        let main = self.ink.map_or_else(|| tinted(m.t1, 1.0), accent::color);
        // A level in the middle of the range shows less of a tint than one near white or black.
        let wanted = [main, tinted(m.t2, 2.0), tinted(m.t3, 2.0)];
        // The quiet text keeps a margin where the veil of an inactive panel may lie over it; on the plates
        // of buttons it only has to read.
        let veiled = [t.panel, t.workspace, m.base, m.tray];
        let plates = [t.card, t.selection, m.on, m.plate[0], t.control];
        let grounds: Vec<Color> = veiled.into_iter().chain(plates).collect();
        let quiet: Vec<f32> = [QUIET_MIN; 4].into_iter().chain([TEXT_MIN; 5]).collect();
        [m.t1, m.t2, m.t3] = ink::text(wanted, &grounds, &quiet);
        (t.text, t.text_dim, t.text_faint) = (m.t1, m.t2, m.t3);
        m.icon = ink::fit(tinted(m.icon, 2.0), &grounds, SIGN_MIN);
    }

    /// The accent and the meanings, as they are where they are seen, else nearer to white or black.
    fn signs(&self, palette: &mut Palette) {
        let (t, m) = (&mut palette.tokens, &mut palette.materials);
        let lies = [t.panel, t.workspace, m.base, m.tray, t.card];
        let seen = |of: Color| ink::fit(of, &lies, SIGN_MIN);
        if let Some(rgb) = self.accent {
            let accent = seen(accent::color(rgb));
            (t.accent, t.accent_fill, m.sel, m.on_glow) = (accent, accent, accent, accent);
            palette.filled = Some(accent);
            t.selection = oklch::on_screen(chosen(t.selection, accent));
        }
        if let Some(rgb) = self.live {
            let live = accent::color(rgb);
            (t.live, m.live) = (live, live);
        }
        for sign in [
            &mut t.accent,
            &mut t.accent_fill,
            &mut t.selected_edge,
            &mut t.live,
            &mut t.danger,
            &mut t.position,
            &mut m.sel,
            &mut m.live,
            &mut m.position,
        ] {
            *sign = seen(*sign);
        }
        t.slider_fill = ink::fit(t.slider_fill, &[t.panel], SIGN_MIN);
        m.on_glow = ink::fit(m.on_glow, &[m.on], SIGN_MIN);
        let rails = [m.track, m.tray];
        m.level = m.level.map(|step| ink::fit(step, &rails, GRAPHIC_MIN));
        // A series colour is drawn on a button and on the canvas too.
        let under = [t.panel, t.workspace, t.control];
        t.series_quiet = t.series_quiet.map(|of| ink::fit_lch(of, &under, SIGN_MIN));
    }
}

/// A step of the panel in the tint of the accent. An accent of the other side of the circle is not mixed
/// in, blue laid over cream is grey: the step takes its hue.
fn chosen(step: Color, accent: Color) -> Color {
    let ([under, over], [plate, hue]) = (
        [step, accent].map(oklch::lab),
        [step, accent].map(oklch::lch),
    );
    if under.a * over.a + under.b * over.b >= 0.0 {
        return oklch::mix(step, accent, CHOSEN_TINT);
    }
    oklch::from_lch(Lch {
        l: plate.l,
        c: hue.c * CHOSEN_CHROMA,
        h: hue.h,
    })
}

/// The tint of a theme at every lightness: the line through the window and its panel. A button on a cream
/// panel is a deeper cream and not a grey, as it would be with the tint of the panel alone.
#[derive(Debug, Clone, Copy)]
struct Ramp {
    panel: Lab,
    /// What a whole step of lightness, from black to white, adds to the two axes.
    slope: [f32; 2],
}

impl Ramp {
    /// Of a window `base` with this panel. Without one the tint of the panel grows a little on the way
    /// to the middle, as the window of a theme does.
    fn new(panel: Color, base: Option<Color>) -> Self {
        let panel = oklch::lab(panel);
        let other = base.map(oklch::lab).filter(|base| {
            // Two grounds of one lightness say nothing of the others.
            (base.l - panel.l).abs() > 0.02
        });
        let slope = other.map_or_else(
            || {
                let share = if panel.l > 0.5 {
                    -10.0
                } else {
                    1.0 / panel.l.max(0.05)
                };
                [panel.a * share, panel.b * share]
            },
            |base| {
                let over = panel.l - base.l;
                [(panel.a - base.a) / over, (panel.b - base.b) / over]
            },
        );
        Self { panel, slope }
    }

    /// The colour that stands from `to` as the sample's `of` does from `from`, in lightness as the eye
    /// takes it, in the tint of the theme. With `back`, white or black, a step toward it is made the other way.
    /// The alpha of `of` stays.
    fn step(&self, [from, of]: [Color; 2], to: Color, back: Option<Color>) -> Color {
        let seen = |of: Color| oklch::seen(oklch::lab(of).l);
        let step = seen(of) - seen(from);
        let step = match back {
            Some(end) if (step > 0.0) == (end == Color::WHITE) => -step,
            _ => step,
        };
        if step == 0.0 {
            return Color { a: of.a, ..to };
        }
        let l = oklch::unseen((seen(to) + step).clamp(0.0, 1.0));
        // Far from the panel the line has gone too far: the tint stays as it was on the way.
        let over = (l - self.panel.l).clamp(-REACH, REACH);
        let made = oklch::on_screen(oklch::color(Lab {
            l,
            a: self.panel.a + self.slope[0] * over,
            b: self.panel.b + self.slope[1] * over,
        }));
        Color { a: of.a, ..made }
    }
}

/// How far from the panel the tint goes on changing, in lightness.
const REACH: f32 = 0.14;

#[cfg(test)]
mod tests;
