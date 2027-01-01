//! Buttons without a plate: a text link, a "bare" button highlighted under the
//! mouse, and a chip button (a status tag where the chip itself changes under the
//! mouse). Keeping them in one part defines their shape, corners, states and theme
//! colours in one place instead of restyling in every panel.

use iced::widget::button::{self, Status, Style};
use iced::{Background, Border, Color, Element, Padding, Theme};

pub use crate::outset::sideways;
use crate::state::Tone;
use crate::{focus, theme};

/// A link: no background; colour `TEXT`, `TEXT_FAINT` when disabled. Always underlined
/// (words from [`words`]), under the mouse only the pointer changes to a hand, with no
/// colour or plate: a link inside a sentence is recognised by a sign, not by colour,
/// and blue is for selection and focus.
pub fn link(_theme: &Theme, status: Status) -> Style {
    Style {
        background: None,
        text_color: if matches!(status, Status::Disabled) {
            theme::text_faint()
        } else {
            theme::text()
        },
        ..Style::default()
    }
}

/// What iced says of a button, `live` or not ([`crate::unfold::settled`]).
pub(super) fn settled(status: Status, live: bool) -> Status {
    crate::unfold::settled(status.into(), live).into()
}

/// Width of a star button with its padding: the star and the empty slot without it are equally
/// wide, so the column of names does not jump.
pub const STAR_W: f32 = 18.0;

/// A bare button (icon, star): no border or background; under the mouse and on press a
/// `CONTROL_HOVER` highlight with soft corners; not highlighted when disabled.
/// The icon colour is `TEXT` (`TEXT_FAINT` when disabled), not the iced black. Draw the
/// plate only with at least 2 px of side padding: tight against a word it reads as a
/// seam, not a highlight; an action word should be a [`link`].
///
/// Colours change over 150 ms when the button sits in [`crate::transition::watch`].
pub fn bare(_theme: &Theme, status: Status) -> Style {
    bare_in(theme::control_hover(), status)
}

/// [`bare`] with the plate `fill` under the mouse.
fn bare_in(fill: Color, status: Status) -> Style {
    crate::transition::button_style(status, |status| Style {
        background: status.is_hovered().then_some(Background::Color(fill)),
        text_color: if status.is_enabled() {
            theme::text()
        } else {
            theme::text_faint()
        },
        border: Border {
            radius: crate::standard::LIST_ROW.live_r().into(),
            ..Border::default()
        },
        ..Style::default()
    })
}

/// Side padding of a [`bare_button`]: the least that reads as a plate, not a seam ([`bare`]).
pub(crate) const BARE_PAD: f32 = crate::standard::scale::SPACE_0_5;

/// A bare button around `content` (an icon of its own, a lamp, a star, a quiet word): nothing at
/// rest, the kit's plate under the mouse ([`bare`]), the hand over it; a press sends `on_press`. The
/// plate grows `BARE_PAD` past the content (`outset`): the layout goes
/// by the content, a row of words keeps its width. For a glyph from the kit's icons, use
/// [`key`](super::key::key).
pub fn bare_button<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    on_press: M,
) -> Element<'a, M> {
    bare_button_on_row(content, on_press, theme::control_hover)
}

/// A [`bare_button`] in a row that is lit itself: its plate is `fill`
/// ([`theme::control_hover_on_row`]), which stands out from the row's.
pub(crate) fn bare_button_on_row<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    on_press: M,
    fill: fn() -> Color,
) -> Element<'a, M> {
    let button = crate::transition::watch(
        button::Button::new(content)
            .padding(BARE_PAD)
            .style(move |_, status| bare_in(fill(), settled(status, true)))
            .on_press(on_press.clone()),
    );
    let corner = crate::standard::LIST_ROW.live_r();
    crate::outset::outset(
        focus::quiet(button, Some(on_press), corner, Padding::ZERO),
        BARE_PAD,
    )
}

/// The signal colour of a chip: that of its tone, the quiet words for a neutral one.
fn chip_colour(tone: Tone) -> Color {
    crate::scheme::with(|look| tone.colour(look)).unwrap_or_else(theme::text_dim)
}

