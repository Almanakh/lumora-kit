//! What opens under a head: the head and its bodies, of which one is seen at rest or none. Between
//! them the height goes on a spring, the body that leaves fades first and the one that comes appears
//! after it, its things in turn ([`crate::unfold`] has the motion and its numbers).
//!
//! - **Only the body that is shown** hears the mouse and is reached by operations, and it does from
//!   the first frame, at its final place: a knob can be taken while the card still opens.
//! - **It moves for the hand.** A click inside the drawer that changes the body is followed by the
//!   motion; a change that comes by itself (another item shown in its place, an undo, a command, Alt +
//!   click on every fold of a list) is there at once.
//! - **A long body does not travel whole**: no more of it moves than is seen under its head.
//! - At rest it is a column of the head and one body in one layer; hidden bodies keep their trees (a
//!   scroll place, a drag survive a fold) but are not laid out.

use std::cell::Cell;
use std::time::{Duration, Instant};

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::{
    Color, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, keyboard,
    mouse, window,
};

use super::{GAP, Toggle};
use crate::parts::chevron;
use crate::standard::{self, scale};
use crate::unfold::{self, ANSWER, Growth, Queue, Spring, Stage, Tween};
use crate::{chosen, focus, motion};

/// What a drawer is a part of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Of {
    /// A head and what is under it.
    Fold,
    /// The body of a card: the lower edge of the drawer is the edge of the card.
    Card,
    /// What comes under things that stay ([`added`]). The first body is empty, and as good as none.
    Stay,
    /// A row of a list ([`place`]): there is no head, the row is the body.
    List,
}

/// A head and its bodies.
pub(crate) struct Drawer<'a, M> {
    /// The head, the bodies and, with `footed`, the foot.
    children: Vec<Element<'a, M>>,
    /// The last child stands under whatever body is shown.
    footed: bool,
    /// The body that is shown, counted from 1; 0 — none, the drawer is shut.
    shown: usize,
    growth: Growth,
    /// Air between the head and the body.
    pub(super) gap: f32,
    /// The colour under the bodies; `None` — that of what the drawer lies in.
    pub(super) ground: Option<Color>,
    of: Of,
    /// It stays as it was, whatever `shown` says ([`Drawer::holds`]).
    holds: bool,
    /// It answers a press anywhere in the window, not only its own.
    pub(super) by_hand: bool,
    /// What a click on the arrow at the start of the head asks for.
    pub(super) on_toggle: Option<Box<dyn Fn(Toggle) -> M + 'a>>,
    /// What is said when the body has gone.
    pub(super) on_shut: Option<Box<dyn Fn() -> M + 'a>>,
}

/// A drawer with the body `shown` of `bodies` under `head` (from 1; 0 — shut).
pub(crate) fn drawer<'a, M>(
    head: Element<'a, M>,
    bodies: impl IntoIterator<Item = Element<'a, M>>,
    shown: usize,
    growth: Growth,
) -> Drawer<'a, M> {
    Drawer {
        children: std::iter::once(head).chain(bodies).collect(),
        footed: false,
        shown,
        growth,
        gap: GAP,
        ground: None,
        of: if growth == Growth::Device {
            Of::Card
        } else {
            Of::Fold
        },
        holds: false,
        by_hand: false,
        on_toggle: None,
        on_shut: None,
    }
}

/// What is `more` under things that stay where they are, shown when `open`; `foot` stands under it and
/// goes with the lower edge. The things that stay are above the drawer.
pub(crate) fn added<'a, M: 'a>(
    more: Element<'a, M>,
    foot: Option<Element<'a, M>>,
    open: bool,
) -> Drawer<'a, M> {
    let none = || iced::widget::Space::new().into();
    Drawer {
        of: Of::Stay,
        ..drawer(
            none(),
            [none(), more],
            1 + usize::from(open),
            Growth::Device,
        )
        .foot(foot)
    }
}

/// A row of a list that may come ([`come`]) between its neighbours: they part as rows do, and the
/// row itself comes by `growth`. `ground` is what the list lies on. At rest it is `content` alone.
pub(crate) fn place<'a, M: 'a>(
    content: Element<'a, M>,
    growth: Growth,
    ground: Option<Color>,
) -> Drawer<'a, M> {
    Drawer {
        of: Of::List,
        gap: 0.0,
        ground,
        ..drawer(iced::widget::Space::new().into(), [content], 1, growth)
    }
}

