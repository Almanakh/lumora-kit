//! A square icon button, a "key".
//!
//! At rest it shows only its icon, with no background; under the cursor a light
//! plate appears. A switched-on (`checked`) key is flat: its [`Tone`] at
//! `state::ON_SHARE` over the tray and the icon in the tone, no light at any Glow. Only a key that
//! shows something live ([`Key::glows`]: a capture in progress, a lit pad) glows from inside (the
//! lamp of `kit::light`). A key that is off shows its tone in the icon only; a key without an action is
//! faded. On press a light circle spreads from the
//! point of the click and fades out in 0.38 s. "Reduce motion"
//! (`kit::motion::enabled`) turns the circle off, so the look just changes at once.
//!
//! The key is its own iced widget: it draws the plate, the icon and the circle
//! itself, and the light of a switched-on key is a nested lamp. That way it looks
//! the same in wgpu and in tiny-skia, and colours, radii and timing come only
//! from `Look` and `kit::motion`.

use std::borrow::Cow;
use std::f32::consts::FRAC_PI_4;

use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::widget::canvas::Frame;
use iced::widget::container;
use iced::{
    Color, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse, touch,
    window,
};

use crate::icon::{self as icons, Icon};
use crate::light::{Kind, LampPaint, disc_in};
use crate::meaning::{self, Meaning, Role};
use crate::ripple::{Ripple, Still};
use crate::state::{self, Spot, Status, Tone};
use crate::style::{Case, Part, State as Pseudo};
use crate::transition::{Between, Fade};
use crate::{motion, scheme as look};

/// Side of the button: the standard height of a control in a row.
pub const SIDE: f32 = crate::standard::ROW_CONTROL;
/// Size of the icon inside the button.
const ICON: f32 = 16.0;
/// The press circle grows from 0 to 2.6 button diameters.
const SPREAD: f32 = 2.6;
/// The frozen circle of still "pressed" frames: 1.25 diameters.
const HELD_SPREAD: f32 = 1.25;

/// How much longer the lines of the cross are than those of the plus: the half of a line is 3.5·√2 of
/// the icon's grid against 4.5.
const CROSS: f32 = 0.1;

/// The key button; built by chaining and turned into an element with `into()`.
pub struct Key<'a, M> {
    glyph: Icon,
    checked: bool,
    tone: Tone,
    status: Option<Status>,
    on_press: Option<M>,
    tip: Option<&'a str>,
    id: Option<&'static str>,
    /// Where the press circle of a shown press stands ([`Key::pressed_at`]).
    circle: Option<Point>,
    /// Where the tooltip appears; below the button by default.
    tip_side: crate::tip::Side,
    /// Face of a menu: looks alive (plate under the mouse) but does not take the
    /// click, the menu around it does.
    face: bool,
    /// A smaller side (for tight rows): `None` means the usual `SIDE`.
    side: Option<f32>,
    /// Narrower than it is high ([`arrow`]).
    width: Option<f32>,
    /// Focused from the first frame, for showing the focused look.
    focused: bool,
    /// Its name for tests and MCP where it has no tip: the tip names it otherwise.
    name: Option<Cow<'a, str>>,
    /// On, it glows (the lamp of its tone) instead of the flat fill.
    glows: bool,
    /// Its icon is the plus that turns into a cross ([`Key::turning`]).
    turns: bool,
}

/// A button with the icon `glyph`.
#[doc(alias("button", "icon_button", "toggle"))]
pub fn key<'a, M>(glyph: impl Into<Icon>) -> Key<'a, M> {
    Key {
        glyph: glyph.into(),
        checked: false,
        tone: Tone::Neutral,
        status: None,
        on_press: None,
        tip: None,
        id: None,
        circle: None,
        tip_side: crate::tip::Side::Below,
        name: None,
        face: false,
        side: None,
        width: None,
        focused: false,
        glows: false,
        turns: false,
    }
}

/// A narrow key with an arrow down, for the right of a key that does one thing of several: the key
/// does it again, the arrow opens the list to choose from (a split button). It is the face of a
/// menu and takes no press of its own: `menu::dropdown(key::arrow().name("Styles"), entries)`.
#[doc(alias("split_button", "caret"))]
pub fn arrow<'a, M>() -> Key<'a, M> {
    Key {
        width: Some(super::chevron::CELL),
        face: true,
        ..key(Icon::CHEVRON_DOWN)
    }
}

impl<'a, M> Key<'a, M> {
    /// Switched on (`:checked`): flat, the tone at `state::ON_SHARE` and the icon in the tone.
    #[must_use]
    pub fn checked(self, checked: bool) -> Self {
        Self { checked, ..self }
    }

    /// A key that is on because something is live now — a capture in progress, a lit pad: it
    /// glows in the light of its tone instead of the flat fill. Light is for what is live only.
    #[must_use]
    pub fn glows(self, glows: bool) -> Self {
        Self { glows, ..self }
    }

