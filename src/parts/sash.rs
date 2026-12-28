//! A sash: the border between two panels that the mouse drags. It has no line of its own: it is
//! the gap between panel islands ([`GAP`]); under the mouse a thin line shows in it in
//! the scroll bar's quiet tone, and while dragged in the accent. The cursor is the double arrow.
//!
//! The sash only says what was done with it ([`Event`]): pressed, moved by so many points from the
//! press, released, double-clicked, called off with Esc. What the border sizes, its limits and what
//! is remembered are the application's. How a drag ends is [`Hand`]'s, as for every held part: the
//! border never goes on after a mouse that was let go in another window.

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{self, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::{Element, Event as IcedEvent, Length, Point, Rectangle, Size};

use crate::hand::{End, Hand, Words};
use crate::theme;

/// The gap between panel islands and to the window's edge: the sash lies in it.
pub const GAP: f32 = crate::standard::scale::SPACE_1;

/// What was done with the sash.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    /// Pressed: a drag begins.
    Press,
    /// The mouse went this many points from the press (right or down is plus).
    Move(f32),
    /// Released: the size is kept.
    Release,
    /// Esc while it was dragged: the size from before the press.
    Cancel,
    /// Double click: the size by default.
    Reset,
}

/// A sash `vertical` drags up and down (it lies between panels one above the other). Messages to
/// the window: `on(event)`.
#[doc(alias("splitter", "resize_handle"))]
pub fn sash<'a, Message: 'a>(
    vertical: bool,
    on: impl Fn(Event) -> Message + 'a,
) -> Element<'a, Message> {
    Element::new(Sash {
        vertical,
        on: Some(Box::new(on)),
        pose: None,
    })
}

/// How a sash shows, without a mouse (reference sheets): under the mouse, or dragged.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Pose {
    /// The mouse is over it.
    Hover,
    /// It is being dragged.
    Dragged,
}

/// A sash shown in `pose` that sends nothing (reference sheets).
#[doc(hidden)]
pub fn posed<'a, Message: 'a>(vertical: bool, pose: Pose) -> Element<'a, Message> {
    Element::new(Sash {
        vertical,
        on: None,
        pose: Some(pose),
    })
}

struct Sash<'a, Message> {
    vertical: bool,
    /// `None` for a posed sash (sheets): it sends nothing.
    on: Option<Box<dyn Fn(Event) -> Message + 'a>>,
    /// A pose for the sheets: shown so, and deaf to the mouse.
    pose: Option<Pose>,
}

/// The sash's state between frames.
#[derive(Debug, Default)]
struct State {
    /// The mouse is over the sash.
    hover: bool,
    /// The hold of the mouse on it.
    hand: Hand,
    /// Where it was pressed.
    from: Point,
    /// The last click, for a double one.
    click: Option<mouse::Click>,
}

impl<Message> Sash<'_, Message> {
    fn interaction(&self) -> mouse::Interaction {
        if self.vertical {
            mouse::Interaction::ResizingVertically
        } else {
            mouse::Interaction::ResizingHorizontally
        }
    }
}

/// The thickness of the line that shows in the gap.
const LINE: f32 = 2.0;

