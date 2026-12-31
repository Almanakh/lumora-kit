//! A day, a month and a time of day, as an `<input type="date">` holds them: numbers of the calendar
//! with no time zone and no clock. What day it is now the application knows; the kit has no clock of
//! the wall.
//!
//! They are written and read the way HTML does, `2026-12-31`, `2026-12` and `09:30`, so a value goes
//! to a file and back as it is. How a person sees them is [`Words`].

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

/// The last year there is.
const LAST_YEAR: i32 = 9999;

/// A day of the calendar, from year 1 to year 9999.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    month: Month,
    day: u8,
}

/// A month of a year (`<input type="month">`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Month {
    year: i32,
    month: u8,
}

/// A week of a year by ISO 8601 (`<input type="week">`): it starts on Monday, and week 1 is the one
/// with the first Thursday of the year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Week {
    year: i32,
    week: u8,
}

/// A time of day (`<input type="time">`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time {
    hour: u8,
    minute: u8,
    second: u8,
}

/// A day of the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, reason = "the names say it")]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Weekday {
    /// From Monday to Sunday.
    pub const ALL: [Self; 7] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
        Self::Sunday,
    ];

    /// How many days after Monday.
    pub const fn index(self) -> usize {
        self as usize
    }
}

impl Month {
    /// The month `month` (1–12) of `year`; `None` — there is no such.
    pub fn new(year: i32, month: u8) -> Option<Self> {
        ((1..=LAST_YEAR).contains(&year) && (1..=12).contains(&month))
            .then_some(Self { year, month })
    }

    /// The year.
    pub const fn year(self) -> i32 {
        self.year
    }

    /// The month, 1–12.
    pub const fn month(self) -> u8 {
        self.month
    }

    /// How many days it has.
    pub const fn days(self) -> u8 {
        match self.month {
            4 | 6 | 9 | 11 => 30,
            2 if self.year % 4 == 0 && (self.year % 100 != 0 || self.year % 400 == 0) => 29,
            2 => 28,
            _ => 31,
        }
    }

    /// Its first day.
    pub const fn first(self) -> Date {
        Date {
            month: self,
            day: 1,
        }
    }

    /// Its last day.
    pub const fn last(self) -> Date {
        Date {
            month: self,
            day: self.days(),
        }
    }

    /// The month `months` later, or earlier for a number below zero; past the ends of the calendar —
    /// its first or its last month.
    #[must_use]
    pub fn plus(self, months: i32) -> Self {
        let from_first = (self.year - 1) * 12 + i32::from(self.month) - 1;
        let at = from_first
            .saturating_add(months)
            .clamp(0, LAST_YEAR * 12 - 1);
        Self {
            year: at / 12 + 1,
            month: u8::try_from(at % 12 + 1).unwrap_or(1),
        }
    }

    /// How many months it is after `from`; below zero before it.
    pub(crate) fn since(self, from: Self) -> i32 {
        (self.year - from.year) * 12 + i32::from(self.month) - i32::from(from.month)
    }
}

impl Date {
    /// 1 January of year 1.
    pub const FIRST: Self = Month { year: 1, month: 1 }.first();
    /// 31 December of year 9999.
    pub const LAST: Self = Month {
        year: LAST_YEAR,
        month: 12,
    }
    .last();

