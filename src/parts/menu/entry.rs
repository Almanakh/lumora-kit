//! What a menu is made of: the entries a caller gives, what the keys can do with each (`Kind`), and
//! the box that lays the entries out in rows.

use std::borrow::Cow;

use iced::widget::{column, container, row, space, text};
use iced::{Element, Length, Padding, alignment};

use super::held::Held;
use super::row::{Row, item_ink, quiet_ink, row_ink, star_plate};
use super::sub::Submenu;
use crate::icon::Icon;
use crate::layer::Align;
use crate::lazy_list;
use crate::meaning::{Meaning, Role, meant};
use crate::measure;
use crate::parts::key::key;
use crate::parts::link::{STAR_W, bare_button_on_row};
use crate::parts::scrollbar;
use crate::parts::surface;
use crate::parts::{chevron, name_field};
use crate::standard::{self, scale};
use crate::theme;

/// The height of an item: the menu row of the measure table (`menu-row`, 20).
pub(super) fn item_h() -> f32 {
    standard::MENU_ROW.live().height
}
/// The gap between groups: the gap of the menu measure (`menu`, 9).
fn gap_h() -> f32 {
    standard::MENU.live().gap
}
/// The height of a group caption: the row of the menu measure (`menu`, 22).
fn group_h() -> f32 {
    standard::MENU.live().height
}
/// The column of the tick at the left: the labels of items and captions of groups stand on one line.
const CHECK_W: f32 = scale::SPACE_4;
/// The Check icon of a checked item.
const CHECK_SIZE: f32 = scale::SPACE_3;
/// The padding of an item at the left: the menu row of the table (8, and 12 at the right).
fn item_left() -> f32 {
    standard::MENU_ROW.live().pad_left
}
/// The padding of an item at the right.
fn item_right() -> f32 {
    standard::MENU_ROW.live().pad_right
}
/// Between a label and the keys.
const KEYS_GAP: f32 = scale::SPACE_6;
/// The padding of the box of a menu: above and below, and at the sides.
pub(super) const BOX_PAD: [f32; 2] = [scale::SPACE_1_5, scale::SPACE_1];
/// How much further than the rows the search stands from the edge of the box, above and at the sides: 8
/// in all from each.
pub(super) const SEARCH_PAD: [f32; 2] = [scale::SPACE_2 - BOX_PAD[0], scale::SPACE_2 - BOX_PAD[1]];
/// Between the search and the first row.
const SEARCH_GAP: f32 = scale::SPACE_2;
/// The column of the icons: the width of the place, the gap to the label and the icon itself.
const ICON_W: f32 = scale::SPACE_5;
const ICON_GAP: f32 = scale::SPACE_2;
const ICON_SIZE: f32 = scale::SPACE_4;
/// More items than this and the menu scrolls with the kit's bar.
pub const MAX_ROWS: usize = 12;
/// The name of the scroll of a long menu: the keys show the row they chose through it.
pub(super) const LIST_SCROLL: &str = "menu-list-scroll";

/// The name of the field of an entry with a field, for tests and for the window (focus on open).
pub const MENU_EDIT: &str = "menu-edit";

/// One row of a menu: an item, a gap between groups, the caption of a group, a rule, a submenu, or
/// a row with a field.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Entry<Message> {
    /// An item.
    Item(Item<Message>),
    /// A gap between groups, in place of a line.
    Gap,
    /// A line between groups of items.
    Rule,
    /// The quiet caption of a group in plain words.
    Group(Cow<'static, str>),
    /// An item with an arrow `›`: its own list at the right. Before the arrow is the value
    /// («100 %»), empty for none.
    Sub(Cow<'static, str>, Cow<'static, str>, Vec<Entry<Message>>),
    /// A row in which the name is edited: a field in place of the label.
    Edit(Edit<Message>),
    /// The search of a long list: a field at the top that has the keys of typing while
    /// ↑ ↓ and Enter stay the menu's; the window filters the rows by what is typed.
    Search(Search<Message>),
}

/// The search row of a menu ([`Entry::search`]).
#[non_exhaustive]
pub struct Search<Message> {
    /// What is typed.
    pub text: Cow<'static, str>,
    /// The words the window gives: the hint of the empty field, and the line when nothing is found.
    pub words: SearchWords,
    /// What to do with the typed text.
    pub on_input: std::rc::Rc<dyn Fn(String) -> Message>,
    /// A key at the right of the field that leaves only some of the rows ([`Entry::only`]).
    pub only: Option<Only<Message>>,
}

/// A key beside the search of a list: on, the list shows only the rows of its kind (the starred
/// ones).
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Only<Message> {
    /// What it shows.
    pub icon: Icon,
    /// The list is narrowed by it now.
    pub on: bool,
    /// What the inspector and tests call it.
    pub name: &'static str,
    /// What a press does; the list stays open.
    pub message: Message,
}

/// A star at the right end of an item ([`Entry::star`]).
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Star<Message> {
    /// Filled: the item is a favourite. Otherwise its outline is seen only on the lit row.
    pub on: bool,
    /// What the inspector and tests call the key ("Add to favourites").
    pub name: &'static str,
    /// What a press on the star does; the item is not taken and the list stays open.
    pub message: Message,
}

/// The words of a search, given by the window (the kit keeps no words of the interface).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct SearchWords {
    /// What the inspector and tests call the field ("Search"). It is not drawn: the magnifier says it.
    pub name: &'static str,
    /// The one line when nothing is found ("No matches").
    pub nothing: &'static str,
}

impl SearchWords {
    /// The name of the field and the line when nothing is found.
    pub const fn new(name: &'static str, nothing: &'static str) -> Self {
        Self { name, nothing }
    }
}

impl<Message> Search<Message> {
    /// A search row with `text` typed, its `words`, `on_input` for what is typed.
    pub fn new(
        text: impl Into<Cow<'static, str>>,
        words: SearchWords,
        on_input: std::rc::Rc<dyn Fn(String) -> Message>,
    ) -> Self {
        Self {
            text: text.into(),
            words,
            on_input,
            only: None,
        }
    }
}

