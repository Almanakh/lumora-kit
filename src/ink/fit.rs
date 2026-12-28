//! The one ink function: a color for text, an icon or graphics on a background, with a guaranteed
//! contrast floor. It replaces separate per-case functions, each with its own step and threshold.
//!
//! The rule:
//! - a color that already holds the floor against every background is not changed, bit for bit (an
//!   approved look stays as it is);
//! - otherwise it becomes the nearest color of the same hue: lightness (HSL) moves away from the
//!   backgrounds until the floor holds. At the end of the lightness range that is white or black:
//!   hue first, then black or white, so a role color does not fade to gray sooner than needed;
//! - contrast is measured as the screen will show it: both colors at 8 bits per channel;
//! - text keeps its hierarchy: the second level is brighter than the quiet one, the main one is no
//!   quieter than the second (`text`).
//!
//! The search walks lightness in steps of 0.01 and refines by bisection, so it takes the smallest
//! shift, not the first step of a coarse grid. It runs in [`crate::scheme::Look::build`] (the inks
//! of the look) and where the background is only known while drawing (`accent::graphic`); an 8-bit
//! background is measured once.

use iced::Color;

use crate::theme::accent;
use crate::theme::palette::T2_OVER_T3;

/// Floor for normal text: WCAG AA.
pub const TEXT_MIN: f32 = 4.5;

/// Floor for graphics (icons, checkboxes, lines): WCAG 1.4.11.
pub const GRAPHIC_MIN: f32 = 3.0;

/// Floor for quiet text whose ground is not one colour: a material's ground (a span is the mean of
/// a few pixels, a letter can stand on a lighter vein), or a ground a dimming veil may lie over
/// (4.5 : 1 still holds under the 12 % veil of an inactive panel). One margin for both, so no
/// theme keeps a number of its own.
pub const QUIET_MIN: f32 = 5.4;

/// Lightness step of the search, refined by bisection afterwards.
const STEP: f32 = 0.01;

/// How far the main text stands from the second one, as the contrast of the two inks:
/// below it the two levels read as one.
pub const T1_OVER_T2: f32 = 1.25;

/// How many times to halve the last step.
const REFINE: u32 = 7;

/// WCAG relative luminance of a color, both as the screen shows it (8 bits per channel) and as it
/// was given. The floor holds for both: what is on screen, and the unrounded color that checks and
/// parts measure.
#[derive(Debug, Clone, Copy)]
struct Lum {
    screen: f32,
    exact: f32,
}

fn luminance(c: Color) -> Lum {
    let linear = |v: f32| {
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let eight = |v: f32| f32::from((v.clamp(0.0, 1.0) * 255.0).round() as u8) / 255.0;
    let of = |f: &dyn Fn(f32) -> f32| 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b);
    Lum {
        screen: of(&|v| linear(eight(v))),
        exact: of(&|v| linear(v.clamp(0.0, 1.0))),
    }
}

/// Contrast of `ink` against `ground`, measured the way [`fit`] does it: the worse of two (8-bit
/// and exact color). A color holds the floor `floor` only if `contrast >= floor`, and then `fit`
/// leaves it alone; this is what contrast checks and the state step (`kit::state`) use.
pub fn contrast(ink: Color, ground: Color) -> f32 {
    ratio(luminance(ink), luminance(ground))
}

/// Contrast of a pair: the worse of the two measures.
fn ratio(x: Lum, y: Lum) -> f32 {
    let one = |x: f32, y: f32| (x.max(y) + 0.05) / (x.min(y) + 0.05);
    one(x.screen, y.screen).min(one(x.exact, y.exact))
}

/// Contrast of a pair: the larger of the two measures. The floor of the next text level is taken
/// from it, so that the second level is brighter than the quiet one by either measure.
fn ratio_high(x: Lum, y: Lum) -> f32 {
    let one = |x: f32, y: f32| (x.max(y) + 0.05) / (x.min(y) + 0.05);
    one(x.screen, y.screen).max(one(x.exact, y.exact))
}

/// Luminance of the end of the lightness range: white (`up`) or black.
fn edge(up: bool) -> Lum {
    let v = if up { 1.0 } else { 0.0 };
    Lum {
        screen: v,
        exact: v,
    }
}

