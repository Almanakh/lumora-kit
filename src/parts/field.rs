//! A text field: one line of text in the `FIELD` size (24 high, text 8 from the edges),
//! with the theme's field look (`theme::field`: background, rim, focus in the selection
//! colour). Size comes only from the size table (`Field::kind`); look and padding cannot
//! be set by numbers from outside, so callers do not restyle each field on their own.
//!
//! What a form asks of a field is here too: words under it ([`Field::hint`]), the red edge of a
//! value that will not do ([`Field::invalid`]), a value that is only read, a password, a unit. The
//! kit does not judge the value: the rule and its words are the application's.
//!
//! ```ignore
//! field("name@example.org", &self.mail)
//!     .on_input(Message::Mail)
//!     .invalid(!self.mail.contains('@'))
//!     .hint("The bill goes to this address.")
//! ```

use std::borrow::Cow;

use iced::widget::text_input::{self, TextInput};
use iced::{Element, Length, Padding};

use crate::icon::Icon;
use crate::meaning::{Meaning, Role};
use crate::standard::{FIELD, Kind};
use crate::state::Status;
use crate::theme;

/// The icon at the left of a field.
const LEADING: f32 = crate::standard::scale::SPACE_4;
/// The clear key at the right: a square of 20 inside the field of 24, its Close icon 16: at 12 its
/// line is one pixel, thinner than any icon beside it.
pub(crate) const CLEAR_HIT: f32 = crate::standard::scale::SPACE_5;
const CLEAR_ICON: f32 = crate::standard::scale::SPACE_4;
/// From a field to the words under it.
const HINT_GAP: f32 = crate::standard::scale::SPACE_1;

/// A text field; built by chaining and turned into an element with `into()`.
pub struct Field<'a, M> {
    input: TextInput<'a, M>,
    kind: Kind,
    /// A state shown without a mouse; `None` — the field follows it.
    status: Option<Status>,
    /// Shown as while it is edited.
    focused: bool,
    /// Icon at the left (a magnifier in a search field), the text sits to its right.
    leading: Option<Icon>,
    /// What the clear key at the right says, shown while the field has text ([`Field::clear`]).
    clear: Option<M>,
    /// Whether the field has text.
    filled: bool,
    /// Whether it takes typing ([`Field::on_input`]); a faded field has no clear key.
    editable: bool,
    /// The clear key drawn as under the mouse (reference sheets).
    clear_hover: bool,
    /// Debt adapter: the window's own pads off the table — see [`Field::of_own`].
    pad: Option<Padding>,
    on_input: Option<OnInput<'a, M>>,
    /// The words typed so far: what `maxlength` compares with and a reader of the window is told.
    value: String,
    width: Length,
    /// The value will not do.
    invalid: bool,
    /// Read and copied, not changed.
    read_only: bool,
    /// Words under the field.
    hint: Option<Cow<'a, str>>,
    /// Words inside the field before the value and after it.
    prefix: Option<Cow<'a, str>>,
    suffix: Option<Cow<'a, str>>,
    /// How many letters it takes at the most.
    most: Option<usize>,
    /// Its letters are dots.
    secret: bool,
    /// The key that shows them: whether they are shown now, and what it says.
    reveal: Option<(bool, M)>,
    /// What the field is called, for a reader of the window.
    name: Option<String>,
    /// Keys of another part at the right end, and how wide they are.
    end: Option<(Element<'a, M>, f32)>,
}

type OnInput<'a, M> = Box<dyn Fn(String) -> M + 'a>;

/// A field with the placeholder `placeholder` and the text `value`.
#[doc(alias("input", "text_input", "search"))]
pub fn field<'a, M: Clone + 'a>(placeholder: &str, value: &str) -> Field<'a, M> {
    Field {
        input: TextInput::new(placeholder, value)
            .size(crate::standard::text(crate::standard::scale::TEXT_SM)),
        kind: FIELD,
        status: None,
        focused: false,
        leading: None,
        clear: None,
        filled: !value.is_empty(),
        editable: false,
        clear_hover: false,
        pad: None,
        on_input: None,
        value: value.to_owned(),
        width: Length::Fill,
        invalid: false,
        read_only: false,
        hint: None,
        prefix: None,
        suffix: None,
        most: None,
        secret: false,
        reveal: None,
        name: None,
        end: None,
    }
}

