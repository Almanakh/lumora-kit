//! The rows of a menu are the kit's rows of choice (`parts::list_row`) in the menu's face. The row
//! is also the unit the menu marks: the box of a menu holds rows in a column, and the menu tells a
//! row by its tree state ([`RowState::chosen`]) which one the keys have reached.

use iced::{Color, Element};

use crate::meaning::{Meaning, Role};
use crate::parts::list_row::row::{self, Face};
use crate::{ink, state};

pub(super) use crate::parts::list_row::row::{ROW_HOVER, RowState, item_ink};

/// The two fills a lit row can have, over the plate of the menu: reached by the keys, and under the
/// mouse.
pub(super) fn lit_grounds() -> [Color; 2] {
    row::menu_grounds()
}

/// The ink of everything written in a row that can be used (label, note, keys): `want`, fitted to
/// the plate of the menu and to both fills of a lit row, so the letters read on the highlight and
/// do not jump when it comes.
pub(super) fn row_ink(want: Color) -> Color {
    row::ink_on(want, &lit_grounds(), ink::TEXT_MIN)
}

/// The plate of a star under the mouse; the star is in the ink of the words of its row.
pub(super) fn star_plate() -> Color {
    crate::theme::control_hover_on_row(item_ink(true, false))
}

/// The ink of the quiet words of a row (a note, keys): `want` on the plate of the menu at rest, and
/// on a lit row one step brighter — the second text tone (`t2`) — as `group-hover:` would do in
/// CSS, so they read on the highlight. Read while the row is drawn: the highlight comes and goes
/// without a new view.
pub(super) fn quiet_ink(want: Color) -> Color {
    let rest = row::ink_on(want, &[crate::theme::panel()], ink::TEXT_MIN);
    let lit = row::ink_on(crate::theme::text_dim(), &lit_grounds(), ink::TEXT_MIN);
    let weight = row::lit();
    if weight <= 0.0 {
        return rest;
    }
    if weight >= 1.0 {
        return lit;
    }
    crate::oklch::mix(rest, lit, weight)
}

/// A row of a menu.
pub(super) struct Row<'a, M> {
    row: row::Row<'a, M>,
}

impl<'a, M> Row<'a, M> {
    /// A row with `content`, at the place `index` among the entries; `checked` is the chosen one.
    pub(super) fn new(content: Element<'a, M>, index: usize, checked: bool) -> Self {
        Self {
            row: row::Row::new(content, Face::Menu { checked }).index(index),
        }
    }

    /// What the row does when pressed; none is a row without an action (dimmed, no mouse).
    #[must_use]
    pub(super) fn on_press_maybe(self, message: Option<M>) -> Self {
        Self {
            row: self.row.on_press_maybe(message),
        }
    }

    /// Messages for the mouse coming onto the row and leaving it.
    #[must_use]
    pub(super) fn on_hover(self, hover: Option<(M, M)>) -> Self {
        Self {
            row: self.row.on_hover(hover),
        }
    }

    /// A row that takes the mouse and the keys but has no action: the head of a submenu.
    #[must_use]
    pub(super) fn passive(self) -> Self {
        Self {
            row: self.row.passive(),
        }
    }

    /// Drawn as under the mouse (reference sheets); a row that cannot be used stays as it is.
    #[must_use]
    pub(super) fn forced(self, forced: bool) -> Self {
        let status = state::Status::of(self.row.enabled(), true, false);
        Self {
            row: self.row.shown(forced.then_some(status)),
        }
    }

    /// What the row tells the inspector: its role is a menu item; the name is the words.
    #[must_use]
    pub(super) fn named(self, name: &str, checked: bool, opens: bool) -> Self {
        let mut meaning = Meaning::new(Role::MenuItem, name);
        if checked {
            meaning = meaning.selected(true);
        }
        if opens {
            meaning = meaning.expanded(false);
        }
        Self {
            row: self.row.meaning(meaning),
        }
    }
}

impl<'a, M: Clone + 'a> From<Row<'a, M>> for Element<'a, M> {
    fn from(row: Row<'a, M>) -> Self {
        row.row.into()
    }
}
