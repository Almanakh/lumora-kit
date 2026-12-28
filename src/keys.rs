//! Shortcut labels: one way to split "Name · keys" and one look for the keys, so that a shortcut such
//! as "Rename · F2" looks the same in a context menu, a row menu, a command palette, a shortcuts
//! window and a tooltip.
//!
//! Look: keys are 11 px (`TEXT_SM`) in the material's quiet `t3` text (the same as in tooltips);
//! in a disabled menu item, `MENU_OFF_KEYS`. A key shown apart from a name (Esc in a window header,
//! Enter on the default button, Ctrl+K) is the same text in a [`cap`] frame.

use iced::widget::{container, text};
use iced::{Element, Length};

use crate::theme;

/// Separator between the name and the keys.
pub const MARK: &str = " \u{b7} ";

/// Text size of the keys.
pub const SIZE: f32 = crate::standard::scale::TEXT_SM;

/// Color of the keys: the material's quiet text.
pub fn ink() -> iced::Color {
    super::scheme::with(|look| look.materials.t3)
}

/// Splits a "Name · keys" label into the name and the keys (how to do it). The tail starts at the
/// **first** " · " that is followed by a "how": keys ("F2", "Ctrl+D", "Alt+↑", "Delete", "F — fit")
/// or a mouse gesture ("click — bypass", "double-click name", "drag to move", "wheel · F — fit").
/// "Same chain as Reverb · bus", "Kit · no samples yet" and numbers stay whole (no keys); in
/// "Bass · Sine · Ctrl+D" the name is "Bass · Sine". One rule for menus, the command palette, the
/// shortcuts window and tooltips. A label of several lines is a paragraph (a number and how to change
/// it) and is not split.
pub fn split(label: &str) -> (&str, &str) {
    if label.contains('\n') {
        return (label, "");
    }
    label
        .match_indices(MARK)
        .map(|(at, _)| (&label[..at], &label[at + MARK.len()..]))
        .find(|(name, tail)| !name.is_empty() && is_how(tail))
        .unwrap_or((label, ""))
}

/// Whether the tail starts with a "how": its first word (up to a space) is keys or a mouse gesture.
fn is_how(tail: &str) -> bool {
    const GESTURES: [&str; 6] = [
        "click",
        "double-click",
        "right-click",
        "drag",
        "wheel",
        "scroll",
    ];
    let first = tail.split(' ').next().unwrap_or("");
    GESTURES.contains(&first)
        || (!first.is_empty()
            && first
                .split('+')
                .all(|part| !part.is_empty() && is_key(part)))
}

/// One key: a name ("Ctrl", "Delete"), a single character ("T", "↑", "/"; not a digit or a lowercase
/// letter) or F1–F12.
fn is_key(part: &str) -> bool {
    const NAMED: [&str; 18] = [
        "Ctrl",
        "Alt",
        "Shift",
        "Delete",
        "Del",
        "Enter",
        "Esc",
        "Tab",
        "Space",
        "Home",
        "End",
        "PgUp",
        "PgDn",
        "Backspace",
        "Insert",
        "Ins",
        "Win",
        "Cmd",
    ];
    let mut chars = part.chars();
    let one = chars.next().is_some_and(|c| {
        !c.is_ascii_digit() && !c.is_lowercase() && c != '\u{b7}' && c != '\u{2014}'
    }) && chars.next().is_none();
    NAMED.contains(&part)
        || one
        || part
            .strip_prefix('F')
            .is_some_and(|n| n.parse::<u8>().is_ok_and(|n| (1..=12).contains(&n)))
}

/// Keys in the kit's look.
pub fn keys<'a>(keys: impl text::IntoFragment<'a>) -> text::Text<'a> {
    text(keys)
        .size(crate::standard::text(SIZE))
        .color(ink())
        .wrapping(text::Wrapping::None)
}

/// Keys of a disabled item: paler, like its label.
pub fn off<'a>(keys: impl text::IntoFragment<'a>) -> text::Text<'a> {
    text(keys)
        .size(crate::standard::text(SIZE))
        .color(theme::menu_off_keys())
        .wrapping(text::Wrapping::None)
}

