//! The kit's scrollbar: a wrapper around iced's `scrollable` with a
//! `Scrollbar::new()` bar, for lists, grids and trees.
//!
//! Why it exists: the iced thumb is never shorter than 2 px, but it does not get
//! longer than its share either, so on long content in a small window it is hard
//! to hit with the mouse; and its colors come from the iced palette (at rest
//! barely visible against the track, or filled with the theme color). Here the
//! thumb is at least [`MIN_THUMB`] long, neutral at rest with 3 : 1 contrast to
//! the track and the panel (`Look::bar`), and takes the accent color only under
//! the mouse and while dragged.
//!
//! How it works: `scrollable` still does the scrolling (wheel, `scroll_to`,
//! `on_scroll`), but it draws only the track: its thumb is transparent. Our own
//! thumb is drawn on top. iced does not expose the offset, so it is read by an
//! `Operation::scrollable` traversal after every layout, event and operation.
//! Dragging our thumb is translated into a mouse position at which the iced
//! thumb (of a different length) reaches the same share of its path: iced
//! computes the scrolling itself and `on_scroll` arrives as usual.
//!
//! The wheel makes the view glide where the application allows it ([`crate::glide`]). `scrollable` still
//! says how far a notch goes and whether something in the content took it; the wrapper then puts the
//! view back where it was seen and brings it over in the next frames. So `on_scroll` tells first the
//! place the wheel asked for, then every step of the way.
//!
//! The bar is embedded: when the content is longer than the view, the wrapper
//! gives `scrollable` [`RESERVE`] less width, and the freed column (on the right,
//! or at the bottom for a horizontal bar) belongs to the bar: the content does
//! not enter it, so the gap to the edge is empty by construction, with no mask.
//! The track and the thumb are drawn and catch the mouse in the same
//! rectangles (`Drawn`).

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget, overlay};
use iced::widget::scrollable::{self, Scrollable};
use iced::{
    Background, Border, Color, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme,
    Vector, border, mouse,
};

use crate::scheme as look;
use crate::state::Status;
use crate::style::{Case, Part, State as Pseudo};
use crate::transition::{Between, Fade};

mod snap;

pub use snap::Snap;

/// The minimum thumb length, logical pixels: anything shorter is hard to hit
/// with the mouse.
pub const MIN_THUMB: f32 = 24.0;

/// The bar thickness, as in `Scrollbar::new()` (track and thumb width 10, no
/// margins): the wrapper is built around it.
pub const RAIL: f32 = 10.0;

/// Corner rounding of the track and the thumb, same as the iced bar had.
fn radius() -> f32 {
    crate::standard::Radius::Mark.live()
}

/// The gap between the bar and the container edge: the bar never touches the
/// edge, the track and the thumb stay at least this far from it.
pub const INSET: f32 = crate::standard::scale::SPACE_0_5;

/// The bar column (row): the bar itself and the gap to the edge.
pub const RESERVE: f32 = RAIL + INSET;

/// The largest corner radius of a container that can hold the bar: a window
/// panel, a dialog, a menu. The track ends are inset from the corner so that
/// they do not enter its arc.
fn corner_radius() -> f32 {
    crate::standard::PANEL
        .r()
        .max(crate::standard::DIALOG.live_r())
        .max(crate::standard::MENU.live_r())
}

/// The inset of the track end that the bar is drawn with: on the corner arc of
/// the roundest container ([`end_inset`]), and no closer than 2 px to the inner
/// side of the border of a window panel or a dialog when the track takes the
/// whole iced bar at the side (`Beside`).
fn track_end() -> f32 {
    use crate::parts::surface::{Inset, dialog_inset, panel_inset};
    let beside = |radius: f32, inset: Inset| {
        let room = (radius - 1.0 - 2.0).max(0.0);
        let across = (radius - inset.x).max(0.0);
        let along = (room * room - across * across).max(0.0).sqrt();
        (radius - inset.y - along).max(0.0)
    };
    end_inset(corner_radius())
        .max(beside(crate::standard::PANEL.live_r(), panel_inset()))
        .max(beside(crate::standard::DIALOG.live_r(), dialog_inset()))
        .ceil()
}

/// The inset of the track end along the axis from the container edge for a corner
/// of radius `radius` with an [`INSET`] gap at the side: the far corner of the
/// track lies on the arc or inside it.
pub fn end_inset(radius: f32) -> f32 {
    let across = (radius - INSET).max(0.0);
    let along = (radius * radius - across * across).max(0.0).sqrt();
    (radius - along).max(INSET).ceil()
}

/// The direction the bar runs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    /// Top to bottom, at the right side.
    Vertical,
    /// Left to right, at the bottom.
    Horizontal,
}

/// How the bar sits next to the content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Embedded: when the content is longer than the view, `scrollable` gets
    /// [`RESERVE`] less room, and the freed column (row) belongs to the bar:
    /// the content does not enter it, the gap to the edge is empty by construction.
    Embed,
    /// The room is already taken by `scrollable` itself (`spacing`): the track
    /// takes the whole iced bar, the ends are inset from the corner, no side gap.
    Beside,
}

/// The kit's scrollbar around a ready `scrollable` (its direction is
/// `Scrollbar::new()` on one axis or both; `spacing` is allowed).
pub struct Bar<'a, M> {
    inner: Element<'a, M>,
    /// Which axes scroll.
    vertical: bool,
    horizontal: bool,
    status: Option<Status>,
    mode: Mode,
    /// How far past the right edge of the view the bar lies ([`Bar::outside`]).
    out: f32,
    /// Where the view comes to rest, if not anywhere.
    rest: Option<snap::Rule>,
}

/// Wraps a vertically scrolling `scrollable` in the kit's bar.
#[doc(alias("scroll", "overflow"))]
pub fn vertical<'a, M: 'a>(inner: Scrollable<'a, M>) -> Bar<'a, M> {
    Bar::new(inner, true, false)
}

/// Wraps a `scrollable` that scrolls on both axes (`Direction::Both`) in two kit bars.
pub fn both<'a, M: 'a>(inner: Scrollable<'a, M>) -> Bar<'a, M> {
    Bar::new(inner, true, true)
}

impl<'a, M: 'a> Bar<'a, M> {
    fn new(inner: Scrollable<'a, M>, vertical: bool, horizontal: bool) -> Self {
        Self {
            inner: inner.style(rail_style).into(),
            vertical,
            horizontal,
            status: None,
            mode: Mode::Embed,
            out: 0.0,
            rest: None,
        }
    }

    /// The view always comes to rest at a thing in it (`scroll-snap-type: mandatory`): a page, a card, a picture
    /// of a row. The things are the children of the content, the column or the row in the `scrollable`.
    ///
    /// ```ignore
    /// scrollbar::both(scrollable(row(cards)).direction(..)).snap(Snap::Start)
    /// ```
    ///
    /// A notch of the wheel goes to the next thing at the least, however long that is. A touchpad and the thumb
    /// move the view freely, and it goes to the nearest thing when they let it go. In a thing longer than the
    /// view it stops anywhere.
    #[doc(alias("scroll-snap-type", "scroll-snap-align", "carousel"))]
    pub fn snap(mut self, snap: Snap) -> Self {
        self.rest = Some(snap::Rule { snap, near: false });
        self
    }

    /// The view comes to rest at a thing only if it stopped near one, no further than a third of the view
    /// (`scroll-snap-type: proximity`).
    pub fn snap_near(mut self, snap: Snap) -> Self {
        self.rest = Some(snap::Rule { snap, near: true });
        self
    }

    /// Show in state `status` without a mouse (catalogues, reference frames): pressed as while the
    /// thumb is dragged.
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }

    /// The bar room is already taken by `scrollable` itself (`spacing`), see
    /// `Mode::Beside`.
    pub fn beside(mut self) -> Self {
        self.mode = Mode::Beside;
        self
    }

    /// The vertical bar lies on an empty field beside the content, as an overlay scrollbar does, and
    /// takes no room: nothing moves aside when the content outgrows the view. `by` is how far past the
    /// right edge of the view the bar goes; whatever holds the view must have that field empty. The
    /// bar is [`RAIL`] wide with the thumb in its middle.
    pub fn outside(mut self, by: f32) -> Self {
        self.mode = Mode::Beside;
        self.out = by.max(0.0);
        self
    }
}

/// The track uses the kit colors; the iced thumb is transparent, [`Bar`] draws its own.
fn rail_style(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let rail = scrollable::Rail {
        background: None,
        border: border::rounded(radius()),
        scroller: scrollable::Scroller {
            background: Background::Color(Color::TRANSPARENT),
            border: Border::default(),
        },
    };
    scrollable::Style {
        vertical_rail: rail,
        horizontal_rail: rail,
        ..scrollable::default(theme, status)
    }
}

/// What the mouse does to a thumb. A dragged one stays under the mouse wherever the mouse goes; it is
/// pressed only where the style table gives the press a look of its own.
fn thumb_status(over: bool, dragged: bool) -> Status {
    let pressed = dragged && Case::from(Part::ScrollThumb).press_shows(false);
    Status::of(true, over || dragged, pressed)
}

/// The thumb `bounds` drawn `width` thick, in the middle of its track: the track catches the mouse
/// over its whole width, however thin the thumb looks.
fn across(axis: Axis, bounds: Rectangle, width: f32) -> Rectangle {
    let width = width.clamp(0.0, RAIL);
    match axis {
        Axis::Vertical => Rectangle {
            x: bounds.x + (bounds.width - width) / 2.0,
            width,
            ..bounds
        },
        Axis::Horizontal => Rectangle {
            y: bounds.y + (bounds.height - width) / 2.0,
            height: width,
            ..bounds
        },
    }
}

/// What the wrapper remembers between frames.
#[derive(Debug, Clone, Default)]
struct State {
    /// The content offset as `scrollable` sees it.
    offset: Vector,
    /// Which axis is dragged, and the share of the thumb length it is held at.
    grab: Option<(Axis, f32)>,
    /// How much room the wrapper gave to the bars at the last layout.
    reserve: Size,
    /// The status each thumb's colour is on its way from, vertical first (`transition-colors`).
    fades: [Fade; 2],
    /// The way of the view to where the wheel sent it.
    glide: crate::glide::Glide,
    /// Where it has come to rest ([`Bar::snap`]).
    rest: snap::Rest,
}

/// Puts the `scrollable` itself at an offset (does not visit nested ones).
struct Put(Vector);

