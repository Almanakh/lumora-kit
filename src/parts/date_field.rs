//! Fields for a date, a month, a week and a time (`<input type="date">` and its relatives): typed,
//! moved with Up and Down while they are edited, and taken from a [`calendar`](mod@super::calendar) the
//! key at the right opens.
//!
//! ```ignore
//! date_field(&WORDS, self.due, Message::Due).today(self.now)
//! time_field(&WORDS, self.starts, Message::Starts).step(15 * 60)
//! ```
//!
//! What is typed becomes the value as soon as it is a whole date the field allows. A short one,
//! `31.12`, is finished when the field is left: it is of this year. One there is not, 31 February,
//! has the red edge of a value that will not do. For a date with a time put the two fields side by
//! side; for two dates that make a span open a [`calendar::range`] in a
//! [`popover`](fn@super::popover::popover).

use std::borrow::Cow;
use std::ops::RangeInclusive;
use std::rc::Rc;

use iced::advanced::Shell;
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Length};

use crate::date::{Date, Month, Time, Week, Words, groups, read_year};
use crate::icon::Icon;
use crate::meaning::{Meaning, Role, meant};
use crate::parts::calendar::{self, Calendar};
use crate::parts::field::{CLEAR_HIT, inner_key, inner_still};
use crate::parts::popover::popover;
use crate::state::Status;
use crate::stateful::{Heard, Stateful, stateful};
use crate::typed::{Dress, Rule, Stride, Typing};

/// A value of the calendar or the clock a [`DateField`] holds: a [`Date`], a [`Month`], a [`Week`]
/// or a [`Time`].
pub trait Value: kind::Kind {}

impl Value for Date {}
impl Value for Month {}
impl Value for Week {}
impl Value for Time {}

/// The kinds are the kit's own: another cannot be added from outside.
mod kind {
    use super::*;

    pub trait Kind: Copy + Ord + std::fmt::Debug + 'static {
        const FIRST: Self;
        const LAST: Self;

        /// The value in `typed`. A person who is `done` may have left out what is that of `near`.
        fn read(words: &Words, typed: &str, done: bool, near: Option<Date>) -> Option<Self>;

        /// Whether `typed` is as long as a whole value.
        fn whole(typed: &str) -> bool;

        fn written(self, words: &Words, step: i32) -> String;

        /// The value one arrow away, or one Page Up or Page Down.
        fn stepped(self, up: bool, page: bool, step: i32) -> Self;

        /// The value a field with none starts from.
        fn of(day: Date) -> Option<Self>;

        /// Its first and its last day; a time has none.
        fn days(self) -> Option<(Date, Date)>;

        /// The calendar it is taken from; a time has none.
        fn calendar<'a, M: 'a>(
            words: &'a Words,
            value: Option<Self>,
            pick: impl Fn(Self) -> M + 'a,
        ) -> Option<Calendar<'a, M>>;
    }
}

use kind::Kind;

/// `by` for an arrow up, `-by` for one down.
fn way(up: bool, by: i32) -> i32 {
    if up { by } else { -by }
}

/// Whether `typed` has `count` numbers and one of them is a whole year.
fn whole_with_year(typed: &str, count: usize) -> bool {
    let parts = groups(typed);
    parts.len() == count && parts.iter().any(|part| part.len() == 4)
}

/// An arrow goes a day, a page a month.
impl Kind for Date {
    const FIRST: Self = Self::FIRST;
    const LAST: Self = Self::LAST;

    fn read(words: &Words, typed: &str, done: bool, near: Option<Date>) -> Option<Self> {
        words.read_date(typed, done, near.map(Date::year))
    }

    fn whole(typed: &str) -> bool {
        whole_with_year(typed, 3)
    }

    fn written(self, words: &Words, _step: i32) -> String {
        words.date(self)
    }

    fn stepped(self, up: bool, page: bool, _step: i32) -> Self {
        if page {
            self.plus_months(way(up, 1))
        } else {
            self.plus_days(way(up, 1))
        }
    }

    fn of(day: Date) -> Option<Self> {
        Some(day)
    }

    fn days(self) -> Option<(Date, Date)> {
        Some((self, self))
    }

    fn calendar<'a, M: 'a>(
        words: &'a Words,
        value: Option<Self>,
        pick: impl Fn(Self) -> M + 'a,
    ) -> Option<Calendar<'a, M>> {
        Some(calendar::calendar(words, value, pick))
    }
}

