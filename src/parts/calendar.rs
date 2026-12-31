//! A calendar: a page of days a date is taken from. Its [`Words`] and what day is
//! [`today`](Calendar::today) come from the application.
//!
//! ```ignore
//! calendar(&WORDS, self.day, Message::Day).today(self.now)
//! calendar::range(&WORDS, self.stay, Message::Stay).months(2)
//! ```
//!
//! With the keyboard it is one stop: the arrows go over the days, Page Up and Page Down over the months
//! (with Shift, the years), Home and End to the ends of a week, Enter takes the day.
//!
//! The name over the days leads from the days to the months of the year and on to the years, so a
//! date far away is a few presses and not a hundred. A field that is typed in and opens a calendar
//! is a [`date_field`](super::date_field::date_field).

use std::ops::RangeInclusive;
use std::rc::Rc;

use iced::advanced::Shell;
use iced::keyboard::{Key, key::Named};
use iced::widget::{Column, Row, column, container, mouse_area, row, space};
use iced::{Alignment, Element, Length, Padding, Rectangle};

use crate::date::{Date, Month, Week, Words};
use crate::focus::{self, Ring};
use crate::form::Variant;
use crate::icon::Icon;
use crate::meaning::{Meaning, Role, meant};
use crate::parts::key::key;
use crate::parts::word::{Word, word};
use crate::standard::{BUTTON, scale};
use crate::stateful::{Stateful, stateful};
use crate::theme;

/// A day with the room around it: seven in a row make the width of a page.
const DAY_W: f32 = scale::SPACE_7;
/// Between two weeks.
const WEEK_GAP: f32 = scale::SPACE_1;
/// Between two pages side by side.
const PAGE_GAP: f32 = scale::SPACE_5;
/// The most weeks a month touches; a page always has room for them, so it does not change its height
/// as it is turned.
const WEEKS: i32 = 6;
/// Months and years stand in rows of three.
const ACROSS: i32 = 3;
/// Between two of a row.
const THIRD_GAP: f32 = scale::SPACE_1;
/// Years on one page.
const YEARS: i32 = 12;

/// A calendar; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct Calendar<'a, M> {
    words: &'a Words,
    value: Option<(Date, Date)>,
    picks: Picks<'a, M>,
    today: Option<Date>,
    range: RangeInclusive<Date>,
    allowed: Option<Rc<dyn Fn(Date) -> bool + 'a>>,
    weeks: bool,
    months: i32,
    showing: Option<Month>,
    disabled: bool,
    first: bool,
    still: Option<Kept>,
}

/// What is taken from it.
enum Picks<'a, M> {
    Day(Box<dyn Fn(Date) -> M + 'a>),
    Days(Box<dyn Fn(Date, Date) -> M + 'a>),
    Week(Box<dyn Fn(Week) -> M + 'a>),
    Month(Box<dyn Fn(Month) -> M + 'a>),
}

/// A calendar with the day `value` chosen; `on_pick` makes the message from another day.
#[doc(alias("datepicker", "date_picker"))]
pub fn calendar<'a, M>(
    words: &'a Words,
    value: impl Into<Option<Date>>,
    on_pick: impl Fn(Date) -> M + 'a,
) -> Calendar<'a, M> {
    let value = value.into().map(|day| (day, day));
    Calendar::new(words, value, Picks::Day(Box::new(on_pick)))
}

/// A calendar for a span of days: the first press takes one end, the second the other, and
/// `on_pick` gets both, the earlier first. Between the two the span follows the mouse.
pub fn range<'a, M>(
    words: &'a Words,
    value: Option<(Date, Date)>,
    on_pick: impl Fn(Date, Date) -> M + 'a,
) -> Calendar<'a, M> {
    Calendar::new(words, value, Picks::Days(Box::new(on_pick)))
}

/// A calendar for a week (`<input type="week">`), with the numbers of the weeks at its left.
pub fn week<'a, M>(
    words: &'a Words,
    value: impl Into<Option<Week>>,
    on_pick: impl Fn(Week) -> M + 'a,
) -> Calendar<'a, M> {
    let value = value
        .into()
        .map(|week| (week.first(), week.first().plus_days(6)));
    Calendar::new(words, value, Picks::Week(Box::new(on_pick))).weeks(true)
}

/// A calendar for a month (`<input type="month">`): the months of a year.
pub fn month<'a, M>(
    words: &'a Words,
    value: impl Into<Option<Month>>,
    on_pick: impl Fn(Month) -> M + 'a,
) -> Calendar<'a, M> {
    let value = value.into().map(|month| (month.first(), month.last()));
    Calendar::new(words, value, Picks::Month(Box::new(on_pick)))
}

impl<'a, M> Calendar<'a, M> {
    fn new(words: &'a Words, value: Option<(Date, Date)>, picks: Picks<'a, M>) -> Self {
        Self {
            words,
            value,
            picks,
            today: None,
            range: Date::FIRST..=Date::LAST,
            allowed: None,
            weeks: false,
            months: 1,
            showing: None,
            disabled: false,
            first: false,
            still: None,
        }
    }

