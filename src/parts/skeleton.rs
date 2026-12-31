//! A stand-in for what is still on its way: a pale shape as large as the picture, the line or the card
//! that will come, so nothing jumps when it does. All of them in a window grow paler and back together.
//!
//! ```ignore
//! row![skeleton(SIDE, SIDE).round(), skeleton::lines(3)]
//! ```
//!
//! With reduced motion they stand still. What takes less than a moment needs none; for a wait of which
//! nothing is known but that it is one, there is a [`spinner`](super::spinner).

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::widget::{Column, container};
use iced::{Border, Element, Event, Length, Rectangle, Renderer, Size, Theme, mouse, window};
use std::time::Duration;

use crate::keyframes::{self, Ease, Repeat, keyframes};
use crate::standard::{self, scale};
use crate::{motion, scheme as look, theme};

/// Pale and back.
const BREATH: Duration = Duration::from_secs(2);
/// The least of its colour it comes to.
const PALE: f32 = 0.5;
/// The last line of a text is shorter, as the last line of a paragraph is.
const LAST: u16 = 3;
const WHOLE: u16 = 5;

/// A pale shape; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct Skeleton {
    width: Length,
    height: Length,
    radius: Option<f32>,
    round: bool,
    still: Option<Duration>,
}

/// A shape so wide and so high.
#[doc(alias("placeholder", "shimmer"))]
pub fn skeleton(width: impl Into<Length>, height: impl Into<Length>) -> Skeleton {
    Skeleton {
        width: width.into(),
        height: height.into(),
        radius: None,
        round: false,
        still: None,
    }
}

/// So many lines of a text, the last one shorter.
pub fn lines<'a, M: 'a>(count: usize) -> Element<'a, M> {
    lines_at(count, None)
}

/// [`lines`] at a moment of their breath (reference sheets).
#[doc(hidden)]
pub fn lines_at<'a, M: 'a>(count: usize, still: Option<Duration>) -> Element<'a, M> {
    let size = standard::text(scale::TEXT_SM);
    let line = |at: usize| {
        let bar = Skeleton {
            still,
            ..skeleton(Length::Fill, size * WORDS)
        };
        let bar = container(bar).center_y(theme::line_h(size));
        if at + 1 < count || count == 1 {
            return bar.width(Length::Fill).into();
        }
        let rest = iced::widget::space().width(Length::FillPortion(WHOLE - LAST));
        iced::widget::row![bar.width(Length::FillPortion(LAST)), rest].into()
    };
    Column::with_children((0..count).map(line)).into()
}

/// How much of a line's height its letters take.
const WORDS: f32 = 0.75;

impl Skeleton {
    /// A circle, or a bar with round ends.
    pub fn round(self) -> Self {
        Self {
            round: true,
            ..self
        }
    }

    /// Its corners, those of a row otherwise.
    pub fn radius(self, radius: f32) -> Self {
        Self {
            radius: Some(radius),
            ..self
        }
    }

    /// Stands at the moment `at` of its breath instead of following the clock.
    #[doc(hidden)]
    pub fn at(self, at: Duration) -> Self {
        Self {
            still: Some(at),
            ..self
        }
    }
}

impl<M> Widget<M, Theme, Renderer> for Skeleton {
    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, self.width, self.height)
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
        if self.still.is_none()
            && motion::enabled()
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
        let breath = keyframes([(0.5, PALE)])
            .lasts(BREATH)
            .ease(Ease::EASE_IN_OUT)
            .repeat(Repeat::Forever);
        let light = match self.still {
            Some(at) => breath.value(at, &1.0),
            None if motion::enabled() => breath.value(keyframes::together(), &1.0),
            None => 1.0,
        };
        let half = bounds.width.min(bounds.height) / 2.0;
        let radius = match self.radius {
            _ if self.round => half,
            Some(radius) => radius.min(half),
            None => standard::LIST_ROW.live_r().min(half),
        };
        let quad = Quad {
            bounds,
            border: Border {
                radius: radius.into(),
                ..Border::default()
            },
            ..Quad::default()
        };
        let fill = look::with(|look| look.bar.track);
        renderer.fill_quad(quad, motion::fade(fill, light));
    }
}

impl<'a, M: 'a> From<Skeleton> for Element<'a, M> {
    fn from(part: Skeleton) -> Self {
        Element::new(part)
    }
}

#[cfg(test)]
mod tests;
