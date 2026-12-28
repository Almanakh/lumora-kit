//! A card and a well: the two plain plates a window lays its content on.
//! - `card` stands on a panel (a sound in the inspector, a choice of the welcome screen, a row of
//!   the export dialog): a little darker than the panel, a hairline edge, corners between a panel's and a button's;
//! - `well` is the ground under panels (`panel_well`), for a window that shows a list on it.
//!
//! Colours come from the look, so a window never keeps its own fill (a window once took these
//! styles from its own theme).

use iced::widget::{Container, container};
use iced::{Background, Element, Theme};

use crate::scheme as look;
use crate::style::{Case, Part, State};

/// The style of a well: the ground under panels.
pub(crate) fn well_style(_theme: &Theme) -> container::Style {
    let (fill, text) = look::with(|look| (look.colors.panel_well, look.colors.text));
    container::Style {
        background: Some(Background::Color(fill)),
        text_color: Some(text),
        ..container::Style::default()
    }
}

/// `content` on a card. Its padding and size are set as on any container.
pub fn card<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Card<'a, M> {
    Card {
        inner: container(content),
    }
}

/// A card; built by chaining and turned into an element with `into()`. Its look is the row `card` of
/// the style table.
pub struct Card<'a, M> {
    inner: Container<'a, M>,
}

impl<M> Card<'_, M> {
    /// The room between its edge and the content.
    #[must_use]
    pub fn padding(self, padding: impl Into<iced::Padding>) -> Self {
        Self {
            inner: self.inner.padding(padding),
        }
    }

    /// Its width.
    #[must_use]
    pub fn width(self, width: impl Into<iced::Length>) -> Self {
        Self {
            inner: self.inner.width(width),
        }
    }

    /// Its height.
    #[must_use]
    pub fn height(self, height: impl Into<iced::Length>) -> Self {
        Self {
            inner: self.inner.height(height),
        }
    }

    /// What a window finds it by.
    #[must_use]
    pub fn id(self, id: impl Into<iced::widget::Id>) -> Self {
        Self {
            inner: self.inner.id(id),
        }
    }
}

impl<'a, M: 'a> From<Card<'a, M>> for Element<'a, M> {
    fn from(card: Card<'a, M>) -> Self {
        let radius = super::surface::screen_radius();
        look::lying(
            look::Place::Card,
            radius,
            crate::finish::around(
                card.inner.style(|_| container::Style {
                    text_color: Some(look::with(|look| {
                        Case::from(Part::Card).ink(look, State::Rest)
                    })),
                    ..container::Style::default()
                }),
                radius,
                (Part::Card, State::Rest),
            ),
        )
    }
}

/// `content` on a well. The caller sets padding and size, as on any container.
pub fn well<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Container<'a, M> {
    container(content).style(well_style)
}