    /// The day it is now; without it no day is marked so.
    pub fn today(mut self, today: impl Into<Option<Date>>) -> Self {
        self.today = today.into();
        self
    }

    /// The first and the last day that may be taken (`min`, `max`).
    pub fn between(mut self, range: RangeInclusive<Date>) -> Self {
        self.range = range;
        self
    }

    /// Only the days `allowed` says yes to may be taken: no weekends, no day that is full.
    pub fn allowed(mut self, allowed: impl Fn(Date) -> bool + 'a) -> Self {
        self.allowed = Some(Rc::new(allowed));
        self
    }

    pub(crate) fn allowed_by(mut self, allowed: Option<Rc<dyn Fn(Date) -> bool + 'a>>) -> Self {
        self.allowed = allowed;
        self
    }

    /// The number of each week at its left.
    pub fn weeks(mut self, weeks: bool) -> Self {
        self.weeks = weeks;
        self
    }

    /// So many months side by side, for a span that goes over the end of one.
    pub fn months(mut self, months: u8) -> Self {
        self.months = i32::from(months.max(1));
        self
    }

    /// The month it opens at when nothing is chosen, that of today by default.
    pub fn showing(mut self, month: Month) -> Self {
        self.showing = Some(month);
        self
    }

    /// Switched off (`disabled`): it shows its value and takes no press.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The popover it stands in begins with it when a key opens that.
    pub(crate) fn first(mut self) -> Self {
        self.first = true;
        self
    }

    /// Shown as after `outs` presses on its head, with one end taken and the mouse over a day
    /// (catalogues, reference frames).
    #[doc(hidden)] // For the sheets of the kit; no semver promise.
    pub fn still(mut self, outs: u8, from: Option<Date>, over: Option<Date>) -> Self
    where
        M: 'a,
    {
        let mut kept = self.begin();
        kept.level = match outs {
            0 => kept.level,
            1 => Level::Months,
            _ => Level::Years,
        };
        (kept.from, kept.over) = (from, over);
        self.still = Some(kept);
        self
    }

    fn may(&self, day: Date) -> bool {
        !self.disabled
            && self.range.contains(&day)
            && self.allowed.as_ref().is_none_or(|allowed| allowed(day))
    }

    /// Whether any day from `first` to `last` is within the calendar.
    fn reaches(&self, first: Date, last: Date) -> bool {
        !self.disabled && last >= *self.range.start() && first <= *self.range.end()
    }

    /// The least detailed page a value is taken from.
    fn floor(&self) -> Level {
        match self.picks {
            Picks::Month(_) => Level::Months,
            _ => Level::Days,
        }
    }
}

/// What a page shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Level {
    Days,
    Months,
    Years,
}

/// Where the calendar is turned to.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Kept {
    month: Month,
    level: Level,
    /// The first end of a span, until there is another.
    from: Option<Date>,
    /// The day under the mouse, while a span or a week follows it.
    over: Option<Date>,
    /// The day the keys stand at, once they have walked.
    at: Option<Date>,
    /// The value it was turned to last.
    value: Option<(Date, Date)>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Act {
    /// So many months on, or back.
    Turn(i32),
    /// From days to months, from months to years.
    Out,
    Month(Month),
    Day(Date),
    Over(Option<Date>),
    /// An arrow or another key of a page, with Shift or without.
    Walk(Named, bool),
    /// Enter.
    Take,
}

/// One of a page: a day, a month, a year.
struct Cell {
    words: String,
    /// Its name for a reader where the words are not enough.
    name: Option<String>,
    chosen: bool,
    now: bool,
    press: Option<Act>,
}

impl Cell {
    fn view<'a>(self, width: Option<f32>) -> Element<'a, Act> {
        let mut cell: Word<'a, Act> = word(self.words).on_press_maybe(self.press);
        cell = if self.chosen {
            cell.variant(Variant::Primary)
        } else {
            cell.bare()
        };
        if self.now {
            cell = cell.strong();
        }
        cell = match width {
            // The names of the months are long, and there are three in a row.
            Some(_) => cell.kind(BUTTON.with_pad(scale::SPACE_0_5)),
            None => cell.square(BUTTON.live().height),
        };
        if let Some(name) = self.name {
            cell = cell.name(name);
        }
        // Today has a thin frame: it is seen beside the chosen day and on it is not needed.
        let ring = (self.now && !self.chosen).then(|| match self.press {
            Some(_) => theme::text_faint(),
            None => crate::light::faded(theme::text_faint()),
        });
        let cell = container(cell).style(move |_| container::Style {
            border: iced::Border {
                color: ring.unwrap_or(iced::Color::TRANSPARENT),
                width: if ring.is_some() { 1.0 } else { 0.0 },
                radius: BUTTON.live_r().into(),
            },
            ..container::Style::default()
        });
        match width {
            Some(width) => container(cell).center_x(width).into(),
            None => cell.into(),
        }
    }
}

