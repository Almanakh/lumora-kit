//! Frosted glass: a plate that lets what is under it through, out of focus, and keeps its words readable
//! over anything.
//!
//! ```ignore
//! // .plate { backdrop-filter: blur(12px) saturate(1.5); background: rgb(… / 70%); border: 1px solid … }
//! stack![picture, glass(text("Over a picture")).padding(scale::SPACE_3)]
//! ```
//!
//! It is a [`frame`] with its look told already, so it takes every word of one:
//! another `.radius(…)`, a `.shadow(…)`, a `.backdrop(…)` of its own.
//!
//! This part needs `lumora-iced`: iced itself cannot see what it has drawn.

use iced::{Color, Element, Filter};

use crate::blend::Mode;
use crate::ink::{TEXT_MIN, contrast};
use crate::light;
use crate::parts::frame::{Framed, Line, frame};
use crate::standard::scale;
use crate::theme;

/// How far what is under the glass goes out of focus (`backdrop-blur-md`).
const BLUR: f32 = 12.0;
/// How much stronger its colours are: the ground over them takes strength away (`backdrop-saturate-150`).
const SATURATION: f32 = 1.5;
/// The least of the glass itself: less of it is a window and not a plate.
const LEAST: f32 = 0.6;

/// A plate of frosted glass around `content`. How much of the theme's panel is in it is found so that common
/// words keep a contrast of 4.5 over white and over black.
#[doc(alias(
    "backdrop-filter",
    "backdrop-blur",
    "frosted",
    "acrylic",
    "glassmorphism"
))]
pub fn glass<'a, M>(content: impl Into<Element<'a, M>>) -> Framed<'a, M> {
    frame(content)
        .backdrop(Filter::NONE.blur(BLUR).saturate(SATURATION))
        .background(light::alpha(theme::panel(), body()))
        .border(Line::Solid, 1.0, theme::edge_color())
        .radius(scale::ROUNDED_LG)
        .color(theme::text())
}

/// How much of the panel is in the glass of this theme: the least with which its words are read over
/// anything, or all of it.
fn body() -> f32 {
    let (panel, words) = (theme::panel(), theme::text());
    let read = |share: f32| {
        [Color::BLACK, Color::WHITE]
            .into_iter()
            .all(|under| contrast(words, on(under, panel, share)) >= TEXT_MIN)
    };
    (0..=8_u8)
        .map(|step| LEAST + f32::from(step) * 0.05)
        .find(|share| read(*share))
        .unwrap_or(1.0)
}

/// The ground of the words: `share` of the panel over `under`.
fn on(under: Color, panel: Color, share: f32) -> Color {
    Mode::Normal.color(under, light::alpha(panel, share))
}

#[cfg(test)]
mod tests {
    use iced::widget::{container, row, space, stack};
    use iced::{Length, Size};

    use super::*;
    use crate::testing::{self, Choice, Theme, pixels};

    const ROOM: Size = Size::new(192.0, 48.0);

    /// Stripes four points wide with a plate over all of them but the first twelve.
    fn view(plate: Framed<'static, ()>) -> Element<'static, ()> {
        let stripe = |at: usize| {
            let ink = if at % 2 == 0 {
                Color::BLACK
            } else {
                Color::WHITE
            };
            container(space().width(4).height(ROOM.height))
                .style(move |_| ink.into())
                .into()
        };
        let over = row![
            space().width(48),
            plate.width(Length::Fill).height(Length::Fill)
        ];
        stack![row((0..48).map(stripe)), over].into()
    }

    /// The darkest and the lightest red in the middle line of `view`, between `from` and `to`.
    fn spread(shown: &[u8], from: usize, to: usize) -> (u8, u8) {
        let line = 24 * ROOM.width as usize;
        let reds = (from..to).map(|x| shown[(line + x) * 4]);
        reds.fold((u8::MAX, 0), |(low, high), red| {
            (low.min(red), high.max(red))
        })
    }

    /// Through the glass stripes are one even tone; beside it they are as they were. The edges of the glass
    /// have only one side to take from, so the middle is looked at.
    #[test]
    fn what_is_under_the_glass_is_out_of_focus() {
        let shown = pixels(view(glass(space())), ROOM, 1.0);
        assert_eq!(spread(&shown, 0, 40), (0, 255));
        let (low, high) = spread(&shown, 96, 144);
        assert!(high - low <= 2, "{low}..{high}");
    }

    /// In every sample the words on the glass are read over black and over white.
    #[test]
    fn words_on_the_glass_are_read_over_anything() {
        for theme in Theme::EVERY {
            testing::update(|choice| {
                *choice = Choice {
                    theme,
                    ..Choice::default()
                };
            });
            let body = body();
            assert!((LEAST..=1.0).contains(&body), "{body}");
            for under in [Color::BLACK, Color::WHITE] {
                let ground = on(under, theme::panel(), body);
                let found = contrast(theme::text(), ground);
                assert!(found >= TEXT_MIN, "{theme:?} over {under:?}: {found}");
            }
        }
    }
}