impl<Message: Clone> Clone for Search<Message> {
    fn clone(&self) -> Self {
        Self {
            text: self.text.clone(),
            words: self.words,
            on_input: self.on_input.clone(),
            only: self.only.clone(),
        }
    }
}

impl<Message> std::fmt::Debug for Search<Message> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Search")
            .field("text", &self.text)
            .finish_non_exhaustive()
    }
}

/// Whether every word of `typed` stands somewhere in `words` (any case, any order): the rule by
/// which the search of a list finds a row. With nothing typed every row is found.
pub fn finds(typed: &str, words: &[&str]) -> bool {
    let typed = typed.to_lowercase();
    let mut wanted = typed.split_whitespace().peekable();
    if wanted.peek().is_none() {
        return true;
    }
    let words: Vec<String> = words.iter().map(|word| word.to_lowercase()).collect();
    wanted.all(|word| words.iter().any(|own| own.contains(word)))
}

/// The id of the search field of an open menu: it takes the focus when the menu opens.
pub(crate) const MENU_SEARCH: &str = "menu-search";

/// The field in a row of a menu: what is typed, the keys at the right, what to do with the input
/// and with Enter. The menu stays open while the name is edited: the window holds the text and
/// builds the row again.
#[non_exhaustive]
pub struct Edit<Message> {
    /// What is typed.
    pub text: Cow<'static, str>,
    /// The keys shown at the right.
    pub keys: &'static str,
    /// What to do with the typed text.
    pub on_input: std::rc::Rc<dyn Fn(String) -> Message>,
    /// What to do with Enter, and with a press outside the menu.
    pub on_submit: Message,
    /// The menu is closed with Esc before the edit is done: the window drops the edit.
    pub on_cancel: Message,
}

impl<Message: Clone> Clone for Edit<Message> {
    fn clone(&self) -> Self {
        Self {
            text: self.text.clone(),
            keys: self.keys,
            on_input: self.on_input.clone(),
            on_submit: self.on_submit.clone(),
            on_cancel: self.on_cancel.clone(),
        }
    }
}

impl<Message> std::fmt::Debug for Edit<Message> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Edit")
            .field("text", &self.text)
            .field("keys", &self.keys)
            .finish_non_exhaustive()
    }
}

/// An item of a menu: the label, the keys at the right, the message (none is an item that cannot be
/// used: pale, no action), a tick in the column at the left.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Item<Message> {
    /// The label.
    pub label: Cow<'static, str>,
    /// The keys at the right; empty for none.
    pub keys: &'static str,
    /// What the item does; none for an item that cannot be used now.
    pub message: Option<Message>,
    /// Ticked or not; none for an item that is never ticked. A menu keeps the column of the ticks only
    /// when it has an item that can be, ticked now or not: its words do not move with the tick.
    pub checked: Option<bool>,
    /// A pale note after the label: what Undo undoes («Clips moved»).
    pub note: Option<Cow<'static, str>>,
    /// Cannot be used, and the note says why: the reason is to be read, so the label and the note
    /// are the quiet text of a caption, not the paler ink of a dimmed item.
    pub explained: bool,
    /// The icon in the column at the left.
    pub icon: Option<Icon>,
    /// A dot of a colour in the same column, in place of an icon: what the item stands for has a
    /// colour of its own (a sound) — the dot of a [`word`](crate::parts::word::Word::dot).
    pub dot: Option<iced::Color>,
    /// The words of a tip at the left of the menu while the mouse is on the item.
    pub tip: Option<Cow<'static, str>>,
    /// What to say when the mouse comes onto the item and when it leaves.
    pub hover: Option<(Message, Message)>,
    /// A star at the right end.
    pub star: Option<Star<Message>>,
}

impl<Message> Entry<Message> {
    /// An item that can be used, with no tick.
    pub fn item(label: impl Into<Cow<'static, str>>, keys: &'static str, message: Message) -> Self {
        Self::Item(Item {
            label: label.into(),
            keys,
            message: Some(message),
            checked: None,
            note: None,
            explained: false,
            icon: None,
            dot: None,
            tip: None,
            hover: None,
            star: None,
        })
    }

    /// An item that cannot be used now: pale, no action.
    pub fn inert(label: impl Into<Cow<'static, str>>, keys: &'static str) -> Self {
        Self::Item(Item {
            label: label.into(),
            keys,
            message: None,
            checked: None,
            note: None,
            explained: false,
            icon: None,
            dot: None,
            tip: None,
            hover: None,
            star: None,
        })
    }

    /// An item with a tick at the left when `on`.
    pub fn check(
        label: impl Into<Cow<'static, str>>,
        keys: &'static str,
        on: bool,
        message: Message,
    ) -> Self {
        match Self::item(label, keys, message) {
            Self::Item(item) => Self::Item(Item {
                checked: Some(on),
                ..item
            }),
            other => other,
        }
    }

    /// A row with a field in place of the label: `text` is what is typed, `keys` the keys at the
    /// right, as at the rows next to it.
    pub fn edit(
        text: impl Into<Cow<'static, str>>,
        keys: &'static str,
        on_input: impl Fn(String) -> Message + 'static,
        on_submit: Message,
        on_cancel: Message,
    ) -> Self {
        Self::edit_with(text, keys, std::rc::Rc::new(on_input), on_submit, on_cancel)
    }

    /// The search row of a long list: `text` is what is typed; the window filters the rows by it.
    /// The field has the focus while the menu is open; ↑ ↓ choose a row, Enter takes the chosen one
    /// or the first; closing the menu empties the search (`on_input` with nothing).
    pub fn search(
        text: impl Into<Cow<'static, str>>,
        words: SearchWords,
        on_input: impl Fn(String) -> Message + 'static,
    ) -> Self {
        Self::Search(Search::new(text, words, std::rc::Rc::new(on_input)))
    }

    /// The same when `on_input` is in an `Rc` already (a list builds its rows again every frame).
    pub fn edit_with(
        text: impl Into<Cow<'static, str>>,
        keys: &'static str,
        on_input: std::rc::Rc<dyn Fn(String) -> Message>,
        on_submit: Message,
        on_cancel: Message,
    ) -> Self {
        Self::Edit(Edit {
            text: text.into(),
            keys,
            on_input,
            on_submit,
            on_cancel,
        })
    }

