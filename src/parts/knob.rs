//! A knob with a lit arc.
//!
//! A 46 x 46 circle (34 x 34 in a dense row): the track is a grey arc of 270°
//! (from −135° to +135° off the top), over it an arc in the role colour from the
//! start of the track to the value (a knob whose zero is elsewhere, such as pan,
//! draws it from there, and a notch marks the place; [`Knob::notch`] marks a place without
//! moving the start of the arc), the arc's light under it, in the
//! middle a body with a gradient and a white pointer. Drag up and down (150 px for the full range,
//! Shift is ten times finer), the wheel steps by 2 %, by one position of a knob
//! that has them ([`Knob::steps`]) or by the application's own step ([`Knob::step_by`]),
//! a double click or Alt +
//! click returns the default value. All of that is sent as messages: the window
//! keeps the value and the knob only shows it.
//!
//! Looks: rest; hover, with a lighter body and a thin rim; drag, the same with a
//! rim in the role colour and a stronger arc light; switched off, half of itself and
//! with no light (`status` shows the same states without a mouse, for catalogues and
//! still frames). Colours and Glow come only
//! from `Look`; the light strength is `kit::light::strength`, so Glow 0 removes
//! the light, and Reduce motion changes nothing (the knob has no animation of
//! its own: it follows the hand).

use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse::click::{self, Click};
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::keyboard;
use iced::widget::canvas::{self, Frame, LineCap, Path, Stroke};
use iced::widget::container;
use iced::{
    Color, Element, Event, Length, Point, Radians, Rectangle, Renderer, Size, Theme, Vector, mouse,
    touch, window,
};

use crate::follow::{Follow, Of};
use crate::hand::{End, Hand, Words};
use crate::ink::{GRAPHIC_MIN, TEXT_MIN};
use crate::light::strength;
use crate::scheme as look;
use crate::state::{self, Shows, Spot, Status};
use crate::value_keys::{Act, FINE, Keys};

/// Diameter of the inspector knob.
pub const SIZE: f32 = 46.0;
/// Diameter of the knob in a dense row.
pub const SMALL: f32 = 34.0;
/// Side of the reference drawing: all numbers below are in its units (`viewBox 0 0 46 46`).
const VIEW: f32 = 46.0;
/// The arc runs from −135° to +135°.
const SWEEP: f32 = 135.0;
/// Arc radius, thickness, body radius and pointer length (`R = 18`, `stroke-width 4`,
/// `r = 11`, `R · .45`).
const ARC_R: f32 = 18.0;
const ARC_W: f32 = 4.0;
const BODY_R: f32 = 11.0;
const POINTER: f32 = ARC_R * 0.45;
/// Width of the notch across the track where the value does nothing.
const NOTCH_W: f32 = 2.0;
/// How far from the middle of the notch the arc starts, along the track: past the notch and 1.5 of
/// bare track.
const ARC_START: f32 = 2.5;
/// How many pixels of hand movement cover the knob's full range.
const DRAG_PX: f32 = 150.0;
/// Wheel step per notch of a smooth knob: the step of a key.
const WHEEL: f32 = crate::value_keys::STEP;
/// Spare canvas around the knob for the arc light, which spills past its circle (up to 2.4 σ, σ = 4 px at Glow 200 %).
const BLEED: f32 = 14.0;

/// What the knob does in the window.
type Change<'a, M> = Box<dyn Fn(f32) -> M + 'a>;

/// Where so many steps lead from a value.
type Step<'a> = Box<dyn Fn(f32, f32) -> f32 + 'a>;

/// What the knob is drawn as; the hand moves both the same way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Face {
    /// The lit arc.
    Arc,
    /// An upright track ([`fader`](crate::parts::fader)); `known` — its value has come.
    Fader { known: bool },
}

/// A knob; built by chaining and turned into an element with `into()`.
pub struct Knob<'a, M> {
    value: f32,
    default: f32,
    /// Where the arc starts, a share of the range; `None` — at the start of the track, no notch.
    origin: Option<f32>,
    /// A place marked on the track; the arc still goes from its start.
    notch: Option<f32>,
    /// How near to the notch a drag stands on it, a share of the range.
    catch: f32,
    colour: Color,
    size: f32,
    on_change: Option<Change<'a, M>>,
    on_release: Option<M>,
    on_cancel: Option<M>,
    /// A state shown without a mouse; `None` — it follows it.
    status: Option<Status>,
    id: Option<&'static str>,
    /// Number above the knob while it is being turned.
    readout: Option<String>,
    /// The value as words, with no number above the knob.
    value_text: Option<String>,
    /// Focused from the first frame, for showing the focused look.
    focused: bool,
    /// Its name for tests and MCP: what the value is («Volume», «Cutoff»).
    name: Option<&'a str>,
    /// There is nothing between two of its values.
    stepped: bool,
    /// How many gaps there are between its positions; 0 — it is smooth.
    steps: u32,
    /// The application's own step.
    step_by: Option<Step<'a>>,
    /// Its value has light.
    lit: bool,
    /// Another hand moves its value now: it looks as if it were in this one.
    held: bool,
    face: Face,
}

/// A knob with a value `value` (0–1) and an arc of colour `colour`.
#[doc(alias("dial", "rotary"))]
pub fn knob<'a, M>(value: f32, colour: Color) -> Knob<'a, M> {
    Knob {
        value: value.clamp(0.0, 1.0),
        default: 0.0,
        origin: None,
        notch: None,
        catch: 0.0,
        colour,
        size: SIZE,
        on_change: None,
        on_release: None,
        on_cancel: None,
        status: None,
        id: None,
        readout: None,
        value_text: None,
        focused: false,
        name: None,
        stepped: false,
        steps: 0,
        step_by: None,
        lit: true,
        held: false,
        face: Face::Arc,
    }
}

impl<'a, M> Knob<'a, M> {
    /// Drawn as `face`.
    pub(super) fn face(self, face: Face) -> Self {
        Self { face, ..self }
    }

    /// Its name, unless it has one of its own: a short word beside it does not rename it.
    pub(super) fn or_name(self, name: &'a str) -> Self {
        Self {
            name: self.name.or(Some(name)),
            ..self
        }
    }

    /// Its value is moved from another place now ([`Dial::held`](crate::parts::knobs::Dial::held)).
    pub(super) fn held(self, held: bool) -> Self {
        Self { held, ..self }
    }

    /// The side of its square.
    pub(super) fn side(&self) -> f32 {
        self.size
    }

    /// The value a double click returns the knob to.
    #[must_use]
    pub fn default_value(self, default: f32) -> Self {
        Self {
            default: default.clamp(0.0, 1.0),
            ..self
        }
    }

    /// Zero in the middle (pan): [`origin`](Self::origin) of 0.5, the top of the knob.
    #[must_use]
    pub fn bipolar(self) -> Self {
        self.origin(0.5)
    }