impl<'a, M: 'a> Calendar<'a, M> {
    /// The width of a page.
    fn width(&self) -> f32 {
        DAY_W * if self.weeks { 8.0 } else { 7.0 }
    }

    /// A page of `month`; `back` and `on` — it has the arrow at that end.
    fn page(&self, kept: &Kept, month: Month, back: bool, on: bool) -> Element<'a, Act> {
        let decade = month.year() - (month.year() - 1) % YEARS;
        let years = |year: i32| Month::new(year.clamp(1, 9999), month.month()).unwrap_or(month);
        let (title, step, first, last) = match kept.level {
            Level::Days => (
                self.words.month_of_year(month),
                1,
                month.first(),
                month.last(),
            ),
            Level::Months => {
                let (first, last) = year_of(month);
                (month.year().to_string(), 12, first, last)
            }
            Level::Years => {
                let end = decade + YEARS - 1;
                (
                    format!("{decade}\u{2013}{end}"),
                    12 * YEARS,
                    year_of(years(decade)).0,
                    year_of(years(end)).1,
                )
            }
        };
        let arrow = |icon: Icon, name: &'a str, by: i32, there: bool| -> Element<'a, Act> {
            key(icon)
                .name(name)
                .on_press_maybe(there.then_some(Act::Turn(by)))
                .into()
        };
        let none = || -> Element<'a, Act> { space().width(BUTTON.live().height).into() };
        let [back_name, on_name] = &self.words.arrows;
        let title: Element<'a, Act> = if kept.level == Level::Years {
            crate::text::label(title, crate::standard::text(scale::TEXT_SM))
                .strong()
                .color(theme::text())
                .into()
        } else {
            word(title)
                .bare()
                .strong()
                .on_press_maybe((!self.disabled).then_some(Act::Out))
                .into()
        };
        let head = row![
            if back {
                let there = first > *self.range.start() && !self.disabled;
                arrow(Icon::CHEVRON_LEFT, back_name, -step, there)
            } else {
                none()
            },
            container(title).center_x(Length::Fill),
            if on {
                let there = last < *self.range.end() && !self.disabled;
                arrow(Icon::CHEVRON_RIGHT, on_name, step, there)
            } else {
                none()
            },
        ]
        .align_y(Alignment::Center);
        let body = match kept.level {
            Level::Days => self.days(kept, month),
            Level::Months => self.grid((1..=12).map(|number| {
                let here = Month::new(month.year(), number).unwrap_or(month);
                self.of_months(
                    self.words.month(here).to_owned(),
                    here,
                    here.first(),
                    here.last(),
                )
            })),
            Level::Years => self.grid((decade..decade + YEARS).map(|year| {
                let here = years(year);
                let (first, last) = year_of(here);
                self.of_months(year.to_string(), here, first, last)
            })),
        };
        column![head, focus::unstopped(body)]
            .spacing(scale::SPACE_2)
            .width(self.width())
            .into()
    }

    /// A month or a year, from `first` to `last`: a press goes to `to`.
    fn of_months(&self, words: String, to: Month, first: Date, last: Date) -> Cell {
        let within = |day: Date| first <= day && day <= last;
        Cell {
            words,
            name: None,
            chosen: self.value.is_some_and(|(day, _)| within(day)),
            now: self.today.is_some_and(within),
            press: self.reaches(first, last).then_some(Act::Month(to)),
        }
    }

    /// Months or years in the room of the days.
    fn grid(&self, cells: impl Iterator<Item = Cell>) -> Element<'a, Act> {
        let width = self.third();
        let mut cells = cells.map(|cell| cell.view(Some(width)));
        let mut rows = Column::new();
        loop {
            let line: Vec<_> = cells.by_ref().take(ACROSS as usize).collect();
            if line.is_empty() {
                break;
            }
            rows = rows.push(
                container(Row::with_children(line).spacing(THIRD_GAP)).center_y(Length::Fill),
            );
        }
        rows.height(Self::body_h()).into()
    }

    /// The day the keys stand at: where they have walked, or the value, or today, or the first of the
    /// page.
    fn stands(&self, kept: &Kept) -> Date {
        let (first, last) = self.shown(kept);
        [kept.at, self.value.map(|(from, _)| from), self.today]
            .into_iter()
            .flatten()
            .find(|day| first <= *day && *day <= last)
            .unwrap_or(first)
            .clamp(*self.range.start(), *self.range.end())
    }

    /// The first and the last day of the pages that are seen.
    fn shown(&self, kept: &Kept) -> (Date, Date) {
        match kept.level {
            Level::Days => {
                let last = kept.month.plus(self.months - 1);
                (kept.month.first(), last.last())
            }
            Level::Months => year_of(kept.month),
            Level::Years => {
                let first = kept.month.year() - (kept.month.year() - 1) % YEARS;
                let year =
                    |year: i32| year_of(Month::new(year.clamp(1, 9999), 1).unwrap_or(kept.month));
                (year(first).0, year(first + YEARS - 1).1)
            }
        }
    }

    /// Where the key `named` leads from `day`.
    fn walked(&self, kept: &Kept, day: Date, named: Named, shift: bool) -> Date {
        // A step across, a step down and a page, in months where a page is not of days.
        let (one, line, page) = match kept.level {
            Level::Days => (0, 0, if shift { 12 } else { 1 }),
            Level::Months => (1, ACROSS, 12),
            Level::Years => (12, 12 * ACROSS, 12 * YEARS),
        };
        let days = kept.level == Level::Days;
        let step = |days_on: i32, months: i32| {
            if days {
                day.plus_days(days_on)
            } else {
                day.plus_months(months)
            }
        };
        let (first, last) = self.shown(kept);
        let of_week = (day.weekday().index() + 7 - self.starts()) % 7;
        let to = match named {
            Named::ArrowLeft => step(-1, -one),
            Named::ArrowRight => step(1, one),
            Named::ArrowUp => step(-7, -line),
            Named::ArrowDown => step(7, line),
            Named::PageUp => day.plus_months(-page),
            Named::PageDown => day.plus_months(page),
            Named::Home if days => day.plus_days(-(of_week as i32)),
            Named::End if days => day.plus_days(6 - of_week as i32),
            Named::Home => first,
            Named::End => last,
            _ => day,
        };
        to.clamp(*self.range.start(), *self.range.end())
    }

    /// Where the cell of `day` is on the pages, for the ring of the keys.
    fn cell(&self, kept: &Kept, day: Date) -> Rectangle {
        let height = BUTTON.live().height;
        let top = height + scale::SPACE_2;
        let apart = day.month().since(kept.month);
        if kept.level == Level::Days {
            let first = day.month().first();
            let before = (first.weekday().index() + 7 - self.starts()) % 7;
            let at = before + usize::from(day.day()) - 1;
            let across = (at % 7) as f32 + if self.weeks { 1.0 } else { 0.0 };
            let page = apart as f32 * (self.width() + PAGE_GAP);
            return Rectangle {
                x: page + across * DAY_W + (DAY_W - height) / 2.0,
                y: top + (at / 7 + 1) as f32 * (height + WEEK_GAP),
                width: height,
                height,
            };
        }
        let at = match kept.level {
            Level::Years => (day.year() - 1) % YEARS,
            _ => i32::from(day.month().month()) - 1,
        };
        let width = self.third();
        let line = Self::body_h() / (YEARS / ACROSS) as f32;
        Rectangle {
            x: (self.whole() - self.width()) / 2.0 + (at % ACROSS) as f32 * (width + THIRD_GAP),
            y: top + (at / ACROSS) as f32 * line + (line - height) / 2.0,
            width,
            height,
        }
    }

    /// The number of the day a row of days starts with; a week that is taken whole is one row.
    fn starts(&self) -> usize {
        match self.picks {
            Picks::Week(_) => 0,
            _ => self.words.first.index(),
        }
    }

    /// The width of all the pages of days.
    fn whole(&self) -> f32 {
        self.width() * self.months as f32 + PAGE_GAP * (self.months - 1) as f32
    }

    /// The width of a month or a year on its page.
    fn third(&self) -> f32 {
        (self.width() - THIRD_GAP * (ACROSS - 1) as f32) / ACROSS as f32
    }

    /// The height of the days with their names.
    fn body_h() -> f32 {
        (WEEKS + 1) as f32 * (BUTTON.live().height + WEEK_GAP) - WEEK_GAP
    }

    /// The days that are marked: the value, or the span and the week that follow the mouse.
    fn marked(&self, kept: &Kept) -> Option<(Date, Date)> {
        let Some(from) = kept.from else {
            return self.value;
        };
        let over = kept.over.unwrap_or(from);
        Some((from.min(over), from.max(over)))
    }

    fn days(&self, kept: &Kept, month: Month) -> Element<'a, Act> {
        let height = BUTTON.live().height;
        let quiet = |words: String| -> Element<'a, Act> {
            container(
                crate::text::label(words, crate::standard::text(scale::TEXT_XS))
                    .color(theme::text_dim()),
            )
            .center(Length::Fixed(DAY_W))
            .height(height)
            .into()
        };
        let lead = |words: Option<String>| -> Option<Element<'a, Act>> {
            self.weeks.then(|| quiet(words.unwrap_or_default()))
        };
        let start = self.starts();
        let names = (0..7).map(|at| quiet(self.words.weekdays[(start + at) % 7].to_string()));
        let mut rows = Column::new()
            .spacing(WEEK_GAP)
            .push(Row::new().push(lead(None)).extend(names));
        let first = month.first();
        let before = (first.weekday().index() + 7 - start) % 7;
        let top = first.plus_days(-(before as i32));
        let marked = self.marked(kept);
        let hovered = match (&self.picks, kept.over) {
            (Picks::Week(_), Some(over)) => {
                let first = over.week().first();
                Some((first, first.plus_days(6)))
            }
            _ => None,
        };
        for week in 0..WEEKS {
            let monday = top.plus_days(week * 7);
            let days = (0..7).map(|at| monday.plus_days(at));
            if monday > month.last() {
                rows = rows.push(space().height(height));
                continue;
            }
            // The number belongs to the Thursday of the row, whatever day the row starts with.
            let number = days
                .clone()
                .find(|day| day.weekday() == crate::date::Weekday::Thursday)
                .map(|day| day.week().week().to_string());
            let mut line = Row::new().push(lead(number));
            for (at, day) in days.enumerate() {
                line = line.push(if day.month() == month {
                    self.day(day, at, marked, hovered)
                } else {
                    space().width(DAY_W).height(height).into()
                });
            }
            rows = rows.push(line);
        }
        rows.into()
    }

    fn day(
        &self,
        day: Date,
        at: usize,
        marked: Option<(Date, Date)>,
        hovered: Option<(Date, Date)>,
    ) -> Element<'a, Act> {
        let within = |span: Option<(Date, Date)>| {
            span.is_some_and(|(from, to)| from <= day && day <= to && from != to)
        };
        let chosen = marked.is_some_and(|(from, to)| day == from || day == to);
        let cell = Cell {
            words: day.day().to_string(),
            name: Some(self.words.date(day)),
            chosen,
            now: self.today == Some(day),
            press: self.may(day).then_some(Act::Day(day)),
        }
        .view(None);
        let cell = container(cell).center_x(DAY_W);
        // The band of a span is that of a chosen row: under its days from edge to edge, round where it
        // ends.
        let cell: Element<'a, Act> = if within(marked) || within(hovered) {
            let r = BUTTON.live_r();
            let (from, to) = marked
                .filter(|_| within(marked))
                .or(hovered)
                .unwrap_or((day, day));
            let starts = day == from || at == 0 || day.day() == 1;
            let ends = day == to || at == 6 || day == day.month().last();
            let border =
                iced::border::left(if starts { r } else { 0.0 }).right(if ends { r } else { 0.0 });
            let fill = theme::selection();
            let pad = (DAY_W - BUTTON.live().height) / 2.0;
            let inset = Padding::ZERO
                .left(if starts { pad } else { 0.0 })
                .right(if ends { pad } else { 0.0 });
            let ground = container(space().width(Length::Fill).height(BUTTON.live().height)).style(
                move |_| container::Style {
                    background: Some(fill.into()),
                    border: iced::Border {
                        radius: border,
                        ..iced::Border::default()
                    },
                    ..container::Style::default()
                },
            );
            iced::widget::stack![cell]
                .push_under(container(ground).padding(inset))
                .into()
        } else {
            cell.into()
        };
        match self.picks {
            Picks::Days(_) | Picks::Week(_) if !self.disabled => {
                mouse_area(cell).on_enter(Act::Over(Some(day))).into()
            }
            _ => cell,
        }
    }
}

