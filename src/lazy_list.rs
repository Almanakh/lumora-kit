//! A list that builds only what is on screen (the web's "virtual list", as
//! TanStack Virtual does it): every row comes with an estimate of its height and a way to build
//! it. The list knows its whole height from the estimates, builds the rows in the part of the
//! scroll that is seen (and one screen around it), measures them and keeps their real heights.
//! When the scroll moves past what is built, the list lays itself out again — the next rows are
//! built, the far ones dropped.
//!
//! The list lives inside a `scrollable` (which passes the seen part as the viewport). Rows far
//! from the screen are not in the widget tree: an id search, the text of a test or a tooltip finds
//! only built rows. Scrolling to a row is done by its offset, as before (`app::browse`).

use std::collections::BTreeMap;

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse};

/// How much is built around the seen part, above and below: one screen of this many pixels at
/// least, so a small scroll never shows an empty strip.
const AROUND: f32 = 600.0;
/// What is built before the list knows the seen part (its first layout): a tall window's worth.
const FIRST: f32 = 1400.0;

/// A row of the list: a height estimate and how to build it.
pub struct LazyRow<'a, M> {
    estimate: f32,
    build: Box<dyn Fn() -> Element<'a, M> + 'a>,
}

/// A row of about `estimate` px built by `build` when it comes near the screen.
pub fn row<'a, M>(estimate: f32, build: impl Fn() -> Element<'a, M> + 'a) -> LazyRow<'a, M> {
    LazyRow {
        estimate,
        build: Box::new(build),
    }
}

/// The list of `rows` one under another.
pub fn lazy_list<'a, M>(rows: Vec<LazyRow<'a, M>>) -> LazyList<'a, M> {
    LazyList {
        rows,
        spacing: 0.0,
        around: AROUND,
        first: FIRST,
        built: Vec::new(),
    }
}

/// A virtual list: only the rows near the visible part of the scroll are built. Made with
/// [`lazy_list`].
pub struct LazyList<'a, M> {
    rows: Vec<LazyRow<'a, M>>,
    spacing: f32,
    around: f32,
    first: f32,
    /// The rows built at the last layout, in order; their indices are in [`State::built`].
    built: Vec<Element<'a, M>>,
}

impl<M> LazyList<'_, M> {
    /// The gap between rows (`gap`).
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// The height of the scroll the list lies in, where it is known and small (the plate of a menu):
    /// that much is built around the seen part, not a screen of the window.
    pub fn view(mut self, height: f32) -> Self {
        self.around = height;
        self.first = 2.0 * height;
        self
    }
}

#[derive(Default)]
struct State {
    /// Real heights of rows that were built (by index); the rest go by their estimate.
    measured: Vec<Option<f32>>,
    /// The estimates of the last layout: a row with another one has changed, so the height measured
    /// before is not its height any more.
    estimates: Vec<f32>,
    spacing: f32,
    /// Indices of the built rows, in order: `tree.children` and [`LazyList::built`] follow them.
    built: Vec<usize>,
    /// The part of the list seen last, from its top: (top, bottom). `None` — not seen yet.
    seen: Option<(f32, f32)>,
    /// The part of the list the built rows cover: (top, bottom).
    covered: (f32, f32),
}

impl State {
    /// The span to build for the seen part `seen`: `around` it, or the `first` of the list.
    fn wanted(seen: Option<(f32, f32)>, around: f32, first: f32) -> (f32, f32) {
        match seen {
            Some((top, bottom)) => {
                let around = around.max(bottom - top);
                (top - around, bottom + around)
            }
            None => (0.0, first),
        }
    }

    fn height(&self, index: usize) -> f32 {
        self.measured[index].unwrap_or(self.estimates[index])
    }

    /// Whether the built rows cover the seen part.
    fn covers(&self, seen: (f32, f32)) -> bool {
        self.covered.0 <= seen.0.max(0.0) && seen.1 <= self.covered.1
    }
}

/// The state of the list whose tree is `tree`, once it is laid out; `None` for any other widget.
fn state_of(tree: &Tree) -> Option<&State> {
    (tree.tag == tree::Tag::of::<State>()).then(|| tree.state.downcast_ref::<State>())
}

/// Where the row `index` stands among the built children of `tree`; `None` for a row that is not
/// built. In any other widget the children are all there, in order.
pub(crate) fn place_of(tree: &Tree, index: usize) -> Option<usize> {
    match state_of(tree) {
        Some(state) => state.built.binary_search(&index).ok(),
        None => (index < tree.children.len()).then_some(index),
    }
}

