//! A hover area: any content with the hover plate of a kit key under the mouse and its press layer
//! while held, and a hand cursor — for a place that answers the mouse with gestures of its own (a
//! name that opens on release, is renamed on a double click, is dragged to reorder). Every mouse
//! event goes on to the content: the area only shows that the place can be pressed.

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::{Border, Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse};

use crate::scheme as look;
use crate::state::{self, Spot, Status};

/// A hover area around `content`, with the corner of a kit button.
pub fn area<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Area<'a, M> {
    Area {
        content: content.into(),
        radius: crate::standard::BUTTON.live_r(),
        disabled: false,
        status: None,
    }
}

/// See [`area`].
pub struct Area<'a, M> {
    content: Element<'a, M>,
    radius: f32,
    disabled: bool,
    status: Option<Status>,
}

impl<'a, M> Area<'a, M> {
    /// The corner of the plate (a key's own corner where the area holds a key-sized place).
    #[must_use]
    pub fn radius(self, radius: f32) -> Self {
        Self { radius, ..self }
    }

    /// No plate and no hand: the place does nothing now. Events still go to the content.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        Self { disabled, ..self }
    }

    /// Show in state `status` without a mouse (catalogues, reference frames).
    #[must_use]
    pub fn status(self, status: Status) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }
}

/// The live state: under the mouse, and the left button went down inside and is still held.
#[derive(Debug, Default)]
struct Live {
    hover: bool,
    pressed: bool,
}

impl<M> Widget<M, Theme, Renderer> for Area<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Live>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Live::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        // The area looks first and passes everything on: it never captures an event.
        let live = tree.state.downcast_mut::<Live>();
        let over = cursor.is_over(layout.bounds());
        let before = (live.hover, live.pressed);
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if over => {
                live.pressed = true;
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                live.pressed = false;
            }
            Event::Mouse(mouse::Event::CursorLeft) => live.hover = false,
            _ => {}
        }
        if matches!(event, Event::Mouse(mouse::Event::CursorMoved { .. })) {
            live.hover = over;
        }
        if before != (live.hover, live.pressed) {
            shell.request_redraw();
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let own = self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        );
        if own != mouse::Interaction::None || self.disabled || !cursor.is_over(layout.bounds()) {
            return own;
        }
        mouse::Interaction::Pointer
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let live = tree.state.downcast_ref::<Live>();
        let status = match self.status {
            Some(status) if !self.disabled => status,
            _ => Status::of(
                !self.disabled,
                live.hover && cursor.is_over(layout.bounds()),
                live.pressed,
            ),
        };
        if status.is_hovered() {
            let bounds = layout.bounds();
            let quad = Quad {
                bounds,
                border: Border {
                    radius: self.radius.into(),
                    ..Border::default()
                },
                ..Quad::default()
            };
            look::with(|look| {
                // The tone of a kit key: its hover plate, and the press layer of the held circle.
                renderer.fill_quad(quad, state::hover_layer(look, &Spot::Tray.rests(look)));
                if status == Status::Pressed {
                    renderer.fill_quad(quad, look.materials.ripple_hold);
                }
            });
        }
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, M: 'a> From<Area<'a, M>> for Element<'a, M> {
    fn from(area: Area<'a, M>) -> Self {
        Element::new(area)
    }
}

#[cfg(test)]
mod tests_plates;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::touch::{press, release, run};
    use iced::widget::{Space, mouse_area};
    use iced::{Point, Size};

    /// The content gets the press: the area does not take it.
    #[test]
    fn a_press_goes_through_to_the_content() {
        let view = Element::from(area(
            mouse_area(Space::new().width(40).height(20)).on_press(7),
        ));
        let at = Point::new(10.0, 10.0);
        assert_eq!(
            run(view, Size::new(40.0, 20.0), &[press(at), release(at)]),
            vec![7]
        );
    }

    /// Held hover and press draw a plate; rest and a disabled area draw none.
    #[test]
    fn the_plate_shows_under_hover_and_press_only() {
        let frame = |status: Status, disabled: bool| {
            crate::testing::pixels(
                Element::<()>::from(
                    area(Space::new().width(20).height(20))
                        .status(status)
                        .disabled(disabled),
                ),
                Size::new(20.0, 20.0),
                1.0,
            )
        };
        let rest = frame(Status::Rest, false);
        let hover = frame(Status::Hover, false);
        let pressed = frame(Status::Pressed, false);
        assert_ne!(rest, hover, "hover draws the plate");
        assert_ne!(hover, pressed, "press adds its layer");
        assert_eq!(
            rest,
            frame(Status::Pressed, true),
            "a disabled area draws nothing"
        );
    }
}