    /// The day `day` of the month `month` (1–12) of `year`; `None` — there is no such.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        let month = Month::new(year, month)?;
        (1..=month.days())
            .contains(&day)
            .then_some(Self { month, day })
    }

    /// The year.
    pub const fn year(self) -> i32 {
        self.month.year
    }

    /// Its month.
    pub const fn month(self) -> Month {
        self.month
    }

    /// The day of the month, 1–31.
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Days since 1 January 1970, below zero before it: a count of days between two dates, or the way
    /// to a date from a clock of the system.
    pub const fn days_since_1970(self) -> i32 {
        // Years start in March here, so that the day a leap year adds is the last of its year.
        let (month, year) = if self.month.month > 2 {
            (self.month.month as i32 - 3, self.month.year)
        } else {
            (self.month.month as i32 + 9, self.month.year - 1)
        };
        let day = (153 * month + 2) / 5 + self.day as i32 - 1;
        year * 365 + year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400) + day
            - 719_468
    }

    /// The day so many days after 1 January 1970; past the ends of the calendar — its first or its
    /// last day.
    pub fn from_days_since_1970(days: i32) -> Self {
        let days = days.clamp(Self::FIRST.days_since_1970(), Self::LAST.days_since_1970());
        // Four hundred years are always as many days; then the year, the month and the day in them.
        let days = days + 719_468;
        let era = days.div_euclid(146_097);
        let day = days.rem_euclid(146_097);
        let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
        let day = day - (365 * year + year / 4 - year / 100);
        let month = (5 * day + 2) / 153;
        let day = day - (153 * month + 2) / 5 + 1;
        let (month, next) = if month < 10 {
            (month + 3, 0)
        } else {
            (month - 9, 1)
        };
        Self {
            month: Month {
                year: era * 400 + year + next,
                month: u8::try_from(month).unwrap_or(1),
            },
            day: u8::try_from(day).unwrap_or(1),
        }
    }

    /// The day `days` later, or earlier for a number below zero.
    #[must_use]
    pub fn plus_days(self, days: i32) -> Self {
        Self::from_days_since_1970(self.days_since_1970().saturating_add(days))
    }

    /// The same day `months` later; a month too short for it gives its last day.
    #[must_use]
    pub fn plus_months(self, months: i32) -> Self {
        let month = self.month.plus(months);
        Self {
            month,
            day: self.day.min(month.days()),
        }
    }

    /// The day of the week.
    pub const fn weekday(self) -> Weekday {
        // 1 January 1970 was a Thursday.
        let day = (self.days_since_1970() + 3).rem_euclid(7);
        Weekday::ALL[day as usize]
    }

    /// Its week by ISO 8601.
    pub fn week(self) -> Week {
        // The week belongs to the year of its Thursday.
        let thursday = self.plus_days(3 - self.weekday().index() as i32);
        let new_year = Self {
            month: Month {
                year: thursday.year(),
                month: 1,
            },
            day: 1,
        };
        let days = thursday.days_since_1970() - new_year.days_since_1970();
        Week {
            year: thursday.year(),
            week: u8::try_from(days / 7 + 1).unwrap_or(1),
        }
    }
}

impl Week {
    /// The first week of year 1.
    pub const FIRST: Self = Self { year: 1, week: 1 };
    /// The last whole week of year 9999.
    pub const LAST: Self = Self {
        year: LAST_YEAR,
        week: 51,
    };

    /// The week `week` of `year`; `None` — there is no such.
    pub fn new(year: i32, week: u8) -> Option<Self> {
        // 28 December is always in the last week of its year.
        let last = Date::new(year, 12, 28)?.week().week;
        (1..=last).contains(&week).then_some(Self { year, week })
    }

    /// The year the week belongs to: not always the year of its first day.
    pub const fn year(self) -> i32 {
        self.year
    }

    /// The number of the week, 1–53.
    pub const fn week(self) -> u8 {
        self.week
    }

    /// Its Monday.
    pub fn first(self) -> Date {
        // 4 January is always in week 1.
        let fourth = Date {
            month: Month {
                year: self.year,
                month: 1,
            },
            day: 4,
        };
        fourth.plus_days((i32::from(self.week) - 1) * 7 - fourth.weekday().index() as i32)
    }
}

impl Time {
    /// The first moment of a day.
    pub const MIDNIGHT: Self = Self {
        hour: 0,
        minute: 0,
        second: 0,
    };
    /// The last second of a day.
    pub const LAST: Self = Self {
        hour: 23,
        minute: 59,
        second: 59,
    };

    /// The time `hour`:`minute`; `None` — there is no such.
    pub fn new(hour: u8, minute: u8) -> Option<Self> {
        Self::MIDNIGHT.with(hour, minute, 0)
    }

    fn with(self, hour: u8, minute: u8, second: u8) -> Option<Self> {
        (hour < 24 && minute < 60 && second < 60).then_some(Self {
            hour,
            minute,
            second,
        })
    }

    /// The same with `second` seconds; `None` — there is no such.
    pub fn with_second(self, second: u8) -> Option<Self> {
        self.with(self.hour, self.minute, second)
    }

    /// The hour, 0–23.
    pub const fn hour(self) -> u8 {
        self.hour
    }

    /// The minute, 0–59.
    pub const fn minute(self) -> u8 {
        self.minute
    }

    /// The second, 0–59.
    pub const fn second(self) -> u8 {
        self.second
    }

