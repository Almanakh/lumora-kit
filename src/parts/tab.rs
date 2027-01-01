//! The kit's tabs: a button with a word, shaped as a tab.
//! - `group` is a tab of an editor group (for example Editor, Preview, Log): at rest a `TAB`
//!   plate rounded on top, the selected one in the accent with a white word;
//! - `text` is a text tab (a bottom panel, sections of a list): at rest no background and a dim
//!   word, brighter under the cursor; the selected one in the accent.
//!
//! On a panel that is not the active one a tab is [`quiet`](Word::quiet): of the heads of all the
//! panels only the active one's is bright.
//!
//! Press, hover, the press circle and "no action" come from the word button (`kit::parts::word`).

use crate::parts::word::{Tab, Word, word};

/// Side padding of a group tab.
const GROUP_PAD: f32 = crate::standard::scale::SPACE_3;
/// Side padding of a text tab.
const TEXT_PAD: f32 = crate::standard::scale::SPACE_2;
/// Padding of a small switching tab.
const SMALL_PAD: f32 = crate::standard::scale::SPACE_2_5;

/// A group tab with the word `words`; `active` means selected.
#[doc(alias = "tabs")]
pub fn group<'a, M>(words: impl Into<String>, active: bool) -> Word<'a, M> {
    word(words)
        .tab(Tab {
            active,
            filled: true,
        })
        .pad(GROUP_PAD)
        .text_size(crate::standard::text(crate::standard::scale::TEXT_SM))
        .size(crate::form::Size::Md)
}

/// A small switching tab with a plate (for example `Part | Whole page`): word in `TEXT_SM`,
/// padding 10, height of an ordinary button.
pub fn small<'a, M>(words: impl Into<String>, active: bool) -> Word<'a, M> {
    word(words)
        .tab(Tab {
            active,
            filled: true,
        })
        .pad(SMALL_PAD)
}

/// A text tab with the word `words`; `active` means open.
pub fn text<'a, M>(words: impl Into<String>, active: bool) -> Word<'a, M> {
    word(words)
        .tab(Tab {
            active,
            filled: false,
        })
        .pad(TEXT_PAD)
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::{Element, Size};

    fn shot(view: Element<'static, ()>) -> Vec<u8> {
        crate::testing::pixels(view, Size::new(160.0, 40.0), 1.0)
    }

    /// A selected tab without an action (already open) looks the same as a selected one with an action.
    #[test]
    fn an_open_tab_is_not_faded() {
        for make in [small::<()>, group, text] {
            let open = || make("Part", true);
            let alive = shot(open().on_press(()).into());
            assert_eq!(shot(open().into()), alive, "no action: it is here already");
            let off = shot(open().on_press(()).disabled(true).into());
            assert_ne!(off, alive, "switched off");
        }
    }

    /// In both kinds a selected tab differs from an unselected one; one without an action is paler.
    #[test]
    fn the_active_tab_shows() {
        assert_ne!(
            shot(group::<()>("Editor", true).on_press(()).into()),
            shot(group::<()>("Editor", false).on_press(()).into())
        );
        assert_ne!(
            shot(text::<()>("History", true).on_press(()).into()),
            shot(text::<()>("History", false).on_press(()).into())
        );
        assert_ne!(
            shot(text::<()>("History", false).on_press(()).into()),
            shot(text::<()>("History", false).into())
        );
    }
}