    /// The plus of a list under it: `open`, it is a cross, and in the head of a
    /// [`fold`](crate::parts::fold::under) it turns from one into the other while the list opens.
    #[must_use]
    pub fn turning(self, open: bool) -> Self {
        Self {
            glyph: if open { Icon::CLOSE } else { Icon::ADD },
            turns: true,
            ..self
        }
    }

    /// The colour of meaning ([`Tone`]): the light of the key when it is on, its icon when off.
    #[must_use]
    pub fn tone(self, tone: Tone) -> Self {
        Self { tone, ..self }
    }

    /// Show in state `status` without a mouse (catalogues, reference frames): hover draws the
    /// plate, pressed adds the frozen press circle in the middle, disabled fades the key as if it
    /// had no action.
    #[must_use]
    pub fn status(self, status: Status) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }

    /// The message sent when the button is pressed.
    #[must_use]
    pub fn on_press(self, message: M) -> Self {
        Self {
            on_press: Some(message),
            ..self
        }
    }

    /// The press message, if any; without one the button is faded and cannot be pressed.
    #[must_use]
    pub fn on_press_maybe(self, message: Option<M>) -> Self {
        Self {
            on_press: message,
            ..self
        }
    }

    #[must_use]
    /// Its name for when it has no tip; a tip names the key by itself.
    #[allow(dead_code, reason = "the name guard gives names to keys without a tip")]
    pub fn name(self, name: impl Into<Cow<'a, str>>) -> Self {
        Self {
            name: Some(name.into()),
            ..self
        }
    }

    /// The button's words, shown as a tooltip on hover (there is no text on the button).
    pub fn tip(self, tip: &'a str) -> Self {
        Self {
            tip: Some(tip),
            ..self
        }
    }

    /// Tooltip to the left of the button, for keys of a row at the right edge.
    #[must_use]
    pub fn tip_left(self) -> Self {
        Self {
            tip_side: crate::tip::Side::Left,
            ..self
        }
    }

    /// Size, like `size` on the web: the small one is for rows lower than 30 px.
    /// The side comes from the table ([`crate::form::Size::key_side`]), not from a number.
    #[must_use]
    pub fn size(self, size: crate::form::Size) -> Self {
        Self {
            side: Some(size.key_side()),
            ..self
        }
    }

    /// Side as a raw number, only for negative tests that draw a broken size outside the table.
    #[cfg(any(test, feature = "testing"))]
    #[doc(hidden)] // Lumora's tests; no semver promise.
    #[must_use]
    pub fn side_px_for_test(self, side: f32) -> Self {
        Self {
            side: Some(side),
            ..self
        }
    }

    /// Id of the button: window tests find it by it, and the window focuses it by it
    /// (`operation::focus`), as a button's `id` in HTML.
    #[must_use]
    pub fn id(self, id: &'static str) -> Self {
        Self {
            id: Some(id),
            ..self
        }
    }

    /// Face of a dropdown menu: the button looks pressable, but it gives the
    /// click to the menu around it (`menu::dropdown`) and sends nothing itself.
    #[must_use]
    pub fn face(self) -> Self {
        Self { face: true, ..self }
    }

    /// Switched off (`disabled`): it keeps its look at half strength and takes no press, as one without an
    /// action.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(Status::Disabled)
        } else {
            self
        }
    }

    /// Show held down with the press circle from `at` (from the top left corner) instead of the
    /// middle (reference frames).
    #[must_use]
    pub fn pressed_at(self, at: Point) -> Self {
        Self {
            status: Some(Status::Pressed),
            circle: Some(at),
            ..self
        }
    }

    /// Show with keyboard focus without Tab (catalogues, reference frames): a button with an
    /// action starts focused; one without an action has no focus.
    #[must_use]
    pub fn focused(self) -> Self {
        Self {
            focused: true,
            ..self
        }
    }
}

/// What the inspector says about an icon button of side `side`.
#[cfg(feature = "inspect")]
fn inspected(side: f32, radius: f32, lit: bool) -> crate::inspect::Spec {
    use crate::inspect::Spec;
    Spec {
        part: "key",
        size: {
            use crate::form::Size;
            [(Size::Sm, "sm"), (Size::Md, "md"), (Size::Lg, "lg")]
                .into_iter()
                .find_map(|(size, name)| (size.key_side() == side).then_some(name))
        },
        measure: (side == SIDE).then_some("ICON_KEY"),
        radius: Some(radius),
        colours: if lit {
            &[("fill", "on")]
        } else {
            &[("fill on hover", "hover")]
        },
        ..Spec::default()
    }
}

