//! Motion through more than two states, once, several times or without end: `@keyframes` with the
//! `animation-*` words.
//!
//! ```ignore
//! // @keyframes pulse { 50% { opacity: 0.4 } }   animation: pulse 380ms infinite
//! let pulse = keyframes([(0.5, 0.4)]).lasts(scale::DURATION_380).repeat(Repeat::Forever);
//! play(pulse, 1.0, |light| dot(motion::fade(theme::accent(), light)))
//! ```
//!
//! [`Keyframes`] is only the table and its timing: [`Keyframes::value`] says what stands at a moment, so
//! a canvas or a window with a clock of its own may ask it. [`play`] is the element that runs by itself:
//! it begins when it comes to the window, asks for the frames it needs and for none when it is over.
//!
//! What moves is any value that is a [`Tween`]: a number, a colour, a place, a size, several of them in
//! a tuple. What it changes is the view's own matter, where a style sheet names the property.
//!
//! With reduced motion ([`crate::motion::enabled`]) nothing runs: what has an end is at its end, what has
//! none stays as it is without the motion.
//!
//! For one change from a state to another there is [`crate::transition`]: it needs no table.

use std::cell::Cell;
use std::time::{Duration, Instant};

use iced::advanced::Shell;
use iced::{Color, Element, Event, Point, Size, Vector, window};

use crate::blend;
use crate::motion;
use crate::stateful::{Heard, Stateful, stateful};

/// A value that has something between two of its own.
pub trait Tween: Clone {
    /// `share` of the way from this value to `to`: 0 is this one, 1 is `to`. A springy curve asks for
    /// shares beyond both.
    #[must_use]
    fn tween(&self, to: &Self, share: f32) -> Self;
}

impl Tween for f32 {
    fn tween(&self, to: &Self, share: f32) -> Self {
        self + (to - self) * share
    }
}

impl Tween for Color {
    fn tween(&self, to: &Self, share: f32) -> Self {
        let space = blend::Space::Srgb;
        let mut mixed = blend::between(space.take(*self), space.take(*to), share, None);
        mixed.a = mixed.a.clamp(0.0, 1.0);
        space.give(mixed)
    }
}

impl<T: Tween, const N: usize> Tween for [T; N] {
    fn tween(&self, to: &Self, share: f32) -> Self {
        std::array::from_fn(|at| self[at].tween(&to[at], share))
    }
}

/// Values made of numbers: field by field.
macro_rules! by_fields {
    ($($of:ident { $($field:ident),+ })+) => {$(
        impl Tween for $of {
            fn tween(&self, to: &Self, share: f32) -> Self {
                Self { $($field: self.$field.tween(&to.$field, share)),+ }
            }
        }
    )+};
}
by_fields! { Point { x, y } Vector { x, y } Size { width, height } }

/// Several values that move together.
macro_rules! together {
    ($($of:ident $at:tt),+) => {
        impl<$($of: Tween),+> Tween for ($($of,)+) {
            fn tween(&self, to: &Self, share: f32) -> Self {
                ($(self.$at.tween(&to.$at, share),)+)
            }
        }
    };
}
together!(A 0, B 1);
together!(A 0, B 1, C 2);
together!(A 0, B 1, C 2, D 3);

/// How a stretch between two states goes (`animation-timing-function`).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Ease {
    /// `cubic-bezier(…)`; the curves of the tokens are `scale::EASE_*`.
    Curve([f32; 4]),
    /// `linear(…)`: straight lines through the points, each said as the share of the time and the share of
    /// the way there. In order of the time; with none of them it is one straight line.
    Points(Vec<(f32, f32)>),
    /// `steps(…)`: so many equal steps, with nothing between them.
    Steps(u32, Jump),
}

/// Where the first and the last step of [`Ease::Steps`] stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Jump {
    /// The first jump is at once: the first state is not seen.
    Start,
    /// The last jump is at the very end: the last state is not seen.
    #[default]
    End,
    /// Both states are seen.
    None,
    /// Neither is seen.
    Both,
}

impl Ease {
    /// At one pace.
    pub const LINEAR: Self = Self::Points(Vec::new());
    /// `ease`, what a style sheet takes when nothing is said: soon under way, long in coming to rest.
    pub const EASE: Self = Self::Curve([0.25, 0.1, 0.25, 1.0]);
    /// `ease-in`: slow at first.
    pub const EASE_IN: Self = Self::Curve([0.42, 0.0, 1.0, 1.0]);
    /// `ease-out`: slow at last.
    pub const EASE_OUT: Self = Self::Curve([0.0, 0.0, 0.58, 1.0]);
    /// `ease-in-out`: slow at both ends, the same way back as there.
    pub const EASE_IN_OUT: Self = Self::Curve([0.42, 0.0, 0.58, 1.0]);

