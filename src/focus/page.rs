//! The keyboard of a whole window, as a browser has it on every page.

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::operation::{Focusable, Outcome, Scrollable, TextInput};
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Length, Point, Rectangle, Size, Vector, touch, window};

use super::{Hears, Walk};
use crate::meaning::{Edge, scoped};

/// The id of the part where a [`scope`] begins when it opens (`autofocus`), if that is not its first
/// one.
pub const AUTOFOCUS: &str = "autofocus";

/// Turns the keyboard on for the window with `content`: put it around the root of the view.
///
/// | Key | What it does |
/// |---|---|
/// | Tab, Shift + Tab | the next part and the one before (`tabindex="0"`), round the ends; what is out of sight in a scroll area comes into it, the words of a field are selected |
/// | Enter, Space | presses the part; opens the list or the popover of one that has it |
/// | Esc | closes the popover or the list, takes the focus off a part |
///
/// Other keys are of the parts themselves: the arrows of a slider, of a list, of a calendar.
///
/// A popover and a dialog in [`surface::modal`](crate::parts::surface::modal) keep Tab inside
/// while they are open. One opened with a key has the focus at once, and gives it back when it
/// closes. A list of choices closes with Tab, and the focus goes on from its field.
///
/// Without this wrapper no part has the focus but a field in which the mouse put the caret: a
/// program that needs no keyboard pays nothing for it. A key that a part took does not come here,
/// and one that nobody took goes on to the application, so its shortcuts work as before; only Tab
/// is taken wherever there is a part to go to.
pub fn keyboard<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    Element::new(Keyboard {
        content: content.into(),
    })
}

/// While `content` is in the window, Tab goes over its parts only (`inert` for all the rest of a page):
/// for a dialog of the application's own. The last such part in the window is the one that counts.
/// [`surface::modal`](crate::parts::surface::modal) and its family have it already.
pub fn scope<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    scoped(content.into())
}

/// Which scope: how many layers lie under it, and its number in its layer, 0 for what is in none.
type Level = (usize, usize);

/// What the wrapper remembers.
#[derive(Debug, Default)]
struct Kept {
    /// The person is at the keyboard: a key came after the last press of the mouse.
    keys: bool,
    /// The last key pressed a part, and what it opened wants the focus.
    pressed: bool,
    /// In this frame a scope above has the focus already.
    held: bool,
    /// How many layers the frame has.
    layers: usize,
    /// The parts that lost the focus to a scope above them, and get it back after it.
    back: Vec<(Level, usize)>,
    /// Where the mouse went down last: Tab goes on from the part there.
    clicked: Option<Point>,
}

/// A part that can have the focus, as the walk meets it.
#[derive(Debug, Clone, Copy)]
struct Stop {
    /// The scope it lies in.
    scope: usize,
    focused: bool,
    /// It is a field with words.
    typed: bool,
    /// The scope begins with it.
    first: bool,
    /// Where it is seen.
    place: Rectangle,
}

/// The parts of a window or of a layer in their order.
#[derive(Debug, Default)]
struct Look {
    stops: Vec<Stop>,
    /// How many scopes there are.
    scopes: usize,
    /// The scopes around the place of the walk.
    around: Vec<usize>,
    typed: bool,
    /// How far the place of the walk is scrolled, and how much of it is the scroll area that comes next.
    scrolled: Vector,
    entered: Vector,
}

impl Operation for Look {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let outside = self.scrolled;
        self.scrolled = outside + std::mem::take(&mut self.entered);
        operate(self);
        self.scrolled = outside;
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        _content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.entered = translation;
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn std::any::Any) {
        match state.downcast_ref::<Edge>() {
            Some(Edge::Begin) => {
                self.scopes += 1;
                self.around.push(self.scopes);
            }
            Some(Edge::End) => {
                self.around.pop();
            }
            None => {}
        }
    }

    fn text_input(&mut self, _id: Option<&Id>, _bounds: Rectangle, _state: &mut dyn TextInput) {
        self.typed = true;
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        self.stops.push(Stop {
            place: bounds - self.scrolled,
            scope: self.around.last().copied().unwrap_or(0),
            focused: state.is_focused(),
            typed: std::mem::take(&mut self.typed),
            first: id == Some(&Id::new(AUTOFOCUS)),
        });
    }
}

