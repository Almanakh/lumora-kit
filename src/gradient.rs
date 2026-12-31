//! Grounds that go from colour to colour: along a line, out of a point, or round it
//! (`linear-gradient`, `radial-gradient`, `conic-gradient` and their `repeating-` kind).
//!
//! ```ignore
//! // background: radial-gradient(circle closest-side at 30% 40%, gold, transparent)
//! let sun = radial([gold, Color::TRANSPARENT]).circle().reach(Reach::ClosestSide).at(0.3, 0.4);
//! // background: conic-gradient(from 90deg, red 0 25%, gold 0)
//! let pie = conic([stop(red).to(0.25), stop(gold).at(0.25)]).from(90.0);
//! let card = sun.behind(content).radius(scale::ROUNDED_LG);
//! ```
//!
//! iced itself draws a line of up to eight colours (`iced::gradient`), and that is the cheap one: take it
//! where it is enough. A gradient of this module is a picture, made once for a size and kept while the size
//! stays. One larger than half a million points of the screen is made smaller and drawn out, so it costs no
//! more than that; a sharp edge in it is then softer by a point or two.

use std::cell::RefCell;

use iced::advanced::image::{FilterMethod, Handle, Image, Renderer as _};
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::border::Radius;
use iced::{Color, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};

pub use lumora_fx::Picture;

pub use crate::blend::{Hue, Space};

use crate::blend::between;
use crate::standard;

/// Where a stop is on the way.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Place {
    /// In shares of the whole way.
    Share(f32),
    /// In points from its beginning.
    Points(f32),
}

/// A colour on the way of a gradient, or a hint between two ([`hint`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stop {
    /// None is a hint.
    color: Option<Color>,
    at: Option<Place>,
    to: Option<Place>,
}

/// A colour on the way. Where nothing is said the first one is at the beginning, the last at the end and
/// those between them evenly between their neighbours.
pub fn stop(color: Color) -> Stop {
    Stop {
        color: Some(color),
        at: None,
        to: None,
    }
}

/// The place where the colour is halfway between its two neighbours, in shares of the whole way.
pub fn hint(share: f32) -> Stop {
    Stop {
        color: None,
        at: Some(Place::Share(share)),
        to: None,
    }
}

impl Stop {
    /// Its place in shares of the way: 0 is the beginning, 1 the end, and it may lie beyond both. For
    /// [`conic`] the way is one turn.
    pub fn at(mut self, share: f32) -> Self {
        self.at = Some(Place::Share(share));
        self
    }

    /// Its place in points from the beginning. Not for [`conic`].
    pub fn points(mut self, points: f32) -> Self {
        self.at = Some(Place::Points(points));
        self
    }

    /// Its place on the circle of [`conic`], in degrees.
    pub fn degrees(self, degrees: f32) -> Self {
        self.at(degrees / 360.0)
    }

    /// It stays the same up to this share of the way (`red 0 25%`). A colour that starts where the one
    /// before it ends makes a sharp edge.
    pub fn to(mut self, share: f32) -> Self {
        self.at.get_or_insert(Place::Share(0.0));
        self.to = Some(Place::Share(share));
        self
    }

    /// The same in points.
    pub fn to_points(mut self, points: f32) -> Self {
        self.at.get_or_insert(Place::Points(0.0));
        self.to = Some(Place::Points(points));
        self
    }
}

impl From<Color> for Stop {
    fn from(color: Color) -> Self {
        stop(color)
    }
}

impl From<(Color, f32)> for Stop {
    fn from((color, share): (Color, f32)) -> Self {
        stop(color).at(share)
    }
}

/// Where a [`linear`] gradient goes.
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(missing_docs, reason = "the names say it")]
#[non_exhaustive]
pub enum Toward {
    Top,
    TopRight,
    Right,
    BottomRight,
    Bottom,
    BottomLeft,
    Left,
    TopLeft,
    /// Degrees by the clock: 0 goes up, 90 to the right.
    Degrees(f32),
}

