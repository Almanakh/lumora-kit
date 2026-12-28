//! Unfolding: how a body that opens and shuts moves, and what the things inside it do meanwhile.
//!
//! There is one motion, at four sizes ([`Growth`]): a device's card, rows under their head, a plate
//! (a menu, a dropdown) and a window over the window. Whatever the size, it
//!
//! - opens from its own handle: from a head down, from a button away from it;
//! - lets the things inside come one after another ([`arrive`]): each appears and rises to its
//!   place by a few points, nothing is stretched;
//! - draws a value from its zero: a knob's arc, a fader's bar, the fill of a slider ([`Item::sweep`]).
//!   The value itself — a pointer, a thumb, a number — is there from the first frame;
//! - lights up last ([`Item::light`]);
//! - shuts quicker than it opened: first the light goes out, then the content, then the body.
//!
//! A plate and a window are whole from their first frame and gone at once: only the things on them
//! come in turn, and the dimming under a window comes and goes. A plate that faded in was seen empty
//! before its words, and an empty plate reads as a delay.
//!
//! The numbers of a size are a row of the token table ([`Pace`]).
//!
//! Everything here is a pure function of the window clock (`motion::now`), so a frame of a test on a
//! frozen clock is the frame of a window at that moment.
//!
//! - **A turn midway goes from where things are.** The height is a [`Spring`]: given a new target it
//!   keeps its place *and its speed*, so it slows, stops and goes back instead of jumping. A
//!   [`Tween`] (what appears, light) starts again from its value of the moment.
//! - **With reduced motion nothing of this runs**: the body is there or gone at once.
//!
//! The renderer has no opacity of a group, so a thing on its way is seen through its ground laid
//! over it (a veil), in a layer of its own.

use std::cell::Cell;
use std::time::{Duration, Instant};

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::{Color, Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse};

use crate::motion;
pub use crate::reorder::rows;
pub use crate::standard::Pace;
use crate::standard::{self, scale};
use crate::state::Status;

/// The size of the opening motion: what opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Growth {
    /// A card with controls: a device of a chain.
    Device,
    /// Rows under their head: a folder, a section, a list under its button.
    #[default]
    Rows,
    /// A plate over the window: a menu, a dropdown.
    Plate,
    /// A window over the window: a question, settings.
    Window,
}

/// How many rows of a long list come in turn; the rest come with the last of them.
const LINE: usize = 8;

impl Growth {
    /// The numbers of this size, as the live token table has them.
    #[must_use]
    pub fn pace(self) -> Pace {
        match self {
            Self::Device => standard::MOTION_DEVICE,
            Self::Rows => standard::MOTION_ROWS,
            Self::Plate => standard::MOTION_PLATE,
            Self::Window => standard::MOTION_WINDOW,
        }
        .live()
    }

    /// How far past its box the veil of a thing goes: the light of an arc spills over the box of its
    /// knob. Rows lie side by side: a veil of one must not touch its neighbour.
    fn spill(self) -> f32 {
        match self {
            Self::Device => scale::SPACE_1,
            Self::Rows | Self::Plate | Self::Window => 0.0,
        }
    }

    /// When the thing `at` of `items` starts, after the first one. The controls of a card share the
    /// time of the queue, so that all of them come in turn; of a list only the first [`LINE`] rows
    /// do.
    fn start(self, pace: &Pace, at: usize, items: usize) -> Duration {
        if self == Self::Device {
            let step = if items > 1 {
                pace.step.min(pace.within / (items as u32 - 1))
            } else {
                pace.step
            };
            (step * at as u32).min(pace.within)
        } else {
            (pace.step * at.min(LINE - 1) as u32).min(pace.within)
        }
    }

    /// How long `items` things take to come, from the start of the first one to the last light.
    pub(crate) fn queue(self, items: usize) -> Duration {
        let pace = self.pace();
        let last = items.saturating_sub(1);
        self.start(&pace, last, items)
            + pace
                .item
                .max(pace.sweep_wait + pace.sweep)
                .max(pace.light_wait + pace.light)
    }
}

// ---- a spring and a tween ------------------------------------------------------------------

