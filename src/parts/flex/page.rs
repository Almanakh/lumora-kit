//! The widget of the boxes. All of them are one widget with one layout, so the rules see them all; the
//! elements in them are its children.

use iced::advanced::layout::{self, Layout, Node};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};
use taffy::style as css;
use taffy::{AvailableSpace, LayoutInput, MaybeResolve};

use super::engine::{Engine, Shape};
use super::values;
use super::words::{Known, Leaf};
use super::{Body, Change, Count, Div, Rules, Widths};
use crate::finish::lifted;
use crate::parts::frame::skin::Skin;
use crate::{focus, standard};

/// A box and where it is among the others. They stand in the order of the program, each before those
/// in it.
struct Cell<'a, M> {
    /// The rules as they were told, and as they are at the width of now if some depend on it.
    said: Rules,
    now: Option<Rules>,
    widths: Vec<(Widths, Change<'a, M>)>,
    /// Is told how many columns stand in it.
    counts: Option<Count<'a, M>>,
    around: Option<usize>,
    /// Those that stand in it, in the order they are laid out.
    line: Vec<usize>,
    /// The same in the order they are drawn, and whether one lies over those before it.
    drawn: Vec<(usize, bool)>,
    /// Which of the elements is in it.
    leaf: Option<usize>,
    /// It is there, and so is every box around it.
    there: bool,
    /// Its turn when the whole is drawn.
    turn: usize,
    /// It lies over the boxes drawn before it.
    over: bool,
    /// Something in it has the focus.
    focused: bool,
}

impl<M> Cell<'_, M> {
    fn rules(&self) -> &Rules {
        self.now.as_ref().unwrap_or(&self.said)
    }

    /// The look of now.
    fn skin(&self) -> &Skin {
        let rules = self.rules();
        let within = rules.within.as_deref().filter(|_| self.focused);
        within.unwrap_or(&rules.skin)
    }
}

pub(super) struct Page<'a, M> {
    cells: Vec<Cell<'a, M>>,
    elements: Vec<Element<'a, M>>,
}

impl<'a, M> Page<'a, M> {
    fn new(root: Div<'a, M>) -> Self {
        let mut page = Self {
            cells: Vec::new(),
            elements: Vec::new(),
        };
        page.add(root, None);
        page
    }

    fn add(&mut self, div: Div<'a, M>, around: Option<usize>) {
        let at = self.cells.len();
        self.cells.push(Cell {
            said: div.rules,
            now: None,
            widths: div.widths,
            counts: div.counts,
            around,
            line: Vec::new(),
            drawn: Vec::new(),
            leaf: None,
            there: true,
            turn: 0,
            over: false,
            focused: false,
        });
        if let Some(around) = around {
            self.cells[around].line.push(at);
        }
        match div.body {
            Body::Boxes(boxes) => {
                for more in boxes {
                    self.add(more, Some(at));
                }
            }
            Body::Element(element) => {
                self.cells[at].leaf = Some(self.elements.len());
                self.elements.push(element);
            }
        }
    }

    /// Takes the rules that hold where the whole is `width` wide, and puts the boxes in order by them.
    fn dress(&mut self, width: f32) {
        for at in 0..self.cells.len() {
            let around = self.cells[at].around;
            let there = around.is_none_or(|around| self.cells[around].there);
            let cell = &mut self.cells[at];
            if !cell.widths.is_empty() {
                let mut div = Div {
                    rules: cell.said.clone(),
                    body: Body::Boxes(Vec::new()),
                    widths: Vec::new(),
                    counts: None,
                };
                for (widths, change) in &cell.widths {
                    if widths.hold(width) {
                        div = change(div);
                    }
                }
                cell.now = Some(div.rules);
            }
            let rules = cell.rules();
            let over = rules.z.is_some()
                || rules.css.position != css::Position::Static
                || rules.skin.effects.any()
                || rules.within.as_ref().is_some_and(|skin| skin.effects.any());
            cell.there = there && !rules.hidden;
            cell.over = over;
        }
        for at in 0..self.cells.len() {
            let mut line = std::mem::take(&mut self.cells[at].line);
            // Both sorts keep the order of the program among equals. Only a line and a grid have one of
            // their own.
            let block = self.cells[at].rules().css.display == css::Display::Block;
            line.sort_by_key(|kid| {
                let order = self.cells[*kid].rules().order;
                (if block { 0 } else { order }, *kid)
            });
            let mut drawn: Vec<(usize, bool)> = (line.iter())
                .filter(|kid| self.cells[**kid].there)
                .map(|kid| (*kid, self.cells[*kid].over))
                .collect();
            drawn.sort_by_key(|(kid, over)| {
                let z = self.cells[*kid].rules().z.unwrap_or(0);
                (z.min(0), *over && z >= 0, z)
            });
            // What lies under the others is drawn first, and then they are over it.
            let under = |kid: usize| self.cells[kid].rules().z.is_some_and(|z| z < 0);
            for n in 1..drawn.len() {
                drawn[n].1 |= under(drawn[n - 1].0);
            }
            for (kid, over) in &drawn {
                self.cells[*kid].over = *over;
            }
            self.cells[at].line = line;
            self.cells[at].drawn = drawn;
        }
        let mut turn = 0;
        self.count(0, &mut turn);
    }

