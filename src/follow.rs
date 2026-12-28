//! The place a value is shown at when no hand moves the part itself: a controller on the desk sends
//! 128 steps for a whole turn, a sound answers a few times a second, and the part goes from one to the
//! next evenly instead of jumping ([`Follow`]).
//!
//! Only the picture goes: the number and the name say the value itself at once.

use std::time::Instant;

use iced::Color;
use iced::advanced::Shell;

use crate::motion;
use crate::standard::scale;

/// Longer than the steps of a turning hand are apart, so that the next one comes before the part has
/// stood still; short enough not to be waited for.
const LENGTH: std::time::Duration = scale::DURATION_50;

/// What a part shows: its id, its name, its colour, and whether its value is known at all. When this
/// changes it is another thing in the same place of the window, and its value has nothing to come from.
pub(crate) type Of<'a> = (Option<&'static str>, Option<&'a str>, Color, bool);

/// A value on its way to where it is.
#[derive(Debug, Clone, Default)]
pub(crate) struct Follow {
    id: Option<&'static str>,
    name: Option<String>,
    colour: Color,
    known: bool,
    from: f32,
    to: f32,
    at: Option<Instant>,
    /// When the part itself asked for a value.
    said: Option<Instant>,
}

impl Follow {
    pub fn still((id, name, colour, known): Of<'_>, value: f32) -> Self {
        Self {
            id,
            name: name.map(str::to_owned),
            colour,
            known,
            from: value,
            to: value,
            at: None,
            said: None,
        }
    }

    /// The part has said a new value: when it comes back, it is the hand's, and there at once. What
    /// comes later is an answer of the sound, and is gone to.
    pub fn said(&mut self) {
        self.said = Some(motion::now());
    }

    /// Where the part shows `value`.
    pub fn shown(&self, value: f32) -> f32 {
        match self.at {
            Some(at) if self.to == value => {
                let gone = motion::progress(at, LENGTH, scale::EASE_LINEAR);
                self.from + (self.to - self.from) * gone
            }
            _ => value,
        }
    }

    /// A frame of the window: `value` is what the part is given now, `at_once` — a hand holds the part,
    /// or there is nothing between two of its values. `points` is how long the whole range is on the
    /// screen: a way shorter than half a pixel is not worth a frame.
    pub fn redraw<M>(
        &mut self,
        of: Of<'_>,
        value: f32,
        at_once: bool,
        points: f32,
        shell: &mut Shell<'_, M>,
    ) {
        if at_once
            || !motion::enabled()
            || (self.id, self.name.as_deref(), self.colour, self.known) != of
        {
            *self = Self {
                said: self.said,
                ..Self::still(of, value)
            };
        } else if value != self.to {
            let from = self.shown(self.to);
            let pixels = (value - from).abs() * points * crate::standard::scale();
            let own = self.said.is_some_and(|at| motion::since(at) < LENGTH);
            self.at = (!own && pixels >= 0.5).then(motion::now);
            (self.from, self.to) = (from, value);
        }
        match self.at {
            Some(at) if motion::since(at) < crate::standard::duration(LENGTH) => {
                shell.request_redraw();
            }
            _ => self.at = None,
        }
    }
}

#[cfg(test)]
mod tests;
