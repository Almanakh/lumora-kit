//! Layout by the room a part is given, as media and container queries (`@media`, `@container`) in the
//! web: by the width of its own room, not of the whole window, so it is right in a panel beside others
//! too.
//!
//! - [`by_width`] builds another content for another width;
//! - `parts::flex` (the feature `flex`) changes the rules of a box at a width and keeps its content:
//!   `.column().at(query::MD, |it| it.row())`;
//! - [`columns`] is how many columns fit;
//! - [`beside`] is the one rule for a secondary word in a narrow row. A narrow panel does not cut such
//!   words to "…" one letter at a time: they go whole, and the name keeps its room.

use iced::{Element, Length};

/// The widths where a layout is usually changed (`sm`, `md`, `lg`, `xl`, `2xl` of the web), in points:
/// at this one and wider.
pub const SM: f32 = 640.0;
/// See [`SM`].
pub const MD: f32 = 768.0;
/// See [`SM`].
pub const LG: f32 = 1024.0;
/// See [`SM`].
pub const XL: f32 = 1280.0;
/// See [`SM`].
pub const XXL: f32 = 1536.0;

/// Content by the width it is given (`@container`): `view` is asked again whenever the width is another
/// one. It fills the width and is as high as the content.
///
/// ```ignore
/// by_width(|width| if width >= query::MD { table(&rows) } else { cards(&rows) })
/// ```
///
/// What the content remembers, such as the place of a scroll, is kept while its shape stays the same.
#[doc(alias("@media", "@container", "breakpoint", "responsive"))]
pub fn by_width<'a, M: 'a, E>(view: impl Fn(f32) -> E + 'a) -> Element<'a, M>
where
    E: Into<Element<'a, M>>,
{
    iced::widget::responsive(move |room| view(room.width).into())
        .height(Length::Shrink)
        .into()
}

/// How many columns at least `least` wide stand in `room` with `gap` between them, and one where there is
/// not even room for that. A grid with `auto_fill([minmax(least, Fr(1.0))])` makes as many; this is for what
/// has to be known before it is laid out.
pub fn columns(room: f32, least: f32, gap: f32) -> usize {
    if least > room {
        return 1;
    }
    1 + ((room - least) / (least + gap)) as usize
}

/// The least room a name keeps beside its secondary words: six spacing steps (24 px each) — about
/// a dozen letters of the list's text, enough to tell names apart.
pub const NAME_MIN: f32 = 4.0 * crate::standard::scale::SPACE_6;

/// Whether a secondary word `extra` wide (a rate, a count, a parent folder; with its gap) goes beside a
/// name in `room`: the name keeps at least [`NAME_MIN`].
pub fn beside(room: f32, extra: f32) -> bool {
    room - extra >= NAME_MIN
}

#[cfg(test)]
mod tests {
    use iced::Size;
    use iced::widget::{column, row, space, text};

    use super::*;

    #[test]
    fn a_secondary_word_goes_when_the_name_would_get_too_little() {
        assert!(beside(NAME_MIN + 30.0, 30.0));
        assert!(!beside(NAME_MIN + 29.0, 30.0));
        assert!(
            !beside(40.0, 0.0),
            "a name narrower than the least keeps all the room it has"
        );
    }

    #[test]
    fn the_content_is_built_for_the_width_of_its_own_room() {
        let said = |width: f32| {
            let part = by_width(|width| if width >= MD { "wide" } else { "narrow" });
            // The part has the window less a panel beside it, and lies over the words below.
            let view: Element<'static, ()> =
                row![space().width(100), column![part, text("below")]].into();
            crate::testing::texts(view, Size::new(width, 100.0))
        };
        let wide = said(100.0 + MD);
        assert_eq!(wide[0].0, "wide");
        assert_eq!(wide[1].1.y, wide[0].1.height, "as high as the content");
        assert_eq!(said(99.0 + MD)[0].0, "narrow");
    }
}