/// The first and the last day of the year of `month`.
fn year_of(month: Month) -> (Date, Date) {
    let end = |number| Month::new(month.year(), number).unwrap_or(month);
    (end(1).first(), end(12).last())
}

impl<'a, M: 'a> Stateful<'a, M> for Calendar<'a, M> {
    type State = Kept;
    type Event = Act;

    fn begin(&self) -> Kept {
        if let Some(still) = self.still {
            return still;
        }
        let (min, max) = (self.range.start().month(), self.range.end().month());
        let month = self
            .value
            .map(|(from, _)| from.month())
            .or(self.showing)
            .or(self.today.map(Date::month))
            // With nothing to go by, the end of the calendar that is set.
            .unwrap_or(if min.year() > 1 { min } else { max });
        Kept {
            month: month.clamp(min, max),
            level: self.floor(),
            from: None,
            over: None,
            at: None,
            value: self.value,
        }
    }

    fn renew(&self, kept: &mut Kept) {
        // Another value than it was turned to: its page is shown, if it is not on one already.
        if self.value != kept.value {
            kept.value = self.value;
            (kept.from, kept.at) = (None, None);
            let last = kept.month.plus(self.months - 1);
            if let Some((from, _)) = self.value
                && !(kept.month..=last).contains(&from.month())
            {
                kept.month = from.month();
            }
        }
    }

