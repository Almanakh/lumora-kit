//! Two colours made one, as a style sheet does it: laid over each other in a blend mode
//! (`mix-blend-mode`, `background-blend-mode`), or mixed on the way from one to the other
//! (`color-mix`).
//!
//! ```ignore
//! let shade = Mode::Multiply.color(ground, Color { a: 0.4, ..ink });
//! let between = blend::mix(Space::Oklch(Hue::Shorter), accent, white, 0.3);
//! ```
//!
//! A part of the window is laid over what happens to be under it with the word `blend` of a
//! [`frame`](crate::parts::frame::frame) and of a box of `flex`. Here both sides are known: two colours
//! ([`Mode::color`]) or two pictures ([`Mode::picture`]), and the result is a colour or a picture again.

use iced::Color;

pub use lumora_fx::Picture;

use crate::oklch::{self, Lab, Lch};

/// How a colour lies over another (`mix-blend-mode`). The names and the formulas are those of the
/// compositing rules of the web.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Mode {
    /// The upper one, as paint.
    #[default]
    Normal,
    /// Both together darken: two slides in one frame.
    Multiply,
    /// Both together lighten: two projectors on one wall.
    Screen,
    /// Multiply in the dark of the lower one, screen in its light.
    Overlay,
    /// The darker of the two, channel by channel.
    Darken,
    /// The lighter of the two, channel by channel.
    Lighten,
    /// The lower one lightened by the upper.
    ColorDodge,
    /// The lower one darkened by the upper.
    ColorBurn,
    /// Overlay seen from the other side: the upper one says where.
    HardLight,
    /// A hard light through a cloth.
    SoftLight,
    /// How far one is from the other: the same colours give black.
    Difference,
    /// Difference with less contrast.
    Exclusion,
    /// The hue of the upper one, the rest of the lower.
    Hue,
    /// The strength of the upper one's colour, the rest of the lower.
    Saturation,
    /// Hue and strength of the upper one, light of the lower: a grey picture is tinted.
    Color,
    /// The light of the upper one, the colour of the lower.
    Luminosity,
    /// Both added together, as light.
    PlusLighter,
}

impl From<Mode> for iced::Blend {
    fn from(mode: Mode) -> Self {
        match mode {
            Mode::Normal => Self::Normal,
            Mode::Multiply => Self::Multiply,
            Mode::Screen => Self::Screen,
            Mode::Overlay => Self::Overlay,
            Mode::Darken => Self::Darken,
            Mode::Lighten => Self::Lighten,
            Mode::ColorDodge => Self::ColorDodge,
            Mode::ColorBurn => Self::ColorBurn,
            Mode::HardLight => Self::HardLight,
            Mode::SoftLight => Self::SoftLight,
            Mode::Difference => Self::Difference,
            Mode::Exclusion => Self::Exclusion,
            Mode::Hue => Self::Hue,
            Mode::Saturation => Self::Saturation,
            Mode::Color => Self::Color,
            Mode::Luminosity => Self::Luminosity,
            Mode::PlusLighter => Self::PlusLighter,
        }
    }
}

impl Mode {
    /// Every mode, in the order of the web.
    pub const ALL: [Self; 17] = [
        Self::Normal,
        Self::Multiply,
        Self::Screen,
        Self::Overlay,
        Self::Darken,
        Self::Lighten,
        Self::ColorDodge,
        Self::ColorBurn,
        Self::HardLight,
        Self::SoftLight,
        Self::Difference,
        Self::Exclusion,
        Self::Hue,
        Self::Saturation,
        Self::Color,
        Self::Luminosity,
        Self::PlusLighter,
    ];

