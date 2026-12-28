//! Icons as data: an [`Icon`] is an SVG path on a square grid — a line with round caps and joins, and
//! a fill. The application keeps its own icon set
//! and turns each of its icons into an `Icon`; the kit draws them and has a few of its own, the
//! ones any window needs: the four chevrons, a check, a cross, a plus, full screen in and out,
//! scissors, a window that opens apart, an eyedropper, a funnel and a star, empty and filled.
//!
//! Icons drawn on a canvas: [`parse`] turns a path string into lines and curves, [`view`] and
//! [`draw`] draw them.
//!
//! **On the pixels of the screen.** An icon is a handful of pixels, so a line a fraction of a pixel
//! off is a grey fringe. [`outline`] draws the same path anew for each scale of the window: the line
//! is a whole number of pixels wide, the ends of straight lines go to the pixel grid (between pixels
//! for an even line, to the middle of one for an odd line), the curves between them follow, and a
//! circle moves whole, by its centre, so it stays a circle.

use std::cell::{Cell, RefCell};

use iced::alignment::{Horizontal, Vertical};
use iced::widget::canvas::{self, Frame, Geometry, LineCap, LineJoin, Path, Stroke};
use iced::widget::{container, stack};
use iced::{Color, Element, Fill, Padding, Point, Rectangle, Renderer, Theme, mouse};

/// Line width of an icon 16 points large, before it is rounded to whole pixels: two pixels at 100,
/// 125 and 150 %, three at 175 and 200 %. It goes with the size on the screen and not with the grid
/// of the drawing, so icons of one size have one line.
pub const LINE: f32 = 1.6;

/// The size of an icon [`LINE`] is said for.
const LINE_AT: f32 = 16.0;

/// The five points of [`Icon::STAR`] and [`Icon::STAR_FILLED`].
const STAR_PATH: &str =
    "M8 2.5 9.53 6.3 13.61 6.58 10.47 9.2 11.47 13.17 8 11 4.53 13.17 5.53 9.2 2.39 6.58 6.47 6.3z";

/// The drawing of an icon: a grid (its side in SVG units), a stroked path and a filled path.
/// SVG `<circle>` and `<rect>` have to be written as path arcs and lines.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Drawing {
    /// Side of the square grid the path coordinates are given in.
    pub grid: f32,
    /// SVG path data drawn as a line; empty for none.
    pub line: &'static str,
    /// SVG path data that is filled; empty for none.
    pub fill: &'static str,
}

impl Drawing {
    /// Paths on a grid of side `grid`: one drawn as a line, one filled.
    pub const fn new(grid: f32, line: &'static str, fill: &'static str) -> Self {
        Self { grid, line, fill }
    }
}

/// An icon: its name (a key for caches and tests), its drawing, and whether it is drawn at its own
/// size whatever the place (the chevrons) rather than fitted to it.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Icon {
    /// Name of the icon, a key for caches and tests.
    pub id: &'static str,
    /// The paths to draw.
    pub shape: Drawing,
    /// Draw at the grid's own size instead of fitting the place.
    pub own_size: bool,
}

impl Icon {
    /// An icon fitted to its place.
    pub const fn new(id: &'static str, shape: Drawing) -> Self {
        Self {
            id,
            shape,
            own_size: false,
        }
    }
}

impl Icon {
    /// A line icon on a 16-unit grid.
    pub const fn line(id: &'static str, line: &'static str) -> Self {
        Self {
            id,
            shape: Drawing {
                grid: 16.0,
                line,
                fill: "",
            },
            own_size: false,
        }
    }

    const fn chevron(id: &'static str, line: &'static str) -> Self {
        Self {
            own_size: true,
            ..Self::line(id, line)
        }
    }

    /// The kit's chevrons: a 12-unit box and a 1.5 line in any place (`kit::parts::chevron`).
    pub const CHEVRON_RIGHT: Self = Self::chevron("chevron_right", "M6.5 5 9.5 8 6.5 11");
    /// Chevron pointing down.
    pub const CHEVRON_DOWN: Self = Self::chevron("chevron_down", "M11 6.5 8 9.5 5 6.5");
    /// Chevron pointing left.
    pub const CHEVRON_LEFT: Self = Self::chevron("chevron_left", "M9.5 11 6.5 8 9.5 5");
    /// Chevron pointing up.
    pub const CHEVRON_UP: Self = Self::chevron("chevron_up", "M5 9.5 8 6.5 11 9.5");
    /// Check mark: selected, done.
    pub const CHECK: Self = Self::line("check", "M3.5 8.5 6.5 11.5 12.5 4.5");
    /// Cross: close, remove.
    pub const CLOSE: Self = Self::line("close", "M4.5 4.5l7 7M11.5 4.5l-7 7");
    /// Plus: add. One drawing for every "add"; a "+" typed as text is never used.
    pub const ADD: Self = Self::line("add", "M8 3.5v9M3.5 8h9");
    /// Full screen: four corners pointing out — a frame, not an arrow.
    pub const FULL_SCREEN: Self = Self::line(
        "full_screen",
        "M2.5 6V2.5H6M10 2.5h3.5V6M13.5 10v3.5H10M6 13.5H2.5V10",
    );
    /// Back from full screen: the same four corners pointing in.
    pub const FULL_SCREEN_EXIT: Self = Self::line(
        "full_screen_exit",
        "M6 2.5V6H2.5M13.5 6H10V2.5M10 13.5V10h3.5M2.5 10H6v3.5",
    );
    /// Scissors: cut, slice in two.
    pub const SCISSORS: Self = Self::line(
        "scissors",
        "M2.8 5a1.7 1.7 0 1 0 3.4 0a1.7 1.7 0 1 0-3.4 0zM2.8 11a1.7 1.7 0 1 0 3.4 0\
         a1.7 1.7 0 1 0-3.4 0zM5.9 6.1 13.5 11.5M5.9 9.9 13.5 4.5",
    );
    /// A frame with an arrow out of its corner: open apart, in a window of its own.
    pub const EXTERNAL: Self = Self::line(
        "external",
        "M7 3.5H4.5a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2V9M9.5 2.5h4v4M13.5 2.5 8 8",
    );
    /// Eyedropper: pick a colour or a value from the screen.
    pub const EYEDROPPER: Self = Self::line(
        "eyedropper",
        "M3.5 10.5 9 5M5.5 12.5 11 7M3.5 10.5v2h2M3.5 12.5 2.3 13.7M8 4l4 4\
         M10.6 5.4 12.3 3.7a1.41 1.41 0 0 1 2 2L12.6 7.4",
    );
    /// A funnel: filter, narrow down what is shown.
    pub const FILTER: Self = Self::line("filter", "M2.5 3.5h11l-4.2 5v4.6l-2.6-1.3V8.5z");
    /// A magnifier: a search field.
    pub const SEARCH: Self = Self::line(
        "search",
        "M2.8 7a4.2 4.2 0 1 0 8.4 0a4.2 4.2 0 1 0-8.4 0zM10.2 10.2 14 14",
    );
    /// A star outline: not a favourite.
    pub const STAR: Self = Self::line("star", STAR_PATH);
    /// A filled star: a favourite. The same star, its outline and its inside.
    pub const STAR_FILLED: Self = Self {
        id: "star_filled",
        shape: Drawing {
            grid: 16.0,
            line: STAR_PATH,
            fill: STAR_PATH,
        },
        own_size: false,
    };
    /// Every icon of the kit's own.
    pub const ALL: [Self; 16] = [
        Self::CHEVRON_RIGHT,
        Self::CHEVRON_DOWN,
        Self::CHEVRON_LEFT,
        Self::CHEVRON_UP,
        Self::CHECK,
        Self::CLOSE,
        Self::ADD,
        Self::FULL_SCREEN,
        Self::FULL_SCREEN_EXIT,
        Self::SCISSORS,
        Self::EXTERNAL,
        Self::EYEDROPPER,
        Self::FILTER,
        Self::SEARCH,
        Self::STAR,
        Self::STAR_FILLED,
    ];
}

