//! A small screen with a picture of a few values: lines over a dark ground, and points on them that are
//! dragged. For what is read as a shape sooner than as numbers: a curve of time, what a filter lets
//! through, a threshold and what is over it.
//!
//! - **A place is a share of the picture**, x from the left and y from the bottom, 0 to 1. What the lines
//!   mean is the caller's.
//! - **A point is a value, not a place** ([`Handle`]): it takes the values of one or two knobs and how much
//!   of the picture their whole range takes, and says new values, as the knobs do. So the point and its
//!   knobs are one thing, and a picture whose scale moves under the hand does not pull the value along.
//! - **Light is for what works now**: [`Plot::lit`]. Without it a line is its colour alone, and a
//!   [`quiet`](Line::quiet) one never has any.
//! - It is square, as a picture inside a card is; one that lies on a plate by itself is
//!   [`rounded`](Plot::rounded).
//! - The point is a circle in the colour of the text, larger under the mouse; while it is held its name and
//!   value stand beside it ([`number`](super::number)), unless a knob near it says the same
//!   ([`wordless`](Handle::wordless)). A hold ends as every other one ([`crate::hand`]).

use std::cell::RefCell;

use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::widget::canvas::{self, Frame, LineCap, LineJoin, Path, Stroke};
use iced::widget::space;
use iced::{
    Color, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, keyboard, mouse,
};

use crate::hand::{End, Hand, Words};
use crate::ink::GRAPHIC_MIN;
use crate::light::trace;
use crate::meaning::{Meaning, Role, meant};
use crate::parts::menu::{self, Entry};
use crate::parts::surface::screen_radius;
use crate::scheme::{self as look, Place};
use crate::standard::scale::{SPACE_1_5, SPACE_2};
use crate::state::{self, Shows, Spot};
use crate::{motion, theme};

/// The picture keeps this far from the edges of the screen: a point at its very edge is whole.
const PAD: f32 = SPACE_1_5;
/// Radius of a point, and what the mouse adds to it.
const DOT: f32 = 3.5;
const GROWS: f32 = 1.0;
/// The ring of the ground around a point: it parts the point from the line under it.
const RING: f32 = 1.5;
/// Points this near stand in one place.
const SAME: f32 = 1.0;
/// How far the hand goes before it is known which of the points in one place it leads.
const CHOOSES: f32 = 2.0;
/// How near the mouse takes a point.
const HIT: f32 = SPACE_2 + 1.0;
/// The square a point answers in.
const CATCH: f32 = 2.0 * HIT;
/// Width of a line, of a pale one behind it, of a quiet one.
const LINE: f32 = 1.6;
const PALE: f32 = 1.0;
/// Radius of the point that runs along a line.
const RUNS: f32 = 3.0;
/// How strong the fill is: of a line, of the part that has been, of a pale line and of a shade.
const FILL: f32 = 0.20;
const BEEN: f32 = 0.38;
const PALE_FILL: f32 = 0.10;
const SHADE: f32 = 0.13;
/// What is still to come is this much of the colour.
const AHEAD: f32 = 0.55;
const PALE_INK: f32 = 0.35;

/// How a line is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Main,
    Pale,
    Quiet,
    Shade,
}

/// A line of a [`plot`]; built by chaining.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    points: Vec<Point>,
    kind: Kind,
    base: Option<f32>,
    running: Option<f32>,
}

impl Line {
    /// The line through `points`, from left to right.
    pub fn new(points: impl IntoIterator<Item = Point>) -> Self {
        Self {
            points: (points.into_iter())
                .filter(|p| p.x.is_finite() && p.y.is_finite())
                .collect(),
            kind: Kind::Main,
            base: None,
            running: None,
        }
    }

    /// The room between the line and the height `base` is filled with its colour, paler.
    #[must_use]
    pub fn fill(self, base: f32) -> Self {
        Self {
            base: Some(base),
            ..self
        }
    }

