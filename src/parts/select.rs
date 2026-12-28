//! A dropdown list of one choice: a closed plate with the value and an arrow, and the kit's menu
//! under it with a tick at the value.
//!
//! It is three parts of the kit put together: the plate of a [`word`](mod@super::word) button (so
//! hover, press, disabled and `variant` / `size` are the button's), a [`menu`] that opens from it
//! (so the keys, the scroll of a long list and the focus are the menu's) and the rows of that menu,
//! which are [`list_row`](super::list_row)'s widget.
//!
//! ```ignore
//! select(Format::ALL, Some(model.format))
//!     .name("Format")
//!     .on_select(Message::Format)
//! ```
//!
//! | Web | Kit |
//! |---|---|
//! | `<select>` | [`select`] |
//! | `<option>` | an item of `options`; its words are `to_string()` |
//! | `<option selected>` | `selected` |
//! | `<optgroup label>` | [`Select::group`] |
//! | `change` event | [`Select::on_select`] |
//! | `disabled` | no [`Select::on_select`] |
//! | a first `<option value="">Choose…</option>` | [`Select::placeholder`] |
//! | a hidden `data-tags` a script filters by | [`Select::tags`] |
//!
//! Without a width the plate is as wide as its longest option, so it does not jump when the value
//! changes. With a width, a value that does not fit ends in "…".

use std::borrow::Cow;

use iced::advanced::widget;
use iced::{Element, Length};

use crate::form::{Size, Variant};
use crate::icon::Icon;
use crate::meaning::{self, Meaning, Role};
use crate::measure::{self, FontKind};
use crate::parts::menu::{self, Entry};
use crate::parts::word::{self, word};
use crate::state::Status;

mod dropdown;
#[cfg(test)]
mod tests;

pub use dropdown::{Dropdown, dropdown};

/// The words of an option on the closed plate.
type Words<'a, T> = Box<dyn Fn(&T) -> String + 'a>;
/// The icon of an option.
type Icons<'a, T> = Box<dyn Fn(&T) -> Option<Icon> + 'a>;
/// What to do with the text typed in the search of the list.
type Typed<M> = std::rc::Rc<dyn Fn(String) -> M>;
/// What the program does to the menu item of an option.
type Decorate<'a, T, M> = Box<dyn Fn(&T, Entry<M>) -> Entry<M> + 'a>;

/// A dropdown list; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct Select<'a, T, M> {
    options: Vec<T>,
    selected: Option<T>,
    on_select: Option<Box<dyn Fn(T) -> M + 'a>>,
    placeholder: Cow<'a, str>,
    name: Cow<'a, str>,
    face: Option<Words<'a, T>>,
    icons: Option<Icons<'a, T>>,
    entry: Option<Decorate<'a, T, M>>,
    groups: Vec<(usize, Cow<'static, str>)>,
    after: Vec<Entry<M>>,
    variant: Variant,
    size: Size,
    width: Length,
    status: Option<Status>,
    tip: Option<Element<'a, M>>,
    id: Option<widget::Id>,
    focused: bool,
    away: bool,
    /// What is typed in the search of a long list and what to do with it ([`Select::search`]).
    search: Option<(String, menu::SearchWords, Typed<M>)>,
    /// Words an option is found by and does not show ([`Select::tags`]).
    tags: Option<Words<'a, T>>,
}

/// A dropdown list of `options` that shows `selected`.
#[doc(alias("dropdown", "combobox", "pick_list"))]
pub fn select<'a, T, M>(
    options: impl IntoIterator<Item = T>,
    selected: Option<T>,
) -> Select<'a, T, M> {
    Select {
        options: options.into_iter().collect(),
        selected,
        on_select: None,
        placeholder: Cow::Borrowed(""),
        name: Cow::Borrowed(""),
        face: None,
        icons: None,
        entry: None,
        groups: Vec::new(),
        after: Vec::new(),
        variant: Variant::Secondary,
        size: Size::Md,
        width: Length::Shrink,
        status: None,
        tip: None,
        id: None,
        focused: false,
        away: false,
        search: None,
        tags: None,
    }
}

impl<'a, T, M> Select<'a, T, M> {
    /// What the choice of an option does. Without it the list is disabled.
    pub fn on_select(mut self, message: impl Fn(T) -> M + 'a) -> Self {
        self.on_select = Some(Box::new(message));
        self
    }

    /// The quiet words of the plate while nothing is selected.
    pub fn placeholder(mut self, words: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = words.into();
        self
    }

    /// What is chosen here ("Format"): the name the inspector and tests find the list by. The value
    /// is told next to it.
    pub fn name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// Other words for an option on the closed plate, where the value needs its context
    /// ("Sort: name") and the menu does not.
    pub fn face(mut self, words: impl Fn(&T) -> String + 'a) -> Self {
        self.face = Some(Box::new(words));
        self
    }