    /// The search with a key at the right of its field: `on`, the list shows only the rows of that
    /// kind (a star — the favourites). The window filters the rows; `name` is what tests call the
    /// key.
    #[must_use]
    pub fn only(
        self,
        icon: impl Into<Icon>,
        on: bool,
        name: &'static str,
        message: Message,
    ) -> Self {
        match self {
            Self::Search(search) => Self::Search(Search {
                only: Some(Only {
                    icon: icon.into(),
                    on,
                    name,
                    message,
                }),
                ..search
            }),
            other => other,
        }
    }

    /// The same item with a star at its right end: filled when `on`, otherwise its outline on the
    /// lit row. A press on the star sends `message` and does not take the item; the list stays open.
    /// `name` is what tests call the star.
    #[must_use]
    pub fn star(self, on: bool, name: &'static str, message: Message) -> Self {
        match self {
            Self::Item(item) => Self::Item(Item {
                star: Some(Star { on, name, message }),
                ..item
            }),
            other => other,
        }
    }

    /// Switched off (`disabled`): the same item, quiet, and a press on it does nothing.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        match self {
            Self::Item(item) if disabled => Self::Item(Item {
                message: None,
                ..item
            }),
            other => other,
        }
    }

    /// The same item, but it cannot be used, and the note says why («listens to Bass»).
    #[must_use]
    pub fn unavailable(self, why: impl Into<Cow<'static, str>>) -> Self {
        match self.disabled(true).note(why) {
            Self::Item(item) => Self::Item(Item {
                explained: true,
                ..item
            }),
            other => other,
        }
    }

    /// The same item with an icon in the column at the left. One item with an icon gives the whole
    /// menu the column, and the items without one leave its place empty, so the labels stand in a
    /// line.
    #[must_use]
    pub fn icon(self, icon: impl Into<Icon>) -> Self {
        match self {
            Self::Item(item) => Self::Item(Item {
                icon: Some(icon.into()),
                ..item
            }),
            other => other,
        }
    }

    /// The same item with a dot of `colour` in the column at the left, in place of an icon: an item
    /// that stands for something with a colour of its own (a sound). As with an icon, the whole
    /// menu takes the column.
    #[must_use]
    pub fn dot(self, colour: iced::Color) -> Self {
        match self {
            Self::Item(item) => Self::Item(Item {
                dot: Some(colour),
                ..item
            }),
            other => other,
        }
    }

    /// The same item with a tip at the left of the menu while the mouse is on it (a line break in `words` is a
    /// new line).
    #[must_use]
    pub fn tip(self, words: impl Into<Cow<'static, str>>) -> Self {
        match self {
            Self::Item(item) => Self::Item(Item {
                tip: Some(words.into()),
                ..item
            }),
            other => other,
        }
    }

    /// The same item, which sends `enter` when the mouse comes onto it and `leave` when the mouse
    /// goes off it: for a status line that says what the item will do.
    #[must_use]
    pub fn hover(self, enter: Message, leave: Message) -> Self {
        match self {
            Self::Item(item) => Self::Item(Item {
                hover: Some((enter, leave)),
                ..item
            }),
            other => other,
        }
    }

    /// The quiet caption of a group.
    pub fn group(label: impl Into<Cow<'static, str>>) -> Self {
        Self::Group(label.into())
    }

    /// An item that opens its own list at the right.
    pub fn sub(label: impl Into<Cow<'static, str>>, entries: Vec<Entry<Message>>) -> Self {
        Self::Sub(label.into(), Cow::Borrowed(""), entries)
    }

    /// A pale note at an item (Undo · Clips moved); at a submenu, the value before the arrow
    /// (Scale 100 % ›).
    #[must_use]
    pub fn note(self, note: impl Into<Cow<'static, str>>) -> Self {
        match self {
            Self::Item(item) => Self::Item(Item {
                note: Some(note.into()),
                ..item
            }),
            Self::Sub(label, _, entries) => Self::Sub(label, note.into(), entries),
            other => other,
        }
    }
}

/// What the keys can do with a row of a menu: take an item, open a submenu, or pass it (a caption,
/// a gap, an item that cannot be used).
#[derive(Debug, Clone)]
pub(super) enum Kind<Message> {
    Item(Option<Message>),
    Sub(Vec<Kind<Message>>),
    /// A row with a field: how to finish an unfinished edit when the menu is closed.
    Edit {
        accept: Message,
        cancel: Message,
    },
    Skip,
}

impl<Message> Kind<Message> {
    pub(super) fn selectable(&self) -> bool {
        matches!(self, Self::Item(Some(_)) | Self::Sub(_))
    }
}

/// The rows of a menu without its search: the search stands above the rows (`search_of`), not
/// among them, so the keys and the marks count the rows only.
fn rows_of<Message>(entries: &[Entry<Message>]) -> &[Entry<Message>] {
    match entries.first() {
        Some(Entry::Search(_)) => &entries[1..],
        _ => entries,
    }
}

/// The search of a menu, if it has one (its first entry), and what empties it when the menu closes
/// (none while nothing is typed).
pub(super) fn search_of<Message>(entries: &[Entry<Message>]) -> Option<Option<Message>> {
    match entries.first() {
        Some(Entry::Search(search)) => {
            Some((!search.text.is_empty()).then(|| (search.on_input)(String::new())))
        }
        _ => None,
    }
}

/// There is nothing to read in these entries: none, or only what stands between groups.
pub(super) fn nothing_in<Message>(entries: &[Entry<Message>]) -> bool {
    (entries.iter()).all(|entry| matches!(entry, Entry::Gap | Entry::Rule))
}

