//! Editing a number of the table from the plate of the inspector, as in the style pane of DevTools:
//! a click on a part pins its plate, a click on a number there lets it be typed over, Enter writes
//! it and Esc writes nothing.
//!
//! The kit reads and writes no file: the application gives it the table with [`edit_with`]. Without
//! one the inspector only shows, and clicks go to the window as before.

use std::cell::{Cell, RefCell};

use iced::keyboard::{self, key::Named};
use iced::{Color, Point, Rectangle, Size};

use super::{Found, Report, Spec, Walk};
use crate::scheme as look;
use crate::standard::{self, Radius};

/// The table of numbers behind the parts, as the application keeps it.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct Numbers {
    /// The number a token holds; `None` when the table has no such token. A reference is followed
    /// to the token that holds the number: `kinds.button.rounded` → `radius.sm`.
    pub read: fn(&str) -> Option<Number>,
    /// Writes a number typed by the person into the token [`Number::token`]. An error is shown in
    /// the plate, and the table stays as it was.
    pub write: fn(&str, &str) -> Result<(), String>,
}

impl Numbers {
    /// The table read by `read` and written by `write`.
    pub const fn new(
        read: fn(&str) -> Option<Number>,
        write: fn(&str, &str) -> Result<(), String>,
    ) -> Self {
        Self { read, write }
    }
}

/// A number of the table.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Number {
    /// The token that holds it: `radius.sm`.
    pub token: String,
    /// The number as it is typed: `4`.
    pub value: String,
}

impl Number {
    /// The number `value` that the token `token` holds.
    pub const fn new(token: String, value: String) -> Self {
        Self { token, value }
    }
}

/// A number of the pinned part that can be typed over.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Row {
    /// What it is on the part: `height`.
    pub label: &'static str,
    /// The token that holds it.
    pub token: String,
    /// The number, or what has been typed instead of it so far.
    pub value: String,
    /// How many parts on screen take this number. Only parts that describe themselves are counted,
    /// so there may be more.
    pub parts: usize,
}

/// A number being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Typing {
    row: usize,
    text: String,
    /// The old number is still there, chosen whole: the first letter replaces it.
    whole: bool,
    /// Why the last Enter wrote nothing.
    wrong: Option<String>,
}

/// The part whose plate stays.
struct Pin {
    who: Who,
    bounds: Rectangle,
    rows: Vec<Row>,
    /// The look the numbers were read in: another one means the table may have changed.
    epoch: u64,
}

/// What a part is recognised by in the next frame: its box may move when its number changes.
#[derive(PartialEq)]
struct Who {
    role: Option<crate::meaning::Role>,
    name: String,
    part: &'static str,
    measure: Option<&'static str>,
}

impl Who {
    fn of(part: &Found) -> Self {
        let spec = part.spec.as_ref();
        Self {
            role: part.meaning.as_ref().map(|meaning| meaning.role),
            name: part
                .meaning
                .as_ref()
                .map(|meaning| meaning.name.clone())
                .unwrap_or_default(),
            part: spec.map_or("", |spec| spec.part),
            measure: spec.and_then(|spec| spec.measure),
        }
    }
}

thread_local! {
    static NUMBERS: Cell<Option<Numbers>> = const { Cell::new(None) };
    static PIN: RefCell<Option<Pin>> = const { RefCell::new(None) };
    static TYPING: RefCell<Option<Typing>> = const { RefCell::new(None) };
    // The press was the inspector's: its release is too.
    static HELD: Cell<bool> = const { Cell::new(false) };
}

/// Lets the inspector of this window thread change the numbers of `numbers`. While the inspector is
/// on, clicks then choose parts and do not reach the window.
pub fn edit_with(numbers: Numbers) {
    NUMBERS.set(Some(numbers));
}

/// The application gave a table: clicks are the inspector's.
pub(super) fn ready() -> bool {
    NUMBERS.get().is_some()
}

/// Forgets the pinned part and what was being typed.
pub(super) fn clear() {
    PIN.with(|pin| *pin.borrow_mut() = None);
    TYPING.with(|typing| *typing.borrow_mut() = None);
}

