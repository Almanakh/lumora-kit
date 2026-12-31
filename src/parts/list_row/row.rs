//! The widget under every row of choice: a list row, a tree row, an item of a menu. It paints the
//! row's look ([`Face`]), fades between rest and the look under the mouse like every part
//! (`transition-colors`), takes the press, passes the layers of its content on (a tip) and tells
//! the inspector what the row is. What is written in the row is its content.

use std::cell::Cell;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::{Border, Color, Element, Event, Length, Padding, Rectangle, Size, mouse, touch};

use crate::meaning::Meaning;
use crate::standard::{self, scale};
use crate::state::{self, Shows, Spot, Status};
use crate::style::{Case, Part, State as Pseudo};
use crate::transition::{Between, Fade};
use crate::unfold::{self, Who};
use crate::{chosen, focus, ink, scheme};

thread_local! {
    /// The row of a long menu under the mouse: the row says so itself as the mouse moves (a scroll
    /// moves the content, so the layout does not tell which row it is).
    pub(crate) static ROW_HOVER: Cell<Option<usize>> = const { Cell::new(None) };
    /// How lit the menu row being drawn is, 0 to 1: its quiet words read it while they are drawn
    /// (`menu::row::quiet_ink`), as `group-hover:` in CSS.
    static LIT: Cell<f32> = const { Cell::new(0.0) };
}

/// How lit the menu row whose content is being drawn is, 0 (at rest) to 1 (lit).
pub(crate) fn lit() -> f32 {
    LIT.with(Cell::get)
}

/// How far a pressed mouse moves before it drags the row, not presses it: a little more than a
/// hand shakes in a click, as a browser starts an HTML drag.
pub(crate) const DRAG_START: f32 = 4.0;

/// Width of the ring around a row that was just found.
const RING_W: f32 = 1.5;

/// How a row looks in its states.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Face {
    /// A row of a list or a tree: the quiet layer under the mouse, the selection fill when it is
    /// the chosen one, and a ring of the selection colour of strength `found` (0 is none).
    List { checked: bool, found: f32 },
    /// An item of a menu: a fill and a short bar of the selection colour at the left edge, the same
    /// under the mouse and under the keys.
    Menu { checked: bool },
}

impl Face {
    /// Its row of the style table, and whether it is on there.
    fn case(self) -> (Case, bool) {
        match self {
            Self::List { checked, .. } => (Part::ListRow.into(), checked),
            Self::Menu { checked } => (Part::MenuRow.into(), checked),
        }
    }
}

/// The fill of a row of `part` in `state`, over the panel.
fn ground(part: Part, state: Pseudo) -> Color {
    scheme::with(|look| {
        let fill = Case::from(part).flat(look, state);
        if fill.a > 0.0 {
            state::over(fill, look.colors.panel)
        } else {
            look.colors.panel
        }
    })
}

/// The fills a lit item of a menu can have, over the plate of the menu: lit by the keys or the
/// mouse, and the same on the chosen item.
pub(crate) fn menu_grounds() -> [Color; 2] {
    [Pseudo::Hover, Pseudo::OnHover].map(|state| ground(Part::MenuRow, state))
}

/// The fills a row of a list can have besides the bare surface: under the mouse, chosen, chosen
/// under the mouse.
pub(crate) fn list_grounds() -> [Color; 3] {
    [Pseudo::Hover, Pseudo::On, Pseudo::OnHover].map(|state| ground(Part::ListRow, state))
}

/// The ink of the words of an item of a menu: one that can be used or not, chosen or not.
pub(crate) fn item_ink(live: bool, checked: bool) -> Color {
    let status = if live { Status::Rest } else { Status::Disabled };
    scheme::with(|look| Case::from(Part::MenuRow).ink(look, Pseudo::of(status, checked)))
}

