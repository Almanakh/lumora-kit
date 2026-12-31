//! A row of a list: an icon, words, a quiet note at the right and, if the program wants, a part of
//! its own at the end. One look for every state: nothing at rest, the quiet layer under the mouse
//! (a row is a choice, so it has no press circle), the selection fill when it is the chosen one, a
//! ring of the selection colour when it was just found. Words that do not fit end in "…".
//!
//! ```ignore
//! list_row("Quarterly report")
//!     .icon(Icon::CHECK)
//!     .note("2 MB")
//!     .checked(open == id)
//!     .on_press(Message::Open(id))
//! ```
//!
//! A row without an action is disabled, as every part of the kit is. An item of a
//! [`menu`](super::menu) is the same widget in the menu's face.

use std::borrow::Cow;

use iced::widget::{Row as Line, container, responsive, space, text};
use iced::{Alignment, Color, Element, Length, Padding};

use crate::icon::{self, Icon};
use crate::meaning::{Meaning, Role};
use crate::measure::{Face as Type, FontKind};
use crate::standard::{self, scale};
use crate::state::Status;
use crate::style::{Case, Part, State as Pseudo};

use super::chevron;
#[cfg(test)]
use row::GHOST_OFFSET;
pub use row::ghost_place;
use row::{Face, Row, list_grounds};

pub(crate) mod row;
#[cfg(test)]
mod tests;

/// Height of a row.
pub const HEIGHT: f32 = standard::LIST_ROW.height;
/// Gap between the icon and the words.
const ICON_GAP: f32 = scale::SPACE_1_5;
/// Gap between the words and what stands at their right.
const END_GAP: f32 = scale::SPACE_2;

/// A row of a list; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct ListRow<'a, M> {
    label: Cow<'a, str>,
    icon: Option<Icon>,
    note: Option<Cow<'a, str>>,
    trailing: Option<Element<'a, M>>,
    checked: bool,
    found: f32,
    status: Option<Status>,
    on_press: Option<M>,
    /// What stands before the icon, and what the row is said to be: a tree gives its rows both.
    lead: Option<(Element<'a, M>, Meaning)>,
}

/// A row that says `label`.
#[doc(alias("li", "item", "tree_item"))]
pub fn list_row<'a, M>(label: impl Into<Cow<'a, str>>) -> ListRow<'a, M> {
    ListRow {
        label: label.into(),
        icon: None,
        note: None,
        trailing: None,
        checked: false,
        found: 0.0,
        status: None,
        on_press: None,
        lead: None,
    }
}

impl<'a, M> ListRow<'a, M> {
    /// The row of a tree: `part` before its icon, right at the edge of the row, and its meaning.
    pub(crate) fn lead(mut self, part: impl Into<Element<'a, M>>, meaning: Meaning) -> Self {
        self.lead = Some((part.into(), meaning));
        self
    }

    pub(crate) fn words(&self) -> &str {
        &self.label
    }

    pub(crate) fn is_checked(&self) -> bool {
        self.checked
    }

    /// What its own press says.
    pub(crate) fn press(&self) -> Option<&M> {
        self.on_press.as_ref()
    }

    /// The same row with `icon` before the words.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The same row with quiet words at its right: a count, a size, a date.
    pub fn note(mut self, note: impl Into<Cow<'a, str>>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// The same row with `part` at its end, after the note: a small button, a mark. A press the
    /// part takes is not a press of the row.
    pub fn trailing(mut self, part: impl Into<Element<'a, M>>) -> Self {
        self.trailing = Some(part.into());
        self
    }

    /// Whether the row is the chosen one (`:checked`).
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// The ring of a row that was just found, of strength `level` from 0 (none) to 1. How long it
    /// stays and how it goes out is the program's: it gives a smaller level on later frames.
    pub fn found(mut self, level: f32) -> Self {
        self.found = level.clamp(0.0, 1.0);
        self
    }

    /// The same row drawn in `status` whatever the mouse does (reference sheets).
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }

    /// What a press on the row does. Without it the row is disabled.
    pub fn on_press(mut self, message: M) -> Self {
        self.on_press = Some(message);
        self
    }

    /// What a press on the row does, if anything.
    pub fn on_press_maybe(mut self, message: Option<M>) -> Self {
        self.on_press = message;
        self
    }
}

/// A row of a list whose content the program lays out itself (a value, a level, two lines):
/// the look, the states and the press are [`list_row`]'s.
#[must_use]
pub struct RowOf<'a, M> {
    content: Element<'a, M>,
    checked: bool,
    found: f32,
    status: Option<Status>,
    on_press: Option<M>,
    down: Option<Option<M>>,
    face: bool,
    padding: Padding,
    width: Length,
    height: Length,
    middle: bool,
    crown: Option<f32>,
}

/// A row of a list with `content` in place of the label.
pub fn row_of<'a, M>(content: impl Into<Element<'a, M>>) -> RowOf<'a, M> {
    RowOf {
        content: content.into(),
        checked: false,
        found: 0.0,
        status: None,
        on_press: None,
        down: None,
        face: false,
        padding: Padding::ZERO,
        width: Length::Fill,
        height: Length::Shrink,
        middle: false,
        crown: None,
    }
}

impl<M> RowOf<'_, M> {
    /// The row is the head of a card with this `corner` and lies on the card from edge to edge:
    /// under the mouse the head of the card lights, not a plate on it.
    pub(crate) fn crown(mut self, corner: f32) -> Self {
        self.crown = Some(corner);
        self
    }

    /// The press is said when the button goes down (a row that plays, as a pad does), not when it
    /// comes up; `drag` is said once the held mouse moves past a few points (the start of an HTML
    /// drag), and only then does the program drag the row.
    pub fn on_down(mut self, drag: Option<M>) -> Self {
        self.down = Some(drag);
        self
    }

    /// Whether the row is the chosen one (`:checked`).
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// The ring of a row that was just found, of strength `level` from 0 to 1.
    pub fn found(mut self, level: f32) -> Self {
        self.found = level.clamp(0.0, 1.0);
        self
    }

    /// The same row drawn in `status` whatever the mouse does (reference sheets).
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }

    /// What a press on the row does, if anything. Without it the row is disabled.
    pub fn on_press_maybe(mut self, message: Option<M>) -> Self {
        self.on_press = message;
        self
    }

    /// What a press on the row does.
    pub fn on_press(mut self, message: M) -> Self {
        self.on_press = Some(message);
        self
    }

    /// The face of a menu (as [`key`](super::key::Key::face)): the row looks alive under the mouse
    /// but does not take the press — the menu around it opens.
    pub fn face(mut self) -> Self {
        self.face = true;
        self
    }

    /// The form of a row of the table: its height, with the content in the middle of it, and the
    /// room at its sides. [`standard::LIST_ROW`] is a line of a list, [`standard::LIST_ROW_TALL`] a
    /// choice of a dialog. An indent is a [`padding`](Self::padding) after it.
    pub fn measure(mut self, kind: standard::Kind) -> Self {
        let kind = kind.live();
        self.padding = Padding {
            left: kind.pad_left,
            right: kind.pad_right,
            ..Padding::ZERO
        };
        self.height = kind.height.into();
        self.middle = true;
        self
    }

    /// Room between the edge of the row and its content.
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// The width of the row; the whole width by default.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// The height of the row; its content's by default.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }
}

impl<'a, M: Clone + 'a> From<RowOf<'a, M>> for Element<'a, M> {
    fn from(part: RowOf<'a, M>) -> Self {
        let content = container(part.content)
            .padding(part.padding)
            .width(part.width)
            .height(part.height)
            .align_y(if part.middle {
                Alignment::Center
            } else {
                Alignment::Start
            });
        let row = Row::new(
            content.into(),
            Face::List {
                checked: part.checked,
                found: part.found,
            },
        )
        .on_press_maybe(part.on_press)
        .crown(part.crown);
        let row = if part.face { row.passive() } else { row };
        let row = match part.down {
            Some(drag) => row.on_down(drag),
            None => row,
        };
        container(row.shown(part.status)).width(part.width).into()
    }
}