    /// Numbers the box `at` and those in it in the order they are drawn.
    fn count(&mut self, at: usize, turn: &mut usize) {
        self.cells[at].turn = *turn;
        *turn += 1;
        for n in 0..self.cells[at].drawn.len() {
            self.count(self.cells[at].drawn[n].0, turn);
        }
    }

    /// The rules of the box `at` for the engine, with what its element says of its own size.
    fn style(&self, at: usize, hints: &[Size<Length>]) -> css::Style {
        let cell = &self.cells[at];
        let rules = cell.rules();
        let mut style = rules.engine();
        let mut shaped = true;
        let around = cell.around.map(|around| &self.cells[around].rules().css);
        let row = (around.filter(|around| around.display == css::Display::Flex)).map(|around| {
            use css::FlexDirection::{Row, RowReverse};
            matches!(around.flex_direction, Row | RowReverse)
        });
        if let (Some(row), Some(around)) = (row, around) {
            in_line(&mut style, around, row);
        } else if around.is_some_and(|around| around.display == css::Display::Grid) {
            // A column asks a box that says how narrow it may be for that, and not for its longest word.
            if !style.min_size.width.is_auto() {
                style.overflow.x = css::Overflow::Hidden;
            }
            // A side that takes all there is left needs no word where the box stands; a box too wide
            // for its cell begins where that does.
            let margin = style.margin;
            if margin.left.is_auto() || margin.right.is_auto() {
                style.justify_self = Some(css::AlignItems::START);
            }
            if margin.top.is_auto() || margin.bottom.is_auto() {
                style.align_self = Some(css::AlignItems::START);
            }
            // The cells of a grid know a shape as they are to.
            shaped = false;
        }
        if shaped {
            // Everywhere else the other side is found by `Engine::shape`.
            unshape(&mut style, row, rules.grow.is_some_and(|grow| grow > 0.0));
        }
        let Some(hint) = cell.leaf.and_then(|leaf| hints.get(leaf)) else {
            return style;
        };
        let mut take = |hint: Length, size: &mut css::Dimension, along: bool, wide: bool| match hint
        {
            Length::Fixed(points) if size.is_auto() => *size = css::Dimension::length(points),
            Length::Fill | Length::FillPortion(_) if size.is_auto() => {
                if along {
                    style.flex_grow = rules.grow.unwrap_or(f32::from(hint.fill_factor()));
                    if rules.basis.is_none() {
                        style.flex_basis = css::Dimension::percent(0.0);
                    }
                } else if around.is_some() {
                    let own = if wide {
                        &mut style.justify_self
                    } else {
                        &mut style.align_self
                    };
                    own.get_or_insert(css::AlignItems::STRETCH);
                }
            }
            _ => {}
        };
        let mut size = style.size;
        // Across a line there is one word for both, `align-self`.
        take(
            hint.width,
            &mut size.width,
            row == Some(true),
            row.is_none(),
        );
        take(hint.height, &mut size.height, row == Some(false), false);
        style.size = size;
        style
    }

