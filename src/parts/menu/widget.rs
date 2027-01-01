//! The widget that holds a menu: the content that opens it (a press with the right button for a
//! context menu, with the left one for a dropdown that grows from the content) and the open menu
//! over the window, with the keys that go through it.
//!
//! Whether the menu is open the widget remembers itself (in the tree of iced), not the window: to
//! open a menu is not an action, so there is no message. A press on an item, a press outside and Esc
//! close it. The content gets the press first: if it takes it (an action of its own on that button),
//! the menu does not open.

use std::cell::Cell;

use crate::layer::{self, Align};

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{self, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::keyboard::{self, key::Named};
use iced::widget::space;
use iced::{Element, Event, Length, Point, Rectangle, Size, Vector, mouse};

use super::entry::{Kind, LIST_SCROLL, centered_offset, first_of, is_long, long_view_h, step_of};
use super::row::{ROW_HOVER, RowState};
use super::sub::SubState;
use crate::chosen;
use crate::focus::{self, Hears, Walk};
use crate::lazy_list;
use crate::meaning::{Meaning, Role};
use crate::standard;
use crate::theme;
use crate::unfold::{self, Plate};

/// The width of the ring around the target of an open context menu: a found list row's.
const TARGET_RING_W: f32 = 1.5;

thread_local! {
    /// The menu of a bar: a menu closed with ← or → asks its neighbour to open — this is its number.
    /// Not a field of the widget: the window builds the view again after every message, and the
    /// ask must live to the frame.
    static NEIGHBOUR: Cell<Option<usize>> = const { Cell::new(None) };
}

/// How long an ask to open a menu lives: if no menu of that name has appeared, it must not fire
/// later, when one appears by itself.
fn open_ask_life() -> std::time::Duration {
    crate::standard::duration(crate::standard::scale::DURATION_500).saturating_mul(10)
}

/// What a menu was asked by name to do: open as a dropdown, or as the menu of the right button at a
/// point of its area (`None` — the middle).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Opening {
    Dropdown,
    Context(Option<Point>),
}

/// An ask to open a menu by its name.
struct OpenAsk {
    id: widget::Id,
    opening: Opening,
    at: std::time::Instant,
}

thread_local! {
    /// An ask to open a menu by its name (a palette command opens the menu of a bar). Like
    /// `NEIGHBOUR`, not a field: it must live to the frame.
    static OPEN_ASK: std::cell::RefCell<Option<OpenAsk>> = const { std::cell::RefCell::new(None) };
    /// How many times every open menu was asked to close ([`close_menus`]): a menu closes when the
    /// number has grown since it was last seen closed.
    static CLOSE_ASKS: Cell<u64> = const { Cell::new(0) };
}

/// Ask the dropdown named `id` to open at the nearest frame, where a press on its header would
/// open it.
pub fn open_dropdown(id: impl Into<widget::Id>) {
    ask_open(id.into(), Opening::Dropdown);
}

/// Ask the menu of the right button named `id` to open at the nearest frame, where a right click
/// at `at` would open it: `at` in the coordinates of the menu's area, `None` — its middle. No row
/// is chosen, as after a click.
pub fn open_context(id: impl Into<widget::Id>, at: Option<Point>) {
    ask_open(id.into(), Opening::Context(at));
}

/// Ask every open menu of the kit to close at the nearest event, as with Esc: an unfinished edit
/// in it is dropped.
pub fn close_menus() {
    CLOSE_ASKS.set(CLOSE_ASKS.get() + 1);
}

fn ask_open(id: widget::Id, opening: Opening) {
    OPEN_ASK.with_borrow_mut(|ask| {
        *ask = Some(OpenAsk {
            id,
            opening,
            at: crate::motion::now(),
        });
    });
}

/// The ask for the menu `id` of this kind (dropdown or not), if there is one and it is alive; a
/// taken ask is gone.
fn take_open_ask(id: Option<&widget::Id>, dropdown: bool) -> Option<Opening> {
    OPEN_ASK.with_borrow_mut(|ask| {
        let asked = ask.as_ref()?;
        let id = id?;
        if asked.id != *id || (asked.opening == Opening::Dropdown) != dropdown {
            return None;
        }
        let alive = crate::motion::since(asked.at) < open_ask_life();
        let opening = asked.opening;
        *ask = None;
        alive.then_some(opening)
    })
}

/// Where a dropdown opened from a header at `bounds` stands: under the header, or lower by
/// [`ContextMenu::below`].
fn bottom(below: Option<f32>, bounds: Rectangle) -> f32 {
    bounds.y + bounds.height.max(below.unwrap_or(0.0))
}

/// The row under the point `at`, by the layout of the box of a menu: surface → box → column → rows;
/// with a search (`headed`) the box holds the search and then the column.
pub(super) fn row_at(layout: Layout<'_>, at: Point, headed: bool) -> Option<usize> {
    let content = layout.children().next()?.children().next()?;
    let column = if headed {
        content.children().nth(1)?
    } else {
        content
    };
    column.children().position(|row| row.bounds().contains(at))
}

/// The column of the rows in the tree of a menu. The box of a menu (a container) is transparent in the
/// tree: its children are the rows themselves. Only the place the menu lies in (`Place::Panel`) has a
/// node of its own, the root.
fn rows(tree: &mut Tree, long: bool, headed: bool) -> Option<&mut Tree> {
    let tree = tree.children.first_mut()?;
    // With a search the root holds the search, then the rows.
    let tree = if headed {
        tree.children.get_mut(1)?
    } else {
        tree
    };
    // A long list lies in a scroll: the root is the kit's bar, under it the `scrollable`, and only
    // under that the rows, of which the tree has the built ones (`lazy_list`).
    if long {
        tree.children.first_mut()?.children.first_mut()
    } else {
        Some(tree)
    }
}