    fn view(&self, kept: &Kept) -> Element<'a, Act> {
        let pages = if kept.level == Level::Days {
            self.months
        } else {
            1
        };
        let view = Row::with_children(
            (0..pages).map(|at| self.page(kept, kept.month.plus(at), at == 0, at == pages - 1)),
        )
        .spacing(PAGE_GAP);
        // The room of all its pages while it shows the months of one year.
        let view = container(view).center_x(self.whole());
        let view: Element<'a, Act> = match self.picks {
            Picks::Week(_) if kept.over.is_some() => {
                mouse_area(view).on_exit(Act::Over(None)).into()
            }
            _ => view.into(),
        };
        let ring = Ring::At(self.cell(kept, self.stands(kept)));
        let view = focus::stop(view, Some(ring), BUTTON.live_r())
            .first(self.first)
            .disabled(self.disabled)
            .on_key(|key, modifiers| {
                let (Key::Named(named), false) = (key, modifiers.command() || modifiers.alt())
                else {
                    return None;
                };
                match named {
                    Named::Enter | Named::Space => Some(Act::Take),
                    Named::ArrowLeft
                    | Named::ArrowRight
                    | Named::ArrowUp
                    | Named::ArrowDown
                    | Named::PageUp
                    | Named::PageDown
                    | Named::Home
                    | Named::End => Some(Act::Walk(*named, modifiers.shift())),
                    _ => None,
                }
            });
        meant(
            view,
            Meaning::new(Role::Group, self.words.month_of_year(kept.month)),
        )
    }

    fn update(&self, kept: &mut Kept, act: Act, shell: &mut Shell<'_, M>) {
        match act {
            Act::Turn(by) => {
                let (min, max) = (self.range.start().month(), self.range.end().month());
                kept.month = kept.month.plus(by).clamp(min, max);
                kept.at = None;
            }
            Act::Out => {
                kept.level = match kept.level {
                    Level::Days => Level::Months,
                    Level::Months | Level::Years => Level::Years,
                };
            }
            Act::Month(month) => match (&self.picks, kept.level) {
                (Picks::Month(say), Level::Months) => {
                    kept.month = month;
                    shell.publish(say(month));
                }
                (_, level) => {
                    let (min, max) = (self.range.start().month(), self.range.end().month());
                    kept.month = month.clamp(min, max);
                    kept.level = if level == Level::Years {
                        Level::Months
                    } else {
                        Level::Days
                    };
                }
            },
            Act::Over(day) => kept.over = day,
            Act::Walk(named, shift) => {
                let day = self.walked(kept, self.stands(kept), named, shift);
                kept.at = Some(day);
                if kept.from.is_some() {
                    kept.over = Some(day);
                }
                let last = self.shown(kept).1.month();
                if kept.level != Level::Days || day.month() < kept.month {
                    kept.month = day.month();
                } else if day.month() > last {
                    kept.month = day.month().plus(1 - self.months);
                }
            }
            Act::Take => {
                let day = self.stands(kept);
                let (month, (first, last)) = (day.month(), year_of(day.month()));
                let act = match kept.level {
                    Level::Days => self.may(day).then_some(Act::Day(day)),
                    Level::Months => {
                        (self.reaches(month.first(), month.last())).then_some(Act::Month(month))
                    }
                    Level::Years => self.reaches(first, last).then_some(Act::Month(month)),
                };
                if let Some(act) = act {
                    self.update(kept, act, shell);
                    kept.at = Some(day);
                }
            }
            Act::Day(day) => match &self.picks {
                Picks::Day(say) => shell.publish(say(day)),
                Picks::Week(say) => shell.publish(say(day.week())),
                Picks::Days(say) => match kept.from.take() {
                    Some(from) => shell.publish(say(from.min(day), from.max(day))),
                    None => {
                        kept.from = Some(day);
                        kept.over = Some(day);
                    }
                },
                Picks::Month(_) => {}
            },
        }
    }
}