pub(super) fn kinds_of<Message: Clone>(entries: &[Entry<Message>]) -> Vec<Kind<Message>> {
    rows_of(entries)
        .iter()
        .map(|entry| match entry {
            Entry::Item(item) => Kind::Item(item.message.clone()),
            Entry::Sub(_, _, entries) if !nothing_in(entries) => Kind::Sub(kinds_of(entries)),
            Entry::Edit(edit) => Kind::Edit {
                accept: edit.on_submit.clone(),
                cancel: edit.on_cancel.clone(),
            },
            Entry::Sub(..) | Entry::Search(_) | Entry::Gap | Entry::Rule | Entry::Group(_) => {
                Kind::Skip
            }
        })
        .collect()
}

/// The only item with a tick when the list is long: a list of one choice opens at it, if the menu
/// says it is a choice of one (`ContextMenu::one_choice`). A short menu has none: it is seen whole.
/// Several ticked, or none, is none too.
pub(super) fn current_of<Message>(entries: &[Entry<Message>]) -> Option<usize> {
    let items = rows_of(entries)
        .iter()
        .filter(|entry| matches!(entry, Entry::Item(_)))
        .count();
    match (items > MAX_ROWS, checked_of(entries)) {
        (true, Some(at)) => Some(at),
        _ => None,
    }
}

/// The only item with a tick: the keys that open a menu from its field start at it.
pub(super) fn checked_of<Message>(entries: &[Entry<Message>]) -> Option<usize> {
    let mut checked = rows_of(entries)
        .iter()
        .enumerate()
        .filter(|(_, entry)| matches!(entry, Entry::Item(item) if item.checked == Some(true)))
        .map(|(at, _)| at);
    match (checked.next(), checked.next()) {
        (Some(at), None) => Some(at),
        _ => None,
    }
}

/// The scroll at which the row with the top `top` stands in the middle of the visible place of the
/// height `view`: a whole number of rows above it (five of twelve), so the top of the menu does not
/// cut a row. At the start and the end of a list of the height `content` it is pressed to the edge:
/// no empty place above the first row or below the last.
pub(super) fn centered_offset(top: f32, view: f32, content: f32) -> f32 {
    let above = ((view / item_h() - 1.0) / 2.0).floor().max(0.0);
    (top - above * item_h()).clamp(0.0, (content - view).max(0.0))
}

/// The list is long: it lies in a scroll.
pub(super) fn is_long<Message>(kinds: &[Kind<Message>]) -> bool {
    kinds
        .iter()
        .filter(|kind| matches!(kind, Kind::Item(_)))
        .count()
        > MAX_ROWS
}

/// The first item that can be taken.
pub(super) fn first_of<Message>(kinds: &[Kind<Message>]) -> Option<usize> {
    kinds.iter().position(Kind::selectable)
}

/// The next (or the previous) item after `from` that can be taken, round the list; captions and
/// pale items are passed.
pub(super) fn step_of<Message>(
    kinds: &[Kind<Message>],
    from: Option<usize>,
    down: bool,
) -> Option<usize> {
    let n = kinds.len();
    (1..=n)
        .map(|k| match (from, down) {
            (Some(i), true) => (i + k) % n,
            (Some(i), false) => (i + n - k % n) % n,
            (None, true) => k - 1,
            (None, false) => n - k,
        })
        .find(|&i| kinds[i].selectable())
}

/// The right end of a submenu head: the value before the arrow («100 %»), and the kit's chevron.
fn sub_right<'a, Message: 'a>(value: &str, enabled: bool) -> Element<'a, Message> {
    let color = if enabled {
        row_ink(theme::text_faint())
    } else {
        theme::menu_off_keys()
    };
    let arrow = chevron::inline(chevron::Way::Right, color);
    if value.is_empty() {
        arrow
    } else {
        let keys = crate::keys::keys(value.to_owned());
        let keys = if enabled {
            keys.style(|_| text::Style {
                color: Some(quiet_ink(crate::keys::ink())),
            })
        } else {
            keys.color(theme::menu_off_keys())
        };
        row![keys, arrow].align_y(iced::Alignment::Center).into()
    }
}

/// The room the right end of a submenu head takes: the value and the chevron.
fn sub_right_w(value: &str) -> f32 {
    let value = if value.is_empty() {
        0.0
    } else {
        text_w(
            value,
            crate::standard::text(crate::standard::scale::TEXT_SM),
        )
    };
    value + chevron::BOX
}

/// A note as it is drawn after its label («Undo · Clips moved»).
fn noted(note: &str) -> String {
    format!(" · {note}")
}

/// The room `text` of size `size` takes in a row. Measured, not guessed by the count of its letters:
/// digits and capitals are wider than a letter is on average, and "1/16T" was cut. With the slack a
/// label asks for ([`measure::fits`]), or the widest one ends in "…" by a part of a pixel.
fn text_w(text: &str, size: f32) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let face = measure::Face {
        size,
        kind: measure::FontKind::Regular,
    };
    (measure::measured(text, face) + measure::MEASURE_SLACK).ceil()
}

/// The room for the label of an item in a menu `width` wide ([`super::dropdown_sized`]): without the
/// padding of the box, the tick column (for a menu that has it) and the padding of the item.
pub fn label_room(width: f32) -> f32 {
    width - 2.0 * BOX_PAD[1] - item_left() - CHECK_W - item_right()
}

/// The width of a menu by its content, not narrower than the least a menu is.
pub(super) fn width<Message>(entries: &[Entry<Message>]) -> f32 {
    // A menu is not narrower than this: a short menu is not a strip.
    width_for(entries, standard::live::menu_min_w())
}

