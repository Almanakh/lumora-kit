//! A scroll bar that opens into a map, for the upper edge of a canvas whose content is long: the
//! minimap of a code editor laid on its side.
//!
//! At rest it is a thin thumb in a strip of its own, [`REST`] high. The mouse that stays on the strip for
//! [`WAIT`] opens it to [`OPEN`]: a small picture of the whole content with a frame round what is on the
//! screen. The thumb becomes that frame: it stands on the same place of the same scale, so a press
//! before the map is open and one after it lead to the same place ([`Scroll`]).
//!
//! - **What stands under the strip goes down with its edge** ([`Door::height`]) and covers the top of the
//!   content for that time; the content itself does not move. The application moves its ruler, and
//!   tells the door that the mouse on the moved ruler is still [`Mouse::Near`]: what a hand reaches for
//!   does not run away from it.
//! - **A hand that only passes by opens nothing**: the way over the strip to what is above it or below takes
//!   it less than [`WAIT`]. The thumb answers at once, it gets thicker.
//! - **A press does not wait**: the thumb is taken as it is, and the map opens under the hand.
//!
//! The picture is the application's: [`Map`] puts a piece of the content on its place, and the colour of
//! each comes with it. Whoever draws the canvas asks for frames by [`Door::wakes`].

use std::time::{Duration, Instant};

use iced::widget::canvas::{Frame, Path, Stroke};
use iced::window::RedrawRequest;
use iced::{Color, Point, Rectangle, Size};

use crate::motion;
use crate::parts::scrollbar::on_canvas::{Along, INSET, Scroll, Seen, thickness, thumb_of};
use crate::slide::Slide;
use crate::standard::{self, scale};
use crate::theme;

/// Height of the strip at rest.
pub const REST: f32 = scale::SPACE_3;
/// Height of the open map.
pub const OPEN: f32 = scale::SPACE_7;
/// How long the mouse stays on the strip before the map opens. A hand on its way over the strip leaves it in
/// 30 to 70 ms, a slow one in 130.
pub const WAIT: Duration = scale::DURATION_150;

/// The way told to the edge of the map: longer than it is, or it would be there in three frames.
const WAY: f32 = scale::SPACE_10;
/// From the edges of the map to the picture.
const PAD: f32 = scale::SPACE_1;
/// The thinnest and the thickest piece of the picture.
const THIN: f32 = 1.5;
const THICK: f32 = scale::SPACE_0_5 + scale::SPACE_PX;
/// How much of the ground lies over what is not on the screen.
const VEIL: f32 = 0.45;
/// The line of the frame, and how much of its colour is inside it.
const LINE: f32 = 1.5;
const INSIDE: f32 = 0.16;

/// Where the mouse is, for the bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Mouse {
    /// Anywhere else, or busy with something else: the map shuts.
    Away,
    /// Over the open map or what it has moved down: an open map stays, a shut one does not open.
    Near,
    /// On the strip as it is at rest: the map opens if the mouse stays.
    On,
    /// The thumb is held.
    Held,
}

/// Whether the map is open, and how far its edge has come. Lives with the canvas.
#[derive(Debug, Clone, Copy)]
pub struct Door {
    edge: Slide,
    /// Since when the mouse is on the strip of a shut map.
    since: Option<Instant>,
}

impl Default for Door {
    fn default() -> Self {
        Self::still(false)
    }
}

impl Door {
    /// A map at rest, `open` or shut: catalogues, reference frames.
    pub fn still(open: bool) -> Self {
        Self {
            edge: Slide::still(open),
            since: None,
        }
    }

    /// The mouse has moved, pressed or let go: it is now at `mouse`.
    pub fn mouse(&mut self, mouse: Mouse) {
        match mouse {
            Mouse::On if !self.edge.open() => {
                self.since.get_or_insert_with(motion::now);
            }
            Mouse::On | Mouse::Near => self.since = None,
            Mouse::Held => self.go(true),
            Mouse::Away => self.go(false),
        }
    }