/// A list row: `name` on the left, keys in a column on the right (menus, command palette, shortcuts).
pub fn line<'a, M: 'a>(
    name: impl Into<Element<'a, M>>,
    shown: impl text::IntoFragment<'a>,
) -> Element<'a, M> {
    iced::widget::row![container(name).width(Length::Fill), keys(shown)]
        .spacing(crate::standard::scale::SPACE_2)
        .align_y(iced::alignment::Vertical::Center)
        .into()
}

/// A key shown apart from a name, in a frame (like `<kbd>`): Esc in a window header, Enter on the
/// default button, Ctrl+K in a command field. The frame is `hair_strong`, as on the field it sits on.
pub fn cap<'a, M: 'a>(shown: impl text::IntoFragment<'a>) -> Element<'a, M> {
    container(keys(shown))
        .padding([1, 6])
        .style(theme::key_cap)
        .into()
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn the_tail_is_keys_only_when_it_looks_like_keys() {
        assert_eq!(split("Rename \u{b7} F2"), ("Rename", "F2"));
        assert_eq!(split("Move up \u{b7} Alt+↑"), ("Move up", "Alt+↑"));
        assert_eq!(
            split("Duplicate sound \u{b7} Ctrl+D"),
            ("Duplicate sound", "Ctrl+D")
        );
        assert_eq!(split("Remove \u{b7} Delete"), ("Remove", "Delete"));
        assert_eq!(split("Tap rate \u{b7} T"), ("Tap rate", "T"));
        assert_eq!(split("Close \u{b7} Esc"), ("Close", "Esc"));
        assert_eq!(split("Undo \u{b7} Ctrl+Z"), ("Undo", "Ctrl+Z"));
        assert_eq!(split("Shortcuts \u{b7} Ctrl+/"), ("Shortcuts", "Ctrl+/"));
    }

    #[test]
    fn words_that_are_not_keys_stay_whole() {
        assert_eq!(split("Same chain as Reverb"), ("Same chain as Reverb", ""));
        assert_eq!(split("Bass \u{b7} Sine"), ("Bass \u{b7} Sine", ""));
        assert_eq!(
            split("Kit \u{b7} no samples yet"),
            ("Kit \u{b7} no samples yet", "")
        );
        assert_eq!(split("Gain \u{b7} 12"), ("Gain \u{b7} 12", ""));
        assert_eq!(split("Bass \u{b7} 2"), ("Bass \u{b7} 2", ""));
        assert_eq!(split("Bass \u{b7} a"), ("Bass \u{b7} a", ""));
        assert_eq!(split("F13 \u{b7} F13"), ("F13 \u{b7} F13", ""));
        assert_eq!(split("\u{b7} F2"), ("\u{b7} F2", ""));
        assert_eq!(split("Ctrl+"), ("Ctrl+", ""));
        let paragraph =
            "Master \u{b7} \u{2212}6.0 dB\nShift \u{2014} fine steps \u{b7} Esc \u{2014} back";
        assert_eq!(split(paragraph), (paragraph, ""));
    }

    #[test]
    fn the_first_mark_before_a_how_splits() {
        // A name with " · " inside: the keys follow the separator that is followed by a "how".
        assert_eq!(
            split("Bass \u{b7} Sine \u{b7} Ctrl+D"),
            ("Bass \u{b7} Sine", "Ctrl+D")
        );
        assert_eq!(
            split("Zoom \u{b7} wheel \u{b7} F \u{2014} fit"),
            ("Zoom", "wheel \u{b7} F \u{2014} fit")
        );
    }

    #[test]
    fn mouse_gestures_are_how_too() {
        assert_eq!(
            split("Open window \u{b7} double-click name"),
            ("Open window", "double-click name")
        );
        assert_eq!(
            split("Effect on \u{b7} click \u{2014} bypass"),
            ("Effect on", "click \u{2014} bypass")
        );
        assert_eq!(
            split("Delete \u{2014} remove \u{b7} drag to move"),
            ("Delete \u{2014} remove", "drag to move")
        );
        assert_eq!(
            split("Listen \u{b7} click \u{b7} Use \u{2014} double-click or Enter"),
            ("Listen", "click \u{b7} Use \u{2014} double-click or Enter")
        );
    }
}