    /// Another place of the same line, behind it: how far it goes, where it was.
    #[must_use]
    pub fn pale(self) -> Self {
        Self {
            kind: Kind::Pale,
            ..self
        }
    }

    /// Grey and thin: it says nothing now, or only holds the points over another line.
    #[must_use]
    pub fn quiet(self) -> Self {
        Self {
            kind: Kind::Quiet,
            ..self
        }
    }

    /// No line, only its [`fill`](Self::fill), grey: what the main line has lost.
    #[must_use]
    pub fn shade(self) -> Self {
        Self {
            kind: Kind::Shade,
            ..self
        }
    }

    /// A point runs along the line and is at `x` now; the fill behind it is stronger. The light is the
    /// point's then, not the whole line's.
    #[must_use]
    pub fn running(self, x: Option<f32>) -> Self {
        Self {
            running: x.filter(|x| x.is_finite()),
            ..self
        }
    }

    /// The height of the line at `x`.
    fn at(&self, x: f32) -> Option<f32> {
        let after = self.points.partition_point(|p| p.x < x);
        let to = self.points.get(after).or(self.points.last())?;
        let from = after.checked_sub(1).and_then(|n| self.points.get(n));
        Some(match from {
            Some(from) if to.x > from.x => {
                from.y + (to.y - from.y) * ((x - from.x) / (to.x - from.x)).clamp(0.0, 1.0)
            }
            _ => to.y,
        })
    }

    /// The line up to `x` and from it on.
    fn split(&self, x: f32) -> (Vec<Point>, Vec<Point>) {
        let after = self.points.partition_point(|p| p.x < x);
        let mut been = self.points[..after].to_vec();
        let mut ahead = self.points[after..].to_vec();
        if let (false, false, Some(y)) = (been.is_empty(), ahead.is_empty(), self.at(x)) {
            been.push(Point::new(x, y));
            ahead.insert(0, Point::new(x, y));
        }
        (been, ahead)
    }
}

/// What a point turns: the value of a knob, and the share of the picture its whole range takes.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Turns {
    value: f32,
    reach: f32,
}

type Change<'a, M> = Box<dyn Fn(f32, f32) -> M + 'a>;
type Hold<'a, M> = Box<dyn Fn(bool) -> M + 'a>;

/// A point of a [`plot`] that is dragged; built by chaining. Without [`on_change`](Self::on_change) it only
/// shows.
pub struct Handle<'a, M> {
    at: Point,
    name: String,
    value: String,
    across: Option<Turns>,
    up: Option<Turns>,
    on_change: Option<Change<'a, M>>,
    on_release: Option<M>,
    on_cancel: Option<M>,
    on_hold: Option<Hold<'a, M>>,
    menu: Vec<Entry<M>>,
    held: bool,
    wordless: bool,
}