pub(super) fn pinned() -> bool {
    PIN.with(|pin| pin.borrow().is_some())
}

/// The tokens behind the numbers of a part, with the word for each on the plate.
fn tokens(spec: &Spec) -> Vec<(&'static str, String)> {
    let mut found = Vec::new();
    if let Some(measure) = spec.measure {
        let kind = measure.to_lowercase().replace('_', "-");
        found.push(("height", format!("kinds.{kind}.h")));
    }
    let role = [
        (Radius::Mark, "mark"),
        (Radius::Control, "control"),
        (Radius::Tray, "tray"),
        (Radius::Panel, "panel"),
        (Radius::Dialog, "dialog"),
    ]
    .into_iter()
    .find(|(role, _)| Some(role.live()) == spec.radius);
    if let Some((_, role)) = role {
        found.push(("radius", format!("radius-roles.{role}")));
    }
    found.extend(
        spec.tokens
            .iter()
            .map(|(label, token)| (*label, (*token).to_owned())),
    );
    found
}

/// The rows of `part`, with how many parts of the walk take each number.
fn rows(part: &Found, walk: &Walk) -> Vec<Row> {
    let (Some(numbers), Some(spec)) = (NUMBERS.get(), part.spec.as_ref()) else {
        return Vec::new();
    };
    // Every token is asked for once: a window has hundreds of parts and a few dozen tokens.
    let mut known: Vec<(String, Option<Number>)> = Vec::new();
    let mut number = |token: String| -> Option<Number> {
        if let Some((_, number)) = known.iter().find(|(asked, _)| *asked == token) {
            return number.clone();
        }
        let number = (numbers.read)(&token);
        known.push((token, number.clone()));
        number
    };
    let mut rows: Vec<Row> = Vec::new();
    for (label, token) in tokens(spec) {
        if let Some(Number { token, value }) = number(token) {
            rows.push(Row {
                label,
                token,
                value,
                parts: 0,
            });
        }
    }
    let seen = walk.parts.iter().filter(|part| part.visible.is_some());
    for spec in seen.filter_map(|part| part.spec.as_ref()) {
        let mut taken: Vec<String> = tokens(spec)
            .into_iter()
            .filter_map(|(_, token)| number(token).map(|number| number.token))
            .collect();
        taken.sort();
        taken.dedup();
        for row in rows.iter_mut().filter(|row| taken.contains(&row.token)) {
            row.parts += 1;
        }
    }
    rows
}

/// Pins the part under `at`, or lets the pinned one go over nothing.
pub(super) fn pin(walk: &Walk, at: Point) {
    TYPING.with(|typing| *typing.borrow_mut() = None);
    let found = walk.at(at).map(|part| Pin {
        who: Who::of(part),
        bounds: part.bounds,
        rows: rows(part, walk),
        epoch: look::epoch(),
    });
    PIN.with(|pin| *pin.borrow_mut() = found);
}

/// The report of the pinned part as it is in this walk; it is let go when it is no longer there.
pub(super) fn follow(walk: &Walk) -> Option<Report> {
    let report = PIN.with(|pin| {
        let mut pin = pin.borrow_mut();
        let pin = pin.as_mut()?;
        let far = |part: &Found| {
            let (dx, dy) = (part.bounds.x - pin.bounds.x, part.bounds.y - pin.bounds.y);
            dx * dx + dy * dy
        };
        let part = walk
            .parts
            .iter()
            .filter(|part| part.visible.is_some() && Who::of(part) == pin.who)
            .min_by(|a, b| far(a).total_cmp(&far(b)))?;
        pin.bounds = part.bounds;
        if pin.epoch != look::epoch() {
            pin.epoch = look::epoch();
            pin.rows = rows(part, walk);
        }
        let mut report = super::report(part);
        report.pinned = true;
        report.rows.clone_from(&pin.rows);
        Some(report)
    });
    if report.is_none() {
        clear();
        return None;
    }
    report.map(|mut report| {
        TYPING.with(|typing| {
            if let Some(typing) = &*typing.borrow() {
                if let Some(row) = report.rows.get_mut(typing.row) {
                    row.value.clone_from(&typing.text);
                }
                report.typing = Some(typing.row);
                report.wrong.clone_from(&typing.wrong);
            }
        });
        report
    })
}

