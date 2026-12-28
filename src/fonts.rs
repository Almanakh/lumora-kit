//! The fonts of a look, by role. The kit carries no font files and names no families: an application
//! loads its own fonts and hands them in with the palette; without any, every role is iced's
//! default font.

use iced::Font;

/// The fonts of a look: part of `Look`, so that parts do not name fonts themselves. The application
/// hands its own in with the palette ([`crate::scheme::Palette::fonts`]): take [`Fonts::every`] of one
/// font and set the roles that differ. The sample palettes use [`Fonts::ICED`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Fonts {
    /// The text of the window.
    pub body: Font,
    /// Strong text: captions in capitals, readouts, names.
    pub body_strong: Font,
    /// Headings and names.
    pub head: Font,
    /// Large headings and captions in capitals.
    pub head_strong: Font,
    /// Monospace numbers in tables and grids.
    pub mono: Font,
    /// Monospace numbers in readouts: position and rate.
    pub mono_strong: Font,
    /// Numbers of one width beside words: knob and fader values.
    pub numbers: Font,
    /// The same, strong: the value plate over a knob.
    pub numbers_strong: Font,
}

impl Default for Fonts {
    /// [`Fonts::ICED`]: the application brings no fonts of its own.
    fn default() -> Self {
        Self::ICED
    }
}

impl Fonts {
    /// iced's own default font in every role: an application that brings no fonts of its own.
    pub const ICED: Self = Self::every(Font::DEFAULT);

    /// One font in every role; the strong roles take its bold weight.
    pub const fn every(font: Font) -> Self {
        let strong = Font {
            weight: iced::font::Weight::Bold,
            ..font
        };
        Self {
            body: font,
            body_strong: strong,
            head: font,
            head_strong: strong,
            mono: font,
            mono_strong: strong,
            numbers: font,
            numbers_strong: strong,
        }
    }
}

#[cfg(test)]
mod tests {
    use iced::{Element, Font, Size};

    use super::Fonts;
    use crate::measure::{Face, FontKind, measured};
    use crate::parts::table;
    use crate::parts::word::{self, TailLook};
    use crate::scheme::{self, Look, Options, Palette};
    use crate::testing;

    /// A second face beside the font of the tests: every digit and letter is as wide as another.
    const OTHER: Font = Font::MONOSPACE;

    fn wear(fonts: Fonts) {
        let palette = Palette {
            fonts,
            ..testing::Theme::Dark.palette()
        };
        scheme::set(Look::build(palette, Options::default()));
    }

    /// The fonts of the tests with one role in another face.
    fn with(role: impl Fn(&mut Fonts)) -> Fonts {
        let mut fonts = Fonts::every(testing::FONT);
        role(&mut fonts);
        fonts
    }

    fn drawn(view: Element<'static, ()>) -> Vec<u8> {
        testing::pixels(view, Size::new(160.0, 40.0), 1.0)
    }

    /// The width of a line is measured in the font its role has in the look, so a part cuts it
    /// where it is drawn.
    #[test]
    fn a_line_is_measured_in_the_font_of_its_role() {
        type Role = fn(&mut Fonts);
        let line = "iiiiiiiiii";
        let width = |kind| measured(line, Face { size: 14.0, kind });
        wear(Fonts::every(testing::FONT));
        let narrow = width(FontKind::Regular);
        let roles: [(FontKind, Role); 4] = [
            (FontKind::Regular, |fonts| fonts.body = OTHER),
            (FontKind::Bold, |fonts| fonts.body_strong = OTHER),
            (FontKind::Mono, |fonts| fonts.mono = OTHER),
            (FontKind::Head, |fonts| fonts.head = OTHER),
        ];
        for (kind, role) in roles {
            wear(with(role));
            let wide = width(kind);
            assert!(wide > narrow + 5.0, "{kind:?}: {wide} vs {narrow}");
            for (rest, _) in roles.iter().filter(|(rest, _)| *rest != kind) {
                assert!(
                    width(*rest) < wide - 5.0,
                    "{rest:?} took the font of {kind:?}"
                );
            }
        }
        testing::rebuild();
    }

    /// Numbers in a table and the count of a button are drawn in the monospace font of the look;
    /// words beside them do not take it.
    #[test]
    fn numbers_are_drawn_in_the_monospace_font_of_the_look() {
        type View = fn() -> Element<'static, ()>;
        let parts: [(&str, bool, View); 6] = [
            ("a number of a table", true, || table::value("11:11", true)),
            ("a word of a table", false, || table::value("11:11", false)),
            ("a count", true, || {
                let word = word::word("Used").tail("111");
                word.tail_look(TailLook::Mono).on_press(()).into()
            }),
            ("a count of a button off", true, || {
                let word = word::word("Used").tail("111");
                word.tail_look(TailLook::Mono).into()
            }),
            ("a mark", true, || {
                let word = word::word("Used").tail("111");
                word.tail_look(TailLook::Mark).into()
            }),
            ("a quiet tail", false, || {
                word::word("Used").tail("111").on_press(()).into()
            }),
        ];
        for (name, mono, view) in parts {
            wear(Fonts::every(testing::FONT));
            let before = drawn(view());
            wear(with(|fonts| fonts.mono = OTHER));
            assert_eq!(before != drawn(view()), mono, "{name}");
        }
        testing::rebuild();
    }
}