    /// Seconds since midnight.
    pub const fn seconds(self) -> i32 {
        self.hour as i32 * 3600 + self.minute as i32 * 60 + self.second as i32
    }

    /// The time so many seconds after midnight; past the ends of the day — its first or its last
    /// second.
    pub fn from_seconds(seconds: i32) -> Self {
        let seconds = seconds.clamp(0, Self::LAST.seconds());
        let part = |value: i32| u8::try_from(value).unwrap_or(0);
        Self {
            hour: part(seconds / 3600),
            minute: part(seconds / 60 % 60),
            second: part(seconds % 60),
        }
    }
}

/// `2026-12-31`, the value of an `<input type="date">`.
impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{:02}", self.month, self.day)
    }
}

/// `2026-12`, the value of an `<input type="month">`.
impl fmt::Display for Month {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}

/// `2026-W53`, the value of an `<input type="week">`.
impl fmt::Display for Week {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-W{:02}", self.year, self.week)
    }
}

/// `09:30`, the value of an `<input type="time">`; with seconds only when there are any.
impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)?;
        if self.second > 0 {
            write!(f, ":{:02}", self.second)?;
        }
        Ok(())
    }
}

/// The words are not a date, a month, a week or a time, or there is no such one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotADate;

impl fmt::Display for NotADate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not a date or a time")
    }
}

impl std::error::Error for NotADate {}

/// The numbers of `words`, each of digits only and as many as `lens` says, with `mark` between.
fn numbers<const N: usize>(words: &str, mark: char, lens: [usize; N]) -> Option<[i32; N]> {
    let mut parts = words.split(mark);
    let mut found = [0; N];
    for (slot, len) in found.iter_mut().zip(lens) {
        let part = parts.next()?;
        if part.len() != len || !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        *slot = part.parse().ok()?;
    }
    parts.next().is_none().then_some(found)
}

fn small(number: i32) -> Option<u8> {
    u8::try_from(number).ok()
}

impl FromStr for Date {
    type Err = NotADate;

    fn from_str(words: &str) -> Result<Self, NotADate> {
        numbers(words, '-', [4, 2, 2])
            .and_then(|[year, month, day]| Self::new(year, small(month)?, small(day)?))
            .ok_or(NotADate)
    }
}

impl FromStr for Month {
    type Err = NotADate;

    fn from_str(words: &str) -> Result<Self, NotADate> {
        numbers(words, '-', [4, 2])
            .and_then(|[year, month]| Self::new(year, small(month)?))
            .ok_or(NotADate)
    }
}

impl FromStr for Week {
    type Err = NotADate;

    fn from_str(words: &str) -> Result<Self, NotADate> {
        let (year, week) = words.split_once("-W").ok_or(NotADate)?;
        numbers(year, '-', [4])
            .zip(numbers(week, '-', [2]))
            .and_then(|([year], [week])| Self::new(year, small(week)?))
            .ok_or(NotADate)
    }
}

impl FromStr for Time {
    type Err = NotADate;

    fn from_str(words: &str) -> Result<Self, NotADate> {
        let [hour, minute, second] = match numbers(words, ':', [2, 2]) {
            Some([hour, minute]) => [hour, minute, 0],
            None => numbers(words, ':', [2, 2, 2]).ok_or(NotADate)?,
        };
        let part = |number| small(number).ok_or(NotADate);
        Self::new(part(hour)?, part(minute)?)
            .and_then(|time| time.with_second(small(second)?))
            .ok_or(NotADate)
    }
}

