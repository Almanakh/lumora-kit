//! What stands in the last line of a window: the state of the program at the left, the tabs of the
//! panel that opens over the line, what the program says in the middle, the ways back and the sizes at
//! the right. The strip under them is [`status::strip`](super::status::strip).
//!
//! The tabs stand at a place of the line, not after their neighbour: a word that comes at the left (a
//! recording, a lost card) does not push them from under the hand. In a narrow window parts leave
//! whole, in an order the program gives ([`Item::leaves`]), as actions leave a toolbar in the web; the
//! middle keeps room for a short message.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Shell, Widget, mouse, overlay, renderer};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector};

use super::status::HEIGHT;
use crate::light::world;
use crate::standard::scale::{SPACE_1, SPACE_3, SPACE_6};

/// Between the parts of the line.
pub const GAP: f32 = SPACE_3;
/// Between parts that are read as one: the keys of a step back and its name.
pub const NEAR: f32 = SPACE_1;
/// The least room of words that end in «…»: with less than that they are not read.
const SHORTEST: f32 = 2.0 * SPACE_6;
/// The least room the middle keeps before a part at the right leaves: a message of a few words.
const MESSAGE_MIN: f32 = 8.0 * SPACE_6;

/// A part of a [`group`]; an element alone is one that never leaves.
#[must_use]
pub struct Item<'a, M> {
    content: Element<'a, M>,
    near: bool,
    leaves: Option<u8>,
    shortens: bool,
}

/// `content` as a part of a [`group`], as wide as it asks.
pub fn item<'a, M>(content: impl Into<Element<'a, M>>) -> Item<'a, M> {
    Item {
        content: content.into(),
        near: false,
        leaves: None,
        shortens: false,
    }
}

impl<M> Item<'_, M> {
    /// Close to the part before it ([`NEAR`]): the two are read as one.
    pub fn near(self) -> Self {
        Self { near: true, ..self }
    }

    /// It goes when the group has no room for all: the one with 1 first, then the one with 2. With
    /// [`Item::shortens`] too it is given less room in its turn, and goes when even that is too little
    /// to read.
    pub fn leaves(self, order: u8) -> Self {
        Self {
            leaves: Some(order),
            ..self
        }
    }

    /// It is given less room when everything that leaves has left: for words that end in «…» by
    /// themselves. Several of them share the room.
    pub fn shortens(self) -> Self {
        Self {
            shortens: true,
            ..self
        }
    }
}

impl<'a, M> From<Element<'a, M>> for Item<'a, M> {
    fn from(content: Element<'a, M>) -> Self {
        item(content)
    }
}

/// Parts side by side, [`GAP`] apart. A part of no width takes no gap either.
pub fn group<'a, M: 'a>(items: impl IntoIterator<Item = Item<'a, M>>) -> Element<'a, M> {
    let mut content = Vec::new();
    let rules = items
        .into_iter()
        .map(|item| {
            content.push(item.content);
            Rule {
                gap: if item.near { NEAR } else { GAP },
                leaves: item.leaves,
                shortens: item.shortens,
            }
        })
        .collect();
    Element::new(Group { content, rules })
}

/// How a part of a group gives way.
struct Rule {
    gap: f32,
    leaves: Option<u8>,
    shortens: bool,
}

struct Group<'a, M> {
    content: Vec<Element<'a, M>>,
    rules: Vec<Rule>,
}

/// How wide parts of `widths` are side by side; those that are not there have no width.
fn across(widths: &[f32], rules: &[Rule]) -> f32 {
    let mut end = 0.0;
    for (width, rule) in widths.iter().zip(rules) {
        if *width > 0.0 {
            end += if end > 0.0 { rule.gap } else { 0.0 } + width;
        }
    }
    end
}