impl Look {
    /// The numbers of the parts of `scope`.
    fn within(&self, scope: usize) -> impl DoubleEndedIterator<Item = usize> {
        (self.stops.iter().enumerate())
            .filter(move |(_, stop)| stop.scope == scope)
            .map(|(at, _)| at)
    }

    fn focused(&self, scope: usize) -> Option<usize> {
        self.within(scope).find(|at| self.stops[*at].focused)
    }

    /// The part of the scope on top that lies at `at`: the innermost of them.
    fn under(&self, at: Point) -> Option<usize> {
        let area = |stop: &Stop| stop.place.width * stop.place.height;
        self.within(self.scopes)
            .filter(|stop| self.stops[*stop].place.contains(at))
            .min_by(|a, b| area(&self.stops[*a]).total_cmp(&area(&self.stops[*b])))
    }

    /// Where `scope` begins.
    fn first(&self, scope: usize) -> Option<usize> {
        self.within(scope)
            .find(|at| self.stops[*at].first)
            .or_else(|| self.within(scope).next())
    }

    /// Where Tab goes in the scope on top from the part `from`.
    fn next(&self, from: Option<usize>, forward: bool) -> Option<usize> {
        let stops: Vec<usize> = self.within(self.scopes).collect();
        let count = stops.len();
        let from = stops.iter().position(|at| Some(*at) == from);
        let to = match (from, forward) {
            _ if count == 0 => return None,
            (None, true) => 0,
            (None, false) => count - 1,
            (Some(at), true) => (at + 1) % count,
            (Some(at), false) => (at + count - 1) % count,
        };
        Some(stops[to])
    }
}

/// Gives the focus to the part `to` and takes it from every other.
struct Give {
    to: Option<usize>,
    at: usize,
}

impl Operation for Give {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if self.to == Some(self.at) {
            if !state.is_focused() {
                state.focus();
            }
        } else if state.is_focused() {
            state.unfocus();
        }
        self.at += 1;
    }
}

/// Selects the words of the field `of`.
struct Select {
    of: usize,
    at: usize,
}

impl Operation for Select {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text_input(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn TextInput) {
        if self.of == self.at {
            state.select_all();
        }
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, _state: &mut dyn Focusable) {
        self.at += 1;
    }
}

/// The window or a layer over it, for the wrapper: the same keys do the same in both.
trait Ground<M> {
    fn walk(&mut self, operation: &mut dyn Operation);

    fn send(&mut self, event: &Event, shell: &mut Shell<'_, M>);
}

fn look<M>(ground: &mut dyn Ground<M>) -> Look {
    let mut look = Look::default();
    ground.walk(&mut look);
    look
}

/// Moves the focus to the part `to` of what `seen` saw.
fn give<M>(ground: &mut dyn Ground<M>, seen: &Look, to: Option<usize>) {
    ground.walk(&mut Give { to, at: 0 });
    let Some((of, stop)) = to.and_then(|to| Some((to, seen.stops.get(to)?))) else {
        return;
    };
    if stop.focused {
        return;
    }
    if stop.typed {
        ground.walk(&mut Select { of, at: 0 });
    }
    reveal(ground);
}

/// Scrolls to the part with the focus.
fn reveal<M>(ground: &mut dyn Ground<M>) {
    let mut step: Box<dyn Operation> = Box::new(super::reveal::<()>());
    loop {
        ground.walk(&mut *step);
        match step.finish() {
            Outcome::Chain(next) => step = next,
            Outcome::None | Outcome::Some(()) => break,
        }
    }
}

/// The key `named` in place of the one of `event`.
fn instead(event: &Event, named: Named) -> Option<Event> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        physical_key,
        location,
        ..
    }) = event
    else {
        return None;
    };
    Some(Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(named),
        modified_key: Key::Named(named),
        physical_key: *physical_key,
        location: *location,
        modifiers: keyboard::Modifiers::empty(),
        text: None,
        repeat: false,
    }))
}