impl<'a, M: Clone + 'a> Field<'a, M> {
    /// Field id: the window focuses by it and tests find the field by it.
    #[must_use]
    pub fn id(self, id: impl Into<iced::widget::Id>) -> Self {
        Self {
            input: self.input.id(id),
            ..self
        }
    }

    /// Typing sends a message; without this the field is faded and cannot be edited.
    #[must_use]
    pub fn on_input(self, on_input: impl Fn(String) -> M + 'a) -> Self {
        Self {
            on_input: Some(Box::new(on_input)),
            editable: true,
            ..self
        }
    }

    /// Enter sends `message`.
    #[must_use]
    pub fn on_submit(self, message: M) -> Self {
        Self {
            input: self.input.on_submit(message),
            ..self
        }
    }

    /// Enter sends the message, if there is one.
    #[must_use]
    pub fn on_submit_maybe(self, message: Option<M>) -> Self {
        Self {
            input: self.input.on_submit_maybe(message),
            ..self
        }
    }

    /// Width: fill the space, or a fixed one for a short value (rate, port, colour).
    #[must_use]
    pub fn width(self, width: impl Into<Length>) -> Self {
        let width = width.into();
        Self {
            input: self.input.width(width),
            width,
            ..self
        }
    }

    /// The value will not do (`:invalid`): the edge is red, and so are the words under the field.
    /// When that is so is the application's to say: while a person still types the first letters
    /// of an address it is too early.
    #[must_use]
    pub fn invalid(self, invalid: bool) -> Self {
        Self { invalid, ..self }
    }

    /// Words under the field: what goes in it, or with [`invalid`](Self::invalid) what is wrong
    /// with it. Empty words take no room.
    #[must_use]
    pub fn hint(self, words: impl Into<Cow<'a, str>>) -> Self {
        let words = words.into();
        Self {
            hint: (!words.is_empty()).then_some(words),
            ..self
        }
    }

    /// The value is read and copied and cannot be changed (`readonly`): it is as strong as in a
    /// field that is edited, not faded as in a disabled one.
    #[must_use]
    pub fn read_only(self, read_only: bool) -> Self {
        Self { read_only, ..self }
    }

    /// Dots in place of the letters (`type="password"`).
    #[must_use]
    pub fn password(self) -> Self {
        Self {
            secret: true,
            ..self
        }
    }

    /// A key at the right of a [`password`](Self::password) that shows its letters: `shown` —
    /// whether they are now, a press says `message` and the application flips it.
    #[must_use]
    pub fn reveal(self, shown: bool, message: M) -> Self {
        Self {
            reveal: Some((shown, message)),
            ..self
        }
    }

    /// Quiet words inside the field before the value: `https://`, a currency.
    #[must_use]
    pub fn prefix(self, words: impl Into<Cow<'a, str>>) -> Self {
        Self {
            prefix: Some(words.into()),
            ..self
        }
    }

    /// Quiet words inside the field at its right end: a unit.
    #[must_use]
    pub fn suffix(self, words: impl Into<Cow<'a, str>>) -> Self {
        Self {
            suffix: Some(words.into()),
            ..self
        }
    }

    /// No more than `most` letters (`maxlength`): what does not fit is not typed. A longer value of
    /// the application's own is shown whole.
    #[must_use]
    pub fn max_length(self, most: usize) -> Self {
        Self {
            most: Some(most),
            ..self
        }
    }

    /// Where the value stands in the field (`text-align`): at the right for a column of numbers.
    #[must_use]
    pub fn align_x(self, align: impl Into<iced::alignment::Horizontal>) -> Self {
        Self {
            input: self.input.align_x(align),
            ..self
        }
    }

    /// What the field is called (`<label>`, `aria-label`), for a reader of the window; the words
    /// beside it are the application's own.
    #[must_use]
    pub fn name(self, name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            ..self
        }
    }

    /// Icon at the left, such as a magnifier for a search field: a 13 icon, the text to its right.
    /// The icon lies over the field and takes no clicks: a click on it puts the cursor in the
    /// field. The program supplies the icon (the kit does not know the program's icons).
    #[must_use]
    pub fn leading(self, icon: impl Into<Icon>) -> Self {
        Self {
            leading: Some(icon.into()),
            ..self
        }
    }

    /// A clear key at the right: the kit's Close icon, shown while the field has text;
    /// a press says `message` (the window empties the text). One "clear" for every search field.
    #[must_use]
    pub fn clear(self, message: M) -> Self {
        Self {
            clear: Some(message),
            ..self
        }
    }

    /// The clear key as under the mouse, without a mouse (reference sheets).
    #[must_use]
    pub fn clear_hovered(self) -> Self {
        Self {
            clear_hover: true,
            ..self
        }
    }

    /// Show in state `status` without a mouse (catalogues, reference frames); a field has no
    /// pressed look of its own, pressed shows as rest.
    #[must_use]
    pub fn status(self, status: Status) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }

    /// Show as while it is edited, without a hand (catalogues, reference frames).
    #[must_use]
    pub fn focused(self) -> Self {
        Self {
            focused: true,
            ..self
        }
    }

    /// Switched off (`disabled`): it shows its text and takes no typing, as one without `on_input`.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(Status::Disabled)
        } else {
            self
        }
    }

    /// The keys of a part of the kit that is a field with something more: the arrows of a number, the
    /// calendar of a date. They stand at the right end and are `width` wide.
    #[must_use]
    pub(crate) fn end(self, keys: impl Into<Element<'a, M>>, width: f32) -> Self {
        Self {
            end: Some((keys.into(), width)),
            ..self
        }
    }

    /// Text and padding of a part of the kit that is no row of the size table: the line of the
    /// command palette.
    #[must_use]
    pub(crate) fn of_own(self, text_size: f32, pad: impl Into<Padding>) -> Self {
        Self {
            input: self.input.size(text_size),
            pad: Some(pad.into()),
            ..self
        }
    }
}