/// The top of the row `index` in the list and the height of the whole list, built or not.
pub(crate) fn top_and_whole(tree: &Tree, index: usize) -> Option<(f32, f32)> {
    let state = state_of(tree)?;
    let count = state.estimates.len();
    if index >= count {
        return None;
    }
    let span = |rows: std::ops::Range<usize>| -> f32 {
        rows.map(|at| state.height(at) + state.spacing).sum()
    };
    let top = span(0..index);
    Some((top, top + span(index..count) - state.spacing))
}

/// The list is about to be scrolled so that the part `seen` shows: the next layout builds it. Whether
/// a layout is needed for it.
pub(crate) fn look_at(tree: &mut Tree, seen: (f32, f32)) -> bool {
    if tree.tag != tree::Tag::of::<State>() {
        return false;
    }
    let state = tree.state.downcast_mut::<State>();
    state.seen = Some(seen);
    !state.covers(seen)
}

impl<'a, M> Widget<M, Theme, Renderer> for LazyList<'a, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        Vec::new()
    }

    fn diff(&self, _tree: &mut Tree) {
        // Which rows exist is known only at layout: the diff is done there.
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
        let state = tree.state.downcast_mut::<State>();
        if state.measured.len() != self.rows.len() {
            // Other rows: the heights and trees by index are someone else's.
            state.measured = vec![None; self.rows.len()];
            state.built.clear();
            tree.children.clear();
        } else {
            for ((row, was), measured) in self
                .rows
                .iter()
                .zip(&state.estimates)
                .zip(&mut state.measured)
            {
                if row.estimate != *was {
                    *measured = None;
                }
            }
        }
        state.estimates.clear();
        state
            .estimates
            .extend(self.rows.iter().map(|row| row.estimate));
        state.spacing = self.spacing;
        let (from, to) = State::wanted(state.seen, self.around, self.first);
        // A second layout of the same view (a scroll lays its content out twice, to give its bar the
        // room) takes the rows that are built already.
        let mut ready: BTreeMap<usize, Element<'a, M>> = state
            .built
            .iter()
            .copied()
            .zip(self.built.drain(..))
            .collect();
        let mut old: BTreeMap<usize, Tree> =
            state.built.drain(..).zip(tree.children.drain(..)).collect();
        let mut nodes = Vec::new();
        let mut covered: Option<(f32, f32)> = None;
        let mut y = 0.0;
        for (index, row) in self.rows.iter().enumerate() {
            let guess = state.measured[index].unwrap_or(row.estimate);
            let height = if y + guess >= from && y <= to {
                let (mut element, fresh) = match ready.remove(&index) {
                    Some(element) => (element, false),
                    None => ((row.build)(), true),
                };
                let mut child = match old.remove(&index) {
                    Some(mut child) => {
                        if fresh {
                            child.diff(element.as_widget());
                        }
                        child
                    }
                    None => Tree::new(element.as_widget()),
                };
                let node = element.as_widget_mut().layout(
                    &mut child,
                    renderer,
                    &layout::Limits::new(Size::new(width, 0.0), Size::new(width, f32::INFINITY)),
                );
                let height = node.size().height;
                state.measured[index] = Some(height);
                nodes.push(node.move_to(iced::Point::new(0.0, y)));
                self.built.push(element);
                tree.children.push(child);
                state.built.push(index);
                covered = Some(covered.map_or((y, y + height), |(top, _)| (top, y + height)));
                height
            } else {
                guess
            };
            y += height + self.spacing;
        }
        let total = (y - self.spacing).max(0.0);
        // The first and the last row built — nothing is missing above or below. Nothing built (an
        // empty list, or a window past the end) — the span asked for, so the list does not ask
        // for a layout again and again.
        let first = state.built.first() == Some(&0);
        let last = state.built.last() == Some(&self.rows.len().saturating_sub(1));
        state.covered = covered.map_or((from, to), |(top, bottom)| {
            (
                if first { f32::NEG_INFINITY } else { top },
                if last { f32::INFINITY } else { bottom },
            )
        });
        layout::Node::with_children(Size::new(width, total), nodes)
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
        let bounds = layout.bounds();
        let seen = (
            viewport.y - bounds.y,
            viewport.y + viewport.height - bounds.y,
        );
        let state = tree.state.downcast_mut::<State>();
        state.seen = Some(seen);
        if !state.covers(seen) {
            shell.invalidate_layout();
            shell.request_redraw();
        }
        for ((child, state), layout) in self
            .built
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            child.as_widget_mut().update(
                state, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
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
        for ((child, state), layout) in self
            .built
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .filter(|(_, layout)| layout.bounds().intersects(viewport))
        {
            child
                .as_widget()
                .draw(state, renderer, theme, style, layout, cursor, viewport);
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
        self.built
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((child, state), layout)| {
                child
                    .as_widget()
                    .mouse_interaction(state, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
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
            for ((child, state), layout) in self
                .built
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                child
                    .as_widget_mut()
                    .operate(state, layout, renderer, operation);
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
        overlay::from_children(
            &mut self.built,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, M: 'a> From<LazyList<'a, M>> for Element<'a, M> {
    fn from(list: LazyList<'a, M>) -> Self {
        Element::new(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::{scrollable, text};
    use std::cell::Cell;
    use std::rc::Rc;

    /// `count` rows of 20 px, each counting its builds into `builds`.
    fn rows<'a>(count: usize, builds: &Rc<Cell<usize>>) -> Element<'a, ()> {
        let rows = (0..count)
            .map(|n| {
                let builds = Rc::clone(builds);
                row(20.0, move || {
                    builds.set(builds.get() + 1);
                    text(format!("Row {n}")).height(20).into()
                })
            })
            .collect();
        crate::parts::scrollbar::vertical(scrollable(lazy_list(rows).spacing(1.0)).height(600))
            .into()
    }

    #[test]
    fn only_the_rows_near_the_screen_are_built() {
        let builds = Rc::new(Cell::new(0));
        let texts = crate::testing::texts(rows(5_000, &builds), Size::new(300.0, 600.0));
        assert!(texts.iter().any(|(words, _)| words == "Row 0"), "{texts:?}");
        assert!(!texts.iter().any(|(words, _)| words == "Row 4999"));
        // The first layout builds a tall window's worth; then the seen part and a screen around.
        assert!(builds.get() < 200, "{} rows built of 5 000", builds.get());
    }

    #[test]
    fn a_scroll_to_the_end_builds_the_last_rows() {
        let builds = Rc::new(Cell::new(0));
        let mut ui = iced_test::simulator::Simulator::with_size(
            iced_test::core::Settings::default(),
            Size::new(300.0, 600.0),
            rows(5_000, &builds),
        );
        ui.point_at(iced::Point::new(150.0, 300.0));
        let _ = ui.simulate([Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels {
                x: 0.0,
                y: -1_000_000.0,
            },
        })]);
        let _ = ui.simulate([Event::Window(iced::window::Event::RedrawRequested(
            crate::motion::now(),
        ))]);
        assert!(
            ui.find("Row 4999").is_ok(),
            "the last row after a scroll to the end"
        );
        assert!(
            ui.find("Row 0").is_err(),
            "the first row is far from the screen"
        );
        assert!(builds.get() < 400, "{} rows built of 5 000", builds.get());
    }

    #[test]
    fn a_built_row_keeps_its_real_height() {
        // A row taller than its estimate pushes the next one down by its real height.
        let list: Element<'_, ()> = lazy_list(vec![
            row(20.0, || text("Tall").height(50).into()),
            row(20.0, || text("Next").height(20).into()),
        ])
        .into();
        let texts = crate::testing::texts(list, Size::new(300.0, 600.0));
        let next = texts
            .iter()
            .find(|(words, _)| words == "Next")
            .map(|(_, at)| at.y)
            .expect("next row");
        assert!((next - 50.0).abs() < 0.5, "next row at {next}");
    }

    /// A folder far from the screen that opened: its new estimate counts, not the height it had when
    /// it was last built, or a scroll to what is in it stops short.
    #[test]
    fn a_far_row_with_a_new_estimate_forgets_its_height() {
        let list = |last: f32| -> Element<'static, ()> {
            let rows = (0..200)
                .map(|at| if at == 199 { last } else { 20.0 })
                .map(|height| row(height, move || iced::widget::space().height(height).into()))
                .collect();
            let content = iced::widget::container(lazy_list(rows)).id("list");
            crate::parts::scrollbar::vertical(scrollable(content).height(Length::Fill)).into()
        };
        let room = Size::new(300.0, 600.0);
        let mut film = crate::testing::Film::new(room, 1.0);
        let over = mouse::Cursor::Available(iced::Point::new(150.0, 300.0));
        let wheel = |film: &mut crate::testing::Film, last: f32, y: f32| {
            let delta = mouse::ScrollDelta::Pixels { x: 0.0, y };
            let wheel = Event::Mouse(mouse::Event::WheelScrolled { delta });
            let _ = film.frame(list(last), &[wheel], over, false);
            for _ in 0..3 {
                let _ = film.frame(list(last), &[], over, false);
            }
        };
        // The last row is built and measured; then the list goes back to its top.
        wheel(&mut film, 20.0, -1_000_000.0);
        wheel(&mut film, 20.0, 1_000_000.0);
        let _ = film.frame(list(900.0), &[], over, false);
        let whole = film.bounds_of(list(900.0), &iced::widget::Id::new("list"));
        assert_eq!(whole.expect("the list").height, 199.0 * 20.0 + 900.0);
    }
}