impl<'a, M> Handle<'a, M> {
    /// The point at `at`; while it is held `name` and `value` stand beside it («Attack», «30 ms»).
    pub fn new(at: Point, name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            at,
            name: name.into(),
            value: value.into(),
            across: None,
            up: None,
            on_change: None,
            on_release: None,
            on_cancel: None,
            on_hold: None,
            menu: Vec::new(),
            held: false,
            wordless: false,
        }
    }

    /// To the right it raises `value` (0–1), whose whole range takes the share `reach` of the picture's
    /// width.
    #[must_use]
    pub fn across(self, value: f32, reach: f32) -> Self {
        Self {
            across: Some(Turns { value, reach }),
            ..self
        }
    }

    /// Up it raises `value` (0–1), whose whole range takes the share `reach` of the picture's height.
    #[must_use]
    pub fn up(self, value: f32, reach: f32) -> Self {
        Self {
            up: Some(Turns { value, reach }),
            ..self
        }
    }

    /// The hand moved the point: the new values [`across`](Self::across) and [`up`](Self::up), 0 for the
    /// one it does not turn.
    #[must_use]
    pub fn on_change(self, change: impl Fn(f32, f32) -> M + 'a) -> Self {
        Self {
            on_change: Some(Box::new(change)),
            ..self
        }
    }

    /// The hand let the point go: the moment to record an undo step.
    #[must_use]
    pub fn on_release(self, message: M) -> Self {
        Self {
            on_release: Some(message),
            ..self
        }
    }

    /// Esc in the middle of a drag. Without it the point says the values it was taken at and then
    /// `on_release`.
    #[must_use]
    pub fn on_cancel(self, message: M) -> Self {
        Self {
            on_cancel: Some(message),
            ..self
        }
    }

    /// The hand is on the point (`true`), at the press and before it moves, and off it (`false`),
    /// however the hold ends and also when nothing was moved. Of points in one place the hand may go
    /// over to another as it sets off: this one hears `false` then, and that one `true`. For what
    /// shows the same value beside the picture ([`Dial::held`](super::knobs::Dial::held)); an undo step
    /// is [`on_release`](Self::on_release)'s.
    #[must_use]
    pub fn on_hold(self, hold: impl Fn(bool) -> M + 'a) -> Self {
        Self {
            on_hold: Some(Box::new(hold)),
            ..self
        }
    }

    /// No words beside it while it is held: a knob near it says the same. The name is still its own for
    /// tests and screen readers.
    #[must_use]
    pub fn wordless(self) -> Self {
        Self {
            wordless: true,
            ..self
        }
    }

    /// The menu of the right button on the point: the same as its knob's.
    #[must_use]
    pub fn menu(self, entries: Vec<Entry<M>>) -> Self {
        Self {
            menu: entries,
            ..self
        }
    }

    /// Show it held without a mouse (catalogues, reference frames).
    #[must_use]
    pub fn held(self) -> Self {
        Self { held: true, ..self }
    }

    fn values(&self) -> (f32, f32) {
        let of = |turns: Option<Turns>| turns.map_or(0.0, |turns| turns.value);
        (of(self.across), of(self.up))
    }
}

/// A screen with lines and points; built by chaining and turned into an element with `into()`.
pub struct Plot<'a, M> {
    colour: Color,
    height: Length,
    lines: Vec<Line>,
    handles: Vec<Handle<'a, M>>,
    rule: Option<f32>,
    ticks: Vec<f32>,
    now: Option<f32>,
    lit: bool,
    wide: bool,
    rounded: bool,
}

/// An empty screen whose lines are in `colour`: the colour of what the picture is about.
#[doc(alias("chart", "graph"))]
pub fn plot<'a, M>(colour: Color) -> Plot<'a, M> {
    Plot {
        colour,
        height: Length::Fill,
        lines: Vec::new(),
        handles: Vec::new(),
        rule: None,
        ticks: Vec::new(),
        now: None,
        lit: false,
        wide: false,
        rounded: false,
    }
}

impl<'a, M> Plot<'a, M> {
    /// Height of the screen; it takes all there is without it. The width is always all there is.
    #[must_use]
    pub fn height(self, height: impl Into<Length>) -> Self {
        Self {
            height: height.into(),
            ..self
        }
    }

    /// One more line, over those before it.
    #[must_use]
    pub fn line(mut self, line: Line) -> Self {
        self.lines.push(line);
        self
    }

    /// One more point, over those before it. Of several in one place a hand takes one that turns something its
    /// way: to the left the first of them, to any other side the last — along a line those are the ones that
    /// can go there.
    #[must_use]
    pub fn handle(mut self, handle: Handle<'a, M>) -> Self {
        self.handles.push(handle);
        self
    }

    /// A hairline across the screen at the height `y`: the zero of the lines.
    #[must_use]
    pub fn rule(self, y: f32) -> Self {
        Self {
            rule: Some(y),
            ..self
        }
    }

    /// Upright hairlines at these places.
    #[must_use]
    pub fn ticks(self, ticks: impl IntoIterator<Item = f32>) -> Self {
        Self {
            ticks: ticks.into_iter().collect(),
            ..self
        }
    }

    /// The picture is of time, and it is at `x` now: the position line stands there, and what is still to
    /// come is paler.
    #[must_use]
    pub fn now(self, x: Option<f32>) -> Self {
        Self {
            now: x.filter(|x| x.is_finite()),
            ..self
        }
    }

