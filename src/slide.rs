//! The panels of a window come and go: the edge of a panel travels ([`Slide`]), the panel itself goes
//! with it as a ready picture ([`slot`]).
//!
//! It is the sash's member of the opening family ([`crate::unfold`]), with no queue inside — a panel of
//! a window is one thing, not a list.
//!
//! - **It speeds up and then brakes evenly, and stands.** A spring creeps to its end for a third of its
//!   time, by a pixel and by none in turn; under one even brake every step of the edge is no longer than
//!   the one before it, in whole pixels of the screen too.
//! - **A turn midway goes from where the edge is**, with the speed it has.
//! - **It moves for the hand** ([`Slide::follow`]). What a command from outside, a narrow window or the
//!   start of the program changes is there at once, and so is everything with reduced motion.
//! - **The panel is laid out once**, as wide as it will stand: no line of it is wrapped anew on the
//!   way.
//! - **The last frame changes nothing.** The strip of the shut panel lies under the panel at the edge of
//!   its place and goes with it; the panel goes a little further, wholly past the edge of the window, and
//!   uncovers the strip on the way.
//! - What leaves takes no mouse; what comes takes it from the first frame, where it is seen.
//!
//! The one who draws the window asks for frames while [`Slide::moving`].

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{Operation, Tree, Widget};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::{Element, Event, Length, Point, Rectangle, Size, Theme, Vector, mouse, window};
use std::time::Instant;

use crate::motion;
use crate::parts::sash::GAP;
use crate::standard::{self, Pace, scale};
use crate::unfold;

/// The longest way that is told to an edge, points. A longer one takes the same time: a panel of a
/// window is not to be waited for, and the longer the way, the longer every step.
const WAY: f32 = 200.0;

/// The brake of an edge, points/s², is the square of the stiffness of its [`Pace`] times this: over
/// [`WAY`] it then takes about as long as the spring of that stiffness takes for nine tenths of its way.
///
/// At [`standard::MOTION_SASH`] a brake is stronger than 14 400 points/s²: at 120 frames a second it
/// takes more than a pixel off every next step, so the steps, rounded to whole pixels, never grow.
const REACH: f32 = 20.0;

/// An edge speeds up this many times as hard as it brakes: it answers the hand in its first frames.
const START: f32 = 3.0;

/// How far past the edge of the window a shut panel stands: its shadow is out of sight too. Any nearer and
/// the shadow goes out at once in the last frame, along the whole edge.
const PAST: f32 = scale::SPACE_3;

/// Light and shadow of a panel on its way may go so far past its box.
const SPILL: f32 = scale::SPACE_10;

/// Whether a panel is open, and how far its edge has come. Lives with the application's flag of the
/// panel and follows it.
#[derive(Debug, Clone, Copy)]
pub struct Slide {
    open: bool,
    edge: Run,
}

/// A run to an end: evenly faster, then evenly slower, and there it stands. Given another end midway it
/// keeps its place and its speed.
#[derive(Debug, Clone, Copy)]
struct Run {
    /// The share of the way at the start and its speed, 1/s.
    from: (f32, f32),
    to: f32,
    at: Instant,
    /// How it goes faster and slower, 1/s²: toward the end and away from it.
    rate: (f32, f32),
    /// How long it goes faster and how long slower, seconds.
    time: (f32, f32),
}

impl Run {
    fn still(value: f32) -> Self {
        Self {
            from: (value, 0.0),
            to: value,
            at: motion::flow(),
            rate: (0.0, 0.0),
            time: (0.0, 0.0),
        }
    }

    /// Where it is now and how fast it goes.
    fn state(&self) -> (f32, f32) {
        let gone = motion::flowed(self.at).as_secs_f32();
        let (faster, slower) = self.time;
        if gone >= faster + slower {
            return (self.to, 0.0);
        }
        let ((x, v), (up, down)) = (self.from, self.rate);
        if gone < faster {
            return (x + (v + up * gone / 2.0) * gone, v + up * gone);
        }
        // From the end back: it comes there exactly.
        let left = faster + slower - gone;
        (self.to + down * left * left / 2.0, -down * left)
    }