impl Operation for Put {
    fn traverse(&mut self, _operate: &mut dyn FnMut(&mut dyn Operation)) {}

    fn scrollable(
        &mut self,
        _id: Option<&iced::advanced::widget::Id>,
        _bounds: Rectangle,
        _content_bounds: Rectangle,
        _translation: Vector,
        state: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        state.scroll_to(scrollable::AbsoluteOffset {
            x: Some(self.0.x),
            y: Some(self.0.y),
        });
    }
}

/// Reads the offset of the `scrollable` itself (does not visit nested ones).
#[derive(Default)]
struct Probe {
    found: Option<Vector>,
}

impl Operation for Probe {
    fn traverse(&mut self, _operate: &mut dyn FnMut(&mut dyn Operation)) {}

    fn scrollable(
        &mut self,
        _id: Option<&iced::advanced::widget::Id>,
        _bounds: Rectangle,
        _content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        if self.found.is_none() {
            self.found = Some(translation);
        }
    }
}

/// Where the bar and both thumbs are: ours and the invisible iced one.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geometry {
    rail: Rectangle,
    /// Our thumb.
    thumb: Rectangle,
    /// Start and length of the path along the axis.
    start: f32,
    span: f32,
    /// The iced thumb: length and start along the axis.
    inner_len: f32,
    inner_at: f32,
}

impl Axis {
    fn along(self, point: Point) -> f32 {
        match self {
            Self::Vertical => point.y,
            Self::Horizontal => point.x,
        }
    }

    fn len(self, size: Size) -> f32 {
        match self {
            Self::Vertical => size.height,
            Self::Horizontal => size.width,
        }
    }

    fn pick(self, vector: Vector) -> f32 {
        match self {
            Self::Vertical => vector.y,
            Self::Horizontal => vector.x,
        }
    }

    /// A point in the middle of the bar across, `at` along.
    fn point(self, rail: Rectangle, at: f32) -> Point {
        match self {
            Self::Vertical => Point::new(rail.center_x(), at),
            Self::Horizontal => Point::new(at, rail.center_y()),
        }
    }
}

/// `corner` is the thickness of the other bar when both axes overflow
/// (`Direction::Both`): iced shortens each track by it, so the thumbs do not
/// overlap in the corner square. Otherwise 0.
/// The bar and the thumbs for a view `bounds`, content `content` and offset
/// `offset`; no bar if the content fits. The iced thumb follows its own formula
/// (length is the visible share, at least 2 px).
fn geometry(
    axis: Axis,
    bounds: Rectangle,
    content: Size,
    offset: f32,
    corner: f32,
) -> Option<Geometry> {
    let (view, full) = (axis.len(bounds.size()), axis.len(content));
    if full <= view || view <= 0.0 {
        return None;
    }
    let span = (view - corner).max(0.0);
    let (rail, start) = match axis {
        Axis::Vertical => (
            Rectangle::new(
                Point::new(bounds.x + bounds.width - RAIL, bounds.y),
                Size::new(RAIL, span),
            ),
            bounds.y,
        ),
        Axis::Horizontal => (
            Rectangle::new(
                Point::new(bounds.x, bounds.y + bounds.height - RAIL),
                Size::new(span, RAIL),
            ),
            bounds.x,
        ),
    };
    let ratio = view / full;
    let inner_len = (span * ratio).max(2.0);
    let inner_at = start + offset * span / full;
    let len = (span * ratio).max(MIN_THUMB).min(span);
    let share = (offset / (full - view)).clamp(0.0, 1.0);
    let at = start + share * (span - len);
    let thumb = match axis {
        Axis::Vertical => Rectangle::new(Point::new(rail.x, at), Size::new(RAIL, len)),
        Axis::Horizontal => Rectangle::new(Point::new(at, rail.y), Size::new(len, RAIL)),
    };
    Some(Geometry {
        rail,
        thumb,
        start,
        span,
        inner_len,
        inner_at,
    })
}

impl Geometry {
    /// Share of the path (0 is the start, 1 the end) when our thumb is held at
    /// share `grab` of its length and the mouse is at `at` along the axis.
    #[cfg(test)]
    fn share(&self, axis: Axis, at: f32, grab: f32) -> f32 {
        let len = axis.len(self.thumb.size());
        let free = self.span - len;
        if free <= 0.0 {
            return 0.0;
        }
        ((at - self.start - len * grab) / free).clamp(0.0, 1.0)
    }

    /// Where the mouse must be for iced, holding its thumb by the middle, so
    /// that the scroll position reaches share `share`.
    fn inner_mouse(&self, share: f32) -> f32 {
        self.start + self.inner_len * 0.5 + share * (self.span - self.inner_len)
    }

    /// The middle of the iced thumb: pressing there grabs it without moving it.
    fn inner_middle(&self) -> f32 {
        self.inner_at + self.inner_len * 0.5
    }
}

/// What is drawn and catches the mouse: the track and the thumb on it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Drawn {
    track: Rectangle,
    thumb: Rectangle,
    /// Start and length of the path along the axis (the track without end insets).
    start: f32,
    span: f32,
    /// Thumb length.
    len: f32,
}

/// What one bar's track is computed from: the wrapper view, visible and full
/// length, offset and end insets.
struct Track {
    outer: Rectangle,
    view: f32,
    full: f32,
    offset: f32,
    /// Inset of the start and the end along the axis.
    head: f32,
    tail: f32,
    /// The gap between the track and the edge across.
    gap: f32,
}

/// The track and the thumb in the bar column for `track`.
fn drawn(axis: Axis, track: &Track) -> Option<Drawn> {
    let Track {
        outer,
        view,
        full,
        offset,
        head,
        tail,
        gap,
    } = *track;
    if full <= view || view <= 0.0 {
        return None;
    }
    let (start, span) = match axis {
        Axis::Vertical => (outer.y + head, outer.height - head - tail),
        Axis::Horizontal => (outer.x + head, outer.width - head - tail),
    };
    let span = span.max(0.0);
    let len = (span * view / full).max(MIN_THUMB).min(span);
    let share = (offset / (full - view)).clamp(0.0, 1.0);
    let at = start + share * (span - len);
    let (track, thumb) = match axis {
        Axis::Vertical => {
            let x = outer.x + outer.width - gap - RAIL;
            (
                Rectangle::new(Point::new(x, start), Size::new(RAIL, span)),
                Rectangle::new(Point::new(x, at), Size::new(RAIL, len)),
            )
        }
        Axis::Horizontal => {
            let y = outer.y + outer.height - gap - RAIL;
            (
                Rectangle::new(Point::new(start, y), Size::new(span, RAIL)),
                Rectangle::new(Point::new(at, y), Size::new(len, RAIL)),
            )
        }
    };
    Some(Drawn {
        track,
        thumb,
        start,
        span,
        len,
    })
}

impl Drawn {
    /// At which share of the thumb length it was grabbed: a press on the drawn
    /// thumb holds it where it was pressed (moves nothing); elsewhere, by the middle.
    fn grab(&self, axis: Axis, at: f32, on_thumb: bool) -> f32 {
        if on_thumb && self.len > 0.0 {
            ((at - axis.along(self.thumb.position())) / self.len).clamp(0.0, 1.0)
        } else {
            0.5
        }
    }

    /// Share of the path (0 is the start, 1 the end) when the drawn thumb is held
    /// at share `grab` of its length and the mouse is at `at` along the axis: the
    /// thumb sits so that the grab point stays under the mouse.
    fn share(&self, at: f32, grab: f32) -> f32 {
        let free = self.span - self.len;
        if free <= 0.0 {
            return 0.0;
        }
        ((at - self.start - self.len * grab) / free).clamp(0.0, 1.0)
    }
}