/// An icon as a window element: a `size × size` canvas in `color`. It does not take clicks: the
/// canvas has no cursor of its own, so `stack` passes the event to the layer below.
pub fn view<'a, Message: 'a>(
    icon: impl Into<Icon>,
    size: f32,
    color: Color,
) -> Element<'a, Message> {
    iced::widget::Canvas::new(Drawn {
        icon: icon.into(),
        color,
        last: false,
    })
    .width(size)
    .height(size)
    .into()
}

/// The same for the mark of what is chosen: in a body that opens it comes last, with the light of its
/// row ([`crate::unfold::Item::light`]).
pub(crate) fn view_lit<'a, Message: 'a>(
    icon: impl Into<Icon>,
    size: f32,
    color: Color,
) -> Element<'a, Message> {
    iced::widget::Canvas::new(Drawn {
        icon: icon.into(),
        color,
        last: true,
    })
    .width(size)
    .height(size)
    .into()
}

/// An icon for a canvas: shape and color.
#[derive(Debug, Clone, Copy)]
struct Drawn {
    icon: Icon,
    color: Color,
    /// It lights up last in a body that opens.
    last: bool,
}

impl<Message> canvas::Program<Message> for Drawn {
    type State = Kept;

    fn draw(
        &self,
        kept: &Kept,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let color = match crate::unfold::item() {
            Some(item) if self.last => crate::motion::fade(self.color, item.light.clamp(0.0, 1.0)),
            _ => self.color,
        };
        drawn(kept, self.icon, color, renderer, bounds)
    }
}

/// An icon as the whole drawing of a canvas at `bounds`.
pub(crate) fn drawn(
    kept: &Kept,
    icon: Icon,
    color: Color,
    renderer: &Renderer,
    bounds: Rectangle,
) -> Vec<Geometry> {
    let _canvas = crate::standard::canvas_at(bounds);
    let place = Rectangle::with_size(bounds.size());
    vec![kept.draw(renderer, bounds.size(), icon, place, color)]
}

/// The ready drawing of one icon of one part, in the state of the part: the same icon in the same
/// place is not read, placed and cut into triangles again on every frame.
///
/// Another drawing is a new one and never the old one over: a part may be drawn twice in a frame, as a
/// dragged row and its copy at the mouse, and the renderer holds a kept drawing in one place at a time.
#[derive(Debug, Default)]
pub(crate) struct Kept {
    ready: RefCell<canvas::Cache>,
    of: Cell<Option<Placed>>,
}

/// Everything the drawing of an icon depends on.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Placed {
    icon: Icon,
    /// Where the canvas starts on the screen: its fraction of a pixel moves the lines.
    canvas: Point,
    place: Rectangle,
    scale: f32,
    color: Color,
}

impl Kept {
    /// [`draw`] on a canvas of `size` of its own, started by [`crate::standard::canvas_at`].
    pub(crate) fn draw(
        &self,
        renderer: &Renderer,
        size: iced::Size,
        icon: impl Into<Icon>,
        place: Rectangle,
        color: Color,
    ) -> Geometry {
        let icon = icon.into();
        let drawing = Placed {
            icon,
            canvas: crate::standard::canvas_origin(),
            place,
            scale: crate::standard::scale(),
            color,
        };
        let mut ready = self.ready.borrow_mut();
        if self.of.replace(Some(drawing)) != Some(drawing) {
            *ready = canvas::Cache::new();
        }
        ready.draw(renderer, size, |frame| draw(frame, icon, place, color))
    }
}

/// Draws an icon on someone else's canvas: fitted into `bounds` by the smaller side and centered.
pub fn draw(frame: &mut Frame, icon: impl Into<Icon>, bounds: Rectangle, color: Color) {
    let icon = icon.into();
    let scale = crate::standard::scale();
    let origin = origin(icon, bounds, scale);
    let drawn = Fitted::new(icon, side_in(bounds), scale);
    if let Some(fill) = shape(&drawn.fill, origin, scale) {
        frame.fill(&fill, color);
    }
    if let Some(line) = shape(&drawn.line, origin, scale) {
        frame.stroke(&line, line_stroke(color, drawn.width / scale));
    }
}

