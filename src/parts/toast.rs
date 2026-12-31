//! Toasts: a few words at a corner of the window about what has just happened. They come by themselves,
//! stay long enough to be read and go; none of them stops the work.
//!
//! The application holds the list and hears when one is gone:
//!
//! ```ignore
//! let said = self.said.iter().map(|it| {
//!     toast(it.number, "The page is deleted").action("Undo", Message::Undo(it.number))
//! });
//! toasts(self.page(), said, Message::Gone)
//! ```
//!
//! The time of a toast goes only while it is seen, and stands while the mouse is over the pile or Tab has
//! come to a button in it: who reads or aims at a button is not hurried. Of a long list the first few are seen, and the rest wait for their turn.
//!
//! The plate is that of a [tip](crate::tip), as large as a menu; what is said on it is that of an
//! [`alert`](super::alert), which stays in the page. Words in the line at the foot of the window are
//! [`status`](super::status).

use std::collections::HashMap;
use std::time::{Duration, Instant};

use iced::widget::{Column, container, opaque, stack};
use iced::{Element, Event, Length, window};

use crate::form;
use crate::icon::Icon;
use crate::ink;
use crate::layer::EDGE;
use crate::meaning::meant;
use crate::motion;
use crate::parts::alert::{Inks, Said};
use crate::parts::status::PASSING;
use crate::parts::surface;
use crate::parts::word::word;
use crate::standard::scale;
use crate::state::Tone;
use crate::stateful::{Heard, Stateful, stateful};
use crate::theme;

/// How wide a toast is: a line of some forty letters.
const WIDTH: f32 = 20.0 * scale::SPACE_4;
/// How many are seen at once.
const MOST: usize = 4;

/// One toast; see the [module](self).
#[derive(Debug, Clone)]
#[must_use]
pub struct Toast<M> {
    key: u64,
    words: String,
    body: Option<String>,
    tone: Tone,
    icon: Option<Icon>,
    action: Option<(String, M)>,
    /// `None` — by how much there is to read, zero — for ever.
    lasts: Option<Duration>,
}

/// A toast that says `words`. `key` tells it from the others and never comes again: a number that grows
/// with every toast.
#[doc(alias("snackbar", "notification"))]
pub fn toast<M>(key: u64, words: impl Into<String>) -> Toast<M> {
    Toast {
        key,
        words: words.into(),
        body: None,
        tone: Tone::Neutral,
        icon: None,
        action: None,
        lasts: None,
    }
}

impl<M> Toast<M> {
    /// What kind of news it is: it picks the icon and its colour.
    pub fn tone(self, tone: Tone) -> Self {
        Self { tone, ..self }
    }

    /// Words under the first ones.
    pub fn body(self, words: impl Into<String>) -> Self {
        Self {
            body: Some(words.into()),
            ..self
        }
    }

    /// Another icon than that of its tone.
    pub fn icon(self, icon: Icon) -> Self {
        Self {
            icon: Some(icon),
            ..self
        }
    }

    /// A button on it. It says `message`, and the toast goes.
    pub fn action(self, words: impl Into<String>, message: M) -> Self {
        Self {
            action: Some((words.into(), message)),
            ..self
        }
    }

    /// How long it is seen. Not said, it is 4 seconds, and twice that where there is more to read or
    /// something to press.
    pub fn lasts(self, long: Duration) -> Self {
        Self {
            lasts: Some(long),
            ..self
        }
    }

    /// It does not go by itself.
    pub fn stays(self) -> Self {
        self.lasts(Duration::ZERO)
    }

    /// The key it was given: the one [`toasts`] says when it is gone.
    pub fn key(&self) -> u64 {
        self.key
    }

    /// How long it is seen; `None` — until it is closed.
    fn life(&self) -> Option<Duration> {
        match self.lasts {
            Some(Duration::ZERO) => None,
            Some(long) => Some(long),
            None if self.body.is_some() || self.action.is_some() => Some(2 * PASSING),
            None => Some(PASSING),
        }
    }
}

