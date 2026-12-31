//! A slider with a lit track.
//!
//! A 6 px recessed track (`track` with an inner shadow from the top); the filled
//! part is a gradient of the role colour from half strength to full, with its
//! light under it; the thumb is a light 14 px circle with a shadow. The thumb
//! sticks out past the ends of the track by its radius. A slider with zero in
//! the middle (pan) fills from the middle.
//!
//! Looks: rest; hover, with a thin halo of the role colour around the thumb; drag,
//! with a wider halo and a brighter fill; switched off, half of itself and with no light
//! (`status` shows the same states without a mouse). A double click returns the default
//! value ([`Slider::on_default`] takes it over). The value is a share from 0 to 1; the
//! window converts it into its own units.

use std::borrow::Cow;

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse::click::{self, Click};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::gradient::Linear;
use iced::{
    Background, Border, Color, Element, Event, Gradient, Length, Radians, Rectangle, Renderer,
    Size, Theme, Vector, mouse, touch, window,
};

use crate::follow::{Follow, Of};
use crate::hand::{End, Hand, Words};
use crate::light::{fit_halo, strength};
use crate::scheme as look;
use crate::state::{self, Status};
use crate::value_keys::{Act, Keys};

/// `value` on the nearest multiple of `step` (none: as it is), within 0 to 1.
pub(super) fn on_step(value: f32, step: Option<f32>) -> f32 {
    match step {
        Some(step) => ((value / step).round() * step).clamp(0.0, 1.0),
        None => value,
    }
}

/// A move by a key or the wheel from `from` toward `to`, on a step: at least one step, so that a
/// move finer than the step does not round back to where it was.
pub(super) fn stepped(from: f32, to: f32, step: Option<f32>) -> f32 {
    match step {
        Some(step) if (to - from).abs() > f32::EPSILON && (to - from).abs() < step => {
            on_step(from + step * (to - from).signum(), Some(step))
        }
        _ => on_step(to, step),
    }
}

/// Height of the slider: the 14 px thumb plus room for the halo.
pub const HEIGHT: f32 = 16.0;
const TRACK_H: f32 = 6.0;
const THUMB: f32 = 14.0;

type Change<'a, M> = Box<dyn Fn(f32) -> M + 'a>;

/// A slider; built by chaining and turned into an element with `into()`.
pub struct Slider<'a, M> {
    value: f32,
    default: f32,
    bipolar: bool,
    colour: Color,
    on_change: Option<Change<'a, M>>,
    on_release: Option<M>,
    /// What Esc in the middle of a drag says; without it the slider puts the value back itself.
    on_cancel: Option<M>,
    /// What a double click says in place of the default value.
    on_default: Option<M>,
    /// A state shown without a mouse; `None` — it follows it.
    status: Option<Status>,
    id: Option<&'static str>,
    /// Number above the thumb while it is being dragged.
    readout: Option<String>,
    /// Focused from the first frame, for showing the focused look.
    focused: bool,
    /// Its name for tests and MCP: what the value is («Volume», «Cutoff»).
    name: Option<&'a str>,
    /// The track is a scale of these colours from end to end, with no fill ([`Slider::track`]).
    stops: Option<Vec<Color>>,
    /// Values stand on multiples of this share (`step` of `<input type=range>`); none — any.
    step: Option<f32>,
}

/// A slider with a value `value` (0–1) and a fill of colour `colour`.
#[doc(alias = "range")]
pub fn slider<'a, M>(value: f32, colour: Color) -> Slider<'a, M> {
    Slider {
        value: value.clamp(0.0, 1.0),
        default: 0.0,
        bipolar: false,
        colour,
        on_change: None,
        on_release: None,
        on_cancel: None,
        on_default: None,
        status: None,
        id: None,
        readout: None,
        focused: false,
        name: None,
        stops: None,
        step: None,
    }
}

impl<'a, M> Slider<'a, M> {
    /// The value a double click returns the slider to.
    #[must_use]
    pub fn default_value(self, default: f32) -> Self {
        Self {
            default: default.clamp(0.0, 1.0),
            ..self
        }
    }

    /// Values stand on multiples of `step` (a share of the whole, as `step` of
    /// `<input type=range>`: 0.25 gives 0, ¼, ½, ¾, 1): a drag, the wheel, the keys and a double
    /// click all land on a step. For a value of whole units (a percentage, a level of 0–4).
    #[must_use]
    pub fn step(self, step: f32) -> Self {
        Self {
            step: (step > 0.0).then_some(step.min(1.0)),
            ..self
        }
    }

    /// The track as a scale of `colours` from end to end, as a `<input type=range>` whose track is
    /// a gradient: a hue, a saturation, a brightness to pick from. The value is the thumb's place
    /// on it; there is no fill and no light. Fewer than two colours leave the plain track; up to
    /// eight are drawn (iced's gradient).
    #[must_use]
    pub fn track(self, colours: Vec<Color>) -> Self {
        Self {
            stops: (colours.len() >= 2).then_some(colours),
            ..self
        }
    }