/// An arrow goes a month, a page a year.
impl Kind for Month {
    const FIRST: Self = Date::FIRST.month();
    const LAST: Self = Date::LAST.month();

    fn read(words: &Words, typed: &str, done: bool, near: Option<Date>) -> Option<Self> {
        words.read_month(typed, done, near.map(Date::year))
    }

    fn whole(typed: &str) -> bool {
        whole_with_year(typed, 2)
    }

    fn written(self, words: &Words, _step: i32) -> String {
        words.month_in_numbers(self)
    }

    fn stepped(self, up: bool, page: bool, _step: i32) -> Self {
        self.plus(way(up, if page { 12 } else { 1 }))
    }

    fn of(day: Date) -> Option<Self> {
        Some(day.month())
    }

    fn days(self) -> Option<(Date, Date)> {
        Some((self.first(), self.last()))
    }

    fn calendar<'a, M: 'a>(
        words: &'a Words,
        value: Option<Self>,
        pick: impl Fn(Self) -> M + 'a,
    ) -> Option<Calendar<'a, M>> {
        Some(calendar::month(words, value, pick))
    }
}

/// An arrow goes a week, a page four.
impl Kind for Week {
    const FIRST: Self = Self::FIRST;
    const LAST: Self = Self::LAST;

    /// `2026-W53`, and also `53 2026`: the year is the number of four digits.
    fn read(_words: &Words, typed: &str, done: bool, near: Option<Date>) -> Option<Self> {
        let (year, week) = match groups(typed)[..] {
            [year, week] if year.len() == 4 => (year, week),
            [week, year] => (year, week),
            [week] => ("", week),
            _ => return None,
        };
        let near = near.map(|day| day.week().year());
        // One digit of two is on the way to a week.
        (done || week.len() == 2).then_some(())?;
        Self::new(read_year(year, done, near)?, week.parse().ok()?)
    }

    fn whole(typed: &str) -> bool {
        whole_with_year(typed, 2) && groups(typed).iter().any(|part| part.len() == 2)
    }

    fn written(self, _words: &Words, _step: i32) -> String {
        self.to_string()
    }

    fn stepped(self, up: bool, page: bool, _step: i32) -> Self {
        let days = way(up, if page { 28 } else { 7 });
        self.first()
            .plus_days(days)
            .week()
            .clamp(Self::FIRST, Self::LAST)
    }

    fn of(day: Date) -> Option<Self> {
        Some(day.week())
    }

    fn days(self) -> Option<(Date, Date)> {
        Some((self.first(), self.first().plus_days(6)))
    }

    fn calendar<'a, M: 'a>(
        words: &'a Words,
        value: Option<Self>,
        pick: impl Fn(Self) -> M + 'a,
    ) -> Option<Calendar<'a, M>> {
        Some(calendar::week(words, value, pick))
    }
}

/// An arrow goes a step, to the next time of the row the steps make from midnight; a page an hour.
impl Kind for Time {
    const FIRST: Self = Self::MIDNIGHT;
    const LAST: Self = Self::LAST;

    fn read(words: &Words, typed: &str, done: bool, _near: Option<Date>) -> Option<Self> {
        words.read_time(typed, done)
    }

    fn whole(typed: &str) -> bool {
        let parts = groups(typed);
        parts.len() >= 2 && parts[1..].iter().all(|part| part.len() == 2)
    }

    fn written(self, words: &Words, step: i32) -> String {
        words.time(self, step % MINUTE != 0)
    }

    fn stepped(self, up: bool, page: bool, step: i32) -> Self {
        let at = self.seconds();
        if page {
            return Self::from_seconds(at + way(up, HOUR));
        }
        let next = if up {
            (at.div_euclid(step) + 1) * step
        } else {
            (at + step - 1).div_euclid(step) * step - step
        };
        // Past the last step of the day there is none: 23:45 stays.
        if next > Self::LAST.seconds() {
            self
        } else {
            Self::from_seconds(next)
        }
    }

    fn of(_day: Date) -> Option<Self> {
        None
    }

    fn days(self) -> Option<(Date, Date)> {
        None
    }