impl<'a, M: Clone + 'a> From<Key<'a, M>> for Element<'a, M> {
    fn from(key: Key<'a, M>) -> Self {
        let (side, radius, signal) = look::with(|look| {
            (
                key.side.unwrap_or(SIDE),
                look.shape.key,
                key.tone.colour(look),
            )
        });
        // The light of a lit key: the material's own, green for `Live` (its own fill), the signal
        // colour of the other tones, which the icon takes as well.
        let kind = match (key.tone, signal) {
            (Tone::Live, _) => Kind::Playing,
            (_, Some(_)) => Kind::Signal,
            (_, None) => Kind::On,
        };
        let mut lamp = LampPaint::key(kind, key.glyph).radius(radius);
        lamp.size = Size::new(key.width.unwrap_or(side), side);
        if let (Kind::Signal, Some(signal)) = (kind, signal) {
            lamp.colour = signal;
            lamp = lamp.ink(signal);
        }
        let disabled = key.status == Some(Status::Disabled);
        let on_press = if disabled { None } else { key.on_press };
        // The face of a menu that cannot be opened is as pale as a key that cannot be pressed.
        let face = key.face && !disabled;
        let meaning = {
            let name = (key.name.as_deref().or(key.tip)).map_or("", meaning::name_of_tip);
            let meaning = Meaning::new(Role::Button, name).disabled(on_press.is_none() && !face);
            if key.checked {
                meaning.pressed(true)
            } else {
                meaning
            }
        };
        #[cfg(feature = "inspect")]
        let spec = inspected(side, radius, key.checked);
        // The regular key takes its side from the table as it is now.
        let side = if side == SIDE {
            crate::standard::ICON_KEY.live().height
        } else {
            side
        };
        let width = key.width.unwrap_or(side);
        let still = key
            .status
            .map(|status| Still::of(status, key.circle, Size::new(width, side)));
        let raw: Element<'a, M> = Element::new(Raw {
            glyph: key.glyph,
            checked: key.checked,
            tone: key.tone,
            on_press,
            still,
            face,
            side,
            width,
            radius,
            lamp: lamp.into(),
            focused: key.focused,
            glows: key.glows,
            turns: key.turns,
            focus_id: key.id.map(iced::widget::Id::new),
        });
        let raw = meaning::meant(raw, meaning);
        #[cfg(feature = "inspect")]
        let raw = crate::inspect::described(raw, spec);
        let raw = match key.id {
            Some(id) => container(raw).id(id).into(),
            None => raw,
        };
        match key.tip {
            // Right edge on the button, below it; keys at the end of a row put it on the left.
            Some(tip) => crate::tip::tip(raw, crate::tip::words(tip), key.tip_side),
            None => raw,
        }
    }
}

#[derive(Default)]
struct State {
    pressed: bool,
    /// What it was when it was pressed, its icon and whether it was on. The press itself can change
    /// that: the cross of an open list is outside the list, so pressing it closes the list
    /// ([`crate::layer::outside`]) and the cross is a plus again before the button is let go.
    was: Option<(Icon, bool)>,
    /// Hover plate on the last drawn frame: if it changed, a new frame is needed
    /// (the iced button does the same).
    hovered: bool,
    ripple: Option<Ripple>,
    /// Keyboard focus: Tab / Shift + Tab walk the parts of the kit, Enter presses,
    /// Esc and a click elsewhere drop the focus. The ring is `kit::chosen::paint_focus_ring`.
    focused: bool,
    /// The status the colours are on their way from (`transition-colors`).
    fade: Fade,
    /// The icon as it was drawn last.
    icon: icons::Kept,
}

impl iced::advanced::widget::operation::Focusable for State {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

struct Raw<'a, M> {
    glyph: Icon,
    checked: bool,
    tone: Tone,
    on_press: Option<M>,
    /// A state shown without a mouse; `None` — the key follows it.
    still: Option<Still>,
    face: bool,
    side: f32,
    width: f32,
    radius: f32,
    /// Lamp of a switched-on button that glows; not drawn otherwise.
    lamp: Element<'a, M>,
    focused: bool,
    glows: bool,
    /// Its icon turns with the body of the fold it is in the head of.
    turns: bool,
    /// The id the window focuses it by (`operation::focus`), from [`Key::id`].
    focus_id: Option<iced::widget::Id>,
}

