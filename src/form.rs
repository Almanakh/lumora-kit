//! The form of a part in web terms: `variant` and `size`, as on a button in shadcn / Radix
//! (`<Button variant="ghost" size="sm">`). A part takes a size only this way, as a type rather than a
//! number: the number behind each size lives in the measure table (`Kind`).
//!
//! | Web | Kit |
//! |---|---|
//! | `variant="secondary"` (default here) | [`Variant::Secondary`]: a plate with a border |
//! | `variant="default"` / `primary` | [`Variant::Primary`]: fill of the selection color, "do it" |
//! | `variant="destructive"` | [`Variant::Danger`]: border and word in the record color |
//! | `variant="ghost"` | [`Variant::Ghost`]: flat at rest, filled under the mouse (in a tray) |
//! | `size="sm"` | [`Size::Sm`]: a button in a list row (`ROW_BUTTON`) |
//! | `size="default"` / `md` | [`Size::Md`]: regular (`BUTTON`) |
//! | `size="lg"` | [`Size::Lg`]: large, 32 px (`h-8`) |

use crate::standard::{self, Kind};

/// Look of a part, like `variant` on the web.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Variant {
    /// Regular: a raised plate with a border.
    #[default]
    Secondary,
    /// Main, the "do it" action: fill of the selection color.
    Primary,
    /// Dangerous: the main button of a window that discards something for good; border and word in
    /// `danger`.
    Danger,
    /// Quiet: flat at rest, filled under the mouse (a tray item, a gesture bar).
    Ghost,
}

/// Size of a part, like `size` on the web.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Size {
    /// In a list row: the row height minus 4.
    Sm,
    /// Regular.
    #[default]
    Md,
    /// Large, 32 px (`h-8`): a button that stands on its own.
    Lg,
}

impl Size {
    /// Side of an icon button (`key`) of this size: the small one is 20, for list rows (rows under
    /// 30 px, bar rulers); regular is 24, the height of a control row; large is 32 (`h-8`).
    pub const fn key_side(self) -> f32 {
        match self {
            Self::Sm => standard::ROW_LIST,
            Self::Md => standard::ROW_CONTROL,
            Self::Lg => standard::scale::SPACE_8,
        }
    }

    /// The table measure of this size for a button with a word.
    pub const fn button(self) -> Kind {
        match self {
            Self::Sm => standard::ROW_BUTTON,
            Self::Md => standard::BUTTON,
            Self::Lg => Kind {
                height: standard::scale::SPACE_8,
                ..standard::BUTTON
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three sizes of a button and of an icon key are three different heights.
    #[test]
    fn every_size_is_taller_than_the_one_before() {
        let sizes = [Size::Sm, Size::Md, Size::Lg];
        for pair in sizes.windows(2) {
            assert!(
                pair[0].button().height < pair[1].button().height,
                "{pair:?}"
            );
            assert!(pair[0].key_side() < pair[1].key_side(), "{pair:?}");
        }
    }
}