/// Padding for the size `kind`: text centred vertically, the size's padding at the sides.
pub(crate) fn padding(kind: Kind) -> Padding {
    theme::pad(
        kind.height,
        crate::standard::text(crate::standard::scale::TEXT_SM),
    )
    .left(kind.pad_left)
    .right(kind.pad_right)
}

/// The look of a field shown without a mouse: in `status`, or as while it is edited; `None` — it
/// follows the mouse and the keys.
pub(crate) fn shown(status: Option<Status>, focused: bool) -> Option<text_input::Status> {
    if focused {
        return Some(text_input::Status::Focused { is_hovered: false });
    }
    status.map(|status| match status {
        Status::Rest | Status::Pressed => text_input::Status::Active,
        Status::Hover => text_input::Status::Hovered,
        Status::Disabled => text_input::Status::Disabled,
    })
}

/// What iced says of a field, `live` or not: see [`crate::unfold::settled`].
pub(crate) fn settled(status: text_input::Status, live: bool) -> text_input::Status {
    if live && status == text_input::Status::Disabled {
        text_input::Status::Active
    } else {
        status
    }
}

/// What is left of `typed` when a field takes `most` letters: of the ones that came to `before` in
/// one go, a key or a paste, only as many as there is room for. A field that is too long already
/// can still be made shorter.
fn limited(before: &str, typed: String, most: usize) -> String {
    let count = typed.chars().count();
    if count <= most || count <= before.chars().count() {
        return typed;
    }
    // What both begin with and what both end with stood there before.
    let same = |one: &mut dyn Iterator<Item = char>, other: &mut dyn Iterator<Item = char>| {
        one.zip(other).take_while(|(a, b)| a == b).count()
    };
    let head = same(&mut before.chars(), &mut typed.chars());
    let tail = same(
        &mut before
            .chars()
            .skip(head)
            .collect::<Vec<_>>()
            .into_iter()
            .rev(),
        &mut typed
            .chars()
            .skip(head)
            .collect::<Vec<_>>()
            .into_iter()
            .rev(),
    );
    let room = most.saturating_sub(head + tail);
    let start = typed.chars().take(head + room);
    start.chain(typed.chars().skip(count - tail)).collect()
}

/// A small key inside a field at its right end: the clear key, the key of a password.
pub(crate) fn inner_key<'a, M: Clone + 'a>(icon: Icon, message: M, hover: bool) -> Element<'a, M> {
    // The key takes its own square at the right; the rest of the field stays the field's.
    let key = iced::widget::mouse_area(
        iced::widget::container(crate::icon::view(icon, CLEAR_ICON, theme::text_dim()))
            .center(CLEAR_HIT),
    )
    .on_press(message)
    .interaction(iced::mouse::Interaction::Pointer);
    let mut area =
        crate::parts::hover::area(key).radius(crate::scheme::with(|look| look.shape.key));
    if hover {
        area = area.status(Status::Hover);
    }
    area.into()
}

