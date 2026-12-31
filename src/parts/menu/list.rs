//! The list of a menu that the window opens, places and closes itself: a list whose value is heard
//! or seen at once as the keys step through it, so ↑ ↓, Enter and Esc mean more to the window than
//! to a menu. The box, the rows, the search and the highlight are a menu's; the list opens at the
//! ticked item and follows it, and the mouse leads the highlight while it is in the list.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse};

use super::entry::{self, Entry};
use super::widget::{mark, scroll_to_row};

/// A list of a menu that the window drives; see [`list`]. Becomes an element with `into()`.
#[must_use]
pub struct List<Message> {
    entries: Vec<Entry<Message>>,
    width: f32,
    height: Option<f32>,
    typing: bool,
    lit: Option<Option<usize>>,
}

/// The open list of a menu of `entries`, `width` wide, for a window that opens, places and closes it
/// and gives it the keys. The ticked item is its value: the list is scrolled to it when it opens
/// and whenever it changes.
#[doc(alias = "listbox")]
pub fn list<Message>(entries: Vec<Entry<Message>>, width: f32) -> List<Message> {
    List {
        entries,
        width,
        height: None,
        typing: false,
        lit: None,
    }
}

impl<Message> List<Message> {
    /// The box is exactly this tall ([`height_for`](super::height_for)) whatever the search finds; the
    /// rows that do not fit are scrolled. Without it the box is as tall as a menu of these entries.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// The search field takes the focus when the list opens: the letters go to it, ↑ ↓, Enter and Esc
    /// still to the window.
    pub fn typing(mut self, typing: bool) -> Self {
        self.typing = typing;
        self
    }

    /// The row that is lit and that the list goes to, counted after the search, in place of the
    /// ticked one: keys walk a list whose ticks stand, or that has none.
    pub(crate) fn lit(mut self, row: Option<usize>) -> Self {
        self.lit = Some(row);
        self
    }
}

impl<'a, Message: Clone + 'a> From<List<Message>> for Element<'a, Message> {
    fn from(list: List<Message>) -> Self {
        let headed = matches!(list.entries.first(), Some(Entry::Search(_)));
        let rows = entry::rows_h(&list.entries);
        let view = match list.height {
            Some(height) => (height - entry::list_chrome(headed)).max(0.0),
            None => rows.min(entry::long_view_h()),
        };
        Element::new(Driven {
            at: (list.lit).unwrap_or_else(|| entry::checked_of(&list.entries)),
            long: rows > view,
            view,
            headed,
            typing: list.typing && headed,
            content: entry::driven(list.entries, list.width, view),
        })
    }
}

/// The box of the list and what it follows.
struct Driven<'a, Message> {
    content: Element<'a, Message>,
    /// The ticked row, or the one the part lights.
    at: Option<usize>,
    /// The rows lie in a scroll.
    long: bool,
    view: f32,
    headed: bool,
    typing: bool,
}

#[derive(Debug)]
struct State {
    at: Option<usize>,
    /// The value has changed since the last layout: the list goes to it.
    moved: bool,
    /// The mouse is in the list and leads the highlight.
    led: bool,
    /// The search is still to be given the focus.
    asks: bool,
}

impl<Message> Driven<'_, Message> {
    fn mark(&self, tree: &mut Tree) {
        let state = tree.state.downcast_ref::<State>();
        let at = state.at.filter(|_| !state.led);
        mark(&mut tree.children[0], at, self.long, self.headed);
    }
}

/// A key that walks, takes or closes the list.
fn windows_key(event: &Event) -> bool {
    use iced::keyboard::{Event as Keys, Key, key::Named};
    matches!(
        event,
        Event::Keyboard(Keys::KeyPressed {
            key: Key::Named(Named::Escape | Named::Enter | Named::ArrowUp | Named::ArrowDown),
            ..
        })
    )
}

impl<Message> Widget<Message, iced::Theme, iced::Renderer> for Driven<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            at: self.at,
            moved: true,
            led: false,
            asks: self.typing,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
        let state = tree.state.downcast_mut::<State>();
        if state.at != self.at {
            state.at = self.at;
            state.moved = true;
            // The keys have stepped: the highlight is theirs until the mouse moves again.
            state.led = false;
        }
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let mut node = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let moved = std::mem::take(&mut tree.state.downcast_mut::<State>().moved);
        if moved
            && self.long
            && scroll_to_row(
                &mut self.content,
                &mut tree.children[0],
                self.at.unwrap_or(0),
                self.view,
                self.headed,
                Layout::new(&node),
                renderer,
            )
        {
            node = self
                .content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, limits);
        }
        self.mark(tree);
        node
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
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if std::mem::take(&mut tree.state.downcast_mut::<State>().asks) {
            let mut focus =
                widget::operation::focusable::focus(iced::widget::Id::new(entry::MENU_SEARCH));
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                &mut focus,
            );
            shell.request_redraw();
        }
        if matches!(
            event,
            Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft)
        ) {
            let led = cursor.is_over(layout.bounds());
            let state = tree.state.downcast_mut::<State>();
            if state.led != led {
                state.led = led;
                self.mark(tree);
                shell.request_redraw();
            }
        }
        // The search has the letters, but the keys of the list are the window's: a focused field
        // would take the first Esc for itself, and the list would stay.
        if windows_key(event) {
            return;
        }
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
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