impl From<f32> for Toward {
    fn from(degrees: f32) -> Self {
        Self::Degrees(degrees)
    }
}

/// How far a [`radial`] gradient goes from its middle.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[allow(missing_docs, reason = "the names say it")]
#[non_exhaustive]
pub enum Reach {
    ClosestSide,
    ClosestCorner,
    FarthestSide,
    #[default]
    FarthestCorner,
    /// So many points across and down; a circle takes the first.
    Points(f32, f32),
    /// The same in shares of the width and of the height.
    Shares(f32, f32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    Linear(Toward),
    Radial { circle: bool, reach: Reach },
    Conic { from: f32 },
}

/// A ground that goes from colour to colour; see the [module](self).
#[derive(Debug, Clone, PartialEq)]
#[must_use]
pub struct Gradient {
    shape: Shape,
    stops: Vec<Stop>,
    middle: Point,
    space: Space,
    repeating: bool,
}

fn gradient(shape: Shape, stops: impl IntoIterator<Item = impl Into<Stop>>) -> Gradient {
    Gradient {
        shape,
        stops: stops.into_iter().map(Into::into).collect(),
        middle: Point::new(0.5, 0.5),
        space: Space::Srgb,
        repeating: false,
    }
}

/// Along a line, from one edge or corner to the other (`linear-gradient`). With any number of colours, in
/// any [`Space`], repeated; for two to eight colours and no more, `iced::gradient::Linear` is cheaper.
#[doc(alias("linear-gradient", "repeating-linear-gradient"))]
pub fn linear(
    toward: impl Into<Toward>,
    stops: impl IntoIterator<Item = impl Into<Stop>>,
) -> Gradient {
    gradient(Shape::Linear(toward.into()), stops)
}

/// Out of a point (`radial-gradient`): an ellipse as wide and high as the box asks, until told otherwise.
#[doc(alias("radial-gradient", "repeating-radial-gradient"))]
pub fn radial(stops: impl IntoIterator<Item = impl Into<Stop>>) -> Gradient {
    let shape = Shape::Radial {
        circle: false,
        reach: Reach::default(),
    };
    gradient(shape, stops)
}

/// Round a point, by the clock from the top (`conic-gradient`): a wheel of colours, a pie, a knob.
#[doc(alias("conic-gradient", "repeating-conic-gradient", "pie"))]
pub fn conic(stops: impl IntoIterator<Item = impl Into<Stop>>) -> Gradient {
    gradient(Shape::Conic { from: 0.0 }, stops)
}

impl Gradient {
    /// The middle of a radial or a conic one, in shares of the box (`at 30% 40%`).
    pub fn at(mut self, x: f32, y: f32) -> Self {
        self.middle = Point::new(x, y);
        self
    }

    /// A radial one is a circle whatever the box is.
    pub fn circle(mut self) -> Self {
        if let Shape::Radial { circle, .. } = &mut self.shape {
            *circle = true;
        }
        self
    }

    /// How far a radial one goes: at the end of its way is the last colour, and it stays beyond.
    pub fn reach(mut self, how: Reach) -> Self {
        if let Shape::Radial { reach, .. } = &mut self.shape {
            *reach = how;
        }
        self
    }

    /// Where a conic one begins, in degrees by the clock from the top (`from 90deg`).
    pub fn from(mut self, degrees: f32) -> Self {
        if let Shape::Conic { from } = &mut self.shape {
            *from = degrees;
        }
        self
    }

    /// The colours start again after the last one (`repeating-linear-gradient` and the others).
    pub fn repeating(mut self) -> Self {
        self.repeating = true;
        self
    }

    /// Where the colours are mixed (`in oklch`).
    pub fn space(mut self, space: Space) -> Self {
        self.space = space;
        self
    }