/// A critically damped spring: goes to its target without a bounce and, given a new target
/// midway, keeps its place and its speed — so it slows, stops and turns instead of jumping.
#[derive(Debug, Clone, Copy)]
pub struct Spring {
    x0: f32,
    v0: f32,
    at: Instant,
    to: f32,
    omega: f32,
    /// A target that takes over later: `(when, target, stiffness)`.
    next: Option<(Instant, f32, f32)>,
}

impl Spring {
    /// Nearer to its target than this, in its own units (points), a spring stands.
    const NEAR: f32 = 0.25;

    /// A spring at rest at `value`.
    #[must_use]
    pub fn still(value: f32) -> Self {
        Self {
            x0: value,
            v0: 0.0,
            at: motion::flow(),
            to: value,
            omega: 1.0,
            next: None,
        }
    }

    fn step(x0: f32, v0: f32, to: f32, omega: f32, dt: f32) -> (f32, f32) {
        let d = x0 - to;
        let c = v0 + omega * d;
        let e = (-omega * dt).exp();
        (to + (d + c * dt) * e, (c - omega * (d + c * dt)) * e)
    }

    /// The segment in force at `now`: start place, start speed, start time, target, stiffness.
    fn segment(&self, now: Instant) -> (f32, f32, Instant, f32, f32) {
        match self.next {
            Some((when, to, omega)) if now >= when => {
                let dt = when.saturating_duration_since(self.at).as_secs_f32();
                let (x, v) = Self::step(self.x0, self.v0, self.to, self.omega, dt);
                (x, v, when, to, omega)
            }
            _ => (self.x0, self.v0, self.at, self.to, self.omega),
        }
    }

    /// Where the spring is at `now` and how fast it goes (per second).
    #[must_use]
    pub fn state(&self, now: Instant) -> (f32, f32) {
        let (x0, v0, at, to, omega) = self.segment(now);
        let dt = now.saturating_duration_since(at).as_secs_f32();
        Self::step(x0, v0, to, omega, dt)
    }

    /// Where it is at `now`.
    #[must_use]
    pub fn value(&self, now: Instant) -> f32 {
        if self.resting(now) {
            self.target()
        } else {
            self.state(now).0
        }
    }

    /// Where it will come to rest.
    #[must_use]
    pub fn target(&self) -> f32 {
        self.next.map_or(self.to, |(_, to, _)| to)
    }

    /// Whether it has come to its target and stands.
    #[must_use]
    pub fn resting(&self, now: Instant) -> bool {
        if self.next.is_some_and(|(when, ..)| now < when) {
            return false;
        }
        let (x, v) = self.state(now);
        (x - self.target()).abs() < Self::NEAR && v.abs() < Self::NEAR * 10.0
    }

    /// Goes to `to` with the stiffness `omega` (1/s), starting `wait` from `now`; until then it
    /// keeps going where it went.
    pub fn retarget(&mut self, now: Instant, to: f32, omega: f32, wait: Duration) {
        let (x0, v0, at, was, stiff) = self.segment(now);
        let dt = now.saturating_duration_since(at).as_secs_f32();
        let (x, v) = Self::step(x0, v0, was, stiff, dt);
        let (to, omega, next) = if wait.is_zero() {
            (to, omega, None)
        } else {
            (was, stiff, Some((now + wait, to, omega)))
        };
        *self = Self {
            x0: x,
            v0: v,
            at: now,
            to,
            omega,
            next,
        };
    }

    /// The same motion to another end: what it goes to has changed its size on the way.
    pub fn aim(&mut self, now: Instant, to: f32) {
        if let Some((when, _, omega)) = self.next
            && now < when
        {
            self.next = Some((when, to, omega));
        } else {
            let omega = self.segment(now).4;
            self.retarget(now, to, omega, Duration::ZERO);
        }
    }
}

/// A value that goes from where it is to a target over a length along a curve, after a wait.
#[derive(Debug, Clone, Copy)]
pub struct Tween {
    from: f32,
    to: f32,
    start: Instant,
    length: Duration,
    curve: [f32; 4],
}

