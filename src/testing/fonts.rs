//! The fonts the tests draw with, and no others.
//!
//! A line whose font is not loaded, in its very weight, is laid out in whatever the machine has: Segoe
//! UI on Windows, DejaVu Sans on Linux. So is a sign the font has not. A width measured so, or a
//! reference picture drawn so, holds on one machine alone. iced embeds the regular weight of Fira Sans
//! only, so the strong words of the kit's own sheets were drawn by the system; the bold weight is here.
//!
//! Where the tests are to be the same on every machine the fonts of the system are taken away
//! ([`only_own`]): always in the kit's own tests, and in those of an application that asks for it with
//! `LUMORA_KIT_FONTS=own` in the environment. An application that brings no fonts of its own has no
//! others, so it is not the default.

use std::borrow::Cow;
use std::sync::{Once, OnceLock};

use iced::Font;
use iced::advanced::graphics::text::{cosmic_text, font_system, to_attributes};
use iced::font::Family;

/// Fira Sans Bold 4.203, the version of the regular weight that iced embeds. SIL OFL 1.1
/// (`fonts/FiraSans-LICENSE.txt`), as released.
const BOLD: &[u8] = include_bytes!("fonts/FiraSans-Bold.ttf");

/// Fira Mono Regular 3.206, for the signs of the kit that Fira Sans has not: the mark of a tab. No role
/// of a sample names it: the renderer finds it by itself, as an application finds a font of the system.
/// It is also the other face of a test about two. SIL OFL 1.1 (`fonts/FiraMono-LICENSE.txt`), as
/// released.
#[cfg(test)]
const MONO_FILE: &[u8] = include_bytes!("fonts/FiraMono-Regular.ttf");

/// The face of [`MONO_FILE`]: every digit and letter is as wide as another.
#[cfg(test)]
#[allow(
    clippy::disallowed_methods,
    reason = "the tests name the fonts they draw with"
)]
pub(crate) const MONO: Font = Font::with_name("Fira Mono");

/// Loads the bold weight of [`super::FONT`], once. Whoever names the font calls it.
pub(super) fn load() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut fonts = font_system().write().expect("the fonts of the renderer");
        fonts.load_font(Cow::Borrowed(BOLD));
        #[cfg(test)]
        fonts.load_font(Cow::Borrowed(MONO_FILE));
    });
}

/// Whether the tests of this process take no fonts of the machine.
fn asked() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| {
        cfg!(test) || std::env::var("LUMORA_KIT_FONTS").is_ok_and(|own| own == "own")
    })
}

/// Takes the fonts of the machine away, once: what is left came from the bytes of the program, and a
/// frame is the same everywhere. A sign none of them has is an empty box, on every machine alike.
pub(crate) fn only_own() {
    static ONCE: Once = Once::new();
    if !asked() {
        return;
    }
    ONCE.call_once(|| {
        let mut fonts = font_system().write().expect("the fonts of the renderer");
        let db = fonts.raw().db_mut();
        let of_the_machine: Vec<_> = db
            .faces()
            .filter(|face| !matches!(face.source, cosmic_text::fontdb::Source::Binary(_)))
            .map(|face| face.id)
            .collect();
        for id in of_the_machine {
            db.remove_face(id);
        }
    });
}

/// Whether a line in `font` is laid out in that very font: its family is loaded in its weight.
/// [`Font::DEFAULT`] never is: it is the sans serif of the machine. Nor is [`Font::MONOSPACE`].
fn loaded(font: Font) -> bool {
    let Family::Name(name) = font.family else {
        return false;
    };
    let wanted = to_attributes(font);
    let mut fonts = font_system().write().expect("the fonts of the renderer");
    fonts.raw().db().faces().any(|face| {
        face.weight == wanted.weight
            && face.style == wanted.style
            && face.families.iter().any(|(family, _)| family == name)
    })
}

/// Stops a test that measures a line in a font that is not loaded: with the fonts of the machine away it
/// would be laid out in some other one without a word.
pub(crate) fn measured_in(font: Font) {
    assert!(
        !asked() || loaded(font),
        "{font:?} is not loaded, and the line would be measured in another font: put the look of the \
         application in, with its fonts, before the first word is measured"
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FONT, Theme, palette};

    /// Both weights of the font of the tests are there as soon as a sample names it, and nothing else
    /// passes for them.
    #[test]
    fn the_strong_words_of_a_sample_have_their_own_font() {
        let fonts = palette(Theme::Dark).fonts;
        for font in [
            fonts.body,
            fonts.body_strong,
            fonts.head_strong,
            fonts.mono_strong,
        ] {
            assert!(loaded(font), "{font:?}");
        }
        let thin = Font {
            weight: iced::font::Weight::Thin,
            ..FONT
        };
        for font in [thin, Font::DEFAULT, Font::MONOSPACE] {
            assert!(!loaded(font), "{font:?}");
        }
    }

    /// The first look takes the fonts of the machine away, and the renderer has those of the kit's
    /// tests and iced's own alone.
    #[test]
    fn a_test_draws_with_no_font_of_the_machine() {
        crate::scheme::with(|_| ());
        let mut fonts = font_system().write().expect("the fonts of the renderer");
        let mut names: Vec<String> = (fonts.raw().db().faces())
            .map(|face| face.post_script_name.clone())
            .collect();
        names.sort();
        let own = ["FiraMono-Regular", "FiraSans-Bold", "FiraSans-Regular"];
        assert!(own.iter().all(|own| names.iter().any(|name| name == own)));
        assert_eq!(
            names.len(),
            own.len() + 1,
            "and the icons of iced: {names:?}"
        );
    }
}