/// The choice goes to the states of the rows: a row paints its own highlight.
pub(super) fn mark(tree: &mut Tree, selected: Option<usize>, long: bool, headed: bool) {
    let Some(tree) = rows(tree, long, headed) else {
        return;
    };
    let selected = selected.and_then(|at| lazy_list::place_of(tree, at));
    for (i, row) in tree.children.iter_mut().enumerate() {
        let on = selected == Some(i);
        if row.tag == widget::tree::Tag::of::<RowState>() {
            row.state.downcast_mut::<RowState>().chosen = on;
        } else if row.tag == widget::tree::Tag::of::<SubState>() {
            row.state.downcast_mut::<SubState>().selected = on;
        }
    }
}

/// The row `i` is a submenu: open it with its first item chosen.
fn open_sub<Message>(rows: Option<&mut Tree>, i: usize, inner: &[Kind<Message>]) {
    let Some(row) = rows.and_then(|rows| {
        let at = lazy_list::place_of(rows, i)?;
        rows.children.get_mut(at)
    }) else {
        return;
    };
    if row.tag != widget::tree::Tag::of::<SubState>() {
        return;
    }
    let first = first_of(inner);
    let state = row.state.downcast_mut::<SubState>();
    state.open = true;
    state.picked = false;
    state.choice = first;
    if let Some(menu) = row.children.get_mut(1) {
        mark(menu, first, false, false);
    }
}

/// Where a menu of the size `size` stands in the window `bounds` when it is opened under a header
/// whose bottom left corner is `at`, `span` wide and `lift` tall: by the rule of the layer at an
/// anchor. With no room below, the menu stands above the header. Across, it lines up with the
/// header's edge `align` (the start by default) and, when that would cross the window's edge, with
/// the other edge — away from the edge, as a popover does. A context menu (a point, no header) or
/// one that is tight is moved inside by the margin `layer::EDGE`. A window smaller than the menu
/// with its margins: the menu is at the top left, not beyond the edge.
fn menu_point(at: Point, lift: f32, span: f32, size: Size, bounds: Size, align: Align) -> Point {
    use crate::layer::{self, Place, Side};
    let header = Rectangle::new(Point::new(at.x, at.y - lift), Size::new(span, lift));
    layer::place(header, size, bounds, Place::new(Side::Below, align, 0.0))
}

#[cfg(test)]
thread_local! {
    /// How many boxes of menus were built on this thread (tests of [`Lazy`]).
    pub(super) static BUILT: Cell<usize> = const { Cell::new(0) };
}

/// What a menu is made of when it opens: its entries and its exact width, if it has one.
type Make<'a, Message> = Box<dyn FnOnce() -> (Vec<super::Entry<Message>>, Option<f32>) + 'a>;

/// The box of a menu, built only when it opens: a closed menu keeps the way to its entries, so a
/// window with many menus pays nothing for them in a frame.
struct Lazy<'a, Message> {
    make: Option<Make<'a, Message>>,
    /// The edge of the header the menu grows from: its corner there is square. None is a context menu.
    from: Option<Align>,
    /// The menu is a list of one choice ([`ContextMenu::one_choice`]).
    one_choice: bool,
    built: Option<Opened<'a, Message>>,
}

/// An open menu: its box, and what the keys need to know of its entries.
struct Opened<'a, Message> {
    menu: Element<'a, Message>,
    /// What the keys can do with each row of the menu.
    kinds: Vec<Kind<Message>>,
    /// The row of the current value (the tick): a long list opens at it. Only a list of one choice
    /// has it ([`ContextMenu::one_choice`]): in a menu of switches the tick is not a value, and such a
    /// menu opens at the top, the keys start at the first item.
    current: Option<usize>,
    /// The only item with a tick at any length of the menu: from the keys the menu opens at it, and
    /// ↑ ↓ go from the value, not from the start.
    checked: Option<usize>,
    /// The menu has a search above its rows ([`super::Entry::search`]), and what empties it when
    /// the menu closes.
    search: Option<Option<Message>>,
    /// There is nothing to read in the menu: it does not open.
    nothing: bool,
}

impl<Message> Opened<'_, Message> {
    /// Light the row `selected` in the tree of the menu.
    fn mark(&self, tree: &mut Tree, selected: Option<usize>) {
        mark(tree, selected, is_long(&self.kinds), self.search.is_some());
    }
}

impl<'a, Message: Clone + 'a> Lazy<'a, Message> {
    /// The menu, built now if it is not yet.
    fn get(&mut self) -> &mut Opened<'a, Message> {
        let (make, from, one_choice) = (&mut self.make, self.from, self.one_choice);
        self.built.get_or_insert_with(|| {
            #[cfg(test)]
            BUILT.with(|built| built.set(built.get() + 1));
            let (entries, fixed) = make
                .take()
                .map_or_else(|| (Vec::new(), None), |make| make());
            Opened {
                kinds: super::entry::kinds_of(&entries),
                current: super::entry::current_of(&entries).filter(|_| one_choice),
                checked: super::entry::checked_of(&entries),
                search: super::entry::search_of(&entries),
                nothing: super::entry::nothing_in(&entries),
                menu: super::entry::list(entries, from, fixed),
            }
        })
    }

    /// The menu is built and `tree` is its tree: the first call in a frame builds the box and brings
    /// the tree kept from the last frame (or an empty one) up to it.
    fn ready(&mut self, tree: &mut Tree) -> &mut Opened<'a, Message> {
        let fresh = self.built.is_none();
        let opened = self.get();
        if fresh {
            tree.diff(opened.menu.as_widget());
        }
        opened
    }
}