impl Kept {
    /// The part of `level` that gets the focus back.
    fn lost(&self, level: Level) -> Option<usize> {
        (self.back.iter())
            .find(|(of, _)| *of == level)
            .map(|(_, at)| *at)
    }

    /// Answers `event` in the window (`depth` 0) or in the layer number `depth` over it; the topmost
    /// layer hears first, the window last.
    fn hear<M>(
        &mut self,
        ground: &mut dyn Ground<M>,
        depth: usize,
        event: &Event,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, M>,
    ) {
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                // Under a layer the window has no cursor.
                let clicked = cursor.position().or(self.clicked);
                *self = Self {
                    clicked,
                    ..Self::default()
                };
            }
            Event::Window(window::Event::RedrawRequested(_)) if self.keys => {
                if self.settle(ground, depth) {
                    shell.invalidate_layout();
                    shell.request_redraw();
                }
            }
            _ => {}
        }
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(named),
            modifiers,
            repeat,
            ..
        }) = event
        else {
            if matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. })) {
                self.keys = true;
                self.pressed = false;
            }
            ground.send(event, shell);
            return;
        };
        self.keys = true;
        self.pressed = false;
        // The layer closes, whatever in it has the focus: a part would give up its own first.
        let seen = look(ground);
        if *named == Named::Escape && depth > 0 && seen.scopes > 0 {
            give(ground, &seen, None);
        }
        let typed = seen.stops.iter().any(|stop| stop.focused && stop.typed);
        ground.send(event, shell);
        let plain = !modifiers.control() && !modifiers.alt() && !modifiers.logo();
        if *named == Named::Space
            && plain
            && !repeat
            && !shell.is_event_captured()
            && !shell.is_layout_invalid()
            && let Some(enter) = instead(event, Named::Enter)
        {
            ground.send(&enter, shell);
        }
        if shell.is_event_captured() {
            self.pressed = match named {
                Named::Enter | Named::Space => !typed,
                Named::ArrowDown => !typed || modifiers.alt(),
                _ => false,
            };
            // The part may have moved its stop, as a tree goes from row to row.
            let moves = matches!(
                named,
                Named::ArrowUp
                    | Named::ArrowDown
                    | Named::ArrowLeft
                    | Named::ArrowRight
                    | Named::Home
                    | Named::End
            );
            if moves && !shell.is_layout_invalid() {
                reveal(ground);
                shell.invalidate_layout();
            }
            shell.request_redraw();
            return;
        }
        // A part that has changed is not laid out yet, and there is nowhere to go in it.
        if *named != Named::Tab || !plain || shell.is_layout_invalid() {
            return;
        }
        if depth > 0 && seen.scopes == 0 {
            // A list of choices, a tip: it goes away, and the key goes on to what is under it.
            let mut said = Vec::new();
            let mut own = Shell::new(&mut said);
            if let Some(escape) = instead(event, Named::Escape) {
                ground.send(&escape, &mut own);
            }
            if own.is_layout_invalid() {
                shell.invalidate_layout();
            }
            if own.are_widgets_invalid() {
                shell.invalidate_widgets();
            }
            shell.request_redraw_at(own.redraw_request());
            for message in said {
                shell.publish(message);
            }
            return;
        }
        // A list that has just closed over its field still has its focus.
        let top = (depth, seen.scopes);
        let clicked = self.clicked.take();
        let from = (seen.focused(seen.scopes))
            .or_else(|| self.lost(top))
            .or_else(|| seen.under(clicked?));
        self.back.retain(|(of, _)| *of != top);
        let to = seen.next(from, !modifiers.shift());
        if to.is_none() && seen.scopes == 0 {
            return;
        }
        give(ground, &seen, to);
        shell.capture_event();
        shell.invalidate_layout();
        shell.request_redraw();
    }

    /// Puts the focus where the frame has it: in the topmost scope that takes it, and back in the
    /// one below when that has closed. Whether it has moved.
    fn settle<M>(&mut self, ground: &mut dyn Ground<M>, depth: usize) -> bool {
        let seen = look(ground);
        self.layers = self.layers.max(depth);
        let (mut to, mut moved) = (None, false);
        for scope in (0..=seen.scopes).rev() {
            let level = (depth, scope);
            let now = seen.focused(scope);
            if self.held {
                if let Some(at) = now {
                    self.back.push((level, at));
                    moved = true;
                }
                continue;
            }
            // A dialog in the window leaves nothing under it to press, whoever opened it.
            let takes = scope > 0 && (depth == 0 || self.pressed);
            let back = (self.lost(level))
                .filter(|at| seen.stops.get(*at).is_some_and(|stop| stop.scope == scope));
            to = match now {
                Some(at) => Some(at),
                None if back.is_some() => back,
                None if takes => seen.first(scope),
                None => None,
            };
            moved |= to != now;
            self.held = to.is_some() || takes;
            if self.held {
                self.back.retain(|(of, _)| *of != level);
            }
        }
        if moved {
            give(ground, &seen, to);
        }
        if depth == 0 {
            let layers = std::mem::take(&mut self.layers);
            self.held = false;
            self.back.retain(|((of, scope), _)| {
                if *of == 0 {
                    *scope <= seen.scopes
                } else {
                    *of <= layers
                }
            });
        }
        moved
    }
}

