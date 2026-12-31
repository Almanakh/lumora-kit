//! A place for what is dragged with the mouse (`:drop-target`), and the mark of where it will be:
//! one look for every such place of a window, in a layout and on a canvas ([`on_canvas`]).
//!
//! - While something is dragged, a place that takes it waits in a dashed outline.
//! - Under the mouse the outline closes into the line of the selection: «here». What the drop does
//!   is told by the place itself, not by words ([`Drop`]).
//! - Between two rows the place is the gap: a line of the same thickness and colour ([`gap`]).
//!
//! What is dragged and what a drop does are the application's.

use iced::widget::canvas::{self, Canvas, Frame, Geometry};
use iced::widget::{container, space, stack};
use iced::{Color, Element, Length, Rectangle, Renderer, Theme, mouse};

use crate::canvas::{DASH, GhostLine};
use crate::chosen::{self, LINE_W};
use crate::motion::fade;
use crate::scheme as look;

/// The selection colour over what a drop takes the place of: its words are still read through it.
const REPLACE: f32 = 0.22;

/// What a drop does to the place under the mouse.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Drop {
    /// Something new stands here: an outline, empty inside.
    #[default]
    New,
    /// It takes the place of what is here: the place is lit whole.
    Replace,
}

/// `content` as a place for what is dragged. As high as its content; its width is the room it is given.
pub fn drop_place<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> DropPlace<'a, M> {
    DropPlace {
        content: content.into(),
        hot: false,
        drop: Drop::New,
        radius: 0.0,
    }
}

/// A place for what is dragged; built by chaining and turned into an element with `into()`.
pub struct DropPlace<'a, M> {
    content: Element<'a, M>,
    hot: bool,
    drop: Drop,
    radius: f32,
}

impl<M> DropPlace<'_, M> {
    /// What is dragged is over the place and is taken here when it is let go.
    #[must_use]
    pub fn hot(self, hot: bool) -> Self {
        Self { hot, ..self }
    }

    /// What the drop does here ([`Drop::New`] by itself).
    #[must_use]
    pub fn does(self, drop: Drop) -> Self {
        Self { drop, ..self }
    }

    /// The corners of the outline: those of `content`.
    #[must_use]
    pub fn radius(self, radius: f32) -> Self {
        Self { radius, ..self }
    }
}

impl<'a, M: 'a> From<DropPlace<'a, M>> for Element<'a, M> {
    fn from(place: DropPlace<'a, M>) -> Self {
        let DropPlace {
            content,
            hot,
            drop,
            radius,
        } = place;
        if !hot {
            let ink = look::with(chosen::waiting_dash);
            return stack![
                content,
                Canvas::new(Outline { ink, radius })
                    .width(Length::Fill)
                    .height(Length::Fill),
            ]
            .width(Length::Fill)
            .into();
        }
        let line = chosen::chosen().line;
        let fill = match drop {
            Drop::New => None,
            Drop::Replace => Some(fade(look::with(|look| look.materials.sel), REPLACE)),
        };
        // Over the content, not under it: a place with a ground of its own would hide them.
        stack![
            container(content).width(Length::Fill),
            container(space())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_: &Theme| container::Style {
                    background: fill.map(Into::into),
                    border: iced::Border {
                        color: line,
                        width: LINE_W,
                        radius: radius.into(),
                    },
                    ..container::Style::default()
                }),
        ]
        .width(Length::Fill)
        .into()
    }
}

/// The gap between two rows that takes what is dragged: a line across while it is `hot`, only its
/// room otherwise.
pub fn gap<'a, M: 'a>(hot: bool) -> Element<'a, M> {
    let line = chosen::chosen().line;
    container(space().height(LINE_W))
        .width(Length::Fill)
        .style(move |_: &Theme| container::Style {
            background: hot.then(|| line.into()),
            ..container::Style::default()
        })
        .into()
}

/// The dashed outline of a place, inside its bounds.
struct Outline {
    ink: Color,
    radius: f32,
}