/// The width of a menu by its content, not narrower than `min` (a dropdown is not wider than its
/// field without need).
pub fn width_for<Message>(entries: &[Entry<Message>], min: f32) -> f32 {
    let lead = Lead::of(entries);
    let row = |label: &str, right: f32| {
        item_left()
            + lead.width()
            + text_w(
                label,
                crate::standard::text(crate::standard::scale::TEXT_SM),
            )
            + if right > 0.0 { KEYS_GAP } else { 0.0 }
            + right
            + item_right()
    };
    let widest = entries
        .iter()
        .map(|entry| match entry {
            Entry::Item(item) => {
                let note = item.note.as_deref().map_or(0.0, |note| {
                    text_w(
                        &noted(note),
                        crate::standard::text(crate::standard::scale::TEXT_SM),
                    )
                });
                let star = if item.star.is_some() { STAR_W } else { 0.0 };
                let keys = text_w(
                    item.keys,
                    crate::standard::text(crate::standard::scale::TEXT_SM),
                );
                row(&item.label, note + keys + star)
            }
            Entry::Sub(label, value, _) => row(label, sub_right_w(value)),
            Entry::Group(label) => row(label, 0.0),
            Entry::Edit(edit) => row(
                &edit.text,
                text_w(
                    edit.keys,
                    crate::standard::text(crate::standard::scale::TEXT_SM),
                ),
            ),
            Entry::Search(search) => row(&search.text, 0.0),
            Entry::Gap | Entry::Rule => 0.0,
        })
        .fold(0.0, f32::max);
    // A long list scrolls, and its bar takes room from the rows (`scrollbar-gutter: stable`): the
    // menu is wider by it, so the words are not cut.
    let gutter = if many(entries) || starred(entries) {
        scrollbar::RESERVE
    } else {
        0.0
    };
    (widest + gutter + 2.0 * BOX_PAD[1]).max(min).ceil()
}

/// How tall the box of a [`list`](super::list()) is that shows `items` rows and `groups` captions at
/// once under its search.
pub fn height_for(items: usize, groups: usize) -> f32 {
    list_chrome(true) + items as f32 * item_h() + groups as f32 * group_h()
}

/// What stands in the box of a menu above and under its rows: the padding, the search and its gap.
pub(super) fn list_chrome(headed: bool) -> f32 {
    let head = if headed {
        SEARCH_PAD[0] + standard::FIELD.live().height + SEARCH_GAP
    } else {
        0.0
    };
    2.0 * BOX_PAD[0] + head
}

/// How tall the rows of `entries` are together, in a menu whose captions stand in one line.
pub(super) fn rows_h<Message>(entries: &[Entry<Message>]) -> f32 {
    entries.iter().map(|entry| row_h(entry, false)).sum()
}

/// More items than a menu shows at once: the rows lie in a scroll.
fn many<Message>(entries: &[Entry<Message>]) -> bool {
    entries
        .iter()
        .filter(|entry| matches!(entry, Entry::Item(_)))
        .count()
        > MAX_ROWS
}

/// The menu has stars: the place of the bar is kept beside its rows even while they do not scroll, so
/// the stars stand in one column under the key beside the search whatever is found.
fn starred<Message>(entries: &[Entry<Message>]) -> bool {
    entries.iter().any(|entry| match entry {
        Entry::Item(item) => item.star.is_some(),
        Entry::Search(search) => search.only.is_some(),
        _ => false,
    })
}

/// The columns before the labels of a menu, the same for all its rows: the ticks, when an item of it
/// can be ticked, and the icons, when an item has one.
#[derive(Debug, Clone, Copy)]
pub(super) struct Lead {
    ticks: bool,
    icons: bool,
}

impl Lead {
    pub(super) fn of<Message>(entries: &[Entry<Message>]) -> Self {
        let any = |has: fn(&Item<Message>) -> bool| {
            entries
                .iter()
                .any(|entry| matches!(entry, Entry::Item(item) if has(item)))
        };
        Self {
            ticks: any(|item| item.checked.is_some()),
            icons: any(|item| item.icon.is_some() || item.dot.is_some()),
        }
    }

    /// From the padding of a row to its label.
    fn width(self) -> f32 {
        let ticks = if self.ticks { CHECK_W } else { 0.0 };
        ticks + if self.icons { ICON_W + ICON_GAP } else { 0.0 }
    }
}

/// The box of a menu of `entries` (`from` is the edge of the header the menu grows from);
/// `fixed` is the exact width, and the captions of groups wrap by words (otherwise the width is the
/// content's).
pub(super) fn list<'a, Message: Clone + 'a>(
    entries: Vec<Entry<Message>>,
    from: Option<Align>,
    fixed: Option<f32>,
) -> Element<'a, Message> {
    list_with(entries, from, fixed, None, None)
}

/// The box of a menu with the item `hover` drawn as under the mouse: for reference sheets and
/// frames. It draws what the overlay draws.
pub fn open_view<'a, Message: Clone + 'a>(
    entries: Vec<Entry<Message>>,
    width: f32,
    hover: Option<usize>,
) -> Element<'a, Message> {
    list_with(entries, Some(Align::Start), Some(width), hover, None)
}

/// The box of a list the window drives itself: `width` wide, its rows exactly `view` tall.
pub(super) fn driven<'a, Message: Clone + 'a>(
    entries: Vec<Entry<Message>>,
    width: f32,
    view: f32,
) -> Element<'a, Message> {
    list_with(entries, None, Some(width), None, Some(view))
}

fn list_with<'a, Message: Clone + 'a>(
    entries: Vec<Entry<Message>>,
    from: Option<Align>,
    fixed: Option<f32>,
    hover: Option<usize>,
    view: Option<f32>,
) -> Element<'a, Message> {
    let w = fixed.unwrap_or_else(|| width(&entries));
    let wraps = fixed.is_some() && view.is_none();
    crate::tip::boxed(surface::menu_with(
        move || rows_box(entries, w, wraps, hover, view),
        from,
    ))
}