/// The ink of something written in a row: `want`, fitted to `floor` on the surface, under the
/// mouse and on the `lit` fills, so it reads in every state and does not jump between them.
pub(crate) fn ink_on(want: Color, lit: &[Color], floor: f32) -> Color {
    scheme::with(|look| {
        let rests = Spot::Raise.rests(look);
        let mut grounds = state::grounds(look, Shows::Row, &rests).as_slice().to_vec();
        grounds.extend_from_slice(lit);
        ink::fit(want, &grounds, floor)
    })
}

/// The ring of the focus on the row of a list at `bounds`. Rows stand close together and to the edge of
/// their list, so it is inside.
pub(crate) fn ring(renderer: &mut iced::Renderer, bounds: Rectangle) {
    let radius = standard::LIST_ROW.live_r() - chosen::RING_OUT;
    let inside = bounds.shrink(chosen::RING_OUT);
    chosen::paint_focus_ring(renderer, inside, radius.max(0.0));
}

/// The state of a row in the widget tree.
#[derive(Debug, Default)]
pub(crate) struct RowState {
    /// The keys (or the mouse, which leads the choice) have reached the row.
    pub chosen: bool,
    pressed: bool,
    /// Where the press was, while a row that can be dragged is held.
    origin: Option<iced::Point>,
    /// The mouse has moved past [`DRAG_START`] since the press: the drag is said.
    dragged: bool,
    /// Where the mouse is while the row is dragged: the ghost of the row follows it.
    at: Option<iced::Point>,
    /// The mouse is in a row that reports it ([`Row::on_hover`]).
    inside: bool,
    fade: Fade,
    /// A row of a list is a stop of Tab; one of a menu is not, the arrows go over them.
    stop: focus::State,
}

/// A row with `content`, what it does when pressed, and what it is called.
pub(crate) struct Row<'a, M> {
    content: Element<'a, M>,
    face: Face,
    on_press: Option<M>,
    /// The press is said when the button goes down, not up (a row that plays, as a pad does).
    on_down: bool,
    /// What to say once a held mouse moves past [`DRAG_START`].
    on_drag: Option<M>,
    /// What to say when the mouse comes onto the row and when it leaves.
    hover: Option<(M, M)>,
    /// Takes the mouse and the keys: an item with an action, or a submenu head (that has none of
    /// its own: the submenu opens on the mouse).
    enabled: bool,
    /// The place among the entries of a long menu (see [`ROW_HOVER`]).
    index: Option<usize>,
    /// Drawn in this state whatever the mouse does (reference sheets).
    shown: Option<Status>,
    meaning: Option<Meaning>,
    /// The corner of the card the row is the head of ([`Row::crown`]).
    crown: Option<f32>,
}

impl<'a, M> Row<'a, M> {
    pub(crate) fn new(content: Element<'a, M>, face: Face) -> Self {
        Self {
            content,
            face,
            on_press: None,
            on_down: false,
            on_drag: None,
            hover: None,
            enabled: false,
            index: None,
            shown: None,
            meaning: None,
            crown: None,
        }
    }

    /// The row is the head of a card with this corner: its plate is the head of the card itself,
    /// not a plate on it.
    #[must_use]
    pub(crate) fn crown(mut self, corner: Option<f32>) -> Self {
        self.crown = corner;
        self
    }

    /// The press is said when the button goes down, and `drag` when the held mouse then moves past
    /// [`DRAG_START`].
    #[must_use]
    pub(crate) fn on_down(mut self, drag: Option<M>) -> Self {
        self.on_down = true;
        self.on_drag = drag;
        self
    }

    /// The place among the entries of a long menu.
    #[must_use]
    pub(crate) fn index(mut self, index: usize) -> Self {
        self.index = Some(index);
        self
    }

    /// What the row does when pressed; none is a row without an action (dimmed, no mouse).
    #[must_use]
    pub(crate) fn on_press_maybe(mut self, message: Option<M>) -> Self {
        self.enabled = message.is_some();
        self.on_press = message;
        self
    }