impl<M> Widget<M, Theme, Renderer> for Group<'_, M> {
    fn children(&self) -> Vec<Tree> {
        self.content.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.content);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let room = limits.max();
        let lay = |content: &mut Element<'_, M>, tree: &mut Tree, width: f32| {
            let limits = layout::Limits::new(Size::ZERO, Size::new(width, room.height));
            content.as_widget_mut().layout(tree, renderer, &limits)
        };
        let mut nodes: Vec<layout::Node> = (self.content.iter_mut())
            .zip(&mut tree.children)
            .map(|(content, tree)| lay(content, tree, f32::INFINITY))
            .collect();
        let mut widths: Vec<f32> = nodes.iter().map(|node| node.size().width).collect();
        let mut leaving: Vec<(u8, usize)> = (self.rules.iter().enumerate())
            .filter_map(|(at, rule)| Some((rule.leaves?, at)))
            .collect();
        leaving.sort_unstable();
        for (_, at) in leaving {
            let over = across(&widths, &self.rules) - room.width;
            if over <= 0.0 {
                break;
            }
            let left = widths[at] - over;
            widths[at] = 0.0;
            if self.rules[at].shortens && left >= SHORTEST {
                nodes[at] = lay(&mut self.content[at], &mut tree.children[at], left);
                widths[at] = nodes[at].size().width;
            }
        }
        // Those that never leave share what is left: the short ones stay whole.
        let mut last: Vec<usize> = (0..nodes.len())
            .filter(|at| self.rules[*at].shortens && self.rules[*at].leaves.is_none())
            .collect();
        let over = across(&widths, &self.rules) - room.width;
        if over > 0.0 {
            last.sort_unstable_by(|a, b| widths[*a].total_cmp(&widths[*b]));
            let mut theirs = last.iter().map(|at| widths[*at]).sum::<f32>() - over;
            for (nth, at) in last.iter().enumerate() {
                let share = (theirs / (last.len() - nth) as f32).max(0.0);
                if widths[*at] > share {
                    nodes[*at] = lay(&mut self.content[*at], &mut tree.children[*at], share);
                    widths[*at] = nodes[*at].size().width;
                }
                theirs -= widths[*at];
            }
        }
        let height = (nodes.iter().zip(&widths))
            .filter(|(_, width)| **width > 0.0)
            .map(|(node, _)| node.size().height)
            .fold(0.0, f32::max);
        let mut end = 0.0;
        let nodes = (nodes.into_iter().zip(&widths).zip(&self.rules))
            .map(|((node, width), rule)| {
                if *width <= 0.0 {
                    return layout::Node::new(Size::ZERO);
                }
                let x = end + if end > 0.0 { rule.gap } else { 0.0 };
                end = x + width;
                let y = (height - node.size().height) / 2.0;
                node.move_to(Point::new(x, y))
            })
            .collect();
        layout::Node::with_children(Size::new(end, height), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        for ((content, tree), layout) in shown_mut(&mut self.content, tree, layout) {
            content
                .as_widget_mut()
                .operate(tree, layout, renderer, operation);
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
        for ((content, tree), layout) in shown_mut(&mut self.content, tree, layout) {
            content.as_widget_mut().update(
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
        shown(&self.content, tree, layout)
            .map(|((content, tree), layout)| {
                content
                    .as_widget()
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
        for ((content, tree), layout) in shown(&self.content, tree, layout) {
            content
                .as_widget()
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
        let over: Vec<_> = shown_mut(&mut self.content, tree, layout)
            .filter_map(|((content, tree), layout)| {
                (content.as_widget_mut()).overlay(tree, layout, renderer, viewport, translation)
            })
            .collect();
        (!over.is_empty()).then(|| overlay::Group::with_children(over).overlay())
    }
}

/// The parts that are there: one that has left has no width, and no event and no drawing reaches it.
fn shown<'b, 'a, M>(
    content: &'b [Element<'a, M>],
    tree: &'b Tree,
    layout: Layout<'b>,
) -> impl Iterator<Item = ((&'b Element<'a, M>, &'b Tree), Layout<'b>)> {
    (content.iter().zip(&tree.children))
        .zip(layout.children())
        .filter(|(_, layout)| layout.bounds().width > 0.0)
}

fn shown_mut<'b, 'a, M>(
    content: &'b mut [Element<'a, M>],
    tree: &'b mut Tree,
    layout: Layout<'b>,
) -> impl Iterator<Item = ((&'b mut Element<'a, M>, &'b mut Tree), Layout<'b>)> {
    (content.iter_mut().zip(&mut tree.children))
        .zip(layout.children())
        .filter(|(_, layout)| layout.bounds().width > 0.0)
}

/// The content of the last line: `left` from its left edge, `right` to its right edge, `middle` in
/// all of the room between them. `left` and `right` are [`group`]s; `middle` fills its room and centres
/// its words itself ([`status::said_fit`](super::status::said_fit)).
///
/// As wide as the strip gives, [`HEIGHT`] high. In a window that lies on its scene the groups have low
/// plates under them ([`world::low_last`]); the words in the middle lay theirs. Becomes an element with
/// `into()`.
#[doc(alias("footer", "status bar"))]
pub fn status_line<'a, M>(
    left: impl Into<Element<'a, M>>,
    middle: impl Into<Element<'a, M>>,
    right: impl Into<Element<'a, M>>,
) -> StatusLine<'a, M> {
    StatusLine {
        left: left.into(),
        middle: middle.into(),
        right: right.into(),
        tabs: None,
        message_alone: false,
    }
}

/// See [`status_line`].
#[must_use]
pub struct StatusLine<'a, M> {
    left: Element<'a, M>,
    middle: Element<'a, M>,
    right: Element<'a, M>,
    tabs: Option<(Element<'a, M>, Place<'a>)>,
    message_alone: bool,
}

/// Where the tabs begin in a line of the width it is given.
type Place<'a> = Box<dyn Fn(f32) -> f32 + 'a>;

impl<'a, M: 'a> StatusLine<'a, M> {
    /// The tabs of the panel that opens over the line ([`surface::risen`](super::surface::risen)), a row
    /// of them, at `at` from the left edge of the line: `at` is given how wide the line is. What is at
    /// the left ends before them, whatever it says. They take the mouse in the whole height of the line.
    pub fn tabs(self, tabs: impl Into<Element<'a, M>>, at: impl Fn(f32) -> f32 + 'a) -> Self {
        Self {
            tabs: Some((tabs.into(), Box::new(at))),
            ..self
        }
    }

    /// Only the message is seen, where it stands in the whole line; the rest hears no mouse. For a
    /// second line over the scrim of a window: under it is the whole one, and the message shines
    /// through.
    pub fn message_alone(self, alone: bool) -> Self {
        Self {
            message_alone: alone,
            ..self
        }
    }
}

impl<'a, M: 'a> From<StatusLine<'a, M>> for Element<'a, M> {
    fn from(line: StatusLine<'a, M>) -> Self {
        let alone = line.message_alone;
        let laid = |part: Element<'a, M>| {
            if alone {
                crate::layer::hidden(part)
            } else {
                world::low_last(part)
            }
        };
        let mut content = vec![laid(line.left), line.middle, laid(line.right)];
        let tabs_at = line.tabs.map(|(tabs, at)| {
            content.push(crate::reach::tall(laid(tabs), HEIGHT));
            at
        });
        Element::new(Line { content, tabs_at })
    }
}

