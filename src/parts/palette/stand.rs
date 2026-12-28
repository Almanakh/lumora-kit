//! What stands in the window of the palette: the line it is typed into, the rows and the line under
//! them. The two lines keep their height and the rows get what is left of the window, however many
//! there are: they scroll between the lines. The rows go after the chosen one, so the keys never
//! choose a row that is not seen; the wheel moves them freely until the choice moves again.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::operation::scrollable::Scrollable;
use iced::advanced::widget::operation::{Operation, Outcome};
use iced::advanced::widget::{Id, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget, overlay, renderer};
use iced::{
    Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse, widget,
};

use crate::parts::scrollbar;
use crate::standard::scale::{SPACE_2, SPACE_PX};

/// The name of the chosen row among the parts of the window.
pub(super) const CHOSEN: &str = "palette-chosen";
/// The name of a row that is not chosen: the row keeps its place in the tree when it is.
pub(super) const ROW: &str = "palette-row";

/// `field`, `body` and `foot` of a palette whose padding is `pad`: the scroll bar of the body lies in
/// the padding, so no row gets narrower when the list outgrows the window. Without a foot the rows go
/// down to the edge of the window and the padding is the tail of the list: a row is cut by the edge,
/// not above an empty strip.
pub(super) fn stand<'a, M: 'a>(
    field: Element<'a, M>,
    body: Element<'a, M>,
    foot: Option<Element<'a, M>>,
    pad: f32,
) -> Element<'a, M> {
    // The line at the edge of the window stays whole.
    let hang = if foot.is_none() { pad - SPACE_PX } else { 0.0 };
    let body = widget::container(body).padding(iced::Padding::ZERO.bottom(hang));
    let body = scrollbar::vertical(widget::scrollable(body).height(Length::Shrink))
        .outside((pad + scrollbar::RAIL) / 2.0);
    Element::new(Stand {
        parts: [
            field,
            body.into(),
            foot.unwrap_or_else(|| widget::space().into()),
        ],
        hang,
    })
}

/// The field, the body and the foot, one under another.
struct Stand<'a, M> {
    parts: [Element<'a, M>; 3],
    /// How far below the parts the rows go, over the padding of the window.
    hang: f32,
}

/// The place of the rows among the parts.
const BODY: usize = 1;

/// What the rows were when they were last scrolled to the choice: where the chosen one stood among
/// them and how high they all were. While neither changes the scroll is the person's.
#[derive(Default)]
struct State {
    followed: Option<(Rectangle, f32)>,
}

/// Where the chosen row is among the rows, and how they are scrolled.
#[derive(Default)]
struct Find {
    chosen: Option<Rectangle>,
    list: Option<(Rectangle, Rectangle, Vector)>,
}

impl Operation for Find {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        if id == Some(&Id::new(CHOSEN)) {
            self.chosen = Some(bounds);
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.list.get_or_insert((bounds, content, translation));
    }
}

/// Scrolls the rows, and only them.
struct ScrollTo(widget::scrollable::AbsoluteOffset<Option<f32>>);

impl Operation for ScrollTo {
    fn traverse(&mut self, _operate: &mut dyn FnMut(&mut dyn Operation)) {}

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        _content: Rectangle,
        _translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        state.scroll_to(self.0);
    }

    fn finish(&self) -> Outcome<()> {
        Outcome::None
    }
}

/// The chosen row is brought into sight with a neighbour beyond it — the next row to come to, or the
/// head of its group — when the choice or the rows have changed.
fn follow<M>(
    body: &mut Element<'_, M>,
    tree: &mut Tree,
    state: &mut State,
    node: &layout::Node,
    renderer: &Renderer,
) {
    let mut find = Find::default();
    body.as_widget_mut()
        .operate(tree, Layout::new(node), renderer, &mut find);
    let (Some(chosen), Some((view, rows, moved))) = (find.chosen, find.list) else {
        state.followed = None;
        return;
    };
    let at = (chosen - Vector::new(rows.x, rows.y), rows.height);
    if state.followed == Some(at) {
        return;
    }
    state.followed = Some(at);
    let beyond = chosen.height + SPACE_PX;
    let (top, end) = (
        (chosen.y - beyond).max(rows.y),
        (chosen.y + chosen.height + beyond).min(rows.y + rows.height),
    );
    let with_neighbours = Rectangle {
        y: top,
        height: end - top,
        ..chosen
    };
    if let Some(offset) = crate::focus::shown(with_neighbours, view, rows, moved, 0.0) {
        let mut scroll = ScrollTo(offset);
        body.as_widget_mut()
            .operate(tree, Layout::new(node), renderer, &mut scroll);
    }
}

