//! A text in columns, as in a newspaper (`columns`, `column-count`, `column-width`): it goes down the first
//! one and on at the top of the next, and they are made as even as its lines allow.
//!
//! ```ignore
//! use lumora_kit::parts::columns::columns;
//!
//! columns([
//!     heading(Level::Two, "The harbour").into(),
//!     paragraph(story).into(),
//!     list(boats).into(),
//! ])
//! .width(220.0)
//! .rule(1.0, theme::edge_color())
//! ```
//!
//! The blocks are those of an [`article`](crate::parts::prose::article), with the same room between them. A
//! column ends between two blocks, two items of a list or two lines of a paragraph, never after a heading and
//! never with one line of a paragraph alone. Any other element — a picture, a card, lines of code — stays
//! whole. What goes over all the columns stands above them in the window, not among the blocks.

use std::ops::Range;

use iced::advanced::layout::{self, Layout, Node};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::{Operation, Tree, Widget};
use iced::advanced::{Clipboard, Renderer as _, Shell, overlay};
use iced::{Color, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};

use crate::parts::prose::{self, Block, Part};
use crate::standard::{self, scale};

/// So many lines of a paragraph at least stand together at the end of a column and at the start of the next
/// one (`orphans`, `widows`).
const TOGETHER: usize = 2;
/// Between two columns.
const GAP: f32 = scale::SPACE_5;
/// How wide a column is where the window asks how wide they would like to be.
const NATURAL: f32 = 240.0;
/// Less is a rounding.
const HAIR: f32 = 0.01;

/// A text in columns; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct Columns<'a, M> {
    parts: Vec<Part<'a, M>>,
    count: Option<usize>,
    width: Option<f32>,
    gap: f32,
    rule: Option<(f32, Color)>,
    /// Where each part is seen, from the corner of the whole, and the lines between the columns; known after
    /// the layout.
    seen: Vec<Vec<Slice>>,
    rules: Vec<f32>,
}

/// `blocks` in two columns; with [`width`](Columns::width) in as many as there is room for.
#[doc(alias("multicol", "newspaper", "column-count", "column-width"))]
pub fn columns<'a, M: 'a>(blocks: impl IntoIterator<Item = Block<'a, M>>) -> Columns<'a, M> {
    Columns {
        parts: prose::parts(blocks),
        count: None,
        width: None,
        gap: GAP,
        rule: None,
        seen: Vec::new(),
        rules: Vec::new(),
    }
}

impl<M> Columns<'_, M> {
    /// So many columns (`column-count`); with a [`width`](Self::width), at most so many.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count.max(1));
        self
    }

    /// As many columns as there is room for, none narrower than this (`column-width`). In a room narrower
    /// than one there is one.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(1.0));
        self
    }

    /// The room between two columns (`column-gap`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// A line in the middle of that room (`column-rule`).
    pub fn rule(mut self, width: f32, color: Color) -> Self {
        self.rule = Some((width, color));
        self
    }

    /// How many columns there are in `room`, and how wide one is.
    fn tracks(&self, room: f32) -> (usize, f32) {
        if !room.is_finite() {
            return (self.count.unwrap_or(2), self.width.unwrap_or(NATURAL));
        }
        let fit = |width: f32| (((room + self.gap + HAIR) / (width + self.gap)) as usize).max(1);
        let count = match (self.width, self.count) {
            (Some(width), most) => fit(width).min(most.unwrap_or(usize::MAX)),
            (None, count) => count.unwrap_or(2),
        };
        // Whole points: the letters of every column stand alike on the pixels.
        let width = (room + self.gap) / count as f32 - self.gap;
        (count, width.floor().max(1.0))
    }
}

/// Something that stays in one column, by its place in one column as high as all of them together.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Piece {
    part: usize,
    top: f32,
    bottom: f32,
    /// A column does not begin with it.
    held: bool,
}

/// What of a part is seen in one column, from the corner of the whole.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Slice {
    /// Nothing of the part is seen outside; none, if the part is whole.
    shown: Option<Rectangle>,
    /// How far from where the part was laid it is seen here.
    by: Vector,
}

