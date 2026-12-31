//! A heading that stays in view while its section is scrolled, as `position: sticky; top: 0`: it goes
//! with the list until it reaches the edge, stands there while there is something of the section left
//! below it, and is pushed out by the end of the section.
//!
//! ```ignore
//! use lumora_kit::parts::sticky::sticky;
//!
//! // A list by letters: every letter gives its place at the top to the next one.
//! let list = column(letters.map(|(letter, names)| sticky(heading(letter), names_of(names)).into()));
//! scrollbar::vertical(scrollable(list))
//! ```
//!
//! It knows how far the list is scrolled from the list itself: nothing has to be kept or told. The other
//! edges are for the foot of a table (`.bottom(0.0)`) and a first column that stays while the table goes
//! sideways (`.left(0.0)`). One may stand in another, each with its own distance to the edge.

use iced::advanced::layout::{self, Layout, Node};
use iced::advanced::overlay;
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell};
use iced::{
    Alignment, Background, Element, Event, Length, Padding, Rectangle, Renderer, Size, Theme,
    Vector, mouse,
};

use crate::{standard, theme};

/// The edge of the visible part where it stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

impl Edge {
    /// Whether what stays comes before the rest.
    fn leads(self) -> bool {
        matches!(self, Self::Top | Self::Left)
    }

    fn axis(self) -> layout::flex::Axis {
        match self {
            Self::Top | Self::Bottom => layout::flex::Axis::Vertical,
            Self::Left | Self::Right => layout::flex::Axis::Horizontal,
        }
    }
}

/// `stuck` over `rest`, one below the other as in a column; while the section is scrolled, `stuck` stays
/// at the upper edge of what is seen of it. See [`Sticky::bottom`] and the others for another edge.
#[doc(alias(
    "position: sticky",
    "sticky header",
    "sticky heading",
    "sticky footer",
    "frozen column",
    "pinned"
))]
pub fn sticky<'a, M>(
    stuck: impl Into<Element<'a, M>>,
    rest: impl Into<Element<'a, M>>,
) -> Sticky<'a, M> {
    Sticky {
        parts: [stuck.into(), rest.into()],
        edge: Edge::Top,
        inset: 0.0,
        gap: 0.0,
        ground: None,
        line: true,
    }
}

/// A section with a part that stays in view, see [`sticky()`].
#[must_use]
pub struct Sticky<'a, M> {
    /// In the order they stand in: what stays is the first one or the last one, by the edge.
    parts: [Element<'a, M>; 2],
    edge: Edge,
    inset: f32,
    gap: f32,
    ground: Option<Background>,
    line: bool,
}

