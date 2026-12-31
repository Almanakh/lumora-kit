//! A marker on a scale: "here something begins or ends" — the start of a section, the end of the
//! whole or of a section, a flag on a track, an edge of a range. A tick [`TICK`] wide in the dim
//! text tone from `TICK_TOP` below the top of its strip down to its bottom, and the name [`GAP`]
//! to its right; no sign of an end — a tick with nothing after it says it already. Under the mouse
//! a soft plate of a control's hover, starting [`LEAD`] before the tick so the tick stands inside
//! it; while it is dragged (`Status::Pressed`) the tick and a plate under the name take the
//! selection colour. A marker is a place, not a sound: no light, no colour of a role. A press lands
//! within [`HIT`] of the tick or on the plate.
//!
//! On a scale whose own lines are ticks of the same tone an end that is dragged would be lost among
//! them: there it is a [`Marker::bound`] — a tick twice as wide in the text tone over the whole strip,
//! and a thin line from it down through the content.

use iced::mouse;
use iced::widget::canvas::{Frame, Path};
use iced::{Point, Rectangle, Size};

use super::Label;
use crate::measure::{self, Face, FontKind};
use crate::standard::{self, scale};
use crate::state::Status;
use crate::theme;

/// Width of the tick.
pub const TICK: f32 = scale::SPACE_0_5;
/// How far below the top of its strip the tick starts.
pub(crate) const TICK_TOP: f32 = scale::SPACE_1;
/// Width of the tick of a [`Marker::bound`].
const BOUND: f32 = scale::SPACE_1;
/// How much of the dim text tone its line through the content has: it lies over the content.
const THROUGH: f32 = 0.55;
/// From the tick to the name.
pub const GAP: f32 = scale::SPACE_2;
/// How far before the tick the hover plate starts.
pub const LEAD: f32 = scale::SPACE_1;
/// Width of the place a press lands on around the tick.
pub const HIT: f32 = scale::SPACE_3;
/// Room after the name inside the plate.
const AFTER: f32 = scale::SPACE_1_5;

/// A marker at `x` on a strip from `top`, `height` tall; see the [module](self).
#[derive(Debug, Clone, Copy)]
pub struct Marker<'a> {
    x: f32,
    top: f32,
    height: f32,
    words: &'a str,
    room: Option<f32>,
    status: Status,
    /// How far down the line of a bound goes.
    foot: Option<f32>,
}

/// The words of a marker: bold body text, as a name of a place.
fn face() -> Face {
    Face {
        size: standard::text(crate::standard::scale::TEXT_SM),
        kind: FontKind::Bold,
    }
}

impl<'a> Marker<'a> {
    /// A marker at `x` on a strip from `top`, `height` tall, named `words` (empty: a tick alone).
    pub fn new(x: f32, top: f32, height: f32, words: &'a str) -> Self {
        Self {
            x,
            top,
            height,
            words,
            room: None,
            status: Status::Rest,
            foot: None,
        }
    }

    /// The most the name may take; longer ends in "…".
    #[must_use]
    pub fn room(self, room: f32) -> Self {
        Self {
            room: Some(room),
            ..self
        }
    }

    /// The end of what is edited here, seen among the lines of the scale: a tick twice as wide, in the
    /// text tone over the whole strip, its middle where the plain tick has it, and a thin line from the
    /// strip down to `foot`.
    #[must_use]
    pub fn bound(self, foot: f32) -> Self {
        Self {
            foot: Some(foot),
            ..self
        }
    }

    /// What it shows now: `Hover` — the soft plate; `Pressed` — dragged, in the selection colour;
    /// `Rest` and `Disabled` — the tick and the name alone.
    #[must_use]
    pub fn status(self, status: Status) -> Self {
        Self { status, ..self }
    }

    /// The plate under the mouse: the tick and the name, inside the strip; a marker without a name
    /// has the square of its press, [`HIT`] wide round the tick.
    pub fn plate(&self) -> Rectangle {
        let lip = scale::SPACE_0_5;
        let height = (self.height - 2.0 * lip).max(0.0);
        let left = self.x - LEAD;
        if self.words.is_empty() {
            return Rectangle::new(
                Point::new(self.x + TICK / 2.0 - HIT / 2.0, self.top + lip),
                Size::new(HIT, height),
            );
        }
        let measured = measure::measured(self.words, face());
        let words = GAP + self.room.map_or(measured, |room| measured.min(room)) + AFTER;
        Rectangle::new(
            Point::new(left, self.top + lip),
            Size::new(self.x - left + words, height),
        )
    }

    /// The plate of a dragged marker: right of its tick, under the name.
    fn held_plate(&self) -> Option<Rectangle> {
        if self.words.is_empty() {
            return None;
        }
        let plate = self.plate();
        let left = self.x + TICK + scale::SPACE_0_5;
        Some(Rectangle::new(
            Point::new(left, plate.y),
            Size::new(plate.x + plate.width - left, plate.height),
        ))
    }