    /// What the picture is about works now: its lines have light.
    #[must_use]
    pub fn lit(self, lit: bool) -> Self {
        Self { lit, ..self }
    }

    /// The lines go from edge to edge and stand on the lower one: a part of a longer scale.
    #[must_use]
    pub fn wide(self) -> Self {
        Self { wide: true, ..self }
    }

    /// The screen lies on a plate by itself, not inside a card: its corners are those of a card beside it
    /// ([`screen_radius`]). A [`wide`](Self::wide) one keeps its lines off the edges then, or they would
    /// come out at the corners.
    #[must_use]
    pub fn rounded(self) -> Self {
        Self {
            rounded: true,
            ..self
        }
    }

    /// The radius of its corners.
    fn radius(&self) -> f32 {
        if self.rounded {
            screen_radius()
        } else {
            look::SQUARE
        }
    }

    /// How far from the edges the picture is: [`PAD`], and in a round corner a point is whole too.
    fn pad(&self) -> f32 {
        let (radius, point) = (self.radius(), DOT + GROWS + RING);
        PAD.max(radius - (radius - point).max(0.0) * std::f32::consts::FRAC_1_SQRT_2)
    }

    /// Where the picture lies on a screen of `size`.
    fn area(&self, size: Size) -> Rectangle {
        let pad = self.pad();
        let side = if self.wide && !self.rounded { 0.0 } else { pad };
        let width = (size.width - 2.0 * side).max(1.0);
        let height = (size.height - pad - side).max(1.0);
        Rectangle::new(Point::new(side, pad), Size::new(width, height))
    }

    /// Where a point stands on a screen of `size`: whole inside it.
    fn dot(&self, handle: &Handle<'a, M>, size: Size) -> Point {
        let at = placed(self.area(size), handle.at);
        let pad = self.pad();
        let whole = |at: f32, long: f32| at.min(long - pad).max(pad);
        Point::new(whole(at.x, size.width), whole(at.y, size.height))
    }

    /// The point the mouse takes at `at`: the nearest, and the later of two as near.
    fn hit(&self, size: Size, at: Point) -> Option<usize> {
        (self.handles.iter().enumerate())
            .map(|(n, handle)| (n, self.dot(handle, size).distance(at)))
            .filter(|(_, away)| *away <= HIT)
            .min_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
            .map(|(n, _)| n)
    }

    /// The point whose words stand beside it while the hand holds the point `held`.
    fn told(&self, held: Option<usize>) -> Option<&Handle<'a, M>> {
        let held = held.or_else(|| self.handles.iter().position(|handle| handle.held));
        (self.handles.get(held?)).filter(|handle| !handle.wordless)
    }

    /// The points a hand can take that stand in one place with the point `n`, and `n` itself.
    fn there(&self, size: Size, n: usize) -> impl DoubleEndedIterator<Item = usize> {
        let at = self.dot(&self.handles[n], size);
        (0..self.handles.len()).filter(move |other| {
            let handle = &self.handles[*other];
            handle.on_change.is_some() && self.dot(handle, size).distance(at) < SAME
        })
    }

    /// Which of the points in one place with `n` a hand that has gone `by` leads.
    fn chosen(&self, size: Size, n: usize, by: Vector) -> usize {
        let aside = by.x.abs() >= by.y.abs();
        let mut there = self.there(size, n).filter(|n| {
            let handle = &self.handles[*n];
            let turns = if aside { handle.across } else { handle.up };
            turns.is_some_and(|turns| turns.reach > 0.0)
        });
        let found = if aside && by.x < 0.0 {
            there.next()
        } else {
            there.next_back()
        };
        found.unwrap_or(n)
    }
}

/// The place `at` of the picture lying in `area`.
fn placed(area: Rectangle, at: Point) -> Point {
    Point::new(
        area.x + at.x * area.width,
        area.y + (1.0 - at.y) * area.height,
    )
}

