//! A field for a number (`<input type="number">`): typed, or moved by a step with the arrows at its
//! right, with Up and Down while it is edited, and with the wheel over it then.
//!
//! ```ignore
//! number_field(self.copies, Message::Copies).range(1.0..=99.0)
//! number_field(self.weight, Message::Weight).range(0.0..=200.0).step(0.5).unit("kg")
//! ```
//!
//! What is typed is a number only when it is finished: «-», «12.» and an empty field are on the way
//! to one. So the field keeps the letters while it is edited and says every number in its range as
//! soon as there is one; a number out of the range has the red edge of a value that will not do, and
//! Enter or leaving the field brings it to the nearest end.

use std::borrow::Cow;
use std::ops::RangeInclusive;

use iced::{Element, Length};

use crate::state::Status;
use crate::typed::{Dress, Rule, Stride, Typing};

/// Page Up and Page Down go so many steps.
const PAGE: f64 = 10.0;

/// A field for a number; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct NumberField<'a, M> {
    value: Option<f64>,
    on_change: Box<dyn Fn(f64) -> M + 'a>,
    on_release: Option<M>,
    on_empty: Option<M>,
    numbers: Numbers,
    dress: Dress<'a>,
}

/// The numbers of a field: from where to where, how far apart and how they are written.
struct Numbers {
    range: RangeInclusive<f64>,
    step: f64,
    decimals: Option<usize>,
}

/// A field with the number `value`; `None` — it is empty. `on_change` makes the message from a new
/// number, always one inside the [`range`](NumberField::range).
#[doc(alias("spinbutton", "stepper"))]
pub fn number_field<'a, M>(
    value: impl Into<Option<f64>>,
    on_change: impl Fn(f64) -> M + 'a,
) -> NumberField<'a, M> {
    NumberField {
        value: value.into(),
        on_change: Box::new(on_change),
        on_release: None,
        on_empty: None,
        numbers: Numbers {
            range: f64::NEG_INFINITY..=f64::INFINITY,
            step: 1.0,
            decimals: None,
        },
        dress: Dress::default(),
    }
}

impl<'a, M> NumberField<'a, M> {
    /// The smallest and the largest number (`min`, `max`).
    pub fn range(mut self, range: RangeInclusive<f64>) -> Self {
        self.numbers.range = range;
        self
    }

    /// How far one step goes (`step`), 1 by default. The steps are counted from the start of the
    /// range, or from 0 when it has none.
    pub fn step(mut self, step: f64) -> Self {
        self.numbers.step = if step > 0.0 { step } else { 1.0 };
        self
    }

    /// Digits after the point; without it, as many as the step has.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.numbers.decimals = Some(decimals);
        self
    }

    /// A unit after the number, inside the field.
    pub fn unit(mut self, unit: impl Into<Cow<'a, str>>) -> Self {
        self.dress.suffix = Some(unit.into());
        self
    }

    /// Quiet words before the number, inside the field: a currency.
    pub fn prefix(mut self, words: impl Into<Cow<'a, str>>) -> Self {
        self.dress.prefix = Some(words.into());
        self
    }

    /// Words in the field while it is empty.
    pub fn placeholder(mut self, words: impl Into<Cow<'a, str>>) -> Self {
        self.dress.placeholder = words.into();
        self
    }

    /// The number may be left out: a field left empty says `message`. Without this it goes back to
    /// the number it had.
    pub fn on_empty(mut self, message: M) -> Self {
        self.on_empty = Some(message);
        self
    }

    /// The end of a change, one step of undo: the arrow is let go, Enter, the field is left.
    pub fn on_release(mut self, message: M) -> Self {
        self.on_release = Some(message);
        self
    }

    /// No arrows at the right: a short field in a dense row. The keys and the wheel stay.
    pub fn plain(mut self) -> Self {
        self.dress.arrows = false;
        self
    }

    /// The number will not do for a reason of the application's own; see
    /// [`Field::invalid`](crate::parts::field::Field::invalid).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.dress.invalid = invalid;
        self
    }

    /// Words under the field; see [`Field::hint`](crate::parts::field::Field::hint).
    pub fn hint(mut self, words: impl Into<Cow<'a, str>>) -> Self {
        self.dress.hint = Some(words.into());
        self
    }

    /// What the number is, for a reader of the window.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.dress.name = Some(name.into());
        self
    }

    /// Width of the field.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.dress.width = width.into();
        self
    }

    /// Switched off (`disabled`).
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(Status::Disabled)
        } else {
            self
        }
    }

    /// Show in state `status` without a mouse (catalogues, reference frames).
    pub fn status(mut self, status: Status) -> Self {
        self.dress.status = Some(status);
        self
    }

    /// Show as while it is edited, without a hand (catalogues, reference frames).
    pub fn focused(mut self) -> Self {
        self.dress.focused = true;
        self
    }
}