/// The content that opens a menu, and the menu.
pub struct ContextMenu<'a, Message> {
    content: Element<'a, Message>,
    menu: Lazy<'a, Message>,
    id: Option<widget::Id>,
    /// A dropdown: the left button opens it, the menu is under the content.
    dropdown: bool,
    bar: Option<(usize, usize)>,
    /// The content has a tip under the mouse ([`ContextMenu::tip`]).
    tipped: bool,
    /// Which edge of the content the dropdown's menu lines up with first ([`ContextMenu::align`]).
    align: Align,
    /// A context menu opens no higher than this from the top of the content ([`ContextMenu::below`]).
    below: Option<f32>,
    /// The dropdown takes the focus of the keys ([`ContextMenu::focusable`]).
    focusable: bool,
    /// The field is in the focus from the first frame ([`ContextMenu::focused_now`]).
    focused_now: bool,
    /// What the part that owns this menu tells about itself ([`ContextMenu::meaning`]).
    meaning: Option<Meaning>,
    /// While open, the content keeps a ring of the selection colour ([`ContextMenu::marks_target`]).
    marks_target: bool,
    /// What to say when the menu opens ([`ContextMenu::on_open`]).
    on_open: Option<Message>,
}

impl<'a, Message: Clone + 'a> ContextMenu<'a, Message> {
    /// A menu over `content`: a dropdown or a context menu. `make` gives its entries and its width
    /// (none is the width of its content) when it opens.
    pub(super) fn of(
        content: impl Into<Element<'a, Message>>,
        dropdown: bool,
        make: impl FnOnce() -> (Vec<super::Entry<Message>>, Option<f32>) + 'a,
    ) -> Self {
        Self {
            content: content.into(),
            menu: Lazy {
                make: Some(Box::new(make)),
                from: dropdown.then_some(Align::Start),
                one_choice: false,
                built: None,
            },
            id: None,
            dropdown,
            bar: None,
            tipped: false,
            align: Align::Start,
            below: None,
            focusable: false,
            focused_now: false,
            meaning: None,
            marks_target: false,
            on_open: None,
        }
    }

    /// Whether the menu has anything to open with; one that `waits` may be given it by the next view.
    fn opens(&mut self, tree: &mut Tree, waits: bool) -> bool {
        waits || !self.menu.ready(tree).nothing
    }
}

impl<'a, Message: 'a> ContextMenu<'a, Message> {
    /// A context menu stands no higher than `offset` points from the top of the content (the menu of
    /// a mark is under the strip of marks, not over its label). A dropdown opens no higher than that
    /// either: the menu of a button in a bar stands under the bar, not over its lower part.
    #[must_use]
    pub fn below(mut self, offset: f32) -> Self {
        self.below = Some(offset);
        self
    }

    /// While the context menu is open, its content keeps a ring of the selection colour — the
    /// ring of a found list row — so a person sees what the menu is about once the mouse has left
    /// it for the menu and the menu covers its words (a row, a name; not a whole canvas).
    #[must_use]
    pub fn marks_target(mut self) -> Self {
        self.marks_target = true;
        self
    }

    /// What to say when the menu opens, by the mouse, a key or its name: the window reads what the
    /// menu is to show then, not with every view. Nothing came in answer, and the menu closes.
    #[must_use]
    pub fn on_open(mut self, message: Message) -> Self {
        self.on_open = Some(message);
        self
    }

    /// The name tests find the content with a menu by.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The tips inside the content are silent while the menu is open: as with [`Self::tip`], but the
    /// menu has no tip of its own.
    #[must_use]
    pub fn hush_tips(mut self) -> Self {
        self.tipped = true;
        self
    }

    /// The name the inspector and tests find the button of the menu by: a menu button with an icon
    /// has no words of its own, and its tip is drawn, not a string.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        let content = std::mem::replace(&mut self.content, space().into());
        self.content = crate::meaning::meant(content, Meaning::new(Role::Button, name));
        self
    }

    /// What the inspector and tests are told about the whole dropdown, for a part that is one (a
    /// select): whether it is expanded is added from the state of the menu.
    pub(crate) fn meaning(mut self, meaning: Meaning) -> Self {
        self.meaning = Some(meaning);
        self
    }

    /// A tip under the content while the mouse is on it: seen while the menu is closed. The menu
    /// opens, it goes out; the menu closes, it comes again only on a new move of the mouse, not at
    /// once under a mouse that still stands on the button.
    #[must_use]
    pub fn tip(mut self, tip: impl Into<Element<'a, Message>>) -> Self {
        let content = std::mem::replace(&mut self.content, space().into());
        self.content = crate::tip::tip(content, tip, crate::tip::Side::Below);
        self.tipped = true;
        self
    }

    /// A list of one choice: the tick is its value, a long list opens at it, ↑ ↓ step from it. A menu
    /// of switches is not that: the tick there is not a value.
    #[must_use]
    pub fn one_choice(mut self) -> Self {
        self.menu.one_choice = true;
        self
    }

    /// Which edge of the content the dropdown's menu lines up with: `Start` (the default) — the left
    /// edges, `End` — the right ones, `Centre`. Whichever is asked, a menu that would cross the
    /// window's edge lines up with the other edge instead, as a popover does (`align` and flip).
    #[must_use]
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self.menu.from = self.dropdown.then_some(align);
        self
    }

    /// A dropdown at the right edge of a panel: its menu lines up with the right edge
    /// ([`align`](Self::align)`(Align::End)`), over the panel, not onto the next one.
    #[must_use]
    pub fn open_left(self) -> Self {
        self.align(Align::End)
    }

    /// The dropdown takes the focus of the keys, also from an application that moves it itself, without
    /// [`focus::keyboard`](crate::focus::keyboard): Enter or ↓ opens the menu at the current value, then
    /// the keys of the menu go (↑ ↓ past what cannot be used, Enter takes, Esc closes, the focus
    /// stays on the field). Esc on a closed field and a press outside take the focus away. The ring
    /// of the focus is the one of the kit's keys (`chosen`).
    #[must_use]
    pub fn focusable(mut self) -> Self {
        self.focusable = self.dropdown;
        self
    }

    /// The field of a focusable dropdown is in the focus now, with no key: a sheet of the catalog.
    #[must_use]
    pub(crate) fn focused_now(mut self) -> Self {
        self.focused_now = true;
        self
    }

    /// The menu `index` of `count` in a bar of menus: ← and → go to the next one.
    #[must_use]
    pub fn in_bar(mut self, index: usize, count: usize) -> Self {
        self.bar = Some((index, count));
        self
    }
}

