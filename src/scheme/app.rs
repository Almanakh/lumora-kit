//! The application's own colour variables, next to the kit's general tokens: like custom
//! properties in CSS (`--key-white`) beside those of a framework. The kit knows nothing about what
//! they mean; it keeps them in the palette, fits their contrast with the same ink function as its
//! own tokens when the look is built, and shows their names in the inspector.
//!
//! An application declares its variables as constants and gives each theme its values:
//!
//! ```
//! use lumora_kit::scheme::{AppColors, AppToken, Ground, Palette};
//! use iced::Color;
//!
//! const KEY_WHITE: AppToken = AppToken::surface("key-white");
//! const KEY_LABEL: AppToken = AppToken::text("key-label", &[Ground::App("key-white")]);
//!
//! // The tables are `#[non_exhaustive]`: start from a sample and set its fields.
//! let mut palette = Palette::dark();
//! palette.app = AppColors::EMPTY
//!     .with(KEY_WHITE, Color::WHITE)
//!     .with(KEY_LABEL, Color::BLACK);
//! # let _ = palette;
//! ```
//!
//! and reads them with [`crate::theme::app`]. The table has a fixed capacity, so the look stays
//! `Copy` and nothing is allocated while drawing.

use iced::Color;

use super::Look;

/// How many own variables a palette holds.
pub const CAPACITY: usize = 64;

/// A background an own variable is fitted to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Ground {
    /// The general `panel` token.
    Panel,
    /// The general `workspace` token.
    Workspace,
    /// The island surface (`raise`).
    Raise,
    /// The sunken tray (`tray`).
    Tray,
    /// The window background (`base`).
    Base,
    /// Another own variable, by name; it is read after its own fit.
    App(&'static str),
}

/// What an own variable is: the contrast it keeps after the look is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Ink {
    /// A background or fill: taken as it is.
    Surface,
    /// Graphics (lines, rings, icons): at least 3 : 1 against every background in `on`.
    Graphic {
        /// The backgrounds it lies on.
        on: &'static [Ground],
    },
    /// Text: at least 4.5 : 1 against every background in `on`; reference sheets replace it like
    /// the general text inks.
    Text {
        /// The backgrounds it lies on.
        on: &'static [Ground],
    },
}

/// An own variable of the application: its name (shown by the inspector, and the key in
/// [`AppColors`]) and the contrast it keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct AppToken {
    /// The name, in the CSS style: `key-white`.
    pub name: &'static str,
    /// The contrast it keeps.
    pub ink: Ink,
}

impl AppToken {
    /// A background or fill, taken as it is.
    pub const fn surface(name: &'static str) -> Self {
        Self {
            name,
            ink: Ink::Surface,
        }
    }

    /// Graphics that keep 3 : 1 against `on`.
    pub const fn graphic(name: &'static str, on: &'static [Ground]) -> Self {
        Self {
            name,
            ink: Ink::Graphic { on },
        }
    }

    /// Text that keeps 4.5 : 1 against `on`.
    pub const fn text(name: &'static str, on: &'static [Ground]) -> Self {
        Self {
            name,
            ink: Ink::Text { on },
        }
    }
}

/// The values of the own variables in one theme.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct AppColors {
    entries: [Option<(AppToken, Color)>; CAPACITY],
    len: usize,
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

impl Default for AppColors {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl AppColors {
    /// No own variables.
    pub const EMPTY: Self = Self {
        entries: [None; CAPACITY],
        len: 0,
    };

    /// The table with `token` set to `color`; a variable of the same name is replaced.
    ///
    /// # Panics
    ///
    /// When the table is full ([`CAPACITY`]); in a `const` this is a build error.
    pub const fn with(mut self, token: AppToken, color: Color) -> Self {
        let mut i = 0;
        while i < self.len {
            if let Some((old, _)) = self.entries[i]
                && same(old.name, token.name)
            {
                self.entries[i] = Some((token, color));
                return self;
            }
            i += 1;
        }
        assert!(self.len < CAPACITY, "too many own colour variables");
        self.entries[self.len] = Some((token, color));
        self.len += 1;
        self
    }

    /// The value of the variable named `name`.
    pub fn by_name(&self, name: &str) -> Option<Color> {
        self.iter()
            .find_map(|(token, color)| (token.name == name).then_some(color))
    }