impl Tween {
    /// A value at rest.
    #[must_use]
    pub fn still(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            start: motion::flow(),
            length: Duration::ZERO,
            curve: scale::EASE_OUT,
        }
    }

    /// The value at `now`.
    #[must_use]
    pub fn value(&self, now: Instant) -> f32 {
        if now < self.start {
            return self.from;
        }
        let since = now.saturating_duration_since(self.start);
        self.from + (self.to - self.from) * share(since, self.length, self.curve)
    }

    /// Where it goes.
    #[must_use]
    pub fn target(&self) -> f32 {
        self.to
    }

    /// Whether it has arrived.
    #[must_use]
    pub fn resting(&self, now: Instant) -> bool {
        now >= self.start + self.length
    }

    /// Goes to `to` from its value of the moment: waits `wait`, then moves over `length`.
    pub fn retarget(
        &mut self,
        now: Instant,
        to: f32,
        wait: Duration,
        length: Duration,
        curve: [f32; 4],
    ) {
        *self = Self {
            from: self.value(now),
            to,
            start: now + wait,
            length,
            curve,
        };
    }
}

/// How much of a motion of `length` along `curve` is done after `since`; its ends are exact.
fn share(since: Duration, length: Duration, curve: [f32; 4]) -> f32 {
    if since >= length {
        1.0
    } else if since.is_zero() {
        0.0
    } else {
        motion::bezier(
            standard::ease(curve),
            since.as_secs_f32() / length.as_secs_f32(),
        )
    }
}

// ---- what the things inside are told -------------------------------------------------------

/// How far one thing inside an opening body has come ([`item`]): each share is 0 at its start
/// and 1 in place.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Item {
    /// How much of it is seen; it also rises to its place by this.
    pub arrive: f32,
    /// How much of its arc, bar or curve is drawn: from its zero toward its value. The value itself
    /// is not this: a pointer and a number show it at once.
    pub sweep: f32,
    /// How strong its light is: 0 — an unlit line, 1 — as at rest (a little more on the way).
    pub light: f32,
    /// What an unlit line has of its colour.
    unlit: f32,
    /// The colour under the thing: what covers the part of it that has yet to light up.
    ground: Color,
}

impl Item {
    fn of(pace: &Pace, since: Duration, light: f32, ground: Color) -> Self {
        let after =
            |wait: Duration, length, curve| share(since.saturating_sub(wait), length, curve);
        Self {
            arrive: after(Duration::ZERO, pace.item, scale::EASE_OUT),
            sweep: after(pace.sweep_wait, pace.sweep, scale::EASE_SWEEP),
            light: after(pace.light_wait, pace.light, scale::EASE_LIGHT) * light,
            unlit: pace.unlit,
            ground,
        }
    }

    fn resting(&self) -> bool {
        self.arrive >= 1.0 && self.sweep >= 1.0 && self.light == 1.0
    }

    /// The end of a line that is drawn from `origin` to `value`, as much of it as there is now.
    #[must_use]
    pub fn drawn(&self, origin: f32, value: f32) -> f32 {
        origin + (value - origin) * self.sweep.clamp(0.0, 1.0)
    }

    /// `colour` of a line as lit as it is now.
    #[must_use]
    pub fn lit(&self, colour: Color) -> Color {
        let lit = self.light.clamp(0.0, 1.0);
        motion::fade(colour, self.unlit + (1.0 - self.unlit) * lit)
    }

    /// What to lay over a fill that lights up last (a chosen row, the main button of a window) before
    /// its words are drawn: the ground, so much of it as the light has yet to come.
    #[must_use]
    pub(crate) fn dusk(&self) -> Color {
        let dark = 1.0 - self.light.clamp(0.0, 1.0);
        motion::fade(self.ground, dark * (1.0 - self.unlit))
    }
}

/// What a body tells the things drawn inside it: when they started to come and how lit they are.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Stage {
    pub growth: Growth,
    /// How long ago the first thing started to come; `None` — not yet.
    pub since: Option<Duration>,
    /// The light of everything inside, 0–1 (it goes out before the body shuts).
    pub light: f32,
    /// The colour under the things: what hides one that has not come yet.
    pub ground: Color,
    /// How many things the body counted at its last frame (0 — not known yet).
    pub items: usize,
    /// The next thing's place in the queue.
    pub next: usize,
}

