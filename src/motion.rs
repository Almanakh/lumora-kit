//! Window motion: one clock per window, the reduced-motion preference and a freeze for tests.
//!
//! Why an own clock rather than `Instant::now()` everywhere: a window frame and a test must see the
//! same time. A window is drawn on one thread and tests run on many, so the clock is a
//! `thread_local` and each test has its own. A frozen clock stands still until the test moves it
//! (`advance`), so a frame does not depend on how fast it is built.
//!
//! With reduced motion (`scheme::Prefers::reduced_motion`, from the Windows "Animation effects"
//! setting or the application's own transitions setting) every duration is 0: the press paint does not run, a panel lights at once, the cursor
//! does not interpolate, and the window does not subscribe to frames ([`busy`]).
//!
//! This is the clock of the window's main thread only. A thread that waits for real deadlines reads
//! the real clock itself.

#![allow(
    clippy::disallowed_methods,
    reason = "the one real clock of the window"
)]

use std::cell::Cell;
use std::time::{Duration, Instant};

use crate::standard::scale;

/// The press paint grows to a full fill.
pub const PRESS: Duration = scale::DURATION_180;
/// The press circle: spreads from the click point and fades.
pub const RIPPLE: Duration = scale::DURATION_380;
/// Transition of the active panel: the new one lights up, the old one fades.
pub const PANEL: Duration = scale::DURATION_120;

thread_local! {
    /// Frozen time (`None` means the real clock).
    static FROZEN: Cell<Option<Instant>> = const { Cell::new(None) };
    /// The last frame, by the window clock, and the moment of [`flow`] it shows.
    static FLOW: Cell<Option<(Instant, Instant)>> = const { Cell::new(None) };
}

/// Now, by the window clock: a test's frozen time or the real one.
pub fn now() -> Instant {
    FROZEN.with(Cell::get).unwrap_or_else(Instant::now)
}

/// Time passed since `start` by the window clock (zero if `start` is later).
pub fn since(start: Instant) -> Duration {
    now().saturating_duration_since(start)
}

/// A frame moves what is on its way by no more than this, however long it took.
const STEP: Duration = Duration::from_millis(20);

/// Now, for what travels from place to place: the clock of the edges, rows and cards. It goes by the frames
/// of the window, as the real one but no further than 20 ms at a time, and stands between them: a panel
/// built for the first time takes a long frame, and by the real clock its motion would be half over
/// before anyone saw it. Moments of this clock are for this clock only.
pub fn flow() -> Instant {
    if stands() {
        return now();
    }
    FLOW.with(Cell::get).map_or_else(now, |(_, at)| at)
}

/// Time passed since `start`, a moment of [`flow`], by the same clock.
pub fn flowed(start: Instant) -> Duration {
    flow().saturating_duration_since(start)
}

/// A frame of the window begins.
pub(crate) fn frame() {
    let now = now();
    let at = FLOW.with(Cell::get).map_or(now, |(last, at)| {
        at + now.saturating_duration_since(last).min(STEP)
    });
    FLOW.with(|flow| flow.set(Some((now, at))));
}

/// A test holds the clock and moves it itself: a step of it is then as long as the test says.
fn stands() -> bool {
    #[cfg(any(test, feature = "testing"))]
    if BY_FRAMES.with(Cell::get) {
        return false;
    }
    FROZEN.with(Cell::get).is_some()
}

/// Whether motion is on: the look in force does not ask for reduced motion (`false` means
/// everything changes at once).
pub fn enabled() -> bool {
    crate::scheme::with(|look| !look.choice.prefers.reduced_motion)
}

/// Whether the window needs frames: something is moving (`moving`) and motion is on.
/// With motion off there is no frame subscription, whatever moves.
pub fn busy(moving: bool) -> bool {
    moving && enabled()
}

/// How far a motion of length `length`, started at `start`, has gone along curve `curve`: 0 is just
/// started, 1 is in place (a springy curve may exceed 1 on the way). With motion off it is 1 at once.
/// A length and a curve that are tokens take their live values ([`crate::standard::duration`],
/// [`crate::standard::ease`]): every motion of the kit goes through here.
pub fn progress(start: Instant, length: Duration, curve: [f32; 4]) -> f32 {
    let (length, curve) = (
        crate::standard::duration(length),
        crate::standard::ease(curve),
    );
    if !enabled() || length.is_zero() {
        return 1.0;
    }
    bezier(curve, since(start).as_secs_f32() / length.as_secs_f32())
}

/// The color of something fading in: the color's alpha × `by` (0 is invisible, 1 as is). The iced
/// canvas has no group opacity, so each color is faded.
pub fn fade(color: iced::Color, by: f32) -> iced::Color {
    iced::Color {
        a: color.a * by.clamp(0.0, 1.0),
        ..color
    }
}

