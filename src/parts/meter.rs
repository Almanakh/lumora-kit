//! The output level meter.
//!
//! Two 5 x 18 bars, the left and right channel, with no tray (a box that appears
//! only with sound makes the shape jump). They fill from the bottom in hard
//! steps with no gradient: green (`level[0]`), yellow above -6 dB (`level[1]`,
//! hue 50 degrees or more), a red cap from 0 dB (`level[2]`). A green to yellow
//! gradient gave a muddy orange in light themes, and orange is reserved for the warning hue.
//! The colors are tied to the scale, not to the fill height: a quiet sound is
//! green only. Above the top of the fill is a green haze of light, clipped by the
//! bar; at Glow 0 % it is absent.
//!
//! Every meter stands on one scale, [`fill`]: 0..-24 dB takes the upper two thirds, -24..-60 the
//! lower third, linear in decibels within a piece (what matters is how close the signal is to the
//! top, so the top must not be squeezed). The output meter, the master meter ([`pair`], two tall
//! bars side by side) and the input strip ([`strip`]): one level stands at one height on all of
//! them, and yellow starts at -6 dB on all of them. The knee at -24 is not marked.
//!
//! The part draws a share 0..1 per channel; the caller takes it from [`fill`] (the peak) or
//! [`fill_db`], and keeps the fall-off.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Tree, Widget};
use iced::gradient::Linear;
use iced::{
    Background, Border, Color, Element, Gradient, Length, Point, Radians, Rectangle, Renderer,
    Size, Theme, mouse,
};

use crate::light::strength;
use crate::scheme as look;
use crate::theme::palette::Materials;

/// The room of the output meter: 6 + 5 + 3 + 5 + 6 wide, 26 high; no tray.
pub const WIDTH: f32 = 25.0;
/// Height of the output meter.
pub const HEIGHT: f32 = 26.0;
const PAD_X: f32 = crate::standard::scale::SPACE_1_5;
const PAD_Y: f32 = crate::standard::scale::SPACE_1;
const BAR_W: f32 = 5.0;
const GAP: f32 = 3.0;
fn bar_radius() -> f32 {
    crate::standard::Radius::Mark.live()
}
/// The track in silence: thin, as two thick sticks read as a "pause" button.
const QUIET_W: f32 = 2.0;
/// Where yellow starts: -6 dB on the scale [`fill`].
pub const YELLOW_AT: f32 = 5.0 / 6.0;
/// The red cap at the top when the peak reaches 0 dB: 0 dB is the very top of
/// the scale, so without a cap the overload would not show.
pub(crate) const RED_CAP: f32 = 3.0;
/// The haze above the fill: its height at Glow 100 % (strength: 0.6 of the play color).
const HAZE: f32 = 8.0;
const HAZE_ALPHA: f32 = 0.6;

/// The master meter: bar width, gap and rounding.
pub(crate) const PAIR_BAR_W: f32 = 8.0;
const PAIR_GAP: f32 = crate::standard::scale::SPACE_1;
/// Master meter width: two bars and the gap.
pub(crate) const PAIR_W: f32 = 2.0 * PAIR_BAR_W + PAIR_GAP;
/// The knee of the scale, dB: above it the upper two thirds of the height.
pub(crate) const KNEE_DB: f32 = -24.0;
/// The floor of the scale, dB: below it a meter is empty.
pub const FLOOR_DB: f32 = -60.0;
const TOP_SHARE: f32 = 2.0 / 3.0;

/// The scale of every meter: the share for `peak` (linear) — 0..-24 dB is the upper two thirds,
/// -24..-60 the lower third, linear in decibels within a piece. Silence and NaN give 0, above
/// 0 dB gives 1.
pub fn fill(peak: f32) -> f32 {
    if peak.is_nan() || peak <= 0.0 {
        return 0.0;
    }
    fill_db(20.0 * peak.log10())
}

