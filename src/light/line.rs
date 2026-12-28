//! The playback position line: 2 px of the `position` color with a
//! `0 0 10px·Glow` glow of the same color.
//!
//! The line's glow is a Gaussian across it (along its length the line crosses the
//! whole canvas), so it is drawn exactly: in half-pixel strips, each with the
//! Gaussian strength of a blurred 2 px segment (σ = 0.577 · blur + 0.5, as Skia
//! computes it, the same rule as for halos). The strips do not overlap and each
//! blends once, so wgpu and tiny-skia look the same. The strips are drawn by the
//! effects library (`lumora_fx::glow::line_glow`).

use std::ops::Range;

use iced::widget::canvas::{self, Frame};
use iced::{Point, Size};

use super::strength;
use crate::scheme as look;
pub use lumora_fx::glow::line_glow;

/// Width of the line.
pub const WIDTH: f32 = 2.0;
/// Blur of the glow at Glow 100 %.
const BLUR: f32 = 10.0;

/// The playback line at `x`, from `top`, `height` tall, on canvas `frame`.
pub(super) fn play_line(frame: &mut Frame, x: f32, top: f32, height: f32) {
    let (colour, glow) = look::with(|look| (look.materials.position, look.choice.glow));
    let blur = strength(BLUR, 1.0, glow);
    line_glow(frame, x, top, height, WIDTH, blur, colour);
    frame.fill_rectangle(
        Point::new(x - WIDTH / 2.0, top),
        Size::new(WIDTH, height),
        colour,
    );
}

/// How far the light behind the line reaches.
const REACH: f32 = 110.0;

/// How far the light behind the line reaches in this theme: 0 where it leaves none.
pub fn trail_reach() -> f32 {
    if look::with(|look| look.colors.trail) > 0.0 {
        REACH
    } else {
        0.0
    }
}

/// The light the playback line at `x` leaves over the ground it has just passed, in the `live`
/// colour: as strong as the theme's `trail` at the line, less by the square of the distance. It is gone
/// after 110 px, or at `from`, where the line set out, when that is nearer; `room` is the canvas from its
/// left to its right, which the light and the line may have left already. A theme with `trail` 0 has
/// none; Glow does not count. One fill, however many rows the line crosses.
pub fn play_trail(frame: &mut Frame, x: f32, from: f32, room: Range<f32>, top: f32, height: f32) {
    let (live, strength) = look::with(|look| (look.colors.live, look.colors.trail));
    // The whole fall lies on the way the line has gone: cut short, it would begin with a hard edge.
    let reach = REACH.min(x - from);
    let (left, right) = ((x - reach).max(room.start), x.min(room.end));
    if strength <= 0.0 || reach <= 0.0 || right <= left {
        return;
    }
    let stops = [0.0, 0.25, 0.5, 0.75, 1.0].map(|share| {
        let near = 1.0 - (x - left - share * (right - left)) / reach;
        iced::gradient::ColorStop {
            offset: share,
            color: live.scale_alpha(strength * near * near),
        }
    });
    let light = canvas::gradient::Linear::new(Point::new(left, top), Point::new(right, top));
    let size = Size::new(right - left, height);
    frame.fill_rectangle(Point::new(left, top), size, light.add_stops(stops));
}

/// The playback line; while recording it is red: 2 px of the theme's `danger`, a 1 px keyline of
/// the canvas colour (`materials.base`) on each side in every theme — it parts the red from the
/// blocks it crosses — and a 10 px glow of it at α 0.7 × Glow.
pub fn play_line_as(frame: &mut Frame, x: f32, top: f32, height: f32, recording: bool) {
    if !recording {
        play_line(frame, x, top, height);
        return;
    }
    let (glow, canvas, rec) =
        look::with(|look| (look.choice.glow, look.materials.base, look.colors.danger));
    let blur = strength(BLUR, 1.0, glow);
    line_glow(frame, x, top, height, WIDTH, blur, rec.scale_alpha(0.7));
    for side in [x - WIDTH / 2.0 - 1.0, x + WIDTH / 2.0] {
        frame.fill_rectangle(
            Point::new(side, top),
            Size::new(crate::standard::scale::SPACE_PX, height),
            canvas,
        );
    }
    frame.fill_rectangle(
        Point::new(x - WIDTH / 2.0, top),
        Size::new(WIDTH, height),
        rec,
    );
}

#[cfg(test)]
mod tests {
    use iced::{Rectangle, Renderer, Size, mouse};

    use super::*;
    use crate::testing::{self as look, Choice};

    struct Line;

    impl canvas::Program<()> for Line {
        type State = ();
        fn draw(
            &self,
            _state: &(),
            renderer: &Renderer,
            _theme: &iced::Theme,
            bounds: Rectangle,
            _cursor: mouse::Cursor,
        ) -> Vec<canvas::Geometry> {
            let mut frame = Frame::new(renderer, bounds.size());
            play_line(&mut frame, 40.0, 0.0, bounds.height);
            vec![frame.into_geometry()]
        }
    }

    /// A row of pixels across the line at Glow `glow`.
    fn across(glow: u16) -> Vec<u8> {
        look::update(|choice| {
            *choice = Choice {
                glow,
                ..Choice::default()
            }
        });
        let pixels = crate::testing::program(
            canvas::Canvas::new(Line).width(80).height(10).into(),
            Size::new(80.0, 10.0),
            look::with(|look| look.materials.raise),
            (0.0, 0.0),
        );
        look::update(|choice| *choice = Choice::default());
        (0..80).map(|x| pixels.rgba[(5 * 80 + x) * 4]).collect()
    }

    #[test]
    fn the_line_is_white_and_glows_by_the_glow_setting() {
        let lit = across(100);
        let wide = across(200);
        let off = across(0);
        assert_eq!(lit[39], 255, "the line is white: {lit:?}");
        assert_eq!(lit[40], 255);
        assert!(lit[43] > off[43] + 20, "glows nearby: {lit:?}");
        assert!(wide[52] > lit[52], "Glow 200 is wider");
        assert_eq!(off[43], off[70], "Glow 0: no glow");
        // No banding: neighboring glow pixels fall off smoothly.
        for x in 42..60 {
            assert!(lit[x] >= lit[x + 1], "falls off: {lit:?}");
            assert!(lit[x] - lit[x + 1] <= 24, "no banding: {lit:?}");
        }
    }
}
