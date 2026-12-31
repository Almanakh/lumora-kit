//! A part with a small state of its own: words typed and not yet a value, a list that is open, the
//! month a calendar shows. The application holds the value and hears only of its changes; what is
//! between two values stays in the tree of the window, as it does inside an `<input>`.
//!
//! The part is an ordinary view of its state: [`Stateful::view`] builds it from other parts,
//! [`Stateful::update`] answers their events. The view is built anew when the application's is, and
//! at once when the state changes, with no message to the application.

use std::cell::RefCell;

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, operation::Focusable, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::{Element, Event, Length, Rectangle, Size, Vector, keyboard, touch, window};

use crate::focus::{Hears, Walk};

/// A part that keeps `State` between two views of the application and is built from parts that say
/// `Event`; see the [module](self).
pub(crate) trait Stateful<'a, M>: 'a {
    type State: 'static;
    type Event: 'a;

    /// The state of a part that has just come to the window.
    fn begin(&self) -> Self::State;

    /// The application built its view anew: what it gives now meets what the part kept.
    fn renew(&self, _state: &mut Self::State) {}

    fn view(&self, state: &Self::State) -> Element<'a, Self::Event>;

    /// A part of the view said `event`.
    fn update(&self, state: &mut Self::State, event: Self::Event, shell: &mut Shell<'_, M>);

    /// An event of the window before the view hears it; `true` — the state changed. One the part
    /// takes for itself (`shell.capture_event()`) does not reach the view.
    fn hear(
        &self,
        _state: &mut Self::State,
        _heard: &Heard<'_>,
        _shell: &mut Shell<'_, M>,
    ) -> bool {
        false
    }

    /// The keyboard went from the part to another place; `true` — the state changed.
    fn left(&self, _state: &mut Self::State, _shell: &mut Shell<'_, M>) -> bool {
        false
    }
}

/// An event with what a part has to know to answer it.
pub(crate) struct Heard<'e> {
    pub event: &'e Event,
    /// The mouse is over the part.
    pub over: bool,
    /// Something in the part has the keyboard.
    pub focused: bool,
}

/// The element of `part`.
pub(crate) fn stateful<'a, M: 'a, P: Stateful<'a, M>>(part: P) -> Element<'a, M> {
    let content = RefCell::new(part.view(&part.begin()));
    Element::new(Living { part, content })
}

struct Living<'a, M, P: Stateful<'a, M>> {
    part: P,
    /// The view of the state. In a cell: the state is known when the tree is compared, and iced
    /// lends the widget for that only to read.
    content: RefCell<Element<'a, P::Event>>,
}

/// The state with what the wrapper itself has to remember.
struct Kept<S> {
    state: S,
    /// Something in the part had the keyboard at the last event.
    focused: bool,
    /// A key was pressed since the last frame. Tab moves the keyboard after the part has heard it, so
    /// the frame that follows is the first to show where it went.
    pressed: bool,
}

/// Whether anything `walk` goes over has the keyboard.
pub(crate) fn has_focus(walk: impl FnOnce(&mut dyn Operation)) -> bool {
    struct Find(bool);
    impl Operation for Find {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }

        fn focusable(
            &mut self,
            _id: Option<&iced::widget::Id>,
            _bounds: Rectangle,
            state: &mut dyn Focusable,
        ) {
            self.0 |= state.is_focused();
        }
    }
    let mut find = Find(false);
    walk(&mut Walk(&mut find, Hears::Every));
    find.0
}

/// Whether anything in `content` has the keyboard.
fn focused<E>(
    content: &mut Element<'_, E>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &iced::Renderer,
) -> bool {
    has_focus(|operation| {
        content
            .as_widget_mut()
            .operate(tree, layout, renderer, operation);
    })
}