/// The search and the rows of a menu `w` wide, inside its frame. Built on the plate of the menu: the
/// words of a row take the colours in force right here.
fn rows_box<'a, Message: Clone + 'a>(
    entries: Vec<Entry<Message>>,
    w: f32,
    wraps: bool,
    hover: Option<usize>,
    view: Option<f32>,
) -> Element<'a, Message> {
    let lead = Lead::of(&entries);
    let starred = starred(&entries);
    let mut entries = entries;
    // The search stands above the rows, out of their scroll: what is typed stays seen while the
    // rows found are scrolled.
    let (head, nothing) = match entries.first() {
        Some(Entry::Search(_)) => match entries.remove(0) {
            Entry::Search(search) => {
                let none = search.words.nothing;
                (Some(search_row(search)), Some(none))
            }
            _ => (None, None),
        },
        _ => (None, None),
    };
    // Nothing found: the line the window gives in place of the rows.
    let nothing = nothing.filter(|_| !entries.iter().any(|entry| matches!(entry, Entry::Item(_))));
    let row = move |(at, entry)| entry_row(entry, at, lead, wraps, hover == Some(at));
    // The frame of the menu is the surface's (its padding is part of the box padding): a menu is the
    // same size outside.
    let d = surface::menu_inset();
    let body = if let Some(nothing) = nothing {
        // Nothing found: one quiet line, and nothing to take.
        container(
            text(nothing)
                .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                .color(theme::text_dim()),
        )
        .height(item_h())
        .width(Length::Fill)
        .padding(Padding {
            left: item_left() + lead.width(),
            ..Padding::ZERO
        })
        .align_y(alignment::Vertical::Center)
        .into()
    } else {
        rows_view(entries, wraps, view, starred, row)
    };
    // A list as tall as it was made keeps its size whatever is found.
    let body = match view {
        Some(view) => container(body).height(view).into(),
        None => body,
    };
    let body: Element<'a, Message> = match head {
        // The scroll starts below the search: a row cut by the scroll does not touch the field.
        Some(head) => column![head, body].spacing(SEARCH_GAP).into(),
        None => body,
    };
    container(body)
        .width(w - 2.0 * d.x)
        .padding([(BOX_PAD[0] - d.y).max(0.0), (BOX_PAD[1] - d.x).max(0.0)])
        .into()
}

/// The row of the entry `at` of a menu.
pub(super) fn entry_row<'a, Message: Clone + 'a>(
    entry: Entry<Message>,
    at: usize,
    lead: Lead,
    wraps: bool,
    forced: bool,
) -> Element<'a, Message> {
    match entry {
        Entry::Item(item) => item_row(item, lead, forced, at),
        Entry::Edit(edit) => edit_row(edit, lead),
        // A search further down is not a search: the first entry is the only one.
        Entry::Search(_) => space().into(),
        Entry::Gap => space().height(gap_h()).into(),
        Entry::Rule => rule(),
        Entry::Group(label) => caption(label, lead, wraps),
        // A submenu with nothing in it is an item that cannot be used.
        Entry::Sub(label, value, entries) if nothing_in(&entries) => {
            let right = sub_right(&value, false);
            let words = line((None, None), lead, label.clone(), None, right, false, false);
            Row::new(cell(words), at, false)
                .forced(forced)
                .named(&label, false, false)
                .into()
        }
        Entry::Sub(label, value, entries) => {
            let words = line(
                (None, None),
                lead,
                label.clone(),
                None,
                sub_right(&value, true),
                true,
                false,
            );
            // The head takes no press: the submenu opens on the mouse, and the row is the place.
            let head = Row::new(cell(words), at, false)
                .passive()
                .forced(forced)
                .named(&label, false, true);
            Element::new(Submenu::new(
                head.into(),
                kinds_of(&entries),
                list(entries, None, None),
            ))
        }
    }
}

/// How tall the row of `entry` is, before it is built. The caption of a group that wraps to a second
/// line is taller: it is measured when it comes near.
pub(super) fn row_h<Message>(entry: &Entry<Message>, wraps: bool) -> f32 {
    match entry {
        Entry::Item(_) | Entry::Sub(..) | Entry::Edit(_) => item_h(),
        Entry::Search(_) => 0.0,
        Entry::Gap => gap_h(),
        Entry::Rule => 2.0 * scale::SPACE_1 + scale::SPACE_PX,
        Entry::Group(_) if wraps => {
            CAPTION_TOP
                + theme::line_h(crate::standard::text(crate::standard::scale::TEXT_SM))
                + CAPTION_BOTTOM
        }
        Entry::Group(_) => group_h(),
    }
}

/// The height a long list is seen in: `MAX_ROWS` rows.
pub(super) fn long_view_h() -> f32 {
    item_h() * MAX_ROWS as f32
}

/// The rows of a menu, each made by `row`. A long list lies in a scroll that is not taller than
/// `MAX_ROWS` rows, and only the rows near the seen ones are built: a menu of five hundred items costs
/// as much as one of thirty.
fn rows_view<'a, Message: Clone + 'a>(
    entries: Vec<Entry<Message>>,
    wraps: bool,
    view: Option<f32>,
    starred: bool,
    row: impl Fn((usize, Entry<Message>)) -> Element<'a, Message> + Copy + 'a,
) -> Element<'a, Message> {
    if !view.map_or_else(|| many(&entries), |view| rows_h(&entries) > view) {
        let rows = column(entries.into_iter().enumerate().map(row));
        return if starred {
            container(rows)
                .padding(Padding::ZERO.right(scrollbar::RESERVE))
                .into()
        } else {
            rows.into()
        };
    }
    let rows = entries
        .into_iter()
        .enumerate()
        .map(|(at, entry)| {
            lazy_list::row(row_h(&entry, wraps), move || {
                #[cfg(test)]
                ROWS_BUILT.with(|built| built.set(built.get() + 1));
                row((at, entry.clone()))
            })
        })
        .collect();
    let seen = view.unwrap_or_else(long_view_h);
    container(scrollbar::vertical(
        iced::widget::scrollable(lazy_list::lazy_list(rows).view(seen))
            .id(iced::widget::Id::new(LIST_SCROLL))
            .height(Length::Shrink),
    ))
    .max_height(view.unwrap_or_else(|| long_view_h() + scale::ROUNDED_XS))
    .into()
}

#[cfg(test)]
thread_local! {
    /// How many rows of long lists were built on this thread.
    pub(super) static ROWS_BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The air above and below the words of a caption that wraps.
const CAPTION_TOP: f32 = scale::SPACE_1_5;
const CAPTION_BOTTOM: f32 = scale::SPACE_0_5 + scale::SPACE_PX;

/// The caption of a group.
fn caption<'a, Message: 'a>(
    label: Cow<'static, str>,
    lead: Lead,
    wraps: bool,
) -> Element<'a, Message> {
    let left = item_left() + lead.width();
    container(
        text(label)
            .size(crate::standard::text(crate::standard::scale::TEXT_SM))
            .color(theme::text_faint())
            .wrapping(if wraps {
                text::Wrapping::Word
            } else {
                text::Wrapping::None
            }),
    )
    .width(Length::Fill)
    .height(if wraps {
        Length::Shrink
    } else {
        Length::Fixed(group_h())
    })
    .padding(Padding {
        left,
        right: if wraps { item_right() } else { 0.0 },
        top: if wraps { CAPTION_TOP } else { 0.0 },
        bottom: CAPTION_BOTTOM,
    })
    .align_y(alignment::Vertical::Bottom)
    .into()
}

