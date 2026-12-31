//! Keyboard control of a value: the kit's knob and slider (`knob`, `slider`) behave the same way as
//! a volume strip.
//!
//! - Focus comes from Tab (the normal traversal of the window and its overlays) and from a click on
//!   the part.
//! - Right / Up: step up; Left / Down: step down; Shift: fine step (1/10); Home: default value.
//! - The value is sent on key press and the end of the action (`on_release`, one undo step) on key
//!   release, so a held arrow is one undo step, like a mouse drag. The messages are the same as for
//!   the mouse, so the application needs no separate path for the keyboard.
//! - Esc and a click elsewhere remove focus.
//! - The focus ring appears only for keyboard use (Tab, value keys), not after a click, like
//!   `:focus-visible`.

use iced::Event;
use iced::keyboard::{self, Key, key::Named};

/// Step of one key press, the same as for the wheel (`knob`, `slider`: 2% of the travel).
pub const STEP: f32 = 0.02;
/// How much of a step a fine one is, by a key with Shift and by the wheel with Alt.
pub(crate) const FINE: f32 = 0.1;

/// Focus and keys of a part with a value from 0 to 1.
#[derive(Debug, Default, Clone, Copy)]
pub struct Keys {
    focused: bool,
    /// Focus came from the keyboard: the ring is shown.
    visible: bool,
    /// A value key is held: the action ends when it is released.
    held: bool,
}

/// What the part should do after a key.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Act {
    /// The key is not for this part.
    Pass,
    /// New value (already within 0 to 1).
    Set(f32),
    /// The key was released: end of the action.
    Release,
    /// Esc: focus removed.
    Leave,
}

impl iced::advanced::widget::operation::Focusable for Keys {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
        self.visible = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
        self.visible = false;
    }
}

impl Keys {
    /// Focused from the first frame (for a static "focus" sample) or not.
    pub fn born(focused: bool) -> Self {
        Self {
            focused,
            visible: focused,
            held: false,
        }
    }

    /// Whether to draw the focus ring.
    pub fn ring(&self) -> bool {
        self.focused && self.visible
    }

    /// Handles key `event` for `value` with default `default`.
    pub fn key(&mut self, event: &Event, value: f32, default: f32) -> Act {
        self.key_by(event, value, default, |steps| value + STEP * steps)
    }

