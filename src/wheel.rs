//! Mouse wheel over values: one rule for the whole application.
//! - The wheel over a knob, slider or number changes the value; **Alt** makes the step fine.
//! - **Shift** and **Ctrl** never touch the value: the wheel goes to the parent (typically Shift
//!   scrolls sideways and Ctrl zooms).
//! - Fractions accumulate, because a touchpad sends points rather than notches ([`Wheel`]).
//! - **Latch**: if the wheel has just (0.5 s) been scrolling a view (a list, a strip of rows, a grid
//!   editor), a knob that slid under the mouse does not take the wheel ([`view_wheeled`],
//!   [`latched`]).

use std::cell::Cell;
use std::time::{Duration, Instant};

use iced::keyboard::Modifiers;
use iced::mouse::ScrollDelta;

/// Touchpad points per wheel notch.
pub(crate) const POINTS_PER_LINE: f32 = 40.0;
/// How long the wheel stays with the view after the last scroll of the view.
pub(crate) const LATCH: Duration = Duration::from_millis(500);

thread_local! {
    /// When the wheel last scrolled a view (there is one window, so one thread).
    static VIEW_WHEELED: Cell<Option<Instant>> = const { Cell::new(None) };
    /// Whether the latch works. In the application's tests only where it is being tested ([`unlatch`]
    /// turns it off, [`view_wheeled`] does not turn it on): test clocks are frozen, so a latch left by
    /// a scroll test would hold the wheel in the next test on the same thread.
    static ON: Cell<bool> = const { Cell::new(!cfg!(test)) };
}

/// The wheel scrolled a view (list, strip of rows, grid editor): knobs ignore it for 0.5 s.
pub fn view_wheeled() {
    VIEW_WHEELED.with(|at| at.set(Some(super::motion::now())));
}

/// Whether the wheel is still held by a view, so values must not take it.
pub fn latched() -> bool {
    ON.with(Cell::get)
        && VIEW_WHEELED.with(|at| {
            at.get()
                .is_some_and(|then| super::motion::now().saturating_duration_since(then) < LATCH)
        })
}

/// A test checks the latch: it works until [`unlatch`] removes it.
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn latch_on() {
    ON.with(|on| on.set(true));
}

/// Removes the latch (tests).
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn unlatch() {
    VIEW_WHEELED.with(|at| at.set(None));
    ON.with(|on| on.set(false));
}

/// What the wheel does over a value with `modifiers` held: `Some(false)` is a step, `Some(true)` is a
/// fine step (Alt), `None` leaves the value alone (Shift, Ctrl: the wheel goes to the parent).
pub fn value_step(modifiers: Modifiers) -> Option<bool> {
    if modifiers.shift() || modifiers.control() || modifiers.logo() {
        return None;
    }
    Some(modifiers.alt())
}

/// Wheel notches upward in `delta`: notches as they are, touchpad points by `POINTS_PER_LINE`.
pub fn lines(delta: ScrollDelta) -> f32 {
    match delta {
        ScrollDelta::Lines { y, .. } => y,
        ScrollDelta::Pixels { y, .. } => y / POINTS_PER_LINE,
    }
}

/// Wheel accumulator: returns whole steps and keeps the fraction until the next event of the same sign.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Wheel {
    kept: f32,
}

impl Wheel {
    /// Whole steps in `lines` notches plus the stored part; a change of direction drops the fraction.
    pub fn take(&mut self, lines: f32) -> i32 {
        if lines == 0.0 || !lines.is_finite() {
            return 0;
        }
        if self.kept != 0.0 && self.kept.signum() != lines.signum() {
            self.kept = 0.0;
        }
        let all = self.kept + lines;
        let whole = all.trunc();
        self.kept = all - whole;
        whole as i32
    }

    /// Forgets the fraction (the mouse left the knob).
    pub fn reset(&mut self) {
        self.kept = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Touchpad fractions add up to a whole step; a wheel notch is a step at once; a change of
    /// direction drops the fraction.
    #[test]
    fn the_wheel_keeps_the_fraction_of_a_touchpad() {
        let mut wheel = Wheel::default();
        let steps: i32 = (0..5).map(|_| wheel.take(0.3)).sum();
        assert_eq!(steps, 1, "five times 0.3 is one step");
        assert_eq!(wheel.take(-0.3), 0, "backwards drops the forward fraction");
        assert_eq!(wheel.take(-0.8), -1);
        assert_eq!(Wheel::default().take(1.0), 1);
        assert_eq!(Wheel::default().take(-3.0), -3);
        assert_eq!(lines(ScrollDelta::Pixels { x: 0.0, y: 20.0 }), 0.5);
    }

    /// The wheel is a step, Alt a fine one; Shift and Ctrl leave the value alone.
    #[test]
    fn shift_and_ctrl_leave_the_value_alone() {
        assert_eq!(value_step(Modifiers::empty()), Some(false));
        assert_eq!(value_step(Modifiers::ALT), Some(true));
        assert_eq!(value_step(Modifiers::SHIFT), None);
        assert_eq!(value_step(Modifiers::CTRL), None);
        assert_eq!(value_step(Modifiers::CTRL | Modifiers::ALT), None);
    }

    /// Latch: after a view scroll, values ignore the wheel for 0.5 s.
    #[test]
    fn the_latch_holds_for_half_a_second() {
        super::super::motion::freeze_now();
        unlatch();
        assert!(!latched());
        latch_on();
        view_wheeled();
        assert!(latched());
        super::super::motion::advance(LATCH + Duration::from_millis(1));
        assert!(!latched());
        unlatch();
    }
}
