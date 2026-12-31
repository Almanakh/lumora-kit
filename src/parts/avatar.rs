//! Avatars: who somebody is, in a small circle. A picture of them, or the first letters of the name in a
//! colour that is always the same for the same name.
//!
//! ```ignore
//! avatar("Ada Lovelace");
//! avatar("Alan Turing").picture(self.alan.clone()).mark(Tone::Live);
//! avatar::group(self.people.iter().map(|name| avatar(name)), 3);
//! ```
//!
//! iced draws a picture as it is, square, so its circle is cut once, when it comes ([`cut`]); a
//! frame costs nothing then.

use std::borrow::Cow;

use iced::widget::{Row, container, image, space, stack, text};
use iced::{Alignment, Background, Color, Element, Length};

use crate::filter::Picture;
use crate::meaning::{Meaning, Role, meant};
use crate::parts::{badge, link};
use crate::standard::scale;
use crate::state::Tone;
use crate::theme;

/// How wide an avatar is until told otherwise: the height of a tall row.
pub const SIDE: f32 = scale::SPACE_7;

/// The letters, in shares of the circle.
const LETTERS: f32 = 0.4;
/// How far one of a group goes under the next, in shares of the circle: no further than its letters,
/// also in a wide font.
const UNDER: f32 = 0.15;
/// How many colours the kit has for things told apart.
const SERIES: u32 = 6;

/// An avatar; see the [module](self). Becomes an element with `into()`.
#[derive(Debug, Clone)]
#[must_use]
pub struct Avatar<'a> {
    name: Cow<'a, str>,
    letters: Option<Cow<'a, str>>,
    picture: Option<image::Handle>,
    tone: Option<Tone>,
    mark: Option<Tone>,
    side: f32,
    ground: Option<Color>,
}

/// The avatar of the one called `name`.
#[doc(alias("person", "profile", "initials"))]
pub fn avatar<'a>(name: impl Into<Cow<'a, str>>) -> Avatar<'a> {
    Avatar {
        name: name.into(),
        letters: None,
        picture: None,
        tone: None,
        mark: None,
        side: SIDE,
        ground: None,
    }
}

impl<'a> Avatar<'a> {
    /// The picture, already [`cut`].
    pub fn picture(self, picture: impl Into<Option<image::Handle>>) -> Self {
        Self {
            picture: picture.into(),
            ..self
        }
    }

    /// Other letters than the first of the name and of its last word: a language that shortens names
    /// in its own way.
    pub fn letters(self, letters: impl Into<Cow<'a, str>>) -> Self {
        Self {
            letters: Some(letters.into()),
            ..self
        }
    }

    /// Another colour than that of the name.
    pub fn tone(self, tone: Tone) -> Self {
        Self {
            tone: Some(tone),
            ..self
        }
    }

    /// A dot at the lower right: whether they are here. The word for it is for the application to say
    /// nearby, since a colour alone is not seen by everybody.
    pub fn mark(self, tone: Tone) -> Self {
        Self {
            mark: Some(tone),
            ..self
        }
    }

    /// How wide it is.
    pub fn side(self, side: f32) -> Self {
        Self { side, ..self }
    }

    /// What it lies on, when that is not a panel: the ring around the dot and between those of a group
    /// is of this colour.
    pub fn ground(self, ground: Color) -> Self {
        Self {
            ground: Some(ground),
            ..self
        }
    }
}

/// The first letters of `name`: of its first word and of its last.
fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next();
    let letter = |word: &str| word.chars().find(|c| c.is_alphanumeric());
    let letters = [first, words.next_back()];
    let letters = letters.into_iter().flatten().filter_map(letter);
    letters.flat_map(char::to_uppercase).collect()
}

