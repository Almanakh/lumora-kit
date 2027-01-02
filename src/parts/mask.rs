//! A part of which only a piece is seen: its edges fade away ([`fade`]), it is cut by a shape
//! ([`clip_path`]), or another element says where it is seen ([`mask`]).
//!
//! ```ignore
//! // .list { mask: linear-gradient(transparent, #000 24px calc(100% - 24px), transparent) }
//! fade(list).top(24.0).bottom(24.0)
//!
//! // .face { clip-path: circle() }
//! clip_path(photo, Shape::circle())
//! ```
//!
//! Each is a picture of its own in every frame, as every effect is: for a list, a photo or a title, and not
//! for every row of a list. A shadow of what is left is that of a box around it:
//! `frame(clip_path(photo, Shape::ellipse())).drop_shadow(scale::SHADOW_MD)`.

use std::rc::Rc;

use iced::advanced::layout::{self, Layout, Node};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Tree, Widget};
use iced::border::Radius;
use iced::widget::canvas::{Path, path};
use iced::{
    Background, Border, Color, Degrees, Element, Length, Padding, Point, Radians, Rectangle,
    Renderer, Size, Theme, Vector, gradient, mouse,
};

/// `content`, seen only where `by` is (`mask`, `mask-image`): whole where `by` is opaque, paler where it is
/// half clear, and not there where there is nothing of it. `by` is laid out in the room of the content: a
/// picture, an icon, words, a box with a gradient. Its colours mean nothing.
///
/// What is hidden is pressed as before, as in a browser.
#[doc(alias("mask-image", "mask-composite", "destination-in"))]
pub fn mask<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    by: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    iced::widget::mask(content, by).into()
}

/// `content` whose edges fade away: a list that goes on below, a line that is longer than its room. Nothing
/// fades until it is told how far: `.bottom(24.0)`.
#[doc(alias("fade-out", "mask-image", "scroll-shadow"))]
pub fn fade<'a, M>(content: impl Into<Element<'a, M>>) -> Fade<'a, M> {
    Fade {
        content: content.into(),
        edges: Padding::ZERO,
    }
}

/// Edges that fade away; see [`fade`]. Becomes an element with `into()`.
#[must_use]
pub struct Fade<'a, M> {
    content: Element<'a, M>,
    edges: Padding,
}

impl<M> Fade<'_, M> {
    /// The upper edge is clear, and `depth` points lower everything is whole.
    pub fn top(mut self, depth: f32) -> Self {
        self.edges.top = depth;
        self
    }

    /// The right edge.
    pub fn right(mut self, depth: f32) -> Self {
        self.edges.right = depth;
        self
    }

    /// The lower edge.
    pub fn bottom(mut self, depth: f32) -> Self {
        self.edges.bottom = depth;
        self
    }

    /// The left edge.
    pub fn left(mut self, depth: f32) -> Self {
        self.edges.left = depth;
        self
    }
}

impl<'a, M: 'a> From<Fade<'a, M>> for Element<'a, M> {
    fn from(fade: Fade<'a, M>) -> Self {
        let Padding {
            top,
            right,
            bottom,
            left,
        } = fade.edges;
        let mut content = fade.content;
        // One mask after another: in a corner both fade.
        for (first, last, turn) in [(top, bottom, 180.0), (left, right, 90.0)] {
            if first > 0.0 || last > 0.0 {
                let ramp = Stencil::Ramp {
                    first,
                    last,
                    turn: Degrees(turn).into(),
                };
                content = mask(content, Element::new(ramp));
            }
        }
        content
    }
}

/// The shape a part is cut by; see [`clip_path`].
#[must_use]
pub struct Shape<'a>(Kind<'a>);

/// A box with round corners in a room of the given size.
type Plate<'a> = Rc<dyn Fn(Size) -> (Rectangle, f32) + 'a>;