impl<M: Clone> Widget<M, Theme, Renderer> for Raw<'_, M> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.width), Length::Fixed(self.side))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            focused: self.focused && self.on_press.is_some(),
            ..State::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.lamp)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.lamp));
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(Size::new(self.width, self.side))
    }

    /// Tab focus order: only buttons with an action are in it; a disabled button and a
    /// menu face do not take focus (Enter would do nothing on them).
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn iced::advanced::widget::Operation,
    ) {
        if self.on_press.is_some() && !self.face {
            let state = tree.state.downcast_mut::<State>();
            operation.focusable(self.focus_id.as_ref(), layout.bounds(), state);
        }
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
        let over = cursor.is_over(bounds);
        // The colours start to change when the mouse arrives or leaves (`transition-colors`).
        if self.still.is_none() {
            let enabled = self.on_press.is_some() || self.face;
            state.fade.observe(Status::of(enabled, over, false));
        }
        // Keyboard focus: Enter presses the button, Esc drops the focus, and so does a click elsewhere.
        // Space is not taken (apps often use it for play/pause); Ctrl + ... and the rest pass through.
        if state.focused {
            match event {
                Event::Keyboard(iced::keyboard::Event::KeyPressed { key, .. }) => {
                    use iced::keyboard::{Key, key::Named};
                    match key {
                        Key::Named(Named::Enter) => {
                            if let Some(message) = self.on_press.clone() {
                                shell.publish(message);
                            }
                            shell.capture_event();
                            return;
                        }
                        Key::Named(Named::Escape) => {
                            state.focused = false;
                            shell.request_redraw();
                            shell.capture_event();
                            return;
                        }
                        _ => {}
                    }
                }
                Event::Mouse(mouse::Event::ButtonPressed(_)) if !over => {
                    state.focused = false;
                    shell.request_redraw();
                }
                _ => {}
            }
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if self.on_press.is_some() && over =>
            {
                state.pressed = true;
                state.was = Some((self.glyph, self.checked));
                shell.request_redraw();
                if motion::enabled() {
                    let at = cursor
                        .position_in(bounds)
                        .unwrap_or_else(|| Point::new(self.width / 2.0, self.side / 2.0));
                    state.ripple = Some(Ripple::new(at));
                    shell.request_redraw();
                }
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
                if state.pressed =>
            {
                state.pressed = false;
                shell.request_redraw();
                // A lost finger (the system took the touch) is a cancelled press, not a click.
                let lost = matches!(event, Event::Touch(touch::Event::FingerLost { .. }));
                // Nor is letting go of another button than the one that was pressed.
                let same = state.was.take() == Some((self.glyph, self.checked));
                if over
                    && !lost
                    && same
                    && let Some(message) = self.on_press.clone()
                {
                    shell.publish(message);
                }
                shell.capture_event();
            }
            Event::Window(window::Event::RedrawRequested(_)) => {
                state.hovered = over;
                if state.fade.running() {
                    shell.request_redraw();
                }
                // The circle is running, so another frame is needed; once it ends, remove it.
                if let Some(ripple) = &state.ripple {
                    if ripple.running() && motion::enabled() {
                        shell.request_redraw();
                    } else {
                        state.ripple = None;
                    }
                }
            }
            _ => {
                if state.hovered != over {
                    shell.request_redraw();
                }
            }
        }
    }

    /// Focus ring as a layer above the window when the button is fully visible
    /// (`chosen::focus_ring_layer`), so a tight row does not clip it.
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        _renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, M, Theme, Renderer>> {
        if !tree.state.downcast_ref::<State>().focused {
            return None;
        }
        let bounds = layout.bounds();
        crate::chosen::focus_ring_layer(
            Rectangle::new(bounds.position() + translation, bounds.size()),
            viewport,
            self.radius,
        )
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if (self.on_press.is_some() || self.face) && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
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
        // Cut by a clipping parent like the rest of its row (`finish::within`).
        crate::finish::within(renderer, layout.bounds(), viewport, |renderer| {
            self.paint(tree, renderer, theme, style, layout, cursor, viewport);
        });
    }
}

impl<M: Clone> Raw<'_, M> {
    #[allow(clippy::too_many_arguments, reason = "the arguments of `Widget::draw`")]
    fn paint(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        // Edges on whole screen pixels: no blurred strip at 125 % scale.
        let bounds = crate::standard::snap_rect(layout.bounds());
        let enabled = self.on_press.is_some() || self.face;
        let hovered = match self.still {
            Some(still) => still.hover,
            None => enabled && cursor.is_over(bounds),
        };
        let case = self.case();
        // A press is the hover and the circle, unless the table gives it a look of its own.
        let held = state.pressed || self.still.is_some_and(|still| still.circle.is_some());
        let pressed = hovered && held && case.press_shows(self.checked);
        let status = Status::of(enabled, hovered, pressed);
        let between = if self.still.is_some() {
            Between::still(status)
        } else {
            state.fade.observe(status)
        };
        // Off a dark desk what goes on now is a solid plate with a sign, not a light.
        let lit = self.checked && self.glows && !self.has_plate();
        if lit {
            // A key that glows is drawn entirely by the lamp: inner light, halo,
            // top edge and a glowing icon.
            self.lamp.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
            );
        } else {
            look::with(|look| {
                // Fill, layers and border of the state are the `key` row of the style table. The key
                // lies in a tray: the step under the mouse is quiet, and the icon is fitted to the
                // tray, the step and the press circle.
                case.between(look, between, self.checked).paint(
                    renderer,
                    look,
                    bounds,
                    self.radius.into(),
                );
                let ink = between.colour(|s| case.icon(look, Pseudo::of(s, self.checked)));
                // The circle lies under the icon: the icon and the plate show
                // through it.
                self.draw_ripple(state, renderer, bounds);
                let _canvas = crate::standard::canvas_at(bounds);
                let place = Rectangle::new(
                    Point::new((self.width - ICON) / 2.0, (self.side - ICON) / 2.0),
                    Size::new(ICON, ICON),
                );
                let icon = match crate::unfold::turn()
                    .filter(|turn| self.turns && (0.0..1.0).contains(turn))
                {
                    Some(turn) => {
                        // The lines of the cross are a little longer than those of the plus.
                        let (angle, size) = (turn * FRAC_PI_4, 1.0 + turn * CROSS);
                        let mut frame = Frame::new(renderer, bounds.size());
                        icons::draw_turned(&mut frame, Icon::ADD, place, angle, size, ink);
                        frame.into_geometry()
                    }
                    None => state
                        .icon
                        .draw(renderer, bounds.size(), self.glyph, place, ink),
                };
                renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
                    renderer.draw_geometry(icon);
                });
            });
        }
        if lit {
            self.draw_ripple(state, renderer, bounds);
        }
        // Keyboard focus: the kit's ring on top of the button. A fully visible button gets the ring
        // from a layer above the window (`overlay`); here only for a button clipped by an edge.
        if state.focused && !crate::chosen::fully_inside(bounds, viewport) {
            crate::chosen::paint_focus_ring(renderer, bounds, self.radius);
        }
    }
}

