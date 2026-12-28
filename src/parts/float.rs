//! A window that floats over the panels of the program and is moved by hand: the settings of one thing
//! that stay open while the work goes on beside them. Unlike a [`dialog`](super::dialog) it covers
//! nothing but its own place and asks for no answer: whatever is around it takes the mouse as before.
//!
//! - **It is held by its right bottom corner** ([`Corner`]). A window that grows or folds does so to the
//!   left and up, a program that is resized takes it along.
//! - **It is always whole inside** the place it floats over. With no room for it at its corner it moves
//!   in, and the corner is not forgotten: with the room back it stands where it stood.
//! - **The hand takes it by its [`head`]**, anywhere no other part takes the press: the strip from the
//!   top of the window to the foot of the head, from side to side. A window with no head stands still.
//! - **A hand that already leads something over the panels** meets no window: what it holds goes on under
//!   it and may be let go there.
//! - Esc puts it back where the hand took it. A hold ends as every other one ([`crate::hand`]).
//!
//! The frame is the content's: usually [`surface::float_framed`](super::surface::float_framed).

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Id, Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::widget::container;
use iced::{
    Element, Event, Length, Point, Rectangle, Size, Theme, Vector, keyboard, mouse, window,
};

use crate::hand::{End, Hand, Words};

/// Where the window stands: how far its right bottom corner is from that of the place it floats over.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Corner {
    /// From the right edge.
    pub right: f32,
    /// From the bottom edge.
    pub bottom: f32,
}

impl Corner {
    /// The left top corner of a window of `size` in `place`, whole inside.
    fn stands(self, size: Size, place: Size) -> Point {
        Point::new(
            (place.width - self.right - size.width).clamp(0.0, (place.width - size.width).max(0.0)),
            (place.height - self.bottom - size.height)
                .clamp(0.0, (place.height - size.height).max(0.0)),
        )
    }

    /// The corner of a window of `size` that stands at `at` in `place`.
    fn of(at: Point, size: Size, place: Size) -> Self {
        Self {
            right: place.width - at.x - size.width,
            bottom: place.height - at.y - size.height,
        }
    }
}

/// `window` over a place, at `corner`; it fills the place and lets the mouse through beside the window,
/// so it lies in a `stack!` over the panels. `on_move` hears of the new corner once, when the hand lets
/// the window go; keep it and give it back as `corner`.
#[doc(alias("floating_window", "draggable"))]
pub fn float<'a, M: 'a>(
    window: impl Into<Element<'a, M>>,
    corner: Corner,
    on_move: impl Fn(Corner) -> M + 'a,
) -> Element<'a, M> {
    Element::new(Float {
        window: window.into(),
        corner,
        on_move: Box::new(on_move),
    })
}

/// The part of the window the hand moves it by, anywhere inside [`float()`].
pub fn head<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    container(content).id(Id::new(HEAD)).into()
}

const HEAD: &str = "float-head";

struct Float<'a, M> {
    window: Element<'a, M>,
    corner: Corner,
    on_move: Box<dyn Fn(Corner) -> M + 'a>,
}

/// A button that went down beside the window: what it holds is not the window's.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Away {
    #[default]
    No,
    Down,
    /// It has come up; what lies under the window is yet to hear of that very event.
    Up,
}

#[derive(Debug, Default)]
struct State {
    away: Away,
    hand: Hand,
    /// Where the mouse took the window, from the window's own corner.
    grip: Vector,
    /// Where the window stands while it is held; `None` — at the corner it was given.
    held: Option<Corner>,
    moved: bool,
    /// The foot of the head, from the top of the window.
    head: f32,
}

/// Finds the foot of the head.
struct Foot(f32);

impl Operation for Foot {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        if id == Some(&Id::new(HEAD)) {
            self.0 = bounds.y + bounds.height;
        }
    }
}

/// The strip of `window` the hand takes.
fn grip(window: Rectangle, head: f32) -> Rectangle {
    Rectangle {
        height: head,
        ..window
    }
}