impl<M> Sticky<'_, M> {
    fn at(mut self, edge: Edge, inset: f32) -> Self {
        if self.edge.leads() != edge.leads() {
            self.parts.swap(0, 1);
        }
        self.edge = edge;
        self.inset = inset;
        self
    }

    /// It stays `inset` points under the upper edge (`top`). Zero by itself; the height of another
    /// heading where that one stays above it.
    pub fn top(self, inset: f32) -> Self {
        self.at(Edge::Top, inset)
    }

    /// It stands after the rest and stays at the lower edge (`bottom`): the foot of a table with the
    /// sums.
    pub fn bottom(self, inset: f32) -> Self {
        self.at(Edge::Bottom, inset)
    }

    /// It stands before the rest in a row and stays at the left edge (`left`): the names of a wide
    /// table. The whole column at once is better than the first cell of every row: what stays is drawn
    /// over the rest, and once is cheaper than a hundred times.
    pub fn left(self, inset: f32) -> Self {
        self.at(Edge::Left, inset)
    }

    /// It stands after the rest in a row and stays at the right edge (`right`): the keys of a row.
    pub fn right(self, inset: f32) -> Self {
        self.at(Edge::Right, inset)
    }

    /// The room between it and the rest.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// What it is drawn on, so that the rest does not show through it: the ground of a panel by itself.
    /// Where the section lies on another ground, say the same one here.
    pub fn ground(mut self, ground: impl Into<Background>) -> Self {
        self.ground = Some(ground.into());
        self
    }

    /// The thin line between it and what goes under it, drawn only while it stays. On by itself.
    pub fn line(mut self, line: bool) -> Self {
        self.line = line;
        self
    }

    /// Which of the two stays.
    fn stuck(&self) -> usize {
        usize::from(!self.edge.leads())
    }

    /// How far `stuck` is from its own place in a section seen through `view`.
    fn shift(&self, section: Rectangle, stuck: Rectangle, view: &Rectangle) -> Vector {
        // Never out of the section: at its end it goes with it.
        let down = (section.y + section.height - stuck.y - stuck.height).max(0.0);
        let up = (stuck.y - section.y).max(0.0);
        let right = (section.x + section.width - stuck.x - stuck.width).max(0.0);
        let left = (stuck.x - section.x).max(0.0);
        match self.edge {
            Edge::Top => Vector::new(0.0, (view.y + self.inset - stuck.y).clamp(0.0, down)),
            Edge::Left => Vector::new((view.x + self.inset - stuck.x).clamp(0.0, right), 0.0),
            Edge::Bottom => {
                let edge = view.y + view.height - self.inset;
                Vector::new(0.0, (edge - stuck.y - stuck.height).clamp(-up, 0.0))
            }
            Edge::Right => {
                let edge = view.x + view.width - self.inset;
                Vector::new((edge - stuck.x - stuck.width).clamp(-left, 0.0), 0.0)
            }
        }
    }

    /// The hair at the side of `stuck` where the rest goes under it.
    fn hair(&self, stuck: Rectangle) -> Rectangle {
        let hair = standard::hair();
        match self.edge {
            Edge::Top => Rectangle {
                y: stuck.y + stuck.height - hair,
                height: hair,
                ..stuck
            },
            Edge::Bottom => Rectangle {
                height: hair,
                ..stuck
            },
            Edge::Left => Rectangle {
                x: stuck.x + stuck.width - hair,
                width: hair,
                ..stuck
            },
            Edge::Right => Rectangle {
                width: hair,
                ..stuck
            },
        }
    }
}

/// What is known between two events.
#[derive(Default)]
struct State {
    /// The layout of what stays: it is told another place than the one it has among the others.
    node: Node,
    /// How far it was from its place when the list was last heard of.
    shift: Vector,
}

impl State {
    /// What stays, where it is seen, in a section at `section`.
    fn layout(&self, section: Rectangle, shift: Vector) -> Layout<'_> {
        Layout::with_offset(Vector::new(section.x, section.y) + shift, &self.node)
    }
}