    /// The gradient as a picture for a box of `size`, with `scale` points of the screen to one of it
    /// ([`standard::scale()`]). It goes over every point, so it is for once and not for every view.
    pub fn picture(&self, size: Size, scale: f32) -> Picture {
        let count = |side: f32| (side * scale).round().max(1.0) as u32;
        let (width, height) = (count(size.width), count(size.height));
        let way = Way::new(self, size);
        let line = Line::new(self, way.length, scale);
        let mut out = Vec::with_capacity(4 * width as usize * height as usize);
        let step = Vector::new(size.width / width as f32, size.height / height as f32);
        for row in 0..height {
            for column in 0..width {
                let point = Point::new((column as f32 + 0.5) * step.x, (row as f32 + 0.5) * step.y);
                out.extend(line.color(way.share(point)));
            }
        }
        Picture::from_rgba(width, height, out)
    }

    /// `content` with the gradient behind it, as large as it is.
    pub fn behind<'a, M>(self, content: impl Into<Element<'a, M>>) -> Ground<'a, M> {
        Ground {
            content: content.into(),
            gradient: self,
            radius: Radius::default(),
        }
    }
}

/// The way of a gradient in a box: how far along it a point is.
struct Way {
    kind: Kind,
    /// The length of it in points; for a turn there is none.
    length: f32,
}

enum Kind {
    Line { middle: Point, along: Vector },
    Rings { middle: Point, radius: Size },
    Turn { middle: Point, from: f32 },
}

impl Way {
    fn new(gradient: &Gradient, size: Size) -> Self {
        let middle = Point::new(
            gradient.middle.x * size.width,
            gradient.middle.y * size.height,
        );
        match gradient.shape {
            Shape::Linear(toward) => {
                let along = toward.along(size);
                let length = (size.width * along.x).abs() + (size.height * along.y).abs();
                Self {
                    kind: Kind::Line {
                        middle: Point::new(size.width / 2.0, size.height / 2.0),
                        along: along * (1.0 / length.max(f32::EPSILON)),
                    },
                    length,
                }
            }
            Shape::Radial { circle, reach } => {
                let radius = reach.radius(circle, middle, size);
                // A size of nothing is a hair, as in a browser: all of the box is beyond it.
                let some = |side: f32| side.max(1e-4);
                let radius = Size::new(some(radius.width), some(radius.height));
                Self {
                    length: radius.width,
                    kind: Kind::Rings { middle, radius },
                }
            }
            Shape::Conic { from } => Self {
                kind: Kind::Turn {
                    middle,
                    from: from / 360.0,
                },
                length: 0.0,
            },
        }
    }

    fn share(&self, point: Point) -> f32 {
        match self.kind {
            Kind::Line { middle, along } => {
                let off = point - middle;
                off.x * along.x + off.y * along.y + 0.5
            }
            Kind::Rings { middle, radius } => {
                let off = point - middle;
                (off.x / radius.width).hypot(off.y / radius.height)
            }
            Kind::Turn { middle, from } => {
                let off = point - middle;
                (off.x.atan2(-off.y) / std::f32::consts::TAU - from).rem_euclid(1.0)
            }
        }
    }
}

impl Toward {
    /// The direction, one point long. To a corner it goes so that the colour halfway joins the two others.
    fn along(self, size: Size) -> Vector {
        let corner = |x: f32, y: f32| {
            let long = size.width.hypot(size.height).max(f32::EPSILON);
            Vector::new(x * size.height / long, y * size.width / long)
        };
        match self {
            Self::Top => Vector::new(0.0, -1.0),
            Self::Right => Vector::new(1.0, 0.0),
            Self::Bottom => Vector::new(0.0, 1.0),
            Self::Left => Vector::new(-1.0, 0.0),
            Self::TopRight => corner(1.0, -1.0),
            Self::BottomRight => corner(1.0, 1.0),
            Self::BottomLeft => corner(-1.0, 1.0),
            Self::TopLeft => corner(-1.0, -1.0),
            Self::Degrees(degrees) => {
                let (sin, cos) = degrees.to_radians().sin_cos();
                Vector::new(sin, -cos)
            }
        }
    }
}

