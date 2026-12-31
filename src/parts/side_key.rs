//! The keys of the panels at the sides of a window: a tall arrow on each side edge, both at one
//! height. A hidden panel takes no room at all, so its key belongs to the window, not to a strip the
//! panel would leave: at rest a pale arrow on the frame of whatever stands at the edge, under the mouse
//! a plate with the arrow at full strength. The arrow points where the panel goes
//! ([`Way::panel`](super::chevron::Way::panel)) and turns with the edge of the panel; the key stays
//! under the same mouse.
//!
//! - **The whole edge catches the press**: `CATCH` high and [`DEEP`] wide from the very edge of the
//!   window, no aiming. Past that begin the parts of the panel, and they are theirs.
//! - **Only a press opens.** The mouse that passes by moves nothing, and a hand that carries something
//!   meets no key at all.
//! - **It keeps off the seams** ([`seam`]): a key across the gap between two panels reads as dirt. Both
//!   keys step aside together, to the nearest place with room.
//! - **It gives way to a scroll bar** at the right edge: no arrow at rest over the bar, and only the
//!   outer half of the frame is the key's.
//!
//! [`over`] draws the keys above all of its content, a panel that lies over the others too.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Id, Operation, Tree, Widget, operation, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::widget::container;
use iced::{Color, Element, Event, Length, Point, Rectangle, Size, Theme, Vector, mouse, window};
use std::time::Instant;

use super::chevron::{self, Edge, Way};
use super::surface::{self, Skin};
use crate::meaning::{Meaning, Role};
use crate::slide::Slide;
use crate::standard::{Radius, scale};
use crate::{chosen, focus, motion};

/// How high the place that catches the press is, and how high it must be to hold the plate.
pub(crate) const CATCH: f32 = 180.0;
/// How deep it is, from the edge of the window: to where the content of a panel begins.
pub const DEEP: f32 = scale::SPACE_3;
/// Beside a scroll bar: the outer part of the frame, the bar keeps its own.
const DEEP_AT_BAR: f32 = 5.0;
/// The plate under the mouse, and how far it stands from the edge of the window.
const PLATE_W: f32 = DEEP - OFF;
const PLATE_H: f32 = scale::SPACE_24;
const OFF: f32 = scale::SPACE_PX;
/// A step into the window from the place itself the key already shows.
const NEAR: f32 = scale::SPACE_1_5;
/// The place ends at least so far from a seam.
const CLEAR: f32 = scale::SPACE_2;
/// How strong the arrow is at rest.
const PALE: f32 = 0.6;
/// The middle of the arrow from the edge of the window: at rest whole on the frame, under the mouse in
/// the middle of the plate.
const AT_REST: f32 = 7.6;
/// How much of the text's colour the plate takes under the mouse and pressed.
const HOVER: f32 = 0.10;
const PRESS: f32 = 0.20;
/// The ground of the arrow at rest on the clear edge of a panel of glass.
const GROUND: Size = Size::new(
    scale::SPACE_2 + scale::SPACE_1,
    chevron::TALL_H + 2.0 * scale::SPACE_1_5,
);
const GROUND_R: f32 = 5.0;

/// The key of one side.
#[derive(Debug, Clone)]
pub struct SideKey<M> {
    slide: Slide,
    press: M,
    name: String,
    id: Option<Id>,
}

/// The key of the panel that `slide` shows and hides; a press sends `press`, which is to turn it. The
/// arrow goes with the edge of the panel, and stands at once when the panel does.
pub fn key<M>(slide: Slide, press: M) -> SideKey<M> {
    SideKey {
        slide,
        press,
        name: String::new(),
        id: None,
    }
}

impl<M> SideKey<M> {
    /// What the key is called ([`crate::meaning`]).
    #[must_use]
    pub fn name(self, name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..self
        }
    }

    /// The id of the place that catches the press.
    #[must_use]
    pub fn id(self, id: impl Into<Id>) -> Self {
        Self {
            id: Some(id.into()),
            ..self
        }
    }
}

