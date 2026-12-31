//! A lamp: a flat dot that says whether something is on, and switches it. On, it is
//! filled with its colour; off, it is a ring in the faint text tone. It has no light at any Glow:
//! light is for what is live, and a lamp says a state. The dot is [`SIZE`]; a press anywhere in the
//! [`HIT`] square around it switches; that square takes the hover plate and the press layer of a
//! kit key (`parts::hover`), the dot itself does not change, and a tip says what a press does.

use iced::widget::canvas::{self, Frame, Path, Stroke};
use iced::widget::{container, mouse_area};
use iced::{Color, Element, Point, Rectangle, Renderer, Theme, mouse};

use crate::meaning::{self, Meaning, Role};
use crate::standard::scale::{SPACE_2_5, SPACE_5};
use crate::state::Status;
use crate::theme;

/// Side of the dot.
pub const SIZE: f32 = SPACE_2_5;

/// Side of the square a press switches the lamp in.
pub const HIT: f32 = SPACE_5;

/// A lamp that is `on` in `colour` (the colour of what it belongs to), off as a faint ring.
pub struct Lamp<'a, M> {
    on: bool,
    colour: Color,
    /// What a press switches, when it differs from what the lamp shows ([`Lamp::switched`]).
    switched: Option<bool>,
    /// The tip when what it switches is on, and when it is off ([`Lamp::tips`]).
    tips: (&'a str, &'a str),
    on_press: Option<M>,
    name: &'a str,
    status: Option<Status>,
}

/// A lamp, on in `colour` or off.
pub fn lamp<'a, M>(on: bool, colour: Color) -> Lamp<'a, M> {
    Lamp {
        on,
        colour,
        on_press: None,
        name: "",
        status: None,
        switched: None,
        tips: ("Turn off", "Turn on"),
    }
}

impl<'a, M> Lamp<'a, M> {
    /// What a press does (switch it); without it the lamp only shows the state.
    #[must_use]
    pub fn on_press(self, message: M) -> Self {
        Self {
            on_press: Some(message),
            ..self
        }
    }

    /// The state a press switches, where the lamp shows another: an effect that is on in a chain
    /// that is all off shows no light, yet a press turns the effect off. The tip and the meaning
    /// ("pressed") follow it; by default it is what the lamp shows.
    #[must_use]
    pub fn switched(self, switched: bool) -> Self {
        Self {
            switched: Some(switched),
            ..self
        }
    }

    /// Words of its tip: `when_on` while what it switches is on, `when_off` while it is off (a
    /// lamp of a whole chain: "Turn all effects off" / "Turn effects back on"); by default
    /// "Turn off" / "Turn on".
    #[must_use]
    pub fn tips(self, when_on: &'a str, when_off: &'a str) -> Self {
        Self {
            tips: (when_on, when_off),
            ..self
        }
    }

    /// Its name for tests and MCP: the name of what it switches.
    #[must_use]
    pub fn name(self, name: &'a str) -> Self {
        Self { name, ..self }
    }

    /// Show in state `status` without a mouse (catalogues, reference frames).
    #[must_use]
    pub fn status(self, status: Status) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }

    /// Switched off (`disabled`): it says its state and takes no press, as one without an action.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(Status::Disabled)
        } else {
            self
        }
    }
}

impl<'a, M: Clone + 'a> From<Lamp<'a, M>> for Element<'a, M> {
    fn from(lamp: Lamp<'a, M>) -> Self {
        let (on, colour) = (lamp.on, lamp.colour);
        let switched = lamp.switched.unwrap_or(on);
        let dot = canvas::Canvas::new(Dot {
            on,
            colour,
            ring: theme::text_faint(),
        })
        .width(SIZE)
        .height(SIZE);
        let enabled = lamp.on_press.is_some() && lamp.status != Some(Status::Disabled);
        let on_press = lamp.on_press.filter(|_| enabled);
        let place: Element<'a, M> = match on_press.clone() {
            Some(message) => mouse_area(container(dot).center(HIT))
                .on_press(message)
                .interaction(mouse::Interaction::Pointer)
                .into(),
            None => container(dot).center(HIT).into(),
        };
        let corner = crate::scheme::with(|look| look.shape.key);
        let mut place = super::hover::area(place).radius(corner).disabled(!enabled);
        if let Some(status) = lamp.status {
            place = place.status(status);
        }
        let meaning = Meaning::new(Role::Toggle, lamp.name)
            .pressed(switched)
            .disabled(!enabled);
        let place = crate::focus::quiet(place, on_press, corner, iced::Padding::ZERO);
        let place = meaning::meant(place, meaning);
        if !enabled {
            return place;
        }
        // What a press does, not what the lamp is.
        let tip = if switched { lamp.tips.0 } else { lamp.tips.1 };
        crate::tip::tip(place, crate::tip::words(tip), crate::tip::Side::Below)
    }
}

/// The dot itself: a disc of its colour, or a ring a hair wide.
struct Dot {
    on: bool,
    colour: Color,
    ring: Color,
}

impl<M> canvas::Program<M> for Dot {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let centre = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        let r = bounds.width.min(bounds.height) / 2.0;
        if self.on {
            frame.fill(&Path::circle(centre, r), self.colour);
        } else {
            let hair = crate::standard::hair();
            frame.stroke(
                &Path::circle(centre, r - hair / 2.0),
                Stroke::default().with_width(hair).with_color(self.ring),
            );
        }
        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::touch::{press, release, run};
    use iced::{Point, Size};

    /// A press in the square switches; the lamp is the hit square, the dot in its middle.
    #[test]
    fn a_press_switches_the_lamp() {
        let view = |on: bool| Element::from(lamp(on, Color::WHITE).on_press(!on));
        let corner = Point::new(2.0, 2.0);
        assert_eq!(
            run(
                view(false),
                Size::new(HIT, HIT),
                &[press(corner), release(corner)]
            ),
            vec![true]
        );
        assert_eq!(
            run(
                view(true),
                Size::new(HIT, HIT),
                &[press(corner), release(corner)]
            ),
            vec![false]
        );
    }

    /// The meaning follows what a press switches: a dark lamp of an effect that is on says
    /// "pressed", as the effect is on.
    #[test]
    fn the_meaning_follows_what_a_press_switches() {
        let pressed = |view: Element<'static, bool>| {
            let found = crate::testing::parts(view, iced::Size::new(40.0, 40.0));
            found
                .into_iter()
                .find(|found| found.meaning.role == Role::Toggle)
                .and_then(|found| found.meaning.state.pressed)
        };
        assert_eq!(
            pressed(
                lamp(false, Color::WHITE)
                    .switched(true)
                    .name("Reverb")
                    .on_press(false)
                    .into()
            ),
            Some(true)
        );
        assert_eq!(
            pressed(
                lamp(false, Color::WHITE)
                    .name("Reverb")
                    .on_press(true)
                    .into()
            ),
            Some(false)
        );
    }

    /// On is filled with its colour, off is a ring: the middle of the dot differs.
    #[test]
    fn on_is_filled_and_off_is_a_ring() {
        let red = crate::testing::demo(0);
        let want = red.into_rgba8();
        let middle = |on: bool| {
            let pixels = crate::testing::pixels(
                Element::<()>::from(lamp(on, red)),
                Size::new(HIT, HIT),
                1.0,
            );
            let at = ((HIT as usize / 2) * HIT as usize + HIT as usize / 2) * 4;
            [pixels[at], pixels[at + 1], pixels[at + 2]]
        };
        assert_eq!(middle(true), [want[0], want[1], want[2]]);
        assert_ne!(middle(false), [want[0], want[1], want[2]]);
    }
}