struct Keyboard<'a, M> {
    content: Element<'a, M>,
}

struct Page<'p, 'a, 'l, M> {
    content: &'p mut Element<'a, M>,
    tree: &'p mut Tree,
    layout: Layout<'l>,
    cursor: mouse::Cursor,
    renderer: &'p iced::Renderer,
    clipboard: &'p mut dyn Clipboard,
    viewport: &'p Rectangle,
}

impl<M> Ground<M> for Page<'_, '_, '_, M> {
    fn walk(&mut self, operation: &mut dyn Operation) {
        self.content.as_widget_mut().operate(
            self.tree,
            self.layout,
            self.renderer,
            &mut Walk(operation, Hears::Every),
        );
    }

    fn send(&mut self, event: &Event, shell: &mut Shell<'_, M>) {
        self.content.as_widget_mut().update(
            self.tree,
            event,
            self.layout,
            self.cursor,
            self.renderer,
            self.clipboard,
            shell,
            self.viewport,
        );
    }
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Keyboard<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept::default())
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
        let mut page = Page {
            content: &mut self.content,
            tree: &mut tree.children[0],
            layout,
            cursor,
            renderer,
            clipboard,
            viewport,
        };
        (tree.state.downcast_mut::<Kept>()).hear(&mut page, 0, event, cursor, shell);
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
        let content = self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )?;
        Some(overlay::Element::new(Box::new(Above {
            content,
            kept: tree.state.downcast_mut::<Kept>(),
            depth: 1,
        })))
    }
}

/// A layer over the window, and those over it.
struct Above<'b, M> {
    content: overlay::Element<'b, M, iced::Theme, iced::Renderer>,
    kept: &'b mut Kept,
    /// How many layers there are up to this one.
    depth: usize,
}

struct Layer<'p, 'b, 'l, M> {
    content: &'p mut overlay::Element<'b, M, iced::Theme, iced::Renderer>,
    layout: Layout<'l>,
    cursor: mouse::Cursor,
    renderer: &'p iced::Renderer,
    clipboard: &'p mut dyn Clipboard,
}

