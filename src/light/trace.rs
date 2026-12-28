//! The light of a line of any shape and of a dot that runs along one, by Glow: a few layers from wide to
//! narrow under the thing itself. A line has no blur of its own on a canvas, and a blurred picture of it
//! would be made anew whenever its shape moves.

use iced::widget::canvas::{Frame, LineCap, LineJoin, Path, Stroke};
use iced::{Color, Point};

use super::strength;
use crate::motion::fade;
use crate::scheme as look;

/// The layers of a line: width and strength at Glow 100 %.
const LINE: [(f32, f32); 2] = [(9.0, 0.10), (5.0, 0.16)];
/// The layers of a dot: radius and strength.
const DOT: [(f32, f32); 2] = [(8.0, 0.20), (5.5, 0.28)];

/// The layers that are seen at the Glow of the look.
fn layers(all: [(f32, f32); 2], ink: Color) -> impl Iterator<Item = (f32, Color)> {
    let glow = look::with(|look| look.choice.glow);
    all.into_iter()
        .map(move |(size, peak)| (size, strength(peak, 1.0, glow).min(1.0)))
        .filter(|(_, share)| *share > 0.0)
        .map(move |(size, share)| (size, fade(ink, share)))
}

/// The light under a line of `ink` along `path`; the line itself goes over it.
pub(crate) fn under_line(frame: &mut Frame, path: &Path, ink: Color) {
    for (width, ink) in layers(LINE, ink) {
        let stroke = Stroke::default()
            .with_color(ink)
            .with_width(width)
            .with_line_cap(LineCap::Round)
            .with_line_join(LineJoin::Round);
        frame.stroke(path, stroke);
    }
}

/// The light under a dot of `ink` at `at`.
pub(crate) fn under_dot(frame: &mut Frame, at: Point, ink: Color) {
    for (radius, ink) in layers(DOT, ink) {
        frame.fill(&Path::circle(at, radius), ink);
    }
}
