//! A badge: a few words that say how something is ("Saved", "3 files missing"), on a plate tinted
//! by their tone, with a dot of the tone if wanted. A wide badge is the state line of a panel or a
//! form, and a [`count`] is the same plate for a number. A [small](Badge::small) badge is a mark
//! beside a line ("set by the AI"): the body of a chip, quiet words. None of them takes a press: a
//! pill that is pressed is a [chip](super::chips).
//!
//! ```ignore
//! badge("Saved").tone(Tone::Live);
//! badge("Printer is offline").tone(Tone::Warning).dot().wide();
//! count(unread).tone(Tone::Accent);
//! ```

use std::borrow::Cow;

use iced::widget::{Space, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length};

use crate::meaning::{Meaning, Role, meant};
use crate::scheme as look;
use crate::standard::{self, scale};
use crate::state::Tone;
use crate::style::{Case, Part, State};
use crate::theme;

/// The outline of a dot of `theme::DOT`: a circle, whatever the corners of the parts are.
pub(crate) fn round_dot() -> Border {
    circle(theme::DOT)
}

/// The outline of a circle `side` across.
pub(crate) fn circle(side: f32) -> Border {
    Border {
        radius: (side / 2.0).into(),
        ..Border::default()
    }
}

/// A round dot of `colour` (`theme::DOT`) by itself: the badge's, the one a menu item takes for what
/// has a colour of its own, a state said by a colour in a bar.
pub fn dot(colour: Color) -> Dot {
    Dot {
        colour,
        face: Face::Full,
    }
}

/// The line of a [hollow](Dot::hollow) dot. More than a hair: a hair round so small a circle is
/// lost beside the words.
const HOLLOW_LINE: f32 = 1.5;

/// How a dot is drawn.
#[derive(Clone, Copy)]
enum Face {
    Full,
    /// Smaller, with a ring of this ground around it.
    Ringed(Color),
    /// Only its line.
    Hollow,
}

/// A dot; see [`dot`]. Becomes an element with `into()`.
#[must_use]
pub struct Dot {
    colour: Color,
    face: Face,
}

impl Dot {
    /// A smaller dot with a thin ring of `ground` around it: a mark in the corner of a key, cut out
    /// of the lines of its icon.
    pub fn ringed(self, ground: Color) -> Self {
        Self {
            face: Face::Ringed(ground),
            ..self
        }
    }

    /// The same dot empty inside, a line of its colour: what it says is off or away now. It takes the
    /// room of the full one, so what stands beside it does not move when the state changes. The
    /// colour is the faint text, as of a [lamp](super::lamp) that is off.
    pub fn hollow(self) -> Self {
        Self {
            face: Face::Hollow,
            ..self
        }
    }

    /// Its width and height, the ring with it.
    pub fn side(&self) -> f32 {
        match self.face {
            Face::Ringed(_) => scale::SPACE_1_5 + 2.0 * standard::hair(),
            Face::Full | Face::Hollow => theme::DOT,
        }
    }
}

impl<'a, M: 'a> From<Dot> for Element<'a, M> {
    fn from(part: Dot) -> Self {
        let side = part.side();
        let (fill, color, width) = match part.face {
            Face::Full => (Some(part.colour), Color::TRANSPARENT, 0.0),
            Face::Ringed(ground) => (Some(part.colour), ground, standard::hair()),
            Face::Hollow => (None, part.colour, HOLLOW_LINE),
        };
        let border = Border {
            color,
            width,
            ..circle(side)
        };
        container(Space::new().width(side).height(side))
            .style(move |_| container::Style {
                background: fill.map(Background::Color),
                border,
                ..container::Style::default()
            })
            .into()
    }
}

/// The contrast the digits of a count are fitted to on their plate. More than words need: the thin
/// strokes of the smallest size never reach their full colour on screen.
const COUNT_INK_MIN: f32 = 6.0;
/// The largest number a count says in full.
const MOST: usize = 99;

/// A badge or a count; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct Badge<'a> {
    words: Cow<'a, str>,
    tone: Tone,
    dot: bool,
    wide: bool,
    count: bool,
    small: bool,
}

