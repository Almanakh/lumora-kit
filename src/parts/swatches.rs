//! Token swatches: each colour of the look as a plate with its name. Translucent ones
//! (`hair`, `hover`) lie on `raise`, as a person sees them.

use iced::widget::{column, container, text};
use iced::{Border, Color, Element, Length, Theme};

use crate::scheme as look;

/// A plate of colour `color` with the label `name` below it.
pub fn swatch<'a, M: 'a>(name: &'static str, color: Color) -> Element<'a, M> {
    let (raise, t3, radius, ring) = look::with(|look| {
        (
            look.materials.raise,
            look.materials.t3,
            look.shape.key,
            look.materials.hair_strong,
        )
    });
    let chip = container(text(""))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_: &Theme| container::Style {
            background: Some(color.into()),
            border: Border {
                radius: radius.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });
    column![
        container(chip)
            .width(Length::Fill)
            .height(crate::standard::ROW_CONTROL)
            .style(move |_: &Theme| container::Style {
                background: Some(raise.into()),
                border: Border {
                    color: ring,
                    width: crate::standard::hair(),
                    radius: radius.into(),
                },
                ..container::Style::default()
            }),
        text(name)
            .size(crate::standard::text(crate::standard::scale::TEXT_XS))
            .color(t3),
    ]
    .spacing(crate::standard::scale::SPACE_0_5)
    .width(Length::Fill)
    .into()
}
