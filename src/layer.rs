//! A layer at an anchor: one placement rule and one "click outside" rule for everything that pops
//! up at a button, a row or a click point: a tooltip, a menu and submenu, a number above a knob, a
//! preset list, a popover.
//!
//! **Placement** ([`place`]) takes three steps:
//! 1. its own side of the anchor with a gap; if it does not fit (less than [`EDGE`] left to the
//!    area's edge), the other side; if it fits on neither, the side with more room;
//! 2. across: aligned to the anchor's edge; if that sticks out past the margin, to the other edge
//!    when it sticks out less there;
//! 3. into the area: no closer than `EDGE` to its edge (if the area is smaller than the layer with
//!    margins, at the area's start).
//!
//! An anchor with no length along an axis (a right-click point, the top of a menu row) has nothing
//! to cover on that axis: the layer does not flip or change edge, it just shifts inward.
//!
//! **Outside** ([`outside`]): a mouse press outside the wrapped content sends a message and still
//! goes on to do its own job (a list in an inspector, a name field). Where an outside click only
//! closes the layer, use [`away`] or [`centred`] with `away`: popovers and panels over editors.
//! **Esc** closes the top layer; the application handles that key.

mod hidden;
mod over;
pub use hidden::hidden;
pub use over::{over, over_plate};

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::keyboard::{self, key::Named};
use iced::{Element, Event, Length, Point, Rectangle, Size, Theme, Vector};

/// A layer never comes closer than this to the edge of the area: its shadow stays visible and its
/// border does not lie on the edge.
pub const EDGE: f32 = 8.0;

/// The five named heights a surface lies at, as the `z-index`
/// scale of Tailwind (`z-10` … `z-50`): the higher one is painted over the lower one, and a
/// surface from `Menu` up is painted in a layer of its own over the whole window, so no panel,
/// scroll area or other parent clips it or its shadow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum ZIndex {
    /// `z-10`: the panels of the window and what lies flat in them.
    Base,
    /// `z-20`: raised in the flow — an island, a floating strip over a canvas. Its shadow is
    /// part of its frame (the layout keeps the room), so a parent never cuts it.
    Raised,
    /// `z-30`: a menu, a popover, a list that drops down.
    Menu,
    /// `z-40`: a window over the window (a dialog, the window of tiles).
    Window,
    /// `z-50`: a tip, a note under the pointer.
    Tip,
}

#[allow(
    dead_code,
    reason = "the scale is named whole, as Tailwind's; the window reads `floats`, tests the rest"
)]
impl ZIndex {
    /// All levels, lowest first.
    pub const ALL: [Self; 5] = [
        Self::Base,
        Self::Raised,
        Self::Menu,
        Self::Window,
        Self::Tip,
    ];

    /// The Tailwind `z-index` of the level.
    pub const fn z(self) -> u8 {
        match self {
            Self::Base => 10,
            Self::Raised => 20,
            Self::Menu => 30,
            Self::Window => 40,
            Self::Tip => 50,
        }
    }

    /// Whether a surface at this level floats: painted in a layer of its own over the window
    /// instead of in its parent's layer.
    pub const fn floats(self) -> bool {
        matches!(self, Self::Menu | Self::Window | Self::Tip)
    }
}

/// The side of the anchor where a layer goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Below the anchor.
    Below,
    /// Above the anchor.
    Above,
    /// To the left of the anchor.
    Left,
    /// To the right of the anchor.
    Right,
}

impl Side {
    fn opposite(self) -> Self {
        match self {
            Self::Below => Self::Above,
            Self::Above => Self::Below,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    fn vertical(self) -> bool {
        matches!(self, Self::Below | Self::Above)
    }

    /// The layer comes after the anchor along the axis (below, to the right).
    fn after(self) -> bool {
        matches!(self, Self::Below | Self::Right)
    }
}

/// Which edge of the anchor a layer lines up with across its side: for `Below`, left edge to left
/// edge (`Start`), centered, or right to right (`End`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// Line up the starting edges (left or top).
    Start,
    /// Center on the anchor.
    Centre,
    /// Line up the ending edges (right or bottom).
    End,
}

/// How a layer is placed: side, alignment and gap to the anchor.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Place {
    /// Preferred side of the anchor.
    pub side: Side,
    /// Alignment across that side.
    pub align: Align,
    /// Space between the anchor and the layer, in pixels.
    pub gap: f32,
    /// Across the side, the layer stays within this band (a number above a knob does not leave its panel).
    pub within: Option<Rectangle>,
    /// Margin at the edge of the area; usually [`EDGE`].
    pub edge: f32,
}