impl<M> Widget<M, Theme, iced::Renderer> for Float<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.window)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.window));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let place = limits.max();
        let window = self.window.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, place),
        );
        let mut foot = Foot(0.0);
        self.window.as_widget_mut().operate(
            &mut tree.children[0],
            Layout::new(&window),
            renderer,
            &mut foot,
        );
        let state = tree.state.downcast_mut::<State>();
        state.head = foot.0;
        let corner = state.held.unwrap_or(self.corner);
        let at = corner.stands(window.size(), place);
        layout::Node::with_children(place, vec![window.move_to(at)])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let Some(window) = layout.children().next() else {
            return;
        };
        operation.traverse(&mut |operation| {
            self.window
                .as_widget_mut()
                .operate(&mut tree.children[0], window, renderer, operation);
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
        let Some(window) = layout.children().next() else {
            return;
        };
        let state = tree.state.downcast_mut::<State>();
        let over = cursor.is_over(window.bounds());
        state.away = match (state.away, event) {
            (Away::No, Event::Mouse(mouse::Event::ButtonPressed(_)))
                if !over && !state.hand.holds() =>
            {
                Away::Down
            }
            (Away::Down, Event::Mouse(mouse::Event::ButtonReleased(_))) => Away::Up,
            (Away::Up, _) | (_, Event::Window(window::Event::Unfocused)) => Away::No,
            (away, _) => away,
        };
        let cursor = if state.away == Away::No {
            cursor
        } else {
            cursor.levitate()
        };
        // The words are said here: what the window tells of is a place, not a share of a range.
        let silent = |_: f32| Words {
            back: None,
            release: None,
            cancel: None,
        };
        let end = state.hand.end(event, shell, silent);
        if matches!(end, End::Done | End::Lost) {
            let held = state.held.take();
            let away = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
            if away {
                shell.invalidate_layout();
            } else if let Some(corner) = held.filter(|_| state.moved) {
                shell.publish((self.on_move)(corner));
            }
        }
        if matches!(end, End::Done | End::Echo) {
            return;
        }
        if state.hand.holds()
            && let Event::Mouse(mouse::Event::CursorMoved { position }) = event
        {
            let place = layout.bounds();
            let size = window.bounds().size();
            let at = *position - state.grip - Vector::new(place.x, place.y);
            // Past an edge the window waits there, and the hand that comes back finds it.
            let at = Corner::of(at, size, place.size()).stands(size, place.size());
            let corner = Corner::of(at, size, place.size());
            if state.held != Some(corner) {
                state.held = Some(corner);
                state.moved = true;
                shell.invalidate_layout();
                shell.request_redraw();
            }
            shell.capture_event();
            return;
        }
        self.window.as_widget_mut().update(
            &mut tree.children[0],
            event,
            window,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        let Event::Mouse(event) = event else {
            return;
        };
        if shell.is_event_captured() || !cursor.is_over(window.bounds()) {
            return;
        }
        let state = tree.state.downcast_mut::<State>();
        if let mouse::Event::ButtonPressed(mouse::Button::Left) = event
            && let Some(at) = cursor.position_over(grip(window.bounds(), state.head))
        {
            let place = layout.bounds();
            let stands = window.bounds().position() - Vector::new(place.x, place.y);
            state.hand.take(0.0, 0.0);
            state.grip = at - window.bounds().position();
            state.moved = false;
            state.held = Some(Corner::of(stands, window.bounds().size(), place.size()));
            shell.request_redraw();
        }
        // The window is not a hole: what lies under it hears of no press and no wheel over it.
        if matches!(
            event,
            mouse::Event::ButtonPressed(_) | mouse::Event::WheelScrolled { .. }
        ) {
            shell.capture_event();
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
        if state.hand.holds() {
            return mouse::Interaction::Grabbing;
        }
        // `None` is what lets a `stack!` show the mouse to the layers below.
        if state.away != Away::No {
            return mouse::Interaction::None;
        }
        let Some(window) = layout.children().next() else {
            return mouse::Interaction::None;
        };
        let inside = self.window.as_widget().mouse_interaction(
            &tree.children[0],
            window,
            cursor,
            viewport,
            renderer,
        );
        if inside != mouse::Interaction::None {
            inside
        } else if cursor.is_over(grip(window.bounds(), state.head)) {
            mouse::Interaction::Grab
        } else if cursor.is_over(window.bounds()) {
            // Not `None`: a `stack!` would show the mouse to what lies under the window.
            mouse::Interaction::Idle
        } else {
            mouse::Interaction::None
        }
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
        if let Some(window) = layout.children().next() {
            self.window.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                window,
                cursor,
                viewport,
            );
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
        self.window.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.children().next()?,
            renderer,
            viewport,
            translation,
        )
    }
}

#[cfg(test)]
mod tests;
