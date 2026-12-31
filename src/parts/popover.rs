//! A popover (`popover`, `popovertarget`): a plate over the window at the thing that opened it, with
//! any parts on it. A list of things to choose is a [`menu`](super::menu) or a
//! [`select`](super::select); a popover is for a few controls, a card about a thing, a calendar.
//!
//! ```ignore
//! popover(word("Filter").opens(), || filters())
//! popover(self.name(), || self.card()).open(self.shown).on_toggle(Message::Card)
//! ```
//!
//! It opens with a press on its anchor and remembers that by itself. A press outside and Esc only
//! close it, a press on the anchor too. With [`open`](Popover::open) the application holds it: the
//! presses are the anchor's own then, and the popover only asks to be closed.
//!
//! Where the application has the keyboard on ([`focus::keyboard`](fn@crate::focus::keyboard)), Enter and
//! Space open it from its anchor, Alt + ↓ from a field; Tab stays on the plate then, Esc closes it and
//! the anchor has the focus again.
//!
//! The plate stands by the rule of every layer ([`crate::layer::place`]): under the anchor, above it
//! where there is no room, and never past the edge of the window. It goes with its anchor in a scroll
//! area and is not seen while the anchor is scrolled away.

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, operation::Focusable, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse};

use crate::chosen;
use crate::focus::{Hears, Walk};
use crate::layer::{self, Align, Place, Side};
use crate::meaning::{Edge, Meaning, Role, meant};
use crate::parts::surface;
use crate::scheme as look;
use crate::standard::{self, scale};
use crate::stateful::{has_focus, within};

/// From the anchor to the plate.
const GAP: f32 = scale::SPACE_1;
/// From the edge of the plate to what lies on it.
const PAD: f32 = scale::SPACE_3;

/// A popover at its anchor; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct Popover<'a, M> {
    anchor: Element<'a, M>,
    make: Make<'a, M>,
    plate: Option<Element<'a, M>>,
    open: Option<bool>,
    on_toggle: Option<Box<dyn Fn(bool) -> M + 'a>>,
    once: bool,
    pad: f32,
    name: String,
    place: Place,
    /// A press on the anchor is its own while the popover is open: a field is typed in.
    shares: bool,
}

/// How the plate is built.
enum Make<'a, M> {
    /// The content of a plate of the popover's own.
    Content(Option<Box<dyn FnOnce() -> Element<'a, M> + 'a>>),
    /// A plate the maker gives whole, a list, for an anchor of a width; and the width it was built
    /// for.
    Plate(Box<dyn Fn(f32) -> Element<'a, M> + 'a>, f32),
}

/// `content` on a plate at `anchor`. It is built when the popover opens: a closed one costs its
/// anchor only.
///
/// The anchor leaves the press to what is around it: a button that [`opens`](super::word::Word::opens)
/// something, a key with a [`face`](super::key::Key::face), a picture.
#[doc(alias("hover_card", "flyout"))]
pub fn popover<'a, M: 'a>(
    anchor: impl Into<Element<'a, M>>,
    content: impl FnOnce() -> Element<'a, M> + 'a,
) -> Popover<'a, M> {
    Popover {
        anchor: anchor.into(),
        make: Make::Content(Some(Box::new(content))),
        plate: None,
        open: None,
        on_toggle: None,
        once: false,
        pad: PAD,
        name: String::new(),
        place: Place::new(Side::Below, Align::Start, GAP),
        shares: false,
    }
}

/// The same with a list for the plate, which draws its own box: `list` is given the width of the
/// anchor.
pub(crate) fn popover_list<'a, M: 'a>(
    anchor: impl Into<Element<'a, M>>,
    list: impl Fn(f32) -> Element<'a, M> + 'a,
) -> Popover<'a, M> {
    Popover {
        make: Make::Plate(Box::new(list), f32::NAN),
        ..popover(anchor, || iced::widget::space().into())
    }
}

impl<'a, M> Popover<'a, M> {
    /// The application holds whether it is open, and the anchor says so itself. A press outside and
    /// Esc then only say [`on_toggle`](Self::on_toggle)`(false)`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// The popover opened or closed (`toggle` of an element with `popover`).
    pub fn on_toggle(mut self, message: impl Fn(bool) -> M + 'a) -> Self {
        self.on_toggle = Some(Box::new(message));
        self
    }

    /// The first word of its content closes it, as a choice closes a menu.
    pub fn once(mut self) -> Self {
        self.once = true;
        self
    }

    /// The side of the anchor it stands at (`position-area`), below by default.
    pub fn side(mut self, side: Side) -> Self {
        self.place.side = side;
        self
    }