/// The corner the toasts stand in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
#[allow(missing_docs, reason = "the names say it")]
pub enum Corner {
    TopLeft,
    Top,
    TopRight,
    BottomLeft,
    Bottom,
    #[default]
    BottomRight,
}

/// A page with toasts over it; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct Toasts<'a, M> {
    page: Element<'a, M>,
    pile: Pile<'a, M>,
    room: iced::Padding,
}

/// `page` with `said` over it, the oldest first. A toast whose time is over, or that is closed, says
/// `on_gone` with its key once: take it off the list then.
pub fn toasts<'a, M: 'a>(
    page: impl Into<Element<'a, M>>,
    said: impl IntoIterator<Item = Toast<M>>,
    on_gone: impl Fn(u64) -> M + 'a,
) -> Toasts<'a, M> {
    Toasts {
        page: page.into(),
        pile: Pile {
            said: said.into_iter().collect(),
            on_gone: Box::new(on_gone),
            corner: Corner::default(),
            most: MOST,
            close: "Close".to_owned(),
        },
        room: iced::Padding::new(EDGE),
    }
}

impl<M> Toasts<'_, M> {
    /// The corner they stand in, the lower right one by default. The newest is the nearest to the edge.
    pub fn corner(mut self, corner: Corner) -> Self {
        self.pile.corner = corner;
        self
    }

    /// How many are seen at once; the others wait, and their time does not go yet.
    pub fn most(mut self, count: usize) -> Self {
        self.pile.most = count.max(1);
        self
    }

    /// The name of the cross, in the language of the application.
    pub fn close_name(mut self, name: impl Into<String>) -> Self {
        self.pile.close = name.into();
        self
    }

    /// From the edges of the page to the toasts: more where a bar stands there.
    pub fn padding(mut self, room: impl Into<iced::Padding>) -> Self {
        self.room = room.into();
        self
    }
}

impl<'a, M: Clone + 'a> From<Toasts<'a, M>> for Element<'a, M> {
    fn from(part: Toasts<'a, M>) -> Self {
        let corner = part.pile.corner;
        let place = container(stateful(part.pile))
            .padding(part.room)
            .width(Length::Fill)
            .height(Length::Fill);
        let place = match corner {
            Corner::TopLeft | Corner::BottomLeft => place.align_left(Length::Fill),
            Corner::Top | Corner::Bottom => place.center_x(Length::Fill),
            Corner::TopRight | Corner::BottomRight => place.align_right(Length::Fill),
        };
        let place = if corner.above() {
            place.align_top(Length::Fill)
        } else {
            place.align_bottom(Length::Fill)
        };
        stack![part.page, place]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Corner {
    fn above(self) -> bool {
        matches!(self, Self::TopLeft | Self::Top | Self::TopRight)
    }
}

/// The toasts one over another, with the time each has been seen.
struct Pile<'a, M> {
    said: Vec<Toast<M>>,
    on_gone: Box<dyn Fn(u64) -> M + 'a>,
    corner: Corner,
    most: usize,
    close: String,
}

/// What the pile remembers.
#[derive(Default)]
pub(crate) struct Kept {
    seen: HashMap<u64, Seen>,
    /// The moment the times were last counted to; `None` while they stand.
    counted: Option<Instant>,
    /// The mouse is over the pile, or the keyboard is in it.
    held: bool,
}

#[derive(Default)]
struct Seen {
    age: Duration,
    /// Its end is said, and the application has not taken it off the list yet.
    gone: bool,
}

/// What a toast says.
#[derive(Clone)]
pub(crate) enum Act<M> {
    Close(u64),
    Press(u64, M),
}

impl<M> Pile<'_, M> {
    fn seen(&self) -> impl Iterator<Item = &Toast<M>> {
        self.said.iter().take(self.most)
    }

