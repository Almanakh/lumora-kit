//! The kit's text fields, sliders and toggles: take them from here, not as bare
//! `slider(` / `toggler(` / `text_input(` from iced. Each function returns an iced
//! widget with the kit's look by default (`theme::fader`, `theme::field`); shape,
//! states and theme colours come from here. A switch is a part of its own ([`switch`]):
//! it takes a tone, not a style.

use std::ops::RangeInclusive;
use std::rc::Rc;

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::widget::slider::{Status, Style};
use iced::widget::text_editor::{self, TextEditor};
use iced::widget::toggler::{Status as ToggleStatus, Style as ToggleStyle};
use iced::widget::{ProgressBar, Slider, TextInput, Toggler, VerticalSlider};
use iced::{Color, Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse};

use crate::state;
use crate::theme;
use crate::wheel;

/// A switch: on or off, as `<input type="checkbox" role="switch">`; see [`switch`].
pub struct Switch<'a, M> {
    on: bool,
    colour: Lit,
    on_toggle: Option<Box<dyn Fn(bool) -> M + 'a>>,
    status: Option<state::Status>,
}

/// What a switch that is on is filled with.
#[derive(Debug, Clone, Copy)]
enum Lit {
    Tone(state::Tone),
    Own(Color),
}

/// A switch that is `on` or off: 32 × 16, lit when on. Without [`Switch::on_toggle`] it is off
/// limits (`disabled`): it says its value and takes no press.
#[doc(alias("toggle", "toggler"))]
pub fn switch<'a, M>(on: bool) -> Switch<'a, M> {
    Switch {
        on,
        colour: Lit::Tone(state::Tone::Neutral),
        on_toggle: None,
        status: None,
    }
}

impl<'a, M> Switch<'a, M> {
    /// The colour of meaning it lights in when on; `Neutral` (the default) is grey.
    #[must_use]
    pub fn tone(self, tone: state::Tone) -> Self {
        Self {
            colour: Lit::Tone(tone),
            ..self
        }
    }

    /// It lights in `colour` — the colour of the thing it belongs to — instead of a tone; `None` —
    /// the thing has no colour, the tone stays.
    #[must_use]
    pub fn colour(self, colour: impl Into<Option<Color>>) -> Self {
        Self {
            colour: colour.into().map_or(self.colour, Lit::Own),
            ..self
        }
    }

    /// What a press sends: the message made from the new value.
    #[must_use]
    pub fn on_toggle(self, on_toggle: impl Fn(bool) -> M + 'a) -> Self {
        Self {
            on_toggle: Some(Box::new(on_toggle)),
            ..self
        }
    }

    /// Switched off (`disabled`): it says its value and takes no press.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(state::Status::Disabled)
        } else {
            self
        }
    }

    /// Show in state `status` without a mouse (catalogues, reference frames); it has no pressed
    /// look of its own, pressed shows as hover.
    #[must_use]
    pub fn status(self, status: state::Status) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }
}

impl<'a, M: 'a> From<Switch<'a, M>> for Element<'a, M> {
    fn from(part: Switch<'a, M>) -> Self {
        let (colour, shown) = (part.colour, part.status);
        let on_toggle = part
            .on_toggle
            .filter(|_| shown != Some(state::Status::Disabled));
        let live = on_toggle.is_some();
        // Standard switch: 32 × 16.
        Toggler::new(part.on)
            .size(crate::standard::SWITCH.live().height)
            .spacing(crate::standard::SWITCH.live().gap)
            .on_toggle_maybe(on_toggle)
            .style(move |theme, status| {
                let pose = state::Pseudo::of_toggler(status);
                let status = shown.unwrap_or(crate::unfold::settled(pose.status(), live));
                let pose = state::Pseudo::new(status, pose.checked());
                switch_style(theme, pose, colour)
            })
            .into()
    }
}