impl<M> canvas::Program<M> for Outline {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let _canvas = crate::canvas::begin(bounds);
        let mut frame = Frame::new(renderer, bounds.size());
        crate::canvas::ghost(
            &mut frame,
            Rectangle::with_size(bounds.size()),
            self.radius.min(bounds.height / 2.0),
            self.ink,
            GhostLine::Bold(&DASH),
        );
        vec![frame.into_geometry()]
    }
}

/// The same marks for a canvas that draws its rows and blocks itself.
pub mod on_canvas {
    use iced::widget::canvas::Frame;
    use iced::{Color, Point, Rectangle, Size};

    use crate::canvas::{GhostLine, ghost, rounded};
    use crate::chosen::{self, LINE_W};
    use crate::motion::fade;
    use crate::scheme as look;

    /// The selection colour in a new block that has no colour of its own yet.
    const LIT: f32 = 0.32;

    /// What fills the outline.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Body {
        Empty,
        Lit,
        Colour(Color),
    }

    /// Where what is dragged will stand: the line of the selection inside `shape` with a hair of the
    /// panel beside it, so that the line is seen on a block of any colour.
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[must_use = "a place is seen once it is drawn"]
    pub struct Place {
        shape: Rectangle,
        radius: f32,
        body: Body,
        solid: bool,
    }

    impl Place {
        /// An outline, empty inside: something new in what is there.
        pub fn new(shape: Rectangle) -> Self {
            Self {
                shape,
                radius: 0.0,
                body: Body::Empty,
                solid: false,
            }
        }

        /// Its corners.
        pub fn radius(self, radius: f32) -> Self {
            Self { radius, ..self }
        }

        /// A block that will be of this `colour`, see-through as given.
        pub fn body(self, colour: Color) -> Self {
            Self {
                body: Body::Colour(colour),
                ..self
            }
        }

        /// A block that has no colour yet: lit with the selection.
        pub fn lit(self) -> Self {
            Self {
                body: Body::Lit,
                ..self
            }
        }

        /// It lies on a [`gap`] or over other blocks and hides what is under it.
        pub fn solid(self) -> Self {
            Self {
                solid: true,
                ..self
            }
        }

        /// Draws it.
        pub fn draw(self, frame: &mut Frame) {
            let shape = crate::standard::snap_canvas(self.shape);
            if shape.width <= 0.0 || shape.height <= 0.0 {
                return;
            }
            let (panel, sel) = look::with(|look| (look.colors.panel, look.materials.sel));
            let block = rounded(shape, self.radius);
            if self.solid {
                frame.fill(&block, panel);
            }
            match self.body {
                Body::Empty => {}
                Body::Lit => frame.fill(&block, fade(sel, LIT)),
                Body::Colour(colour) => frame.fill(&block, colour),
            }
            let hair = crate::standard::hair();
            let round = if self.radius > 0.0 {
                self.radius + hair
            } else {
                0.0
            };
            ghost(frame, shape.expand(hair), round, panel, GhostLine::Hair);
            let line = chosen::chosen().line;
            ghost(frame, shape, self.radius, line, GhostLine::Chosen);
            // The colour of the block may be as light as the line: a hair of the panel between them.
            if matches!(self.body, Body::Colour(_)) {
                let within = shape.shrink(LINE_W);
                let round = (self.radius - LINE_W).max(0.0);
                ghost(frame, within, round, panel, GhostLine::Hair);
            }
        }
    }

    /// The gap between two rows, a line `width` long from `x` with `y` in its middle.
    pub fn gap(frame: &mut Frame, x: f32, width: f32, y: f32) {
        frame.fill_rectangle(
            Point::new(x, y - LINE_W / 2.0),
            Size::new(width, LINE_W),
            chosen::chosen().line,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{self, Choice, Theme as Sample};

    /// The line of the place is told from the panel, whose hair is beside it, in either sample: so it
    /// is seen over any block.
    #[test]
    fn the_line_is_told_from_the_hair_beside_it() {
        for theme in Sample::EVERY {
            testing::update(|choice| {
                *choice = Choice {
                    theme,
                    ..Choice::default()
                };
            });
            let panel = look::with(|look| look.colors.panel);
            let seen = crate::ink::contrast(chosen::chosen().line, panel);
            assert!(seen >= crate::ink::GRAPHIC_MIN, "{theme:?}: {seen}");
        }
        testing::rebuild();
    }
}