    /// `above` laid over `below`, the opacity of both taken into account.
    pub fn color(self, below: Color, above: Color) -> Color {
        let (under, over) = (below.a.clamp(0.0, 1.0), above.a.clamp(0.0, 1.0));
        let (b, s) = (
            [below.r, below.g, below.b].map(|channel| channel.clamp(0.0, 1.0)),
            [above.r, above.g, above.b].map(|channel| channel.clamp(0.0, 1.0)),
        );
        if self == Self::PlusLighter {
            let a = (under + over).min(1.0);
            let sum = |at: usize| (b[at] * under + s[at] * over).min(1.0);
            return opaque([sum(0), sum(1), sum(2)], a);
        }
        let mixed = self.of(b, s);
        let a = over + under * (1.0 - over);
        let one = |at: usize| {
            over * (1.0 - under) * s[at] + over * under * mixed[at] + (1.0 - over) * under * b[at]
        };
        opaque([one(0), one(1), one(2)], a)
    }

    /// `above` laid over `below`, point by point, both from their left upper corner. The result is as
    /// large as `below`; where `above` ends, `below` stays as it is.
    ///
    /// It goes over every point, so it is for once: keep the picture and show it, do not make it in
    /// a view.
    pub fn picture(self, below: &Picture, above: &Picture) -> Picture {
        let mut out = below.pixels().to_vec();
        let row = 4 * below.width as usize;
        let other = 4 * above.width as usize;
        if row > 0 && other > 0 {
            for (out, above) in (out.chunks_exact_mut(row)).zip(above.pixels().chunks_exact(other))
            {
                for (out, above) in out
                    .as_chunks_mut::<4>()
                    .0
                    .iter_mut()
                    .zip(above.as_chunks::<4>().0)
                {
                    let color = self.color(read(out), read(above));
                    out.copy_from_slice(&color.into_rgba8());
                }
            }
        }
        Picture::from_rgba(below.width, below.height, out)
    }

    /// The formula of the mode for two opaque colours: `b` is below, `s` is above.
    fn of(self, b: [f32; 3], s: [f32; 3]) -> [f32; 3] {
        let each = |f: fn(f32, f32) -> f32| [f(b[0], s[0]), f(b[1], s[1]), f(b[2], s[2])];
        match self {
            Self::Normal | Self::PlusLighter => s,
            Self::Multiply => each(|b, s| b * s),
            Self::Screen => each(screen),
            Self::Overlay => each(|b, s| hard_light(s, b)),
            Self::Darken => each(f32::min),
            Self::Lighten => each(f32::max),
            Self::ColorDodge => each(|b, s| match () {
                () if b <= 0.0 => 0.0,
                () if s >= 1.0 => 1.0,
                () => (b / (1.0 - s)).min(1.0),
            }),
            Self::ColorBurn => each(|b, s| match () {
                () if b >= 1.0 => 1.0,
                () if s <= 0.0 => 0.0,
                () => 1.0 - ((1.0 - b) / s).min(1.0),
            }),
            Self::HardLight => each(hard_light),
            Self::SoftLight => each(soft_light),
            Self::Difference => each(|b, s| (b - s).abs()),
            Self::Exclusion => each(|b, s| b + s - 2.0 * b * s),
            Self::Hue => with_light(with_strength(s, strength(b)), light(b)),
            Self::Saturation => with_light(with_strength(b, strength(s)), light(b)),
            Self::Color => with_light(s, light(b)),
            Self::Luminosity => with_light(b, light(s)),
        }
    }
}

/// A point of a picture.
pub(crate) fn read(point: &[u8]) -> Color {
    let channel = |at: usize| f32::from(point[at]) / 255.0;
    Color {
        r: channel(0),
        g: channel(1),
        b: channel(2),
        a: channel(3),
    }
}

/// The colour of channels that have their opacity `a` in them.
fn opaque(premultiplied: [f32; 3], a: f32) -> Color {
    let [r, g, b] = premultiplied.map(|channel| if a > 0.0 { channel / a } else { 0.0 });
    Color { r, g, b, a }
}

fn screen(b: f32, s: f32) -> f32 {
    b + s - b * s
}