/// A line between groups: one pixel in the stronger hair colour, with room above and below, and
/// at the sides. It takes neither the mouse nor the keys.
fn rule<'a, Message: 'a>() -> Element<'a, Message> {
    let hair = crate::scheme::with(|look| look.materials.hair_strong);
    container(
        container(space().width(Length::Fill).height(scale::SPACE_PX))
            .width(Length::Fill)
            .height(scale::SPACE_PX)
            .style(move |_| container::Style {
                background: Some(hair.into()),
                ..container::Style::default()
            }),
    )
    .padding([scale::SPACE_1, scale::SPACE_1_5])
    .width(Length::Fill)
    .into()
}

/// The icon place at the left of an item: the icon in the colour of the icons of the look, or an
/// empty place of the same width, so the labels of items without an icon stand under their
/// neighbours'. The height is the line of the words: an icon does not make the row taller.
///
/// Public for lists that lay out their own rows yet stand their words where a menu's do (a command
/// list): the same icon column, not a copy of its numbers.
pub(crate) fn icon_cell<'a, Message: 'a>(icon: Option<Icon>) -> Element<'a, Message> {
    mark_cell(icon.map(Mark::Icon))
}

/// What stands in the icon column of an item: an icon, or a dot of a colour.
#[derive(Debug, Clone, Copy)]
enum Mark {
    Icon(Icon),
    Dot(iced::Color),
}

/// The mark of `item` for the icon column: its icon, else its dot.
fn mark_of<Message>(item: &Item<Message>) -> Option<Mark> {
    item.icon.map(Mark::Icon).or(item.dot.map(Mark::Dot))
}

/// [`icon_cell`] for any mark: a dot is the word's dot (`theme::DOT`), in the middle of the
/// icon's place.
fn mark_cell<'a, Message: 'a>(mark: Option<Mark>) -> Element<'a, Message> {
    let mark: Element<'a, Message> = match mark {
        Some(Mark::Icon(icon)) => crate::icon::view(
            icon,
            ICON_SIZE,
            crate::scheme::with(|look| look.materials.icon),
        ),
        Some(Mark::Dot(colour)) => container(Element::from(crate::parts::badge::dot(colour)))
            .center_x(ICON_SIZE)
            .into(),
        None => space().into(),
    };
    let line = theme::line_h(crate::standard::text(crate::standard::scale::TEXT_SM));
    container(mark)
        .width(ICON_W + ICON_GAP)
        .height(line)
        .center_y(line)
        .into()
}

/// The content of a row without its place (that is [`cell`]'s): the columns of `lead` — the tick and
/// the icon, empty for a row that has none — the label, and at the right the keys or the chevron of a
/// submenu.
fn line<'a, Message: 'a>(
    (checked, icon): (Option<bool>, Option<Mark>),
    lead: Lead,
    label: Cow<'static, str>,
    note: Option<Cow<'static, str>>,
    right: Element<'a, Message>,
    enabled: bool,
    explained: bool,
) -> Element<'a, Message> {
    // The words of an item that can be used are fitted to the plate and to the highlight under the
    // mouse.
    // The quiet note of an item that can be used is inked as it is drawn (`quiet_ink`); `faint`
    // holds the fixed ink of one that cannot.
    let (color, faint) = if enabled {
        (item_ink(true, checked == Some(true)), None)
    } else if explained {
        (theme::text_faint(), Some(theme::text_faint()))
    } else {
        (
            item_ink(false, checked == Some(true)),
            Some(theme::menu_off_keys()),
        )
    };
    // "Checked" is the kit's Check icon in its own column at the left, not a typed mark.
    let mark: Element<'a, Message> = if checked == Some(true) {
        crate::icon::view_lit(Icon::CHECK, CHECK_SIZE, color)
    } else {
        space().into()
    };
    let mut cells = iced::widget::Row::new().align_y(iced::Alignment::Center);
    if lead.ticks {
        cells = cells.push(container(mark).width(CHECK_W).center_y(Length::Shrink));
    }
    if lead.icons {
        // An item that cannot be used fades whole: its dot with its words (`light::faded`).
        let icon = icon.map(|mark| match mark {
            Mark::Dot(colour) if !enabled => Mark::Dot(crate::light::faded(colour)),
            other => other,
        });
        cells = cells.push(mark_cell(icon));
    }
    cells
        // «…» when the menu is narrower than the label.
        .push(
            crate::text::label(
                label,
                crate::standard::text(crate::standard::scale::TEXT_SM),
            )
            .color(color),
        )
        .push(
            text(note.map(|note| noted(&note)).unwrap_or_default())
                .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                .style(move |_| text::Style {
                    color: Some(faint.unwrap_or_else(|| quiet_ink(theme::text_faint()))),
                })
                .wrapping(text::Wrapping::None),
        )
        .push(space().width(Length::Fill))
        .push(right)
        .into()
}

/// The place of a row: the height and the padding at the sides are the menu row of the measure table
/// (`menu-row`: 20, 8 / 12), the content is at the middle of the height. One geometry for every menu.
fn cell<'a, Message: 'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .height(item_h())
        .width(Length::Fill)
        .padding(Padding {
            left: item_left(),
            right: item_right(),
            ..Padding::ZERO
        })
        .align_y(alignment::Vertical::Center)
        .into()
}

/// The height of the field in a row: lower than the row by one gap, so its frame does not touch the
/// next rows.
fn edit_field_h() -> f32 {
    item_h() - scale::SPACE_1
}