/// [`fill`] in decibels; scale ticks are placed with it too.
pub fn fill_db(db: f32) -> f32 {
    let bottom = 1.0 - TOP_SHARE;
    let fill = if db >= KNEE_DB {
        bottom + TOP_SHARE * (db - KNEE_DB) / -KNEE_DB
    } else {
        bottom * (db - FLOOR_DB) / (KNEE_DB - FLOOR_DB)
    };
    fill.clamp(0.0, 1.0)
}

/// The track of every meter: the kit's one empty track, the slider's too.
pub use crate::theme::{TRACK_MIN, track};

/// The output meter: scale shares of the left and right channel, 0..1.
pub struct Meter {
    fill: [f32; 2],
    /// Strip column: one channel over the whole size, no tray.
    column: Option<Size>,
    /// Master meter: two bars of this height.
    pair: Option<f32>,
}

/// A scale share without junk: NaN and infinity are overload, the rest is 0..1.
fn clean(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// A meter with shares `left` and `right` (0 is silence, 1 the top of the scale).
pub fn meter(left: f32, right: f32) -> Meter {
    Meter {
        fill: [clean(left), clean(right)],
        column: None,
        pair: None,
    }
}

/// The master meter: two bars `PAIR_BAR_W` wide and `height` high with a gap;
/// shares `left` and `right` are on the [`fill`] scale, as every meter's. In silence they are
/// empty tracks of the same size: the meter stays put and the row does not jump.
#[doc(alias("level_meter", "vu"))]
pub fn pair(left: f32, right: f32, height: f32) -> Meter {
    Meter {
        pair: Some(height.max(2.0 * PAD_Y)),
        ..meter(left, right)
    }
}

impl Meter {
    /// The output meter in silence: both shares are zero. Then the tracks are
    /// thin; the part size stays the same so the row does not jump.
    pub fn quiet(&self) -> bool {
        self.column.is_none() && self.pair.is_none() && self.fill.iter().all(|f| *f <= 0.0)
    }

    /// Part size: the room of the output meter, the master meter or a strip column.
    fn extent(&self) -> Size {
        match (self.column, self.pair) {
            (Some(size), _) => size,
            (None, Some(height)) => Size::new(PAIR_W, height),
            (None, None) => Size::new(WIDTH, HEIGHT),
        }
    }

    /// The bars within `bounds` at scale `scale`: two side by side or one over the
    /// whole size. The tray and panel under a bar may be colored: an
    /// anti-aliased edge of red on a yellow background is an orange pixel. So bar
    /// edges sit on whole screen pixels, and a strip bar also has square corners
    /// ([`Meter::radius`]).
    fn bars(&self, bounds: Rectangle, scale: f32) -> ([Rectangle; 2], usize) {
        let snap = |v: f32| (v * scale).round() / scale;
        let snapped = |r: Rectangle| {
            let (x, y) = (snap(r.x), snap(r.y));
            Rectangle::new(
                Point::new(x, y),
                Size::new(snap(r.x + r.width) - x, snap(r.y + r.height) - y),
            )
        };
        if self.column.is_some() {
            let bar = snapped(bounds);
            return ([bar, bar], 1);
        }
        if self.pair.is_some() {
            let bar = |channel: f32| {
                snapped(Rectangle::new(
                    Point::new(bounds.x + channel * (PAIR_BAR_W + PAIR_GAP), bounds.y),
                    Size::new(PAIR_BAR_W, bounds.height),
                ))
            };
            return ([bar(0.0), bar(1.0)], 2);
        }
        let (inset, width) = if self.quiet() {
            ((BAR_W - QUIET_W) / 2.0, QUIET_W)
        } else {
            (0.0, BAR_W)
        };
        let bar = |channel: f32| {
            snapped(Rectangle::new(
                Point::new(
                    bounds.x + PAD_X + inset + channel * (BAR_W + GAP),
                    bounds.y + PAD_Y,
                ),
                Size::new(width, bounds.height - 2.0 * PAD_Y),
            ))
        };
        ([bar(0.0), bar(1.0)], 2)
    }

    /// Bar rounding: 2 with sound, 1 in silence, square corners in a strip
    /// (see [`Meter::bars`]).
    fn radius(&self) -> f32 {
        if self.column.is_some() {
            0.0
        } else if self.quiet() {
            QUIET_W / 2.0
        } else {
            bar_radius()
        }
    }
}

impl<'a, M: 'a> From<Meter> for Element<'a, M> {
    fn from(meter: Meter) -> Self {
        Element::new(meter)
    }
}