impl<M> Bar<'_, M> {
    fn axes(&self) -> [(Axis, bool); 2] {
        [
            (Axis::Vertical, self.vertical),
            (Axis::Horizontal, self.horizontal),
        ]
    }

    fn probe(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer) {
        let mut probe = Probe::default();
        let [inner] = &mut tree.children[..] else {
            return;
        };
        let Some(child) = layout.children().next() else {
            return;
        };
        self.inner
            .as_widget_mut()
            .operate(inner, child, renderer, &mut probe);
        if let Some(translation) = probe.found {
            tree.state.downcast_mut::<State>().offset = translation;
        }
    }

    /// Puts the view at `offset`.
    fn put(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, offset: Vector) {
        if let (Some(inner), Some(child)) = (tree.children.first_mut(), layout.children().next()) {
            self.inner
                .as_widget_mut()
                .operate(inner, child, renderer, &mut Put(offset));
        }
        self.probe(tree, layout, renderer);
    }

    /// How far the view can go.
    fn end(&self, layout: Layout<'_>) -> Vector {
        self.sizes(layout).map_or(Vector::ZERO, |(view, full)| {
            Vector::new(
                (full.width - view.width).max(0.0),
                (full.height - view.height).max(0.0),
            )
        })
    }

    /// Where a view that was sent to `to` stops, by the rule of the bar: from `from`, if a notch sent it.
    /// Remembers the things it stops at.
    fn stop(
        &self,
        state: &mut State,
        layout: Layout<'_>,
        to: Vector,
        from: Option<Vector>,
    ) -> Vector {
        let content = (layout.children().next()).and_then(|view| view.children().next());
        let (Some(rule), Some((view, _)), Some(content)) = (self.rest, self.sizes(layout), content)
        else {
            return to;
        };
        let (mut stop, end) = (to, self.end(layout));
        for (at, (axis, on)) in self.axes().into_iter().enumerate() {
            state.rest.held[at] = None;
            if !on || axis.pick(end) <= 0.0 {
                continue;
            }
            let things = content.children().map(|thing| thing.bounds());
            let way = snap::Way {
                view: axis.len(view.size()),
                end: axis.pick(end),
                to: axis.pick(to),
                from: from.map(|from| axis.pick(from)),
            };
            let things = snap::things(axis, content.bounds(), things);
            let (place, held) = rule.stop(way, &things);
            *snap::along(axis, &mut stop) = place;
            state.rest.held[at] = held;
        }
        stop
    }

    /// Where the view belongs after its things have got other sizes: at the things it stood at.
    fn held(&self, state: &State, layout: Layout<'_>) -> Vector {
        let mut place = state.offset;
        let content = (layout.children().next()).and_then(|view| view.children().next());
        let (Some(rule), Some((view, _)), Some(content)) = (self.rest, self.sizes(layout), content)
        else {
            return place;
        };
        let end = self.end(layout);
        for ((axis, _), held) in self.axes().into_iter().zip(state.rest.held) {
            let Some(thing) = held.and_then(|at| content.children().nth(at)) else {
                continue;
            };
            let things = snap::things(axis, content.bounds(), std::iter::once(thing.bounds()));
            let way = snap::Way {
                view: axis.len(view.size()),
                end: axis.pick(end),
                to: axis.pick(place),
                from: None,
            };
            *snap::along(axis, &mut place) = snap::Rule {
                near: false,
                ..rule
            }
            .stop(way, &things)
            .0;
        }
        place
    }

    /// Layout of `scrollable` and its content: sizes of the iced view and the content.
    fn sizes(&self, layout: Layout<'_>) -> Option<(Rectangle, Size)> {
        let scroll = layout.children().next()?;
        Some((scroll.bounds(), scroll.children().next()?.bounds().size()))
    }

    /// The rectangle holding the content: the wrapper view without the bar columns.
    fn narrow(&self, state: &State, layout: Layout<'_>) -> Rectangle {
        let bounds = layout.bounds();
        Rectangle::new(
            bounds.position(),
            Size::new(
                (bounds.width - state.reserve.width).max(0.0),
                (bounds.height - state.reserve.height).max(0.0),
            ),
        )
    }

    /// The bar and the iced thumb on its invisible track (the bar column): they
    /// translate the mouse into a position at which scrolling reaches the share.
    fn geometry(&self, axis: Axis, state: &State, layout: Layout<'_>) -> Option<Geometry> {
        let (bounds, content) = self.sizes(layout)?;
        let other = match axis {
            Axis::Vertical => self.horizontal && content.width > bounds.width,
            Axis::Horizontal => self.vertical && content.height > bounds.height,
        };
        let corner = if other { RAIL } else { 0.0 };
        geometry(axis, bounds, content, axis.pick(state.offset), corner)
    }

    /// The drawn track and thumb of axis `axis`; they also catch the mouse.
    fn drawn(&self, axis: Axis, state: &State, layout: Layout<'_>) -> Option<Drawn> {
        let (bounds, content) = self.sizes(layout)?;
        let outer = layout.bounds();
        let end = track_end();
        let (gap, end) = match self.mode {
            Mode::Embed => (INSET, end),
            // The horizontal bar keeps its place: only the side has a field.
            Mode::Beside if axis == Axis::Vertical => (-self.out, end),
            Mode::Beside => (0.0, end),
        };
        // The other bar's column: the track ends above (or below) it.
        let (v_over, h_over) = (
            self.vertical && content.height > bounds.height,
            self.horizontal && content.width > bounds.width,
        );
        let (head, tail) = match axis {
            Axis::Vertical => (
                end,
                if h_over && self.mode == Mode::Embed {
                    RESERVE
                } else {
                    end
                },
            ),
            Axis::Horizontal => (
                end,
                if v_over && self.mode == Mode::Embed {
                    RESERVE
                } else {
                    end
                },
            ),
        };
        let view = axis.len(bounds.size());
        let full = axis.len(content);
        drawn(
            axis,
            &Track {
                outer,
                view,
                full,
                offset: axis.pick(state.offset),
                head,
                tail,
                gap,
            },
        )
    }
}

