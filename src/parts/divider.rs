//! A divider: the thin line between two groups of rows of a form or a panel, with a step of air
//! above and below it.

use iced::widget::{container, rule};
use iced::{Element, Length};

use crate::scheme as look;
use crate::standard::scale;

/// A horizontal line across the room it is given.
#[doc(alias("separator", "hr"))]
pub fn divider<'a, M: 'a>() -> Element<'a, M> {
    let colour = look::with(|look| look.materials.hair);
    container(
        rule::horizontal(scale::SPACE_PX).style(move |_| rule::Style {
            color: colour,
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        }),
    )
    .width(Length::Fill)
    .padding([scale::SPACE_1, 0.0])
    .into()
}

/// How strong a line between two places is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    /// The border between panels and strips (`edge`).
    Edge,
    /// A line between sections inside a panel: `soft_rule` where the theme sets one (a line the
    /// grain of its material would hide), otherwise `edge_soft`.
    Soft,
}

impl Weight {
    /// The colour of the line in the current look.
    pub fn colour(self) -> iced::Color {
        look::with(|look| match self {
            Self::Edge => look.colors.edge,
            Self::Soft => look.colors.soft_rule.unwrap_or(look.colors.edge_soft),
        })
    }

    fn style(self) -> impl Fn(&iced::Theme) -> rule::Style {
        let color = self.colour();
        move |_| rule::Style {
            color,
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        }
    }
}

/// A horizontal line of `weight` right against what is above and below it, with no air: the
/// border of a strip, the line under a head (a window once drew these as raw `rule`s).
pub fn line<'a, M: 'a>(weight: Weight) -> Element<'a, M> {
    rule::horizontal(scale::SPACE_PX)
        .style(weight.style())
        .into()
}

/// An upright line of `weight` across the height it is given, with no air: a separator inside a
/// row.
pub fn upright<'a, M: 'a>(weight: Weight) -> Element<'a, M> {
    rule::vertical(scale::SPACE_PX).style(weight.style()).into()
}

/// The width of the stroke beside words that need a look.
pub const STROKE_W: f32 = scale::SPACE_PX + scale::SPACE_0_5;

/// An upright stroke of a colour that says something, `width` wide across the height it is given:
/// beside words that need a look ([`STROKE_W`]), a position over a picture. A line that only
/// separates is [`upright`].
pub fn stroke<'a, M: 'a>(colour: iced::Color, width: f32) -> Element<'a, M> {
    container(iced::widget::Space::new().width(width).height(Length::Fill))
        .style(move |_| container::Style {
            background: Some(colour.into()),
            ..container::Style::default()
        })
        .into()
}

#[cfg(test)]
mod tests {
    use iced::advanced::{layout, widget::Tree};
    use iced::{Element, Size};

    use super::*;

    #[test]
    fn it_is_one_line_with_a_step_of_air_on_each_side() {
        let mut part: Element<'static, ()> = divider();
        let renderer = iced::futures::executor::block_on(
            <iced::Renderer as iced_test::core::renderer::Headless>::new(
                iced::Font::DEFAULT,
                iced::Pixels(crate::standard::text(scale::TEXT_SM)),
                Some("tiny-skia"),
            ),
        )
        .expect("a renderer without a window");
        let mut tree = Tree::new(&part);
        let size = part
            .as_widget_mut()
            .layout(
                &mut tree,
                &renderer,
                &layout::Limits::new(Size::ZERO, Size::new(200.0, 100.0)),
            )
            .size();
        assert_eq!(
            size,
            Size::new(200.0, 2.0 * scale::SPACE_1 + scale::SPACE_PX)
        );
    }
}
