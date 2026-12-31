//! A slider with two thumbs, for the least and the greatest of something: a price from and to, the
//! hours of a day. The track, the light and the thumbs are those of a [`slider`](mod@super::slider);
//! the lit part lies between the two.
//!
//! ```ignore
//! range_slider(self.from, self.to, theme::accent())
//!     .names("From", "To")
//!     .least(0.05)
//!     .on_change(Message::Price)
//! ```
//!
//! The mouse takes the thumb that is nearer to it. One never goes past the other: it stops at it, or
//! [`RangeSlider::least`] before it. HTML has no such field; two `<input type="range">` over one another
//! are what is made in its place.

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse::click::{self, Click};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::{
    Color, Element, Event, Length, Rectangle, Renderer, Size, Theme, keyboard, mouse, touch,
};

use super::slider::{self, Flow, at, on_step, rail, stepped};
use crate::hand::{End, Hand, Words};
use crate::meaning::{self, Meaning, Role};
use crate::state::Status;
use crate::value_keys::{Act, Keys};

type Change<'a, M> = Box<dyn Fn(f32, f32) -> M + 'a>;

/// A slider with two thumbs; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct RangeSlider<'a, M> {
    ends: Ends,
    default: Ends,
    colour: Color,
    on_change: Option<Change<'a, M>>,
    on_release: Option<M>,
    step: Option<f32>,
    least: f32,
    status: Option<(Which, Status)>,
    names: (&'a str, &'a str),
    focused: Option<Which>,
}

/// One of the two thumbs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Which {
    #[default]
    Low,
    High,
}

/// The two values, the lesser first.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Ends {
    low: f32,
    high: f32,
}

impl Ends {
    fn new(low: f32, high: f32) -> Self {
        let (low, high) = (low.clamp(0.0, 1.0), high.clamp(0.0, 1.0));
        Self {
            low: low.min(high),
            high: high.max(low),
        }
    }

    fn get(self, which: Which) -> f32 {
        match which {
            Which::Low => self.low,
            Which::High => self.high,
        }
    }

    /// With one of them at `value`, no nearer to the other than `least`.
    fn with(self, which: Which, value: f32, least: f32) -> Self {
        match which {
            Which::Low => Self {
                low: value.min(self.high - least).max(0.0),
                ..self
            },
            Which::High => Self {
                high: value.max(self.low + least).min(1.0),
                ..self
            },
        }
    }

    /// The one a hand at `value` means. Of two in one place it is the one that can go there.
    fn nearest(self, value: f32) -> Which {
        let (low, high) = ((value - self.low).abs(), (value - self.high).abs());
        let one_place = (self.high - self.low).abs() <= f32::EPSILON;
        let upper = if one_place {
            value > self.high || (value >= self.high && self.high < 1.0)
        } else {
            high < low
        };
        if upper { Which::High } else { Which::Low }
    }
}

/// A slider from `low` to `high`, shares of its range from 0 to 1, with the light of `colour`
/// between them.
#[doc(alias("range", "dual slider", "double slider", "input type=range"))]
pub fn range_slider<'a, M>(low: f32, high: f32, colour: Color) -> RangeSlider<'a, M> {
    RangeSlider {
        ends: Ends::new(low, high),
        default: Ends::new(0.0, 1.0),
        colour,
        on_change: None,
        on_release: None,
        step: None,
        least: 0.0,
        status: None,
        names: ("", ""),
        focused: None,
    }
}

impl<'a, M> RangeSlider<'a, M> {
    /// The message for new values, the lesser first. Without it the slider is switched off, and
    /// only shows them.
    pub fn on_change(mut self, change: impl Fn(f32, f32) -> M + 'a) -> Self {
        self.on_change = Some(Box::new(change));
        self
    }

    /// The message for the end of a change, when the hand let go: the moment to search anew.
    pub fn on_release(mut self, message: M) -> Self {
        self.on_release = Some(message);
        self
    }

    /// The values a double click at a thumb puts it back to: the whole range by itself.
    pub fn default_value(mut self, low: f32, high: f32) -> Self {
        self.default = Ends::new(low, high);
        self
    }

    /// Values stand on multiples of `step`, a share of the whole.
    pub fn step(mut self, step: f32) -> Self {
        self.step = (step > 0.0).then_some(step.min(1.0));
        self
    }