impl<M> Widget<M, Theme, Renderer> for Bar<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.inner)]
    }

    fn diff(&self, tree: &mut Tree) {
        // Diffing is also called without a type check (iced `keyed_column`): for
        // a foreign tree build our own, otherwise the `downcast` of our state
        // panics.
        if tree.tag != tree::Tag::of::<State>() || matches!(tree.state, tree::State::None) {
            *tree = Tree {
                tag: tree::Tag::of::<State>(),
                state: tree::State::new(State::default()),
                children: vec![Tree::new(&self.inner)],
            };
            return;
        }
        tree.diff_children(std::slice::from_ref(&self.inner));
    }

    fn size(&self) -> Size<Length> {
        self.inner.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.inner.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Some(inner) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        // Content longer than the view is laid out in a space one bar column
        // smaller. Second pass: the narrower space may have changed whether the
        // content fits.
        let embed = self.mode == Mode::Embed;
        let (vertical, horizontal) = (self.vertical, self.horizontal);
        let mut reserve = Size::ZERO;
        let mut node = self.inner.as_widget_mut().layout(inner, renderer, limits);
        for _ in 0..2 {
            let full = node
                .children()
                .first()
                .map_or(Size::ZERO, layout::Node::size);
            let view = node.size();
            let want = if embed {
                Size::new(
                    if vertical && full.height > view.height {
                        RESERVE
                    } else {
                        0.0
                    },
                    if horizontal && full.width > view.width {
                        RESERVE
                    } else {
                        0.0
                    },
                )
            } else {
                Size::ZERO
            };
            if want == reserve {
                break;
            }
            reserve = want;
            node = self
                .inner
                .as_widget_mut()
                .layout(inner, renderer, &limits.shrink(reserve));
        }
        // `scrollable` gets a view of the full wrapper size, so its invisible
        // bars land in the columns and not over the content; the content stays
        // within the narrowed space.
        let total = Size::new(
            node.size().width + reserve.width,
            node.size().height + reserve.height,
        );
        // The same for a bar in the field beside the view: the view of `scrollable`
        // goes there with its invisible bar.
        let view = Size::new(total.width + self.out, total.height);
        let scroll = layout::Node::with_children(view, node.children().to_vec());
        let node = layout::Node::with_children(total, vec![scroll]);
        tree.state.downcast_mut::<State>().reserve = reserve;
        let layout = Layout::new(&node);
        self.probe(tree, layout, renderer);
        if self.rest.is_some() {
            let sizes = (self.sizes(layout))
                .map_or((Size::ZERO, Size::ZERO), |(view, full)| (view.size(), full));
            let state = tree.state.downcast_mut::<State>();
            let was = std::mem::replace(&mut state.rest.sizes, sizes);
            if was != sizes && state.glide.to().is_none() && state.rest.due.is_none() {
                let place = self.held(state, layout);
                if place != state.offset {
                    self.put(tree, layout, renderer, place);
                }
            }
        }
        node
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let (Some(inner), Some(child)) = (tree.children.first_mut(), layout.children().next()) {
            self.inner
                .as_widget_mut()
                .operate(inner, child, renderer, operation);
        }
        // `scroll_to` and other operations move the content, and the view stays where they put it.
        let before = tree.state.downcast_ref::<State>().offset;
        self.probe(tree, layout, renderer);
        let state = tree.state.downcast_mut::<State>();
        if state.offset != before {
            state.glide.stop();
            if self.rest.is_some() {
                let to = state.offset;
                let place = self.stop(state, layout, to, None);
                state.rest.due = None;
                if place != to {
                    self.put(tree, layout, renderer, place);
                }
            }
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
        if let Event::Mouse(event) = event {
            crate::wheel::mouse(event);
        }
        // A frame of the way: the view goes on before the content sees the frame, so the content is
        // under the mouse as it will be drawn, and `on_scroll` tells this place.
        if matches!(
            event,
            Event::Window(iced::window::Event::RedrawRequested(_))
        ) {
            let state = tree.state.downcast_mut::<State>();
            if let Some(due) = state.rest.due
                && state.grab.is_none()
            {
                if crate::motion::now() < due {
                    shell.request_redraw_at(due);
                } else {
                    state.rest.due = None;
                    let seen = state.offset;
                    let to = self.stop(state, layout, seen, None);
                    if crate::motion::enabled() {
                        state.glide.go(seen, to);
                    } else {
                        self.put(tree, layout, renderer, to);
                    }
                }
            }
            let state = tree.state.downcast_mut::<State>();
            if let Some(seen) = state.glide.step() {
                let more = state.glide.to().is_some();
                self.put(tree, layout, renderer, seen);
                if more {
                    shell.request_redraw();
                }
            }
        }
        let state = tree.state.downcast_ref::<State>().clone();
        // What to pass to `scrollable`: events with the mouse position it should
        // see; `true` means the event is ours and the look changes.
        let mut pass: [Option<(Event, mouse::Cursor)>; 2] = [None, None];
        let mut ours = false;
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        );
        // A press in the bar column outside the track (the gap at the edge) is not
        // a click on the invisible iced bar: it is swallowed.
        let in_column = cursor.is_over(layout.bounds())
            && !cursor.is_over(self.narrow(&state, layout))
            && state.reserve != Size::ZERO;
        let mut taken = false;
        if pressed && state.grab.is_none() {
            for (axis, on) in self.axes() {
                let (Some(geo), Some(dr)) = (
                    self.geometry(axis, &state, layout).filter(|_| on),
                    self.drawn(axis, &state, layout).filter(|_| on),
                ) else {
                    continue;
                };
                if !cursor.is_over(dr.track) {
                    continue;
                }
                // The mouse follows the drawn track and thumb: pressing the visible
                // thumb moves nothing.
                let at = cursor.position().map_or(dr.start, |p| axis.along(p));
                let on_thumb = cursor.is_over(dr.thumb);
                let grab = dr.grab(axis, at, on_thumb);
                let held = tree.state.downcast_mut::<State>();
                held.grab = Some((axis, grab));
                held.glide.stop();
                // iced grabs its thumb by the middle, without moving it.
                let press = axis.point(geo.rail, geo.inner_middle());
                pass[0] = Some((event.clone(), mouse::Cursor::Available(press)));
                // A click on the track outside the thumb: the thumb jumps so that
                // its middle is under the mouse.
                if !on_thumb {
                    let to = axis.point(geo.rail, geo.inner_mouse(dr.share(at, grab)));
                    let moved = Event::Mouse(mouse::Event::CursorMoved { position: to });
                    pass[1] = Some((moved, mouse::Cursor::Available(to)));
                }
                ours = true;
                taken = true;
                shell.capture_event();
                break;
            }
            if !taken && in_column {
                // The gap between the track and the edge: does nothing.
                shell.capture_event();
                taken = true;
            }
        }
        if !taken {
            match (event, state.grab) {
                (Event::Mouse(mouse::Event::CursorMoved { position }), Some((axis, grab))) => {
                    if let (Some(geo), Some(dr)) = (
                        self.geometry(axis, &state, layout),
                        self.drawn(axis, &state, layout),
                    ) {
                        let share =
                            dr.share(axis.along(crate::pointer::here(cursor, *position)), grab);
                        let to = axis.point(geo.rail, geo.inner_mouse(share));
                        let moved = Event::Mouse(mouse::Event::CursorMoved { position: to });
                        pass[0] = Some((moved, mouse::Cursor::Available(to)));
                        ours = true;
                    }
                }
                (Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)), Some(_)) => {
                    let state = tree.state.downcast_mut::<State>();
                    state.grab = None;
                    if self.rest.is_some() {
                        state.rest.due = Some(crate::motion::now());
                    }
                    pass[0] = Some((event.clone(), cursor));
                    ours = true;
                }
                // The mouse is over the bar column outside the track: the content
                // under it is hidden and gets no right button.
                // The wheel and the middle button do scroll in the column:
                // `scrollable` sees the mouse on its invisible bar and hides it
                // from the content itself.
                _ if in_column && scrolls(event) => {
                    let at = cursor.position();
                    let rail = self
                        .axes()
                        .into_iter()
                        .filter_map(|(axis, on)| {
                            self.geometry(axis, &state, layout)
                                .filter(|_| on)
                                .map(|geo| (axis, geo))
                        })
                        .min_by_key(|(_, geo)| at.is_none_or(|p| !geo.rail.contains(p)));
                    pass[0] = Some(match rail {
                        Some((axis, geo)) => (
                            event.clone(),
                            mouse::Cursor::Available(axis.point(geo.rail, geo.inner_middle())),
                        ),
                        None => (event.clone(), cursor.levitate()),
                    });
                }
                _ if in_column => pass[0] = Some((event.clone(), cursor.levitate())),
                _ => pass[0] = Some((event.clone(), cursor)),
            }
        }
        if let (Some(inner), Some(child)) = (tree.children.first_mut(), layout.children().next()) {
            for (event, cursor) in pass.iter().flatten() {
                self.inner.as_widget_mut().update(
                    inner, event, child, *cursor, renderer, clipboard, shell, viewport,
                );
            }
        }
        if ours {
            shell.request_redraw();
        }
        // The thumb's colour starts to change when the mouse arrives or leaves its track.
        if self.status.is_none() {
            let state = tree.state.downcast_ref::<State>();
            for (i, (axis, on)) in self.axes().into_iter().enumerate() {
                let dragged = state.grab.is_some_and(|(grabbed, _)| grabbed == axis);
                let status = self
                    .drawn(axis, state, layout)
                    .filter(|_| on)
                    .map_or(Status::Rest, |dr| {
                        thumb_status(cursor.is_over(dr.track), dragged)
                    });
                state.fades[i].observe(status);
            }
            if matches!(
                event,
                Event::Window(iced::window::Event::RedrawRequested(_))
            ) && state.fades.iter().any(Fade::running)
            {
                shell.request_redraw();
            }
        }
        let before = tree.state.downcast_ref::<State>().offset;
        self.probe(tree, layout, renderer);
        let after = tree.state.downcast_ref::<State>().offset;
        // The wheel scrolled the view: knobs and sliders that slid under the mouse
        // ignore the wheel until the mouse moves (the latch in [`crate::wheel`]).
        if matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. })) {
            if after != before {
                crate::wheel::view_wheeled();
            } else if cursor.is_over(layout.bounds()) {
                crate::wheel::view_at_its_end();
            }
        }
        if after != before {
            // Moved by anything but a notch — the thumb, a key, a touchpad — the view stays where that
            // put it.
            let end = self.end(layout);
            let state = tree.state.downcast_mut::<State>();
            if notch(event) && (crate::glide::allowed() || self.rest.is_some()) {
                // The offset is told in whole pixels; the end of the content may be between two.
                let by = |before: f32, after: f32, end: f32| {
                    if after > before && after + 1.0 > end {
                        end
                    } else {
                        after - before
                    }
                };
                let by = Vector::new(by(before.x, after.x, end.x), by(before.y, after.y, end.y));
                let sent = state.glide.sent(before, by, end);
                let from = state.glide.to().unwrap_or(before);
                let to = self.stop(state, layout, sent, Some(from));
                state.rest.due = None;
                if crate::glide::allowed() {
                    state.glide.go(before, to);
                    self.put(tree, layout, renderer, before);
                } else {
                    self.put(tree, layout, renderer, to);
                }
                shell.request_redraw();
            } else {
                state.glide.stop();
                if self.rest.is_some() {
                    let due = crate::motion::now() + snap::QUIET;
                    state.rest.due = Some(due);
                    shell.request_redraw_at(due);
                }
            }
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
        match (tree.children.first(), layout.children().next()) {
            (Some(inner), Some(child)) => self
                .inner
                .as_widget()
                .mouse_interaction(inner, child, cursor, viewport, renderer),
            _ => mouse::Interaction::default(),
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
        let (Some(inner), Some(child)) = (tree.children.first(), layout.children().next()) else {
            return;
        };
        let state = tree.state.downcast_ref::<State>();
        // The content is drawn only in its own space: the bar columns are clipped
        // out, whatever `scrollable` has under them.
        let clip = viewport
            .intersection(&self.narrow(state, layout))
            .unwrap_or(Rectangle::new(Point::ORIGIN, Size::ZERO));
        let clip = if state.reserve == Size::ZERO {
            *viewport
        } else {
            clip
        };
        crate::recede::scrolled(state.offset, || {
            self.inner
                .as_widget()
                .draw(inner, renderer, theme, style, child, cursor, &clip);
        });
        let (rail, bar) = (Case::from(Part::ScrollRail), Case::from(Part::ScrollThumb));
        let track_color = look::with(|look| rail.flat(look, Pseudo::Rest));
        let mut rails = Vec::new();
        for (i, (axis, on)) in self.axes().into_iter().enumerate() {
            if let Some(dr) = self.drawn(axis, state, layout).filter(|_| on) {
                // Where the thumb's colour is between rest and hover: a bar shown in a state of
                // the catalog stands there.
                let between = match self.status {
                    Some(status) => Between::still(status),
                    None => {
                        let dragged = state.grab.is_some_and(|(grabbed, _)| grabbed == axis);
                        state.fades[i].observe(thumb_status(cursor.is_over(dr.track), dragged))
                    }
                };
                rails.push((axis, dr, between));
            }
        }
        // In its own layer above the content; the bar column is empty by construction.
        let mut bounds = layout.bounds();
        bounds.width += self.out;
        renderer.with_layer(bounds, |renderer| {
            for (axis, dr, between) in &rails {
                let thumb = look::with(|look| {
                    between.colour(|status| bar.flat(look, Pseudo::of(status, false)))
                });
                let width = between.level(|status| bar.width(Pseudo::of(status, false)));
                for (bounds, fill) in [
                    (dr.track, track_color),
                    (across(*axis, dr.thumb, width), thumb),
                ] {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds,
                            border: border::rounded(radius()),
                            ..renderer::Quad::default()
                        },
                        fill,
                    );
                }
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
        let inner = tree.children.first_mut()?;
        let child = layout.children().next()?;
        self.inner
            .as_widget_mut()
            .overlay(inner, child, renderer, viewport, translation)
    }
}

impl<'a, M: 'a> From<Bar<'a, M>> for Element<'a, M> {
    fn from(bar: Bar<'a, M>) -> Self {
        Element::new(bar)
    }
}

/// Whole notches of a wheel: they glide. A touchpad and a wheel of fine steps send the way in small
/// pieces, smooth already.
fn notch(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x, y }
        }) if x.abs().max(y.abs()) >= 1.0
    )
}

