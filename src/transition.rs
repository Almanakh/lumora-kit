//! `transition-colors`: a part that changes state does not jump to the new colours, it goes there
//! over [`scale::DURATION_150`] along [`scale::EASE_OUT`], as a button with `transition-colors
//! duration-150` does in a browser.
//!
//! A part keeps a [`Fade`] in its widget state and asks it for the [`Between`] of the status it is
//! in now. `Between` gives a colour (or a number) as the mix of what the part draws in the status
//! it comes from and in the one it goes to: the part describes its colours per status, as before,
//! and this module is the only place that knows about time. The mix is made in OKLab, like
//! `color-mix(in oklab, …)`, and a colour with no opacity takes the other one's hue.
//!
//! With reduced motion (`scheme::Prefers::reduced_motion`) a part is in its status at once. A part
//! shown in a status without a mouse (`.status(…)` of the catalog) does not fade: it is
//! [`Between::still`].

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget, overlay};
use iced::widget::button;
use iced::{
    Background, Color, Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse,
    window,
};

use crate::motion;
use crate::oklch;
use crate::standard::scale;
use crate::state::Status;

/// How long a colour takes to change (`transition-duration: 150ms`).
pub(crate) const DURATION: Duration = scale::DURATION_150;
/// Along which curve a colour changes (`transition-timing-function: ease-out`).
pub(crate) const EASE: [f32; 4] = scale::EASE_OUT;

/// The status a part is in and the one before it, with the time of the change. It sits in the
/// widget state of a part; asking it takes `&self`, so a `draw` may do it too.
#[derive(Debug, Default, Clone)]
pub struct Fade {
    seen: Cell<Option<Seen>>,
}

#[derive(Debug, Clone, Copy)]
struct Seen {
    from: Status,
    to: Status,
    /// When the way from `from` to `to` began; with a reversed way, a moment before now.
    at: Instant,
}

impl Seen {
    fn progress(self) -> f32 {
        if self.from == self.to {
            return 1.0;
        }
        // The ends are exact: the curve is searched for, and its start is not quite 0.
        match motion::progress(self.at, DURATION, EASE) {
            share if share < 1e-3 => 0.0,
            share if share > 1.0 - 1e-3 => 1.0,
            share => share,
        }
    }
}

impl Fade {
    /// The part is in `status` now: where its colours are on the way from the status it was in.
    /// The first question, and any question with reduced motion, finds the part already there.
    pub fn observe(&self, status: Status) -> Between {
        if !motion::enabled() {
            self.seen.set(None);
            return Between::still(status);
        }
        let now = motion::now();
        let Some(seen) = self.seen.get() else {
            self.seen.set(Some(Seen {
                from: status,
                to: status,
                at: now,
            }));
            return Between::still(status);
        };
        if seen.to == status {
            return Between::of(seen);
        }
        let shown = seen.progress();
        let next = if status == seen.from && shown < 1.0 {
            // Back on the way it came: the colours are `shown` of the way to `to`, so it starts
            // `1 - shown` of the way back, not from the end.
            Seen {
                from: seen.to,
                to: status,
                at: now.checked_sub(started(1.0 - shown)).unwrap_or(now),
            }
        } else {
            Seen {
                from: seen.to,
                to: status,
                at: now,
            }
        };
        self.seen.set(Some(next));
        Between::of(next)
    }

    /// Whether the colours are still on their way: the part wants another frame.
    pub fn running(&self) -> bool {
        motion::enabled()
            && self.seen.get().is_some_and(|seen| {
                seen.from != seen.to && motion::since(seen.at) < crate::standard::duration(DURATION)
            })
    }
}

/// How long the curve takes to reach `share` of the way: the inverse of [`EASE`]. The curve only
/// goes up, so the middle of a search finds it.
fn started(share: f32) -> Duration {
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..24 {
        let middle = (low + high) / 2.0;
        if motion::bezier(crate::standard::ease(EASE), middle) < share {
            low = middle;
        } else {
            high = middle;
        }
    }
    crate::standard::duration(DURATION).mul_f32((low + high) / 2.0)
}

/// Where a part is between two statuses: `progress` is 0 in `from` and 1 in `to`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Between {
    /// The status it comes from.
    pub from: Status,
    /// The status it goes to.
    pub to: Status,
    /// How far it has gone, after the curve: 0 to 1.
    pub progress: f32,
}

impl Between {
    /// A part that is in `status` and is not going anywhere.
    pub const fn still(status: Status) -> Self {
        Self {
            from: status,
            to: status,
            progress: 1.0,
        }
    }

    fn of(seen: Seen) -> Self {
        Self {
            from: seen.from,
            to: seen.to,
            progress: seen.progress(),
        }
    }