/// The [`place`] whose new `tree` this is has just come to its list: it opens from nothing.
pub(crate) fn come(tree: &mut Tree, growth: Growth) {
    let state = tree.state.downcast_mut::<State>();
    let plan = state.plan;
    *state = State::new(Plan { shown: 0, ..plan }, state.bodies.len());
    state.set_off(plan, 0, 1, growth.pace(), Growth::Rows.pace().open);
}

/// The height of the [`place`] whose `tree` this is, as it was last laid out.
pub(crate) fn height(tree: &Tree) -> f32 {
    let state = tree.state.downcast_ref::<State>();
    state.height.value(motion::flow())
}

impl<'a, M> Drawer<'a, M> {
    /// What stands under the body while any is shown: it goes with the lower edge, and one body
    /// takes the place of another above it.
    pub(crate) fn foot(mut self, foot: Option<Element<'a, M>>) -> Self {
        debug_assert!(!self.footed, "one foot");
        self.footed = foot.is_some();
        self.children.extend(foot);
        self
    }

    /// It stays as it was while `held`: what it lies in is shutting, with all that was open there.
    pub(crate) fn holds(self, held: bool) -> Self {
        Self {
            holds: held,
            ..self
        }
    }

    /// Who is there with the body `shown`.
    fn plan(&self, shown: usize) -> Plan {
        Plan {
            shown,
            foot: self.footed.then(|| self.children.len() - 1),
        }
    }
}

/// Which children are there besides the head.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Plan {
    /// The body that is shown; 0 — none.
    shown: usize,
    /// The foot, if there is one.
    foot: Option<usize>,
}

impl Plan {
    fn has(self, at: usize) -> bool {
        self.shown > 0 && (at == self.shown || Some(at) == self.foot)
    }
}

/// How much of a body is there.
#[derive(Debug, Clone)]
struct Body {
    /// How much of it is seen, 0–1; it rises to its place by the same share.
    seen: Tween,
    /// The light of the things inside.
    light: Tween,
    queue: Queue,
    /// How many things it counted at its last frame.
    items: Cell<usize>,
}

impl Body {
    fn still(there: bool) -> Self {
        Self {
            seen: Tween::still(f32::from(u8::from(there))),
            light: Tween::still(1.0),
            queue: Queue::Done,
            items: Cell::new(0),
        }
    }
}

struct State {
    /// What is shown: where everything goes.
    plan: Plan,
    /// The height, points.
    height: Spring,
    /// The height has a new target, to be known at the next layout: the stiffness and the wait.
    due: Option<(f32, Duration)>,
    /// The bodies and the foot.
    bodies: Vec<Body>,
    /// The turn of the arrow: 0 shut, 1 open.
    turn: Tween,
    /// Something still moves: frames are asked for.
    moving: bool,
    /// It is shut and still, and that was said.
    gone: bool,
    /// When a click inside was last heard: a change after it is its answer.
    clicked: Option<Instant>,
    /// Alt is held (from the keyboard's modifier events).
    alt: bool,
    /// The room seen under the head at the last frame, points.
    room: f32,
    /// Its arrow is a stop of Tab.
    stop: focus::State,
}

impl State {
    fn new(plan: Plan, bodies: usize) -> Self {
        Self {
            plan,
            height: Spring::still(0.0),
            due: None,
            bodies: (1..=bodies).map(|at| Body::still(plan.has(at))).collect(),
            turn: Tween::still(f32::from(u8::from(plan.shown > 0))),
            moving: false,
            gone: plan.shown == 0,
            clicked: None,
            alt: false,
            room: f32::INFINITY,
            stop: focus::State::default(),
        }
    }

    /// The drawer shows `plan` now: it goes there from wherever it is, if a click asked for it — one
    /// inside it or, with `elsewhere`, any one a moment ago.
    fn go(&mut self, plan: Plan, growth: Growth, of: Of, elsewhere: bool) {
        let empty = usize::from(of == Of::Stay);
        let was = std::mem::replace(&mut self.plan, plan)
            .shown
            .saturating_sub(empty);
        let shown = plan.shown.saturating_sub(empty);
        let asked = self
            .clicked
            .take()
            .is_some_and(|at| motion::since(at) <= standard::duration(ANSWER));
        let asked = asked || (elsewhere && unfold::by_hand());
        if !asked || !motion::enabled() {
            self.settle();
            return;
        }
        let pace = growth.pace();
        self.set_off(plan, was, shown, pace, pace.open);
    }