    /// Messages for the mouse coming onto the row and leaving it.
    #[must_use]
    pub(crate) fn on_hover(mut self, hover: Option<(M, M)>) -> Self {
        self.hover = hover;
        self
    }

    /// A row that takes the mouse and the keys but has no action: the head of a submenu.
    #[must_use]
    pub(crate) fn passive(mut self) -> Self {
        self.enabled = true;
        self
    }

    /// Whether the row takes the mouse.
    pub(crate) fn enabled(&self) -> bool {
        self.enabled
    }

    /// Drawn in the state `shown`, if there is one.
    #[must_use]
    pub(crate) fn shown(mut self, shown: Option<Status>) -> Self {
        self.shown = shown;
        self
    }

    /// What the row tells the inspector.
    #[must_use]
    pub(crate) fn meaning(mut self, meaning: Meaning) -> Self {
        self.meaning = Some(meaning.disabled(!self.enabled));
        self
    }

    /// Whether Tab comes to it.
    fn is_stop(&self) -> bool {
        self.on_press.is_some() && matches!(self.face, Face::List { .. })
    }

    /// The status of the row: under the mouse or reached by the keys is the same look.
    fn status(&self, state: &RowState, over: bool) -> Status {
        Status::of(self.enabled, over || state.chosen, state.pressed && over)
    }
}