    fn calendar<'a, M: 'a>(
        _words: &'a Words,
        _value: Option<Self>,
        _pick: impl Fn(Self) -> M + 'a,
    ) -> Option<Calendar<'a, M>> {
        None
    }
}

const MINUTE: i32 = 60;
const HOUR: i32 = 3600;

/// A field for a date, a month, a week or a time; see the [module](self). Becomes an element with
/// `into()`.
#[must_use]
pub struct DateField<'a, V, M> {
    words: &'a Words,
    value: Option<V>,
    on_change: Box<dyn Fn(V) -> M + 'a>,
    on_release: Option<M>,
    on_empty: Option<M>,
    range: RangeInclusive<V>,
    step: i32,
    today: Option<Date>,
    allowed: Option<Allowed<'a>>,
    weeks: bool,
    dress: Dress<'a>,
}

type Allowed<'a> = Rc<dyn Fn(Date) -> bool + 'a>;

/// A field for a date (`<input type="date">`); `None` — it is empty. `on_change` makes the message
/// from a new date, always one the field allows.
#[doc(alias("datepicker", "date_picker", "input_date"))]
pub fn date_field<'a, M>(
    words: &'a Words,
    value: impl Into<Option<Date>>,
    on_change: impl Fn(Date) -> M + 'a,
) -> DateField<'a, Date, M> {
    DateField::new(words, value.into(), on_change)
}

/// A field for a month of a year (`<input type="month">`).
#[doc(alias = "input_month")]
pub fn month_field<'a, M>(
    words: &'a Words,
    value: impl Into<Option<Month>>,
    on_change: impl Fn(Month) -> M + 'a,
) -> DateField<'a, Month, M> {
    DateField::new(words, value.into(), on_change)
}

/// A field for a week of a year (`<input type="week">`), written as `2026-W53`.
#[doc(alias = "input_week")]
pub fn week_field<'a, M>(
    words: &'a Words,
    value: impl Into<Option<Week>>,
    on_change: impl Fn(Week) -> M + 'a,
) -> DateField<'a, Week, M> {
    DateField::new(words, value.into(), on_change)
}

/// A field for a time of day (`<input type="time">`), with two arrows at its right.
#[doc(alias("time_picker", "input_time"))]
pub fn time_field<'a, M>(
    words: &'a Words,
    value: impl Into<Option<Time>>,
    on_change: impl Fn(Time) -> M + 'a,
) -> DateField<'a, Time, M> {
    DateField::new(words, value.into(), on_change)
}

impl<'a, V: Value, M> DateField<'a, V, M> {
    fn new(words: &'a Words, value: Option<V>, on_change: impl Fn(V) -> M + 'a) -> Self {
        Self {
            words,
            value,
            on_change: Box::new(on_change),
            on_release: None,
            on_empty: None,
            range: V::FIRST..=V::LAST,
            step: MINUTE,
            today: None,
            allowed: None,
            weeks: false,
            dress: Dress {
                role: Role::TextInput,
                ..Dress::default()
            },
        }
    }

    /// The first and the last value (`min`, `max`).
    pub fn range(mut self, range: RangeInclusive<V>) -> Self {
        self.range = range;
        self
    }

    /// Words in the field while it is empty: how a date is typed.
    pub fn placeholder(mut self, words: impl Into<Cow<'a, str>>) -> Self {
        self.dress.placeholder = words.into();
        self
    }

    /// The value may be left out: a field left empty says `message`. Without this it goes back to
    /// the value it had.
    pub fn on_empty(mut self, message: M) -> Self {
        self.on_empty = Some(message);
        self
    }

    /// The end of a change, one step of undo: a day is taken, Enter, the field is left.
    pub fn on_release(mut self, message: M) -> Self {
        self.on_release = Some(message);
        self
    }

    /// The value will not do for a reason of the application's own; see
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

    /// What the value is, for a reader of the window.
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

/// What only a field with a calendar has.
pub trait OfDays: Value {}

impl OfDays for Date {}
impl OfDays for Month {}
impl OfDays for Week {}

impl<'a, V: OfDays, M> DateField<'a, V, M> {
    /// The day it is now: it is marked in the calendar, an empty field starts from it, and a date
    /// typed without a year is of its year.
    pub fn today(mut self, today: impl Into<Option<Date>>) -> Self {
        self.today = today.into();
        self
    }
}

impl<'a, M> DateField<'a, Date, M> {
    /// Only the days `allowed` says yes to may be taken: no weekends, no day that is full.
    pub fn allowed(mut self, allowed: impl Fn(Date) -> bool + 'a) -> Self {
        self.allowed = Some(Rc::new(allowed));
        self
    }