    /// A frame of the window begins: a mouse that has stayed long enough opens the map.
    pub fn frame(&mut self) {
        if (self.since).is_some_and(|since| motion::since(since) >= standard::duration(WAIT)) {
            self.go(true);
        }
    }

    fn go(&mut self, open: bool) {
        self.since = None;
        self.edge.go(open, standard::MOTION_SASH, WAY);
    }

    /// When the canvas has to be drawn again though nothing happens to it; `None` — not until then.
    #[must_use]
    pub fn wakes(&self) -> Option<RedrawRequest> {
        if self.edge.moving() {
            return Some(RedrawRequest::NextFrame);
        }
        (self.since).map(|since| RedrawRequest::At(since + standard::duration(WAIT)))
    }

    /// Whether the map is open or on its way there.
    #[must_use]
    pub fn open(&self) -> bool {
        self.edge.open()
    }

    /// Whether anything of the map is seen.
    #[must_use]
    pub fn seen(&self) -> bool {
        self.edge.seen()
    }

    /// The height of the strip now, from [`REST`] to [`OPEN`].
    #[must_use]
    pub fn height(&self) -> f32 {
        self.edge.between(REST, OPEN)
    }

    /// How far it has opened, 0 to 1.
    fn share(&self) -> f32 {
        self.edge.share()
    }
}

/// The picture on the map: the content from its start to its end over the width of the strip, in `rows` from
/// the top down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Map {
    place: Rectangle,
    whole: f64,
    rows: f32,
}

impl Map {
    /// On `strip` as high as it is now: the map comes from under its upper edge, so on the way its lower
    /// part is seen. The canvas cuts it by the strip.
    pub fn new(strip: Rectangle, whole: f64, rows: f32) -> Self {
        Self {
            place: Rectangle {
                y: strip.y + strip.height - OPEN,
                height: OPEN,
                ..strip
            },
            whole: whole.max(f64::MIN_POSITIVE),
            rows: rows.max(1.0),
        }
    }

    /// Where the place `at` of the content is.
    pub fn x(&self, at: f64) -> f32 {
        self.place.x + (at / self.whole * f64::from(self.place.width)) as f32
    }

    /// The whole height of the map at `from` to `to`: a ground of its own for a part of the content.
    pub fn span(&self, from: f64, to: f64) -> Rectangle {
        let (left, right) = (self.x(from), self.x(to));
        Rectangle {
            x: left,
            width: (right - left).max(0.0),
            ..self.place
        }
    }

    /// Draws a piece of the content from `from` to `to` in `row`.
    pub fn mark(&self, frame: &mut Frame, (from, to): (f64, f64), row: f32, ink: Color) {
        let shape = self.piece((from, to), row);
        frame.fill_rectangle(shape.position(), shape.size(), ink);
    }

    /// The box of a piece, for a canvas that lays it down as a stamp: never so thin or short that it is lost,
    /// and a gap after it, so that pieces one after another are not one line.
    pub fn piece(&self, (from, to): (f64, f64), row: f32) -> Rectangle {
        let step = (self.place.height - 2.0 * PAD) / self.rows;
        let high = step.clamp(THIN, THICK);
        let middle = self.place.y + PAD + step * (row + 0.5);
        let (left, right) = (self.x(from), self.x(to));
        let shape = standard::snap_canvas(Rectangle::new(
            Point::new(left, middle - high / 2.0),
            Size::new((right - left - scale::SPACE_PX).max(THIN), high),
        ));
        // The snap moves each edge by itself: two pieces of one height stay so.
        Rectangle {
            height: standard::snap(high).max(standard::hair()),
            ..shape
        }
    }
}