impl<M> Widget<M, Theme, Renderer> for Sticky<'_, M> {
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
        let size = |part: &Element<'_, M>| part.as_widget().size_hint();
        let [first, last] = &self.parts;
        Size::new(
            Length::Shrink
                .enclose(size(first).width)
                .enclose(size(last).width),
            Length::Shrink
                .enclose(size(first).height)
                .enclose(size(last).height),
        )
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> Node {
        let size = self.size();
        let node = layout::flex::resolve(
            self.edge.axis(),
            renderer,
            limits,
            size.width,
            size.height,
            Padding::ZERO,
            self.gap,
            Alignment::Start,
            &mut self.parts,
            &mut tree.children,
        );
        let state = tree.state.downcast_mut::<State>();
        state.node = node.children()[self.stuck()].clone();
        node
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let stuck = self.stuck();
        let state = tree.state.downcast_ref::<State>();
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            let places = layout.children().zip(&mut tree.children);
            for (at, (part, (place, tree))) in self.parts.iter_mut().zip(places).enumerate() {
                let place = if at == stuck {
                    state.layout(layout.bounds(), state.shift)
                } else {
                    place
                };
                (part.as_widget_mut()).operate(tree, place, renderer, operation);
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
        let stuck = self.stuck();
        let state = tree.state.downcast_mut::<State>();
        let own = layout.child(stuck).bounds();
        state.shift = self.shift(layout.bounds(), own, viewport);
        let shifted = state.layout(layout.bounds(), state.shift);
        // What is seen on top hears first.
        self.parts[stuck].as_widget_mut().update(
            &mut tree.children[stuck],
            event,
            shifted,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if shell.is_event_captured() {
            return;
        }
        let cursor = under(cursor, shifted.bounds(), state.shift);
        let rest = 1 - stuck;
        self.parts[rest].as_widget_mut().update(
            &mut tree.children[rest],
            event,
            layout.child(rest),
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
        let stuck = self.stuck();
        let state = tree.state.downcast_ref::<State>();
        let own = layout.child(stuck).bounds();
        let shift = self.shift(layout.bounds(), own, viewport);
        let shifted = state.layout(layout.bounds(), shift);
        let over = self.parts[stuck].as_widget().mouse_interaction(
            &tree.children[stuck],
            shifted,
            cursor,
            viewport,
            renderer,
        );
        let rest = 1 - stuck;
        over.max(self.parts[rest].as_widget().mouse_interaction(
            &tree.children[rest],
            layout.child(rest),
            under(cursor, shifted.bounds(), shift),
            viewport,
            renderer,
        ))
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
        let stuck = self.stuck();
        let state = tree.state.downcast_ref::<State>();
        let own = layout.child(stuck).bounds();
        let shift = self.shift(layout.bounds(), own, viewport);
        let shifted = state.layout(layout.bounds(), shift);
        let bounds = shifted.bounds();
        let rest = 1 - stuck;
        self.parts[rest].as_widget().draw(
            &tree.children[rest],
            renderer,
            theme,
            style,
            layout.child(rest),
            under(cursor, bounds, shift),
            viewport,
        );
        let part = |renderer: &mut Renderer| {
            self.parts[stuck].as_widget().draw(
                &tree.children[stuck],
                renderer,
                theme,
                style,
                shifted,
                cursor,
                viewport,
            );
        };
        if shift == Vector::ZERO {
            part(renderer);
            return;
        }
        let Some(view) = viewport.intersection(&layout.bounds()) else {
            return;
        };
        let ground = self.ground.unwrap_or(theme::panel().into());
        crate::finish::lifted(renderer, &view, |renderer| {
            // Over the letters under it too, which a renderer draws last in a layer.
            renderer.fill_quad(quad(bounds), ground);
            part(renderer);
            if self.line {
                renderer.fill_quad(quad(self.hair(bounds)), theme::edge_color());
            }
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
        let stuck = self.stuck();
        let state = tree.state.downcast_ref::<State>();
        let shifted = state.layout(layout.bounds(), state.shift);
        let places = layout.children().zip(&mut tree.children);
        let layers: Vec<_> = (self.parts.iter_mut().zip(places).enumerate())
            .filter_map(|(at, (part, (place, tree)))| {
                let place = if at == stuck { shifted } else { place };
                part.as_widget_mut()
                    .overlay(tree, place, renderer, viewport, translation)
            })
            .collect();
        (!layers.is_empty()).then(|| overlay::Group::with_children(layers).overlay())
    }
}

/// The mouse for what is under `stuck`: over it, it is not there.
fn under(cursor: mouse::Cursor, stuck: Rectangle, shift: Vector) -> mouse::Cursor {
    if shift != Vector::ZERO && cursor.is_over(stuck) {
        cursor.levitate()
    } else {
        cursor
    }
}

fn quad(bounds: Rectangle) -> Quad {
    Quad {
        bounds: standard::snap_rect(bounds),
        ..Quad::default()
    }
}

impl<'a, M: 'a> From<Sticky<'a, M>> for Element<'a, M> {
    fn from(sticky: Sticky<'a, M>) -> Self {
        Self::new(sticky)
    }
}

#[cfg(test)]
mod tests {
    use iced::Point;
    use iced::widget::{Space, button, column, container, row, scrollable, text};

    use super::*;
    use crate::testing::pixels;
    use crate::testing::touch::{press, release, run};

    const ROOM: Size = Size::new(200.0, 60.0);

    fn row_of(name: &'static str) -> Element<'static, &'static str> {
        button(text(name).size(10.0).line_height(1.0))
            .padding(5.0)
            .width(Length::Fill)
            .on_press(name)
            .into()
    }

    /// Two sections of a heading and three rows, 80 high each, in a list of 60, scrolled to its end.
    fn list(more: f32) -> Element<'static, &'static str> {
        let rows = |names: [&'static str; 3]| column(names.map(row_of));
        scrollable(column![
            sticky(row_of("A"), rows(["a1", "a2", "a3"])),
            sticky(row_of("B"), rows(["b1", "b2", "b3"])),
            Space::new().height(more),
        ])
        .anchor_bottom()
        .into()
    }

    fn pressed(view: Element<'static, &'static str>, at: Point) -> Vec<&'static str> {
        run(view, ROOM, &[press(at), release(at)])
    }

    /// The list is 160 long and 60 of it are seen: 20 of the heading and the first row of B are over
    /// the edge. The heading stays there, and what is under it is not pressed.
    #[test]
    fn a_heading_stays_at_the_edge() {
        assert_eq!(pressed(list(0.0), Point::new(50.0, 10.0)), ["B"]);
        assert_eq!(pressed(list(0.0), Point::new(50.0, 30.0)), ["b2"]);
    }

    /// Ten points of B are left at the top: its heading goes out with them, and nothing comes instead.
    #[test]
    fn the_end_of_a_section_pushes_it_out() {
        assert_eq!(pressed(list(50.0), Point::new(50.0, 5.0)), ["B"]);
        assert!(pressed(list(50.0), Point::new(50.0, 15.0)).is_empty());
    }

    #[test]
    fn it_is_in_its_place_while_nothing_is_scrolled() {
        let section = || sticky(row_of("A"), row_of("a1"));
        for (y, name) in [(10.0, "A"), (30.0, "a1")] {
            let view = scrollable(column![section()]).into();
            assert_eq!(pressed(view, Point::new(50.0, y)), [name]);
        }
        let foot = scrollable(column![section().bottom(0.0)]).into();
        assert_eq!(pressed(foot, Point::new(50.0, 30.0)), ["A"]);
    }

    /// A foot stays at the lower edge of a list that is not scrolled, a column at the left one of a
    /// table that is.
    #[test]
    fn every_edge_holds() {
        let rows = || column(["a1", "a2", "a3", "a4"].map(row_of));
        let foot = scrollable(sticky(row_of("sum"), rows()).bottom(0.0)).into();
        assert_eq!(pressed(foot, Point::new(50.0, 50.0)), ["sum"]);

        let cell = |name: &'static str| container(row_of(name)).width(100.0);
        let across = |table: Sticky<'static, &'static str>, end: bool| {
            let list = scrollable(table).direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::hidden(),
            ));
            Element::from(if end { list.anchor_right() } else { list })
        };
        let table = || sticky(cell("name"), row![cell("1"), cell("2"), cell("3")]);
        let (left, right) = (Point::new(50.0, 10.0), Point::new(150.0, 10.0));
        assert_eq!(pressed(across(table().left(0.0), true), left), ["name"]);
        assert_eq!(pressed(across(table().left(0.0), true), right), ["3"]);
        assert_eq!(pressed(across(table().right(0.0), false), right), ["name"]);
    }

    /// A heading of a part stays under that of the whole.
    #[test]
    fn one_stays_under_another() {
        let list = || {
            let rows = column(["a1", "a2", "a3", "a4"].map(row_of));
            let part = sticky(row_of("part"), rows).top(20.0);
            scrollable(sticky(row_of("whole"), part)).anchor_bottom()
        };
        for (y, name) in [(10.0, "whole"), (30.0, "part"), (50.0, "a4")] {
            assert_eq!(pressed(list().into(), Point::new(50.0, y)), [name]);
        }
    }

    /// The rest does not show through a heading that stays.
    #[test]
    fn it_has_a_ground() {
        let red = |height: f32| {
            container(Space::new())
                .width(Length::Fill)
                .height(height)
                .style(|_| container::background(theme::accent::color([255, 0, 0])))
        };
        let head = Space::new().width(Length::Fill).height(20.0);
        let view: Element<'static, ()> = scrollable(sticky(head, red(100.0)))
            .anchor_bottom()
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::hidden().anchor(scrollable::Anchor::End),
            ))
            .into();
        let shown = pixels(view, ROOM, 1.0);
        let at = |y: usize| &shown[(y * 200 + 100) * 4..][..3];
        assert_eq!(at(30), [255, 0, 0]);
        let ground = theme::panel().into_rgba8();
        assert_eq!(at(10), &ground[..3]);
        assert_ne!(at(19), at(10), "the line under it");
    }
}