thread_local! {
    static STAGE: Cell<Option<Stage>> = const { Cell::new(None) };
    static ITEM: Cell<Option<Item>> = const { Cell::new(None) };
    static TURN: Cell<Option<f32>> = const { Cell::new(None) };
    static UNDER: Cell<f32> = const { Cell::new(0.0) };
    static GROUND: Cell<Option<Color>> = const { Cell::new(None) };
    /// The body being drawn and the lower edge of its drawer now ([`edged`]).
    static EDGE: Cell<Option<(Rectangle, f32)>> = const { Cell::new(None) };
    static PLATE: Cell<Option<Shown>> = const { Cell::new(None) };
    /// How many things the surface of the plate being drawn has counted.
    static COUNTED: Cell<usize> = const { Cell::new(0) };
    /// How much a window dims what is under it when it is all there.
    static DIM: Cell<f32> = const { Cell::new(0.0) };
    /// When a hand last pressed a button or a key ([`touched`]).
    static HAND: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Draws a body's content on `stage`; returns how many things it counted. Without a stage the
/// content is drawn on the one around it, if there is one.
pub(crate) fn staged(stage: Option<Stage>, draw: impl FnOnce()) -> usize {
    let Some(stage) = stage else {
        draw();
        return 0;
    };
    let before = STAGE.with(|cell| cell.replace(Some(stage)));
    // The things of a body inside a thing of another body come in the turn of their own.
    let thing = ITEM.with(|cell| cell.replace(None));
    draw();
    ITEM.with(|cell| cell.set(thing));
    STAGE
        .with(|cell| cell.replace(before))
        .map_or(0, |stage| stage.next)
}

/// Draws the body of a drawer that lies on `ground`: a drawer inside it lies there too.
pub(crate) fn grounded(ground: Color, draw: impl FnOnce()) {
    let before = GROUND.with(|cell| cell.replace(Some(ground)));
    draw();
    GROUND.with(|cell| cell.set(before));
}

/// Draws the content of a card that lies in a body on its way: what comes in turn on the card is seen
/// through the colour of the card, not of what the card lies on.
pub(crate) fn on_card(draw: impl FnOnce()) {
    let Some(stage) = STAGE.with(Cell::get) else {
        draw();
        return;
    };
    let card = crate::scheme::with(|look| look.colors.card);
    let ground = |ground: Color| {
        STAGE.with(|cell| cell.set(cell.get().map(|stage| Stage { ground, ..stage })));
    };
    ground(card);
    draw();
    ground(stage.ground);
}

/// The colour under the drawer body being drawn; `None` — outside one.
pub(crate) fn ground() -> Option<Color> {
    GROUND.with(Cell::get)
}

/// Draws the body at the bounds given, of which no more than down to the edge given is seen now.
/// `None` — the body is whole.
pub(crate) fn edged(edge: Option<(Rectangle, f32)>, draw: impl FnOnce()) {
    let before = EDGE.with(|cell| cell.replace(edge));
    draw();
    EDGE.with(|cell| cell.set(before));
}

/// `bounds` of a surface, as much of it as there is now: a plate that is the body of a drawer (it goes
/// down to the end of the body and starts near its top) ends at the edge of the drawer. What only lies
/// on a body is cut there as everything else.
pub(crate) fn as_seen(bounds: Rectangle) -> Rectangle {
    // Only the outermost surface: what is on the plate is cut by the plate.
    let Some((body, edge)) = EDGE.with(Cell::take) else {
        return bounds;
    };
    let near = scale::SPACE_2;
    let is_body = bounds.y - body.y <= near
        && (body.y + body.height) - (bounds.y + bounds.height) <= near
        && bounds.y < edge;
    if !is_body {
        return bounds;
    }
    Rectangle {
        height: bounds.height.min(edge - bounds.y),
        ..bounds
    }
}

/// Draws a head whose arrow is turned by `turn` (0 — shut, 1 — open); `None` — its body stands.
pub(crate) fn turned(turn: Option<f32>, draw: impl FnOnce()) {
    let before = TURN.with(|cell| cell.replace(turn));
    draw();
    TURN.with(|cell| cell.set(before));
}

/// How far the body of the head being drawn is open, 0–1, while it moves: for an arrow or a sign
/// that turns with its body ([`chevron::turning`](crate::parts::chevron::turning)). `None` — nothing
/// moves, draw it as at rest.
#[must_use]
pub fn turn() -> Option<f32> {
    TURN.with(Cell::get)
}

/// Draws a head with `below` of its drawer under it now.
pub(crate) fn headed(below: f32, draw: impl FnOnce()) {
    let before = UNDER.with(|cell| cell.replace(below));
    draw();
    UNDER.with(|cell| cell.set(before));
}

/// How much of the drawer is under the head being drawn: what lights the head in the shape of the
/// card reads from it how near the lower corners of the card are. 0 — the head is all there is.
pub(crate) fn below() -> f32 {
    UNDER.with(Cell::get)
}

/// The next thing of the body being drawn and the stage it comes on.
fn next_item() -> Option<(Item, Stage)> {
    // A thing inside a thing (a row in a card that comes whole) comes with it.
    if ITEM.with(Cell::get).is_some() {
        return None;
    }
    STAGE.with(|cell| {
        let mut stage = cell.get()?;
        let pace = stage.growth.pace();
        let start = stage.growth.start(&pace, stage.next, stage.items);
        let item = Item::of(
            &pace,
            stage.since.unwrap_or_default().saturating_sub(start),
            stage.light,
            stage.ground,
        );
        stage.next += 1;
        cell.set(Some(stage));
        Some((item, stage))
    })
}

/// How far the thing being drawn has come: for a part (a knob) or a canvas of the program (a
/// curve) inside [`arrive`]. `None` — nothing moves, draw as at rest.
#[must_use]
pub fn item() -> Option<Item> {
    ITEM.with(Cell::get)
}

/// Who comes in turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Who {
    /// A block the caller named ([`arrive`]).
    Block,
    /// A row, by itself: in a window whole blocks come, not the rows of one.
    Row,
    /// The chosen row of a menu: it stands where it is and lights up last.
    Chosen,
}

