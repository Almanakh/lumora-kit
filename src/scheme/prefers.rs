//! What the system and the person ask of every window, in one place, like the CSS media features
//! `prefers-reduced-motion`, `prefers-color-scheme`, `prefers-contrast` and the system text size.
//!
//! The application reads them from its platform and puts them into [`super::Options::prefers`]; the kit
//! reads them back from the look in force:
//!
//! - `reduced_motion` stops every transition and every frame subscription ([`crate::motion`]);
//! - `contrast` makes the words, the icons and the lines of the look stand further from their
//!   grounds when it is built ([`Contrast::More`]);
//! - `color_scheme` is for the application, which has the palettes: it takes the dark or the light one;
//! - `text_scale` is for the application too: iced lays out and draws a window at one scale, and that
//!   is asked of the application ([`Prefers::zoom`]).

use iced::theme::Mode;
use iced::{Color, Subscription};

use crate::ink;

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
    /// The system text size as a factor (1.0 is the default size). See [`Prefers::zoom`].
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

/// The largest and the smallest text a person can ask for, as a factor.
const ZOOM: std::ops::RangeInclusive<f32> = 0.5..=4.0;

impl Prefers {
    /// How much larger the whole page is for the text size of the system: a browser zooms the page by it,
    /// and so nothing is cut and no words leave their part.
    ///
    /// Multiply the scale of the window by it, and tell the look the scale there is then:
    ///
    /// ```
    /// use lumora_kit::scheme::Options;
    ///
    /// struct App {
    ///     options: Options,
    ///     /// The zoom chosen in the application (Ctrl and + in a browser).
    ///     zoom: f32,
    /// }
    ///
    /// // iced::application(..).scale_factor(App::scale_factor)
    /// impl App {
    ///     fn scale_factor(&self) -> f32 {
    ///         self.zoom * self.options.prefers.zoom()
    ///     }
    /// }
    /// # let app = App { options: Options::default(), zoom: 1.0 };
    /// # assert_eq!(app.scale_factor(), 1.0);
    /// ```
    pub fn zoom(&self) -> f32 {
        if self.text_scale.is_finite() {
            self.text_scale.clamp(*ZOOM.start(), *ZOOM.end())
        } else {
            1.0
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
    /// More contrast is asked for: the words of the look keep 7 : 1 against their grounds and not
    /// 4.5 : 1, icons 4.5 : 1 and not 3 : 1, and the lines round parts and between them, faint
    /// otherwise, 3 : 1. A field, a button, a list and a menu that are told from the panel by their
    /// fill alone have such a line round them. What already stands as far stays as it is. The words on
    /// a coloured fill keep 4.5 : 1.
    More,
    /// Less contrast is asked for. The kit has a floor under its words and does not go below it; an
    /// application may have a palette for this.
    Less,
}

/// The floor of words where more contrast is asked for: WCAG AAA.
const TEXT_MORE: f32 = 7.0;

impl Contrast {
    /// The floor of an ink, `floor` where nothing is asked for.
    pub(crate) fn floor(self, floor: f32) -> f32 {
        match self {
            Self::More if floor >= ink::TEXT_MIN => floor.max(TEXT_MORE),
            Self::More => floor.max(ink::TEXT_MIN),
            Self::NoPreference | Self::Less => floor,
        }
    }

    /// The line `line`, clear or not, so that it is seen on every one of `grounds`; `None`: as it is.
    pub(crate) fn line(self, line: Color, grounds: &[Color]) -> Option<Color> {
        let ground = grounds.first().filter(|_| self == Self::More)?;
        let laid = crate::state::over(line, *ground);
        Some(ink::fit(laid, grounds, ink::GRAPHIC_MIN))
    }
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
    fn the_text_size_is_a_zoom() {
        let zoom = |text_scale| {
            Prefers {
                text_scale,
                ..Prefers::default()
            }
            .zoom()
        };
        assert_eq!(
            [1.0, 1.75, 0.0, 9.0, f32::NAN].map(zoom),
            [1.0, 1.75, 0.5, 4.0, 1.0]
        );
    }

    #[test]
    fn the_system_theme_maps_to_the_scheme() {
        assert_eq!(ColorScheme::from(Mode::Dark), ColorScheme::Dark);
        assert_eq!(ColorScheme::from(Mode::Light), ColorScheme::Light);
        assert_eq!(ColorScheme::from(Mode::None), ColorScheme::NoPreference);
    }
}