impl Place {
    /// A placement with the default margin ([`EDGE`]) and no `within` band.
    pub const fn new(side: Side, align: Align, gap: f32) -> Self {
        Self {
            side,
            align,
            gap,
            within: None,
            edge: EDGE,
        }
    }

    /// Keeps the layer within `bounds` across its side.
    pub const fn within(self, bounds: Rectangle) -> Self {
        Self {
            within: Some(bounds),
            ..self
        }
    }

    /// A custom margin at the edge: 0 for an area that already has its own margin.
    pub const fn edge(self, edge: f32) -> Self {
        Self { edge, ..self }
    }
}

/// A segment along one axis: start and length.
#[derive(Debug, Clone, Copy)]
struct Span {
    start: f32,
    len: f32,
}

fn main_axis(anchor: Rectangle, side: Side) -> Span {
    if side.vertical() {
        Span {
            start: anchor.y,
            len: anchor.height,
        }
    } else {
        Span {
            start: anchor.x,
            len: anchor.width,
        }
    }
}

fn cross_axis(anchor: Rectangle, side: Side) -> Span {
    main_axis(
        anchor,
        if side.vertical() {
            Side::Left
        } else {
            Side::Below
        },
    )
}

fn along(size: Size, vertical: bool) -> f32 {
    if vertical { size.height } else { size.width }
}

/// Start of a layer of length `len` at `anchor` on side `side` (along the side's axis).
fn at_side(anchor: Span, len: f32, side: Side, gap: f32) -> f32 {
    if side.after() {
        anchor.start + anchor.len + gap
    } else {
        anchor.start - gap - len
    }
}

/// Room at the anchor on side `side` up to the margin of area `area`, given the gap and margin of `place`.
pub fn room(anchor: Rectangle, area: Size, side: Side, place: Place) -> f32 {
    let span = main_axis(anchor, side);
    let end = along(area, side.vertical());
    if side.after() {
        end - place.edge - (span.start + span.len + place.gap)
    } else {
        span.start - place.gap - place.edge
    }
}

/// The side where a layer of size `size` goes: its own if it fits; else the other one if it fits
/// there; else the one with more room. An anchor with no length on that axis always uses its own.
pub fn side(anchor: Rectangle, size: Size, area: Size, place: Place) -> Side {
    let own = place.side;
    if main_axis(anchor, own).len <= 0.0 {
        return own;
    }
    let len = along(size, own.vertical());
    let other = own.opposite();
    let (here, there) = (
        room(anchor, area, own, place),
        room(anchor, area, other, place),
    );
    if len <= here {
        own
    } else if len <= there || there > here {
        other
    } else {
        own
    }
}

/// Moves into `[0, end)` with margin `edge`; with less room than layer plus margins, to the start.
fn inside(at: f32, len: f32, end: f32, edge: f32) -> f32 {
    let low = edge.min(end - len).max(0.0);
    at.min(end - len - edge).max(low)
}

/// Top-left corner of a layer of size `size` at `anchor` in area `area` (anchor coordinates are
/// relative to the area's corner).
pub fn place(anchor: Rectangle, size: Size, area: Size, place: Place) -> Point {
    let side = self::side(anchor, size, area, place);
    let vertical = side.vertical();
    let len = along(size, vertical);
    let main = inside(
        at_side(main_axis(anchor, side), len, side, place.gap),
        len,
        along(area, vertical),
        place.edge,
    );
    let cross = cross_at(anchor, size, area, side, place);
    if vertical {
        Point::new(cross, main)
    } else {
        Point::new(main, cross)
    }
}

