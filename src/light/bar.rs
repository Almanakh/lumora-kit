//! A role bar with light: a 3 px bar of the role color next to the name of a pad
//! or a sound. The light is the bar's own halo:
//! `0 0 (2px + lv·12px)·Glow rgba(rc, .8·Glow)`, where `lv` is the flash share.
//! In dark themes a hit makes the bar 1 + 0.35·`lv` times brighter; in the Light
//! theme the bar color is not lightened and only a soft colored shadow shines
//! (a pale bar on a light background would fade out). The halo goes through
//! [`halo_quad`](super::halo_quad) and its strength through
//! [`strength`](super::strength): at Glow 0 there is no halo.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Tree, Widget};
use iced::{Background, Border, Color, Element, Length, Rectangle, Renderer, Size, Theme, mouse};

use super::{alpha, brighter, halo_quad, strength};
use crate::{motion, scheme as look};

/// Width of the bar.
pub const WIDTH: f32 = 3.0;
/// Corner radius of the bar.
fn radius() -> f32 {
    crate::standard::Radius::Mark.live()
}
/// Halo at rest and the addition at full flash, px at Glow 100 %.
const REST_BLUR: f32 = 2.0;
const HIT_BLUR: f32 = 12.0;
/// Halo strength at Glow 100 %.
const PEAK: f32 = 0.8;
/// Extra brightness on a hit.
const HIT: f32 = 0.35;

/// A bar `height` tall in role color `colour` at flash step `flash`
/// (the program's step flash; 0…[`super::FLASHES`]).
pub fn role_bar<'a, M: 'a>(colour: Color, height: f32, flash: u8) -> Element<'a, M> {
    Element::new(RoleBar {
        colour,
        height,
        flash,
    })
}

struct RoleBar {
    colour: Color,
    height: f32,
    flash: u8,
}

impl<M> Widget<M, Theme, Renderer> for RoleBar {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(WIDTH), Length::Fixed(self.height))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(Size::new(WIDTH, self.height))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let glow = look::with(|look| look.choice.glow);
        let share = if motion::enabled() {
            super::flash_share(self.flash)
        } else {
            0.0
        };
        let bounds = layout.bounds();
        let gk = f32::from(glow) / 100.0;
        halo_quad(
            renderer,
            bounds,
            radius(),
            (REST_BLUR + HIT_BLUR * share) * gk,
            alpha(self.colour, strength(PEAK, 1.0, glow)),
        );
        // The flash of a hit is light: its share follows Glow in every theme, none at Glow 0.
        let fill = brighter(self.colour, 1.0 + HIT * share * gk);
        renderer.fill_quad(
            Quad {
                bounds,
                border: Border {
                    radius: radius().into(),
                    ..Border::default()
                },
                ..Quad::default()
            },
            Background::Color(fill),
        );
    }
}