/// The number chosen whole: the plate shows it as a selection.
pub(super) fn whole() -> bool {
    TYPING.with(|typing| typing.borrow().as_ref().is_some_and(|typing| typing.whole))
}

/// A press on the plate at `at`: on a number it starts typing over it.
pub(super) fn press(report: &Report, window: Rectangle, at: Point) {
    let row = super::plate(report, window)
        .values
        .iter()
        .position(|value| value.contains(at));
    let typing = row.map(|row| Typing {
        row,
        text: PIN.with(|pin| {
            pin.borrow()
                .as_ref()
                .and_then(|pin| pin.rows.get(row))
                .map(|row| row.value.clone())
                .unwrap_or_default()
        }),
        whole: true,
        wrong: None,
    });
    TYPING.with(|slot| *slot.borrow_mut() = typing);
}

pub(super) fn hold(held: bool) -> bool {
    HELD.replace(held)
}

/// A key while a part is pinned; whether the inspector took it. Typing takes them all, so a letter
/// plays no note under it.
pub(super) fn key(event: &keyboard::Event) -> bool {
    let keyboard::Event::KeyPressed {
        key,
        text,
        modifiers,
        ..
    } = event
    else {
        return false;
    };
    let named = match key {
        keyboard::Key::Named(named) => Some(*named),
        _ => None,
    };
    let typing = TYPING.with(|typing| typing.borrow().clone());
    let Some(mut typing) = typing else {
        if named == Some(Named::Escape) && pinned() {
            clear();
            return true;
        }
        return false;
    };
    let next = match named {
        Some(Named::Escape) => None,
        Some(Named::Enter) => match write(&typing) {
            Ok(()) => None,
            Err(wrong) => Some(Typing {
                wrong: Some(wrong),
                ..typing
            }),
        },
        Some(Named::Backspace) => {
            if typing.whole {
                typing.text.clear();
            } else {
                typing.text.pop();
            }
            typing.whole = false;
            Some(typing)
        }
        _ => {
            let typed: String = text
                .as_deref()
                .filter(|_| !modifiers.command() && !modifiers.alt())
                .unwrap_or_default()
                .chars()
                .filter(|c| !c.is_control())
                .collect();
            if !typed.is_empty() {
                if typing.whole {
                    typing.text.clear();
                }
                typing.text.push_str(&typed);
                typing.whole = false;
            }
            Some(typing)
        }
    };
    TYPING.with(|slot| *slot.borrow_mut() = next);
    true
}

/// Writes the typed number; the same number writes nothing.
fn write(typing: &Typing) -> Result<(), String> {
    let row = PIN.with(|pin| {
        pin.borrow()
            .as_ref()
            .and_then(|pin| pin.rows.get(typing.row).cloned())
    });
    let (Some(numbers), Some(row)) = (NUMBERS.get(), row) else {
        return Ok(());
    };
    let typed = typing.text.trim();
    if typed == row.value {
        return Ok(());
    }
    (numbers.write)(&row.token, typed)?;
    // The plate says the new number at once; the window follows when the application reads its table.
    PIN.with(|pin| {
        if let Some(pin) = &mut *pin.borrow_mut() {
            for other in pin.rows.iter_mut().filter(|other| other.token == row.token) {
                if let Some(number) = (numbers.read)(&other.token) {
                    other.value = number.value;
                }
            }
        }
    });
    Ok(())
}

/// The colour of an error in the plate.
pub(super) const WRONG: Color = Color {
    r: 1.0,
    g: 0.45,
    b: 0.42,
    a: 1.0,
};

/// The smallest box of a number: a short one is still easy to hit.
pub(super) const VALUE: Size = Size::new(
    standard::scale::SPACE_10,
    standard::scale::SPACE_4 - 2.0 * standard::scale::SPACE_PX,
);