/// [`draw`] with the icon turned about its middle by `angle` (radians, clockwise) and `size` times as
/// large: an icon on its way to another one.
pub(crate) fn draw_turned(
    frame: &mut Frame,
    icon: impl Into<Icon>,
    bounds: Rectangle,
    angle: f32,
    size: f32,
    color: Color,
) {
    let middle = iced::Vector::new(bounds.center_x(), bounds.center_y());
    frame.with_save(|frame| {
        frame.translate(middle);
        frame.rotate(angle);
        frame.scale(size);
        frame.translate(iced::Vector::new(-middle.x, -middle.y));
        draw(frame, icon, bounds, color);
    });
}

/// The paths of an icon placed in `bounds`: fill, lines and line width. A second pass, such as a
/// glow (`kit::light`), can draw with them too.
#[non_exhaustive]
pub struct Outline {
    /// Path to fill, if the icon has one.
    pub fill: Option<Path>,
    /// Path to stroke, if the icon has one.
    pub line: Option<Path>,
    /// Stroke width for `line`, in screen units.
    pub width: f32,
    /// The same lines as polylines (8 segments per curve): the glow builds a union without
    /// overlaps from them (`kit::light`).
    pub lines: Vec<Polyline>,
    /// The same fills as polylines.
    pub fills: Vec<Polyline>,
}

/// A subpath as a polyline: its points and whether it is closed.
pub struct Polyline {
    /// Vertices in order, in screen coordinates.
    pub points: Vec<Point>,
    /// Whether the subpath was closed.
    pub closed: bool,
}

/// Builds the paths of `icon` placed in `bounds`: fitted to the smaller side and centered, except
/// that an `own_size` icon keeps its grid size. The lines are on the pixels of the screen: in the
/// coordinates of the canvas started by [`canvas_at`](crate::standard::canvas_at), or of a frame that
/// itself starts on a whole pixel.
pub fn outline(icon: impl Into<Icon>, bounds: Rectangle) -> Outline {
    let icon = icon.into();
    let scale = crate::standard::scale();
    let origin = origin(icon, bounds, scale);
    let drawn = Fitted::new(icon, side_in(bounds), scale);
    let point = scale.recip();
    Outline {
        fill: shape(&drawn.fill, origin, scale),
        line: shape(&drawn.line, origin, scale),
        width: drawn.width / scale,
        lines: flatten(&drawn.line, origin, point),
        fills: flatten(&drawn.fill, origin, point),
    }
}

/// The side of the square an icon gets in `bounds`.
fn side_in(bounds: Rectangle) -> f32 {
    bounds.width.min(bounds.height)
}

/// The corner of the box of `icon` in `bounds`, on a whole pixel of the screen, in the coordinates of
/// the canvas being drawn.
fn origin(icon: Icon, bounds: Rectangle, scale: f32) -> Point {
    let canvas = crate::standard::canvas_origin();
    let side = Fitted::side(icon, side_in(bounds), scale);
    let corner = Point::new(
        whole((canvas.x + bounds.center_x()) * scale - side / 2.0),
        whole((canvas.y + bounds.center_y()) * scale - side / 2.0),
    );
    Point::new(corner.x / scale - canvas.x, corner.y / scale - canvas.y)
}

/// The path of `segments` in pixels from `origin`; `None` for no lines at all.
fn shape(segments: &[Segment], origin: Point, scale: f32) -> Option<Path> {
    (!segments.is_empty()).then(|| path(segments, origin, scale.recip()))
}

/// An icon in pixels of the screen, from the corner of its box.
struct Fitted {
    /// The width of the line, a whole number.
    width: f32,
    line: Vec<Segment>,
    fill: Vec<Segment>,
}

impl Fitted {
    /// The side of the box of `icon` in a place of `place` points, in whole pixels.
    fn side(icon: Icon, place: f32, scale: f32) -> f32 {
        // A chevron is always drawn at its own size, whatever the place. Otherwise the same arrow
        // looked different in a list, a tree and a button.
        whole(
            if icon.own_size {
                icon.shape.grid
            } else {
                place
            } * scale,
        )
    }

    /// `icon` in a place of `place` points at `scale` pixels to a point.
    fn new(icon: Icon, place: f32, scale: f32) -> Self {
        let shape = icon.shape;
        let side = Self::side(icon, place, scale);
        let width = if icon.own_size {
            whole(crate::parts::chevron::STROKE * scale)
        } else {
            whole(LINE * side / LINE_AT)
        }
        .max(1.0);
        // The test `every_glyph_parses` checks the strings: on an error here the icon is just not
        // drawn, the window does not crash.
        let read = |d: &str| grown(&parse(d).unwrap_or_default(), side / shape.grid);
        let (line, fill) = (read(shape.line), read(shape.fill));
        if icon.own_size {
            // Two slanted strokes have no edge to put on a pixel; moved apart, the four arrows would
            // stop being one drawing turned.
            return Self { width, line, fill };
        }
        let mut lines = Nodes::new(side, width);
        lines.read(&line);
        // The edge of a fill is an edge as it is, as of a line of even width.
        let mut edges = Nodes::new(side, 0.0);
        edges.read(&fill);
        edges.under = Some(&lines);
        Self {
            width,
            fill: edges.place(&fill, 0.0),
            line: lines.place(&line, width),
        }
    }
}

/// `value` pixels at the nearest whole one. A half goes up whatever the last digits of the
/// arithmetic say, so the same icon is the same in two places.
fn whole(value: f32) -> f32 {
    (value + 1e-3).round()
}

/// Closer than this, in pixels, two points of an icon are one.
const SAME: f32 = 1e-2;

/// Where the points of an icon go on one axis so that its straight lines are on the pixels.
struct Axis {
    /// The middle of the box: a half is rounded away from it, so what is symmetric stays so.
    middle: f32,
    /// 0 — between two pixels, 0.5 — the middle of one: where a line of this icon goes.
    phase: f32,
    /// The ends of the straight lines, where they were and where they go, in order.
    nodes: Vec<(f32, f32)>,
}