    /// What the engine has to know of a box with a shape.
    fn shape(&self, at: usize) -> Option<Shape> {
        let rules = self.cells[at].rules();
        let around = self.cells[at]
            .around
            .map(|around| self.cells[around].rules());
        let wraps = |row: bool| {
            use css::FlexDirection::{Row, RowReverse};
            around.is_some_and(|around| {
                around.css.display == css::Display::Flex
                    && around.css.flex_wrap != css::FlexWrap::NoWrap
                    && matches!(around.css.flex_direction, Row | RowReverse) == row
            })
        };
        Some(Shape {
            ratio: rules.css.aspect_ratio?,
            whole: taffy::Size {
                width: !rules.clip && rules.css.min_size.width.is_auto() && rules.least.is_none(),
                height: !rules.clip && rules.css.min_size.height.is_auto(),
            },
            free: taffy::Size {
                width: wraps(false) && rules.css.size.width.is_auto(),
                height: wraps(true) && rules.css.size.height.is_auto(),
            },
        })
    }

    /// The box that the box `at` is measured from.
    fn origin(&self, at: usize) -> Option<usize> {
        let cell = &self.cells[at];
        if cell.rules().css.position != css::Position::Absolute {
            return cell.around;
        }
        let mut around = cell.around;
        while let Some(at) = around {
            if self.cells[at].rules().css.position != css::Position::Static {
                break;
            }
            around = self.cells[at].around;
        }
        around
    }

    /// The mouse as the box `at` has it: what is turned or moved around it, and the box itself, is
    /// pressed where it is seen.
    fn seen(&self, at: usize, layout: Layout<'_>, cursor: mouse::Cursor) -> mouse::Cursor {
        let cell = &self.cells[at];
        let cursor = (cell.around).map_or(cursor, |around| self.seen(around, layout, cursor));
        let effects = &cell.skin().effects;
        effects.cursor(layout.child(at).bounds(), cursor)
    }

    /// What of the box `at` may be seen in `viewport`, and how far it has been moved.
    fn moved(&self, at: usize, layout: Layout<'_>, viewport: &Rectangle) -> (Rectangle, Vector) {
        let cell = &self.cells[at];
        let (view, by) = match cell.around {
            Some(around) => self.moved(around, layout, viewport),
            None => (*viewport, Vector::ZERO),
        };
        let effects = &cell.skin().effects;
        let bounds = layout.child(at).bounds();
        (effects.view(bounds, &view), by + effects.moved(bounds))
    }

    /// Whether the box `at` may be seen and pressed at the mouse: not cut away by one around it.
    fn open(&self, mut at: usize, layout: Layout<'_>, cursor: mouse::Cursor) -> bool {
        loop {
            if self.cells[at].rules().clip
                && !self
                    .seen(at, layout, cursor)
                    .is_over(layout.child(at).bounds())
            {
                return false;
            }
            match self.cells[at].around {
                Some(around) => at = around,
                None => return true,
            }
        }
    }