impl<'a, M: Clone + 'a> From<Plot<'a, M>> for Element<'a, M> {
    fn from(mut plot: Plot<'a, M>) -> Self {
        // A menu and a name have a place of their own over each point.
        let spots = (plot.handles.iter_mut())
            .map(|handle| {
                let room = space().width(CATCH).height(CATCH);
                let entries = std::mem::take(&mut handle.menu);
                let room: Element<'a, M> = if entries.is_empty() {
                    room.into()
                } else {
                    menu::context_entries(room, entries).into()
                };
                let meaning = Meaning::new(Role::Slider, handle.name.clone())
                    .value(handle.value.clone())
                    .disabled(handle.on_change.is_none());
                meant(room, meaning)
            })
            .collect();
        let radius = plot.radius();
        look::lying(Place::Well, radius, Element::new(Screen { plot, spots }))
    }
}

struct Screen<'a, M> {
    plot: Plot<'a, M>,
    /// The menu and the name of each point.
    spots: Vec<Element<'a, M>>,
}

#[derive(Default)]
struct State {
    /// The point that is held; its values go by a hand each, the way it ends is `across`'s.
    held: Option<usize>,
    /// Where the hand was pressed, while others stand in its place and it has not shown where it goes.
    or: Option<Point>,
    across: Hand,
    up: Hand,
    modifiers: keyboard::Modifiers,
    /// The point the mouse was over in the last frame.
    hovered: Option<usize>,
    kept: RefCell<Kept>,
}

impl State {
    /// The hand pressed at `at` holds the point `n` with its `values`.
    fn take(&mut self, n: usize, values: (f32, f32), at: Point) {
        self.held = Some(n);
        self.across.take(values.0, at.x);
        self.up.take(values.1, -at.y);
    }
}

/// The ready drawing and all it depends on: the lines are not cut into triangles again on every frame.
#[derive(Default)]
struct Kept {
    of: Option<Drawing>,
    ready: canvas::Cache,
}

#[derive(Debug, Clone, PartialEq)]
struct Drawing {
    area: Rectangle,
    radius: f32,
    lines: Vec<Line>,
    /// Where each point stands and whether it is larger.
    dots: Vec<(Point, bool)>,
    rule: Option<f32>,
    ticks: Vec<f32>,
    now: Option<f32>,
    inks: Inks,
    /// Where the canvas starts on the screen: its fraction of a pixel moves the hairlines.
    canvas: Point,
    scale: f32,
    lit: bool,
    glow: u16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Inks {
    ground: Color,
    grid: Color,
    line: Color,
    quiet: Color,
    dot: Color,
    position: Color,
}

impl Inks {
    fn of(colour: Color) -> Self {
        look::with(|look| {
            let ink = |want| state::ink(look, Spot::Workspace, Shows::Still, want, GRAPHIC_MIN);
            Self {
                ground: look.colors.workspace,
                grid: theme::tk(|t| t.grid_faint),
                line: ink(colour),
                quiet: ink(theme::text_faint()),
                dot: look.materials.t1,
                position: look.materials.position,
            }
        })
    }
}

/// How much of a line across a screen its round corners take from each end: the line is `at` along a side
/// `long`.
fn into_corner(radius: f32, at: f32, long: f32) -> f32 {
    let short = (radius - at.min(long - at)).clamp(0.0, radius);
    radius - (radius * radius - short * short).sqrt()
}

fn path(points: impl IntoIterator<Item = Point>) -> Path {
    Path::new(|path| {
        for (n, point) in points.into_iter().enumerate() {
            if n == 0 {
                path.move_to(point);
            } else {
                path.line_to(point);
            }
        }
    })
}

fn pen(ink: Color, width: f32) -> Stroke<'static> {
    Stroke::default()
        .with_color(ink)
        .with_width(width)
        .with_line_cap(LineCap::Round)
        .with_line_join(LineJoin::Round)
}