impl Numbers {
    /// Digits after the point.
    fn digits(&self) -> usize {
        self.decimals.unwrap_or_else(|| {
            let step = self.step.to_string();
            step.split_once('.').map_or(0, |(_, after)| after.len())
        })
    }

    /// `number` with as many digits as the field shows: 0.1 + 0.2 is 0.3 here too.
    fn rounded(&self, number: f64) -> f64 {
        let round = 10_f64.powi(i32::try_from(self.digits()).unwrap_or(0));
        let near = (number * round).round() / round;
        if near.is_finite() { near } else { number }
    }

    /// Where `steps` of them lead from `number`: to the next number of the row the steps make, so
    /// 7 with a step of 5 goes to 10 and not to 12.
    fn after(&self, number: Option<f64>, steps: f64) -> f64 {
        let start = *self.range.start();
        let origin = if start.is_finite() { start } else { 0.0 };
        let Some(number) = number else {
            return self.within(if start.is_finite() { start } else { 0.0 });
        };
        // A number that stands on the row but for the last bits of a fraction stands on it.
        const NEAR: f64 = 1e-6;
        let at = (number - origin) / self.step;
        let at = if steps > 0.0 {
            (at + NEAR).floor()
        } else {
            (at - NEAR).ceil()
        };
        let next = origin + (at + steps) * self.step;
        self.within(self.rounded(next))
    }
}

impl Rule for Numbers {
    type Value = f64;

    fn read(&self, words: &str) -> Option<f64> {
        read(words).map(|number| self.rounded(number))
    }

    fn written(&self, number: f64) -> String {
        let words = format!("{:.*}", self.digits(), number);
        // No «-0», «-0.00».
        let zero = words.starts_with('-') && !words.contains(|c: char| ('1'..='9').contains(&c));
        if zero { words[1..].to_owned() } else { words }
    }

    fn holds(&self, number: f64) -> bool {
        self.range.contains(&number)
    }

    fn within(&self, number: f64) -> f64 {
        number.max(*self.range.start()).min(*self.range.end())
    }

    fn stepped(&self, number: Option<f64>, up: bool, stride: Stride) -> Option<f64> {
        let steps = match stride {
            Stride::One => 1.0,
            Stride::Page => PAGE,
        };
        Some(self.after(number, if up { steps } else { -steps }))
    }
}

/// The number in `words`, with a comma or a point.
fn read(words: &str) -> Option<f64> {
    let words = words.trim().replace(',', ".").replace('\u{2212}', "-");
    words
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
}

impl<'a, M: Clone + 'a> From<NumberField<'a, M>> for Element<'a, M> {
    fn from(part: NumberField<'a, M>) -> Self {
        Typing {
            on_release: part.on_release,
            on_empty: part.on_empty,
            dress: part.dress,
            ..Typing::new(part.numbers, part.value, part.on_change)
        }
        .view()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use iced::{Point, Size};

    use super::*;
    use crate::testing::touch::{Step, key, live, press, release, typed, unfocused, wheel};

    const ROOM: Size = Size::new(200.0, 80.0);
    /// In the letters of the field, on its arrow up, and away from it.
    const WORDS: Point = Point::new(20.0, 12.0);
    const UP: Point = Point::new(110.0, 7.0);
    const DOWN: Point = Point::new(110.0, 17.0);
    const AWAY: Point = Point::new(180.0, 70.0);

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Set(f64),
        Done,
        Empty,
    }

