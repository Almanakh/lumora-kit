//! "Show more": a quiet line of words and one arrow that opens or closes what is folded away —
//! "3 more ⌄" under the first few controls of a panel, "Less ⌃" under all of them, "3 more ›" at
//! the end of a group head. The words are the program's; the kit gives their form: the faint text
//! tone at the label size, one inline chevron pointing where the content will go, the whole line a
//! list row (its hover plate and press layer). Like `<details><summary>` with quiet text.
//!
//! [`tail()`] is the words and the arrow alone, for a line that has more in it (a group head);
//! [`line()`] is a whole pressable line of its own; [`form_line()`] is that line among the rows of a
//! form ([`form_row`](super::form_row)): its words start where their names do.

use iced::widget::{row as line_of, space};
use iced::{Alignment, Color, Element, Length::Fill};

use crate::parts::chevron::{self, Way};
use crate::parts::list_row::{self, row as list_look};
use crate::standard::scale::{SPACE_0_5, SPACE_1, SPACE_2_5};
use crate::{ink, text, theme};

/// The ink of the words and the arrow: the faint text tone, fitted to every ground of a list row
/// so it reads under the mouse and when pressed too and does not jump when the mouse comes.
#[must_use]
pub fn ink() -> Color {
    list_look::ink_on(
        theme::text_faint(),
        &list_look::list_grounds(),
        ink::TEXT_MIN,
    )
}

/// The words and the arrow `way` in `ink` (usually [`ink()`]), a hair apart: the spare margin of the
/// arrow's cell alone leaves it leaning on the last letter.
pub fn tail<'a, M: 'a>(words: impl Into<String>, way: Way, ink: Color) -> Element<'a, M> {
    line_of![
        text::label(
            words,
            crate::standard::text(crate::standard::scale::TEXT_XS)
        )
        .color(ink),
        chevron::inline(way, ink),
    ]
    .spacing(SPACE_0_5)
    .align_y(Alignment::Center)
    .into()
}

/// A whole line: `words` and the arrow `way` at its start, the rest of the width empty but
/// pressable; a press says `on_press`. "N more" takes [`Way::Down`] (the rest opens below),
/// "Less" [`Way::Up`].
#[doc(alias = "show_more")]
pub fn line<'a, M: Clone + 'a>(words: impl Into<String>, way: Way, on_press: M) -> Element<'a, M> {
    line_status(words, way, on_press, SPACE_2_5, None)
}

/// [`line()`] among the rows of a form: the words start at the left edge of the place it takes, as
/// the name of a [`form_row`](super::form_row::form_row) does, and the plate under the mouse goes a
/// step past the form on both sides, so it does not touch the first letter. The form keeps a field
/// of [`SPACE_2_5`] or more around its rows.
pub fn form_line<'a, M: Clone + 'a>(
    words: impl Into<String>,
    way: Way,
    on_press: M,
) -> Element<'a, M> {
    hanging(words, way, on_press, SPACE_2_5)
}

/// [`line()`] whose words start at the left edge of the place it takes and whose plate goes `field`
/// past it on both sides: `field` is what the panel around keeps free there.
pub(crate) fn hanging<'a, M: Clone + 'a>(
    words: impl Into<String>,
    way: Way,
    on_press: M,
    field: f32,
) -> Element<'a, M> {
    crate::outset::sideways(line_status(words, way, on_press, field, None), field)
}

/// [`line()`] drawn in `status` whatever the mouse does (reference sheets).
pub fn shown<'a, M: Clone + 'a>(
    words: impl Into<String>,
    way: Way,
    on_press: M,
    status: crate::state::Status,
) -> Element<'a, M> {
    line_status(words, way, on_press, SPACE_2_5, Some(status))
}