    /// Where the value does nothing, a share of the range (0 dB of a gain from −60 to +12): the arc
    /// goes from there to the value, either way, and is not drawn at that very place. A notch on
    /// the track marks it, so the zero reads on a knob that stands elsewhere and on one that stands
    /// there. At 0 it is a plain knob: the start of the track needs no notch.
    #[must_use]
    pub fn origin(self, share: f32) -> Self {
        Self {
            origin: (share > 0.0).then(|| share.min(1.0)),
            ..self
        }
    }

    /// A place worth finding on a plain knob, a share of the range (0 dB of a loudness, with silence at
    /// the start): a notch on the track marks it, and the arc still goes from the start of the track, so a
    /// longer arc is more. The arc passes under the notch.
    /// Where the value does nothing and goes both ways from there is [`origin`](Self::origin).
    #[must_use]
    pub fn notch(self, share: f32) -> Self {
        Self {
            notch: Some(share.clamp(0.0, 1.0)),
            ..self
        }
    }

    /// A drag that comes within `reach` of the [`notch`](Self::notch), a share of the range, stands on it:
    /// the hand finds the place without aiming. Alt lets it by. Nothing without a notch; the wheel and the
    /// keys go their own steps.
    #[must_use]
    pub fn catch(self, reach: f32) -> Self {
        Self {
            catch: reach.max(0.0),
            ..self
        }
    }

    /// Small, 34 px: for a dense row.
    #[must_use]
    pub fn small(self) -> Self {
        Self {
            size: SMALL,
            ..self
        }
    }

    /// Away: what the knob belongs to is switched off (an effect with its lamp off), or the knob
    /// has no say right now (Release while the release is automatic). The arc is dimmed as silenced
    /// content is ([`theme::muted`](crate::theme::muted)); the knob still turns, so a value can be
    /// set before it is heard.
    #[must_use]
    pub fn away(self, away: bool) -> Self {
        Self {
            colour: crate::theme::muted(self.colour, away),
            ..self
        }
    }

    /// The value goes by steps with nothing between them (a wave form, a mode): a new one from
    /// elsewhere is shown at once, and not gone to. The wheel still steps by 2 %: tell the number of
    /// the positions with [`Knob::steps`].
    #[must_use]
    pub fn stepped(self, stepped: bool) -> Self {
        Self { stepped, ..self }
    }

    /// The value has positions, `steps` gaps between them: 16 for 17 positions, 1 for an off and an on,
    /// 0 for a smooth value. A notch of the wheel goes to the next position, with Alt too, and the value
    /// is [`stepped`](Knob::stepped). A drag stays smooth: the application rounds what it is told.
    #[must_use]
    pub fn steps(self, steps: u32) -> Self {
        Self {
            steps,
            stepped: steps > 0,
            ..self
        }
    }

    /// The wheel and the keys go by a step of the application instead of 2 % of the range, for a value
    /// whose steps are not even along the track (1 dB of a loudness): `step(value, steps)` is where `steps`
    /// lead from `value`, 1 for a notch or an arrow up, 0.1 for a fine one, negative downward. A knob with
    /// positions keeps them for the wheel ([`Knob::steps`]).
    #[must_use]
    pub fn step_by(self, step: impl Fn(f32, f32) -> f32 + 'a) -> Self {
        Self {
            step_by: Some(Box::new(step)),
            ..self
        }
    }

    /// The hand moved the knob: the new value, 0–1. Without this it is switched off, and only shows.
    #[must_use]
    pub fn on_change(self, change: impl Fn(f32) -> M + 'a) -> Self {
        Self {
            on_change: Some(Box::new(change)),
            ..self
        }
    }

    /// The hand let go (or the wheel stopped): the moment to record an undo step.
    #[must_use]
    pub fn on_release(self, message: M) -> Self {
        Self {
            on_release: Some(message),
            ..self
        }
    }

    /// Esc in the middle of a drag: the drag ends with this message, not with `on_release`.
    /// Without it the part does both itself: `on_change` with the value the drag began from, then
    /// `on_release`.
    #[must_use]
    pub fn on_cancel(self, message: M) -> Self {
        Self {
            on_cancel: Some(message),
            ..self
        }
    }

    /// Id of the knob's frame, so that it can be found in the widget tree.
    #[must_use]
    pub fn id(self, id: &'static str) -> Self {
        Self {
            id: Some(id),
            ..self
        }
    }

    /// Show in state `status` without a mouse (catalogues, reference frames): hover as under the
    /// cursor, pressed as while dragged, disabled as without a change to send.
    #[must_use]
    pub fn status(self, status: Status) -> Self {
        let on_change = if status == Status::Disabled {
            None
        } else {
            self.on_change
        };
        Self {
            status: Some(status),
            on_change,
            ..self
        }
    }

    /// Switched off (`disabled`): it keeps its value and takes no hand, as one without a change to send.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(Status::Disabled)
        } else {
            self
        }
    }

    /// What it turns works now (`true`, as it is by itself). Without it the arc is its colour alone, with
    /// no light, also in the hand; the colour is the caller's, and [`away`](Self::away) says another thing:
    /// that the knob has no say.
    #[must_use]
    pub fn lit(self, lit: bool) -> Self {
        Self { lit, ..self }
    }

    /// Its name: what the value is.
    #[allow(dead_code, reason = "the name guard names the values of every window")]
    #[must_use]
    pub fn name(self, name: &'a str) -> Self {
        Self {
            name: Some(name),
            ..self
        }
    }

    /// Number above the knob while it is turned and for a moment after: `words` is the
    /// value as the window words it ("120 ms", "−6.0 dB"). For places with no label
    /// nearby or a small one.
    #[must_use]
    pub fn readout(self, words: impl Into<String>) -> Self {
        Self {
            readout: Some(words.into()),
            ..self
        }
    }

    /// The value as words for who asks what the part says (`aria-valuetext`), with no number above the
    /// knob: for a place where the number stands beside it already, and one more would only cover what is
    /// above. With a [`readout`](Self::readout) its words are said.
    #[must_use]
    pub fn value_text(self, words: impl Into<String>) -> Self {
        Self {
            value_text: Some(words.into()),
            ..self
        }
    }

    /// Show with keyboard focus without Tab (catalogues, reference frames): a knob with an
    /// action starts focused, the ring visible; one without an action has no focus.
    #[must_use]
    pub fn focused(self) -> Self {
        Self {
            focused: true,
            ..self
        }
    }
}

impl<'a, M: Clone + 'a> From<Knob<'a, M>> for Element<'a, M> {
    fn from(mut knob: Knob<'a, M>) -> Self {
        let known = knob.face != Face::Fader { known: false };
        if !known {
            // A value that is not known yet is not moved from a guess.
            knob.on_change = None;
            knob.status = knob.status.map(|_| Status::Disabled);
        }
        let id = knob.id;
        // The value as the part writes it while it moves, or its share of the range.
        let words = knob.readout.clone().or(knob.value_text.take());
        let value = words.unwrap_or_else(|| {
            if known {
                format!("{:.0} %", knob.value * 100.0)
            } else {
                String::new()
            }
        });
        let meaning = crate::meaning::Meaning::new(
            crate::meaning::Role::Slider,
            knob.name.unwrap_or_default(),
        )
        .value(value)
        .disabled(knob.on_change.is_none());
        let raw: Element<'a, M> = crate::meaning::meant(Element::new(Raw { knob }), meaning);
        match id {
            Some(id) => container(raw).id(id).into(),
            None => raw,
        }
    }
}