    /// [`Keys::key`] of a part with steps of its own: `step` is where so many of them lead from the value,
    /// 1 for an arrow and 0.1 for a fine one, negative downward.
    pub(crate) fn key_by(
        &mut self,
        event: &Event,
        value: f32,
        default: f32,
        step: impl Fn(f32) -> f32,
    ) -> Act {
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) if self.focused => {
                let size = if modifiers.shift() { FINE } else { 1.0 };
                let next = match key {
                    Key::Named(Named::ArrowRight | Named::ArrowUp) => step(size),
                    Key::Named(Named::ArrowLeft | Named::ArrowDown) => step(-size),
                    Key::Named(Named::Home) => default,
                    Key::Named(Named::Escape) => {
                        self.focused = false;
                        self.visible = false;
                        self.held = false;
                        return Act::Leave;
                    }
                    _ => return Act::Pass,
                };
                self.visible = true;
                let next = next.clamp(0.0, 1.0);
                // A key at the edge changes nothing: its release is not an undo step.
                if (next - value).abs() > f32::EPSILON {
                    self.held = true;
                }
                Act::Set(next)
            }
            Event::Keyboard(keyboard::Event::KeyReleased { key, .. })
                if self.held
                    && matches!(
                        key,
                        Key::Named(
                            Named::ArrowRight
                                | Named::ArrowUp
                                | Named::ArrowLeft
                                | Named::ArrowDown
                                | Named::Home
                        )
                    ) =>
            {
                self.held = false;
                Act::Release
            }
            _ => Act::Pass,
        }
    }

    /// `event` is Home and the part says its own words for the default: the action is whole at once, and
    /// the release of the key ends nothing.
    pub(crate) fn took_home(&mut self, event: &Event) -> bool {
        let home = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Home),
                ..
            })
        );
        if home {
            self.held = false;
        }
        home
    }

    /// A left click: on the part it focuses without a ring, elsewhere it removes focus. `true` means
    /// the look changed (a redraw is needed).
    pub fn click(&mut self, over: bool) -> bool {
        let before = (self.focused, self.visible);
        if over {
            self.focused = true;
            self.visible = false;
        } else {
            self.focused = false;
            self.visible = false;
            self.held = false;
        }
        before != (self.focused, self.visible)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::advanced::widget::operation::Focusable;
    use iced::keyboard::Modifiers;
    use iced::keyboard::key::{NativeCode, Physical};

    fn press(named: Named, modifiers: Modifiers) -> Event {
        let key = Key::Named(named);
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: Physical::Unidentified(NativeCode::Unidentified),
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        })
    }

    fn release(named: Named) -> Event {
        let key = Key::Named(named);
        Event::Keyboard(keyboard::Event::KeyReleased {
            key: key.clone(),
            modified_key: key,
            physical_key: Physical::Unidentified(NativeCode::Unidentified),
            location: keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
        })
    }

    #[test]
    fn arrows_step_shift_steps_finer_home_resets() {
        let mut keys = Keys::default();
        let none = Modifiers::empty();
        assert_eq!(
            keys.key(&press(Named::ArrowRight, none), 0.5, 0.25),
            Act::Pass,
            "without focus"
        );
        keys.focus();
        let Act::Set(up) = keys.key(&press(Named::ArrowRight, none), 0.5, 0.25) else {
            panic!("Right is a step");
        };
        assert!((up - 0.52).abs() < 1e-6);
        let Act::Set(fine) = keys.key(&press(Named::ArrowDown, Modifiers::SHIFT), 0.5, 0.25) else {
            panic!("Shift + Down is a fine step");
        };
        assert!((fine - 0.498).abs() < 1e-6);
        assert_eq!(
            keys.key(&press(Named::Home, none), 0.5, 0.25),
            Act::Set(0.25)
        );
        assert_eq!(
            keys.key(&press(Named::ArrowRight, none), 0.995, 0.25),
            Act::Set(1.0),
            "the edge is 1"
        );
        assert_eq!(
            keys.key(&release(Named::ArrowRight), 1.0, 0.25),
            Act::Release
        );
        assert_eq!(
            keys.key(&release(Named::ArrowRight), 1.0, 0.25),
            Act::Pass,
            "the action ends only once"
        );
        assert_eq!(keys.key(&press(Named::Escape, none), 1.0, 0.25), Act::Leave);
        assert!(!keys.ring());
    }

    #[test]
    fn the_ring_shows_from_the_keyboard_not_from_a_click() {
        let mut keys = Keys::default();
        assert!(keys.click(true));
        assert!(
            keys.is_focused() && !keys.ring(),
            "a click focuses without a ring"
        );
        let _ = keys.key(&press(Named::ArrowUp, Modifiers::empty()), 0.5, 0.0);
        assert!(keys.ring(), "a key shows the ring");
        assert!(keys.click(false));
        assert!(!keys.is_focused(), "a click elsewhere removes focus");
        keys.focus();
        assert!(keys.ring(), "Tab shows the ring");
    }

    #[test]
    fn a_key_at_the_edge_has_no_release() {
        let mut keys = Keys::born(true);
        assert_eq!(
            keys.key(&press(Named::ArrowUp, Modifiers::empty()), 1.0, 0.5),
            Act::Set(1.0)
        );
        assert_eq!(keys.key(&release(Named::ArrowUp), 1.0, 0.5), Act::Pass);
        // A key that moves the value does end with a release.
        assert_eq!(
            keys.key(&press(Named::ArrowDown, Modifiers::empty()), 1.0, 0.5),
            Act::Set(0.98)
        );
        assert_eq!(
            keys.key(&release(Named::ArrowDown), 0.99, 0.5),
            Act::Release
        );
    }
}