fn hard_light(b: f32, s: f32) -> f32 {
    if s <= 0.5 {
        b * 2.0 * s
    } else {
        screen(b, 2.0 * s - 1.0)
    }
}

fn soft_light(b: f32, s: f32) -> f32 {
    if s <= 0.5 {
        return b - (1.0 - 2.0 * s) * b * (1.0 - b);
    }
    let d = if b <= 0.25 {
        ((16.0 * b - 12.0) * b + 4.0) * b
    } else {
        b.sqrt()
    };
    b + (2.0 * s - 1.0) * (d - b)
}

/// How light a colour is for the four modes that take it apart.
fn light([r, g, b]: [f32; 3]) -> f32 {
    0.3 * r + 0.59 * g + 0.11 * b
}

fn strength(color: [f32; 3]) -> f32 {
    let most = color.into_iter().fold(0.0, f32::max);
    most - color.into_iter().fold(1.0, f32::min)
}

/// `color` as light as `wanted`, its channels brought back between 0 and 1.
fn with_light(color: [f32; 3], wanted: f32) -> [f32; 3] {
    let by = wanted - light(color);
    let color = color.map(|channel| channel + by);
    let l = light(color);
    let least = color.into_iter().fold(f32::INFINITY, f32::min);
    let most = color.into_iter().fold(f32::NEG_INFINITY, f32::max);
    color.map(|mut channel| {
        if least < 0.0 {
            channel = l + (channel - l) * l / (l - least);
        }
        if most > 1.0 {
            channel = l + (channel - l) * (1.0 - l) / (most - l);
        }
        channel.clamp(0.0, 1.0)
    })
}

/// `color` with the distance of its channels made `wanted`.
fn with_strength(color: [f32; 3], wanted: f32) -> [f32; 3] {
    let least = color.into_iter().fold(1.0, f32::min);
    let now = strength(color);
    color.map(|channel| {
        if now > 0.0 {
            (channel - least) * wanted / now
        } else {
            0.0
        }
    })
}

/// Which way round the circle of hues goes the mix of two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[allow(missing_docs, reason = "the names say it")]
#[non_exhaustive]
pub enum Hue {
    #[default]
    Shorter,
    Longer,
    Increasing,
    Decreasing,
}

impl Hue {
    /// The hue at `share` of the way, in turns.
    fn between(self, from: f32, to: f32, share: f32) -> f32 {
        let way = to - from;
        let way = match self {
            Self::Shorter if way > 0.5 => way - 1.0,
            Self::Shorter if way < -0.5 => way + 1.0,
            // From a hue to itself it is the whole circle.
            Self::Longer if way > 0.0 && way < 0.5 => way - 1.0,
            Self::Longer if way > -0.5 && way <= 0.0 => way + 1.0,
            Self::Increasing if way < 0.0 => way + 1.0,
            Self::Decreasing if way > 0.0 => way - 1.0,
            _ => way,
        };
        (from + way * share).rem_euclid(1.0)
    }
}

/// Where two colours are mixed (`in oklab`): the way between them goes through other colours in each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Space {
    /// The numbers of the screen, as they are written: the way of gradients and of old rules.
    #[default]
    Srgb,
    /// As light mixes (`srgb-linear`).
    Linear,
    /// Even to the eye.
    Oklab,
    /// Even to the eye, and round the circle of hues: the middle is as strong as the ends.
    Oklch(Hue),
    /// Hue, strength and light of the plain model.
    Hsl(Hue),
}

/// `from` moved toward `to` by `share`: 0 is `from`, 1 is `to`. A colour that lets through counts for
/// less, and one with no hue of its own takes that of the other.
#[doc(alias = "color-mix")]
pub fn mix(space: Space, from: Color, to: Color, share: f32) -> Color {
    let share = share.clamp(0.0, 1.0);
    let mixed = between(space.take(from), space.take(to), share, space.hue());
    space.give(mixed)
}

