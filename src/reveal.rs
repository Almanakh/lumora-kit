//! A row with quiet buttons: the top layer (for example the "×" of a list row) is visible under the
//! mouse **and when keyboard focus is in the row**, on any of its parts or on the top layer itself.
//! `iced::widget::hover` shows the layer only under the mouse and when focus is in the layer itself,
//! so a keyboard user standing on the row would never see the "×".
//!
//! Delete while focus is in the row sends `on_delete`: remove what the row shows. The row takes the
//! key itself (before the parts inside it), so Delete does not reach the application and remove
//! whatever is selected elsewhere.
//!
//! The top layer lies over the row across its full width; its parts must sit in a place that the row
//! keeps empty (for example a reserved width on the right), so it needs no drawing layer of its own.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::operation::{Operation, focusable, text_input};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, keyboard, mouse};

/// A row `base` with a top layer `top`; built by chaining and turned into an element with `into()`.
pub struct Reveal<'a, M> {
    base: Element<'a, M>,
    top: Element<'a, M>,
    on_delete: Option<M>,
}

/// A row `base` over which `top` is visible under the mouse and on focus.
pub fn reveal<'a, M>(
    base: impl Into<Element<'a, M>>,
    top: impl Into<Element<'a, M>>,
) -> Reveal<'a, M> {
    Reveal {
        base: base.into(),
        top: top.into(),
        on_delete: None,
    }
}

impl<M> Reveal<'_, M> {
    /// The message sent by Delete while focus is in the row.
    #[must_use]
    pub fn on_delete(self, message: M) -> Self {
        Self {
            on_delete: Some(message),
            ..self
        }
    }
}

impl<'a, M: Clone + 'a> From<Reveal<'a, M>> for Element<'a, M> {
    fn from(reveal: Reveal<'a, M>) -> Self {
        Element::new(reveal)
    }
}

/// Whether `event` can move keyboard focus: a key, a button or a touch; not the mouse moving, the
/// wheel or a window frame.
fn moves_focus(event: &Event) -> bool {
    match event {
        Event::Keyboard(_) | Event::Touch(_) => true,
        Event::Mouse(mouse) => matches!(
            mouse,
            mouse::Event::ButtonPressed(_) | mouse::Event::ButtonReleased(_)
        ),
        _ => false,
    }
}

#[derive(Default)]
struct State {
    /// Keyboard focus is on some part of the row or layer. Kept in the widget tree, not in the widget:
    /// the view is rebuilt after every message, while the focus of the parts remains.
    focused: bool,
    /// The mouse was over the row in the last drawn frame.
    hovered: bool,
}

/// What the focus probe saw in a row: whether a part holds focus and whether it is a text field.
#[derive(Default)]
struct Probe {
    focused: bool,
    typing: bool,
    /// The widget being visited announced itself as a text input (it does so just before `focusable`).
    text: bool,
}

impl Operation for Probe {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text_input(
        &mut self,
        _id: Option<&iced::widget::Id>,
        _bounds: Rectangle,
        _state: &mut dyn text_input::TextInput,
    ) {
        self.text = true;
    }

    fn focusable(
        &mut self,
        _id: Option<&iced::widget::Id>,
        _bounds: Rectangle,
        state: &mut dyn focusable::Focusable,
    ) {
        if state.is_focused() {
            self.focused = true;
            self.typing |= self.text;
        }
        self.text = false;
    }
}

impl<M> Reveal<'_, M> {
    /// Whether keyboard focus is inside the row, and whether it sits in a text field (which keeps
    /// Delete for itself).
    fn probe(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer) -> (bool, bool) {
        let mut probe = Probe::default();
        {
            let children = [&mut self.base, &mut self.top]
                .into_iter()
                .zip(layout.children().zip(&mut tree.children));
            for (child, (layout, tree)) in children {
                child
                    .as_widget_mut()
                    .operate(tree, layout, renderer, &mut probe);
            }
        }
        (probe.focused, probe.typing)
    }

    fn any_focused(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer) -> bool {
        self.probe(tree, layout, renderer).0
    }
}

