//! The kit's choice chips: a row of words with one or several selected, such as part names,
//! export formats or plugin categories. A chip is a button with a word (`word(…).chip(…)`):
//! a `hair_strong` ring and a `t2` word; a selected one has a 16 % fill of the selection
//! colour, a `sel` ring and a `t1` word; press, hover and the press circle come from the kit.

use crate::parts::word::{Word, word};

/// A chip with the word `words`; `selected` means chosen.
#[doc(alias("filter", "tag"))]
pub fn chip<'a, M>(words: impl Into<String>, selected: bool) -> Word<'a, M> {
    // Padding 10, the same as on a standalone word button.
    word(words).chip(selected)
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::{Element, Size};

    fn shot(view: Element<'static, ()>) -> Vec<u8> {
        crate::testing::pixels(view, Size::new(140.0, 40.0), 1.0)
    }

    /// A selected chip differs from an unselected one; one without an action is paler.
    #[test]
    fn the_selected_chip_shows() {
        assert_ne!(
            shot(chip::<()>("Verse", true).on_press(()).into()),
            shot(chip::<()>("Verse", false).on_press(()).into())
        );
        assert_ne!(
            shot(chip::<()>("Verse", false).on_press(()).into()),
            shot(chip::<()>("Verse", false).into())
        );
    }
}
