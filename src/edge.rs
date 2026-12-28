//! The top edge of a rounded shape: the light bevel of a panel and the inner shadow of a tray. Drawn
//! on a canvas over the shape, exactly along its rounding: in CSS this is `inset 0 1px 0`, and iced
//! has no inset shadows. The edge is dense in the middle and fades toward the corners, so it is drawn
//! in pieces of decreasing opacity.

use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke};
use iced::{Color, Point, Radians, Rectangle, Renderer, Theme, mouse};

/// Angles of the arc pieces of the left corner from the side to the top, in degrees around the corner
/// center, clockwise from "left" (180°); mirrored for the right corner.
const CORNER_STOPS: [f32; 4] = [200.0, 225.0, 250.0, 270.0];
/// Share of opacity of each corner piece, from the side to the top.
const CORNER_SHARE: [f32; 3] = [0.2, 0.55, 1.0];

/// One strip of the edge: how far inside the shape's rim it lies and its color.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    /// How much deeper than the rim the strip lies.
    pub inset: f32,
    pub color: Color,
}

/// Canvas overlay with the edge; the stroke is one screen pixel wide.
#[derive(Debug, Clone, PartialEq)]
pub struct TopEdge {
    /// Width of the shape's rim: the inner edge is measured from it.
    pub origin: f32,
    /// Inner corner radius of the shape (along the rim).
    pub radius: f32,
    /// Strips from top to bottom: one for a panel bevel, three for a tray shadow.
    pub bands: Vec<Band>,
    /// Stroke width in logical pixels (1 / scale, to get 1 pixel).
    pub width: f32,
}

impl<Message> canvas::Program<Message> for TopEdge {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        for band in &self.bands {
            self.stroke_band(&mut frame, bounds, *band);
        }
        vec![frame.into_geometry()]
    }
}

impl TopEdge {
    fn stroke_band(&self, frame: &mut Frame, bounds: Rectangle, band: Band) {
        let line = self.width;
        let top = self.origin + band.inset + line / 2.0;
        let radius = (self.radius - band.inset - line / 2.0).max(0.0);
        let left = self.origin + self.radius;
        let right = bounds.width - self.origin - self.radius;
        let paint = |share: f32| {
            Stroke::default()
                .with_color(Color {
                    a: band.color.a * share,
                    ..band.color
                })
                .with_width(line)
        };
        frame.stroke(
            &Path::line(Point::new(left, top), Point::new(right, top)),
            paint(1.0),
        );
        for (side, centre_x) in [(Side::Left, left), (Side::Right, right)] {
            for (at, share) in CORNER_SHARE.into_iter().enumerate() {
                let (from, to) = (CORNER_STOPS[at], CORNER_STOPS[at + 1]);
                let (start, end) = match side {
                    Side::Left => (from, to),
                    Side::Right => (540.0 - to, 540.0 - from),
                };
                let arc = canvas::path::Arc {
                    center: Point::new(centre_x, self.origin + self.radius),
                    radius,
                    start_angle: Radians(start.to_radians()),
                    end_angle: Radians(end.to_radians()),
                };
                let path = Path::new(|builder| builder.arc(arc));
                frame.stroke(&path, paint(share));
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Side {
    Left,
    Right,
}