impl<M> Ground<M> for Layer<'_, '_, '_, M> {
    fn walk(&mut self, operation: &mut dyn Operation) {
        self.content.as_overlay_mut().operate(
            self.layout,
            self.renderer,
            &mut Walk(operation, Hears::Every),
        );
    }

    fn send(&mut self, event: &Event, shell: &mut Shell<'_, M>) {
        self.content.as_overlay_mut().update(
            event,
            self.layout,
            self.cursor,
            self.renderer,
            self.clipboard,
            shell,
        );
    }
}

impl<M> overlay::Overlay<M, iced::Theme, iced::Renderer> for Above<'_, M> {
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        self.content.as_overlay_mut().layout(renderer, bounds)
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.content
            .as_overlay()
            .draw(renderer, theme, style, layout, cursor);
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_overlay_mut()
            .operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
    ) {
        let mut layer = Layer {
            content: &mut self.content,
            layout,
            cursor,
            renderer,
            clipboard,
        };
        (self.kept).hear(&mut layer, self.depth, event, cursor, shell);
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content
            .as_overlay()
            .mouse_interaction(layout, cursor, renderer)
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &iced::Renderer,
    ) -> Option<overlay::Element<'c, M, iced::Theme, iced::Renderer>> {
        let content = self.content.as_overlay_mut().overlay(layout, renderer)?;
        Some(overlay::Element::new(Box::new(Above {
            content,
            kept: &mut *self.kept,
            depth: self.depth + 1,
        })))
    }

    fn index(&self) -> f32 {
        self.content.as_overlay().index()
    }
}

#[cfg(test)]
mod tests {
    use iced::keyboard::Modifiers;
    use iced::widget::{column, stack};

    use super::*;
    use crate::parts::field::field;
    use crate::parts::popover::popover;
    use crate::parts::select::select;
    use crate::parts::surface::modal;
    use crate::parts::word::word;
    use crate::testing::touch::{
        Step, key, key_with, live, moved, press, release, run_taken, typed,
    };