impl<'a, M: 'a> From<Calendar<'a, M>> for Element<'a, M> {
    fn from(part: Calendar<'a, M>) -> Self {
        stateful(part)
    }
}

#[cfg(test)]
mod tests {
    use iced::{Point, Size};

    use super::*;
    use crate::testing::touch::{Step, key, key_with, live, moved, press, release};

    static WORDS: Words = Words::ENGLISH;
    const ROOM: Size = Size::new(480.0, 240.0);
    const BACK: Point = Point::new(12.0, 12.0);
    const ON: Point = Point::new(184.0, 12.0);
    const TITLE: Point = Point::new(98.0, 12.0);

    fn date(words: &str) -> Date {
        words.parse().expect("a date")
    }

    /// The middle of the day in the column `across` and the row `down` of a page.
    fn at(across: f32, down: f32) -> Point {
        Point::new((across + 0.5) * DAY_W, 72.0 + down * 28.0)
    }

    fn click(at: Point) -> [Step; 3] {
        [moved(at), press(at), release(at)]
    }

    fn clicks(at: &[Point]) -> Vec<Step> {
        at.iter().flat_map(|at| click(*at)).collect()
    }

    type Span = Option<(Date, Date)>;

    /// What a calendar says to `steps`, its application taking each value.
    fn says(
        value: Span,
        view: impl Fn(Span) -> Calendar<'static, (Date, Date)>,
        steps: &[Step],
    ) -> Vec<(Date, Date)> {
        let mut value = value;
        live(
            &mut value,
            |value| view(*value).into(),
            |value, said| *value = Some(*said),
            ROOM,
            steps,
        )
    }