    /// The turn of the uppermost box under the mouse that lies over others.
    fn cover(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> usize {
        (self.cells.iter().enumerate())
            .filter(|(at, cell)| {
                cell.over
                    && cell.there
                    && !cell.rules().ghost
                    && (self.seen(*at, layout, cursor)).is_over(layout.child(*at).bounds())
                    && self.open(*at, layout, cursor)
            })
            .map(|(_, cell)| cell.turn)
            .max()
            .unwrap_or(0)
    }

    /// The mouse for the element of the box `at`: it is over the element unless something else is.
    fn cursor(
        &self,
        at: usize,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        cover: usize,
    ) -> mouse::Cursor {
        let mut ghost = false;
        let mut around = Some(at);
        while let Some(at) = around {
            ghost |= self.cells[at].rules().ghost;
            around = self.cells[at].around;
        }
        let seen = self.seen(at, layout, cursor);
        if ghost || self.cells[at].turn < cover || !self.open(at, layout, cursor) {
            seen.levitate()
        } else {
            seen
        }
    }

    /// Finds the boxes with the focus in them, where the look of one depends on it; whether one has changed.
    fn look_within(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer) -> bool {
        if self.cells.iter().all(|cell| cell.rules().within.is_none()) {
            return false;
        }
        let full: Vec<_> = self.full().collect();
        let holder = full.into_iter().find(|(at, leaf)| {
            let own = layout.child(*at).child(0);
            let content = self.elements[*leaf].as_widget_mut();
            focus::within(|walk| content.operate(&mut tree.children[*leaf], own, renderer, walk))
        });
        let mut around = holder.map(|(at, _)| at);
        let mut holds = vec![false; self.cells.len()];
        while let Some(at) = around {
            holds[at] = true;
            around = self.cells[at].around;
        }
        let mut changed = false;
        for (cell, holds) in self.cells.iter_mut().zip(holds) {
            changed |= cell.focused != holds && cell.rules().within.is_some();
            cell.focused = holds;
        }
        changed
    }

    /// The boxes with an element that is there, and which one.
    fn full(&self) -> impl Iterator<Item = (usize, usize)> {
        (self.cells.iter().enumerate())
            .filter(|(_, cell)| cell.there)
            .filter_map(|(at, cell)| cell.leaf.map(|leaf| (at, leaf)))
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "the arguments of `Widget::draw` and the box"
    )]
    fn paint(
        &self,
        at: usize,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        (cursor, cover): (mouse::Cursor, usize),
        viewport: &Rectangle,
    ) {
        let cell = &self.cells[at];
        let rules = cell.rules();
        let own = layout.child(at);
        let bounds = standard::snap_rect(own.bounds());
        let style = cell.skin().style(style);
        cell.skin()
            .draw(renderer, bounds, viewport, rules.clip, |renderer, view| {
                if let Some(leaf) = cell.leaf {
                    if own.bounds().intersects(view) {
                        let cursor = self.cursor(at, layout, cursor, cover);
                        // The element is in the box, inside its line and its inner room.
                        let inner = own.child(0);
                        self.elements[leaf].as_widget().draw(
                            &tree.children[leaf],
                            renderer,
                            theme,
                            &style,
                            inner,
                            cursor,
                            view,
                        );
                    }
                    return;
                }
                for (kid, over) in &cell.drawn {
                    let mouse = (cursor, cover);
                    if *over {
                        lifted(renderer, view, |renderer| {
                            self.paint(*kid, tree, renderer, theme, &style, layout, mouse, view);
                        });
                    } else {
                        self.paint(*kid, tree, renderer, theme, &style, layout, mouse, view);
                    }
                }
            });
    }
}

/// What a browser does with a box in a line of others and the engine does not.
fn in_line(style: &mut css::Style, around: &css::Style, row: bool) {
    let across = style.align_self.unwrap_or(around.align_items);
    if !row && across == css::AlignItems::BASELINE {
        // One below the other they have no line of words to share.
        style.align_self = Some(css::AlignItems::FLEX_START);
    }
    // Only a box that says nothing of its size across the line is stretched.
    let size = if row {
        style.size.height
    } else {
        style.size.width
    };
    let stretched = [css::AlignItems::NORMAL, css::AlignItems::STRETCH].contains(&across);
    if stretched && size.is_sizing_keyword() {
        style.align_self = Some(css::AlignItems::FLEX_START);
    }
    // A box that cuts its content away may be as small as its line and its inner room, but that is
    // taken from the others too.
    if style.overflow.x != css::Overflow::Visible {
        let none =
            |size: css::LengthPercentage| size.maybe_resolve(None, values::sum).unwrap_or(0.0);
        let (least, edge) = if row {
            let room = [
                style.padding.left,
                style.padding.right,
                style.border.left,
                style.border.right,
            ];
            (&mut style.min_size.width, room.map(none))
        } else {
            let room = [
                style.padding.top,
                style.padding.bottom,
                style.border.top,
                style.border.bottom,
            ];
            (&mut style.min_size.height, room.map(none))
        };
        if least.is_auto() {
            *least = css::LengthPercentageAuto::length(edge.iter().sum());
        }
    }
}