/// The look of a switch in `pose`, on in `colour`.
fn switch_style(theme: &Theme, pose: state::Pseudo, colour: Lit) -> ToggleStyle {
    let is_toggled = pose.checked();
    let status = match pose.status() {
        state::Status::Rest => ToggleStatus::Active { is_toggled },
        state::Status::Hover | state::Status::Pressed => ToggleStatus::Hovered { is_toggled },
        state::Status::Disabled => ToggleStatus::Disabled { is_toggled },
    };
    match colour {
        Lit::Tone(tone) => crate::scheme::with(|look| tone.colour(look)),
        Lit::Own(colour) => Some(colour),
    }
    .map_or_else(
        || theme::switch(theme, status),
        |colour| theme::switch_in(theme, status, colour),
    )
}

/// A slider value the wheel can move: a number, whole or not.
pub trait WheelValue: Copy + Into<f64> + PartialOrd {
    /// Whether the value is a whole number (a wheel step is then at least 1).
    const WHOLE: bool;
    /// Makes the value from an `f64`; whole types are rounded and clamped.
    fn from_f64(value: f64) -> Self;
}

macro_rules! ribbon_values {
    ($($t:ty),*) => {$(
        impl WheelValue for $t {
            const WHOLE: bool = true;
            fn from_f64(value: f64) -> Self {
                value.round().clamp(<$t>::MIN as f64, <$t>::MAX as f64) as $t
            }
        }
    )*};
}
ribbon_values!(u8, u16, u32, i16, i32);

impl WheelValue for f32 {
    const WHOLE: bool = false;
    fn from_f64(value: f64) -> Self {
        value as f32
    }
}

type StyleOf<'a> = Box<dyn Fn(&Theme, Status) -> Style + 'a>;

/// The kit's slider: the iced slider with the kit's look, plus its own wheel handling
/// ([`crate::wheel`]). The wheel makes a step, Alt a fine step; each wheel step sends `on_change`
/// and `on_release`, like a released mouse: one undo step. Shift and Ctrl with the wheel are not
/// taken and go up to the parent; the inner iced slider never sees the wheel: its Ctrl + wheel
/// moved the thumb without `on_release`, so the screen and the stored value could differ.
pub struct KitSlider<'a, T, M> {
    range: RangeInclusive<T>,
    value: T,
    on_change: Rc<dyn Fn(T) -> M + 'a>,
    on_release: Option<M>,
    step: Option<T>,
    wheel_step: Option<f64>,
    width: Option<Length>,
    height: Option<Length>,
    style: Option<StyleOf<'a>>,
    vertical: bool,
    /// Without a change to send: drawn quiet, takes no mouse and no wheel.
    disabled: bool,
}

impl<'a, T, M> KitSlider<'a, T, M> {
    /// Step of the value while dragging.
    #[must_use]
    pub fn step(mut self, step: impl Into<T>) -> Self {
        self.step = Some(step.into());
        self
    }

    /// Wheel step, when it differs from the drag step (`step`).
    #[must_use]
    pub fn wheel_step(mut self, step: f64) -> Self {
        self.wheel_step = Some(step);
        self
    }

    /// The message for the end of a change (mouse released or a wheel step).
    #[must_use]
    pub fn on_release(mut self, message: M) -> Self {
        self.on_release = Some(message);
        self
    }

    /// Width of the slider.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Overrides the kit's default look.
    #[must_use]
    pub fn style(mut self, style: impl Fn(&Theme, Status) -> Style + 'a) -> Self {
        self.style = Some(Box::new(style));
        self
    }

    /// Switched off (`disabled`): drawn by the one state formula, it
    /// takes neither the mouse nor the wheel, as a knob without a change to send.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A horizontal slider.
#[doc(alias = "range")]
pub fn slider<'a, T, M>(
    range: RangeInclusive<T>,
    value: T,
    on_change: impl Fn(T) -> M + 'a,
) -> KitSlider<'a, T, M> {
    KitSlider {
        range,
        value,
        on_change: Rc::new(on_change),
        on_release: None,
        step: None,
        wheel_step: None,
        width: None,
        height: None,
        style: None,
        vertical: false,
        disabled: false,
    }
}