    const ROOM: Size = Size::new(300.0, 300.0);
    const AWAY: Point = Point::new(290.0, 290.0);

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Key(&'static str),
        Dialog(bool),
        Words(String),
        Took(&'static str),
    }

    fn button(words: &'static str) -> Element<'static, Msg> {
        word(words).on_press(Msg::Key(words)).into()
    }

    /// The keys, one letter each: Tab, Shift + Tab as `b`, Enter, Space, Esc, ↓ as `d`.
    fn keys(line: &str) -> Vec<Step> {
        let one = |letter| match letter {
            'T' => key(AWAY, Named::Tab),
            'b' => key_with(AWAY, Named::Tab, Modifiers::SHIFT),
            'E' => key(AWAY, Named::Enter),
            'S' => key(AWAY, Named::Space),
            'x' => key(AWAY, Named::Escape),
            'd' => key(AWAY, Named::ArrowDown),
            other => typed(AWAY, &other.to_string()),
        };
        line.chars().map(one).collect()
    }

    /// The buttons that `steps` press in the window of `view`.
    fn says(view: impl Fn() -> Element<'static, Msg>, steps: &[Step]) -> Vec<Msg> {
        live(&mut (), |()| view(), |(), _| {}, ROOM, steps)
    }

    fn pressed(names: &[&'static str]) -> Vec<Msg> {
        names.iter().map(|name| Msg::Key(name)).collect()
    }

    fn three() -> Element<'static, Msg> {
        column![button("A"), word("Off"), button("B"), button("C")].into()
    }

    /// Tab goes over what can be pressed, round the ends; Enter and Space press it.
    #[test]
    fn tab_goes_round_and_enter_and_space_press() {
        let page = || keyboard(three());
        assert_eq!(
            says(page, &keys("TETSTETE")),
            pressed(&["A", "B", "C", "A"])
        );
        assert_eq!(says(page, &keys("bEbE")), pressed(&["C", "B"]));
        assert_eq!(says(page, &keys("TxE")), [], "Esc takes the focus off");
        let mut steps = keys("T");
        steps.extend([press(AWAY), release(AWAY)]);
        steps.extend(keys("E"));
        assert_eq!(says(page, &steps), [], "so does a press of the mouse");
    }

    /// After a press of the mouse Tab goes on from the part that was pressed, in a scroll area too.
    #[test]
    fn tab_goes_on_from_the_press() {
        use iced::widget::scrollable;
        let page = || {
            let rows = ["1", "2", "3", "4", "5", "6"].map(button);
            keyboard(column![button("A"), scrollable(column(rows)).height(60)])
        };
        let row = crate::form::Size::Md.button().height;
        let second = Point::new(10.0, row * 2.5);
        let mut steps = vec![moved(second), press(second), release(second)];
        steps.extend(keys("TE"));
        assert_eq!(says(page, &steps), pressed(&["2", "3"]));
        let mut steps = vec![crate::testing::touch::wheel(second, -1.0)];
        steps.extend([press(second), release(second)]);
        steps.extend(keys("TE"));
        let said = says(page, &steps);
        let number = |said: &Msg| match said {
            Msg::Key(name) => name.parse::<u32>().expect("a row"),
            other => panic!("{other:?}"),
        };
        assert_eq!(number(&said[1]), number(&said[0]) + 1);
        assert_ne!(said[0], Msg::Key("2"), "it was scrolled");
    }

    /// The window without the wrapper has no keyboard at all.
    #[test]
    fn it_is_off_without_the_wrapper() {
        assert_eq!(says(three, &keys("TETE")), []);
    }

    /// What only a mouse pressed before is a stop as in a browser: a link, one in a text, a row of a
    /// list, the arrow and the head of a fold.
    fn links() -> Element<'static, Msg> {
        use crate::parts::fold::{fold, head};
        use crate::parts::link::{bare_button, link_button};
        use crate::parts::list_row::list_row;
        use crate::parts::prose::{paragraph, run};
        let say = Msg::Key;
        column![
            link_button("link", 12.0, say("link")),
            paragraph([
                run("one").link(say("one")),
                run(" and "),
                run("two").link(say("two"))
            ]),
            list_row("row").on_press(say("row")),
            fold(word("x"), word("y"), false).on_toggle(move |to| {
                say(match (to.open, to.all) {
                    (true, false) => "open",
                    (true, true) => "open all",
                    _ => "shut",
                })
            }),
            head("group", true).on_press(say("group")),
            crate::focus::press(bare_button("bare", say("in")), Some(say("bare")), 4.0),
        ]
        .into()
    }

    #[test]
    fn a_link_and_a_row_are_stops() {
        assert_eq!(
            says(|| keyboard(links()), &keys("TETETSTETETETETE")),
            pressed(&["link", "one", "two", "row", "open", "group", "bare", "link"])
        );
    }

    /// An application that moves the focus itself has the chain it had: only what it put into it.
    #[test]
    fn a_quiet_stop_is_for_the_wrapper_only() {
        assert_eq!(stops(links()), (1, 7), "loud is the one it put in itself");
    }

    /// How many stops of `view` an application's own walk meets, and how many the wrapper does.
    fn stops(view: Element<'static, Msg>) -> (usize, usize) {
        struct Count(usize);
        impl Operation for Count {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
            fn focusable(&mut self, _: Option<&Id>, _: Rectangle, _: &mut dyn Focusable) {
                self.0 += 1;
            }
        }
        use iced_test::runtime::user_interface::{Cache, UserInterface};
        let mut renderer = crate::testing::renderer("tiny-skia").expect("tiny-skia");
        let mut ui = UserInterface::build(view, ROOM, Cache::default(), &mut renderer);
        let (mut own, mut every) = (Count(0), Count(0));
        ui.operate(&renderer, &mut own);
        ui.operate(&renderer, &mut Walk(&mut every, Hears::Every));
        (own.0, every.0)
    }

    /// What nobody took goes on to the application, but for Tab.
    #[test]
    fn keys_of_the_application_go_on() {
        let taken = |line: &str| run_taken(keyboard(three()), ROOM, &keys(line)).1;
        assert_eq!(taken("SExa"), [false; 4]);
        assert_eq!(taken("TaS"), [true, false, true]);
        let nothing = keyboard::<Msg>(column![]);
        assert_eq!(run_taken(nothing, ROOM, &keys("T")).1, [false]);
    }

    fn with_popover() -> Element<'static, Msg> {
        let filters = || column![button("One"), button("Two")].into();
        keyboard(column![
            button("A"),
            popover(word("Filter").opens(), filters),
            button("B"),
        ])
    }