#[derive(Default)]
struct State {
    hand: Hand,
    hovered: bool,
    last_click: Option<Click>,
    modifiers: keyboard::Modifiers,
    /// Wheel remainder (a touchpad sends pixels).
    wheel: crate::wheel::Wheel,
    /// When the value last moved: the number stays for a while and fades.
    clock: crate::parts::number::Clock,
    /// Focus and value keys (`value_keys`).
    keys: Keys,
    /// Where the part shows its value.
    follow: Follow,
}

struct Raw<'a, M> {
    knob: Knob<'a, M>,
}

impl<M: Clone> Raw<'_, M> {
    fn of(&self) -> Of<'_> {
        // A part takes no hand until its value is known.
        let known = self.knob.on_change.is_some();
        (self.knob.id, self.knob.name, self.knob.colour, known)
    }

    fn publish(&self, shell: &mut Shell<'_, M>, value: f32) {
        if let Some(change) = &self.knob.on_change {
            shell.publish(change(value.clamp(0.0, 1.0)));
        }
    }

    /// Where `notches` of the wheel take the value; `None` at the edge: nothing changes there, so
    /// nothing goes to the undo history.
    fn wheeled(&self, notches: i32, fine: bool) -> Option<f32> {
        let value = self.knob.value;
        if self.knob.steps > 0 {
            // By positions, not by a share: a share under half a step would be rounded back each time.
            let last = self.knob.steps as f32;
            let at = (value * last).round();
            let next = (at + notches as f32).clamp(0.0, last);
            return (next != at).then_some(next / last);
        }
        let size = if fine { FINE } else { 1.0 };
        let next = self.after(size * notches as f32);
        ((next - value).abs() > f32::EPSILON).then_some(next)
    }

    /// Where `steps` of the wheel or of a key lead from the value.
    fn after(&self, steps: f32) -> f32 {
        let value = self.knob.value;
        let next = match &self.knob.step_by {
            Some(step) => step(value, steps),
            None => value + WHEEL * steps,
        };
        next.clamp(0.0, 1.0)
    }

    /// Where a drag to `value` stands: on the notch near it, unless `free`.
    fn caught(&self, value: f32, free: bool) -> f32 {
        match self.knob.notch {
            Some(notch) if !free && (value - notch).abs() <= self.knob.catch => notch,
            _ => value,
        }
    }

    fn release(&self, shell: &mut Shell<'_, M>) {
        if let Some(message) = self.knob.on_release.clone() {
            shell.publish(message);
        }
    }
}

impl State {
    /// The hand has moved the value: its number stays for a while, and the part is there at once.
    fn moved(&mut self) {
        self.clock.moved();
        self.follow.said();
    }
}

impl<M: Clone> Widget<M, Theme, Renderer> for Raw<'_, M> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.knob.size), Length::Fixed(self.knob.size))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            keys: Keys::born(self.knob.focused && self.knob.on_change.is_some()),
            follow: Follow::still(self.of(), self.knob.value),
            ..State::default()
        })
    }

    /// Tab focus order: only a knob with an action.
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn iced::advanced::widget::Operation,
    ) {
        if self.knob.on_change.is_some() {
            let state = tree.state.downcast_mut::<State>();
            operation.focusable(None, layout.bounds(), &mut state.keys);
        }
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(Size::new(self.knob.size, self.knob.size))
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
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            let at_once = state.hand.holds() || self.knob.stepped;
            // An arc of 270° is about twice as long as the knob is wide.
            let points = 2.0 * self.knob.size;
            (state.follow).redraw(self.of(), self.knob.value, at_once, points, shell);
        }
        let over = cursor.is_over(layout.bounds());
        let live = self.knob.on_change.is_some();
        // How a drag ends is the hand's: let go, Esc, a release lost to another window.
        match state.hand.end(event, shell, |before| Words {
            back: self.knob.on_change.as_ref().map(|change| change(before)),
            release: self.knob.on_release.clone(),
            cancel: self.knob.on_cancel.clone(),
        }) {
            End::No => {}
            End::Lost => state.clock.moved(),
            End::Done => {
                state.clock.moved();
                if matches!(event, Event::Keyboard(_)) {
                    // Esc: the value it was taken at.
                    state.follow.said();
                }
                return;
            }
            End::Echo => return,
        }
        // Keyboard: arrows step, Shift makes the step fine, Home restores the default; the action ends
        // when the key is released. While dragging, keys are not the knob's.
        if live && !state.hand.holds() {
            let (value, default) = (self.knob.value, self.knob.default);
            match (state.keys).key_by(event, value, default, |steps| self.after(steps)) {
                Act::Set(value) => {
                    if (value - self.knob.value).abs() > f32::EPSILON {
                        self.publish(shell, value);
                    }
                    state.moved();
                    shell.request_redraw();
                    shell.capture_event();
                    return;
                }
                Act::Release => {
                    self.release(shell);
                    state.moved();
                    shell.request_redraw();
                    shell.capture_event();
                    return;
                }
                Act::Leave => {
                    shell.request_redraw();
                    shell.capture_event();
                    return;
                }
                Act::Pass => {}
            }
        }
        if let Event::Mouse(mouse::Event::ButtonPressed(_)) = event
            && live
            && state.keys.click(over)
        {
            shell.request_redraw();
        }
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if live && over =>
            {
                let at = cursor.position().unwrap_or(Point::ORIGIN);
                let click = Click::new(at, mouse::Button::Left, state.last_click);
                state.last_click = Some(click);
                if click.kind() == click::Kind::Double || state.modifiers.alt() {
                    // Back to the default value: this is a complete action — none at all when the
                    // knob already stands there, or the undo history gets a step that changes nothing.
                    state.hand.forget();
                    state.moved();
                    if (self.knob.value - self.knob.default).abs() > f32::EPSILON {
                        self.publish(shell, self.knob.default);
                        self.release(shell);
                    }
                } else {
                    state.hand.take(self.knob.value, -at.y);
                }
                shell.request_redraw();
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::CursorMoved { position })
            | Event::Touch(touch::Event::FingerMoved { position, .. }) => {
                let y = crate::pointer::here(cursor, *position).y;
                if let Some(value) = state.hand.to(-y, DRAG_PX, state.modifiers) {
                    let value = self.caught(value, state.modifiers.alt());
                    if (value - self.knob.value).abs() > f32::EPSILON {
                        state.hand.changed();
                        state.follow.said();
                        self.publish(shell, value);
                    }
                    shell.request_redraw();
                    shell.capture_event();
                } else if state.hovered != over {
                    shell.request_redraw();
                }
            }
            // The wheel steps, Alt steps finely (1/10, or one position where there are any); Shift and Ctrl go up
            // to the parent; the knob does not take a wheel that was just scrolling the view; touchpad fractions
            // add up; a step is one undo step.
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if live && over => {
                let Some(fine) = crate::wheel::value_step(state.modifiers) else {
                    return;
                };
                if crate::wheel::latched() {
                    return;
                }
                let steps = state.wheel.take(crate::wheel::lines(*delta));
                if steps != 0 {
                    if let Some(value) = self.wheeled(steps, fine) {
                        self.publish(shell, value);
                        self.release(shell);
                    }
                    state.moved();
                    shell.request_redraw();
                }
                shell.capture_event();
            }
            Event::Window(window::Event::RedrawRequested(_)) => {
                state.hovered = over;
                let moving = state.hand.holds();
                state.clock.redraw(moving, shell);
            }
            _ => {}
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
        if self.knob.on_change.is_some() && (state.hand.holds() || cursor.is_over(layout.bounds()))
        {
            mouse::Interaction::ResizingVertically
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
        let live = self.knob.on_change.is_some();
        let held = state.hand.holds() || self.knob.held;
        let status = (self.knob.status)
            .unwrap_or_else(|| Status::of(live, cursor.is_over(bounds) || held, held));
        if let Face::Fader { known } = self.knob.face {
            let value = known.then_some(state.follow.shown(self.knob.value));
            crate::parts::fader::paint(
                renderer,
                bounds,
                value,
                self.knob.colour,
                status,
                self.knob.lit,
            );
            if state.keys.ring() {
                let radius = crate::standard::Radius::Control.live();
                crate::chosen::paint_focus_ring(renderer, bounds, radius);
            }
            return;
        }
        let mut frame = Frame::new(
            renderer,
            Size::new(bounds.width + 2.0 * BLEED, bounds.height + 2.0 * BLEED),
        );
        let value = state.follow.shown(self.knob.value);
        paint(&mut frame, &self.knob, value, status, BLEED);
        renderer.with_translation(
            Vector::new(bounds.x - BLEED, bounds.y - BLEED),
            |renderer| {
                renderer.draw_geometry(frame.into_geometry());
            },
        );
        // Focus ring: a circle around the knob, only for keyboard focus.
        if state.keys.ring() {
            crate::chosen::paint_focus_ring(renderer, bounds, bounds.width / 2.0);
        }
    }

    /// A number above the part while it is moved, as a layer on top (`kit::parts::number`);
    /// in catalogues (`status`) it is shown at full strength during a drag.
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        _renderer: &Renderer,
        _viewport: &Rectangle,
        translation: Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, M, Theme, Renderer>> {
        let words = self.knob.readout.clone()?;
        let state = tree.state.downcast_ref::<State>();
        let alpha = match self.knob.status {
            Some(status) => f32::from(u8::from(status == Status::Pressed)),
            None if self.knob.on_change.is_some() => state.clock.alpha(state.hand.holds()),
            None => 0.0,
        };
        if alpha <= 0.0 {
            return None;
        }
        let bounds = layout.bounds();
        let knob = Rectangle::new(bounds.position() + translation, bounds.size());
        Some(crate::parts::number::plate(words, knob, None, alpha))
    }
}