    /// The share of the way after the share `time` of the time.
    pub fn at(&self, time: f32) -> f32 {
        self.go(time, false)
    }

    /// `resting`: the motion has not begun, so a jump at its very start is still to come.
    fn go(&self, time: f32, resting: bool) -> f32 {
        let time = time.clamp(0.0, 1.0);
        match self {
            // The ends are exact: what has come to rest is where it was to come.
            Self::Curve(_) if time == 0.0 || time == 1.0 => time,
            Self::Curve(curve) => motion::bezier(crate::standard::ease(*curve), time),
            Self::Points(points) => {
                let after = points.partition_point(|(at, _)| *at <= time);
                match (after.checked_sub(1).map(|at| points[at]), points.get(after)) {
                    (Some((from, low)), Some((to, high))) => {
                        low.tween(high, (time - from) / (to - from))
                    }
                    (Some((_, only)), None) => only,
                    (None, Some((_, only))) => *only,
                    (None, None) => time,
                }
            }
            Self::Steps(steps, jump) => {
                let steps = (*steps).max(1) as f32;
                let early = matches!(jump, Jump::Start | Jump::Both);
                let mut step = (time * steps).floor() + if early { 1.0 } else { 0.0 };
                if resting && (time * steps).fract() == 0.0 {
                    step -= 1.0;
                }
                let jumps = match jump {
                    Jump::Start | Jump::End => steps,
                    Jump::None => (steps - 1.0).max(1.0),
                    Jump::Both => steps + 1.0,
                };
                step.clamp(0.0, jumps) / jumps
            }
        }
    }
}

/// One state of the table: what stands at a share of the run (`50% { … }`).
#[derive(Debug, Clone, PartialEq)]
#[must_use]
pub struct Frame<T> {
    at: f32,
    value: T,
    ease: Option<Ease>,
}

/// `value` at the share `at` of one run, 0 to 1.
pub fn frame<T>(at: f32, value: T) -> Frame<T> {
    Frame {
        at: at.clamp(0.0, 1.0),
        value,
        ease: None,
    }
}

impl<T> Frame<T> {
    /// The way from this state to the next goes by `ease`, not by what is said for all.
    pub fn ease(self, ease: Ease) -> Self {
        Self {
            ease: Some(ease),
            ..self
        }
    }
}

impl<T> From<(f32, T)> for Frame<T> {
    fn from((at, value): (f32, T)) -> Self {
        frame(at, value)
    }
}

/// How many times the table is gone through (`animation-iteration-count`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Repeat {
    /// So many, a part of a run too: 1.5 stops in the middle of the second.
    Times(f32),
    /// Without end.
    Forever,
}

/// Which way a run goes (`animation-direction`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Direction {
    /// From the first state to the last.
    #[default]
    Normal,
    /// From the last to the first.
    Reverse,
    /// There, back, there again.
    Alternate,
    /// Back first.
    AlternateReverse,
}

/// What is seen before the run and after it (`animation-fill-mode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Fill {
    /// The element's own value on both sides.
    #[default]
    None,
    /// The state the run ends in stays.
    Forwards,
    /// The state the run begins in stands through the delay.
    Backwards,
    /// Both.
    Both,
}

/// A table of states with its timing; see the [module](self).
#[doc(alias("animation", "@keyframes"))]
#[derive(Debug, Clone, PartialEq)]
#[must_use]
pub struct Keyframes<T> {
    /// In order of their shares; of two at one share the later one said is last.
    frames: Vec<Frame<T>>,
    duration: Duration,
    /// Seconds; below zero the run begins in its middle.
    delay: f64,
    repeat: Repeat,
    direction: Direction,
    fill: Fill,
    ease: Ease,
}

/// The table of `states`, each a share of the run and what stands there. Where the first or the last is
/// not at 0 or 1, the run begins from or comes back to the element's own value.
pub fn keyframes<T>(states: impl IntoIterator<Item = impl Into<Frame<T>>>) -> Keyframes<T> {
    let mut frames: Vec<Frame<T>> = states.into_iter().map(Into::into).collect();
    frames.sort_by(|one, two| one.at.total_cmp(&two.at));
    Keyframes {
        frames,
        duration: Duration::ZERO,
        delay: 0.0,
        repeat: Repeat::Times(1.0),
        direction: Direction::Normal,
        fill: Fill::None,
        ease: Ease::EASE,
    }
}