impl Reach {
    /// How far the ring at the end of the way is from `middle`, across and down.
    fn radius(self, circle: bool, middle: Point, size: Size) -> Size {
        let sides = [
            middle.x,
            size.width - middle.x,
            middle.y,
            size.height - middle.y,
        ];
        let [left, right, top, bottom] = sides.map(f32::abs);
        let near = Size::new(left.min(right), top.min(bottom));
        let far = Size::new(left.max(right), top.max(bottom));
        let round = |radius: f32| Size::new(radius, radius);
        // An ellipse through a corner has the sides of the one that touches the edges.
        let through = |to: Size| Size::new(to.width * 2.0_f32.sqrt(), to.height * 2.0_f32.sqrt());
        match (self, circle) {
            (Self::Points(across, _), true) => round(across),
            (Self::Points(across, down), false) => Size::new(across, down),
            (Self::Shares(across, _), true) => round(across * size.width),
            (Self::Shares(across, down), false) => {
                Size::new(across * size.width, down * size.height)
            }
            (Self::ClosestSide, true) => round(near.width.min(near.height)),
            (Self::FarthestSide, true) => round(far.width.max(far.height)),
            (Self::ClosestCorner, true) => round(near.width.hypot(near.height)),
            (Self::FarthestCorner, true) => round(far.width.hypot(far.height)),
            (Self::ClosestSide, false) => near,
            (Self::FarthestSide, false) => far,
            (Self::ClosestCorner, false) => through(near),
            (Self::FarthestCorner, false) => through(far),
        }
    }
}

/// The colours along the way, counted once: a point only looks its own up.
struct Line {
    colors: Vec<[u8; 4]>,
    from: f32,
    length: f32,
    repeating: bool,
}

impl Line {
    fn new(gradient: &Gradient, length: f32, scale: f32) -> Self {
        let stops = placed(&gradient.stops, length);
        let (from, to) = match (stops.first(), stops.last()) {
            (Some(first), Some(last)) => (first.at, last.at),
            _ => (0.0, 0.0),
        };
        // Four for every point of the screen along the way; a circle is taken as one of a large box. Not
        // few even for a short way: a colour the screen has not is cut off all of a sudden.
        let points = if length > 0.0 {
            length * scale * (to - from)
        } else {
            0.0
        };
        let count = (4.0 * points).clamp(4096.0, 16_384.0) as usize;
        let space = gradient.space;
        let whole = to - from;
        let colors = (0..count)
            .map(|at| {
                let share = from + whole * (at as f32 + 0.5) / count as f32;
                color(&stops, share, space).into_rgba8()
            })
            .collect();
        let ends = [stops.first(), stops.last()];
        let ends = ends.map(|stop| stop.map_or(Color::TRANSPARENT, |stop| stop.color));
        let mut line = Self {
            colors,
            from,
            length: whole,
            repeating: gradient.repeating,
        };
        // Before the first and after the last colour it is exactly that.
        line.colors.insert(0, ends[0].into_rgba8());
        line.colors.push(ends[1].into_rgba8());
        line
    }

    fn color(&self, share: f32) -> [u8; 4] {
        let last = self.colors.len() - 1;
        let mut off = share - self.from;
        if self.length <= f32::EPSILON {
            // All the colours in one place: the first before it, the last after it.
            return self.colors[if off < 0.0 && !self.repeating {
                0
            } else {
                last
            }];
        }
        if self.repeating {
            off = off.rem_euclid(self.length);
        }
        let at = off / self.length;
        match () {
            () if at < 0.0 => self.colors[0],
            () if at >= 1.0 => self.colors[last],
            () => self.colors[1 + (at * (last - 1) as f32) as usize],
        }
    }
}

