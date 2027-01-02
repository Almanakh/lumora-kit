//! The keyboard: which part has the focus, and what the keys do with it (`tabindex`, `:focus-visible`,
//! `autofocus`, `inert`).
//!
//! It is off until the application turns it on with one wrapper around the root of its view,
//! [`keyboard()`]. The rest is for what the wrapper cannot know and for an application that
//! moves the focus itself:
//!
//! - [`scope`] keeps Tab inside a dialog of the application's own.
//! - [`press`] puts an iced button (a link, the buttons of an `ask::pick` question
//!   window) into the Tab chain, like the kit's focusable parts: the kit's ring, Enter presses, a
//!   click elsewhere drops focus. The resting look and the mouse handling stay the button's own.
//! - [`press_with`] is the same with an id (the window focuses the button with a `focus(id)` task)
//!   and with focus on appearance: an export result window opens with Done focused.
//! - [`untabbed`] keeps a part out of the Tab chain (a window's ✕: Esc, Cancel and Done close it).
//! - [`keys`] wraps a whole window: Esc closes it, whatever part has focus (a kit part would drop
//!   focus itself and the window would only close on the second press); Space presses the focused
//!   part just like Enter. A Space taken by a text input stays a character.

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Length, Rectangle, Size, Vector};

mod page;
mod quiet;
mod roving;

pub use page::{AUTOFOCUS, keyboard, scope};
pub(crate) use quiet::{Hears, Walk, enter, has_quiet, is_frame, quiet, tell, within};
pub(crate) use roving::{Group, Ring, roving, stop};

/// The button `content` in the Tab chain: when focused it shows the kit's ring with corner radius
/// `radius`, and Enter emits `on_press`. Without an action (`None`) it takes no focus, like a
/// disabled kit button.
pub fn press<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    on_press: Option<M>,
    radius: f32,
) -> Element<'a, M> {
    press_with(content, on_press, radius, None, false)
}

/// [`press`] with the id `id` (for `focus(id)`) and focus on appearance (`first`).
pub fn press_with<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    on_press: Option<M>,
    radius: f32,
    id: Option<&'static str>,
    first: bool,
) -> Element<'a, M> {
    Element::new(Press {
        content: content.into(),
        on_press,
        radius,
        id: id.map(iced::widget::Id::new),
        first,
        outset: iced::Padding::ZERO,
        quiet: false,
    })
}

/// [`press`] with the ring padded outside `content`: a link word fits its bounds tightly, and a
/// ring without padding would sit on the letters. The layout does not shift: only the ring grows.
pub fn press_outset<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    on_press: Option<M>,
    radius: f32,
    outset: iced::Padding,
) -> Element<'a, M> {
    press_outset_with(content, on_press, radius, outset, false)
}

/// [`press_outset`] with focus on appearance (`first`), for showing the focused state in a catalog.
pub fn press_outset_with<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    on_press: Option<M>,
    radius: f32,
    outset: iced::Padding,
    first: bool,
) -> Element<'a, M> {
    Element::new(Press {
        content: content.into(),
        on_press,
        radius,
        id: None,
        first,
        outset,
        quiet: false,
    })
}

/// `content` outside the Tab chain: focus skips it, mouse and look stay as they were.
pub fn untabbed<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    Element::new(Untabbed {
        content: content.into(),
    })
}

/// `content` whose parts are no stops of Tab, inside a [`stop`] that has their keys. All else the walk
/// hears from them stays.
pub(crate) fn unstopped<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    crate::meaning::unstopped(content.into())
}

