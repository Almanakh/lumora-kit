//! A name field edited in place, one part and one rule: **Enter and a click elsewhere
//! accept, Esc cancels**. An empty or unchanged value cancels without an undo step; the
//! caller decides that, since it knows the old value. Size, padding and width are set by
//! the caller.
//!
//! The part sees "elsewhere" and Esc by itself, with no window subscriptions
//! (`kit::layer::outside`): a mouse press outside the wrapped content accepts, and the
//! press itself goes on and does its own job. "Inside" may be wider than the field (your
//! own "Cancel" and "Rename" next to it): then pass all of it to [`around`]. The accept
//! arrives in the same tree pass as whatever the click did, and their order is not
//! promised: the caller remembers **what** it is renaming.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget};
use iced::advanced::{Clipboard, Shell, mouse, overlay, renderer};
use iced::widget::text_input::{self, TextInput};
use iced::{Element, Event, Font, Length, Padding, Rectangle, Size, Theme, Vector};

use crate::standard::scale;

/// The line of the words, as everywhere in the kit (`leading` 1.3).
const LINE: f32 = 1.3;

/// A name renamed in place: the field takes the place of the words it renames, at their size, with
/// the frame of an edit in progress ([`live`]), and the field's whole rule — Enter and a click
/// elsewhere send `accept`, Esc sends `cancel`. As an `<input>` that is focused while it is shown:
/// it comes when renaming starts and goes when it ends.
pub fn rename<'a, M: Clone + 'a>(
    typed: &str,
    id: impl Into<iced::widget::Id>,
    on_input: impl Fn(String) -> M + 'a,
    accept: M,
    cancel: M,
) -> Rename<'a, M> {
    Rename {
        input: input("", typed, id, on_input, accept.clone()),
        leave: accept,
        cancel,
        text_size: crate::standard::text(crate::standard::scale::TEXT_SM),
        font: None,
        padding: Padding::from([scale::SPACE_PX, scale::SPACE_1]),
        width: Length::Fill,
        edit: None,
    }
}

/// Where the edit stands, shown without a hand on a sheet: each lasts a moment, and each is seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edit {
    /// Just opened: the whole name chosen, so that typing replaces it.
    Opened,
    /// The caret after this many characters; past the field's end, the words scroll to it.
    Caret(usize),
}

/// A name field renamed in place; see [`rename`].
pub struct Rename<'a, M> {
    input: TextInput<'a, M>,
    leave: M,
    cancel: M,
    text_size: f32,
    font: Option<Font>,
    padding: Padding,
    width: Length,
    edit: Option<Edit>,
}

impl<'a, M: Clone + 'a> Rename<'a, M> {
    /// The size of the words it renames (the rows' 11 by default; 13 for a title).
    #[must_use]
    pub fn text_size(mut self, size: f32) -> Self {
        self.text_size = size;
        self
    }

    /// The font of the words it renames, when it is not the body font (a bold title).
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// Room around the typed words: the words stand where the renamed ones stood when the field
    /// lies `padding` further out. 1 above and below, 4 at the sides by default.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// The width; the whole room by default.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Show the field just opened, without a hand (catalogues, reference frames): the whole name
    /// chosen, so that typing replaces it.
    #[must_use]
    pub fn opened(mut self) -> Self {
        self.edit = Some(Edit::Opened);
        self
    }

    /// Show the caret after `chars` characters, without a hand (catalogues, reference frames);
    /// past the field's end, the words scroll to it.
    #[must_use]
    pub fn caret(mut self, chars: usize) -> Self {
        self.edit = Some(Edit::Caret(chars));
        self
    }

    /// What a click elsewhere sends, when it is not `accept` (a click away that only leaves).
    #[must_use]
    pub fn leave(mut self, message: M) -> Self {
        self.leave = message;
        self
    }
}

impl<'a, M: Clone + 'a> From<Rename<'a, M>> for Element<'a, M> {
    fn from(part: Rename<'a, M>) -> Self {
        // A whole line: the frame's edges fall on whole pixels in every renderer (at 1.3 an 11 px
        // line is 14.3, and the bottom edge would lie half-tone across two rows).
        // The field's height on whole screen pixels at every scale (down, as a browser lays a
        // 18.9 box on 18), the words' line taking the rest.
        let rim = part.padding.top + part.padding.bottom;
        let scale = crate::standard::scale();
        let line = ((part.text_size * LINE + rim) * scale).floor() / scale - rim;
        let mut input = part
            .input
            .size(part.text_size)
            .line_height(iced::widget::text::LineHeight::Absolute(line.into()))
            .padding(part.padding)
            .width(part.width)
            .style(live);
        if let Some(font) = part.font {
            input = input.font(font);
        }
        let field = Element::new(OnPixels {
            content: input.into(),
            edit: part.edit,
        });
        around(field, Some(part.leave), Some(part.cancel))
    }
}

