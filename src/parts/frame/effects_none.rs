//! The place of `effects.rs` with an iced that cannot draw a part of a window into a picture: a box has no
//! effects, and it is cut along straight lines.

use iced::border::Radius;
use iced::{Rectangle, Renderer, Vector, mouse};

/// The effects of a box: there are none.
#[derive(Debug, Clone, Copy)]
pub(in crate::parts) struct Effects;

#[allow(clippy::unused_self, reason = "the twin of these has what to look at")]
impl Effects {
    pub const NONE: Self = Self;

    #[cfg(feature = "flex")]
    pub fn any(&self) -> bool {
        false
    }

    pub fn cursor(&self, _bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Cursor {
        cursor
    }

    pub fn moved(&self, _bounds: Rectangle) -> Vector {
        Vector::ZERO
    }

    pub fn view(&self, _bounds: Rectangle, viewport: &Rectangle) -> Rectangle {
        *viewport
    }

    pub fn draw(
        &self,
        renderer: &mut Renderer,
        _bounds: Rectangle,
        _radius: Radius,
        viewport: &Rectangle,
        paint: impl FnOnce(&mut Renderer, &Rectangle),
    ) {
        paint(renderer, viewport);
    }
}

pub(super) fn cut(
    renderer: &mut Renderer,
    bounds: Rectangle,
    _radius: Radius,
    viewport: &Rectangle,
    paint: impl FnOnce(&mut Renderer, &Rectangle),
) {
    if let Some(view) = viewport.intersection(&bounds) {
        crate::finish::lifted(renderer, &view, |renderer| paint(renderer, &view));
    }
}