/// A line `width` pixels wide has whole edges between two pixels or in the middle of one.
fn phase(width: f32) -> f32 {
    if whole(width) % 2.0 == 0.0 { 0.0 } else { 0.5 }
}

impl Axis {
    fn snap(&self, value: f32, phase: f32) -> f32 {
        let at = value - phase;
        let below = at.floor();
        let part = at - below;
        let up = if (part - 0.5).abs() < 0.02 {
            value >= self.middle - 0.02
        } else {
            part > 0.5
        };
        below + if up { 1.0 } else { 0.0 } + phase
    }

    fn node(&mut self, value: f32) {
        if self.known(value).is_none() {
            self.nodes.push((value, self.snap(value, self.phase)));
            self.nodes.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
    }

    /// Where the node at `value` goes, if there is one.
    fn known(&self, value: f32) -> Option<f32> {
        self.nodes
            .iter()
            .find(|(was, _)| (was - value).abs() < SAME)
            .map(|(_, now)| *now)
    }

    /// A node goes to its place; what is between two nodes keeps its share of the way, what is
    /// outside of all of them moves with the nearest.
    fn at(&self, value: f32) -> f32 {
        if let Some(now) = self.known(value) {
            return now;
        }
        let after = self.nodes.partition_point(|(was, _)| *was < value);
        match (
            after.checked_sub(1).map(|k| self.nodes[k]),
            self.nodes.get(after),
        ) {
            (Some((w0, n0)), Some(&(w1, n1))) => n0 + (value - w0) / (w1 - w0) * (n1 - n0),
            (Some((was, now)), None) | (None, Some(&(was, now))) => value + now - was,
            (None, None) => value,
        }
    }
}

/// The nodes of an icon on both axes, in pixels.
struct Nodes<'a> {
    x: Axis,
    y: Axis,
    /// The nodes of the lines under a fill: a dot on the end of a line stays on it.
    under: Option<&'a Nodes<'a>>,
}

impl Nodes<'_> {
    /// Of a box `side` pixels wide and a line `line` pixels wide.
    fn new(side: f32, line: f32) -> Self {
        let axis = || Axis {
            middle: side / 2.0,
            phase: phase(line),
            nodes: Vec::new(),
        };
        Self {
            x: axis(),
            y: axis(),
            under: None,
        }
    }

    /// Takes the ends of the straight lines of `segments`.
    fn read(&mut self, segments: &[Segment]) {
        let (mut pen, mut start) = (Point::ORIGIN, Point::ORIGIN);
        for &segment in segments {
            let to = segment.end().unwrap_or(start);
            let straight = match segment {
                Segment::Line(_) => true,
                // A circle ends where it began, give or take the arithmetic: that is not a line.
                Segment::Close => pen.distance(to) > SAME,
                _ => false,
            };
            if straight {
                for p in [pen, to] {
                    self.x.node(p.x);
                    self.y.node(p.y);
                }
            }
            if let Segment::Move(to) = segment {
                start = to;
            }
            pen = to;
        }
    }

    /// `segments` with their straight lines on the pixels; `line` is the width of their line, 0 for
    /// a fill.
    fn place(&self, segments: &[Segment], line: f32) -> Vec<Segment> {
        let mut out = Vec::with_capacity(segments.len());
        let mut rest = segments;
        while !rest.is_empty() {
            let end = rest
                .iter()
                .skip(1)
                .position(|s| matches!(s, Segment::Move(_)))
                .map_or(rest.len(), |k| k + 1);
            let (part, after) = rest.split_at(end);
            rest = after;
            if part.iter().any(|s| matches!(s, Segment::Line(_))) {
                let to = |p: Point| Point::new(self.x.at(p.x), self.y.at(p.y));
                out.extend(part.iter().map(|s| s.map(to)));
                continue;
            }
            let dx = self.whole_part(part, line, |p| p.x, |nodes| &nodes.x);
            let dy = self.whole_part(part, line, |p| p.y, |nodes| &nodes.y);
            let to = |p: Point| Point::new(p.x + dx, p.y + dy);
            out.extend(part.iter().map(|s| s.map(to)));
        }
        out
    }

    /// How far a part with nothing straight in it — a circle, a dot, a wave — moves on one axis. It
    /// moves whole: with the line its centre is on, or else so that its edges are on the pixels as
    /// near as its size lets them.
    fn whole_part(
        &self,
        part: &[Segment],
        line: f32,
        pick: fn(Point) -> f32,
        axis: fn(&Self) -> &Axis,
    ) -> f32 {
        let (low, high) = part
            .iter()
            .filter_map(|s| s.end())
            .map(pick)
            .fold((f32::MAX, f32::MIN), |(low, high), v| {
                (low.min(v), high.max(v))
            });
        let centre = (low + high) / 2.0;
        let own = axis(self);
        let on_line = own
            .known(centre)
            .or_else(|| self.under.and_then(|nodes| axis(nodes).known(centre)));
        on_line.unwrap_or_else(|| own.snap(centre, phase(high - low + line))) - centre
    }
}

/// The path `unit` times larger.
fn grown(segments: &[Segment], unit: f32) -> Vec<Segment> {
    segments
        .iter()
        .map(|s| s.map(|p| Point::new(p.x * unit, p.y * unit)))
        .collect()
}