    fn resting(&self) -> bool {
        motion::flowed(self.at).as_secs_f32() >= self.time.0 + self.time.1
    }

    /// From here on to `to`, with a brake of `brake`, 1/s².
    fn turn(&mut self, to: f32, brake: f32) {
        let (x, v) = self.state();
        let side = if to < x { -1.0 } else { 1.0 };
        // Along the way to the end: what is left of it and the speed, less than none when it goes the
        // other way still.
        let (left, speed) = ((to - x).abs(), v * side);
        let start = brake * START;
        let (faster, slower, brake) = if speed > 0.0 && speed * speed / (2.0 * brake) >= left {
            // Too fast to stop there with this brake: with the one that does.
            let slower = 2.0 * left / speed;
            (0.0, slower, speed / slower.max(f32::EPSILON))
        } else {
            let top = (2.0 * left + speed * speed / start) / (1.0 / start + 1.0 / brake);
            let top = top.sqrt();
            ((top - speed) / start, top / brake, brake)
        };
        *self = Self {
            from: (x, v),
            to,
            at: motion::flow(),
            rate: (start * side, -brake * side),
            time: (faster, slower),
        };
    }
}

impl Slide {
    /// A panel at rest.
    #[must_use]
    pub fn still(open: bool) -> Self {
        Self {
            open,
            edge: Run::still(Self::end(open)),
        }
    }

    const fn end(open: bool) -> f32 {
        if open { 1.0 } else { 0.0 }
    }

    /// The panel is to be `open`: a hand has just done it — the edge travels there at `pace`;
    /// otherwise it is there at once. Nothing happens when it is already so or on its way there.
    pub fn follow(&mut self, open: bool, pace: Pace) {
        self.follow_over(open, pace, WAY);
    }

    /// [`Slide::follow`] of something small, whose edge goes `way` points: it takes less time for it, and
    /// does not creep.
    pub fn follow_over(&mut self, open: bool, pace: Pace, way: f32) {
        if self.open != open && !unfold::by_hand() {
            *self = Self::still(open);
            return;
        }
        self.go(open, pace, way);
    }

    /// The same for what answers the mouse alone, with nothing pressed.
    pub(crate) fn go(&mut self, open: bool, pace: Pace, way: f32) {
        if self.open == open {
            return;
        }
        if !motion::enabled() {
            *self = Self::still(open);
            return;
        }
        let pace = pace.live();
        let stiff = if open { pace.open } else { pace.shut };
        self.open = open;
        self.edge
            .turn(Self::end(open), stiff * stiff * REACH / way.clamp(1.0, WAY));
    }

    /// This edge, if it knows that the panel is `open`; what was opened or shut past [`Self::follow`] is
    /// there at once.
    #[must_use]
    pub fn told(self, open: bool) -> Self {
        if self.open == open {
            self
        } else {
            Self::still(open)
        }
    }

    /// Whether it is open or on its way there.
    #[must_use]
    pub const fn open(&self) -> bool {
        self.open
    }

    /// How far the edge has come: 0 — shut, 1 — open.
    #[must_use]
    pub fn share(&self) -> f32 {
        if motion::enabled() {
            self.edge.state().0.clamp(0.0, 1.0)
        } else {
            Self::end(self.open)
        }
    }

    /// Whether the edge is on its way: the window needs frames.
    #[must_use]
    pub fn moving(&self) -> bool {
        motion::enabled() && !self.edge.resting()
    }

    /// Whether anything of the panel is seen.
    #[must_use]
    pub fn seen(&self) -> bool {
        self.open || self.moving()
    }