/// Keys of the window `content`: Esc emits `on_escape`; a Space not taken by a text input does the
/// same as Enter for the focused part.
pub fn keys<'a, M: Clone + 'a>(content: impl Into<Element<'a, M>>, on_escape: M) -> Element<'a, M> {
    Element::new(Keys {
        content: content.into(),
        on_escape,
    })
}

/// Whether a part has the focus.
#[derive(Debug, Default)]
pub(crate) struct State {
    focused: bool,
}

impl iced::advanced::widget::operation::Focusable for State {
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

struct Press<'a, M> {
    content: Element<'a, M>,
    on_press: Option<M>,
    radius: f32,
    id: Option<iced::widget::Id>,
    /// Focused from the first frame (the state is created that way).
    first: bool,
    /// Ring padding outside the bounds (`press_outset`).
    outset: iced::Padding,
    /// Only [`keyboard`] hears of it ([`quiet`]).
    quiet: bool,
}

impl<M: Clone> Widget<M, iced::Theme, iced::Renderer> for Press<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            focused: self.first && self.on_press.is_some(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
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
        let content = &mut tree.children[0];
        if self.on_press.is_none() {
            (self.content.as_widget_mut()).operate(content, layout, renderer, operation);
            return;
        }
        (self.content.as_widget_mut()).operate(
            content,
            layout,
            renderer,
            &mut Walk(operation, Hears::Loud),
        );
        let state = tree.state.downcast_mut::<State>();
        if self.quiet {
            state.tell(layout.bounds(), operation);
        } else {
            operation.focusable(self.id.as_ref(), layout.bounds(), state);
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
        let state = tree.state.downcast_mut::<State>();
        if state.focused {
            match event {
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: Key::Named(Named::Enter),
                    ..
                }) => {
                    if let Some(message) = self.on_press.clone() {
                        shell.publish(message);
                    }
                    shell.capture_event();
                    return;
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
        if tree.state.downcast_ref::<State>().focused {
            let b = layout.bounds();
            let o = self.outset;
            let ring = Rectangle {
                x: b.x - o.left,
                y: b.y - o.top,
                width: b.width + o.left + o.right,
                height: b.height + o.top + o.bottom,
            };
            crate::chosen::paint_focus_ring(renderer, ring, self.radius);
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
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, iced::Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

struct Keys<'a, M> {
    content: Element<'a, M>,
    on_escape: M,
}

impl<M: Clone> Widget<M, iced::Theme, iced::Renderer> for Keys<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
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
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Escape),
            repeat: false,
            ..
        }) = event
        {
            shell.publish(self.on_escape.clone());
            shell.capture_event();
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
        // A Space not taken by a text input presses the focused part, like Enter. If no focused
        // part takes it, it travels on unchanged.
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Space),
            physical_key,
            location,
            modifiers,
            repeat: false,
            ..
        }) = event
            && !shell.is_event_captured()
        {
            let enter = Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Enter),
                modified_key: Key::Named(Named::Enter),
                physical_key: *physical_key,
                location: *location,
                modifiers: *modifiers,
                text: None,
                repeat: false,
            });
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                &enter,
                layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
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
    ) -> Option<overlay::Element<'b, M, iced::Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

struct Untabbed<'a, M> {
    content: Element<'a, M>,
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Untabbed<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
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

    // Operations (focus, search) do not see it: the ✕ has no words and no input, only a Tab target,
    // which it must not be.
    fn operate(
        &mut self,
        _tree: &mut Tree,
        _layout: Layout<'_>,
        _renderer: &iced::Renderer,
        _operation: &mut dyn Operation,
    ) {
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
    ) -> Option<overlay::Element<'b, M, iced::Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

/// Tab cycles inside a window on top: the first part follows the last one and the last precedes
/// the first. With iced's `focus_next`, focus would vanish for one Tab after the last part.
pub fn cycle<T: Send + 'static>(forward: bool) -> impl Operation<T> {
    use iced::advanced::widget::operation::{self, focusable};

    struct Cycle {
        count: focusable::Count,
        current: usize,
        forward: bool,
    }

    impl<T> Operation<T> for Cycle {
        fn focusable(
            &mut self,
            _id: Option<&iced::widget::Id>,
            _bounds: Rectangle,
            state: &mut dyn focusable::Focusable,
        ) {
            let total = self.count.total;
            let target = match (self.count.focused, self.forward) {
                (None, true) => 0,
                (None, false) => total.saturating_sub(1),
                (Some(at), true) => (at + 1) % total.max(1),
                (Some(at), false) => (at + total - 1) % total.max(1),
            };
            if self.current == target {
                state.focus();
            } else if self.count.focused == Some(self.current) {
                state.unfocus();
            }
            self.current += 1;
        }

        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
            operate(self);
        }
    }

    let next: fn(focusable::Count) -> Cycle = |count| Cycle {
        count,
        current: 0,
        forward: true,
    };
    let previous: fn(focusable::Count) -> Cycle = |count| Cycle {
        count,
        current: 0,
        forward: false,
    };
    operation::then(focusable::count(), if forward { next } else { previous })
}

