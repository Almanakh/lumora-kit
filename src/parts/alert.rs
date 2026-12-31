//! An alert: a few lines of the page itself that say what went wrong, what to look at, what is done.
//! It stays until what it is about is over. The plate is that of a [`badge`], grown to
//! hold a heading, words under it and what can be done.
//!
//! ```ignore
//! alert("The file is not saved")
//!     .tone(Tone::Danger)
//!     .body("The disk is full. Free some room and save again.")
//!     .action(word("Try again").on_press(Message::Save))
//!     .on_close("Dismiss", Message::Hide)
//! ```
//!
//! What only has to be noticed and goes away by itself is a [`toast`](super::toast). One line about the
//! state of a thing is a wide [`badge`](super::badge::badge), a question that stops the work a
//! [`dialog`](super::dialog).

use std::borrow::Cow;

use iced::widget::{Row, column, container, row, text};
use iced::{Alignment, Color, Element, Length};

use crate::icon::{self, Icon};
use crate::ink;
use crate::meaning::{Meaning, Role, meant};
use crate::parts::badge;
use crate::parts::key::key;
use crate::standard::{self, scale};
use crate::state::Tone;
use crate::theme;

/// An alert; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct Alert<'a, M> {
    said: Said<'a, M>,
}

/// An alert with the heading `words`, neutral until given a tone.
#[doc(alias("callout", "banner", "message"))]
pub fn alert<'a, M>(words: impl Into<Cow<'a, str>>) -> Alert<'a, M> {
    Alert {
        said: Said::new(words.into()),
    }
}

impl<'a, M> Alert<'a, M> {
    /// What kind of news it is: it colours the plate and picks the icon.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.said.tone = tone;
        self
    }

    /// The words under the heading.
    pub fn body(mut self, words: impl Into<Cow<'a, str>>) -> Self {
        self.said.body = Some(words.into());
        self
    }

    /// Another icon than that of its tone.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.said.icon = Some(icon);
        self
    }

    /// Something to do about it, under the words: a button, a link. One more with each call.
    pub fn action(mut self, part: impl Into<Element<'a, M>>) -> Self {
        self.said.actions.push(part.into());
        self
    }

    /// A cross at its right, called `name` in the language of the application.
    pub fn on_close(mut self, name: impl Into<Cow<'a, str>>, message: M) -> Self {
        self.said.close = Some((name.into(), message));
        self
    }
}

impl<'a, M: Clone + 'a> From<Alert<'a, M>> for Element<'a, M> {
    fn from(part: Alert<'a, M>) -> Self {
        let (style, words, mark) = badge::plate(part.said.tone);
        // A badge without a tone is a quiet mark; the heading of a page is not.
        let words = if part.said.tone == Tone::Neutral {
            theme::text()
        } else {
            words
        };
        let ground = ground_of(&style);
        let quiet = ink::fit(theme::text(), &[ground], ink::TEXT_MIN);
        let meaning = part.said.meaning();
        let inks = Inks { words, quiet, mark };
        let plate = container(part.said.view(inks))
            .padding([scale::SPACE_2, scale::SPACE_3])
            .width(Length::Fill)
            .style(move |_| style);
        meant(plate, meaning)
    }
}

/// The colour a style fills with.
fn ground_of(style: &container::Style) -> Color {
    match style.background {
        Some(iced::Background::Color(fill)) => fill,
        _ => theme::panel(),
    }
}

/// The colours of what is said.
pub(super) struct Inks {
    pub words: Color,
    pub quiet: Color,
    pub mark: Color,
}

/// What an alert and a toast say: an icon, a heading, words, what to do and a cross.
pub(super) struct Said<'a, M> {
    pub words: Cow<'a, str>,
    pub tone: Tone,
    pub body: Option<Cow<'a, str>>,
    pub icon: Option<Icon>,
    pub actions: Vec<Element<'a, M>>,
    pub close: Option<(Cow<'a, str>, M)>,
}

impl<'a, M> Said<'a, M> {
    pub fn new(words: Cow<'a, str>) -> Self {
        Self {
            words,
            tone: Tone::Neutral,
            body: None,
            icon: None,
            actions: Vec::new(),
            close: None,
        }
    }

    /// A reader of the window is stopped by what went wrong and told of the rest in its turn.
    pub fn meaning(&self) -> Meaning {
        let role = match self.tone {
            Tone::Danger | Tone::Warning => Role::Alert,
            _ => Role::Status,
        };
        let meaning = Meaning::new(role, self.words.as_ref());
        match &self.body {
            Some(body) => meaning.value(body.as_ref()),
            None => meaning,
        }
    }
}

impl<'a, M: Clone + 'a> Said<'a, M> {
    pub fn view(self, inks: Inks) -> Element<'a, M> {
        let size = standard::text(scale::TEXT_SM);
        let line = theme::line_h(size);
        let icon = self.icon.unwrap_or(match self.tone {
            Tone::Danger => Icon::FAILED,
            Tone::Warning => Icon::WARNING,
            Tone::Live => Icon::DONE,
            _ => Icon::INFO,
        });
        let side = scale::SPACE_4;
        // The icon, the cross and the first line of the words are level, however many lines there are.
        let first = |part: Element<'a, M>| container(part).center_y(line.max(side));
        let words = text(self.words)
            .size(size)
            .font(theme::font_bold())
            .color(inks.words);
        let above = ((side - line) / 2.0).max(0.0);
        let mut said = column![container(words).padding(iced::Padding::ZERO.top(above))]
            .spacing(scale::SPACE_0_5)
            .width(Length::Fill);
        if let Some(body) = self.body {
            said = said.push(text(body).size(size).color(inks.quiet));
        }
        if !self.actions.is_empty() {
            let actions = Row::with_children(self.actions)
                .spacing(scale::SPACE_2)
                .align_y(Alignment::Center);
            said = said.push(container(actions).padding(iced::Padding::ZERO.top(scale::SPACE_1_5)));
        }
        let mut view = row![first(icon::view(icon, side, inks.mark)), said].spacing(scale::SPACE_2);
        if let Some((name, message)) = self.close {
            let cross = key(Icon::CLOSE)
                .size(crate::form::Size::Sm)
                .name(name)
                .on_press(message);
            view = view.push(first(cross.into()));
        }
        view.into()
    }
}

#[cfg(test)]
mod tests;