/// An event that `scrollable` scrolls on: the wheel or the middle button.
fn scrolls(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(
            mouse::Event::WheelScrolled { .. } | mouse::Event::ButtonPressed(mouse::Button::Middle)
        )
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing as look;

    fn bounds() -> Rectangle {
        Rectangle::new(Point::new(0.0, 100.0), Size::new(200.0, 60.0))
    }

    #[test]
    fn a_short_view_of_long_content_still_gets_a_24_px_thumb() {
        // A 60 px view on 1000 px of content: the iced thumb would be 3.6 px.
        let geo =
            geometry(Axis::Vertical, bounds(), Size::new(190.0, 1000.0), 0.0, 0.0).expect("bar");
        assert!((geo.thumb.height - MIN_THUMB).abs() < 1e-3);
        assert!((geo.inner_len - 3.6).abs() < 1e-3);
        assert_eq!(geo.rail.x, 190.0);
        assert_eq!(geo.thumb.y, 100.0);
    }

    #[test]
    fn at_the_end_the_thumb_touches_the_end_of_the_rail() {
        let geo = geometry(
            Axis::Vertical,
            bounds(),
            Size::new(190.0, 1000.0),
            940.0,
            0.0,
        )
        .expect("bar");
        assert!((geo.thumb.y + geo.thumb.height - 160.0).abs() < 1e-3);
        let geo = geometry(
            Axis::Horizontal,
            bounds(),
            Size::new(800.0, 50.0),
            600.0,
            0.0,
        )
        .expect("bar");
        assert!((geo.thumb.x + geo.thumb.width - 200.0).abs() < 1e-3);
        assert_eq!(geo.rail.y, 150.0);
    }

    #[test]
    fn a_long_enough_thumb_keeps_the_iced_length() {
        let geo =
            geometry(Axis::Vertical, bounds(), Size::new(190.0, 120.0), 0.0, 0.0).expect("bar");
        assert!((geo.thumb.height - 30.0).abs() < 1e-3);
        assert!((geo.inner_len - 30.0).abs() < 1e-3);
    }

    /// All themes: the samples, and extreme colors (black,
    /// white, greys, saturated) and with a user accent color; dimming of inactive
    /// panels and Glow: none, default and maximum.
    fn looks() -> Vec<(String, look::Look)> {
        let mut out = Vec::new();
        for (recede, glow, neon) in [
            (look::DEFAULT_RECEDE, look::DEFAULT_GLOW, true),
            (0, 0, false),
            (40, 200, true),
            (40, 0, true),
        ] {
            for (name, choice) in choices() {
                let choice = look::Choice {
                    recede,
                    glow,
                    neon,
                    ..choice
                };
                out.push((
                    format!("{name} recede {recede} glow {glow}"),
                    crate::testing::build(choice),
                ));
            }
        }
        out
    }

    fn choices() -> Vec<(String, look::Choice)> {
        use crate::testing::Theme as ThemeName;
        let mut out = Vec::new();
        let accents = [
            None,
            Some([255, 255, 0]),
            Some([20, 20, 120]),
            Some([255, 255, 255]),
        ];
        for accent in accents {
            for theme in [ThemeName::Dark, ThemeName::Light] {
                let choice = look::Choice {
                    theme,
                    accent,
                    ..look::Choice::default()
                };
                out.push((format!("{theme:?} {accent:?}"), choice));
            }
        }
        out
    }

    #[test]
    fn the_resting_thumb_reads_3_to_1_on_its_track_and_every_panel_in_every_theme() {
        use crate::theme::palette::{BAR_REST as rest, bar_contrast};
        for (name, look) in looks() {
            // The layers a panel puts over the bar (`glass`): dimming of an
            // inactive one and the neon light at the edge of the active one.
            let choice = look.choice;
            let veils = [
                ("none", None),
                (
                    "recede",
                    Some((Color::BLACK, f32::from(choice.recede) / 100.0)),
                ),
                (
                    "neon",
                    choice.neon.then(|| {
                        let peak = crate::light::edge_peak(crate::theme::NEON_IN, choice.glow);
                        (look.colors.accent, peak)
                    }),
                ),
            ];
            let bar = look.bar;
            let grounds = [
                ("track", bar.track),
                ("panel", look.colors.panel),
                ("workspace", look.colors.workspace),
                ("island", look.materials.raise),
                ("base", look.materials.base),
            ];
            for (thumb, color) in [("rest", bar.rest), ("hover", bar.hover)] {
                for (ground, under) in grounds {
                    for (layer, veil) in veils {
                        let ratio = bar_contrast(color, under, veil);
                        assert!(
                            ratio >= rest,
                            "{name}: {thumb} on {ground} under {layer}: {ratio:.2} : 1, need {rest}"
                        );
                    }
                }
            }
        }
    }

    /// `Direction::Both`: when both axes overflow, each track is shorter by the
    /// thickness of the other, as in iced; the thumbs do not overlap in the
    /// corner square and do not enter the corner at the end of the path.
    #[test]
    fn with_both_axes_the_rails_stop_short_of_the_corner() {
        let b = bounds();
        let content = Size::new(800.0, 1000.0);
        let v = geometry(Axis::Vertical, b, content, 940.0, RAIL).expect("vertical");
        let h = geometry(Axis::Horizontal, b, content, 600.0, RAIL).expect("horizontal");
        assert!((v.rail.height - (b.height - RAIL)).abs() < 1e-3);
        assert!((h.rail.width - (b.width - RAIL)).abs() < 1e-3);
        // The thumb ends are at the ends of their own tracks, not in the corner.
        assert!((v.thumb.y + v.thumb.height - (v.rail.y + v.rail.height)).abs() < 1e-3);
        assert!((h.thumb.x + h.thumb.width - (h.rail.x + h.rail.width)).abs() < 1e-3);
        assert!(!v.rail.intersects(&h.rail));
        assert!(!v.thumb.intersects(&h.thumb));
        // The iced thumb on the same shortened track: the same share of the path.
        let ratio = b.height / content.height;
        assert!((v.inner_len - (v.span * ratio).max(2.0)).abs() < 1e-3);
    }

    /// The far corner of the track, `INSET` from the side edge and `end_inset`
    /// from the end edge, lies on the container corner arc or inside it, for
    /// radii 4..20.
    #[test]
    fn the_track_end_corner_lies_inside_the_container_arc() {
        for radius in [4.0_f32, 8.0, 10.0, 14.0, 20.0] {
            let end = end_inset(radius);
            assert!(end >= INSET, "{radius}");
            // The arc center is `radius` from both edges; the track point is
            // `INSET` from the side and `end` from the end.
            let (dx, dy) = (radius - INSET, radius - end);
            let d = (dx * dx + dy.max(0.0) * dy.max(0.0)).sqrt();
            assert!(
                d <= radius + 1e-3,
                "{radius}: track corner outside the arc, {d}"
            );
        }
    }

    /// The drawn track and thumb are inside the bar column, with an `INSET` gap
    /// to the edge and `end_inset` to the ends; with two bars the right end of
    /// the horizontal one is also shorter by the other column.
    #[test]
    fn the_drawn_track_keeps_the_gap_and_the_ends() {
        let outer = Rectangle::new(Point::new(0.0, 0.0), Size::new(300.0, 200.0));
        let radius = 14.0;
        let end = end_inset(radius);
        for offset in [0.0, 150.0, 400.0] {
            let track = |view: f32, full: f32, tail: f32| Track {
                outer,
                view,
                full,
                offset,
                head: end,
                tail,
                gap: INSET,
            };
            let v = drawn(Axis::Vertical, &track(188.0, 700.0, end)).expect("bar");
            assert!(outer.x + outer.width - (v.track.x + v.track.width) >= INSET - 1e-3);
            assert!(v.track.y - outer.y >= end - 1e-3);
            assert!(outer.y + outer.height - (v.track.y + v.track.height) >= end - 1e-3);
            assert!(v.thumb.y >= v.track.y - 1e-3);
            assert!(v.thumb.y + v.thumb.height <= v.track.y + v.track.height + 1e-3);
            let h = drawn(Axis::Horizontal, &track(288.0, 900.0, RESERVE)).expect("bar");
            assert!(outer.y + outer.height - (h.track.y + h.track.height) >= INSET - 1e-3);
            assert!(h.track.x - outer.x >= end - 1e-3);
            assert!(outer.x + outer.width - (h.track.x + h.track.width) >= RESERVE - 1e-3);
            assert!(h.thumb.x + h.thumb.width <= h.track.x + h.track.width + 1e-3);
            // The tracks do not cross in the corner square.
            assert!(!v.track.intersects(&h.track));
        }
    }

    /// A live widget (`iced_test::Simulator`): a list of 20 buttons of 20 px in
    /// the kit's bar, window 120 x 100.
    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Row(usize),
        Scroll(f32),
    }

    fn live_list<'a>() -> iced_test::Simulator<'a, Msg> {
        use iced::widget::{button, column, scrollable, text};
        let rows = column((0..20).map(|n| {
            Element::from(
                button(text(format!("row {n}")))
                    .width(Length::Fill)
                    .height(Length::Fixed(20.0))
                    .padding(0)
                    .on_press(Msg::Row(n)),
            )
        }));
        let bar: Element<'a, Msg> = vertical(
            scrollable(rows)
                .on_scroll(|viewport| Msg::Scroll(viewport.absolute_offset().y))
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .into();
        iced_test::Simulator::with_size(iced::Settings::default(), Size::new(120.0, 100.0), bar)
    }

    /// Mouse: move to `at`, press and release.
    fn click(ui: &mut iced_test::Simulator<'_, Msg>, at: Point) {
        ui.point_at(at);
        let _ = ui.simulate([
            Event::Mouse(mouse::Event::CursorMoved { position: at }),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ]);
    }

    /// What a wheel over the middle of the list and `frames` frames at 60 Hz made it say.
    fn wheeled(ui: &mut iced_test::Simulator<'_, Msg>, delta: mouse::ScrollDelta, frames: usize) {
        ui.point_at(Point::new(50.0, 50.0));
        let _ = ui.simulate([Event::Mouse(mouse::Event::WheelScrolled { delta })]);
        for _ in 0..frames {
            crate::motion::advance(std::time::Duration::from_millis(16));
            let _ = ui.simulate([Event::Window(iced::window::Event::RedrawRequested(
                crate::motion::now(),
            ))]);
        }
    }

    fn scrolls_of(ui: iced_test::Simulator<'_, Msg>) -> Vec<f32> {
        ui.into_messages()
            .filter_map(|message| match message {
                Msg::Scroll(y) => Some(y),
                Msg::Row(_) => None,
            })
            .collect()
    }

    /// A notch where gliding is allowed: the list goes the same way in several frames and ends at the
    /// same place; a touchpad's piece and a list of an application that does not glide are there at once.
    #[test]
    fn a_notch_glides_to_the_place_it_jumps_to() {
        const NOTCH: mouse::ScrollDelta = mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 };
        crate::motion::freeze_now();
        let mut ui = live_list();
        wheeled(&mut ui, NOTCH, 2);
        assert_eq!(scrolls_of(ui).last(), Some(&60.0), "a jump");

        crate::glide::allow(true);
        let mut ui = live_list();
        wheeled(&mut ui, NOTCH, 14);
        let seen = scrolls_of(ui);
        // The first is the place the wheel asked for.
        assert_eq!(seen[0], 60.0);
        assert!(seen.len() > 5, "{seen:?}");
        assert!(
            seen[1..].windows(2).all(|pair| pair[0] < pair[1]),
            "{seen:?}"
        );
        assert_eq!(seen.last(), Some(&60.0));

        let mut ui = live_list();
        wheeled(&mut ui, mouse::ScrollDelta::Pixels { x: 0.0, y: -12.0 }, 3);
        assert_eq!(scrolls_of(ui), [12.0], "a touchpad's piece");

        // Notches in a row end at the end of the content, no further: 20 rows of 20 px in 100 px.
        let mut ui = live_list();
        for _ in 0..9 {
            wheeled(&mut ui, NOTCH, 1);
        }
        wheeled(&mut ui, NOTCH, 20);
        assert_eq!(scrolls_of(ui).last(), Some(&300.0));
        crate::glide::allow(false);
        crate::motion::freeze(None);
    }

    /// Six cards `high` points high in a view of 100.
    fn cards<'a>(high: f32, rest: impl Fn(Bar<'a, Msg>) -> Bar<'a, Msg>) -> Element<'a, Msg> {
        use iced::widget::{column, scrollable, space};
        let cards = (0..6).map(|_| space().width(Length::Fill).height(high).into());
        rest(vertical(
            scrollable(column(cards))
                .id("cards")
                .on_scroll(|viewport| Msg::Scroll(viewport.absolute_offset().y))
                .width(Length::Fill)
                .height(Length::Fill),
        ))
        .into()
    }

    fn live_cards<'a>(
        (high, view): (f32, f32),
        rest: impl Fn(Bar<'a, Msg>) -> Bar<'a, Msg>,
    ) -> iced_test::Simulator<'a, Msg> {
        let room = Size::new(120.0, view);
        iced_test::Simulator::with_size(iced::Settings::default(), room, cards(high, rest))
    }

    /// A view that rests at its cards: a notch goes to the next one, a touchpad moves it freely and it
    /// goes to the nearest when the fingers stop, and so does a thumb that was let go.
    #[test]
    fn a_view_comes_to_rest_at_its_things() {
        const NOTCH: mouse::ScrollDelta = mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 };
        let piece = |y| mouse::ScrollDelta::Pixels { x: 0.0, y };
        crate::motion::freeze_now();
        let start = |bar: Bar<'static, Msg>| bar.snap(Snap::Start);

        // A notch is 60 points, and the page it came from would be the nearer one.
        let pages = (200.0, 200.0);
        let mut ui = live_cards(pages, start);
        wheeled(&mut ui, NOTCH, 2);
        assert_eq!(scrolls_of(ui).last(), Some(&200.0));
        crate::glide::allow(true);
        let mut ui = live_cards(pages, start);
        wheeled(&mut ui, NOTCH, 4);
        wheeled(&mut ui, NOTCH, 20);
        let seen = scrolls_of(ui);
        assert!(seen.len() > 8, "{seen:?}");
        assert_eq!(seen.last(), Some(&400.0), "two notches in a row");
        crate::glide::allow(false);

        for (by, want) in [(-30.0, 0.0), (-50.0, 80.0)] {
            let mut ui = live_cards((80.0, 100.0), start);
            wheeled(&mut ui, piece(by), 5);
            wheeled(&mut ui, piece(0.0), 30);
            let seen = scrolls_of(ui);
            assert_eq!(seen[0], -by, "first where the fingers put it");
            assert!((seen.last().unwrap() - want).abs() < 0.01, "{seen:?}");
            assert!(seen.len() > 5, "it goes there, not jumps: {seen:?}");
        }
        // One that rests only near a thing stays between two.
        let mut ui = live_cards((80.0, 100.0), |bar| bar.snap_near(Snap::Start));
        wheeled(&mut ui, piece(-40.0), 30);
        assert_eq!(scrolls_of(ui), [40.0]);

        let mut ui = live_cards((80.0, 100.0), start);
        let at = Point::new(112.0, 12.0);
        let to = Point::new(112.0, 22.0);
        ui.point_at(at);
        let _ = ui.simulate([Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        ))]);
        ui.point_at(to);
        let _ = ui.simulate([Event::Mouse(mouse::Event::CursorMoved { position: to })]);
        // However long it is held, it stays in the hand.
        for _ in 0..20 {
            crate::motion::advance(std::time::Duration::from_millis(16));
            let now = Event::Window(iced::window::Event::RedrawRequested(crate::motion::now()));
            let _ = ui.simulate([now]);
        }
        let _ = ui.simulate([Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        ))]);
        for _ in 0..30 {
            crate::motion::advance(std::time::Duration::from_millis(16));
            let now = Event::Window(iced::window::Event::RedrawRequested(crate::motion::now()));
            let _ = ui.simulate([now]);
        }
        let seen = scrolls_of(ui);
        assert!(seen[1] % 80.0 > 1.0, "{seen:?}");
        assert!(seen.len() > 5, "{seen:?}");
        assert!(seen.last().unwrap() % 80.0 < 0.01, "{seen:?}");
        crate::motion::freeze(None);
    }

    /// The card a view stands at stays when the cards become higher, and when the application sends the
    /// view to a place between two it stops at the nearest.
    #[test]
    fn the_thing_a_view_stands_at_stays() {
        use iced_test::core::clipboard;
        use iced_test::runtime::user_interface::{Cache, UserInterface};
        let mut renderer = look::renderer("tiny-skia").expect("tiny-skia");
        let room = Size::new(120.0, 100.0);
        let mut cache = Cache::default();
        let mut seen = |high: f32, to: Option<f32>| {
            let view = cards(high, |bar| bar.snap(Snap::Start));
            let mut ui =
                UserInterface::build(view, room, std::mem::take(&mut cache), &mut renderer);
            if let Some(y) = to {
                let to = iced::widget::scrollable::AbsoluteOffset {
                    x: None,
                    y: Some(y),
                };
                let mut go = iced::advanced::widget::operation::scrollable::scroll_to::<()>(
                    "cards".into(),
                    to,
                );
                ui.operate(&renderer, &mut go);
            }
            let now = Event::Window(iced::window::Event::RedrawRequested(crate::motion::now()));
            let mut said = Vec::new();
            let _ = ui.update(
                &[now],
                mouse::Cursor::Unavailable,
                &mut renderer,
                &mut clipboard::Null,
                &mut said,
            );
            cache = ui.into_cache();
            said.last().cloned()
        };
        assert_eq!(seen(80.0, Some(150.0)), Some(Msg::Scroll(160.0)));
        assert_eq!(seen(120.0, None), Some(Msg::Scroll(240.0)));
        assert_eq!(seen(80.0, None), Some(Msg::Scroll(160.0)));
    }

    /// The thumb taken while the list glides: the list is in the hand and does not go on by itself.
    #[test]
    fn a_taken_thumb_stops_the_glide() {
        crate::motion::freeze_now();
        crate::glide::allow(true);
        let mut ui = live_list();
        wheeled(&mut ui, mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 }, 2);
        // The thumb is drawn at the top of the track; its middle is under the mouse.
        let at = Point::new(112.0, 20.0);
        ui.point_at(at);
        let _ = ui.simulate([
            Event::Mouse(mouse::Event::CursorMoved { position: at }),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        ]);
        for _ in 0..12 {
            crate::motion::advance(std::time::Duration::from_millis(16));
            let _ = ui.simulate([Event::Window(iced::window::Event::RedrawRequested(
                crate::motion::now(),
            ))]);
        }
        let last = scrolls_of(ui).last().copied().unwrap();
        assert!(last < 55.0, "{last}: went on under the hand");
        crate::glide::allow(false);
        crate::motion::freeze(None);
    }

    /// The invisible iced bar does not lie over the content. A press 5 px left of
    /// the drawn track reaches the button and scrolls nothing; a press in the gap
    /// at the edge does nothing.
    #[test]
    fn a_press_left_of_the_track_reaches_the_button_and_scrolls_nothing() {
        let mut ui = live_list();
        click(&mut ui, Point::new(103.0, 50.0));
        assert_eq!(ui.into_messages().collect::<Vec<_>>(), [Msg::Row(2)]);

        let mut ui = live_list();
        click(&mut ui, Point::new(119.0, 50.0));
        assert!(
            ui.into_messages().next().is_none(),
            "the edge gap stays silent"
        );
    }

    /// A bar in the field beside the view ([`Bar::outside`]): the content is as wide with it as
    /// without it and hears the mouse up to its own edge, and the bar scrolls from the field.
    #[test]
    fn a_bar_outside_leaves_the_content_its_width_and_its_mouse() {
        use iced::widget::{button, column, container, scrollable, space};
        const FIELD: f32 = 8.0;
        let last = || iced::widget::Id::new("last");
        let list = |rows: usize| {
            let row = |n| -> Element<'static, Msg> {
                let row = button(space().width(Length::Fill)).height(20.0).padding(0);
                container(row.on_press(Msg::Row(n))).id(last()).into()
            };
            let bar = vertical(
                scrollable(column((0..rows).map(row)))
                    .on_scroll(|viewport| Msg::Scroll(viewport.absolute_offset().y))
                    .height(Length::Fill),
            )
            .outside((FIELD + RAIL) / 2.0);
            let view = container(bar).padding(iced::Padding::ZERO.right(FIELD));
            iced_test::Simulator::with_size(
                iced::Settings::default(),
                Size::new(120.0, 100.0),
                Element::from(view),
            )
        };
        for rows in [2, 20] {
            let mut ui = list(rows);
            let row = ui.find(last()).expect("a row").bounds();
            assert_eq!((row.x, row.width), (0.0, 120.0 - FIELD), "{rows} rows");
        }
        // Up to the bar, whose empty side is a point over the content.
        let mut ui = list(20);
        click(&mut ui, Point::new(120.0 - FIELD - 2.0, 50.0));
        assert_eq!(ui.into_messages().collect::<Vec<_>>(), [Msg::Row(2)]);
        // In the middle of the field, under the thumb: the thumb jumps there.
        let mut ui = list(20);
        click(&mut ui, Point::new(120.0 - FIELD / 2.0, 80.0));
        let heard = ui.into_messages().collect::<Vec<_>>();
        assert!(
            matches!(heard[..], [.., Msg::Scroll(offset)] if offset > 100.0),
            "{heard:?}"
        );
    }

    /// The same with two bars (`both`): content at the bottom and right edges is
    /// clickable and the bar does not jump.
    #[test]
    fn a_press_beside_the_bars_of_both_reaches_the_button() {
        use iced::widget::{button, column, scrollable, text};
        let rows = column((0..20).map(|n| {
            Element::from(
                button(text(format!("row {n}")))
                    .width(Length::Fixed(240.0))
                    .height(Length::Fixed(20.0))
                    .padding(0)
                    .on_press(Msg::Row(n)),
            )
        }));
        let make = |rows: iced::widget::Column<'static, Msg>| {
            let bar = both(
                scrollable(rows)
                    .direction(iced::widget::scrollable::Direction::Both {
                        vertical: iced::widget::scrollable::Scrollbar::new(),
                        horizontal: iced::widget::scrollable::Scrollbar::new(),
                    })
                    .on_scroll(|viewport| Msg::Scroll(viewport.absolute_offset().y))
                    .width(Length::Fill)
                    .height(Length::Fill),
            );
            iced_test::Simulator::with_size(iced::Settings::default(), Size::new(120.0, 100.0), bar)
        };
        // Window 120 x 100, content area 108 x 88: row 4 lies at y 80..100, but
        // is visible above the bar column (y < 88).
        let mut ui = make(rows);
        click(&mut ui, Point::new(50.0, 83.0));
        assert_eq!(ui.into_messages().collect::<Vec<_>>(), [Msg::Row(4)]);
        let rows = column((0..20).map(|n| {
            Element::from(
                button(text(format!("row {n}")))
                    .width(Length::Fixed(240.0))
                    .height(Length::Fixed(20.0))
                    .padding(0)
                    .on_press(Msg::Row(n)),
            )
        }));
        let mut ui = make(rows);
        click(&mut ui, Point::new(103.0, 40.0));
        assert_eq!(ui.into_messages().collect::<Vec<_>>(), [Msg::Row(2)]);
    }

    /// A panel of sliders, as an inspector: the wheel begun between them scrolls the panel to its end
    /// and past it, over a slider too and after any rest.
    #[test]
    fn a_slider_under_a_still_mouse_leaves_the_wheel_to_the_panel() {
        use iced::widget::{column, container, scrollable};
        crate::motion::freeze_now();
        crate::wheel::unlatch();
        crate::wheel::latch_on();
        let rows = column((0..20).map(|n| {
            let slider = crate::parts::controls::slider(0.0..=1.0, 0.5, move |_| Msg::Row(n))
                .step(0.1_f32)
                .on_release(Msg::Row(n));
            container(slider).height(Length::Fixed(70.0)).into()
        }));
        let inner = scrollable(rows)
            .on_scroll(|viewport| Msg::Scroll(viewport.absolute_offset().y))
            .width(Length::Fill)
            .height(Length::Fill);
        let mut ui = iced_test::Simulator::with_size(
            iced::Settings::default(),
            Size::new(120.0, 100.0),
            Element::from(vertical(inner)),
        );
        let to = |ui: &mut iced_test::Simulator<'_, Msg>, at: Point| {
            ui.point_at(at);
            let _ = ui.simulate([Event::Mouse(mouse::Event::CursorMoved { position: at })]);
        };
        let wheel = || {
            Event::Mouse(mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -10.0 },
            })
        };
        to(&mut ui, Point::new(40.0, 50.0));
        for _ in 0..200 {
            // The scrollable of iced keeps the wheel for 1.5 s by its own clock; `CursorLeft` ends that,
            // as the rest does.
            let _ = ui.simulate([wheel(), Event::Mouse(mouse::Event::CursorLeft)]);
            crate::motion::advance(std::time::Duration::from_secs(3));
        }
        let still: Vec<Msg> = ui.into_messages().collect();
        assert!(
            still.iter().all(|sent| matches!(sent, Msg::Scroll(_))),
            "{still:?}"
        );
        assert!(still.len() > 100, "the panel went to its end");
        crate::wheel::unlatch();
    }

    /// A right click over the bar column does not reach the content hidden under
    /// it; the wheel over the track and in the gap scrolls (both with `vertical`
    /// and `both`), and over the content too.
    #[test]
    fn the_wheel_scrolls_in_the_column_and_the_right_click_does_not_reach_the_content() {
        use iced::widget::{button, column, scrollable, text};
        let make = |both_axes: bool| {
            let rows = column((0..20).map(|n| {
                Element::from(
                    button(text(format!("row {n}")))
                        .width(Length::Fixed(240.0))
                        .height(Length::Fixed(20.0))
                        .padding(0)
                        .on_press(Msg::Row(n)),
                )
            }));
            let inner = scrollable(rows)
                .on_scroll(|viewport| Msg::Scroll(viewport.absolute_offset().y))
                .width(Length::Fill)
                .height(Length::Fill);
            let bar = if both_axes {
                Element::from(both(inner.direction(
                    iced::widget::scrollable::Direction::Both {
                        vertical: iced::widget::scrollable::Scrollbar::new(),
                        horizontal: iced::widget::scrollable::Scrollbar::new(),
                    },
                )))
            } else {
                Element::from(vertical(inner))
            };
            iced_test::Simulator::with_size(iced::Settings::default(), Size::new(120.0, 100.0), bar)
        };
        let send = |ui: &mut iced_test::Simulator<'_, Msg>, at: Point, event: Event| {
            ui.point_at(at);
            let _ = ui.simulate([
                Event::Mouse(mouse::Event::CursorMoved { position: at }),
                event,
            ]);
        };
        let wheel = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: -2.0 },
        });
        let scrolled = |ui: iced_test::Simulator<'_, Msg>| {
            ui.into_messages()
                .any(|msg| matches!(msg, Msg::Scroll(offset) if offset > 0.0))
        };
        for both_axes in [false, true] {
            // Over the track (x ~ 113), in the edge gap (x = 119), over content.
            for x in [113.0, 119.0, 50.0] {
                let mut ui = make(both_axes);
                send(&mut ui, Point::new(x, 40.0), wheel.clone());
                assert!(
                    scrolled(ui),
                    "the wheel did not scroll: x {x}, both {both_axes}"
                );
            }
            // A right click in the column is not the content's: no row, no scroll.
            for x in [113.0, 119.0] {
                let mut ui = make(both_axes);
                let right = |event| Event::Mouse(mouse::Event::ButtonPressed(event));
                send(&mut ui, Point::new(x, 30.0), right(mouse::Button::Right));
                send(&mut ui, Point::new(x, 30.0), right(mouse::Button::Left));
                assert!(
                    ui.into_messages().all(|msg| !matches!(msg, Msg::Row(_))),
                    "the click in the column reached a row: x {x}, both {both_axes}"
                );
            }
        }
    }

    /// A press at the edge of the VISIBLE thumb moves nothing. The vertical
    /// track of a 120 x 100 window is y 7..93, the thumb 7..31.
    #[test]
    fn pressing_at_the_edge_of_the_visible_thumb_moves_nothing() {
        for y in [8.0, 30.0] {
            let mut ui = live_list();
            click(&mut ui, Point::new(113.0, y));
            let moved: Vec<Msg> = ui
                .into_messages()
                .filter(|msg| !matches!(msg, Msg::Scroll(offset) if offset.abs() < 0.5))
                .collect();
            assert!(moved.is_empty(), "y {y}: {moved:?}");
        }
    }

    /// While the thumb is dragged, the scroll position equals the computed one:
    /// the grab point stays under the mouse (within 0.5 px of the path).
    #[test]
    fn dragging_the_visible_thumb_gives_the_computed_offset() {
        let mut ui = live_list();
        ui.point_at(Point::new(113.0, 15.0));
        let _ = ui.simulate([
            Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(113.0, 15.0),
            }),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        ]);
        // A real mouse moves its cursor together with the event.
        ui.point_at(Point::new(113.0, 45.0));
        let _ = ui.simulate([Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(113.0, 45.0),
        })]);
        let offsets: Vec<f32> = ui
            .into_messages()
            .filter_map(|msg| match msg {
                Msg::Scroll(offset) => Some(offset),
                Msg::Row(_) => None,
            })
            .collect();
        // The view of 100 less the ends of the track, a thumb of 24; the content path is 300.
        let (top, len) = (track_end(), 24.0_f32);
        let span = 100.0 - 2.0 * top;
        let grab = (15.0 - top) / len;
        let share = (45.0 - top - len * grab) / (span - len);
        let expected = share * 300.0;
        let last = *offsets.last().expect("a scroll arrived");
        // Tolerance: 0.5 px of thumb path, converted into scroll.
        assert!(
            (last - expected).abs() < 0.5 * 300.0 / (span - len),
            "{last} instead of {expected}"
        );
    }

    /// For `Beside` lists (the track takes the whole bar, the surface padding
    /// gives the side gap): at the bottom end near the panel's corner arc, the
    /// far corner of the track stays at least 2 px from the inner side of the
    /// border (the border is 1 px). Checked for a window panel and a dialog.
    #[test]
    fn a_beside_track_keeps_two_px_from_the_arc_of_its_panel() {
        use crate::parts::surface::{dialog_inset, panel_inset};
        for (radius, inset) in [
            (crate::standard::PANEL.live_r(), panel_inset()),
            (crate::standard::DIALOG.live_r(), dialog_inset()),
        ] {
            let end = track_end();
            // The arc center is `radius` from both edges; the far corner of the
            // track is `inset.x` from the side edge, `inset.y + end` from the bottom.
            let (dx, dy) = (radius - inset.x, radius - inset.y - end);
            let distance = dx.max(0.0).hypot(dy.max(0.0));
            let inner = radius - 1.0;
            assert!(
                distance <= inner - 2.0 + 1e-3,
                "radius {radius}: track corner {} px from the inner arc",
                inner - distance
            );
        }
    }

    /// Content does not show through around the track. The bar column is empty by
    /// construction (content does not enter it), so the gap to the edge is the
    /// container background: no paint over the content and no mask. Checked on a
    /// screenshot in four themes: gap, track end and corner square pixels equal
    /// the background, track pixels do not.
    #[test]
    fn the_gap_around_the_track_is_the_container_background() {
        use crate::testing::Theme as ThemeName;
        use iced::widget::{column, container, row, space};

        // Striped content: accent color, then background, bright and visible.
        fn stripes<'a>(horizontal: bool, count: usize) -> Element<'a, ()> {
            let stripe = |at: usize| {
                let lit = look::with(|look| look.materials.sel);
                let item = container(space().width(Length::Fill).height(Length::Fill))
                    .width(if horizontal {
                        Length::Fixed(40.0)
                    } else {
                        Length::Fill
                    })
                    .height(if horizontal {
                        Length::Fill
                    } else {
                        Length::Fixed(20.0)
                    })
                    .style(move |_: &Theme| container::Style {
                        background: at.is_multiple_of(2).then_some(lit.into()),
                        ..container::Style::default()
                    });
                Element::from(item)
            };
            if horizontal {
                row((0..count).map(stripe)).into()
            } else {
                column((0..count).map(stripe)).into()
            }
        }

        let size = Size::new(120.0, 100.0);
        for theme_name in [ThemeName::Dark, ThemeName::Light] {
            look::update(|choice| {
                *choice = look::Choice {
                    theme: theme_name,
                    ..look::Choice::default()
                }
            });
            let ground = look::with(|look| look.materials.base).into_rgba8();
            let px = |data: &[u8], x: u32, y: u32| {
                let at = ((y * size.width as u32 + x) * 4) as usize;
                [data[at], data[at + 1], data[at + 2], data[at + 3]]
            };
            let near = |a: [u8; 4], b: [u8; 4]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 1);
            let on_ground = |content: Element<'static, ()>| {
                let view: Element<'static, ()> = container(content)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_: &Theme| container::Style {
                        background: Some(look::with(|look| look.materials.base).into()),
                        ..container::Style::default()
                    })
                    .into();
                crate::testing::pixels(view, size, 1.0)
            };

            // Vertical bar: the RESERVE column on the right, gap and ends empty.
            let data = on_ground(
                vertical(
                    iced::widget::scrollable(stripes(false, 10))
                        .width(Length::Fill)
                        .height(Length::Fill),
                )
                .into(),
            );
            let gap_x = size.width as u32 - 1;
            for y in [1, 30, 50, 70, 98] {
                assert!(
                    near(px(&data, gap_x, y), ground),
                    "{theme_name:?} right gap, y {y}"
                );
            }
            // Track end: above its start (the `end_inset`) is background too.
            let track_x = size.width as u32 - (RESERVE as u32) + 1;
            assert!(
                near(px(&data, track_x, 1), ground),
                "{theme_name:?} top end"
            );
            // The thumb is at the top of its track; below it nothing is drawn, the track has no fill.
            let thumb_y = track_end() as u32 + 4;
            assert!(
                !near(px(&data, track_x + 4, thumb_y), ground),
                "{theme_name:?} thumb visible"
            );
            assert!(
                near(px(&data, track_x + 4, 80), ground),
                "{theme_name:?} no track"
            );

            // Both bars: corner square and gap under the horizontal one are background.
            let data = on_ground(
                both(
                    iced::widget::scrollable(stripes(false, 20))
                        .direction(iced::widget::scrollable::Direction::Both {
                            vertical: iced::widget::scrollable::Scrollbar::new(),
                            horizontal: iced::widget::scrollable::Scrollbar::new(),
                        })
                        .width(Length::Fill)
                        .height(Length::Fill),
                )
                .into(),
            );
            for (x, y) in [(119, 99), (110, 99), (119, 90), (60, 99), (10, 99)] {
                assert!(near(px(&data, x, y), ground), "{theme_name:?} ({x}, {y})");
            }
        }
        look::update(|choice| *choice = look::Choice::default());
    }

    #[test]
    fn fitting_content_has_no_bar() {
        assert!(geometry(Axis::Vertical, bounds(), Size::new(190.0, 60.0), 0.0, 0.0).is_none());
    }

    #[test]
    fn dragging_the_own_thumb_maps_to_the_same_share_of_the_iced_thumb() {
        let geo =
            geometry(Axis::Vertical, bounds(), Size::new(190.0, 1000.0), 0.0, 0.0).expect("bar");
        // Our thumb is held by the middle and dragged to the very bottom.
        let share = geo.share(Axis::Vertical, 160.0 - MIN_THUMB / 2.0, 0.5);
        assert!((share - 1.0).abs() < 1e-4);
        // iced with the mouse here, holding its thumb by the middle: same share.
        let mouse = geo.inner_mouse(share);
        let iced = (mouse - geo.start - geo.inner_len * 0.5) / (geo.span - geo.inner_len);
        assert!((iced - share).abs() < 1e-4);
        let half = geo.share(Axis::Vertical, 100.0 + 18.0 + MIN_THUMB / 2.0, 0.5);
        assert!((half - 0.5).abs() < 1e-4);
    }
}