/// Path steps as polylines: a Bezier curve is split into 8 segments.
fn flatten(segments: &[Segment], origin: Point, scale: f32) -> Vec<Polyline> {
    const PARTS: usize = 8;
    let at = |p: Point| Point::new(origin.x + p.x * scale, origin.y + p.y * scale);
    let mut out: Vec<Polyline> = Vec::new();
    let mut current = Polyline {
        points: Vec::new(),
        closed: false,
    };
    let mut pen = Point::ORIGIN;
    let finish = |current: &mut Polyline, out: &mut Vec<Polyline>| {
        if !current.points.is_empty() {
            out.push(std::mem::replace(
                current,
                Polyline {
                    points: Vec::new(),
                    closed: false,
                },
            ));
        }
    };
    for &segment in segments {
        match segment {
            Segment::Move(to) => {
                finish(&mut current, &mut out);
                current.points.push(at(to));
                pen = to;
            }
            Segment::Line(to) => {
                current.points.push(at(to));
                pen = to;
            }
            Segment::Quad(c, to) => {
                for i in 1..=PARTS {
                    let t = i as f32 / PARTS as f32;
                    let u = 1.0 - t;
                    current.points.push(at(Point::new(
                        u * u * pen.x + 2.0 * u * t * c.x + t * t * to.x,
                        u * u * pen.y + 2.0 * u * t * c.y + t * t * to.y,
                    )));
                }
                pen = to;
            }
            Segment::Cubic(a, c, to) => {
                for i in 1..=PARTS {
                    let t = i as f32 / PARTS as f32;
                    let u = 1.0 - t;
                    let (w0, w1, w2, w3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                    current.points.push(at(Point::new(
                        w0 * pen.x + w1 * a.x + w2 * c.x + w3 * to.x,
                        w0 * pen.y + w1 * a.y + w2 * c.y + w3 * to.y,
                    )));
                }
                pen = to;
            }
            Segment::Close => {
                current.closed = true;
                if let Some(&first) = current.points.first() {
                    pen = Point::new((first.x - origin.x) / scale, (first.y - origin.y) / scale);
                }
                finish(&mut current, &mut out);
            }
        }
    }
    finish(&mut current, &mut out);
    out
}

/// Stroke of an icon line `width` wide: round caps and joins.
pub(crate) fn line_stroke(color: Color, width: f32) -> Stroke<'static> {
    Stroke::default()
        .with_color(color)
        .with_width(width)
        .with_line_cap(LineCap::Round)
        .with_line_join(LineJoin::Round)
}

/// A path step in absolute coordinates of the icon grid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Segment {
    /// Start a new subpath at the point.
    Move(Point),
    /// Straight line to the point.
    Line(Point),
    /// Quadratic Bezier curve: control point, end point.
    Quad(Point, Point),
    /// Cubic Bezier curve: two control points, end point.
    Cubic(Point, Point, Point),
    /// Close the current subpath.
    Close,
}

impl Segment {
    /// The same step with every point of it moved by `at`.
    fn map(self, at: impl Fn(Point) -> Point) -> Self {
        match self {
            Self::Move(to) => Self::Move(at(to)),
            Self::Line(to) => Self::Line(at(to)),
            Self::Quad(c, to) => Self::Quad(at(c), at(to)),
            Self::Cubic(a, c, to) => Self::Cubic(at(a), at(c), at(to)),
            Self::Close => Self::Close,
        }
    }

    /// Where the pen is after the step; closing says nothing of its own.
    fn end(self) -> Option<Point> {
        match self {
            Self::Move(to) | Self::Line(to) | Self::Quad(_, to) | Self::Cubic(_, _, to) => Some(to),
            Self::Close => None,
        }
    }
}

/// An error in a path string: the place (byte index) and what is wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct PathError {
    /// Byte index in the path string.
    pub at: usize,
    /// What was wrong there.
    pub what: &'static str,
}

/// A canvas path from steps: the icon grid is moved to `origin` and scaled by `scale`.
pub fn path(segments: &[Segment], origin: Point, scale: f32) -> Path {
    let at = |p: Point| Point::new(origin.x + p.x * scale, origin.y + p.y * scale);
    Path::new(|b| {
        for &segment in segments {
            match segment {
                Segment::Move(to) => b.move_to(at(to)),
                Segment::Line(to) => b.line_to(at(to)),
                Segment::Quad(c, to) => b.quadratic_curve_to(at(c), at(to)),
                Segment::Cubic(a, c, to) => b.bezier_curve_to(at(a), at(c), at(to)),
                Segment::Close => b.close(),
            }
        }
    })
}

/// Parses an SVG path string (the `d` attribute): commands M L H V C Q A Z, upper case (absolute
/// coordinates) and lower case (from the current point). As in SVG, the numbers after a command may
/// repeat, and the command repeats with them; after M a repeat means L. An arc A is turned into
/// Bezier curves, since the canvas has no elliptical arcs. S, T and the rest are errors.
pub fn parse(d: &str) -> Result<Vec<Segment>, PathError> {
    let mut reader = Reader { d, at: 0 };
    let mut out = Vec::new();
    let mut current = Point::ORIGIN;
    let mut start = Point::ORIGIN;
    let mut command: Option<u8> = None;
    loop {
        reader.skip_space();
        let Some(next) = reader.peek() else { break };
        if next.is_ascii_alphabetic() {
            reader.at += 1;
            command = Some(next);
        } else if command.is_none() {
            return Err(reader.error("path does not start with a command"));
        }
        let Some(letter) = command else { break };
        let relative = letter.is_ascii_lowercase();
        let base = if relative { current } else { Point::ORIGIN };
        let point = |reader: &mut Reader| -> Result<Point, PathError> {
            let x = reader.number()?;
            let y = reader.number()?;
            Ok(Point::new(base.x + x, base.y + y))
        };
        match letter.to_ascii_uppercase() {
            b'M' => {
                current = point(&mut reader)?;
                start = current;
                out.push(Segment::Move(current));
                // Numbers after M without a new letter are L (l) segments.
                command = Some(if relative { b'l' } else { b'L' });
            }
            b'L' => {
                current = point(&mut reader)?;
                out.push(Segment::Line(current));
            }
            b'H' => {
                let x = reader.number()?;
                current = Point::new(if relative { current.x + x } else { x }, current.y);
                out.push(Segment::Line(current));
            }
            b'V' => {
                let y = reader.number()?;
                current = Point::new(current.x, if relative { current.y + y } else { y });
                out.push(Segment::Line(current));
            }
            b'C' => {
                let a = point(&mut reader)?;
                let c = point(&mut reader)?;
                current = point(&mut reader)?;
                out.push(Segment::Cubic(a, c, current));
            }
            b'Q' => {
                let c = point(&mut reader)?;
                current = point(&mut reader)?;
                out.push(Segment::Quad(c, current));
            }
            b'A' => {
                let rx = reader.number()?;
                let ry = reader.number()?;
                let rotation = reader.number()?;
                let large = reader.flag()?;
                let sweep = reader.flag()?;
                let to = point(&mut reader)?;
                arc(current, (rx, ry), rotation, large, sweep, to, &mut out);
                current = to;
            }
            b'Z' => {
                out.push(Segment::Close);
                current = start;
                // Numbers after Z without a new command are an error.
                command = None;
                reader.skip_space();
                if reader.peek().is_some_and(|c| !c.is_ascii_alphabetic()) {
                    return Err(reader.error("numbers after Z"));
                }
            }
            _ => return Err(reader.error("unknown command")),
        }
    }
    Ok(out)
}

