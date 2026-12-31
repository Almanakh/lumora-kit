//! A command palette: finding names by typed words, the wrapping cursor, and its look — the
//! [`row`] of a command, the [`group_head`] of a group, the [`foot`] line or a longer [`note`] and the
//! [`window`] over the program. What the rows say and do is the program's; the kit gives their form.
//!
//! [`matches()`] finds a name when every typed word is in it, without regard to case or to the
//! keyboard layout: words typed with the Russian YTsUKEN layout on (letters of the same keys) are
//! read as the QWERTY letters under them ([`latin`]), since the names are English. Older or other
//! words for a name come from the program as aliases.

use iced::widget::{column, row as line, space};
use iced::{Alignment, Element, Length::Fill};

use crate::icon::Icon;
use crate::parts::list_row::{self, row as list_look};
use crate::parts::{chevron, menu, surface};
use crate::standard::scale::{
    SPACE_2, SPACE_3, SPACE_4, SPACE_10, SPACE_16, SPACE_64, SPACE_72, SPACE_PX,
};
use crate::{ink, keys, text, theme};

mod stand;

/// The width of the palette with one list of found rows.
pub const LIST_W: f32 = SPACE_72 + SPACE_64 + SPACE_4;
/// The width of the palette with its groups side by side, two columns.
pub(crate) const GROUPS_W: f32 = SPACE_72 + SPACE_72 + SPACE_16;
/// How far below the top of the program the palette stands.
pub const TOP: f32 = SPACE_10 + SPACE_10;

/// What stands at the right end of a [`row`]: how to do the command without the palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Tail<'a> {
    /// Nothing.
    Bare,
    /// Its keys ("Ctrl+S").
    Keys(&'a str),
    /// A switch and whether it is on, as the word "on" or "off": the name alone does not say what
    /// a press will do.
    Switch(bool),
    /// A quiet note ("recent").
    Note(&'a str),
}

/// The ink of what is written at the side of a row: `want`, fitted to every ground of a list row
/// so it reads on the chosen row too and does not jump when the choice comes.
fn side_ink(want: iced::Color) -> iced::Color {
    list_look::ink_on(want, &list_look::list_grounds(), ink::TEXT_MIN)
}

fn tail<'a, M: 'a>(tail: Tail<'a>) -> Element<'a, M> {
    match tail {
        Tail::Bare => space().width(0).into(),
        Tail::Keys(shown) => keys::keys(shown).color(side_ink(keys::ink())).into(),
        Tail::Switch(on) => text::label(
            if on { "on" } else { "off" },
            crate::standard::text(crate::standard::scale::TEXT_SM),
        )
        .color(if on {
            // The sheets draw every word in one ink; the accent is not a word's and keeps its own there.
            side_ink(crate::scheme::sheet_ink().unwrap_or_else(theme::accent))
        } else {
            side_ink(theme::text_faint())
        })
        .into(),
        Tail::Note(note) => {
            text::label(note, crate::standard::text(crate::standard::scale::TEXT_SM))
                .color(side_ink(theme::text_dim()))
                .into()
        }
    }
}

/// A row of a command: its name and `tail`, chosen or not; a press says `on_pick`. `icon` is the
/// menu's icon column: `None` when no shown row has an icon, `Some(None)` keeps the empty cell so
/// the names stand where their neighbours' do.
pub fn row<'a, M: Clone + 'a>(
    words: impl Into<String>,
    tail_of: Tail<'a>,
    icon: Option<Option<Icon>>,
    chosen: bool,
    on_pick: M,
) -> Element<'a, M> {
    let mut content = line![].align_y(Alignment::Center);
    if let Some(icon) = icon {
        content = content.push(menu::icon_cell(icon));
    }
    let content = content
        .push(text::label(
            words,
            crate::standard::text(crate::standard::scale::TEXT_SM),
        ))
        .push(space().width(Fill))
        .push(tail(tail_of));
    row_of(content, chosen, on_pick)
}

/// A row with a content of your own among the [`row`]s: chosen, pressed and brought into sight by the
/// [`window`] as they are.
pub fn row_of<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    chosen: bool,
    on_pick: M,
) -> Element<'a, M> {
    let row = list_row::row_of(content)
        .measure(crate::standard::LIST_ROW)
        .width(Fill)
        .checked(chosen)
        .on_press(on_pick);
    // The keyboard stays in the field, and the arrows go over the rows.
    iced::widget::container(crate::focus::unstopped(row))
        .id(if chosen { stand::CHOSEN } else { stand::ROW })
        .into()
}