/// Across the side: the anchor's edge, the other edge if it sticks out less past the margin, then inward.
fn cross_at(anchor: Rectangle, size: Size, area: Size, side: Side, place: Place) -> f32 {
    let span = cross_axis(anchor, side);
    let vertical = !side.vertical();
    let len = along(size, vertical);
    let end = along(area, vertical);
    let start = span.start;
    let last = span.start + span.len - len;
    let mut at = match place.align {
        Align::Start => start,
        Align::Centre => span.start + span.len / 2.0 - len / 2.0,
        Align::End => last,
    };
    let edge = place.edge;
    let over = |at: f32| (edge - at).max(0.0) + (at + len - (end - edge)).max(0.0);
    let other = match place.align {
        Align::Start => Some(last),
        Align::End => Some(start),
        Align::Centre => None,
    };
    if span.len > 0.0
        && let Some(other) = other
        && over(other) < over(at)
    {
        at = other;
    }
    let mut at = inside(at, len, end, edge);
    if let Some(bounds) = place.within {
        let band = cross_axis(bounds, side);
        at = at.min(band.start + band.len - len).max(band.start.max(0.0));
    }
    at
}

/// A transparent area filling all the space: a click on it only closes the layer (`message`) and
/// does not pass below. For panels over editors: a click outside hides them without touching what is under.
pub fn away<'a, M: Clone + 'a>(message: M) -> Element<'a, M> {
    iced::widget::mouse_area(
        iced::widget::space()
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(message)
    .into()
}

/// Layer `content` without an anchor: centered in the area, `top` from its top; clicks on the layer
/// do not reach what is under it. With `away`, a click outside the layer closes it and goes no
/// further (for a popover whose opening button is no longer on screen).
pub fn centred<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    top: f32,
    away: Option<M>,
) -> Element<'a, M> {
    Element::new(Centred {
        content: held(content, away.is_some()),
        top,
        anchor: None,
        away,
    })
}

/// The same layer, but at `anchor` (window coordinates) by the [`place`] rule (such as a popover
/// under the button that opened it). The layer covers the whole window, like [`centred`]: a click
/// outside the card sends `away`.
pub fn anchored<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    anchor: Rectangle,
    place: Place,
    away: Option<M>,
) -> Element<'a, M> {
    Element::new(Centred {
        content: held(content, away.is_some()),
        top: 0.0,
        anchor: Some((anchor, place)),
        away,
    })
}

/// The content of a layer: presses do not go through it, and Tab stays in one that closes with a
/// press outside.
fn held<'a, M: 'a>(content: impl Into<Element<'a, M>>, closes: bool) -> Element<'a, M> {
    let content = iced::widget::opaque(content);
    if closes {
        crate::focus::scope(content)
    } else {
        content
    }
}

struct Centred<'a, M> {
    content: Element<'a, M>,
    top: f32,
    /// Anchor and placement rule; `None` means centered, `top` from the top.
    anchor: Option<(Rectangle, Place)>,
    away: Option<M>,
}

impl<M: Clone> Widget<M, Theme, iced::Renderer> for Centred<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let area = limits.max();
        let node = self.content.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(
                Size::ZERO,
                Size::new(area.width, (area.height - self.top).max(0.0)),
            ),
        );
        let at = match self.anchor {
            Some((anchor, rule)) => place(anchor, node.size(), area, rule),
            None => Point::new((area.width - node.size().width) / 2.0, self.top),
        };
        layout::Node::with_children(area, vec![node.move_to(at)])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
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
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        let Some(child) = layout.children().next() else {
            return;
        };
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            child,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if let Some(away) = &self.away
            && !shell.is_event_captured()
            && pressed_outside(event, cursor, child.bounds())
        {
            shell.publish(away.clone());
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        layout
            .children()
            .next()
            .map_or_else(mouse::Interaction::default, |child| {
                self.content.as_widget().mouse_interaction(
                    &tree.children[0],
                    child,
                    cursor,
                    viewport,
                    renderer,
                )
            })
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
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
                cursor,
                viewport,
            );
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, iced::Renderer>> {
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

/// "Click outside" around `content`: a press of any mouse button outside its bounds sends
/// `message`, and the press goes on as usual: the list is embedded in a panel, not a dialog, so a
/// click outside also does its own job. With `None` the wrapper is silent (the list is closed but
/// the widget tree stays the same). It draws nothing and captures nothing.
pub fn outside<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    message: Option<M>,
) -> Outside<'a, M> {
    Outside {
        content: content.into(),
        leave: message,
        escape: None,
        on_release: false,
    }
}

/// The widget made by [`outside`]: content that reports presses outside its bounds.
pub struct Outside<'a, M> {
    content: Element<'a, M>,
    leave: Option<M>,
    escape: Option<M>,
    on_release: bool,
}

