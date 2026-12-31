//! Breadcrumbs: the way from the top to the place that is open, each step of it a press away. The last
//! one is the place itself and takes no press.
//!
//! ```ignore
//! breadcrumbs([
//!     crumb("Home").icon(Icon::HOUSE).on_press(Message::Open(home)),
//!     crumb("Reports").on_press(Message::Open(reports)),
//!     crumb("March"),
//! ])
//! .most(4)
//! ```
//!
//! A long way keeps its first step and its last ones, and the ones between are in a menu under `…`
//! ([`Breadcrumbs::most`]). Pages of one place that stand side by side are [`tab`](super::tab)s.

use std::borrow::Cow;

use iced::widget::Row;
use iced::{Alignment, Element};

use crate::form::{Size, Variant};
use crate::icon::Icon;
use crate::meaning::{Meaning, Role, meant};
use crate::outset;
use crate::parts::chevron::{self, Way};
use crate::parts::menu::{self, Entry};
use crate::parts::word::{LEFT_OUT, word};
use crate::standard::{self, scale};
use crate::theme;

/// One step of the way; see [`crumb`].
#[derive(Debug, Clone)]
#[must_use]
pub struct Crumb<M> {
    words: Cow<'static, str>,
    icon: Option<Icon>,
    on_press: Option<M>,
}

/// A step called `words`.
pub fn crumb<M>(words: impl Into<Cow<'static, str>>) -> Crumb<M> {
    Crumb {
        words: words.into(),
        icon: None,
        on_press: None,
    }
}

impl<M> Crumb<M> {
    /// An icon before the words.
    pub fn icon(self, icon: Icon) -> Self {
        Self {
            icon: Some(icon),
            ..self
        }
    }

    /// What a press on it does. Without it the step is only read.
    pub fn on_press(self, message: M) -> Self {
        Self {
            on_press: Some(message),
            ..self
        }
    }
}

/// The way; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct Breadcrumbs<M> {
    crumbs: Vec<Crumb<M>>,
    most: usize,
    name: Cow<'static, str>,
    more: Cow<'static, str>,
}

/// The way through `crumbs`, from the top to the place that is open.
pub fn breadcrumbs<M>(crumbs: impl IntoIterator<Item = Crumb<M>>) -> Breadcrumbs<M> {
    Breadcrumbs {
        crumbs: crumbs.into_iter().collect(),
        most: usize::MAX,
        name: "Breadcrumbs".into(),
        more: "More".into(),
    }
}

impl<M> Breadcrumbs<M> {
    /// At most `count` steps are seen, `…` not counted; two is the least. How many there is room for
    /// is known to the application, or to [`query`](crate::query::by_width).
    pub fn most(self, count: usize) -> Self {
        Self {
            most: count.max(2),
            ..self
        }
    }

    /// The names of the whole row and of its `…`, in the language of the application.
    pub fn names(
        self,
        name: impl Into<Cow<'static, str>>,
        more: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            more: more.into(),
            ..self
        }
    }
}

impl<'a, M: Clone + 'a> From<Breadcrumbs<M>> for Element<'a, M> {
    fn from(part: Breadcrumbs<M>) -> Self {
        let mut crumbs = part.crumbs;
        let last = crumbs.len().saturating_sub(1);
        let hidden: Vec<_> = if crumbs.len() > part.most {
            crumbs.drain(1..=last + 1 - part.most).collect()
        } else {
            Vec::new()
        };
        let last = crumbs.len().saturating_sub(1);
        let mut hidden = Some(hidden).filter(|hidden| !hidden.is_empty());
        let mut line = Row::new().align_y(Alignment::Center);
        for (at, crumb) in crumbs.into_iter().enumerate() {
            if at > 0 {
                line = line.push(chevron::inline(Way::Right, theme::text_faint()));
            }
            line = line.push(step(crumb, at == last));
            if let Some(hidden) = hidden.take() {
                line = line.push(chevron::inline(Way::Right, theme::text_faint()));
                let face = word(LEFT_OUT)
                    .name(part.more.clone())
                    .size(Size::Sm)
                    .variant(Variant::Ghost)
                    .opens();
                line = line.push(menu::dropdown(
                    face,
                    hidden.into_iter().map(entry).collect(),
                ));
            }
        }
        // The words begin where those above and below the row do; the plate of a step goes past them.
        let line = outset::sideways(line, standard::ROW_BUTTON.live().pad_left);
        meant(line, Meaning::new(Role::Navigation, part.name))
    }
}

/// A step that is seen. The one that is open is read as a word of the page, the others as quiet
/// ones that light up under the mouse.
fn step<'a, M: Clone + 'a>(crumb: Crumb<M>, open: bool) -> Element<'a, M> {
    if open || crumb.on_press.is_none() {
        let ink = if open {
            theme::text()
        } else {
            theme::text_dim()
        };
        let size = standard::text(scale::TEXT_SM);
        let mut line = Row::new()
            .spacing(scale::SPACE_1)
            .align_y(Alignment::Center)
            .padding([0.0, standard::ROW_BUTTON.live().pad_left]);
        if let Some(icon) = crumb.icon {
            line = line.push(crate::icon::view(icon, scale::SPACE_4, ink));
        }
        let words = iced::widget::text(crumb.words.clone()).size(size);
        let line = line.push(
            words
                .color(ink)
                .wrapping(iced::widget::text::Wrapping::None),
        );
        return meant(line, Meaning::new(Role::Link, crumb.words).selected(open));
    }
    let mut key = word(crumb.words.clone())
        .role(Role::Link)
        .size(Size::Sm)
        .variant(Variant::Ghost);
    if let Some(icon) = crumb.icon {
        key = key.glyph(icon);
    }
    key.on_press_maybe(crumb.on_press).into()
}

/// The same step in the menu.
fn entry<M>(crumb: Crumb<M>) -> Entry<M> {
    let mut entry = match crumb.on_press {
        Some(message) => Entry::item(crumb.words, "", message),
        None => Entry::inert(crumb.words, ""),
    };
    if let (Entry::Item(item), Some(icon)) = (&mut entry, crumb.icon) {
        item.icon = Some(icon);
    }
    entry
}

#[cfg(test)]
mod tests;
