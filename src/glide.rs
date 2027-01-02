//! A view that glides to where the wheel sends it, like CSS `scroll-behavior: smooth`.
//!
//! A notch of a wheel is a jump of several lines, and after a jump the eye looks for its place again.
//! A gliding view covers the same way in a few frames: every frame it goes a share of what is left, so
//! it starts at once, slows down as it comes, and notches that follow one another add up to one even
//! motion. [`crate::parts::scrollbar`] glides by itself once it is allowed to; a canvas that scrolls its
//! own content keeps a [`Glide`] and asks it for the place at every frame.
//!
//! Views jump until the application calls [`allow`], as they do on the web. An application drawn
//! without a graphics card should not: its frames are too few to be a motion.
//!
//! A touchpad is not for it: it sends the way in small pieces that are smooth already.

use std::cell::Cell;
use std::time::{Duration, Instant};

use iced::Vector;

/// The way left becomes half as long in this time: 95 % of a notch is behind in 0.12 s. Longer, and the
/// view lags behind the hand; shorter, and it is a jump again.
pub const HALF: Duration = Duration::from_millis(28);

/// Closer than this to the end the view is there: half a pixel is not seen.
const NEAR: f32 = 0.5;

thread_local! {
    /// Whether views glide at all ([`allow`]).
    static ALLOWED: Cell<bool> = const { Cell::new(false) };
}

/// Lets the views of this thread's window glide, or makes them jump again (`scroll-behavior` of a whole
/// page).
pub fn allow(on: bool) {
    ALLOWED.with(|allowed| allowed.set(on));
}

/// Whether a wheel makes a view glide: gliding is allowed and motion is on.
pub fn allowed() -> bool {
    ALLOWED.with(Cell::get) && crate::motion::enabled()
}

/// The way of a view from where it is seen to where the wheel has sent it, by the clock of the window
/// ([`crate::motion::now`]): a frame that took long is not a longer way, so the view never lags behind
/// the hand.
///
/// ```
/// use iced::Vector;
/// use lumora_kit::glide::Glide;
///
/// let mut glide = Glide::default();
/// // A notch down over a view at its start; it may go as far as 900.
/// glide.send(Vector::ZERO, Vector::new(0.0, 60.0), Vector::new(0.0, 900.0));
/// // Every frame: where to show the view now. `None` — it stands.
/// assert!(glide.step().is_some_and(|seen| seen.y < 60.0));
/// assert_eq!(glide.to(), Some(Vector::new(0.0, 60.0)));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Glide {
    way: Option<Way>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Way {
    from: Vector,
    to: Vector,
    start: Instant,
}

impl Way {
    /// Where the view is seen now; near the end — the end itself.
    fn seen(&self) -> Vector {
        let halves = crate::motion::since(self.start).as_secs_f32() / HALF.as_secs_f32();
        let left = (self.from - self.to) * 0.5_f32.powf(halves);
        if left.x.abs() < NEAR && left.y.abs() < NEAR {
            self.to
        } else {
            self.to + left
        }
    }
}

impl Glide {
    /// The wheel sends a view seen at `seen` by `by`, no further than `0..=end`. On its way already, it
    /// goes that much further; sent back, it turns at once from where it is seen.
    pub fn send(&mut self, seen: Vector, by: Vector, end: Vector) {
        let to = self.sent(seen, by, end);
        self.go(seen, to);
    }

    /// Where [`Glide::send`] would send the view.
    pub(crate) fn sent(&self, seen: Vector, by: Vector, end: Vector) -> Vector {
        let old = self.to().unwrap_or(seen);
        let axis = |seen: f32, old: f32, by: f32, end: f32| {
            let from = if (old - seen) * by < 0.0 { seen } else { old };
            (from + by).clamp(0.0, end.max(0.0))
        };
        Vector::new(
            axis(seen.x, old.x, by.x, end.x),
            axis(seen.y, old.y, by.y, end.y),
        )
    }

    /// The view seen at `seen` goes to `to`.
    pub fn go(&mut self, seen: Vector, to: Vector) {
        self.way = Some(Way {
            from: seen,
            to,
            start: crate::motion::now(),
        });
    }