    /// The thumbs come no nearer to each other than this share of the whole.
    pub fn least(mut self, least: f32) -> Self {
        self.least = least.clamp(0.0, 1.0);
        self
    }

    /// What the two values are, for a reader of the window and for tests ("From", "To").
    pub fn names(mut self, low: &'a str, high: &'a str) -> Self {
        self.names = (low, high);
        self
    }

    /// Show in state `status` without a mouse (catalogues, reference frames); the hand is at the upper
    /// thumb.
    pub fn status(mut self, status: Status) -> Self {
        if status == Status::Disabled {
            self.on_change = None;
        }
        self.status = Some((Which::High, status));
        self
    }

    /// Switched off (`disabled`): it keeps its values and takes no hand.
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(Status::Disabled)
        } else {
            self
        }
    }

    /// Show with keyboard focus at its lower thumb without Tab (catalogues, reference frames).
    pub fn focused(mut self) -> Self {
        self.focused = Some(Which::Low);
        self
    }
}

#[derive(Default)]
struct State {
    hand: Hand,
    held: Which,
    /// The values said last and those given then: until the application gives others, the thumbs
    /// stand where they were said to be.
    said: Option<(Ends, Ends)>,
    last_click: Option<Click>,
    modifiers: keyboard::Modifiers,
    wheel: crate::wheel::Wheel,
    keys: [Keys; 2],
}

impl State {
    /// Where the thumbs are, for a slider given `given`.
    fn standing(&self, given: Ends) -> Ends {
        match self.said {
            Some((was, said)) if was == given => said,
            _ => given,
        }
    }
}

struct Raw<'a, M>(RangeSlider<'a, M>);

impl<M: Clone> Raw<'_, M> {
    /// Moves one thumb to `value` and says so, if that is another place.
    fn say(&self, state: &mut State, which: Which, value: f32, shell: &mut Shell<'_, M>) -> bool {
        let now = state.standing(self.0.ends);
        let next = now.with(which, on_step(value, self.0.step), self.0.least);
        let Some(change) = self.0.on_change.as_ref().filter(|_| next != now) else {
            return false;
        };
        state.said = Some((self.0.ends, next));
        shell.publish(change(next.low, next.high));
        true
    }

    fn release(&self, shell: &mut Shell<'_, M>) {
        if let Some(message) = self.0.on_release.clone() {
            shell.publish(message);
        }
    }
}

