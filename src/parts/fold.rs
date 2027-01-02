//! A fold: a head that is always seen and a body under it that folds away, like `<details>` in a
//! browser. The arrow at the start of the head turns ([`chevron::turning`]); a click on it asks the
//! application to fold or unfold, Alt + click — every fold of the list (the application decides
//! which ones those are). A head with an arrow of its own takes [`under`] instead: the body alone
//! that opens under any head; [`head`] is such a head for a group of rows in a list.
//!
//! - **The state is the application's.** The fold only shows `open` and asks to change it, so the
//!   application can keep it where it belongs (in a project, per item) and a fold rebuilt with
//!   another order of items still shows its own.
//! - **It moves for the hand.** After a click in the fold ([`Fold::by_hand`] — anywhere) the body opens as rows do
//!   ([`Growth::Rows`]): the height on a spring, the rows in turn. A change that comes by itself — a
//!   first show, an undo, every fold at once — is there at once, as everything is with reduced motion.
//! - **It hears from the first frame.** An open body takes the mouse at its final place while it still
//!   moves; a click midway turns the motion back from where it is. A folded body keeps its tree (a
//!   knob being dragged, a scroll position survive a fold) but gets no events and draws nothing.
//! - **No skin of its own.** The head and the body are the application's parts; the fold adds the
//!   arrow, the gap under the head and the clip of the moving body. A plate around it, if any, is
//!   the caller's.

use std::borrow::Cow;

use iced::widget::{row, text};
use iced::{Color, Element, Length};

use super::chevron;
use crate::meaning::{Meaning, Role, meant};
use crate::standard::{LIST_ROW, scale};
use crate::state::Status;
use crate::unfold::Growth;

mod drawer;
pub(crate) use drawer::{Drawer, added, come, drawer, height, place};

/// Air between the head and the body.
pub const GAP: f32 = scale::SPACE_1;

/// What a click on the arrow asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Toggle {
    /// The fold should be open after the click.
    pub open: bool,
    /// Alt was held: the same for every fold of the list.
    pub all: bool,
}

/// A head and a body; built by chaining and turned into an element with `into()`.
pub struct Fold<'a, M> {
    inner: Drawer<'a, M>,
}

/// A fold with the head `head` and the body `body`, open or folded as `open` says.
#[doc(alias("accordion", "collapse", "details"))]
pub fn fold<'a, M: 'a>(
    head: impl Into<Element<'a, M>>,
    body: impl Into<Element<'a, M>>,
    open: bool,
) -> Fold<'a, M> {
    let arrow = chevron::turning(
        open,
        chevron::CELL,
        crate::theme::text_faint(),
        crate::theme::text_dim(),
    );
    let head = row![arrow, head.into()]
        .spacing(scale::SPACE_1)
        .align_y(iced::Alignment::Center)
        .width(Length::Fill);
    under(head, body, open)
}

/// A body that opens under a head of the caller's own: a whole row that is pressed, a button. An
/// arrow in it that turns with the body is [`chevron::turning`].
pub fn under<'a, M: 'a>(
    head: impl Into<Element<'a, M>>,
    body: impl Into<Element<'a, M>>,
    open: bool,
) -> Fold<'a, M> {
    Fold {
        inner: drawer(head.into(), [body.into()], usize::from(open), Growth::Rows),
    }
}

/// The head of a group of rows in a list: a row that is pressed whole, with an arrow that turns with
/// the body and the name of the group in the quiet voice of a heading
/// ([`section`](super::section)). The body opens [`under`] it.
#[must_use]
pub struct Head<'a, M> {
    words: Cow<'a, str>,
    name: Option<Cow<'a, str>>,
    after: Option<Cow<'a, str>>,
    open: bool,
    lead: f32,
    status: Option<Status>,
    on_press: Option<M>,
}

/// The head of the group `words`, whose body is open or folded as `open` says.
#[doc(alias("summary", "group_header"))]
pub fn head<'a, M>(words: impl Into<Cow<'a, str>>, open: bool) -> Head<'a, M> {
    Head {
        words: words.into(),
        name: None,
        after: None,
        open,
        lead: LIST_ROW.live().pad_left,
        status: None,
        on_press: None,
    }
}

/// From the edge of a head to its arrow: the drawing of the arrow, smaller than its cell, stands on
/// the line of the words of a row whose left field is `lead`.
fn head_edge(lead: f32) -> f32 {
    lead - (chevron::CELL - chevron::BOX) / 2.0
}