    /// Zero in the middle (pan).
    #[must_use]
    pub fn bipolar(self) -> Self {
        Self {
            bipolar: true,
            ..self
        }
    }

    /// The message for a new value, 0–1. Without this it is switched off, and only
    /// shows the value.
    #[must_use]
    pub fn on_change(self, change: impl Fn(f32) -> M + 'a) -> Self {
        Self {
            on_change: Some(Box::new(change)),
            ..self
        }
    }

    /// The message for the end of a change (the hand let go): the moment to record an undo step.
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

    /// A double click, and Home, say `message`, and nothing else: not `on_change` with the default
    /// value and `on_release`. For a slider that stands for several values at once: one of them may be
    /// at its default while the others are not, so the message comes wherever the slider stands.
    #[must_use]
    pub fn on_default(self, message: M) -> Self {
        Self {
            on_default: Some(message),
            ..self
        }
    }

    /// Id of the slider's frame, so that it can be found in the widget tree.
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

    /// Its name: what the value is.
    #[allow(dead_code, reason = "the name guard names the values of every window")]
    #[must_use]
    pub fn name(self, name: &'a str) -> Self {
        Self {
            name: Some(name),
            ..self
        }
    }

    /// Number above the thumb while it is dragged and for a moment after: `words` is the
    /// value as the window words it. For places with no label nearby.
    #[must_use]
    pub fn readout(self, words: impl Into<String>) -> Self {
        Self {
            readout: Some(words.into()),
            ..self
        }
    }

    /// Show with keyboard focus without Tab (catalogues, reference frames): a slider with an
    /// action starts focused, the ring visible; one without an action has no focus.
    #[must_use]
    pub fn focused(self) -> Self {
        Self {
            focused: true,
            ..self
        }
    }
}

impl<'a, M: Clone + 'a> From<Slider<'a, M>> for Element<'a, M> {
    fn from(slider: Slider<'a, M>) -> Self {
        let id = slider.id;
        // The value as the part writes it while it moves, or its share of the range.
        let value = slider
            .readout
            .clone()
            .unwrap_or_else(|| format!("{:.0} %", slider.value * 100.0));
        let meaning = crate::meaning::Meaning::new(
            crate::meaning::Role::Slider,
            slider.name.unwrap_or_default(),
        )
        .value(value)
        .disabled(slider.on_change.is_none());
        let raw: Element<'a, M> = crate::meaning::meant(Element::new(Raw { slider }), meaning);
        match id {
            Some(id) => iced::widget::container(raw).id(id).into(),
            None => raw,
        }
    }
}

#[derive(Default)]
struct State {
    hand: Hand,
    /// The last value the slider said, and the value it was given then: until the application
    /// gives another one (a fast double click comes before the view is built again), the slider
    /// stands where it said, not where it was given.
    said: Option<(f32, f32)>,
    last_click: Option<Click>,
    /// Key modifiers and the wheel remainder.
    modifiers: iced::keyboard::Modifiers,
    wheel: crate::wheel::Wheel,
    /// When the value last moved: the number stays for a while and fades.
    clock: crate::parts::number::Clock,
    /// Focus and value keys (`value_keys`).
    keys: Keys,
    /// Where the part shows its value.
    follow: Follow,
}

/// Wheel step, as a share of the range (the same as the kit's knob); Alt is a tenth of the step.
pub(super) const WHEEL: f32 = 0.02;

struct Raw<'a, M> {
    slider: Slider<'a, M>,
}

impl<M> Raw<'_, M> {
    fn of(&self) -> Of<'_> {
        let known = self.slider.on_change.is_some();
        (self.slider.id, self.slider.name, self.slider.colour, known)
    }
}

/// Ends of the track: the thumb sticks out past them by its radius, so the track is
/// inset from the slider's edges by the thumb radius.
pub(super) fn rail(bounds: Rectangle) -> (f32, f32) {
    (
        bounds.x + THUMB / 2.0,
        bounds.x + bounds.width - THUMB / 2.0,
    )
}