impl<Message> Widget<Message, iced::Theme, iced::Renderer> for Sash<'_, Message> {
    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<State>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        if self.vertical {
            Size::new(Length::Fill, Length::Fixed(GAP))
        } else {
            Size::new(Length::Fixed(GAP), Length::Fill)
        }
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = self.size();
        layout::Node::new(limits.resolve(size.width, size.height, Size::ZERO))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &IcedEvent,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let Some(on) = &self.on else {
            return;
        };
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        let words = |_: f32| Words {
            back: None,
            release: Some(on(Event::Release)),
            cancel: Some(on(Event::Cancel)),
        };
        if matches!(state.hand.end(event, shell, words), End::Done | End::Echo) {
            return;
        }
        let IcedEvent::Mouse(event) = event else {
            return;
        };
        match event {
            mouse::Event::CursorMoved { position } => {
                if state.hand.holds() {
                    let delta = if self.vertical {
                        position.y - state.from.y
                    } else {
                        position.x - state.from.x
                    };
                    shell.publish(on(Event::Move(delta)));
                    shell.capture_event();
                }
                let hover = cursor.is_over(bounds);
                if hover != state.hover {
                    state.hover = hover;
                    shell.request_redraw();
                }
            }
            mouse::Event::ButtonPressed(mouse::Button::Left) => {
                let Some(at) = cursor.position_over(bounds) else {
                    return;
                };
                let click = mouse::Click::new(at, mouse::Button::Left, state.click);
                state.click = Some(click);
                if click.kind() == mouse::click::Kind::Double {
                    shell.publish(on(Event::Reset));
                } else {
                    state.from = at;
                    // The way is counted here in points, not in a share of a range; the application
                    // heard of the press, so it hears of the end as well, moved or not.
                    state.hand.take(0.0, 0.0);
                    state.hand.changed();
                    shell.publish(on(Event::Press));
                }
                shell.capture_event();
                shell.request_redraw();
            }
            mouse::Event::CursorLeft if state.hover => {
                state.hover = false;
                shell.request_redraw();
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();
        if state.hand.holds() || cursor.is_over(layout.bounds()) {
            self.interaction()
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let (dragged, hover) = match self.pose {
            Some(Pose::Dragged) => (true, false),
            Some(Pose::Hover) => (false, true),
            None => (state.hand.holds(), state.hover),
        };
        let color = match (dragged, hover) {
            (true, _) => theme::accent(),
            // The quiet thumb of the scroll bar: a hovered sash is a handle at rest.
            (false, true) => crate::scheme::with(|look| look.bar.rest),
            (false, false) => return,
        };
        let b = layout.bounds();
        // A line in the middle of the gap, its ends at the panels' rounding: so it does not reach
        // past the islands.
        let inset = crate::standard::PANEL.live_r();
        let line = if self.vertical {
            Rectangle::new(
                Point::new(b.x + inset, b.center_y() - LINE / 2.0),
                Size::new((b.width - 2.0 * inset).max(0.0), LINE),
            )
        } else {
            Rectangle::new(
                Point::new(b.center_x() - LINE / 2.0, b.y + inset),
                Size::new(LINE, (b.height - 2.0 * inset).max(0.0)),
            )
        };
        // A layer of its own: else the shadow of the next panel (drawn in the common layer) would
        // lie over it.
        renderer.with_layer(b, |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: line,
                    border: iced::Border::default().rounded(LINE / 2.0),
                    ..renderer::Quad::default()
                },
                color,
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::touch;

    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Got(Event);

    const ROOM: Size = Size::new(4.0, 100.0);

    /// Press, move and release send the drag from the press; a second click soon after is a
    /// reset, not a new drag.
    #[test]
    fn a_drag_says_how_far_from_the_press_and_a_double_click_resets() {
        let at = Point::new(2.0, 50.0);
        let steps = [
            touch::press(at),
            (
                iced::Event::Mouse(mouse::Event::CursorMoved {
                    position: Point::new(14.0, 50.0),
                }),
                Point::new(14.0, 50.0),
            ),
            touch::release(Point::new(14.0, 50.0)),
        ];
        let got = touch::run(sash(false, Got), ROOM, &steps);
        assert_eq!(
            got,
            vec![
                Got(Event::Press),
                Got(Event::Move(12.0)),
                Got(Event::Release)
            ]
        );
        let twice = [
            touch::press(at),
            touch::release(at),
            touch::press(at),
            touch::release(at),
        ];
        let got = touch::run(sash(false, Got), ROOM, &twice);
        assert_eq!(got.last(), Some(&Got(Event::Reset)), "{got:?}");
    }

    const AT: Point = Point::new(2.0, 50.0);
    const AWAY: Point = Point::new(14.0, 50.0);
    const FAR: Point = Point::new(40.0, 50.0);

    /// Esc calls the drag off and is the sash's while the key is down: it does not reach the window,
    /// and the mouse moves nothing after it. With no drag Esc is not its own.
    #[test]
    fn esc_calls_the_drag_off_and_does_not_go_on_to_the_window() {
        let steps = [
            touch::press(AT),
            touch::moved(AWAY),
            touch::escape(AWAY, false),
            touch::escape(AWAY, true),
            touch::moved(FAR),
            touch::release(FAR),
        ];
        let (got, taken) = touch::run_taken(sash(false, Got), ROOM, &steps);
        assert_eq!(
            got,
            [Event::Press, Event::Move(12.0), Event::Cancel].map(Got)
        );
        assert_eq!(taken[2..4], [true, true], "{taken:?}");
        let (got, taken) = touch::run_taken(sash(false, Got), ROOM, &[touch::escape(AT, false)]);
        assert_eq!((got, taken), (vec![], vec![false]));
    }

    /// The button came up where the sash could not hear it: the drag ends where it was, when the
    /// window is left or at the next press, and the border does not follow the mouse.
    #[test]
    fn a_lost_release_ends_the_drag_where_it_was() {
        let steps = [
            touch::press(AT),
            touch::moved(AWAY),
            touch::unfocused(AWAY),
            touch::moved(FAR),
        ];
        let got = touch::run(sash(false, Got), ROOM, &steps);
        let ended = [Event::Press, Event::Move(12.0), Event::Release].map(Got);
        assert_eq!(got, ended);
        let steps = [touch::press(AT), touch::moved(AWAY), touch::press(FAR)];
        assert_eq!(touch::run(sash(false, Got), ROOM, &steps), ended);
    }
}