    /// The icon of an option: in its row of the menu, and before the value on the plate.
    pub fn icons(mut self, icon: impl Fn(&T) -> Option<Icon> + 'a) -> Self {
        self.icons = Some(Box::new(icon));
        self
    }

    /// Changes the menu item of an option before it is shown: keys at the right
    /// (`Entry::Item`), a reason it cannot be chosen ([`Entry::unavailable`]), a tip.
    pub fn entry(mut self, change: impl Fn(&T, Entry<M>) -> Entry<M> + 'a) -> Self {
        self.entry = Some(Box::new(change));
        self
    }

    /// The caption of a group, before the option number `before` (from 0). Several groups are given
    /// in the order of the options.
    pub fn group(mut self, before: usize, label: impl Into<Cow<'static, str>>) -> Self {
        self.groups.push((before, label.into()));
        self
    }

    /// Rows after the options, past a rule: an action on the list ("Rename …"), not a choice.
    pub fn after(mut self, entries: Vec<Entry<M>>) -> Self {
        self.after = entries;
        self
    }

    /// The look of the plate, as of a button: [`Variant::Secondary`] by default,
    /// [`Variant::Ghost`] for a list that lies in a tray.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// The size of the plate, as of a button.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// The width of the plate; by default it is that of the longest option.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// The same list drawn in `status` whatever the mouse does (reference sheets).
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }

    /// Switched off (`disabled`): it shows its words and does not open.
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(Status::Disabled)
        } else {
            self
        }
    }

    /// A tip under the plate while the mouse is on it and the menu is closed.
    pub fn tip(mut self, tip: impl Into<Element<'a, M>>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// The id of the list: tests find it by it, the program focuses it and opens it
    /// ([`menu::open_dropdown`]).
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// A search at the top of the open list when it is longer than [`menu::MAX_ROWS`]:
    /// `typed` is what is typed (the window keeps it), `words` its name and the line for nothing
    /// found ("Search", "No matches"), `on_input` what to do with new text. The list shows only the
    /// options that have every word of it, in any order, in their own words or their
    /// [`tags`](Self::tags); closing the menu empties it. A short list has no search: it is seen whole.
    pub fn search(
        mut self,
        typed: impl Into<String>,
        (name, nothing): (&'static str, &'static str),
        on_input: impl Fn(String) -> M + 'static,
    ) -> Self {
        let words = menu::SearchWords::new(name, nothing);
        self.search = Some((typed.into(), words, std::rc::Rc::new(on_input)));
        self
    }

    /// More words the [`search`](Self::search) finds an option by, though its row does not show them:
    /// "warm slow" for "Glass". One string, the words apart by spaces.
    pub fn tags(mut self, words: impl Fn(&T) -> String + 'a) -> Self {
        self.tags = Some(Box::new(words));
        self
    }

    /// Show with the keyboard focus without Tab (reference sheets).
    pub fn focused(mut self) -> Self {
        self.focused = true;
        self
    }

    /// `name`, unless the list has a name of its own.
    pub(super) fn or_name(mut self, name: &'a str) -> Self {
        if self.name.is_empty() {
            self.name = Cow::Borrowed(name);
        }
        self
    }

    /// As wide as its longest option.
    pub(super) fn is_natural(&self) -> bool {
        self.width == Length::Shrink
    }

    /// Has no say now: its value goes faint, and it still opens.
    pub(super) fn away(mut self, away: bool) -> Self {
        self.away = away;
        self
    }
}