/// Reads the numbers of a path string.
struct Reader<'a> {
    d: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.d.as_bytes().get(self.at).copied()
    }

    fn error(&self, what: &'static str) -> PathError {
        PathError { at: self.at, what }
    }

    fn skip_space(&mut self) {
        while self
            .peek()
            .is_some_and(|c| c.is_ascii_whitespace() || c == b',')
        {
            self.at += 1;
        }
    }

    /// An SVG number: sign, digits, point, exponent. A second point starts a new number: `.8.8`
    /// holds two.
    fn number(&mut self) -> Result<f32, PathError> {
        self.skip_space();
        let begin = self.at;
        if matches!(self.peek(), Some(b'+' | b'-')) {
            self.at += 1;
        }
        let mut dot = false;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                self.at += 1;
            } else if c == b'.' && !dot {
                dot = true;
                self.at += 1;
            } else if matches!(c, b'e' | b'E') {
                self.at += 1;
                if matches!(self.peek(), Some(b'+' | b'-')) {
                    self.at += 1;
                }
            } else {
                break;
            }
        }
        self.d[begin..self.at].parse().map_err(|_| PathError {
            at: begin,
            what: "expected a number",
        })
    }

    /// An arc flag: a single digit 0 or 1, the space after it is optional.
    fn flag(&mut self) -> Result<bool, PathError> {
        self.skip_space();
        let flag = match self.peek() {
            Some(b'0') => false,
            Some(b'1') => true,
            _ => return Err(self.error("expected arc flag 0 or 1")),
        };
        self.at += 1;
        Ok(flag)
    }
}

/// An SVG elliptical arc (`A rx ry rotation large sweep x y`) as Bezier curves, no more than a
/// quarter turn per curve. The conversion from end points to center follows appendix F.6.5 of the
/// SVG specification.
fn arc(
    from: Point,
    (rx, ry): (f32, f32),
    rotation: f32,
    large: bool,
    sweep: bool,
    to: Point,
    out: &mut Vec<Segment>,
) {
    use std::f32::consts::{FRAC_PI_2, TAU};
    if from == to {
        return;
    }
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx == 0.0 || ry == 0.0 {
        out.push(Segment::Line(to));
        return;
    }
    let (sin, cos) = rotation.to_radians().sin_cos();
    let (dx, dy) = ((from.x - to.x) / 2.0, (from.y - to.y) / 2.0);
    let (x1, y1) = (cos * dx + sin * dy, -sin * dx + cos * dy);
    // Radii too small for the end points are scaled up, as SVG does.
    let lambda = (x1 * x1) / (rx * rx) + (y1 * y1) / (ry * ry);
    if lambda > 1.0 {
        rx *= lambda.sqrt();
        ry *= lambda.sqrt();
    }
    let num = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1;
    let den = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let sign = if large == sweep { -1.0 } else { 1.0 };
    let coef = sign * (num / den).max(0.0).sqrt();
    let (cx1, cy1) = (coef * rx * y1 / ry, -coef * ry * x1 / rx);
    let center = Point::new(
        cos * cx1 - sin * cy1 + (from.x + to.x) / 2.0,
        sin * cx1 + cos * cy1 + (from.y + to.y) / 2.0,
    );
    let angle = |ux: f32, uy: f32, vx: f32, vy: f32| (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
    let (ux, uy) = ((x1 - cx1) / rx, (y1 - cy1) / ry);
    let (vx, vy) = ((-x1 - cx1) / rx, (-y1 - cy1) / ry);
    let theta = angle(1.0, 0.0, ux, uy);
    let mut delta = angle(ux, uy, vx, vy);
    if !sweep && delta > 0.0 {
        delta -= TAU;
    } else if sweep && delta < 0.0 {
        delta += TAU;
    }
    let point = |t: f32| {
        let (s, c) = t.sin_cos();
        Point::new(
            center.x + rx * c * cos - ry * s * sin,
            center.y + rx * c * sin + ry * s * cos,
        )
    };
    let tangent = |t: f32| {
        let (s, c) = t.sin_cos();
        (-rx * s * cos - ry * c * sin, -rx * s * sin + ry * c * cos)
    };
    // The angle of a half circle comes out of a square root of nearly nothing: a hair over is still
    // two quarters, not three uneven pieces.
    let pieces = (delta.abs() / FRAC_PI_2 - 1e-2).ceil().max(1.0) as usize;
    let step = delta / pieces as f32;
    let k = 4.0 / 3.0 * (step / 4.0).tan();
    for i in 0..pieces {
        let (t1, t2) = (theta + step * i as f32, theta + step * (i + 1) as f32);
        let (p1, d1) = (point(t1), tangent(t1));
        let (p2, d2) = (point(t2), tangent(t2));
        let end = if i + 1 == pieces { to } else { p2 };
        out.push(Segment::Cubic(
            Point::new(p1.x + k * d1.0, p1.y + k * d1.1),
            Point::new(p2.x - k * d2.0, p2.y - k * d2.1),
            end,
        ));
    }
}

/// Arrow of a drop-down list. The arrow of iced's `pick_list` can only be a font glyph
/// (`pick_list::Handle`: Arrow, Static and Dynamic are all characters, None means no arrow), so a
/// canvas cannot go there. The list therefore gets `Handle::None` and the icon lies on top, at the
/// right edge: the list still leaves room for an arrow, its own text size wide, before the right
/// padding. `right` is the list's right padding, `size` its text size. A click on the icon passes
/// through to the list and opens it (test `drop_arrow_click_opens_the_list`).
///
/// `color` is usually `TEXT_DIM`, paler for a disabled list.
pub fn drop_down_in<'a, Message: 'a>(
    list: impl Into<Element<'a, Message>>,
    right: f32,
    size: f32,
    color: iced::Color,
) -> Element<'a, Message> {
    let arrow = container(view(Icon::CHEVRON_DOWN, size, color))
        .width(Fill)
        .height(Fill)
        .align_x(Horizontal::Right)
        .align_y(Vertical::Center)
        .padding(Padding {
            right,
            ..Padding::ZERO
        });
    stack![list.into(), arrow].into()
}