/// Runs `inner` with a shell of the view's own and passes on to `shell` all but its events, which
/// are the answer.
pub(crate) fn within<M, E>(
    shell: &mut Shell<'_, M>,
    inner: impl FnOnce(&mut Shell<'_, E>),
) -> Vec<E> {
    let mut said = Vec::new();
    let mut own = Shell::new(&mut said);
    inner(&mut own);
    if own.is_event_captured() {
        shell.capture_event();
    }
    if own.is_layout_invalid() {
        shell.invalidate_layout();
    }
    if own.are_widgets_invalid() {
        shell.invalidate_widgets();
    }
    shell.request_redraw_at(own.redraw_request());
    shell.input_method_mut().merge(own.input_method());
    said
}

impl<'a, M: 'a, P: Stateful<'a, M>> Living<'a, M, P> {
    /// The view of the state as it is now, in place of the one before.
    fn rebuild(&self, tree: &mut Tree) {
        let kept = tree.state.downcast_ref::<Kept<P::State>>();
        let content = self.part.view(&kept.state);
        tree.diff_children(std::slice::from_ref(&content));
        *self.content.borrow_mut() = content;
    }
}

impl<'a, M: 'a, P: Stateful<'a, M>> Widget<M, iced::Theme, iced::Renderer> for Living<'a, M, P> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept<P::State>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept {
            state: self.part.begin(),
            focused: false,
            pressed: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&*self.content.borrow())]
    }

    fn diff(&self, tree: &mut Tree) {
        let kept = tree.state.downcast_mut::<Kept<P::State>>();
        self.part.renew(&mut kept.state);
        self.rebuild(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.borrow().as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.borrow().as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .get_mut()
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content.get_mut().as_widget_mut().operate(
            &mut tree.children[0],
            layout,
            renderer,
            operation,
        );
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
        let content = self.content.get_mut();
        let kept = tree.state.downcast_mut::<Kept<P::State>>();
        // Who has the keyboard is asked only where it can matter: a press and a key may move it, and
        // the frame after a key shows where Tab took it.
        let asks = match event {
            Event::Keyboard(keyboard::Event::KeyPressed { .. }) => {
                kept.pressed = true;
                true
            }
            Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::WheelScrolled { .. })
            | Event::Touch(touch::Event::FingerPressed { .. }) => true,
            Event::Window(window::Event::RedrawRequested(_)) => {
                std::mem::take(&mut kept.pressed) || kept.focused
            }
            _ => false,
        };
        let now = if asks {
            focused(content, &mut tree.children[0], layout, renderer)
        } else {
            kept.focused
        };
        let heard = Heard {
            event,
            over: cursor.is_over(layout.bounds()),
            focused: now,
        };
        let mut changed = self.part.hear(&mut kept.state, &heard, shell);
        if !shell.is_event_captured() {
            let said = within(shell, |shell| {
                content.as_widget_mut().update(
                    &mut tree.children[0],
                    event,
                    layout,
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                    viewport,
                );
            });
            changed |= !said.is_empty();
            for event in said {
                self.part.update(&mut kept.state, event, shell);
            }
        }
        if asks {
            let now = focused(content, &mut tree.children[0], layout, renderer);
            if kept.focused && !now {
                changed |= self.part.left(&mut kept.state, shell);
            }
            kept.focused = now;
        }
        if changed {
            self.rebuild(tree);
            shell.invalidate_layout();
            shell.request_redraw();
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
        self.content.borrow().as_widget().mouse_interaction(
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
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.borrow().as_widget().draw(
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
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, iced::Theme, iced::Renderer>> {
        let Tree {
            state, children, ..
        } = tree;
        let content = self.content.get_mut().as_widget_mut().overlay(
            &mut children[0],
            layout,
            renderer,
            viewport,
            translation,
        )?;
        Some(overlay::Element::new(Box::new(Above {
            part: &self.part,
            state: &mut state.downcast_mut::<Kept<P::State>>().state,
            content,
            said: std::marker::PhantomData,
        })))
    }
}

/// The messages a part says, for a layer that says none of its own.
type Said<'a, M> = std::marker::PhantomData<(&'a (), fn() -> M)>;

/// What the view shows over the window: its events come to the part too.
struct Above<'b, 'a, M, P: Stateful<'a, M>> {
    part: &'b P,
    state: &'b mut P::State,
    content: overlay::Element<'b, P::Event, iced::Theme, iced::Renderer>,
    said: Said<'a, M>,
}

impl<'a, M: 'a, P: Stateful<'a, M>> overlay::Overlay<M, iced::Theme, iced::Renderer>
    for Above<'_, 'a, M, P>
{
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        self.content.as_overlay_mut().layout(renderer, bounds)
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.content
            .as_overlay()
            .draw(renderer, theme, style, layout, cursor);
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_overlay_mut()
            .operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
    ) {
        let said = within(shell, |shell| {
            self.content
                .as_overlay_mut()
                .update(event, layout, cursor, renderer, clipboard, shell);
        });
        if said.is_empty() {
            return;
        }
        for event in said {
            self.part.update(self.state, event, shell);
        }
        // The view under the layer is lent to it: it is built anew with the whole window.
        shell.invalidate_widgets();
        shell.request_redraw();
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content
            .as_overlay()
            .mouse_interaction(layout, cursor, renderer)
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &iced::Renderer,
    ) -> Option<overlay::Element<'c, M, iced::Theme, iced::Renderer>> {
        let content = self.content.as_overlay_mut().overlay(layout, renderer)?;
        Some(overlay::Element::new(Box::new(Above {
            part: self.part,
            state: &mut *self.state,
            content,
            said: std::marker::PhantomData,
        })))
    }

    fn index(&self) -> f32 {
        self.content.as_overlay().index()
    }
}
