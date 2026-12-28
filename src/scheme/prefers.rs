//! What the system and the person ask of every window, in one place, like the CSS media features
//! `prefers-reduced-motion`, `prefers-color-scheme`, `prefers-contrast` and the system text size.
//!
//! The application reads them from its platform and puts them into [`super::Options::prefers`]; the kit
//! reads them back from the look in force. `reduced_motion` stops every transition and every frame
//! subscription ([`crate::motion`]). The other fields are carried for the application's own use
//! and for parts that follow them later.

use iced::Subscription;
use iced::theme::Mode;

/// The `prefers-*` media features of a window. Build it from its default and set the fields.
///
/// [`Options::prefers`]: super::Options::prefers
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Prefers {
    /// `prefers-reduced-motion: reduce`: every duration is 0, nothing is animated.
    pub reduced_motion: bool,
    /// `prefers-color-scheme`: what the system theme is.
    pub color_scheme: ColorScheme,
    /// `prefers-contrast`.
    pub contrast: Contrast,
    /// The system text size as a factor (1.0 is the default size).
    pub text_scale: f32,
}

impl Default for Prefers {
    fn default() -> Self {
        Self {
            reduced_motion: false,
            color_scheme: ColorScheme::NoPreference,
            contrast: Contrast::NoPreference,
            text_scale: 1.0,
        }
    }
}

/// `prefers-color-scheme`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum ColorScheme {
    /// The system does not say.
    #[default]
    NoPreference,
    /// A light system theme.
    Light,
    /// A dark system theme.
    Dark,
}

impl From<Mode> for ColorScheme {
    fn from(mode: Mode) -> Self {
        match mode {
            Mode::Light => Self::Light,
            Mode::Dark => Self::Dark,
            Mode::None => Self::NoPreference,
        }
    }
}

/// `prefers-contrast`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Contrast {
    /// The system does not say.
    #[default]
    NoPreference,
    /// More contrast is asked for.
    More,
    /// Less contrast is asked for.
    Less,
}

/// The system theme as it changes while the window is open (`prefers-color-scheme` as a media
/// query listener): a message each time the person switches between a light and a dark system.
/// Put the message's value into [`Prefers::color_scheme`] and the look again.
pub fn color_scheme_changes() -> Subscription<ColorScheme> {
    iced::system::theme_changes().map(ColorScheme::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_asks_for_nothing() {
        let prefers = Prefers::default();
        assert!(!prefers.reduced_motion);
        assert_eq!(prefers.color_scheme, ColorScheme::NoPreference);
        assert_eq!(prefers.contrast, Contrast::NoPreference);
        assert!((prefers.text_scale - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn the_system_theme_maps_to_the_scheme() {
        assert_eq!(ColorScheme::from(Mode::Dark), ColorScheme::Dark);
        assert_eq!(ColorScheme::from(Mode::Light), ColorScheme::Light);
        assert_eq!(ColorScheme::from(Mode::None), ColorScheme::NoPreference);
    }
}
