//! A fader as small as a knob: an upright track with the value filled from below and a short bar at
//! its end, in the square of the knob it stands beside (46 x 46, 34 x 34 in a dense row).
//!
//! It is a knob with another face: the hand drags it up and down from where it took it (it does not
//! jump to the press: 34 px are too coarse for a value), the wheel, the fine step, the double click
//! and Esc are the [`Knob`]'s own. The whole square takes the mouse. The colour of the value is the
//! arc's, with the arc's light under it; the thickness of the track and the bar are the rows
//! `fader-track` and `fader-thumb` of the style table.
//!
//! A value that is not known yet is a bare track: no fill, no bar, and the hand does not take it.

use iced::advanced::Renderer as _;
use iced::advanced::renderer::Quad;
use iced::{Border, Color, Element, Point, Rectangle, Renderer, Shadow, Size};

use crate::ink::GRAPHIC_MIN;
use crate::light::value_glow;
use crate::parts::knob::{Face, Knob, knob};
use crate::scheme as look;
use crate::standard::snap_rect;
use crate::state::{self, Shows, Spot, Status};
use crate::style::{Case, Part, State};

/// A fader; built by chaining and turned into an element with `into()`.
pub struct Fader<'a, M>(Knob<'a, M>);

/// A fader with a value `value` (0–1) in the colour `colour`; `None` — the value is not known yet.
pub fn fader<'a, M>(value: impl Into<Option<f32>>, colour: Color) -> Fader<'a, M> {
    let value = value.into();
    Fader(knob(value.unwrap_or(0.0), colour).face(Face::Fader {
        known: value.is_some(),
    }))
}

impl<'a, M> Fader<'a, M> {
    /// The value a double click returns it to.
    #[must_use]
    pub fn default_value(self, default: f32) -> Self {
        Self(self.0.default_value(default))
    }

    /// Small, 34 px: for a dense row.
    #[must_use]
    pub fn small(self) -> Self {
        Self(self.0.small())
    }

    /// Away: dimmed, but it still moves ([`Knob::away`]).
    #[must_use]
    pub fn away(self, away: bool) -> Self {
        Self(self.0.away(away))
    }

    /// The value goes by steps with nothing between them: see `Knob::stepped`.
    #[must_use]
    pub fn stepped(self, stepped: bool) -> Self {
        Self(self.0.stepped(stepped))
    }

    /// The value has positions, `steps` gaps between them; 0 for a smooth one: see [`Knob::steps`].
    #[must_use]
    pub fn steps(self, steps: u32) -> Self {
        Self(self.0.steps(steps))
    }

    /// The hand moved it: the new value, 0–1. Without this it is switched off, and only shows; so
    /// is one whose value is not known yet.
    #[must_use]
    pub fn on_change(self, change: impl Fn(f32) -> M + 'a) -> Self {
        Self(self.0.on_change(change))
    }

    /// The hand let go (or the wheel stopped): the moment to record an undo step.
    #[must_use]
    pub fn on_release(self, message: M) -> Self {
        Self(self.0.on_release(message))
    }

    /// Esc in the middle of a drag: the drag ends with this message, not with `on_release`.
    #[must_use]
    pub fn on_cancel(self, message: M) -> Self {
        Self(self.0.on_cancel(message))
    }

    /// Id of its frame, so that it can be found in the widget tree.
    #[must_use]
    pub fn id(self, id: &'static str) -> Self {
        Self(self.0.id(id))
    }

    /// Show in state `status` without a mouse ([`Knob::status`]).
    #[must_use]
    pub fn status(self, status: Status) -> Self {
        Self(self.0.status(status))
    }

    /// Switched off (`disabled`): it keeps its value and takes no hand.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        Self(self.0.disabled(disabled))
    }

    /// What it moves works now: without it the value has no light ([`Knob::lit`]).
    #[must_use]
    pub fn lit(self, lit: bool) -> Self {
        Self(self.0.lit(lit))
    }

    /// Its name: what the value is.
    #[must_use]
    pub fn name(self, name: &'a str) -> Self {
        Self(self.0.name(name))
    }

    /// Number above it while it is moved and for a moment after ([`Knob::readout`]).
    #[must_use]
    pub fn readout(self, words: impl Into<String>) -> Self {
        Self(self.0.readout(words))
    }

    /// Show with keyboard focus without Tab (catalogues, reference frames).
    #[must_use]
    pub fn focused(self) -> Self {
        Self(self.0.focused())
    }

    /// The knob it is.
    pub(super) fn into_knob(self) -> Knob<'a, M> {
        self.0
    }
}