    /// A popover opened with a key has the focus, keeps Tab, and gives the focus back with one Esc.
    #[test]
    fn a_popover_takes_the_focus_and_gives_it_back() {
        assert_eq!(
            says(with_popover, &keys("TTEETETE")),
            pressed(&["One", "Two", "One"])
        );
        assert_eq!(
            says(with_popover, &keys("TTSTxTE")),
            pressed(&["B"]),
            "Tab goes on from the anchor"
        );
        assert_eq!(says(with_popover, &keys("TTExEE")), pressed(&["One"]));
        // Opened with the mouse it leaves the focus alone until Tab.
        let anchor = Point::new(20.0, 36.0);
        let mut steps = vec![moved(anchor), press(anchor), release(anchor)];
        steps.extend(keys("ETE"));
        assert_eq!(says(with_popover, &steps), pressed(&["One"]));
    }

    /// Under a dialog nothing is pressed; it has the focus when it opens, and the part that opened it
    /// has it after.
    #[test]
    fn a_dialog_holds_the_focus() {
        let talk = |steps: &[Step]| {
            live(
                &mut false,
                |open| {
                    let page = column![
                        button("A"),
                        word("Ask").on_press(Msg::Dialog(true)),
                        button("B"),
                    ];
                    let dialog = column![button("Yes"), word("No").on_press(Msg::Dialog(false))];
                    let window = stack![page].push(open.then(|| modal(dialog)));
                    keyboard(window)
                },
                |open, message| {
                    if let Msg::Dialog(to) = message {
                        *open = *to;
                    }
                },
                ROOM,
                steps,
            )
        };
        let (open, shut) = (Msg::Dialog(true), Msg::Dialog(false));
        let yes = Msg::Key("Yes");
        assert_eq!(
            talk(&keys("TTEETTE")),
            [open.clone(), yes.clone(), yes],
            "Tab goes round in it"
        );
        assert_eq!(
            talk(&keys("TTETEE")),
            [open.clone(), shut.clone(), open.clone()],
            "the focus is back where it was"
        );
        assert_eq!(talk(&keys("TTETETE")), [open, shut, Msg::Key("B")]);
    }

    /// Tab closes a list of choices and goes on from its field.
    #[test]
    fn tab_closes_a_list_and_goes_on() {
        let view = || {
            let list = select(["Ash", "Oak"], Some("Ash")).on_select(Msg::Took);
            keyboard(column![list, button("B")])
        };
        assert_eq!(says(view, &keys("TETE")), pressed(&["B"]));
        assert_eq!(says(view, &keys("TSdE")), [Msg::Took("Oak")]);
        assert_eq!(says(view, &keys("TSxTE")), pressed(&["B"]));
    }

    /// Tab selects the words of a field: what is typed takes their place.
    #[test]
    fn tab_selects_the_words_of_a_field() {
        let view = || keyboard(column![button("A"), field("", "old").on_input(Msg::Words)]);
        assert_eq!(says(view, &keys("TTn")), [Msg::Words("n".into())]);
        assert_eq!(
            says(view, &keys("TTS")),
            [],
            "Space is a letter there, and has no text here"
        );
    }

