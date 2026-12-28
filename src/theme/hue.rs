//! Meaning colours as a template: the application says what a colour means — its hue and
//! chroma in OKLCH — once, and the kit derives it for each theme from the theme's panel. The theme gives its panels and `accent`; `warning` and the `series` follow.
//!
//! The derivation is CSS first, then two rules of the kit on top:
//!
//! 1. **CSS.** The side comes from `contrast-color(<panel>)` (white: a dark panel), and the colour
//!    is `light-dark()` of two relative colours: the meaning itself on a dark panel,
//!    `oklch(from <meaning> calc(l - 0.25) calc(c * k) h)` on a light one, where `k` is the
//!    theme's [`Palette::series_chroma`](crate::scheme::Palette) for the series (1 for `warning`).
//!    [`Hues::base`] gives exactly this, and a test holds it equal to what Chrome draws from the
//!    same CSS (`golden/browser/hues.html`).
//! 2. **The floor (kit).** A colour below its contrast floor against the panel (`warning` is read
//!    as words, 4.5 : 1; a series colour is graphics, 3 : 1) moves its OKLCH lightness away from
//!    the panel by the smallest step ([`crate::ink::fit_lch`]).
//! 3. **Apart (kit).** A colour too close to its neighbours (`deltaEOK` below the thresholds
//!    `WARNING_ACCENT`, `WARNING_DANGER`, `WARNING_SERIES`, [`SERIES`]) becomes the nearest
//!    colour within its hue corridor that is apart from all of them and still holds the floor. A
//!    change of hue or chroma costs twice a change of lightness: the hue is the application's
//!    meaning, the lightness is the theme's. CSS has no such rule.
//!
//! When nothing in the corridor holds, the fallback hue is tried, then the rules give way, the
//! youngest first (the series, then `accent`, then `danger`); the contrast floor never does.
//! [`Derived`] says which colour had to give way.

use iced::Color;

use super::palette::Tokens;
use crate::ink;
use crate::oklch::{self, Lch};

/// Lightness a light panel takes off a meaning: `oklch(from <meaning> calc(l - 0.25) c h)`. A
/// meaning is written for a dark panel; 0.25 brings the kit's orange `warning` (L 0.78) to 5 : 1
/// on a light panel, above the 4.5 : 1 of words, with no search.
pub(crate) const LIGHT_DROP: f32 = 0.25;

/// `warning` and `accent` at least this far apart (`deltaEOK`): a lit "attention" toggle and a lit
/// "selected" one side by side stay two colours.
pub(crate) const WARNING_ACCENT: f32 = 0.10;
/// `warning` and `danger` at least this far apart: attention is not read as recording or error.
pub(crate) const WARNING_DANGER: f32 = 0.15;
/// `warning` and every series colour at least this far apart.
pub(crate) const WARNING_SERIES: f32 = 0.10;
/// Two series colours at least this far apart, and a series colour that stands apart from the
/// signals ([`Hue::apart`]) this far from `live`, `accent` and `danger`.
pub const SERIES: f32 = 0.08;

/// Step of hue in the corridor search, degrees.
const HUE_STEP: f32 = 0.5;
/// Step of lightness in the corridor search.
const L_STEP: f32 = 0.0025;
/// Steps of the first, coarse pass of the search.
const COARSE_HUE: f32 = 2.0;
const COARSE_L: f32 = 0.02;
/// A change of hue and chroma costs this many times a change of lightness, squared (twice).
const HUE_COST: f32 = 4.0;

/// What a colour means: OKLCH on a dark panel, written once for every theme.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Hue {
    /// Lightness on a dark panel, 0…1.
    pub l: f32,
    /// Chroma.
    pub c: f32,
    /// Hue, degrees.
    pub h: f32,
    /// Hues, in degrees, where a replacement may be looked for when the colour is too close to a
    /// neighbour: from the first to the second, counterclockwise (it may cross 0°).
    pub corridor: (f32, f32),
    /// A hue to try when nothing in the corridor holds.
    pub fallback: Option<f32>,
    /// The colour also stands apart from `live`, `accent` and `danger` ([`SERIES`]) and is derived
    /// after `warning` (the quiet last colour of a series).
    pub apart: bool,
    /// The theme's own colour in place of the derived one: kept as it is, checked by the same
    /// rules in the tests (a class of a theme overriding a variable of `:root`).
    pub keep: Option<Color>,
}