impl<'a, M: Clone + 'a> From<Fader<'a, M>> for Element<'a, M> {
    fn from(fader: Fader<'a, M>) -> Self {
        fader.0.into()
    }
}

/// Where the parts of a fader stand in its square `bounds`: the track, the value in it and the bar
/// at its end, on whole screen pixels.
struct Places {
    track: Rectangle,
    value: Rectangle,
    thumb: Rectangle,
}

impl Places {
    fn of(bounds: Rectangle, value: f32, wide: f32, thumb: Size) -> Self {
        let middle = bounds.x + bounds.width / 2.0;
        let filled = bounds.height * value;
        let top = bounds.y + bounds.height - filled;
        // The bar stays in the square at both ends.
        let last = bounds.y + bounds.height - thumb.height;
        let bar = (top - thumb.height / 2.0).clamp(bounds.y, last.max(bounds.y));
        let upright = |width: f32, y: f32, height: f32| {
            snap_rect(Rectangle::new(
                Point::new(middle - width / 2.0, y),
                Size::new(width, height),
            ))
        };
        Self {
            track: upright(wide, bounds.y, bounds.height),
            value: upright(wide, top, filled),
            thumb: upright(thumb.width, bar, thumb.height),
        }
    }
}

/// Draws the fader into its square.
pub(super) fn paint(
    renderer: &mut Renderer,
    bounds: Rectangle,
    value: Option<f32>,
    colour: Color,
    status: Status,
    lit: bool,
) {
    let state = State::of(status, false);
    let (track, thumb) = (Case::from(Part::FaderTrack), Case::from(Part::FaderThumb));
    let places = Places::of(
        bounds,
        value.unwrap_or(0.0),
        track.width(state),
        Size::new(thumb.width(state), thumb.height(state)),
    );
    let (empty, bar, fill, glow) = look::with(|look| {
        (
            track.flat(look, state),
            thumb.flat(look, state),
            // At least 3 : 1 against the track, as the arc of a knob.
            state::ink(look, Spot::Track, Shows::Still, colour, GRAPHIC_MIN),
            look.choice.glow,
        )
    });
    // Switched off the value and its bar are half of themselves, with no light; the empty track stays.
    let (bar, fill, lit) = (
        status.dim(bar),
        status.dim(fill),
        lit && status.is_enabled(),
    );
    let mut quad = |bounds: Rectangle, colour: Color, shadow: Shadow| {
        renderer.fill_quad(
            Quad {
                bounds,
                border: Border {
                    radius: (bounds.width.min(bounds.height) / 2.0).into(),
                    ..Border::default()
                },
                shadow,
                ..Quad::default()
            },
            colour,
        );
    };
    quad(places.track, empty, Shadow::default());
    if value.is_none() {
        return;
    }
    // In a body that opens the value is drawn from the foot up and then lights up; the bar at its end
    // stands at the value from the first frame.
    let mut filled = places.value;
    let mut fill = fill;
    let mut share = if lit { 1.0 } else { 0.0 };
    if let Some(item) = crate::unfold::item() {
        let foot = filled.y + filled.height;
        filled = snap_rect(Rectangle {
            y: item.drawn(foot, filled.y),
            height: item.drawn(0.0, filled.height),
            ..filled
        });
        fill = item.lit(fill);
        share *= item.light.max(0.0);
    }
    if filled.height > 0.0 {
        let held = status == Status::Pressed;
        let mut light = value_glow(filled.size(), fill, held, glow);
        light.color.a = (light.color.a * share).min(1.0);
        quad(filled, fill, light);
    }
    quad(places.thumb, bar, Shadow::default());
}

#[cfg(test)]
mod tests {
    use iced::widget::container;
    use iced::{Alignment, Length};