/// The menu is open: where it was pressed, in the coordinates of the content; `selected` is the item
/// chosen with the keys.
#[derive(Debug, Clone, Default)]
struct State {
    open: Option<Point>,
    /// How the rows come when the menu opens.
    plate: Plate,
    /// The height of the header the menu grows from: above it the menu stands when there is no room
    /// below. For the menu of the right button it is 0.
    lift: f32,
    /// The width of the header the menu grows from: the content of a dropdown; 0 for the menu of the
    /// right button, which grows from a point.
    span: f32,
    selected: Option<usize>,
    /// The tip is silent: the menu is open or was, and the mouse has not left the content since.
    quiet: bool,
    /// The menu has just opened: the first layout puts the scroll of a long list at the current value.
    fresh: bool,
    /// The focus of the keys is on the field of the dropdown.
    focused: bool,
    /// The asks to close every menu seen while this one was closed ([`close_menus`]).
    closes_seen: u64,
    /// The search field of the open menu has been given the focus.
    searching: bool,
    /// The menu has opened and has not said so yet ([`ContextMenu::on_open`]).
    untold: bool,
    /// The menu has been open for a frame with nothing in it.
    waited: bool,
}

impl State {
    /// The menu opens at `at`; under the mouse its rows come in turn, by a key or a command they are
    /// there at once.
    fn open_at(&mut self, at: Point, by_mouse: bool) {
        self.open = Some(at);
        self.untold = true;
        self.waited = false;
        self.plate.snap(!by_mouse);
        self.plate.come();
    }

    /// The menu is closed, and keeps nothing of how it was.
    fn shut(&mut self) {
        self.open = None;
        self.selected = None;
        self.searching = false;
        self.plate.snap(false);
    }
}