    /// Everything sets off for `plan` by `pace`, the height with the stiffness `open` if it grows; `was`
    /// and `shown` are the bodies there were and there are to be.
    fn set_off(&mut self, plan: Plan, was: usize, shown: usize, pace: unfold::Pace, open: f32) {
        self.plan = plan;
        let now = motion::flow();
        self.due = Some(if shown > was {
            (open, Duration::ZERO)
        } else if shown == 0 {
            (pace.shut, pace.shut_wait)
        } else {
            (pace.shut, Duration::ZERO)
        });
        for (at, body) in self.bodies.iter_mut().enumerate() {
            let seen = body.seen.value(now);
            if plan.has(at + 1) {
                if body.seen.target() > 0.0 {
                    // The foot stays where it is.
                } else if seen <= 0.0 {
                    // Hidden: it comes anew, its things in turn.
                    let wait = if was == 0 {
                        pace.come_wait
                    } else {
                        pace.swap_wait
                    };
                    body.queue = Queue::From(now + wait);
                    body.light = Tween::still(1.0);
                    body.seen
                        .retarget(now, 1.0, wait, pace.come, scale::EASE_OUT);
                } else {
                    // Caught leaving: back from where it is, at once, and the queue goes on.
                    body.queue.go_on(now);
                    for tween in [&mut body.light, &mut body.seen] {
                        tween.retarget(now, 1.0, Duration::ZERO, pace.come, scale::EASE_OUT);
                    }
                }
            } else if body.seen.target() > 0.0 {
                // What has come by now leaves together.
                body.queue.hold(now);
                body.light
                    .retarget(now, 0.0, Duration::ZERO, pace.light_out, scale::EASE_OUT);
                // To another body it leaves at once: the wait is for the light of a drawer that
                // shuts, and one between two bodies would stand empty meanwhile.
                let (wait, length) = if shown == 0 {
                    (pace.leave_wait, pace.leave)
                } else {
                    (Duration::ZERO, pace.swap)
                };
                body.seen.retarget(now, 0.0, wait, length, scale::EASE_IN);
            }
        }
        let (open, length) = if shown == 0 {
            (0.0, pace.turn_shut)
        } else {
            (1.0, pace.turn_open)
        };
        if self.turn.target() != open {
            self.turn
                .retarget(now, open, Duration::ZERO, length, scale::EASE_IN_OUT);
        }
        self.moving = true;
    }

    /// Everything is where it goes: nothing is kept that a frame at rest would have to work out.
    fn settle(&mut self) {
        for (at, body) in self.bodies.iter_mut().enumerate() {
            let items = body.items.get();
            *body = Body::still(self.plan.has(at + 1));
            body.items.set(items);
        }
        self.turn = Tween::still(f32::from(u8::from(self.plan.shown > 0)));
        self.due = None;
        self.moving = false;
    }

    /// Whether anything is still on its way at `now`.
    fn busy(&self, growth: Growth, now: Instant) -> bool {
        motion::enabled()
            && (self.due.is_some()
                || !self.height.resting(now)
                || !self.turn.resting(now)
                || self.bodies.iter().any(|body| {
                    !body.seen.resting(now)
                        || !body.light.resting(now)
                        || (body.seen.target() > 0.0
                            && matches!(body.queue, Queue::From(at)
                                if now < at + growth.queue(body.items.get())))
                }))
    }

    /// Whether anything of the body `at` (from 1) may be seen now.
    fn seen(&self, at: usize) -> bool {
        self.plan.has(at) || (self.moving && self.bodies[at - 1].seen.value(motion::flow()) > 0.0)
    }
}

impl<M> Drawer<'_, M> {
    /// Where a body may be seen: under the head, down to the lower edge.
    fn window(&self, bounds: Rectangle, head: Rectangle, moving: bool) -> Rectangle {
        // A card has its edge at the foot of the drawer: what is cut there keeps off it.
        let edge = if moving && self.of == Of::Card {
            standard::hair()
        } else {
            0.0
        };
        let top = head.y + head.height;
        // Inside the padding of a card the plate of the "more" line hangs past the controls.
        let side = if self.of == Of::Stay {
            scale::SPACE_1
        } else {
            0.0
        };
        Rectangle {
            x: bounds.x - side,
            y: top,
            width: bounds.width + 2.0 * side,
            height: (bounds.y + bounds.height - edge - top).max(0.0),
        }
    }

    /// The colour under the bodies.
    fn ground(&self) -> Color {
        self.ground.unwrap_or_else(|| {
            if matches!(self.of, Of::Card | Of::Stay) {
                crate::scheme::with(|look| look.colors.card)
            } else {
                unfold::ground().unwrap_or_else(crate::theme::panel)
            }
        })
    }
}

