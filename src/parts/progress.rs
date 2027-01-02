//! How far something has come (`<progress>`): a bar that fills, or, while nobody knows how long it will
//! take, a piece of it that goes along the track (`:indeterminate`).
//!
//! ```ignore
//! progress(share).name("Uploading");
//! progress(None).name("Looking for printers");
//! ```
//!
//! The value is a share, 0 to 1. A round sign for "wait" beside a word is a
//! [`spinner`](super::spinner), a level that goes up and down a [`meter`](super::meter).

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Operation, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::{Border, Element, Event, Length, Rectangle, Renderer, Size, Theme, mouse, window};
use std::time::Duration;

use crate::keyframes::{self, Ease, Keyframes, Repeat, keyframes};
use crate::meaning::{Meaning, Role};
use crate::standard::{self, scale};
use crate::state::Tone;
use crate::{motion, scheme as look};

/// How long the piece takes from one end to the other.
const WAY: Duration = Duration::from_millis(1400);
/// The piece that goes along, in shares of the track.
const PIECE: f32 = 0.35;

/// A bar; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct Progress {
    share: Option<f32>,
    tone: Tone,
    name: String,
    width: Length,
    height: f32,
    /// A moment to stand at, not the clock's (reference sheets).
    still: Option<Duration>,
}

/// A bar filled to `share` of it; `None` — how much is left nobody knows.
#[doc(alias("progress_bar", "indeterminate", "loading"))]
pub fn progress(share: impl Into<Option<f32>>) -> Progress {
    Progress {
        share: share.into().map(|share| share.clamp(0.0, 1.0)),
        tone: Tone::Neutral,
        name: String::new(),
        width: Length::Fill,
        height: scale::SPACE_1,
        still: None,
    }
}

impl Progress {
    /// The colour of what is done: neutral until told otherwise, since blue is for what is chosen.
    pub fn tone(self, tone: Tone) -> Self {
        Self { tone, ..self }
    }

    /// What is under way, for a reader of the window.
    pub fn name(self, name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..self
        }
    }

    /// How wide it is, the whole room by default.
    pub fn width(self, width: impl Into<Length>) -> Self {
        Self {
            width: width.into(),
            ..self
        }
    }

    /// How thick it is.
    pub fn height(self, height: f32) -> Self {
        Self { height, ..self }
    }

    /// Stands at the moment `at` of its way instead of following the clock.
    #[doc(hidden)]
    pub fn at(self, at: Duration) -> Self {
        Self {
            still: Some(at),
            ..self
        }
    }

    /// From where to where the track is filled, in shares of it.
    fn filled(&self) -> (f32, f32) {
        if let Some(share) = self.share {
            return (0.0, share);
        }
        if self.still.is_none() && !motion::enabled() {
            // It says "under way" standing in the middle, where no value begins.
            return (0.5 - PIECE / 2.0, 0.5 + PIECE / 2.0);
        }
        let way: Keyframes<f32> = keyframes([(0.0, -PIECE), (1.0, 1.0)])
            .lasts(WAY)
            .ease(Ease::EASE_IN_OUT)
            .repeat(Repeat::Forever);
        let from = way.value(self.still.unwrap_or_else(keyframes::together), &0.0);
        (from.max(0.0), (from + PIECE).min(1.0))
    }
}

impl<M> Widget<M, Theme, Renderer> for Progress {
    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Fixed(self.height))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, self.width, self.height)
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let mut meaning = Meaning::new(Role::ProgressBar, self.name.as_str());
        if let Some(share) = self.share {
            meaning = meaning.value(format!("{:.0}%", share * 100.0));
        }
        meaning.tell(layout.bounds(), operation);
    }

    fn update(
        &mut self,
        _tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        let goes = self.share.is_none() && self.still.is_none() && motion::enabled();
        if goes
            && matches!(event, Event::Window(window::Event::RedrawRequested(_)))
            && layout.bounds().intersects(viewport)
        {
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = standard::snap_rect(layout.bounds());
        let (track, fill) = look::with(|look| {
            let own = self.tone.colour(look);
            (look.bar.track, own.unwrap_or_else(|| look.done()))
        });
        let radius = (bounds.height / 2.0).min(standard::LIST_ROW.live_r());
        let mut bar = |bounds: Rectangle, color| {
            let border = Border {
                radius: radius.into(),
                ..Border::default()
            };
            let quad = Quad {
                bounds,
                border,
                ..Quad::default()
            };
            renderer.fill_quad(quad, color);
        };
        bar(bounds, track);
        let (from, to) = self.filled();
        if to > from {
            let piece = Rectangle {
                x: bounds.x + from * bounds.width,
                width: (to - from) * bounds.width,
                ..bounds
            };
            bar(piece, fill);
        }
    }
}

impl<'a, M: 'a> From<Progress> for Element<'a, M> {
    fn from(part: Progress) -> Self {
        Element::new(part)
    }
}

#[cfg(test)]
mod tests;
