//! A row of a form: what is being set on the left, the part that sets it on the right. The names
//! of all rows stand in one column, so the controls line up. A note, if any, stands under the
//! control.
//!
//! ```ignore
//! form_row("Format", select(formats, chosen).on_select(Message::Format));
//! form_row("Folder", field).note("New files are saved here.");
//! ```

use std::borrow::Cow;

use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Color, Element, Length};

use crate::meaning::{Meaning, Role, meant};
use crate::standard::{self, FORM_ROW};
use crate::theme;

/// A row of a form; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct FormRow<'a, M> {
    label: Cow<'a, str>,
    control: Element<'a, M>,
    note: Option<Cow<'a, str>>,
    label_width: f32,
    disabled: bool,
    required: bool,
    stacked: bool,
}

/// A row that names `control` with `label`.
pub fn form_row<'a, M>(
    label: impl Into<Cow<'a, str>>,
    control: impl Into<Element<'a, M>>,
) -> FormRow<'a, M> {
    FormRow {
        label: label.into(),
        control: control.into(),
        note: None,
        label_width: standard::live::form_label_w(),
        disabled: false,
        required: false,
        stacked: false,
    }
}

impl<'a, M> FormRow<'a, M> {
    /// The same row with quiet words under the control: what it does, or why it cannot be set.
    pub fn note(mut self, note: impl Into<Cow<'a, str>>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// The same row with a column of names `width` wide: all rows of a form take the same.
    pub fn label_width(mut self, width: f32) -> Self {
        self.label_width = width;
        self
    }

    /// Switched off (`disabled`): what the row sets cannot be set now, and the name fades as a
    /// disabled part does. The control fades itself.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// It must be given (`required`): a mark after the name. Whether it is given and what to say
    /// when it is not is the application's: [`Field::invalid`](crate::parts::field::Field::invalid).
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// The name over the control rather than beside it: a form in a narrow panel, a field as wide
    /// as the form. The same call for all rows of a form.
    pub fn stacked(mut self) -> Self {
        self.stacked = true;
        self
    }
}

/// The mark of a row that must be given.
const REQUIRED: &str = "*";

/// The colour of the name of a row. A disabled one fades as a disabled key does, by its own
/// opacity (`opacity` of a `:disabled` part): the row does not know what it lies on — the panel,
/// a dialog's plate — and an opacity fades the same on any of them.
fn name_colour(disabled: bool) -> Color {
    if disabled {
        crate::light::faded(theme::text_dim())
    } else {
        theme::text_dim()
    }
}

impl<'a, M: 'a> From<FormRow<'a, M>> for Element<'a, M> {
    fn from(part: FormRow<'a, M>) -> Self {
        let colour = name_colour(part.disabled);
        let size = crate::standard::text(crate::standard::scale::TEXT_SM);
        let name: Element<'a, M> = crate::text::label(part.label.to_string(), size)
            .color(colour)
            .into();
        let name = if part.required {
            let mark = theme::danger_words();
            let mark = text(REQUIRED).size(size).color(if part.disabled {
                crate::light::faded(mark)
            } else {
                mark
            });
            row![name, mark].spacing(standard::scale::SPACE_0_5).into()
        } else {
            name
        };
        let row = FORM_ROW.live();
        let mut lines = if part.stacked {
            column![name, part.control].spacing(standard::scale::SPACE_1)
        } else {
            // The row's height at the least (`min-height`): a control taller than it (a field of
            // several lines, a list) makes the row taller rather than being cut.
            column![
                row![
                    container(name)
                        .width(Length::Fixed(part.label_width))
                        .height(Length::Fixed(row.height))
                        .center_y(Length::Fixed(row.height)),
                    part.control
                ]
                .spacing(row.gap)
                .align_y(Alignment::Center)
            ]
        };
        if let Some(note) = part.note {
            let note = text(note)
                .size(size)
                .color(theme::text_dim())
                .width(Length::Fill);
            lines = lines.push(if part.stacked {
                Element::from(note)
            } else {
                row![Space::new().width(Length::Fixed(part.label_width)), note]
                    .spacing(row.gap)
                    .into()
            });
        }
        let raw = meant(lines, Meaning::new(Role::Group, part.label.into_owned()));
        #[cfg(feature = "inspect")]
        let raw = {
            let spec = crate::inspect::Spec {
                part: "form row",
                measure: Some("FORM_ROW"),
                tokens: &[
                    ("label width", "values.form-label-w"),
                    ("gap", "kinds.form-row.gap"),
                    ("text", "text.sm.size"),
                ],
                ..Default::default()
            };
            crate::inspect::described(raw, spec)
        };
        raw
    }
}

#[cfg(test)]
mod tests {
    use iced::advanced::{layout, widget::Tree};
    use iced::{Element, Size};