/// Gap kept to the scroll edge around the focused part, so the ring does not stick to the list edge.
const REVEAL_MARGIN: f32 = 8.0;

/// Scroll to the focused part: after Tab, every scrollable that contains the focused part scrolls
/// so that the part is fully visible (with a `REVEAL_MARGIN` gap); if it already is, the list stays
/// put. Two passes: the first finds the part and the lists, the second scrolls them.
pub fn reveal<T: Send + 'static>() -> impl Operation<T> {
    use iced::advanced::widget::operation::{self, Outcome, focusable, scrollable};

    /// What the first pass found: the focused part and the lists in traversal order (bounds,
    /// content, scroll offset).
    #[derive(Debug, Clone, Default)]
    struct Seen {
        focused: Option<Rectangle>,
        lists: Vec<(Rectangle, Rectangle, Vector)>,
    }

    struct Find(Seen);

    impl Operation<Seen> for Find {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Seen>)) {
            operate(self);
        }

        fn scrollable(
            &mut self,
            _id: Option<&iced::widget::Id>,
            bounds: Rectangle,
            content_bounds: Rectangle,
            translation: Vector,
            _state: &mut dyn scrollable::Scrollable,
        ) {
            self.0.lists.push((bounds, content_bounds, translation));
        }

        fn focusable(
            &mut self,
            _id: Option<&iced::widget::Id>,
            bounds: Rectangle,
            state: &mut dyn focusable::Focusable,
        ) {
            if state.is_focused() {
                self.0.focused = Some(bounds);
            }
        }

        fn finish(&self) -> Outcome<Seen> {
            Outcome::Some(self.0.clone())
        }
    }

    struct Scroll {
        seen: Seen,
        at: usize,
    }

    impl<T> Operation<T> for Scroll {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
            operate(self);
        }

        fn scrollable(
            &mut self,
            _id: Option<&iced::widget::Id>,
            _bounds: Rectangle,
            _content_bounds: Rectangle,
            _translation: Vector,
            state: &mut dyn scrollable::Scrollable,
        ) {
            if let (Some(part), Some(&(bounds, content, translation))) =
                (self.seen.focused, self.seen.lists.get(self.at))
                && let Some(offset) = shown(part, bounds, content, translation, REVEAL_MARGIN)
            {
                state.scroll_to(offset);
            }
            self.at += 1;
        }
    }

    operation::then(Find(Seen::default()), |seen| Scroll { seen, at: 0 })
}

/// The scroll offset of a list (`bounds` is the list's viewport, `content` its content,
/// `translation` the current offset; all in layout coordinates without scrolling) that shows `part`
/// in full with `margin` beyond it. `None`: the part is not in this list or already visible; an axis
/// that needs no shift is `None` too.
pub(crate) fn shown(
    part: Rectangle,
    bounds: Rectangle,
    content: Rectangle,
    translation: Vector,
    margin: f32,
) -> Option<iced::widget::scrollable::AbsoluteOffset<Option<f32>>> {
    if !content.contains(part.center()) {
        return None;
    }
    let axis = |start: f32, length: f32, view: f32, view_length: f32, now: f32, total: f32| {
        let top = view + now;
        let bottom = top + view_length;
        let wanted = if start < top {
            start - view - margin
        } else if start + length > bottom {
            start + length - view - view_length + margin
        } else {
            return None;
        };
        Some(wanted.clamp(0.0, (total - view_length).max(0.0)))
    };
    let y = axis(
        part.y,
        part.height,
        bounds.y,
        bounds.height,
        translation.y,
        content.height,
    );
    let x = axis(
        part.x,
        part.width,
        bounds.x,
        bounds.width,
        translation.x,
        content.width,
    );
    (x.is_some() || y.is_some()).then_some(iced::widget::scrollable::AbsoluteOffset { x, y })
}

