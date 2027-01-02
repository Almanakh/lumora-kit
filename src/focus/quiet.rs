//! Stops of Tab that only [`keyboard`](super::keyboard) hears of.
//!
//! A link, a row of a list, the head of a fold are pressed with the mouse, and in a browser each of
//! them is a stop. An application that moves the focus itself has a chain without them, and
//! puts [`press`](super::press) around the ones it wants. So they are told apart: a walk for the
//! focusable parts of a window does not see a quiet stop, the wrapper does.

use std::any::Any;

use iced::advanced::widget::operation::{Focusable, Scrollable, TextInput};
use iced::advanced::widget::{Id, Operation};
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Padding, Rectangle, Vector, mouse, touch};

use super::{Press, State};

/// `content` as a quiet stop with the kit's ring, `outset` outside of it; Enter says `on_press`.
pub(crate) fn quiet<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    on_press: Option<M>,
    radius: f32,
    outset: Padding,
) -> Element<'a, M> {
    Element::new(Press {
        content: content.into(),
        on_press,
        radius,
        id: None,
        first: false,
        outset,
        quiet: true,
    })
}

impl State {
    /// Says that this is the state of a quiet stop at `bounds`.
    pub(crate) fn tell(&mut self, bounds: Rectangle, operation: &mut dyn Operation) {
        operation.custom(None, bounds, self);
    }

    /// Whether the ring is drawn.
    pub(crate) fn ring(&self) -> bool {
        self.focused
    }

    /// Whether `event` presses the part. A press of the mouse anywhere takes the focus off it.
    pub(crate) fn pressed(&mut self, event: &Event) -> bool {
        match event {
            _ if enter(event) => self.focused,
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                self.focused = false;
                false
            }
            _ => false,
        }
    }
}

/// [`State::tell`] for a part that keeps whether it is `focused` among the rest of its state.
pub(crate) fn tell(focused: &mut bool, bounds: Rectangle, operation: &mut dyn Operation) {
    let mut stop = State { focused: *focused };
    stop.tell(bounds, operation);
    *focused = stop.focused;
}

/// Whether `event` is the key that presses a part.
pub(crate) fn enter(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Enter),
            repeat: false,
            ..
        })
    )
}

/// Whether a quiet stop that `walk` goes over has the focus.
pub(crate) fn has_quiet(walk: impl FnOnce(&mut dyn Operation)) -> bool {
    struct Find(bool);
    impl Operation for Find {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }

        fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
            self.0 |= (state.downcast_ref::<State>()).is_some_and(|stop| stop.focused);
        }
    }
    let mut find = Find(false);
    walk(&mut find);
    find.0
}

/// Whether `event` is the one before a picture of the window.
pub(crate) fn is_frame(event: &Event) -> bool {
    matches!(
        event,
        Event::Window(iced::window::Event::RedrawRequested(_))
    )
}

/// Whether a stop that `walk` goes over has the focus, a quiet one or any other (`:focus-within`).
pub(crate) fn within(walk: impl FnOnce(&mut dyn Operation)) -> bool {
    struct Find(bool);
    impl Operation for Find {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            if !self.0 {
                operate(self);
            }
        }

        fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
            self.0 |= state.is_focused();
        }
    }
    let mut find = Find(false);
    walk(&mut Walk(&mut find, Hears::Every));
    find.0
}

/// What a walk on its way through hears of the stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hears {
    /// The quiet ones as all the others: for the wrapper.
    Every,
    /// None that is quiet: what has a stop of its own around it is one stop, not two.
    Loud,
    /// None at all.
    None,
}

/// The walk of `0`, which hears of the stops `1`.
pub(crate) struct Walk<'o>(pub &'o mut dyn Operation, pub Hears);

impl Operation for Walk<'_> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let hears = self.1;
        (self.0).traverse(&mut |operation| operate(&mut Walk(operation, hears)));
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        self.0.container(id, bounds);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        (self.0).scrollable(id, bounds, content_bounds, translation, state);
    }

    fn text(&mut self, id: Option<&Id>, bounds: Rectangle, text: &str) {
        self.0.text(id, bounds, text);
    }

    fn text_input(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn TextInput) {
        if self.1 != Hears::None {
            self.0.text_input(id, bounds, state);
        }
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if self.1 != Hears::None {
            self.0.focusable(id, bounds, state);
        }
    }

    fn custom(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        match (state.downcast_mut::<State>(), self.1) {
            (Some(stop), Hears::Every) => self.0.focusable(id, bounds, stop),
            (Some(_), _) => {}
            (None, _) => self.0.custom(id, bounds, state),
        }
    }
}
