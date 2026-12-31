//! A field of several lines (`<textarea>`): the look of [`field`](mod@crate::parts::field), as many rows
//! as it is told, and more as the text grows if it may.
//!
//! The text is a [`Content`] of the application: it keeps the caret and the selection too, so it is
//! kept between views and changed only by [`Content::perform`].
//!
//! ```ignore
//! struct State { notes: text_area::Content }
//!
//! text_area("What to change", &self.notes).rows(3).max_rows(8).on_action(Message::Notes)
//!
//! Message::Notes(action) => self.notes.perform(action),
//! ```

use std::borrow::Cow;

use iced::widget::text_editor::{self, Binding, TextEditor};
use iced::{Element, Length};

pub use iced::widget::text_editor::{Action, Content};

use crate::meaning::{Meaning, Role, meant};
use crate::parts::field;
use crate::standard::{self, FIELD, scale};
use crate::state::Status;
use crate::theme;

/// Rows of a field that was told nothing else, as in a browser two: enough to see that there may be
/// more than one.
const ROWS: u16 = 2;

/// A field of several lines; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct TextArea<'a, M> {
    content: &'a Content,
    placeholder: Cow<'a, str>,
    on_action: Option<Box<dyn Fn(Action) -> M + 'a>>,
    id: Option<iced::widget::Id>,
    rows: u16,
    max_rows: Option<u16>,
    invalid: bool,
    read_only: bool,
    hint: Option<Cow<'a, str>>,
    name: Option<String>,
    status: Option<Status>,
    focused: bool,
}

/// A field with the text `content` and the words `placeholder` while it is empty. It is as wide as
/// the room it is given.
#[doc(alias("textarea", "text_editor"))]
pub fn text_area<'a, M>(
    placeholder: impl Into<Cow<'a, str>>,
    content: &'a Content,
) -> TextArea<'a, M> {
    TextArea {
        content,
        placeholder: placeholder.into(),
        on_action: None,
        id: None,
        rows: ROWS,
        max_rows: None,
        invalid: false,
        read_only: false,
        hint: None,
        name: None,
        status: None,
        focused: false,
    }
}

impl<'a, M> TextArea<'a, M> {
    /// Typing, a move of the caret, a selection: all of them are the application's to
    /// [`perform`](Content::perform). Without this the field is faded and takes nothing.
    pub fn on_action(self, on_action: impl Fn(Action) -> M + 'a) -> Self {
        Self {
            on_action: Some(Box::new(on_action)),
            ..self
        }
    }

    /// Field id, for a task that gives it the caret.
    pub fn id(self, id: impl Into<iced::widget::Id>) -> Self {
        Self {
            id: Some(id.into()),
            ..self
        }
    }

    /// How many rows are seen (`rows`).
    pub fn rows(self, rows: u16) -> Self {
        Self {
            rows: rows.max(1),
            ..self
        }
    }

    /// It grows with the text up to so many rows (`field-sizing: content`); after that the text
    /// scrolls inside. Without this it scrolls from the first row that has no room.
    pub fn max_rows(self, rows: u16) -> Self {
        Self {
            max_rows: Some(rows),
            ..self
        }
    }

    /// The text will not do; see [`Field::invalid`](crate::parts::field::Field::invalid).
    pub fn invalid(self, invalid: bool) -> Self {
        Self { invalid, ..self }
    }

    /// Words under the field; see [`Field::hint`](crate::parts::field::Field::hint).
    pub fn hint(self, words: impl Into<Cow<'a, str>>) -> Self {
        let words = words.into();
        Self {
            hint: (!words.is_empty()).then_some(words),
            ..self
        }
    }

    /// The text is read, selected and copied, and the keys do not change it (`readonly`).
    pub fn read_only(self, read_only: bool) -> Self {
        Self { read_only, ..self }
    }

    /// What the text is, for a reader of the window.
    pub fn name(self, name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            ..self
        }
    }

    /// Switched off (`disabled`).
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(Status::Disabled)
        } else {
            self
        }
    }

    /// Show in state `status` without a mouse (catalogues, reference frames).
    pub fn status(self, status: Status) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }

    /// Show as while it is edited, without a hand (catalogues, reference frames).
    pub fn focused(self) -> Self {
        Self {
            focused: true,
            ..self
        }
    }
}

/// Whether the keys of `binding` change the text.
fn edits<M>(binding: &Binding<M>) -> bool {
    match binding {
        Binding::Cut
        | Binding::Paste
        | Binding::Insert(_)
        | Binding::Enter
        | Binding::Backspace
        | Binding::Delete => true,
        Binding::Sequence(all) => all.iter().any(edits),
        _ => false,
    }
}

/// The state of an editor as a field of one line has it: one look for both.
fn as_field(status: text_editor::Status) -> iced::widget::text_input::Status {
    use iced::widget::text_input;
    match status {
        text_editor::Status::Active => text_input::Status::Active,
        text_editor::Status::Hovered => text_input::Status::Hovered,
        text_editor::Status::Focused { is_hovered } => text_input::Status::Focused { is_hovered },
        text_editor::Status::Disabled => text_input::Status::Disabled,
    }
}