impl<M> Raw<'_, M> {
    /// Its row of the style table. A key that is off shows its tone in the icon.
    fn case(&self) -> Case {
        let toned = !self.checked && self.tone != Tone::Neutral;
        let part = if toned { Part::KeyTone } else { Part::Key };
        Case::new(part, self.tone)
    }

    /// Whether the key, being on, stands on a solid plate of its tone (`state::on_plate`).
    fn has_plate(&self) -> bool {
        look::with(|look| state::on_plate(look, self.tone, &self.case().on_base(look)).is_some())
    }

    /// Press circle: grows to the button diameter × [`SPREAD`] while fading to zero, both
    /// along an ease-out curve. Clipped to the button's rounded corners.
    fn draw_ripple(&self, state: &State, renderer: &mut Renderer, bounds: Rectangle) {
        let found = look::with(|look| {
            let m = &look.materials;
            // Over a flat key that is on the circle gives way to the icon (`state::on_circle`).
            let (tint, hold) = if self.checked && (!self.glows || self.has_plate()) {
                let hold = state::on_circle(look, self.tone, &Spot::Tray.rests(look));
                let k = hold.a / m.ripple_hold.a.max(f32::EPSILON);
                (m.ripple.scale_alpha(k), hold)
            } else {
                (m.ripple, m.ripple_hold)
            };
            if let Some(at) = self.still.and_then(|still| still.circle) {
                return Some((at, HELD_SPREAD, hold));
            }
            let ripple = state.ripple.as_ref().filter(|_| motion::enabled())?;
            if !ripple.running() {
                return None;
            }
            let p = ripple.progress();
            let fading = Color {
                a: tint.a * (1.0 - p),
                ..tint
            };
            Some((ripple.at, SPREAD * p, fading))
        });
        let Some((at, scale, colour)) = found else {
            return;
        };
        let Some(path) = disc_in(bounds.size(), self.radius, at, self.side * scale / 2.0) else {
            return;
        };
        let mut frame = Frame::new(renderer, bounds.size());
        frame.fill(&path, colour);
        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_geometry(frame.into_geometry());
        });
    }
}