/// The new value after `steps` wheel steps (`fine` is Alt, a tenth of a step; at least one for
/// whole numbers), kept within `range`.
fn wheeled<T: WheelValue>(
    value: T,
    range: &RangeInclusive<T>,
    step: f64,
    steps: i32,
    fine: bool,
) -> T {
    let mut by = if fine { step / 10.0 } else { step };
    if T::WHOLE {
        by = by.round().max(1.0);
    }
    let (low, high) = ((*range.start()).into(), (*range.end()).into());
    let next = (value.into() + by * f64::from(steps)).clamp(low.min(high), high.max(low));
    T::from_f64(next)
}

impl<'a, T, M> From<KitSlider<'a, T, M>> for Element<'a, M>
where
    T: WheelValue + From<u8> + 'a,
    M: Clone + 'a,
    Slider<'a, T, M>: Into<Element<'a, M>>,
    VerticalSlider<'a, T, M>: Into<Element<'a, M>>,
{
    fn from(kit: KitSlider<'a, T, M>) -> Self {
        let change = Rc::clone(&kit.on_change);
        let on_change = move |value: T| change(value);
        let inner: Element<'a, M> = if kit.vertical {
            let mut raw = VerticalSlider::new(kit.range.clone(), kit.value, on_change);
            if let Some(step) = kit.step {
                raw = raw.step(step);
            }
            if let Some(release) = kit.on_release.clone() {
                raw = raw.on_release(release);
            }
            if let Some(Length::Fixed(width)) = kit.width {
                raw = raw.width(width);
            }
            if let Some(height) = kit.height {
                raw = raw.height(height);
            }
            raw = match kit.style {
                Some(style) => raw.style(move |theme, status| style(theme, status)),
                None => raw.style(theme::fader_slider),
            };
            raw.into()
        } else {
            let mut raw = Slider::new(kit.range.clone(), kit.value, on_change);
            if let Some(step) = kit.step {
                raw = raw.step(step);
            }
            if let Some(release) = kit.on_release.clone() {
                raw = raw.on_release(release);
            }
            if let Some(width) = kit.width {
                raw = raw.width(width);
            }
            raw = match kit.style {
                _ if kit.disabled => raw.style(|theme, _| theme::fader_disabled(theme)),
                Some(style) => raw.style(move |theme, status| style(theme, status)),
                None => raw.style(theme::fader),
            };
            raw.into()
        };
        let step = kit.wheel_step.or(kit.step.map(Into::into)).unwrap_or(1.0);
        let (range, value, change, release) = (kit.range, kit.value, kit.on_change, kit.on_release);
        ValueWheel {
            inert: kit.disabled,
            content: inner,
            on_wheel: Box::new(move |steps, fine| {
                let next = wheeled(value, &range, step, steps, fine);
                if next == value {
                    return Vec::new();
                }
                let mut out = vec![change(next)];
                out.extend(release.clone());
                out
            }),
        }
        .into()
    }
}

/// A wrapper for a value: the wheel over it steps the value ([`crate::wheel`]); everything else
/// goes to the content as is.
pub struct ValueWheel<'a, M> {
    /// A disabled slider: no event reaches it, the wheel is not taken.
    inert: bool,
    content: Element<'a, M>,
    on_wheel: Box<dyn Fn(i32, bool) -> Vec<M> + 'a>,
}

#[derive(Default)]
struct WheelState {
    wheel: wheel::Wheel,
    modifiers: iced::keyboard::Modifiers,
}