    fn count(value: Option<f64>) -> NumberField<'static, Msg> {
        number_field(value, Msg::Set)
            .range(0.0..=20.0)
            .on_release(Msg::Done)
            .width(120.0)
    }

    /// Runs `steps` in a window whose application takes every number it is told.
    fn says(
        view: impl Fn(Option<f64>) -> NumberField<'static, Msg>,
        steps: &[Step],
    ) -> (Option<f64>, Vec<Msg>) {
        let mut value = Some(5.0);
        let said = live(
            &mut value,
            |value| view(*value).into(),
            |value, message| match message {
                Msg::Set(number) => *value = Some(*number),
                Msg::Empty => *value = None,
                Msg::Done => {}
            },
            ROOM,
            steps,
        );
        (value, said)
    }

    /// Clears the field of its letters: select all is a key of the system, so letter by letter.
    fn erased(count: usize) -> Vec<Step> {
        use iced::keyboard::key::Named;
        let mut steps = vec![press(WORDS), release(WORDS), key(WORDS, Named::End)];
        steps.extend((0..count).map(|_| key(WORDS, Named::Backspace)));
        steps
    }

    #[test]
    fn a_number_is_read_and_written_as_a_person_does() {
        assert_eq!(read("12,5"), Some(12.5));
        assert_eq!(read(" \u{2212}3 "), Some(-3.0));
        assert_eq!(read("-"), None);
        assert_eq!(read("inf"), None);
        let field = number_field(0.0, |_| ()).step(0.25);
        assert_eq!(
            field.numbers.written(1.5),
            "1.50",
            "as many digits as the step has"
        );
        assert_eq!(field.numbers.written(-0.001), "0.00");
    }

    /// A step goes to the next number of the row, from between two of them too.
    #[test]
    fn steps_are_counted_from_the_start_of_the_range() {
        let field = number_field(0.0, |_| ()).range(1.0..=20.0).step(5.0);
        assert_eq!(field.numbers.after(Some(6.0), 1.0), 11.0);
        assert_eq!(field.numbers.after(Some(7.0), 1.0), 11.0);
        assert_eq!(field.numbers.after(Some(7.0), -1.0), 6.0);
        assert_eq!(
            field.numbers.after(Some(16.0), 1.0),
            20.0,
            "the end of the range"
        );
        assert_eq!(field.numbers.after(None, 1.0), 1.0);
        let tenths = number_field(0.0, |_| ()).step(0.1);
        assert_eq!(tenths.numbers.after(Some(0.2), 1.0), 0.3);
    }

    /// Typing says every number as soon as there is one in the range; the letters stay as typed.
    #[test]
    fn typing_says_a_number_when_there_is_one() {
        let mut steps = erased(1);
        steps.extend([typed(WORDS, "1"), typed(WORDS, "2")]);
        assert_eq!(
            says(count, &steps),
            (Some(12.0), vec![Msg::Set(1.0), Msg::Set(12.0)])
        );
        // The next digit would be out of the range: nothing is said, and leaving brings it back in.
        steps.extend([typed(WORDS, "3"), press(AWAY)]);
        assert_eq!(
            says(count, &steps),
            (
                Some(20.0),
                vec![Msg::Set(1.0), Msg::Set(12.0), Msg::Set(20.0), Msg::Done]
            )
        );
    }

    /// A field left empty goes back to its number, or says that it is empty where it may be.
    #[test]
    fn an_empty_field_goes_back_or_is_empty() {
        let mut steps = erased(1);
        steps.push(press(AWAY));
        assert_eq!(says(count, &steps), (Some(5.0), vec![]));
        assert_eq!(
            says(|value| count(value).on_empty(Msg::Empty), &steps),
            (None, vec![Msg::Empty, Msg::Done])
        );
    }

    /// The arrows, the keys and the wheel go by steps; the wheel only while the field is edited.
    #[test]
    fn arrows_keys_and_the_wheel_go_by_steps() {
        use iced::keyboard::key::Named;
        assert_eq!(
            says(count, &[press(UP), release(UP)]),
            (Some(6.0), vec![Msg::Set(6.0), Msg::Done])
        );
        assert_eq!(says(count, &[press(DOWN), unfocused(DOWN)]).0, Some(4.0));
        assert_eq!(says(count, &[wheel(WORDS, 1.0)]), (Some(5.0), vec![]));
        let steps = [
            press(WORDS),
            release(WORDS),
            key(WORDS, Named::ArrowUp),
            key(WORDS, Named::PageUp),
            wheel(WORDS, -1.0),
            key(WORDS, Named::Enter),
        ];
        assert_eq!(
            says(count, &steps),
            (
                Some(15.0),
                vec![Msg::Set(6.0), Msg::Set(16.0), Msg::Set(15.0), Msg::Done]
            )
        );
    }

    /// A disabled field and an arrow at the end of the range say nothing.
    #[test]
    fn a_disabled_field_and_the_end_of_the_range_are_silent() {
        let steps = [press(UP), release(UP)];
        assert_eq!(says(|value| count(value).disabled(true), &steps).1, []);
        assert_eq!(says(|value| count(value).range(0.0..=5.0), &steps).1, []);
    }

    /// A held arrow goes on by itself after a while, and the whole hold is one change to undo.
    #[test]
    fn a_held_arrow_goes_on_by_itself() {
        use crate::testing::touch::{live_timed, moved};
        let ms = Duration::from_millis;
        let steps = [
            (ms(0), press(UP)),
            (ms(300), moved(UP)),
            (ms(101), moved(UP)),
            (ms(61), moved(UP)),
            (ms(10), release(UP)),
            (ms(500), moved(UP)),
        ];
        let mut value = Some(5.0);
        let said = live_timed(
            &mut value,
            |value| count(*value).into(),
            |value, message| {
                if let Msg::Set(number) = message {
                    *value = Some(*number);
                }
            },
            ROOM,
            &steps,
        );
        assert_eq!(
            said,
            [Msg::Set(6.0), Msg::Set(7.0), Msg::Set(8.0), Msg::Done]
        );
    }
}