impl<M: Clone> Widget<M, Theme, Renderer> for Raw<'_, M> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(slider::HEIGHT))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        let live = self.0.on_change.is_some();
        let born = |which| Keys::born(live && self.0.focused == Some(which));
        tree::State::new(State {
            keys: [born(Which::Low), born(Which::High)],
            ..State::default()
        })
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.0.on_change.is_some() {
            let state = tree.state.downcast_mut::<State>();
            for keys in &mut state.keys {
                operation.focusable(None, layout.bounds(), keys);
            }
        }
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fill, Length::Fixed(slider::HEIGHT))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        let (held, now) = (state.held, state.standing(self.0.ends));
        let end = state.hand.end(event, shell, |before| {
            let back = now.with(held, before, 0.0);
            Words {
                back: (self.0.on_change.as_ref()).map(|change| change(back.low, back.high)),
                release: self.0.on_release.clone(),
                cancel: None,
            }
        });
        match end {
            End::Done | End::Echo => {
                if matches!(event, Event::Keyboard(_)) {
                    state.said = None;
                }
                return;
            }
            End::Lost | End::No => {}
        }
        if self.0.on_change.is_none() {
            return;
        }
        if !state.hand.holds() {
            for (at, which) in [Which::Low, Which::High].into_iter().enumerate() {
                let value = now.get(which);
                match state.keys[at].key(event, value, self.0.default.get(which)) {
                    Act::Set(next) => {
                        self.say(state, which, stepped(value, next, self.0.step), shell);
                    }
                    Act::Release => self.release(shell),
                    Act::Leave => {}
                    Act::Pass => continue,
                }
                shell.request_redraw();
                shell.capture_event();
                return;
            }
        }
        let near = |point: iced::Point| now.nearest(at(bounds, point.x));
        if let Event::Mouse(mouse::Event::ButtonPressed(_)) = event {
            let over = cursor.position_over(bounds).map(near);
            let low = state.keys[0].click(over == Some(Which::Low));
            let high = state.keys[1].click(over == Some(Which::High));
            if low || high {
                shell.request_redraw();
            }
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                let Some(position) = cursor.position_over(bounds) else {
                    return;
                };
                let which = near(position);
                let click = Click::new(position, mouse::Button::Left, state.last_click);
                state.last_click = Some(click);
                state.held = which;
                if click.kind() == click::Kind::Double {
                    if self.say(state, which, self.0.default.get(which), shell) {
                        self.release(shell);
                    }
                } else {
                    state.hand.take(now.get(which), position.x);
                    if self.say(state, which, at(bounds, position.x), shell) {
                        state.hand.changed();
                    }
                }
                shell.request_redraw();
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::CursorMoved { position })
            | Event::Touch(touch::Event::FingerMoved { position, .. })
                if state.hand.holds() =>
            {
                let value = at(bounds, crate::pointer::here(cursor, *position).x);
                // Two in one place: the way of the hand says which of them was taken.
                if (now.high - now.low).abs() <= f32::EPSILON {
                    state.held = now.nearest(value);
                }
                if self.say(state, state.held, value, shell) {
                    state.hand.changed();
                }
                shell.request_redraw();
                shell.capture_event();
            }
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
            }
            // As a slider: the wheel steps, Alt steps finely, and one that was scrolling the view is not
            // taken.
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let (Some(position), Some(fine)) = (
                    cursor.position_over(bounds),
                    crate::wheel::value_step(state.modifiers),
                ) else {
                    return;
                };
                if crate::wheel::latched() {
                    return;
                }
                let steps = state.wheel.take(crate::wheel::lines(*delta));
                if steps != 0 {
                    let which = near(position);
                    let by = slider::WHEEL * if fine { 0.1 } else { 1.0 };
                    let value = now.get(which);
                    let next = (value + by * steps as f32).clamp(0.0, 1.0);
                    if self.say(state, which, stepped(value, next, self.0.step), shell) {
                        self.release(shell);
                        shell.request_redraw();
                    }
                }
                shell.capture_event();
            }
            _ => {
                if cursor.is_over(bounds) {
                    shell.request_redraw();
                }
            }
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
        let state = tree.state.downcast_ref::<State>();
        if state.hand.holds() {
            mouse::Interaction::Grabbing
        } else if self.0.on_change.is_some() && cursor.is_over(layout.bounds()) {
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
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        let now = state.standing(self.0.ends);
        let live = self.0.on_change.is_some();
        // The hand is at one of the two.
        let (which, status) = self.0.status.unwrap_or_else(|| {
            let over = cursor.position_over(bounds);
            let status = Status::of(live, over.is_some(), state.hand.holds());
            let which = match over {
                Some(point) if !state.hand.holds() => now.nearest(at(bounds, point.x)),
                _ => state.held,
            };
            (which, status)
        });
        let (left, right) = rail(bounds);
        let x_of = |value: f32| left + value * (right - left);
        let track = slider::paint_track(renderer, bounds, None);
        let lit = (x_of(now.low), x_of(now.high));
        slider::paint_fill(renderer, track, lit, self.0.colour, status, Flow::Both);
        // The one in the hand is over the other.
        let other = match which {
            Which::Low => Which::High,
            Which::High => Which::Low,
        };
        for (one, status) in [(other, Status::of(live, false, false)), (which, status)] {
            let x = x_of(now.get(one));
            slider::paint_thumb(renderer, bounds, x, self.0.colour, status);
        }
        for (keys, one) in state.keys.iter().zip([Which::Low, Which::High]) {
            if keys.ring() {
                let side = bounds.height;
                let ring = Rectangle::new(
                    iced::Point::new(x_of(now.get(one)) - side / 2.0, bounds.y),
                    Size::new(side, side),
                );
                crate::chosen::paint_focus_ring(renderer, ring, side / 2.0);
            }
        }
    }
}

impl<'a, M: Clone + 'a> From<RangeSlider<'a, M>> for Element<'a, M> {
    fn from(part: RangeSlider<'a, M>) -> Self {
        let name = match part.names {
            (low, "") => low.to_owned(),
            (low, high) => format!("{low}, {high}"),
        };
        let percent = |share: f32| format!("{:.0} %", share * 100.0);
        let value = format!("{} – {}", percent(part.ends.low), percent(part.ends.high));
        let meaning = Meaning::new(Role::Slider, &name)
            .value(value)
            .disabled(part.on_change.is_none());
        meaning::meant(Element::new(Raw(part)), meaning)
    }
}