impl<M> Widget<M, Theme, Renderer> for ValueWheel<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<WheelState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(WheelState::default())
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
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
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
            .operate(&mut tree.children[0], layout, renderer, operation);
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
        if self.inert {
            return;
        }
        let state = tree.state.downcast_mut::<WheelState>();
        match event {
            Event::Keyboard(iced::keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                if !cursor.is_over(layout.bounds()) {
                    state.wheel.reset();
                    return;
                }
                // Shift, Ctrl and the latch mean the wheel is not ours: not for the iced slider, not for the value; it goes up.
                let Some(fine) = wheel::value_step(state.modifiers) else {
                    return;
                };
                if wheel::latched() {
                    return;
                }
                let steps = state.wheel.take(wheel::lines(*delta));
                for message in (self.on_wheel)(steps, fine) {
                    shell.publish(message);
                }
                shell.capture_event();
                return;
            }
            _ => {}
        }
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
        if self.inert {
            return mouse::Interaction::default();
        }
        self.content.as_widget().mouse_interaction(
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
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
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
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, M: 'a> From<ValueWheel<'a, M>> for Element<'a, M> {
    fn from(wheel: ValueWheel<'a, M>) -> Self {
        Element::new(wheel)
    }
}

/// A single-line text field.
#[doc(alias = "input")]
pub fn text_input<'a, M: Clone + 'a>(placeholder: &str, value: &str) -> TextInput<'a, M> {
    TextInput::new(placeholder, value).style(theme::field)
}

/// A multi-line text field.
#[doc(alias = "textarea")]
pub fn text_editor<'a, M: 'a>(
    content: &'a text_editor::Content,
) -> TextEditor<'a, iced::advanced::text::highlighter::PlainText, M> {
    TextEditor::new(content).style(editor_style)
}

/// Look of the multi-line field, the same as the single-line one ([`theme::field`]): same
/// background, border, colours and states.
fn editor_style(theme: &iced::Theme, status: text_editor::Status) -> text_editor::Style {
    use iced::widget::text_input::Status as Input;
    let input = match status {
        text_editor::Status::Active => Input::Active,
        text_editor::Status::Hovered => Input::Hovered,
        text_editor::Status::Focused { is_hovered } => Input::Focused { is_hovered },
        text_editor::Status::Disabled => Input::Disabled,
    };
    let field = theme::field(theme, input);
    text_editor::Style {
        background: field.background,
        border: field.border,
        placeholder: field.placeholder,
        value: field.value,
        selection: field.selection,
    }
}

/// A progress bar.
#[doc(alias = "progress")]
pub fn progress_bar<'a>(range: RangeInclusive<f32>, value: f32) -> ProgressBar<'a> {
    ProgressBar::new(range, value).style(progress_style)
}

/// A progress bar with a fill of colour `fill` (for example the colour of the item being
/// processed); the track is the same as in [`progress_bar`].
pub fn progress_bar_in<'a>(
    range: RangeInclusive<f32>,
    value: f32,
    fill: iced::Color,
) -> ProgressBar<'a> {
    ProgressBar::new(range, value).style(move |theme| iced::widget::progress_bar::Style {
        bar: iced::Background::Color(fill),
        ..progress_style(theme)
    })
}

/// Look of the progress bar: track and fill in the kit's neutral bar colours (`Look::bar`),
/// not blue: blue is for selection and focus.
fn progress_style(_theme: &iced::Theme) -> iced::widget::progress_bar::Style {
    let (track, fill) = crate::scheme::with(|look| (look.bar.track, look.bar.rest));
    iced::widget::progress_bar::Style {
        background: iced::Background::Color(track),
        bar: iced::Background::Color(fill),
        border: iced::Border {
            radius: crate::standard::LIST_ROW.live_r().into(),
            ..iced::Border::default()
        },
    }
}

/// A button that looks like a text field: it opens something to type into, such as a search
/// window. Size and action are the caller's.
pub fn field_opener<'a, M: 'a>(
    content: impl Into<iced::Element<'a, M>>,
) -> iced::widget::Button<'a, M> {
    iced::widget::button(content).style(crate::theme::field_button)
}

