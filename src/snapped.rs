//! A part drawn on whole screen pixels wherever the layout put it: a frame that lies at 330.55 points
//! (a line of 13 × 1.3 above it) is smeared over two half-transparent rows at 125 %. The part is
//! moved by less than a pixel as a whole — its frame, words, caret and selection — to the nearest
//! whole pixel of its top left corner, and the mouse is moved with it, so a press lands where the
//! part is seen. The layout does not change.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse};

/// `content` drawn with its top left corner on a whole screen pixel.
pub(crate) fn snapped<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    Element::new(Snapped {
        content: content.into(),
    })
}

struct Snapped<'a, M> {
    content: Element<'a, M>,
}

/// How far `bounds` moves so that its top left corner lies on a whole screen pixel (under one).
fn offset(bounds: Rectangle) -> Vector {
    Vector::new(
        crate::standard::snap(bounds.x) - bounds.x,
        crate::standard::snap(bounds.y) - bounds.y,
    )
}

impl<M> iced::advanced::Widget<M, Theme, Renderer> for Snapped<'_, M> {
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget_mut().layout(tree, renderer, limits)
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
            .operate(tree, layout, renderer, operation);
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
        let by = offset(layout.bounds());
        self.content.as_widget_mut().update(
            tree,
            event,
            layout,
            cursor - by,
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
        let by = offset(layout.bounds());
        self.content
            .as_widget()
            .mouse_interaction(tree, layout, cursor - by, viewport, renderer)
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
        let by = offset(layout.bounds());
        renderer.with_translation(by, |renderer| {
            self.content.as_widget().draw(
                tree,
                renderer,
                theme,
                style,
                layout,
                cursor - by,
                &(*viewport - by),
            );
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        let by = offset(layout.bounds());
        self.content
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation + by)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A field put at a fraction of a point is drawn as the same field on the whole pixel next to
    /// it: at 125 % 3.3 points is pixel 4.125, and the field is drawn as at 3.2 (pixel 4).
    #[test]
    fn a_part_at_a_fraction_is_drawn_on_the_whole_pixel() {
        let at = |top: f32| {
            let view: Element<'static, ()> = iced::widget::container(
                crate::parts::field::field::<()>("Name", "Bounce").on_input(|_| ()),
            )
            .width(120.0)
            .padding(iced::Padding {
                top,
                ..iced::Padding::ZERO
            })
            .into();
            crate::testing::pixels(view, Size::new(120.0, 40.0), 1.25)
        };
        assert_eq!(at(3.3), at(3.2), "a field at 3.3 points is drawn as at 3.2");
    }
}
