//! "Something is under way": a spinner and a busy line.
//!
//! The spinner is three quarters of a circle drawn with the icon line, one turn a second by the
//! window clock ([`crate::motion::now`]). In the quiet text tone (t2), never the accent: a wait is
//! not an action to take. With motion turned off ([`crate::motion::enabled`]) the arc stands
//! still. While it turns it asks for the next frame itself, so a window has nothing to tick.
//!
//! [`busy`] is the spinner with quiet words at its right, as "Loading…" in a row.

use std::cell::Cell;
use std::time::Instant;

use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::widget::canvas::{self, Frame, Path};
use iced::widget::row;
use iced::{
    Alignment, Color, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector,
    mouse, window,
};

use crate::standard::scale;
use crate::theme;

/// The size of a spinner in a row of text: the small icons of rows.
pub const SIZE: f32 = scale::SPACE_3;

/// The arc's radius in the 16 grid of icons: the circle of a dot or a knob icon.
const RING: f32 = 5.5;

thread_local! {
    /// The moment the first spinner was drawn: every spinner of the window turns together.
    static START: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// A spinner `size` points square.
#[doc(alias("loading", "loader"))]
pub fn spinner(size: f32) -> Spinner {
    Spinner { size, at: None }
}

/// The spinner and `words` at its right, both quiet: "Loading…", "Scanning plug-ins…".
pub fn busy<'a, M: 'a>(words: impl Into<String>) -> Element<'a, M> {
    line(spinner(SIZE), words)
}

/// The busy line with a given spinner (the sheets stop it at a known place).
#[doc(hidden)]
pub fn line<'a, M: 'a>(spinner: Spinner, words: impl Into<String>) -> Element<'a, M> {
    row![
        Element::from(spinner),
        crate::text::label(
            words,
            crate::standard::text(crate::standard::scale::TEXT_SM)
        )
        .color(theme::text_dim()),
    ]
    .spacing(scale::SPACE_2)
    .align_y(Alignment::Center)
    .into()
}

/// A spinner (see the module).
#[derive(Debug, Clone, Copy)]
pub struct Spinner {
    size: f32,
    /// A share of a turn to stand at, not the clock's (reference sheets).
    at: Option<f32>,
}

impl Spinner {
    /// Stands at the share `turn` of a turn instead of following the clock: a reference sheet is
    /// the same on every run.
    #[doc(hidden)]
    #[must_use]
    pub fn at(self, turn: f32) -> Self {
        Self {
            at: Some(turn),
            ..self
        }
    }

    /// The share of a turn now: 0 with motion turned off.
    fn turn() -> f32 {
        let now = crate::motion::now();
        // Stored in the cell itself: `get()` gives a copy, and a start kept only in the copy would
        // be "now" on every frame, an arc that never turns.
        let start = START.with(|start| {
            let at = start.get().unwrap_or(now);
            start.set(Some(at));
            at
        });
        if crate::motion::enabled() {
            now.saturating_duration_since(start).as_secs_f32().fract()
        } else {
            0.0
        }
    }
}

impl<'a, M: 'a> From<Spinner> for Element<'a, M> {
    fn from(spinner: Spinner) -> Self {
        Element::new(spinner)
    }
}

impl<M> Widget<M, Theme, Renderer> for Spinner {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.size), Length::Fixed(self.size))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, self.size, self.size)
    }

    fn update(
        &mut self,
        _tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        // Each drawn frame asks for the next one while the arc turns; a still arc asks for none.
        if let Event::Window(window::Event::RedrawRequested(_)) = event
            && self.at.is_none()
            && crate::motion::enabled()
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
        let bounds = layout.bounds();
        let side = bounds.width.min(bounds.height);
        let grid = side / 16.0;
        let scale = crate::standard::scale();
        let from = self.at.unwrap_or_else(Self::turn) * std::f32::consts::TAU;
        let mut frame = Frame::new(renderer, bounds.size());
        let arc = Path::new(|builder| {
            builder.arc(canvas::path::Arc {
                center: Point::new(bounds.width / 2.0, bounds.height / 2.0),
                radius: RING * grid,
                start_angle: iced::Radians(from),
                end_angle: iced::Radians(from + std::f32::consts::TAU * 0.75),
            });
        });
        frame.stroke(
            &arc,
            crate::icon::line_stroke(
                quiet(),
                crate::icon::full_line(crate::icon::line_of(crate::icon::LINE * grid * scale))
                    / scale,
            ),
        );
        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_geometry(frame.into_geometry());
        });
    }
}

/// The spinner's colour: the quiet text tone of the look.
fn quiet() -> Color {
    theme::text_dim()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With motion turned off the arc stands at the start of a turn; with it on, it moves with
    /// the clock and comes round in a second.
    #[test]
    fn the_arc_turns_once_a_second_and_stands_without_motion() {
        crate::motion::freeze_now();
        assert!(crate::motion::enabled());
        let first = Spinner::turn();
        crate::motion::advance(std::time::Duration::from_millis(250));
        let quarter = Spinner::turn();
        assert!(
            ((quarter - first).rem_euclid(1.0) - 0.25).abs() < 1e-3,
            "{first} to {quarter}"
        );
        crate::motion::advance(std::time::Duration::from_millis(750));
        assert!(
            (Spinner::turn() - first).abs() < 1e-3,
            "a whole turn comes round"
        );
        crate::testing::set_motion(false);
        assert_eq!(Spinner::turn(), 0.0);
        crate::testing::set_motion(true);
    }
}
