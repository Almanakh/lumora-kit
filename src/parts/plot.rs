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
//! - Where the points are several things of one picture, each is a [`Mark`]: a colour and a number of its
//!   own.
//! - **Words of the scale lie in the upper row**, inside the screen: [`tick`](Plot::tick), [`top`](Plot::top).
//!   Below they would meet what goes down to the edge. Where the lines go up to the edge as well, the row is
//!   its own: [`head`](Plot::head).
//! - Words of the heights lie in a column of their own at the right ([`level`](Plot::level)): no line runs
//!   over them.
//! - One place that the picture is about, with its value over it, is a [`guide`](Plot::guide). A line that is
//!   not the first one may be [`named`](Line::named): the name stands beside it, where it is read with no
//!   other.

use std::cell::RefCell;

use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse::{Click, click};
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::alignment::Vertical;
use iced::widget::canvas::{self, Frame, LineCap, LineJoin, Path, Stroke};
use iced::widget::space;
use iced::{
    Color, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, keyboard, mouse,
};

use crate::canvas::{DASH_SCALE, Label};
use crate::hand::{End, Hand, Words};
use crate::ink::{self, GRAPHIC_MIN, TEXT_MIN};
use crate::light::trace;
use crate::meaning::{Meaning, Role, meant};
use crate::measure::{self, Face, FontKind};
use crate::parts::menu::{self, Entry};
use crate::parts::surface::screen_radius;
use crate::scheme::{self as look, Place};
use crate::standard::scale::{SPACE_0_5, SPACE_1, SPACE_1_5, SPACE_2, TEXT_XS};
use crate::state::{self, Shows, Spot};
use crate::{motion, theme};

mod names;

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
/// Radius of a round [`Mark`], half the side of a square one, and how near the mouse takes either.
const MARK: f32 = 7.0;
const SQUARE: f32 = 4.0;
const MARK_HIT: f32 = MARK + SPACE_1;
/// Radius of the ring around the chosen mark: a ring of the ground parts them.
const CHOSEN: f32 = MARK + 1.5 * RING;
/// How close the middles of a square mark and a round one may stand: the ring around either does not lie on
/// the other, and choosing one moves neither.
const APART: f32 = MARK + CHOSEN + RING / 2.0;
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
/// Width of a stem, and of one that is not of the main line.
const STEM: f32 = 3.0;
const THIN_STEM: f32 = 1.0;
/// The dots of a [`dotted`](Line::dotted) line: they are not taken for the short dash.
const DOTS: [f32; 2] = [1.0, 2.5];

/// How a line is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Main,
    Pale,
    Quiet,
    Shade,
}

/// What a line is made of: `border-style` of CSS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Style {
    Solid,
    Dashed,
    Dotted,
}

