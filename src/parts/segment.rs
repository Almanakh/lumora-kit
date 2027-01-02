//! The kit's segments: a choice of one of several. A recessed tray (`tray::keys`), items as
//! word buttons "in a tray", the chosen one a raised `plate` with a bevel and shadow
//! (`word(…).chosen(true)`). For zoom steps, short option sets and two-way switches such as
//! Instruments | Effects. An item can show how many things it holds ([`Choice::count`]).
//!
//! [`tabs`] are the same items over a list whose place they change. They keep to the room of a
//! narrow panel: what does not fit goes in steps, the words last.

use iced::widget::container;
use iced::{Element, Length};

use crate::icon::Icon;
use crate::measure::{Face, FontKind, measured};
use crate::parts::word::{TailLook, Word, width_in_tray, word};
use crate::parts::{key, tray};
use crate::standard::{self, TRAY, live, scale};

/// One segment item: the word, whether it is chosen, the press (`None` means no action).
#[non_exhaustive]
pub struct Choice<M> {
    /// Text of the item.
    pub words: String,
    /// Whether this item is the chosen one.
    pub chosen: bool,
    /// Message sent when the item is pressed.
    pub on_press: Option<M>,
    /// Focused from the first frame, for showing the focused look.
    pub focused: bool,
    /// A state shown without a mouse.
    pub status: Option<crate::state::Status>,
    /// How many things the item holds, shown after its words ([`Choice::count`]).
    pub count: Option<usize>,
    /// What stands for the words where they do not fit ([`tabs`]).
    pub icon: Option<Icon>,
}

impl<M> Choice<M> {
    /// An item with the text `words`, not focused.
    pub fn new(words: impl Into<String>, chosen: bool, on_press: Option<M>) -> Self {
        Self {
            words: words.into(),
            chosen,
            on_press,
            focused: false,
            status: None,
            count: None,
            icon: None,
        }
    }

    /// The sign that stands for the words where [`tabs`] have no room for them.
    #[must_use]
    pub fn icon(self, icon: impl Into<Icon>) -> Self {
        Self {
            icon: Some(icon.into()),
            ..self
        }
    }

    /// How many things the item holds: a number after the words, one step quieter, in
    /// the face of numbers — the one way a count is shown on a choice (Samples 24 · Instruments 8).
    #[must_use]
    pub fn count(self, count: usize) -> Self {
        Self {
            count: Some(count),
            ..self
        }
    }

    /// Show in state `status` without a mouse (catalogues, reference frames).
    #[must_use]
    pub fn status(self, status: crate::state::Status) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }

    /// Show with keyboard focus without Tab (catalogues, reference frames).
    #[must_use]
    pub fn focused(self) -> Self {
        Self {
            focused: true,
            ..self
        }
    }
}

/// Segments from the items `choices`, with words of size `text_size`.
#[doc(alias("radio", "toggle_group"))]
pub fn segment<'a, M: Clone + 'a>(
    choices: impl IntoIterator<Item = Choice<M>>,
    text_size: f32,
) -> Element<'a, M> {
    tray::keys(choices.into_iter().map(|choice| {
        let tail = choice.count.map(Tail::Count);
        item(choice, tail).text_size(text_size).into()
    }))
}

/// What stands after the words of an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tail {
    /// A count: a number one step quieter than the word, in the face of numbers — no plate of its own.
    Count(usize),
    /// In place of a count that does not fit: there is something.
    Mark,
}

/// The sign of [`Tail::Mark`].
const MARK: &str = "●";

fn item<'a, M>(choice: Choice<M>, tail: Option<Tail>) -> Word<'a, M> {
    let button = word(choice.words)
        .role(crate::meaning::Role::Radio)
        .variant(crate::form::Variant::Ghost)
        .chosen(choice.chosen)
        .on_press_maybe(choice.on_press);
    let button = match tail {
        Some(Tail::Count(count)) => button.tail(count.to_string()).tail_look(TailLook::Mono),
        Some(Tail::Mark) => button.tail(MARK).tail_look(TailLook::Mark),
        None => button,
    };
    let button = match choice.status {
        Some(status) => button.status(status),
        None => button,
    };
    if choice.focused {
        button.focused()
    } else {
        button
    }
}

/// Tabs over a list; see [`tabs`]. They become an element with `into()`.
#[must_use]
pub struct Tabs<M> {
    choices: Vec<Choice<M>>,
    room: f32,
    quiet: bool,
    wide: bool,
}