/// The straight lines of `icon` at `size` points that are not on the pixels of the screen at the
/// window's scale: an edge of a horizontal or a vertical line on a fraction of a pixel is a grey
/// fringe. Empty when every line is sharp.
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)] // The kit's tests; no semver promise.
pub fn smeared(icon: impl Into<Icon>, size: f32) -> Vec<String> {
    let icon = icon.into();
    let drawn = Fitted::new(icon, size, crate::standard::scale());
    let mut out = Vec::new();
    for (segments, half) in [(&drawn.line, drawn.width / 2.0), (&drawn.fill, 0.0)] {
        let (mut pen, mut start) = (Point::ORIGIN, Point::ORIGIN);
        for &segment in segments {
            let to = segment.end().unwrap_or(start);
            if matches!(segment, Segment::Line(_) | Segment::Close) {
                let (dx, dy) = ((pen.x - to.x).abs(), (pen.y - to.y).abs());
                for (across, along, at) in [(dx, dy, pen.x), (dy, dx, pen.y)] {
                    let edge = at + half;
                    if across < 1e-3 && along > 1e-3 && (edge - edge.round()).abs() > 0.01 {
                        out.push(format!("{}: {pen:?}–{to:?}", icon.id));
                    }
                }
            }
            if let Segment::Move(to) = segment {
                start = to;
            }
            pen = to;
        }
    }
    out
}

/// `icon` at `size` points and `scale` pixels to a point as it is drawn on the screen, as SVG: the
/// side of its box, the width of its line, its lines and its fills, all in pixels.
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)] // The kit's tests; no semver promise.
pub fn as_svg(icon: impl Into<Icon>, size: f32, scale: f32) -> (f32, f32, String, String) {
    let icon = icon.into();
    let drawn = Fitted::new(icon, size, scale);
    let text = |segments: &[Segment]| {
        let at = |p: Point| {
            let round = |v: f32| (v * 100.0).round() / 100.0;
            format!("{} {}", round(p.x), round(p.y))
        };
        segments
            .iter()
            .map(|segment| match *segment {
                Segment::Move(to) => format!("M{}", at(to)),
                Segment::Line(to) => format!("L{}", at(to)),
                Segment::Quad(c, to) => format!("Q{} {}", at(c), at(to)),
                Segment::Cubic(a, c, to) => format!("C{} {} {}", at(a), at(c), at(to)),
                Segment::Close => "Z".to_string(),
            })
            .collect::<String>()
    };
    (
        Fitted::side(icon, size, scale),
        drawn.width,
        text(&drawn.line),
        text(&drawn.fill),
    )
}

#[cfg(test)]
mod own_tests {
    use super::*;

    /// Every straight line of every icon of the kit has sharp edges at the three scales of a
    /// window, and a line is two pixels at each of them.
    #[test]
    fn the_lines_of_the_kit_icons_are_on_the_pixels() {
        for scale in [1.0, 1.25, 1.5] {
            crate::testing::update(|now| now.scale = scale);
            for icon in Icon::ALL {
                for size in [12.0, 16.0] {
                    assert_eq!(smeared(icon, size), [""; 0], "at {scale}, size {size}");
                }
                let place = Rectangle::with_size(iced::Size::new(16.0, 16.0));
                let width = outline(icon, place).width * scale;
                assert!(
                    (width - 2.0).abs() < 1e-3,
                    "{}: {width} px at {scale}",
                    icon.id
                );
            }
        }
        crate::testing::update(|now| now.scale = 1.0);
    }

    /// An icon with its kept drawing held outside of the widget tree.
    struct Held {
        kept: std::rc::Rc<Kept>,
        icon: Icon,
        color: Color,
    }

    impl canvas::Program<()> for Held {
        type State = ();

        fn draw(
            &self,
            _state: &(),
            renderer: &Renderer,
            _theme: &Theme,
            bounds: Rectangle,
            _cursor: mouse::Cursor,
        ) -> Vec<Geometry> {
            drawn(&self.kept, self.icon, self.color, renderer, bounds)
        }
    }

    /// The kept drawing is the one made anew, whatever changed since it was kept: the icon, its
    /// colour, its size, its place to a fraction of a pixel, the scale.
    #[test]
    fn a_kept_icon_is_the_icon_drawn_anew() {
        let kept = std::rc::Rc::new(Kept::default());
        let (white, red) = (Color::WHITE, crate::theme::accent());
        let steps = [
            (Icon::STAR, white, 16.0, 4.0),
            (Icon::STAR, white, 16.0, 4.0),
            (Icon::STAR, white, 16.0, 4.0),
            (Icon::STAR, red, 16.0, 4.0),
            (Icon::STAR, red, 16.0, 4.0),
            (Icon::STAR, red, 16.0, 4.4),
            (Icon::STAR, red, 16.0, 12.4),
            (Icon::STAR, red, 20.0, 12.4),
            (Icon::CHEVRON_DOWN, red, 20.0, 12.4),
            (Icon::STAR, white, 16.0, 4.0),
        ];
        for scale in [1.0, 1.25, 1.5] {
            crate::testing::update(|now| now.scale = scale);
            for (icon, color, side, pad) in steps {
                let shot = |kept| {
                    let icon = iced::widget::Canvas::new(Held { kept, icon, color })
                        .width(side)
                        .height(side);
                    let view: Element<'_, ()> = container(icon).padding(pad).into();
                    crate::testing::pixels(view, iced::Size::new(40.0, 40.0), scale)
                };
                assert!(
                    shot(std::rc::Rc::clone(&kept)) == shot(std::rc::Rc::default()),
                    "{} of {side} at {pad}, {scale}",
                    icon.id
                );
            }
        }
        crate::testing::update(|now| now.scale = 1.0);
    }