/// A row with a field: the place of the tick, the field in the colour of the chosen (the frame of
/// the selection, as of any focused field), and the keys at the right edge, as at the rows next to
/// it. The height is an item's.
fn edit_row<'a, Message: Clone + 'a>(edit: Edit<Message>, lead: Lead) -> Element<'a, Message> {
    let on_input = edit.on_input.clone();
    let pad = theme::pad(
        edit_field_h(),
        crate::standard::text(crate::standard::scale::TEXT_SM),
    );
    let field = name_field::input(
        "",
        &edit.text,
        MENU_EDIT,
        move |text| on_input(text),
        edit.on_submit.clone(),
    )
    .size(crate::standard::text(crate::standard::scale::TEXT_SM))
    .padding(pad)
    .width(Length::Fill)
    .style(name_field::live);
    // The words typed stand on the line of the labels next to them: the field's box begins its
    // own padding before that line (the text of the field stood 12 to the right of the labels).
    let left = (item_left() + lead.width() - pad.left).max(0.0);
    container(
        row![field, crate::keys::keys(edit.keys)]
            .spacing(crate::standard::scale::SPACE_2)
            .align_y(iced::Alignment::Center),
    )
    .height(item_h())
    .width(Length::Fill)
    .padding(Padding {
        left,
        right: item_right(),
        ..Padding::ZERO
    })
    .align_y(alignment::Vertical::Center)
    .into()
}

/// The search row: the kit's field with a magnifier, as in every search, [`SEARCH_PAD`] more inside
/// than the rows. It keeps no place for a tick or an icon: it is not an item, and its edges do not
/// depend on what is found. The key beside it stands over the stars of the rows.
fn search_row<'a, Message: Clone + 'a>(search: Search<Message>) -> Element<'a, Message> {
    let on_input = search.on_input.clone();
    let field = super::super::field::field("", &search.text)
        .id(MENU_SEARCH)
        .leading(Icon::SEARCH)
        .on_input(move |text| on_input(text))
        // It has the letters from the moment the menu opens, so the fill of the focus would tell
        // nothing: the caret does. The field keeps the ground of a tray.
        .status(crate::state::Status::Rest)
        .width(Length::Fill);
    let field = meant(field, Meaning::new(Role::TextInput, search.words.name));
    let mut head = row![field]
        .spacing(scale::SPACE_1)
        .align_y(iced::Alignment::Center);
    let mut right = SEARCH_PAD[1];
    if let Some(only) = search.only {
        let press = Held::new(
            key(only.icon)
                .size(crate::form::Size::Sm)
                .checked(only.on)
                .name(only.name)
                .on_press(only.message),
            true,
        );
        head = head.push(container(press).center_x(STAR_W));
        right = item_right() + scrollbar::RESERVE;
    }
    container(head)
        .width(Length::Fill)
        .padding(Padding {
            top: SEARCH_PAD[0],
            right,
            bottom: 0.0,
            left: SEARCH_PAD[1],
        })
        .into()
}

/// The star of an item, in the ink of its words: an outline stands on the lit row only.
fn star_key<'a, Message: Clone + 'a>(star: Star<Message>) -> Element<'a, Message> {
    let icon = if star.on {
        Icon::STAR_FILLED
    } else {
        Icon::STAR
    };
    let mark = crate::icon::view(icon, CHECK_SIZE, item_ink(true, star.on));
    let press = bare_button_on_row(container(mark).center_x(STAR_W), star.message, star_plate);
    let named = meant(
        press,
        Meaning::new(Role::Button, star.name).pressed(star.on),
    );
    Held::new(named, star.on).into()
}

/// An item: a row that is lit under the mouse and by the keys; an item that cannot be used has no
/// action and is pale.
fn item_row<'a, Message: Clone + 'a>(
    item: Item<Message>,
    lead: Lead,
    forced: bool,
    index: usize,
) -> Element<'a, Message> {
    let enabled = item.message.is_some();
    let right: Element<'a, Message> = if enabled {
        crate::keys::keys(item.keys)
            .style(|_| text::Style {
                color: Some(quiet_ink(crate::keys::ink())),
            })
            .into()
    } else {
        crate::keys::off(item.keys).into()
    };
    let mark = mark_of(&item);
    let right = match item.star.map(star_key) {
        Some(star) => row![right, star].align_y(iced::Alignment::Center).into(),
        None => right,
    };
    let words = line(
        (item.checked, mark),
        lead,
        item.label.clone(),
        item.note,
        right,
        enabled,
        item.explained,
    );
    let words = match item.tip {
        Some(tip) => crate::tip::beside_box(words, crate::tip::words(&tip)),
        None => words,
    };
    Row::new(cell(words), index, item.checked == Some(true))
        .on_press_maybe(item.message)
        .on_hover(item.hover)
        .forced(forced)
        .named(&item.label, item.checked == Some(true), false)
        .into()
}

#[cfg(test)]
mod dot_tests {
    use super::*;

    /// An item with a dot takes the icon column as one with an icon does, and the dot is drawn in
    /// its colour in the middle of the icon's place.
    #[test]
    fn a_dot_stands_in_the_icon_column_in_its_colour() {
        let red = iced::Color {
            r: 0.9,
            g: 0.1,
            b: 0.1,
            a: 1.0,
        };
        assert_eq!(
            width_for(&[Entry::item("A", "", 0).dot(red)], 0.0),
            width_for(&[Entry::item("A", "", 0).icon(Icon::CHECK)], 0.0),
            "the dot takes the icon's column"
        );
        let cell: Element<'static, ()> = mark_cell(Some(Mark::Dot(red)));
        let line = theme::line_h(crate::standard::text(crate::standard::scale::TEXT_SM));
        let size = iced::Size::new(ICON_W + ICON_GAP, line);
        let rgba = crate::testing::pixels(cell, size, 1.0);
        let (x, y) = ((ICON_SIZE / 2.0) as usize, (line / 2.0) as usize);
        let at = (y * size.width as usize + x) * 4;
        assert!(
            rgba[at] > 200 && rgba[at + 1] < 60,
            "{:?}",
            &rgba[at..at + 4]
        );
    }
}