/// The scale color at share `at` (0 bottom, 1 top): in steps, no gradient — green, yellow from
/// [`YELLOW_AT`] (-6 dB), red at the very top (0 dB).
pub(crate) fn colour_at(m: &Materials, at: f32) -> Color {
    let yellow = YELLOW_AT;
    if at >= 1.0 {
        m.level[2]
    } else if at >= yellow {
        m.level[1]
    } else {
        m.level[0]
    }
}

impl<M> Widget<M, Theme, Renderer> for Meter {
    fn size(&self) -> Size<Length> {
        let size = self.extent();
        Size::new(Length::Fixed(size.width), Length::Fixed(size.height))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = self.extent();
        layout::atomic(
            limits,
            Length::Fixed(size.width),
            Length::Fixed(size.height),
        )
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let (m, glow, scale) =
            look::with(|look| (look.materials, look.choice.glow, look.choice.scale));
        let bounds = layout.bounds();
        let gk = strength(1.0, 1.0, glow);
        let (bars, count) = self.bars(bounds, scale);
        let radius = self.radius();
        for (&bar, fill) in bars[..count].iter().zip(self.fill) {
            let (x, height, bar_w) = (bar.x, bar.height, bar.width);
            renderer.fill_quad(
                Quad {
                    bounds: bar,
                    border: Border {
                        radius: radius.into(),
                        ..Border::default()
                    },
                    ..Quad::default()
                },
                track(),
            );
            // The top of the fill is on a whole screen pixel: an anti-aliased edge
            // would mix thin red with the green haze above into an orange pixel.
            let bottom = bar.y + bar.height;
            let top = ((bottom - fill * height) * scale).round() / scale;
            let lit = bottom - top;
            if lit < 0.5 {
                continue;
            }
            // The haze of light above the fill, inside the bar, like a shadow
            // clipped by `overflow: hidden`.
            let haze = (HAZE * gk).min(top - bar.y);
            if haze >= 0.5 {
                // The light is always green, whatever color the top of the fill is.
                let colour = m.level[0];
                renderer.fill_quad(
                    Quad {
                        bounds: Rectangle::new(Point::new(x, top - haze), Size::new(bar_w, haze)),
                        ..Quad::default()
                    },
                    Background::Gradient(Gradient::Linear(
                        Linear::new(Radians(0.0))
                            .add_stop(
                                0.0,
                                Color {
                                    a: (HAZE_ALPHA * gk).min(1.0) * 0.5,
                                    ..colour
                                },
                            )
                            .add_stop(1.0, Color { a: 0.0, ..colour }),
                    )),
                );
            }
            // Steps: green up to the yellow edge, yellow above, a red cap on top
            // for a bar that reached 0 dB. Edges on whole screen pixels, or
            // anti-aliasing would mix neighboring colors. Only the bottom is
            // rounded; the red has square corners.
            let snap = |y: f32| (y * scale).round() / scale;
            let yellow_edge = snap(bottom - YELLOW_AT * height);
            let full = fill >= 1.0;
            let cap = if full {
                snap(bar.y + RED_CAP.min(height))
            } else {
                top
            };
            let green_top = top.max(yellow_edge);
            let piece = |renderer: &mut Renderer,
                         from: f32,
                         to: f32,
                         colour: Color,
                         round: bool| {
                if to - from < 0.01 {
                    return;
                }
                renderer.fill_quad(
                    Quad {
                        bounds: Rectangle::new(Point::new(x, from), Size::new(bar_w, to - from)),
                        border: Border {
                            radius: iced::border::Radius {
                                top_left: 0.0,
                                top_right: 0.0,
                                bottom_right: if round { radius } else { 0.0 },
                                bottom_left: if round { radius } else { 0.0 },
                            },
                            ..Border::default()
                        },
                        ..Quad::default()
                    },
                    Background::Color(colour),
                );
            };
            let colour = |at: f32| colour_at(&m, at);
            piece(renderer, green_top, bottom, colour(0.0), true);
            piece(
                renderer,
                cap,
                green_top.min(bottom),
                colour(YELLOW_AT),
                false,
            );
            if full {
                piece(renderer, bar.y, cap, colour(1.0), false);
            }
        }
    }
}