/// Draws the thing at `bounds` as far as it has come: `draw` is the thing at rest. `viewport` is where
/// the thing may be seen: nothing of it — its veil either — goes past it. `draw` is given that place as
/// the thing sees it: it is drawn lower, and a layer of its own (a key) would end lower too.
pub(crate) fn come(
    renderer: &mut Renderer,
    bounds: Rectangle,
    viewport: &Rectangle,
    who: Who,
    draw: impl FnOnce(&mut Renderer, &Rectangle),
) {
    use iced::advanced::Renderer as _;
    if who != Who::Block
        && STAGE.with(|cell| {
            cell.get()
                .is_some_and(|stage| stage.growth == Growth::Window)
        })
    {
        draw(renderer, viewport);
        return;
    }
    let Some((item, stage)) = next_item() else {
        draw(renderer, viewport);
        return;
    };
    if item.arrive <= 0.0 {
        return;
    }
    if item.resting() {
        // The things inside it have come too.
        ITEM.with(|cell| cell.set(Some(item)));
        draw(renderer, viewport);
        ITEM.with(|cell| cell.set(None));
        return;
    }
    let rise = if who == Who::Chosen && stage.growth == Growth::Plate {
        0.0
    } else {
        stage.growth.pace().item_rise * (1.0 - item.arrive)
    };
    let raised = |place: Rectangle| Rectangle {
        y: place.y - rise,
        ..place
    };
    let spill = stage.growth.spill();
    // Rows touch: a veil over the part of a row that is below its place would lie on the next one, so
    // the row is cut by its place. A block has air under it, and its veil goes with it.
    let cut = who != Who::Block && spill == 0.0 && rise > 0.0;
    ITEM.with(|cell| cell.set(Some(item)));
    if cut {
        if let Some(place) = bounds.intersection(viewport) {
            crate::finish::lifted(renderer, &place, |renderer| {
                renderer.with_translation(Vector::new(0.0, rise), |renderer| {
                    draw(renderer, &raised(place));
                });
            });
        }
    } else {
        renderer.with_translation(Vector::new(0.0, rise), |renderer| {
            draw(renderer, &raised(*viewport));
        });
    }
    ITEM.with(|cell| cell.set(None));
    if item.arrive < 1.0 {
        let below = if cut { 0.0 } else { spill + rise };
        let covered = Rectangle {
            x: bounds.x - spill,
            y: bounds.y - spill,
            width: bounds.width + 2.0 * spill,
            height: bounds.height + spill + below,
        };
        veil(
            renderer,
            covered,
            *viewport,
            stage.ground,
            1.0 - item.arrive,
        );
    }
}