/// The button pressed outside whose release is waited for ([`Outside::on_release`]).
#[derive(Default)]
struct Held(Option<mouse::Button>);

impl<M> Outside<'_, M> {
    /// Sends the message when the left button pressed outside is released, wherever that is, not when
    /// it is pressed: a list that closes on the press moves what is under it, and the release misses
    /// the button the press was on. A press inside sends nothing, wherever it is released. The other
    /// buttons speak on the press all the same: they open a menu there and then, right under the
    /// mouse, and it takes the release.
    pub fn on_release(mut self) -> Self {
        self.on_release = true;
        self
    }

    /// Sends `message` on Esc when a focused field inside has taken the key. If it has not, the key
    /// reaches the window, and the window closes the layer.
    pub fn escape(mut self, message: Option<M>) -> Self {
        self.escape = message;
        self
    }
}

impl<'a, M: Clone + 'a> From<Outside<'a, M>> for Element<'a, M> {
    fn from(outside: Outside<'a, M>) -> Self {
        Element::new(outside)
    }
}

/// A press that is not over `bounds`. An `Unavailable` cursor also counts as outside: that is how a
/// scroll area reports a cursor outside it, and how a layer under an open menu sees a click on the menu.
fn pressed_outside(event: &Event, cursor: mouse::Cursor, bounds: Rectangle) -> bool {
    matches!(event, Event::Mouse(mouse::Event::ButtonPressed(_)))
        && cursor.position_over(bounds).is_none()
}

/// What lies over the window under the mouse keeps what the hand does from the things below it. What
/// happens to the window itself, its frames above all, is for everybody: by them goes the clock of all
/// that is on its way, the thing on top included, and a hand that rests on it must not stop it.
pub(crate) fn shade<M>(event: &Event, shell: &mut Shell<'_, M>) {
    if !matches!(event, Event::Window(_)) {
        shell.capture_event();
    }
}

fn is_escape(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(Named::Escape),
            ..
        })
    )
}

