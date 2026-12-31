//! Pages of a long list: the numbers of a few of them, the open one lit, and an arrow at each side.
//!
//! ```ignore
//! pagination(self.page, 24, Message::Page)
//! ```
//!
//! Pages count from 0, as places in a list do, and are shown from 1. The row is as wide on every page,
//! so the arrow stays under the mouse while it is pressed again and again: near an end the numbers of
//! that end stand in place of the `…`. A list whose length nobody has to know is better with no pages at
//! all ([`lazy_list`](crate::lazy_list)).
//!
//! With the [keyboard](crate::focus::keyboard) on it is one stop of Tab: ← and → open the page before
//! and the next one, Home and End the first and the last.

use std::borrow::Cow;

use iced::keyboard::{Key, key::Named};
use iced::widget::{Row, container, text};
use iced::{Alignment, Element, Padding};

use crate::focus::{self, Ring};
use crate::icon::Icon;
use crate::meaning::{Meaning, Role, meant};
use crate::parts::key::key;
use crate::parts::word::{self, LEFT_OUT, word};
use crate::standard::{self, scale};
use crate::theme;

/// Pages; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct Pagination<'a, M> {
    page: usize,
    count: usize,
    on_page: Box<dyn Fn(usize) -> M + 'a>,
    around: usize,
    names: [Cow<'a, str>; 3],
}

/// `count` pages of which `page`, counted from 0, is open; a press says `on_page` with the other one.
#[doc(alias("pager", "paging"))]
pub fn pagination<'a, M>(
    page: usize,
    count: usize,
    on_page: impl Fn(usize) -> M + 'a,
) -> Pagination<'a, M> {
    Pagination {
        page: page.min(count.saturating_sub(1)),
        count,
        on_page: Box::new(on_page),
        around: 1,
        names: ["Pages".into(), "Previous".into(), "Next".into()],
    }
}

impl<'a, M> Pagination<'a, M> {
    /// How many pages are seen at each side of the open one; one by default.
    pub fn around(self, around: usize) -> Self {
        Self { around, ..self }
    }

    /// The names of the row, of the arrow back and of the one on, in the language of the application.
    pub fn names(
        self,
        row: impl Into<Cow<'a, str>>,
        back: impl Into<Cow<'a, str>>,
        on: impl Into<Cow<'a, str>>,
    ) -> Self {
        Self {
            names: [row.into(), back.into(), on.into()],
            ..self
        }
    }
}

/// What stands in the row: a page, or a gap where some are left out. As many places on every page.
fn places(page: usize, count: usize, around: usize) -> Vec<Option<usize>> {
    // The first, the last, the open one with those around it, and two gaps. A gap in place of one
    // page would only say less, so near an end the row of numbers goes on to it.
    let room = 2 * around + 5;
    let last = count.saturating_sub(1);
    let pages = |from: usize, to: usize| (from..=to).map(Some);
    let ends = room - 3;
    if count <= room {
        (0..count).map(Some).collect()
    } else if page <= ends - around {
        pages(0, ends).chain([None, Some(last)]).collect()
    } else if page >= last - (ends - around) {
        [Some(0), None]
            .into_iter()
            .chain(pages(last - ends, last))
            .collect()
    } else {
        let middle = pages(page - around, page + around);
        [Some(0), None]
            .into_iter()
            .chain(middle)
            .chain([None, Some(last)])
            .collect()
    }
}

/// The page `key` asks for, if it is another one.
fn asked(key: &Key, page: usize, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let to = match key {
        Key::Named(Named::ArrowLeft) => page.checked_sub(1)?,
        Key::Named(Named::ArrowRight) => page + 1,
        Key::Named(Named::Home) => 0,
        Key::Named(Named::End) => last,
        _ => return None,
    };
    (to != page && to <= last).then_some(to)
}

impl<'a, M: Clone + 'a> From<Pagination<'a, M>> for Element<'a, M> {
    fn from(part: Pagination<'a, M>) -> Self {
        let Pagination { page, count, .. } = part;
        let say = |page: usize| (part.on_page)(page);
        let [name, back, on] = part.names;
        // Every number has the room of the longest: the row does not move when the page does.
        let size = standard::text(scale::TEXT_SM);
        let digits = "0".repeat(count.max(1).to_string().len());
        let side = word::width_in_row(&digits).max(standard::ROW_CONTROL);
        let mut row = Row::new()
            .spacing(scale::SPACE_0_5)
            .align_y(Alignment::Center);
        let arrow = |icon, name, to: Option<usize>| {
            key(icon)
                .size(crate::form::Size::Sm)
                .name(name)
                .on_press_maybe(to.map(say))
        };
        row = row.push(arrow(Icon::CHEVRON_LEFT, back, page.checked_sub(1)));
        let places = places(page, count, part.around);
        // After the arrow.
        let stands = places.iter().position(|place| *place == Some(page));
        let stands = stands.map(|at| Ring::Child(at + 1, Padding::ZERO));
        for place in places {
            row = match place {
                Some(at) => {
                    let open = at == page;
                    let number = word((at + 1).to_string())
                        .role(Role::Link)
                        .square(standard::ROW_CONTROL)
                        .wide(side)
                        .bare()
                        .checked(open);
                    // The open one says nothing: it is there already.
                    row.push(number.on_press(say(at)))
                }
                None => row.push(
                    container(text(LEFT_OUT).size(size).color(theme::text_faint())).center_x(side),
                ),
            };
        }
        let next = Some(page + 1).filter(|next| *next < count);
        let row = row.push(arrow(Icon::CHEVRON_RIGHT, on, next));
        let value = format!("{} / {count}", page + 1);
        let on_page = part.on_page;
        let keyed = focus::stop(focus::unstopped(row), stands, standard::BUTTON.live_r())
            .disabled(count < 2)
            .on_key(move |key, modifiers| {
                let to = asked(key, page, count).filter(|_| modifiers.is_empty())?;
                Some(on_page(to))
            });
        meant(keyed, Meaning::new(Role::Navigation, name).value(value))
    }
}

#[cfg(test)]
mod tests;
