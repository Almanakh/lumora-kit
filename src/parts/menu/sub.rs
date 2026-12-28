//! A submenu: a row with an arrow `›` and its own list at the right of it. It opens on the mouse
//! (moving onto the row, a press, the key →) and closes with ←, Esc, the mouse going to another row,
//! and a press outside. A press on an item of the submenu closes it and the whole menu. Whether it
//! is open the widget remembers itself, in the tree.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Operation, Tree, Widget};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::keyboard::{self, key::Named};
use iced::{Element, Event, Length, Point, Rectangle, Size, Vector, mouse};

use super::entry::{BOX_PAD, Kind, step_of};
use super::row::RowState;
use super::widget::{mark, row_at};

/// The submenu: the head row, what the keys do in the list, and the list.
pub(super) struct Submenu<'a, Message> {
    row: Element<'a, Message>,
    kinds: Vec<Kind<Message>>,
    menu: Element<'a, Message>,
}

impl<'a, Message> Submenu<'a, Message> {
    pub(super) fn new(
        row: Element<'a, Message>,
        kinds: Vec<Kind<Message>>,
        menu: Element<'a, Message>,
    ) -> Self {
        Self { row, kinds, menu }
    }
}

/// The mouse goes from the row to the submenu: its point is in the «triangle of intent» from the
/// last point on the row to the two near corners of the submenu. Between the row and the submenu
/// lies the padding of the box of the menu above, and going along the diagonal the mouse passes
/// over the next rows; without the triangle the submenu closed before the mouse got to it.
fn heads_for_menu(state: &SubState, at: Point) -> bool {
    let (Some(anchor), Some(menu), true) = (state.anchor, state.menu, state.open) else {
        return false;
    };
    // The edge of the submenu near the row: the left one if it is at the right of the row.
    let near = if anchor.x <= menu.x {
        menu.x
    } else {
        menu.x + menu.width
    };
    let top = Point::new(near, menu.y);
    let bottom = Point::new(near, menu.y + menu.height);
    in_triangle(at, anchor, top, bottom)
}

/// The point `p` is in the triangle `a`, `b`, `c` (or on its side).
pub(super) fn in_triangle(p: Point, a: Point, b: Point, c: Point) -> bool {
    let side = |p: Point, q: Point, r: Point| (p.x - r.x) * (q.y - r.y) - (q.x - r.x) * (p.y - r.y);
    let (d1, d2, d3) = (side(p, a, b), side(p, b, c), side(p, c, a));
    let negative = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let positive = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(negative && positive)
}

/// The submenu is open; where it is on the screen, so the mouse that went from the row into the
/// submenu does not close it. The keys: `selected` is the row chosen in the menu above, `choice`
/// the item chosen in the submenu itself, `picked` an item given by Enter (the menu above closes).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct SubState {
    pub(super) open: bool,
    menu: Option<Rectangle>,
    /// Where the mouse was while it was over the row: the triangle of intent goes from this point.
    anchor: Option<Point>,
    pub(super) selected: bool,
    pub(super) choice: Option<usize>,
    pub(super) picked: bool,
}

impl SubState {
    /// It closes, at once.
    pub(super) fn shut(&mut self) {
        self.open = false;
        self.menu = None;
        self.anchor = None;
    }
}

/// The head row is lit while its submenu is open or the keys are on it.
fn light_head(tree: &mut Tree) {
    let lit = {
        let state = tree.state.downcast_ref::<SubState>();
        state.open || state.selected
    };
    if let Some(head) = tree.children.first_mut()
        && head.tag == widget::tree::Tag::of::<RowState>()
    {
        head.state.downcast_mut::<RowState>().chosen = lit;
    }
}

impl<Message> Submenu<'_, Message> {
    fn set_open(state: &mut SubState, open: bool, shell: &mut Shell<'_, Message>) {
        if state.open != open {
            state.open = open;
            if !open {
                state.menu = None;
                state.anchor = None;
            }
            shell.invalidate_layout();
            shell.request_redraw();
        }
    }
}

impl<Message: Clone> Widget<Message, iced::Theme, iced::Renderer> for Submenu<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.row), Tree::new(&self.menu)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.row.as_widget(), self.menu.as_widget()]);
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(SubState::default())
    }

    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<SubState>()
    }

    fn size(&self) -> Size<Length> {
        self.row.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.row
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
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
        light_head(tree);
        self.row.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        let state = tree.state.downcast_mut::<SubState>();
        let bounds = layout.bounds();
        // No cursor: the mouse is over the open submenu (iced hands the event so to what lies under
        // a nested window): change nothing.
        let Some(at) = cursor.position() else {
            return;
        };
        let over = bounds.contains(at);
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let in_menu = state.menu.is_some_and(|menu| menu.contains(at));
                if over {
                    state.anchor = Some(at);
                    Self::set_open(state, true, shell);
                } else if !in_menu && !heads_for_menu(state, at) {
                    Self::set_open(state, false, shell);
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if over => {
                Self::set_open(state, true, shell);
                shell.capture_event();
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(Named::ArrowRight),
                ..
            }) if over => {
                Self::set_open(state, true, shell);
                shell.capture_event();
            }
            _ => {}
        }
        light_head(tree);
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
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
        self.row.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.row
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        _renderer: &iced::Renderer,
        _viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        light_head(tree);
        let [_, menu_tree] = &mut tree.children[..] else {
            return None;
        };
        let state = tree.state.downcast_mut::<SubState>();
        if !state.open {
            return None;
        }
        let row = layout.bounds() + translation;
        Some(overlay::Element::new(Box::new(SubOverlay {
            row,
            kinds: &self.kinds,
            menu: &mut self.menu,
            tree: menu_tree,
            state,
        })))
    }
}