/// A colour with its place known, and the hint on the way to the next one.
struct Placed {
    color: Color,
    at: f32,
    /// Where the half of the way to the next colour is, in shares of that way.
    half: Option<f32>,
}

/// The stops with every place said, none before the one ahead of it.
fn placed(stops: &[Stop], length: f32) -> Vec<Placed> {
    let share = |place: Place| match place {
        Place::Share(share) => share,
        Place::Points(points) => points / length.max(f32::EPSILON),
    };
    // A colour that stays the same for a while is two of it.
    let mut all: Vec<(Option<Color>, Option<f32>)> = Vec::with_capacity(stops.len() + 2);
    for stop in stops {
        all.push((stop.color, stop.at.map(share)));
        if let Some(to) = stop.to {
            all.push((stop.color, Some(share(to))));
        }
    }
    let count = all.len();
    if let Some((_, first)) = all.first_mut() {
        first.get_or_insert(0.0);
    }
    if let Some((_, last)) = all.last_mut() {
        last.get_or_insert(1.0);
    }
    let mut most = f32::NEG_INFINITY;
    for at in all.iter_mut().filter_map(|(_, at)| at.as_mut()) {
        most = most.max(*at);
        *at = most;
    }
    // Those with no place stand evenly between the two that have one.
    let mut known = 0;
    for next in 1..count {
        let Some(to) = all[next].1 else { continue };
        let from = all[known].1.unwrap_or(0.0);
        let step = (to - from) / (next - known) as f32;
        for (count, (_, at)) in all[known + 1..next].iter_mut().enumerate() {
            *at = Some(from + step * (count + 1) as f32);
        }
        known = next;
    }
    let mut out: Vec<Placed> = Vec::with_capacity(count);
    let mut hint = None;
    for (color, at) in all {
        let at = at.unwrap_or(0.0);
        let Some(color) = color else {
            hint = Some(at);
            continue;
        };
        if let (Some(hint), Some(before)) = (hint.take(), out.last_mut()) {
            let way = at - before.at;
            before.half = (way > 0.0).then_some((hint - before.at) / way);
        }
        out.push(Placed {
            color,
            at,
            half: None,
        });
    }
    out
}

/// The colour at `share` of the way.
fn color(stops: &[Placed], share: f32, space: Space) -> Color {
    let next = stops.partition_point(|stop| stop.at <= share);
    let (Some(from), Some(to)) = (stops.get(next.wrapping_sub(1)), stops.get(next)) else {
        let end = if next == 0 {
            stops.first()
        } else {
            stops.last()
        };
        return end.map_or(Color::TRANSPARENT, |stop| stop.color);
    };
    let mut way = (share - from.at) / (to.at - from.at);
    if let Some(half) = from.half {
        way = match () {
            () if half <= 0.0 => 1.0,
            () if half >= 1.0 => 0.0,
            () => way.powf(0.5_f32.ln() / half.ln()),
        };
    }
    space.give(between(
        space.take(from.color),
        space.take(to.color),
        way,
        space.hue(),
    ))
}

/// Something with a gradient behind it; see [`Gradient::behind`]. Becomes an element with `into()`.
#[must_use]
pub struct Ground<'a, M> {
    content: Element<'a, M>,
    gradient: Gradient,
    radius: Radius,
}

impl<M> Ground<'_, M> {
    /// The corners of the ground.
    pub fn radius(mut self, radius: impl Into<Radius>) -> Self {
        self.radius = radius.into();
        self
    }
}

/// The picture made last.
#[derive(Default)]
struct Kept(RefCell<Option<Made>>);

/// A picture, with what it was made for.
struct Made {
    gradient: Gradient,
    radius: Radius,
    size: Size<u32>,
    handle: Handle,
}