    /// Where between `shut` and `open` a length stands now; while it moves, whole pixels of the screen
    /// from its end: words that travel by parts of a pixel shimmer.
    #[must_use]
    pub fn between(&self, shut: f32, open: f32) -> f32 {
        let end = if self.open { open } else { shut };
        let at = shut + (open - shut) * self.share();
        if self.moving() {
            end + standard::snap(at - end)
        } else {
            at
        }
    }
}

/// The edge of the window a panel stands at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// The panel comes from the left.
    Left,
    /// The panel comes from the right.
    Right,
    /// A row that comes from under what is above it: its place is as wide as it is given, and as high
    /// as the row is now.
    Top,
}

impl Origin {
    /// The side of `size` along which the panel travels.
    const fn along(self, size: Size) -> f32 {
        match self {
            Self::Left | Self::Right => size.width,
            Self::Top => size.height,
        }
    }
}

/// The place of a panel at the edge `edge` of a window, as wide as the panel is now: from the strip
/// `shut`, which stands there while it is shut, to the whole `panel`. Between the edge of the window
/// and the place there is the gap of the panels. Each is built only while it is seen.
pub fn slot<'a, M: 'a>(
    edge: Origin,
    slide: Slide,
    shut: impl FnOnce() -> Element<'a, M>,
    panel: impl FnOnce() -> Element<'a, M>,
) -> Element<'a, M> {
    let nothing = || iced::widget::space().into();
    Element::new(Slot {
        edge,
        slide,
        strip: true,
        children: [
            if slide.open && !slide.moving() {
                nothing()
            } else {
                shut()
            },
            if slide.seen() { panel() } else { nothing() },
        ],
    })
}

/// A panel that comes over the window from its edge `edge` and moves nothing in it: its place is as
/// wide as the panel all the way. For a window too narrow to give a panel room of its own.
pub fn over<'a, M: 'a>(
    edge: Origin,
    slide: Slide,
    panel: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    Element::new(Slot {
        edge,
        slide,
        strip: false,
        children: [iced::widget::space().into(), panel.into()],
    })
}

struct Slot<'a, M> {
    edge: Origin,
    slide: Slide,
    /// The place narrows to the strip of the shut panel.
    strip: bool,
    /// The strip and the panel.
    children: [Element<'a, M>; 2],
}

impl<M> Slot<'_, M> {
    /// Which of the two hears the mouse and is there for the others: what leaves is only a picture.
    fn there(&self) -> usize {
        usize::from(self.slide.open)
    }
}