impl Drawing {
    fn paint(&self, frame: &mut Frame) {
        let size = frame.size();
        let inks = self.inks;
        if self.radius > 0.0 {
            let screen = Rectangle::with_size(size);
            crate::canvas::fill_on_screen(frame, screen, screen, inks.ground);
        } else {
            frame.fill_rectangle(Point::ORIGIN, size, inks.ground);
        }
        if let Some(y) = self.rule {
            let y = placed(self.area, Point::new(0.0, y)).y;
            let from = into_corner(self.radius, y, size.height);
            crate::canvas::hline(frame, from, size.width - 2.0 * from, y, inks.grid);
        }
        for tick in &self.ticks {
            let x = placed(self.area, Point::new(*tick, 0.0)).x;
            let from = into_corner(self.radius, x, size.width);
            crate::canvas::vline(frame, x, from, size.height - 2.0 * from, inks.grid);
        }
        for line in &self.lines {
            self.line(frame, line);
        }
        if let Some(x) = self.now {
            let x = placed(self.area, Point::new(x, 0.0)).x;
            let from = into_corner(self.radius, x, size.width);
            crate::light::play_line_as(frame, x, from, size.height - 2.0 * from, false);
        }
        for (at, large) in &self.dots {
            let r = if *large { DOT + GROWS } else { DOT };
            frame.fill(&Path::circle(*at, r + RING), inks.ground);
            frame.fill(&Path::circle(*at, r), inks.dot);
        }
    }

    fn line(&self, frame: &mut Frame, line: &Line) {
        let inks = self.inks;
        let (ink, width, fill) = match line.kind {
            Kind::Main => (inks.line, LINE, motion::fade(inks.line, FILL)),
            Kind::Pale => {
                let ink = motion::fade(inks.line, PALE_INK);
                (ink, PALE, motion::fade(inks.line, PALE_FILL))
            }
            Kind::Quiet => (inks.quiet, PALE, motion::fade(inks.quiet, PALE_FILL)),
            Kind::Shade => (inks.quiet, 0.0, motion::fade(inks.dot, SHADE)),
        };
        let been_fill = motion::fade(inks.line, BEEN);
        // What has been and what is still to come differ on the line itself only under the position line.
        let main = line.kind == Kind::Main;
        let here = self.now.or(line.running).filter(|_| main);
        let (been, ahead) = match here {
            Some(x) => line.split(x),
            None => (line.points.clone(), Vec::new()),
        };
        if let Some(base) = line.base {
            let been_fill = if here.is_some() { been_fill } else { fill };
            for (points, fill) in [(&been, been_fill), (&ahead, fill)] {
                if let (Some(first), Some(last)) = (points.first(), points.last()) {
                    let down = |x: f32| Point::new(x, base);
                    let shape = std::iter::once(down(first.x))
                        .chain(points.iter().copied())
                        .chain(std::iter::once(down(last.x)))
                        .map(|at| placed(self.area, at));
                    frame.fill(&path(shape), fill);
                }
            }
        }
        if line.kind == Kind::Shade {
            return;
        }
        let drawn = |points: &[Point]| path(points.iter().map(|at| placed(self.area, *at)));
        if self.now.is_some() && main {
            if ahead.len() > 1 {
                frame.stroke(&drawn(&ahead), pen(motion::fade(ink, AHEAD), width));
            }
            self.stroke(frame, &drawn(&been), ink, width, main);
        } else {
            let whole = main && line.running.is_none();
            self.stroke(frame, &drawn(&line.points), ink, width, whole);
        }
        if let Some(x) = line.running.filter(|_| main)
            && let Some(y) = line.at(x)
        {
            let at = placed(self.area, Point::new(x, y));
            if self.lit {
                trace::under_dot(frame, at, ink);
            }
            frame.fill(&Path::circle(at, RUNS), ink);
        }
    }

    /// `line`, with its light under it where it has one.
    fn stroke(&self, frame: &mut Frame, line: &Path, ink: Color, width: f32, lit: bool) {
        if lit && self.lit {
            trace::under_line(frame, line, ink);
        }
        frame.stroke(line, pen(ink, width));
    }
}