#[cfg(test)]
mod wheel_tests {
    use iced::keyboard::{self, Modifiers};
    use iced::{Element, Event, Point, Size};

    use crate::testing::touch::{self, Step};

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Msg {
        Change(f32),
        Released,
    }

    const ROOM: Size = Size::new(200.0, 40.0);
    const OVER: Point = Point::new(100.0, 8.0);

    fn keys(modifiers: Modifiers) -> Step {
        (
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)),
            OVER,
        )
    }

    fn kit(value: f32) -> Element<'static, Msg> {
        crate::parts::controls::slider(0.0..=1.0, value, Msg::Change)
            .step(0.1_f32)
            .on_release(Msg::Released)
            .into()
    }

    /// Reverse check: the iced slider itself moves on Ctrl + wheel and sends only
    /// `on_change`; without `on_release` the command is never run, so the screen and the stored
    /// value differ. The kit's slider does not take Ctrl + wheel at all, so there is no mismatch.
    #[test]
    fn ctrl_wheel_no_longer_moves_a_slider_without_a_command() {
        let raw: Element<'static, Msg> = iced::widget::Slider::new(0.0..=1.0, 0.5, Msg::Change)
            .step(0.1_f32)
            .on_release(Msg::Released)
            .into();
        let ctrl = [keys(Modifiers::CTRL), touch::wheel(OVER, 1.0)];
        let messages = touch::run(raw, ROOM, &ctrl);
        assert!(
            messages.iter().any(|m| matches!(m, Msg::Change(_)))
                && !messages.contains(&Msg::Released),
            "this is how it was: {messages:?}"
        );
        crate::wheel::unlatch();
        assert_eq!(touch::run(kit(0.5), ROOM, &ctrl), Vec::<Msg>::new());
        let shift = [keys(Modifiers::SHIFT), touch::wheel(OVER, 1.0)];
        assert_eq!(touch::run(kit(0.5), ROOM, &shift), Vec::<Msg>::new());
    }

    /// The wheel makes a step and sends "released" at once (one undo step); Alt is a tenth of a step;
    /// touchpad fractions add up; past the end nothing happens.
    #[test]
    fn the_wheel_steps_the_value_and_releases_it() {
        crate::wheel::unlatch();
        let near = |messages: Vec<Msg>, want: f32| match messages.as_slice() {
            [Msg::Change(got), Msg::Released] => (got - want).abs() < 1e-4,
            _ => false,
        };
        assert!(near(
            touch::run(kit(0.5), ROOM, &[touch::wheel(OVER, 1.0)]),
            0.6
        ));
        let alt = [keys(Modifiers::ALT), touch::wheel(OVER, -1.0)];
        assert!(near(touch::run(kit(0.5), ROOM, &alt), 0.49));
        let half = (
            Event::Mouse(iced::mouse::Event::WheelScrolled {
                delta: iced::mouse::ScrollDelta::Pixels { x: 0.0, y: 20.0 },
            }),
            OVER,
        );
        assert!(near(touch::run(kit(0.5), ROOM, &[half.clone(), half]), 0.6));
        assert_eq!(
            touch::run(kit(1.0), ROOM, &[touch::wheel(OVER, 1.0)]),
            Vec::<Msg>::new(),
            "at the end, no step"
        );
    }

    /// A disabled slider sends nothing: neither the wheel nor a press on its rail; its
    /// look is quieter than the rest look.
    #[test]
    fn a_disabled_slider_takes_neither_the_wheel_nor_the_mouse() {
        crate::wheel::unlatch();
        let off = || -> Element<'static, Msg> {
            crate::parts::controls::slider(0.0..=1.0, 0.5_f32, Msg::Change)
                .step(0.1_f32)
                .on_release(Msg::Released)
                .disabled(true)
                .into()
        };
        assert_eq!(
            touch::run(off(), ROOM, &[touch::wheel(OVER, 1.0)]),
            Vec::<Msg>::new()
        );
        let press = [
            (
                Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
                Point::new(40.0, 8.0),
            ),
            (
                Event::Mouse(iced::mouse::Event::ButtonReleased(
                    iced::mouse::Button::Left,
                )),
                Point::new(40.0, 8.0),
            ),
        ];
        assert_eq!(touch::run(off(), ROOM, &press), Vec::<Msg>::new());
        // The same press moves a live one: the check is not empty by itself.
        assert!(!touch::run(kit(0.5), ROOM, &press).is_empty());
        let theme = iced::Theme::Dark;
        let rest = crate::theme::fader(&theme, iced::widget::slider::Status::Active);
        let quiet = crate::theme::fader_disabled(&theme);
        assert_ne!(rest.handle.background, quiet.handle.background);
    }

    /// Latch: the wheel was just scrolling the view, so the slider does not take it; after 0.5 s it does.
    #[test]
    fn a_wheel_that_scrolled_the_view_is_not_taken_for_half_a_second() {
        crate::motion::freeze_now();
        crate::wheel::latch_on();
        crate::wheel::view_wheeled();
        let wheel = [touch::wheel(OVER, 1.0)];
        assert_eq!(touch::run(kit(0.5), ROOM, &wheel), Vec::<Msg>::new());
        crate::motion::advance(crate::wheel::LATCH);
        assert_eq!(touch::run(kit(0.5), ROOM, &wheel).len(), 2);
        crate::wheel::unlatch();
    }
}