/// Lays `ground` over `bounds`, as far as `clip` lets, so strongly as `share` says: what is under it
/// is seen by the rest. In a layer of its own, or the letters would come out on top.
pub(crate) fn veil(
    renderer: &mut Renderer,
    bounds: Rectangle,
    clip: Rectangle,
    ground: Color,
    share: f32,
) {
    use iced::advanced::Renderer as _;
    let Some(bounds) = bounds.intersection(&clip) else {
        return;
    };
    renderer.with_layer(bounds, |renderer| {
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                ..renderer::Quad::default()
            },
            motion::fade(ground, share),
        );
    });
}

/// The state `status` that iced gives a part, `live` or not. An iced widget knows its state only after a
/// redraw event and says "disabled" until then, and content that a layout builds anew (a card on its way
/// makes one each frame) is drawn before it. A live part is at rest there.
pub(crate) fn settled(status: Status, live: bool) -> Status {
    if live && status == Status::Disabled {
        Status::Rest
    } else {
        status
    }
}

/// The queue of the things of a body.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Queue {
    /// All of them are in place.
    Done,
    /// They come in turn from this moment.
    From(Instant),
    /// The body was turned back: the queue stands where it was.
    Held(Option<Duration>),
}

impl Queue {
    /// How long ago the first thing started; `None` — it has not.
    pub(crate) fn since(self, now: Instant) -> Option<Duration> {
        match self {
            // Longer than any queue takes.
            Self::Done => Some(Duration::from_secs(60)),
            Self::From(at) => now.checked_duration_since(at),
            Self::Held(since) => since,
        }
    }

    /// The body is turned back: what has come by now leaves together.
    pub(crate) fn hold(&mut self, now: Instant) {
        if let Self::From(_) = self {
            *self = Self::Held(self.since(now));
        }
    }

    /// The body comes after all: the queue goes on from where it was held.
    pub(crate) fn go_on(&mut self, now: Instant) {
        if let Self::Held(since) = *self {
            *self = Self::From(match since {
                Some(since) => now.checked_sub(since).unwrap_or(now),
                None => now,
            });
        }
    }

    /// Whether any of `items` things of a body of this size is still on its way.
    pub(crate) fn busy(self, now: Instant, growth: Growth, items: usize) -> bool {
        matches!(self, Self::From(at) if now < at + growth.queue(items))
    }
}

// ---- a plate over the window ---------------------------------------------------------------

/// A hand has pressed a button or a key: a window that opens now answers it, and moves.
pub(crate) fn touched() {
    HAND.with(|cell| cell.set(Some(motion::now())));
}

/// Nothing has been pressed yet.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn no_hand() {
    HAND.with(|cell| cell.set(None));
}

/// A press or a key among the events of a window is the touch of a hand; its redraw is a step of what
/// is on its way.
pub(crate) fn heard(event: &Event) {
    use iced::keyboard;
    if matches!(
        event,
        Event::Window(iced::window::Event::RedrawRequested(_))
    ) {
        motion::frame();
    }
    if let Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::ButtonReleased(_))
    | Event::Keyboard(keyboard::Event::KeyPressed { .. }) = event
    {
        touched();
    }
}

/// Whether what happens now is the answer to a hand: a window opened by a command from outside, an
/// undo or a start of the program is there at once.
pub(crate) fn by_hand() -> bool {
    HAND.with(Cell::get)
        .is_some_and(|at| motion::since(at) <= standard::duration(ANSWER))
}

/// A change so long after a press is still the answer to it.
pub(crate) const ANSWER: Duration = scale::DURATION_500;

/// The first frame of a plate shows its first things already on their way: the queue starts this much
/// before the press.
const FRAME: Duration = Duration::from_millis(16);

/// What a plate over the window tells the surface that is it.
#[derive(Debug, Clone, Copy)]
struct Shown {
    /// How much of its dimming there is.
    dim: f32,
    /// What its things are told; `None` — nothing moves.
    stage: Option<Stage>,
}

/// The stage of the plate being drawn, for the surface that is it: the next one inside is a surface
/// at rest.
pub(crate) fn take_plate() -> Option<Stage> {
    PLATE.with(Cell::take).and_then(|shown| shown.stage)
}

/// The dimming of the window under a plate, so much of `alpha` as there is of it now.
pub(crate) fn dimmed(alpha: f32) -> f32 {
    let Some(shown) = PLATE.with(Cell::get) else {
        return alpha;
    };
    DIM.with(|cell| cell.set(alpha));
    alpha * shown.dim
}