/// The head of a group: its name and, when `more` of its rows are folded away, "N more" and an
/// arrow; a press says `on_open`.
pub fn group_head<'a, M: Clone + 'a>(
    name: impl Into<String>,
    more: usize,
    on_open: M,
) -> Element<'a, M> {
    let faint = side_ink(theme::text_faint());
    let mut content = line![
        text::label(name, crate::standard::text(crate::standard::scale::TEXT_SM)).color(faint),
        space().width(Fill),
    ]
    .align_y(Alignment::Center);
    if more > 0 {
        // The same "N more" as under a folded panel (`parts::more`), pointing right: the group
        // opens on its own page, not below.
        content = content.push(super::more::tail(
            format!("{more} more"),
            chevron::Way::Right,
            faint,
        ));
    }
    list_row::row_of(content)
        .measure(crate::standard::LIST_ROW)
        .width(Fill)
        .checked(false)
        .on_press(on_open)
        .into()
}

/// Rows one under another, a hair apart: a list of found rows, or a group under its head.
pub fn list<'a, M: 'a>(rows: impl IntoIterator<Item = Element<'a, M>>) -> Element<'a, M> {
    column(rows).spacing(SPACE_PX).into()
}

/// Groups in two columns side by side: `left` and `right`, each a column of [`list`]s.
pub fn columns<'a, M: 'a>(
    left: impl IntoIterator<Item = Element<'a, M>>,
    right: impl IntoIterator<Item = Element<'a, M>>,
) -> Element<'a, M> {
    line![
        column(left).spacing(SPACE_2).width(Fill),
        column(right).spacing(SPACE_2).width(Fill),
    ]
    .spacing(SPACE_3)
    .into()
}

/// The quiet line under the list: how to use the palette on the left, an optional count on the
/// right.
pub fn foot<'a, M: 'a>(left: impl Into<String>, right: Option<String>) -> Element<'a, M> {
    let faint = theme::text_faint();
    let mut content = line![
        text::label(left, crate::standard::text(crate::standard::scale::TEXT_XS)).color(faint)
    ];
    if let Some(right) = right {
        content = content.push(space().width(Fill)).push(
            text::label(
                right,
                crate::standard::text(crate::standard::scale::TEXT_XS),
            )
            .color(faint),
        );
    }
    content.into()
}

/// A quiet note under the list that may take more than a line (how a mode of the palette works): it
/// wraps at the window's width instead of ending in "…", as [`foot`] does.
pub fn note<'a, M: 'a>(words: impl Into<String>) -> Element<'a, M> {
    iced::widget::text(words.into())
        .size(crate::standard::text(crate::standard::scale::TEXT_XS))
        .color(theme::text_faint())
        .width(Fill)
        .into()
}

/// The line the palette is typed into: a search field with large words and room around them; `hint`
/// while it is empty. Its magnifier stands on the line of the names under it.
pub fn field<'a, M: Clone + 'a>(hint: &str, value: &str) -> super::field::Field<'a, M> {
    super::field::field(hint, value)
        .of_own(
            crate::standard::text(crate::standard::scale::TEXT_BASE),
            [SPACE_2, crate::standard::LIST_ROW.live().pad_left],
        )
        .leading(crate::icon::Icon::SEARCH)
}