    /// Which edge of the anchor it lines up with.
    pub fn align(mut self, align: Align) -> Self {
        self.place.align = align;
        self
    }

    /// From the edge of the plate to its content (`padding`).
    pub fn padding(mut self, pad: f32) -> Self {
        self.pad = pad;
        self
    }

    /// Leaves the presses on the anchor to it while the popover is open.
    pub(crate) fn shares_press(mut self) -> Self {
        self.shares = true;
        self
    }

    /// What the popover is, for a reader of the window.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
}

impl<'a, M: 'a> Popover<'a, M> {
    /// Builds the plate with its content at the first call, and a list anew for another width.
    fn build(&mut self, width: f32) -> bool {
        let make = match &mut self.make {
            Make::Content(make) => make.take(),
            Make::Plate(_, built) if *built == width => None,
            Make::Plate(make, built) => {
                *built = width;
                self.plate = Some(make(width));
                return true;
            }
        };
        let Some(make) = make else {
            return false;
        };
        let (pad, name) = (self.pad, std::mem::take(&mut self.name));
        let plate = look::on_with(look::Place::Panel, move || {
            let skin = surface::menu_skin(false);
            let d = skin.inset();
            let content = iced::widget::container(make())
                .padding([(pad - d.y).max(0.0), (pad - d.x).max(0.0)]);
            meant(
                surface::surface(content, skin),
                Meaning::new(Role::Dialog, name),
            )
        });
        self.plate = Some(plate);
        true
    }
}

/// Whether the popover is open.
struct Shown {
    open: bool,
    /// It has just opened, and is as new: a page at its top, a field with nothing typed.
    fresh: bool,
    /// The anchor has the keyboard, where nothing of its own can have it.
    focused: bool,
}

impl Focusable for Shown {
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

impl Shown {
    fn set(&mut self, open: bool) {
        self.fresh = open && !self.open;
        self.open = open;
    }
}

/// Whether anything `walk` goes over can have the keyboard.
fn has_stop(walk: impl FnOnce(&mut dyn Operation)) -> bool {
    struct Find(bool);
    impl Operation for Find {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }

        fn focusable(
            &mut self,
            _id: Option<&iced::widget::Id>,
            _bounds: Rectangle,
            _state: &mut dyn Focusable,
        ) {
            self.0 = true;
        }
    }
    let mut find = Find(false);
    walk(&mut Walk(&mut find, Hears::Every));
    find.0
}

/// Opens or closes it, or asks the application to.
fn toggle<M>(
    shown: &mut Shown,
    to: bool,
    held: bool,
    on_toggle: Option<&dyn Fn(bool) -> M>,
    shell: &mut Shell<'_, M>,
) {
    if !held {
        shown.set(to);
        shell.invalidate_layout();
        shell.request_redraw();
    }
    if let Some(message) = on_toggle {
        shell.publish(message(to));
    }
}

