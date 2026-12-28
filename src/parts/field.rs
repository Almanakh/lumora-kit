//! A text field: one line of text in the `FIELD` size (24 high, text 8 from the edges),
//! with the theme's field look (`theme::field`: background, rim, focus in the selection
//! colour). Size comes only from the size table (`Field::kind`); look and padding cannot
//! be set by numbers from outside, so callers do not restyle each field on their own.

use iced::widget::text_input::{self, TextInput};
use iced::{Element, Length, Padding};

use crate::icon::Icon;
use crate::standard::{FIELD, Kind};
use crate::state::Status;
use crate::theme;

/// The icon at the left of a field.
const LEADING: f32 = crate::standard::scale::SPACE_4;
/// The clear key at the right: a square of 20 inside the field of 24, its Close icon 16: at 12 its
/// line is one pixel, thinner than any icon beside it.
const CLEAR_HIT: f32 = crate::standard::scale::SPACE_5;
const CLEAR_ICON: f32 = crate::standard::scale::SPACE_4;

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
}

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
            input: self.input.on_input(on_input),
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
        Self {
            input: self.input.width(width),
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
fn padding(kind: Kind) -> Padding {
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

impl<'a, M: Clone + 'a> From<Field<'a, M>> for Element<'a, M> {
    fn from(field: Field<'a, M>) -> Self {
        // Built with the measure of the table, drawn with its numbers as they are now.
        let kind = field.kind.live();
        // A field of its own measure (`of_own`) follows no row of the table.
        #[cfg(feature = "inspect")]
        let standard = (field.pad.is_none() && kind == FIELD.live()).then_some("FIELD");
        let mut pad = field.pad.unwrap_or_else(|| padding(kind));
        // The icon stands where the words of a field without one do.
        let lead = pad.left;
        if field.leading.is_some() {
            pad.left += LEADING + crate::standard::scale::SPACE_1;
        }
        // Only a field that has text and can be edited now shows it.
        let editable = field.editable && field.status != Some(Status::Disabled);
        let clear = field.clear.filter(|_| field.filled && editable);
        if clear.is_some() {
            pad.right = CLEAR_HIT + crate::standard::scale::SPACE_1;
        }
        let mut input = field.input.padding(pad);
        if field.status == Some(Status::Disabled) {
            input = input.on_input_maybe(None::<fn(String) -> M>);
        }
        let input: Element<'a, M> = match shown(field.status, field.focused) {
            Some(status) => input
                .style(move |theme, _| crate::theme::field(theme, status))
                .into(),
            None => input
                .style(move |theme, status| crate::theme::field(theme, settled(status, editable)))
                .into(),
        };
        let mut layers = iced::widget::Stack::new().push(input);
        if let Some(icon) = field.leading {
            layers = layers.push(
                iced::widget::container(crate::icon::view(icon, LEADING, theme::text_dim()))
                    .height(Length::Fill)
                    .align_y(iced::alignment::Vertical::Center)
                    .padding(Padding {
                        left: lead,
                        ..Padding::ZERO
                    }),
            );
        }
        if let Some(message) = clear {
            // The key takes its own square at the right; the rest of the field stays the field's.
            let key = iced::widget::mouse_area(
                iced::widget::container(crate::icon::view(
                    Icon::CLOSE,
                    CLEAR_ICON,
                    theme::text_dim(),
                ))
                .center(CLEAR_HIT),
            )
            .on_press(message)
            .interaction(iced::mouse::Interaction::Pointer);
            let mut area =
                crate::parts::hover::area(key).radius(crate::scheme::with(|look| look.shape.key));
            if field.clear_hover {
                area = area.status(Status::Hover);
            }
            let key = crate::meaning::meant(
                area,
                crate::meaning::Meaning::new(crate::meaning::Role::Button, "Clear"),
            );
            layers = layers.push(
                iced::widget::row![iced::widget::space().width(Length::Fill), key]
                    .height(Length::Fill)
                    .align_y(iced::Alignment::Center)
                    .padding(Padding {
                        right: crate::standard::scale::SPACE_0_5,
                        ..Padding::ZERO
                    }),
            );
        }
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
        raw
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
}