/// A line of a [`plot`]; built by chaining.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    points: Vec<Point>,
    kind: Kind,
    base: Option<f32>,
    running: Option<f32>,
    ink: Option<Color>,
    style: Style,
    stems: Option<f32>,
    name: String,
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
            ink: None,
            style: Style::Solid,
            stems: None,
            name: String::new(),
        }
    }

    /// A colour of its own, not the picture's: the line of one of the things on it.
    #[must_use]
    pub fn ink(self, ink: Color) -> Self {
        Self {
            ink: Some(ink),
            ..self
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

    /// No line, only its [`fill`](Self::fill), grey: what the main line has lost. With an
    /// [`ink`](Self::ink) of its own it is a part of what the main line says.
    #[must_use]
    pub fn shade(self) -> Self {
        Self {
            kind: Kind::Shade,
            ..self
        }
    }

    /// Dashed: not what is, but what it is compared with — how it was before, a threshold.
    #[must_use]
    pub fn dashed(self) -> Self {
        Self {
            style: Style::Dashed,
            ..self
        }
    }

    /// Of dots: a second line to compare with, told from the [`dashed`](Self::dashed) one.
    #[must_use]
    pub fn dotted(self) -> Self {
        Self {
            style: Style::Dotted,
            ..self
        }
    }

    /// Each point is a stem of its own that stands on the height `base`, and nothing joins them: things that
    /// happen one by one. They may go up and down from it.
    #[must_use]
    pub fn stems(self, base: f32) -> Self {
        Self {
            stems: Some(base),
            ..self
        }
    }

    /// The name of the line, beside it. Where there is no room for it, it stands on the line itself, in a gap
    /// of it. It is nearer to its own line than to any other. One name alone would be read as the name of
    /// both lines: all the names of a picture have room, or none is drawn.
    #[must_use]
    pub fn named(self, name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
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

/// How a point looks that is one of several things on a picture: a circle in a colour of its own with a number
/// in it. Built by chaining.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    colour: Color,
    number: String,
    square: bool,
    hollow: bool,
    chosen: bool,
}

impl Mark {
    /// A circle in `colour`.
    #[must_use]
    pub fn new(colour: Color) -> Self {
        Self {
            colour,
            number: String::new(),
            square: false,
            hollow: false,
            chosen: false,
        }
    }

    /// The number in it, a figure or a letter.
    #[must_use]
    pub fn number(self, number: impl Into<String>) -> Self {
        Self {
            number: number.into(),
            ..self
        }
    }

    /// A small square with no number, for what stands at an end of the scale. Where it would cover a round
    /// one it stands beside it, on the side it is on, so both are seen and both can be taken.
    #[must_use]
    pub fn square(self) -> Self {
        Self {
            square: true,
            ..self
        }
    }

    /// Only its outline: the thing is there and is off.
    #[must_use]
    pub fn hollow(self, hollow: bool) -> Self {
        Self { hollow, ..self }
    }

    /// A ring around it: the one that is shown in full elsewhere. It lies over the other points.
    #[must_use]
    pub fn chosen(self, chosen: bool) -> Self {
        Self { chosen, ..self }
    }

    /// How far it goes from its middle.
    fn out(&self) -> f32 {
        if self.chosen {
            CHOSEN + RING / 2.0
        } else if self.square {
            SQUARE + RING
        } else {
            MARK + RING
        }
    }
}

type Change<'a, M> = Box<dyn Fn(f32, f32) -> M + 'a>;
type Hold<'a, M> = Box<dyn Fn(bool) -> M + 'a>;
type Turn<'a, M> = Box<dyn Fn(mouse::ScrollDelta) -> M + 'a>;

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
    on_wheel: Option<Turn<'a, M>>,
    on_double: Option<M>,
    menu: Vec<Entry<M>>,
    mark: Option<Mark>,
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
            on_wheel: None,
            on_double: None,
            menu: Vec::new(),
            mark: None,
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

    /// The wheel over the point turns something it does not show by its place. Shift and Ctrl leave the wheel
    /// to the parent, and so does a list that is being scrolled ([`crate::wheel`]).
    #[must_use]
    pub fn on_wheel(self, turn: impl Fn(mouse::ScrollDelta) -> M + 'a) -> Self {
        Self {
            on_wheel: Some(Box::new(turn)),
            ..self
        }
    }

    /// A double click on the point; the second press does not take hold of it.
    #[must_use]
    pub fn on_double(self, message: M) -> Self {
        Self {
            on_double: Some(message),
            ..self
        }
    }

    /// It is drawn as this mark, not as a point in the colour of the text.
    #[must_use]
    pub fn mark(self, mark: Mark) -> Self {
        Self {
            mark: Some(mark),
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

    /// How near the mouse takes it.
    fn hit(&self) -> f32 {
        if self.mark.is_some() { MARK_HIT } else { HIT }
    }

    fn is_square(&self) -> bool {
        self.mark.as_ref().is_some_and(|mark| mark.square)
    }
}

/// A screen with lines and points; built by chaining and turned into an element with `into()`.
pub struct Plot<'a, M> {
    colour: Color,
    height: Length,
    lines: Vec<Line>,
    handles: Vec<Handle<'a, M>>,
    rules: Vec<f32>,
    levels: Vec<(f32, String)>,
    ticks: Vec<(f32, String)>,
    guides: Vec<(f32, String)>,
    top: String,
    now: Option<f32>,
    lit: bool,
    wide: bool,
    head: bool,
    disabled: bool,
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
        rules: Vec::new(),
        levels: Vec::new(),
        ticks: Vec::new(),
        guides: Vec::new(),
        top: String::new(),
        now: None,
        lit: false,
        wide: false,
        head: false,
        disabled: false,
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
    /// can go there. The hand knows the point it holds by its place among them: keep their order from one view
    /// to the next, whatever is chosen.
    #[must_use]
    pub fn handle(mut self, handle: Handle<'a, M>) -> Self {
        self.handles.push(handle);
        self
    }

    /// One more hairline across the screen, at the height `y`: the zero of the lines, a step of the scale.
    #[must_use]
    pub fn rule(mut self, y: f32) -> Self {
        self.rules.push(y);
        self
    }

    /// One more hairline across, with `words` at its right end («−12», «In»). The words of all the levels
    /// stand in a column that the lines do not enter; the ones that would cover those before them are not
    /// drawn.
    #[must_use]
    pub fn level(mut self, y: f32, words: impl Into<String>) -> Self {
        self.levels.push((y, words.into()));
        self
    }

    /// Upright hairlines at these places.
    #[must_use]
    pub fn ticks(self, ticks: impl IntoIterator<Item = f32>) -> Self {
        Self {
            ticks: (ticks.into_iter()).map(|x| (x, String::new())).collect(),
            ..self
        }
    }

    /// One more upright hairline, with `words` at its top («100», «1k»). Words that have no room before the
    /// next one are not drawn.
    #[must_use]
    pub fn tick(mut self, x: f32, words: impl Into<String>) -> Self {
        self.ticks.push((x, words.into()));
        self
    }

    /// A dashed line down the picture at `x`, with `words` at its top that come before those of the scale:
    /// where a thing ends, a threshold.
    #[must_use]
    pub fn guide(mut self, x: f32, words: impl Into<String>) -> Self {
        self.guides.push((x, words.into()));
        self
    }

    /// Words in the upper left corner: what the top of the picture is («+18»).
    #[must_use]
    pub fn top(self, words: impl Into<String>) -> Self {
        Self {
            top: words.into(),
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

    /// What the picture is about is switched off (`disabled`): all of it goes toward the ground, as the knobs
    /// beside it do, and has no light. Its points are still taken by the hand they were given.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        Self { disabled, ..self }
    }

    /// The lines go from edge to edge and stand on the lower one: a part of a longer scale.
    #[must_use]
    pub fn wide(self) -> Self {
        Self { wide: true, ..self }
    }

    /// The upper row is of the words alone: the picture begins under it. For lines that go up to the edge.
    #[must_use]
    pub fn head(self) -> Self {
        Self { head: true, ..self }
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
        let top = if self.head {
            pad.max(SPACE_0_5 + line_height(words_face()))
        } else {
            pad
        };
        let width = (size.width - side - side.max(self.column())).max(1.0);
        let height = (size.height - top - side).max(1.0);
        Rectangle::new(Point::new(side, top), Size::new(width, height))
    }

    /// Width of the column of the words at the right; 0 without them.
    fn column(&self) -> f32 {
        let face = words_face();
        let words = (self.levels.iter()).filter(|(_, words)| !words.is_empty());
        words
            .map(|(_, words)| measure::measured(words, face) + 2.0 * SPACE_1)
            .fold(0.0, f32::max)
    }

    /// Where the place of a point is on a screen of `size`: the point is whole inside it.
    fn own_dot(&self, handle: &Handle<'a, M>, size: Size) -> Point {
        let at = placed(self.area(size), handle.at);
        let pad = handle.mark.as_ref().map_or(self.pad(), Mark::out);
        Point::new(whole(at.x, size.width, pad), whole(at.y, size.height, pad))
    }

    /// Where a point stands on a screen of `size`: in its place, or beside a round mark it would cover
    /// ([`Mark::square`]).
    fn dot(&self, handle: &Handle<'a, M>, size: Size) -> Point {
        let own = self.own_dot(handle, size);
        if !handle.is_square() {
            return own;
        }
        let round = (self.handles.iter())
            .filter(|other| other.mark.is_some() && !other.is_square())
            .map(|other| self.own_dot(other, size))
            .filter(|other| other.distance(own) < APART)
            .min_by(|a, b| a.distance(own).total_cmp(&b.distance(own)));
        let Some(other) = round else {
            return own;
        };
        let aside = (APART * APART - (own.y - other.y).powi(2)).max(0.0).sqrt();
        let x = other.x + aside.copysign(own.x - other.x - f32::EPSILON);
        Point::new(whole(x, size.width, SQUARE), own.y)
    }

    /// The points from the lowest to the upper one: as they were given, the chosen one over them.
    fn over(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.handles.len()).collect();
        order.sort_by_key(|n| {
            let mark = self.handles[*n].mark.as_ref();
            mark.is_some_and(|mark| mark.chosen)
        });
        order
    }

    /// The point the mouse takes at `at`: the nearest, and the upper of two as near.
    fn hit(&self, size: Size, at: Point) -> Option<usize> {
        (self.over().into_iter().rev())
            .map(|n| (n, self.dot(&self.handles[n], size).distance(at)))
            .filter(|(n, away)| *away <= self.handles[*n].hit())
            .min_by(|a, b| a.1.total_cmp(&b.1))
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

/// The face of the words of a picture.
fn words_face() -> Face {
    Face::new(crate::standard::text(TEXT_XS), FontKind::Regular)
}

fn line_height(face: Face) -> f32 {
    face.size * crate::standard::leading(face.size)
}

/// `at` on a side `long`, no nearer than `pad` to its ends; on a side shorter than that, at its start.
fn whole(at: f32, long: f32, pad: f32) -> f32 {
    at.min(long - pad).max(pad)
}

/// The square around `at`, `half` of its side to each way.
fn around(at: Point, half: f32) -> Rectangle {
    let side = 2.0 * half;
    Rectangle::new(at - Vector::new(half, half), Size::new(side, side))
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
                let side = 2.0 * handle.hit();
                let room = space().width(side).height(side);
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
    click: Option<Click>,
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
    /// The part of the screen that was in sight in the last frame, from its corner.
    seen: Rectangle,
}

impl Kept {
    /// The drawing that is ready for `drawing` with `seen` of it in sight.
    ///
    /// iced on a graphics card prepares the words of a ready drawing once, cut by the place they were
    /// first seen in. A place that has grown since, a panel that opens, would show them cut for good:
    /// so more in sight is a new drawing.
    fn ready(&mut self, drawing: Drawing, seen: Rectangle) -> (&Drawing, &canvas::Cache) {
        let grown = !seen.is_within(&self.seen);
        self.seen = seen;
        if grown || self.of.as_ref() != Some(&drawing) {
            // A new one and never the old one over: a part may be drawn twice in a frame.
            self.ready = canvas::Cache::new();
        }
        (self.of.insert(drawing), &self.ready)
    }
}

/// What of `bounds` is in sight, from its own corner: a screen that only moves has as much in sight as
/// before. To a quarter of a point, for a place far from the start of the window is not exact.
fn in_sight(bounds: Rectangle, viewport: Rectangle) -> Rectangle {
    let Some(seen) = bounds.intersection(&viewport) else {
        return Rectangle::default();
    };
    let near = |at: f32| (at * 4.0).round() / 4.0;
    Rectangle {
        x: near(seen.x - bounds.x),
        y: near(seen.y - bounds.y),
        width: near(seen.width),
        height: near(seen.height),
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Drawing {
    area: Rectangle,
    radius: f32,
    lines: Vec<Line>,
    /// Where each point stands, whether it is larger, and its own look.
    dots: Vec<(Point, bool, Option<Mark>)>,
    rules: Vec<f32>,
    levels: Vec<(f32, String)>,
    /// Width of the column of the words at the right.
    column: f32,
    ticks: Vec<(f32, String)>,
    guides: Vec<(f32, String)>,
    top: String,
    now: Option<f32>,
    inks: Inks,
    disabled: bool,
    /// Where the canvas starts on the screen: its fraction of a pixel moves the hairlines.
    canvas: Point,
    scale: f32,
    lit: bool,
    glow: u16,
    /// The words drawn while a test records them are drawn anew.
    epoch: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Inks {
    ground: Color,
    grid: Color,
    line: Color,
    quiet: Color,
    words: Color,
    dot: Color,
    position: Color,
}

impl Inks {
    fn of(colour: Color) -> Self {
        look::with(|look| {
            let fit = |want, floor| state::ink(look, Spot::Workspace, Shows::Still, want, floor);
            let ink = |want| fit(want, GRAPHIC_MIN);
            Self {
                ground: look.colors.workspace,
                grid: theme::tk(|t| t.grid_faint),
                line: ink(colour),
                quiet: ink(theme::text_faint()),
                words: fit(theme::text_faint(), TEXT_MIN),
                dot: look.materials.t1,
                position: look.materials.position,
            }
        })
    }
}

impl Inks {
    /// The inks of a picture of what is switched off.
    fn disabled(self, disabled: bool) -> Self {
        if !disabled {
            return self;
        }
        let off = |ink| state::disabled(ink, self.ground);
        Self {
            ground: self.ground,
            grid: off(self.grid),
            line: off(self.line),
            quiet: off(self.quiet),
            words: off(self.words),
            dot: off(self.dot),
            position: off(self.position),
        }
    }
}

/// `want` as the line of a thing on a picture.
fn seen(want: Color) -> Color {
    look::with(|look| state::ink(look, Spot::Workspace, Shows::Still, want, GRAPHIC_MIN))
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
        for y in (self.rules.iter()).chain(self.levels.iter().map(|(y, _)| y)) {
            let y = placed(self.area, Point::new(0.0, *y)).y;
            let from = into_corner(self.radius, y, size.height);
            let end = size.width - from.max(self.column);
            crate::canvas::hline(frame, from, end - from, y, inks.grid);
        }
        for (tick, _) in &self.ticks {
            let x = placed(self.area, Point::new(*tick, 0.0)).x;
            let from = into_corner(self.radius, x, size.width);
            crate::canvas::vline(frame, x, from, size.height - 2.0 * from, inks.grid);
        }
        let said = self.said(size);
        for (words, place, ink) in &said {
            Label::new(words, place.position(), words_face(), *ink)
                .align(iced::widget::text::Alignment::Left, Vertical::Top)
                .draw(frame);
        }
        for (x, _) in &self.guides {
            let x = placed(self.area, Point::new(*x, 0.0)).x;
            let from = into_corner(self.radius, x, size.width);
            let line = [Point::new(x, from), Point::new(x, size.height - from)];
            frame.stroke(
                &path(line.map(|at| self.on_pixels(at))),
                crate::canvas::dashed(inks.quiet, PALE, &DASH_SCALE),
            );
        }
        let names = self.names(size, &said);
        for (line, name) in self.lines.iter().zip(&names) {
            self.line(frame, line, *name);
        }
        for (line, name) in self.lines.iter().zip(&names) {
            if let Some(name) = name {
                Label::new(&line.name, name.position(), words_face(), inks.words)
                    .align(iced::widget::text::Alignment::Left, Vertical::Top)
                    .draw(frame);
            }
        }
        if let Some(x) = self.now {
            let x = placed(self.area, Point::new(x, 0.0)).x;
            let from = into_corner(self.radius, x, size.width);
            crate::light::play_line_as(frame, x, from, size.height - 2.0 * from, false);
        }
        for (at, large, mark) in &self.dots {
            let grown = if *large { GROWS } else { 0.0 };
            if let Some(mark) = mark {
                self.mark(frame, *at, grown, mark);
                continue;
            }
            let r = DOT + grown;
            frame.fill(&Path::circle(*at, r + RING), inks.ground);
            frame.fill(&Path::circle(*at, r), inks.dot);
        }
    }

    /// `want` as the line of a thing on this picture.
    fn own(&self, want: Color) -> Color {
        let ink = seen(want);
        if self.disabled {
            state::disabled(ink, self.inks.ground)
        } else {
            ink
        }
    }

    /// The middle of an upright line a pixel thick at `at`, on the pixels of the screen.
    fn on_pixels(&self, at: Point) -> Point {
        Point::new(crate::canvas::vline_box(at.x, 0.0, 1.0).center_x(), at.y)
    }

    /// The words of the picture and where they stand: the column at the right, then the upper row — first those
    /// of the guides, then the ones of the scale that have room beside them. The lines go over them.
    fn said(&self, size: Size) -> Vec<(&str, Rectangle, Color)> {
        let face = words_face();
        let high = line_height(face);
        let sized = |x: f32, y: f32, words: &str| {
            let wide = measure::measured(words, face);
            Rectangle::new(Point::new(x, y), Size::new(wide, high))
        };
        let free = |said: &[(&str, Rectangle, Color)], place: &Rectangle| {
            !said.iter().any(|(_, other, _)| other.intersects(place))
        };
        let mut said: Vec<(&str, Rectangle, Color)> = Vec::new();
        for (y, words) in self.levels.iter().filter(|(_, words)| !words.is_empty()) {
            let y = placed(self.area, Point::new(0.0, *y)).y - high / 2.0;
            let y = y.min(size.height - high - SPACE_0_5).max(SPACE_0_5);
            let place = sized(size.width - self.column + SPACE_1, y, words);
            if free(&said, &place) {
                said.push((words, place, self.inks.words));
            }
        }
        let end = size.width - self.column;
        let x_of = |x: f32| placed(self.area, Point::new(x, 0.0)).x;
        for (x, words) in self.guides.iter().filter(|(_, words)| !words.is_empty()) {
            let after = sized(x_of(*x) + SPACE_1, SPACE_0_5, words);
            let before = Rectangle {
                x: x_of(*x) - SPACE_1 - after.width,
                ..after
            };
            let place = [after, before]
                .into_iter()
                .find(|place| place.x >= 0.0 && place.x + place.width <= end && free(&said, place));
            said.extend(place.map(|place| (words.as_str(), place, self.inks.dot)));
        }
        let mut row: Vec<(f32, &str)> = (self.ticks.iter())
            .map(|(x, words)| (x_of(*x), words.as_str()))
            .collect();
        row.push((into_corner(self.radius, SPACE_0_5, size.height), &self.top));
        row.retain(|(_, words)| !words.is_empty());
        row.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (n, (x, words)) in row.iter().enumerate() {
            let end = row.get(n + 1).map_or(end, |next| next.0);
            let place = sized(x + SPACE_1, SPACE_0_5, words);
            let crossed = (self.guides.iter()).any(|(x, _)| {
                let x = x_of(*x);
                x > place.x - SPACE_0_5 && x < place.x + place.width + SPACE_0_5
            });
            if measure::fits(words, end - place.x, face) && !crossed && free(&said, &place) {
                said.push((words, place, self.inks.words));
            }
        }
        said
    }

    /// Where the name of each line stands, beside the words `said` ([`names::seats`]).
    fn names(&self, size: Size, said: &[(&str, Rectangle, Color)]) -> Vec<Option<Rectangle>> {
        if self.lines.iter().all(|line| line.name.is_empty()) {
            return vec![None; self.lines.len()];
        }
        let face = words_face();
        let mut taken: Vec<Rectangle> = said.iter().map(|(_, place, _)| *place).collect();
        taken.extend(self.guides.iter().map(|(x, _)| {
            let x = placed(self.area, Point::new(*x, 0.0)).x;
            Rectangle::new(
                Point::new(x - SPACE_0_5, 0.0),
                Size::new(SPACE_1, size.height),
            )
        }));
        taken.extend(self.lines.iter().filter_map(|line| self.of_stems(line)));
        let drawn = |line: &Line| line.stems.is_none() && line.kind != Kind::Shade;
        let lines: Vec<names::Named> = (self.lines.iter())
            .map(|line| names::Named {
                line: if drawn(line) {
                    names::dense(line.points.iter().map(|at| placed(self.area, *at)))
                } else {
                    Vec::new()
                },
                name: (!line.name.is_empty())
                    .then(|| Size::new(measure::measured(&line.name, face), line_height(face))),
            })
            .collect();
        names::seats(&lines, &taken, self.area)
    }

    /// The room all the stems of a line take together.
    fn of_stems(&self, line: &Line) -> Option<Rectangle> {
        let base = line.stems?;
        let ends = (line.points.iter()).flat_map(|at| [*at, Point::new(at.x, base)]);
        ends.map(|at| around(placed(self.area, at), SPACE_0_5))
            .reduce(|all, one| all.union(&one))
    }

    /// The mark at `at`, `grown` larger: its middle is on the pixels of the screen, so its edges are even.
    fn mark(&self, frame: &mut Frame, at: Point, grown: f32, mark: &Mark) {
        let inks = self.inks;
        let half = grown + if mark.square { SQUARE } else { MARK };
        let on_pixels = crate::standard::snap_canvas(around(at, half));
        let at = on_pixels.center();
        let shape = |half: f32| {
            if mark.square {
                let place = around(at, half);
                Path::rectangle(place.position(), place.size())
            } else {
                Path::circle(at, half)
            }
        };
        let half = on_pixels.width / 2.0;
        if mark.chosen {
            frame.fill(&Path::circle(at, CHOSEN + grown), inks.ground);
            let ring = pen(inks.dot, RING);
            frame.stroke(&Path::circle(at, CHOSEN + grown), ring);
        } else {
            frame.fill(&shape(half + RING), inks.ground);
        }
        let ink = self.own(mark.colour);
        frame.fill(&shape(half), ink);
        if mark.hollow {
            frame.fill(&shape(half - RING), inks.ground);
        }
        if !mark.square && !mark.number.is_empty() {
            let face = Face::new(crate::standard::text(TEXT_XS), FontKind::Bold);
            Label::new(
                &mark.number,
                at,
                face,
                number_ink(ink, inks.ground, mark.hollow),
            )
            .align(iced::widget::text::Alignment::Center, Vertical::Center)
            .draw(frame);
        }
    }

    /// One line; `name` is where its name stands: a line that goes through it has a gap there.
    fn line(&self, frame: &mut Frame, line: &Line, name: Option<Rectangle>) {
        let inks = self.inks;
        let own = line.ink.map(|ink| self.own(ink));
        let main_ink = own.unwrap_or(inks.line);
        let (ink, width, fill) = match line.kind {
            Kind::Main => (main_ink, LINE, motion::fade(main_ink, FILL)),
            Kind::Pale => {
                let ink = motion::fade(main_ink, PALE_INK);
                (ink, PALE, motion::fade(main_ink, PALE_FILL))
            }
            Kind::Quiet => (inks.quiet, PALE, motion::fade(inks.quiet, PALE_FILL)),
            Kind::Shade => {
                let fill = own.map_or(motion::fade(inks.dot, SHADE), |ink| motion::fade(ink, FILL));
                (inks.quiet, 0.0, fill)
            }
        };
        let been_fill = motion::fade(main_ink, BEEN);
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
        if let Some(base) = line.stems {
            self.stems(frame, line, base, ink);
            return;
        }
        if let Some(dash) = match line.style {
            Style::Solid => None,
            Style::Dashed => Some(&DASH_SCALE),
            Style::Dotted => Some(&DOTS),
        } {
            let points = line.points.iter().map(|at| placed(self.area, *at));
            let pen = crate::canvas::dashed(ink, width, dash);
            for run in names::broken(points, name) {
                frame.stroke(&path(run), pen);
            }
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
            let points = line.points.iter().map(|at| placed(self.area, *at));
            for run in names::broken(points, name) {
                self.stroke(frame, &path(run), ink, width, whole);
            }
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

    /// The points of `line` as stems on the height `base`, their edges on the pixels of the screen. Two in one
    /// place, up and down, are one stem.
    fn stems(&self, frame: &mut Frame, line: &Line, base: f32, ink: Color) {
        let main = line.kind == Kind::Main;
        let wide = if main { STEM } else { THIN_STEM };
        let mut stems: Vec<(Point, Point)> = Vec::new();
        for at in &line.points {
            let foot = placed(self.area, Point::new(at.x, base));
            let end = placed(self.area, *at);
            let (top, low) = (end.y.min(foot.y), end.y.max(foot.y));
            match stems.last_mut().filter(|(last, _)| last.x == end.x) {
                Some((from, to)) => (from.y, to.y) = (from.y.min(top), to.y.max(low)),
                None => stems.push((Point::new(end.x, top), Point::new(end.x, low))),
            }
        }
        for (top, low) in stems {
            if main && self.lit {
                trace::under_line(frame, &path([top, low]), ink);
            }
            let stem = crate::standard::snap_canvas(Rectangle::new(
                Point::new(top.x - wide / 2.0, top.y),
                Size::new(wide, low.y - top.y),
            ));
            frame.fill_rectangle(stem.position(), stem.size(), ink);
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

/// The number in a mark in `ink`: over the colour, or over the ground in a hollow one.
fn number_ink(ink: Color, ground: Color, hollow: bool) -> Color {
    if hollow {
        ink::fit_near(ink, &[ground], TEXT_MIN)
    } else {
        ink::fit_near(ground, &[ink], TEXT_MIN)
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
            dots: (self.plot.over().into_iter())
                .map(|n| {
                    let handle = &self.plot.handles[n];
                    let large = large == Some(n) || handle.held;
                    (self.plot.dot(handle, size), large, handle.mark.clone())
                })
                .collect(),
            rules: self.plot.rules.clone(),
            levels: self.plot.levels.clone(),
            column: self.plot.column(),
            ticks: self.plot.ticks.clone(),
            guides: self.plot.guides.clone(),
            top: self.plot.top.clone(),
            now: self.plot.now,
            inks: Inks::of(self.plot.colour).disabled(self.plot.disabled),
            disabled: self.plot.disabled,
            canvas: crate::standard::canvas_origin(),
            scale: crate::standard::scale(),
            lit: self.plot.lit && !self.plot.disabled,
            glow: look::with(|look| look.choice.glow),
            epoch: crate::canvas::epoch(),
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
        let spots = (self.spots.iter_mut().zip(&mut tree.children))
            .zip(&self.plot.handles)
            .map(|((spot, tree), handle)| {
                let place = around(self.plot.dot(handle, size), handle.hit());
                let limits = layout::Limits::new(Size::ZERO, place.size());
                (spot.as_widget_mut().layout(tree, renderer, &limits)).move_to(place.position())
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
                    let click = Click::new(at, mouse::Button::Left, state.click);
                    state.click = Some(click);
                    if click.kind() == click::Kind::Double
                        && let Some(double) = &self.plot.handles[n].on_double
                    {
                        shell.publish(double.clone());
                        shell.capture_event();
                        return;
                    }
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
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let turn = over.and_then(|n| self.plot.handles[n].on_wheel.as_ref());
                let ours = crate::wheel::value_step(state.modifiers).is_some();
                if let Some(turn) = turn.filter(|_| ours && !crate::wheel::latched()) {
                    shell.publish(turn(*delta));
                    shell.capture_event();
                    return;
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
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        if bounds.width < 1.0 || bounds.height < 1.0 {
            return;
        }
        let seen = in_sight(bounds, *viewport);
        let state = tree.state.downcast_ref::<State>();
        let _canvas = crate::canvas::begin(bounds);
        let drawing = self.drawing(state, bounds);
        let mut kept = state.kept.borrow_mut();
        let (drawing, ready) = kept.ready(drawing, seen);
        let ready = ready.draw(renderer, bounds.size(), |frame| drawing.paint(frame));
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
            let r = GROWS + handle.mark.as_ref().map_or(DOT + RING, Mark::out);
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