/// The pieces of `part`, laid out as `node` from `top` on.
fn pieces<M>(part: &Part<'_, M>, at: usize, tree: &Tree, node: &Node, top: f32) -> Vec<Piece> {
    let piece = |from: f32, to: f32, held| Piece {
        part: at,
        top: top + from,
        bottom: top + to,
        held,
    };
    let height = node.size().height;
    let text = part.lines.then(|| lines(tree, node)).flatten();
    let Some(lines) = text.filter(|lines| lines.len() > 1) else {
        return vec![piece(0.0, height, false)];
    };
    let count = lines.len();
    (lines.iter().enumerate())
        .map(|(at, (from, to))| {
            // The part itself begins and ends where its first and last lines do, or around them.
            let from = if at == 0 { 0.0 } else { *from };
            let to = if at + 1 == count {
                height.max(*to)
            } else {
                *to
            };
            let held = at > 0 && (at < TOGETHER || count - at < TOGETHER);
            piece(from, to, held)
        })
        .collect()
}

/// Where the lines of a text are in `node`: of the text itself or of the last child of a row.
fn lines(tree: &Tree, node: &Node) -> Option<Vec<(f32, f32)>> {
    if let Some(words) = prose::words(tree) {
        let lines = words.buffer().layout_runs();
        let lines = lines.map(|run| (run.line_top, run.line_top + run.line_height));
        return Some(lines.collect());
    }
    let (tree, node) = (tree.children.last()?, node.children().last()?);
    let down = node.bounds().y;
    let lines = lines(tree, node)?;
    Some(
        lines
            .into_iter()
            .map(|(top, bottom)| (top + down, bottom + down))
            .collect(),
    )
}

/// Divides `pieces` into at most `most` columns, the highest of them as low as can be.
fn balanced(pieces: &[Piece], most: usize) -> Vec<Range<usize>> {
    // What no column may begin with goes with what is before it.
    let starts: Vec<usize> = (0..pieces.len())
        .filter(|at| *at == 0 || !pieces[*at].held)
        .collect();
    let ends = || starts.iter().skip(1).copied().chain([pieces.len()]);
    let sizes = || {
        starts
            .iter()
            .zip(ends())
            .map(|(from, to)| pieces[to - 1].bottom - pieces[*from].top)
    };
    let mut height = (sizes().sum::<f32>() / most as f32).max(sizes().fold(0.0, f32::max));
    loop {
        let mut columns: Vec<Range<usize>> = Vec::new();
        // What the column that lacks the least would need for one piece more.
        let mut lack = f32::INFINITY;
        for (from, to) in starts.iter().copied().zip(ends()) {
            let over = (columns.last())
                .map(|column| pieces[to - 1].bottom - pieces[column.start].top - height);
            match (columns.last_mut(), over) {
                (Some(column), Some(over)) if over <= HAIR => column.end = to,
                (_, over) => {
                    lack = lack.min(over.unwrap_or(f32::INFINITY));
                    columns.push(from..to);
                }
            }
        }
        if columns.len() <= most || !lack.is_finite() {
            return columns;
        }
        height += lack;
    }
}

/// The cursor as a part sees it that is seen in `slices`; `origin` is the corner of the whole.
fn cursor_in(slices: &[Slice], origin: Vector, cursor: mouse::Cursor) -> mouse::Cursor {
    let (at, over) = match cursor {
        mouse::Cursor::Available(at) => (at - origin, true),
        mouse::Cursor::Levitating(at) => (at - origin, false),
        mouse::Cursor::Unavailable => return cursor,
    };
    let parts = || {
        slices
            .iter()
            .filter_map(|slice| Some((slice.shown?, slice.by)))
    };
    if let Some((_, by)) = parts().find(|(shown, _)| shown.contains(at)) {
        let at = at + origin - by;
        return if over {
            mouse::Cursor::Available(at)
        } else {
            mouse::Cursor::Levitating(at)
        };
    }
    // Words that are being chosen are followed by the nearest column.
    let aside = |shown: &Rectangle| (shown.x - at.x).max(at.x - shown.x - shown.width).max(0.0);
    let nearest = parts().min_by(|(a, _), (b, _)| aside(a).total_cmp(&aside(b)));
    nearest.map_or(cursor, |(shown, by)| {
        let inside = Point::new(
            at.x.clamp(shown.x, shown.x + shown.width),
            at.y.clamp(shown.y, shown.y + (shown.height - 1.0).max(0.0)),
        );
        mouse::Cursor::Levitating(inside + origin - by)
    })
}