impl widget::operation::Focusable for State {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

impl<'a, Message: Clone + 'a> Widget<Message, iced::Theme, iced::Renderer>
    for ContextMenu<'a, Message>
{
    fn children(&self) -> Vec<Tree> {
        // The box of the menu has no tree until it opens (`Lazy`).
        vec![Tree::new(&self.content), Tree::empty()]
    }

    fn diff(&self, tree: &mut Tree) {
        if tree.children.len() != 2 {
            tree.children = vec![Tree::new(&self.content), Tree::empty()];
        }
        tree.children[0].diff(self.content.as_widget());
        // An open menu keeps the tree of its box (its scroll, the chosen row): the box is built and
        // diffed against it when it is first wanted (`Lazy::ready`). A closed one lets it go.
        if tree.state.downcast_ref::<State>().open.is_none() {
            tree.children[1] = Tree::empty();
        }
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(State {
            focused: self.focusable && self.focused_now,
            ..State::default()
        })
    }

    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<State>()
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
        let below = self.below;
        let state = tree.state.downcast_mut::<State>();
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_)) | Event::Keyboard(_)
        ) {
            unfold::touched();
        }
        if state.open.is_none() && !cursor.is_over(layout.bounds()) {
            state.quiet = false;
        }
        // Open with nothing in it: not on the screen ([`Widget::overlay`]). Its first frame says that it
        // has opened; by the second the window has answered with a new view, or no rows come at all.
        if state.open.is_some()
            && let Event::Window(iced::window::Event::RedrawRequested(_)) = event
            && self.menu.ready(&mut tree.children[1]).nothing
        {
            if state.waited {
                state.shut();
            } else {
                state.waited = true;
                tell_open(state, self.on_open.as_ref(), shell);
                shell.request_redraw();
            }
        }
        // The focus of the keys on a closed field: Enter or ↓ opens the menu at the current value, as
        // an ask by name does ([`open_dropdown`]); Esc and a press outside take the focus away. Space
        // is not taken: the program may use it. An open menu takes the keys itself.
        if state.focused && state.open.is_none() {
            match event {
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(named),
                    modifiers,
                    ..
                }) if !modifiers.control() && !modifiers.alt() && !modifiers.logo() => {
                    match named {
                        Named::Enter | Named::ArrowDown
                            if self.opens(&mut tree.children[1], self.on_open.is_some()) =>
                        {
                            let bounds = layout.bounds();
                            let bottom = bottom(below, bounds);
                            state.open_at(Point::new(bounds.x, bottom), false);
                            state.lift = bounds.height;
                            state.span = bounds.width;
                            let opened = self.menu.ready(&mut tree.children[1]);
                            state.selected = opened
                                .checked
                                .or(opened.current)
                                .or_else(|| first_of(&opened.kinds));
                            state.fresh = true;
                            state.quiet = true;
                            opened.mark(&mut tree.children[1], state.selected);
                            tell_open(state, self.on_open.as_ref(), shell);
                            shell.capture_event();
                            shell.invalidate_layout();
                            shell.request_redraw();
                            return;
                        }
                        Named::Escape => {
                            state.focused = false;
                            shell.capture_event();
                            shell.request_redraw();
                            return;
                        }
                        _ => {}
                    }
                }
                Event::Mouse(mouse::Event::ButtonPressed(_))
                    if !cursor.is_over(layout.bounds()) =>
                {
                    state.focused = false;
                    shell.request_redraw();
                }
                _ => {}
            }
        }
        // While the tip is silent the content does not see the mouse in `update`, as the tip of iced
        // is silent. The look under the mouse is drawn by `draw`: it sees.
        let quiet = self.tipped && (state.quiet || state.open.is_some());
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            if quiet {
                mouse::Cursor::Unavailable
            } else {
                cursor
            },
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if shell.is_event_captured() {
            return;
        }
        let button = if self.dropdown {
            mouse::Button::Left
        } else {
            mouse::Button::Right
        };
        // The press is a message already, of the content or of the menu: what is to be in the menu may come
        // with the view that answers it.
        let waits = self.on_open.is_some() || !shell.is_empty();
        if let Event::Mouse(mouse::Event::ButtonPressed(pressed)) = event
            && *pressed == button
            && let Some(at) = cursor.position_over(layout.bounds())
            // With nothing to open the press goes on, as if there were no menu here.
            && self.opens(&mut tree.children[1], waits)
        {
            let bounds = layout.bounds();
            let at = if self.dropdown {
                Point::new(bounds.x, bottom(below, bounds))
            } else if let Some(below) = self.below {
                Point::new(at.x, at.y.max(bounds.y + below))
            } else {
                at
            };
            let state = tree.state.downcast_mut::<State>();
            state.open_at(at, true);
            state.lift = if self.dropdown { bounds.height } else { 0.0 };
            state.span = if self.dropdown { bounds.width } else { 0.0 };
            state.fresh = true;
            if self.tipped {
                // A tip that is seen goes out with the opening of the menu.
                state.quiet = true;
                self.content.as_widget_mut().update(
                    &mut tree.children[0],
                    event,
                    layout,
                    mouse::Cursor::Unavailable,
                    renderer,
                    clipboard,
                    shell,
                    viewport,
                );
            }
            tell_open(
                tree.state.downcast_mut::<State>(),
                self.on_open.as_ref(),
                shell,
            );
            shell.capture_event();
            shell.invalidate_layout();
            shell.request_redraw();
        }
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
        // An open dropdown grows from its header: under it is a tab in the colour of the panel,
        // rounded at the top.
        if self.dropdown && tree.state.downcast_ref::<State>().open.is_some() {
            use iced::advanced::Renderer as _;
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    border: iced::Border {
                        radius: iced::border::Radius {
                            top_left: standard::BUTTON.live_r(),
                            top_right: standard::BUTTON.live_r(),
                            bottom_right: 0.0,
                            bottom_left: 0.0,
                        },
                        ..iced::Border::default()
                    },
                    ..renderer::Quad::default()
                },
                theme::panel(),
            );
        }
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        // While a context menu that marks its target is open, what it is about keeps a ring of the
        // selection colour — the ring of a list row that was just found: the mouse is in the menu,
        // the target's own hover is gone, and the menu may cover its words.
        let state = tree.state.downcast_ref::<State>();
        if self.marks_target && !self.dropdown && state.open.is_some() {
            use iced::advanced::Renderer as _;
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    border: iced::Border {
                        radius: standard::LIST_ROW.live_r().into(),
                        width: TARGET_RING_W,
                        color: chosen::chosen().line,
                    },
                    ..renderer::Quad::default()
                },
                iced::Color::TRANSPARENT,
            );
        }
        // The ring of the focus is usually a layer over the window (`overlay`); a field that is not
        // seen whole (the edge of a scroll) gets it here, under the clip.
        if state.focused && state.open.is_none() && !chosen::fully_inside(layout.bounds(), viewport)
        {
            chosen::paint_focus_ring(renderer, layout.bounds(), standard::BUTTON.live_r());
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        if let Some(meaning) = &self.meaning {
            let open = tree.state.downcast_ref::<State>().open.is_some();
            meaning
                .clone()
                .expanded(open)
                .tell(layout.bounds(), operation);
        }
        let state = tree.state.downcast_mut::<State>();
        let (id, content) = (self.id.as_ref(), &mut tree.children[0]);
        let mut inside = |operation: &mut dyn widget::Operation| {
            operation.container(id, layout.bounds());
            operation.traverse(&mut |operation| {
                (self.content.as_widget_mut()).operate(content, layout, renderer, operation);
            });
        };
        if self.focusable {
            operation.focusable(id, layout.bounds(), state);
            inside(operation);
        } else if self.dropdown {
            // Only the keyboard of the whole window comes to it, and once: what is in its field is no
            // stop beside it. The field of a menu under the right button has a press of its own.
            focus::tell(&mut state.focused, layout.bounds(), operation);
            inside(&mut Walk(operation, Hears::Loud));
        } else {
            inside(operation);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        let below = self.below;
        let [content_tree, menu_tree] = &mut tree.children[..] else {
            return None;
        };
        let content = self.content.as_widget_mut().overlay(
            content_tree,
            layout,
            renderer,
            viewport,
            translation,
        );
        let state = tree.state.downcast_mut::<State>();
        // The neighbour closed with ← or →: open instead of it, the first item chosen.
        if let Some((index, _)) = &self.bar
            && NEIGHBOUR.get() == Some(*index)
        {
            NEIGHBOUR.set(None);
            let bounds = layout.bounds();
            state.open_at(Point::new(bounds.x, bottom(below, bounds)), false);
            state.lift = bounds.height;
            // The keys start at the current value: the menu opened at it, and ↑ ↓ go from it.
            let opened = self.menu.ready(menu_tree);
            state.selected = opened.current.or_else(|| first_of(&opened.kinds));
            state.fresh = true;
            opened.mark(menu_tree, state.selected);
        }
        // The menu was asked for by name (a palette command): under the header, the first item
        // chosen, as for a neighbour: Enter takes it at once.
        if state.open.is_none() {
            state.closes_seen = CLOSE_ASKS.get();
        }
        // The menu of the right button asked for by name: where a right click at the point would
        // open it, no row chosen.
        if !self.dropdown
            && state.open.is_none()
            && let Some(Opening::Context(at)) = take_open_ask(self.id.as_ref(), false)
        {
            let bounds = layout.bounds();
            let at = at.map_or(bounds.center(), |at| {
                Point::new(bounds.x + at.x, bounds.y + at.y)
            });
            let at = match self.below {
                Some(below) => Point::new(at.x, at.y.max(bounds.y + below)),
                None => at,
            };
            state.open_at(at, false);
            state.lift = 0.0;
            state.selected = None;
            state.fresh = true;
            state.closes_seen = CLOSE_ASKS.get();
        }
        if self.dropdown && state.open.is_none() && take_open_ask(self.id.as_ref(), true).is_some()
        {
            let bounds = layout.bounds();
            state.open_at(Point::new(bounds.x, bottom(below, bounds)), false);
            state.lift = bounds.height;
            state.span = bounds.width;
            let opened = self.menu.ready(menu_tree);
            state.selected = opened.current.or_else(|| first_of(&opened.kinds));
            state.fresh = true;
            opened.mark(menu_tree, state.selected);
        }
        let ring = if state.focused && state.open.is_none() {
            let bounds = layout.bounds();
            chosen::focus_ring_layer(
                Rectangle::new(bounds.position() + translation, bounds.size()),
                viewport,
                standard::BUTTON.live_r(),
            )
        } else {
            None
        };
        let open = (state.open).filter(|_| !self.menu.ready(menu_tree).nothing);
        let menu = open.map(|at| {
            let opened = self.menu.ready(menu_tree);
            overlay::Element::new(Box::new(Menu {
                // A scroll moves the content: the menu is where it is seen.
                at: at + translation,
                lift: state.lift,
                span: state.span,
                menu: &mut opened.menu,
                kinds: &opened.kinds,
                current: opened.current,
                bar: self.bar,
                align: if self.dropdown {
                    self.align
                } else {
                    Align::Start
                },
                tree: menu_tree,
                state,
                search: opened.search.as_ref(),
                on_open: self.on_open.as_ref(),
            }))
        });
        match (content, ring, menu) {
            (None, None, None) => None,
            (content, ring, menu) => Some(
                overlay::Group::with_children(
                    content.into_iter().chain(ring).chain(menu).collect(),
                )
                .overlay(),
            ),
        }
    }
}