    /// Whether it is where it goes.
    pub fn is_still(self) -> bool {
        self.from == self.to || self.progress >= 1.0
    }

    /// The status it goes to, which is the one it is in.
    pub const fn status(self) -> Status {
        self.to
    }

    /// The colour of a part that has `at(status)` in each status: the mix of the two.
    pub fn colour(self, at: impl Fn(Status) -> Color) -> Color {
        let to = at(self.to);
        if self.is_still() {
            return to;
        }
        mix(at(self.from), to, self.progress)
    }

    /// A number (opacity, strength) that is `at(status)` in each status: the mix of the two.
    pub fn level(self, at: impl Fn(Status) -> f32) -> f32 {
        let to = at(self.to);
        if self.is_still() {
            return to;
        }
        let from = at(self.from);
        from + (to - from) * self.progress
    }
}

/// `from` moved toward `to` by `share` in OKLab, opacity included. A colour with no opacity has no
/// hue of its own: the other one's is taken, so a plate fading in does not go through black.
pub fn mix(from: Color, to: Color, share: f32) -> Color {
    // The ends are the colours themselves, not their trip through OKLab.
    if share <= 0.0 {
        return from;
    }
    if share >= 1.0 {
        return to;
    }
    let a = from.a + (to.a - from.a) * share;
    let rgb = if from.a <= f32::EPSILON {
        to
    } else if to.a <= f32::EPSILON {
        from
    } else {
        oklch::mix(from, to, share)
    };
    Color { a, ..rgb }
}

// ---------------------------------------------------------------------------------------------
// The buttons of iced: a style says its colours per status, the wrapper keeps the time.
// ---------------------------------------------------------------------------------------------

thread_local! {
    /// The fade of the wrapper whose content is being drawn now.
    static DRAWING: RefCell<Option<Rc<Fade>>> = const { RefCell::new(None) };
}

/// The style of an iced button for `status`, between the colours of the statuses it is passing
/// when the button sits in [`watch`]: `style` says the colours of one [`Status`] and this mixes
/// the two ends. Outside a [`watch`] it is `style` of the status itself.
pub fn button_style(
    status: button::Status,
    style: impl Fn(Status) -> button::Style,
) -> button::Style {
    let to = Status::from(status);
    let Some(fade) = DRAWING.with(|drawing| drawing.borrow().clone()) else {
        return style(to);
    };
    let between = fade.observe(to);
    if between.is_still() {
        return style(to);
    }
    let (from, to) = (style(between.from), style(between.to));
    let share = between.progress;
    let near = if share < 0.5 { &from } else { &to };
    button::Style {
        background: match (from.background, to.background) {
            (Some(Background::Color(a)), Some(Background::Color(b))) => {
                Some(Background::Color(mix(a, b, share)))
            }
            (None, Some(Background::Color(b))) => {
                Some(Background::Color(mix(Color::TRANSPARENT, b, share)))
            }
            (Some(Background::Color(a)), None) => {
                Some(Background::Color(mix(a, Color::TRANSPARENT, share)))
            }
            _ => near.background,
        },
        text_color: mix(from.text_color, to.text_color, share),
        border: iced::Border {
            color: mix(from.border.color, to.border.color, share),
            ..to.border
        },
        shadow: iced::Shadow {
            color: mix(from.shadow.color, to.shadow.color, share),
            offset: from.shadow.offset + (to.shadow.offset - from.shadow.offset) * share,
            blur_radius: from.shadow.blur_radius
                + (to.shadow.blur_radius - from.shadow.blur_radius) * share,
        },
        ..to
    }
}

/// Puts `content` (a button of iced styled through [`button_style`]) in a box that keeps the time
/// of its colours: they go from one status to the next over `DURATION` instead of jumping.
pub fn watch<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    Element::new(Watch {
        content: content.into(),
    })
}

struct Watch<'a, M> {
    content: Element<'a, M>,
}

#[derive(Default)]
struct Watching {
    fade: Rc<Fade>,
    /// Whether the mouse was over the content at the last event.
    over: bool,
    /// The mouse arrived or left: the draw after the next starts the colours, and one more frame
    /// has to follow it.
    started: bool,
}