    use super::*;
    use crate::parts::knob::SIZE;
    use crate::testing::touch::{moved, press, release, run, wheel};
    use crate::testing::{self as look, Choice};

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Set(f32),
        Done,
    }

    const ROOM: Size = Size::new(80.0, 200.0);
    const MIDDLE: Point = Point::new(40.0, 100.0);

    fn placed(one: Fader<'static, Msg>) -> Element<'static, Msg> {
        container(Element::from(one))
            .center(Length::Fill)
            .align_y(Alignment::Center)
            .into()
    }

    fn live(value: impl Into<Option<f32>>) -> Element<'static, Msg> {
        placed(
            fader(value, Color::WHITE)
                .default_value(0.25)
                .on_change(Msg::Set)
                .on_release(Msg::Done),
        )
    }

    /// Taken away from its value it does not jump there: it goes from where it stood, as a knob.
    #[test]
    fn it_is_dragged_from_where_it_was_taken() {
        let low = Point::new(30.0, MIDDLE.y + 20.0);
        assert_eq!(run(live(0.5), ROOM, &[press(low), release(low)]), []);
        let up = Point::new(30.0, MIDDLE.y + 5.0);
        let got = run(live(0.5), ROOM, &[press(low), moved(up), release(up)]);
        let [Msg::Set(value), Msg::Done] = got[..] else {
            panic!("{got:?}");
        };
        assert!((value - 0.6).abs() < 1e-4, "15 px of 150: {value}");
    }

    /// The wheel and the double click are the knob's.
    #[test]
    fn the_wheel_steps_and_a_double_click_resets() {
        let got = run(live(0.5), ROOM, &[wheel(MIDDLE, 1.0)]);
        assert!(
            matches!(got[..], [Msg::Set(value), Msg::Done] if (value - 0.52).abs() < 1e-4),
            "{got:?}"
        );
        let click = [press(MIDDLE), release(MIDDLE)];
        let got = run(live(0.5), ROOM, &[click.clone(), click].concat());
        assert_eq!(got, [Msg::Set(0.25), Msg::Done]);
    }

    /// With positions a notch goes to the next one.
    #[test]
    fn the_wheel_goes_by_one_position() {
        let one = |value: f32| {
            placed(
                fader(value, Color::WHITE)
                    .steps(4)
                    .on_change(Msg::Set)
                    .on_release(Msg::Done),
            )
        };
        let got = run(one(0.5), ROOM, &[wheel(MIDDLE, 1.0)]);
        assert_eq!(got, [Msg::Set(0.75), Msg::Done]);
        assert_eq!(run(one(1.0), ROOM, &[wheel(MIDDLE, 1.0)]), []);
    }

    /// A value that is not known yet is not moved from a guess.
    #[test]
    fn an_unknown_value_takes_no_hand() {
        let up = Point::new(MIDDLE.x, MIDDLE.y - 30.0);
        let events = [press(MIDDLE), moved(up), release(up), wheel(MIDDLE, 1.0)];
        assert_eq!(run(live(None), ROOM, &events), []);
    }

    /// The bar never leaves the square, and the value ends in the middle of it in between.
    #[test]
    fn the_bar_stays_in_the_square() {
        let square = Rectangle::new(Point::new(10.0, 20.0), Size::new(SIZE, SIZE));
        let bar = Size::new(14.0, 2.0);
        let at = |value: f32| Places::of(square, value, 4.0, bar);
        assert_eq!(at(0.0).thumb.y, 20.0 + SIZE - 2.0);
        assert_eq!(at(0.0).value.height, 0.0);
        assert_eq!(at(1.0).thumb.y, 20.0);
        assert_eq!(at(1.0).value, at(1.0).track);
        assert_eq!(at(0.5).thumb.y + 1.0, at(0.5).value.y);
        assert_eq!(
            at(0.5).track,
            Rectangle::new(Point::new(31.0, 20.0), Size::new(4.0, SIZE))
        );
    }

    /// The value is seen without the light, and the light is there only with Glow; an unknown value
    /// is the bare track, unlike a zero, which has its bar.
    #[test]
    fn it_shows_its_value_and_the_lack_of_one() {
        let drawn = |value: Option<f32>, glow: u16, lit: bool| {
            look::update(|choice| choice.glow = glow);
            let one = fader(value, look::demo(1)).lit(lit).on_change(Msg::Set);
            look::pixels(placed(one), ROOM, 1.0)
        };
        let shot = |value: Option<f32>, glow: u16| drawn(value, glow, true);
        let seen = |pixels: &[u8], x: usize, y: usize| {
            let at = (y * 80 + x) * 4;
            [pixels[at], pixels[at + 1], pixels[at + 2]]
        };
        let (dark, lit) = (shot(Some(0.5), 0), shot(Some(0.5), 200));
        let (value, track) = (seen(&dark, 40, 115), seen(&dark, 40, 85));
        assert_ne!(value, track);
        assert_eq!(
            seen(&dark, 45, 115),
            seen(&dark, 60, 115),
            "no light at Glow 0"
        );
        assert_ne!(
            seen(&lit, 45, 115),
            seen(&lit, 60, 115),
            "light at Glow 200"
        );
        assert_eq!(drawn(Some(0.5), 200, false), dark, "not lit: no light");
        let (unknown, zero) = (shot(None, 0), shot(Some(0.0), 0));
        assert_eq!(seen(&unknown, 40, 115), track);
        assert_ne!(unknown, zero);
        look::update(|choice| *choice = Choice::default());
    }
}
