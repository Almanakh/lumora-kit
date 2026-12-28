//! The window body: what lies under the header, panels and status bar: the desk of a sheet of material,
//! or a flat window color. The desk is a small picture stretched over the window, built once per look,
//! and a frame only places it.
//!
//! The body also keeps the sheet of the window ([`cast`]): it knows how large the window is and is drawn
//! before every panel. A thread draws one window body.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::widget::stack;
use iced::{Element, Event, Length, Rectangle, Size, mouse, window};

use super::cast::{self, Cast};
use super::scheme as look;

/// `content` on a window body made of the look's material.
pub fn body<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    under(content, None)
}

/// [`body`] of a window that is about to change its look to one with the material `coming`: the
/// look in force stays as it is while the sheet of the new one is painted, then `ready` comes, once.
/// Change the look on it, and the colours and the sheet change in the same frame. Another `coming`
/// stops the work on the one before; without a look to come use [`body`].
pub fn preparing<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    coming: Cast,
    ready: M,
) -> Element<'a, M> {
    under(content, Some((coming, ready)))
}

fn under<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    coming: Option<(Cast, M)>,
) -> Element<'a, M> {
    let (coming, ready) = coming.unzip();
    stack![content.into()]
        .push_under(Element::new(Backdrop { coming, ready }))
        .into()
}

/// Backdrop of the body: stretches over all the space and catches nothing itself.
struct Backdrop<M> {
    coming: Option<Cast>,
    ready: Option<M>,
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Backdrop<M> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn update(
        &mut self,
        _tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            if let Some(wait) = cast::turn(layout.bounds(), self.coming) {
                shell.request_redraw_at(*now + wait);
            }
            // Asked in every frame: with no look to come the kit forgets the last one it told of, and
            // the same look may be chosen again.
            if cast::tell(self.coming)
                && let Some(message) = self.ready.take()
            {
                shell.publish(message);
            }
        }
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        // Without a window a frame may be drawn with no event before it.
        let _ = cast::turn(layout.bounds(), self.coming);
        paint(renderer, layout.bounds());
    }
}

fn paint(renderer: &mut iced::Renderer, b: Rectangle) {
    let (cast, base) = look::with(|look| (look.palette.cast, look.materials.base));
    let fill = match cast {
        Some(cast) => match cast::lay(renderer, b) {
            Some(desk) => return lumora_fx::surface::stretch(renderer, desk, b),
            None => cast::tone(cast.desk.tone),
        },
        None => base,
    };
    let flat = renderer::Quad {
        bounds: b,
        ..renderer::Quad::default()
    };
    renderer::Renderer::fill_quad(renderer, flat, fill);
}