/// The same key of a field that is switched off: faded, it takes no press.
pub(crate) fn inner_still<'a, M: 'a>(icon: Icon) -> Element<'a, M> {
    let ink = crate::light::faded(theme::text_dim());
    iced::widget::container(crate::icon::view(icon, CLEAR_ICON, ink))
        .center(CLEAR_HIT)
        .into()
}

/// The words of a prefix or a suffix.
fn aside<'a, M: 'a>(words: Cow<'a, str>) -> (Element<'a, M>, f32) {
    let size = crate::standard::text(crate::standard::scale::TEXT_SM);
    let wide = crate::measure::measured(
        &words,
        crate::measure::Face {
            kind: crate::measure::FontKind::Regular,
            size,
        },
    )
    .ceil();
    let words = crate::text::label(words.into_owned(), size)
        .color(theme::text_dim())
        .into();
    (words, wide)
}

/// `field` with the words `hint` under it, red when the value is `invalid`; `width` is that of the
/// field.
pub(crate) fn with_hint<'a, M: 'a>(
    field: Element<'a, M>,
    hint: Option<Cow<'a, str>>,
    invalid: bool,
    width: Length,
) -> Element<'a, M> {
    // A column with or without words: were the field alone in the second case, it would be another
    // place of the window the moment an error comes, and typing would stop there.
    iced::widget::Column::new()
        .push(field)
        .push(hint.map(|words| {
            iced::widget::text(words)
                .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                .color(if invalid {
                    theme::danger_words()
                } else {
                    theme::text_dim()
                })
                // As wide as the field, and no wider: the words go on to the next line.
                .width(width)
        }))
        .spacing(HINT_GAP)
        .into()
}

/// `content` over a field at one of its ends, in the middle of its height.
fn at_end<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    right: bool,
    inset: f32,
) -> Element<'a, M> {
    let row = if right {
        iced::widget::row![iced::widget::space().width(Length::Fill), content.into()]
    } else {
        iced::widget::row![content.into()]
    };
    row.height(Length::Fill)
        .align_y(iced::Alignment::Center)
        .padding(if right {
            Padding::ZERO.right(inset)
        } else {
            Padding::ZERO.left(inset)
        })
        .into()
}