/// Diffing against a foreign tree (iced `keyed_column` does this) must not crash
/// the bar: it builds its own state.
#[cfg(test)]
mod tree_tests {
    use super::*;
    use iced::widget::{scrollable, space};

    #[test]
    fn a_bar_diffed_against_a_stateless_tree_builds_its_own_state() {
        let bar: Element<'_, ()> = vertical(scrollable(space().height(400.0)).height(100.0)).into();
        let mut tree = Tree::new(Element::<'_, ()>::from(space()));
        bar.as_widget().diff(&mut tree);
        assert_eq!(tree.tag, tree::Tag::of::<State>());
        assert_eq!(tree.state.downcast_ref::<State>().offset, Vector::ZERO);
        assert_eq!(tree.children.len(), 1);
    }

    /// `transition-colors`: the thumb goes from its rest colour to its hover colour over 150 ms
    /// along ease-out, and is there at once with reduced motion.
    #[test]
    fn the_thumb_changes_its_colour_over_150_ms_and_at_once_with_reduced_motion() {
        use std::time::Duration;
        crate::testing::set_motion(true);
        let distance = |a: &[u8], b: &[u8]| -> u64 {
            a.iter()
                .zip(b)
                .map(|(x, y)| u64::from(x.abs_diff(*y)))
                .sum()
        };
        let view = || -> Element<'static, ()> {
            vertical(
                iced::widget::scrollable(iced::widget::space().width(Length::Fill).height(400.0))
                    .width(Length::Fill)
                    .height(100.0),
            )
            .into()
        };
        let room = Size::new(200.0, 100.0);
        // On the thumb, in the bar column at the right edge.
        let over = Point::new(room.width - RESERVE / 2.0, 10.0);
        let at = Duration::from_millis;
        let frames =
            crate::testing::mouse_frames(view(), room, over, &[at(0), at(40), at(150), at(300)]);
        assert!(distance(&frames[0], &frames[1]) == 0, "it starts at rest");
        assert!(distance(&frames[3], &frames[4]) == 0, "and stays in hover");
        let (early, end) = (
            distance(&frames[0], &frames[2]),
            distance(&frames[0], &frames[3]),
        );
        assert!(
            early > 0 && early < end,
            "on its way at 40 ms: {early} of {end}"
        );
        crate::testing::set_motion(false);
        let at_once = crate::testing::mouse_frames(view(), room, over, &[at(0)]);
        crate::testing::set_motion(true);
        assert!(
            distance(&at_once[1], &frames[3]) == 0,
            "reduced motion: at once"
        );
    }
}

