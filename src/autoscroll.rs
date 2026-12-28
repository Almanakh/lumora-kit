//! Autoscroll at the edge while dragging: when the mouse with a button held nears the edge of an
//! area, the view moves that way by itself, faster the closer the mouse is to the edge (and fastest
//! beyond it). A shared helper for scrollable editors such as a grid or a long strip of rows. Frames are
//! needed only while the view moves: the window asks for the next one itself, not via a subscription.

use std::time::{Duration, Instant};

/// Depth of the edge zone in points: from there the mouse starts to move the view.
pub const ZONE: f32 = 36.0;
/// Speed at the edge and beyond, in points per second.
pub const MAX_SPEED: f32 = 900.0;
/// A frame never counts for longer than this, so the view does not jump after a pause.
const MAX_STEP: Duration = Duration::from_millis(50);
/// First frame of a gesture at the edge: the step of one 60 Hz frame.
const FIRST_STEP: Duration = Duration::from_millis(16);

/// View speed in points per second for the mouse at `at` on the axis span `lo..hi`: negative (toward
/// the start) at `lo` and below, positive at `hi` and above, 0 in the middle. The zone is at most a
/// quarter of the span, so the middle of a narrow area stays calm.
pub fn speed(at: f32, lo: f32, hi: f32) -> f32 {
    let zone = ZONE.min((hi - lo) / 4.0).max(1.0);
    let into = |depth: f32| (depth / zone).clamp(0.0, 1.0) * MAX_SPEED;
    if at < lo + zone {
        -into(lo + zone - at)
    } else if at > hi - zone {
        into(at - (hi - zone))
    } else {
        0.0
    }
}

/// Seconds from the previous motion frame `last` (`None` is the first frame of a gesture at the edge)
/// to `now`; the frame time is stored in `last`. The view step is the speed times these seconds.
pub fn elapsed(last: &mut Option<Instant>, now: Instant) -> f32 {
    let dt = last
        .map_or(FIRST_STEP, |then| now.saturating_duration_since(then))
        .min(MAX_STEP);
    *last = Some(now);
    dt.as_secs_f32()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_stands_and_the_edges_run_faster_the_closer_they_are() {
        assert_eq!(speed(100.0, 0.0, 200.0), 0.0);
        let near = speed(190.0, 0.0, 200.0);
        let edge = speed(200.0, 0.0, 200.0);
        let beyond = speed(500.0, 0.0, 200.0);
        assert!(0.0 < near && near < edge, "{near} < {edge}");
        assert_eq!(edge, MAX_SPEED);
        assert_eq!(
            beyond, MAX_SPEED,
            "beyond the edge is no faster than at the edge"
        );
        assert!(speed(-50.0, 0.0, 200.0) < 0.0, "leftward is negative");
    }

    #[test]
    fn a_frame_after_a_pause_does_not_jump() {
        let t0 = crate::motion::now();
        let mut last = None;
        let first = elapsed(&mut last, t0);
        assert!(first > 0.0 && first <= 0.05);
        let late = elapsed(&mut last, t0 + Duration::from_secs(5));
        assert!((late - 0.05).abs() < 1e-6, "a step is at most 50 ms");
    }
}