impl<'a, M: 'a> Widget<M, Theme, Renderer> for Popover<'a, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Shown>()
    }

    fn state(&self) -> tree::State {
        let open = self.open.unwrap_or(false);
        tree::State::new(Shown {
            open,
            fresh: open,
            focused: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.anchor), Tree::empty()]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.children[0].diff(&self.anchor);
        if let Some(open) = self.open {
            let shown = tree.state.downcast_mut::<Shown>();
            if shown.open != open {
                shown.set(open);
            }
        }
    }

    fn size(&self) -> Size<Length> {
        self.anchor.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.anchor.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.anchor
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let mut anchor = |operation: &mut dyn Operation| {
            self.anchor
                .as_widget_mut()
                .operate(&mut tree.children[0], layout, renderer, operation);
        };
        anchor(operation);
        // A picture and a key that leaves its press to what is around it are no stops of Tab.
        if self.open.is_none() && !has_stop(anchor) {
            let shown = tree.state.downcast_mut::<Shown>();
            operation.focusable(None, layout.bounds(), shown);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        self.anchor.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if self.open.is_some() || shell.is_event_captured() {
            return;
        }
        let shown = tree.state.downcast_mut::<Shown>();
        let over = cursor.is_over(layout.bounds());
        let toggles = match event {
            Event::Mouse(mouse::Event::ButtonPressed(button)) => {
                if !over && shown.focused {
                    shown.focused = false;
                    shell.request_redraw();
                }
                over && *button == mouse::Button::Left
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(named),
                modifiers,
                ..
            }) => match named {
                Named::Enter => shown.focused,
                Named::ArrowDown if matches!(self.make, Make::Plate(..)) => {
                    shown.focused && !shown.open
                }
                Named::ArrowDown if modifiers.alt() => {
                    shown.focused
                        || has_focus(|operation| {
                            self.anchor.as_widget_mut().operate(
                                &mut tree.children[0],
                                layout,
                                renderer,
                                operation,
                            );
                        })
                }
                Named::Escape if shown.focused => {
                    shown.focused = false;
                    shell.capture_event();
                    shell.request_redraw();
                    false
                }
                _ => false,
            },
            _ => false,
        };
        if toggles {
            let to = !shown.open;
            toggle(shown, to, false, self.on_toggle.as_deref(), shell);
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.anchor.as_widget().mouse_interaction(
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
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.anchor.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        // The ring is a layer over the window, but for an anchor that is not seen whole.
        let (shown, bounds) = (tree.state.downcast_ref::<Shown>(), layout.bounds());
        if shown.focused && !shown.open && !chosen::fully_inside(bounds, viewport) {
            chosen::paint_focus_ring(renderer, bounds, standard::BUTTON.live_r());
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        let anchor = layout.bounds() + translation;
        let shown = tree.state.downcast_mut::<Shown>();
        if shown.focused && !shown.open {
            return chosen::focus_ring_layer(anchor, viewport, standard::BUTTON.live_r());
        }
        if !shown.open || !anchor.intersects(viewport) {
            // What the anchor itself has over the window.
            return self.anchor.as_widget_mut().overlay(
                &mut tree.children[0],
                layout,
                renderer,
                viewport,
                translation,
            );
        }
        let built = self.build(anchor.width);
        let content = self.plate.as_mut()?;
        let state = tree.children.get_mut(1)?;
        if std::mem::take(&mut shown.fresh) {
            *state = Tree::new(&*content);
        } else if built {
            state.diff(&*content);
        }
        Some(overlay::Element::new(Box::new(Over {
            anchor,
            place: self.place,
            content,
            shown,
            tree: state,
            held: self.open.is_some(),
            once: self.once,
            shares: self.shares,
            scope: matches!(self.make, Make::Content(_)),
            on_toggle: self.on_toggle.as_deref(),
        })))
    }
}

/// The open plate.
struct Over<'a, 'b, M> {
    anchor: Rectangle,
    place: Place,
    content: &'b mut Element<'a, M>,
    shown: &'b mut Shown,
    tree: &'b mut Tree,
    held: bool,
    once: bool,
    shares: bool,
    /// Tab stays on the plate; a list of choices has no stops.
    scope: bool,
    on_toggle: Option<&'b (dyn Fn(bool) -> M + 'a)>,
}

impl<M> Over<'_, '_, M> {
    fn shut(&mut self, shell: &mut Shell<'_, M>) {
        toggle(self.shown, false, self.held, self.on_toggle, shell);
    }
}

impl<M> overlay::Overlay<M, Theme, Renderer> for Over<'_, '_, M> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let room = Size::new(
            (bounds.width - 2.0 * layer::EDGE).max(0.0),
            (bounds.height - 2.0 * layer::EDGE).max(0.0),
        );
        let node = self.content.as_widget_mut().layout(
            self.tree,
            renderer,
            &layout::Limits::new(Size::ZERO, room),
        );
        let at = layer::place(self.anchor, node.size(), bounds, self.place);
        node.move_to(at)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.content.as_widget().draw(
            self.tree,
            renderer,
            theme,
            style,
            layout,
            cursor,
            &layout.bounds(),
        );
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if self.scope {
            Edge::Begin.tell(layout.bounds(), operation);
        }
        self.content
            .as_widget_mut()
            .operate(self.tree, layout, renderer, operation);
        if self.scope {
            Edge::End.tell(layout.bounds(), operation);
        }
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
    ) {
        let bounds = layout.bounds();
        // No place of the mouse: it is over a layer that lies on this one, a list of its own.
        if matches!(event, Event::Mouse(mouse::Event::ButtonPressed(_)))
            && let Some(at) = cursor.position().filter(|at| !bounds.contains(*at))
        {
            if self.shares && self.anchor.contains(at) {
                return;
            }
            self.shut(shell);
            shell.capture_event();
            return;
        }
        let said = within(shell, |shell| {
            self.content.as_widget_mut().update(
                self.tree, event, layout, cursor, renderer, clipboard, shell, &bounds,
            );
        });
        let spoke = !said.is_empty();
        for message in said {
            shell.publish(message);
        }
        let escape = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            })
        );
        if (spoke && self.once) || (escape && !shell.is_event_captured()) {
            self.shut(shell);
            shell.capture_event();
        } else if cursor.is_over(bounds) {
            layer::shade(event, shell);
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let bounds = layout.bounds();
        let own = self
            .content
            .as_widget()
            .mouse_interaction(self.tree, layout, cursor, &bounds, renderer);
        // The plate is a thing even where it holds nothing to press: what is under it is not reached.
        if own == mouse::Interaction::None && cursor.is_over(bounds) {
            mouse::Interaction::Idle
        } else {
            own
        }
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'c, M, Theme, Renderer>> {
        let bounds = layout.bounds();
        self.content
            .as_widget_mut()
            .overlay(self.tree, layout, renderer, &bounds, Vector::ZERO)
    }
}