impl<M> Widget<M, Theme, iced::Renderer> for Slot<'_, M> {
    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn size(&self) -> Size<Length> {
        match self.edge {
            Origin::Left | Origin::Right => Size::new(Length::Shrink, Length::Fill),
            Origin::Top => Size::new(Length::Fill, Length::Shrink),
        }
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let across = limits.max();
        let own = layout::Limits::new(
            Size::ZERO,
            match self.edge {
                Origin::Left | Origin::Right => Size::new(f32::INFINITY, across.height),
                Origin::Top => Size::new(across.width, f32::INFINITY),
            },
        );
        let [strip, panel] = &mut self.children;
        let strip = strip
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &own);
        let panel = panel
            .as_widget_mut()
            .layout(&mut tree.children[1], renderer, &own);
        let (narrow, wide) = (self.edge.along(strip.size()), self.edge.along(panel.size()));
        let width = if !self.strip || !self.slide.moving() && self.slide.open {
            wide
        } else {
            self.slide.between(narrow, wide)
        };
        // Shut, the panel is wholly past the edge of the window, and so it uncovers the strip as it goes:
        // by so much, counted from the edge of the place, or the seam of the two would tremble. A row has
        // nothing under it, and its edge is the edge of the place. A panel that comes over the window and
        // moves nothing goes past its edge too.
        let away = if !self.strip {
            self.slide.between(wide + PAST, 0.0)
        } else if narrow > 0.0 {
            wide - width + self.slide.between(narrow + PAST, 0.0)
        } else {
            wide - width
        };
        // The strip goes with the edge of the place: what is beside the place is always a gap away.
        let under = width - narrow;
        let (size, strip_at, panel_at) = match self.edge {
            Origin::Left => (
                Size::new(width, across.height),
                Point::new(under, 0.0),
                Point::new(-away, 0.0),
            ),
            Origin::Right => (
                Size::new(width, across.height),
                Point::ORIGIN,
                Point::new(width - wide + away, 0.0),
            ),
            Origin::Top => (
                Size::new(across.width, width),
                Point::ORIGIN,
                Point::new(0.0, -away),
            ),
        };
        layout::Node::with_children(size, vec![strip.move_to(strip_at), panel.move_to(panel_at)])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let at = self.there();
        operation.traverse(&mut |operation| {
            if let Some(place) = layout.children().nth(at) {
                self.children[at].as_widget_mut().operate(
                    &mut tree.children[at],
                    place,
                    renderer,
                    operation,
                );
            }
        });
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
        let there = self.there();
        // What leaves still needs its frames, and nothing else.
        let frame = matches!(event, Event::Window(window::Event::RedrawRequested(_)));
        for (at, place) in layout.children().enumerate() {
            let cursor = if at == there {
                cursor
            } else if frame {
                mouse::Cursor::Unavailable
            } else {
                continue;
            };
            self.children[at].as_widget_mut().update(
                &mut tree.children[at],
                event,
                place,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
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
        let at = self.there();
        layout
            .children()
            .nth(at)
            .map_or_else(mouse::Interaction::default, |place| {
                self.children[at].as_widget().mouse_interaction(
                    &tree.children[at],
                    place,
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
        let there = self.there();
        let moving = self.slide.moving();
        let paint = |at: usize, renderer: &mut iced::Renderer| {
            let cursor = if at == there {
                cursor
            } else {
                mouse::Cursor::Unavailable
            };
            if let Some(place) = layout.children().nth(at) {
                self.children[at].as_widget().draw(
                    &tree.children[at],
                    renderer,
                    theme,
                    style,
                    place,
                    cursor,
                    viewport,
                );
            }
        };
        if !moving {
            paint(there, renderer);
            return;
        }
        let b = layout.bounds();
        // Layers of their own: the words of the strip would lie over the panel that covers it, and
        // neither sticks out of the window's edge. Up and down they stand as at rest, shadow and all.
        let within = |renderer: &mut iced::Renderer, at, left: f32, right: f32, high: f32| {
            let clip = Rectangle::new(
                Point::new(left, b.y - high),
                Size::new(right - left, b.height + 2.0 * high),
            );
            if let Some(clip) = clip.intersection(viewport) {
                renderer.with_layer(clip, |renderer| paint(at, renderer));
            }
        };
        let (left, right) = (b.x, b.x + b.width);
        // The strip is seen, and lights and shades what is around it, by as much as the panel has
        // uncovered: two shadows at one edge would become one in the last frame.
        let panel = layout.children().nth(1).map_or(b, |place| place.bounds());
        match self.edge {
            Origin::Left => {
                let edge = panel.x + panel.width;
                let open = (right - edge).clamp(0.0, SPILL);
                within(renderer, 0, edge - open, right + open, SPILL);
                within(renderer, 1, left - GAP, right + SPILL, SPILL);
            }
            Origin::Right => {
                let open = (panel.x - left).clamp(0.0, SPILL);
                within(renderer, 0, left - open, panel.x + open, SPILL);
                within(renderer, 1, left - SPILL, right + GAP, SPILL);
            }
            // A row has neighbours over it and under it, and nothing of it lies on them.
            Origin::Top => {
                paint(0, renderer);
                within(renderer, 1, left, right, 0.0);
            }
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
        let at = self.there();
        let place = layout.children().nth(at)?;
        self.children[at].as_widget_mut().overlay(
            &mut tree.children[at],
            place,
            renderer,
            viewport,
            translation,
        )
    }
}

/// `content` laid out `height` high whatever height it is given: the rest of it is cut at the lower
/// edge. What a panel that grows from the bottom of a window holds: it is laid out once, for the
/// height the panel comes to.
pub fn held<'a, M: 'a>(content: impl Into<Element<'a, M>>, height: f32) -> Element<'a, M> {
    Element::new(Held {
        content: content.into(),
        whole: Size::new(0.0, height),
        leaves: false,
    })
}

/// [`held`], for what goes away: a picture, it takes no mouse and no keys.
pub fn leaving<'a, M: 'a>(content: impl Into<Element<'a, M>>, height: f32) -> Element<'a, M> {
    Element::new(Held {
        content: content.into(),
        whole: Size::new(0.0, height),
        leaves: true,
    })
}

/// `content` laid out `width` wide whatever width it is given: the rest of it is cut at the right
/// edge. For a plate that stands still and is uncovered from the left to the right.
pub fn held_across<'a, M: 'a>(content: impl Into<Element<'a, M>>, width: f32) -> Element<'a, M> {
    Element::new(Held {
        content: content.into(),
        whole: Size::new(width, 0.0),
        leaves: false,
    })
}

struct Held<'a, M> {
    content: Element<'a, M>,
    /// It is laid out not smaller than this.
    whole: Size,
    /// It goes away and is only a picture.
    leaves: bool,
}

impl<M> Held<'_, M> {
    /// The rest of the content is cut: the mouse there is over something else. Anywhere else the content
    /// knows where the mouse is: what is dragged in it follows the mouse past its edge.
    fn heard(&self, cursor: mouse::Cursor, seen: Rectangle, whole: Layout<'_>) -> mouse::Cursor {
        if self.leaves || cursor.is_over(whole.bounds()) && !cursor.is_over(seen) {
            mouse::Cursor::Unavailable
        } else {
            cursor
        }
    }

    fn whole(layout: Layout<'_>) -> Option<Layout<'_>> {
        layout.children().next()
    }
}

impl<M> Widget<M, Theme, iced::Renderer> for Held<'_, M> {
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
        let room = limits.max();
        let whole = Size::new(
            self.whole.width.max(room.width),
            self.whole.height.max(room.height),
        );
        let content = self.content.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, whole),
        );
        layout::Node::with_children(room, vec![content])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.leaves {
            return;
        }
        if let Some(whole) = Self::whole(layout) {
            self.content
                .as_widget_mut()
                .operate(&mut tree.children[0], whole, renderer, operation);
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
        // What leaves still needs its frames, and nothing else.
        let frame = matches!(event, Event::Window(window::Event::RedrawRequested(_)));
        if self.leaves && !frame {
            return;
        }
        if let Some(whole) = Self::whole(layout) {
            let cursor = self.heard(cursor, layout.bounds(), whole);
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                whole,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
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
        Self::whole(layout).map_or_else(mouse::Interaction::default, |whole| {
            self.content.as_widget().mouse_interaction(
                &tree.children[0],
                whole,
                self.heard(cursor, layout.bounds(), whole),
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
        let Some(whole) = Self::whole(layout) else {
            return;
        };
        let bounds = layout.bounds();
        let paint = |renderer: &mut iced::Renderer, viewport: &Rectangle| {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                whole,
                self.heard(cursor, bounds, whole),
                viewport,
            );
        };
        let (all, seen) = (whole.bounds().size(), bounds.size());
        if all.width <= seen.width && all.height <= seen.height {
            paint(renderer, viewport);
        } else if let Some(clip) = bounds.intersection(viewport) {
            renderer.with_layer(clip, |renderer| paint(renderer, &clip));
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
        if self.leaves {
            return None;
        }
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            Self::whole(layout)?,
            renderer,
            viewport,
            translation,
        )
    }
}

#[cfg(test)]
mod tests;