impl<M: Clone> Widget<M, iced::Theme, iced::Renderer> for Row<'_, M> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<RowState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(RowState::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::padded(
            limits,
            Length::Fill,
            Length::Shrink,
            Padding::ZERO,
            |limits| {
                self.content
                    .as_widget_mut()
                    .layout(&mut tree.children[0], renderer, limits)
            },
        )
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(meaning) = &mut self.meaning {
            meaning.tell(layout.bounds(), operation);
        }
        if let Some(content) = layout.children().next() {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                content,
                renderer,
                operation,
            );
        }
        if self.is_stop() {
            let state = tree.state.downcast_mut::<RowState>();
            state.stop.tell(layout.bounds(), operation);
        }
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
        let over = cursor.is_over(layout.bounds());
        if let Some(index) = self.index
            && self.enabled
            && over
            && matches!(event, Event::Mouse(mouse::Event::CursorMoved { .. }))
        {
            ROW_HOVER.set(Some(index));
        }
        if let Some(content) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                content,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        let state = tree.state.downcast_mut::<RowState>();
        if let Some((enter, leave)) = &self.hover
            && over != state.inside
            && matches!(event, Event::Mouse(_))
        {
            state.inside = over;
            shell.publish(if over { enter.clone() } else { leave.clone() });
        }
        if !shell.is_event_captured() {
            if state.stop.pressed(event)
                && let Some(message) = self.on_press.clone()
            {
                shell.publish(message);
                shell.capture_event();
            }
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
                    if self.on_press.is_some() && over =>
                {
                    state.pressed = true;
                    state.dragged = false;
                    state.origin = cursor.position();
                    if self.on_down {
                        // Said at once, as `mousedown`; the press is not taken, so what wraps the
                        // row still hears it (a double click, `dblclick`).
                        if let Some(message) = self.on_press.clone() {
                            shell.publish(message);
                        }
                    } else {
                        shell.capture_event();
                    }
                }
                Event::Mouse(mouse::Event::CursorMoved { position })
                    if state.pressed && !state.dragged && self.on_drag.is_some() =>
                {
                    let far = state
                        .origin
                        .is_some_and(|origin| origin.distance(*position) > DRAG_START);
                    if far && let Some(message) = self.on_drag.clone() {
                        state.dragged = true;
                        state.at = Some(*position);
                        // The ghost is an overlay: its place is laid out, not only drawn.
                        shell.invalidate_layout();
                        shell.publish(message);
                    }
                }
                Event::Mouse(mouse::Event::CursorMoved { position }) if state.dragged => {
                    state.at = Some(*position);
                    shell.invalidate_layout();
                }
                Event::Keyboard(iced::keyboard::Event::KeyPressed {
                    key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
                    ..
                }) if state.dragged => {
                    // Esc drops the drag: the ghost goes, and the release says nothing.
                    state.dragged = false;
                    state.at = None;
                    state.pressed = false;
                    shell.invalidate_layout();
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(
                    touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. },
                ) if state.pressed => {
                    state.pressed = false;
                    state.origin = None;
                    let dragged = std::mem::take(&mut state.dragged);
                    if dragged {
                        shell.invalidate_layout();
                    }
                    state.at = None;
                    if over
                        && !self.on_down
                        && let Some(message) = self.on_press.clone()
                    {
                        shell.publish(message);
                    }
                    // The end of a drag is a `drop`: it belongs to what is under the mouse, not to
                    // the row the drag began on. Taken here, no place would hear it.
                    if !dragged {
                        shell.capture_event();
                    }
                }
                _ => {}
            }
        }
        // The fade starts when the mouse arrives, not at the next frame.
        let status = self.status(state, over);
        if self.shown.is_none() {
            state.fade.observe(status);
        }
        if matches!(
            event,
            Event::Window(iced::window::Event::RedrawRequested(_))
        ) && state.fade.running()
        {
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &tree::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        // `cursor: grabbing` while dragged, `grab` over a row that can be dragged.
        if tree.state.downcast_ref::<RowState>().dragged {
            return mouse::Interaction::Grabbing;
        }
        if self.on_drag.is_some() && cursor.is_over(layout.bounds()) {
            return mouse::Interaction::Grab;
        }
        let inner = layout
            .children()
            .next()
            .map_or(mouse::Interaction::None, |content| {
                self.content.as_widget().mouse_interaction(
                    &tree.children[0],
                    content,
                    cursor,
                    viewport,
                    renderer,
                )
            });
        if inner != mouse::Interaction::None {
            inner
        } else if self.on_press.is_some() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        // In a body that opens the rows come one after another.
        let bounds = layout.bounds();
        let who = match self.face {
            Face::Menu { checked: true } => Who::Chosen,
            _ => Who::Row,
        };
        unfold::come(renderer, bounds, viewport, who, |renderer, viewport| {
            let state = tree.state.downcast_ref::<RowState>();
            let over = cursor.is_over(bounds);
            let between = match self.shown {
                Some(status) => Between::still(status),
                None => state.fade.observe(self.status(state, over)),
            };
            // A row without an action takes no highlight; the rest fade in and out.
            let weight = between.level(|status| match status {
                Status::Hover | Status::Pressed => 1.0,
                _ => 0.0,
            });
            let (case, on) = self.face.case();
            let radius = match self.face {
                Face::Menu { .. } => standard::MENU_ROW.live_r(),
                Face::List { .. } => standard::LIST_ROW.live_r(),
            };
            let (words, mark) = scheme::with(|look| {
                // One layer, whether the keys or the mouse lit the row.
                let plate = case.between(look, between, on);
                match self.crown {
                    Some(corner) => {
                        plate.paint_head(renderer, look, bounds, unfold::below(), corner);
                    }
                    None => plate.paint_as_laid(renderer, look, bounds, radius.into()),
                }
                let rest = if on { Pseudo::On } else { Pseudo::Rest };
                (case.ink(look, rest), case.mark(look, between, on))
            });
            // The fill of the chosen row lights up last.
            let coming = unfold::item();
            if on && let Some(item) = coming {
                paint(renderer, bounds, radius, item.dusk());
            }
            let mark = coming.map_or(mark, |item| item.lit(mark));
            if mark.a > 0.0 {
                let inset = scale::SPACE_1_5;
                // On whole screen pixels: at 125 % the bar is 7.5 from the top, and a renderer
                // that does not snap (tiny-skia) would lay its ends half-tone.
                paint(
                    renderer,
                    standard::snap_rect(Rectangle {
                        x: bounds.x,
                        y: bounds.y + inset,
                        width: chosen::LINE_W,
                        height: (bounds.height - 2.0 * inset).max(0.0),
                    }),
                    standard::Radius::Mark.live(),
                    mark,
                );
            }
            if let Face::List { found, .. } = self.face
                && found > 0.0
            {
                renderer.fill_quad(
                    Quad {
                        bounds,
                        border: Border {
                            radius: radius.into(),
                            width: RING_W,
                            color: chosen::chosen().line.scale_alpha(found.min(1.0)),
                        },
                        ..Quad::default()
                    },
                    Color::TRANSPARENT,
                );
            }
            if let Some(content) = layout.children().next() {
                let lit = if matches!(self.face, Face::Menu { .. }) {
                    weight
                } else {
                    0.0
                };
                LIT.with(|cell| cell.set(lit));
                self.content.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    &renderer::Style { text_color: words },
                    content,
                    cursor,
                    viewport,
                );
                LIT.with(|cell| cell.set(0.0));
            }
            if state.stop.ring() {
                ring(renderer, bounds);
            }
        });
    }

    // A tip inside the row is drawn over the window: the row passes its layer on.
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: iced::Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, M, iced::Theme, iced::Renderer>> {
        let bounds = layout.bounds();
        let content = layout.children().next()?;
        let Tree {
            state, children, ..
        } = tree;
        let state = state.downcast_ref::<RowState>();
        if let (true, Some(at)) = (state.dragged, state.at) {
            return Some(iced::advanced::overlay::Element::new(Box::new(Ghost {
                content: &mut self.content,
                tree: &mut children[0],
                size: bounds.size(),
                at: ghost_place(at) + translation,
            })));
        }
        self.content.as_widget_mut().overlay(
            &mut children[0],
            content,
            renderer,
            viewport,
            translation,
        )
    }
}