/// `content` with the keys of its two sides over it. It is the body of the window: its left and right
/// edges are the window's.
pub fn over<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    left: SideKey<M>,
    right: SideKey<M>,
) -> Element<'a, M> {
    Element::new(Over {
        content: content.into(),
        keys: [left, right],
        skin: surface::held_skin(),
        ink: crate::theme::text(),
        posed: None,
    })
}

/// The gap between two panels one above the other, anywhere inside [`over`]: the keys keep off it.
pub fn seam<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    container(content).id(Id::new(SEAM)).into()
}

const SEAM: &str = "side-key-seam";

/// How the keys show without a mouse (reference sheets).
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Pose {
    /// Nobody near.
    Rest,
    /// The mouse is over them.
    Hover,
    /// They are held down.
    Press,
}

/// [`over`] in `pose`, deaf to the mouse (reference sheets).
#[doc(hidden)]
pub fn posed<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    left: SideKey<M>,
    right: SideKey<M>,
    pose: Pose,
) -> Element<'a, M> {
    Element::new(Over {
        content: content.into(),
        keys: [left, right],
        skin: surface::held_skin(),
        ink: crate::theme::text(),
        posed: Some(pose),
    })
}

struct Over<'a, M> {
    content: Element<'a, M>,
    /// Left and right.
    keys: [SideKey<M>; 2],
    skin: Skin,
    ink: Color,
    posed: Option<Pose>,
}

/// Where the keys stand: the middle of their place and how high it is, from the top of the body.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Place {
    middle: f32,
    high: f32,
}

impl Place {
    /// The nearest place to the middle of a body `height` high that keeps [`CLEAR`] of the seams `(top,
    /// bottom)`. No stretch between them is high enough — the middle of the highest, and lower.
    fn find(height: f32, seams: &[(f32, f32)]) -> Self {
        let mut seams: Vec<(f32, f32)> = seams.to_vec();
        seams.sort_by(|a, b| a.0.total_cmp(&b.0));
        let middle = height / 2.0;
        let mut from = 0.0;
        let mut stretches = Vec::new();
        for (top, bottom) in seams {
            stretches.push((from, top - CLEAR));
            from = bottom + CLEAR;
        }
        stretches.push((from, height));
        let near = stretches
            .iter()
            .filter(|(from, to)| to - from >= CATCH)
            .map(|(from, to)| middle.clamp(from + CATCH / 2.0, to - CATCH / 2.0))
            .min_by(|a, b| (a - middle).abs().total_cmp(&(b - middle).abs()));
        if let Some(middle) = near {
            return Self {
                middle,
                high: CATCH,
            };
        }
        let (from, to) = stretches
            .into_iter()
            .max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0)))
            .unwrap_or((0.0, height));
        Self {
            middle: (from + to) / 2.0,
            high: (to - from).clamp(0.0, CATCH),
        }
    }
}

/// A number on its way.
#[derive(Debug, Clone, Copy)]
struct Run {
    from: f32,
    to: f32,
    at: Instant,
}

impl Run {
    fn still(to: f32) -> Self {
        Self {
            from: to,
            to,
            at: motion::now(),
        }
    }

    fn length(&self) -> std::time::Duration {
        // It comes for the hand at once, and leaves with no hurry.
        if self.to.abs() > self.from.abs() {
            scale::DURATION_100
        } else {
            scale::DURATION_180
        }
    }

    fn now(&self) -> f32 {
        if !self.moving() {
            return self.to;
        }
        let gone = motion::progress(self.at, self.length(), scale::EASE_OUT);
        self.from + (self.to - self.from) * gone
    }

    fn turn(&mut self, to: f32) {
        if self.to != to {
            *self = Self {
                from: self.now(),
                to,
                at: motion::now(),
            };
        }
    }

    fn moving(&self) -> bool {
        self.from != self.to
            && motion::enabled()
            && motion::since(self.at) < crate::standard::duration(self.length())
    }
}