/// A point on the circle of radius `r` around `(cx, cy)` at `degrees` from the top,
/// clockwise.
fn on_circle(cx: f32, cy: f32, r: f32, degrees: f32) -> Point {
    let a = degrees.to_radians();
    Point::new(cx + r * a.sin(), cy - r * a.cos())
}

/// An arc from `from` to `to` degrees (clockwise from the top) as a canvas path
/// (canvas angles start at three o'clock).
fn arc_path(c: f32, r: f32, from: f32, to: f32) -> Path {
    let arc = canvas::path::Arc {
        center: Point::new(c, c),
        radius: r,
        start_angle: Radians((from - 90.0).to_radians()),
        end_angle: Radians((to - 90.0).to_radians()),
    };
    Path::new(|builder| builder.arc(arc))
}

/// Area under a Gaussian: the share of a band of width `width`, blurred with σ, at distance
/// `d` from its axis (what a blurred shadow of a line gives).
fn blurred_share(d: f32, width: f32, sigma: f32) -> f32 {
    // erf after Abramowitz and Stegun, error up to 1.5e-7.
    fn erf(x: f32) -> f32 {
        let t = 1.0 / (1.0 + 0.327_591_1 * x.abs());
        let poly = t
            * (0.254_829_6
                + t * (-0.284_496_74 + t * (1.421_413_8 + t * (-1.453_152_1 + t * 1.061_405_4))));
        let y = 1.0 - poly * (-x * x).exp();
        if x < 0.0 { -y } else { y }
    }
    let k = 1.0 / (sigma * std::f32::consts::SQRT_2);
    0.5 * (erf((d + width / 2.0) * k) - erf((d - width / 2.0) * k))
}

/// The arc's light, a drop shadow `0 0 4px·gk rgba(rc, .8·gk)`: layers from wide to
/// narrow, each with an opacity chosen so that after blending the share at a given
/// distance from the arc matches the blurred shadow. wgpu and tiny-skia draw it
/// the same way.
fn glow(frame: &mut Frame, c: f32, r: f32, (from, to): (f32, f32), colour: Color, k: f32, gk: f32) {
    if gk <= 0.0 {
        return;
    }
    let sigma = 2.0 * gk * k;
    let half = ARC_W * k / 2.0;
    let peak = (0.6 * gk).min(1.0);
    // Outer edges of the layers and the middles of the rings between them (from the arc edge out, in σ).
    let edges = [2.6_f32, 2.1, 1.6, 1.15, 0.75, 0.4];
    let mut below = 0.0_f32;
    for (i, edge) in edges.iter().enumerate() {
        let outer = half + sigma * edge;
        let inner = half + sigma * edges.get(i + 1).copied().unwrap_or(0.0);
        let mid = (outer + inner) / 2.0;
        let want = peak * blurred_share(mid, ARC_W * k, sigma);
        let alpha = ((want - below) / (1.0 - below)).clamp(0.0, 1.0);
        below = want.max(below);
        if alpha < 1.0 / 255.0 {
            continue;
        }
        frame.stroke(
            &arc_path(c, r, from, to),
            Stroke::default()
                .with_color(Color { a: alpha, ..colour })
                .with_width(2.0 * outer)
                .with_line_cap(LineCap::Round),
        );
    }
}

