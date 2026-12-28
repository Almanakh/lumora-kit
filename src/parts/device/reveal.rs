//! A part shown at one place of a line only while the mouse is over the line: the remove key of a
//! device head. The line keeps an empty cell for it, so nothing moves when it comes.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};

/// `line`, and `part` at `right` points from the line's right end (its right edge there),
/// centred in the line's height, while the mouse is over the line (or always when `shown`).
pub(super) struct Reveal<'a, M> {
    /// `[line, part]`.
    children: [Element<'a, M>; 2],
    right: f32,
    shown: Option<bool>,
}

pub(super) fn reveal<'a, M>(
    line: impl Into<Element<'a, M>>,
    part: impl Into<Element<'a, M>>,
    right: f32,
    shown: Option<bool>,
) -> Reveal<'a, M> {
    Reveal {
        children: [line.into(), part.into()],
        right,
        shown,
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct State {
    over: bool,
}

impl<M> Reveal<'_, M> {
    fn seen(&self, tree: &Tree) -> bool {
        self.shown
            .unwrap_or_else(|| tree.state.downcast_ref::<State>().over)
    }
}

impl<M> Widget<M, Theme, Renderer> for Reveal<'_, M> {
    fn size(&self) -> Size<Length> {
        self.children[0].as_widget().size()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let [line, part] = &mut self.children;
        let line = line
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let size = line.size();
        let part = part.as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &layout::Limits::new(Size::ZERO, size),
        );
        let at = Point::new(
            (size.width - self.right - part.size().width).max(0.0),
            ((size.height - part.size().height) / 2.0).round(),
        );
        layout::Node::with_children(size, vec![line, part.move_to(at)])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let seen = self.seen(tree);
        operation.traverse(&mut |operation| {
            for (at, ((child, layout), tree)) in self
                .children
                .iter_mut()
                .zip(layout.children())
                .zip(&mut tree.children)
                .enumerate()
            {
                if at == 0 || seen {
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
        if let Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft) = event {
            let state = tree.state.downcast_mut::<State>();
            let over = cursor.is_over(layout.bounds());
            if over != state.over {
                state.over = over;
                shell.request_redraw();
            }
        }
        let seen = self.seen(tree);
        let mut layouts = layout.children();
        let (Some(line_at), Some(part_at)) = (layouts.next(), layouts.next()) else {
            return;
        };
        let [line, part] = &mut self.children;
        // The part lies over the line: it hears the mouse first.
        if seen {
            part.as_widget_mut().update(
                &mut tree.children[1],
                event,
                part_at,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        if shell.is_event_captured() {
            return;
        }
        let cursor = if seen && cursor.is_over(part_at.bounds()) {
            cursor.levitate()
        } else {
            cursor
        };
        line.as_widget_mut().update(
            &mut tree.children[0],
            event,
            line_at,
            cursor,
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
        let mut layouts = layout.children();
        let (Some(line_at), Some(part_at)) = (layouts.next(), layouts.next()) else {
            return mouse::Interaction::None;
        };
        if self.seen(tree) && cursor.is_over(part_at.bounds()) {
            return self.children[1].as_widget().mouse_interaction(
                &tree.children[1],
                part_at,
                cursor,
                viewport,
                renderer,
            );
        }
        self.children[0].as_widget().mouse_interaction(
            &tree.children[0],
            line_at,
            cursor,
            viewport,
            renderer,
        )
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
        let mut layouts = layout.children();
        let (Some(line_at), Some(part_at)) = (layouts.next(), layouts.next()) else {
            return;
        };
        self.children[0].as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            line_at,
            cursor,
            viewport,
        );
        if self.seen(tree) {
            self.children[1].as_widget().draw(
                &tree.children[1],
                renderer,
                theme,
                style,
                part_at,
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
        if self.seen(tree) {
            overlay::from_children(
                &mut self.children,
                tree,
                layout,
                renderer,
                viewport,
                translation,
            )
        } else {
            let [line, _] = &mut self.children;
            line.as_widget_mut().overlay(
                &mut tree.children[0],
                layout.children().next()?,
                renderer,
                viewport,
                translation,
            )
        }
    }
}

impl<'a, M: 'a> From<Reveal<'a, M>> for Element<'a, M> {
    fn from(reveal: Reveal<'a, M>) -> Self {
        Element::new(reveal)
    }
}