/// A badge that says `words`, neutral until given a tone.
#[doc(alias("label", "pill"))]
pub fn badge<'a>(words: impl Into<Cow<'a, str>>) -> Badge<'a> {
    Badge {
        words: words.into(),
        tone: Tone::Neutral,
        dot: false,
        wide: false,
        count: false,
        small: false,
    }
}

/// The plate of a number: how many messages, files, problems. Above 99 it says `99+`.
#[doc(alias = "counter")]
pub fn count(number: usize) -> Badge<'static> {
    let words = if number > MOST {
        format!("{MOST}+")
    } else {
        number.to_string()
    };
    Badge {
        count: true,
        ..badge(words)
    }
}

impl Badge<'_> {
    /// The same badge in `tone`.
    pub fn tone(self, tone: Tone) -> Self {
        Self { tone, ..self }
    }

    /// The same badge with a dot of its tone before the words.
    pub fn dot(self) -> Self {
        Self { dot: true, ..self }
    }

    /// The same badge as a line of the full width: the state of a device, a file, a connection.
    pub fn wide(self) -> Self {
        Self { wide: true, ..self }
    }

    /// The same words as a small mark beside a line ("set by the AI"): 16 high with fields of 6,
    /// the body of a chip at rest, the quiet text tone (t2) fitted to it (4.5 : 1). A mark is
    /// neutral: tone, dot and width do not apply. Where a chip without an action would draw its
    /// words as off, this says how something is.
    pub fn small(self) -> Self {
        Self {
            small: true,
            ..self
        }
    }
}

/// What a badge is painted with in the look in force.
struct Paint {
    fill: Color,
    ink: Color,
    edge: Option<Color>,
    /// The width of the edge.
    line: f32,
    dot: Color,
}

fn paint(tone: Tone, count: bool) -> Paint {
    let dot = look::with(|look| tone.colour(look)).unwrap_or_else(theme::text_dim);
    if !count {
        return look::with(|look| {
            let (case, rest) = (Case::new(Part::Badge, tone), State::Rest);
            Paint {
                fill: case.flat(look, rest),
                ink: case.ink(look, rest),
                edge: case.edge(look, rest),
                line: case.edge_width(look, rest),
                dot,
            }
        });
    }
    let plain = |fill, ink, dot| Paint {
        fill,
        ink,
        edge: None,
        line: 0.0,
        dot,
    };
    let fill = match tone {
        // The one solid plate: a count in the accent is news, and is to be noticed.
        Tone::Accent => {
            let (fill, ink) =
                look::with(|look| (crate::state::main_fill(look), crate::state::main_ink(look)));
            return plain(fill, ink, ink);
        }
        Tone::Neutral => theme::control(),
        _ => theme::tinted(dot).0,
    };
    plain(fill, theme::readable(dot, fill, COUNT_INK_MIN), dot)
}

/// The plate of a badge in `tone` for a part that says more than a few words: its style, the ink of
/// the words on it and the colour of its mark.
pub(crate) fn plate(tone: Tone) -> (container::Style, Color, Color) {
    let paint = paint(tone, false);
    let style = container::Style {
        background: Some(Background::Color(paint.fill)),
        border: Border {
            color: paint.edge.unwrap_or(Color::TRANSPARENT),
            width: paint.edge.map_or(0.0, |_| paint.line),
            radius: standard::Radius::Tray.live().into(),
        },
        ..container::Style::default()
    };
    (style, paint.ink, paint.dot)
}