/// The submenu as an element.
impl<'a, Message: Clone + 'a> From<Submenu<'a, Message>> for Element<'a, Message> {
    fn from(menu: Submenu<'a, Message>) -> Self {
        Element::new(menu)
    }
}

/// An open submenu over the window: at the right of the row, its top level with the row's (less the
/// padding of the box); where there is no room at the right, at the left.
struct SubOverlay<'a, 'b, Message> {
    row: Rectangle,
    kinds: &'b [Kind<Message>],
    menu: &'b mut Element<'a, Message>,
    tree: &'b mut Tree,
    state: &'b mut SubState,
}

impl<Message: Clone> SubOverlay<'_, '_, Message> {
    fn close(&mut self, shell: &mut Shell<'_, Message>) {
        self.state.open = false;
        self.state.menu = None;
        self.state.choice = None;
        mark(self.tree, None, false, false);
        shell.invalidate_layout();
        shell.request_redraw();
    }

    fn choose(&mut self, choice: Option<usize>, shell: &mut Shell<'_, Message>) {
        self.state.choice = choice;
        mark(self.tree, choice, false, false);
        shell.request_redraw();
    }
}

impl<Message: Clone> overlay::Overlay<Message, iced::Theme, iced::Renderer>
    for SubOverlay<'_, '_, Message>
{
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        let node = self.menu.as_widget_mut().layout(
            self.tree,
            renderer,
            &layout::Limits::new(Size::ZERO, bounds),
        );
        let size = node.size();
        // The anchor is the top of the row: the submenu is at the right, and at the edge of the window
        // at the left; it hangs from the top of the row and near the bottom of the window is moved in.
        use crate::layer::{self, Align, Place, Side};
        let top = Rectangle::new(
            Point::new(self.row.x, self.row.y - BOX_PAD[0]),
            Size::new(self.row.width, 0.0),
        );
        let at = layer::place(
            top,
            size,
            bounds,
            Place::new(Side::Right, Align::Start, BOX_PAD[1]),
        );
        self.state.menu = Some(Rectangle::new(at, size));
        node.move_to(at)
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.menu.as_widget().draw(
            self.tree,
            renderer,
            theme,
            style,
            layout,
            cursor,
            &layout.bounds(),
        );
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.menu
            .as_widget_mut()
            .operate(self.tree, layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let over = cursor.is_over(layout.bounds());
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(Named::Escape | Named::ArrowLeft),
                ..
            }) => {
                // Only the submenu closes: the menu stays.
                self.close(shell);
                shell.capture_event();
                return;
            }
            // A press outside: the submenu closes and the event goes on: the menu under it decides
            // for itself (a press outside it closes it too).
            Event::Mouse(mouse::Event::ButtonPressed(_)) if !over => {
                self.close(shell);
                return;
            }
            // Keys: ↑ ↓ go through the items of the submenu.
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(named @ (Named::ArrowDown | Named::ArrowUp)),
                ..
            }) => {
                let next = step_of(self.kinds, self.state.choice, *named == Named::ArrowDown);
                self.choose(next, shell);
                shell.capture_event();
                return;
            }
            // Enter gives the item; the event is not taken: the menu above sees the mark `picked`
            // and closes whole.
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(Named::Enter),
                ..
            }) => {
                if let Some(Kind::Item(Some(message))) =
                    self.state.choice.and_then(|i| self.kinds.get(i))
                {
                    shell.publish(message.clone());
                    self.close(shell);
                    self.state.picked = true;
                }
                return;
            }
            // The mouse leads the choice.
            Event::Mouse(mouse::Event::CursorMoved { position }) if over => {
                let row = row_at(layout, *position, false)
                    .filter(|&i| self.kinds.get(i).is_some_and(Kind::selectable));
                if row != self.state.choice {
                    self.choose(row, shell);
                }
            }
            _ => {}
        }
        let bounds = layout.bounds();
        // Releasing over the submenu is a choice. The button of an item would take the event, and the
        // menu under the submenu would not see it: the item works on its own shell, its message is
        // passed on, and the event stays not taken — the menu gets it without a cursor and closes too.
        if let Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) = event
            && over
        {
            let mut picked = Vec::new();
            let mut own = Shell::new(&mut picked);
            self.menu.as_widget_mut().update(
                self.tree, event, layout, cursor, renderer, clipboard, &mut own, &bounds,
            );
            for message in picked {
                shell.publish(message);
            }
            self.close(shell);
            return;
        }
        self.menu.as_widget_mut().update(
            self.tree, event, layout, cursor, renderer, clipboard, shell, &bounds,
        );
        if over {
            crate::layer::shade(event, shell);
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        // Over the box it is never «nothing»: so iced counts the mouse as over the submenu and does
        // not hand it to the rows of the menu under it.
        if cursor.is_over(layout.bounds()) {
            match self.menu.as_widget().mouse_interaction(
                self.tree,
                layout,
                cursor,
                &layout.bounds(),
                renderer,
            ) {
                mouse::Interaction::None => mouse::Interaction::Idle,
                interaction => interaction,
            }
        } else {
            mouse::Interaction::None
        }
    }
}