/// The color `want`, readable on every background in `grounds` at `floor`:1 or better (see the
/// module docs). With no backgrounds it is `want` itself.
pub fn fit(want: Color, grounds: &[Color], floor: f32) -> Color {
    fit_by(want, grounds, &|_| floor)
}

/// Like [`fit`], but each background has its own floor: `floor(i)` for `grounds[i]` (text
/// hierarchy: the second level is brighter than the quiet one on every background).
pub(crate) fn fit_by(want: Color, grounds: &[Color], floor: &dyn Fn(usize) -> f32) -> Color {
    let lums: Vec<Lum> = grounds.iter().map(|g| luminance(*g)).collect();
    let passes = |c: Color| {
        let l = luminance(c);
        lums.iter()
            .enumerate()
            .all(|(i, g)| ratio(l, *g) >= floor(i))
    };
    if passes(want) {
        return want;
    }
    // Which way to go: towards the end (white or black) farther from the worst background.
    let worst = |edge: Lum| {
        lums.iter()
            .map(|g| ratio(edge, *g))
            .fold(f32::INFINITY, f32::min)
    };
    let up = worst(edge(true)) >= worst(edge(false));
    walk(want, up, &passes)
}

/// Like [`fit`], but the colour stays on the side of the grounds it is on already, while black (white)
/// holds the floor there: a dark green on a middle ground gets darker, it does not turn into a bright
/// one because white stands a little farther from the darkest ground.
pub fn fit_near(want: Color, grounds: &[Color], floor: f32) -> Color {
    let lums: Vec<Lum> = grounds.iter().map(|g| luminance(*g)).collect();
    let holds = |l: Lum| lums.iter().all(|g| ratio(l, *g) >= floor);
    let own = luminance(want);
    for up in [false, true] {
        let beyond = lums.iter().all(|g| (own.exact > g.exact) == up);
        if beyond && holds(edge(up)) {
            return walk(want, up, &|c| holds(luminance(c)));
        }
    }
    fit(want, grounds, floor)
}

/// `want` moved in lightness toward white (`up`) or black by the smallest shift that `passes`;
/// the end of the range when none does.
fn walk(want: Color, up: bool, passes: &dyn Fn(Color) -> bool) -> Color {
    if passes(want) {
        return want;
    }
    let (h, s, l0) = accent::to_hsl(want);
    let at = |l: f32| {
        let c = accent::from_hsl(h, s, l.clamp(0.0, 1.0));
        // HSL at the very ends can step past 0 or 1 by a rounding error, which a renderer refuses.
        Color {
            r: c.r.clamp(0.0, 1.0),
            g: c.g.clamp(0.0, 1.0),
            b: c.b.clamp(0.0, 1.0),
            a: want.a,
        }
    };
    let sign = if up { 1.0 } else { -1.0 };
    let span = if up { 1.0 - l0 } else { l0 };
    let steps = (span / STEP).ceil() as u32;
    let mut before = 0.0_f32;
    for n in 1..=steps {
        let shift = (n as f32 * STEP).min(span);
        if passes(at(l0 + sign * shift)) {
            // Refine: the smallest shift between the previous one (fails) and this one (holds).
            let (mut low, mut high) = (before, shift);
            for _ in 0..REFINE {
                let middle = 0.5 * (low + high);
                if passes(at(l0 + sign * middle)) {
                    high = middle;
                } else {
                    low = middle;
                }
            }
            return at(l0 + sign * high);
        }
        before = shift;
    }
    // Even the end of the range fails the floor: take it (white or black), nothing gets closer.
    at(if up { 1.0 } else { 0.0 })
}

