//! Menus: the dropdown that grows from its header, the context menu that opens where the right
//! button was pressed, a submenu with an arrow, and the rows they are made of.
//!
//! A menu is a list of [`Entry`]: an item (label, keys at the right, a tick, an icon, a note, a
//! tip), a caption of a group, a gap or a rule between groups, a submenu, a row with a field. The
//! keys go through it: ↑ ↓ pass what cannot be used, Enter takes, → opens a submenu or goes to the
//! next menu of a bar, ← goes back, Esc closes. A menu with nothing to read in it does not open, and a
//! submenu with nothing in it cannot be used. A list of more than twelve items lies in a scroll
//! with the kit's bar and opens at its current value; it can have a search row at the top
//! ([`Entry::search`]). A list the window opens and drives itself is a [`list()`].
//!
//! | Web | Kit |
//! |---|---|
//! | `<details>` menu / `role="menu"` opened by a click | [`dropdown`] |
//! | `contextmenu` event | [`context_entries`], [`context_later`] |
//! | `role="menuitem"` / `menuitemcheckbox` | [`Entry::item`] / [`Entry::check`] |
//! | `role="separator"` | [`Entry::Rule`] |
//! | `role="group"` with a label | [`Entry::group`] |
//! | a submenu (`aria-haspopup`) | [`Entry::sub`], with the triangle of intent so the mouse can cross |
//!
//! A row is lit under the mouse and under the keys, and goes into the light and out of it over
//! `transition::DURATION` like every part; with reduced motion it is there at once. The names the
//! inspector and tests find are the labels of the items (role `menuitem`) and `menu` for the box.

mod entry;
mod held;
mod list;
mod row;
mod sub;
mod widget;

#[cfg(test)]
mod tests;

pub use crate::layer::Align;
#[cfg(test)]
use entry::MENU_SEARCH;
pub(crate) use entry::icon_cell;
pub use entry::{
    Edit, Entry, Item, MAX_ROWS, MENU_EDIT, Only, Search, SearchWords, Star, finds, height_for,
    label_room, open_view, width_for,
};
pub use list::{List, list};
pub use widget::{ContextMenu, close_menus, open_context, open_dropdown};

use iced::{Color, Element};

/// The colour of the keys of an item and the two fills of a lit row they are read on.
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn keys_on_lit_row() -> (Color, [Color; 2]) {
    (row::row_ink(crate::keys::ink()), row::lit_grounds())
}

/// A dropdown: a press on `content` opens the menu under it and it grows from the header — the
/// open header is a tab in the colour of the panel, and the menu has a square top left corner.
#[doc(alias = "popover")]
pub fn dropdown<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    entries: Vec<Entry<Message>>,
) -> ContextMenu<'a, Message> {
    ContextMenu::of(content, true, move || (entries, None))
}

/// A dropdown exactly `width` wide: not wider than its panel, a long caption wraps to a second
/// line instead of widening the menu. The caller shortens the labels of the items.
pub fn dropdown_sized<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    entries: Vec<Entry<Message>>,
    width: f32,
) -> ContextMenu<'a, Message> {
    ContextMenu::of(content, true, move || (entries, Some(width)))
}

/// A dropdown whose entries and width `make` gives when it opens: a closed one costs its plate only.
pub(crate) fn dropdown_later<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    make: impl FnOnce() -> (Vec<Entry<Message>>, f32) + 'a,
) -> ContextMenu<'a, Message> {
    ContextMenu::of(content, true, move || {
        let (entries, width) = make();
        (entries, Some(width))
    })
}

/// A context menu: a press with the right button on `content` opens the menu where the mouse is.
/// Groups, keys and submenus are as in a dropdown.
#[doc(alias("context_menu", "right_click"))]
pub fn context_entries<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    entries: Vec<Entry<Message>>,
) -> ContextMenu<'a, Message> {
    context_later(content, move || entries)
}

/// [`context_entries`] whose entries `make` gives when the menu opens, as a listener of
/// `contextmenu` does: a closed one costs its place only. For a menu at every row of a list, and for
/// one that is long.
pub fn context_later<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    make: impl FnOnce() -> Vec<Entry<Message>> + 'a,
) -> ContextMenu<'a, Message> {
    ContextMenu::of(content, false, move || (make(), None))
}

/// The way to the entries of a menu that a part opens over itself.
pub(crate) type Later<'a, Message> = Box<dyn FnOnce() -> Vec<Entry<Message>> + 'a>;