/// One key between frames.
#[derive(Debug)]
struct Live {
    /// 1 — the plate and the arrow at full strength, 0 — at rest.
    near: Run,
    /// 1 — the arrow at rest is there, 0 — a scroll bar has its place.
    rest: Run,
    over: bool,
    pressed: bool,
    bar: bool,
    stop: focus::State,
    /// It is here for the keyboard.
    held: bool,
}

#[derive(Debug)]
struct State {
    keys: [Live; 2],
    /// What the hand pressed is not a key: it carries something, and meets none.
    busy: bool,
    place: Place,
    /// How far the keys still are from their place: they step aside, they do not jump.
    away: Run,
}

const SIDES: [Edge; 2] = [Edge::Left, Edge::Right];

impl State {
    fn moving(&self) -> bool {
        self.away.moving()
            || self
                .keys
                .iter()
                .any(|key| key.near.moving() || key.rest.moving())
    }

    /// A box of the key at `side`, from `from` to `from + wide` counted from that edge of the window.
    fn cell(&self, body: Rectangle, side: usize, from: f32, size: Size) -> Rectangle {
        let x = if side == 0 {
            body.x + from
        } else {
            body.x + body.width - from - size.width
        };
        let middle = body.y + self.place.middle + self.away.now();
        Rectangle::new(Point::new(x, (middle - size.height / 2.0).round()), size)
    }

    fn catch(&self, body: Rectangle, side: usize) -> Rectangle {
        let deep = if self.keys[side].bar {
            DEEP_AT_BAR
        } else {
            DEEP
        };
        self.cell(body, side, 0.0, Size::new(deep, self.place.high))
    }

    /// Where the mouse wakes the key.
    fn wakes(&self, body: Rectangle, side: usize) -> Rectangle {
        let catch = self.catch(body, side).size();
        let step = if self.keys[side].bar { 0.0 } else { NEAR };
        self.cell(body, side, 0.0, Size::new(catch.width + step, catch.height))
    }

    fn plate(&self, body: Rectangle, side: usize) -> Rectangle {
        let high = PLATE_H.min(self.place.high);
        self.cell(body, side, OFF, Size::new(PLATE_W, high))
    }
}

/// What stands beside the keys: the seams, and whether a scroll bar lies at the right edge.
struct Beside {
    body: Rectangle,
    seams: Vec<(f32, f32)>,
    bars: Vec<Rectangle>,
}

impl Operation for Beside {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        if id == Some(&Id::new(SEAM)) {
            let top = bounds.y - self.body.y;
            self.seams.push((top, top + bounds.height));
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        _translation: Vector,
        _state: &mut dyn operation::Scrollable,
    ) {
        let right = self.body.x + self.body.width - (bounds.x + bounds.width);
        if content.height > bounds.height && right < DEEP {
            self.bars.push(bounds);
        }
    }
}

impl<M> Over<'_, M> {
    fn live() -> Live {
        Live {
            near: Run::still(0.0),
            rest: Run::still(1.0),
            over: false,
            pressed: false,
            bar: false,
            stop: focus::State::default(),
            held: false,
        }
    }
}