pub(super) fn at(bounds: Rectangle, x: f32) -> f32 {
    let (left, right) = rail(bounds);
    ((x - left) / (right - left).max(1.0)).clamp(0.0, 1.0)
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
        Size::new(Length::Fill, Length::Fixed(HEIGHT))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            keys: Keys::born(self.slider.focused && self.slider.on_change.is_some()),
            follow: Follow::still(self.of(), self.slider.value),
            ..State::default()
        })
    }

    /// Tab focus order: only a slider with an action.
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn iced::advanced::widget::Operation,
    ) {
        if self.slider.on_change.is_some() {
            let state = tree.state.downcast_mut::<State>();
            operation.focusable(None, layout.bounds(), &mut state.keys);
        }
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fill, Length::Fixed(HEIGHT))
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
            let at_once = state.hand.holds() || self.slider.step.is_some();
            let points = layout.bounds().width;
            (state.follow).redraw(self.of(), self.slider.value, at_once, points, shell);
        }
        let bounds = layout.bounds();
        // How a drag ends is the hand's: let go, Esc, a release lost to another window. What comes
        // back is the value itself, not the nearest step.
        let before = state.hand.before();
        let end = state.hand.end(event, shell, |before| Words {
            back: self.slider.on_change.as_ref().map(|change| change(before)),
            release: self.slider.on_release.clone(),
            cancel: self.slider.on_cancel.clone(),
        });
        if matches!(end, End::Done | End::Lost) {
            state.clock.moved();
        }
        if end == End::Done
            && matches!(event, Event::Keyboard(_))
            && let Some(before) = before
        {
            state.said = Some((self.slider.value, before));
            state.follow.said();
        }
        if matches!(end, End::Done | End::Echo) {
            return;
        }
        let Some(change) = &self.slider.on_change else {
            return;
        };
        let step = self.slider.step;
        let publish =
            |shell: &mut Shell<'_, M>, value: f32| shell.publish(change(on_step(value, step)));
        // Where the slider stands: what it said last, while the application has not given another
        // value since; otherwise the value it was given.
        let given = self.slider.value;
        let standing = |said: Option<(f32, f32)>| match said {
            Some((was, said)) if (was - given).abs() <= f32::EPSILON => said,
            _ => given,
        };
        // Whether `value` moves the slider at all: a press or a move that leaves it where it stands
        // says nothing, so its end is no undo step.
        let moves = |said: Option<(f32, f32)>, value: f32| {
            (on_step(value, step) - standing(said)).abs() > f32::EPSILON
        };
        let say = |shell: &mut Shell<'_, M>, said: &mut Option<(f32, f32)>, value: f32| {
            *said = Some((given, on_step(value, step)));
            publish(shell, value);
        };
        let release = |shell: &mut Shell<'_, M>| {
            if let Some(message) = self.slider.on_release.clone() {
                shell.publish(message);
            }
        };
        // Keyboard: arrows step, Shift makes the step fine, Home restores the default; the action ends
        // when the key is released. While dragging, keys are not the slider's.
        if !state.hand.holds() {
            let act = state
                .keys
                .key(event, self.slider.value, self.slider.default);
            match (act, &self.slider.on_default) {
                (Act::Set(_), Some(message)) if state.keys.took_home(event) => {
                    shell.publish(message.clone());
                    state.moved();
                    shell.request_redraw();
                    shell.capture_event();
                    return;
                }
                (Act::Set(value), _) => {
                    let value = stepped(self.slider.value, value, step);
                    if (value - self.slider.value).abs() > f32::EPSILON {
                        publish(shell, value);
                    }
                    state.moved();
                    shell.request_redraw();
                    shell.capture_event();
                    return;
                }
                (Act::Release, _) => {
                    release(shell);
                    state.moved();
                    shell.request_redraw();
                    shell.capture_event();
                    return;
                }
                (Act::Leave, _) => {
                    shell.request_redraw();
                    shell.capture_event();
                    return;
                }
                (Act::Pass, _) => {}
            }
        }
        if let Event::Mouse(mouse::Event::ButtonPressed(_)) = event
            && state.keys.click(cursor.is_over(bounds))
        {
            shell.request_redraw();
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if cursor.is_over(bounds) =>
            {
                let position = cursor.position().unwrap_or_default();
                let click = Click::new(position, mouse::Button::Left, state.last_click);
                state.last_click = Some(click);
                if click.kind() == click::Kind::Double {
                    // Back to the default: a complete action — none at all when it stands there.
                    state.moved();
                    if let Some(message) = self.slider.on_default.clone() {
                        shell.publish(message);
                    } else if moves(state.said, self.slider.default) {
                        say(shell, &mut state.said, self.slider.default);
                        release(shell);
                    }
                } else {
                    state.hand.take(standing(state.said), position.x);
                    let value = at(bounds, position.x);
                    if moves(state.said, value) {
                        state.hand.changed();
                        state.follow.said();
                        say(shell, &mut state.said, value);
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
                if moves(state.said, value) {
                    state.hand.changed();
                    state.follow.said();
                    say(shell, &mut state.said, value);
                }
                shell.request_redraw();
                shell.capture_event();
            }
            Event::Keyboard(iced::keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
            }
            // The wheel steps, Alt steps finely; Shift and Ctrl go up to the parent; the slider does not take
            // a wheel that was just scrolling the view; fractions add up; a step is `on_change` and
            // `on_release`: one undo step.
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if cursor.is_over(bounds) => {
                let Some(fine) = crate::wheel::value_step(state.modifiers) else {
                    return;
                };
                if crate::wheel::latched() {
                    return;
                }
                let steps = state.wheel.take(crate::wheel::lines(*delta));
                if steps != 0 {
                    let by = if fine { WHEEL / 10.0 } else { WHEEL };
                    let value = (self.slider.value + by * steps as f32).clamp(0.0, 1.0);
                    let value = stepped(self.slider.value, value, step);
                    if (value - self.slider.value).abs() > f32::EPSILON {
                        publish(shell, value);
                        release(shell);
                        state.moved();
                        shell.request_redraw();
                    }
                }
                shell.capture_event();
            }
            Event::Window(window::Event::RedrawRequested(_)) => {
                let moving = state.hand.holds();
                state.clock.redraw(moving, shell);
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
        } else if self.slider.on_change.is_some() && cursor.is_over(layout.bounds()) {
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
        let live = self.slider.on_change.is_some();
        let status = self
            .slider
            .status
            .unwrap_or_else(|| Status::of(live, cursor.is_over(bounds), state.hand.holds()));
        let value = state.follow.shown(self.slider.value);
        paint(renderer, bounds, &self.slider, value, status);
        // Focus ring: around the whole slider, only for keyboard focus.
        if state.keys.ring() {
            crate::chosen::paint_focus_ring(renderer, bounds, bounds.height / 2.0);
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
        let words = self.slider.readout.clone()?;
        let state = tree.state.downcast_ref::<State>();
        let alpha = match self.slider.status {
            Some(status) => f32::from(u8::from(status == Status::Pressed)),
            None if self.slider.on_change.is_some() => state.clock.alpha(state.hand.holds()),
            None => 0.0,
        };
        if alpha <= 0.0 {
            return None;
        }
        let bounds = layout.bounds();
        let track = Rectangle::new(bounds.position() + translation, bounds.size());
        let (left, right) = rail(track);
        let thumb = left + state.follow.shown(self.slider.value) * (right - left);
        let anchor = Rectangle::new(
            iced::Point::new(thumb, track.y),
            Size::new(0.0, track.height),
        );
        Some(crate::parts::number::plate(
            words,
            anchor,
            Some(track),
            alpha,
        ))
    }
}

fn across(a: Color, b: Color) -> Background {
    Background::Gradient(Gradient::Linear(
        Linear::new(Radians(std::f32::consts::FRAC_PI_2))
            .add_stop(0.0, a)
            .add_stop(1.0, b),
    ))
}

fn down(a: Color, b: Color) -> Background {
    Background::Gradient(Gradient::Linear(
        Linear::new(Radians(std::f32::consts::PI))
            .add_stop(0.0, a)
            .add_stop(1.0, b),
    ))
}

/// A rim for the thumb where the light thumb blends into the track or panel (light theme):
/// 1 pixel of just the colour that keeps 3 : 1 against the track (`accent::graphic`, the same
/// rule as all graphics of the kit); where the thumb is already visible there is no rim.
fn thumb_edge(m: &crate::theme::palette::Materials) -> Option<Color> {
    thumb_rim_of(m)
}

/// The empty track of a slider: the kit's one empty track, the meter's too.
pub use crate::theme::{TRACK_MIN, track};

fn seen_track(m: &crate::theme::palette::Materials) -> Color {
    crate::theme::track_of(m, crate::theme::panel())
}

/// The thumb's rim in the current look, where the light thumb would blend into the track or the
/// panel; none where the thumb is seen without it.
pub fn thumb_rim() -> Option<Color> {
    look::with(|look| thumb_rim_of(&look.materials))
}

fn thumb_rim_of(m: &crate::theme::palette::Materials) -> Option<Color> {
    let seen = |ground: Color| crate::theme::accent::contrast(m.thumb[1], ground) >= 3.0;
    (!seen(seen_track(m)) || !seen(crate::theme::panel()))
        .then(|| crate::theme::accent::graphic(m.thumb[1], seen_track(m)))
}

/// Contrast of the slider's graphics in the current theme (for the kit's test): rim or thumb
/// against the track and the panel; the left end of each role fill and of the neutral one against the track.
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn graphics_contrast() -> Vec<(&'static str, f32)> {
    use crate::theme::accent::contrast;
    let m = look::with(|look| look.materials);
    let panel = crate::theme::panel();
    let thumb = thumb_edge(&m).unwrap_or(m.thumb[1]);
    let mut out = vec![
        ("thumb against track", contrast(thumb, seen_track(&m))),
        ("thumb against panel", contrast(thumb, panel)),
    ];
    // Five series colours and the neutral `t2` (a slider without a colour of its own).
    let series = look::with(|look| look.colors.series);
    for colour in series.into_iter().take(5).chain([m.t2]) {
        // Measure the end of the fill at the thumb: the start lies on the start of the track and tells nothing.
        let fill = crate::theme::accent::graphic(colour, seen_track(&m));
        out.push(("fill end against track", contrast(fill, seen_track(&m))));
    }
    out
}

fn mixed(from: Color, to: Color, share: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * share,
        g: from.g + (to.g - from.g) * share,
        b: from.b + (to.b - from.b) * share,
        a: 1.0,
    }
}

fn paint(
    renderer: &mut Renderer,
    bounds: Rectangle,
    slider: &Slider<'_, impl Sized>,
    value: f32,
    status: Status,
) {
    let stops = slider.stops.as_deref().map(|stops| {
        if status.is_enabled() {
            Cow::from(stops)
        } else {
            stops.iter().map(|stop| status.dim(*stop)).collect()
        }
    });
    let track = paint_track(renderer, bounds, stops.as_deref());
    let (left, right) = rail(bounds);
    let x_of = |v: f32| left + v * (right - left);
    let origin: f32 = if slider.bipolar { 0.5 } else { 0.0 };
    // In a body that opens the fill is drawn from its zero and then lights up; the thumb stands at the
    // value from the first frame.
    let coming = crate::unfold::item();
    let end = coming.map_or(value, |item| item.drawn(origin, value));
    let (from, to) = (x_of(origin.min(end)), x_of(origin.max(end)));
    if slider.stops.is_none() {
        // The light flows toward the thumb. With zero in the middle (pan) and a value left of the
        // centre, the strong end is on the left, at the thumb.
        let flow = if slider.bipolar && value < origin {
            Flow::Left
        } else {
            Flow::Right
        };
        paint_fill(renderer, track, (from, to), slider.colour, status, flow);
    }
    paint_thumb(renderer, bounds, x_of(value), slider.colour, status);
}

/// Where the thumb is with its middle at `centre`, on whole screen pixels: at 125 % it stands 1.25
/// from the top, and a renderer that does not snap (tiny-skia) would lay its rim half-tone.
fn thumb_at(bounds: Rectangle, centre: f32) -> Rectangle {
    let mid = bounds.y + bounds.height / 2.0;
    crate::standard::snap_rect(Rectangle::new(
        iced::Point::new(centre - THUMB / 2.0, mid - THUMB / 2.0),
        Size::new(THUMB, THUMB),
    ))
}

/// The track of a slider in `bounds`: plain, or a scale of colours. Says where it is.
pub(super) fn paint_track(
    renderer: &mut Renderer,
    bounds: Rectangle,
    stops: Option<&[Color]>,
) -> Rectangle {
    let m = look::with(|look| look.materials);
    let seen = seen_track(&m);
    let (left, right) = rail(bounds);
    let mid = bounds.y + bounds.height / 2.0;
    // On whole screen pixels, as the thumb: at 125 % the 6 of the track is 7.5 device px.
    let track = crate::standard::snap_rect(Rectangle::new(
        iced::Point::new(left, mid - TRACK_H / 2.0),
        Size::new(right - left, TRACK_H),
    ));
    let radius = TRACK_H / 2.0;
    // A track of colours (`track`) is the scale itself: drawn end to end in them.
    let ground = match stops {
        Some(stops) => {
            let last = (stops.len() - 1) as f32;
            let scale = stops.iter().enumerate().fold(
                Linear::new(Radians(std::f32::consts::FRAC_PI_2)),
                |scale, (at, colour)| scale.add_stop(at as f32 / last, *colour),
            );
            Background::Gradient(Gradient::Linear(scale))
        }
        None => seen.into(),
    };
    renderer.fill_quad(
        Quad {
            bounds: track,
            border: Border {
                radius: radius.into(),
                ..Border::default()
            },
            ..Quad::default()
        },
        ground,
    );
    // Inner shadow from the top (`inset 0 1px 1px`); a track of colours keeps its colours true —
    // a hue is picked by them.
    if stops.is_none() {
        renderer.fill_quad(
            Quad {
                bounds: track,
                border: Border {
                    radius: radius.into(),
                    ..Border::default()
                },
                ..Quad::default()
            },
            down(
                m.tray_shade,
                Color {
                    a: 0.0,
                    ..m.tray_shade
                },
            ),
        );
    }
    track
}

/// Where the strong end of a fill is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Flow {
    Left,
    Right,
    /// At both: a thumb stands at each.
    Both,
}

/// The lit part of `track`, from one point across to another.
pub(super) fn paint_fill(
    renderer: &mut Renderer,
    track: Rectangle,
    (from, to): (f32, f32),
    colour: Color,
    status: Status,
    flow: Flow,
) {
    if to - from < 1.0 {
        return;
    }
    let (m, glow) = look::with(|look| (look.materials, look.choice.glow));
    let seen = seen_track(&m);
    let coming = crate::unfold::item();
    // The fill is at least 3 : 1 against the track: a pale role colour on a light theme gets darker.
    let fill = crate::theme::accent::graphic(colour, seen);
    // Switched off it is half of itself and gives no light. The empty track stays: it is as quiet as
    // it may be and still be seen.
    let fill = status.dim(fill);
    let held = match status {
        Status::Pressed => 1.5,
        Status::Disabled => 0.0,
        _ => 1.0,
    };
    // The fill colour is already mixed with the track: the light (shadow) under it does not
    // show through, and wgpu and tiny-skia draw the same.
    let gk = strength(1.0, 1.0, glow) * held;
    let gk = coming.map_or(gk, |item| gk * item.light.max(0.0));
    let fill = coming.map_or(fill, |item| crate::theme::mix(seen, fill, item.lit(fill).a));
    let half = Rectangle::new(
        iced::Point::new(from, track.y),
        Size::new(to - from, track.height),
    );
    // Light, `box-shadow: 0 0 10px·gk rgba(rc, .5·gk)`: the iced shadow is tuned
    // to match a Gaussian-blurred bar (like the lamp halo).
    let (shade, blur) = if gk > 0.0 {
        fit_halo(half.size(), 10.0 * gk, 0.0, (0.5 * gk).min(1.0))
    } else {
        (0.0, 0.0)
    };
    // The end at the thumb is at least 3 : 1 (`fill`); the start is mixed with the track
    // (`rgba(rc, .5) → rgb(rc)`).
    let faint = mixed(seen, fill, 0.5);
    let ground = match flow {
        Flow::Left => across(fill, faint),
        Flow::Right => across(faint, fill),
        Flow::Both => fill.into(),
    };
    let radius = TRACK_H / 2.0;
    // A quad shadow, not a baked picture: the thumb drawn later must lie above the light,
    // and baked pictures lie above every quad of the layer.
    renderer.fill_quad(
        Quad {
            bounds: half,
            border: Border {
                radius: radius.min(half.width / 2.0).into(),
                ..Border::default()
            },
            shadow: iced::Shadow {
                color: Color { a: shade, ..colour },
                offset: iced::Vector::ZERO,
                blur_radius: blur,
            },
            ..Quad::default()
        },
        ground,
    );
}

/// The thumb with its middle at `centre`: the halo on hover and drag, then the thumb itself.
pub(super) fn paint_thumb(
    renderer: &mut Renderer,
    bounds: Rectangle,
    centre: f32,
    colour: Color,
    status: Status,
) {
    let m = look::with(|look| look.materials);
    let mid = bounds.y + bounds.height / 2.0;
    let halo = if status == Status::Pressed {
        Some((5.0, 0.30))
    } else if status == Status::Hover {
        Some((3.0, 0.20))
    } else {
        None
    };
    if let Some((wide, alpha)) = halo {
        let side = THUMB + 2.0 * wide;
        renderer.fill_quad(
            Quad {
                bounds: Rectangle::new(
                    iced::Point::new(centre - side / 2.0, mid - side / 2.0),
                    Size::new(side, side),
                ),
                border: Border {
                    radius: (side / 2.0).into(),
                    width: wide,
                    color: Color { a: alpha, ..colour },
                },
                ..Quad::default()
            },
            Color::TRANSPARENT,
        );
    }
    let off = !status.is_enabled();
    let thumb = thumb_at(bounds, centre);
    crate::finish::drop(
        renderer,
        thumb,
        THUMB / 2.0,
        1.0,
        3.0,
        Color {
            a: if off {
                0.6 * state::DISABLED_SHARE
            } else {
                0.6
            },
            ..Color::BLACK
        },
    );
    renderer.fill_quad(
        Quad {
            bounds: thumb,
            border: Border {
                radius: (THUMB / 2.0).into(),
                width: if thumb_edge(&m).is_some() { 1.0 } else { 0.0 },
                color: thumb_edge(&m).unwrap_or(Color::TRANSPARENT),
            },
            ..Quad::default()
        },
        down(m.thumb[0], m.thumb[1]),
    );
    if off {
        crate::finish::veil(renderer, thumb, THUMB / 2.0);
    }
}

#[cfg(test)]
mod tests {
    use iced::{Point, Size};

    use super::*;
    use crate::testing::touch::{moved, press, release, run};

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Set(f32),
        Done,
    }

    const ROOM: Size = Size::new(200.0, 16.0);
    const Y: f32 = 8.0;

    fn view(value: f32) -> Element<'static, Msg> {
        slider(value, Color::WHITE)
            .default_value(1.0)
            .on_change(Msg::Set)
            .on_release(Msg::Done)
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

    /// A slider in a panel scrolled sideways by 300 px: the drag follows the mouse (the press reads the
    /// cursor shifted by the scroll, the move used to read the raw event position).
    #[test]
    fn a_drag_in_a_scrolled_panel_follows_the_mouse() {
        use iced::widget::scrollable::{Direction, Scrollbar};
        use iced::widget::{container, row, scrollable, space};
        let view = || -> Element<'static, Msg> {
            scrollable(row![
                space().width(300.0),
                container(view(0.0)).width(200.0),
                space().width(300.0)
            ])
            .direction(Direction::Horizontal(Scrollbar::new()))
            .height(Length::Fill)
            .into()
        };
        // Taller than the slider: the sideways bar lies along the bottom, off the slider.
        let room = Size::new(200.0, 40.0);
        let got = run(
            view(),
            room,
            &[
                (
                    Event::Mouse(mouse::Event::WheelScrolled {
                        delta: mouse::ScrollDelta::Lines { x: -5.0, y: 0.0 },
                    }),
                    Point::new(50.0, Y),
                ),
                press(Point::new(100.0, Y)),
                moved(Point::new(150.0, Y)),
                release(Point::new(150.0, Y)),
            ],
        );
        let values = values(&got);
        // The track runs from 7 to 193 px of the slider: x 150 on screen is the 150 px point of it.
        let want = (150.0 - 7.0) / 186.0;
        assert!(
            values.last().is_some_and(|v| (v - want).abs() < 0.02),
            "{want}: {got:?}"
        );
    }

    /// The track runs from 7 to 193 px (the thumb sticks out by its radius).
    /// A track of colours is the scale end to end: its left end is the first colour, its right end
    /// the last, and no fill of the slider's colour lies over it.
    #[test]
    fn a_track_of_colours_runs_end_to_end_without_a_fill() {
        let (red, green, blue) = (
            Color {
                r: 1.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
            Color {
                r: 0.0,
                g: 1.0,
                b: 0.0,
                a: 1.0,
            },
            Color {
                r: 0.0,
                g: 0.0,
                b: 1.0,
                a: 1.0,
            },
        );
        let at = |x: usize, off: bool| {
            let one = slider(0.5, green).track(vec![red, blue]);
            let view: Element<'static, ()> = one.on_change(|_| ()).disabled(off).into();
            let rgba = crate::testing::pixels(view, Size::new(200.0, HEIGHT), 1.0);
            let i = (8 * 200 + x) * 4;
            [rgba[i], rgba[i + 1], rgba[i + 2]]
        };
        let (left, right) = (at(12, false), at(188, false));
        assert!(left[0] > 150 && left[2] < 80, "left {left:?}");
        assert!(right[2] > 150 && right[0] < 80, "right {right:?}");
        // Under the thumb's left, half way along: no green fill.
        let middle = at(60, false);
        assert!(middle[1] < 60, "a fill over the track: {middle:?}");
        // Switched off the scale is half of itself, and so is the thumb.
        let off = at(12, true);
        assert!(off[0] < left[0] - 40, "{off:?} for {left:?}");
        assert_ne!(at(100, true), at(100, false));
    }

    /// With a step (`<input type=range step>`), a click lands on the nearest step, and a key or
    /// the wheel moves at least one step — a move finer than the step does not round back.
    #[test]
    fn with_a_step_values_land_on_it() {
        let at = |x: f32| {
            values(&run(
                slider(0.0, Color::WHITE)
                    .step(0.25)
                    .on_change(Msg::Set)
                    .on_release(Msg::Done)
                    .into(),
                ROOM,
                &[press(Point::new(x, Y)), release(Point::new(x, Y))],
            ))
        };
        // The track runs from 7 to 193: 0.4 of it is the step at 0.5, 0.1 the one at 0.
        assert_eq!(at(7.0 + 186.0 * 0.4), [0.5]);
        // The step at 0 is where the slider stands: nothing moves, nothing is said.
        assert_eq!(at(7.0 + 186.0 * 0.1), []);
        assert_eq!(at(7.0 + 186.0 * 0.9), [1.0]);
        // A key's fine move from ¼: a step up or down, not back to ¼.
        assert_eq!(stepped(0.25, 0.26, Some(0.25)), 0.5);
        assert_eq!(stepped(0.25, 0.24, Some(0.25)), 0.0);
        assert_eq!(stepped(0.25, 0.25, Some(0.25)), 0.25);
        // Without a step nothing changes.
        assert_eq!(stepped(0.25, 0.26, None), 0.26);
    }

    #[test]
    fn a_click_sets_the_value_under_the_cursor() {
        let at = |x: f32| {
            values(&run(
                view(0.3),
                ROOM,
                &[press(Point::new(x, Y)), release(Point::new(x, Y))],
            ))
        };
        assert_eq!(at(100.0), [0.5]);
        assert_eq!(at(7.0), [0.0]);
        assert_eq!(at(193.0), [1.0]);
        assert_eq!(at(2.0), [0.0], "past the edge gives the extreme value");
    }

    #[test]
    fn dragging_follows_the_hand_even_off_the_track_and_ends_with_one_release() {
        let got = run(
            view(0.3),
            ROOM,
            &[
                press(Point::new(7.0, Y)),
                moved(Point::new(100.0, 90.0)),
                moved(Point::new(400.0, Y)),
                release(Point::new(400.0, Y)),
            ],
        );
        assert_eq!(values(&got), [0.0, 0.5, 1.0], "{got:?}");
        assert_eq!(got.iter().filter(|m| **m == Msg::Done).count(), 1);
    }

    #[test]
    fn a_double_click_resets_and_a_slider_without_a_handler_is_silent() {
        let at = Point::new(60.0, Y);
        let got = run(
            view(0.2),
            ROOM,
            &[press(at), release(at), press(at), release(at)],
        );
        assert_eq!(values(&got).last(), Some(&1.0), "{got:?}");
        let quiet: Element<'static, Msg> = slider(0.2, Color::WHITE).into();
        assert!(run(quiet, ROOM, &[press(at), release(at)]).is_empty());
    }

    /// A press where the thumb already stands and a double click on a slider at its default change
    /// nothing, so they say nothing: no step in the undo history.
    #[test]
    fn a_press_that_moves_nothing_says_nothing() {
        let middle = Point::new(100.0, Y);
        let got = run(view(0.5), ROOM, &[press(middle), release(middle)]);
        assert_eq!(got, [], "a press on the thumb");
        let got = run(
            view(1.0),
            ROOM,
            &[
                press(middle),
                release(middle),
                press(middle),
                release(middle),
            ],
        );
        // The first press moves it to the middle; the second makes a double click, which takes it
        // back to the default even before the application gives the middle back.
        assert_eq!(values(&got), [0.5, 1.0], "{got:?}");
        let at_default = Point::new(193.0, Y);
        let got = run(
            view(1.0),
            ROOM,
            &[
                press(at_default),
                release(at_default),
                press(at_default),
                release(at_default),
            ],
        );
        assert_eq!(got, [], "a double click at the default");
    }

    /// A slider of several values: a double click and Home say the message of the default and nothing
    /// else, at the default too, for the other values may not be there.
    #[test]
    fn a_taken_over_default_is_said_wherever_the_slider_stands() {
        use iced::advanced::widget::operation::Focusable;
        use iced::keyboard::{self, Key, key::Named};
        #[derive(Debug, Clone, PartialEq)]
        enum Said {
            To(f32),
            Released,
            Default,
        }
        let view = |value: f32| -> Element<'static, Said> {
            slider(value, Color::WHITE)
                .default_value(1.0)
                .on_change(Said::To)
                .on_release(Said::Released)
                .on_default(Said::Default)
                .into()
        };
        let end = Point::new(193.0, Y);
        let twice = [press(end), release(end), press(end), release(end)];
        assert_eq!(run(view(1.0), ROOM, &twice), [Said::Default]);
        let got = run(view(0.2), ROOM, &twice);
        assert_eq!(got, [Said::To(1.0), Said::Released, Said::Default]);

        let home = |pressed: bool| {
            let key = Key::Named(Named::Home);
            let physical_key = keyboard::key::Physical::Code(keyboard::key::Code::Home);
            let (location, modifiers) =
                (keyboard::Location::Standard, keyboard::Modifiers::empty());
            Event::Keyboard(if pressed {
                keyboard::Event::KeyPressed {
                    key: key.clone(),
                    modified_key: key,
                    physical_key,
                    location,
                    modifiers,
                    text: None,
                    repeat: false,
                }
            } else {
                keyboard::Event::KeyReleased {
                    key: key.clone(),
                    modified_key: key,
                    physical_key,
                    location,
                    modifiers,
                }
            })
        };
        let mut keys = Keys::default();
        keys.focus();
        assert_eq!(keys.key(&home(true), 0.2, 1.0), Act::Set(1.0));
        assert!(keys.took_home(&home(true)));
        assert_eq!(keys.key(&home(false), 1.0, 1.0), Act::Pass, "nothing ends");
        let away = Point::new(-5.0, -5.0);
        let focused: Element<'static, Said> = slider(0.2, Color::WHITE)
            .on_change(Said::To)
            .on_release(Said::Released)
            .on_default(Said::Default)
            .focused()
            .into();
        let got = run(focused, ROOM, &[(home(true), away), (home(false), away)]);
        assert_eq!(got, [Said::Default]);
    }

    /// Light: the fill and the shadow around it are there at Glow 100 and gone at Glow 0.
    #[test]
    fn glow_zero_takes_the_light_off_the_fill() {
        use crate::testing::{self as look, Choice};
        let lit = |glow: u16, off: bool| {
            look::update(|choice| {
                *choice = Choice {
                    glow,
                    ..Choice::default()
                }
            });
            let one = slider::<()>(0.5, crate::testing::demo(1));
            let view: Element<'static, ()> =
                iced::widget::container(Element::from(one.on_change(|_| ()).disabled(off)))
                    .width(200.0)
                    .into();
            let pixels = crate::testing::pixels(view, Size::new(200.0, 40.0), 1.0);
            // A pixel above the track (y = 4): halo light there, not the fill.
            let at = ((4 * 200 + 40) * 4) as usize;
            pixels[at..at + 3].to_vec()
        };
        let (dark, on, off) = (lit(0, false), lit(200, false), lit(200, true));
        look::update(|choice| *choice = Choice::default());
        assert_ne!(dark, on, "at Glow 200 there is light above the fill");
        assert_eq!(dark, off, "what is switched off has no light at any Glow");
    }

    /// The neutral fill (`t2`) is visible on the track: at least 3 : 1 in all themes.
    #[test]
    fn the_neutral_fill_stands_out_from_the_track() {
        use crate::testing::Theme as ThemeName;
        use crate::testing::{self as look, Choice};
        for theme in [ThemeName::Dark, ThemeName::Light] {
            look::update(|choice| {
                *choice = Choice {
                    theme,
                    ..Choice::default()
                }
            });
            let track = look::with(|look| look.materials.track);
            let ratio = crate::theme::accent::contrast(look::with(|look| look.materials.t2), track);
            assert!(ratio >= 3.0, "{theme:?}: {ratio}");
        }
        look::update(|choice| *choice = Choice::default());
    }
}