fn line_status<'a, M: Clone + 'a>(
    words: impl Into<String>,
    way: Way,
    on_press: M,
    field: f32,
    status: Option<crate::state::Status>,
) -> Element<'a, M> {
    let words = words.into();
    // A line that opens says it is closed; "Less" says it is open: what a screen reader expects of a
    // disclosure button.
    let meaning = crate::meaning::Meaning::new(crate::meaning::Role::Button, words.clone())
        .expanded(way == Way::Up);
    let content = line_of![tail(words, way, ink()), space().width(Fill)].align_y(Alignment::Center);
    let mut row = list_row::row_of(content)
        .padding([SPACE_1, field])
        .width(Fill)
        .checked(false);
    if let Some(status) = status {
        row = row.status(status);
    }
    crate::meaning::meant(Element::from(row.on_press(on_press)), meaning)
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::Size;

    fn shot(view: Element<'static, ()>) -> Vec<u8> {
        crate::testing::pixels(view, Size::new(160.0, 28.0), 1.0)
    }

    /// The arrow says which way the line opens: "more" down and "less" up are different drawings.
    #[test]
    fn the_arrow_follows_the_way() {
        assert_ne!(
            shot(line("3 more", Way::Down, ())),
            shot(line("3 more", Way::Up, ()))
        );
    }

    /// In a form the words start in the column of the names, at every scale of the text; the line
    /// takes the width and the height of a plain one, and its plate reaches past the form.
    #[test]
    fn in_a_form_the_words_start_where_the_names_do() {
        use iced::widget::{column, container};
        const FIELD: f32 = 20.0;
        const SIZE: Size = Size::new(200.0, 100.0);
        // The first column with ink on the rows `from..to`: the names' and the words' own.
        let first = |pixels: &[u8], from: usize, to: usize| {
            let width = SIZE.width as usize;
            let ground = &pixels[..4];
            (0..width)
                .find(|x| {
                    (from..to).any(|y| {
                        let at = (y * width + x) * 4;
                        pixels[at..at + 3]
                            .iter()
                            .zip(ground)
                            .any(|(a, b)| a.abs_diff(*b) > 24)
                    })
                })
                .expect("ink")
        };
        // The same letter in both, so its own bearing is the same.
        let form = |row: Element<'static, ()>| -> Element<'static, ()> {
            container(column![
                crate::parts::form_row::form_row("More", space()),
                row
            ])
            .padding(FIELD)
            .into()
        };
        let name = crate::standard::FORM_ROW.live().height as usize + FIELD as usize;
        let shot = |row| crate::testing::pixels(form(row), SIZE, 1.0);
        let pixels = shot(form_line("More", Way::Down, ()));
        let (names, words) = (
            first(&pixels, FIELD as usize, name),
            first(&pixels, name, SIZE.height as usize),
        );
        assert!(names.abs_diff(words) <= 1, "names {names}, words {words}");
        let plain = shot(line("More", Way::Down, ()));
        assert_eq!(
            first(&plain, name, SIZE.height as usize) - words,
            SPACE_2_5 as usize,
            "a plain line is a step to the right"
        );
        let lit = shot(crate::outset::sideways(
            shown("More", Way::Down, (), crate::state::Status::Pressed),
            SPACE_2_5,
        ));
        let changed = |x: usize| {
            (name..SIZE.height as usize).any(|y| {
                let at = (y * SIZE.width as usize + x) * 4;
                lit[at..at + 4] != pixels[at..at + 4]
            })
        };
        let edge = (FIELD - SPACE_2_5) as usize;
        assert!(changed(edge + 1), "the plate starts a step before the form");
        assert!(!changed(edge - 1), "and no further");
        let right = SIZE.width as usize - edge;
        assert!(
            changed(right - 2) && !changed(right),
            "the same on the right"
        );
    }

    /// The line is quiet: no pixel of it is brighter than the faint ink on its ground, so it never
    /// reads as a button or a heading.
    #[test]
    fn the_line_is_quiet() {
        let pixels = shot(line("3 more", Way::Down, ()));
        let faint = ink();
        let brightest = pixels
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]))
            .max()
            .unwrap_or(0);
        let limit = ((faint.r + faint.g + faint.b) * 255.0).round() as u32 + 3;
        assert!(brightest <= limit, "{brightest} > {limit}");
    }
}