    fn end(&self, kept: &mut Kept, key: u64) -> Option<M> {
        let seen = kept.seen.entry(key).or_default();
        (!std::mem::replace(&mut seen.gone, true)).then(|| (self.on_gone)(key))
    }
}

impl<'a, M: Clone + 'a> Stateful<'a, M> for Pile<'a, M> {
    type State = Kept;
    type Event = Act<M>;

    fn begin(&self) -> Kept {
        Kept::default()
    }

    fn renew(&self, kept: &mut Kept) {
        (kept.seen).retain(|key, _| self.said.iter().any(|toast| toast.key == *key));
    }

    fn view(&self, _kept: &Kept) -> Element<'a, Act<M>> {
        let mut plates: Vec<_> = self.seen().map(|toast| toast.view(&self.close)).collect();
        if self.corner.above() {
            plates.reverse();
        }
        Column::with_children(plates).spacing(scale::SPACE_2).into()
    }

    fn update(&self, kept: &mut Kept, act: Act<M>, shell: &mut iced::advanced::Shell<'_, M>) {
        let key = match act {
            Act::Close(key) => key,
            Act::Press(key, message) => {
                shell.publish(message);
                key
            }
        };
        if let Some(gone) = self.end(kept, key) {
            shell.publish(gone);
        }
    }

    fn hear(
        &self,
        kept: &mut Kept,
        heard: &Heard<'_>,
        shell: &mut iced::advanced::Shell<'_, M>,
    ) -> bool {
        let held = heard.over || heard.focused;
        if kept.held != held {
            kept.held = held;
            shell.request_redraw();
        }
        if !matches!(
            heard.event,
            Event::Window(window::Event::RedrawRequested(_))
        ) {
            return false;
        }
        let now = motion::now();
        let passed = kept
            .counted
            .map_or(Duration::ZERO, |last| now.saturating_duration_since(last));
        kept.counted = (!kept.held && !self.said.is_empty()).then_some(now);
        let mut next: Option<Duration> = None;
        for toast in self.seen() {
            let seen = kept.seen.entry(toast.key).or_default();
            seen.age += passed;
            let Some(life) = toast.life().filter(|_| !seen.gone) else {
                continue;
            };
            let left = life.saturating_sub(seen.age);
            if left.is_zero() {
                seen.gone = true;
                shell.publish((self.on_gone)(toast.key));
            } else {
                next = Some(next.map_or(left, |next| next.min(left)));
            }
        }
        // One frame when the next of them is over, and none till then.
        if let (Some(left), false) = (next, kept.held) {
            shell.request_redraw_at(now + left);
        }
        false
    }
}

impl<M: Clone> Toast<M> {
    fn view<'a>(&self, close: &str) -> Element<'a, Act<M>>
    where
        M: 'a,
    {
        let skin = surface::toast_skin();
        let mut said = Said::new(self.words.clone().into());
        said.tone = self.tone;
        said.body = self.body.clone().map(Into::into);
        said.icon = self.icon;
        said.close = Some((close.to_owned().into(), Act::Close(self.key)));
        if let Some((words, message)) = &self.action {
            let press = Act::Press(self.key, message.clone());
            said.actions
                .push(word(words).size(form::Size::Sm).on_press(press).into());
        }
        let meaning = said.meaning();
        let mark = crate::scheme::with(|look| self.tone.colour(look));
        let inks = Inks {
            words: theme::text(),
            quiet: ink::fit(theme::text_dim(), &[skin.fill], ink::TEXT_MIN),
            mark: mark.unwrap_or_else(theme::text_dim),
        };
        let inset = skin.inset();
        let content = container(said.view(inks))
            .width(WIDTH)
            .padding([scale::SPACE_2 - inset.y, scale::SPACE_3 - inset.x]);
        meant(opaque(surface::surface(content, skin)), meaning)
    }
}

#[cfg(test)]
mod tests;