/// The red tail of the input meter: clipping at the edge.
const STRIP_CLIP_W: f32 = 7.0;

/// The input meter: horizontal, full width, a green scale up to the peak on a
/// track, plus a red tail at the edge when the input overloads. All edges are on
/// whole screen pixels: green butted against red, or red on a colored
/// track, would otherwise blend into an orange pixel.
pub struct Strip {
    fill: f32,
    loud: bool,
    height: f32,
    width: Length,
    /// A share taken away, not a level ([`Strip::reduction`]).
    reduction: bool,
}

/// An input meter `height` high with the scale share `fill`; `loud` adds the red tail.
pub fn strip(fill: f32, loud: bool, height: f32) -> Strip {
    Strip {
        fill: clean(fill),
        loud,
        height,
        width: Length::Fill,
        reduction: false,
    }
}

/// Width of the [`reduction`] bar in a head.
pub(crate) const REDUCTION_W: f32 = crate::standard::scale::SPACE_8;
/// Height of the [`reduction`] bar in a head.
pub(crate) const REDUCTION_H: f32 = 3.0;
/// The decibels taken away that fill the [`reduction`] bar to its left end.
pub const REDUCTION_FULL_DB: f32 = 24.0;

/// How much of the [`reduction`] bar `db` decibels taken away fill: linear up to
/// [`REDUCTION_FULL_DB`]; the sign is ignored (a gain of −6 dB and "6 dB taken" are one thing).
#[must_use]
pub(crate) fn reduction_share(db: f32) -> f32 {
    clean(db.abs() / REDUCTION_FULL_DB)
}

/// A gain reduction bar for the head of a compressor or a limiter: `REDUCTION_W` ×
/// `REDUCTION_H`, growing from its right end to the left by the decibels `db` the device takes
/// away now (`reduction_share`). It is seen in a folded head too: what is heard changes.
#[must_use]
pub fn reduction(db: f32) -> Strip {
    Strip {
        width: Length::Fixed(REDUCTION_W),
        ..strip(reduction_share(db), false, REDUCTION_H).reduction()
    }
}

impl<'a, M: 'a> From<Strip> for Element<'a, M> {
    fn from(strip: Strip) -> Self {
        Element::new(strip)
    }
}

impl Strip {
    /// A reduction instead of a level: `fill` is the share taken away, filled from the right end
    /// toward the left, in the neutral text tone — never the live green, which says "a live
    /// level" — on the slider's flat rail. No red tail.
    #[must_use]
    pub fn reduction(self) -> Self {
        Self {
            reduction: true,
            loud: false,
            ..self
        }
    }

    /// Track, scale and tail (if any) within `bounds` at scale `scale`.
    fn pieces(&self, bounds: Rectangle, scale: f32) -> [Rectangle; 3] {
        let snap = |v: f32| (v * scale).round() / scale;
        let (left, right) = (snap(bounds.x), snap(bounds.x + bounds.width));
        let (top, bottom) = (snap(bounds.y), snap(bounds.y + bounds.height));
        let piece = |from: f32, to: f32| {
            Rectangle::new(
                Point::new(from, top),
                Size::new((to - from).max(0.0), bottom - top),
            )
        };
        let clip = if self.loud {
            snap(right - STRIP_CLIP_W).max(left)
        } else {
            right
        };
        if self.reduction {
            let lit = snap(right - self.fill * (right - left));
            return [piece(left, right), piece(lit, right), piece(right, right)];
        }
        let lit = snap(left + self.fill * (clip - left));
        [piece(left, right), piece(left, lit), piece(clip, right)]
    }
}

