//! Light: the part that switched-on and playing buttons and steps glow with. Drawn by the
//! `kit::light` service: the halo as an iced shadow, the rest on a canvas cached by
//! state. The light spills past the part's edges (the halo) like a CSS shadow: it does
//! not move its neighbours.

use iced::{Color, Element, Size};

use crate::icon::Icon;
use crate::light::{Kind, LampPaint};

/// A lamp as a part of the window.
pub fn lamp<'a, M: 'a>(lamp: LampPaint) -> Element<'a, M> {
    lamp.into()
}

/// A switched-on 30 × 30 button.
pub fn on<'a, M: 'a>(glyph: impl Into<Icon>) -> Element<'a, M> {
    lamp(LampPaint::key(Kind::On, glyph))
}

/// A playing 30 × 30 button.
pub fn playing<'a, M: 'a>(glyph: impl Into<Icon>) -> Element<'a, M> {
    lamp(LampPaint::key(Kind::Playing, glyph))
}

/// A lit cell of colour `colour` of size `size`; `hit` is the flash of a hit.
pub fn step<'a, M: 'a>(size: Size, colour: Color, hit: bool) -> Element<'a, M> {
    lamp(LampPaint::step(size, colour).hit(hit))
}