/// The palette over the program: the `field` it is typed into, the `body` (a [`list`] or
/// [`columns`]) and the [`foot`], `GROUPS_W` wide when `grouped`, else [`LIST_W`], with the
/// padding of a dialog. A press beside it says `on_close`.
///
/// The palette is never taller than the window: the body scrolls between the field and the foot, and
/// goes after the chosen [`row`] when the choice moves. Without a foot it scrolls down to the edge of
/// the palette.
#[doc(alias = "command_palette")]
pub fn window<'a, M: Clone + 'a>(
    field: impl Into<Element<'a, M>>,
    body: impl Into<Element<'a, M>>,
    foot_line: Option<Element<'a, M>>,
    grouped: bool,
    on_close: M,
) -> Element<'a, M> {
    // The dialog's own padding (`DIALOG`): the palette is a window like any other.
    let pad = crate::standard::DIALOG.live().pad_left;
    let card = surface::dialog_framed(
        stand::stand(field.into(), body.into(), foot_line, pad),
        Some(if grouped { GROUPS_W } else { LIST_W }),
    );
    surface::scrim(card, TOP, on_close)
}

/// The Russian YTsUKEN letters (lower case) and the QWERTY sign on the same key.
const LAYOUT: [(char, char); 32] = [
    ('\u{0439}', 'q'),
    ('\u{0446}', 'w'),
    ('\u{0443}', 'e'),
    ('\u{043a}', 'r'),
    ('\u{0435}', 't'),
    ('\u{043d}', 'y'),
    ('\u{0433}', 'u'),
    ('\u{0448}', 'i'),
    ('\u{0449}', 'o'),
    ('\u{0437}', 'p'),
    ('\u{0445}', '['),
    ('\u{044a}', ']'),
    ('\u{0444}', 'a'),
    ('\u{044b}', 's'),
    ('\u{0432}', 'd'),
    ('\u{0430}', 'f'),
    ('\u{043f}', 'g'),
    ('\u{0440}', 'h'),
    ('\u{043e}', 'j'),
    ('\u{043b}', 'k'),
    ('\u{0434}', 'l'),
    ('\u{0436}', ';'),
    ('\u{044d}', '\''),
    ('\u{044f}', 'z'),
    ('\u{0447}', 'x'),
    ('\u{0441}', 'c'),
    ('\u{043c}', 'v'),
    ('\u{0438}', 'b'),
    ('\u{0442}', 'n'),
    ('\u{044c}', 'm'),
    ('\u{0431}', ','),
    ('\u{044e}', '.'),
];

/// The sign of the QWERTY key that types `c` in the Russian layout, in lower case; any other sign
/// is only lowered.
pub fn latin(c: char) -> char {
    let lower = c.to_lowercase().next().unwrap_or(c);
    LAYOUT
        .iter()
        .find(|(key, _)| *key == lower)
        .map_or(lower, |(_, sign)| *sign)
}

/// The numbers of the `names` that hold every word of `query` (case and layout aside), in their
/// order. `aliases` are `(part, more)`: a name holding `part` is found by the words `more` too.
/// An empty query finds every name.
pub fn matches<'a>(
    names: impl IntoIterator<Item = &'a str>,
    query: &str,
    aliases: &[(&str, &str)],
) -> Vec<usize> {
    let words: Vec<String> = query
        .split_whitespace()
        .map(|word| word.chars().map(latin).collect())
        .collect();
    names
        .into_iter()
        .enumerate()
        .filter(|(_, name)| {
            let mut name = name.to_lowercase();
            for (part, more) in aliases {
                if name.contains(part) {
                    name.push(' ');
                    name.push_str(more);
                }
            }
            words.iter().all(|word| name.contains(word.as_str()))
        })
        .map(|(index, _)| index)
        .collect()
}

/// Where the choice stands: a row, and the group it is in when the list shows groups. Every step
/// goes round: past the last row to the first.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Cursor {
    /// The chosen row (in the found rows, or in the chosen group).
    pub row: usize,
    /// The chosen group.
    pub group: usize,
}

impl Cursor {
    /// `step` rows among `rows`, round; with no rows the choice is the first.
    pub fn step(&mut self, step: isize, rows: usize) {
        self.row = wrap(self.row, step, rows);
    }