impl Hue {
    /// The meaning `oklch(l c h)`, with a corridor of ±15° around its hue.
    pub const fn new(l: f32, c: f32, h: f32) -> Self {
        Self {
            l,
            c,
            h,
            corridor: (h - 15.0, h + 15.0),
            fallback: None,
            apart: false,
            keep: None,
        }
    }

    /// The same meaning with the corridor `from`…`to` (degrees).
    #[must_use]
    pub const fn corridor(mut self, from: f32, to: f32) -> Self {
        self.corridor = (from, to);
        self
    }

    /// The same meaning with a fallback hue.
    #[must_use]
    pub const fn fallback(mut self, h: f32) -> Self {
        self.fallback = Some(h);
        self
    }

    /// The same meaning, standing apart from the signals as well.
    #[must_use]
    pub const fn apart(mut self) -> Self {
        self.apart = true;
        self
    }

    /// The theme's own colour, kept in place of the derived one.
    #[must_use]
    pub const fn keep(mut self, color: Color) -> Self {
        self.keep = Some(color);
        self
    }

    /// The meaning as a colour (the dark side), clipped as Chrome clips.
    pub fn color(self) -> Color {
        oklch::clip(self.lch())
    }

    fn lch(self) -> Lch {
        Lch {
            l: self.l,
            c: self.c,
            h: self.h.to_radians(),
        }
    }
}

/// The meanings an application gives: `warning` and the six series colours.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Hues {
    /// Attention: orange.
    pub warning: Hue,
    /// Colours of a series, taken in turn.
    pub series: [Hue; 6],
}

/// The colours a theme gets from [`Hues`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Derived {
    /// `warning`.
    pub warning: Color,
    /// The series.
    pub series: [Color; 6],
    /// `warning` gave way on a rule: nothing in its corridor or at its fallback held all of them.
    pub warning_gave_way: bool,
    /// The same for each series colour.
    pub series_gave_way: [bool; 6],
}

/// The colours of a theme the derivation reads.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Around {
    /// The panel: it decides the side and the floors are measured against it.
    pub panel: Color,
    /// The selection colour.
    pub accent: Color,
    /// Something live.
    pub live: Color,
    /// Danger.
    pub danger: Color,
    /// The theme's chroma of the series, 1 for the meaning as written.
    pub series_chroma: f32,
}

impl Around {
    /// The ground of `tokens` with the series chroma `series_chroma`.
    pub fn of(tokens: &Tokens, series_chroma: f32) -> Self {
        Self {
            panel: tokens.panel,
            accent: tokens.accent,
            live: tokens.live,
            danger: tokens.danger,
            series_chroma,
        }
    }
}

/// CSS `light-dark(<light>, <dark>)` with the scheme taken from `contrast-color(<panel>)`: `dark`
/// when white contrasts more with the panel.
pub(crate) fn light_dark(panel: Color, light: Color, dark: Color) -> Color {
    if ink::contrast_color(panel) == Color::WHITE {
        dark
    } else {
        light
    }
}

impl Hues {
    /// The kit's own meanings: the orange `warning` and the quiet series of the samples (khaki,
    /// teal, orchid, rose, slate and a grey teal that stands apart). An application gives its own.
    pub const STANDARD: Self = Self {
        warning: Hue::new(0.78, 0.155, 59.0).corridor(35.0, 65.0),
        series: [
            Hue::new(0.720, 0.080, 121.9),
            Hue::new(0.732, 0.074, 212.8),
            Hue::new(0.700, 0.097, 314.8),
            Hue::new(0.705, 0.081, 354.5),
            Hue::new(0.714, 0.028, 264.4),
            Hue::new(0.695, 0.043, 184.6).corridor(140.0, 190.0).apart(),
        ],
    };

    /// The same meanings with the series colour `index` replaced by `hue`.
    #[must_use]
    pub const fn with_series(mut self, index: usize, hue: Hue) -> Self {
        self.series[index] = hue;
        self
    }

    /// The same meanings with `warning` replaced by `hue`.
    #[must_use]
    pub const fn with_warning(mut self, hue: Hue) -> Self {
        self.warning = hue;
        self
    }

    /// Step 1 only, the CSS part: `light-dark()` of the meaning and of
    /// `oklch(from <meaning> calc(l - 0.25) calc(c * k) h)`, side by `contrast-color(<panel>)`.
    /// `warning` first, then the series. A kept colour is itself.
    pub fn base(&self, ground: &Around) -> (Color, [Color; 6]) {
        let warning = css(self.warning, ground.panel, 1.0);
        let series = self
            .series
            .map(|h| css(h, ground.panel, ground.series_chroma));
        (warning, series)
    }