/// Where a moment falls.
#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Before,
    Within,
    After,
}

impl<T: Tween> Keyframes<T> {
    /// How long one run takes (`animation-duration`): a length of the tokens, `scale::DURATION_*`, or any
    /// other. Nothing moves until it is said.
    pub fn lasts(self, duration: Duration) -> Self {
        Self { duration, ..self }
    }

    /// Waits before the first run (`animation-delay`).
    pub fn delay(self, wait: Duration) -> Self {
        Self {
            delay: wait.as_secs_f64(),
            ..self
        }
    }

    /// Begins as if it had been running for `gone`: an `animation-delay` below zero.
    pub fn skip(self, gone: Duration) -> Self {
        Self {
            delay: -gone.as_secs_f64(),
            ..self
        }
    }

    /// How many times; once when it is not said.
    pub fn repeat(self, repeat: Repeat) -> Self {
        Self { repeat, ..self }
    }

    /// Which way.
    pub fn direction(self, direction: Direction) -> Self {
        Self { direction, ..self }
    }

    /// What is seen before and after.
    pub fn fill(self, fill: Fill) -> Self {
        Self { fill, ..self }
    }

    /// How each stretch between two states goes, if the state does not say its own.
    pub fn ease(self, ease: Ease) -> Self {
        Self { ease, ..self }
    }

    fn duration(&self) -> f64 {
        crate::standard::duration(self.duration).as_secs_f64()
    }

    /// The length of all the runs in seconds.
    fn active(&self) -> f64 {
        match self.repeat {
            Repeat::Times(times) => self.duration() * f64::from(times.max(0.0)),
            Repeat::Forever if self.duration() > 0.0 => f64::INFINITY,
            Repeat::Forever => 0.0,
        }
    }

    /// When all of it is over, the wait and every run; `None` — never.
    pub fn length(&self) -> Option<Duration> {
        let whole = self.delay + self.active();
        whole
            .is_finite()
            .then(|| Duration::from_secs_f64(whole.max(0.0)))
    }

    /// Whether something is still to come `elapsed` after the start.
    pub fn running(&self, elapsed: Duration) -> bool {
        self.length().is_none_or(|whole| elapsed < whole)
    }

    /// What stands `elapsed` after the start; `own` is the element's value without the motion.
    pub fn value(&self, elapsed: Duration, own: &T) -> T {
        let elapsed = elapsed.as_secs_f64();
        let (duration, active) = (self.duration(), self.active());
        let phase = if elapsed < self.delay {
            Phase::Before
        } else if elapsed >= self.delay + active {
            Phase::After
        } else {
            Phase::Within
        };
        let seen = match phase {
            Phase::Before => matches!(self.fill, Fill::Backwards | Fill::Both),
            Phase::Within => true,
            Phase::After => matches!(self.fill, Fill::Forwards | Fill::Both),
        };
        if !seen {
            return own.clone();
        }
        let times = match self.repeat {
            Repeat::Times(times) => f64::from(times.max(0.0)),
            Repeat::Forever => f64::INFINITY,
        };
        // How many runs have gone by, with the part of the one under way.
        let gone = match phase {
            Phase::Before => 0.0,
            Phase::Within => (elapsed - self.delay) / duration,
            Phase::After => times,
        };
        let mut share = if gone.is_finite() { gone.fract() } else { 0.0 };
        let mut run = gone.floor();
        // The end of a run is its last state, not the first one of a run that will not be.
        if share == 0.0 && phase == Phase::After && times > 0.0 {
            share = 1.0;
            run -= 1.0;
        }
        let odd = run.is_finite() && run.rem_euclid(2.0) == 1.0;
        let back = match self.direction {
            Direction::Normal => false,
            Direction::Reverse => true,
            Direction::Alternate => odd,
            Direction::AlternateReverse => !odd,
        };
        if back {
            share = 1.0 - share;
        }
        let resting = match phase {
            Phase::Before => !back,
            Phase::Within => false,
            Phase::After => back,
        };
        self.at(share as f32, resting, own)
    }

    /// What stands where nothing may move: the end of what has one, and what has none is not there.
    pub fn still(&self, own: &T) -> T {
        match self.length() {
            Some(whole) => self.value(whole, own),
            None => own.clone(),
        }
    }