/// Takes the shape from what the engine is told. How large a box may be on one side says by the shape
/// how large on the other, but only of a box that says neither side. In a line that goes for its length
/// there, over which it may still grow; across the line it is as large as the line.
fn unshape(style: &mut css::Style, row: Option<bool>, grows: bool) {
    let open = |size: css::Dimension| size.is_auto() || size.is_sizing_keyword();
    let open = open(style.size.width) && open(style.size.height);
    if open && style.position == css::Position::Absolute {
        return;
    }
    let Some(ratio) = style.aspect_ratio.take().filter(|_| open && !grows) else {
        return;
    };
    let said =
        |size: css::LengthPercentageAuto| -> Option<f32> { size.maybe_resolve(None, values::sum) };
    let both = |limit: taffy::Size<css::LengthPercentageAuto>, least: bool| {
        let (width, height) = (said(limit.width), said(limit.height));
        let one =
            |own: css::LengthPercentageAuto, given: Option<f32>, by: Option<f32>| match (given, by)
            {
                (None, Some(by)) if own.is_auto() => css::LengthPercentageAuto::length(by),
                (Some(given), Some(by)) if least => {
                    css::LengthPercentageAuto::length(given.max(by))
                }
                (Some(given), Some(by)) => css::LengthPercentageAuto::length(given.min(by)),
                _ => own,
            };
        taffy::Size {
            width: match row {
                Some(false) => limit.width,
                _ => one(limit.width, width, height.map(|height| height * ratio)),
            },
            height: match row {
                Some(true) => limit.height,
                _ => one(limit.height, height, width.map(|width| width / ratio)),
            },
        }
    };
    style.min_size = both(style.min_size, true);
    style.max_size = both(style.max_size, false);
}

/// The room of `margin` beside a box where it is a number.
fn beside(margin: css::LengthPercentageAuto, width: f32) -> f32 {
    margin
        .resolve_to_option(width, values::sum)
        .unwrap_or_default()
}

/// What is known from the last layout.
#[derive(Default)]
pub(super) struct Kept {
    /// Of the elements.
    known: Vec<Known>,
    /// Of the grids that tell how many columns they have ([`Div::on_columns`]): how many there are, and how
    /// many they told.
    columns: Vec<(usize, Option<usize>)>,
}