impl<'a, Message: Clone + 'a> From<ContextMenu<'a, Message>> for Element<'a, Message> {
    fn from(menu: ContextMenu<'a, Message>) -> Self {
        Element::new(menu)
    }
}

/// An open menu over the window.
struct Menu<'a, 'b, Message> {
    at: Point,
    /// The height of the header under `at` (see `State::lift`).
    lift: f32,
    menu: &'b mut Element<'a, Message>,
    kinds: &'b [Kind<Message>],
    current: Option<usize>,
    bar: Option<(usize, usize)>,
    /// The width of the header under `at` (see `State::span`).
    span: f32,
    /// Which edge of the header the menu lines up with first.
    align: Align,
    tree: &'b mut Tree,
    state: &'b mut State,
    /// The menu has a search above its rows, and what empties it when the menu closes.
    search: Option<&'b Option<Message>>,
    /// What to say when the menu has opened by its name or from its neighbour.
    on_open: Option<&'b Message>,
}

/// The menu says that it has opened, once.
fn tell_open<Message: Clone>(
    state: &mut State,
    on_open: Option<&Message>,
    shell: &mut Shell<'_, Message>,
) {
    if std::mem::take(&mut state.untold)
        && let Some(message) = on_open
    {
        shell.publish(message.clone());
    }
}

/// The row `at` of a list in a scroll `view` tall goes to the middle of what is seen, at the start
/// and the end it is pressed to the edge. Whether the rows there are still to be built by a layout.
pub(super) fn scroll_to_row<Message>(
    menu: &mut Element<'_, Message>,
    tree: &mut Tree,
    at: usize,
    view: f32,
    headed: bool,
    layout: Layout<'_>,
    renderer: &iced::Renderer,
) -> bool {
    let Some(rows) = rows(tree, true, headed) else {
        return false;
    };
    let Some((top, whole)) = lazy_list::top_and_whole(rows, at) else {
        return false;
    };
    let offset = centered_offset(top, view, whole);
    let unbuilt = lazy_list::look_at(rows, (offset, offset + view));
    let mut scroll = iced::advanced::widget::operation::scrollable::scroll_to(
        iced::widget::Id::new(LIST_SCROLL),
        iced::widget::scrollable::AbsoluteOffset {
            x: None,
            y: Some(offset),
        },
    );
    menu.as_widget_mut()
        .operate(tree, layout, renderer, &mut scroll);
    unbuilt
}

impl<Message: Clone> Menu<'_, '_, Message> {
    /// The column of the rows in the tree.
    fn rows(&mut self) -> Option<&mut Tree> {
        rows(self.tree, is_long(self.kinds), self.search.is_some())
    }

    /// The submenus of the menu.
    fn subs(&mut self) -> impl Iterator<Item = &mut SubState> {
        self.rows()
            .into_iter()
            .flat_map(|rows| &mut rows.children)
            .filter(|row| row.tag == widget::tree::Tag::of::<SubState>())
            .map(|row| row.state.downcast_mut::<SubState>())
    }