/// Draws what is on a plate, its things in turn on `stage`.
pub(crate) fn on_plate(stage: Option<Stage>, draw: impl FnOnce()) {
    let moves = stage.is_some();
    let counted = staged(stage, draw);
    if moves {
        COUNTED.with(|cell| cell.set(counted));
    }
}

/// The coming of a plate over the window: a menu, a list, a window. It is whole from its first frame,
/// and its things come in turn. Closed, it is gone at once; the dimming under it goes out.
#[derive(Debug, Clone)]
pub(crate) struct Plate {
    growth: Growth,
    there: bool,
    /// Something still moves: frames are asked for.
    moving: bool,
    dim: Tween,
    queue: Queue,
    items: Cell<usize>,
}

impl Default for Plate {
    fn default() -> Self {
        Self::gone(Growth::Plate)
    }
}

impl Plate {
    /// A plate that is not there.
    pub(crate) fn gone(growth: Growth) -> Self {
        Self {
            growth,
            there: false,
            moving: false,
            dim: Tween::still(0.0),
            queue: Queue::Done,
            items: Cell::new(0),
        }
    }

    pub(crate) fn is_there(&self) -> bool {
        self.there
    }

    /// There or gone at once.
    pub(crate) fn snap(&mut self, there: bool) {
        self.there = there;
        self.moving = false;
        self.dim = Tween::still(f32::from(u8::from(there)));
        self.queue = Queue::Done;
    }

    /// It opens for a hand.
    pub(crate) fn come(&mut self) {
        if self.there {
            return;
        }
        if !motion::enabled() {
            self.snap(true);
            return;
        }
        let now = motion::flow();
        let pace = self.growth.pace();
        self.there = true;
        self.moving = true;
        self.dim
            .retarget(now, 1.0, Duration::ZERO, pace.come, scale::EASE_OUT);
        let start = now + pace.come_wait;
        self.queue = Queue::From(start.checked_sub(FRAME).unwrap_or(start));
    }

    /// It is gone, and its dimming goes out.
    fn leave(&mut self) {
        if !motion::enabled() {
            self.snap(false);
            return;
        }
        self.there = false;
        self.moving = true;
        self.queue = Queue::Done;
        self.dim.retarget(
            motion::flow(),
            0.0,
            Duration::ZERO,
            self.growth.pace().leave,
            scale::EASE_OUT,
        );
    }

    /// A frame of the window: whether another one is needed. What has arrived is at rest from here.
    pub(crate) fn tick(&mut self) -> bool {
        if !self.moving {
            return false;
        }
        let now = motion::flow();
        let busy = motion::enabled()
            && (!self.dim.resting(now) || self.queue.busy(now, self.growth, self.items.get()));
        if !busy {
            self.snap(self.there);
        }
        busy
    }

    /// Draws the plate and what is on it with `draw`; `ground` is the colour of the plate. Returns how
    /// much the plate dims the window under it when it is all there.
    pub(crate) fn draw(&self, ground: Color, draw: impl FnOnce()) -> f32 {
        let now = motion::flow();
        let shown = Shown {
            dim: self.dim.value(now),
            stage: self.moving.then(|| Stage {
                growth: self.growth,
                since: self.queue.since(now),
                light: 1.0,
                ground,
                items: self.items.get(),
                next: 0,
            }),
        };
        let plate = PLATE.with(|cell| cell.replace(Some(shown)));
        let counted = COUNTED.with(|cell| cell.replace(0));
        let dim = DIM.with(|cell| cell.replace(0.0));
        draw();
        PLATE.with(|cell| cell.set(plate));
        let items = COUNTED.with(|cell| cell.replace(counted));
        if self.moving {
            self.items.set(items);
        }
        DIM.with(|cell| cell.replace(dim))
    }
}

/// A place of the window for what opens over it: a window ([`Growth::Window`]), a popover
/// ([`Growth::Plate`]). It is always in the view, with `content` while something is open, so it knows
/// what opened and what closed: opened by a hand (a press or a key a moment ago) the things on it come
/// in turn and the dimming under it comes; closed, it is gone and the dimming goes out. The keys and
/// the mouse are the content's from the first frame; the dimming that goes out holds nothing.
///
/// ```ignore
/// stack![workspace, presence(asking.then(|| modal(question())), Growth::Window)]
/// ```
///
/// Another window in place of an open one is there at once. The blocks of a window that come one
/// after another are [`dialog`](crate::parts::dialog::dialog)'s own; in a window built by hand they
/// are wrapped in [`arrive`].
pub fn presence<'a, M: 'a>(content: Option<Element<'a, M>>, growth: Growth) -> Element<'a, M> {
    Element::new(Presence { content, growth })
}

struct Presence<'a, M> {
    content: Option<Element<'a, M>>,
    growth: Growth,
}