impl<'a, M: Clone + 'a> From<Field<'a, M>> for Element<'a, M> {
    fn from(field: Field<'a, M>) -> Self {
        const GAP: f32 = crate::standard::scale::SPACE_1;
        // Built with the measure of the table, drawn with its numbers as they are now.
        let kind = field.kind.live();
        // A field of its own measure (`of_own`) follows no row of the table.
        #[cfg(feature = "inspect")]
        let standard = (field.pad.is_none() && kind == FIELD.live()).then_some("FIELD");
        let disabled = field.status == Some(Status::Disabled);
        let mut pad = field.pad.unwrap_or_else(|| padding(kind));
        // Only a field that has text and can be edited now shows the clear key.
        let editable = field.editable && !disabled && !field.read_only;
        let clear = field.clear.filter(|_| field.filled && editable);
        let shown_letters = field.reveal.as_ref().is_some_and(|(shown, _)| *shown);
        let reveal = field.reveal.filter(|_| field.secret && !disabled);

        // What lies over the field, from each of its ends inwards.
        let mut over = Vec::new();
        if let Some(icon) = field.leading {
            // The icon stands where the words of a field without one do.
            over.push(at_end(
                crate::icon::view(icon, LEADING, theme::text_dim()),
                false,
                pad.left,
            ));
            pad.left += LEADING + GAP;
        }
        if let Some(words) = field.prefix {
            let (words, wide) = aside(words);
            over.push(at_end(words, false, pad.left));
            pad.left += wide + GAP;
        }
        // The keys stand closer to the edge than words do, and have an air of their own.
        let mut keys = crate::standard::scale::SPACE_0_5;
        if let Some((end, width)) = field.end {
            over.push(at_end(end, true, keys));
            keys += width;
        }
        if let Some(message) = clear {
            let key = crate::meaning::meant(
                inner_key(Icon::CLOSE, message, field.clear_hover),
                Meaning::new(Role::Button, "Clear"),
            );
            over.push(at_end(key, true, keys));
            keys += CLEAR_HIT;
        }
        if let Some((shown, message)) = reveal {
            let icon = if shown { Icon::EYE_OFF } else { Icon::EYE };
            let key = crate::meaning::meant(
                inner_key(icon, message, false),
                Meaning::new(Role::Toggle, "Show").pressed(shown),
            );
            over.push(at_end(key, true, keys));
            keys += CLEAR_HIT;
        }
        if keys > crate::standard::scale::SPACE_0_5 {
            pad.right = keys - crate::standard::scale::SPACE_0_5 + GAP;
        }
        if let Some(words) = field.suffix {
            let (words, wide) = aside(words);
            over.push(at_end(words, true, pad.right));
            pad.right += wide + GAP;
        }

        let (invalid, before, most) = (field.invalid, field.value.clone(), field.most);
        let on_input = field.on_input.filter(|_| editable);
        let input = field
            .input
            .padding(pad)
            .secure(field.secret && !shown_letters)
            .on_input_maybe(on_input.map(|on_input| {
                move |typed: String| {
                    on_input(match most {
                        Some(most) => limited(&before, typed, most),
                        None => typed,
                    })
                }
            }));
        let forced = shown(field.status, field.focused);
        let live = editable || field.read_only;
        let input = input.style(move |theme, status| {
            crate::theme::field_of(
                theme,
                forced.unwrap_or_else(|| settled(status, live)),
                invalid,
            )
        });
        let layers = over
            .into_iter()
            .fold(iced::widget::Stack::new().push(input), |stack, layer| {
                stack.push(layer)
            });
        // A field the layout puts at a fraction of a pixel (a line of 13 × 1.3 above it) is
        // drawn whole on the nearest pixel — frame, words, caret and the clear key together.
        let raw = crate::snapped::snapped(layers);
        #[cfg(feature = "inspect")]
        let raw = {
            let spec = crate::inspect::Spec {
                part: "field",
                measure: standard,
                padding: iced::Padding::ZERO.left(pad.left).right(pad.right),
                radius: Some(FIELD.live_r()),
                tokens: if standard.is_some() {
                    &[
                        ("pad left", "kinds.field.pl"),
                        ("pad right", "kinds.field.pr"),
                        ("text", "text.sm.size"),
                    ]
                } else {
                    &[]
                },
                ..Default::default()
            };
            crate::inspect::described(raw, spec)
        };
        let raw = match field.name {
            Some(name) => {
                let meaning = Meaning::new(Role::TextInput, name)
                    .disabled(disabled || !live)
                    .invalid(invalid);
                // The letters of a password are nobody's to read.
                let meaning = if field.secret {
                    meaning
                } else {
                    meaning.value(field.value)
                };
                crate::meaning::meant(raw, meaning)
            }
            None => raw,
        };
        with_hint(raw, field.hint, invalid, field.width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The default field uses the `FIELD` size: 24 high with body text, padding 8 / 8.
    #[test]
    fn a_field_is_as_tall_as_the_table_says() {
        let pad = padding(FIELD);
        assert_eq!(
            (pad.left, pad.right),
            (FIELD.live().pad_left, FIELD.live().pad_right)
        );
        let tall = pad.top
            + pad.bottom
            + theme::line_h(crate::standard::text(crate::standard::scale::TEXT_SM));
        assert!((tall - FIELD.live().height).abs() < 0.01, "{tall}");
    }

    /// The clear key shows while the field has text, and a press on it says its message.
    #[test]
    fn the_clear_key_empties_a_field_with_text() {
        use crate::testing::touch::{press, release, run};
        use iced::{Point, Size};
        let view = |value: &str| {
            Element::from(
                field::<u8>("Search", value)
                    .on_input(|_| 1)
                    .clear(2)
                    .width(Length::Fixed(120.0)),
            )
        };
        let key = Point::new(110.0, 12.0);
        assert_eq!(
            run(
                view("kick"),
                Size::new(120.0, 24.0),
                &[press(key), release(key)]
            ),
            vec![2]
        );
        assert!(
            !run(
                view(""),
                Size::new(120.0, 24.0),
                &[press(key), release(key)]
            )
            .contains(&2),
            "an empty field has no clear key"
        );
        let faded = Element::from(
            field::<u8>("Search", "kick")
                .on_input(|_| 1)
                .clear(2)
                .disabled(true)
                .width(Length::Fixed(120.0)),
        );
        assert!(
            !run(faded, Size::new(120.0, 24.0), &[press(key), release(key)]).contains(&2),
            "a faded field has no clear key"
        );
    }

    /// `maxlength`: a key and a paste put in as many letters as there is room for, wherever the
    /// caret stands; what stood there before stays.
    #[test]
    fn a_field_takes_no_more_letters_than_it_may() {
        let typed = |before: &str, after: &str| limited(before, after.to_owned(), 5);
        assert_eq!(typed("abc", "abcd"), "abcd");
        assert_eq!(typed("abcde", "abcdef"), "abcde", "a key at the end");
        assert_eq!(typed("abcde", "abXcde"), "abcde", "a key in the middle");
        assert_eq!(typed("abc", "ab1234c"), "ab12c", "a paste in the middle");
        assert_eq!(typed("aaa", "aaaaaaa"), "aaaaa");
        assert_eq!(typed("", "éèêëàù"), "éèêëà", "letters, not bytes");
        assert_eq!(
            typed("abcdefgh", "abcdefg"),
            "abcdefg",
            "a long one gets shorter"
        );
    }

    /// An error that comes while a person types leaves the field where it is in the window: the
    /// caret would be lost with it.
    #[test]
    fn an_error_does_not_take_the_caret_away() {
        use iced::advanced::widget::Tree;
        let view = |wrong: bool| {
            Element::from(
                field::<u8>("Name", "a")
                    .on_input(|_| 1)
                    .invalid(wrong)
                    .hint(if wrong { "Too short" } else { "" }),
            )
        };
        fn input(tree: &mut Tree) -> Option<&mut Tree> {
            type State =
                text_input::State<<iced::Renderer as iced::advanced::text::Renderer>::Paragraph>;
            if tree.tag == iced::advanced::widget::tree::Tag::of::<State>() {
                return Some(tree);
            }
            tree.children.iter_mut().find_map(input)
        }
        let mut tree = Tree::new(view(false));
        type State =
            text_input::State<<iced::Renderer as iced::advanced::text::Renderer>::Paragraph>;
        input(&mut tree)
            .expect("an input")
            .state
            .downcast_mut::<State>()
            .focus();
        tree.diff(view(true));
        assert!(
            input(&mut tree)
                .expect("an input")
                .state
                .downcast_ref::<State>()
                .is_focused()
        );
    }

    /// A field tells its name, its value and that the value will not do; a password keeps its own.
    #[test]
    fn a_named_field_tells_its_value_but_not_a_password() {
        let told = |field: Field<'static, u8>| {
            let parts = crate::testing::parts(field.into(), iced::Size::new(200.0, 60.0));
            parts
                .into_iter()
                .find(|part| part.meaning.role == Role::TextInput)
                .expect("a field")
                .meaning
        };
        let mail = told(field("", "a@b").on_input(|_| 1).name("Mail").invalid(true));
        assert_eq!(
            (mail.name.as_str(), mail.value.as_deref()),
            ("Mail", Some("a@b"))
        );
        assert_eq!(mail.state.words(), ["invalid"]);
        let secret = told(
            field("", "1234")
                .on_input(|_| 1)
                .name("Password")
                .password(),
        );
        assert_eq!(secret.value, None);
    }

    /// The key of a password says its message; a disabled field has none.
    #[test]
    fn the_key_of_a_password_shows_its_letters() {
        use crate::testing::touch::{press, release, run};
        use iced::{Point, Size};
        let room = Size::new(120.0, 24.0);
        let key = Point::new(110.0, 12.0);
        let says = |disabled: bool| {
            let view = field::<u8>("", "1234")
                .on_input(|_| 1)
                .password()
                .reveal(false, 7)
                .disabled(disabled)
                .width(Length::Fixed(120.0));
            run(view.into(), room, &[press(key), release(key)])
        };
        assert_eq!(says(false), vec![7]);
        assert_eq!(says(true), Vec::<u8>::new());
    }
}