/// Draws the knob into a `frame` of its size.
/// `value` is the place to show, on its way or the value itself.
fn paint(frame: &mut Frame, knob: &Knob<'_, impl Sized>, value: f32, status: Status, bleed: f32) {
    let k = knob.size / VIEW;
    let c = knob.size / 2.0 + bleed;
    let (m, glow_level, scale) =
        look::with(|look| (look.materials, look.choice.glow, look.choice.scale));
    // Colours are fitted for contrast: the role arc against the track (3 : 1 for graphics, same hue),
    // the pointer against the body at rest and under the mouse; the hovered body steps "quietly" toward the text colour.
    let (colour, pointer, notch, lifted) = look::with(|look| {
        let colour = state::ink(look, Spot::Track, Shows::Still, knob.colour, GRAPHIC_MIN);
        let pointer = state::ink(look, Spot::Knob, Shows::Lift, m.t1, TEXT_MIN);
        let notch = state::ink(look, Spot::Track, Shows::Still, m.t1, GRAPHIC_MIN);
        let lifted = state::lifted(look, &Spot::Knob.rests(look));
        (
            colour,
            pointer,
            notch,
            [lifted.as_slice()[0], lifted.as_slice()[1]],
        )
    });
    // Switched off all that is on the empty track is half of itself, and there is no light. The track
    // stays: it is as quiet as it may be and still be seen.
    let (colour, pointer, notch) = (status.dim(colour), status.dim(pointer), status.dim(notch));
    let gk = strength(1.0, 1.0, glow_level) * if status == Status::Pressed { 1.5 } else { 1.0 };
    // In a body that opens the arc is drawn from its zero toward the value and then lights up; the
    // pointer shows the value from the first frame.
    let coming = crate::unfold::item();
    let gk = if knob.lit && status.is_enabled() {
        gk
    } else {
        0.0
    };
    let gk = coming.map_or(gk, |item| gk * item.light.max(0.0));
    let colour = coming.map_or(colour, |item| item.lit(colour));
    let angle_of = |share: f32| -SWEEP + 2.0 * SWEEP * share;
    let angle = angle_of(value);
    let origin = angle_of(knob.origin.unwrap_or(0.0));
    let drawn = coming.map_or(angle, |item| item.drawn(origin, angle));
    let round = |colour: Color, width: f32| {
        Stroke::default()
            .with_color(colour)
            .with_width(width)
            .with_line_cap(LineCap::Round)
    };
    let r = ARC_R * k;
    frame.stroke(&arc_path(c, r, -SWEEP, SWEEP), round(m.track, ARC_W * k));
    // From the notch the arc starts past a gap of bare track: right beside it the notch would read
    // as the arc's own end.
    let gap = if knob.origin.is_some() {
        (ARC_START / ARC_R).to_degrees()
    } else {
        0.0
    };
    let long = (drawn - origin).abs() - gap;
    if long > 1.0 {
        let start = origin + gap.copysign(drawn - origin);
        let (from, to) = (start.min(drawn), start.max(drawn));
        glow(frame, c, r, (from, to), colour, k, gk);
        let line = round(colour, ARC_W * k);
        if knob.origin.is_some() {
            // Square at the gap, which a round end would fill, and round at the value (a smaller
            // round while the arc is shorter than its half-width).
            frame.stroke(&arc_path(c, r, from, to), line.with_line_cap(LineCap::Butt));
            let end = (ARC_W * k / 2.0).min(r * long.to_radians());
            frame.fill(&Path::circle(on_circle(c, c, r, drawn), end), colour);
        } else {
            frame.stroke(&arc_path(c, r, from, to), line);
        }
    }
    // The notch across the track, of the zero or of a place to find: the line of the pointer turned to it.
    if let Some(at) = knob.notch.or(knob.origin) {
        let at = angle_of(at);
        let (near, far) = (ARC_R - ARC_W / 2.0, ARC_R + ARC_W / 2.0);
        frame.stroke(
            &Path::line(on_circle(c, c, near * k, at), on_circle(c, c, far * k, at)),
            Stroke::default().with_color(notch).with_width(NOTCH_W * k),
        );
    }
    // Body: top to bottom gradient; under the cursor, a "quiet" step toward the text colour (`kit::state`).
    let tones = if status.is_hovered() { lifted } else { m.knob };
    let [top, bottom] = tones.map(|tone| status.dim(tone));
    let body = Path::circle(Point::new(c, c), BODY_R * k);
    frame.fill(
        &body,
        canvas::gradient::Linear::new(Point::new(c, c - BODY_R * k), Point::new(c, c + BODY_R * k))
            .add_stop(0.0, top)
            .add_stop(1.0, bottom),
    );
    // Rim: thin under the cursor, in the role colour while dragging.
    if status.is_hovered() {
        let ring = if status == Status::Pressed {
            Color {
                a: 0.55,
                ..knob.colour
            }
        } else {
            m.hair_strong
        };
        frame.stroke(
            &Path::circle(Point::new(c, c), BODY_R * k),
            Stroke::default()
                .with_color(ring)
                .with_width(crate::scheme::Shape::hairline(scale)),
        );
    }
    let tip = on_circle(c, c, POINTER * k, angle);
    frame.stroke(&Path::line(Point::new(c, c), tip), round(pointer, 2.0 * k));
}

#[cfg(test)]
mod tests {
    use iced::widget::container;
    use iced::{Alignment, Color, Point, Size};