/// The words of a chip: its signal colour, or, where that reads worse than 4.5 : 1 on the chip (yellow
/// on a light tint gives 1.8 : 1), that colour moved towards the words of the window just far enough.
pub fn chip_ink(tone: Tone) -> Color {
    // Under the mouse the background is denser (0.20), so readability is measured against that.
    theme::readable(
        chip_colour(tone),
        chip_fill(tone, 0.20),
        crate::ink::TEXT_MIN,
    )
}

/// The background of a chip: a tint of its signal colour over the window, `share` of it.
pub fn chip_fill(tone: Tone, share: f32) -> Color {
    theme::mix(theme::workspace(), chip_colour(tone), share)
}

/// Look of a chip button: the same chip as `theme::chip` (background is a tint of the tag
/// colour over the window background, a rim, radius `crate::standard::CHIP.r()`); under the
/// mouse and on press the chip itself changes, background and rim get denser; no plate under it, no corners sticking out.
/// Switched off, it is at half strength.
pub fn chip_style(tone: Tone) -> impl Fn(&Theme, Status) -> Style {
    move |_theme, status| {
        crate::transition::button_style(status, |status| {
            let color = chip_colour(tone);
            let (fill, edge) = if status.is_hovered() {
                (0.20, 0.60)
            } else {
                (0.12, 0.45)
            };
            Style {
                background: Some(Background::Color(status.dim(chip_fill(tone, fill)))),
                text_color: if status.is_enabled() {
                    chip_ink(tone)
                } else {
                    crate::light::faded(chip_ink(tone))
                },
                border: Border {
                    color: status.dim(theme::mix(theme::workspace(), color, edge)),
                    width: crate::standard::hair(),
                    radius: crate::standard::CHIP.live_r().into(),
                },
                ..Style::default()
            }
        })
    }
}

/// A chip button: the tag `content` in a chip of `tone`; a click sends `on_press`.
pub fn chip<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    tone: Tone,
    on_press: M,
) -> Element<'a, M> {
    chip_stop(chip_button(content, tone, on_press.clone()), on_press)
}

/// A chip button of a given height (for example 16 in a status bar of 20), the tag
/// centred vertically.
pub fn chip_at<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    tone: Tone,
    on_press: M,
    height: f32,
) -> Element<'a, M> {
    let content = iced::widget::container(content).center_y(iced::Length::Fill);
    let button = chip_button(content, tone, on_press.clone())
        .padding([0, 6])
        .height(height);
    chip_stop(button, on_press)
}

/// The button of a chip as a stop of Tab.
fn chip_stop<'a, M: Clone + 'a>(button: button::Button<'a, M>, on_press: M) -> Element<'a, M> {
    let corner = crate::standard::CHIP.live_r();
    let button = crate::transition::watch(button);
    focus::quiet(button, Some(on_press), corner, Padding::ZERO)
}

fn chip_button<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    tone: Tone,
    on_press: M,
) -> button::Button<'a, M> {
    button::Button::new(content)
        .padding([1, 6])
        .style(chip_style(tone))
        .on_press(on_press)
}

/// Link words: underlined, coloured by the button ([`link`]). A disabled
/// link is words without an underline.
pub fn words<'a, M: 'a>(label: &str, size: f32, enabled: bool) -> Element<'a, M> {
    if enabled {
        iced::widget::rich_text([iced::widget::span::<(), _>(label.to_owned()).underline(true)])
            .size(size)
            .wrapping(iced::widget::text::Wrapping::None)
            .into()
    } else {
        iced::widget::text(label.to_owned())
            .size(size)
            .wrapping(iced::widget::text::Wrapping::None)
            .into()
    }
}

/// A link button: words from [`words`], a click sends `on_press`; `None` means disabled.
pub fn link_maybe<'a, M: Clone + 'a>(
    label: &str,
    size: f32,
    on_press: Option<M>,
) -> Element<'a, M> {
    let live = on_press.is_some();
    let button = button::Button::new(words(label, size, live))
        .padding(0)
        .style(move |theme, status| link(theme, settled(status, live)))
        .on_press_maybe(on_press.clone());
    ringed(button, on_press)
}