/// How dates and times are said to a person: the names and the order of the parts, in the language
/// of the application.
///
/// ```
/// use lumora_kit::date::{Order, Weekday, Words};
///
/// const HOME: Words = Words {
///     first: Weekday::Sunday,
///     order: Order::MonthDayYear,
///     mark: '/',
///     ..Words::ENGLISH
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    /// The months, from January.
    pub months: [Cow<'static, str>; 12],
    /// The days of the week in two or three letters, from Monday.
    pub weekdays: [Cow<'static, str>; 7],
    /// The day a week starts with.
    pub first: Weekday,
    /// What comes first in a date written with numbers.
    pub order: Order,
    /// What stands between the numbers.
    pub mark: char,
    /// The words of the two halves of a day; `None` — a day has 24 hours.
    pub halves: Option<[Cow<'static, str>; 2]>,
    /// The names of the two arrows of a calendar, for a reader of the window: back and on.
    pub arrows: [Cow<'static, str>; 2],
    /// The name of the key that opens a calendar, for a reader of the window.
    pub calendar: Cow<'static, str>,
}

/// The order of the numbers in a date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
#[allow(missing_docs, reason = "the names say it")]
pub enum Order {
    #[default]
    YearMonthDay,
    DayMonthYear,
    MonthDayYear,
}

impl Words {
    /// English words, weeks from Monday, dates as `2026-12-31` and a day of 24 hours.
    pub const ENGLISH: Self = Self {
        months: [
            Cow::Borrowed("January"),
            Cow::Borrowed("February"),
            Cow::Borrowed("March"),
            Cow::Borrowed("April"),
            Cow::Borrowed("May"),
            Cow::Borrowed("June"),
            Cow::Borrowed("July"),
            Cow::Borrowed("August"),
            Cow::Borrowed("September"),
            Cow::Borrowed("October"),
            Cow::Borrowed("November"),
            Cow::Borrowed("December"),
        ],
        weekdays: [
            Cow::Borrowed("Mo"),
            Cow::Borrowed("Tu"),
            Cow::Borrowed("We"),
            Cow::Borrowed("Th"),
            Cow::Borrowed("Fr"),
            Cow::Borrowed("Sa"),
            Cow::Borrowed("Su"),
        ],
        first: Weekday::Monday,
        order: Order::YearMonthDay,
        mark: '-',
        halves: None,
        arrows: [Cow::Borrowed("Back"), Cow::Borrowed("Next")],
        calendar: Cow::Borrowed("Calendar"),
    };

    /// The name of the month.
    pub fn month(&self, month: Month) -> &str {
        &self.months[usize::from(month.month) - 1]
    }

    /// The month with its year: `December 2026`.
    pub fn month_of_year(&self, month: Month) -> String {
        format!("{} {}", self.month(month), month.year)
    }

    /// `date` in numbers.
    pub fn date(&self, date: Date) -> String {
        let (year, month, day) = (date.year(), date.month.month, date.day);
        let mark = self.mark;
        match self.order {
            Order::YearMonthDay => format!("{year:04}{mark}{month:02}{mark}{day:02}"),
            Order::DayMonthYear => format!("{day:02}{mark}{month:02}{mark}{year:04}"),
            Order::MonthDayYear => format!("{month:02}{mark}{day:02}{mark}{year:04}"),
        }
    }

    /// `month` in numbers.
    pub fn month_in_numbers(&self, month: Month) -> String {
        let (year, month, mark) = (month.year, month.month, self.mark);
        match self.order {
            Order::YearMonthDay => format!("{year:04}{mark}{month:02}"),
            Order::DayMonthYear | Order::MonthDayYear => format!("{month:02}{mark}{year:04}"),
        }
    }

    /// `time` by the clock, with seconds where they are asked for or there are any.
    pub fn time(&self, time: Time, seconds: bool) -> String {
        let (hour, half) = match &self.halves {
            None => (format!("{:02}", time.hour), None),
            Some([before, after]) => {
                let half = if time.hour < 12 { before } else { after };
                let hour = match time.hour % 12 {
                    0 => 12,
                    hour => hour,
                };
                (hour.to_string(), Some(half))
            }
        };
        let mut words = format!("{hour}:{:02}", time.minute);
        if seconds || time.second > 0 {
            words.push_str(&format!(":{:02}", time.second));
        }
        if let Some(half) = half {
            words.push(' ');
            words.push_str(half);
        }
        words
    }

    /// The date a person typed in the order of these words, or in that of HTML. Of a person who is
    /// `done` the year may be two digits, or left out: it is then `near`.
    pub(crate) fn read_date(&self, typed: &str, done: bool, near: Option<i32>) -> Option<Date> {
        let parts = groups(typed);
        let (year, month, day) = match (self.order, &parts[..]) {
            (_, &[year, month, day]) if year.len() == 4 => (year, month, day),
            (Order::YearMonthDay, &[year, month, day]) => (year, month, day),
            (Order::DayMonthYear, &[day, month, year]) => (year, month, day),
            (Order::MonthDayYear, &[month, day, year]) => (year, month, day),
            (Order::DayMonthYear, &[day, month]) => ("", month, day),
            (_, &[month, day]) => ("", month, day),
            _ => return None,
        };
        Date::new(
            read_year(year, done, near)?,
            month.parse().ok()?,
            day.parse().ok()?,
        )
    }

    /// The same for a month.
    pub(crate) fn read_month(&self, typed: &str, done: bool, near: Option<i32>) -> Option<Month> {
        let parts = groups(typed);
        let (year, month) = match (self.order, &parts[..]) {
            (_, &[year, month]) if year.len() == 4 => (year, month),
            (Order::YearMonthDay, &[year, month]) => (year, month),
            (_, &[month, year]) => (year, month),
            (_, &[month]) if month.len() <= 2 => ("", month),
            _ => return None,
        };
        Month::new(read_year(year, done, near)?, month.parse().ok()?)
    }

    /// The time a person typed, `9:30`, `0930`, `9:30 pm`; with `done` the minutes may be left out.
    pub(crate) fn read_time(&self, typed: &str, done: bool) -> Option<Time> {
        let parts = groups(typed);
        let part = |words: &str| words.parse::<u8>().ok();
        let (hour, minute, second) = match parts[..] {
            [hour, minute, second] if minute.len() == 2 && second.len() == 2 => {
                (part(hour)?, part(minute)?, part(second)?)
            }
            [hour, minute] if minute.len() == 2 => (part(hour)?, part(minute)?, 0),
            [both] if both.len() == 4 || (done && both.len() == 3) => {
                let (hour, minute) = both.split_at(both.len() - 2);
                (part(hour)?, part(minute)?, 0)
            }
            [hour] if done && hour.len() <= 2 => (part(hour)?, 0, 0),
            _ => return None,
        };
        let hour = match &self.halves {
            None => hour,
            Some([before, after]) => {
                let half: String = typed
                    .chars()
                    .filter(|c| c.is_alphabetic())
                    .flat_map(char::to_lowercase)
                    .collect();
                let is = |word: &str| {
                    let word: String = word
                        .chars()
                        .filter(|c| c.is_alphabetic())
                        .flat_map(char::to_lowercase)
                        .collect();
                    !half.is_empty() && word.starts_with(&half)
                };
                match (is(before), is(after)) {
                    (true, false) if (1..=12).contains(&hour) => hour % 12,
                    (false, true) if (1..=12).contains(&hour) => hour % 12 + 12,
                    // No half yet: a time of 24 hours, once the person is done.
                    _ if half.is_empty() && (done || hour > 12) => hour,
                    _ => return None,
                }
            }
        };
        Time::new(hour, minute)?.with_second(second)
    }
}

/// The groups of digits in `typed`.
pub(crate) fn groups(typed: &str) -> Vec<&str> {
    typed
        .split(|c: char| !c.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .collect()
}

/// The year in `words`: four digits, or of a person who is `done` two, or none for `near` itself.
pub(crate) fn read_year(words: &str, done: bool, near: Option<i32>) -> Option<i32> {
    match words.len() {
        4 => words.parse().ok(),
        0 if done => near,
        // As a computer has long read them: 69 is 1969, 68 is 2068.
        2 if done => {
            let year: i32 = words.parse().ok()?;
            Some(if year >= 69 { 1900 + year } else { 2000 + year })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(words: &str) -> Date {
        words.parse().expect("a date")
    }

    /// Every day of four hundred years goes to a count of days and back, one after another.
    #[test]
    fn days_are_counted_one_by_one() {
        let first = date("1899-12-31").days_since_1970();
        let mut day = date("1899-12-31");
        for count in first + 1..first + 146_097 {
            let next = Date::from_days_since_1970(count);
            assert_eq!(next.days_since_1970(), count);
            let follows = if day.day() < day.month().days() {
                (next.month(), next.day()) == (day.month(), day.day() + 1)
            } else {
                (next.month(), next.day()) == (day.month().plus(1), 1)
            };
            assert!(follows, "{day} then {next}");
            day = next;
        }
        assert_eq!(date("1970-01-01").days_since_1970(), 0);
        assert_eq!(date("2026-12-31").days_since_1970(), 20_818);
    }

    #[test]
    fn weekdays_and_weeks_are_those_of_a_calendar() {
        assert_eq!(date("2026-12-31").weekday(), Weekday::Thursday);
        assert_eq!(date("2000-02-29").weekday(), Weekday::Tuesday);
        assert_eq!(date("2026-12-31").week().to_string(), "2026-W53");
        assert_eq!(date("2027-01-03").week().to_string(), "2026-W53");
        assert_eq!(date("2027-01-04").week().to_string(), "2027-W01");
        assert_eq!(date("2024-12-30").week().to_string(), "2025-W01");
        let week = Week::new(2026, 53).expect("a long year");
        assert_eq!(week.first(), date("2026-12-28"));
        assert_eq!(Week::new(2027, 53), None);
    }

    #[test]
    fn a_month_later_is_never_past_the_end_of_the_month() {
        assert_eq!(date("2027-01-31").plus_months(1), date("2027-02-28"));
        assert_eq!(date("2028-01-31").plus_months(1), date("2028-02-29"));
        assert_eq!(date("2027-01-31").plus_months(-2), date("2026-11-30"));
        assert_eq!(date("0001-01-01").plus_days(-1), date("0001-01-01"));
        assert_eq!(date("9999-12-31").plus_months(1), date("9999-12-31"));
    }

    /// What is written is read back, and what there is not is not read.
    #[test]
    fn they_are_read_and_written_as_html_does() {
        for words in ["2026-12-31", "0001-01-01"] {
            assert_eq!(
                words.parse::<Date>().map(|date| date.to_string()),
                Ok(words.into())
            );
        }
        assert_eq!("2027-02-29".parse::<Date>(), Err(NotADate));
        assert_eq!("26-2-1".parse::<Date>(), Err(NotADate));
        assert_eq!("2026-13".parse::<Month>(), Err(NotADate));
        assert_eq!("2026-W07".parse::<Week>(), Ok(Week::new(2026, 7).unwrap()));
        assert_eq!(
            "09:30".parse::<Time>().map(|time| time.to_string()),
            Ok("09:30".into())
        );
        assert_eq!("23:59:59".parse::<Time>(), Ok(Time::LAST));
        assert_eq!("24:00".parse::<Time>(), Err(NotADate));
    }

    #[test]
    fn a_date_is_typed_in_the_order_of_the_words() {
        let day_first = Words {
            order: Order::DayMonthYear,
            mark: '.',
            ..Words::ENGLISH
        };
        let there = Some(date("2026-02-01"));
        assert_eq!(day_first.date(date("2026-02-01")), "01.02.2026");
        assert_eq!(day_first.read_date("1.2.2026", false, None), there);
        assert_eq!(
            day_first.read_date("2026-02-01", false, None),
            there,
            "from a file"
        );
        assert_eq!(
            day_first.read_date("1.2.20", false, None),
            None,
            "not finished yet"
        );
        assert_eq!(day_first.read_date("1.2.26", true, None), there);
        assert_eq!(day_first.read_date("1/2", true, Some(2026)), there);
        assert_eq!(day_first.read_date("31.2.2026", true, None), None);
        assert_eq!(
            day_first.read_month("2.2026", false, None),
            Month::new(2026, 2)
        );
        let month_first = Words {
            order: Order::MonthDayYear,
            mark: '/',
            ..Words::ENGLISH
        };
        assert_eq!(month_first.read_date("2/1/2026", false, None), there);
        assert_eq!(month_first.date(date("2026-02-01")), "02/01/2026");
    }

    #[test]
    fn a_time_is_typed_by_the_clock_of_the_words() {
        let at = Time::new;
        let day = Words::ENGLISH;
        assert_eq!(day.read_time("9:30", false), at(9, 30));
        assert_eq!(day.read_time("2130", false), at(21, 30));
        assert_eq!(day.read_time("9:3", false), None);
        assert_eq!(day.read_time("9", false), None);
        assert_eq!(day.read_time("9", true), at(9, 0));
        assert_eq!(day.read_time("25:00", true), None);
        let halves = Words {
            halves: Some(["AM".into(), "PM".into()]),
            ..Words::ENGLISH
        };
        assert_eq!(halves.read_time("9:30 pm", false), at(21, 30));
        assert_eq!(halves.read_time("12:05 a", false), at(0, 5));
        assert_eq!(halves.read_time("9:30", false), None, "which half?");
        assert_eq!(halves.read_time("9:30", true), at(9, 30));
        assert_eq!(halves.time(Time::MIDNIGHT, false), "12:00 AM");
        assert_eq!(halves.time(Time::LAST, false), "11:59:59 PM");
    }
}