impl<M> Widget<M, Theme, Renderer> for Strip {
    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Fixed(self.height))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, self.width, Length::Fixed(self.height))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let (colors, scale) = look::with(|look| (look.colors, look.choice.scale));
        let bar = track();
        let [track, lit, clip] = self.pieces(layout.bounds(), scale);
        // A reduction lies on the slider's rail, flat: the meter's trough melts into a dark card.
        // A level lies on the track of every meter (the master's): in silence it is still seen.
        let (ground, fill) = if self.reduction {
            (crate::theme::slider_rail(), crate::theme::text_dim())
        } else {
            (bar, colors.live)
        };
        for (piece, colour) in [(track, ground), (lit, fill), (clip, colors.danger)] {
            if piece.width > 0.0 {
                renderer.fill_quad(
                    Quad {
                        bounds: piece,
                        ..Quad::default()
                    },
                    colour,
                );
            }
        }
    }
}

/// The hue of a color in degrees and its saturation (max - min, 0..255); the
/// input meter is checked with it too.
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn hue(p: [u8; 4]) -> (f32, i32) {
    let [r, g, b] = [p[0], p[1], p[2]].map(f32::from);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let chroma = max - min;
    if chroma == 0.0 {
        return (0.0, 0);
    }
    let h = if max == r {
        60.0 * ((g - b) / chroma).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / chroma + 2.0)
    } else {
        60.0 * ((r - g) / chroma + 4.0)
    };
    (h, chroma as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Input meter: edges on screen pixels, the scale ends where the tail starts.
    #[test]
    fn the_input_strip_sits_on_whole_pixels() {
        let bounds = Rectangle::new(Point::new(10.3, 2.2), Size::new(183.3, 8.0));
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            for loud in [false, true] {
                let pieces = strip(0.97, loud, 8.0).pieces(bounds, scale);
                for piece in pieces {
                    for edge in [piece.x, piece.x + piece.width, piece.y] {
                        let px = edge * scale;
                        assert!((px - px.round()).abs() < 1e-3, "x{scale}: edge {px}");
                    }
                }
                let [track, lit, clip] = pieces;
                assert!(
                    lit.x + lit.width <= clip.x + 1e-3,
                    "the scale does not enter the tail"
                );
                assert_eq!(clip.x + clip.width, track.x + track.width);
                assert_eq!(clip.width > 0.0, loud);
            }
        }
        let [_, lit, _] = strip(0.0, false, 8.0).pieces(bounds, 1.0);
        assert_eq!(lit.width, 0.0, "silence is empty");
    }

    /// Reduction: filled from the right edge, by the share taken off; no red tail even when loud.
    #[test]
    fn a_reduction_fills_from_the_right() {
        let bounds = Rectangle::new(Point::new(10.0, 2.0), Size::new(200.0, 4.0));
        let [track, lit, clip] = strip(0.25, true, 4.0).reduction().pieces(bounds, 1.0);
        assert_eq!(
            lit.x + lit.width,
            track.x + track.width,
            "it ends at the right edge"
        );
        assert!(
            (lit.width - 50.0).abs() < 1.0,
            "a quarter of the track: {lit:?}"
        );
        assert_eq!(clip.width, 0.0, "no red tail");
        let [_, nothing, _] = strip(0.0, false, 4.0).reduction().pieces(bounds, 1.0);
        assert_eq!(nothing.width, 0.0, "nothing taken off, nothing drawn");
    }

    /// The head's reduction bar: 32 × 3, a decibel scale to 24 dB, the sign ignored, past the end
    /// full; it fills from the right as the level strip's reduction does.
    #[test]
    fn the_head_bar_counts_decibels() {
        assert_eq!(reduction_share(0.0), 0.0);
        assert_eq!(reduction_share(-6.0), 0.25);
        assert_eq!(reduction_share(6.0), 0.25);
        assert_eq!(reduction_share(-60.0), 1.0);
        assert_eq!(
            reduction_share(f32::NAN),
            1.0,
            "bad values read as full, as overload"
        );
        let bar = reduction(-12.0);
        assert_eq!(
            <Strip as Widget<(), Theme, Renderer>>::size(&bar),
            Size::new(Length::Fixed(REDUCTION_W), Length::Fixed(REDUCTION_H))
        );
        let bounds = Rectangle::new(Point::new(0.0, 0.0), Size::new(REDUCTION_W, REDUCTION_H));
        let [_, lit, _] = bar.pieces(bounds, 1.0);
        assert_eq!((lit.x, lit.width), (16.0, 16.0), "half, from the right");
    }

    /// Master meter: two bars 8 wide, 4 apart, full height, no tray; in silence the
    /// same bars (size does not jump), edges on whole pixels at any scale.
    #[test]
    fn the_master_meter_is_two_tall_bars_without_a_tray() {
        for (left, right) in [(0.0, 0.0), (0.6, 0.4)] {
            let master = pair(left, right, 72.0);
            assert!(!master.quiet());
            assert_eq!(master.extent(), Size::new(PAIR_W, 72.0));
            for scale in [1.0, 1.25, 1.5, 2.0] {
                let bounds = Rectangle::new(Point::new(10.3, 4.7), master.extent());
                let ([l, r], count) = master.bars(bounds, scale);
                assert_eq!(count, 2);
                assert!((l.width - PAIR_BAR_W).abs() <= 1.0 / scale + 1e-3);
                assert!(r.x >= l.x + l.width + PAIR_GAP - 1.0 / scale - 1e-3);
                for edge in [l.x, l.y, r.x, r.x + r.width, l.y + l.height] {
                    let px = edge * scale;
                    assert!((px - px.round()).abs() < 1e-3, "x{scale}: edge {px}");
                }
            }
            assert_eq!(master.radius(), bar_radius());
        }
    }

    /// In silence the output meter is thin tracks without a tray, not a "pause";
    /// with sound it is the usual 5 point bars. The part size is the same.
    #[test]
    fn the_output_meter_in_silence_is_two_thin_tracks_without_a_tray() {
        let bounds = Rectangle::new(Point::new(0.0, 0.0), Size::new(WIDTH, HEIGHT));
        let quiet = meter(0.0, 0.0);
        assert!(quiet.quiet());
        let ([l, r], count) = quiet.bars(bounds, 1.0);
        assert_eq!(count, 2);
        assert_eq!((l.width, r.width), (QUIET_W, QUIET_W));
        assert_eq!(quiet.extent(), Size::new(WIDTH, HEIGHT));
        for sound in [meter(0.2, 0.0), meter(0.0, 0.01)] {
            assert!(!sound.quiet());
            let ([l, _], _) = sound.bars(bounds, 1.0);
            assert_eq!(l.width, BAR_W);
        }
    }

    /// Steps without gradient: green up to -6 dB, yellow above, red at 0 dB.
    #[test]
    fn the_scale_is_green_then_yellow_then_red() {
        let m = Materials::DARK;
        assert_eq!(colour_at(&m, 0.0), m.level[0]);
        assert_eq!(colour_at(&m, YELLOW_AT - 0.001), m.level[0]);
        assert_eq!(colour_at(&m, YELLOW_AT), m.level[1]);
        assert_eq!(colour_at(&m, 0.999), m.level[1]);
        assert_eq!(colour_at(&m, 1.0), m.level[2], "0 dB is red");
        // Yellow starts exactly at -6 dB.
        let minus_six = 10f32.powf(-6.0 / 20.0);
        assert!((fill(minus_six) - YELLOW_AT).abs() < 1e-4);
    }

    /// The scale: 0..-24 dB is the upper two thirds, -24..-60 the lower third,
    /// linear in decibels within a piece.
    #[test]
    fn the_scale_gives_the_top_two_thirds_to_the_last_24_db() {
        let at = fill_db;
        assert_eq!(at(0.0), 1.0);
        assert!((at(-24.0) - 1.0 / 3.0).abs() < 1e-6);
        assert_eq!(at(-60.0), 0.0);
        assert_eq!(at(-90.0), 0.0);
        assert_eq!(at(6.0), 1.0);
        assert!(
            (at(-12.0) - 2.0 / 3.0).abs() < 1e-6,
            "middle of the upper piece"
        );
        assert!(
            (at(-42.0) - 1.0 / 6.0).abs() < 1e-6,
            "middle of the lower piece"
        );
        assert_eq!(fill(0.0), 0.0);
        assert_eq!(fill(f32::NAN), 0.0);
        assert_eq!(fill(1.0), 1.0);
        // Ticks do not stick together: neighbors are at least 10 % of the height apart.
        let marks = [0.0, -6.0, -12.0, -24.0, -48.0].map(at);
        assert!(marks.windows(2).all(|w| w[0] - w[1] >= 0.1), "{marks:?}");
    }

    /// The hue of a color in degrees and its saturation (max - min, 0..255); the
    /// input meter is checked with it too.
    pub(crate) fn hue(p: [u8; 4]) -> (f32, i32) {
        let [r, g, b] = [p[0], p[1], p[2]].map(f32::from);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let chroma = max - min;
        if chroma == 0.0 {
            return (0.0, 0);
        }
        let h = if max == r {
            60.0 * ((g - b) / chroma).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / chroma + 2.0)
        } else {
            60.0 * ((r - g) / chroma + 4.0)
        };
        (h, chroma as i32)
    }

    /// Graphics at 3 : 1 or more: every scale color against the track and the tray
    /// in all themes, and on a bright and a dark color.
    #[test]
    fn every_scale_colour_stands_out_in_every_theme() {
        use crate::theme::accent::contrast;
        for (name, m) in [("dark", Materials::DARK), ("light", Materials::LIGHT)] {
            for colour in m.level {
                for ground in [m.track, m.tray] {
                    let ratio = contrast(colour, ground);
                    assert!(ratio >= 3.0, "{name}: {colour:?} on {ground:?}: {ratio}");
                }
            }
        }
    }

    /// No scale color is orange (`frame::is_orange`; orange is only for warnings), and
    /// yellow has a hue of at least 50 degrees, clear of the 45 degree edge: at
    /// 47..49 in light themes it read as muddy orange next to red.
    #[test]
    fn no_scale_colour_is_orange_and_yellow_is_at_least_50_degrees() {
        let rgb = |c: Color| {
            let [r, g, b, _] = c.into_rgba8();
            [r, g, b]
        };
        let themes = vec![("dark", Materials::DARK), ("light", Materials::LIGHT)];
        for (name, m) in themes {
            for colour in m.level {
                assert!(
                    !crate::testing::is_orange(rgb(colour)),
                    "{name}: {colour:?}"
                );
            }
            let [r, g, b] = rgb(m.level[1]);
            let (h, _) = hue([r, g, b, 0xff]);
            assert!(h >= 50.0, "{name}: yellow {:?} has hue {h:.1}", m.level[1]);
        }
    }

    #[test]
    fn bad_values_read_as_overload_and_are_clamped() {
        assert_eq!(meter(f32::NAN, f32::INFINITY).fill, [1.0, 1.0]);
        assert_eq!(meter(-0.5, 3.0).fill, [0.0, 1.0]);
        assert_eq!(meter(0.25, 0.5).fill, [0.25, 0.5]);
    }
}
