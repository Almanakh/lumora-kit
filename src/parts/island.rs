//! An island: a matte panel on the page. Shape, corners, a one-screen-pixel outline
//! and a soft shadow downward come from the kit's surface (`surface`); on top a light
//! bevel follows the rounding exactly (canvas `edge::TopEdge`), and it too draws only
//! inside the shape.

use iced::widget::{canvas, stack};
use iced::{Element, Length};

use super::surface::{self, island_skin};
use crate::edge::{Band, TopEdge};
use crate::scheme::{self as look, Shape};
use crate::style::{Case, Part, State};
use crate::theme::palette::Materials;

/// The island fills the space it is given; whoever places it sets the size.
#[doc(alias("block", "box"))]
pub fn island<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    island_state(content, false)
}

/// An island where the work is now (focus): outline in the selection colour.
pub(crate) fn island_state<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    focused: bool,
) -> Element<'a, M> {
    island_padded(content, focused, 0.0)
}

/// An island with a padding as in CSS (`p-3` is 12): the room off the rounded corner is part of
/// it (`surface::offsets`).
pub fn island_padded<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    focused: bool,
    pad: impl Into<iced::Padding>,
) -> Element<'a, M> {
    let edge = look::with(|look| {
        let state = if focused { State::On } else { State::Rest };
        TopEdge {
            bands: Case::from(Part::Island)
                .top(look, state)
                .map(|color| Band { inset: 0.0, color })
                .into_iter()
                .collect(),
            ..edge(&look.materials, look.shape, look.choice.scale)
        }
    });
    stack![
        surface::padded(
            iced::widget::container(content)
                .width(Length::Fill)
                .height(Length::Fill),
            island_skin(focused, true),
            pad,
        ),
        canvas(edge).width(Length::Fill).height(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Light bevel on top: one stripe on the very edge of the shape, over the rim, as
/// `inset-shadow-2xs` over `ring-1` in CSS.
pub fn edge(materials: &Materials, shape: Shape, scale: f32) -> TopEdge {
    let ring = Shape::hairline(scale);
    TopEdge {
        origin: 0.0,
        radius: shape.island + ring,
        bands: vec![Band {
            inset: 0.0,
            color: materials.island_edge,
        }],
        width: ring,
    }
}

#[cfg(test)]
mod tests {
    use iced::widget::{Space, container};
    use iced::{Color, Size};

    use super::*;
    use crate::testing as frame;
    use crate::testing as look;
    use crate::testing::Choice;

    fn rgb(color: Color) -> [u8; 3] {
        [color.r, color.g, color.b].map(|c| (c * 255.0).round() as u8)
    }

    fn near(a: [u8; 3], b: [u8; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 2)
    }

    /// The island outline is a whole number of screen pixels at 100, 125, 150 and 200 %:
    /// clean page to the left of it, `raise` right after, with no halftones, and the
    /// colour does not change along the height of the straight edge.
    #[test]
    fn the_ring_is_whole_device_pixels_at_every_scale() {
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            let look = crate::testing::build(Choice {
                scale,
                ..Choice::default()
            });
            let m = look.materials;
            let ring = Shape::hairline(scale);
            let page = m.base;
            look::update(|now| {
                *now = Choice {
                    scale,
                    ..Choice::default()
                }
            });
            let view: Element<'_, ()> = container(surface::surface(
                Space::new().width(Length::Fill).height(Length::Fill),
                island_skin(false, false),
            ))
            .padding(4)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_: &iced::Theme| container::Style {
                background: Some(page.into()),
                ..container::Style::default()
            })
            .into();
            let size = Size::new(64.0, 64.0);
            let rgba = frame::pixels(view, size, scale);
            look::update(|now| *now = Choice::default());
            let width = (size.width * scale).round() as usize;
            let at = |x: usize, y: usize| {
                let from = (y * width + x) * 4;
                [rgba[from], rgba[from + 1], rgba[from + 2]]
            };
            let left = (4.0 * scale).round() as usize;
            let device_ring = (ring * scale).round() as usize;
            // Whole device pixels rounded down, as a browser snaps a 1px border.
            assert_eq!(device_ring, scale.floor().max(1.0) as usize);
            let top = (size.height * scale / 2.0) as usize;
            let rows = (top - 4)..(top + 4);
            assert!(
                near(at(left - 1, top), rgb(page)),
                "{scale}: left of the outline is not the page: {:?}",
                at(left - 1, top)
            );
            assert!(
                near(at(left + device_ring, top), rgb(m.raise)),
                "{scale}: past the outline is not raise: {:?}",
                at(left + device_ring, top)
            );
            for column in left..left + device_ring {
                let first = at(column, rows.start);
                assert!(
                    !near(first, rgb(page)),
                    "{scale}: column {column} of the outline cannot be told from the page"
                );
                for y in rows.clone() {
                    assert_eq!(
                        at(column, y),
                        first,
                        "{scale}: the outline flickers along the height"
                    );
                }
            }
        }
    }

    /// At any scale the island has the same size: the outline width in logical
    /// pixels is chosen to be a whole number of screen pixels.
    #[test]
    fn the_hairline_is_never_thinner_than_one_device_pixel() {
        for scale in [0.75_f32, 1.0, 1.25, 1.5, 1.75, 2.0, 3.0] {
            let device = Shape::hairline(scale) * scale;
            assert!(device >= 0.999, "{scale}: {device}");
            assert!((device - device.round()).abs() < 1e-4, "{scale}: {device}");
        }
    }
}