/// A copy of a dragged row over the whole window, at the mouse, where the row was taken: a raised
/// plate with its shadow, and the row's content on it. It takes no events.
struct Ghost<'a, 'b, M> {
    content: &'b mut Element<'a, M>,
    tree: &'b mut Tree,
    size: Size,
    at: iced::Point,
}

/// From the mouse to the top left of the ghost: right of and below the pointer, as a desktop
/// drags a file, so the ghost covers neither the pointer nor what the program says above it (the
/// tip of where the drop lands).
pub(crate) const GHOST_OFFSET: iced::Vector = iced::Vector::new(scale::SPACE_3, scale::SPACE_5);

/// Where the ghost of a dragged row stands with the mouse at `at`.
pub fn ghost_place(at: iced::Point) -> iced::Point {
    at + GHOST_OFFSET
}

impl<M> iced::advanced::overlay::Overlay<M, iced::Theme, iced::Renderer> for Ghost<'_, '_, M> {
    fn layout(&mut self, renderer: &iced::Renderer, _bounds: Size) -> layout::Node {
        let node = self.content.as_widget_mut().layout(
            self.tree,
            renderer,
            &layout::Limits::new(Size::ZERO, self.size),
        );
        layout::Node::with_children(self.size, vec![node]).move_to(self.at)
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let bounds = layout.bounds();
        crate::parts::surface::plate(
            renderer,
            &crate::parts::surface::held_skin(),
            bounds,
            &Rectangle::INFINITE,
            |renderer, seen| {
                if let Some(content) = layout.children().next() {
                    self.content
                        .as_widget()
                        .draw(self.tree, renderer, theme, style, content, cursor, seen);
                }
            },
        );
    }
}

impl<'a, M: Clone + 'a> From<Row<'a, M>> for Element<'a, M> {
    fn from(row: Row<'a, M>) -> Self {
        Element::new(row)
    }
}

/// A rounded rectangle of one colour.
fn paint(renderer: &mut iced::Renderer, bounds: Rectangle, radius: f32, colour: Color) {
    renderer.fill_quad(
        Quad {
            bounds,
            border: Border {
                radius: radius.into(),
                ..Border::default()
            },
            ..Quad::default()
        },
        colour,
    );
}
