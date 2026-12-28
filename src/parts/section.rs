//! A section of a panel, as `<section>` with its `<h3>`: a heading, what stands beside it at the
//! right (`aside`, a key or a count), and the body under it. A second level, [`Section::group`],
//! heads a group inside a list or a section. Every heading speaks in one quiet voice — the words as
//! written, regular, in the ink `t3`: it names a place, the values and names under it are louder.
//! Only the head of the active panel is bright ([`Section::active`]).

use std::borrow::Cow;

use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Element, Length, Padding};

use crate::meaning::{self, Meaning, Role};
use crate::scheme as look;
use crate::standard::{self, scale};
use crate::theme;

/// The height of the heading's line: a key beside it fits without making the line taller.
pub const HEAD: f32 = standard::ROW_CONTROL;
/// The size of a heading's words.
pub const WORDS: f32 = crate::standard::scale::TEXT_SM;

/// A section headed by `title`, with `body` under it.
pub fn section<'a, M: 'a>(
    title: impl Into<Cow<'a, str>>,
    body: impl Into<Element<'a, M>>,
) -> Section<'a, M> {
    Section {
        title: title.into(),
        body: Some(body.into()),
        aside: None,
        tip: None,
        group: false,
        first: false,
        active: false,
        strong: false,
    }
}

/// A heading alone, without a body and without padding of its own: the head of a group of rows
/// that follow it, in a list or in a section's body.
pub fn heading<'a, M: 'a>(title: impl Into<Cow<'a, str>>) -> Section<'a, M> {
    Section {
        title: title.into(),
        body: None,
        aside: None,
        tip: None,
        group: false,
        first: false,
        active: false,
        strong: false,
    }
}

/// A section of a panel; see [`section`].
pub struct Section<'a, M> {
    title: Cow<'a, str>,
    body: Option<Element<'a, M>>,
    aside: Option<Element<'a, M>>,
    tip: Option<&'a str>,
    group: bool,
    first: bool,
    active: bool,
    strong: bool,
}

impl<'a, M: 'a> Section<'a, M> {
    /// What stands at the right of the heading (a key that adds, a count).
    #[must_use]
    pub fn aside(mut self, aside: impl Into<Element<'a, M>>) -> Self {
        self.aside = Some(aside.into());
        self
    }

    /// The heading is the head of the active panel: in the ink `t1`, while the heads of the others
    /// stay quiet, as their tabs do ([`Word::quiet`](crate::parts::word::Word::quiet)).
    #[must_use]
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Bold words.
    #[must_use]
    pub fn strong(mut self, strong: bool) -> Self {
        self.strong = strong;
        self
    }

    /// The words a tip says over the heading (when the look shows tips).
    #[must_use]
    pub fn tip(mut self, tip: &'a str) -> Self {
        self.tip = Some(tip);
        self
    }

    /// The second level: a group inside a list or a section, with 8 more above it than the rows
    /// have between them, so that it heads what follows and does not read as one more row of what
    /// went before.
    #[must_use]
    pub fn group(mut self) -> Self {
        self.group = true;
        self
    }

    /// The first group right under its section's heading: no room above, the heading has it.
    #[must_use]
    pub fn first(mut self) -> Self {
        self.first = true;
        self
    }
}

impl<'a, M: 'a> From<Section<'a, M>> for Element<'a, M> {
    fn from(part: Section<'a, M>) -> Self {
        let font = if part.strong {
            theme::font_bold()
        } else {
            theme::font()
        };
        let ink = look::with(|look| {
            if part.active {
                look.materials.t1
            } else {
                look.materials.t3
            }
        });
        let words: Element<'a, M> = text(part.title.clone())
            .size(crate::standard::text(WORDS))
            .font(font)
            .color(ink)
            .wrapping(text::Wrapping::None)
            .into();
        let words = match part.tip {
            Some(tip) => crate::tip::hover(words, tip.to_owned()),
            None => words,
        };
        let mut head = row![words, Space::new().width(Length::Fill)]
            .align_y(Alignment::Center)
            .height(HEAD);
        if let Some(aside) = part.aside {
            head = head.push(aside);
        }
        let head = meaning::meant(head, Meaning::new(Role::Heading, part.title.as_ref()));
        // A heading alone stands where its rows stand: in a section's body, or in a list.
        let Some(body) = part.body else {
            let above = if part.group && !part.first {
                scale::SPACE_2
            } else {
                0.0
            };
            return container(head)
                .padding(Padding {
                    top: above,
                    ..Padding::ZERO
                })
                .width(Length::Fill)
                .into();
        };
        container(column![head, body].spacing(scale::SPACE_1))
            .padding(Padding {
                top: scale::SPACE_1,
                bottom: scale::SPACE_2,
                left: scale::SPACE_3,
                right: scale::SPACE_3,
            })
            .width(Length::Fill)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing;

    fn heading_bounds(view: Element<'_, ()>) -> iced::Rectangle {
        testing::parts(view, iced::Size::new(240.0, 120.0))
            .into_iter()
            .find(|found| found.meaning.role == Role::Heading)
            .expect("the heading tells its meaning")
            .bounds
    }

    /// The heading's words read on the panel in every theme (t3 at 4.5 : 1).
    #[test]
    fn the_heading_reads_in_every_theme() {
        for (name, choice) in testing::themes() {
            testing::update(|now| *now = choice);
            let (ink, panel) = look::with(|look| (look.materials.t3, look.colors.panel));
            let ratio = crate::ink::contrast(ink, panel);
            assert!(ratio >= crate::ink::TEXT_MIN, "{name}: t3 {ratio:.2}");
        }
        testing::update(|now| *now = testing::Choice::default());
    }

    /// The heading's line is as tall as a key, with a key beside it or not: a section with an
    /// `aside` does not stand taller than one without.
    #[test]
    fn a_key_beside_the_heading_does_not_make_it_taller() {
        let bare = heading_bounds(heading::<()>("Sends").into());
        let with_key = heading_bounds(
            heading::<()>("Sends")
                .aside(crate::parts::key::key::<()>(crate::icon::Icon::ADD))
                .into(),
        );
        assert_eq!(bare.height, HEAD);
        assert_eq!(with_key.height, HEAD);
    }

    /// A title built in the view (a `String` that does not outlive it) is owned by the part, and
    /// the heading tells it as its name.
    #[test]
    fn a_title_built_in_the_view_is_owned() {
        let view = || -> Element<'static, ()> {
            let title = format!("Group {}", 2);
            heading::<()>(title).group().into()
        };
        let found = testing::parts(view(), iced::Size::new(240.0, 120.0))
            .into_iter()
            .find(|found| found.meaning.role == Role::Heading)
            .expect("the heading tells its meaning");
        assert_eq!(found.meaning.name, "Group 2");
    }
}