    /// The value at a share of the table.
    fn at(&self, share: f32, resting: bool, own: &T) -> T {
        let after = self.frames.partition_point(|frame| frame.at <= share);
        let before = after.checked_sub(1).map(|at| &self.frames[at]);
        let after = self.frames.get(after);
        // The own value stands at an end of which nothing is said.
        let (from, low, ease) = match before {
            Some(frame) => (frame.at, &frame.value, frame.ease.as_ref()),
            None => (0.0, own, None),
        };
        let (to, high) = match after {
            Some(frame) => (frame.at, &frame.value),
            None if from < 1.0 => (1.0, own),
            None => return low.clone(),
        };
        let ease = ease.unwrap_or(&self.ease);
        low.tween(high, ease.go((share - from) / (to - from), resting))
    }
}

thread_local! {
    /// When something first asked how far [`together`] has come.
    static START: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// A moment for things that move without end and must move as one, wherever they are in the window and
/// whenever they came to it: the time since the first of them. Ask it while drawing.
pub fn together() -> Duration {
    let now = motion::now();
    let start = START.with(|start| {
        let at = start.get().unwrap_or(now);
        start.set(Some(at));
        at
    });
    now.saturating_duration_since(start)
}

/// The view of a value that goes through `frames`: `own` is what it is before, after and without the
/// motion, `view` builds what is seen of it now.
///
/// `view` is called for every frame while it runs, so let it build the few parts that move, not the page
/// around them.
pub fn play<'a, T: Tween, M>(
    frames: Keyframes<T>,
    own: T,
    view: impl Fn(T) -> Element<'a, M> + 'a,
) -> Play<'a, T, M> {
    Play {
        frames,
        own,
        view: Box::new(view),
        name: 0,
        paused: false,
        end: None,
    }
}

/// A view that runs through its states by itself; see [`play`].
#[must_use]
pub struct Play<'a, T, M> {
    frames: Keyframes<T>,
    own: T,
    view: Box<dyn Fn(T) -> Element<'a, M> + 'a>,
    name: u64,
    paused: bool,
    end: Option<M>,
}

impl<T, M> Play<'_, T, M> {
    /// Another number begins it anew, as another `animation-name` does.
    pub fn name(self, name: u64) -> Self {
        Self { name, ..self }
    }

    /// Stands where it is (`animation-play-state`).
    pub fn paused(self, paused: bool) -> Self {
        Self { paused, ..self }
    }

    /// Said once when the last run is over (`animationend`).
    pub fn on_end(self, message: M) -> Self {
        Self {
            end: Some(message),
            ..self
        }
    }
}

/// How far a [`Play`] has come.
pub(crate) struct Run {
    name: u64,
    elapsed: Duration,
    /// The moment `elapsed` was last counted to; `None` — before the first frame and in a pause.
    counted: Option<Instant>,
    over: bool,
}

impl<'a, T: Tween + 'a, M: Clone + 'a> Stateful<'a, M> for Play<'a, T, M> {
    type State = Run;
    type Event = M;

    fn begin(&self) -> Run {
        Run {
            name: self.name,
            elapsed: Duration::ZERO,
            counted: None,
            over: false,
        }
    }

    fn renew(&self, run: &mut Run) {
        if run.name != self.name {
            *run = self.begin();
        }
    }

    fn view(&self, run: &Run) -> Element<'a, M> {
        (self.view)(if motion::enabled() {
            self.frames.value(run.elapsed, &self.own)
        } else {
            self.frames.still(&self.own)
        })
    }

    fn update(&self, _run: &mut Run, message: M, shell: &mut Shell<'_, M>) {
        shell.publish(message);
    }

    fn hear(&self, run: &mut Run, heard: &Heard<'_>, shell: &mut Shell<'_, M>) -> bool {
        if !matches!(
            heard.event,
            Event::Window(window::Event::RedrawRequested(_))
        ) || run.over
        {
            return false;
        }
        if self.paused {
            run.counted = None;
            return false;
        }
        let now = motion::now();
        // The time begins with the first frame: what came before it, nobody has seen.
        let counted = run.counted.replace(now).unwrap_or(now);
        let was = run.elapsed;
        run.elapsed += now.saturating_duration_since(counted);
        if !motion::enabled() {
            // Without an end there is nothing to come to, and no frames to ask for.
            let Some(whole) = self.frames.length() else {
                return false;
            };
            run.elapsed = whole;
        }
        if self.frames.running(run.elapsed) {
            shell.request_redraw();
        } else {
            run.over = true;
            if let Some(message) = &self.end {
                shell.publish(message.clone());
            }
        }
        run.elapsed != was
    }
}

impl<'a, T: Tween + 'a, M: Clone + 'a> From<Play<'a, T, M>> for Element<'a, M> {
    fn from(play: Play<'a, T, M>) -> Self {
        stateful(play)
    }
}

#[cfg(test)]
mod tests;