impl<'a, M: 'a> From<Badge<'a>> for Element<'a, M> {
    fn from(part: Badge<'a>) -> Self {
        if part.small {
            return small(part.words);
        }
        let paint = paint(part.tone, part.count);
        let words = text(part.words.clone())
            .color(paint.ink)
            .wrapping(text::Wrapping::None);
        let words = if part.count {
            words.size(crate::standard::text(crate::standard::scale::TEXT_XS))
        } else {
            words.size(crate::standard::text(crate::standard::scale::TEXT_SM))
        };
        let mut line = row![].spacing(scale::SPACE_1_5).align_y(Alignment::Center);
        if part.dot {
            line = line.push(Element::from(dot(paint.dot)));
        }
        line = line.push(words);
        let (height, pad) = if part.count {
            (scale::SPACE_4, scale::SPACE_1)
        } else if part.wide {
            (standard::ROW_CONTROL, standard::CHIP.live().pad_left)
        } else {
            (scale::SPACE_5, scale::SPACE_1_5)
        };
        let mut plate = container(line)
            .padding([0.0, pad])
            .center_y(Length::Fixed(height));
        if part.wide {
            plate = plate.width(Length::Fill);
        } else if part.count && part.words.chars().count() == 1 {
            // One digit stands on a square: the count does not change its width from 1 to 8.
            plate = plate.padding(0).center_x(Length::Fixed(height));
        }
        let (fill, edge, line) = (paint.fill, paint.edge, paint.line);
        let plate = plate.style(move |_| container::Style {
            background: Some(Background::Color(fill)),
            border: Border {
                color: edge.unwrap_or(Color::TRANSPARENT),
                width: edge.map_or(0.0, |_| line),
                radius: standard::Radius::Control.live().into(),
            },
            ..container::Style::default()
        });
        meant(plate, Meaning::new(Role::Status, part.words.into_owned()))
    }
}

/// A small mark's body and words: a chip's body at rest, t2 fitted to it.
fn small_paint() -> (Color, Color) {
    look::with(|look| {
        let fill = look.materials.ctl[1];
        (
            fill,
            crate::ink::fit(look.materials.t2, &[fill], crate::ink::TEXT_MIN),
        )
    })
}