/// A link button: words from [`words`], a click sends `on_press`.
#[doc(alias("anchor", "hyperlink"))]
pub fn link_button<'a, M: Clone + 'a>(label: &str, size: f32, on_press: M) -> Element<'a, M> {
    link_maybe(label, size, Some(on_press))
}

/// A link inside a line of text: underlined words of the same look, a click sends `on_press`.
pub fn inline<'a, M: Clone + 'static>(label: String, size: f32, on_press: M) -> Element<'a, M> {
    let words = iced::widget::rich_text([iced::widget::span(label)
        .underline(true)
        .color(theme::text())
        .link(on_press.clone())])
    .on_link_click(std::convert::identity)
    .size(size)
    .wrapping(iced::widget::text::Wrapping::None);
    ringed(words, Some(on_press))
}

/// Around the words of a link the ring keeps off the letters: they have no field of their own.
pub(super) const RING_ROOM: Padding = Padding {
    top: 0.0,
    right: crate::standard::scale::SPACE_0_5,
    bottom: 0.0,
    left: crate::standard::scale::SPACE_0_5,
};

/// The words `content` of a link as a stop of Tab.
pub(super) fn ringed<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    on_press: Option<M>,
) -> Element<'a, M> {
    let corner = crate::standard::Radius::Mark.live();
    focus::quiet(content, on_press, corner, RING_ROOM)
}