/// A dot "something hidden is on": 5 px in the theme's "on" colour, its light is the
/// `.dot` coat of the finish (`glow-xs`, follows Glow). It sits in the top right corner of the
/// button over it (`over`), 4 px in.
pub fn lit_dot<'a, Message: 'a>(over: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let dot = crate::finish::around(
        iced::widget::space().width(5.0).height(5.0),
        2.5,
        crate::finish::Role::Dot,
    );
    iced::widget::stack![
        over.into(),
        container(dot)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_right(Length::Fill)
            .align_top(Length::Fill)
            .padding(iced::Padding {
                top: 4.0,
                right: 4.0,
                ..iced::Padding::ZERO
            })
    ]
    .width(SIDE)
    .height(SIDE)
    .into()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use iced::futures::executor::block_on;
    use iced_test::core::clipboard;
    use iced_test::core::renderer::{Headless, Style};
    use iced_test::runtime::user_interface::{Cache, UserInterface};

    use super::*;

    /// A key in a container that clips is cut by it, as the rest of its row is (the last row of a
    /// list, half under its edge): nothing of it is drawn past the edge.
    #[test]
    fn a_key_is_cut_by_a_clipping_parent() {
        let key: Element<'static, ()> = key::<()>(icons::Icon::CHECK).on_press(()).into();
        let cut: Element<'static, ()> = container(key).height(10.0).clip(true).into();
        let view: Element<'static, ()> = container(cut).padding(8).into();
        let rgba = crate::testing::pixels(view, Size::new(80.0, 48.0), 1.0);
        let ground = &rgba[0..4];
        for y in 20..48 {
            for x in 0..80 {
                let at = (y * 80 + x) * 4;
                assert_eq!(&rgba[at..at + 4], ground, "({x}, {y})");
            }
        }
    }
    use crate::icon::Icon as Glyph;
    use crate::parts::tray;
    use crate::testing as look;

    const ROOM: Size = Size::new(80.0, 60.0);
    /// A plain key that is off.
    const OFF: (bool, Tone) = (false, Tone::Neutral);

    /// The arrow is as high as a key and as wide as the cell of a chevron, and the menu around it takes
    /// the press.
    #[test]
    fn an_arrow_beside_a_key_opens_its_menu() {
        use crate::parts::menu::{self, Entry};
        use crate::testing::touch::{moved, press, release, run};
        let part = || -> Element<'static, &'static str> {
            let list = vec![Entry::item("Waltz", "", "waltz")];
            container(menu::dropdown(arrow().name("Styles"), list))
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        };
        let room = Size::new(200.0, 120.0);
        let at = |x: f32, y: f32| Point::new(x, y);
        let choose = |from: Point| {
            run(
                part(),
                room,
                &[
                    moved(from),
                    press(from),
                    release(from),
                    moved(at(40.0, SIDE + 16.0)),
                    press(at(40.0, SIDE + 16.0)),
                    release(at(40.0, SIDE + 16.0)),
                ],
            )
        };
        assert_eq!(choose(at(15.0, SIDE - 1.0)), ["waltz"]);
        assert!(choose(at(17.0, 12.0)).is_empty());
    }

    /// The arrow of a menu that cannot be opened is as pale as a key that cannot be pressed.
    #[test]
    fn an_arrow_switched_off_is_pale() {
        let brightest = |part: Key<'static, ()>| {
            let part: Element<'static, ()> = part.into();
            let view = container(tray::keys([part])).center(Length::Fill);
            let rgba = crate::testing::pixels(view.into(), ROOM, 1.0);
            rgba.chunks(4).map(|pixel| pixel[1]).max().unwrap()
        };
        let off = brightest(arrow().disabled(true));
        assert!(brightest(arrow()) > off + 40);
        let pale = key(Glyph::CHECK).on_press(()).disabled(true);
        assert!(off.abs_diff(brightest(pale)) < 12);
    }

    /// A button in the middle of empty space; its centre is (40, 30).
    fn view((checked, tone): (bool, Tone), enabled: bool) -> Element<'static, ()> {
        let cap = key::<()>(Glyph::CHECK).checked(checked).tone(tone);
        let cap: Element<'static, ()> = if enabled { cap.on_press(()) } else { cap }.into();
        container(tray::keys([cap])).center(Length::Fill).into()
    }

    /// `transition-colors`: the highlight and the icon go to their hover look over 150 ms along
    /// ease-out, and are there at once with reduced motion.
    #[test]
    fn a_key_changes_its_colours_over_150_ms_and_at_once_with_reduced_motion() {
        let distance = |a: &[u8], b: &[u8]| -> u64 {
            a.iter()
                .zip(b)
                .map(|(x, y)| u64::from(x.abs_diff(*y)))
                .sum()
        };
        let over = Point::new(40.0, 30.0);
        let at = Duration::from_millis;
        let frames = look::mouse_frames(
            view(OFF, true),
            ROOM,
            over,
            &[at(0), at(40), at(150), at(300)],
        );
        assert!(distance(&frames[0], &frames[1]) == 0, "it starts at rest");
        assert!(distance(&frames[3], &frames[4]) == 0, "and stays in hover");
        let (early, end) = (
            distance(&frames[0], &frames[2]),
            distance(&frames[0], &frames[3]),
        );
        assert!(
            early > 0 && early < end,
            "on its way at 40 ms: {early} of {end}"
        );
        look::set_motion(false);
        let at_once = look::mouse_frames(view(OFF, true), ROOM, over, &[at(0)]);
        look::set_motion(true);
        assert!(
            distance(&at_once[1], &frames[3]) == 0,
            "reduced motion: at once"
        );
    }

    /// A window with one button: `events` in order, then a frame `after` that on the
    /// frozen clock; returns the button's messages and the frame's pixels
    /// at scale `scale`.
    fn play(
        enabled: bool,
        events: &[Event],
        cursor: Point,
        after: Duration,
        scale: f32,
    ) -> (Vec<()>, Vec<u8>) {
        let mut renderer = block_on(<Renderer as iced_test::core::renderer::Headless>::new(
            crate::testing::FONT,
            crate::standard::text(crate::standard::scale::TEXT_SM).into(),
            Some("tiny-skia"),
        ))
        .expect("tiny-skia");
        motion::freeze_now();
        let mut ui =
            UserInterface::build(view(OFF, enabled), ROOM, Cache::default(), &mut renderer);
        let cursor = mouse::Cursor::Available(cursor);
        let mut messages = Vec::new();
        let redraw = Event::Window(window::Event::RedrawRequested(motion::now()));
        let _ = ui.update(
            &[redraw],
            cursor,
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        let _ = ui.update(
            events,
            cursor,
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        motion::advance(after);
        let redraw = Event::Window(window::Event::RedrawRequested(motion::now()));
        let _ = ui.update(
            &[redraw],
            cursor,
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        let style = Style {
            text_color: crate::theme::text(),
        };
        ui.draw(&mut renderer, &iced::Theme::Dark, &style, cursor);
        motion::freeze(None);
        let physical = Size::new(
            (ROOM.width * scale).round() as u32,
            (ROOM.height * scale).round() as u32,
        );
        let pixels = renderer.screenshot(physical, scale, crate::theme::workspace());
        (messages, pixels)
    }

    fn press() -> [Event; 1] {
        [Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        ))]
    }

    fn click() -> [Event; 2] {
        [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ]
    }

    const MIDDLE: Point = Point::new(40.0, 30.0);
    const ELSEWHERE: Point = Point::new(2.0, 2.0);
    const MS: fn(u64) -> Duration = Duration::from_millis;

    /// The button sends its message on release over it; without an action it stays silent.
    #[test]
    fn a_click_publishes_once_and_a_disabled_key_stays_quiet() {
        assert_eq!(play(true, &click(), MIDDLE, MS(0), 1.0).0, [()]);
        assert!(play(true, &click(), ELSEWHERE, MS(0), 1.0).0.is_empty());
        assert!(play(false, &click(), MIDDLE, MS(0), 1.0).0.is_empty());
    }

    /// A button that became another one while it was held — its icon or its being on changed —
    /// is not clicked when it is let go; one that stayed itself is.
    #[test]
    fn letting_go_of_another_button_is_not_a_click() {
        let held = |then: Icon, on: bool| {
            let mut renderer = block_on(<Renderer as iced_test::core::renderer::Headless>::new(
                crate::testing::FONT,
                crate::standard::text(crate::standard::scale::TEXT_SM).into(),
                Some("tiny-skia"),
            ))
            .expect("tiny-skia");
            let view = |icon: Icon, on: bool| -> Element<'static, ()> {
                container(key(icon).checked(on).on_press(()))
                    .center(Length::Fill)
                    .into()
            };
            let cursor = mouse::Cursor::Available(MIDDLE);
            let mut messages = Vec::new();
            let mut cache = Cache::default();
            let [down, up] = click();
            for (icon, on, event) in [(Glyph::ADD, false, down), (then, on, up)] {
                let mut ui = UserInterface::build(view(icon, on), ROOM, cache, &mut renderer);
                let _ = ui.update(
                    &[event],
                    cursor,
                    &mut renderer,
                    &mut clipboard::Null,
                    &mut messages,
                );
                cache = ui.into_cache();
            }
            messages.len()
        };
        assert_eq!(held(Glyph::ADD, false), 1, "the same button");
        assert_eq!(held(Glyph::CHECK, false), 0, "another icon");
        assert_eq!(held(Glyph::ADD, true), 0, "it is on now");
    }

    /// Press circle: visible after 70 ms, gone after 400 ms, leaving the button
    /// the same as with motion turned off; also at 100 and 200 %.
    #[test]
    fn the_e_circle_spreads_and_fades_at_100_and_200_percent() {
        for scale in [1.0, 2.0] {
            let painted = play(true, &press(), MIDDLE, MS(70), scale).1;
            let done = play(true, &press(), MIDDLE, MS(400), scale).1;
            let hover_only = play(true, &[], MIDDLE, MS(70), scale).1;
            assert_ne!(painted, hover_only, "circle not drawn at {scale}");
            assert_eq!(done, hover_only, "circle did not fade out at {scale}");
            let changed = painted
                .chunks(4)
                .zip(hover_only.chunks(4))
                .filter(|(a, b)| a != b)
                .count();
            assert!(
                changed > (30.0 * 30.0 * scale * scale / 6.0) as usize,
                "circle is noticeable: {changed}"
            );
        }
    }

    /// "Reduce motion": no circle at all, the button is simply pressed.
    #[test]
    fn reduce_motion_turns_the_circle_off() {
        crate::testing::set_motion(false);
        let painted = play(true, &press(), MIDDLE, MS(70), 1.0).1;
        let hover_only = play(true, &[], MIDDLE, MS(70), 1.0).1;
        crate::testing::set_motion(true);
        assert_eq!(painted, hover_only);
    }

    /// States differ without relying on colour: a switched-on button differs from an
    /// off one by its fill, a faded one from a normal one; every tone differs from the others,
    /// on and off.
    #[test]
    fn the_states_differ_in_the_picture() {
        let shot = |pose, enabled| frame_of(view(pose, enabled));
        let off = shot(OFF, true);
        assert_ne!(off, shot((true, Tone::Neutral), true), "on");
        assert_ne!(off, shot(OFF, false), "no action");
        for checked in [false, true] {
            let frames: Vec<_> = Tone::ALL
                .into_iter()
                .map(|tone| shot((checked, tone), true))
                .collect();
            for (a, tone) in Tone::ALL.into_iter().enumerate() {
                for (b, other) in Tone::ALL.into_iter().enumerate().skip(a + 1) {
                    assert_ne!(frames[a], frames[b], "{tone:?} and {other:?}, on {checked}");
                }
            }
            for tone in Tone::ALL {
                assert_ne!(
                    shot((false, tone), true),
                    shot((true, tone), true),
                    "{tone:?}"
                );
            }
        }
    }

    /// A key shown in a state without a mouse looks as the mouse makes it: hover is the plate,
    /// disabled is the key without an action.
    #[test]
    fn a_status_looks_like_the_mouse() {
        let held = |status: Option<Status>, enabled: bool| {
            let mut cap = key::<()>(Glyph::CHECK);
            if enabled {
                cap = cap.on_press(());
            }
            if let Some(status) = status {
                cap = cap.status(status);
            }
            let cap: Element<'static, ()> = cap.into();
            frame_of(container(tray::keys([cap])).center(Length::Fill).into())
        };
        assert_eq!(held(Some(Status::Rest), true), held(None, true));
        assert_eq!(held(Some(Status::Disabled), true), held(None, false));
        let hover = held(Some(Status::Hover), true);
        assert_ne!(hover, held(None, true));
        assert_ne!(hover, held(Some(Status::Pressed), true));
    }

    fn frame_of(view: Element<'static, ()>) -> Vec<u8> {
        crate::testing::pixels(view, ROOM, 1.0)
    }

    /// Readable (WCAG): the icon at rest and under the cursor is at least 4.5 : 1
    /// against the tray (icons and large items need 3 : 1, we are stricter); record and
    /// the icon on a lit button are at least 3 : 1, in all themes.
    #[test]
    fn the_icons_read_on_the_tray_in_every_theme() {
        use crate::testing::Theme as ThemeName;
        use crate::theme::accent::contrast;
        for theme in [ThemeName::Dark, ThemeName::Light] {
            look::update(|choice| {
                *choice = look::Choice {
                    theme,
                    ..look::Choice::default()
                }
            });
            look::with(|look| {
                let m = &look.materials;
                assert!(contrast(m.icon, m.tray) >= 4.5, "{theme:?}: icon at rest");
                assert!(
                    contrast(m.t1, m.tray) >= 4.5,
                    "{theme:?}: icon under the cursor"
                );
                assert!(
                    contrast(look.colors.danger, m.tray) >= 3.0,
                    "{theme:?}: record"
                );
                assert!(
                    contrast(m.t1, m.on) >= 4.5,
                    "{theme:?}: icon on a lit button"
                );
            });
        }
        look::update(|choice| *choice = look::Choice::default());
    }
}