    /// `step` groups among `groups`, round, from the new group's first row.
    pub fn step_group(&mut self, step: isize, groups: usize) {
        if groups == 0 {
            return;
        }
        self.group = wrap(self.group, step, groups);
        self.row = 0;
    }

    /// Back to the first row of the first group: the words changed.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// `at` moved by `step` in `count` places, round.
fn wrap(at: usize, step: isize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let count = count as isize;
    (at as isize % count + step).rem_euclid(count) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: [&str; 4] = ["Open file", "Save file", "Color view", "Close window"];

    /// Every word must be in the name; case does not matter; the order of names is kept.
    #[test]
    fn every_word_is_in_the_name() {
        assert_eq!(matches(NAMES, "file", &[]), vec![0, 1]);
        assert_eq!(matches(NAMES, "SAVE fi", &[]), vec![1]);
        assert_eq!(matches(NAMES, "", &[]), vec![0, 1, 2, 3]);
        assert!(matches(NAMES, "file window", &[]).is_empty());
    }

    /// Words typed with the Russian layout find the English name of the same keys.
    #[test]
    fn the_russian_layout_types_the_same_keys() {
        // "col" typed on the Russian layout.
        let typed: String = ['\u{0441}', '\u{0449}', '\u{0434}'].iter().collect();
        assert_eq!(matches(NAMES, &typed, &[]), vec![2]);
        assert_eq!(latin('\u{0416}'), ';', "upper case is lowered first");
        assert_eq!(latin('Q'), 'q');
    }

    /// An alias finds a name by other words, and only the names that hold its part.
    #[test]
    fn an_alias_finds_a_name_by_other_words() {
        let aliases = [("color", "colour hue")];
        assert_eq!(matches(NAMES, "hue", &aliases), vec![2]);
        assert!(matches(NAMES, "hue", &[]).is_empty());
    }

    /// The height of `part` laid out in a column `width` wide.
    fn height(part: Element<'static, ()>, width: f32) -> f32 {
        use iced::advanced::layout;
        use iced::advanced::widget::Tree;
        let mut part = part;
        let renderer = iced::futures::executor::block_on(
            <iced::Renderer as iced_test::core::renderer::Headless>::new(
                iced::Font::DEFAULT,
                iced::Pixels(crate::standard::text(crate::standard::scale::TEXT_XS)),
                Some("tiny-skia"),
            ),
        )
        .expect("a renderer without a window");
        let mut tree = Tree::new(&part);
        part.as_widget_mut()
            .layout(
                &mut tree,
                &renderer,
                &layout::Limits::new(iced::Size::ZERO, iced::Size::new(width, 400.0)),
            )
            .size()
            .height
    }

    /// A long note wraps at the width of the window rather than ending in an ellipsis; a short one
    /// is one line, as high as the foot.
    #[test]
    fn a_long_note_wraps() {
        let long = "Paste it into your assistant: its steps appear in the list of actions, and one \
                    undo takes them all back.";
        let line = height(foot("Up and down to choose", None), 200.0);
        assert!(height(note("Short"), 200.0) <= line + 1.0);
        assert!(height(note(long), 200.0) > line * 2.0);
    }

    /// Steps go round both ways; a new group starts at its first row; no rows is the first.
    #[test]
    fn the_cursor_goes_round() {
        let mut cursor = Cursor::default();
        cursor.step(-1, 3);
        assert_eq!(cursor.row, 2);
        cursor.step(1, 3);
        assert_eq!(cursor.row, 0);
        cursor.step(5, 0);
        assert_eq!(cursor.row, 0);
        cursor.step(2, 3);
        cursor.step_group(-1, 4);
        assert_eq!(cursor, Cursor { row: 0, group: 3 });
        cursor.step_group(1, 4);
        assert_eq!(cursor.group, 0);
        cursor.step(9, 2);
        cursor.reset();
        assert_eq!(cursor, Cursor::default());
    }
}
