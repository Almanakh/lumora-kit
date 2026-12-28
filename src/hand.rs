//! A value held by the mouse: how the hold begins, goes and ends, one way for every part.
//!
//! A drag can end in more ways than by letting the button go, and a part that forgets one of them
//! hurts: an Esc it does not take goes on to the window, which may do something far bigger with it; a
//! release lost to another window leaves the value stuck to the mouse. So the parts do not decide
//! it one by one, they ask [`Hand`]:
//!
//! - Esc is the part's while it is held, always, with its repeats until the key is up. A place with a
//!   message of its own for it hears that one; otherwise the part puts the value back and ends the
//!   gesture itself ([`Words`]), so a place that never thought of Esc is right too.
//! - Shift or Ctrl makes the way ten times finer ([`fine`]) from where the mouse is when the key goes
//!   down or up: the way already gone does not change, so the value never jumps.
//! - The window that is no longer active may never hear the button come up, and a press while the part
//!   is held means it did not: both end the gesture where it is, as letting go does.

use iced::advanced::Shell;
use iced::keyboard::{self, Key, Modifiers, key::Named};
use iced::{Event, mouse, touch, window};

/// How much finer the way is with Shift or Ctrl.
const FINE: f32 = 0.1;

/// Whether these keys make a drag finer.
#[must_use]
pub fn fine(modifiers: Modifiers) -> bool {
    modifiers.shift() || modifiers.control()
}

/// The hold on a part's value, a share of its range from 0 to 1. Lives in the part's state.
#[derive(Debug, Default, Clone, Copy)]
pub struct Hand {
    hold: Option<Hold>,
    /// The Esc that ended a hold is still down.
    escape: bool,
}

#[derive(Debug, Clone, Copy)]
struct Hold {
    /// The value before the hold: Esc puts it back.
    before: f32,
    /// Where the mouse was when the way began to be counted, and the value there. A change of the
    /// fine keys begins it anew.
    from: f32,
    value: f32,
    /// Where the mouse was last.
    seen: f32,
    fine: bool,
    /// The place was told of a change: only then does the end make an undo step.
    changed: bool,
}

impl Hold {
    /// The value with the mouse at `at`; past the edges it goes on, so the mouse that overshot
    /// comes back to the same place.
    fn value_at(&self, at: f32, travel: f32) -> f32 {
        let scale = if self.fine { FINE } else { 1.0 };
        self.value + (at - self.from) / travel * scale
    }
}

/// What a part says when a hold ends.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Words<M> {
    /// The change that puts the value back, for a place with no `cancel`.
    pub back: Option<M>,
    /// The gesture is over: one undo step.
    pub release: Option<M>,
    /// The place's own message for Esc.
    pub cancel: Option<M>,
}

impl<M> Words<M> {
    /// Nothing to say: the drag ends in silence.
    pub const NONE: Self = Self {
        back: None,
        release: None,
        cancel: None,
    };
}

/// What an event did to the hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub enum End {
    /// Nothing: the event is still to be read.
    No,
    /// The hold is over and the event is used up.
    Done,
    /// The hold is over, and the event is still to be read: a press, the window left.
    Lost,
    /// A repeat of the Esc that ended the hold: used up.
    Echo,
}

impl Hand {
    /// Whether the part is held.
    #[must_use]
    pub fn holds(&self) -> bool {
        self.hold.is_some()
    }

    /// The value before the hold.
    #[must_use]
    pub fn before(&self) -> Option<f32> {
        self.hold.map(|hold| hold.before)
    }

    /// The part is taken at `at` (a coordinate that grows with the value) where it stands at `value`.
    pub fn take(&mut self, value: f32, at: f32) {
        self.hold = Some(Hold {
            before: value,
            from: at,
            value,
            seen: at,
            fine: false,
            changed: false,
        });
    }

    /// Lets go with no words: a double click, or anything else that is an action of its own.
    pub fn forget(&mut self) {
        self.hold = None;
    }

    /// The mouse is at `at` now: the value there, when the whole range is `travel` long. `None` —
    /// the part is not held.
    pub fn to(&mut self, at: f32, travel: f32, modifiers: Modifiers) -> Option<f32> {
        let hold = self.hold.as_mut()?;
        let fine = fine(modifiers);
        if fine != hold.fine {
            // From here on, not from the start; and from the edge the value stands at, not from
            // where the mouse overshot to: the way back would be ten times longer.
            hold.value = hold.value_at(hold.seen, travel).clamp(0.0, 1.0);
            hold.from = hold.seen;
            hold.fine = fine;
        }
        hold.seen = at;
        Some(hold.value_at(at, travel).clamp(0.0, 1.0))
    }

    /// The place was told of a new value.
    pub fn changed(&mut self) {
        if let Some(hold) = &mut self.hold {
            hold.changed = true;
        }
    }

    /// Reads `event` for an end of the hold; at one, says `words` and asks for a frame. To be called
    /// before the part reads the event itself, also while it is switched off: it may have been
    /// switched off in the hand.
    pub fn end<M>(
        &mut self,
        event: &Event,
        shell: &mut Shell<'_, M>,
        words: impl FnOnce(f32) -> Words<M>,
    ) -> End {
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                repeat,
                ..
            }) => {
                let Some(hold) = self.hold.take() else {
                    self.escape &= *repeat;
                    if self.escape {
                        shell.capture_event();
                        return End::Echo;
                    }
                    return End::No;
                };
                self.escape = true;
                let words = words(hold.before);
                if let Some(cancel) = words.cancel {
                    shell.publish(cancel);
                } else if hold.changed {
                    // The value first, then the end: the place closes its draft where it began.
                    for message in [words.back, words.release].into_iter().flatten() {
                        shell.publish(message);
                    }
                }
                shell.request_redraw();
                shell.capture_event();
                End::Done
            }
            Event::Keyboard(keyboard::Event::KeyReleased {
                key: Key::Named(Named::Escape),
                ..
            }) => {
                self.escape = false;
                End::No
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                if self.let_go(shell, words) {
                    shell.capture_event();
                    End::Done
                } else {
                    End::No
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Window(window::Event::Unfocused) => {
                // Another window has the keys now: the Esc that comes next is a new one.
                self.escape = false;
                if self.let_go(shell, words) {
                    End::Lost
                } else {
                    End::No
                }
            }
            _ => End::No,
        }
    }

    /// Ends the hold where it is; `false` — there was none.
    fn let_go<M>(&mut self, shell: &mut Shell<'_, M>, words: impl FnOnce(f32) -> Words<M>) -> bool {
        let Some(hold) = self.hold.take() else {
            return false;
        };
        if hold.changed
            && let Some(release) = words(hold.before).release
        {
            shell.publish(release);
        }
        shell.request_redraw();
        true
    }
}

#[cfg(test)]
mod tests;