impl<'a, T, M> Select<'a, T, M>
where
    T: ToString + PartialEq + Clone + 'a,
    M: Clone + 'a,
{
    /// The words of `option` on the plate.
    fn words_of(&self, option: &T) -> String {
        match &self.face {
            Some(face) => face(option),
            None => option.to_string(),
        }
    }

    /// Something is typed in the search: the list shows a part of the options.
    fn narrowed(&self) -> bool {
        self.search
            .as_ref()
            .is_some_and(|(typed, _, _)| !typed.trim().is_empty())
    }

    /// `option` has every one of the words `wanted` (small letters).
    fn is_found(&self, option: &T, wanted: &str) -> bool {
        let own = option.to_string().to_lowercase();
        let tags =
            (self.tags.as_ref()).map_or_else(String::new, |tags| tags(option).to_lowercase());
        menu::finds(wanted, &[&own, &tags])
    }

    /// The rows of the open menu: the options with a tick at the selected one, and the captions.
    /// With a search ([`Select::search`]) on a list longer than [`menu::MAX_ROWS`]: the search row
    /// first, then only the options that are found (any case), and the captions of the groups that
    /// keep one.
    fn entries(&self, on_select: &dyn Fn(T) -> M, filtered: bool) -> Vec<Entry<M>> {
        let mut entries = Vec::with_capacity(self.options.len() + self.groups.len() + 1);
        let search = self
            .search
            .as_ref()
            .filter(|_| self.options.len() > menu::MAX_ROWS);
        let wanted = search
            .filter(|_| filtered)
            .map(|(typed, _, _)| typed.trim().to_lowercase());
        if let Some((typed, words, on_input)) = search {
            entries.push(Entry::Search(menu::Search::new(
                typed.clone(),
                *words,
                on_input.clone(),
            )));
        }
        // Once for each option: the caption of a group asks about its neighbours again.
        let found: Vec<bool> = (self.options.iter())
            .map(|option| wanted.as_deref().is_none_or(|w| self.is_found(option, w)))
            .collect();
        for (at, option) in self.options.iter().enumerate() {
            if !found[at] {
                continue;
            }
            // The caption of a group stands before its first option that is found.
            let first_of_group = |before: usize| {
                before <= at
                    && !found[before..at].contains(&true)
                    && !self
                        .groups
                        .iter()
                        .any(|(other, _)| *other > before && *other <= at)
            };
            for (_, label) in self
                .groups
                .iter()
                .filter(|(before, _)| first_of_group(*before))
            {
                entries.push(Entry::group(label.clone()));
            }
            let mut entry = Entry::check(
                option.to_string(),
                "",
                self.selected.as_ref() == Some(option),
                on_select(option.clone()),
            );
            if let Some(icon) = self.icons.as_ref().and_then(|icon| icon(option)) {
                entry = entry.icon(icon);
            }
            if let Some(change) = &self.entry {
                entry = change(option, entry);
            }
            entries.push(entry);
        }
        if !self.after.is_empty() {
            entries.push(Entry::Rule);
            entries.extend(self.after.iter().cloned());
        }
        entries
    }
}

impl<'a, T, M> From<Select<'a, T, M>> for Element<'a, M>
where
    T: ToString + PartialEq + Clone + 'a,
    M: Clone + 'a,
{
    fn from(mut part: Select<'a, T, M>) -> Self {
        let live = part.on_select.is_some() && part.status != Some(Status::Disabled);
        let (shown, quiet) = match &part.selected {
            Some(selected) => (part.words_of(selected), part.away),
            None => (part.placeholder.clone().into_owned(), true),
        };
        let icon = match (&part.icons, &part.selected) {
            (Some(icon), Some(selected)) => icon(selected),
            _ => None,
        };
        let text_size = crate::standard::text(crate::standard::scale::TEXT_SM);
        let measured = |words: &str| {
            (measure::measured(
                words,
                measure::Face {
                    size: text_size,
                    kind: FontKind::Regular,
                },
            )
            // The words are cut when they do not fit with the slack (`measure::fits`): the room
            // keeps it too, or the longest option ends in «…» by a part of a pixel.
            + measure::MEASURE_SLACK)
                .ceil()
        };
        // The room of the longest option, with its icon: only a plate as wide as its content asks.
        let content = if part.width == Length::Shrink {
            part.options
                .iter()
                .map(|option| {
                    let icon = part.icons.as_ref().and_then(|icon| icon(option));
                    measured(&part.words_of(option)) + word::icon_room(icon.is_some())
                })
                .fold(measured(&part.placeholder), f32::max)
        } else {
            0.0
        };
        let face = word::Face {
            enabled: live,
            width: part.width,
            content,
            quiet,
        };
        let natural = face.natural(part.size);
        let mut plate = word(shown.clone())
            .variant(part.variant)
            .size(part.size)
            .text_size(text_size)
            .face(face);
        if let Some(icon) = icon {
            plate = plate.glyph(icon);
        }
        if let Some(status) = part.status {
            plate = plate.status(status);
        }
        let plate: Element<'a, M> = plate.into();
        let meaning = Meaning::new(Role::ListBox, part.name.as_ref())
            .value(shown)
            .disabled(!live);
        let Some(on_select) = part.on_select.take().filter(|_| live) else {
            return meaning::meant(plate, meaning.expanded(false));
        };
        // The menu is not narrower than its plate, where the width of the plate is known.
        let least = match part.width {
            Length::Fixed(width) => width,
            Length::Shrink => natural,
            Length::Fill | Length::FillPortion(_) => 0.0,
        };
        let (id, focused, tip) = (part.id.take(), part.focused, part.tip.take());
        let mut list = menu::dropdown_later(plate, move || {
            let entries = part.entries(&*on_select, true);
            // As wide as the whole list: the menu does not narrow while a search is typed.
            let width = if part.narrowed() {
                menu::width_for(&part.entries(&*on_select, false), least)
            } else {
                menu::width_for(&entries, least)
            };
            (entries, width)
        })
        .one_choice()
        .focusable()
        .meaning(meaning);
        if let Some(id) = id {
            list = list.id(id);
        }
        if focused {
            list = list.focused_now();
        }
        if let Some(tip) = tip {
            list = list.tip(tip);
        }
        list.into()
    }
}
