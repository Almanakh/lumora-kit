//! Ink chosen for the place it lands on.
//!
//! - [`fit()`] is the one ink function: a color for a background with a guaranteed contrast floor,
//!   hue first, then black or white; the text hierarchy.
//!
//! Listing every part's place (`Ground`), ink (`Ink`) and states, checking that list against the
//! floors and recording the exceptions is left to the application.

pub mod fit;

pub(crate) use fit::fit_by;
pub use fit::{
    GRAPHIC_MIN, QUIET_MIN, TEXT_MIN, contrast, contrast_color, extreme, fit, fit_lch, fit_near,
    text,
};