/// The inks of a row: its words and its quiet note.
fn inks(live: bool, checked: bool) -> (Color, Color) {
    let status = if live { Status::Rest } else { Status::Disabled };
    let state = Pseudo::of(status, checked);
    crate::scheme::with(|look| {
        let case = Case::from(Part::ListRow);
        (case.ink(look, state), case.icon(look, state))
    })
}

/// The inks of a row (words, note) and the fills they are read on: under the mouse, chosen, chosen
/// under the mouse.
#[doc(hidden)] // Tests of an application's palettes; no semver promise.
pub fn inks_on_fills() -> ([Color; 2], [Color; 3]) {
    let (words, note) = inks(true, false);
    ([words, note], list_grounds())
}

impl<'a, M: Clone + 'a> From<ListRow<'a, M>> for Element<'a, M> {
    fn from(part: ListRow<'a, M>) -> Self {
        let live = match part.status {
            Some(status) => status != Status::Disabled,
            None => part.on_press.is_some(),
        };
        let (words, quiet) = inks(live, part.checked);

        let mut line = Line::new().height(Length::Fill).align_y(Alignment::Center);
        let mut pad_left = standard::LIST_ROW.live().pad_left;
        let mut meaning = Meaning::new(Role::Option, part.label.as_ref()).selected(part.checked);
        if let Some((lead, own)) = part.lead {
            (pad_left, meaning) = (0.0, own);
            line = line.push(lead);
        }
        if let Some(icon) = part.icon {
            line = line
                .push(icon::view(icon, chevron::CELL, quiet))
                .push(space().width(ICON_GAP));
        }
        let face = Type {
            size: crate::standard::text(crate::standard::scale::TEXT_SM),
            kind: FontKind::Regular,
        };
        let label = part.label.clone().into_owned();
        // The room for the words is known only at layout: they are cut to it there.
        line = line.push(responsive(move |room| {
            container(
                text(crate::text::fitted(&label, room.width, face))
                    .size(face.size)
                    .font(face.kind.font())
                    .color(words)
                    .wrapping(text::Wrapping::None),
            )
            .height(Length::Fill)
            .align_y(Alignment::Center)
            .into()
        }));
        if let Some(note) = part.note {
            line = line.push(space().width(END_GAP)).push(
                text(note.into_owned())
                    .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                    .color(quiet)
                    .wrapping(text::Wrapping::None),
            );
        }
        if let Some(trailing) = part.trailing {
            line = line.push(space().width(END_GAP)).push(trailing);
        }

        let body = container(line)
            .width(Length::Fill)
            .height(standard::LIST_ROW.live().height)
            .padding(Padding {
                left: pad_left,
                right: standard::LIST_ROW.live().pad_right,
                ..Padding::ZERO
            });
        let raw: Element<'a, M> = Row::new(
            body.into(),
            Face::List {
                checked: part.checked,
                found: part.found,
            },
        )
        .on_press_maybe(part.on_press)
        .shown(part.status)
        .meaning(meaning)
        .into();
        #[cfg(feature = "inspect")]
        let raw = {
            let spec = crate::inspect::Spec {
                part: "list row",
                measure: Some("LIST_ROW"),
                padding: Padding {
                    left: pad_left,
                    right: standard::LIST_ROW.live().pad_right,
                    ..Padding::ZERO
                },
                radius: Some(standard::LIST_ROW.live_r()),
                tokens: &[
                    ("pad left", "kinds.list-row.pl"),
                    ("pad right", "kinds.list-row.pr"),
                    ("text", "text.sm.size"),
                ],
                ..Default::default()
            };
            crate::inspect::described(raw, spec)
        };
        raw
    }
}