struct Line<'a, M> {
    /// Left, middle, right and then the tabs, if there are any.
    content: Vec<Element<'a, M>>,
    tabs_at: Option<Place<'a>>,
}

/// The part of the line a thing is seen in: `bounds` in the height of the line.
fn cell(line: Rectangle, viewport: &Rectangle, bounds: Rectangle) -> Option<Rectangle> {
    let cell = Rectangle {
        y: line.y,
        height: line.height,
        ..bounds
    };
    cell.intersection(viewport)
}

impl<M> Widget<M, Theme, Renderer> for Line<'_, M> {
    fn children(&self) -> Vec<Tree> {
        self.content.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.content);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(HEIGHT))
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.max().width;
        let at = self.tabs_at.as_ref().map(|at| at(width).max(0.0));
        let mut lay = |part: usize, room: f32| {
            let limits = layout::Limits::new(Size::ZERO, Size::new(room.max(0.0), HEIGHT));
            (self.content[part].as_widget_mut()).layout(&mut tree.children[part], renderer, &limits)
        };
        let tabs = at.map(|_| lay(TABS, width));
        // What is before the middle: the tabs end it, else the words at the left.
        let left = lay(LEFT, at.map_or(width, |at| at - GAP));
        let before = match (at, &tabs) {
            (Some(at), Some(tabs)) => at + tabs.size().width,
            _ => left.size().width,
        };
        let right = lay(RIGHT, width - before - 2.0 * GAP - MESSAGE_MIN);
        let right_at = (width - right.size().width).max(before + GAP);
        let from = before + GAP;
        let middle = lay(MIDDLE, right_at - GAP - from);
        let put = |node: layout::Node, x: f32| {
            let y = (HEIGHT - node.size().height) / 2.0;
            node.move_to(Point::new(x, y))
        };
        // A cell of its own: a part wider than its room is cut at the end of it.
        let left_w = at.map_or(left.size().width, |at| (at - GAP).max(0.0));
        let mut nodes = vec![
            layout::Node::with_children(Size::new(left_w, HEIGHT), vec![put(left, 0.0)]),
            put(middle, from),
            put(right, right_at),
        ];
        nodes.extend(tabs.map(|tabs| put(tabs, at.unwrap_or(0.0))));
        layout::Node::with_children(Size::new(width, HEIGHT), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        for ((content, tree), layout) in
            (self.content.iter_mut().zip(&mut tree.children)).zip(places(layout))
        {
            content
                .as_widget_mut()
                .operate(tree, layout, renderer, operation);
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
        let cells = layout.children().map(|cell| cell.bounds());
        for (((content, tree), layout), cell) in (self.content.iter_mut().zip(&mut tree.children))
            .zip(places(layout))
            .zip(cells)
        {
            // What is cut off hears no mouse.
            let cursor = heard(cursor, cell);
            content.as_widget_mut().update(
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
        let cells = layout.children().map(|cell| cell.bounds());
        ((self.content.iter().zip(&tree.children)).zip(places(layout)))
            .zip(cells)
            .map(|(((content, tree), layout), cell)| {
                let cursor = heard(cursor, cell);
                content
                    .as_widget()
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
        let cells = layout.children().map(|part| part.bounds());
        for (((content, tree), part), bounds) in (self.content.iter().zip(&tree.children))
            .zip(places(layout))
            .zip(cells)
        {
            if let Some(seen) = cell(layout.bounds(), viewport, bounds) {
                let cursor = heard(cursor, bounds);
                content
                    .as_widget()
                    .draw(tree, renderer, theme, style, part, cursor, &seen);
            }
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
        let over: Vec<_> = (self.content.iter_mut().zip(&mut tree.children))
            .zip(places(layout))
            .filter_map(|((content, tree), layout)| {
                (content.as_widget_mut()).overlay(tree, layout, renderer, viewport, translation)
            })
            .collect();
        (!over.is_empty()).then(|| overlay::Group::with_children(over).overlay())
    }
}

const LEFT: usize = 0;
const MIDDLE: usize = 1;
const RIGHT: usize = 2;
const TABS: usize = 3;

/// Where the parts are: the one at the left is in a cell of its own.
fn places(line: Layout<'_>) -> impl Iterator<Item = Layout<'_>> {
    line.children().enumerate().filter_map(|(part, cell)| {
        if part == LEFT {
            cell.children().next()
        } else {
            Some(cell)
        }
    })
}

/// The mouse as a part in `cell` knows of it.
fn heard(cursor: mouse::Cursor, cell: Rectangle) -> mouse::Cursor {
    match cursor.position() {
        Some(at) if at.x >= cell.x && at.x < cell.x + cell.width => cursor,
        _ => mouse::Cursor::Unavailable,
    }
}

#[cfg(test)]
mod tests;