    /// There is a row with a field: while it is typed in, the keys are the field's, and the choice of
    /// a row with the mouse and the arrows changes nothing — Enter must not take another row in place
    /// of «done».
    fn editing(&self) -> bool {
        self.kinds
            .iter()
            .any(|kind| matches!(kind, Kind::Edit { .. }))
    }

    /// Close the menu. An unfinished edit is accepted: a press outside or on another row.
    fn close(&mut self, shell: &mut Shell<'_, Message>) {
        self.finish(false, shell);
    }

    /// Esc: an unfinished edit is dropped, and the menu closes.
    fn escape(&mut self, shell: &mut Shell<'_, Message>) {
        self.finish(true, shell);
    }

    fn finish(&mut self, escaped: bool, shell: &mut Shell<'_, Message>) {
        let edit = self
            .kinds
            .iter()
            .find_map(|kind| match kind {
                Kind::Edit { accept, cancel } => Some(if escaped { cancel } else { accept }),
                _ => None,
            })
            .or_else(|| self.search.and_then(Option::as_ref));
        if let Some(message) = edit {
            shell.publish(message.clone());
        }
        self.state.shut();
        // A submenu closes with its menu: opened again, the menu has none.
        for sub in self.subs() {
            sub.shut();
        }
        shell.invalidate_layout();
        shell.request_redraw();
    }

    fn select(&mut self, selected: Option<usize>, shell: &mut Shell<'_, Message>) {
        self.state.selected = selected;
        mark(
            self.tree,
            selected,
            is_long(self.kinds),
            self.search.is_some(),
        );
        shell.request_redraw();
    }

    /// A long list: the row chosen with a key is put at the middle of the visible place.
    fn scroll_to_selected(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Some(at) = self.state.selected
            && self.scroll_to_row(at, layout, renderer)
        {
            shell.invalidate_layout();
        }
    }

    /// A long list: the row `at` goes to the middle of the visible place, at the start and the end it
    /// is pressed to the edge. Whether the rows there are still to be built by a layout.
    fn scroll_to_row(&mut self, at: usize, layout: Layout<'_>, renderer: &iced::Renderer) -> bool {
        if !is_long(self.kinds) {
            return false;
        }
        scroll_to_row(
            self.menu,
            self.tree,
            at,
            long_view_h(),
            self.search.is_some(),
            layout,
            renderer,
        )
    }

    /// The next menu of the bar (round): this one closes, the neighbour opens.
    fn neighbour(&mut self, forward: bool, shell: &mut Shell<'_, Message>) -> bool {
        let Some((index, count)) = self.bar else {
            return false;
        };
        let to = if forward {
            (index + 1) % count
        } else {
            (index + count - 1) % count
        };
        NEIGHBOUR.set(Some(to));
        self.close(shell);
        true
    }

    /// The keys of the menu: ↑ ↓ go through the items that can be used, Enter takes one, → opens a
    /// submenu or goes to the next menu, ← goes to the previous menu. `true` is a key taken.
    fn key(&mut self, named: Named, shell: &mut Shell<'_, Message>) -> bool {
        // With a field in the menu the keys are its (Enter is «done», ← → go along the text): the
        // menu takes neither the item under the mouse nor the next menu.
        if self.editing() {
            return false;
        }
        let chosen = self.state.selected;
        match named {
            Named::ArrowDown | Named::ArrowUp => {
                // Nothing chosen: the step is from the current value: the menu opened at it, and ↓ does
                // not take it back to the start of the list.
                let from = chosen.or(self.current);
                let next = step_of(self.kinds, from, named == Named::ArrowDown);
                self.select(next, shell);
                true
            }
            Named::Enter => {
                // A submenu has given its item with this Enter: the whole menu closes.
                let picked = self.subs().fold(false, |picked, sub| {
                    picked | std::mem::take(&mut sub.picked)
                });
                if picked {
                    self.close(shell);
                    return true;
                }
                // A list with a search: nothing chosen yet, Enter takes the first row found.
                let chosen = chosen
                    .filter(|&i| self.kinds.get(i).is_some_and(Kind::selectable))
                    .or_else(|| {
                        self.search
                            .is_some()
                            .then(|| self.kinds.iter().position(Kind::selectable))
                            .flatten()
                    });
                match chosen.and_then(|i| self.kinds.get(i).map(|kind| (i, kind))) {
                    Some((_, Kind::Item(Some(message)))) => {
                        shell.publish(message.clone());
                        self.close(shell);
                        true
                    }
                    Some((i, Kind::Sub(inner))) => {
                        open_sub(self.rows(), i, inner);
                        shell.invalidate_layout();
                        shell.request_redraw();
                        true
                    }
                    _ => false,
                }
            }
            Named::ArrowRight => match chosen.and_then(|i| self.kinds.get(i).map(|kind| (i, kind)))
            {
                Some((i, Kind::Sub(inner))) => {
                    open_sub(self.rows(), i, inner);
                    shell.invalidate_layout();
                    shell.request_redraw();
                    true
                }
                _ => self.neighbour(true, shell),
            },
            Named::ArrowLeft => self.neighbour(false, shell),
            _ => false,
        }
    }
}