impl<'a, M: Clone + 'a> From<TextArea<'a, M>> for Element<'a, M> {
    fn from(part: TextArea<'a, M>) -> Self {
        let size = standard::text(scale::TEXT_SM);
        let line = standard::line_height(size);
        let row = f32::from(line.to_absolute(size.into()));
        let rows = |count: u16| f32::from(count) * row;
        let disabled = part.status == Some(Status::Disabled) || part.on_action.is_none();
        let forced = field::shown(part.status, part.focused);
        let (invalid, read_only) = (part.invalid, part.read_only);
        let mut editor = TextEditor::new(part.content)
            .placeholder(part.placeholder.into_owned())
            .size(size)
            .line_height(line)
            // One row is exactly a field of one line.
            .padding(field::padding(FIELD.live()))
            .min_height(rows(part.rows))
            .max_height(rows(part.max_rows.unwrap_or(part.rows).max(part.rows)))
            .height(Length::Shrink)
            .style(move |theme, status| {
                let style = theme::field_of(
                    theme,
                    forced.unwrap_or_else(|| field::settled(as_field(status), !disabled)),
                    invalid,
                );
                text_editor::Style {
                    background: style.background,
                    border: style.border,
                    placeholder: style.placeholder,
                    value: style.value,
                    selection: style.selection,
                }
            });
        if let Some(id) = part.id {
            editor = editor.id(id);
        }
        if let Some(on_action) = part.on_action.filter(|_| !disabled) {
            editor = editor.on_action(on_action);
        }
        if read_only {
            editor = editor.key_binding(|press| {
                Binding::from_key_press(press).filter(|binding| !edits(binding))
            });
        }
        let raw = crate::snapped::snapped(editor);
        #[cfg(feature = "inspect")]
        let raw = {
            let spec = crate::inspect::Spec {
                part: "text area",
                padding: field::padding(FIELD.live()),
                radius: Some(FIELD.live_r()),
                tokens: &[
                    ("pad left", "kinds.field.pl"),
                    ("pad right", "kinds.field.pr"),
                    ("text", "text.sm.size"),
                ],
                ..Default::default()
            };
            crate::inspect::described(raw, spec)
        };
        let raw = match part.name {
            Some(name) => meant(
                raw,
                Meaning::new(Role::TextInput, name)
                    .value(part.content.text())
                    .invalid(invalid)
                    .disabled(disabled),
            ),
            None => raw,
        };
        field::with_hint(raw, part.hint, invalid, Length::Fill)
    }
}

#[cfg(test)]
mod tests {
    use iced::{Point, Size};

    use super::*;
    use crate::testing::touch::{key, live, press, release, typed};

    const ROOM: Size = Size::new(160.0, 200.0);
    const WORDS: Point = Point::new(20.0, 12.0);

    /// Types `letters` at the end of `text` in a field of an application.
    fn after(read_only: bool, text: &str, letters: &[&str]) -> String {
        let mut steps = vec![press(WORDS), release(WORDS)];
        steps.push(key(WORDS, iced::keyboard::key::Named::End));
        steps.extend(letters.iter().map(|letter| typed(WORDS, letter)));
        let mut content = std::rc::Rc::new(std::cell::RefCell::new(Content::with_text(text)));
        let _ = live(
            &mut content,
            |content| {
                // The view borrows the text for as long as it stands: a copy of it does here.
                let shown: &'static Content = Box::leak(Box::new(content.borrow().clone()));
                text_area("", shown)
                    .read_only(read_only)
                    .on_action(|a| a)
                    .into()
            },
            |content, action: &Action| content.borrow_mut().perform(action.clone()),
            ROOM,
            &steps,
        );
        content.borrow().text()
    }

    #[test]
    fn letters_are_typed_and_a_read_only_text_keeps_its_own() {
        assert_eq!(after(false, "ab", &["c", "d"]).trim_end(), "abcd");
        assert_eq!(after(true, "ab", &["c", "d"]).trim_end(), "ab");
    }

    /// One row is a field of one line; the field grows with the text up to its limit and no further.
    #[test]
    fn it_is_as_tall_as_its_rows_and_grows_with_the_text() {
        let tall = |text: &str, rows: u16, most: Option<u16>| {
            let content: &'static Content = Box::leak(Box::new(Content::with_text(text)));
            let mut part = text_area::<()>("", content).rows(rows).on_action(|_| ());
            if let Some(most) = most {
                part = part.max_rows(most);
            }
            crate::testing::parts(part.name("Notes").into(), ROOM)[0]
                .bounds
                .height
        };
        let row = tall("", 2, None) - tall("", 1, None);
        assert_eq!(tall("", 1, None), FIELD.live().height);
        assert_eq!(tall("a\nb\nc", 2, None), tall("", 2, None), "it scrolls");
        assert!((tall("a\nb\nc", 2, Some(4)) - tall("", 2, None) - row).abs() < 0.5);
        assert_eq!(tall("a\nb\nc\nd\ne\nf", 2, Some(4)), tall("", 4, None));
    }
}