/// The thumb of `scroll` on `strip`, as high as `door` says: at rest a thin one in the middle of the strip,
/// thicker with the mouse on it (`near`); on the open map a frame round what is on the screen, and the
/// rest of the picture under a veil of the ground. Goes over the picture.
pub fn paint(frame: &mut Frame, strip: Rectangle, scroll: &Scroll, door: &Door, near: bool) {
    let Some((at, long)) = scroll.thumb(strip.x, strip.width) else {
        return;
    };
    let share = door.share();
    let seen = Rectangle {
        x: at,
        width: long,
        ..strip
    };
    let state = Seen {
        near: near || door.open(),
        drag: false,
        shown: 1.0,
    };
    let edge = Along::Bottom(strip.center_y() + thickness(state.near) / 2.0 + INSET);
    let Some((bar, ink)) = thumb_of(seen, edge, state) else {
        return;
    };
    if share <= 0.0 {
        super::thumb(frame, bar, ink);
        return;
    }
    let veil = motion::fade(theme::panel(), VEIL * share);
    let right = strip.x + strip.width;
    for (from, to) in [(strip.x, at), (at + long, right)] {
        if to > from {
            frame.fill_rectangle(
                Point::new(from, strip.y),
                Size::new(to - from, strip.height),
                veil,
            );
        }
    }
    // The bar grows into the frame: its box to that of the strip, its colour to the line.
    let line = standard::snap(LINE).max(standard::hair());
    let whole = Rectangle {
        y: strip.y + scale::SPACE_PX,
        height: strip.height - 2.0 * scale::SPACE_PX,
        ..seen
    };
    let between = |from: f32, to: f32| from + (to - from) * share;
    let shape = standard::snap_canvas(Rectangle {
        y: between(bar.y, whole.y),
        height: between(bar.height, whole.height),
        ..seen
    });
    let radius = standard::Radius::Mark.live();
    let inside = Path::rounded_rectangle(shape.position(), shape.size(), radius.into());
    frame.fill(&inside, motion::fade(ink, between(1.0, INSIDE)));
    let shape = shape.shrink(line / 2.0);
    let round = Path::rounded_rectangle(
        shape.position(),
        shape.size(),
        (radius - line / 2.0).max(0.0).into(),
    );
    let stroke = Stroke::default()
        .with_color(ink.scale_alpha(share.max(ink.a) / ink.a.max(f32::EPSILON)))
        .with_width(line);
    frame.stroke(&round, stroke);
}

#[cfg(test)]
mod tests {
    use super::*;

    const STRIP: Rectangle = Rectangle {
        x: 48.0,
        y: 0.0,
        width: 400.0,
        height: REST,
    };

    fn scroll(from: f64) -> Scroll {
        Scroll::new(1000.0, 250.0, from).expect("more than is on the screen")
    }

    /// The thumb and the frame stand on the scale of the picture: what is on the screen begins and
    /// ends in the picture where the frame does.
    #[test]
    fn the_frame_is_what_is_on_the_screen() {
        let map = Map::new(STRIP, 1000.0, 1.0);
        for from in [0.0, 333.0, 750.0] {
            let (at, long) = scroll(from).thumb(STRIP.x, STRIP.width).expect("a thumb");
            assert!((at - map.x(from)).abs() < 0.01, "{from}: {at}");
            assert!((at + long - map.x(from + 250.0)).abs() < 0.01, "{from}");
        }
    }

    /// The thumb goes to both ends of the content and no further, and by where it was taken: a press on
    /// it moves nothing, a press beside it brings its middle there.
    #[test]
    fn the_thumb_reaches_both_ends() {
        let (start, long) = (STRIP.x, STRIP.width);
        let bar = scroll(300.0);
        let grab = bar.grab(start, long, 200.0);
        assert!((bar.led(start, long, grab, 200.0) - 300.0).abs() < 0.01);
        assert_eq!(bar.led(start, long, grab, -500.0), 0.0);
        assert_eq!(bar.led(start, long, grab, 5000.0), 750.0);
        let aside = bar.grab(start, long, 360.0);
        let there = bar.led(start, long, aside, 360.0) + 125.0;
        assert!((there - (360.0 - f64::from(start)) * 2.5).abs() < 0.01);
        assert_eq!(Scroll::new(250.0, 250.0, 0.0), None, "all on the screen");
    }