impl<M: Clone> Widget<M, Theme, Renderer> for Reveal<'_, M> {
    fn size(&self) -> Size<Length> {
        self.base.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.base.as_widget().size_hint()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.base), Tree::new(&self.top)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.base, &self.top]);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let base = self
            .base
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let top = self.top.as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &layout::Limits::new(Size::ZERO, base.size()),
        );
        layout::Node::with_children(base.size(), vec![base, top])
    }

    /// Focus traversal (Tab) goes through the row, then the layer: "×" comes after the toggle. After an
    /// operation the row checks again for focus, so the layer is visible from the same frame.
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let children = [&mut self.base, &mut self.top]
            .into_iter()
            .zip(layout.children().zip(&mut tree.children));
        for (child, (layout, tree)) in children {
            child
                .as_widget_mut()
                .operate(tree, layout, renderer, operation);
        }
        let focused = self.any_focused(tree, layout, renderer);
        tree.state.downcast_mut::<State>().focused = focused;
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
        let over = cursor.is_over(layout.bounds());
        // Delete with focus in the row removes it; with Ctrl, Shift or Alt the key is not ours.
        if let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event
            && *key == keyboard::Key::Named(keyboard::key::Named::Delete)
            && modifiers.is_empty()
            && let Some(message) = self.on_delete.clone()
            && let (true, false) = self.probe(tree, layout, renderer)
        {
            shell.publish(message);
            shell.capture_event();
            return;
        }
        let (visible, hovered) = {
            let state = tree.state.downcast_ref::<State>();
            (over || state.focused, state.hovered)
        };
        let mut children = layout.children().zip(&mut tree.children);
        let (Some((base_layout, base_tree)), Some((top_layout, top_tree))) =
            (children.next(), children.next())
        else {
            return;
        };
        // An invisible layer takes no presses; mouse movement and release still reach it, so that a
        // layer button does not stay stuck pressed when the mouse has left.
        if visible
            || matches!(
                event,
                Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::ButtonReleased(_))
            )
        {
            self.top.as_widget_mut().update(
                top_tree, event, top_layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
        if !shell.is_event_captured() {
            self.base.as_widget_mut().update(
                base_tree,
                event,
                base_layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        // Parts inside may have dropped or taken focus (Esc, a click elsewhere): the layer follows.
        // Only a key, a press or a touch moves focus; the mouse moving over a list of rows, the wheel
        // and a frame do not, and need no walk through every row's parts.
        if moves_focus(event) {
            let focused = self.any_focused(tree, layout, renderer);
            let state = tree.state.downcast_mut::<State>();
            if focused != state.focused {
                state.focused = focused;
                shell.request_redraw();
            }
        }
        let state = tree.state.downcast_mut::<State>();
        if matches!(
            event,
            Event::Window(iced::window::Event::RedrawRequested(_))
        ) {
            state.hovered = over;
        } else if hovered != over {
            shell.request_redraw();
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
        let visible = cursor.is_over(layout.bounds()) || tree.state.downcast_ref::<State>().focused;
        let mut children = layout.children().zip(&tree.children);
        let (Some((base_layout, base_tree)), Some((top_layout, top_tree))) =
            (children.next(), children.next())
        else {
            return mouse::Interaction::None;
        };
        let top = if visible {
            self.top
                .as_widget()
                .mouse_interaction(top_tree, top_layout, cursor, viewport, renderer)
        } else {
            mouse::Interaction::None
        };
        if top == mouse::Interaction::None {
            self.base.as_widget().mouse_interaction(
                base_tree,
                base_layout,
                cursor,
                viewport,
                renderer,
            )
        } else {
            top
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
        let mut children = layout.children().zip(&tree.children);
        let Some((base_layout, base_tree)) = children.next() else {
            return;
        };
        self.base.as_widget().draw(
            base_tree,
            renderer,
            theme,
            style,
            base_layout,
            cursor,
            viewport,
        );
        let visible = cursor.is_over(layout.bounds()) || tree.state.downcast_ref::<State>().focused;
        if visible && let Some((top_layout, top_tree)) = children.next() {
            self.top.as_widget().draw(
                top_tree, renderer, theme, style, top_layout, cursor, viewport,
            );
        }
    }

    // Tooltips of the parts (`tip`) are overlays above the window: always for the row, for the layer
    // only when it is visible.
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        let mut children = layout.children().zip(tree.children.iter_mut());
        let (base_layout, base_tree) = children.next()?;
        let (top_layout, top_tree) = children.next()?;
        if let Some(base) = self.base.as_widget_mut().overlay(
            base_tree,
            base_layout,
            renderer,
            viewport,
            translation,
        ) {
            return Some(base);
        }
        self.top
            .as_widget_mut()
            .overlay(top_tree, top_layout, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests {
    use iced::keyboard::Modifiers;
    use iced::keyboard::key::{Named, NativeCode, Physical};
    use iced::{Color, Point};

    use super::*;
    use crate::parts::{controls, knob};
    use crate::testing::touch::{press, release, run};

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Delete,
        Typed(String),
        Set(f32),
    }

    fn delete() -> (Event, Point) {
        let key = keyboard::Key::Named(Named::Delete);
        let event = Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: Physical::Unidentified(NativeCode::Unidentified),
            location: keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat: false,
        });
        (event, Point::new(20.0, 20.0))
    }

    fn row_of<'a>(base: impl Into<Element<'a, Msg>>) -> Element<'a, Msg> {
        reveal(base, iced::widget::Space::new())
            .on_delete(Msg::Delete)
            .into()
    }

    /// Focus in the rename field: Delete belongs to the field, the row stays.
    #[test]
    fn delete_in_a_text_field_does_not_remove_the_row() {
        let field = controls::text_input("name", "abc").on_input(Msg::Typed);
        let at = Point::new(20.0, 20.0);
        let got = run(
            row_of(field),
            Size::new(120.0, 40.0),
            &[press(at), release(at), delete()],
        );
        assert!(!got.contains(&Msg::Delete), "{got:?}");
    }

    /// Focus on a plain part of the row (a knob): Delete removes the row.
    #[test]
    fn delete_with_focus_on_another_part_removes_the_row() {
        let part = knob::knob(0.5, Color::WHITE).on_change(Msg::Set);
        let at = Point::new(23.0, 23.0);
        let got = run(
            row_of(part),
            Size::new(120.0, 46.0),
            &[press(at), release(at), delete()],
        );
        assert!(got.contains(&Msg::Delete), "{got:?}");
    }
}