/// The field drawn from a whole screen pixel: laid out where its parents put it (a centred row can
/// put it half way between two), it is shifted by less than a pixel, so its frame's edges are
/// crisp and keep their contrast. A shown edit is put into the field's own state.
struct OnPixels<'a, M> {
    content: Element<'a, M>,
    edit: Option<Edit>,
}

type FieldState = text_input::State<<iced::Renderer as iced::advanced::text::Renderer>::Paragraph>;

impl<M> OnPixels<'_, M> {
    /// Put the shown edit into the field's own state (a tree first built or diffed).
    fn hold(&self, field: &mut Tree) {
        let Some(edit) = self.edit else {
            return;
        };
        let field = field.state.downcast_mut::<FieldState>();
        field.focus();
        match edit {
            Edit::Opened => field.select_all(),
            Edit::Caret(at) => field.move_cursor_to(at),
        }
    }
}

impl<M> Widget<M, Theme, iced::Renderer> for OnPixels<'_, M> {
    fn children(&self) -> Vec<Tree> {
        let mut field = Tree::new(&self.content);
        self.hold(&mut field);
        vec![field]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
        if let Some(field) = tree.children.first_mut() {
            self.hold(field);
        }
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        let bounds = layout.bounds();
        let shift = Vector::new(
            crate::standard::snap(bounds.x) - bounds.x,
            crate::standard::snap(bounds.y) - bounds.y,
        );
        renderer.with_translation(shift, |renderer| {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
            );
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

/// A name field with the hint `hint` and the typed text `typed`: Enter sends `accept`. The caller
/// adds size, padding, width and style and passes the field to [`around`].
pub fn input<'a, M: Clone + 'a>(
    hint: &str,
    typed: &str,
    id: impl Into<iced::widget::Id>,
    on_input: impl Fn(String) -> M + 'a,
    accept: M,
) -> TextInput<'a, M> {
    super::controls::text_input(hint, typed)
        .id(id)
        .on_input(on_input)
        .on_submit(accept)
}

/// Style of an edit in progress: a selection-coloured frame always, not only while the field is focused.
/// A field without `on_input` cannot be edited and looks so.
pub fn live(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let status = match status {
        text_input::Status::Disabled => status,
        _ => text_input::Status::Focused { is_hovered: false },
    };
    crate::theme::field(theme, status)
}

/// The field's rule around `content`: a mouse press outside it sends `leave`, Esc in a field inside it
/// sends `cancel`. `None` is silent (not editing now), and the widget tree stays the same. This is the
/// "outside" of the anchored layer (`kit::layer::outside`) plus the field's Esc.
pub fn around<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    leave: Option<M>,
    cancel: Option<M>,
) -> Element<'a, M> {
    crate::layer::outside(content, leave).escape(cancel).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::key::Named;
    use iced::widget::{column, text};

    #[derive(Debug, Clone, PartialEq)]
    enum Said {
        Typed(String),
        Accept,
        Cancel,
    }

    fn view() -> Element<'static, Said> {
        column![
            rename("Verse", "rename", Said::Typed, Said::Accept, Said::Cancel),
            text("Elsewhere"),
        ]
        .into()
    }

    fn said(act: impl FnOnce(&mut iced_test::Simulator<'_, Said>)) -> Vec<Said> {
        let mut ui = iced_test::simulator(view());
        ui.click(iced::widget::Id::new("rename"))
            .expect("the field");
        act(&mut ui);
        ui.into_messages()
            .filter(|said| !matches!(said, Said::Typed(_)))
            .collect()
    }

    /// The field's rule comes with it: Enter accepts, Esc cancels, a click elsewhere accepts.
    #[test]
    fn enter_and_a_click_elsewhere_accept_esc_cancels() {
        assert_eq!(
            said(|ui| {
                let _ = ui.tap_key(Named::Enter);
            }),
            [Said::Accept]
        );
        assert_eq!(
            said(|ui| {
                let _ = ui.tap_key(Named::Escape);
            }),
            [Said::Cancel]
        );
        assert_eq!(
            said(|ui| {
                ui.click("Elsewhere").expect("the words");
            }),
            [Said::Accept]
        );
    }

    /// The caret of a frame is in sight however long the layout before it takes: a busy machine does
    /// not turn a sheet red.
    #[test]
    fn a_slow_layout_does_not_blink_the_caret_away() {
        use iced::widget::{responsive, space};
        let frame = |wait: u64| {
            let slow = responsive(move |_| {
                std::thread::sleep(std::time::Duration::from_millis(wait));
                space().into()
            });
            let field = rename("Verse", "name", |_| (), (), ()).caret(3);
            crate::testing::pixels(column![field, slow].into(), Size::new(120.0, 40.0), 1.0)
        };
        // The caret goes out half a second after the field takes the keys.
        assert!(frame(0) == frame(600));
    }
}