enum Kind<'a> {
    /// Its edge is smooth on every graphics card.
    Plate(Plate<'a>),
    Path(Box<dyn Fn(Size) -> Path + 'a>),
}

impl<'a> Shape<'a> {
    /// The largest circle in the middle of the room (`circle()`).
    pub fn circle() -> Self {
        Self(Kind::Plate(Rc::new(|room| {
            let side = room.width.min(room.height);
            let corner = Point::new((room.width - side) / 2.0, (room.height - side) / 2.0);
            (Rectangle::new(corner, Size::new(side, side)), side / 2.0)
        })))
    }

    /// An oval as large as the room (`ellipse()`).
    pub fn ellipse() -> Self {
        Self::path(|room| {
            let oval = path::arc::Elliptical {
                center: Point::new(room.width / 2.0, room.height / 2.0),
                radii: Vector::new(room.width / 2.0, room.height / 2.0),
                rotation: Radians(0.0),
                start_angle: Radians(0.0),
                end_angle: Radians(2.0 * std::f32::consts::PI),
            };
            Path::new(|path| path.ellipse(oval))
        })
    }

    /// A box `by` further in than the room, with the corners `radius` (`inset(8px round 12px)`).
    pub fn inset(by: impl Into<Padding>, radius: f32) -> Self {
        let by = by.into();
        Self(Kind::Plate(Rc::new(move |room| {
            let inside = Size::new(
                (room.width - by.left - by.right).max(0.0),
                (room.height - by.top - by.bottom).max(0.0),
            );
            (Rectangle::new(Point::new(by.left, by.top), inside), radius)
        })))
    }

    /// Straight lines from point to point, in shares of the room (`polygon(50% 0%, 100% 100%, 0% 100%)`):
    /// `Shape::polygon([(0.5, 0.0), (1.0, 1.0), (0.0, 1.0)])`.
    pub fn polygon(points: impl Into<Vec<(f32, f32)>>) -> Self {
        let points = points.into();
        Self::path(move |room| {
            let mut points =
                (points.iter()).map(|(x, y)| Point::new(x * room.width, y * room.height));
            Path::new(|path| {
                if let Some(first) = points.next() {
                    path.move_to(first);
                    points.for_each(|point| path.line_to(point));
                    path.close();
                }
            })
        })
    }

    /// Anything else (`path()`): the path for a room of the given size, from its corner. Without a graphics
    /// card its edge is smooth; with one, where the application is set to `antialiasing`.
    pub fn path(of: impl Fn(Size) -> Path + 'a) -> Self {
        Self(Kind::Path(Box::new(of)))
    }
}

/// `content` cut by a shape (`clip-path`). Past the shape it is not there for the mouse either: a round
/// button is pressed only inside of its circle.
///
/// A box with round corners needs no shape: `frame(…).radius(12.0).clip()`.
#[doc(alias("clip-path", "polygon", "crop"))]
pub fn clip_path<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    shape: Shape<'a>,
) -> Element<'a, M> {
    match shape.0 {
        Kind::Path(path) => iced::widget::clip_path(content, path).into(),
        Kind::Plate(plate) => {
            let stencil = Stencil::Plate(plate.clone());
            iced::widget::mask(content, Element::new(stencil))
                .hit(move |at, room| {
                    let (bounds, radius) = plate(room);
                    holds(bounds, radius, at)
                })
                .into()
        }
    }
}

/// Whether the box `bounds` with its round corners holds the point.
fn holds(bounds: Rectangle, radius: f32, at: Point) -> bool {
    let radius = radius.min(bounds.width / 2.0).min(bounds.height / 2.0);
    let inner = bounds.shrink(radius);
    let past = |at: f32, from: f32, size: f32| (from - at).max(at - from - size).max(0.0);
    let (x, y) = (
        past(at.x, inner.x, inner.width),
        past(at.y, inner.y, inner.height),
    );
    bounds.contains(at) && x.hypot(y) <= radius
}

/// What a part is seen through, as large as the part.
enum Stencil<'a> {
    /// Clear at the edges, `first` and `last` points deep, along a turn.
    Ramp {
        first: f32,
        last: f32,
        turn: Radians,
    },
    Plate(Plate<'a>),
}

impl<M> Widget<M, Theme, Renderer> for Stencil<'_> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> Node {
        Node::new(limits.max())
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
        let fill = |renderer: &mut Renderer, bounds, radius: f32, ground: Background| {
            let border = Border {
                radius: Radius::new(radius),
                ..Border::default()
            };
            renderer.fill_quad(
                Quad {
                    bounds,
                    border,
                    ..Quad::default()
                },
                ground,
            );
        };
        match self {
            Self::Plate(plate) => {
                let (inside, radius) = plate(bounds.size());
                let inside = inside + Vector::new(bounds.x, bounds.y);
                fill(renderer, inside, radius, Color::BLACK.into());
            }
            Self::Ramp { first, last, turn } => {
                let along = if turn.0 > 2.0 {
                    bounds.height
                } else {
                    bounds.width
                };
                if along <= 0.0 {
                    return;
                }
                // Where there is no room for both, they meet in the middle of what there is.
                let whole = (first + last).max(along);
                let (first, last) = (first / whole, last / whole);
                let mut ramp = gradient::Linear::new(*turn);
                if first > 0.0 {
                    ramp = ramp.add_stop(0.0, Color::TRANSPARENT);
                }
                ramp = ramp
                    .add_stop(first, Color::BLACK)
                    .add_stop(1.0 - last, Color::BLACK);
                if last > 0.0 {
                    ramp = ramp.add_stop(1.0, Color::TRANSPARENT);
                }
                fill(renderer, bounds, 0.0, ramp.into());
            }
        }
    }
}

#[cfg(test)]
mod tests;
