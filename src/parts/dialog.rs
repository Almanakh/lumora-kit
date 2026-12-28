//! A dialog: a window over the window that says one thing and takes an answer. A title, the words
//! under it, anything else the question needs, and a row of buttons: the answers at the right, the
//! main one last, and at the left what leads away from them. The title's line may also carry an
//! icon before the title ([`Dialog::lead`]) and the key that closes the dialog at its right end
//! ([`Dialog::corner`]).
//!
//! ```ignore
//! dialog("Delete the report?")
//!     .text("It is removed for everyone it is shared with.")
//!     .action(word("Cancel").on_press(Message::Cancel))
//!     .action(word("Delete").variant(Variant::Danger).on_press(Message::Delete));
//! ```
//!
//! The dialog is the window alone. [`surface::modal`](super::surface::modal) puts it over the
//! application and dims what is under it.

use std::borrow::Cow;

use iced::Element;
use iced::widget::{Space, column, row, text};
use iced::{Alignment, Length};

use crate::standard::{self, DIALOG, scale};
use crate::theme;
use crate::unfold::arrive;

/// A dialog; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct Dialog<'a, M> {
    title: Cow<'a, str>,
    lead: Option<Element<'a, M>>,
    corner: Option<Element<'a, M>>,
    words: Option<Cow<'a, str>>,
    body: Vec<Element<'a, M>>,
    aside: Vec<Element<'a, M>>,
    actions: Vec<Element<'a, M>>,
    width: f32,
}

/// A dialog titled `title`, with nothing in it yet.
#[doc(alias("modal", "alert"))]
pub fn dialog<'a, M>(title: impl Into<Cow<'a, str>>) -> Dialog<'a, M> {
    Dialog {
        title: title.into(),
        lead: None,
        corner: None,
        words: None,
        body: Vec::new(),
        aside: Vec::new(),
        actions: Vec::new(),
        width: standard::live::dialog_w(),
    }
}

impl<'a, M> Dialog<'a, M> {
    /// The same dialog with `words` under the title: what happens and why it asks.
    pub fn text(mut self, words: impl Into<Cow<'a, str>>) -> Self {
        self.words = Some(words.into());
        self
    }

    /// The same dialog with `part` above the buttons: a form, a list, details. Parts stand in the
    /// order they are given.
    pub fn body(mut self, part: impl Into<Element<'a, M>>) -> Self {
        self.body.push(part.into());
        self
    }

    /// The same dialog with `button` as the next answer at the right. The main one is given last.
    pub fn action(mut self, button: impl Into<Element<'a, M>>) -> Self {
        self.actions.push(button.into());
        self
    }

    /// The same dialog with `part` at the left of the row of buttons: help, "don't ask again", a
    /// third way out.
    pub fn aside(mut self, part: impl Into<Element<'a, M>>) -> Self {
        self.aside.push(part.into());
        self
    }

    /// The same dialog with `part` before the title, on its line: an icon that says who asks.
    pub fn lead(mut self, part: impl Into<Element<'a, M>>) -> Self {
        self.lead = Some(part.into());
        self
    }

    /// The same dialog with `part` at the right end of the title's line: the key that closes it,
    /// with the key's name beside it if it has one.
    pub fn corner(mut self, part: impl Into<Element<'a, M>>) -> Self {
        self.corner = Some(part.into());
        self
    }

    /// The same dialog `width` wide, edge to edge.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl<'a, M: 'a> From<Dialog<'a, M>> for Element<'a, M> {
    fn from(part: Dialog<'a, M>) -> Self {
        let name = part.title.to_string();
        let title = text(part.title)
            .size(crate::standard::text(crate::standard::scale::TEXT_BASE))
            .font(crate::scheme::with(|look| look.fonts.body_strong))
            .color(theme::text())
            .width(Length::Fill);
        let head: Element<'a, M> = if part.lead.is_none() && part.corner.is_none() {
            title.into()
        } else {
            let line = row(part.lead).push(title).extend(part.corner);
            line.spacing(scale::SPACE_2)
                .align_y(Alignment::Center)
                .into()
        };
        // The window comes in blocks: the title, what it says, the buttons.
        let mut page = column![arrive(head)].spacing(scale::SPACE_3);
        if let Some(words) = part.words {
            page = page.push(arrive(
                text(words)
                    .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                    .color(theme::text_dim())
                    .width(Length::Fill),
            ));
        }
        page = page.extend(part.body.into_iter().map(arrive));
        if !part.aside.is_empty() || !part.actions.is_empty() {
            let buttons = row(part.aside)
                .spacing(DIALOG.live().gap)
                .align_y(Alignment::Center)
                .push(Space::new().width(Length::Fill))
                .extend(part.actions);
            page = page.push(arrive(buttons));
        }
        super::surface::window_named(page, DIALOG.live().pad_left, Some(part.width), name)
    }
}

#[cfg(test)]
mod tests {
    use iced::advanced::{layout, widget::Tree};
    use iced::{Element, Size};

    use super::*;

    fn size_of(part: Dialog<'static, ()>) -> Size {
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
        part.as_widget_mut()
            .layout(
                &mut tree,
                &renderer,
                &layout::Limits::new(Size::ZERO, Size::new(900.0, 700.0)),
            )
            .size()
    }

    fn button() -> Space {
        Space::new().width(64).height(standard::ROW_CONTROL)
    }

    #[test]
    fn it_is_as_wide_as_the_table_says_until_told_otherwise() {
        let ask = dialog("Delete?");
        assert!((size_of(ask).width - standard::DIALOG_W).abs() < 0.01);
        assert!((size_of(dialog("Delete?").width(320.0)).width - 320.0).abs() < 0.01);
    }

    #[test]
    fn the_buttons_add_a_row_and_a_step_and_no_buttons_add_nothing() {
        let bare = size_of(dialog("Delete?")).height;
        let asked = size_of(dialog("Delete?").action(button())).height;
        assert!((asked - bare - scale::SPACE_3 - standard::ROW_CONTROL).abs() < 0.01);
        let two = size_of(dialog("Delete?").aside(button()).action(button())).height;
        assert!((two - asked).abs() < 0.01, "both sides stand in one row");
    }

    #[test]
    fn the_lead_and_the_corner_stand_on_the_title_line() {
        let bare = size_of(dialog("Delete?"));
        let small = || Space::new().width(16).height(8);
        let both = size_of(dialog("Delete?").lead(small()).corner(small()));
        assert_eq!(bare, both, "parts lower than the title add no line");
        let tall = size_of(dialog("Delete?").corner(Space::new().width(24).height(40)));
        assert!(
            tall.height > bare.height && tall.height < bare.height + 40.0,
            "a taller corner makes the title's line taller, not a line of its own"
        );
        assert_eq!(tall.width, bare.width);
    }

    #[test]
    fn long_words_wrap_inside_the_width() {
        let short = size_of(dialog("Delete?").text("It is removed."));
        let long = size_of(dialog("Delete?").text(
            "It is removed for everyone it is shared with, together with its comments, its \
             history and every copy that was made of it for printing.",
        ));
        assert_eq!(short.width, long.width);
        assert!(long.height > short.height);
    }
}
