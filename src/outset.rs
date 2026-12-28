//! A part whose plate grows outside the place it takes: the layout goes by the content, and the
//! plate around it (padding `by`) is drawn past its edges, as a focus ring is. A bare button in a
//! row of words keeps the row's width and still has room for its plate under the mouse.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Shell, Widget, mouse, overlay, renderer};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector};

/// `content` laid out `by` smaller on every side than it is: what it draws in its padding goes past
/// the place it takes. `content` itself must carry the padding `by` (a bare button's).
pub(crate) fn outset<'a, M: 'a>(content: impl Into<Element<'a, M>>, by: f32) -> Element<'a, M> {
    Element::new(Outset {
        content: content.into(),
        by: Vector::new(by, by),
    })
}

/// `content` laid out `by` smaller at the left and at the right than it is: what it draws there goes
/// past the place it takes, so it should have that much empty room at both sides. For a line of a
/// column whose words start where the words of its neighbours do, and whose plate goes `by` past the
/// column.
pub fn sideways<'a, M: 'a>(content: impl Into<Element<'a, M>>, by: f32) -> Element<'a, M> {
    Element::new(Outset {
        content: content.into(),
        by: Vector::new(by, 0.0),
    })
}

struct Outset<'a, M> {
    content: Element<'a, M>,
    by: Vector,
}

impl<M> Widget<M, Theme, Renderer> for Outset<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let grow = Size::new(self.by.x + self.by.x, self.by.y + self.by.y);
        let node = self.content.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::with_compression(
                limits.min() + grow,
                limits.max() + grow,
                limits.compression(),
            ),
        );
        let size = node.size();
        let own = Size::new(
            (size.width - grow.width).max(0.0),
            (size.height - grow.height).max(0.0),
        );
        layout::Node::with_children(own, vec![node.move_to(Point::new(-self.by.x, -self.by.y))])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(child) = layout.children().next() {
            self.content
                .as_widget_mut()
                .operate(&mut tree.children[0], child, renderer, operation);
        }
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
        if let Some(child) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                child,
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
        layout
            .children()
            .next()
            .map_or_else(Default::default, |child| {
                self.content.as_widget().mouse_interaction(
                    &tree.children[0],
                    child,
                    cursor,
                    viewport,
                    renderer,
                )
            })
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
        if let Some(child) = layout.children().next() {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                child,
                cursor,
                viewport,
            );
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
        let child = layout.children().next()?;
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            child,
            renderer,
            viewport,
            translation,
        )
    }
}