    use super::*;
    use crate::testing::touch::{moved, press, release, run, wheel};

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Set(f32),
        Done,
    }

    const ROOM: Size = Size::new(80.0, 80.0);
    /// Middle of a 46 x 46 knob in the middle of an 80 x 80 window.
    const MIDDLE: Point = Point::new(40.0, 40.0);
    /// Middle of the same knob in an 80 x 200 window.
    const TALL: Point = Point::new(40.0, 100.0);

    fn view(value: f32, live: bool) -> Element<'static, Msg> {
        let mut one = knob(value, Color::WHITE)
            .default_value(0.25)
            .on_release(Msg::Done);
        if live {
            one = one.on_change(Msg::Set);
        }
        container(Element::from(one))
            .center(Length::Fill)
            .align_y(Alignment::Center)
            .into()
    }

    fn values(messages: &[Msg]) -> Vec<f32> {
        messages
            .iter()
            .filter_map(|m| match m {
                Msg::Set(v) => Some(*v),
                Msg::Done => None,
            })
            .collect()
    }

    /// Dragged up 75 px, half the range: 0.5 → 1.0; released: one "Done".
    #[test]
    fn dragging_up_raises_the_value_and_release_ends_the_gesture() {
        let up = Point::new(40.0, 100.0 - 75.0);
        let got = run(
            view(0.5, true),
            Size::new(80.0, 200.0),
            &[
                press(TALL),
                moved(Point::new(40.0, 80.0)),
                moved(up),
                release(up),
            ],
        );
        let values = values(&got);
        assert!(values.len() >= 2, "{got:?}");
        assert!((values[0] - (0.5 + 20.0 / DRAG_PX)).abs() < 1e-4, "{got:?}");
        assert_eq!(values.last(), Some(&1.0), "hit the top: {got:?}");
        assert_eq!(got.last(), Some(&Msg::Done));
        assert_eq!(got.iter().filter(|m| **m == Msg::Done).count(), 1);
    }

    /// Esc in the middle of a drag ends it with the cancel message: the release that follows is
    /// not a second end, and no "Done" asks for an undo step.
    #[test]
    fn escape_cancels_the_drag() {
        #[derive(Debug, Clone, PartialEq)]
        enum Turn {
            Set,
            Done,
            Back,
        }
        let up = Point::new(40.0, 60.0);
        let escape = (
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
                modified_key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
                physical_key: iced::keyboard::key::Physical::Code(
                    iced::keyboard::key::Code::Escape,
                ),
                location: iced::keyboard::Location::Standard,
                modifiers: iced::keyboard::Modifiers::default(),
                text: None,
                repeat: false,
            }),
            up,
        );
        let one = knob(0.5, Color::WHITE)
            .on_change(|_| Turn::Set)
            .on_release(Turn::Done)
            .on_cancel(Turn::Back);
        let view: Element<'static, Turn> = container(Element::from(one))
            .center(Length::Fill)
            .align_y(Alignment::Center)
            .into();
        let got = run(
            view,
            Size::new(80.0, 200.0),
            &[press(TALL), moved(up), escape, moved(TALL), release(TALL)],
        );
        assert_eq!(got, [Turn::Set, Turn::Back], "{got:?}");
    }

    #[test]
    fn dragging_down_lowers_it_and_stops_at_zero() {
        let down = Point::new(40.0, 100.0 + 90.0);
        let got = run(
            view(0.5, true),
            Size::new(80.0, 200.0),
            &[press(TALL), moved(down), release(down)],
        );
        assert_eq!(values(&got), [0.0]);
    }

    /// Nothing changed, nothing for the undo history: a click without a move, the wheel at the edge,
    #[test]
    fn a_gesture_that_changes_nothing_sends_no_messages() {
        let got = run(view(0.5, true), ROOM, &[press(MIDDLE), release(MIDDLE)]);
        assert_eq!(got, [], "a click without a move");
        let got = run(view(1.0, true), ROOM, &[wheel(MIDDLE, 3.0)]);
        assert_eq!(got, [], "the wheel up at the top edge");
    }

    /// A knob in a panel scrolled by 300 px: the first move of a drag changes the value by the
    /// distance moved, not by the scroll offset (the press reads the cursor shifted by the scroll, the
    /// move used to read the raw event position).
    #[test]
    fn a_drag_in_a_scrolled_panel_does_not_jump_to_the_edge() {
        use iced::widget::{column, scrollable, space};
        let view = || -> Element<'static, Msg> {
            let one: Element<'static, Msg> = knob(0.5, Color::WHITE).on_change(Msg::Set).into();
            scrollable(
                column![space().height(300.0), one, space().height(300.0)]
                    .width(Length::Fill)
                    .align_x(Alignment::Center),
            )
            .into()
        };
        let room = Size::new(80.0, 100.0);
        // Five wheel notches over the empty space above the knob scroll the panel by 300 px.
        let on = Point::new(40.0, 23.0);
        let got = run(
            view(),
            room,
            &[
                wheel(Point::new(5.0, 50.0), -5.0),
                press(on),
                moved(Point::new(40.0, 13.0)),
                release(Point::new(40.0, 13.0)),
            ],
        );
        let values = values(&got);
        assert_eq!(values.len(), 1, "{got:?}");
        assert!((values[0] - (0.5 + 10.0 / DRAG_PX)).abs() < 1e-4, "{got:?}");
    }

    /// A double click gives the default value and "Done" at once: a complete action.
    #[test]
    fn a_double_click_resets_to_the_default() {
        let got = run(
            view(0.8, true),
            ROOM,
            &[
                press(MIDDLE),
                release(MIDDLE),
                press(MIDDLE),
                release(MIDDLE),
            ],
        );
        assert_eq!(values(&got), [0.25], "{got:?}");
    }

    /// A double click or an Alt click on a knob that already stands at its default is no action:
    /// nothing goes to the undo history.
    #[test]
    fn a_reset_at_the_default_sends_nothing() {
        let alt = (
            Event::Keyboard(keyboard::Event::ModifiersChanged(keyboard::Modifiers::ALT)),
            MIDDLE,
        );
        let double = [
            press(MIDDLE),
            release(MIDDLE),
            press(MIDDLE),
            release(MIDDLE),
        ];
        assert_eq!(run(view(0.25, true), ROOM, &double), [], "double click");
        let got = run(
            view(0.25, true),
            ROOM,
            &[alt, press(MIDDLE), release(MIDDLE)],
        );
        assert_eq!(got, [], "Alt click");
    }

    #[test]
    fn alt_click_resets_to_the_default() {
        let alt = (
            Event::Keyboard(keyboard::Event::ModifiersChanged(keyboard::Modifiers::ALT)),
            MIDDLE,
        );
        let got = run(
            view(0.8, true),
            ROOM,
            &[alt, press(MIDDLE), release(MIDDLE)],
        );
        assert_eq!(values(&got), [0.25], "{got:?}");
        assert_eq!(got.last(), Some(&Msg::Done));
    }

    #[test]
    fn the_wheel_steps_by_two_percent() {
        let up = run(view(0.5, true), ROOM, &[wheel(MIDDLE, 1.0)]);
        assert!((values(&up)[0] - 0.52).abs() < 1e-5, "{up:?}");
        let down = run(view(0.5, true), ROOM, &[wheel(MIDDLE, -2.0)]);
        assert!((values(&down)[0] - 0.46).abs() < 1e-5, "{down:?}");
    }

    /// Alt makes the step of a smooth knob ten times finer.
    #[test]
    fn alt_makes_the_step_of_a_smooth_knob_fine() {
        let got = run(view(0.5, true), ROOM, &[alt(), wheel(MIDDLE, 1.0)]);
        assert!((values(&got)[0] - 0.502).abs() < 1e-5, "{got:?}");
    }

    fn alt() -> (iced::Event, Point) {
        let held = keyboard::Modifiers::ALT;
        let event = iced::Event::Keyboard(keyboard::Event::ModifiersChanged(held));
        (event, MIDDLE)
    }

    /// A knob of `steps` gaps after `events`.
    fn positions(value: f32, steps: u32, events: &[(iced::Event, Point)]) -> Vec<Msg> {
        let one = knob(value, Color::WHITE)
            .steps(steps)
            .on_change(Msg::Set)
            .on_release(Msg::Done);
        let view: Element<'static, Msg> = container(Element::from(one))
            .center(Length::Fill)
            .align_y(Alignment::Center)
            .into();
        run(view, ROOM, events)
    }

    /// 17 positions: a notch is one of them, up and down, from the nearest one to the value; Alt has
    /// nothing finer to go by. Each is one undo step.
    #[test]
    fn the_wheel_goes_by_one_position() {
        let at = |position: f32| position / 16.0;
        let to = |position: f32| [Msg::Set(at(position)), Msg::Done];
        let (up, down) = (wheel(MIDDLE, 1.0), wheel(MIDDLE, -1.0));
        assert_eq!(positions(at(5.0), 16, std::slice::from_ref(&up)), to(6.0));
        assert_eq!(positions(at(5.0), 16, std::slice::from_ref(&down)), to(4.0));
        assert_eq!(positions(at(5.0), 16, &[wheel(MIDDLE, 3.0)]), to(8.0));
        assert_eq!(positions(at(5.0), 16, &[alt(), up.clone()]), to(6.0));
        assert_eq!(positions(at(5.0), 16, &[alt(), down.clone()]), to(4.0));
        // Between two positions: 5.3 is the fifth, 5.7 the sixth.
        assert_eq!(positions(at(5.3), 16, std::slice::from_ref(&up)), to(6.0));
        assert_eq!(positions(at(5.7), 16, &[down]), to(5.0));
        // The fractions of a touchpad add up to a position.
        let half = wheel(MIDDLE, 0.5);
        assert_eq!(positions(at(5.0), 16, std::slice::from_ref(&half)), []);
        assert_eq!(positions(at(5.0), 16, &[half.clone(), half]), to(6.0));
        // An off and an on.
        assert_eq!(positions(0.0, 1, &[up]), [Msg::Set(1.0), Msg::Done]);
    }

    /// Sixteen notches go from one edge to the other, whatever the application keeps of the value; one
    /// more says nothing.
    #[test]
    fn notches_go_all_the_way_and_the_edge_is_silent() {
        for (from, to, notch) in [(0.0, 1.0, 1.0), (1.0, 0.0, -1.0)] {
            let mut value = from;
            for n in 0..16 {
                let got = positions(value, 16, &[wheel(MIDDLE, notch)]);
                let [Msg::Set(next), Msg::Done] = got[..] else {
                    panic!("notch {n} from {from}: {got:?}");
                };
                // As the application rounds it.
                value = (next * 16.0).round() / 16.0;
            }
            assert_eq!(value, to);
            assert_eq!(positions(to, 16, &[wheel(MIDDLE, notch)]), []);
            // The nearest position is the edge already.
            let near = (to - notch * 0.01).clamp(0.0, 1.0);
            assert_eq!(positions(near, 16, &[wheel(MIDDLE, notch)]), []);
        }
    }

    /// Positions change nothing for a drag, and no positions is a smooth knob.
    #[test]
    fn a_drag_of_a_knob_with_positions_is_smooth() {
        let up = Point::new(MIDDLE.x, MIDDLE.y - 15.0);
        let drag = [press(MIDDLE), moved(up), release(up)];
        let got = positions(0.5, 16, &drag);
        assert!((values(&got)[0] - 0.6).abs() < 1e-4, "{got:?}");
        let got = positions(0.5, 0, &[wheel(MIDDLE, 1.0)]);
        assert!((values(&got)[0] - 0.52).abs() < 1e-5, "{got:?}");
    }

    /// A press beside the knob does nothing; a knob without an action only shows.
    #[test]
    fn a_press_outside_or_without_a_handler_says_nothing() {
        let elsewhere = Point::new(2.0, 2.0);
        let got = run(
            view(0.5, true),
            ROOM,
            &[
                press(elsewhere),
                moved(Point::new(2.0, 0.0)),
                release(elsewhere),
            ],
        );
        assert!(got.is_empty(), "{got:?}");
        let got = run(view(0.5, false), ROOM, &[press(MIDDLE), release(MIDDLE)]);
        assert!(got.is_empty(), "{got:?}");
    }

    /// The colour at `degrees` from the top on the circle of the arc of a knob with the value `value`
    /// and its zero at `origin`.
    fn on_the_track(value: f32, origin: Option<f32>, degrees: f32) -> [u8; 3] {
        let mut one = knob::<Msg>(value, crate::testing::demo(1));
        if let Some(origin) = origin {
            one = one.origin(origin);
        }
        seen_at(one, degrees)
    }

    /// The colour at `degrees` from the top on the circle of the arc of `one`.
    fn seen_at(one: Knob<'static, Msg>, degrees: f32) -> [u8; 3] {
        let view: Element<'static, Msg> = container(Element::from(one))
            .center(Length::Fixed(80.0))
            .into();
        let pixels = crate::testing::pixels(view, ROOM, 1.0);
        let at = on_circle(MIDDLE.x, MIDDLE.y, ARC_R, degrees);
        let at = (at.y as usize * 80 + at.x as usize) * 4;
        [pixels[at], pixels[at + 1], pixels[at + 2]]
    }

    /// The arc goes from the zero to the value either way and is not there at the zero itself; the
    /// notch stands at the zero whatever the value is.
    #[test]
    fn the_arc_goes_from_its_origin_and_a_notch_marks_it() {
        use crate::testing::{self as look, Choice};
        // Without the light around the arc: here the arc itself is looked at.
        look::update(|choice| choice.glow = 0);
        let track = on_the_track(0.0, None, 60.0);
        let arc = on_the_track(1.0, None, 60.0);
        assert_ne!(track, arc);
        // Zero at the top: 60° right of it is lit by a value on the right only, 60° left — on the left.
        for (value, left, right) in [(0.1, arc, track), (0.5, track, track), (0.9, track, arc)] {
            let seen = (
                on_the_track(value, Some(0.5), -60.0),
                on_the_track(value, Some(0.5), 60.0),
            );
            assert_eq!(seen, (left, right), "value {value}");
        }
        // Zero at 0.8 of the range (81°): below it the arc comes back from there.
        assert_eq!(on_the_track(0.6, Some(0.8), 60.0), arc);
        assert_eq!(on_the_track(0.6, Some(0.8), -60.0), track);
        assert_eq!(on_the_track(0.8, Some(0.8), 60.0), track);
        for (origin, degrees) in [(0.5, 0.0), (0.8, 81.0)] {
            for value in [0.1, origin, 1.0] {
                let notch = on_the_track(value, Some(origin), degrees);
                assert!(
                    notch != track && notch != arc,
                    "{origin} at {value}: {notch:?}"
                );
            }
        }
        // Nothing of the arc on the other side of the notch, however near the value is.
        for value in [0.51, 0.52, 0.9] {
            assert_eq!(on_the_track(value, Some(0.5), -6.0), track, "value {value}");
        }
        // A zero at the start of the track is a plain knob.
        assert_eq!(
            on_the_track(0.4, Some(0.0), -134.0),
            on_the_track(0.4, None, -134.0)
        );
        look::update(|choice| *choice = Choice::default());
    }

    /// A plain knob with a notch: the arc goes from the start of the track whatever the notch is, and the
    /// notch is seen on the bare track and over the arc.
    #[test]
    fn a_notch_marks_a_place_and_leaves_the_arc_at_its_start() {
        use crate::testing::{self as look, Choice};
        look::update(|choice| choice.glow = 0);
        let track = on_the_track(0.0, None, 60.0);
        let arc = on_the_track(1.0, None, 60.0);
        let notched = |value: f32, degrees: f32| {
            seen_at(
                knob::<Msg>(value, crate::testing::demo(1)).notch(0.8),
                degrees,
            )
        };
        for (value, low, high) in [(0.6, arc, track), (0.9, arc, arc)] {
            assert_eq!(notched(value, -60.0), low, "value {value}");
            assert_eq!(notched(value, 60.0), high, "value {value}");
            let notch = notched(value, 81.0);
            assert!(notch != track && notch != arc, "at {value}: {notch:?}");
        }
        look::update(|choice| *choice = Choice::default());
    }

    /// The application's own step: the wheel asks for a whole one a notch and a tenth with Alt, an arrow
    /// for one and a tenth with Shift; an edge that gives the same value sends nothing.
    #[test]
    fn a_step_of_the_application_leads_the_wheel_and_the_keys() {
        // A step doubles the value: nothing the knob would do by itself.
        let doubled = |value: f32, steps: f32| value * 2.0_f32.powf(steps);
        let view = |value: f32| -> Element<'static, Msg> {
            let one = knob(value, Color::WHITE)
                .step_by(doubled)
                .focused()
                .on_change(Msg::Set)
                .on_release(Msg::Done);
            container(Element::from(one))
                .center(Length::Fill)
                .align_y(Alignment::Center)
                .into()
        };
        let set = |events: &[(Event, Point)]| values(&run(view(0.2), ROOM, events));
        let near = |got: Vec<f32>, want: f32| {
            assert!(
                got.len() == 1 && (got[0] - want).abs() < 1e-5,
                "{got:?}, {want}"
            );
        };
        near(set(&[wheel(MIDDLE, 1.0)]), 0.4);
        near(set(&[wheel(MIDDLE, -1.0)]), 0.1);
        near(set(&[wheel(MIDDLE, 4.0)]), 1.0);
        near(set(&[alt(), wheel(MIDDLE, 1.0)]), doubled(0.2, 0.1));
        let up = |modifiers| {
            (
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::ArrowUp),
                    modified_key: keyboard::Key::Named(keyboard::key::Named::ArrowUp),
                    physical_key: keyboard::key::Physical::Code(keyboard::key::Code::ArrowUp),
                    location: keyboard::Location::Standard,
                    modifiers,
                    text: None,
                    repeat: false,
                }),
                MIDDLE,
            )
        };
        near(set(&[up(keyboard::Modifiers::empty())]), 0.4);
        near(set(&[up(keyboard::Modifiers::SHIFT)]), doubled(0.2, 0.1));
        let got = run(view(1.0), ROOM, &[wheel(MIDDLE, 1.0)]);
        assert_eq!(got, [], "at the top edge");
    }

    /// Both say the value to a reader of the window; only `readout` puts a number above the knob.
    #[test]
    fn the_value_as_text_has_no_number_above_the_knob() {
        use crate::testing::{parts, pixels};
        let room = Size::new(120.0, 120.0);
        let view = |one: Knob<'static, Msg>| -> Element<'static, Msg> {
            let one = one
                .name("Level")
                .on_change(Msg::Set)
                .status(Status::Pressed);
            container(Element::from(one)).center(Length::Fill).into()
        };
        let one = || knob::<Msg>(0.5, Color::WHITE);
        let picture = |one| pixels(view(one), room, 1.0);
        let bare = picture(one());
        assert!(picture(one().value_text("-6.0 dB")) == bare);
        assert!(picture(one().readout("-6.0 dB")) != bare);
        for one in [one().value_text("-6.0 dB"), one().readout("-6.0 dB")] {
            let found = parts(view(one), room);
            assert!(
                found
                    .iter()
                    .any(|part| part.meaning.value.as_deref() == Some("-6.0 dB")),
                "{found:?}"
            );
        }
    }

    /// A drag that comes near the notch stands on it, and goes on from there as if it had not; Alt lets
    /// it by.
    #[test]
    fn a_drag_stands_on_the_notch_near_it() {
        let view = || -> Element<'static, Msg> {
            let one = knob(0.5, Color::WHITE)
                .notch(0.6)
                .catch(0.02)
                .on_change(Msg::Set);
            container(Element::from(one))
                .center(Length::Fill)
                .align_y(Alignment::Center)
                .into()
        };
        let up = |by: f32| moved(Point::new(TALL.x, TALL.y - by * DRAG_PX));
        let room = Size::new(80.0, 200.0);
        let near = |got: &[Msg], want: &[f32]| {
            let got = values(got);
            assert!(
                got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-4),
                "{got:?}, {want:?}"
            );
        };
        let got = run(view(), room, &[press(TALL), up(0.05), up(0.09), up(0.15)]);
        near(&got, &[0.55, 0.6, 0.65]);
        let free = run(view(), room, &[press(TALL), alt(), up(0.09)]);
        near(&free, &[0.59]);
    }

    #[test]
    fn the_pointer_sweeps_270_degrees() {
        // Pointer angle: −135° bottom left, +135° bottom right, 0° at the top.
        let end = |v: f32| -135.0 + 270.0 * v;
        assert_eq!(end(0.0), -135.0);
        assert_eq!(end(0.5), 0.0);
        assert_eq!(end(1.0), 135.0);
        let top = on_circle(23.0, 23.0, 10.0, 0.0);
        assert!((top.x - 23.0).abs() < 1e-4 && (top.y - 13.0).abs() < 1e-4);
    }

    /// Arc light: at Glow 0 the area around the knob is clean, at Glow 200 it glows.
    #[test]
    fn glow_zero_takes_the_light_off_the_arc() {
        use crate::testing::{self as look, Choice};
        let around = |glow: u16, lit: bool, off: bool| {
            look::update(|choice| {
                *choice = Choice {
                    glow,
                    ..Choice::default()
                }
            });
            let view: Element<'static, Msg> = container(Element::from(
                // In the hand the light is the strongest.
                knob::<Msg>(0.62, crate::testing::demo(1))
                    .held(true)
                    .lit(lit)
                    .on_change(Msg::Set)
                    .disabled(off),
            ))
            .center(Length::Fixed(80.0))
            .height(80.0)
            .into();
            let pixels = crate::testing::pixels(view, Size::new(80.0, 80.0), 1.0);
            // Left of the arc, 3 px from its outer edge (circle centred at (40,40), R 18 + 2).
            let at = ((40 * 80 + (40 - 23)) * 4) as usize;
            pixels[at..at + 3].to_vec()
        };
        let (dark, on) = (around(0, true, false), around(200, true, false));
        let (unlit, off) = (around(200, false, false), around(200, true, true));
        look::update(|choice| *choice = Choice::default());
        assert_ne!(dark, on, "at Glow 200 there is light next to the arc");
        assert_eq!(dark, unlit, "what is not lit has no light at any Glow");
        assert_eq!(dark, off, "nor has what is switched off");
    }
}