    /// A frame: where the view is seen now; `None` — it is not on its way. The last step is exactly the
    /// place the view was sent to.
    pub fn step(&mut self) -> Option<Vector> {
        let way = self.way?;
        let seen = way.seen();
        if seen == way.to {
            self.way = None;
        }
        Some(seen)
    }

    /// Something else moved the view (its thumb, a key, the application): it stays where that put it.
    pub fn stop(&mut self) {
        self.way = None;
    }

    /// Where the view goes; `None` — it stands.
    pub fn to(&self) -> Option<Vector> {
        self.way.map(|way| way.to)
    }

    /// Where the view is seen now; `None` — it stands or has come.
    pub fn seen(&self) -> Option<Vector> {
        self.way
            .map(|way| (way.seen(), way.to))
            .filter(|(seen, to)| seen != to)
            .map(|(seen, _)| seen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion;

    const END: Vector = Vector::new(0.0, 900.0);

    fn down(by: f32) -> Vector {
        Vector::new(0.0, by)
    }

    /// Steps `glide` at 60 frames a second until it stands: every place it was seen at.
    fn run(glide: &mut Glide) -> Vec<f32> {
        std::iter::from_fn(|| {
            motion::advance(Duration::from_micros(16_667));
            glide.step().map(|seen| seen.y)
        })
        .take(1000)
        .collect()
    }

    /// A notch: the first frame is already a third of the way, every next step is shorter, and the view
    /// ends exactly where the notch sent it, within 0.2 s.
    #[test]
    fn a_notch_starts_at_once_and_slows_down_to_its_place() {
        motion::freeze_now();
        let mut glide = Glide::default();
        glide.send(Vector::ZERO, down(60.0), END);
        let seen = run(&mut glide);
        assert!(seen[0] > 15.0, "{seen:?}");
        assert_eq!(*seen.last().unwrap(), 60.0);
        assert!(seen.len() <= 12, "{} frames: {seen:?}", seen.len());
        let steps: Vec<f32> = seen.windows(2).map(|pair| pair[1] - pair[0]).collect();
        // The last step also closes the half pixel that is not seen.
        assert!(
            steps.windows(2).rev().skip(1).all(|pair| pair[1] < pair[0]),
            "{steps:?}"
        );
        motion::freeze(None);
    }

    /// The same way takes the same time however many frames the monitor shows.
    #[test]
    fn the_way_is_the_same_at_any_rate_of_frames() {
        motion::freeze_now();
        let after = |frame: u64, frames: u32| {
            let mut glide = Glide::default();
            glide.send(Vector::ZERO, down(600.0), END);
            for _ in 0..frames {
                motion::advance(Duration::from_millis(frame));
                let _ = glide.step();
            }
            glide.seen().unwrap().y
        };
        let (slow, fast) = (after(32, 2), after(8, 8));
        assert!((slow - fast).abs() < 0.5, "{slow} and {fast}");
        motion::freeze(None);
    }

    /// Notches add up, and no further than the end of the content; a notch back turns the view from where
    /// it is seen, not from where it was going.
    #[test]
    fn notches_add_up_and_a_notch_back_turns_at_once() {
        let mut glide = Glide::default();
        glide.send(Vector::ZERO, down(60.0), END);
        glide.send(down(20.0), down(60.0), END);
        assert_eq!(glide.to(), Some(down(120.0)));
        glide.send(down(40.0), down(5000.0), END);
        assert_eq!(glide.to(), Some(down(900.0)));
        glide.send(down(100.0), down(-60.0), END);
        assert_eq!(glide.to(), Some(down(40.0)));
        glide.send(down(90.0), down(-600.0), END);
        assert_eq!(glide.to(), Some(Vector::ZERO));
        glide.stop();
        assert_eq!(glide.step(), None);
    }

    /// Until it is allowed, and with motion off, nothing glides.
    #[test]
    fn views_glide_only_where_it_is_allowed_and_motion_is_on() {
        assert!(!allowed());
        allow(true);
        assert!(allowed());
        crate::testing::set_motion(false);
        assert!(!allowed());
        crate::testing::set_motion(true);
        allow(false);
    }
}