/// A news chip (for example "Updated to 2.0 · What's new ›" in a status bar): the plate of a
/// switched-on button `onbg`, text `t1`, no rim — words, not an outlined pill; a little lighter
/// under the mouse. It is not a signal, so not a [`chip`] with a tag colour: news is neither an
/// alarm nor "all is well".
pub fn news<'a, M: Clone + 'a>(content: impl Into<Element<'a, M>>, on_press: M) -> Element<'a, M> {
    let (on, ink) = crate::scheme::with(|look| (look.materials.on, look.materials.t1));
    chip_stop(
        button::Button::new(content)
            .padding([2, 8])
            .style(move |_: &Theme, status| {
                crate::transition::button_style(status, |status| Style {
                    background: Some(Background::Color(if status.is_hovered() {
                        theme::mix(on, ink, 0.06)
                    } else {
                        on
                    })),
                    text_color: ink,
                    border: Border {
                        radius: crate::standard::CHIP.live_r().into(),
                        ..Border::default()
                    },
                    ..Style::default()
                })
            })
            .on_press(on_press.clone()),
        on_press,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;

    /// A bare button has its own icon colour (not the iced black) and is paler when
    /// disabled; under the mouse a chip changes itself (denser background and rim),
    /// keeps its shape and has no plate under it.
    #[test]
    fn bare_has_its_own_ink_and_a_chip_changes_in_its_own_shape() {
        let theme = Theme::Dark;
        for status in [Status::Active, Status::Hovered, Status::Pressed] {
            assert_eq!(bare(&theme, status).text_color, theme::text());
        }
        assert_eq!(
            bare(&theme, Status::Disabled).text_color,
            theme::text_faint()
        );
        let rest = chip_style(Tone::Warning)(&theme, Status::Active);
        let hover = chip_style(Tone::Warning)(&theme, Status::Hovered);
        assert_ne!(rest.background, hover.background, "chip background");
        assert_ne!(rest.border.color, hover.border.color, "chip rim");
        assert_eq!(rest.border.radius, hover.border.radius, "same shape");
        assert_eq!(hover.border.radius, crate::standard::CHIP.live_r().into());
    }

    /// A link is underlined the same way at rest and under the mouse; a disabled one
    /// is paler and not underlined.
    #[test]
    fn a_link_is_underlined_at_rest_and_a_disabled_one_is_not() {
        use iced::Size;
        // The frame is drawn on the tiny-skia renderer by name, so the test does not depend on
        // which renderer the environment (`ICED_TEST_BACKEND`) picks.
        let mut ink = Vec::new();
        for enabled in [true, false] {
            let view: Element<'static, ()> = iced::widget::container(link_maybe(
                "Only here",
                crate::standard::text(crate::standard::scale::TEXT_SM),
                enabled.then_some(()),
            ))
            .padding(10)
            .into();
            let frame = crate::testing::pixels(view, Size::new(120.0, 40.0), 1.0);
            let ground = [frame[0], frame[1], frame[2]];
            let dots = frame
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|px| [px[0], px[1], px[2]] != ground)
                .count();
            ink.push(dots);
        }
        assert!(ink[0] > ink[1], "underlined at rest, a disabled one is not");
        assert_eq!(
            link(&Theme::Dark, Status::Hovered).text_color,
            link(&Theme::Dark, Status::Active).text_color,
            "the colour does not change under the mouse"
        );
        assert_eq!(
            link(&Theme::Dark, Status::Disabled).text_color,
            theme::text_faint()
        );
    }

    /// `TEXT` reads at 4.5 : 1 or better on the window's surfaces in all themes.
    #[test]
    fn the_link_ink_reads_4_5_to_1_on_every_ground_in_every_theme() {
        use crate::testing::Theme as ThemeName;
        use crate::testing::{self as look, Choice};
        use crate::theme::accent::contrast;
        for (theme_name, bg) in [(ThemeName::Dark, [0, 0, 0]), (ThemeName::Light, [0, 0, 0])] {
            look::update(|choice| {
                *choice = Choice {
                    theme: theme_name,
                    ..Choice::default()
                }
            });
            let (panel, workspace, raise, base) = look::with(|look| {
                (
                    look.colors.panel,
                    look.colors.workspace,
                    look.materials.raise,
                    look.materials.base,
                )
            });
            for (what, ground) in [
                ("panel", panel),
                ("workspace", workspace),
                ("raise", raise),
                ("base", base),
            ] {
                let ratio = contrast(theme::text(), ground);
                assert!(ratio >= 4.5, "{theme_name:?} {bg:?} {what}: {ratio:.2} : 1");
            }
        }
        look::update(|choice| *choice = Choice::default());
    }

    /// `transition-colors`: a button of the kit in [`crate::transition::watch`] goes from its rest
    /// colours to its hover colours over 150 ms along ease-out, and is there at once with reduced
    /// motion.
    #[test]
    fn a_news_chip_changes_its_colours_over_150_ms_and_at_once_with_reduced_motion() {
        use std::time::Duration;
        crate::testing::set_motion(true);
        let distance = |a: &[u8], b: &[u8]| -> u64 {
            a.iter()
                .zip(b)
                .map(|(x, y)| u64::from(x.abs_diff(*y)))
                .sum()
        };
        let view = || -> Element<'static, u8> {
            iced::widget::container(news(iced::widget::space().width(60.0).height(12.0), 1))
                .center(iced::Length::Fill)
                .into()
        };
        let room = iced::Size::new(160.0, 40.0);
        let over = iced::Point::new(80.0, 20.0);
        let at = Duration::from_millis;
        let frames =
            crate::testing::mouse_frames(view(), room, over, &[at(0), at(40), at(150), at(300)]);
        assert!(distance(&frames[0], &frames[1]) == 0, "it starts at rest");
        assert!(distance(&frames[3], &frames[4]) == 0, "and stays in hover");
        let (early, end) = (
            distance(&frames[0], &frames[2]),
            distance(&frames[0], &frames[3]),
        );
        assert!(
            early > 0 && early < end,
            "on its way at 40 ms: {early} of {end}"
        );
        crate::testing::set_motion(false);
        let at_once = crate::testing::mouse_frames(view(), room, over, &[at(0)]);
        crate::testing::set_motion(true);
        assert!(
            distance(&at_once[1], &frames[3]) == 0,
            "reduced motion: at once"
        );
    }
}