impl<M> Widget<M, Theme, Renderer> for Page<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.elements.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.elements);
    }

    fn size(&self) -> Size<Length> {
        // As a box of a page: it fills the width, and is as high as what is in it.
        let css = &self.cells[0].said.css;
        let share = |size: css::Dimension| size.into_raw().uses_percentage();
        let (width, height) = (css.size.width, css.size.height);
        let fills = |fills| if fills { Length::Fill } else { Length::Shrink };
        Size::new(fills(width.is_auto() || share(width)), fills(share(height)))
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> Node {
        let hint = Widget::<M, Theme, Renderer>::size(self);
        let limits = limits.width(hint.width).height(hint.height);
        let (least, room) = (limits.min(), limits.max());
        let tight = limits.compression();
        self.dress(room.width);

        let mut elements = std::mem::take(&mut self.elements);
        let Kept { known, columns } = tree.state.downcast_mut::<Kept>();
        known.resize_with(elements.len(), Known::default);
        let mut leaves: Vec<Leaf<'_, '_, M>> = (elements.iter_mut())
            .zip(&mut tree.children)
            .zip(known)
            .map(|((element, tree), known)| Leaf::new(element, tree, known))
            .collect();
        let words: Vec<bool> = (self.cells.iter())
            .map(|cell| {
                let around = cell.around.map(|at| self.cells[at].rules().css.align_items);
                cell.rules().css.align_self.or(around) == Some(css::AlignItems::BASELINE)
            })
            .collect();

        let wide = least.width == room.width || !tight.width;
        let wide = (wide && room.width.is_finite()).then_some(room.width);
        let high = least.height == room.height || !tight.height;
        let high = (high && room.height.is_finite()).then_some(room.height);

        let (nodes, counted) = self.lay(&mut leaves, least, wide, high, room, renderer, &words);
        drop(leaves);
        columns.resize(counted.len(), (0, None));
        for (kept, now) in columns.iter_mut().zip(counted) {
            kept.0 = now;
        }
        self.elements = elements;
        nodes
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        let full: Vec<_> = self.full().collect();
        operation.traverse(&mut |operation| {
            for (at, leaf) in &full {
                let own = layout.child(*at).child(0);
                let content = self.elements[*leaf].as_widget_mut();
                content.operate(&mut tree.children[*leaf], own, renderer, operation);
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
        let columns = &mut tree.state.downcast_mut::<Kept>().columns;
        let counts = self.cells.iter().filter_map(|cell| cell.counts.as_ref());
        for (count, (now, told)) in counts.zip(columns) {
            if *now > 0 && *told != Some(*now) {
                *told = Some(*now);
                shell.publish(count(*now));
            }
        }
        let cover = self.cover(layout, cursor);
        let full: Vec<_> = self.full().collect();
        for (at, leaf) in full {
            let cursor = self.cursor(at, layout, cursor, cover);
            let (view, _) = self.moved(at, layout, viewport);
            self.elements[leaf].as_widget_mut().update(
                &mut tree.children[leaf],
                event,
                layout.child(at).child(0),
                cursor,
                renderer,
                clipboard,
                shell,
                &view,
            );
        }
        // The picture that is asked for now has the new look already.
        if self.look_within(tree, layout, renderer) && !focus::is_frame(event) {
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
        let cover = self.cover(layout, cursor);
        self.full()
            .map(|(at, leaf)| {
                self.elements[leaf].as_widget().mouse_interaction(
                    &tree.children[leaf],
                    layout.child(at).child(0),
                    self.cursor(at, layout, cursor, cover),
                    &self.moved(at, layout, viewport).0,
                    renderer,
                )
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
        if self.cells[0].there {
            let mouse = (cursor, self.cover(layout, cursor));
            self.paint(0, tree, renderer, theme, style, layout, mouse, viewport);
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
        let mut places = vec![None; self.elements.len()];
        for (at, leaf) in self.full() {
            let (_, by) = self.moved(at, layout, viewport);
            places[leaf] = Some((layout.child(at).child(0), by));
        }
        let open: Vec<_> = (self.elements.iter_mut())
            .zip(&mut tree.children)
            .zip(places)
            .filter_map(|((element, tree), place)| {
                let content = element.as_widget_mut();
                let (place, by) = place?;
                content.overlay(tree, place, renderer, viewport, translation + by)
            })
            .collect();
        (!open.is_empty()).then(|| overlay::Group::with_children(open).overlay())
    }
}

impl<'a, M> Page<'a, M> {
    /// Lays the boxes out in a room of `wide` by `high`, where these are given, and else as large as
    /// they need between `least` and `room`. With them goes how many columns stand in the grids that tell it.
    #[allow(clippy::too_many_arguments, reason = "the parts of one layout")]
    fn lay(
        &self,
        leaves: &mut [Leaf<'_, 'a, M>],
        least: Size,
        wide: Option<f32>,
        high: Option<f32>,
        room: Size,
        renderer: &Renderer,
        words: &[bool],
    ) -> (Node, Vec<usize>) {
        let count = self.cells.len();
        let hints: Vec<Size<Length>> = leaves.iter().map(|leaf| leaf.hint).collect();
        let measure = |at: usize, input: LayoutInput, style: &css::Style| {
            let mut line = None;
            let cell = &self.cells[at];
            let mut output = taffy::compute_leaf_layout(input, style, values::sum, |_, space| {
                let Some(leaf) = cell.leaf else {
                    return taffy::Size::ZERO;
                };
                let (size, first) = leaves[leaf].measure(renderer, &input, space.width, words[at]);
                line = first;
                taffy::Size {
                    width: size.width,
                    height: size.height,
                }
            });
            let rules = cell.rules();
            let inside = rules.padding.top + rules.skin.line();
            let first = rules.baseline.or(line).map(|line| line + inside);
            output.baselines = taffy::Baselines::from_first(first);
            output
        };
        let mut engine = Engine::new(count + 1, measure);
        for (at, cell) in self.cells.iter().enumerate() {
            let mut style = self.style(at, &hints);
            if !cell.there {
                style.display = css::Display::None;
            }
            if at == 0 {
                // The box a parent gave is the size of the outermost one, as far as it has none.
                let margin = style.margin;
                let sides = [margin.top, margin.bottom];
                let outside: f32 = sides.map(|side| beside(side, room.width)).iter().sum();
                let own = (least.height - outside).max(0.0);
                if style.size.height.is_auto() && own > 0.0 {
                    if least.height == room.height {
                        style.size.height = css::Dimension::length(own);
                    } else if style.min_size.height.is_auto() {
                        style.min_size.height = css::LengthPercentageAuto::length(own);
                    }
                }
            }
            engine.add(
                style,
                cell.line.clone(),
                cell.leaf.is_some(),
                self.shape(at),
            );
        }
        for (at, cell) in self.cells.iter().enumerate().rev() {
            let rules = cell.rules();
            if !cell.there {
                continue;
            }
            if rules.css.display == css::Display::Grid {
                engine.widest(at);
            }
            if rules.least.is_some() || rules.most.is_some() {
                engine.limit(at, rules.least, rules.most);
            }
            // Boxes one below the other are as wide as their room, but not one of a height and a shape.
            let around = cell
                .around
                .map(|around| self.cells[around].rules().css.display);
            if around.is_none_or(|around| around == css::Display::Block) {
                engine.wide(at);
            }
        }
        // The page the outermost box stands on is the last one.
        let page = |width: Option<f32>| {
            let side =
                |size: Option<f32>| size.map_or(css::Dimension::auto(), css::Dimension::length);
            taffy::Size {
                width: side(width),
                height: side(high),
            }
        };
        let ground = css::Style {
            display: css::Display::FlowRoot,
            size: page(wide),
            ..css::Style::default()
        };
        engine.add(ground, vec![0], false, None);
        let space = |width: Option<f32>| {
            let of = |size: Option<f32>| {
                size.map_or(AvailableSpace::MaxContent, AvailableSpace::Definite)
            };
            taffy::Size {
                width: of(width),
                height: of(high),
            }
        };
        let wide = wide.unwrap_or_else(|| {
            // As wide as they are in one line, but no wider than the room; and then once more, for a
            // share of the width means something only now.
            engine.run(count, space(None));
            let own = engine.layout(count).size.width;
            let wide = own.max(least.width).min(room.width);
            engine.resize(count, page(Some(wide)));
            wide
        });
        engine.run(count, space(Some(wide)));
        let height = high.unwrap_or_else(|| {
            let own = engine.layout(count).size.height;
            standard::snap(own).max(least.height).min(room.height)
        });
        let laid: Vec<taffy::Layout> = (0..count).map(|at| *engine.layout(at)).collect();
        let columns = (self.cells.iter().enumerate())
            .filter(|(_, cell)| cell.counts.is_some())
            .map(|(at, _)| engine.columns(at))
            .collect();

        let mut corners = vec![Point::ORIGIN; self.cells.len()];
        let mut boxes = Vec::with_capacity(self.cells.len());
        for (at, cell) in self.cells.iter().enumerate() {
            let laid = laid[at];
            if !cell.there {
                boxes.push(Node::new(Size::ZERO));
                continue;
            }
            let origin = self
                .origin(at)
                .map_or(Point::ORIGIN, |around| corners[around]);
            let corner = origin + Vector::new(laid.location.x, laid.location.y);
            corners[at] = corner;
            let exact = Rectangle::new(corner, Size::new(laid.size.width, laid.size.height));
            let bounds = standard::snap_rect(exact);
            let Some(leaf) = cell.leaf else {
                boxes.push(Node::new(bounds.size()).move_to(bounds.position()));
                continue;
            };
            let padding = cell.rules().padding;
            let edge = cell.rules().skin.line();
            let inset = Vector::new(padding.left + edge, padding.top + edge);
            let less = Size::new(padding.x() + 2.0 * edge, padding.y() + 2.0 * edge);
            let inner = |size: Size| {
                Size::new(
                    (size.width - less.width).max(0.0),
                    (size.height - less.height).max(0.0),
                )
            };
            let content = leaves[leaf].place(renderer, inner(bounds.size()), inner(exact.size()));
            let content = content.move_to(Point::ORIGIN + inset);
            boxes
                .push(Node::with_children(bounds.size(), vec![content]).move_to(bounds.position()));
        }
        let size = Size::new(standard::snap(wide).min(room.width), height);
        (Node::with_children(size, boxes), columns)
    }
}

impl<'a, M: 'a> From<Div<'a, M>> for Element<'a, M> {
    fn from(div: Div<'a, M>) -> Self {
        Element::new(Page::new(div))
    }
}
