//! A part that takes the mouse in more room than its plate: `::before { inset: -4px 0 }` of a small
//! button in the web. The plate stays as it is drawn, and a hand that comes from the edge of the
//! window need not aim for it.

use crate::light::world::filled;
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Shell, Widget, mouse, overlay, renderer};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector};

/// `content` in the middle of a place `height` high: the mouse over it or under it is on it. A row
/// of small tabs in the last line of a window takes a press on the last pixel of the screen. In a box
/// of one thing it is that thing the mouse is brought to.
pub fn tall<'a, M: 'a>(content: impl Into<Element<'a, M>>, height: f32) -> Element<'a, M> {
    Element::new(Tall {
        content: content.into(),
        height,
    })
}

struct Tall<'a, M> {
    content: Element<'a, M>,
    height: f32,
}

/// The mouse over or under `inner`, in its place `outer`, is at the nearest point of `inner`.
fn brought(cursor: mouse::Cursor, outer: Rectangle, inner: Rectangle) -> mouse::Cursor {
    let near = |at: Point| {
        if !outer.contains(at) || inner.height < 1.0 {
            return at;
        }
        // Half a point inside: the lower edge of a box is not of it.
        let low = (inner.y + inner.height - 0.5).max(inner.y);
        Point::new(at.x, at.y.min(low).max(inner.y))
    };
    match cursor {
        mouse::Cursor::Available(at) => mouse::Cursor::Available(near(at)),
        mouse::Cursor::Levitating(at) => mouse::Cursor::Levitating(near(at)),
        mouse::Cursor::Unavailable => mouse::Cursor::Unavailable,
    }
}

impl<M> Widget<M, Theme, Renderer> for Tall<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(
            self.content.as_widget().size().width,
            Length::Fixed(self.height),
        )
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let limits = limits.height(Length::Fixed(self.height)).loose();
        let node = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &limits);
        let size = node.size();
        let top = ((self.height - size.height) / 2.0).max(0.0);
        layout::Node::with_children(
            Size::new(size.width, self.height),
            vec![node.move_to(Point::new(0.0, top))],
        )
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
                brought(cursor, layout.bounds(), filled(child)),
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
                    brought(cursor, layout.bounds(), filled(child)),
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
                brought(cursor, layout.bounds(), filled(child)),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::tab;
    use crate::testing::touch;
    use iced::widget::{column, mouse_area, space};

    const ROOM: Size = Size::new(200.0, 40.0);

    #[derive(Debug, Clone, PartialEq)]
    enum Said {
        Tab,
        Over,
    }

    /// Above a line 20 high at the foot of the window something else takes the press.
    fn view() -> Element<'static, Said> {
        column![
            mouse_area(space().width(Length::Fill).height(20.0)).on_press(Said::Over),
            tall(
                tab::text("History", false)
                    .size(crate::form::Size::Sm)
                    .on_press(Said::Tab),
                20.0
            ),
        ]
        .into()
    }

    /// The whole height of the line is the tab, to the last pixel of the window, and nothing past it.
    #[test]
    fn a_press_over_or_under_the_plate_is_on_it() {
        for (y, says) in [
            (39.9, vec![Said::Tab]),
            (30.0, vec![Said::Tab]),
            (20.1, vec![Said::Tab]),
            (19.9, vec![Said::Over]),
        ] {
            let at = Point::new(20.0, y);
            let said = touch::run(
                view(),
                ROOM,
                &[touch::moved(at), touch::press(at), touch::release(at)],
            );
            assert_eq!(said, says, "{y}");
        }
        let beside = Point::new(180.0, 30.0);
        let said = touch::run(view(), ROOM, &[touch::moved(beside), touch::press(beside)]);
        assert_eq!(said, [], "only over and under it, not at its sides");
    }

    /// The plate is drawn as without the place around it: in the middle, no taller.
    #[test]
    fn the_plate_keeps_its_size() {
        let shot = |view: Element<'static, ()>| crate::testing::pixels(view, ROOM, 1.0);
        let chip = || tab::text::<()>("History", true).size(crate::form::Size::Sm);
        let in_a_row = iced::widget::container(chip()).center_y(40.0);
        assert_eq!(shot(tall(chip(), 40.0)), shot(in_a_row.into()));
    }
}