impl<Message: Clone> overlay::Overlay<Message, iced::Theme, iced::Renderer>
    for Menu<'_, '_, Message>
{
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        let limits = layout::Limits::new(Size::ZERO, bounds);
        let mut node = self
            .menu
            .as_widget_mut()
            .layout(self.tree, renderer, &limits);
        // Just opened: a long list is at the current value (or at the one chosen with a key), else at
        // the start. Here, before the first frame, so the menu does not flash the top of the list.
        if std::mem::take(&mut self.state.fresh) {
            let at = self.state.selected.or(self.current).unwrap_or(0);
            if self.scroll_to_row(at, Layout::new(&node), renderer) {
                node = self
                    .menu
                    .as_widget_mut()
                    .layout(self.tree, renderer, &limits);
            }
        }
        // The rows a long list has just built do not know yet which one is chosen.
        if is_long(self.kinds) {
            mark(self.tree, self.state.selected, true, self.search.is_some());
        }
        let size = node.size();
        node.move_to(menu_point(
            self.at, self.lift, self.span, size, bounds, self.align,
        ))
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.state.plate.draw(theme::panel(), || {
            self.menu.as_widget().draw(
                self.tree,
                renderer,
                theme,
                style,
                layout,
                cursor,
                &layout.bounds(),
            );
        });
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation,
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
        if let Event::Window(iced::window::Event::RedrawRequested(_)) = event
            && self.state.plate.tick()
        {
            shell.request_redraw();
        }
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::ButtonReleased(_))
                | Event::Keyboard(_)
        ) {
            unfold::touched();
        }
        tell_open(self.state, self.on_open, shell);
        // Every menu was asked to close (`close_menus`): as with Esc.
        if CLOSE_ASKS.get() > self.state.closes_seen {
            self.escape(shell);
            return;
        }
        // A menu with a search: its field takes the focus once the menu is open, so typing goes there.
        if !self.state.searching && self.search.is_some() {
            self.state.searching = true;
            let mut focus = iced::advanced::widget::operation::focusable::focus(
                iced::widget::Id::new(super::entry::MENU_SEARCH),
            );
            self.menu
                .as_widget_mut()
                .operate(self.tree, layout, renderer, &mut focus);
            shell.request_redraw();
        }
        let over = cursor.is_over(layout.bounds());
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(Named::Escape),
                ..
            }) => {
                self.escape(shell);
                shell.capture_event();
                return;
            }
            // A press outside the menu only closes it.
            Event::Mouse(mouse::Event::ButtonPressed(_)) if !over => {
                self.close(shell);
                shell.capture_event();
                return;
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(named),
                ..
            }) if !self.kinds.is_empty() => {
                if self.key(*named, shell) {
                    if matches!(named, Named::ArrowDown | Named::ArrowUp) {
                        self.scroll_to_selected(layout, renderer, shell);
                    }
                    shell.capture_event();
                    return;
                }
            }
            // A long list: the row under the mouse is named by the row itself (below).
            Event::Mouse(mouse::Event::CursorMoved { .. }) if over && is_long(self.kinds) => {
                ROW_HOVER.set(None);
            }
            // The mouse leads the choice: there is one highlight.
            Event::Mouse(mouse::Event::CursorMoved { position })
                if over && !self.kinds.is_empty() =>
            {
                let row = row_at(layout, *position, self.search.is_some())
                    .filter(|&i| self.kinds.get(i).is_some_and(Kind::selectable));
                if row != self.state.selected && !self.editing() {
                    self.select(row, shell);
                }
            }
            _ => {}
        }
        let bounds = layout.bounds();
        let quiet = shell.is_empty();
        super::held::spoke();
        self.menu.as_widget_mut().update(
            self.tree, event, layout, cursor, renderer, clipboard, shell, &bounds,
        );
        if over
            && is_long(self.kinds)
            && matches!(event, Event::Mouse(mouse::Event::CursorMoved { .. }))
        {
            let row = ROW_HOVER
                .take()
                .filter(|&i| self.kinds.get(i).is_some_and(Kind::selectable));
            if row != self.state.selected && !self.editing() {
                self.select(row, shell);
            }
        }
        if let Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) = event {
            // An item is taken — its row gave its message on the release; a release over the head of a
            // submenu (it has just opened) does not close the menu. No cursor — released over an open
            // submenu: an item is taken there, and the whole menu closes.
            // A key of its own in the menu (a star) has spoken, not a row: the menu stays.
            let picked = !super::held::spoke() && (!quiet || !shell.is_empty());
            if (over && picked) || cursor.position().is_none() {
                self.close(shell);
            }
        }
        if over {
            layer::shade(event, shell);
        }
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &iced::Renderer,
    ) -> Option<overlay::Element<'c, Message, iced::Theme, iced::Renderer>> {
        // A submenu is a window nested over this one.
        let bounds = layout.bounds();
        self.menu
            .as_widget_mut()
            .overlay(self.tree, layout, renderer, &bounds, Vector::ZERO)
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.menu.as_widget().mouse_interaction(
            self.tree,
            layout,
            cursor,
            &layout.bounds(),
            renderer,
        )
    }
}

#[cfg(test)]
mod align_tests {
    use super::*;

    const WINDOW: Size = Size::new(800.0, 600.0);
    const MENU: Size = Size::new(200.0, 120.0);

    /// A dropdown's menu lines up with the plate's left edge; at the right edge of the window, where
    /// it would cross the edge, with the plate's right edge instead — no hand-set side is needed.
    #[test]
    fn a_dropdown_menu_turns_away_from_the_window_edge() {
        let plate = |x: f32| (Point::new(x, 40.0), 24.0, 100.0);
        let (at, lift, span) = plate(100.0);
        let left = menu_point(at, lift, span, MENU, WINDOW, Align::Start);
        assert_eq!(left, Point::new(100.0, 40.0));
        let (at, lift, span) = plate(680.0);
        let right = menu_point(at, lift, span, MENU, WINDOW, Align::Start);
        assert_eq!(right.x + MENU.width, 680.0 + 100.0, "{right:?}");
        // Asked for the end, it takes the end where there is room.
        let (at, lift, span) = plate(300.0);
        let end = menu_point(at, lift, span, MENU, WINDOW, Align::End);
        assert_eq!(end.x + MENU.width, 300.0 + 100.0);
    }
}