impl<M: Clone> Screen<'_, M> {
    /// Tells the point `n` that the hand is on it or off it.
    fn say(&self, n: usize, on: bool, shell: &mut Shell<'_, M>) {
        if let Some(hold) = self.plot.handles.get(n).and_then(|h| h.on_hold.as_ref()) {
            shell.publish(hold(on));
        }
    }

    fn live(&self, n: usize) -> bool {
        (self.plot.handles.get(n)).is_some_and(|handle| handle.on_change.is_some())
    }

    /// The point under the mouse that a hand can take.
    fn under(&self, bounds: Rectangle, cursor: mouse::Cursor) -> Option<usize> {
        let at = cursor.position_over(bounds)?;
        let at = at - Vector::new(bounds.x, bounds.y);
        self.plot.hit(bounds.size(), at).filter(|n| self.live(*n))
    }

    fn drawing(&self, state: &State, bounds: Rectangle) -> Drawing {
        let size = bounds.size();
        let large = state.held.or(state.hovered);
        Drawing {
            area: self.plot.area(size),
            radius: self.plot.radius(),
            lines: self.plot.lines.clone(),
            dots: (self.plot.handles.iter().enumerate())
                .map(|(n, handle)| (self.plot.dot(handle, size), large == Some(n) || handle.held))
                .collect(),
            rule: self.plot.rule,
            ticks: self.plot.ticks.clone(),
            now: self.plot.now,
            inks: Inks::of(self.plot.colour),
            canvas: crate::standard::canvas_origin(),
            scale: crate::standard::scale(),
            lit: self.plot.lit,
            glow: look::with(|look| look.choice.glow),
        }
    }
}