    /// A long content has a thumb that can be taken, and what is on the screen lies inside it.
    #[test]
    fn a_short_thumb_holds_what_is_on_the_screen() {
        let whole = 100_000.0;
        let map = Map::new(STRIP, whole, 1.0);
        for from in [0.0, 30_000.0, 99_750.0] {
            let bar = Scroll::new(whole, 250.0, from).expect("a bar");
            let (at, long) = bar.thumb(STRIP.x, STRIP.width).expect("a thumb");
            assert_eq!(long, crate::parts::scrollbar::MIN_THUMB);
            assert!(at <= map.x(from) + 0.01 && at + long + 0.01 >= map.x(from + 250.0));
        }
    }

    /// The map opens under a mouse that stays, not under one that passes by; it stays open over what it
    /// moved down, and shuts when the mouse goes away.
    #[test]
    fn the_map_opens_for_a_mouse_that_stays() {
        motion::freeze_now();
        let mut door = Door::default();
        door.mouse(Mouse::On);
        assert!(matches!(door.wakes(), Some(RedrawRequest::At(_))));
        motion::advance(WAIT / 2);
        door.frame();
        assert!(!door.open(), "not at once");
        door.mouse(Mouse::Away);
        motion::advance(WAIT);
        door.frame();
        assert!(!door.seen(), "it only passed by");
        assert_eq!(door.wakes(), None);

        door.mouse(Mouse::On);
        motion::advance(WAIT / 2);
        // It moves along the strip: the time goes on from where it came.
        door.mouse(Mouse::On);
        motion::advance(WAIT / 2);
        door.frame();
        assert!(door.open());
        assert_eq!(door.wakes(), Some(RedrawRequest::NextFrame));
        motion::advance(Duration::from_secs(1));
        assert_eq!((door.height(), door.wakes()), (OPEN, None));
        door.mouse(Mouse::Near);
        door.frame();
        assert!(door.open(), "the ruler under it is reached for");
        door.mouse(Mouse::Away);
        assert!(!door.open());
        motion::advance(Duration::from_secs(1));
        assert_eq!((door.height(), door.seen()), (REST, false));
        door.mouse(Mouse::Near);
        motion::advance(WAIT * 2);
        door.frame();
        assert!(!door.open(), "the ruler at its own place opens nothing");
    }

    /// A press does not wait, and the map goes with the hand.
    #[test]
    fn a_press_opens_the_map_at_once() {
        motion::freeze_now();
        let mut door = Door::default();
        door.mouse(Mouse::On);
        door.mouse(Mouse::Held);
        assert!(door.open());
        motion::advance(Duration::from_millis(16));
        assert!(door.height() > REST && door.height() < OPEN, "on its way");
    }

    /// Pieces of the picture keep off its edges, the first row over the last, and none is lost.
    #[test]
    fn the_picture_keeps_off_the_edges() {
        let strip = Rectangle {
            height: OPEN,
            ..STRIP
        };
        let _canvas = super::super::begin(strip);
        for rows in [1.0, 12.0, 60.0] {
            let map = Map::new(strip, 1000.0, rows);
            let first = map.piece((0.0, 0.5), 0.0);
            let last = map.piece((900.0, 1000.0), rows - 1.0);
            assert!(first.y >= PAD - 1.0, "{rows}: {first:?}");
            assert!(last.y + last.height <= OPEN - PAD + 1.0, "{rows}: {last:?}");
            assert!(first.width >= 1.0 && first.height >= 1.0);
            assert!(first.y <= last.y);
            assert_eq!(first.height, last.height, "{rows}");
        }
    }
}