impl<M> Widget<M, Theme, Renderer> for Watch<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Watching>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Watching::default())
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
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let node = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        layout::Node::with_children(node.size(), vec![node])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(child) = layout.children().next() {
            self.content
                .as_widget_mut()
                .operate(&mut tree.children[0], child, renderer, operation);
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
        let Some(child) = layout.children().next() else {
            return;
        };
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            child,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        let watching = tree.state.downcast_mut::<Watching>();
        let over = cursor.is_over(layout.bounds());
        if over != watching.over {
            watching.over = over;
            watching.started = true;
            shell.request_redraw();
        }
        if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
            // The draw that follows the change starts the colours; the frame after it has to be
            // asked for from here, as a draw cannot ask.
            if std::mem::take(&mut watching.started) || watching.fade.running() {
                shell.request_redraw();
            }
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
        layout
            .children()
            .next()
            .map_or_else(Default::default, |child| {
                self.content.as_widget().mouse_interaction(
                    &tree.children[0],
                    child,
                    cursor,
                    viewport,
                    renderer,
                )
            })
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
        let Some(child) = layout.children().next() else {
            return;
        };
        let fade = Rc::clone(&tree.state.downcast_ref::<Watching>().fade);
        let before = DRAWING.with(|drawing| drawing.replace(Some(fade)));
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            child,
            cursor,
            viewport,
        );
        DRAWING.with(|drawing| *drawing.borrow_mut() = before);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        let child = layout.children().next()?;
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            child,
            renderer,
            viewport,
            translation,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Color = Color {
        r: 0.8,
        g: 0.1,
        b: 0.1,
        a: 1.0,
    };
    const BLUE: Color = Color {
        r: 0.1,
        g: 0.1,
        b: 0.8,
        a: 1.0,
    };

    fn paint(status: Status) -> Color {
        if status.is_hovered() { BLUE } else { RED }
    }

    fn close(a: Color, b: Color) -> bool {
        (a.r - b.r).abs() < 1e-3
            && (a.g - b.g).abs() < 1e-3
            && (a.b - b.b).abs() < 1e-3
            && (a.a - b.a).abs() < 1e-3
    }

    #[test]
    fn the_first_look_is_where_the_part_is() {
        let fade = Fade::default();
        let between = fade.observe(Status::Rest);
        assert!(between.is_still());
        assert!(close(between.colour(paint), RED));
        assert!(!fade.running());
    }

    /// On a clock that stands still: at the start the old colour, at a moment the mix in OKLab by
    /// the curve, after the duration the new colour.
    #[test]
    fn a_colour_goes_along_ease_out_in_oklab() {
        motion::freeze_now();
        let fade = Fade::default();
        fade.observe(Status::Rest);
        let start = fade.observe(Status::Hover);
        assert!(close(start.colour(paint), RED), "starts as it was");
        assert!(fade.running());
        motion::advance(crate::standard::duration(DURATION) / 2);
        let half = fade.observe(Status::Hover);
        let share = motion::bezier(EASE, 0.5);
        assert!((half.progress - share).abs() < 1e-3);
        assert!(close(half.colour(paint), oklch::mix(RED, BLUE, share)));
        assert!(half.progress > 0.5, "ease-out is ahead at half the time");
        motion::advance(crate::standard::duration(DURATION));
        let end = fade.observe(Status::Hover);
        assert!(end.is_still());
        assert!(close(end.colour(paint), BLUE));
        assert!(!fade.running());
        motion::freeze(None);
    }

    /// The mouse leaves half way: the colours turn back from where they are, they do not jump.
    #[test]
    fn a_turn_back_starts_from_the_colour_it_is_at() {
        motion::freeze_now();
        let fade = Fade::default();
        fade.observe(Status::Rest);
        fade.observe(Status::Hover);
        motion::advance(crate::standard::duration(DURATION) / 3);
        let before = fade.observe(Status::Hover).colour(paint);
        let after = fade.observe(Status::Rest).colour(paint);
        assert!(close(before, after), "{before:?} against {after:?}");
        motion::advance(crate::standard::duration(DURATION) * 2);
        assert!(close(fade.observe(Status::Rest).colour(paint), RED));
        motion::freeze(None);
    }

    #[test]
    fn reduced_motion_changes_at_once() {
        motion::freeze_now();
        crate::testing::set_motion(false);
        let fade = Fade::default();
        fade.observe(Status::Rest);
        let between = fade.observe(Status::Hover);
        assert!(between.is_still());
        assert!(close(between.colour(paint), BLUE));
        assert!(!fade.running());
        crate::testing::set_motion(true);
        motion::freeze(None);
    }

    #[test]
    fn a_colour_with_no_opacity_fades_in_without_going_dark() {
        let clear = Color::TRANSPARENT;
        let mixed = mix(clear, BLUE, 0.5);
        assert!((mixed.a - 0.5).abs() < 1e-6);
        assert!(close(Color { a: 1.0, ..mixed }, Color { a: 1.0, ..BLUE }));
    }

    #[test]
    fn a_number_goes_the_same_way() {
        let between = Between {
            from: Status::Rest,
            to: Status::Hover,
            progress: 0.25,
        };
        let level = between.level(|status| if status.is_hovered() { 1.0 } else { 0.0 });
        assert!((level - 0.25).abs() < 1e-6);
    }
}