impl<M> Widget<M, Theme, Renderer> for Stand<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.parts);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.max().width;
        // Without a foot there is no gap over it.
        let gaps = if self.hang > 0.0 {
            SPACE_2
        } else {
            SPACE_2 * 2.0
        };
        let mut left = (limits.max().height - gaps).max(0.0);
        let mut nodes: [layout::Node; 3] = Default::default();
        // The lines first: the rows get what the lines leave.
        for at in [0, 2, BODY] {
            left += if at == BODY { self.hang } else { 0.0 };
            let limits = layout::Limits::new(Size::ZERO, Size::new(width, left)).width(width);
            let node =
                self.parts[at]
                    .as_widget_mut()
                    .layout(&mut tree.children[at], renderer, &limits);
            left = (left - node.size().height).max(0.0);
            nodes[at] = node;
        }
        follow(
            &mut self.parts[BODY],
            &mut tree.children[BODY],
            tree.state.downcast_mut::<State>(),
            &nodes[BODY],
            renderer,
        );
        let [field, body, foot] = nodes;
        let top = field.size().height + SPACE_2;
        let under = top + body.size().height;
        let (foot_y, end) = if self.hang > 0.0 {
            (under - self.hang, under - self.hang)
        } else {
            (under + SPACE_2, under + SPACE_2 + foot.size().height)
        };
        let nodes = vec![
            field,
            body.move_to(Point::new(0.0, top)),
            foot.move_to(Point::new(0.0, foot_y)),
        ];
        layout::Node::with_children(Size::new(width, end), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            for ((part, tree), layout) in self
                .parts
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                part.as_widget_mut()
                    .operate(tree, layout, renderer, operation);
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
        for ((part, tree), layout) in self
            .parts
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            part.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        self.parts
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((part, tree), layout)| {
                part.as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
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
        for ((part, tree), layout) in self.parts.iter().zip(&tree.children).zip(layout.children()) {
            part.as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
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
        overlay::from_children(
            &mut self.parts,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::palette::{Tail, foot, group_head, list, row};

    const ROOM: Size = Size::new(400.0, 200.0);
    const ROWS: usize = 40;

    fn renderer() -> Renderer {
        iced::futures::executor::block_on(<Renderer as iced_test::core::renderer::Headless>::new(
            iced::Font::DEFAULT,
            iced::Pixels(12.0),
            Some("tiny-skia"),
        ))
        .expect("a renderer without a window")
    }

    /// A palette of a group of `rows` rows, `chosen` of them chosen.
    fn palette(rows: usize, chosen: usize) -> Element<'static, ()> {
        with_foot(rows, chosen, Some(foot("Foot", None)))
    }

    fn with_foot(
        rows: usize,
        chosen: usize,
        foot: Option<Element<'static, ()>>,
    ) -> Element<'static, ()> {
        let head = std::iter::once(group_head("Group", 0, ()));
        let rows = (0..rows).map(|at| row(format!("Row {at}"), Tail::Bare, None, at == chosen, ()));
        stand(
            crate::parts::palette::field("", "").on_input(|_| ()).into(),
            list(head.chain(rows)),
            foot,
            16.0,
        )
    }

    /// What the wheel does to the rows: they stand at this offset.
    struct Roll(f32);

    impl Operation for Roll {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }

        fn scrollable(
            &mut self,
            _id: Option<&Id>,
            _bounds: Rectangle,
            _content: Rectangle,
            _translation: Vector,
            state: &mut dyn Scrollable,
        ) {
            state.scroll_to(widget::scrollable::AbsoluteOffset {
                x: None,
                y: Some(self.0),
            });
        }
    }

    /// A window that keeps its tree from one view of the palette to the next, as the program does.
    struct Open {
        tree: Tree,
        renderer: Renderer,
        node: layout::Node,
        shown: Element<'static, ()>,
    }

    impl Open {
        fn new(shown: Element<'static, ()>) -> Self {
            let mut open = Self {
                tree: Tree::new(&shown),
                renderer: renderer(),
                node: layout::Node::default(),
                shown,
            };
            open.lay();
            open
        }

        fn lay(&mut self) {
            let limits = layout::Limits::new(Size::ZERO, ROOM);
            self.node = self
                .shown
                .as_widget_mut()
                .layout(&mut self.tree, &self.renderer, &limits);
        }

        fn show(&mut self, shown: Element<'static, ()>) {
            self.tree.diff(&shown);
            self.shown = shown;
            self.lay();
        }

        fn find(&mut self) -> Find {
            let mut find = Find::default();
            self.shown.as_widget_mut().operate(
                &mut self.tree,
                Layout::new(&self.node),
                &self.renderer,
                &mut find,
            );
            find
        }

        /// How far the rows are scrolled.
        fn scrolled(&mut self) -> f32 {
            self.find().list.expect("the rows scroll").2.y
        }

        /// The chosen row is seen whole.
        fn seen(&mut self) -> bool {
            let find = self.find();
            let (view, _, moved) = find.list.expect("the rows scroll");
            let row = find.chosen.expect("a chosen row") - moved;
            row.y >= view.y && row.y + row.height <= view.y + view.height
        }

        /// The wheel, or the bar, moves the rows to `y`.
        fn wheel(&mut self, y: f32) {
            self.shown.as_widget_mut().operate(
                &mut self.tree,
                Layout::new(&self.node),
                &self.renderer,
                &mut Roll(y),
            );
        }
    }

    /// However many rows there are, the palette is no taller than the room, and the line under the
    /// rows keeps its height; a few rows take only their own.
    #[test]
    fn the_rows_get_what_the_lines_leave() {
        let mut few = Open::new(palette(2, 0));
        let mut many = Open::new(palette(ROWS, 0));
        assert!(few.node.size().height < ROOM.height);
        assert_eq!(many.node.size().height, ROOM.height);
        for at in [0, 2] {
            assert_eq!(
                few.node.children()[at].size(),
                many.node.children()[at].size()
            );
        }
        assert!(many.node.children()[2].size().height > 0.0);
        assert_eq!((few.scrolled(), many.scrolled()), (0.0, 0.0));
    }

    /// Step by step down the list the last row has the padding under it, as when it is chosen at once.
    #[test]
    fn the_last_row_is_not_pressed_to_the_edge() {
        let mut open = Open::new(with_foot(ROWS, 0, None));
        for at in 1..ROWS {
            open.show(with_foot(ROWS, at, None));
        }
        let walked = open.scrolled();
        let at_once = Open::new(with_foot(ROWS, ROWS - 1, None)).scrolled();
        assert_eq!(walked, at_once);
    }

    /// Without a foot the rows end at the line of the window's edge, and at the end of the list the
    /// padding is under the last row; a few rows have the same padding under them.
    #[test]
    fn without_a_foot_the_rows_go_to_the_edge() {
        let mut many = Open::new(with_foot(ROWS, ROWS - 1, None));
        let find = many.find();
        let (view, _, moved) = find.list.expect("the rows scroll");
        assert_eq!(many.node.size().height, ROOM.height);
        assert_eq!(view.y + view.height, ROOM.height + 15.0);
        let last = find.chosen.expect("a chosen row") - moved;
        assert!((last.y + last.height - ROOM.height).abs() < 0.5);
        let mut few = Open::new(with_foot(2, 1, None));
        let last = few.find().chosen.expect("a chosen row");
        assert!((last.y + last.height - few.node.size().height).abs() < 0.5);
    }

    /// The keys go down the rows and round to the first: the chosen row is always seen, and at the
    /// first the head of the group is seen too.
    #[test]
    fn the_rows_follow_the_choice() {
        let mut open = Open::new(palette(ROWS, 0));
        for at in 0..ROWS {
            open.show(palette(ROWS, at));
            assert!(open.seen(), "row {at}");
        }
        assert!(open.scrolled() > 0.0);
        open.show(palette(ROWS, 0));
        assert_eq!(open.scrolled(), 0.0);
    }

    /// The window is built again many times a second: rows the person has rolled stay where they are
    /// until the choice moves.
    #[test]
    fn the_wheel_is_not_undone_by_the_next_frame() {
        let mut open = Open::new(palette(ROWS, 0));
        open.wheel(300.0);
        open.show(palette(ROWS, 0));
        assert_eq!(open.scrolled(), 300.0);
        open.show(palette(ROWS, 1));
        assert!(open.seen());
    }
}