    /// The value of `token`.
    pub fn get(&self, token: AppToken) -> Option<Color> {
        self.by_name(token.name)
    }

    /// The variables in the order they were set.
    pub fn iter(&self) -> impl Iterator<Item = (AppToken, Color)> + '_ {
        self.entries[..self.len].iter().flatten().copied()
    }

    /// The values after the contrast fit against the colours of `look` (general tokens already
    /// final). A variable is fitted after the ones it lies on, when they come first.
    pub(super) fn fitted(self, look: &Look) -> Self {
        let mut out = self;
        for i in 0..self.len {
            let Some((token, color)) = self.entries[i] else {
                continue;
            };
            let contrast = look.choice.prefers.contrast;
            let (on, floor) = match token.ink {
                Ink::Surface => continue,
                Ink::Graphic { on } => (on, crate::ink::GRAPHIC_MIN),
                Ink::Text { on } => (on, crate::ink::TEXT_MIN),
            };
            let grounds: Vec<Color> = on.iter().map(|ground| out.ground(*ground, look)).collect();
            let floor = contrast.floor(floor);
            out.entries[i] = Some((token, crate::ink::fit(color, &grounds, floor)));
        }
        out
    }

    fn ground(&self, ground: Ground, look: &Look) -> Color {
        match ground {
            Ground::Panel => look.colors.panel,
            Ground::Workspace => look.colors.workspace,
            Ground::Raise => look.materials.raise,
            Ground::Tray => look.materials.tray,
            Ground::Base => look.materials.base,
            Ground::App(name) => self.by_name(name).unwrap_or(look.colors.panel),
        }
    }

    /// Paints every text variable with `ink` (reference sheets, `crate::scheme::set_sheet_ink`).
    pub(super) fn paint_text(&mut self, ink: Color) {
        for (token, color) in self.entries[..self.len].iter_mut().flatten() {
            if matches!(token.ink, Ink::Text { .. }) {
                *color = ink;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scheme::{Options, Palette};

    const PLATE: AppToken = AppToken::surface("plate");
    const LABEL: AppToken = AppToken::text("label", &[Ground::App("plate")]);
    const RING: AppToken = AppToken::graphic("ring", &[Ground::Raise]);

    fn look(app: AppColors) -> Look {
        Look::build(
            Palette {
                app,
                ..Palette::dark()
            },
            Options::default(),
        )
    }

    #[test]
    fn a_variable_set_twice_keeps_one_place_and_the_last_value() {
        let table = AppColors::EMPTY
            .with(PLATE, Color::BLACK)
            .with(PLATE, Color::WHITE);
        assert_eq!(table.iter().count(), 1);
        assert_eq!(table.get(PLATE), Some(Color::WHITE));
        assert_eq!(table.get(LABEL), None);
    }

    #[test]
    fn a_surface_is_taken_as_it_is() {
        let grey = Color::from_rgb8(0x40, 0x40, 0x40);
        let built = look(AppColors::EMPTY.with(PLATE, grey));
        assert_eq!(built.app.get(PLATE), Some(grey));
    }

    #[test]
    fn text_on_an_own_plate_is_fitted_to_four_and_a_half() {
        let plate = Color::from_rgb8(0x30, 0x30, 0x30);
        let dull = Color::from_rgb8(0x50, 0x50, 0x50);
        let built = look(AppColors::EMPTY.with(PLATE, plate).with(LABEL, dull));
        let label = built.app.get(LABEL).expect("label");
        assert!(crate::ink::contrast(label, plate) >= crate::ink::TEXT_MIN);
    }

    #[test]
    fn graphics_that_already_read_stay_bit_for_bit() {
        let bright = Color::from_rgb8(0xee, 0xee, 0xee);
        let built = look(AppColors::EMPTY.with(RING, bright));
        assert_eq!(built.app.get(RING), Some(bright));
    }

    #[test]
    fn a_dim_ring_is_lifted_to_three_to_one() {
        let dim = Color::from_rgb8(0x20, 0x22, 0x26);
        let built = look(AppColors::EMPTY.with(RING, dim));
        let ring = built.app.get(RING).expect("ring");
        assert!(crate::ink::contrast(ring, built.materials.raise) >= crate::ink::GRAPHIC_MIN);
    }
}