    /// The number of each week in its calendar.
    pub fn weeks(mut self, weeks: bool) -> Self {
        self.weeks = weeks;
        self
    }
}

impl<'a, M> DateField<'a, Time, M> {
    /// How far one arrow goes, in seconds (`step`): a minute by default. The field shows seconds
    /// when the step is not of whole minutes.
    pub fn step(mut self, seconds: u32) -> Self {
        self.step = i32::try_from(seconds).unwrap_or(HOUR).clamp(1, 12 * HOUR);
        self
    }
}

/// The values of a field.
struct Dates<'a, V> {
    words: &'a Words,
    range: RangeInclusive<V>,
    step: i32,
    /// The day the value is about when something is left out of it.
    near: Option<Date>,
    today: Option<Date>,
    allowed: Option<Allowed<'a>>,
}

impl<V: Value> Rule for Dates<'_, V> {
    type Value = V;

    fn read(&self, words: &str) -> Option<V> {
        V::read(self.words, words, false, None)
    }

    fn finished(&self, words: &str) -> Option<V> {
        V::read(self.words, words, true, self.near)
    }

    fn written(&self, value: V) -> String {
        value.written(self.words, self.step)
    }

    fn holds(&self, value: V) -> bool {
        self.range.contains(&value)
            && self
                .allowed
                .as_ref()
                .zip(value.days())
                .is_none_or(|(allowed, (day, _))| allowed(day))
    }

    fn within(&self, value: V) -> V {
        // Not `clamp`: that stops the program over a range with its ends the wrong way round.
        value.max(*self.range.start()).min(*self.range.end())
    }

    fn stepped(&self, value: Option<V>, up: bool, stride: Stride) -> Option<V> {
        /// Days in a row that are not allowed are passed over, a year of them at the most.
        const FAR: usize = 366;
        let Some(value) = value else {
            let start = self.today.and_then(V::of).unwrap_or(*self.range.start());
            return Some(self.within(start)).filter(|value| self.holds(*value));
        };
        let mut next = self.within(value.stepped(up, stride == Stride::Page, self.step));
        for _ in 0..FAR {
            if self.holds(next) {
                return Some(next);
            }
            let after = self.within(next.stepped(up, false, self.step));
            if after == next {
                break;
            }
            next = after;
        }
        Some(value)
    }

    fn wrong(&self, words: &str) -> bool {
        V::whole(words)
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Act<V> {
    /// Typed or stepped to.
    Is(V),
    Empty,
    Released,
    /// A day of the calendar.
    Took(V),
    Open(bool),
}

impl<'a, V: Value, M: Clone + 'a> Stateful<'a, M> for DateField<'a, V, M> {
    /// The calendar is open.
    type State = bool;
    type Event = Act<V>;

    fn begin(&self) -> bool {
        false
    }

    fn view(&self, open: &bool) -> Element<'a, Act<V>> {
        let open = *open;
        let days = |end: &V| end.days();
        let span = days(self.range.start())
            .zip(days(self.range.end()))
            .map(|((first, _), (_, last))| first..=last);
        let off = self.dress.status == Some(Status::Disabled);
        let rule = Dates {
            words: self.words,
            range: self.range.clone(),
            step: self.step,
            near: self
                .value
                .and_then(|value| value.days())
                .map(|(day, _)| day)
                .or(self.today),
            today: self.today,
            allowed: self.allowed.clone(),
        };
        let mut typing = Typing::new(rule, self.value, Act::Is);
        typing.dress = self.dress.clone();
        typing.on_release = Some(Act::Released);
        typing.on_empty = self.on_empty.as_ref().map(|_| Act::Empty);
        let Some(span) = span else {
            return typing.view();
        };
        let name = self.words.calendar.to_string();
        typing.end = Some((
            Box::new(move || {
                let icon = Icon::CALENDAR;
                if off {
                    return inner_still(icon);
                }
                meant(
                    inner_key(icon, Act::Open(!open), open),
                    Meaning::new(Role::Button, name.clone()).pressed(open),
                )
            }),
            CLEAR_HIT,
        ));
        let (words, value, today) = (self.words, self.value, self.today);
        let (allowed, weeks) = (self.allowed.clone(), self.weeks);
        let field = popover(typing.view(), move || {
            V::calendar(words, value, Act::Took).map_or_else(
                || iced::widget::space().into(),
                |page| {
                    let page = page.today(today).between(span).allowed_by(allowed).first();
                    if weeks { page.weeks(true) } else { page }.into()
                },
            )
        });
        field.open(open && !off).on_toggle(Act::Open).into()
    }

    /// Alt + ↓ opens the calendar, as in a field of a browser.
    fn hear(&self, open: &mut bool, heard: &Heard<'_>, shell: &mut Shell<'_, M>) -> bool {
        let asked = matches!(
            heard.event,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::ArrowDown),
                modifiers,
                ..
            }) if modifiers.alt()
        );
        let off = self.dress.status == Some(Status::Disabled);
        if !asked || !heard.focused || *open || off || self.range.start().days().is_none() {
            return false;
        }
        *open = true;
        shell.capture_event();
        true
    }

    fn update(&self, open: &mut bool, act: Act<V>, shell: &mut Shell<'_, M>) {
        let mut say = |message: &Option<M>| {
            if let Some(message) = message.clone() {
                shell.publish(message);
            }
        };
        match act {
            Act::Is(value) => shell.publish((self.on_change)(value)),
            Act::Empty => say(&self.on_empty),
            Act::Released => say(&self.on_release),
            Act::Took(value) => {
                *open = false;
                if self.value != Some(value) {
                    say(&Some((self.on_change)(value)));
                    say(&self.on_release);
                }
            }
            Act::Open(to) => *open = to,
        }
    }
}