impl<M: Clone> Widget<M, Theme, Renderer> for Screen<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.spots.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.spots);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, self.plot.height)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(Length::Fill, self.plot.height, Size::ZERO);
        let limits = layout::Limits::new(Size::ZERO, Size::new(CATCH, CATCH));
        let spots = (self.spots.iter_mut().zip(&mut tree.children))
            .zip(&self.plot.handles)
            .map(|((spot, tree), handle)| {
                let at = self.plot.dot(handle, size) - Vector::new(HIT, HIT);
                (spot.as_widget_mut().layout(tree, renderer, &limits)).move_to(at)
            })
            .collect();
        layout::Node::with_children(size, spots)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.traverse(&mut |operation| {
            let spots = self.spots.iter_mut().zip(&mut tree.children);
            for ((spot, tree), layout) in spots.zip(layout.children()) {
                (spot.as_widget_mut()).operate(tree, layout, renderer, operation);
            }
        });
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
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<State>();
        let handle = state.held.and_then(|n| self.plot.handles.get(n));
        let before = (
            state.across.before().unwrap_or_default(),
            state.up.before().unwrap_or_default(),
        );
        let end = state.across.end(event, shell, |_| Words {
            back: handle
                .and_then(|handle| handle.on_change.as_ref())
                .map(|change| change(before.0, before.1)),
            release: handle.and_then(|handle| handle.on_release.clone()),
            cancel: handle.and_then(|handle| handle.on_cancel.clone()),
        });
        if matches!(end, End::Done | End::Lost) {
            if let Some(n) = state.held.take() {
                self.say(n, false, shell);
            }
            state.or = None;
            state.up.forget();
        }
        if matches!(end, End::Done | End::Echo) {
            return;
        }
        let over = self.under(bounds, cursor);
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let (Some(n), Some(at)) = (over, cursor.position()) {
                    state.take(n, self.plot.handles[n].values(), at);
                    self.say(n, true, shell);
                    let several = self.plot.there(bounds.size(), n).nth(1).is_some();
                    state.or = several.then_some(at);
                    shell.request_redraw();
                    shell.capture_event();
                    return;
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if let (Some(from), Some(held)) = (state.or, state.held) {
                    let gone = crate::pointer::here(cursor, *position) - from;
                    if gone.x.hypot(gone.y) < CHOOSES {
                        shell.capture_event();
                        return;
                    }
                    state.or = None;
                    if held < self.plot.handles.len() {
                        let n = self.plot.chosen(bounds.size(), held, gone);
                        state.take(n, self.plot.handles[n].values(), from);
                        if n != held {
                            self.say(held, false, shell);
                            self.say(n, true, shell);
                        }
                    }
                }
                let held = state.held.and_then(|n| self.plot.handles.get(n));
                if let Some((handle, change)) =
                    held.and_then(|handle| Some((handle, handle.on_change.as_ref()?)))
                {
                    let at = crate::pointer::here(cursor, *position);
                    let area = self.plot.area(bounds.size());
                    let now = handle.values();
                    let to = |hand: &mut Hand, turns: Option<Turns>, at: f32, long: f32| {
                        let turns = turns.filter(|turns| turns.reach > 0.0)?;
                        hand.to(at, turns.reach * long, state.modifiers)
                    };
                    let across = to(&mut state.across, handle.across, at.x, area.width);
                    let up = to(&mut state.up, handle.up, -at.y, area.height);
                    let next = (across.unwrap_or(now.0), up.unwrap_or(now.1));
                    let moved = |from: f32, to: f32| (from - to).abs() > f32::EPSILON;
                    if moved(now.0, next.0) || moved(now.1, next.1) {
                        state.across.changed();
                        shell.publish(change(next.0, next.1));
                    }
                    shell.request_redraw();
                    shell.capture_event();
                    return;
                }
                if state.hovered != over {
                    shell.request_redraw();
                }
            }
            Event::Window(iced::window::Event::RedrawRequested(_)) => state.hovered = over,
            _ => {}
        }
        // Points stand close: the right button is for the nearest one alone.
        let right = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))
        );
        let nearest = (cursor.position_over(bounds))
            .and_then(|at| (self.plot).hit(bounds.size(), at - Vector::new(bounds.x, bounds.y)));
        let spots = self.spots.iter_mut().zip(&mut tree.children);
        for (n, ((spot, tree), layout)) in spots.zip(layout.children()).enumerate() {
            if right && nearest != Some(n) {
                continue;
            }
            spot.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if tree.state.downcast_ref::<State>().held.is_some() {
            mouse::Interaction::Grabbing
        } else if self.under(layout.bounds(), cursor).is_some() {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        if bounds.width < 1.0 || bounds.height < 1.0 {
            return;
        }
        let state = tree.state.downcast_ref::<State>();
        let _canvas = crate::canvas::begin(bounds);
        let drawing = self.drawing(state, bounds);
        let mut kept = state.kept.borrow_mut();
        if kept.of.as_ref() != Some(&drawing) {
            // A new one and never the old one over: a part may be drawn twice in a frame.
            kept.ready = canvas::Cache::new();
            kept.of = Some(drawing);
        }
        let kept = &*kept;
        let Some(drawing) = &kept.of else {
            return;
        };
        let ready = (kept.ready).draw(renderer, bounds.size(), |frame| drawing.paint(frame));
        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_geometry(ready);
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
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        if let Some(handle) = self.plot.told(state.held) {
            let r = DOT + GROWS + RING;
            let side = 2.0 * r;
            let at = self.plot.dot(handle, bounds.size()) + Vector::new(bounds.x, bounds.y);
            let anchor =
                Rectangle::new(at + translation - Vector::new(r, r), Size::new(side, side));
            let words = format!("{} {}", handle.name, handle.value);
            return Some(super::number::plate(words, anchor, None, 1.0));
        }
        let spots = self.spots.iter_mut().zip(&mut tree.children);
        let open: Vec<_> = (spots.zip(layout.children()))
            .filter_map(|((spot, tree), layout)| {
                (spot.as_widget_mut()).overlay(tree, layout, renderer, viewport, translation)
            })
            .collect();
        (!open.is_empty()).then(|| overlay::Group::with_children(open).overlay())
    }
}

#[cfg(test)]
mod tests;
