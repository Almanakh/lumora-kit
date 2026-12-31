//! One stop of Tab for a part made of many (roving `tabindex`): Tab comes to the group, not to every
//! option of it, and the arrows go over the options.

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::keyboard::{self, Key, Modifiers, key::Named};
use iced::{Element, Event, Length, Padding, Rectangle, Size, Vector};

use super::State;

/// A group of options for [`roving`].
pub(crate) struct Group<M> {
    /// What choosing each option says, in their order; `None` — the option is switched off and the
    /// arrows pass it by.
    pub options: Vec<Option<M>>,
    /// The chosen one.
    pub at: Option<usize>,
    /// Corner of the ring around an option and its room outside the option's bounds.
    pub ring: (f32, Padding),
    /// Focused from the first frame, for showing the state in a catalog.
    pub focused: bool,
}

/// `content` lays out one child for each option of `group`. While the group has the focus the
/// arrows choose the next option and the one before, round the ends; Space chooses the first when
/// nothing is chosen yet. The ring goes around the chosen option.
pub(crate) fn roving<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    group: Group<M>,
) -> Element<'a, M> {
    let (corner, room) = group.ring;
    let ring = group.stands().map(|at| Ring::Child(at, room));
    let mut stop = stop(content, ring, corner);
    stop.focused = group.focused;
    stop.live = group.live();
    stop.on_key(move |key, modifiers| {
        let asked = group.asked(key).filter(|_| modifiers.is_empty());
        asked.and_then(|at| group.options[at].clone())
    })
    .into()
}

/// Where the ring of a stop is.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Ring {
    /// Around a child of the content, and so much outside it.
    Child(usize, Padding),
    /// In a place of the content.
    At(Rectangle),
}

/// `content` as one stop of Tab, with a ring of the corner `corner` around the part of it the keys
/// stand at.
pub(crate) fn stop<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    ring: Option<Ring>,
    corner: f32,
) -> Stop<'a, M> {
    Stop {
        content: content.into(),
        on_key: Box::new(|_, _| None),
        ring,
        corner,
        id: None,
        focused: false,
        live: true,
    }
}

/// What a key with these modifiers says.
type OnKey<'a, M> = Box<dyn Fn(&Key, Modifiers) -> Option<M> + 'a>;

/// See [`stop`].
#[must_use]
pub(crate) struct Stop<'a, M> {
    content: Element<'a, M>,
    on_key: OnKey<'a, M>,
    ring: Option<Ring>,
    corner: f32,
    id: Option<iced::widget::Id>,
    focused: bool,
    live: bool,
}

impl<'a, M> Stop<'a, M> {
    /// The keys it answers while it has the focus.
    pub(crate) fn on_key(mut self, say: impl Fn(&Key, Modifiers) -> Option<M> + 'a) -> Self {
        self.on_key = Box::new(say);
        self
    }

    /// The scope around it begins with it ([`AUTOFOCUS`](super::AUTOFOCUS)).
    pub(crate) fn first(mut self, first: bool) -> Self {
        self.id = first.then(|| iced::widget::Id::new(super::AUTOFOCUS));
        self
    }

    /// Switched off it is no stop.
    pub(crate) fn disabled(mut self, disabled: bool) -> Self {
        self.live = !disabled;
        self
    }
}

impl<'a, M: 'a> From<Stop<'a, M>> for Element<'a, M> {
    fn from(stop: Stop<'a, M>) -> Self {
        Element::new(stop)
    }
}

impl<M> Group<M> {
    /// Whether anything in it can be chosen.
    fn live(&self) -> bool {
        self.options.iter().any(Option::is_some)
    }

    /// The option the group stands at: the chosen one, or the first that can be chosen.
    fn stands(&self) -> Option<usize> {
        self.at
            .or_else(|| self.options.iter().position(Option::is_some))
    }

    /// The next option that can be chosen after the one the group stands at, or before it.
    fn next(&self, forward: bool) -> Option<usize> {
        let (from, count) = (self.stands()?, self.options.len());
        (1..count)
            .map(|step| {
                if forward {
                    (from + step) % count
                } else {
                    (from + count - step) % count
                }
            })
            .find(|at| self.options[*at].is_some())
    }

    /// The option `key` asks for.
    fn asked(&self, key: &Key) -> Option<usize> {
        match key {
            Key::Named(Named::ArrowDown | Named::ArrowRight) => self.next(true),
            Key::Named(Named::ArrowUp | Named::ArrowLeft) => self.next(false),
            Key::Named(Named::Space) if self.at.is_none() => self.stands(),
            _ => None,
        }
    }
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Stop<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            focused: self.focused,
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
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
        if self.live {
            let state = tree.state.downcast_mut::<State>();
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
                Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                    if let Some(message) = (self.on_key)(key, *modifiers) {
                        shell.publish(message);
                        shell.capture_event();
                        return;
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
        let place = match self.ring {
            _ if !tree.state.downcast_ref::<State>().focused => None,
            Some(Ring::Child(at, room)) => {
                (layout.children().nth(at)).map(|child| child.bounds().expand(room))
            }
            Some(Ring::At(place)) => {
                let corner = layout.bounds().position();
                Some(place + Vector::new(corner.x, corner.y))
            }
            None => None,
        };
        if let Some(place) = place {
            crate::chosen::paint_focus_ring(renderer, place, self.corner);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn group(options: [Option<u8>; 4], at: Option<usize>) -> Group<u8> {
        Group {
            options: options.to_vec(),
            at,
            ring: (0.0, Padding::ZERO),
            focused: false,
        }
    }

    /// The arrows go round the ends and past an option that is switched off.
    #[test]
    fn the_arrows_go_round_and_pass_by_what_is_switched_off() {
        let all = group([Some(0), None, Some(2), Some(3)], Some(0));
        assert_eq!(all.next(true), Some(2));
        assert_eq!(all.next(false), Some(3));
        let last = group([Some(0), None, Some(2), Some(3)], Some(3));
        assert_eq!(last.next(true), Some(0));
    }

    /// Nothing is chosen: the group stands at the first that can be, Space chooses it.
    #[test]
    fn space_chooses_the_first_when_nothing_is_chosen() {
        let none = group([None, Some(1), Some(2), None], None);
        let space = Key::Named(Named::Space);
        assert_eq!(none.stands(), Some(1));
        assert_eq!(none.asked(&space), Some(1));
        assert_eq!(none.asked(&Key::Named(Named::ArrowDown)), Some(2));
        let chosen = group([None, Some(1), Some(2), None], Some(1));
        assert_eq!(chosen.asked(&space), None, "it is chosen already");
        assert!(!group([None; 4], None).live());
    }
}
