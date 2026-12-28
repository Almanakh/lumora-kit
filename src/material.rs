//! Material queries for the code that draws the window. That code does not read the material or branch
//! on its look: it asks the kit what lies at a given place and takes the numbers. The `lumora-fx`
//! primitives draw from those numbers.

#[cfg(any(test, feature = "testing"))]
use lumora_fx::Material;
use lumora_fx::{
    bars::bar_line,
    material::{Bars, Column},
};

use iced::widget::canvas::Frame;
use iced::{Color, Rectangle};

use super::scheme as look;

/// The window body is a flat color (smooth themes): the work area and gaps paint their own
/// background. A desk of a sheet gets no background, so it shows through.
pub fn body_is_flat() -> bool {
    look::with(|look| look.palette.cast.is_none())
}

/// The material of the current look, for tests outside the kit (window code does not read it).
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn current() -> Material {
    super::scheme::with(|look| look.material)
}

/// Draws the major gridline `line` (the rectangle of a plain line) in the material's bar style: a
/// plain `grid_strong` fill on smooth materials, one-point columns from the left edge of `line` on
/// others. A canvas of rows draws its grid to the bottom: there is no horizon.
pub fn major_line(frame: &mut Frame, line: Rectangle) {
    let bars = look::with(|look| look.material.bars);
    bar_line(frame, line, &bars, crate::theme::grid_strong());
}

/// How far a major line stands over the line under it (a part over a bar, a bar over a beat): its
/// contrast on each ground at least this many times the minor one's. Below it the two read as one
/// line and only a flag tells them apart.
pub const MAJOR_OVER: f32 = 1.07;

/// [`major_line`] that stands over the line `under` (a layer: its alpha is its share) on every
/// ground in `grounds` by [`MAJOR_OVER`]: in every palette, the person's own colour too. A line that
/// already stands over it is drawn as it is, bit for bit; a plain one moves in lightness (as
/// [`ink::fit`](crate::ink::fit())), carved columns grow in alpha together, the carving kept, and
/// only if even full columns fall short does the loudest one change colour.
pub fn major_line_over(frame: &mut Frame, line: Rectangle, under: Color, grounds: &[Color]) {
    let bars = look::with(|look| look.material.bars);
    let plain = crate::theme::grid_strong();
    let (bars, plain) = major_over(bars, plain, under, grounds);
    bar_line(frame, line, &bars, plain);
}

/// The contrast a line `ink` (a layer) shows on `ground`.
fn seen(ink: Color, ground: Color) -> f32 {
    crate::ink::contrast(crate::state::over(ink, ground), ground)
}

/// The contrast a major line shows on `ground`: its plain fill, or its loudest column — what the
/// eye takes of a carved line.
fn loudest(bars: &Bars, plain: Color, ground: Color) -> f32 {
    if bars.columns.iter().all(Option::is_none) {
        return seen(plain, ground);
    }
    bars.columns
        .iter()
        .flatten()
        .map(|column| seen(column.color(), ground))
        .fold(1.0, f32::max)
}