impl<'a, M: 'a> From<Popover<'a, M>> for Element<'a, M> {
    fn from(part: Popover<'a, M>) -> Self {
        Element::new(part)
    }
}

#[cfg(test)]
mod tests {
    use iced::Point;

    use super::*;
    use crate::parts::word::word;
    use crate::testing::touch::{Step, escape, live, moved, press, release};

    const ROOM: Size = Size::new(300.0, 200.0);
    const ANCHOR: Point = Point::new(20.0, 10.0);
    /// On the key of the content, on the plate beside the key, and far from it.
    const KEY: Point = Point::new(30.0, 50.0);
    const PLATE: Point = Point::new(12.0, 34.0);
    const AWAY: Point = Point::new(280.0, 180.0);

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Shown(bool),
        Key,
        Under,
    }

    /// Runs `steps` over a window with the popover at its top left and a key under everything.
    fn says(
        dress: impl Fn(Popover<'static, Msg>, bool) -> Popover<'static, Msg>,
        steps: &[Step],
    ) -> (bool, Vec<Msg>) {
        let mut open = false;
        let said = live(
            &mut open,
            |open| {
                let part = popover(word("Open").opens(), || {
                    word("Key").on_press(Msg::Key).into()
                })
                .on_toggle(Msg::Shown);
                let under = iced::widget::mouse_area(iced::widget::space().width(300).height(170))
                    .on_press(Msg::Under);
                iced::widget::column![dress(part, *open), under].into()
            },
            |open, message| {
                if let Msg::Shown(shown) = message {
                    *open = *shown;
                }
            },
            ROOM,
            steps,
        );
        (open, said)
    }

    fn click(at: Point) -> [Step; 3] {
        [moved(at), press(at), release(at)]
    }

    /// The anchor opens it and closes it; its content answers the mouse, and nothing under it does.
    #[test]
    fn the_anchor_opens_it_and_the_content_lives() {
        let mut steps = click(ANCHOR).to_vec();
        steps.extend(click(KEY));
        steps.extend(click(PLATE));
        assert_eq!(
            says(|part, _| part, &steps).1,
            [Msg::Shown(true), Msg::Key],
            "the plate stays and holds the press"
        );
        steps.extend(click(ANCHOR));
        assert_eq!(
            says(|part, _| part, &steps).1,
            [Msg::Shown(true), Msg::Key, Msg::Shown(false)]
        );
    }

    /// A press outside and Esc close it and do nothing else.
    #[test]
    fn a_press_outside_and_esc_only_close_it() {
        let mut steps = click(ANCHOR).to_vec();
        steps.extend(click(AWAY));
        assert_eq!(
            says(|part, _| part, &steps).1,
            [Msg::Shown(true), Msg::Shown(false)]
        );
        steps.extend(click(AWAY));
        assert_eq!(says(|part, _| part, &steps).1.last(), Some(&Msg::Under));
        let mut steps = click(ANCHOR).to_vec();
        steps.extend([escape(AWAY, false), escape(AWAY, false)]);
        assert_eq!(
            says(|part, _| part, &steps).1,
            [Msg::Shown(true), Msg::Shown(false)]
        );
    }

    /// A popover for one choice closes with it.
    #[test]
    fn once_closes_with_the_first_word() {
        let mut steps = click(ANCHOR).to_vec();
        steps.extend(click(KEY));
        assert_eq!(
            says(|part, _| part.once(), &steps).1,
            [Msg::Shown(true), Msg::Key, Msg::Shown(false)]
        );
    }

    /// Held by the application, it opens by nobody's press and only asks to be closed.
    #[test]
    fn the_application_may_hold_it() {
        let held = |part: Popover<'static, Msg>, open| part.open(open);
        assert_eq!(says(held, &click(ANCHOR)), (false, vec![]));
        let always = |part: Popover<'static, Msg>, _| part.open(true);
        let mut steps = click(KEY).to_vec();
        steps.push(escape(KEY, false));
        assert_eq!(
            says(always, &steps),
            (false, vec![Msg::Key, Msg::Shown(false)])
        );
    }
}
