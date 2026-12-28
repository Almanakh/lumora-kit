//! A mouse for tests of kit parts: a window with a single element, events one at a time, the cursor
//! where it is told to be; the answer is the element's messages in order.

use iced::futures::executor::block_on;
use iced::{Element, Event, Point, Renderer, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::{Headless, Style};
use iced_test::runtime::user_interface::{Cache, UserInterface};

use crate::motion;

/// One action: an event and where the cursor is at that moment.
pub type Step = (Event, Point);

/// The left button goes down at `at`.
pub fn press(at: Point) -> Step {
    (
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at,
    )
}

/// The left button comes up at `at`.
pub fn release(at: Point) -> Step {
    (
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        at,
    )
}

/// The cursor moves to `at`.
pub fn moved(at: Point) -> Step {
    (Event::Mouse(mouse::Event::CursorMoved { position: at }), at)
}

/// The wheel turns by `lines` at `at`.
pub fn wheel(at: Point, lines: f32) -> Step {
    (
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: lines },
        }),
        at,
    )
}

/// Esc is pressed with the cursor at `at`; `repeat`: it is held and comes again.
pub fn escape(at: Point, repeat: bool) -> Step {
    use iced::keyboard::{self, Key, key};
    let named = Key::Named(key::Named::Escape);
    let event = keyboard::Event::KeyPressed {
        key: named.clone(),
        modified_key: named,
        physical_key: key::Physical::Code(key::Code::Escape),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
        text: None,
        repeat,
    };
    (Event::Keyboard(event), at)
}

/// Shift, Ctrl and Alt are now `modifiers`.
pub fn modifiers(at: Point, modifiers: iced::keyboard::Modifiers) -> Step {
    (
        Event::Keyboard(iced::keyboard::Event::ModifiersChanged(modifiers)),
        at,
    )
}

/// The window is no longer the active one: the button may come up in another window.
pub fn unfocused(at: Point) -> Step {
    (Event::Window(window::Event::Unfocused), at)
}

/// Runs `steps` on the element in a window of size `room` and returns its messages.
pub fn run<M>(view: Element<'static, M>, room: Size, steps: &[Step]) -> Vec<M> {
    run_taken(view, room, steps).0
}

/// Runs `steps` like [`run`]; beside the messages, whether the element took each event for itself
/// (an event it did not take goes on to the window).
pub fn run_taken<M>(view: Element<'static, M>, room: Size, steps: &[Step]) -> (Vec<M>, Vec<bool>) {
    let mut renderer = block_on(<Renderer as Headless>::new(
        super::FONT,
        crate::standard::text(crate::standard::scale::TEXT_SM).into(),
        Some("tiny-skia"),
    ))
    .expect("tiny-skia");
    motion::freeze_now();
    let mut ui = UserInterface::build(view, room, Cache::default(), &mut renderer);
    let mut messages = Vec::new();
    let redraw = Event::Window(window::Event::RedrawRequested(motion::now()));
    let _ = ui.update(
        &[redraw],
        mouse::Cursor::Unavailable,
        &mut renderer,
        &mut clipboard::Null,
        &mut messages,
    );
    let mut taken = Vec::new();
    for (event, at) in steps {
        let (_, statuses) = ui.update(
            std::slice::from_ref(event),
            mouse::Cursor::Available(*at),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        taken.push(statuses.contains(&iced::event::Status::Captured));
    }
    let style = Style {
        text_color: crate::theme::text(),
    };
    ui.draw(
        &mut renderer,
        &iced::Theme::Dark,
        &style,
        mouse::Cursor::Unavailable,
    );
    motion::freeze(None);
    (messages, taken)
}

/// One action after a wait: the window clock moves on by the duration, then the event comes.
pub type Timed = (std::time::Duration, Step);

/// Runs `steps` like [`run`], with a frame after each (so a timer set by a part can fire), and
/// returns the texts on the screen after each step: the element's own and those of its overlays,
/// such as an open tip.
pub fn texts_run<M>(view: Element<'static, M>, room: Size, steps: &[Timed]) -> Vec<Vec<String>> {
    use iced_test::core::widget::Operation;

    struct Texts(Vec<String>);
    impl Operation for Texts {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn text(&mut self, _id: Option<&iced::widget::Id>, _bounds: iced::Rectangle, text: &str) {
            self.0.push(text.to_owned());
        }
    }

    let mut renderer = block_on(<Renderer as Headless>::new(
        super::FONT,
        crate::standard::text(crate::standard::scale::TEXT_SM).into(),
        Some("tiny-skia"),
    ))
    .expect("tiny-skia");
    motion::freeze_now();
    let mut ui = UserInterface::build(view, room, Cache::default(), &mut renderer);
    let mut messages = Vec::new();
    let mut seen = Vec::new();
    for (wait, (event, at)) in steps {
        motion::advance(*wait);
        let cursor = mouse::Cursor::Available(*at);
        let redraw = Event::Window(window::Event::RedrawRequested(motion::now()));
        for event in [event.clone(), redraw] {
            let _ = ui.update(
                std::slice::from_ref(&event),
                cursor,
                &mut renderer,
                &mut clipboard::Null,
                &mut messages,
            );
        }
        let mut texts = Texts(Vec::new());
        ui.operate(&renderer, &mut texts);
        seen.push(texts.0);
    }
    motion::freeze(None);
    seen
}