/// The kit's bar on a canvas (an editor whose canvas scrolls itself: there is no
/// `scrollable`): the same colours as [`Bar`] (`look.bar`), no rail, the selection colour only
/// under the mouse. Thin over the canvas, wide at the bar and while dragged.
pub mod on_canvas {
    use iced::widget::canvas::Frame;
    use iced::{Color, Rectangle};

    use crate::scheme as look;
    use crate::style::{Case, Part, State};

    /// The band at the canvas edge where the mouse is «at the bar».
    pub const ZONE: f32 = crate::standard::scale::SPACE_3;
    /// The shortest thumb.
    pub const MIN_THUMB: f32 = super::MIN_THUMB;
    /// From the canvas edge to the thumb.
    pub const INSET: f32 = super::INSET;

    /// Thickness of the thumb while the mouse is over the canvas, and at the bar (`near`: in [`ZONE`]
    /// or dragged). It comes from the style table.
    pub fn thickness(near: bool) -> f32 {
        Case::from(Part::ScrollThumbCanvas).width(state(near))
    }

    /// The state of the thumb in the style table.
    const fn state(near: bool) -> State {
        if near { State::Hover } else { State::Rest }
    }

    /// What a bar scrolls, in the units of the content: how long all of it is, how much of it is on the
    /// screen, and from where. The one way from the content to the thumb and back, for the bar along
    /// any edge of a canvas.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Scroll {
        whole: f64,
        seen: f64,
        from: f64,
    }

    impl Scroll {
        /// `None` — all of it is on the screen, there is nothing to scroll.
        pub fn new(whole: f64, seen: f64, from: f64) -> Option<Self> {
            (whole > seen && seen > 0.0).then(|| Self {
                whole,
                seen,
                from: from.max(0.0).min(whole - seen),
            })
        }

        /// How long the content is.
        pub fn whole(&self) -> f64 {
            self.whole
        }

        /// Where the thumb begins and how long it is on a track of `length` from `start`. `None` — the
        /// track is shorter than the shortest thumb.
        ///
        /// Longer than [`MIN_THUMB`], the thumb is exactly what is on the screen, to the scale of the
        /// track; at the start and at the end of the content it always is.
        pub fn thumb(&self, start: f32, length: f32) -> Option<(f32, f32)> {
            if length < MIN_THUMB {
                return None;
            }
            let long = (length * (self.seen / self.whole) as f32)
                .max(MIN_THUMB)
                .min(length);
            let done = (self.from / (self.whole - self.seen)) as f32;
            Some((start + (length - long) * done, long))
        }

        /// How far from its beginning a press at `at` takes the thumb: where it was pressed; beside the
        /// thumb — by its middle, which then comes under the mouse.
        pub fn grab(&self, start: f32, length: f32, at: f32) -> f32 {
            let Some((from, long)) = self.thumb(start, length) else {
                return 0.0;
            };
            if (from..=from + long).contains(&at) {
                at - from
            } else {
                long / 2.0
            }
        }

        /// From where the content is seen when the mouse has led the thumb, taken at `grab`, to `at`.
        pub fn led(&self, start: f32, length: f32, grab: f32, at: f32) -> f64 {
            let Some((_, long)) = self.thumb(start, length) else {
                return self.from;
            };
            let free = length - long;
            if free <= 0.0 {
                return 0.0;
            }
            let done = ((at - grab - start) / free).clamp(0.0, 1.0);
            f64::from(done) * (self.whole - self.seen)
        }
    }

    /// Which edge of the canvas the bar lies along, and where that edge is.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Along {
        /// A vertical bar; `x` of the right edge.
        Right(f32),
        /// A horizontal bar; `y` of the bottom edge.
        Bottom(f32),
    }

    /// How the bar is seen now.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Seen {
        /// The mouse is at the bar (in [`ZONE`]).
        pub near: bool,
        /// The thumb is dragged.
        pub drag: bool,
        /// How much of it is seen, 0 to 1: a bar that fades after the wheel.
        pub shown: f32,
    }

    /// The thumb as it is drawn: `along` gives its place along the bar (its `x` and `width` on a
    /// horizontal bar, `y` and `height` on a vertical one); the thickness and the colour come from
    /// `seen`. `None` — nothing is seen.
    pub fn thumb_of(along: Rectangle, edge: Along, seen: Seen) -> Option<(Rectangle, Color)> {
        if seen.shown <= 0.0 && !seen.drag {
            return None;
        }
        let near = seen.near || seen.drag;
        let thick = thickness(near);
        let colour = look::with(|look| Case::from(Part::ScrollThumbCanvas).flat(look, state(near)));
        let shown = if seen.drag { 1.0 } else { seen.shown.min(1.0) };
        let colour = crate::motion::fade(colour, shown);
        let shape = match edge {
            Along::Right(x) => Rectangle {
                x: x - INSET - thick,
                width: thick,
                ..along
            },
            Along::Bottom(y) => Rectangle {
                y: y - INSET - thick,
                height: thick,
                ..along
            },
        };
        Some((shape, colour))
    }

    /// Paints the thumb of [`thumb_of`] with the corners of a mark.
    pub fn paint(frame: &mut Frame, along: Rectangle, edge: Along, seen: Seen) {
        if let Some((shape, colour)) = thumb_of(along, edge, seen) {
            crate::canvas::thumb(frame, shape, colour);
        }
    }
}