    /// A dragged row is drawn in its place and once more at the mouse: its icon is in both.
    #[test]
    fn an_icon_drawn_twice_in_a_frame_is_in_both_places() {
        let frames = |kept: &dyn Fn() -> std::rc::Rc<Kept>| {
            let views = (0..4).map(|_| {
                let held = || {
                    iced::widget::Canvas::new(Held {
                        kept: kept(),
                        icon: Icon::STAR,
                        color: Color::WHITE,
                    })
                    .width(16.0)
                    .height(16.0)
                };
                Element::from(iced::widget::row![held(), held()].spacing(8.0))
            });
            crate::testing::pixels_each(views, iced::Size::new(48.0, 16.0), 1.0, "wgpu")
        };
        let one = std::rc::Rc::new(Kept::default());
        let (Some(shared), Some(apart)) = (
            frames(&|| std::rc::Rc::clone(&one)),
            frames(&std::rc::Rc::default),
        ) else {
            return;
        };
        assert!(shared == apart);
    }

    /// A circle stays a circle and its dot stays in its middle, whatever the scale does to them.
    #[test]
    fn a_circle_moves_whole() {
        const RING: Icon = Icon::line(
            "ring",
            "M2.2 8a5.8 5.8 0 1 0 11.6 0a5.8 5.8 0 1 0-11.6 0zM8 5v6",
        );
        for scale in [1.0, 1.25, 1.5, 1.75] {
            crate::testing::update(|now| now.scale = scale);
            let drawn = outline(RING, Rectangle::with_size(iced::Size::new(16.0, 16.0)));
            let [ring, stem] = &drawn.lines[..] else {
                panic!("two figures");
            };
            let span = |pick: fn(&Point) -> f32| {
                let at = || ring.points.iter().map(pick);
                (at().fold(f32::MAX, f32::min), at().fold(f32::MIN, f32::max))
            };
            let ((left, right), (top, bottom)) = (span(|p| p.x), span(|p| p.y));
            assert!(
                (right - left - (bottom - top)).abs() < 1e-3,
                "an oval at {scale}"
            );
            let middle = (left + right) / 2.0;
            assert!(
                (stem.points[0].x - middle).abs() < 1e-3,
                "off the middle at {scale}"
            );
        }
        crate::testing::update(|now| now.scale = 1.0);
    }

    /// Dots in a row are one dot moved: relative steps come back to the start a hair off, and that
    /// is neither a line nor a third arc.
    #[test]
    fn dots_in_a_row_are_alike() {
        const DOTS: Icon = Icon {
            shape: Drawing {
                grid: 16.0,
                line: "",
                fill: "M0.4 8.8a1.2 1.2 0 1 0 2.4 0a1.2 1.2 0 1 0-2.4 0z\
                       M3.6 8.8a1.2 1.2 0 1 0 2.4 0a1.2 1.2 0 1 0-2.4 0z\
                       M6.75 8.8a1.2 1.2 0 1 0 2.4 0a1.2 1.2 0 1 0-2.4 0z",
            },
            ..Icon::line("dots", "")
        };
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
            let dots = Fitted::new(DOTS, 16.0, scale).fill;
            assert_eq!(dots.len(), 3 * 6, "two halves of two quarters at {scale}");
            let size = whole(2.4 * scale);
            for dot in dots.chunks(6) {
                let ends = || dot.iter().filter_map(|s| s.end());
                let edges = [
                    ends().map(|p| p.x).fold(f32::MAX, f32::min),
                    ends().map(|p| p.y).fold(f32::MAX, f32::min),
                ];
                for edge in edges {
                    let edge = edge + (2.4 * scale - size) / 2.0;
                    assert!((edge - edge.round()).abs() < 2e-2, "{edge} at {scale}");
                }
            }
        }
    }

    /// The place of an icon may start on a fraction of a pixel (point 10 at 125 % is pixel 12.5):
    /// the picture is the same, on whole pixels of the screen.
    #[test]
    fn the_place_on_the_screen_does_not_smear_an_icon() {
        crate::testing::update(|now| now.scale = 1.25);
        for x in [0.0, 10.0, 275.0, 13.3] {
            let bounds = Rectangle::new(Point::new(x, x), iced::Size::new(16.0, 16.0));
            let _canvas = crate::standard::canvas_at(bounds);
            let drawn = outline(Icon::ADD, Rectangle::with_size(bounds.size()));
            let at = (drawn.lines[0].points[0].x + x) * 1.25;
            assert!(
                (at - at.round()).abs() < 1e-2,
                "{x}: the stem is at pixel {at}"
            );
        }
        crate::testing::update(|now| now.scale = 1.0);
    }

    /// Every icon of the kit's own parses, and its line stays inside its grid: half a line from
    /// the edge, so the round ends are not cut.
    #[test]
    fn the_kit_icons_parse_and_stay_inside_their_grid() {
        let mut ids = Vec::new();
        for icon in Icon::ALL {
            assert!(!ids.contains(&icon.id), "{} twice", icon.id);
            ids.push(icon.id);
            let segments = parse(icon.shape.line).unwrap_or_else(|e| panic!("{}: {e:?}", icon.id));
            let room = LINE / 2.0 - 1e-3;
            let grid = icon.shape.grid;
            for segment in segments {
                let ends = match segment {
                    Segment::Move(p) | Segment::Line(p) => vec![p],
                    Segment::Quad(_, p) => vec![p],
                    Segment::Cubic(_, _, p) => vec![p],
                    Segment::Close => Vec::new(),
                };
                for p in ends {
                    assert!(
                        p.x >= room && p.y >= room && p.x <= grid - room && p.y <= grid - room,
                        "{} leaves its grid at {p:?}",
                        icon.id
                    );
                }
            }
        }
    }
}
