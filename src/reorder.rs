//! A list of rows that can be reordered: drag a row by its name and the row is lifted, a blue line
//! shows where it will land, and releasing sends a single "move from index to index" message. The
//! keyboard does the same: focus any part of a row and press Alt + Up / Down. Focus follows the row,
//! so pressing again moves it further. Esc cancels a drag.
//!
//! The drag lives in the widget, not in the application: the application only receives the finished
//! "move this" message. A single row cannot be reordered, so it gets no grip mark and no drag.
//!
//! Rows may differ in height. Tall rows (folds with a head and a body) are taken by their head only
//! ([`Reorder::head`]): the body is for its own knobs, and while a row is lifted only its head is
//! seen, so a long panel does not hide the places it could land in. Something dragged in from
//! elsewhere (an item of another list) can be dropped between the rows too ([`Reorder::outside`]):
//! the same blue line shows where, and the release sends "put it before row N".
//!
//! Rows that have keys ([`Reorder::keyed`], [`rows`] for a list that is not dragged) come and go for
//! the hand: a new row opens its place between its neighbours and comes into it, the place of a row
//! that went closes at once empty. Everything else — a new order, another list, an undo, a command —
//! is there at once.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::operation::{Focusable, Operation};
use iced::advanced::widget::{Id, Tree, Widget, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, overlay};
use iced::keyboard::{self, key::Named};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::Instant;

use iced::{
    Border, Color, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse,
    window,
};

use crate::parts::fold;
use crate::unfold::{self, Growth, Spring};
use crate::{motion, standard, theme};

/// How far the mouse travels with the button held before a click becomes a drag.
const DRAG_FROM: f32 = 4.0;
/// Thickness of the insertion line.
const LINE: f32 = 2.0;
/// A dot of the grip mark and the step between dots.
const DOT: f32 = 2.0;
const DOT_STEP: f32 = 4.0;

/// Rows that can be dragged into a new order; built by chaining and turned into an element with `into()`.
pub struct Reorder<'a, M> {
    rows: Vec<Element<'a, M>>,
    spacing: f32,
    /// Edges of a row taken by buttons: a drag starts between them, on the name.
    left: f32,
    right: f32,
    /// Margin to the left of the rows that holds the grip mark; dragging it works like the name.
    gutter: f32,
    /// Only the top of a row this tall takes a drag, and a lifted row shows only it.
    head: Option<f32>,
    /// Something from elsewhere is being dragged over the list: where a release puts it.
    outside: Option<Box<dyn Fn(usize) -> M + 'a>>,
    /// `None` — the rows are not dragged ([`rows`]).
    on_move: Option<Box<dyn Fn(usize, usize) -> M + 'a>>,
    keyed: Option<Keyed>,
}

/// Whose the rows are and how a new one comes.
struct Keyed {
    keys: Vec<u64>,
    growth: Growth,
    /// Which list this is ([`Reorder::list`]).
    list: u64,
    ground: Option<Color>,
}

fn hash(key: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    hasher.finish()
}

/// A list of `rows`; `on_move(from, to)` means the row at index `from` moves to index `to`.
#[doc(alias("sortable", "drag_and_drop"))]
pub fn reorder<'a, M>(
    rows: Vec<Element<'a, M>>,
    on_move: impl Fn(usize, usize) -> M + 'a,
) -> Reorder<'a, M> {
    Reorder {
        on_move: Some(Box::new(on_move)),
        ..still(rows)
    }
}

/// A list of `rows`, each with its key (what the row is, not where it stands), that come and go one
/// by one: see [`Reorder::keyed`]. For a list whose rows are dragged as well,
/// [`reorder`](reorder()) with keys.
pub fn rows<'a, M, K: Hash>(
    rows: impl IntoIterator<Item = (K, Element<'a, M>)>,
    growth: Growth,
) -> Reorder<'a, M> {
    let (keys, rows): (Vec<K>, Vec<_>) = rows.into_iter().unzip();
    still(rows).keyed(keys, growth)
}