/// Tabs from the items `choices` in a row `room` wide. When they do not fit, first the count of the
/// chosen one goes (its list is on the screen), then a mark stands for the counts of the others, then
/// every item is its [`icon`](Choice::icon) with a dot in place of the mark: words and icons are
/// never mixed, and the padding of an item never gives way.
#[doc(alias("tablist", "tab_bar"))]
pub fn tabs<M>(choices: impl IntoIterator<Item = Choice<M>>, room: f32) -> Tabs<M> {
    Tabs {
        choices: choices.into_iter().collect(),
        room,
        quiet: false,
        wide: false,
    }
}

/// What the tabs show in the room they have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Counts,
    CountsOfOthers,
    Marks,
    Icons,
}

impl Step {
    fn tail<M>(self, choice: &Choice<M>) -> Option<Tail> {
        let count = choice.count?;
        match self {
            Self::Counts => Some(Tail::Count(count)),
            Self::CountsOfOthers => (!choice.chosen).then_some(Tail::Count(count)),
            Self::Marks | Self::Icons => (!choice.chosen).then_some(Tail::Mark),
        }
    }
}

impl<M> Tabs<M> {
    /// The panel of the tabs is not the active one: the chosen word is not bright
    /// ([`Word::quiet`]).
    pub fn quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    /// All of them together are as wide as the room, and each has the same share of it. They give way in the
    /// same steps, as soon as one of them does not fit its share.
    pub fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    fn step(&self) -> Step {
        [Step::Counts, Step::CountsOfOthers, Step::Marks]
            .into_iter()
            .find(|step| self.width(*step) <= self.room)
            // Without an icon for every item the words stay: a tab without a sign says nothing.
            .unwrap_or(if self.choices.iter().all(|one| one.icon.is_some()) {
                Step::Icons
            } else {
                Step::Marks
            })
    }

    /// The width of the tray with the words of all items.
    fn width(&self, step: Step) -> f32 {
        let size = crate::standard::text(scale::TEXT_SM);
        let number = |words: &str| {
            let face = Face::new(size, FontKind::Mono);
            measured(words, face).ceil()
        };
        let items = (self.choices.iter()).map(|choice| {
            let tail = match step.tail(choice) {
                Some(Tail::Count(count)) => number(&count.to_string()) + scale::SPACE_1_5,
                Some(Tail::Mark) => number(MARK) + (size * 0.3).ceil(),
                None => 0.0,
            };
            width_in_tray(&choice.words, false) + tail
        });
        let items = if self.wide {
            items.fold(0.0, f32::max) * self.choices.len() as f32
        } else {
            items.sum()
        };
        items + self.around()
    }

    /// The room of the tray that is no item's: between them and at its edges.
    fn around(&self) -> f32 {
        let gaps = self.choices.len().saturating_sub(1) as f32 * TRAY.live().gap;
        gaps + 2.0 * live::tray_pad()
    }
}

/// `room` in `count` shares that end on whole pixels: none is wider than another by more than one.
fn shares(room: f32, count: usize) -> impl Iterator<Item = f32> {
    let edge = move |at: usize| standard::snap(room * at as f32 / count.max(1) as f32);
    (0..count).map(move |at| edge(at + 1) - edge(at))
}