/// The room for the words of a head `width` wide: a list that shortens a name itself (in its middle,
/// by the parts of a path) fits it to this.
pub fn head_room(width: f32) -> f32 {
    head_room_with(width, LIST_ROW.live().pad_left)
}

/// [`head_room`] of a head with the left field `lead` ([`Head::lead`]).
pub fn head_room_with(width: f32, lead: f32) -> f32 {
    width - head_edge(lead) - chevron::CELL - scale::SPACE_1 - LIST_ROW.live().pad_right
}

impl<'a, M> Head<'a, M> {
    /// The whole name, for tools and tests, where `words` are cut to the room.
    pub fn name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Words after the name that tell this group from another of the same name: where it lies.
    pub fn after(mut self, after: impl Into<Cow<'a, str>>) -> Self {
        self.after = Some(after.into());
        self
    }

    /// The left field of the head, as wide as the one of a list row by default. A list whose rows start
    /// nearer to their edge gives its own, and the arrows stand in line with its rows.
    pub fn lead(mut self, lead: f32) -> Self {
        self.lead = lead;
        self
    }

    /// The same head drawn in `status` whatever the mouse does (reference sheets).
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }

    /// What a press on the head does: folds the group or opens it. Without it the head is disabled.
    pub fn on_press(mut self, message: M) -> Self {
        self.on_press = Some(message);
        self
    }
}

impl<'a, M: Clone + 'a> From<Head<'a, M>> for Element<'a, M> {
    fn from(part: Head<'a, M>) -> Self {
        let say = |words: Cow<'a, str>| {
            text(words)
                .size(crate::standard::text(super::section::WORDS))
                .color(crate::theme::text_faint())
                .wrapping(text::Wrapping::None)
        };
        let name = (part.name)
            .unwrap_or_else(|| part.words.clone())
            .into_owned();
        let ink = crate::theme::text_dim();
        let line = row![
            chevron::turning(part.open, chevron::CELL, ink, ink),
            say(part.words),
        ]
        .push(part.after.filter(|after| !after.is_empty()).map(say))
        .spacing(scale::SPACE_1)
        .align_y(iced::Alignment::Center);
        let row = super::list_row::row_of(line)
            .measure(LIST_ROW)
            .padding(iced::Padding {
                left: head_edge(part.lead),
                right: LIST_ROW.live().pad_right,
                ..iced::Padding::ZERO
            })
            .on_press_maybe(part.on_press);
        let row = match part.status {
            Some(status) => row.status(status),
            None => row,
        };
        // Named by its group and not by what a press does: every head folds.
        meant(row, Meaning::new(Role::Button, name).expanded(part.open))
    }
}

impl<'a, M> Fold<'a, M> {
    /// A click on the arrow sends `on_toggle` (with Alt held — for all folds of the list). Without
    /// it the arrow only shows the state.
    #[must_use]
    pub fn on_toggle(mut self, on_toggle: impl Fn(Toggle) -> M + 'a) -> Self {
        self.inner.on_toggle = Some(Box::new(on_toggle));
        self
    }

    /// Sends `message` when the body has gone: after the motion, or in the next frame if there is none. What
    /// has to wait for an empty place waits for this: a cell of a grid that is as wide as the grid while
    /// it is open goes back to its column now, and not under a body that still folds.
    #[doc(alias = "transitionend")]
    #[must_use]
    pub fn on_shut(mut self, message: M) -> Self
    where
        M: Clone + 'a,
    {
        self.inner.on_shut = Some(Box::new(move || message.clone()));
        self
    }

    /// Air between the head and the body ([`GAP`] by default): a body whose rows go on from the head
    /// takes the gap of its list.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.inner.gap = gap;
        self
    }

    /// The colour under the body, seen while its rows come. By default it is that of the panel or,
    /// inside a card or another fold, theirs; a fold that lies on a display says so.
    #[must_use]
    pub fn ground(mut self, ground: Color) -> Self {
        self.inner.ground = Some(ground);
        self
    }

    /// The fold also moves after a press elsewhere: it is opened from a menu or by a key in another
    /// place. Without this only a click inside the fold is followed by the motion.
    #[must_use]
    pub fn by_hand(mut self) -> Self {
        self.inner.by_hand = true;
        self
    }
}

impl<'a, M: 'a> From<Fold<'a, M>> for Element<'a, M> {
    fn from(fold: Fold<'a, M>) -> Self {
        fold.inner.into()
    }
}

#[cfg(test)]
mod tests;