    fn of_day(value: Span) -> Calendar<'static, (Date, Date)> {
        calendar(&WORDS, value.map(|(day, _)| day), |day| (day, day)).today(date("2026-12-17"))
    }

    fn one(words: &str) -> (Date, Date) {
        (date(words), date(words))
    }

    /// The keys, one letter each: Tab, Enter, Space, the arrows `<>^v`, Page Up and Page Down as `ud`,
    /// with Shift as `UD`, Home and End as `he`.
    fn keys(line: &str) -> Vec<Step> {
        use iced::keyboard::Modifiers;
        let away = Point::new(470.0, 235.0);
        let one = |letter| match letter {
            'T' => key(away, Named::Tab),
            'E' => key(away, Named::Enter),
            'S' => key(away, Named::Space),
            '<' => key(away, Named::ArrowLeft),
            '>' => key(away, Named::ArrowRight),
            '^' => key(away, Named::ArrowUp),
            'v' => key(away, Named::ArrowDown),
            'u' => key(away, Named::PageUp),
            'd' => key(away, Named::PageDown),
            'U' => key_with(away, Named::PageUp, Modifiers::SHIFT),
            'D' => key_with(away, Named::PageDown, Modifiers::SHIFT),
            'h' => key(away, Named::Home),
            _ => key(away, Named::End),
        };
        line.chars().map(one).collect()
    }

    /// What it says to keys in a window that has the keyboard: the arrow back, the name, the arrow on
    /// and the days are its four stops.
    fn typed(
        value: Span,
        view: impl Fn(Span) -> Calendar<'static, (Date, Date)>,
        line: &str,
    ) -> Vec<(Date, Date)> {
        let mut value = value;
        live(
            &mut value,
            |value| focus::keyboard(view(*value)),
            |value, said| *value = Some(*said),
            ROOM,
            &keys(&format!("TTTT{line}")),
        )
    }

    /// The arrows walk from today or from the value, over the end of a month too; Enter takes the day.
    #[test]
    fn the_keys_walk_the_days() {
        let of = |line: &str| typed(None, of_day, line);
        assert_eq!(of("E"), [one("2026-12-17")]);
        assert_eq!(of(">S"), [one("2026-12-18")]);
        assert_eq!(of("vvEvE"), [one("2026-12-31"), one("2027-01-07")]);
        assert_eq!(of("^<E"), [one("2026-12-09")]);
        assert_eq!(of("hEeE"), [one("2026-12-14"), one("2026-12-20")]);
        assert_eq!(of("uEDE"), [one("2026-11-17"), one("2027-11-17")]);
        assert_eq!(of("UE"), [one("2025-12-17")]);
        let short = |value: Span| {
            of_day(value)
                .between(date("2026-12-03")..=date("2026-12-20"))
                .allowed(|day| day.day() != 16)
        };
        assert_eq!(
            typed(None, short, "<EvE"),
            [one("2026-12-20")],
            "a day that may not be taken is walked over, and there is none past the end"
        );
        let off = |value: Span| of_day(value).disabled(true);
        assert_eq!(typed(None, off, "E"), []);
    }

    /// The name leads out by a key too, and Enter comes back down to a day.
    #[test]
    fn the_keys_walk_the_months_and_the_years() {
        // Over the years the name is no key any more: the page is the third stop.
        let far = keys("TTEETTT>EvE^E");
        let mut value = None;
        let said = live(
            &mut value,
            |value| focus::keyboard(of_day(*value)),
            |value, said| *value = Some(*said),
            ROOM,
            &far,
        );
        // 2026, a year on, three months on, a week back.
        assert_eq!(said, [one("2028-03-10")]);
    }

    /// The ring stands on the cell of its day, on every page.
    #[test]
    fn the_ring_is_on_its_cell() {
        let cell_of = |view: Calendar<'static, (Date, Date)>, name: &str| -> Rectangle {
            let parts = crate::testing::parts(Element::from(view), ROOM);
            let part = parts.iter().find(|part| part.meaning.name == name);
            part.expect("a cell of that name").bounds
        };
        let near = |a: Rectangle, b: Rectangle, what: &str| {
            let far = [a.x - b.x, a.y - b.y, a.width - b.width, a.height - b.height];
            assert!(far.iter().all(|far| far.abs() < 0.6), "{what}: {a:?} {b:?}");
        };
        let days = ["2026-12-01", "2026-12-17", "2026-12-31", "2027-01-01"].map(date);
        for weeks in [false, true] {
            let view = || {
                range(&WORDS, None, |from, to| (from, to))
                    .months(2)
                    .showing(days[0].month())
                    .weeks(weeks)
            };
            let kept = view().begin();
            for day in days {
                let cell = cell_of(view(), &WORDS.date(day));
                near(view().cell(&kept, day), cell, &day.to_string());
            }
        }
        let of_month = || month(&WORDS, None, |month| (month.first(), month.last()));
        let kept = of_month().showing(days[0].month()).begin();
        for number in [1, 3, 8, 12] {
            let month = Month::new(2026, number).expect("a month");
            let name = WORDS.month(month);
            let view = of_month().showing(days[0].month());
            let cell = cell_of(view, name);
            let ring = of_month().cell(&kept, month.first());
            let middle = Rectangle {
                x: ring.center_x() - cell.width / 2.0,
                width: cell.width,
                ..ring
            };
            near(middle, cell, name);
            assert!(ring.width >= cell.width);
        }
    }

    /// The days stand under their weekdays, whatever day the week starts with.
    #[test]
    fn a_press_takes_the_day_under_it() {
        // 1 December 2026 is a Tuesday.
        assert_eq!(
            says(None, of_day, &clicks(&[at(1.0, 0.0), at(3.0, 4.0)])),
            [one("2026-12-01"), one("2026-12-31")]
        );
        static SUNDAY: Words = Words {
            first: crate::date::Weekday::Sunday,
            ..Words::ENGLISH
        };
        let view = |_| calendar(&SUNDAY, date("2026-12-24"), |day| (day, day));
        assert_eq!(
            says(None, view, &clicks(&[at(2.0, 0.0)])),
            [one("2026-12-01")]
        );
        assert_eq!(
            says(None, of_day, &clicks(&[at(0.0, 0.0)])),
            [],
            "a day of November"
        );
    }

    /// The arrows turn the pages, and a value that comes from elsewhere turns to its own.
    #[test]
    fn pages_are_turned() {
        let steps = clicks(&[ON, at(4.0, 0.0), BACK, BACK, at(6.0, 0.0)]);
        // 1 January 2027 is a Friday, 1 November 2026 a Sunday.
        assert_eq!(
            says(None, of_day, &steps),
            [one("2027-01-01"), one("2026-11-01")]
        );
        let mut kept = of_day(None).begin();
        assert_eq!(kept.month, date("2026-12-01").month());
        of_day(Some(one("2030-05-05"))).renew(&mut kept);
        assert_eq!(kept.month, date("2030-05-01").month());
    }

    /// From the days to the months, on to the years, and back down to a day far away.
    #[test]
    fn the_title_leads_far_away() {
        // The years are 2017 to 2028 in rows of three; the months stand as tall as the days.
        let cell = |across: f32, down: f32| Point::new(33.0 + across * 66.0, 55.0 + down * 46.0);
        let steps = clicks(&[TITLE, TITLE, cell(1.0, 0.0), cell(2.0, 0.0), at(3.0, 0.0)]);
        // March 2018; the 1st was a Thursday.
        assert_eq!(says(None, of_day, &steps), [one("2018-03-01")]);
        let of_month = |value: Span| {
            month(&WORDS, value.map(|(day, _)| day.month()), |month| {
                (month.first(), month.last())
            })
            .today(date("2026-12-17"))
        };
        assert_eq!(
            says(None, of_month, &clicks(&[ON, cell(1.0, 0.0)])),
            [(date("2027-02-01"), date("2027-02-28"))]
        );
    }

    /// A day outside the ends or one that is not allowed takes no press, and there are no pages past
    /// the ends.
    #[test]
    fn days_that_may_not_be_taken_are_silent() {
        let view = |value: Span| {
            of_day(value)
                .between(date("2026-12-03")..=date("2026-12-20"))
                .allowed(|day| day.day() != 4)
        };
        let steps = clicks(&[
            at(1.0, 0.0),
            at(4.0, 0.0),
            BACK,
            ON,
            at(0.0, 3.0),
            at(3.0, 0.0),
        ]);
        assert_eq!(says(None, view, &steps), [one("2026-12-03")]);
        let off = |value: Span| of_day(value).disabled(true);
        assert_eq!(says(None, off, &clicks(&[at(3.0, 0.0), ON])), []);
    }

    /// A span is taken with two presses, in any order, over two pages too; a week with one.
    #[test]
    fn a_span_takes_two_presses_and_a_week_one() {
        let stay = |value: Span| range(&WORDS, value, |from, to| (from, to)).months(2);
        let begins = |value: Span| stay(value).showing(date("2026-12-01").month());
        let next = Point::new(at(4.0, 0.0).x + 7.0 * DAY_W + PAGE_GAP, at(4.0, 0.0).y);
        assert_eq!(
            says(None, begins, &clicks(&[next, at(3.0, 4.0)])),
            [(date("2026-12-31"), date("2027-01-01"))]
        );
        let of_week = |value: Span| {
            week(&WORDS, value.map(|(day, _)| day.week()), |week| {
                (week.first(), week.first().plus_days(6))
            })
            .today(date("2026-12-17"))
        };
        assert_eq!(
            says(None, of_week, &clicks(&[at(3.0, 1.0)])),
            [(date("2026-12-07"), date("2026-12-13"))]
        );
    }
}
