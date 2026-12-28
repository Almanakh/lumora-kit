//! A menu of several sections with the face of a [`select`](super::select): a plate with words
//! and an arrow at the right, the kit's menu under it (groups, ticks, a "clear" item). For a
//! choice of one, take `select`; this is for a menu that is not one list of values — filters,
//! folders, folds — and must still look like every other closed list.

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

/// A menu with the face of a select ([`dropdown`]). Becomes an element with `into()`.
#[must_use]
pub struct Dropdown<'a, M> {
    words: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    entries: Vec<Entry<M>>,
    glyph: Option<Icon>,
    name: Cow<'a, str>,
    variant: Variant,
    size: Size,
    width: Length,
    status: Option<Status>,
    tip: Option<Element<'a, M>>,
    id: Option<widget::Id>,
    align: menu::Align,
    checked: bool,
    menu_width: Option<f32>,
}

/// A menu of `entries` under a plate that says `words`, with the face of a select.
#[doc(alias = "popover")]
pub fn dropdown<'a, M>(words: impl Into<Cow<'a, str>>, entries: Vec<Entry<M>>) -> Dropdown<'a, M> {
    Dropdown {
        words: words.into(),
        placeholder: Cow::Borrowed(""),
        entries,
        glyph: None,
        name: Cow::Borrowed(""),
        variant: Variant::Secondary,
        size: Size::Md,
        width: Length::Shrink,
        status: None,
        tip: None,
        id: None,
        align: menu::Align::Start,
        checked: false,
        menu_width: None,
    }
}

impl<'a, M> Dropdown<'a, M> {
    /// The quiet words of the plate while nothing is chosen, that is while its own words are empty.
    pub fn placeholder(mut self, words: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = words.into();
        self
    }

    /// An icon before the words.
    pub fn glyph(mut self, glyph: impl Into<Icon>) -> Self {
        self.glyph = Some(glyph.into());
        self
    }

    /// What the menu is, for tests and MCP ("Filter", "Folders").
    pub fn name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// The look of the plate, as a select's (Ghost where the place must be quiet).
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// The size of the plate, as a select's.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// The width of the plate; without it, as wide as its words.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// A state shown without a mouse (reference sheets).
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

    /// A tip on hover.
    pub fn tip(mut self, tip: impl Into<Element<'a, M>>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// Which edge of the plate the menu lines up with: `Start` (the default), `End` or `Centre`;
    /// a menu that would cross the window's edge lines up with the other edge instead.
    pub fn align(mut self, align: menu::Align) -> Self {
        self.align = align;
        self
    }

    /// The menu lines up with the right edge of the plate ([`align`](Self::align)`(End)`): a plate
    /// at the right edge of a panel, whose menu must not cover the place beside the panel.
    pub fn open_left(self) -> Self {
        self.align(menu::Align::End)
    }

    /// Switched on (`aria-pressed`, `data-state="on"`): the plate in the tone of a key that is on —
    /// a filter that narrows what is shown, say. Off by default.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// The width of the menu; without it, as wide as its content and no narrower than the plate.
    pub fn menu_width(mut self, width: f32) -> Self {
        self.menu_width = Some(width);
        self
    }

    /// The id the window opens it by (`menu::open_dropdown`).
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl<'a, M: Clone + 'a> From<Dropdown<'a, M>> for Element<'a, M> {
    fn from(part: Dropdown<'a, M>) -> Self {
        let live = !part.entries.is_empty() && part.status != Some(Status::Disabled);
        let text_size = crate::standard::text(crate::standard::scale::TEXT_SM);
        let quiet = part.words.is_empty() && !part.placeholder.is_empty();
        let words = if quiet { part.placeholder } else { part.words };
        // No words: the plate is the icon and its arrow, with no room for words beside the icon.
        let content = if words.is_empty() && part.glyph.is_some() {
            word::ICON
        } else {
            (measure::measured(
                &words,
                measure::Face {
                    size: text_size,
                    kind: FontKind::Regular,
                },
            ) + measure::MEASURE_SLACK)
                .ceil()
                + word::icon_room(part.glyph.is_some())
        };
        let face = word::Face {
            enabled: live,
            width: part.width,
            content,
            quiet,
        };
        let natural = face.natural(part.size);
        let mut plate = word(words.into_owned())
            .variant(part.variant)
            .size(part.size)
            .text_size(text_size)
            .checked(part.checked)
            .face(face);
        if let Some(glyph) = part.glyph {
            plate = plate.glyph(glyph);
        }
        if let Some(status) = part.status {
            plate = plate.status(status);
        }
        let plate: Element<'a, M> = plate.into();
        let mut meaning = Meaning::new(Role::Button, part.name.as_ref()).disabled(!live);
        if part.checked {
            meaning = meaning.pressed(true);
        }
        if !live {
            return meaning::meant(plate, meaning.expanded(false));
        }
        // The menu is not narrower than its plate, where the width of the plate is known.
        let least = match part.width {
            Length::Fixed(width) => width,
            Length::Shrink => natural,
            Length::Fill | Length::FillPortion(_) => 0.0,
        };
        let (entries, given) = (part.entries, part.menu_width);
        let mut list = menu::dropdown_later(plate, move || {
            let width = given.unwrap_or_else(|| menu::width_for(&entries, least));
            (entries, width)
        })
        .focusable()
        .meaning(meaning);
        list = list.align(part.align);
        if let Some(id) = part.id {
            list = list.id(id);
        }
        if let Some(tip) = part.tip {
            list = list.tip(tip);
        }
        list.into()
    }
}