/// CSS curve `cubic-bezier(x1, y1, x2, y2)` at time share `t` (0…1): find the parameter at which
/// the curve's x equals `t`, and take its y.
pub fn bezier([x1, y1, x2, y2]: [f32; 4], t: f32) -> f32 {
    let at = |a: f32, b: f32, u: f32| {
        let v = 1.0 - u;
        3.0 * v * v * u * a + 3.0 * v * u * u * b + u * u * u
    };
    let t = t.clamp(0.0, 1.0);
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if at(x1, x2, mid) < t {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    at(y1, y2, (lo + hi) / 2.0)
}

/// Tests: the clock stands at `at` (`None` makes it real again).
#[cfg(any(test, feature = "testing"))]
pub fn freeze(at: Option<Instant>) {
    FROZEN.with(|frozen| frozen.set(at));
    FLOW.with(|flow| flow.set(None));
    BY_FRAMES.with(|by| by.set(false));
}

#[cfg(any(test, feature = "testing"))]
thread_local! {
    static BY_FRAMES: Cell<bool> = const { Cell::new(false) };
}

/// Tests: the frozen clock moves what is on its way by frames, as in a live window ([`flow`]).
#[cfg(any(test, feature = "testing"))]
pub fn by_frames() {
    BY_FRAMES.with(|by| by.set(true));
}

/// Tests: whether the clock is held. With the real one, how far a motion has come by the next click is
/// a matter of how busy the machine is.
#[cfg(any(test, feature = "testing", feature = "headless"))]
pub fn held() -> bool {
    FROZEN.with(Cell::get).is_some()
}

/// Tests: freeze the clock at the current time and return it.
#[cfg(any(test, feature = "testing"))]
pub fn freeze_now() -> Instant {
    let at = now();
    freeze(Some(at));
    at
}

/// Tests: move the frozen clock by `by` (if not frozen, freeze it at "now + `by`").
#[cfg(any(test, feature = "testing"))]
pub fn advance(by: Duration) {
    FROZEN.with(|frozen| frozen.set(Some(frozen.get().unwrap_or_else(Instant::now) + by)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frozen_clock_stands_until_advanced() {
        let at = freeze_now();
        assert_eq!(now(), at);
        assert_eq!(since(at), Duration::ZERO);
        advance(Duration::from_millis(70));
        assert_eq!(since(at), Duration::from_millis(70));
        // A start later than "now" gives zero, not a panic.
        assert_eq!(since(at + Duration::from_secs(1)), Duration::ZERO);
        freeze(None);
        assert!(now() >= at);
    }

    #[test]
    fn a_long_frame_is_a_step_and_not_a_leap() {
        let start = freeze_now();
        assert_eq!(flow(), start);
        advance(Duration::from_millis(80));
        assert_eq!(flowed(start), Duration::from_millis(80), "a test's step");
        by_frames();
        frame();
        let at = flow();
        advance(Duration::from_millis(16));
        assert_eq!(flow(), at, "it stands between the frames");
        frame();
        assert_eq!(flowed(at), Duration::from_millis(16));
        advance(Duration::from_millis(80));
        frame();
        assert_eq!(flowed(at), Duration::from_millis(16) + STEP);
        freeze(None);
    }

    #[test]
    fn reduced_motion_stops_frames_and_zeroes_every_duration() {
        assert!(enabled());
        assert!(busy(true));
        assert!(!busy(false));
        crate::testing::set_motion(false);
        assert!(!busy(true), "motion off: no frames");
        let started = now();
        assert!(
            (progress(started, scale::DURATION_550, [0.4, 0.0, 0.2, 1.0]) - 1.0).abs()
                < f32::EPSILON
        );
        crate::testing::set_motion(true);
    }

    #[test]
    fn a_curve_overshoots_then_lands_and_motion_off_is_at_once() {
        const TIME: Duration = scale::DURATION_550;
        const CURVE: [f32; 4] = [0.2, 1.25, 0.35, 1.0];
        let at = freeze_now();
        assert!(progress(at, TIME, CURVE).abs() < 1e-3);
        advance(TIME / 2);
        assert!(progress(at, TIME, CURVE) > 1.0, "overshoot");
        advance(TIME);
        assert!((progress(at, TIME, CURVE) - 1.0).abs() < 1e-3);
        let start = now();
        crate::testing::set_motion(false);
        assert!((progress(start, TIME, CURVE) - 1.0).abs() < f32::EPSILON);
        crate::testing::set_motion(true);
        freeze(None);
    }

    #[test]
    fn each_test_thread_has_its_own_clock() {
        let at = freeze_now();
        let other = std::thread::spawn(|| FROZEN.with(Cell::get))
            .join()
            .expect("thread");
        assert_eq!(other, None);
        assert_eq!(now(), at);
        freeze(None);
    }
}