/// A small mark: see [`Badge::small`].
fn small<'a, M: 'a>(words: Cow<'a, str>) -> Element<'a, M> {
    let (fill, ink) = small_paint();
    let plate = container(
        text(words.clone())
            .size(crate::standard::text(crate::standard::scale::TEXT_SM))
            .color(ink)
            .wrapping(text::Wrapping::None),
    )
    .padding([0.0, scale::SPACE_1_5])
    .center_y(Length::Fixed(standard::ROW_BUTTON.live().height))
    .style(move |_| container::Style {
        background: Some(Background::Color(fill)),
        border: Border {
            radius: standard::CHIP.live().r().into(),
            ..Border::default()
        },
        ..container::Style::default()
    });
    meant(plate, Meaning::new(Role::Status, words.into_owned()))
}

#[cfg(test)]
mod tests {
    use iced::advanced::layout;
    use iced::advanced::widget::Tree;
    use iced::{Element, Size};

    use super::*;
    use crate::ink;

    fn size_of(part: Badge<'static>) -> Size {
        let mut part: Element<'static, ()> = part.into();
        let renderer = iced::futures::executor::block_on(
            <iced::Renderer as iced_test::core::renderer::Headless>::new(
                iced::Font::DEFAULT,
                iced::Pixels(crate::standard::text(crate::standard::scale::TEXT_SM)),
                Some("tiny-skia"),
            ),
        )
        .expect("a renderer without a window");
        let mut tree = Tree::new(&part);
        part.as_widget_mut()
            .layout(
                &mut tree,
                &renderer,
                &layout::Limits::new(Size::ZERO, Size::new(400.0, 100.0)),
            )
            .size()
    }

    #[test]
    fn a_count_above_ninety_nine_is_cut() {
        assert_eq!(count(7).words, "7");
        assert_eq!(count(99).words, "99");
        assert_eq!(count(100).words, "99+");
    }

    #[test]
    fn the_heights_are_steps_of_the_scale() {
        assert_eq!(size_of(badge("Saved")).height, scale::SPACE_5);
        assert_eq!(size_of(badge("Saved").wide()).height, standard::ROW_CONTROL);
        assert_eq!(size_of(count(3)), Size::new(scale::SPACE_4, scale::SPACE_4));
    }

    /// A small mark is a step of 16 high, wider than its words by the fields of 6, and its words
    /// read on its body (4.5 : 1) in every theme.
    #[test]
    fn a_small_mark_is_16_high_and_its_words_read() {
        let mark = size_of(badge("set by the AI").small());
        assert_eq!(mark.height, standard::ROW_BUTTON.height);
        assert!(mark.width > 2.0 * scale::SPACE_1_5, "{mark:?}");
        for theme in crate::testing::Theme::EVERY {
            crate::testing::update(|choice| {
                *choice = crate::testing::Choice {
                    theme,
                    ..crate::testing::Choice::default()
                };
            });
            let (fill, words) = small_paint();
            let ratio = ink::contrast(words, fill);
            assert!(
                ratio >= ink::TEXT_MIN - 0.01,
                "{}: {ratio:.2}",
                theme.name()
            );
        }
        crate::testing::update(|choice| *choice = crate::testing::Choice::default());
    }

    #[test]
    fn a_dot_takes_its_room_and_a_wide_badge_takes_the_line() {
        let plain = size_of(badge("Saved")).width;
        let dotted = size_of(badge("Saved").dot()).width;
        assert!((dotted - plain - theme::DOT - scale::SPACE_1_5).abs() < 0.01);
        assert_eq!(size_of(badge("Saved").wide()).width, 400.0);
    }

    /// A hollow dot stands where the full one does and takes its room; inside it is the ground.
    #[test]
    fn a_hollow_dot_is_a_ring_in_the_room_of_the_full_one() {
        let ink = theme::text_faint();
        assert_eq!(dot(ink).hollow().side(), dot(ink).side());
        const SIDE: usize = 16;
        let room = Size::new(SIDE as f32, SIDE as f32);
        let drawn = |part: Option<Dot>| {
            let part: Element<'static, ()> =
                part.map_or_else(|| Space::new().into(), Element::from);
            crate::testing::pixels(container(part).center(Length::Fill).into(), room, 1.0)
        };
        let (none, full, hollow) = (
            drawn(None),
            drawn(Some(dot(ink))),
            drawn(Some(dot(ink).hollow())),
        );
        let at = |frame: &[u8], x: usize, y: usize| {
            let i = (y * SIDE + x) * 4;
            [frame[i], frame[i + 1], frame[i + 2]]
        };
        // The dot is from 4 to 12: its middle, its line on the left and on the top.
        for (x, y) in [(7, 7), (8, 8), (6, 8), (9, 7)] {
            assert_eq!(at(&hollow, x, y), at(&none, x, y), "empty at {x}, {y}");
            assert_ne!(at(&full, x, y), at(&none, x, y), "full at {x}, {y}");
        }
        for (x, y) in [(4, 8), (11, 8), (8, 4), (8, 11)] {
            assert_eq!(at(&hollow, x, y), at(&full, x, y), "the line at {x}, {y}");
        }
        // Outside the full one there is nothing of it.
        for y in 0..SIDE {
            for x in 0..SIDE {
                if at(&full, x, y) == at(&none, x, y) {
                    assert_eq!(at(&hollow, x, y), at(&none, x, y), "outside at {x}, {y}");
                }
            }
        }
    }

    /// The words of a badge and of a count read on their plate, in every tone and theme.
    #[test]
    fn the_words_read_on_the_plate() {
        let mut short = Vec::new();
        for theme in crate::testing::Theme::EVERY {
            crate::testing::update(|choice| {
                *choice = crate::testing::Choice {
                    theme,
                    ..crate::testing::Choice::default()
                };
            });
            for tone in Tone::ALL {
                for counted in [false, true] {
                    let paint = paint(tone, counted);
                    let ratio = ink::contrast(paint.ink, paint.fill);
                    let min = if counted {
                        COUNT_INK_MIN
                    } else {
                        crate::style::TONE_WORD_MIN
                    };
                    if ratio < min - 0.01 {
                        short.push(format!(
                            "{} · {} · count {counted}: {ratio:.2}",
                            theme.name(),
                            tone.name()
                        ));
                    }
                }
            }
        }
        assert!(short.is_empty(), "{short:#?}");
    }
}