impl<M> Widget<M, Theme, Renderer> for Columns<'_, M> {
    fn children(&self) -> Vec<Tree> {
        self.parts
            .iter()
            .map(|part| Tree::new(&part.content))
            .collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let parts: Vec<_> = self.parts.iter().map(|part| &part.content).collect();
        tree.diff_children(&parts);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> Node {
        let room = limits.max().width;
        let (count, width) = self.tracks(room);
        let inside = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        let mut nodes = Vec::with_capacity(self.parts.len());
        let mut pieces = Vec::new();
        let (mut top, mut leads) = (0.0, false);
        for (at, (part, tree)) in self.parts.iter_mut().zip(&mut tree.children).enumerate() {
            let node = part.content.as_widget_mut().layout(tree, renderer, &inside);
            top += part.room;
            let first = pieces.len();
            pieces.extend(self::pieces(part, at, tree, &node, top));
            pieces[first].held = leads;
            leads = part.leads;
            top += node.size().height;
            nodes.push(node);
        }
        let columns = balanced(&pieces, count);
        let height =
            |column: &Range<usize>| pieces[column.end - 1].bottom - pieces[column.start].top;
        let high = columns.iter().map(height).fold(0.0, f32::max);
        self.seen = vec![Vec::new(); self.parts.len()];
        let mut tops = vec![0.0; self.parts.len()];
        for piece in pieces.iter().rev() {
            tops[piece.part] = piece.top;
        }
        for (n, column) in columns.iter().enumerate() {
            let left = n as f32 * (width + self.gap);
            let from = pieces[column.start].top;
            let mut own = pieces[column.clone()].iter().peekable();
            while let Some(first) = own.next() {
                let mut bottom = first.bottom;
                while let Some(next) = own.next_if(|next| next.part == first.part) {
                    bottom = next.bottom;
                }
                let at = Point::new(left, standard::snap(tops[first.part] - from));
                let slices = &mut self.seen[first.part];
                if slices.is_empty() {
                    nodes[first.part].move_to_mut(at);
                }
                let by = at - nodes[first.part].bounds().position();
                // A ring or a plate goes a little over the words; nothing else stands beside them.
                let shown = Rectangle::new(
                    Point::new(left - self.gap / 2.0, first.top - from),
                    Size::new(width + self.gap, bottom - first.top),
                );
                slices.push(Slice {
                    shown: Some(shown),
                    by,
                });
            }
        }
        for slices in &mut self.seen {
            if let [whole] = slices.as_mut_slice() {
                whole.shown = None;
            }
        }
        self.rules = (1..columns.len())
            .map(|n| n as f32 * (width + self.gap) - self.gap / 2.0)
            .collect();
        let all = count as f32 * (width + self.gap) - self.gap;
        let size = Size::new(if room.is_finite() { room } else { all }, high);
        Node::with_children(size, nodes)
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
            let parts = self.parts.iter_mut().zip(&mut tree.children);
            for ((part, tree), layout) in parts.zip(layout.children()) {
                let content = part.content.as_widget_mut();
                content.operate(tree, layout, renderer, operation);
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
        let origin = layout.position() - Point::ORIGIN;
        let parts = self.parts.iter_mut().zip(&mut tree.children);
        for (((part, tree), layout), seen) in parts.zip(layout.children()).zip(&self.seen) {
            let cursor = cursor_in(seen, origin, cursor);
            part.content.as_widget_mut().update(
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
        let origin = layout.position() - Point::ORIGIN;
        let parts = self.parts.iter().zip(&tree.children);
        (parts.zip(layout.children()).zip(&self.seen))
            .map(|(((part, tree), layout), seen)| {
                let cursor = cursor_in(seen, origin, cursor);
                let content = part.content.as_widget();
                content.mouse_interaction(tree, layout, cursor, viewport, renderer)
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
        let bounds = layout.bounds();
        let origin = bounds.position() - Point::ORIGIN;
        if let Some((width, color)) = self.rule {
            for x in &self.rules {
                let width = standard::snap(width).max(standard::hair());
                let line = Rectangle::new(
                    Point::new(standard::snap(bounds.x + x - width / 2.0), bounds.y),
                    Size::new(width, bounds.height),
                );
                if line.intersects(viewport) {
                    let line = Quad {
                        bounds: line,
                        ..Quad::default()
                    };
                    renderer.fill_quad(line, color);
                }
            }
        }
        let parts = self.parts.iter().zip(&tree.children);
        for (((part, tree), layout), seen) in parts.zip(layout.children()).zip(&self.seen) {
            let content = part.content.as_widget();
            let cursor = cursor_in(seen, origin, cursor);
            for Slice { shown, by } in seen {
                let Some(shown) = shown else {
                    content.draw(tree, renderer, theme, style, layout, cursor, viewport);
                    continue;
                };
                let Some(view) = (*shown + origin).intersection(viewport) else {
                    continue;
                };
                // The engine cuts the part of a pixel off towards the edge of the window, so a text that
                // begins above it would stand a pixel lower than its first lines do.
                let top = layout.bounds().y;
                let whole = (top * standard::scale()).floor() / standard::scale();
                let by = *by + Vector::new(0.0, whole - top);
                renderer.with_layer(view, |renderer| {
                    renderer.with_translation(by, |renderer| {
                        let view = view - by;
                        content.draw(tree, renderer, theme, style, layout, cursor, &view);
                    });
                });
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
        // What is divided between two columns is a text, and nothing opens from it.
        let parts = self.parts.iter_mut().zip(&mut tree.children);
        let open: Vec<_> = (parts.zip(layout.children()))
            .filter_map(|((part, tree), layout)| {
                let content = part.content.as_widget_mut();
                content.overlay(tree, layout, renderer, viewport, translation)
            })
            .collect();
        (!open.is_empty()).then(|| overlay::Group::with_children(open).overlay())
    }
}

impl<'a, M: 'a> From<Columns<'a, M>> for Element<'a, M> {
    fn from(columns: Columns<'a, M>) -> Self {
        Element::new(columns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::prose::{Level, heading, list, paragraph};
    use crate::testing::Film;
    use iced::widget::{Id, container, space};

    const STORY: &str = "The boat leaves at nine. Be on the pier a quarter of an hour before, with your \
                         ticket and something warm: it is cold out on the water. The way over takes two \
                         hours, and there is tea in the cabin.";

    fn piece(top: f32, bottom: f32, held: bool) -> Piece {
        Piece {
            part: 0,
            top,
            bottom,
            held,
        }
    }

    /// The columns of `columns` in a window `width` wide: for each part its slices.
    fn laid(
        mut columns: Columns<'static, ()>,
        width: f32,
    ) -> (Vec<Rectangle>, Vec<Vec<Slice>>, f32) {
        let renderer = crate::testing::renderer("tiny-skia").expect("tiny-skia");
        let mut tree = Tree::empty();
        tree.children = Widget::children(&columns);
        let limits = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        let node = columns.layout(&mut tree, &renderer, &limits);
        let parts = node.children().iter().map(Node::bounds).collect();
        (parts, columns.seen, node.size().height)
    }

    /// Blocks of the heights of `heights`, which are never divided, without room between them.
    fn stones(heights: &[f32]) -> Vec<Piece> {
        let mut top = 0.0;
        (heights.iter())
            .map(|height| {
                top += height;
                piece(top - height, top, false)
            })
            .collect()
    }

    /// Where Chromium ends its columns, by the number of blocks in each: `tests/css/columns.cjs`.
    #[test]
    fn the_columns_are_as_even_as_in_a_browser() {
        let measured = include_str!("../../tests/css/columns.txt");
        assert!(measured.lines().count() > 50);
        for line in measured.lines() {
            let [count, heights, want] = line.split('|').collect::<Vec<_>>()[..] else {
                panic!("{line}");
            };
            let numbers = |words: &str| -> Vec<f32> {
                words
                    .split_whitespace()
                    .map(|word| word.parse().expect("a number"))
                    .collect()
            };
            let heights = numbers(heights);
            let got = balanced(&stones(&heights), numbers(count)[0] as usize);
            let got: Vec<f32> = got.iter().map(|column| column.len() as f32).collect();
            assert_eq!(got, numbers(want), "{line}");
        }
    }

    #[test]
    fn what_is_held_goes_with_what_is_before_it() {
        let pieces = [
            piece(0.0, 50.0, false),
            piece(50.0, 60.0, false),
            piece(60.0, 80.0, true),
            piece(80.0, 100.0, false),
        ];
        assert_eq!(balanced(&pieces, 2), [0..1, 1..4]);
        // More columns than there is for them: the rest stays empty.
        assert_eq!(balanced(&pieces, 9), [0..1, 1..4]);
        assert!(balanced(&[], 3).is_empty());
    }

    #[test]
    fn there_are_as_many_columns_as_there_is_room_for() {
        let of = |columns: Columns<'static, ()>, room| columns.gap(20.0).tracks(room);
        let none = || columns([]);
        assert_eq!(of(none(), 420.0), (2, 200.0));
        assert_eq!(of(none().count(3), 400.0), (3, 120.0));
        assert_eq!(of(none().width(100.0), 340.0), (3, 100.0));
        assert_eq!(of(none().width(100.0), 339.0), (2, 159.0));
        assert_eq!(of(none().width(100.0).count(2), 900.0), (2, 440.0));
        assert_eq!(of(none().width(100.0), 60.0), (1, 60.0));
    }

    /// A paragraph goes on in the next column with two lines at least on each side, and a heading is never
    /// the last of a column.
    #[test]
    fn a_text_goes_on_in_the_next_column() {
        let line = paragraph::<()>("a");
        let line = laid(columns([line.into()]), 300.0).2;
        let mut all = 0;
        for width in (200..520).step_by(24).map(|width| width as f32) {
            let blocks = [
                heading(Level::Three, "One").into(),
                STORY.into(),
                heading(Level::Three, "Two").into(),
                STORY.into(),
                list([
                    "Tea",
                    "Bread",
                    "A map of the islands and of the ways between them",
                ])
                .into(),
            ];
            let (parts, seen, high) = laid(columns(blocks).count(3), width);
            let mut divided = 0;
            for (at, slices) in seen.iter().enumerate() {
                let Some(first) = slices.first() else {
                    panic!("{width}: nothing of {at} is seen");
                };
                assert_eq!(first.by, Vector::ZERO);
                divided += usize::from(slices.len() > 1);
                let sum: f32 = slices
                    .iter()
                    .filter_map(|slice| slice.shown)
                    .map(|it| it.height)
                    .sum();
                if slices.len() == 1 {
                    assert!(
                        parts[at].y + parts[at].height <= high + 1.0,
                        "{width}: {at}"
                    );
                    continue;
                }
                assert!((sum - parts[at].height).abs() < 0.5, "{width}: {at}");
                for shown in slices.iter().filter_map(|slice| slice.shown) {
                    assert!(shown.height > 2.0 * line - 0.5, "{width}: {at} {shown:?}");
                    assert!(shown.y + shown.height <= high + 0.5);
                }
            }
            all += divided;
            // Under a heading there is something of its text.
            for at in [0, 2] {
                assert_eq!(parts[at].x, parts[at + 1].x, "{width}");
            }
        }
        assert!(all > 10, "{all}");
    }

    /// The words of a divided paragraph are pressed where they are seen.
    #[test]
    fn a_link_answers_in_the_column_it_is_seen_in() {
        use crate::parts::prose::run;
        use crate::testing::touch::{press, release, run as touched};
        let view = || -> Element<'static, u8> {
            let words: Vec<_> = (0..8u8)
                .map(|at| run(format!("{at}{at}{at}{at}{at}{at}\n")).link(at))
                .collect();
            columns([paragraph(words).into()]).gap(20.0).into()
        };
        let line = crate::testing::texts(view(), Size::new(220.0, 400.0))[0]
            .1
            .height
            / 9.0;
        let click = |x: f32, row: f32| {
            let at = Point::new(x, (row + 0.5) * line);
            touched(view(), Size::new(220.0, 400.0), &[press(at), release(at)])
        };
        assert_eq!(click(5.0, 1.0), [1]);
        let other = click(125.0, 1.0);
        assert!(other.len() == 1 && other[0] >= 5, "{other:?}");
        assert_eq!(click(125.0, 0.0), [other[0] - 1]);
        // Between the columns there is nothing, nor under the last line.
        assert_eq!(click(112.0, 1.0), Vec::<u8>::new());
    }

    /// The same words in every column are the same pixels: the lines of all the columns stand side by side.
    #[test]
    fn the_lines_of_the_columns_stand_side_by_side() {
        let (width, size) = (100, Size::new(340.0, 120.0));
        let view: Columns<'static, ()> = columns([paragraph(["same words"; 15].join("\n")).into()]);
        // In a window whose parts end inside a pixel.
        let view = container(view.count(3).gap(20.0)).padding(iced::Padding::ZERO.top(4.5));
        let seen = crate::testing::pixels(view.into(), size, 1.0);
        let column = |n: usize| -> Vec<u8> {
            let rows = seen.chunks(340 * 4);
            rows.flat_map(|row| row[n * 120 * 4..(n * 120 + width) * 4].to_vec())
                .collect()
        };
        let rows = |n| -> Vec<usize> {
            let (one, other) = (column(0), column(n));
            let rows = one.chunks(width * 4).zip(other.chunks(width * 4));
            rows.enumerate()
                .filter(|(_, (a, b))| a != b)
                .map(|(y, _)| y)
                .collect()
        };
        assert_eq!(rows(1), Vec::<usize>::new());
        assert_eq!(rows(2), Vec::<usize>::new());
    }

    /// A text stretched to its width ends at the edge of every column, and where a word was broken the hyphen
    /// stands there. Only the last line of the paragraph is as long as its words.
    #[test]
    fn a_stretched_text_ends_at_the_edge_of_every_column() {
        use iced::widget::text::Alignment;
        let middle = |word: &str| (word.len() > 7).then_some(word.len() / 2);
        let (width, size) = (150, Size::new(320.0, 400.0));
        let text = paragraph(STORY).hyphens(move |word| middle(word).into_iter().collect());
        let text = text.align(Alignment::Justified);
        let line = crate::testing::texts(paragraph::<()>("a").into(), size)[0].1;
        let view: Columns<'static, ()> = columns([text.into()]).gap(20.0);
        let seen = crate::testing::pixels(view.into(), size, 1.0);
        let ground = seen[seen.len() - 4..].to_vec();
        // Where the ink of each line ends, column by column.
        let ends: Vec<usize> = (0..2)
            .flat_map(|n| {
                let rows: Vec<_> = seen.chunks(320 * 4).collect();
                let lines = rows.chunks(line.height as usize);
                let end = |rows: &[&[u8]]| {
                    (0..width).rfind(|x| {
                        let at = (n * (width + 20) + x) * 4;
                        rows.iter().any(|row| row[at..at + 4] != ground)
                    })
                };
                lines.filter_map(end).collect::<Vec<_>>()
            })
            .collect();
        let (last, others) = ends.split_last().expect("lines");
        assert!(others.len() > 6, "{ends:?}");
        assert!(others.iter().all(|end| *end >= width - 4), "{ends:?}");
        assert!(*last < width - 4, "{ends:?}");
    }

    /// Words are chosen from one column into another, and the mouse under the last line of a column takes the
    /// end of it, not what would be there in one long column.
    #[test]
    fn words_are_chosen_over_the_end_of_a_column() {
        use crate::parts::prose::tests::copied_in;
        use crate::testing::touch::{moved, press, release};
        let words = ["one", "two", "three", "four", "five", "six"];
        let view = || columns([paragraph(words.join("\n")).selectable().into()]).gap(20.0);
        let copied = |from: Point, to: Point| {
            let steps = [press(from), moved(to), release(to)];
            copied_in(view(), 220.0, &steps).expect("words")
        };
        let start = Point::new(0.0, 30.0);
        assert_eq!(
            copied(start, Point::new(215.0, 30.0)),
            words[1..5].join("\n")
        );
        assert_eq!(
            copied(start, Point::new(60.0, 190.0)),
            words[1..3].join("\n")
        );
    }

    /// What is not a text lies whole in one column, where a window may look for it.
    #[test]
    fn a_picture_stays_whole() {
        let picture = |name: &'static str| -> Element<'static, ()> {
            container(space().width(Length::Fill).height(60.0))
                .id(name)
                .into()
        };
        let view = || -> Element<'static, ()> {
            let all = ["a", "b", "c"].map(|name| picture(name).into());
            columns(all).count(3).gap(20.0).into()
        };
        let mut film = Film::new(Size::new(340.0, 200.0), 1.0);
        let places = ["a", "b", "c"].map(|name| film.bounds_of(view(), &Id::new(name)).unwrap());
        let want =
            [0.0, 120.0, 240.0].map(|x| Rectangle::new(Point::new(x, 0.0), Size::new(100.0, 60.0)));
        assert_eq!(places, want);
    }
}
