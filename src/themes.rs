//! Ready themes: a window looks like something before its application has a look of its own.
//!
//! ```
//! use lumora_kit::scheme::{self, Look, Options};
//! use lumora_kit::themes::Theme;
//!
//! scheme::set(Look::build(Theme::Pine.palette(), Options::default()));
//! ```
//!
//! [`Theme::ALL`] is the list for a settings page, [`Theme::name`] the word of one in it and in a file of
//! settings. A theme is a [`Palette`] as any other: take one and change what is yours, its fonts first of all
//! (`palette.fonts`), for the kit brings none. Most of them are a [`Seed`] of four or five colours
//! ([`Theme::seed`]), a good start for a theme of your own.

use std::fmt;

use crate::scheme::{Palette, Seed};
use crate::theme::hue::{Hue, Hues};

/// A ready theme.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Theme {
    /// White and grey, a black accent: the light sample ([`Palette::light`]).
    Light,
    /// Warm paper and brown ink, an accent of fired clay.
    Paper,
    /// Morning air: pale blue, a deep blue accent.
    Mist,
    /// Dry leaves in grey-green, a forest accent.
    Sage,
    /// Black and grey, a white accent: the dark sample ([`Palette::dark`]).
    #[default]
    Dark,
    /// The sea at night: navy panels, a sky blue accent.
    Harbor,
    /// A wood after rain: deep green, an accent of new moss.
    Pine,
    /// Brown coal with a warm light in it, an amber accent.
    Ember,
    /// The skin of a plum, a pink accent.
    Plum,
}

/// A warning of yellow ochre, for an accent that is orange or red itself.
const OCHRE: Hues = Hues::STANDARD.with_warning(Hue::new(0.84, 0.15, 90.0).corridor(80.0, 100.0));

const PAPER: Seed = Seed::new([0xfb, 0xf7, 0xef])
    .base([0xe7, 0xdd, 0xcc])
    .workspace([0xf6, 0xf0, 0xe4])
    .ink([0x2b, 0x21, 0x18])
    .accent([0xa5, 0x44, 0x28])
    .hues(OCHRE);

const MIST: Seed = Seed::new([0xf6, 0xf9, 0xfc])
    .base([0xcf, 0xdb, 0xe6])
    .workspace([0xec, 0xf2, 0xf7])
    .ink([0x12, 0x20, 0x2e])
    .accent([0x1f, 0x5f, 0xa8]);

const SAGE: Seed = Seed::new([0xf4, 0xf7, 0xf0])
    .base([0xcd, 0xd8, 0xc6])
    .workspace([0xe9, 0xef, 0xe3])
    .ink([0x18, 0x22, 0x18])
    .accent([0x26, 0x44, 0x33]);

const HARBOR: Seed = Seed::new([0x17, 0x24, 0x37])
    .base([0x0a, 0x12, 0x1e])
    .ink([0xe6, 0xee, 0xf8])
    .accent([0x7c, 0xc0, 0xff]);

const PINE: Seed = Seed::new([0x18, 0x29, 0x21])
    .base([0x0b, 0x14, 0x10])
    .ink([0xe8, 0xf1, 0xe8])
    .accent([0xb4, 0xd9, 0x72]);

const EMBER: Seed = Seed::new([0x2a, 0x20, 0x1b])
    .base([0x13, 0x0e, 0x0b])
    .ink([0xf6, 0xec, 0xe2])
    .accent([0xff, 0x9e, 0x6b])
    .hues(OCHRE);

const PLUM: Seed = Seed::new([0x29, 0x1d, 0x32])
    .base([0x13, 0x0c, 0x19])
    .ink([0xf3, 0xe9, 0xf5])
    .accent([0xf0, 0x9f, 0xc8]);

impl Theme {
    /// Every theme: the light ones, then the dark ones.
    pub const ALL: [Self; 9] = [
        Self::Light,
        Self::Paper,
        Self::Mist,
        Self::Sage,
        Self::Dark,
        Self::Harbor,
        Self::Pine,
        Self::Ember,
        Self::Plum,
    ];

    /// Its name, `Pine`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Paper => "Paper",
            Self::Mist => "Mist",
            Self::Sage => "Sage",
            Self::Dark => "Dark",
            Self::Harbor => "Harbor",
            Self::Pine => "Pine",
            Self::Ember => "Ember",
            Self::Plum => "Plum",
        }
    }

    /// The colours it is counted from; `None` — the samples are written out.
    pub const fn seed(self) -> Option<Seed> {
        Some(match self {
            Self::Light | Self::Dark => return None,
            Self::Paper => PAPER,
            Self::Mist => MIST,
            Self::Sage => SAGE,
            Self::Harbor => HARBOR,
            Self::Pine => PINE,
            Self::Ember => EMBER,
            Self::Plum => PLUM,
        })
    }

    /// Its colours, for [`Look::build`](crate::scheme::Look::build).
    pub fn palette(self) -> Palette {
        match (self, self.seed()) {
            (_, Some(seed)) => seed.palette(),
            (Self::Light, None) => Palette::light(),
            (_, None) => Palette::dark(),
        }
    }
}

/// Its name, for a list to choose from (`select`).
impl fmt::Display for Theme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests;