fn still<M>(rows: Vec<Element<'_, M>>) -> Reorder<'_, M> {
    Reorder {
        rows,
        spacing: 0.0,
        left: 0.0,
        right: 0.0,
        gutter: 0.0,
        head: None,
        outside: None,
        on_move: None,
        keyed: None,
    }
}

impl<'a, M> Reorder<'a, M> {
    /// Sets the vertical gap between rows.
    #[must_use]
    pub fn spacing(self, spacing: f32) -> Self {
        Self { spacing, ..self }
    }

    /// Buttons on the left and right of a row: a drag cannot start on them.
    #[must_use]
    pub fn buttons(self, left: f32, right: f32) -> Self {
        Self {
            left,
            right,
            ..self
        }
    }

    /// Free margin of width `width` to the left of the rows, which holds the grip mark.
    #[must_use]
    pub fn grip(self, width: f32) -> Self {
        Self {
            gutter: width,
            ..self
        }
    }

    /// Rows are taken by their top `height` px only (the head of a fold), and a lifted row shows only
    /// that much, so the rows under it move up while it is dragged.
    #[must_use]
    pub fn head(self, height: f32) -> Self {
        Self {
            head: Some(height),
            ..self
        }
    }

    /// Something from elsewhere is dragged over the list (`dragging`, the application knows it): a
    /// blue line shows the place under the mouse, and a release there sends `on_drop(place)` — before
    /// the row of that index, the number of rows meaning the end. The release is not taken from
    /// others: the part where the drag began still hears it.
    #[must_use]
    pub fn outside(self, dragging: bool, on_drop: impl Fn(usize) -> M + 'a) -> Self {
        Self {
            outside: dragging.then(|| Box::new(on_drop) as Box<dyn Fn(usize) -> M + 'a>),
            ..self
        }
    }

    /// Names the rows, in their order, by what they are. A press of the mouse that adds a row opens a
    /// place for it as rows do, and the row comes into it by `growth` ([`Growth::Device`] for a card);
    /// the place of a row that went closes behind it. A row keeps the state of its parts wherever it
    /// goes. The list has to stay in the view while it is empty, or its first row has nowhere to come
    /// to.
    ///
    /// # Panics
    ///
    /// In a debug build, when there are not as many keys as rows.
    #[must_use]
    pub fn keyed<K: Hash>(self, keys: impl IntoIterator<Item = K>, growth: Growth) -> Self {
        let keys: Vec<u64> = keys.into_iter().map(hash).collect();
        debug_assert_eq!(keys.len(), self.rows.len(), "a key for each row");
        Self {
            keyed: Some(Keyed {
                keys,
                growth,
                list: 0,
                ground: None,
            }),
            ..self
        }
    }

    /// Which list this is, when one place shows many (the effects of the chosen sound): the rows of
    /// another one are there at once.
    #[must_use]
    pub fn list(mut self, which: impl Hash) -> Self {
        if let Some(keyed) = &mut self.keyed {
            keyed.list = hash(which);
        }
        self
    }

    /// The colour the list lies on, when it is not that of the panel or of the fold it is in: a row on
    /// its way is seen through it.
    #[must_use]
    pub fn ground(mut self, ground: Color) -> Self {
        if let Some(keyed) = &mut self.keyed {
            keyed.ground = Some(ground);
        }
        self
    }

    /// The lifted row and the height of it that is seen, when rows are taken by their head.
    fn lifted(&self, state: &State) -> Option<(usize, f32)> {
        state
            .press
            .filter(|press| press.dragging)
            .zip(self.head)
            .map(|(press, head)| (press.row, head))
    }

    /// Index of the row whose name or grip mark the mouse would grab at `at`.
    fn handle_at(&self, layout: Layout<'_>, at: Point) -> Option<usize> {
        if self.rows.len() < 2 || self.on_move.is_none() {
            return None;
        }
        layout.children().position(|row| {
            let bounds = row.bounds();
            let name = at.x >= bounds.x + self.left && at.x <= bounds.x + bounds.width - self.right;
            let grip = at.x >= bounds.x - self.gutter && at.x < bounds.x;
            let height = self
                .head
                .map_or(bounds.height, |head| head.min(bounds.height));
            at.y >= bounds.y && at.y < bounds.y + height && (name || grip)
        })
    }

    /// The row under the mouse, including its grip margin.
    fn row_at(&self, layout: Layout<'_>, at: Point) -> Option<usize> {
        layout.children().position(|row| {
            let bounds = row.bounds();
            at.x >= bounds.x - self.gutter
                && at.x <= bounds.x + bounds.width
                && at.y >= bounds.y
                && at.y < bounds.y + bounds.height
        })
    }

    /// Which part of which row is focused: the row, and the part counted from the start (or from the
    /// end if it is not the first one, because rows differ in part count: not every row has a ◆).
    fn focused_part(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
    ) -> Option<(usize, Part)> {
        for (row, ((element, layout), tree)) in self
            .rows
            .iter_mut()
            .zip(layout.children())
            .zip(&mut tree.children)
            .enumerate()
        {
            let mut parts = Parts::default();
            element
                .as_widget_mut()
                .operate(tree, layout, renderer, &mut parts);
            if let Some(at) = parts.focused {
                let part = if at == 0 {
                    Part::FromStart(0)
                } else {
                    Part::FromEnd(parts.count - 1 - at)
                };
                return Some((row, part));
            }
        }
        None
    }

    /// Focuses part `part` of row `to` and removes focus from the other rows.
    fn focus(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        to: usize,
        part: Part,
    ) {
        for (row, ((element, layout), tree)) in self
            .rows
            .iter_mut()
            .zip(layout.children())
            .zip(&mut tree.children)
            .enumerate()
        {
            let mut parts = Parts::default();
            element
                .as_widget_mut()
                .operate(tree, layout, renderer, &mut parts);
            let target = (row == to).then(|| match part {
                Part::FromStart(at) => at,
                Part::FromEnd(back) => parts.count.saturating_sub(back + 1),
            });
            element
                .as_widget_mut()
                .operate(tree, layout, renderer, &mut Give { target, count: 0 });
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Part {
    FromStart(usize),
    FromEnd(usize),
}

/// How many parts can take focus and which of them has it.
#[derive(Default)]
struct Parts {
    count: usize,
    focused: Option<usize>,
}

impl Operation for Parts {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() {
            self.focused = Some(self.count);
        }
        self.count += 1;
    }
}

/// Focuses part number `target` and unfocuses the others.
struct Give {
    target: Option<usize>,
    count: usize,
}

impl Operation for Give {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if self.target == Some(self.count) {
            state.focus();
        } else {
            state.unfocus();
        }
        self.count += 1;
    }
}

#[derive(Default)]
struct State {
    /// A press on a row name: the starting point and whether it has turned into a drag.
    press: Option<Press>,
    /// After a keyboard move: the row and part to focus once the application has reordered the rows
    /// (on the next frame).
    follow: Option<(usize, Part)>,
    /// The row under the mouse (with its grip margin) in the last frame, for the grip mark.
    hovered: Option<usize>,
    /// The keys of the rows and the list they are of.
    keys: Vec<u64>,
    list: u64,
    /// Places that are closing.
    holes: Vec<Hole>,
    /// When a key was pressed with Ctrl: an undo is not the answer of a hand to a row.
    typed: Option<Instant>,
}

/// Air before the row `before` (their number — after the last one) that goes to nothing: the place of a
/// row that went, or, below zero, the spacing of one that comes.
struct Hole {
    before: usize,
    height: Spring,
}

impl Hole {
    fn new(before: usize, height: f32, omega: f32) -> Self {
        let mut spring = Spring::still(height);
        spring.retarget(motion::flow(), 0.0, omega, std::time::Duration::ZERO);
        Self {
            before,
            height: spring,
        }
    }
}

/// The rows are those of `keyed` now: each keeps its tree, and what came or went by a hand sets off.
fn follow_keys<M>(tree: &mut Tree, rows: &[Element<'_, M>], keyed: &Keyed, spacing: f32) {
    let state = tree.state.downcast_mut::<State>();
    let same_list = state.list == keyed.list;
    if same_list && state.keys == keyed.keys && tree.children.len() == rows.len() {
        tree.diff_children(rows);
        return;
    }
    let keys = std::mem::replace(&mut state.keys, keyed.keys.clone());
    state.list = keyed.list;
    let mut left: Vec<Option<Tree>> = std::mem::take(&mut tree.children)
        .into_iter()
        .map(Some)
        .collect();
    // Where each row was, `None` for a new one.
    let mut from = Vec::with_capacity(rows.len());
    for (row, key) in rows.iter().zip(&keyed.keys) {
        let was = keys
            .iter()
            .zip(&left)
            .position(|(old, tree)| same_list && old == key && tree.is_some());
        let mut child = was
            .and_then(|at| left[at].take())
            .unwrap_or_else(|| Tree::new(row));
        child.diff(row);
        tree.children.push(child);
        from.push(was);
    }

    let recently = |at: Instant| motion::since(at) <= standard::duration(unfold::ANSWER);
    let kept: Vec<usize> = from.iter().copied().flatten().collect();
    let moves = same_list
        && motion::enabled()
        && unfold::by_hand()
        && !state.typed.is_some_and(recently)
        && kept.is_sorted()
        && (!kept.is_empty() || keys.is_empty() || rows.is_empty());
    if !moves {
        state.holes.clear();
        return;
    }
    // Before which row a place before the row `old` of the old list is now.
    let before = |old: usize| {
        from.iter()
            .position(|was| was.is_some_and(|was| was >= old))
            .unwrap_or(rows.len())
    };
    for hole in &mut state.holes {
        hole.before = before(hole.before);
    }
    let mut count = keys.len();
    let pace = Growth::Rows.pace();
    for (at, tree) in left.iter().enumerate() {
        if let Some(tree) = tree {
            count -= 1;
            let height = fold::height(tree) + if count > 0 { spacing } else { 0.0 };
            state.holes.push(Hole::new(before(at), height, pace.shut));
        }
    }
    for (at, was) in from.iter().enumerate() {
        if was.is_none() {
            fold::come(&mut tree.children[at], keyed.growth);
            count += 1;
            if count > 1 && spacing > 0.0 {
                state.holes.push(Hole::new(at.max(1), -spacing, pace.open));
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Press {
    row: usize,
    from: Point,
    dragging: bool,
}

/// The rows as they are seen: a lifted row with a head shows only its head.
fn seen(layout: Layout<'_>, lifted: Option<(usize, f32)>) -> impl Iterator<Item = Rectangle> + '_ {
    layout.children().enumerate().map(move |(at, row)| {
        let mut bounds = row.bounds();
        if let Some((row, head)) = lifted
            && row == at
        {
            bounds.height = bounds.height.min(head);
        }
        bounds
    })
}

/// Insertion place for the mouse at `at`: before the row with this index (`len` means the end).
/// `None` when the mouse is off the list (with half a row of slack, a short row's: a tall panel's
/// half would reach far past the list).
fn gap_at(layout: Layout<'_>, lifted: Option<(usize, f32)>, at: Point) -> Option<usize> {
    let bounds = layout.bounds();
    let slack = seen(layout, lifted)
        .map(|row| row.height / 2.0)
        .reduce(f32::min)
        .unwrap_or(0.0);
    let near = Rectangle {
        x: bounds.x - slack,
        y: bounds.y - slack,
        width: bounds.width + 2.0 * slack,
        height: bounds.height + 2.0 * slack,
    };
    near.contains(at).then(|| {
        seen(layout, lifted)
            .filter(|row| at.y > row.center_y())
            .count()
    })
}

/// Where row `from` ends up when dropped at place `gap`; `None` if it would stay where it is.
fn landing(from: usize, gap: usize) -> Option<usize> {
    let to = if gap > from { gap - 1 } else { gap };
    (to != from).then_some(to)
}

/// Middle of the insertion line before row `gap`.
fn line_y(
    layout: Layout<'_>,
    lifted: Option<(usize, f32)>,
    gap: usize,
    spacing: f32,
) -> Option<f32> {
    let mut rows = seen(layout, lifted);
    if gap == 0 {
        return rows.next().map(|row| row.y - spacing / 2.0);
    }
    rows.nth(gap - 1)
        .map(|row| row.y + row.height + spacing / 2.0)
}

impl<M: Clone> Widget<M, Theme, Renderer> for Reorder<'_, M> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        let (keys, list) = self
            .keyed
            .as_ref()
            .map_or_else(Default::default, |keyed| (keyed.keys.clone(), keyed.list));
        tree::State::new(State {
            keys,
            list,
            ..State::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.rows.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        match &self.keyed {
            Some(keyed) => follow_keys(tree, &self.rows, keyed, self.spacing),
            None => tree.diff_children(&self.rows),
        }
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.width(Length::Fill).max().width;
        let state = tree.state.downcast_ref::<State>();
        let lifted = self.lifted(state);
        let now = motion::flow();
        let hole = |before: usize| -> f32 {
            let holes = state.holes.iter().filter(|hole| hole.before == before);
            holes
                .map(|hole| hole.height.value(now))
                .sum::<f32>()
                .round()
        };
        let mut y = 0.0;
        let mut nodes = Vec::with_capacity(self.rows.len());
        for (at, (row, tree)) in self.rows.iter_mut().zip(&mut tree.children).enumerate() {
            let node = row.as_widget_mut().layout(
                tree,
                renderer,
                &layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY)),
            );
            if !nodes.is_empty() {
                y += self.spacing;
            }
            y += hole(at);
            let mut height = node.size().height;
            if let Some((row, head)) = lifted
                && row == at
            {
                height = height.min(head);
            }
            nodes.push(node.move_to(Point::new(0.0, y)));
            y += height;
        }
        y += hole(nodes.len());
        layout::Node::with_children(Size::new(width, y.max(0.0)), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.traverse(&mut |operation| {
            for ((row, layout), tree) in self
                .rows
                .iter_mut()
                .zip(layout.children())
                .zip(&mut tree.children)
            {
                row.as_widget_mut()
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
        let redraw = matches!(event, Event::Window(window::Event::RedrawRequested(_)));
        if self.keyed.is_some() {
            let state = tree.state.downcast_mut::<State>();
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::ButtonReleased(_)) => {
                    unfold::touched()
                }
                Event::Keyboard(keyboard::Event::KeyPressed { modifiers, .. })
                    if modifiers.command() =>
                {
                    state.typed = Some(motion::now());
                }
                Event::Window(window::Event::RedrawRequested(_)) if !state.holes.is_empty() => {
                    let now = motion::flow();
                    state.holes.retain(|hole| !hole.height.resting(now));
                    shell.invalidate_layout();
                    shell.request_redraw();
                }
                _ => {}
            }
        }
        // The application has reordered the rows: let focus follow the row.
        if redraw && let Some((to, part)) = tree.state.downcast_mut::<State>().follow.take() {
            self.focus(tree, layout, renderer, to, part);
            shell.request_redraw();
        }

        if let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event {
            if *key == keyboard::Key::Named(Named::Escape)
                && tree
                    .state
                    .downcast_ref::<State>()
                    .press
                    .is_some_and(|press| press.dragging)
            {
                tree.state.downcast_mut::<State>().press = None;
                if self.head.is_some() {
                    shell.invalidate_layout();
                }
                shell.capture_event();
                shell.request_redraw();
                return;
            }
            let step: Option<isize> = match key {
                keyboard::Key::Named(Named::ArrowUp) => Some(-1),
                keyboard::Key::Named(Named::ArrowDown) => Some(1),
                _ => None,
            };
            if let Some(step) = step
                && self.on_move.is_some()
                && *modifiers == keyboard::Modifiers::ALT
                && self.rows.len() > 1
                && let Some((row, part)) = self.focused_part(tree, layout, renderer)
            {
                // The key is ours even at the edge: otherwise it would reach whatever else listens for Alt + arrows.
                shell.capture_event();
                if let Some(on_move) = &self.on_move
                    && let Some(to) = row
                        .checked_add_signed(step)
                        .filter(|&to| to < self.rows.len())
                {
                    shell.publish(on_move(row, to));
                    tree.state.downcast_mut::<State>().follow = Some((to, part));
                    shell.request_redraw();
                }
                return;
            }
        }

        // Something from elsewhere is dragged over: the line follows the mouse, a release drops it.
        if let Some(on_drop) = &self.outside {
            match event {
                Event::Mouse(mouse::Event::CursorMoved { .. }) => shell.request_redraw(),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                    if let Some(gap) = cursor.position().and_then(|at| gap_at(layout, None, at)) {
                        shell.publish(on_drop(gap));
                    }
                    shell.request_redraw();
                }
                _ => {}
            }
        }

        let state = tree.state.downcast_mut::<State>();
        // The window lost the mouse (another window opened, Alt + Tab): the release will not arrive here.
        if matches!(event, Event::Window(window::Event::Unfocused)) {
            state.press = None;
        }
        // The list changed under a pressed row (a row was removed): the press points at nothing.
        if state
            .press
            .is_some_and(|press| press.row >= self.rows.len())
        {
            state.press = None;
        }
        if let Some(press) = state.press {
            match event {
                Event::Mouse(mouse::Event::CursorMoved { position }) => {
                    let at = crate::pointer::here(cursor, *position);
                    let dragging = press.dragging || at.distance(press.from) > DRAG_FROM;
                    state.press = Some(Press { dragging, ..press });
                    if dragging && !press.dragging && self.head.is_some() {
                        // The lifted row folds to its head: the rows under it move up.
                        shell.invalidate_layout();
                    }
                    if dragging {
                        shell.capture_event();
                        shell.request_redraw();
                        return;
                    }
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                    let lifted = self.lifted(state);
                    state.press = None;
                    if press.dragging {
                        if self.head.is_some() {
                            shell.invalidate_layout();
                        }
                        if let Some(on_move) = &self.on_move
                            && let Some(to) = cursor
                                .position()
                                .and_then(|at| gap_at(layout, lifted, at))
                                .and_then(|gap| landing(press.row, gap))
                        {
                            shell.publish(on_move(press.row, to));
                        }
                        // The release is not passed to the rows, so buttons under the mouse are not pressed.
                        shell.capture_event();
                        shell.request_redraw();
                        return;
                    }
                }
                _ => {}
            }
        }

        for ((row, layout), tree) in self
            .rows
            .iter_mut()
            .zip(layout.children())
            .zip(&mut tree.children)
        {
            row.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }

        // Also a press that a part of the row took: a row whose name is a button is dragged by it.
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event
            && let Some(at) = cursor.position()
        {
            let row = self.handle_at(layout, at);
            tree.state.downcast_mut::<State>().press = row.map(|row| Press {
                row,
                from: at,
                dragging: false,
            });
        }

        // The grip mark sits on the row under the mouse: redraw when that row changes.
        let over = cursor.position().and_then(|at| self.row_at(layout, at));
        let state = tree.state.downcast_mut::<State>();
        if redraw {
            state.hovered = over;
        } else if state.hovered != over {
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
        if tree
            .state
            .downcast_ref::<State>()
            .press
            .is_some_and(|press| press.dragging)
        {
            return mouse::Interaction::Grabbing;
        }
        let rows = self
            .rows
            .iter()
            .zip(layout.children())
            .zip(&tree.children)
            .map(|((row, layout), tree)| {
                row.as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default();
        if rows == mouse::Interaction::None
            && cursor
                .position()
                .is_some_and(|at| self.handle_at(layout, at).is_some())
        {
            mouse::Interaction::Grab
        } else {
            rows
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
        let state = tree.state.downcast_ref::<State>();
        let dragged = state.press.filter(|press| press.dragging);
        let lifted = self.lifted(state);
        let fill = |renderer: &mut Renderer, bounds: Rectangle, color, radius: f32| {
            renderer.fill_quad(
                Quad {
                    bounds,
                    border: Border {
                        radius: radius.into(),
                        ..Border::default()
                    },
                    ..Quad::default()
                },
                color,
            );
        };
        // The lifted row gets a plate under its contents; a head of a panel floats (below).
        if let Some(press) = dragged
            && lifted.is_none()
            && let Some(row) = seen(layout, lifted).nth(press.row)
        {
            fill(
                renderer,
                row,
                theme::control(),
                crate::standard::LIST_ROW.live_r(),
            );
        }
        // Rows do not react to the mouse during a drag: hover highlights and buttons would distract.
        let seen = if dragged.is_some() {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        for (at, ((row, layout), tree)) in self
            .rows
            .iter()
            .zip(layout.children())
            .zip(&tree.children)
            .enumerate()
        {
            match lifted {
                // A lifted row with a head shows the head only, on a floating plate (a shadow under
                // it): its body would lie over the rows that moved up, and the plate cuts it.
                Some((row_at, head)) if row_at == at => {
                    let mut strip = layout.bounds();
                    strip.height = strip.height.min(head);
                    crate::parts::surface::plate(
                        renderer,
                        &crate::parts::surface::held_skin(),
                        strip,
                        viewport,
                        |renderer, clip| {
                            row.as_widget()
                                .draw(tree, renderer, theme, style, layout, seen, clip);
                        },
                    );
                }
                _ => row
                    .as_widget()
                    .draw(tree, renderer, theme, style, layout, seen, viewport),
            }
        }
        let still = self.rows.len() < 2 || self.on_move.is_none();
        if still && self.outside.is_none() {
            return;
        }
        // Grip mark: two columns of three dots on the hovered or lifted row.
        let marked = dragged
            .map(|press| press.row)
            .or_else(|| cursor.position().and_then(|at| self.row_at(layout, at)))
            .filter(|_| self.on_move.is_some());
        if let Some(row) = marked.and_then(|at| layout.children().nth(at)) {
            let mut bounds = row.bounds();
            // A row taken by its head shows the grip by the head.
            if let Some(head) = self.head {
                bounds.height = bounds.height.min(head);
            }
            let x = bounds.x - self.gutter / 2.0 - (DOT_STEP + DOT) / 2.0;
            let y = bounds.center_y() - (2.0 * DOT_STEP + DOT) / 2.0;
            for column in 0..2u8 {
                for line in 0..3u8 {
                    fill(
                        renderer,
                        Rectangle::new(
                            Point::new(
                                x + f32::from(column) * DOT_STEP,
                                y + f32::from(line) * DOT_STEP,
                            ),
                            Size::new(DOT, DOT),
                        ),
                        theme::text_faint(),
                        DOT / 2.0,
                    );
                }
            }
        }
        let line = if let Some(press) = dragged {
            cursor
                .position()
                .and_then(|at| gap_at(layout, lifted, at))
                .filter(|&gap| landing(press.row, gap).is_some())
        } else if self.outside.is_some() {
            cursor.position().and_then(|at| gap_at(layout, None, at))
        } else {
            None
        };
        if let Some(gap) = line
            && let Some(y) = line_y(layout, lifted, gap, self.spacing)
        {
            let bounds = layout.bounds();
            fill(
                renderer,
                Rectangle::new(
                    Point::new(bounds.x, y - LINE / 2.0),
                    Size::new(bounds.width, LINE),
                ),
                theme::accent(),
                LINE / 2.0,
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
        overlay::from_children(
            &mut self.rows,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, M: Clone + 'a> From<Reorder<'a, M>> for Element<'a, M> {
    fn from(mut reorder: Reorder<'a, M>) -> Self {
        if let Some(Keyed { growth, ground, .. }) = reorder.keyed {
            let rows = std::mem::take(&mut reorder.rows).into_iter();
            reorder.rows = rows
                .map(|row| fold::place(row, growth, ground).into())
                .collect();
        }
        Element::new(reorder)
    }
}

#[cfg(test)]
mod tests;