impl<'a, M: Clone + 'a> From<Tabs<M>> for Element<'a, M> {
    fn from(part: Tabs<M>) -> Self {
        let (step, quiet) = (part.step(), part.quiet);
        if part.wide {
            let shares = shares(part.room - part.around(), part.choices.len());
            return tray::keys(part.choices.into_iter().zip(shares).map(|(choice, share)| {
                let tail = step.tail(&choice);
                let item = match choice.icon {
                    Some(icon) if step == Step::Icons => {
                        let name = choice.words.clone();
                        item(
                            Choice {
                                words: String::new(),
                                ..choice
                            },
                            tail,
                        )
                        .name(name)
                        .glyph(icon)
                    }
                    _ => item(choice, tail),
                };
                container(item.quiet(quiet).width(Length::Fill))
                    .width(share)
                    .into()
            }));
        }
        tray::keys(part.choices.into_iter().map(|choice| {
            let tail = step.tail(&choice);
            match choice.icon {
                Some(icon) if step == Step::Icons => {
                    let key = key::key(icon)
                        .checked(choice.chosen)
                        .name(choice.words)
                        .on_press_maybe(choice.on_press);
                    if tail.is_some() {
                        key::lit_dot(key)
                    } else {
                        key.into()
                    }
                }
                _ => item(choice, tail).quiet(quiet).into(),
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::Size;

    /// A count shows after the words of its item.
    #[test]
    fn a_count_shows_after_the_words() {
        let view: Element<'static, ()> = segment(
            [Choice::new("Samples", true, Some(())).count(24)],
            crate::standard::text(crate::standard::scale::TEXT_SM),
        );
        let texts = crate::testing::texts(view, Size::new(200.0, 40.0));
        let words = texts
            .iter()
            .find(|(text, _)| text == "Samples")
            .expect("words");
        let count = texts.iter().find(|(text, _)| text == "24").expect("count");
        assert!(count.1.x > words.1.x + words.1.width - 0.5);
    }

    /// Tabs with `room`: what they say, icons as their names.
    fn said(room: f32) -> Vec<String> {
        let view: Element<'static, usize> = tabs(
            [("Samples", 24), ("Instruments", 8), ("Effects", 0)]
                .into_iter()
                .enumerate()
                .map(|(at, (words, count))| {
                    let choice = Choice::new(words, at == 0, Some(at)).icon(Icon::SEARCH);
                    if count > 0 {
                        choice.count(count)
                    } else {
                        choice
                    }
                }),
            room,
        )
        .into();
        crate::testing::texts(view, Size::new(600.0, 40.0))
            .into_iter()
            .map(|(text, _)| text)
            .collect()
    }

    /// In less and less room the count of the chosen tab goes, then the other counts become marks,
    /// then the words become icons — and what is shown always fits.
    #[test]
    fn tabs_give_way_in_steps() {
        let words = |list: &[&str]| -> Vec<String> { list.iter().map(|&w| w.to_owned()).collect() };
        let steps = [
            words(&["Samples", "24", "Instruments", "8", "Effects"]),
            words(&["Samples", "Instruments", "8", "Effects"]),
            words(&["Samples", "Instruments", MARK, "Effects"]),
            words(&[]),
        ];
        let mut seen: Vec<Vec<String>> = Vec::new();
        for room in (60..400).rev() {
            let now = said(room as f32);
            if seen.last() != Some(&now) {
                seen.push(now);
            }
        }
        assert_eq!(seen, steps);
    }

    /// Wide tabs fill their room with equal shares; each gives its whole share to the press, and gives way to
    /// its count, its mark and its icon where the longest of them does not fit.
    #[test]
    fn wide_tabs_share_the_room() {
        use crate::testing::touch::{press, release, run};
        use iced::Point;
        let view = |room: f32| -> Element<'static, usize> {
            let choices = [("Samples", 24), ("Effects", 8), ("All", 3)];
            let choices = choices.into_iter().enumerate().map(|(at, (words, count))| {
                Choice::new(words, at == 0, Some(at))
                    .icon(Icon::SEARCH)
                    .count(count)
            });
            tabs(choices, room).wide().into()
        };
        let pad = live::tray_pad();
        for room in [400.0, 301.0, 160.0, 90.0] {
            let share = (room - 2.0 * pad) / 3.0;
            for (at, x) in [
                (0, pad + 1.0),
                (0, share - 2.0),
                (1, share + 5.0),
                (1, 2.0 * share - 4.0),
                (2, 2.0 * share + 5.0),
                (2, room - pad - 1.5),
            ] {
                let at_x = Point::new(x, 12.0);
                let told = run(
                    view(room),
                    Size::new(500.0, 40.0),
                    &[press(at_x), release(at_x)],
                );
                assert_eq!(told, [at], "at {x} of {room}");
            }
        }
        let said = |room| -> Vec<String> {
            let texts = crate::testing::texts(view(room), Size::new(500.0, 40.0));
            texts
                .into_iter()
                .map(|(text, _)| text)
                .filter(|text| !text.is_empty())
                .collect()
        };
        assert_eq!(said(400.0), ["Samples", "24", "Effects", "8", "All", "3"]);
        assert_eq!(said(90.0), [MARK, MARK]);
        // The words stand in the middle of their shares.
        let texts = crate::testing::texts(view(400.0), Size::new(500.0, 40.0));
        let (first, last) = (texts[4].1, texts[5].1);
        let middle = (first.x + last.x + last.width) / 2.0;
        assert!(
            (middle - (400.0 - pad - (400.0 - 2.0 * pad) / 6.0)).abs() < 2.0,
            "{middle}"
        );
    }

    fn shot(chosen: usize) -> Vec<u8> {
        let view: Element<'static, usize> = segment(
            (0..3).map(|i| Choice::new(format!("{}", (i + 1) * 100), i == chosen, Some(i))),
            crate::standard::text(crate::standard::scale::TEXT_SM),
        );
        crate::testing::pixels(view, Size::new(200.0, 40.0), 1.0)
    }

    /// The chosen item shows: a different choice gives a different picture.
    #[test]
    fn the_chosen_choice_shows() {
        assert_ne!(shot(0), shot(1));
        assert_ne!(shot(1), shot(2));
    }
}