    /// A dropdown is a stop for the wrapper only, and ↓ opens it as Enter does; its menu has the keys.
    #[test]
    fn a_menu_under_a_button_opens_with_the_keys() {
        use crate::parts::menu::{self, Entry};
        let view = || -> Element<'static, Msg> {
            let entries = ["One", "Two"].map(|name| Entry::item(name, "", Msg::Took(name)));
            let more = menu::dropdown(word("More").opens(), entries.to_vec());
            column![button("A"), more, button("B")].into()
        };
        let page = || keyboard(view());
        assert_eq!(says(page, &keys("TTTE")), pressed(&["B"]), "one stop");
        for open in ["E", "S", "d"] {
            let line = format!("TT{open}dE");
            assert_eq!(says(page, &keys(&line)), [Msg::Took("Two")], "{open}");
        }
        assert_eq!(says(page, &keys("TTExTE")), pressed(&["B"]));
        assert_eq!(stops(view()), (2, 3), "an application's own Tab passes it");
    }

    /// A scope of the application's own, with the part it begins with.
    #[test]
    fn a_scope_begins_where_it_says() {
        let view = || {
            let last = super::super::press_with(
                crate::text::label("Last", 14.0),
                Some(Msg::Key("Last")),
                4.0,
                Some(AUTOFOCUS),
                false,
            );
            keyboard(column![button("A"), scope(column![button("First"), last])])
        };
        // Any key shows that the person is at the keyboard.
        assert_eq!(
            says(view, &keys("qEEbE")),
            pressed(&["Last", "Last", "First"])
        );
    }

    /// Whatever the mouse presses in a part of the catalogue, Tab comes to: to itself, or to the group
    /// or the row it is in.
    #[test]
    fn what_is_pressed_has_a_stop() {
        use iced_test::runtime::user_interface::{Cache, UserInterface};

        use crate::meaning::Role;
        use crate::testing::catalog;

        #[derive(Default)]
        struct Stops(Vec<Rectangle>);
        impl Operation for Stops {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
            fn focusable(&mut self, _: Option<&Id>, bounds: Rectangle, _: &mut dyn Focusable) {
                self.0.push(bounds);
            }
        }

        // Held open by the picture, and not pressed; the points of a graph go with the mouse only; a
        // head with nothing under it; a menu has keys of its own.
        const NOT: [(&str, &str); 5] = [
            ("popover", "Filter"),
            ("plot", "Knee"),
            ("plot", "Peak"),
            ("device", "Plain voice"),
            ("menu", "Favourite"),
        ];
        let mut missed = Vec::new();
        for part in catalog::CATALOG {
            let size = catalog::sheet_size(part);
            let mut renderer = crate::testing::renderer("tiny-skia").expect("tiny-skia");
            let mut ui =
                UserInterface::build(catalog::sheet(part), size, Cache::default(), &mut renderer);
            let mut stops = Stops::default();
            ui.operate(&renderer, &mut Walk(&mut stops, Hears::Every));
            drop(ui);
            for one in crate::testing::parts(catalog::sheet(part), size) {
                let what = &one.meaning;
                let pressed = matches!(
                    what.role,
                    Role::Button
                        | Role::Toggle
                        | Role::CheckBox
                        | Role::Radio
                        | Role::Tab
                        | Role::Slider
                        | Role::TextInput
                        | Role::SpinButton
                        | Role::Option
                );
                let place = one.bounds;
                let within = |stop: &Rectangle| {
                    place.contains(stop.center()) || stop.contains(place.center())
                };
                let known = NOT.contains(&(part.name, what.name.as_str()));
                if pressed && !known && !what.state.disabled && !stops.0.iter().any(within) {
                    missed.push(format!("{}: {:?} {:?}", part.name, what.role, what.name));
                }
            }
        }
        assert_eq!(missed, Vec::<String>::new());
    }
}