/// The arrow's cell in the head: a click there toggles.
fn arrow(head: Rectangle) -> Rectangle {
    Rectangle::new(
        Point::new(head.x, head.y),
        Size::new(chevron::CELL, head.height),
    )
}

/// Whether the body or the foot `at` is what the cursor is over: while the drawer moves the foot
/// goes over the body.
fn heard(
    plan: Plan,
    bodies: &[Layout<'_>],
    at: usize,
    window: Rectangle,
    cursor: mouse::Cursor,
) -> bool {
    let over_foot = plan
        .foot
        .is_some_and(|foot| cursor.is_over(bodies[foot - 1].bounds()));
    cursor.is_over(window) && (Some(at) == plan.foot || !over_foot)
}

impl<M> Widget<M, Theme, Renderer> for Drawer<'_, M> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new(self.plan(self.shown), self.children.len() - 1))
    }

    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
        let state = tree.state.downcast_mut::<State>();
        let bodies = self.children.len() - 1;
        let mut plan = self.plan(self.shown);
        if self.holds {
            plan.shown = state.plan.shown;
        }
        if state.bodies.len() != bodies || state.plan.foot != plan.foot {
            *state = State::new(plan, bodies);
        } else if state.plan != plan {
            state.go(plan, self.growth, self.of, self.by_hand);
        }
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.width(Length::Fill).max().width;
        let loose = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        let state = tree.state.downcast_mut::<State>();
        let mut nodes = Vec::with_capacity(self.children.len());
        for (at, (child, tree)) in self.children.iter_mut().zip(&mut tree.children).enumerate() {
            let node = if at == 0 || state.seen(at) {
                child.as_widget_mut().layout(tree, renderer, &loose)
            } else {
                layout::Node::new(Size::ZERO)
            };
            let top = nodes
                .first()
                .map_or(0.0, |head: &layout::Node| head.size().height + self.gap);
            nodes.push(node.move_to(Point::new(0.0, top)));
        }
        let head = nodes[0].size().height;
        // Whole points under the head: a drawer that ends between two would blur the edge of what is
        // under it. One that adds to what stands above it leaves that to the drawer they both lie in,
        // and a row at rest is as high as it is.
        let whole = match self.of {
            Of::Fold | Of::Card => true,
            Of::Stay => false,
            Of::List => state.moving,
        };
        let snap = |height: f32| if whole { height.round() } else { height };
        let foot = state.plan.foot.map(|at| (at, nodes[at].size().height));
        let whole = match state.plan.shown {
            0 => head,
            at => {
                let foot = foot.map_or(0.0, |(_, height)| height);
                head + snap(self.gap + nodes[at].size().height + foot)
            }
        };
        let height = if state.moving {
            let now = motion::flow();
            // What goes on past the last place seen is there at once.
            let most = head + state.room.max(0.0);
            let to = whole.min(most);
            if let Some((omega, wait)) = state.due.take() {
                if state.height.value(now) > most {
                    state.height = Spring::still(most);
                }
                state.height.retarget(now, to, omega, wait);
            } else if state.height.target() != to {
                state.height.aim(now, to);
            }
            if to < whole && state.height.resting(now) {
                whole
            } else {
                head + snap(state.height.value(now) - head).max(0.0)
            }
        } else {
            state.height = Spring::still(whole);
            whole
        };
        if let Some((at, foot)) = foot {
            nodes[at].move_to_mut(Point::new(0.0, height - foot));
        }
        layout::Node::with_children(Size::new(width, height), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let plan = state.plan;
        if let Some(head) = (layout.children().next()).filter(|_| self.on_toggle.is_some()) {
            state.stop.tell(arrow(head.bounds()), operation);
        }
        operation.traverse(&mut |operation| {
            for (at, ((child, layout), tree)) in self
                .children
                .iter_mut()
                .zip(layout.children())
                .zip(&mut tree.children)
                .enumerate()
            {
                if at == 0 || plan.has(at) {
                    child
                        .as_widget_mut()
                        .operate(tree, layout, renderer, operation);
                }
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
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.alt = modifiers.alt();
            }
            Event::Mouse(
                mouse::Event::ButtonPressed(mouse::Button::Left)
                | mouse::Event::ButtonReleased(mouse::Button::Left),
            ) => {
                state.clicked = (cursor.is_over(bounds) && !state.alt).then(motion::now);
                if self.by_hand && !state.alt {
                    unfold::touched();
                }
            }
            Event::Window(window::Event::RedrawRequested(_)) => {
                // Here the viewport is what the window shows; a drawer inside a drawer is drawn in
                // the clip of the outer one, which ends where the inner one ends now.
                let top = layout
                    .children()
                    .next()
                    .map_or(bounds.y, |head| head.bounds().y + head.bounds().height);
                state.room = viewport.y + viewport.height - top;
                if state.moving {
                    if state.busy(self.growth, motion::flow()) {
                        shell.request_redraw();
                    } else {
                        state.settle();
                    }
                    shell.invalidate_layout();
                }
                let gone = state.plan.shown == 0 && !state.moving;
                if gone != std::mem::replace(&mut state.gone, gone)
                    && gone
                    && let Some(on_shut) = &self.on_shut
                {
                    shell.publish(on_shut());
                }
            }
            _ => {}
        }
        let (plan, alt, moving) = (state.plan, state.alt, state.moving);

        let mut children = layout.children();
        let Some(head) = children.next() else {
            return;
        };
        let mouse = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        );
        let key = state.stop.pressed(event);
        // A key on the head is the hand too.
        let pressed = key
            || (focus::enter(event)
                && focus::has_quiet(|operation| {
                    let tree = &mut tree.children[0];
                    (self.children[0].as_widget_mut()).operate(tree, head, renderer, operation);
                }));
        if pressed && !alt {
            state.clicked = Some(motion::now());
        }
        if let Some(on_toggle) = &self.on_toggle
            && (key || (mouse && cursor.is_over(arrow(head.bounds()))))
        {
            shell.publish(on_toggle(Toggle {
                open: plan.shown == 0,
                all: alt,
            }));
            shell.capture_event();
            return;
        }
        let window = self.window(bounds, head.bounds(), moving);
        self.children[0].as_widget_mut().update(
            &mut tree.children[0],
            event,
            head,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        let bodies: Vec<Layout<'_>> = children.collect();
        for at in (1..=bodies.len()).filter(|at| plan.has(*at)) {
            // A body hears the mouse only where it is seen.
            let cursor = if heard(plan, &bodies, at, window, cursor) {
                cursor
            } else {
                cursor.levitate()
            };
            self.children[at].as_widget_mut().update(
                &mut tree.children[at],
                event,
                bodies[at - 1],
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
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let mut children = layout.children();
        let Some(head) = children.next() else {
            return mouse::Interaction::None;
        };
        if self.on_toggle.is_some() && cursor.is_over(arrow(head.bounds())) {
            return mouse::Interaction::Pointer;
        }
        let over_head = self.children[0].as_widget().mouse_interaction(
            &tree.children[0],
            head,
            cursor,
            viewport,
            renderer,
        );
        let state = tree.state.downcast_ref::<State>();
        let window = self.window(layout.bounds(), head.bounds(), state.moving);
        let bodies: Vec<Layout<'_>> = children.collect();
        (1..=bodies.len())
            .filter(|at| state.plan.has(*at) && heard(state.plan, &bodies, *at, window, cursor))
            .map(|at| {
                self.children[at].as_widget().mouse_interaction(
                    &tree.children[at],
                    bodies[at - 1],
                    cursor,
                    viewport,
                    renderer,
                )
            })
            .fold(over_head, mouse::Interaction::max)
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
        use iced::advanced::Renderer as _;
        let mut children = layout.children();
        let Some(head) = children.next() else {
            return;
        };
        let state = tree.state.downcast_ref::<State>();
        let cell = arrow(head.bounds());
        let side = chevron::CELL + scale::SPACE_1;
        let plate = Rectangle::new(
            Point::new(cell.center_x() - side / 2.0, cell.center_y() - side / 2.0),
            Size::new(side, side),
        );
        if state.stop.ring() {
            chosen::paint_focus_ring(renderer, plate, standard::Radius::Control.live());
        }
        // Under the mouse the arrow gets the hover plate of a key: it is the one place that folds.
        if self.on_toggle.is_some() && cursor.is_over(cell) {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: plate,
                    border: iced::Border {
                        radius: standard::Radius::Control.live().into(),
                        ..iced::Border::default()
                    },
                    ..renderer::Quad::default()
                },
                crate::theme::control_hover(),
            );
        }
        if self.of == Of::List && !state.moving {
            // At rest nothing of it is cut: a card has a shadow, a row a ring.
            if let Some(body) = children.next() {
                self.children[1].as_widget().draw(
                    &tree.children[1],
                    renderer,
                    theme,
                    style,
                    body,
                    cursor,
                    viewport,
                );
            }
            return;
        }
        let now = motion::flow();
        // A drawer at rest says so: its head may stand in the head of another one that moves, and the
        // arrow is not to turn with that.
        let turn = state.moving.then(|| state.turn.value(now));
        let bounds = layout.bounds();
        let below = bounds.y + bounds.height - head.bounds().y - head.bounds().height;
        unfold::turned(turn, || {
            unfold::headed(below.max(0.0), || {
                self.children[0].as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    head,
                    cursor,
                    viewport,
                );
            });
        });

        let window = self.window(bounds, head.bounds(), state.moving);
        if window.height < 0.5 {
            return;
        }
        let Some(clip) = window.intersection(viewport) else {
            return;
        };
        let bodies: Vec<Layout<'_>> = children.collect();
        let pace = self.growth.pace();
        let ground = self.ground();
        // The body that leaves lies under the one that comes, the foot over both.
        let mut order: Vec<usize> = (1..=bodies.len()).filter(|at| state.seen(*at)).collect();
        order.sort_by_key(|at| (Some(*at) == state.plan.foot, state.plan.has(*at)));
        for at in order {
            let body = &state.bodies[at - 1];
            let leaves = !state.plan.has(at);
            let (window, clip) = if state.moving && Some(at) == state.plan.foot {
                // Across the whole drawer: letters of the body are not cut in half by a narrow foot.
                let own = Rectangle {
                    x: window.x,
                    width: window.width,
                    ..bodies[at - 1].bounds()
                };
                let (Some(window), Some(clip)) =
                    (own.intersection(&window), own.intersection(&clip))
                else {
                    continue;
                };
                // The body goes on under the foot until the drawer is open.
                unfold::veil(renderer, window, clip, ground, 1.0);
                (window, clip)
            } else {
                (window, clip)
            };
            let seen = if state.moving {
                body.seen.value(now)
            } else {
                1.0
            };
            if seen <= 0.0 {
                continue;
            }
            // Things that come in turn rise by themselves; a body without them rises whole.
            let rise = if body.items.get() == 0 {
                pace.item_rise
            } else {
                pace.rise
            };
            let rise = if leaves { 0.0 } else { rise * (1.0 - seen) };
            let stage = state.moving.then(|| Stage {
                growth: self.growth,
                since: body.queue.since(now),
                light: body.light.value(now),
                ground,
                items: body.items.get(),
                next: 0,
            });
            let cursor = if leaves {
                mouse::Cursor::Unavailable
            } else {
                cursor
            };
            // The things are drawn `rise` lower: so is the place they must keep to.
            let place = Rectangle {
                y: clip.y - rise,
                ..clip
            };
            // A plate that is the body goes with the lower edge, its corners round all the way.
            let edge = state
                .moving
                .then(|| (bodies[at - 1].bounds(), window.y + window.height - rise));
            let mut counted = 0;
            renderer.with_layer(clip, |renderer| {
                counted = unfold::staged(stage, || {
                    renderer.with_translation(Vector::new(0.0, rise), |renderer| {
                        unfold::grounded(ground, || {
                            unfold::edged(edge, || {
                                self.children[at].as_widget().draw(
                                    &tree.children[at],
                                    renderer,
                                    theme,
                                    style,
                                    bodies[at - 1],
                                    cursor,
                                    &place,
                                );
                            });
                        });
                    });
                });
            });
            if stage.is_some() {
                body.items.set(counted);
            }
            if seen < 1.0 {
                unfold::veil(renderer, window, clip, ground, 1.0 - seen);
            }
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
        let plan = tree.state.downcast_ref::<State>().plan;
        let children: Vec<_> = self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
            .enumerate()
            .filter(|(at, _)| *at == 0 || plan.has(*at))
            .filter_map(|(_, ((child, tree), layout))| {
                child
                    .as_widget_mut()
                    .overlay(tree, layout, renderer, viewport, translation)
            })
            .collect();
        (!children.is_empty()).then(|| overlay::Group::with_children(children).overlay())
    }
}

impl<'a, M: 'a> From<Drawer<'a, M>> for Element<'a, M> {
    fn from(drawer: Drawer<'a, M>) -> Self {
        Element::new(drawer)
    }
}