/// The colour of a name: the same on every computer and at every start.
fn tone_of(name: &str) -> Tone {
    // FNV-1a: names that differ in one letter are far apart.
    let hash = name.bytes().fold(0x811c_9dc5_u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    Tone::Series(u8::try_from((hash ^ (hash >> 16)) % SERIES).unwrap_or_default())
}

/// A circle of `fill` with `inside` in its middle.
fn circle<'a, M: 'a>(side: f32, fill: Color, inside: Element<'a, M>) -> Element<'a, M> {
    container(inside)
        .center_x(side)
        .center_y(side)
        .style(move |_| container::Style {
            background: Some(Background::Color(fill)),
            border: badge::circle(side),
            ..container::Style::default()
        })
        .into()
}

/// The tint and the ink of letters on a circle.
fn colours(tone: Tone) -> (Color, Color) {
    (link::chip_fill(tone, FILL), link::chip_ink(tone))
}

/// How much of its colour the circle has.
const FILL: f32 = 0.2;

fn letters<'a, M: 'a>(words: String, side: f32, tone: Tone) -> Element<'a, M> {
    let (fill, ink) = colours(tone);
    let words = text(words)
        .size((side * LETTERS).round())
        .font(theme::font_bold())
        .color(ink)
        .wrapping(text::Wrapping::None);
    circle(side, fill, words.into())
}

impl<'a, M: 'a> From<Avatar<'a>> for Element<'a, M> {
    fn from(part: Avatar<'a>) -> Self {
        let side = part.side;
        let ground = part.ground.unwrap_or_else(theme::panel);
        let face: Element<'a, M> = match part.picture {
            Some(picture) => image(picture).width(side).height(side).into(),
            None => {
                let words = part.letters.as_deref().map(str::to_owned);
                let words = words.unwrap_or_else(|| initials(&part.name));
                let tone = part.tone.unwrap_or_else(|| tone_of(&part.name));
                letters(words, side, tone)
            }
        };
        let view = match part.mark {
            Some(tone) => {
                let colour = crate::scheme::with(|look| tone.colour(look));
                let dot = badge::dot(colour.unwrap_or_else(theme::text_faint)).ringed(ground);
                let dot = container(dot).align_right(side).align_bottom(side);
                stack![face, dot].into()
            }
            None => face,
        };
        meant(view, Meaning::new(Role::Image, part.name))
    }
}

/// Several in a row, each a little over the one before; of more than `most` the rest is a number.
pub fn group<'a, M: 'a>(
    avatars: impl IntoIterator<Item = Avatar<'a>>,
    most: usize,
) -> Element<'a, M> {
    let mut avatars: Vec<_> = avatars.into_iter().collect();
    let side = avatars.first().map_or(SIDE, |avatar| avatar.side);
    let ground = avatars.first().and_then(|avatar| avatar.ground);
    let ground = ground.unwrap_or_else(theme::panel);
    let more = avatars.len().saturating_sub(most.max(1));
    avatars.truncate(most.max(1));
    let mut parts: Vec<Element<'a, M>> = avatars.into_iter().map(Element::from).collect();
    if more > 0 {
        let words = format!("+{more}");
        let meaning = Meaning::new(Role::Status, words.as_str());
        parts.push(meant(letters(words, side, Tone::Neutral), meaning));
    }
    let ring = scale::SPACE_0_5;
    let whole = side + 2.0 * ring;
    let parts = parts.into_iter().map(|part| {
        // In a layer of its own: a picture lies over every plate of its layer, the next ring too.
        let ringed = circle(whole, ground, part);
        stack![space().width(whole).height(whole), ringed].into()
    });
    Row::with_children(parts)
        .spacing(-(side * UNDER).round() - ring)
        .align_y(Alignment::Center)
        .width(Length::Shrink)
        .into()
}

/// The middle of `picture` cut to a circle `side` pixels across, for [`Avatar::picture`]. Twice as many
/// pixels as the avatar has points are enough for any screen. Done once, when the picture comes: it
/// goes over all of its points.
#[must_use]
pub fn cut(picture: &Picture, side: u32) -> Picture {
    let (width, height) = (picture.width as usize, picture.height as usize);
    let square = width.min(height);
    let side = (side as usize).clamp(1, square.max(1));
    let points = picture.pixels();
    let (left, top) = ((width - square) / 2, (height - square) / 2);
    let rows = points.as_chunks::<4>().0;
    // The points of the picture that point `at` of the circle covers; at least one.
    let covered = |at: usize| {
        let from = at * square / side;
        from..((at + 1) * square / side).max(from + 1).min(square)
    };
    let middle = side as f32 / 2.0;
    let mut out = Vec::with_capacity(side * side * 4);
    for y in 0..side {
        for x in 0..side {
            let mut sum = [0_u32; 4];
            let mut count = 0;
            for row in covered(y) {
                let line = &rows[(top + row) * width + left..][..square];
                for point in &line[covered(x)] {
                    let alpha = u32::from(point[3]);
                    for (sum, channel) in sum.iter_mut().zip(&point[..3]) {
                        *sum += u32::from(*channel) * alpha;
                    }
                    sum[3] += alpha;
                    count += 1;
                }
            }
            let far = (x as f32 + 0.5 - middle).hypot(y as f32 + 0.5 - middle);
            let inside = (middle - far + 0.5).clamp(0.0, 1.0);
            let alpha = sum[3].max(1);
            out.extend(sum[..3].iter().map(|sum| (sum / alpha) as u8));
            out.push((sum[3] as f32 / count as f32 * inside).round() as u8);
        }
    }
    Picture::from_rgba(side as u32, side as u32, out)
}

#[cfg(test)]
mod tests;
