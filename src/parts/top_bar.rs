//! The top bar has no plate of its own: its groups (file, run, time, modes, commands, help) stand
//! right on the ground of the window, as the status line at its foot does, and gaps set them
//! apart. A plate is only under what is on (`key::Key::checked`).
//!
//! Sizes follow the density scale: the bar is 40, the row of groups 32 in the middle
//! (margins of 4), buttons 24, gap 4.

use iced::widget::{Row, container};
use iced::{Alignment, Element, Length, Theme};

use crate::scheme as look;

/// Height of the whole bar: the body and 4 of margin above and below, 40.
pub const HEIGHT: f32 = BODY_H + 2.0 * crate::standard::scale::SPACE_1;
/// Height of the body, 32.
pub const BODY_H: f32 = crate::standard::ROW_TRACK;
/// Margin around the body in the bar: (40 − 32) / 2 = 4.
pub const MARGIN: f32 = (HEIGHT - BODY_H) / 2.0;
/// Padding inside the body, left and right: a 24 button stands as far from the edge as from the top and bottom.
pub const BODY_PAD: f32 = crate::standard::scale::SPACE_1;
/// Gap between the keys of a group.
pub const KEY_GAP: f32 = crate::standard::BUTTON.gap;
/// From a group to a rule and from the rule to the next group.
pub const SPLIT_GAP: f32 = crate::standard::scale::SPACE_2;
/// Gap before the sound group (output meter and a device tag), without a rule: a rule next to a
/// silent meter read like "| ‖", three lines in a row.
pub const SOUND_GAP: f32 = crate::standard::scale::SPACE_3;
/// Height of the rule between groups: half the body, it separates without cutting the bar.
pub(crate) const RULE_H: f32 = crate::standard::scale::SPACE_4;

/// The body: a row of 32 across the full width in the middle of the 40 bar, `content` centred
/// vertically, with nothing painted under it.
pub fn body<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    container(
        container(content)
            .padding([0.0, BODY_PAD])
            .width(Length::Fill)
            .center_y(BODY_H),
    )
    .padding(MARGIN)
    .width(Length::Fill)
    .height(HEIGHT)
    .into()
}

/// The strip of the bar at the head of a window, [`HEIGHT`] high: the ground the status line at the
/// foot has. It is as wide as `content`.
pub fn strip<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    container(content)
        .height(HEIGHT)
        .style(|_: &Theme| container::Style {
            // On a window that lies on its scene it has none of its own.
            background: (!crate::light::world::is_grounded())
                .then(|| crate::theme::activity().into()),
            text_color: Some(crate::theme::text()),
            ..container::Style::default()
        })
        .into()
}

/// A group of keys without a frame of its own: just a gap of 4.
pub fn group<'a, M: 'a>(keys: impl IntoIterator<Item = Element<'a, M>>) -> Element<'a, M> {
    Row::with_children(keys)
        .spacing(crate::standard::BUTTON.live().gap)
        .align_y(Alignment::Center)
        .into()
}

/// A rule between groups: a whole screen pixel at any scale (`Shape::hairline`), colour
/// `hair_strong`, like the rules between the cells of a readout.
pub fn rule<'a, M: 'a>() -> Element<'a, M> {
    let color = look::with(|look| look.materials.hair_strong);
    crate::finish::hairline(color, RULE_H, true)
}

/// A pressable label in the bar without a plate (for example a device tag): text only at rest,
/// a key fill (`materials.hover`) with the key radius under the mouse and on press; height is the
/// 24 button of the scale, padding 8.
pub fn flat_press<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    on_press: M,
) -> Element<'a, M> {
    let (hover, radius) = look::with(|look| (look.materials.hover, look.shape.key));
    let button = iced::widget::button(
        container(content)
            .height(crate::standard::ROW_CONTROL)
            .center_y(crate::standard::ROW_CONTROL),
    )
    .padding([0.0, crate::standard::scale::SPACE_2])
    .on_press(on_press.clone())
    .style(move |_: &Theme, status| iced::widget::button::Style {
        background: matches!(
            status,
            iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
        )
        .then(|| hover.into()),
        border: iced::Border {
            radius: radius.into(),
            ..iced::Border::default()
        },
        ..iced::widget::button::Style::default()
    });
    crate::focus::quiet(button, Some(on_press), radius, iced::Padding::ZERO)
}

/// A row of groups: [`Piece::Rule`] draws a rule between neighbours, and every piece is
/// `SPLIT_GAP` apart, so the step is the same everywhere: 8, rule, 8 or just 8.
pub fn line<'a, M: 'a>(pieces: impl IntoIterator<Item = Piece<'a, M>>) -> Element<'a, M> {
    let children = pieces.into_iter().map(|piece| match piece {
        Piece::Group(element) => element,
        Piece::Rule => rule(),
    });
    Row::with_children(children)
        .spacing(SPLIT_GAP)
        .align_y(Alignment::Center)
        .into()
}

/// A piece of the row built by [`line()`]: a group or a rule.
#[non_exhaustive]
pub enum Piece<'a, M> {
    /// A group of keys or other controls.
    Group(Element<'a, M>),
    /// A thin rule between groups.
    Rule,
}

impl<'a, M: 'a, E: Into<Element<'a, M>>> From<E> for Piece<'a, M> {
    fn from(element: E) -> Self {
        Self::Group(element.into())
    }
}