/// Three text levels (main, second, quiet) on the backgrounds `grounds`: the quiet one is at least
/// `quiet[i]`:1 against `grounds[i]` (a margin for a dimming layer, where one is laid over it),
/// the second is at least `TEXT_MIN` and [`T2_OVER_T3`] times the contrast of the quiet one on
/// every background, the main one is at least `TEXT_MIN` and no quieter than the second.
pub fn text(want: [Color; 3], grounds: &[Color], quiet: &[f32]) -> [Color; 3] {
    let t3 = fit_by(want[2], grounds, &|i| quiet.get(i).copied().unwrap_or(0.0));
    let over = |of: Color, times: f32| {
        let l = luminance(of);
        grounds
            .iter()
            .map(|g| (times * ratio_high(l, luminance(*g))).max(TEXT_MIN))
            .collect::<Vec<f32>>()
    };
    let t2_floor = over(t3, T2_OVER_T3);
    let t2 = fit_by(want[1], grounds, &|i| t2_floor[i]);
    let t1_floor = over(t2, 1.0);
    let t1 = fit_by(want[0], grounds, &|i| t1_floor[i]);
    [t1, t2, t3]
}

/// Three text levels on the backgrounds `grounds` with the smallest change (for grounds that vary
/// across a material): a level that holds `floor`:1 and is not quieter than the one below stays bit
/// for bit; otherwise it is fitted as in [`text`]: the second [`T2_OVER_T3`] times the contrast of
/// the quiet one, the main one no quieter than the second — and at least [`T1_OVER_T2`] from it
/// (`apart`).
pub(crate) fn keep_text(want: [Color; 3], grounds: &[Color], floor: f32) -> [Color; 3] {
    let lums: Vec<Lum> = grounds.iter().map(|g| luminance(*g)).collect();
    let holds = |ink: Color, under: Option<Color>| {
        let l = luminance(ink);
        lums.iter().all(|g| {
            ratio(l, *g) >= floor
                && under.is_none_or(|u| ratio(l, *g) >= ratio_high(luminance(u), *g))
        })
    };
    let over = |of: Color, times: f32| {
        let l = luminance(of);
        lums.iter()
            .map(|g| (times * ratio_high(l, *g)).max(floor))
            .collect::<Vec<f32>>()
    };
    let t3 = if holds(want[2], None) {
        want[2]
    } else {
        fit(want[2], grounds, floor)
    };
    let t2 = if holds(want[1], Some(t3)) {
        want[1]
    } else {
        let t2_floor = over(t3, T2_OVER_T3);
        fit_by(want[1], grounds, &|i| t2_floor[i])
    };
    let t1 = if holds(want[0], Some(t2)) {
        want[0]
    } else {
        let t1_floor = over(t2, 1.0);
        fit_by(want[0], grounds, &|i| t1_floor[i])
    };
    let t1 = apart(t1, t2, grounds);
    [t1, t2, t3]
}

/// The main level `t1` a step ([`T1_OVER_T2`]) away from the second `t2`: when the
/// floor pushed the second up to the main one, the main one moves on away from the grounds, as far
/// as white or black. The second and the quiet level stay where the floor put them; a material
/// keeps room for all three steps at the edge of its ground (`lumora_fx` materials).
fn apart(t1: Color, t2: Color, grounds: &[Color]) -> Color {
    let step = |a: Color| ratio(luminance(a), luminance(t2)) >= T1_OVER_T2;
    let Some(first) = grounds.first() else {
        return t1;
    };
    if step(t1) {
        return t1;
    }
    // Away from the grounds: the way the main text already stands from them.
    let up = luminance(t1).exact >= luminance(*first).exact;
    walk(t1, up, &step)
}

/// Black or white, whichever contrasts more with `ground` (the mark on a checkbox fill, `check`).
pub fn extreme(ground: Color) -> Color {
    let l = luminance(ground);
    if ratio(edge(false), l) >= ratio(edge(true), l) {
        Color::BLACK
    } else {
        Color::WHITE
    }
}

/// CSS `contrast-color(<ground>)` of CSS Color 5: white or black, whichever has the higher WCAG
/// 2.1 contrast with `ground` — the same choice Chrome 159 makes (checked against its frame,
/// `theme::hue`). White means the ground is dark: the side `light-dark()` takes.
pub fn contrast_color(ground: Color) -> Color {
    extreme(ground)
}

