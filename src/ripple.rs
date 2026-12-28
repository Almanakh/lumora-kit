//! The press circle shared by the parts that take a press: where the press was and how long ago.

use std::time::Instant;

use iced::{Point, Size};

use crate::motion;
use crate::standard::scale;
use crate::state::Status;

/// A press circle: it spreads from `at` and fades over [`motion::RIPPLE`] along `ease-out`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Ripple {
    /// Where the press was, from the part's top left corner.
    pub at: Point,
    started: Instant,
}

impl Ripple {
    /// A circle that starts now, by the window clock.
    pub fn new(at: Point) -> Self {
        Self {
            at,
            started: motion::now(),
        }
    }

    /// Whether the circle is still on its way.
    pub fn running(&self) -> bool {
        motion::since(self.started) < crate::standard::duration(motion::RIPPLE)
    }

    /// How far the circle has gone, 0 to 1.
    pub fn progress(&self) -> f32 {
        motion::progress(self.started, motion::RIPPLE, scale::EASE_OUT)
    }
}

/// A part shown in a state without a mouse: whether it is lit as under one, and where its press
/// circle stands still.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Still {
    /// Lit as under the mouse.
    pub hover: bool,
    /// The centre of the press circle, from the part's top left corner.
    pub circle: Option<Point>,
}

impl Still {
    /// `status` on a part of `size`; the circle of a held part is at `at`, else in the middle.
    pub fn of(status: Status, at: Option<Point>, size: Size) -> Self {
        let middle = Point::new(size.width / 2.0, size.height / 2.0);
        Self {
            hover: status.is_hovered(),
            circle: (status == Status::Pressed).then(|| at.unwrap_or(middle)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_circle_follows_ease_out_and_ends() {
        motion::freeze_now();
        let ripple = Ripple::new(Point::ORIGIN);
        assert!(ripple.running());
        assert!(ripple.progress().abs() < 1e-3);
        motion::advance(motion::RIPPLE / 2);
        let half = ripple.progress();
        let table = motion::bezier(scale::EASE_OUT, 0.5);
        assert!((half - table).abs() < 1e-3, "{half} against {table}");
        assert!(half > 0.5, "ease-out is ahead at half time");
        motion::advance(motion::RIPPLE);
        assert!(!ripple.running());
        assert!((ripple.progress() - 1.0).abs() < 1e-3);
        motion::freeze(None);
    }
}