impl<'a, V: Value, M: Clone + 'a> From<DateField<'a, V, M>> for Element<'a, M> {
    fn from(part: DateField<'a, V, M>) -> Self {
        stateful(part)
    }
}

#[cfg(test)]
mod tests {
    use iced::{Point, Size};

    use super::*;
    use crate::date::Order;
    use crate::testing::touch::{Step, key, live, moved, press, release, typed};

    static WORDS: Words = Words {
        order: Order::DayMonthYear,
        mark: '.',
        ..Words::ENGLISH
    };
    const ROOM: Size = Size::new(300.0, 300.0);
    const FIELD: Point = Point::new(20.0, 12.0);
    const KEY: Point = Point::new(128.0, 12.0);
    const AWAY: Point = Point::new(280.0, 280.0);

    #[derive(Debug, Clone, PartialEq)]
    enum Msg<V> {
        Is(V),
        Done,
        Empty,
    }

    fn date(words: &str) -> Date {
        words.parse().expect("a date")
    }

    fn due(value: Option<Date>) -> DateField<'static, Date, Msg<Date>> {
        date_field(&WORDS, value, Msg::Is)
            .today(date("2026-12-17"))
            .on_release(Msg::Done)
            .width(140.0)
    }

    fn says<V: Value>(
        value: Option<V>,
        view: impl Fn(Option<V>) -> DateField<'static, V, Msg<V>>,
        steps: &[Step],
    ) -> Vec<Msg<V>> {
        let mut value = value;
        live(
            &mut value,
            |value| view(*value).into(),
            |value, message| match message {
                Msg::Is(new) => *value = Some(*new),
                Msg::Empty => *value = None,
                Msg::Done => {}
            },
            ROOM,
            steps,
        )
    }

    /// The field is entered, emptied and gets `words`.
    fn write(words: &str) -> Vec<Step> {
        let mut steps = vec![press(FIELD), release(FIELD), key(FIELD, Named::End)];
        steps.extend((0..12).map(|_| key(FIELD, Named::Backspace)));
        steps.extend(
            words
                .chars()
                .map(|letter| typed(FIELD, &letter.to_string())),
        );
        steps
    }

    /// A whole date is said at once, a short one when the person is done, one there is not never.
    #[test]
    fn a_date_is_typed() {
        let new_year = Msg::Is(date("2027-01-01"));
        assert_eq!(
            says(None, due, &write("1.1.2027")),
            std::slice::from_ref(&new_year)
        );
        let mut short = write("1.1.27");
        assert_eq!(says(None, due, &short), []);
        short.push(press(AWAY));
        assert_eq!(says(None, due, &short), [new_year, Msg::Done]);
        let mut shorter = write("24.12");
        shorter.push(key(FIELD, Named::Enter));
        assert_eq!(
            says(None, due, &shorter),
            [Msg::Is(date("2026-12-24")), Msg::Done]
        );
        let mut wrong = write("31.2.2027");
        wrong.push(press(AWAY));
        assert_eq!(says(Some(date("2026-12-24")), due, &wrong), []);
        let mut nothing = write("");
        nothing.push(press(AWAY));
        assert_eq!(
            says(
                Some(date("2026-12-24")),
                |value| due(value).on_empty(Msg::Empty),
                &nothing
            ),
            [Msg::Empty, Msg::Done]
        );
    }

    /// Up goes a day, Page Up a month; a day that is not allowed is passed over.
    #[test]
    fn the_keys_go_by_days_and_months() {
        let steps = [
            press(FIELD),
            release(FIELD),
            key(FIELD, Named::ArrowUp),
            key(FIELD, Named::PageUp),
        ];
        // Thursday 31 December; the next working day is Friday 1 January, a month on is a Monday.
        let working = |value| due(value).allowed(|day| day.weekday().index() < 5);
        assert_eq!(
            says(Some(date("2026-12-31")), working, &steps),
            [Msg::Is(date("2027-01-01")), Msg::Is(date("2027-02-01"))]
        );
        assert_eq!(
            says(Some(date("2027-01-01")), working, &steps[..3]),
            [Msg::Is(date("2027-01-04"))]
        );
        assert_eq!(
            says(
                Some(date("2027-01-01")),
                |value| due(value).range(date("2026-01-01")..=date("2027-01-01")),
                &steps[..3]
            ),
            []
        );
    }

    /// The key opens the calendar, a day in it is taken and closes it, a press outside only closes.
    #[test]
    fn a_day_is_taken_from_the_calendar() {
        let click = |at| [moved(at), press(at), release(at)];
        // The plate is under the field, a gap of 4 and a padding of 12; the 1st is a Tuesday, in the
        // second column of the first row.
        let first = Point::new(12.0 + 42.0, 28.0 + 12.0 + 72.0);
        let mut steps = click(KEY).to_vec();
        steps.extend(click(first));
        let taken = [Msg::Is(date("2026-12-01")), Msg::Done];
        assert_eq!(says(None, due, &steps), taken);
        steps.extend(click(first));
        assert_eq!(says(None, due, &steps), taken, "it is closed");
        let mut steps = click(KEY).to_vec();
        steps.extend(click(AWAY));
        steps.extend(click(first));
        assert_eq!(says(None, due, &steps), []);
        let off = |value| due(value).disabled(true);
        let mut steps = click(KEY).to_vec();
        steps.extend(click(first));
        assert_eq!(says(None, off, &steps), []);
    }

    /// A time goes to the next of its row, a month and a week by their own steps.
    #[test]
    fn other_kinds_have_their_own_steps() {
        let at = |hour, minute| Time::new(hour, minute).expect("a time");
        assert_eq!(at(9, 7).stepped(true, false, 900), at(9, 15));
        assert_eq!(at(9, 7).stepped(false, false, 900), at(9, 0));
        assert_eq!(at(9, 0).stepped(false, false, 900), at(8, 45));
        assert_eq!(at(9, 7).stepped(true, true, 900), at(10, 7));
        assert_eq!(at(23, 50).stepped(true, false, 900), at(23, 50));
        let week = date("2026-12-31").week();
        assert_eq!(week.stepped(true, false, 0), date("2027-01-04").week());
        assert_eq!(Week::read(&WORDS, "2026-W53", false, None), Some(week));
        assert_eq!(
            Week::read(&WORDS, "W53", true, Some(date("2026-06-01"))),
            Some(week)
        );
        assert_eq!(Week::LAST.stepped(true, false, 0), Week::LAST);
        let time = |value| time_field(&WORDS, value, Msg::Is).step(1800).width(140.0);
        assert_eq!(says(None, time, &write("9:30")), [Msg::Is(at(9, 30))]);
        let up = [press(Point::new(130.0, 7.0))];
        assert_eq!(says(Some(at(9, 30)), time, &up), [Msg::Is(at(10, 0))]);
    }
}
