//! Tests of parts whose content a layout builds anew after the redraw event, as a panel does each
//! frame while a card slides in it: the frame is drawn before iced tells the new widget its state.

use iced::advanced::widget::Tree;
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, renderer};
use iced::widget::{responsive, stack};
use iced::{Element, Event, Length, Rectangle, Size, Theme, window};

use crate::icon::Icon;
use crate::parts::choice_card::{Face, choice_card};
use crate::parts::{check, chevron, controls, field, key, lamp, link, readout, tab, word};

/// Asks for a new layout on every redraw, as a card that slides does.
struct Slides;

impl Widget<(), Theme, iced::Renderer> for Slides {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        _: &mut Tree,
        _: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn update(
        &mut self,
        _: &mut Tree,
        event: &Event,
        _: Layout<'_>,
        _: mouse::Cursor,
        _: &iced::Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, ()>,
        _: &Rectangle,
    ) {
        if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
            shell.invalidate_layout();
        }
    }

    fn draw(
        &self,
        _: &Tree,
        _: &mut iced::Renderer,
        _: &Theme,
        _: &renderer::Style,
        _: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
    }
}

/// A live part and its name for the message.
type Named = (&'static str, fn() -> Element<'static, ()>);

fn parts() -> Vec<Named> {
    vec![
        ("switch", || controls::switch(true).on_toggle(|_| ()).into()),
        ("check", || check::check(true, "Wrap", |_| ()).into()),
        ("field", || {
            field::field("Name", "Second").on_input(|_| ()).into()
        }),
        ("board field", || {
            readout::field("number", "120").on_input(|_| ()).into()
        }),
        ("slider", || {
            controls::slider(0.0..=1.0, 0.5, |_: f32| ()).into()
        }),
        ("card", || {
            choice_card("Third", Face::Template { selected: true }, ()).into()
        }),
        ("link", || link::link_button("Open", 12.0, ())),
        ("bare", || link::bare_button("Open", ())),
        ("disclosure", || {
            chevron::disclosure("More", 12.0, false, ())
        }),
        ("key", || key::key(Icon::CLOSE).on_press(()).into()),
        ("word", || word::word("Save").on_press(()).into()),
        ("tab", || tab::text("First", true).on_press(()).into()),
        ("lamp", || {
            lamp::lamp(true, crate::theme::text()).on_press(()).into()
        }),
    ]
}

/// A live part whose content is built anew by the layout of this very frame looks as it does at rest,
/// not switched off: a switch does not go pale while a card slides beside it.
#[test]
fn a_part_rebuilt_in_the_frame_is_not_drawn_switched_off() {
    let size = Size::new(200.0, 48.0);
    let mut wrong = Vec::new();
    for (name, part) in parts() {
        let still = crate::testing::pixels(stack![responsive(move |_| part())].into(), size, 1.0);
        let slides = crate::testing::pixels(
            stack![responsive(move |_| part()), Element::new(Slides)].into(),
            size,
            1.0,
        );
        if still != slides {
            wrong.push(name);
        }
    }
    assert!(wrong.is_empty(), "drawn as switched off: {wrong:?}");
}