struct Present {
    plate: Plate,
    /// How much the last window dimmed what was under it.
    dims: Cell<f32>,
}

impl<M> Widget<M, Theme, Renderer> for Presence<'_, M> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Present>()
    }

    fn state(&self) -> tree::State {
        let mut plate = Plate::gone(self.growth);
        plate.snap(self.content.is_some());
        tree::State::new(Present {
            plate,
            dims: Cell::new(0.0),
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.content.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(self.content.as_slice());
        let Present { plate, dims } = tree.state.downcast_mut::<Present>();
        let there = self.content.is_some();
        if there == plate.there {
            return;
        }
        if !by_hand() || (!there && dims.get() <= 0.0) {
            plate.snap(there);
        } else if there {
            plate.come();
        } else {
            plate.leave();
        }
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.max();
        let nodes = self
            .content
            .iter_mut()
            .zip(&mut tree.children)
            .map(|(content, tree)| {
                content.as_widget_mut().layout(
                    tree,
                    renderer,
                    &layout::Limits::new(Size::ZERO, size),
                )
            })
            .collect();
        layout::Node::with_children(size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let (Some(content), Some(tree), Some(layout)) = (
            &mut self.content,
            tree.children.first_mut(),
            layout.children().next(),
        ) {
            content
                .as_widget_mut()
                .operate(tree, layout, renderer, operation);
        }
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
        use iced::window;
        heard(event);
        if let Event::Window(window::Event::RedrawRequested(_)) = event
            && tree.state.downcast_mut::<Present>().plate.tick()
        {
            shell.request_redraw();
        }
        if let (Some(content), Some(tree), Some(layout)) = (
            &mut self.content,
            tree.children.first_mut(),
            layout.children().next(),
        ) {
            content.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match (
            &self.content,
            tree.children.first(),
            layout.children().next(),
        ) {
            (Some(content), Some(tree), Some(layout)) => content
                .as_widget()
                .mouse_interaction(tree, layout, cursor, viewport, renderer),
            _ => mouse::Interaction::None,
        }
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
        let state = tree.state.downcast_ref::<Present>();
        if let (Some(content), Some(tree), Some(layout)) = (
            &self.content,
            tree.children.first(),
            layout.children().next(),
        ) {
            let dims = state.plate.draw(crate::theme::panel(), || {
                content
                    .as_widget()
                    .draw(tree, renderer, theme, style, layout, cursor, viewport);
            });
            state.dims.set(dims);
        } else if state.plate.moving {
            use iced::advanced::Renderer as _;
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    ..renderer::Quad::default()
                },
                motion::fade(
                    Color::BLACK,
                    state.dims.get() * state.plate.dim.value(motion::flow()),
                ),
            );
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        self.content.as_mut()?.as_widget_mut().overlay(
            tree.children.first_mut()?,
            layout.children().next()?,
            renderer,
            viewport,
            translation,
        )
    }
}

/// One thing of a body that comes in its turn when the body opens: a control with its words, a
/// screen, a row that is not the kit's. Rows of the kit (`list_row`, the rows of a menu) and the
/// dials of a card come in turn by themselves. At rest it is `content` itself, with no state and no
/// layer of its own.
pub fn arrive<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    Element::new(Arrive {
        content: content.into(),
    })
}

struct Arrive<'a, M> {
    content: Element<'a, M>,
}

impl<M> Widget<M, Theme, Renderer> for Arrive<'_, M> {
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget_mut().layout(tree, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(tree, layout, renderer, operation);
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
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        self.content
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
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
        come(
            renderer,
            layout.bounds(),
            viewport,
            Who::Block,
            |renderer, viewport| {
                self.content
                    .as_widget()
                    .draw(tree, renderer, theme, style, layout, cursor, viewport);
            },
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        self.content
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_rebuilt;