#[cfg(test)]
mod focus_tests {
    use iced::advanced::widget::operation::focusable;
    use iced::keyboard::{self, Key as Pressed, Location, Modifiers, key::Named};
    use iced::{Element, Event, Size, mouse};
    use iced_test::core::clipboard;
    use iced_test::core::renderer::Headless;
    use iced_test::runtime::user_interface::{Cache, UserInterface};

    use super::key;
    use crate::icon::Icon;

    /// The window focuses a key by its `id` (`operation::focus`), as it does a word: Enter then
    /// presses it. Another id leaves it unfocused.
    #[test]
    fn a_key_takes_the_focus_by_its_id() {
        let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
            iced::Font::DEFAULT,
            iced::Pixels(14.0),
            Some("tiny-skia"),
        ))
        .expect("a renderer without a window");
        let enter = Event::Keyboard(keyboard::Event::KeyPressed {
            key: Pressed::Named(Named::Enter),
            modified_key: Pressed::Named(Named::Enter),
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat: false,
        });
        let mut pressed = |focus: &'static str| {
            let view: Element<'static, &'static str> =
                key(Icon::ADD).id("add").on_press("add").into();
            let mut ui =
                UserInterface::build(view, Size::new(80.0, 40.0), Cache::default(), &mut renderer);
            let mut operation = focusable::focus::<()>(iced::widget::Id::new(focus));
            ui.operate(&renderer, &mut operation);
            let mut said = Vec::new();
            let _ = ui.update(
                std::slice::from_ref(&enter),
                mouse::Cursor::Unavailable,
                &mut renderer,
                &mut clipboard::Null,
                &mut said,
            );
            said
        };
        assert_eq!(pressed("add"), ["add"]);
        assert!(pressed("other").is_empty());
    }
}