    /// The colours of a theme: the CSS part, then the floor and the distance rules of the kit (see
    /// the module docs). The series without [`Hue::apart`] come first, in turn, then `warning`,
    /// then the series that stand apart; each is measured against those already derived.
    pub fn derive(&self, ground: &Around) -> Derived {
        let mut series = [Color::BLACK; 6];
        let mut series_gave_way = [false; 6];
        let mut done: Vec<usize> = Vec::with_capacity(6);
        for (i, hue) in self.series.iter().enumerate().filter(|(_, h)| !h.apart) {
            let rules: Vec<Rule> = done
                .iter()
                .map(|&j| Rule::new(series[j], SERIES, Rank::Series))
                .collect();
            (series[i], series_gave_way[i]) =
                place(*hue, ground, ground.series_chroma, ink::GRAPHIC_MIN, &rules);
            done.push(i);
        }
        let mut rules = vec![
            Rule::new(ground.accent, WARNING_ACCENT, Rank::Accent),
            Rule::new(ground.danger, WARNING_DANGER, Rank::Danger),
        ];
        rules.extend(
            done.iter()
                .map(|&j| Rule::new(series[j], WARNING_SERIES, Rank::Series)),
        );
        let (warning, warning_gave_way) = place(self.warning, ground, 1.0, ink::TEXT_MIN, &rules);
        for (i, hue) in self.series.iter().enumerate().filter(|(_, h)| h.apart) {
            let mut rules = vec![
                Rule::new(ground.accent, SERIES, Rank::Accent),
                Rule::new(ground.danger, SERIES, Rank::Danger),
                Rule::new(ground.live, SERIES, Rank::Series),
                Rule::new(warning, WARNING_SERIES, Rank::Series),
            ];
            rules.extend(
                done.iter()
                    .map(|&j| Rule::new(series[j], SERIES, Rank::Series)),
            );
            (series[i], series_gave_way[i]) =
                place(*hue, ground, ground.series_chroma, ink::GRAPHIC_MIN, &rules);
            done.push(i);
        }
        Derived {
            warning,
            series,
            warning_gave_way,
            series_gave_way,
        }
    }
}

/// Which rule gives way first when nothing holds them all: the series, then `accent`, then
/// `danger`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    Series,
    Accent,
    Danger,
}

/// A neighbour and the distance to keep from it.
#[derive(Debug, Clone, Copy)]
struct Rule {
    neighbour: oklch::Lab,
    min: f32,
    rank: Rank,
}

impl Rule {
    fn new(neighbour: Color, min: f32, rank: Rank) -> Self {
        Self {
            neighbour: oklch::lab(oklch::on_screen(neighbour)),
            min,
            rank,
        }
    }
}

/// Step 1 for one meaning: the relative colour on the panel's side. The meaning is an `oklch()`
/// colour, so `oklch(from` reads its channels as written, before any clipping: the light side
/// drops the lightness of the meaning itself.
fn css(hue: Hue, panel: Color, chroma: f32) -> Color {
    if let Some(kept) = hue.keep {
        return kept;
    }
    let meaning = Lch {
        c: hue.c * chroma,
        ..hue.lch()
    };
    let dark = oklch::clip(meaning);
    let light = oklch::clip(Lch {
        l: meaning.l - LIGHT_DROP,
        ..meaning
    });
    light_dark(panel, light, dark)
}

