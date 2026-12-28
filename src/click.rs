//! Telling a double click from two clicks, for programs that keep the last click themselves.
//!
//! A part that sees every press can ask `iced::advanced::mouse::Click`. A canvas with several kinds
//! of targets, or a row that is an ordinary button, needs one counter per kind of target instead,
//! keyed by what was clicked. The time is passed in (usually [`crate::motion::now`]), so a test
//! decides how far apart two clicks are.

use std::time::{Duration, Instant};

/// Two clicks no further apart than this are a double click: as long as `iced` waits in
/// `advanced::mouse::Click`, so every double click in a window takes the same time.
pub(crate) const DOUBLE: Duration = Duration::from_millis(300);

/// The last click of a group of targets: what was clicked and when.
#[derive(Debug, Clone, Copy)]
pub struct Clicks<K> {
    last: Option<(K, Instant)>,
}

impl<K> Default for Clicks<K> {
    fn default() -> Self {
        Self { last: None }
    }
}

impl<K: PartialEq> Clicks<K> {
    /// A click on `key` at `now`; `true` if it is the second click of a double click.
    pub fn click(&mut self, key: K, now: Instant) -> bool {
        self.click_if(key, now, K::eq)
    }
}

impl<K> Clicks<K> {
    /// [`Clicks::click`] with a rule of its own for "the same target", such as "near enough".
    ///
    /// The third click in a row is a new first click: otherwise a triple click would do the
    /// double action twice.
    pub fn click_if(&mut self, key: K, now: Instant, same: impl FnOnce(&K, &K) -> bool) -> bool {
        let double = self.last.take().is_some_and(|(last, at)| {
            now.saturating_duration_since(at) <= DOUBLE && same(&last, &key)
        });
        if !double {
            self.last = Some((key, now));
        }
        double
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(start: Instant, ms: u64) -> Instant {
        start + Duration::from_millis(ms)
    }

    #[test]
    fn the_second_click_on_the_same_key_in_time_is_double() {
        let start = crate::motion::now();
        let mut clicks = Clicks::default();
        assert!(!clicks.click(1, start));
        assert!(clicks.click(1, at(start, 200)));
        // The third is a new first, the fourth is double again.
        assert!(!clicks.click(1, at(start, 250)));
        assert!(clicks.click(1, at(start, 550)));
    }

    #[test]
    fn a_late_click_or_another_key_is_a_new_first_click() {
        let start = crate::motion::now();
        let mut clicks = Clicks::default();
        assert!(!clicks.click(1, start));
        assert!(!clicks.click(1, at(start, 301)));
        assert!(!clicks.click(2, at(start, 400)));
        assert!(!clicks.click(1, at(start, 500)));
    }

    #[test]
    fn a_rule_of_its_own_decides_what_is_the_same_target() {
        let start = crate::motion::now();
        let near = |a: &f32, b: &f32| (a - b).abs() < 4.0;
        let mut clicks = Clicks::default();
        assert!(!clicks.click_if(10.0, start, near));
        assert!(clicks.click_if(13.0, at(start, 100), near));
        assert!(!clicks.click_if(10.0, at(start, 200), near));
        assert!(!clicks.click_if(20.0, at(start, 300), near));
    }

    #[test]
    fn iced_waits_as_long_for_a_double_click() {
        use iced::advanced::mouse::click::{Click, Kind};
        let after = |wait: Duration| {
            let click =
                |previous| Click::new(iced::Point::ORIGIN, iced::mouse::Button::Left, previous);
            let first = click(None);
            std::thread::sleep(wait);
            click(Some(first)).kind()
        };
        assert_eq!(after(DOUBLE / 10), Kind::Double);
        assert_eq!(after(DOUBLE + DOUBLE / 3), Kind::Single);
    }
}
