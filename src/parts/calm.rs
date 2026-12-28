//! A "calm trouble line": a 2 px yellow (`warning`) edge, a background of the panel tinted
//! yellow, 11 px text, the action as underlined text on the right ("Find…"). Not a framed
//! chip: the trouble is told in one line and the window does not shout.

use iced::widget::{container, row, space, text};
use iced::{Alignment, Background, Border, Element, Fill};

use crate::theme;

/// Background of the line: the panel with a yellow tint.
pub fn tint() -> iced::Color {
    theme::mix(theme::panel(), theme::warning(), 0.045)
}

/// Edge of the line: 2 px in `warning`, fitted to the line's background (graphics need 3 : 1;
/// plain yellow on a light yellow ground falls well short).
fn edge(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(edge_colour())),
        ..container::Style::default()
    }
}

/// The colour of the edge: warning fitted to the tint (the browser sample's `--calm-edge`).
pub fn edge_colour() -> iced::Color {
    crate::ink::fit(theme::warning(), &[tint()], crate::ink::GRAPHIC_MIN)
}

/// The colour of the words: the text fitted to the tint (the browser sample's `--calm-text`).
pub fn text_colour() -> iced::Color {
    crate::ink::fit(theme::text(), &[tint()], crate::ink::TEXT_MIN)
}

/// Background of the line: the panel with a yellow tint, radius 4 on the right.
fn body(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(tint())),
        text_color: Some(text_colour()),
        border: Border {
            radius: iced::border::Radius::default()
                .top_right(crate::standard::LIST_ROW.live_r())
                .bottom_right(crate::standard::LIST_ROW.live_r()),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// The line around any content `content`: edge and background come from `Look`, the same for
/// every "calm line", so no caller keeps its own dark fill that turns into a slab on a light
/// theme.
pub fn framed<'a, Message: 'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    row![
        container(space())
            .width(crate::standard::scale::SPACE_0_5)
            .height(Fill)
            .style(edge),
        container(content).padding([6, 10]).width(Fill).style(body),
    ]
    .height(iced::Length::Shrink)
    .into()
}

/// The line: `said` and, if there is one, an action as underlined text on the right.
pub fn line<'a, Message: Clone + 'static>(
    said: String,
    action: Option<(&'static str, Message)>,
) -> Element<'a, Message> {
    let mut content = row![
        text(said).size(crate::standard::text(crate::standard::scale::TEXT_SM)),
        space().width(Fill)
    ]
    .spacing(crate::standard::scale::SPACE_2)
    .align_y(Alignment::Center);
    if let Some((words, message)) = action {
        content = content.push(super::link::inline(
            words.to_owned(),
            crate::standard::text(crate::standard::scale::TEXT_SM),
            message,
        ));
    }
    framed(content)
}