/// Steps 1–3 for one meaning: the colour and whether a rule gave way.
fn place(hue: Hue, ground: &Around, chroma: f32, floor: f32, rules: &[Rule]) -> (Color, bool) {
    let base = css(hue, ground.panel, chroma);
    if hue.keep.is_some() {
        return (base, false);
    }
    let target = ink::fit_lch(base, &[ground.panel], floor);
    let holds = |c: Color, rank: Option<Rank>| {
        let lab = oklch::lab(c);
        rules
            .iter()
            .filter(|r| rank.is_none_or(|least| r.rank > least))
            .all(|r| distance(lab, r.neighbour) >= r.min)
    };
    if holds(target, None) {
        return (target, false);
    }
    let mut corridors = vec![hue.corridor];
    if let Some(h) = hue.fallback {
        corridors.push((h, h));
    }
    // All rules first, then without the series, then without `accent`.
    for (n, relaxed) in [None, Some(Rank::Series), Some(Rank::Accent)]
        .into_iter()
        .enumerate()
    {
        for (k, corridor) in corridors.iter().enumerate() {
            // The fallback hue keeps its own side: the meaning at that hue.
            let at = if k == 0 {
                target
            } else {
                let moved = Hue {
                    h: corridor.0,
                    ..hue
                };
                ink::fit_lch(css(moved, ground.panel, chroma), &[ground.panel], floor)
            };
            if let Some(found) = search(at, *corridor, hue.c * chroma, floor, ground, &|c| {
                holds(c, relaxed)
            }) {
                return (found, n > 0);
            }
        }
    }
    (target, true)
}

/// The nearest colour to `target` with a hue in `corridor`, chroma `c`, any lightness, that holds
/// the floor against the panel and `holds`. A coarse grid first, then a fine one around its best
/// (the whole fine grid when the coarse one finds nothing): the same answer for a fraction of the
/// work.
fn search(
    target: Color,
    corridor: (f32, f32),
    c: f32,
    floor: f32,
    ground: &Around,
    holds: &dyn Fn(Color) -> bool,
) -> Option<Color> {
    let aim = oklch::lab(target);
    let span = (corridor.1 - corridor.0).rem_euclid(360.0);
    let grid = |from_h: f32, to_h: f32, step_h: f32, from_l: f32, to_l: f32, step_l: f32| {
        let mut best: Option<(f32, Color, f32, f32)> = None;
        let hues = ((to_h - from_h) / step_h).round().max(0.0) as u32;
        let ls = ((to_l - from_l) / step_l).round().max(0.0) as u32;
        for n in 0..=hues {
            let h_deg = from_h + n as f32 * step_h;
            let h = h_deg.to_radians();
            for k in 0..=ls {
                let l = (from_l + k as f32 * step_l).clamp(0.0, 1.0);
                let color = oklch::clip(Lch { l, c, h });
                // Clipping turns the hue near the edge of sRGB: the colour on screen keeps the
                // corridor.
                if ink::contrast(color, ground.panel) < floor
                    || !in_corridor(oklch::lch(color), corridor)
                    || !holds(color)
                {
                    continue;
                }
                let at = oklch::lab(color);
                let cost = ((at.l - aim.l).powi(2)
                    + HUE_COST * ((at.a - aim.a).powi(2) + (at.b - aim.b).powi(2)))
                .sqrt();
                if best.is_none_or(|(b, ..)| cost < b) {
                    best = Some((cost, color, h_deg, l));
                }
            }
        }
        best
    };
    let coarse = grid(
        corridor.0,
        corridor.0 + span,
        COARSE_HUE,
        0.0,
        1.0,
        COARSE_L,
    );
    let fine = match coarse {
        Some((_, _, h, l)) => grid(
            (h - COARSE_HUE).max(corridor.0),
            (h + COARSE_HUE).min(corridor.0 + span),
            HUE_STEP,
            l - COARSE_L,
            l + COARSE_L,
            L_STEP,
        )
        .or(coarse),
        None => grid(corridor.0, corridor.0 + span, HUE_STEP, 0.0, 1.0, L_STEP),
    };
    fine.map(|(_, color, ..)| color)
}

/// Whether the hue of `lch` is in `corridor`, with the slack of 8-bit rounding: a grey enough
/// colour has no hue to speak of.
pub(crate) fn in_corridor(lch: Lch, corridor: (f32, f32)) -> bool {
    if lch.c < GREY {
        return true;
    }
    // Rounding to 8 bits moves a and b by up to about 0.003: that much hue, plus one degree.
    let slack = 1.0 + (0.003 / lch.c).atan().to_degrees();
    let span = (corridor.1 - corridor.0).rem_euclid(360.0);
    let from = (lch.h.to_degrees() - corridor.0 + slack).rem_euclid(360.0);
    from <= span + 2.0 * slack
}

/// Chroma below which a colour counts as grey for its corridor.
const GREY: f32 = 0.02;

fn distance(x: oklch::Lab, y: oklch::Lab) -> f32 {
    ((x.l - y.l).powi(2) + (x.a - y.a).powi(2) + (x.b - y.b).powi(2)).sqrt()
}

#[cfg(test)]
mod tests;