    use super::*;

    fn laid(part: FormRow<'static, ()>) -> layout::Node {
        let mut part: Element<'static, ()> = part.into();
        let renderer = iced::futures::executor::block_on(
            <iced::Renderer as iced_test::core::renderer::Headless>::new(
                iced::Font::DEFAULT,
                iced::Pixels(crate::standard::text(crate::standard::scale::TEXT_SM)),
                Some("tiny-skia"),
            ),
        )
        .expect("a renderer without a window");
        let mut tree = Tree::new(&part);
        part.as_widget_mut().layout(
            &mut tree,
            &renderer,
            &layout::Limits::new(Size::ZERO, Size::new(400.0, 300.0)),
        )
    }

    /// Where the control of a laid out row starts.
    fn control_x(node: &layout::Node) -> f32 {
        fn line(node: &layout::Node) -> Option<f32> {
            match node.children() {
                [_, control] if node.size().height == FORM_ROW.live().height => {
                    Some(control.bounds().x)
                }
                children => children.iter().find_map(line),
            }
        }
        line(node).expect("the line of the row")
    }

    fn row_of(label: &'static str) -> FormRow<'static, ()> {
        form_row(label, Space::new().width(80).height(20))
    }

    #[test]
    fn the_controls_of_short_and_long_names_line_up() {
        let at = standard::FORM_LABEL_W + FORM_ROW.live().gap;
        assert_eq!(control_x(&laid(row_of("Name"))), at);
        assert_eq!(
            control_x(&laid(row_of(
                "A name much longer than its column has room for"
            ))),
            at
        );
        assert_eq!(
            control_x(&laid(row_of("Name").label_width(96.0))),
            96.0 + FORM_ROW.live().gap
        );
    }

    #[test]
    fn the_name_of_a_disabled_row_fades_as_a_disabled_part() {
        for theme in crate::testing::Theme::EVERY {
            crate::testing::update(|choice| {
                *choice = crate::testing::Choice {
                    theme,
                    ..crate::testing::Choice::default()
                };
            });
            let live = name_colour(false);
            assert_eq!(
                name_colour(true),
                crate::light::faded(live),
                "{}",
                theme.name()
            );
            assert_ne!(name_colour(true), live, "{}", theme.name());
        }
    }

    /// A control taller than the row makes the row taller; a short one keeps the row's height.
    #[test]
    fn a_tall_control_makes_the_row_taller() {
        let tall = laid(form_row("Notes", Space::new().width(80).height(70)));
        assert_eq!(tall.size().height, 70.0);
        assert_eq!(laid(row_of("Name")).size().height, FORM_ROW.live().height);
    }

    /// The name of a stacked row stands over the control, which starts at the left edge.
    #[test]
    fn the_name_of_a_stacked_row_is_over_the_control() {
        let node = laid(row_of("Name").stacked().required(true));
        let [name, control] = node.children() else {
            panic!("a name and a control");
        };
        assert_eq!(control.bounds().x, 0.0);
        assert!(control.bounds().y >= name.bounds().height);
    }

    #[test]
    fn a_note_stands_under_the_row() {
        let bare = laid(row_of("Folder")).size().height;
        assert_eq!(bare, FORM_ROW.live().height);
        let noted = laid(row_of("Folder").note("New files are saved here."));
        assert!(noted.size().height > bare);
    }
}