#[cfg(test)]
mod tests {
    use iced::widget::{text_input, toggler};

    use crate::theme;

    /// A tone fills a switch that is on and nothing else: off, and with no tone, it is the plain
    /// one; the look of every state comes with the part, not from the caller.
    #[test]
    fn a_tone_shows_on_a_switch_that_is_on_only() {
        use super::{Lit, switch_style};
        use crate::state::{Pseudo, Status, Tone};
        let theme = iced::Theme::Dark;
        let look =
            |tone: Tone, status, on| switch_style(&theme, Pseudo::new(status, on), Lit::Tone(tone));
        for status in Status::ALL {
            let off = look(Tone::Accent, status, false);
            assert_eq!(off, look(Tone::Neutral, status, false), "{status:?}: off");
            let on = look(Tone::Accent, status, true);
            assert_ne!(
                on.background,
                look(Tone::Neutral, status, true).background,
                "{status:?}: on"
            );
        }
        let on = |status| look(Tone::Accent, status, true).background;
        assert_ne!(on(Status::Rest), on(Status::Hover));
        assert_ne!(on(Status::Rest), on(Status::Disabled));
        assert_eq!(on(Status::Hover), on(Status::Pressed), "no look of its own");
    }

    /// Disabled things must not look alive: the switch is twice as pale, a field
    /// with a value is no brighter than the placeholder, and under the mouse the field
    /// border is brighter than at rest.
    #[test]
    fn disabled_controls_differ_from_rest_and_hover_brightens_the_field() {
        let theme = iced::Theme::Dark;
        for on in [false, true] {
            let rest = theme::switch(&theme, toggler::Status::Active { is_toggled: on });
            let off = theme::switch(&theme, toggler::Status::Disabled { is_toggled: on });
            assert_ne!(rest.background, off.background, "switch {on}: track");
            assert_ne!(rest.foreground, off.foreground, "switch {on}: thumb");
        }
        let rest = theme::field(&theme, text_input::Status::Active);
        let off = theme::field(&theme, text_input::Status::Disabled);
        let hover = theme::field(&theme, text_input::Status::Hovered);
        assert_ne!(rest.value, off.value, "value");
        assert_eq!(off.value, theme::text_faint());
        assert_eq!(rest.border.width, 0.0, "a field has no border");
        assert_eq!(rest.background, off.background, "only its words fade");
        assert_ne!(rest.background, hover.background, "hover is a layer");
    }
}