#[cfg(test)]
mod tests {
    use iced::Point;

    use super::*;
    use crate::testing::touch::{moved, press, release, run};

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Are(i32, i32),
        Done,
    }

    /// The thumbs go over 200 points.
    const ROOM: Size = Size::new(214.0, 16.0);

    fn point(percent: f32) -> Point {
        Point::new(7.0 + 2.0 * percent, 8.0)
    }

    fn part(low: f32, high: f32) -> RangeSlider<'static, Msg> {
        let percent = |share: f32| (share * 100.0).round() as i32;
        range_slider(low, high, Color::WHITE)
            .on_change(move |low, high| Msg::Are(percent(low), percent(high)))
            .on_release(Msg::Done)
    }

    #[test]
    fn the_nearer_thumb_goes_with_the_hand() {
        let drag = |from: f32, to: f32| {
            let steps = [press(point(from)), moved(point(to)), release(point(to))];
            run(part(0.2, 0.6).into(), ROOM, &steps)
        };
        assert_eq!(drag(20.0, 30.0), [Msg::Are(30, 60), Msg::Done]);
        assert_eq!(drag(60.0, 90.0), [Msg::Are(20, 90), Msg::Done]);
        // A press beside a thumb brings it there.
        assert_eq!(
            drag(50.0, 55.0),
            [Msg::Are(20, 50), Msg::Are(20, 55), Msg::Done]
        );
    }

    #[test]
    fn one_does_not_go_past_the_other() {
        let steps = [press(point(20.0)), moved(point(90.0)), release(point(90.0))];
        let said = run(part(0.2, 0.6).into(), ROOM, &steps);
        assert_eq!(said, [Msg::Are(60, 60), Msg::Done]);
        let said = run(part(0.2, 0.6).least(0.1).into(), ROOM, &steps);
        assert_eq!(said, [Msg::Are(50, 60), Msg::Done]);
    }

    /// Two in one place are never stuck: the hand takes the one that can go its way.
    #[test]
    fn two_in_one_place_come_apart() {
        let press_at = |place: f32, at: f32| {
            let steps = [press(point(at)), release(point(at))];
            run(part(place, place).into(), ROOM, &steps)
        };
        assert_eq!(press_at(0.5, 40.0), [Msg::Are(40, 50), Msg::Done]);
        assert_eq!(press_at(0.5, 60.0), [Msg::Are(50, 60), Msg::Done]);
        assert_eq!(press_at(1.0, 90.0), [Msg::Are(90, 100), Msg::Done]);
        assert_eq!(press_at(0.0, 10.0), [Msg::Are(0, 10), Msg::Done]);
        // Taken right where they are, the way of the hand decides.
        for (to, said) in [(30.0, Msg::Are(30, 50)), (70.0, Msg::Are(50, 70))] {
            let steps = [press(point(50.0)), moved(point(to)), release(point(to))];
            assert_eq!(run(part(0.5, 0.5).into(), ROOM, &steps), [said, Msg::Done]);
        }
        assert_eq!(Ends::new(1.0, 1.0).nearest(1.0), Which::Low);
        assert_eq!(Ends::new(0.0, 0.0).nearest(0.0), Which::High);
    }

    #[test]
    fn values_stand_on_steps() {
        let steps = [press(point(20.0)), moved(point(37.0)), release(point(37.0))];
        let said = run(part(0.2, 0.6).step(0.1).into(), ROOM, &steps);
        assert_eq!(said, [Msg::Are(40, 60), Msg::Done]);
    }

    #[test]
    fn a_disabled_one_takes_no_hand() {
        let steps = [press(point(20.0)), moved(point(37.0)), release(point(37.0))];
        assert!(run(part(0.2, 0.6).disabled(true).into(), ROOM, &steps).is_empty());
    }

    /// The two values may come in any order.
    #[test]
    fn the_lesser_is_first() {
        assert_eq!(
            Ends::new(0.8, 0.3),
            Ends {
                low: 0.3,
                high: 0.8
            }
        );
    }
}