    /// A press at `at` lands on the marker: on its plate or within [`HIT`] of the tick.
    pub fn hit(&self, at: Point) -> bool {
        let strip = at.y >= self.top && at.y <= self.top + self.height;
        self.plate().contains(at) || (strip && (at.x - (self.x + TICK / 2.0)).abs() <= HIT / 2.0)
    }

    /// Draws the marker; the plate it takes (the place of its hover).
    pub fn draw(self, frame: &mut Frame) -> Rectangle {
        let plate = self.plate();
        let line = crate::chosen::chosen().line;
        let (tick, ink) = match self.status {
            Status::Rest | Status::Disabled => (theme::text_dim(), theme::text()),
            Status::Hover => {
                frame.fill(&rounded(plate), theme::control_hover());
                (theme::text_dim(), theme::text())
            }
            Status::Pressed => {
                // The tick in the selection colour, the name on a plate of it right of the tick.
                if let Some(held) = self.held_plate() {
                    frame.fill(&rounded(held), line);
                }
                (line, crate::ink::contrast_color(line))
            }
        };
        let tick_box = match self.foot {
            None => Rectangle::new(
                Point::new(self.x, self.top + TICK_TOP),
                Size::new(TICK, (self.height - TICK_TOP).max(0.0)),
            ),
            Some(_) => Rectangle::new(
                Point::new(self.x + (TICK - BOUND) / 2.0, self.top),
                Size::new(BOUND, self.height),
            ),
        };
        let tick_box = standard::snap_canvas(tick_box);
        let held = self.status == Status::Pressed;
        let tick = match self.foot {
            Some(_) if !held => theme::text(),
            _ => tick,
        };
        frame.fill_rectangle(tick_box.position(), tick_box.size(), tick);
        if let Some(foot) = self.foot {
            let top = tick_box.y + tick_box.height;
            let through = standard::snap_canvas(Rectangle::new(
                Point::new(tick_box.center_x() - scale::SPACE_PX / 2.0, top),
                Size::new(scale::SPACE_PX, (foot - top).max(0.0)),
            ));
            let ink = if held {
                line
            } else {
                crate::motion::fade(theme::text_dim(), THROUGH)
            };
            frame.fill_rectangle(through.position(), through.size(), ink);
        }
        if !self.words.is_empty() {
            let mut label = Label::new(
                self.words,
                Point::new(self.x + GAP, self.top + self.height / 2.0),
                face(),
                ink,
            );
            if let Some(room) = self.room {
                label = label.room(room);
            }
            label.draw(frame);
        }
        plate
    }
}

/// The cursor over a marker: the hand ↔ under the mouse and while dragged, none elsewhere.
pub fn cursor(over: bool, status: Status) -> mouse::Interaction {
    if over || status == Status::Pressed {
        mouse::Interaction::ResizingHorizontally
    } else {
        mouse::Interaction::None
    }
}

fn rounded(plate: Rectangle) -> Path {
    Path::rounded_rectangle(
        plate.position(),
        plate.size(),
        standard::Radius::Control.live().into(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A press within half of [`HIT`] of the tick lands on it, one further does not; the plate
    /// takes presses too.
    #[test]
    fn a_press_near_the_tick_or_on_the_plate_lands() {
        let marker = Marker::new(100.0, 0.0, 24.0, "Verse");
        assert!(marker.hit(Point::new(100.0 + TICK / 2.0 + HIT / 2.0 - 0.5, 20.0)));
        assert!(marker.hit(Point::new(100.0 - HIT / 2.0 + 1.5, 20.0)));
        assert!(!marker.hit(Point::new(100.0 - HIT, 20.0)));
        assert!(marker.hit(Point::new(110.0, 12.0)), "on the name");
        let end = Marker::new(100.0, 0.0, 24.0, "");
        assert!(
            !end.hit(Point::new(120.0, 12.0)),
            "a marker without a name is only its tick"
        );
    }

    /// The plate holds the name, cut to its room; the cursor is ↔ over it and while held.
    #[test]
    fn the_plate_holds_the_name_and_the_cursor_is_a_hand() {
        let long = Marker::new(0.0, 0.0, 24.0, "A long name of a part").room(40.0);
        assert!(long.plate().width <= LEAD + GAP + 40.0 + AFTER + 0.01);
        assert!(
            long.plate().x <= -LEAD + 0.01,
            "the tick stands inside the plate"
        );
        assert_eq!(
            cursor(true, Status::Rest),
            mouse::Interaction::ResizingHorizontally
        );
        assert_eq!(
            cursor(false, Status::Pressed),
            mouse::Interaction::ResizingHorizontally
        );
        assert_eq!(cursor(false, Status::Rest), mouse::Interaction::None);
    }
}