/// The focus step `step` followed by scrolling to the focused part ([`reveal`]) in one operation:
/// the scroll runs in the same pass over the window, right after the step.
pub fn and_reveal<T: Send + 'static>(step: impl Operation<T> + 'static) -> impl Operation<T> {
    use iced::advanced::widget::operation::{Outcome, focusable, scrollable};

    // The focus step only needs focusable parts (text inputs are among them) and places;
    // `AndReveal` does not forward texts or inputs as text.
    struct AndReveal<O>(O);

    impl<T: Send + 'static, O: Operation<T>> Operation<T> for AndReveal<O> {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
            self.0.traverse(operate);
        }

        fn container(&mut self, id: Option<&iced::widget::Id>, bounds: Rectangle) {
            self.0.container(id, bounds);
        }

        fn scrollable(
            &mut self,
            id: Option<&iced::widget::Id>,
            bounds: Rectangle,
            content_bounds: Rectangle,
            translation: Vector,
            state: &mut dyn scrollable::Scrollable,
        ) {
            self.0
                .scrollable(id, bounds, content_bounds, translation, state);
        }

        fn focusable(
            &mut self,
            id: Option<&iced::widget::Id>,
            bounds: Rectangle,
            state: &mut dyn focusable::Focusable,
        ) {
            self.0.focusable(id, bounds, state);
        }

        fn custom(
            &mut self,
            id: Option<&iced::widget::Id>,
            bounds: Rectangle,
            state: &mut dyn std::any::Any,
        ) {
            self.0.custom(id, bounds, state);
        }

        fn finish(&self) -> Outcome<T> {
            match self.0.finish() {
                Outcome::None => Outcome::Chain(Box::new(reveal())),
                Outcome::Chain(next) => Outcome::Chain(Box::new(AndReveal(next))),
                Outcome::Some(value) => Outcome::Some(value),
            }
        }
    }

    AndReveal(step)
}

#[cfg(test)]
mod tests {
    // Scrolling to the focused part: how far to move the list.

    use super::*;

    const LIST: Rectangle = Rectangle {
        x: 0.0,
        y: 100.0,
        width: 200.0,
        height: 300.0,
    };
    const CONTENT: Rectangle = Rectangle {
        x: 0.0,
        y: 100.0,
        width: 200.0,
        height: 1000.0,
    };

    fn part(y: f32) -> Rectangle {
        Rectangle {
            x: 10.0,
            y,
            width: 100.0,
            height: 24.0,
        }
    }

    #[test]
    fn a_visible_part_leaves_the_list_where_it_is() {
        assert_eq!(
            shown(part(200.0), LIST, CONTENT, Vector::ZERO, REVEAL_MARGIN),
            None
        );
        assert_eq!(
            shown(
                part(500.0),
                LIST,
                CONTENT,
                Vector::new(0.0, 300.0),
                REVEAL_MARGIN
            ),
            None
        );
    }

    #[test]
    fn a_part_below_the_edge_scrolls_up_to_the_bottom_with_a_margin() {
        let offset =
            shown(part(500.0), LIST, CONTENT, Vector::ZERO, REVEAL_MARGIN).expect("offset");
        // The part's bottom (524) sits at the bottom of the list viewport (400) with a gap of 8:
        // offset 132.
        assert_eq!(offset.y, Some(524.0 - 400.0 + REVEAL_MARGIN));
        assert_eq!(offset.x, None, "visible across the width");
    }

    #[test]
    fn a_part_above_the_edge_scrolls_back_to_the_top_with_a_margin() {
        let offset = shown(
            part(300.0),
            LIST,
            CONTENT,
            Vector::new(0.0, 400.0),
            REVEAL_MARGIN,
        )
        .expect("offset");
        assert_eq!(offset.y, Some(300.0 - 100.0 - REVEAL_MARGIN));
    }

    #[test]
    fn the_scroll_stays_inside_the_content_and_ignores_other_lists() {
        let offset = shown(
            part(105.0),
            LIST,
            CONTENT,
            Vector::new(0.0, 50.0),
            REVEAL_MARGIN,
        )
        .expect("offset");
        assert_eq!(offset.y, Some(0.0), "not above the start");
        let last = shown(part(1070.0), LIST, CONTENT, Vector::ZERO, REVEAL_MARGIN).expect("offset");
        assert_eq!(last.y, Some(700.0), "not below the end");
        let elsewhere = Rectangle {
            x: 500.0,
            ..part(200.0)
        };
        assert_eq!(
            shown(elsewhere, LIST, CONTENT, Vector::ZERO, REVEAL_MARGIN),
            None,
            "the part is not in this list"
        );
    }
}