/// The major line's bars and plain fill, made to stand [`MAJOR_OVER`] over `under` on `grounds`.
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn major_over(bars: Bars, plain: Color, under: Color, grounds: &[Color]) -> (Bars, Color) {
    let target: Vec<f32> = grounds
        .iter()
        .map(|ground| seen(under, *ground) * MAJOR_OVER)
        .collect();
    let holds = |bars: &Bars, plain: Color| {
        grounds
            .iter()
            .zip(&target)
            .all(|(ground, want)| loudest(bars, plain, *ground) >= *want)
    };
    if holds(&bars, plain) {
        return (bars, plain);
    }
    if bars.columns.iter().all(Option::is_none) {
        let fitted = crate::ink::fit::fit_by(plain, grounds, &|i| target[i]);
        return (bars, fitted);
    }
    // Every column by one factor, so the carving keeps its shape; up to the one where the faintest
    // drawn column is full (the others are full before it).
    let scaled = |by: f32| {
        let mut out = bars;
        for column in out.columns.iter_mut().flatten() {
            column.alpha *= by;
        }
        out
    };
    let faintest = bars
        .columns
        .iter()
        .flatten()
        .map(|column| column.alpha)
        .filter(|share| *share > 0.0)
        .fold(1.0, f32::min);
    let most = 1.0 / faintest;
    if holds(&scaled(most), plain) {
        let (mut low, mut high) = (1.0, most);
        for _ in 0..24 {
            let mid = (low + high) / 2.0;
            if holds(&scaled(mid), plain) {
                high = mid;
            } else {
                low = mid;
            }
        }
        return (scaled(high), plain);
    }
    // Full columns fall short (a column in a colour close to the ground's): the loudest one, full,
    // moves in lightness until it stands.
    let mut out = scaled(most);
    let ground = grounds.first().copied().unwrap_or(Color::BLACK);
    let loud = out.columns.iter_mut().flatten().max_by(|a, b| {
        let at = |c: &Column| seen(c.color(), ground);
        at(a).total_cmp(&at(b))
    });
    if let Some(column) = loud {
        column.alpha = 1.0;
        let fitted = crate::ink::fit::fit_by(column.color(), grounds, &|i| target[i]);
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        column.rgb = [byte(fitted.r), byte(fitted.g), byte(fitted.b)];
    }
    (out, plain)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A test colour from its bytes (the palette's own constructors are for themes).
    fn rgb(r: u8, g: u8, b: u8) -> Color {
        let v = |c: u8| f32::from(c) / 255.0;
        Color {
            r: v(r),
            g: v(g),
            b: v(b),
            a: 1.0,
        }
    }

    /// A bar line cut into the panel: a dark column and a light one beside it.
    const CARVED: Bars = Bars::cut([
        Some(Column {
            dx: 0.0,
            rgb: [0, 0, 0],
            alpha: 0.28,
        }),
        Some(Column {
            dx: 1.0,
            rgb: [255, 236, 205],
            alpha: 0.06,
        }),
        None,
    ]);

    /// A plain line and a carved one on a dark pair of grounds and a light one, a minor line as loud as
    /// the major one (so each must move).
    #[test]
    fn a_major_line_stands_over_the_one_under_it_plain_and_carved() {
        let pairs = [
            (
                [rgb(0x1b, 0x1d, 0x22), rgb(0x2a, 0x2d, 0x33)],
                rgb(0x2e, 0x30, 0x36),
                Color::WHITE,
            ),
            (
                [rgb(0xf5, 0xf5, 0xf6), rgb(0xe2, 0xe4, 0xe8)],
                rgb(0xd5, 0xd8, 0xdd),
                Color::BLACK,
            ),
        ];
        let mut short = Vec::new();
        for (name, bars) in [("plain", Bars::PLAIN), ("carved", CARVED)] {
            for (grounds, plain, toward) in pairs {
                // A minor line as loud as the major one is on the worse ground.
                let at = |share: f32| toward.scale_alpha(share);
                let floor = grounds
                    .iter()
                    .map(|g| loudest(&bars, plain, *g))
                    .fold(f32::INFINITY, f32::min);
                let mut share = 0.0;
                while share < 1.0 && grounds.iter().any(|g| seen(at(share), *g) < floor) {
                    share += 0.005;
                }
                let under = at(share);
                let (bars, plain) = major_over(bars, plain, under, grounds.as_slice());
                for ground in grounds {
                    let (major, minor) = (loudest(&bars, plain, ground), seen(under, ground));
                    if major < minor * MAJOR_OVER - 0.005 {
                        short.push(format!("{name}: {major:.3} over {minor:.3}"));
                    }
                }
            }
        }
        assert!(short.is_empty(), "\n{}", short.join("\n"));
    }

    /// A major line that already stands over the one under it is drawn as it was, bit for bit.
    #[test]
    fn a_major_line_that_stands_is_left_as_it_is() {
        let ground = rgb(0x1b, 0x1d, 0x22);
        let plain = rgb(0x2e, 0x30, 0x36);
        let under = Color::TRANSPARENT;
        for bars in [Bars::PLAIN, CARVED] {
            assert_eq!(major_over(bars, plain, under, &[ground]), (bars, plain));
        }
    }
}