impl<M: Clone> Widget<M, Theme, iced::Renderer> for Over<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            keys: [Self::live(), Self::live()],
            busy: false,
            place: Place {
                middle: f32::NAN,
                high: CATCH,
            },
            away: Run::still(0.0),
        })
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
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let node = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let node = layout::Node::with_children(node.size(), vec![node]);
        let layout = Layout::new(&node);
        let body = layout.bounds();
        let mut beside = Beside {
            body,
            seams: Vec::new(),
            bars: Vec::new(),
        };
        if let Some(content) = layout.children().next() {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                content,
                renderer,
                &mut beside,
            );
        }
        let state = tree.state.downcast_mut::<State>();
        let first = state.place.middle.is_nan();
        let place = Place::find(body.height, &beside.seams);
        let step = state.place.middle - place.middle;
        state.place = place;
        // With the edge of the window or a seam that pushes them the keys go at once; past a seam they
        // go over to its other side.
        if step.abs() > CATCH / 2.0 {
            state.away = Run::still(state.away.now() + step);
            state.away.turn(0.0);
        }
        let zone = state.cell(body, 1, 0.0, Size::new(DEEP, place.high));
        let bar = beside
            .bars
            .iter()
            .any(|bar| bar.y < zone.y + zone.height && zone.y < bar.y + bar.height);
        let rest = if bar { 0.0 } else { 1.0 };
        let key = &mut state.keys[1];
        key.bar = bar;
        if first {
            key.rest = Run::still(rest);
        } else {
            key.rest.turn(rest);
        }
        node
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let body = layout.bounds();
        for (side, key) in self.keys.iter().enumerate() {
            let catch = state.catch(body, side);
            operation.container(key.id.as_ref(), catch);
            if !key.name.is_empty() {
                Meaning::new(Role::Button, key.name.as_str())
                    .expanded(key.slide.open())
                    .tell(catch, operation);
            }
            if self.posed.is_none() && state.place.high >= chevron::TALL_H {
                state.keys[side].stop.tell(catch, operation);
            }
        }
        operation.traverse(&mut |operation| {
            if let Some(content) = layout.children().next() {
                self.content.as_widget_mut().operate(
                    &mut tree.children[0],
                    content,
                    renderer,
                    operation,
                );
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        let body = layout.bounds();
        let state = tree.state.downcast_mut::<State>();
        let deaf = self.posed.is_some();
        let on = [0, 1].map(|side| !deaf && cursor.is_over(state.catch(body, side)));
        let mut taken = false;
        for (side, key) in state.keys.iter_mut().enumerate() {
            if key.stop.pressed(event) {
                shell.publish(self.keys[side].press.clone());
                shell.capture_event();
                taken = true;
            }
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(button)) => {
                let side = on.iter().position(|on| *on).filter(|_| !state.busy);
                match side {
                    Some(side) if *button == mouse::Button::Left => {
                        state.keys[side].pressed = true;
                        shell.capture_event();
                        shell.request_redraw();
                        taken = true;
                    }
                    _ => state.busy = true,
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(button)) => {
                state.busy = false;
                for (side, on) in on.into_iter().enumerate() {
                    if *button == mouse::Button::Left
                        && std::mem::take(&mut state.keys[side].pressed)
                    {
                        if on {
                            shell.publish(self.keys[side].press.clone());
                        }
                        shell.capture_event();
                        shell.request_redraw();
                        taken = true;
                    }
                }
            }
            // The button may come up in another window.
            Event::Window(window::Event::Unfocused) => {
                state.busy = false;
                for key in &mut state.keys {
                    key.pressed = false;
                }
            }
            _ => {}
        }
        let frame = matches!(event, Event::Window(window::Event::RedrawRequested(_)));
        let turned = frame && (state.keys.iter()).any(|key| key.held != key.stop.ring());
        if turned || matches!(event, Event::Mouse(_)) {
            for (side, on) in on.into_iter().enumerate() {
                let held = state.keys[side].stop.ring();
                let near = !deaf
                    && !state.busy
                    && (state.keys[side].pressed || cursor.is_over(state.wakes(body, side)));
                let near = near || held;
                let key = &mut state.keys[side];
                key.held = held;
                let over = on && !state.busy;
                if key.near.to != f32::from(u8::from(near)) || key.over != over {
                    key.near.turn(f32::from(u8::from(near)));
                    key.over = over;
                    shell.request_redraw();
                }
            }
        }
        if frame && state.moving() {
            shell.request_redraw();
        }
        if taken {
            return;
        }
        // What lies under a key does not see the mouse there, unless it holds it. The wheel is never
        // the key's: it turns what stands beside it, and that begins where the key ends.
        let wheel = matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. }));
        let side = on.iter().position(|on| *on).filter(|_| !state.busy);
        let cursor = if let (true, Some(side), Some(at)) = (wheel, side, cursor.position()) {
            let beside = state.cell(body, side, DEEP, Size::new(scale::SPACE_1, 0.0));
            mouse::Cursor::Available(Point::new(beside.center_x(), at.y))
        } else if side.is_none() {
            cursor
        } else {
            cursor.levitate()
        };
        if let Some(content) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                content,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();
        if state.keys.iter().any(|key| key.over || key.pressed) {
            return Role::Button.cursor(false);
        }
        layout
            .children()
            .next()
            .map_or_else(mouse::Interaction::default, |content| {
                self.content.as_widget().mouse_interaction(
                    &tree.children[0],
                    content,
                    cursor,
                    viewport,
                    renderer,
                )
            })
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let body = layout.bounds();
        if let Some(content) = layout.children().next() {
            let under = state.keys.iter().any(|key| key.over);
            let cursor = if under { cursor.levitate() } else { cursor };
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                content,
                cursor,
                viewport,
            );
        }
        if state.place.high < chevron::TALL_H {
            return;
        }
        let Some(clip) = body.intersection(viewport) else {
            return;
        };
        for side in 0..2 {
            let live = &state.keys[side];
            let (near, over, pressed) = match self.posed {
                None => (live.near.now(), live.over, live.pressed),
                Some(pose) => (
                    f32::from(u8::from(pose != Pose::Rest)),
                    pose != Pose::Rest,
                    pose == Pose::Press,
                ),
            };
            let strong = PALE * live.rest.now() * (1.0 - near) + near;
            if strong <= 0.0 {
                continue;
            }
            let plate = state.plate(body, side);
            // On the frame at rest, in the middle of the plate under the mouse.
            let inside = PLATE_W / 2.0 + OFF;
            let from = AT_REST + (inside - AT_REST) * near;
            let x = if side == 0 {
                body.x + from
            } else {
                body.x + body.width - from
            };
            // Way::panel says where it points; the run between the two is this share of its bend.
            let inward = if Way::panel(SIDES[side], false) == Way::Right {
                1.0
            } else {
                -1.0
            };
            let center = Point::new(x, plate.center_y());
            let bend = (1.0 - 2.0 * self.keys[side].slide.share()) * inward;
            let color = motion::fade(self.ink, strong);
            if near > 0.0 {
                let lit = if pressed {
                    PRESS
                } else if over {
                    HOVER
                } else {
                    0.0
                };
                surface::plate(
                    renderer,
                    &self.skin_at(plate, near, lit),
                    plate,
                    &clip,
                    |renderer, _| chevron::tall(renderer, center, bend, color),
                );
                if live.stop.ring() {
                    let corner = Radius::Tray.live().min(plate.width / 2.0);
                    crate::finish::lifted(renderer, &clip, |renderer| {
                        chosen::paint_focus_ring(renderer, plate, corner);
                    });
                }
            } else {
                crate::finish::lifted(renderer, &clip, |renderer| {
                    // It stands on the clear edge of a panel of glass: the scene is no ground for it.
                    if let Some(smoke) = crate::light::world::smoke() {
                        let size = GROUND;
                        let ground = Rectangle::new(
                            center - iced::Vector::new(size.width / 2.0, size.height / 2.0),
                            size,
                        );
                        let quad = renderer::Quad {
                            bounds: ground,
                            border: iced::border::rounded(GROUND_R),
                            ..renderer::Quad::default()
                        };
                        let smoke = motion::fade(smoke, live.rest.now());
                        renderer::Renderer::fill_quad(renderer, quad, smoke);
                    }
                    chevron::tall(renderer, center, bend, color);
                });
            }
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.children().next()?,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<M> Over<'_, M> {
    /// The skin of the plate, `near` of it there, with `lit` of the text's colour in it.
    fn skin_at(&self, plate: Rectangle, near: f32, lit: f32) -> Skin {
        let mut skin = self.skin.clone();
        skin.radius = Radius::Tray.live().min(plate.width / 2.0).into();
        skin.fill = motion::fade(crate::theme::mix(skin.fill, self.ink, lit), near);
        skin.edge = motion::fade(skin.edge, near);
        for drop in &mut skin.drops {
            drop.color = motion::fade(drop.color, near);
        }
        skin
    }
}

#[cfg(test)]
mod tests;