/// `picture` with round corners, `radius` in its own points. They are cut in the picture and not asked of
/// the renderer: the one that draws without a graphics card leaves the corners of a picture square.
fn rounded(picture: Picture, radius: Radius) -> Picture {
    let (width, height) = (picture.width as f32, picture.height as f32);
    let [top_left, top_right, bottom_right, bottom_left] =
        <[f32; 4]>::from(radius).map(|corner| corner.max(0.0));
    // Corners that meet are made smaller together, as in CSS.
    let fit = [
        width / (top_left + top_right),
        width / (bottom_left + bottom_right),
        height / (top_left + bottom_left),
        height / (top_right + bottom_right),
    ];
    let fit = fit.into_iter().fold(1.0, f32::min);
    let mut points = picture.pixels().to_vec();
    let corners = [
        (top_left, false, false),
        (top_right, true, false),
        (bottom_right, true, true),
        (bottom_left, false, true),
    ];
    for (radius, right, bottom) in corners {
        let radius = radius * fit;
        let side = |of: u32| (radius.ceil() as u32).min(of);
        for row in 0..side(picture.height) {
            for column in 0..side(picture.width) {
                let far = |at: u32| (radius - at as f32 - 0.5).max(0.0);
                let inside = (radius - far(row).hypot(far(column)) + 0.5).clamp(0.0, 1.0);
                let x = if right {
                    picture.width - 1 - column
                } else {
                    column
                };
                let y = if bottom {
                    picture.height - 1 - row
                } else {
                    row
                };
                let alpha = &mut points[4 * (y as usize * picture.width as usize + x as usize) + 3];
                *alpha = (f32::from(*alpha) * inside).round() as u8;
            }
        }
    }
    Picture::from_rgba(picture.width, picture.height, points)
}

/// No picture is larger, in points of the screen: up to here the renderer takes one within the frame.
const MOST: f32 = 500_000.0;

impl<M> Ground<'_, M> {
    /// The picture for a box of `size`: the one that is kept, if it is of this gradient and this size.
    fn ready(&self, kept: &Kept, size: Size) -> Option<Handle> {
        let mut scale = standard::scale();
        let points = size.width * scale * size.height * scale;
        if points > MOST {
            scale *= (MOST / points).sqrt();
        }
        let count = |side: f32| (side * scale).round() as u32;
        let wanted = Size::new(count(size.width), count(size.height));
        if wanted.width == 0 || wanted.height == 0 {
            return None;
        }
        let mut kept = kept.0.borrow_mut();
        let ready = kept.take().filter(|made| {
            made.gradient == self.gradient && made.radius == self.radius && made.size == wanted
        });
        let made = kept.insert(ready.unwrap_or_else(|| {
            let mut picture = self.gradient.picture(size, scale);
            if self.radius != Radius::default() {
                picture = rounded(picture, self.radius * scale);
            }
            Made {
                gradient: self.gradient.clone(),
                radius: self.radius,
                size: wanted,
                handle: picture.handle,
            }
        }));
        Some(made.handle.clone())
    }
}

impl<M> Widget<M, Theme, Renderer> for Ground<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        (self.content.as_widget_mut()).layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        (self.content.as_widget_mut()).operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        (self.content.as_widget()).mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = standard::snap_rect(layout.bounds());
        let Some(seen) = bounds.intersection(viewport) else {
            return;
        };
        if let Some(handle) = self.ready(tree.state.downcast_ref(), bounds.size()) {
            renderer.draw_image(
                Image {
                    handle,
                    filter_method: FilterMethod::Linear,
                    rotation: iced::Radians(0.0),
                    border_radius: Radius::default(),
                    opacity: 1.0,
                    snap: true,
                },
                bounds,
                seen,
            );
        }
        // Within one layer a renderer draws plates before pictures: those of the content would be under
        // the ground.
        renderer::Renderer::with_layer(renderer, *viewport, |renderer| {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
            );
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        (self.content.as_widget_mut()).overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, M: 'a> From<Ground<'a, M>> for Element<'a, M> {
    fn from(ground: Ground<'a, M>) -> Self {
        Element::new(ground)
    }
}

#[cfg(test)]
mod tests;