/// Like [`fit`], but the lightness moves in OKLCH, not HSL, and the colour is clipped to sRGB as
/// Chrome clips it ([`crate::oklch::clip`]): the step of a CSS relative colour
/// `oklch(from <want> calc(l ± d) c h)` with the smallest `d` that holds `floor`:1 against every
/// background. A colour that already holds is returned as it is. CSS has no such search (the
/// `color-contrast()` of early CSS Color 6 drafts was dropped): this is a rule of the kit on top
/// of CSS.
pub fn fit_lch(want: Color, grounds: &[Color], floor: f32) -> Color {
    let lums: Vec<Lum> = grounds.iter().map(|g| luminance(*g)).collect();
    let passes = |c: Color| {
        let l = luminance(c);
        lums.iter().all(|g| ratio(l, *g) >= floor)
    };
    if passes(want) {
        return want;
    }
    let worst = |edge: Lum| {
        lums.iter()
            .map(|g| ratio(edge, *g))
            .fold(f32::INFINITY, f32::min)
    };
    let up = worst(edge(true)) >= worst(edge(false));
    let start = crate::oklch::lch(want);
    let at = |l: f32| {
        crate::oklch::clip(crate::oklch::Lch {
            l: l.clamp(0.0, 1.0),
            ..start
        })
    };
    let sign = if up { 1.0 } else { -1.0 };
    let span = if up { 1.0 - start.l } else { start.l };
    let steps = (span / STEP).ceil() as u32;
    let mut before = 0.0_f32;
    for n in 1..=steps {
        let shift = (n as f32 * STEP).min(span);
        if passes(at(start.l + sign * shift)) {
            let (mut low, mut high) = (before, shift);
            for _ in 0..REFINE {
                let middle = 0.5 * (low + high);
                if passes(at(start.l + sign * middle)) {
                    high = middle;
                } else {
                    low = middle;
                }
            }
            return at(start.l + sign * high);
        }
        before = shift;
    }
    at(if up { 1.0 } else { 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::palette::on_screen;

    fn rgb(r: u8, g: u8, b: u8) -> Color {
        let v = |c: u8| f32::from(c) / 255.0;
        Color {
            r: v(r),
            g: v(g),
            b: v(b),
            a: 1.0,
        }
    }

    /// A dark tone on a middle ground gets darker, though white stands farther from that ground; where
    /// its own side has no room it goes to the other.
    #[test]
    fn a_tone_stays_on_its_side_of_the_ground() {
        let green = rgb(0x00, 0x33, 0x16);
        let middle = [rgb(0x86, 0x79, 0x58), rgb(0x77, 0x6c, 0x51)];
        assert!(contrast(green, middle[1]) < GRAPHIC_MIN);
        let far = fit(green, &middle, GRAPHIC_MIN);
        assert!(luminance(far).exact > luminance(middle[0]).exact);
        let near = fit_near(green, &middle, GRAPHIC_MIN);
        assert!(luminance(near).exact < luminance(green).exact);
        assert!(middle.iter().all(|g| contrast(near, *g) >= GRAPHIC_MIN));
        let dark = [rgb(0x20, 0x20, 0x20)];
        assert!(
            contrast(fit_near(rgb(0x10, 0x10, 0x10), &dark, GRAPHIC_MIN), dark[0]) >= GRAPHIC_MIN
        );
    }

    /// A list of quiet floors shorter than the list of grounds is not a panic: a missing floor is zero.
    #[test]
    fn text_with_too_few_floors_is_not_a_panic() {
        let grounds = [rgb(0x10, 0x10, 0x10), rgb(0x20, 0x20, 0x20)];
        let want = [
            rgb(0xff, 0xff, 0xff),
            rgb(0xc0, 0xc0, 0xc0),
            rgb(0x80, 0x80, 0x80),
        ];
        let _ = text(want, &grounds, &[3.0]);
    }

    /// The floor holds against every background: gray, colored, light and dark backgrounds and inks.
    #[test]
    fn the_floor_holds_on_every_ground() {
        let inks = [
            rgb(0x80, 0x80, 0x80),
            rgb(0xe0, 0x40, 0x40),
            rgb(0x30, 0xc0, 0x60),
            rgb(0x40, 0x60, 0xf0),
            rgb(0xf0, 0xd0, 0x20),
            rgb(0x10, 0x10, 0x10),
            rgb(0xf8, 0xf8, 0xf8),
        ];
        let grounds = [
            [rgb(0x1b, 0x1a, 0x24)],
            [rgb(0xe6, 0xe8, 0xec)],
            [rgb(0x77, 0x77, 0x77)],
            [rgb(0x30, 0x60, 0x30)],
            [rgb(0xff, 0xe0, 0x40)],
        ];
        for ink in inks {
            for ground in &grounds {
                for floor in [GRAPHIC_MIN, TEXT_MIN, 5.4] {
                    let out = fit(ink, ground, floor);
                    let best =
                        on_screen(Color::WHITE, ground[0]).max(on_screen(Color::BLACK, ground[0]));
                    assert!(
                        on_screen(out, ground[0]) >= floor.min(best) - 1e-4,
                        "{ink:?} on {:?}, floor {floor}: {}",
                        ground[0],
                        on_screen(out, ground[0])
                    );
                }
            }
        }
    }

    /// A color that already passes is not touched, bit for bit, alpha included.
    #[test]
    fn a_colour_that_already_holds_is_untouched() {
        let ground = rgb(0x1b, 0x1a, 0x24);
        let mut ink = rgb(0xf0, 0xe0, 0xd0);
        ink.a = 0.7;
        assert_eq!(fit(ink, &[ground], TEXT_MIN), ink);
        assert_eq!(fit(ink, &[], TEXT_MIN), ink);
    }

    /// Hue first: red on dark gets lighter while staying red (not gray), and the shift is the
    /// smallest: one step less already fails the floor.
    #[test]
    fn the_hue_stays_and_the_shift_is_the_smallest() {
        let ground = rgb(0x2a, 0x26, 0x22);
        let red = rgb(0xa0, 0x20, 0x20);
        let out = fit(red, &[ground], TEXT_MIN);
        let (h0, s0, l0) = accent::to_hsl(red);
        let (h1, s1, l1) = accent::to_hsl(out);
        let turn = (h0 - h1).abs();
        assert!(turn.min(1.0 - turn) < 0.01, "hue {h0} → {h1}");
        assert!((s0 - s1).abs() < 0.02, "saturation {s0} → {s1}");
        assert!(l1 > l0);
        let less = accent::from_hsl(h0, s0, l1 - 0.01);
        assert!(
            on_screen(less, ground) < TEXT_MIN,
            "the shift is not the smallest"
        );
        // On a light background: darker, with the same hue too.
        let light = rgb(0xe6, 0xe8, 0xec);
        let out = fit(rgb(0x70, 0xb0, 0xf0), &[light], GRAPHIC_MIN);
        assert!(accent::to_hsl(out).2 < accent::to_hsl(rgb(0x70, 0xb0, 0xf0)).2);
        assert!(on_screen(out, light) >= GRAPHIC_MIN);
    }

    /// A background where nothing holds the floor: the end of the range, white or black.
    #[test]
    fn an_impossible_ground_gives_the_better_extreme() {
        let grey = rgb(0x77, 0x77, 0x77);
        let out = fit(rgb(0x80, 0x80, 0x80), &[grey], 7.0);
        assert!(out == Color::WHITE || out == Color::BLACK);
        assert_eq!(extreme(rgb(0xf0, 0xf0, 0xf0)), Color::BLACK);
        assert_eq!(extreme(rgb(0x20, 0x20, 0x20)), Color::WHITE);
    }

    /// Hierarchy: quiet >= its floor, second >= 1.25 x quiet and >= 4.5, main >= second, on every
    /// background, even when the intended colors are in the reverse order.
    #[test]
    fn text_keeps_its_order_on_every_ground() {
        let grounds = [
            rgb(0xd0, 0xc8, 0x40),
            rgb(0xa8, 0xa0, 0x30),
            rgb(0xe0, 0xd8, 0x50),
        ];
        // Intended the other way round: the quiet one is brighter than the main one.
        let want = [
            rgb(0x90, 0x90, 0x90),
            rgb(0x60, 0x60, 0x60),
            rgb(0x20, 0x20, 0x20),
        ];
        let [t1, t2, t3] = text(want, &grounds, &[5.4; 3]);
        for g in grounds {
            let (c1, c2, c3) = (on_screen(t1, g), on_screen(t2, g), on_screen(t3, g));
            assert!(c3 >= 5.4 - 1e-3, "quiet {c3}");
            assert!(
                c2 >= (T2_OVER_T3 * c3).min(on_screen(Color::BLACK, g)) - 1e-3,
                "second {c2} with quiet {c3}"
            );
            assert!(
                c1 >= c2.min(on_screen(Color::BLACK, g)) - 1e-3,
                "main {c1} with second {c2}"
            );
        }
    }

    /// Smallest change: passing levels stay bit for bit, a quiet one below the floor is fitted, and
    /// a second and main still louder than the new quiet one stay; when all fail, the hierarchy.
    #[test]
    fn keep_text_touches_only_the_levels_that_fail() {
        let ground = [rgb(0x30, 0x30, 0x30)];
        let want = [
            rgb(0xf0, 0xf0, 0xf0),
            rgb(0xc8, 0xc8, 0xc8),
            rgb(0x80, 0x80, 0x80),
        ];
        assert_eq!(keep_text(want, &[rgb(0x10, 0x10, 0x10)], TEXT_MIN), want);
        let [t1, t2, t3] = keep_text(want, &ground, TEXT_MIN);
        assert_eq!((t1, t2), (want[0], want[1]));
        assert!(on_screen(t3, ground[0]) >= TEXT_MIN - 1e-3);
        assert!(on_screen(t2, ground[0]) >= on_screen(t3, ground[0]));
        // All three quiet: quiet goes up to the floor, second one hierarchy step louder, main no
        // quieter.
        let dim = [
            rgb(0x60, 0x60, 0x60),
            rgb(0x58, 0x58, 0x58),
            rgb(0x50, 0x50, 0x50),
        ];
        let [t1, t2, t3] = keep_text(dim, &ground, TEXT_MIN);
        let (c1, c2, c3) = (
            on_screen(t1, ground[0]),
            on_screen(t2, ground[0]),
            on_screen(t3, ground[0]),
        );
        assert!(c3 >= TEXT_MIN - 1e-3, "quiet {c3}");
        assert!(c2 >= T2_OVER_T3 * c3 - 1e-2, "second {c2} with quiet {c3}");
        assert!(c1 >= c2 - 1e-2, "main {c1} with second {c2}");
    }

    /// The floor pushed the second level up to the main one (the light end of a material at 5.4): the
    /// main one stands a step away again, toward white on a dark ground and black on a light one; the
    /// second and the quiet level stay as the floor put them.
    #[test]
    fn the_main_text_stands_a_step_from_the_second() {
        let quiet = 5.4;
        for (ground, want) in [
            (
                rgb(73, 73, 71),
                [rgb(238, 238, 236), rgb(201, 200, 196), rgb(197, 197, 193)],
            ),
            (
                rgb(184, 161, 118),
                [rgb(46, 31, 18), rgb(69, 50, 31), rgb(70, 51, 32)],
            ),
        ] {
            let [t1, t2, t3] = keep_text(want, &[ground], quiet);
            for (name, ink) in [("main", t1), ("second", t2), ("quiet", t3)] {
                assert!(
                    on_screen(ink, ground) >= quiet - 1e-2,
                    "{name} on {ground:?}"
                );
            }
            assert!(
                on_screen(t2, ground) >= T2_OVER_T3 * on_screen(t3, ground) - 1e-2,
                "second {t2:?} and quiet {t3:?} on {ground:?}"
            );
            // At white or black the step may fall a little short of `T1_OVER_T2`: 1.2 is the least
            // that still reads as two.
            assert!(
                on_screen(t1, t2) >= 1.2,
                "main {t1:?} and second {t2:?} on {ground:?}"
            );
        }
        // Room enough: the step is there already and nothing moves.
        let roomy = [rgb(240, 240, 240), rgb(180, 180, 180), rgb(150, 150, 150)];
        assert_eq!(keep_text(roomy, &[rgb(16, 16, 16)], quiet), roomy);
    }
}