/// A colour in the numbers of a space. A hue, in turns, is the last one, and none where the colour has
/// none.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Within {
    pub rest: [f32; 3],
    pub hue: Option<f32>,
    pub a: f32,
}

/// The colour at `share` of the way from `x` to `y`.
pub(crate) fn between(x: Within, y: Within, share: f32, round: Option<Hue>) -> Within {
    let a = x.a + (y.a - x.a) * share;
    let one = |at: usize| {
        let sum = x.rest[at] * x.a * (1.0 - share) + y.rest[at] * y.a * share;
        if a > 0.0 { sum / a } else { 0.0 }
    };
    let hue = round.and_then(|round| match (x.hue, y.hue) {
        (Some(from), Some(to)) => Some(round.between(from, to, share)),
        (one, other) => one.or(other),
    });
    Within {
        rest: [one(0), one(1), one(2)],
        hue,
        a,
    }
}

const TURN: f32 = std::f32::consts::TAU;

impl Space {
    pub(crate) fn hue(self) -> Option<Hue> {
        match self {
            Self::Oklch(hue) | Self::Hsl(hue) => Some(hue),
            _ => None,
        }
    }

    /// The numbers of `color` in this space.
    pub(crate) fn take(self, color: Color) -> Within {
        let (mut hue, a) = (None, color.a);
        let rest = match self {
            Self::Srgb => [color.r, color.g, color.b],
            Self::Linear => [color.r, color.g, color.b].map(oklch::to_linear),
            Self::Oklab => {
                let lab = oklch::lab(color);
                [lab.l, lab.a, lab.b]
            }
            Self::Oklch(_) => {
                let lch = oklch::lch(color);
                hue = (lch.c > 4e-4).then(|| (lch.h / TURN).rem_euclid(1.0));
                [lch.l, lch.c, 0.0]
            }
            Self::Hsl(_) => {
                let most = color.r.max(color.g).max(color.b);
                let least = color.r.min(color.g).min(color.b);
                let (way, l) = (most - least, (most + least) / 2.0);
                hue = (way > 1e-5).then(|| {
                    let sixth = match most {
                        most if most == color.r => (color.g - color.b) / way,
                        most if most == color.g => (color.b - color.r) / way + 2.0,
                        _ => (color.r - color.g) / way + 4.0,
                    };
                    (sixth / 6.0).rem_euclid(1.0)
                });
                let full = 1.0 - (2.0 * l - 1.0).abs();
                [if full > 1e-5 { way / full } else { 0.0 }, l, 0.0]
            }
        };
        Within { rest, hue, a }
    }

    /// The colour those numbers are; what the screen has not is cut off as a browser does.
    pub(crate) fn give(self, within: Within) -> Color {
        let Within { rest, hue, a } = within;
        let hue = hue.unwrap_or(0.0);
        let [r, g, b] = match self {
            Self::Srgb => rest,
            Self::Linear => rest.map(oklch::from_linear),
            Self::Oklab => {
                let [l, a, b] = rest;
                oklch::linear_of(Lab { l, a, b }).map(oklch::from_linear)
            }
            Self::Oklch(_) => {
                let [l, c, _] = rest;
                let lab = oklch::lab_of(Lch {
                    l,
                    c,
                    h: hue * TURN,
                });
                oklch::linear_of(lab).map(oklch::from_linear)
            }
            Self::Hsl(_) => {
                let [s, l, _] = rest;
                let way = s * l.min(1.0 - l);
                [0.0, 8.0, 4.0].map(|n: f32| {
                    let k = (n + hue * 12.0).rem_euclid(12.0);
                    l - way * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
                })
            }
        };
        Color {
            r: r.clamp(0.0, 1.0),
            g: g.clamp(0.0, 1.0),
            b: b.clamp(0.0, 1.0),
            a,
        }
    }
}

#[cfg(test)]
mod tests;