impl<M: Clone> Widget<M, Theme, iced::Renderer> for Outside<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Held>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Held::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        let held = &mut tree.state.downcast_mut::<Held>().0;
        let left = match event {
            _ if self.leave.is_none() => {
                *held = None;
                false
            }
            Event::Mouse(mouse::Event::ButtonPressed(button)) => {
                let outside = pressed_outside(event, cursor, layout.bounds());
                let waits = self.on_release && *button == mouse::Button::Left;
                *held = (outside && waits).then_some(*button);
                outside && !waits
            }
            Event::Mouse(mouse::Event::ButtonReleased(button)) if *held == Some(*button) => {
                *held = None;
                true
            }
            _ => false,
        };
        if left && let Some(leave) = &self.leave {
            shell.publish(leave.clone());
        }
        let taken = shell.is_event_captured();
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if let Some(escape) = &self.escape
            && is_escape(event)
            && !taken
            && shell.is_event_captured()
        {
            shell.publish(escape.clone());
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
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

    const AREA: Size = Size::new(1600.0, 900.0);
    const SIZE: Size = Size::new(120.0, 60.0);
    const SIDES: [Side; 4] = [Side::Below, Side::Above, Side::Left, Side::Right];

    fn button(x: f32, y: f32) -> Rectangle {
        Rectangle::new(Point::new(x, y), Size::new(28.0, 24.0))
    }

    fn inside_with_margin(at: Point, size: Size, area: Size) -> bool {
        at.x >= EDGE
            && at.y >= EDGE
            && at.x + size.width <= area.width - EDGE
            && at.y + size.height <= area.height - EDGE
    }

    fn overlaps(at: Point, size: Size, anchor: Rectangle) -> bool {
        Rectangle::new(at, size).intersects(&anchor)
    }

    /// In the middle of the window the layer goes on its own side, one gap away, aligned to its edge.
    #[test]
    fn in_the_middle_each_side_is_kept() {
        let anchor = button(800.0, 450.0);
        let gap = 4.0;
        let at = |side, align| place(anchor, SIZE, AREA, Place::new(side, align, gap));
        assert_eq!(at(Side::Below, Align::End), Point::new(708.0, 478.0));
        assert_eq!(at(Side::Above, Align::Start), Point::new(800.0, 386.0));
        assert_eq!(at(Side::Left, Align::Centre), Point::new(676.0, 432.0));
        assert_eq!(at(Side::Right, Align::Start), Point::new(832.0, 450.0));
        assert_eq!(at(Side::Below, Align::Centre).x, 814.0 - 60.0);
    }

    /// At each of the four window edges, on each side: the layer stays inside the window with its
    /// margin and does not cover the anchor; near an edge it flips to the other side.
    #[test]
    fn at_every_window_edge_every_side_stays_inside_and_off_the_anchor() {
        let corners = [
            button(2.0, 2.0),
            button(AREA.width - 30.0, 2.0),
            button(2.0, AREA.height - 26.0),
            button(AREA.width - 30.0, AREA.height - 26.0),
            button(800.0, 2.0),
            button(800.0, AREA.height - 26.0),
            button(2.0, 450.0),
            button(AREA.width - 30.0, 450.0),
        ];
        for anchor in corners {
            for side in SIDES {
                for align in [Align::Start, Align::Centre, Align::End] {
                    let at = place(anchor, SIZE, AREA, Place::new(side, align, 4.0));
                    assert!(
                        inside_with_margin(at, SIZE, AREA),
                        "{anchor:?} {side:?} {align:?}: {at:?}"
                    );
                    assert!(
                        !overlaps(at, SIZE, anchor),
                        "{anchor:?} {side:?} {align:?}: {at:?} covers the anchor"
                    );
                }
            }
        }
    }

    /// Tight below goes above; tight to the right goes left.
    #[test]
    fn a_side_without_room_turns_over() {
        let low = button(800.0, 860.0);
        let place_below = Place::new(Side::Below, Align::Start, 4.0);
        assert_eq!(side(low, SIZE, AREA, place_below), Side::Above);
        assert_eq!(place(low, SIZE, AREA, place_below).y, 860.0 - 4.0 - 60.0);
        let right = button(1560.0, 450.0);
        let place_right = Place::new(Side::Right, Align::Start, 4.0);
        assert_eq!(
            place(right, SIZE, AREA, place_right).x,
            1560.0 - 4.0 - 120.0
        );
    }

    /// Fits on neither side: the one with more room; the space along the axis is `room`.
    #[test]
    fn neither_side_fits_then_the_roomier_one() {
        let area = Size::new(400.0, 300.0);
        let tall = Size::new(100.0, 250.0);
        let high = button(100.0, 60.0);
        let below = Place::new(Side::Below, Align::Start, 0.0);
        assert_eq!(side(high, tall, area, below), Side::Below);
        let low = button(100.0, 220.0);
        assert_eq!(side(low, tall, area, below), Side::Above);
        assert_eq!(room(low, area, Side::Above, below), 220.0 - EDGE);
        assert_eq!(room(low, area, Side::Below, below), 300.0 - EDGE - 244.0);
        // A custom margin (0): room right up to the edge.
        let flush = below.edge(0.0);
        assert_eq!(room(low, area, Side::Below, flush), 300.0 - 244.0);
        let wide = Size::new(100.0, 56.0);
        assert_eq!(side(low, wide, area, flush), Side::Below);
        assert_eq!(
            side(low, wide, area, below),
            Side::Above,
            "does not fit with a margin of 8"
        );
        assert_eq!(place(low, wide, area, flush).y, 244.0);
    }

    /// A point anchor (right click): the layer does not flip but shifts inward with its margin.
    #[test]
    fn a_point_anchor_slides_instead_of_turning_over() {
        let point = Rectangle::new(Point::new(1590.0, 880.0), Size::ZERO);
        let at = place(
            point,
            SIZE,
            AREA,
            Place::new(Side::Below, Align::Start, 0.0),
        );
        assert_eq!(
            at,
            Point::new(
                AREA.width - SIZE.width - EDGE,
                AREA.height - SIZE.height - EDGE
            )
        );
    }

    /// Right edge to anchor would stick out past the left margin, so left edge to anchor; if the
    /// area is smaller than the layer with margins, the layer goes to its start.
    #[test]
    fn the_other_edge_and_a_small_area() {
        let left = button(14.0, 12.0);
        let tip = Size::new(44.0, 24.0);
        let at = place(left, tip, AREA, Place::new(Side::Below, Align::End, 7.0));
        assert_eq!(at.x, 14.0);
        let small = Size::new(100.0, 50.0);
        let at = place(
            left,
            SIZE,
            small,
            Place::new(Side::Below, Align::Start, 0.0),
        );
        assert_eq!(at.x, 0.0);
    }

    /// A `within` band holds the layer across: at the band's edge it moves inward, no margin needed.
    #[test]
    fn within_keeps_the_layer_over_its_band() {
        let bar = Rectangle::new(Point::new(100.0, 400.0), Size::new(300.0, 12.0));
        let thumb = |x: f32| Rectangle::new(Point::new(x, bar.y), Size::new(0.0, bar.height));
        let plate = Size::new(70.0, 24.0);
        let over = Place::new(Side::Above, Align::Centre, 6.0).within(bar);
        assert_eq!(
            place(thumb(250.0), plate, AREA, over),
            Point::new(215.0, 370.0)
        );
        assert_eq!(place(thumb(398.0), plate, AREA, over).x, 330.0);
        assert_eq!(place(thumb(101.0), plate, AREA, over).x, 100.0);
    }

    #[test]
    fn only_a_press_outside_counts() {
        let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(100.0, 40.0));
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let at = |x, y| mouse::Cursor::Available(Point::new(x, y));
        assert!(pressed_outside(&press, at(200.0, 20.0), bounds), "outside");
        assert!(!pressed_outside(&press, at(50.0, 20.0), bounds), "inside");
        assert!(
            pressed_outside(&press, mouse::Cursor::Unavailable, bounds),
            "a cursor outside a scroll area is also outside"
        );
        let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
        assert!(
            !pressed_outside(&release, at(200.0, 20.0), bounds),
            "a release"
        );
    }

    /// What [`outside`] around a box of 100 × 100 in a window of 300 × 300 says to `events`, each
    /// with the place of the mouse.
    fn said(on_release: bool, events: &[(mouse::Event, f32)]) -> Vec<usize> {
        use iced::advanced::clipboard;
        use iced_test::runtime::user_interface::{Cache, UserInterface};

        let inside = iced::widget::space().width(100).height(100);
        let list = outside(inside, Some(()));
        let list = if on_release { list.on_release() } else { list };
        let mut renderer = crate::testing::renderer("tiny-skia").expect("tiny-skia");
        let size = Size::new(300.0, 300.0);
        let view: Element<'_, ()> = list.into();
        let mut ui = UserInterface::build(view, size, Cache::default(), &mut renderer);
        let mut out = Vec::new();
        for (i, (event, x)) in events.iter().enumerate() {
            let mut messages = Vec::new();
            let _ = ui.update(
                &[Event::Mouse(*event)],
                mouse::Cursor::Available(Point::new(*x, 50.0)),
                &mut renderer,
                &mut clipboard::Null,
                &mut messages,
            );
            out.extend(messages.iter().map(|()| i));
        }
        out
    }

    /// By default the press outside speaks; with `on_release` the release of the same button does,
    /// wherever it is. A press inside says nothing, wherever it is released.
    #[test]
    fn outside_speaks_on_the_press_or_on_the_release() {
        use mouse::Button::{Left, Right};
        use mouse::Event::{ButtonPressed as Down, ButtonReleased as Up};
        const IN: f32 = 50.0;
        const OUT: f32 = 200.0;
        let click = [(Down(Left), OUT), (Up(Left), OUT)];
        assert_eq!(said(false, &click), [0]);
        assert_eq!(said(true, &click), [1]);
        assert_eq!(said(true, &[(Down(Left), OUT), (Up(Left), IN)]), [1]);
        assert_eq!(said(true, &[(Down(Left), IN), (Up(Left), OUT)]), [0; 0]);
        assert_eq!(said(true, &[(Up(Left), OUT)]), [0; 0]);
        let other = [(Down(Left), OUT), (Up(Right), OUT), (Up(Left), OUT)];
        assert_eq!(said(true, &other), [2]);
        let twice = [(Down(Left), OUT), (Up(Left), OUT), (Up(Left), OUT)];
        assert_eq!(said(true, &twice), [1], "once");
        let menu = [(Down(Right), OUT), (Up(Right), OUT)];
        assert_eq!(said(true, &menu), [0], "a menu opens on the press");
    }
}
