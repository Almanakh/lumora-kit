//! Glow around a rectangle on a canvas: a note at the moment it is hit
//! (`0 0 22px·Glow rgba(rc, Glow)`).
//!
//! An editor canvas draws its own background, so an iced shadow under it is not
//! visible. The glow is therefore drawn as canvas geometry: 1 px rings outside
//! the shape, each with the Gaussian strength of a blurred rectangle at its
//! distance (σ = 0.577 · blur + 0.5, Skia's rule, as for halos). The rings do not
//! overlap and each blends once, so wgpu and tiny-skia look the same. Rings
//! weaker than half a level of 255 are not drawn. The rings come from `lumora_fx::glow`.

use iced::{Color, Rectangle};

/// The rings are drawn by the effects library.
pub use lumora_fx::glow::{rect_glow, rect_rings};

/// A `box-shadow: 0 0 blur colour` halo around `shape` (corner radius `radius`),
/// made from an iced quad shadow fitted to a Gaussian (see `fit_halo`). The
/// shape itself is transparent: whatever is drawn on top covers it (such as a
/// block on a canvas). For widgets that sit under an editor canvas.
pub(crate) fn halo_quad(
    renderer: &mut iced::Renderer,
    shape: Rectangle,
    radius: f32,
    blur: f32,
    colour: Color,
) {
    use iced::advanced::renderer::{Quad, Renderer as _};
    if blur <= 0.0 || colour.a <= 0.0 {
        return;
    }
    let (strength, b) = super::fit_halo(shape.size(), blur, 0.0, colour.a);
    renderer.fill_quad(
        Quad {
            bounds: shape,
            border: iced::Border {
                radius: radius.into(),
                ..iced::Border::default()
            },
            shadow: iced::Shadow {
                color: Color {
                    a: strength,
                    ..colour
                },
                offset: iced::Vector::ZERO,
                blur_radius: b,
            },
            ..Quad::default()
        },
        iced::Background::Color(Color::TRANSPARENT),
    );
}
