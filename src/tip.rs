//! The hover tip of a kit button:
//! - by default ([`Side::Below`]) the tip's right edge lines up with the button's right edge,
//!   4 px below the button tray: the tip does not leave the window on the right as long as the
//!   button does not;
//! - if the left edge would come closer than 8 px to the window edge, the tip lines up its left
//!   edge with the button's left edge (a button near the left edge).
//!
//! When: like a tip in a browser, it opens after the mouse has rested on the button for [`DELAY`];
//! a button next to it that the mouse reaches within [`SKIP`] of the last tip closing opens its
//! tip at once, so a row of buttons does not make the person wait on each one. A press hides the
//! tip until the mouse has left the button.
//!
//! Look: the background of a button that is on, a `hair_strong` outline, a 0 6 18 shadow, small
//! text in the `t1` color. iced's `tooltip` can only be centered below its button, so this is a
//! separate widget: the same state scheme, its own placement.

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{self, Operation, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::widget::{container, text};
use std::cell::Cell;
use std::time::{Duration, Instant};

use iced::{Element, Event, Length, Point, Rectangle, Size, Vector, window};

use super::layer;
use super::motion;
use super::parts::surface;
use super::parts::tray::KEYS_PAD;
use super::standard::scale;

/// How long the mouse rests on a button before its tip opens.
pub const DELAY: Duration = scale::DURATION_500;
/// How soon after a tip has closed the next button's tip opens without the wait.
pub const SKIP: Duration = scale::DURATION_300;

thread_local! {
    /// When a tip of this window last closed, by the window clock.
    static CLOSED: Cell<Option<Instant>> = const { Cell::new(None) };
    /// How many tips of this window are open now.
    static OPEN: Cell<usize> = const { Cell::new(0) };
    /// Tests: tips open at once.
    #[cfg(any(test, feature = "testing"))]
    static HURRY: Cell<bool> = const { Cell::new(false) };
}

/// Tests: with `on`, the tips of this thread open as soon as the mouse is over their button, for
/// a test that looks at a tip and not at the wait for it.
#[cfg(any(test, feature = "testing"))]
pub fn hurry(on: bool) {
    HURRY.with(|hurry| hurry.set(on));
}

/// How long a tip waits now: [`DELAY`], and nothing in a test that hurries.
fn delay() -> Duration {
    #[cfg(any(test, feature = "testing"))]
    if HURRY.with(Cell::get) {
        return Duration::ZERO;
    }
    crate::standard::duration(DELAY)
}

/// Gap below the tray.
const BELOW_TRAY: f32 = 4.0;
/// Down from the button: the tray's padding around the button and the gap below it.
pub const BELOW: f32 = KEYS_PAD + BELOW_TRAY;
/// Gap between the button and a tip at its side ([`Side::Left`]).
pub(crate) const LEFT_GAP: f32 = 6.0;
/// Padding of the tip: 4 × 8 around a 16 px line.
const PAD: [f32; 2] = [4.0, 8.0];
/// Line height of a tip: 16. A container style has no line height, so the tip's words set it.
pub const LINE: text::LineHeight = text::LineHeight::Absolute(iced::Pixels(16.0));
/// Text size of the tip's words and key: the body size of the type scale.
pub const NAME: f32 = crate::standard::scale::TEXT_SM;

/// Where a tip goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Side {
    /// Below the button, right edge to its right edge.
    Below,
    /// Below the button, centered on it (such as a pill); near a window edge it moves inward.
    BelowCentre,
    /// Below the button, left edge to its left edge.
    BelowLeft,
    /// Left of the button, centered on it: in a column of rows by the right edge, a tip below would
    /// cover the button of the next row. With no room on the left it goes to the right.
    Left,
    /// Above the button, right edge to its right edge: for buttons at the bottom of the window,
    /// where a tip below would cover the status bar.
    /// With no room above it goes below, like [`Side::Below`].
    Above,
}

impl Side {
    /// Placement of the tip by the layer-at-anchor rule: side, button edge, gap.
    fn place(self) -> layer::Place {
        use layer::{Align, Place};
        match self {
            Self::Below => Place::new(layer::Side::Below, Align::End, BELOW),
            Self::BelowCentre => Place::new(layer::Side::Below, Align::Centre, BELOW),
            Self::BelowLeft => Place::new(layer::Side::Below, Align::Start, BELOW),
            Self::Left => Place::new(layer::Side::Left, Align::Centre, LEFT_GAP),
            Self::Above => Place::new(layer::Side::Above, Align::End, BELOW),
        }
    }
}

/// Top-left corner of a tip of size `tip` at button `button` in window `window`, by
/// [`layer::place`]: near a window edge the tip goes to the other side or the button's other edge.
pub fn place(button: Rectangle, tip: Size, window: Size, side: Side) -> Point {
    layer::place(button, tip, window, side.place())
}

/// Separator between a tip and a smaller note: the Unicode line separator U+2028 rather than a
/// newline, so that multi-line tips stay a single label.
pub const NOTE: char = '\u{2028}';

/// The words of a tip in the kit's text style. In "Name · key" (keys written as "Ctrl+Z", with no
/// spaces) the key and the mark before it are smaller and paler than the name.
pub fn words<'a, M: 'a>(words: impl AsRef<str>) -> Element<'a, M> {
    // Name, mark and key share a size; the key looks quieter than the name, as drawn by `keys`.
    let words = words.as_ref();
    // A note after [`NOTE`] goes on a second line, smaller and paler (`TEXT_DIM`); the first line
    // follows the rule below. An ordinary newline stays part of one label.
    if let Some((first, note)) = words.split_once(NOTE) {
        return iced::widget::column![
            self::words(first),
            text(note.to_owned())
                .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                .line_height(LINE)
                .color(crate::theme::text_dim())
        ]
        .into();
    }
    let line = |words: &str| {
        text(words.to_owned())
            .size(crate::standard::text(NAME))
            .line_height(LINE)
    };
    match split(words) {
        Some((name, mark, shown)) => iced::widget::row![
            line(name),
            super::keys::keys(mark).line_height(LINE),
            super::keys::keys(shown.to_owned()).line_height(LINE)
        ]
        .into(),
        None => line(words).into(),
    }
}

/// Name, mark and key of a tip: "Tap rate · T" gives "Tap rate", " · ", "T". The splitting rule is
/// that of the `keys` module: at the last " · " if the tail looks like keys; otherwise `None`.
pub fn split(words: &str) -> Option<(&str, &'static str, &str)> {
    match super::keys::split(words) {
        (_, "") => None,
        (name, keys) => Some((name, super::keys::MARK, keys)),
    }
}

/// The plate of a tip around `words`: a kit surface; `PAD` is measured from the edge of the shape,
/// part of it being the surface's own inset.
pub fn plate<'a, M: 'a>(words: impl Into<Element<'a, M>>) -> Element<'a, M> {
    let skin = surface::tip_skin();
    let d = skin.inset();
    // A long phrase is no wider than [`WRAP_W`] and wraps at words, in every tip.
    surface::surface(
        container(container(words).max_width(WRAP_W))
            .padding([(PAD[0] - d.y).max(0.0), (PAD[1] - d.x).max(0.0)]),
        skin,
    )
}

/// `content` with a tip made of the words `said` below it; the window edge is taken into account
/// (for example names and paths that do not fit).
pub fn hover<'a, M: 'a>(content: impl Into<Element<'a, M>>, said: String) -> Element<'a, M> {
    tip(
        content,
        text(said)
            .size(crate::standard::text(NAME))
            .line_height(LINE),
        Side::Below,
    )
}

/// Width of a long phrase tip: beyond it the text wraps instead of running across the screen.
const WRAP_W: f32 = 300.0;

/// Whether hover tips open in the look in force (`scheme::Options::tips`): without them [`tip`],
/// [`lasting`] and the tips of menu items give their content alone.
pub fn shown() -> bool {
    super::scheme::with(|look| look.choice.tips)
}

/// `content` with tip `tip` on hover, placed at `side` (when tips are [`shown`]).
#[doc(alias = "tooltip")]
pub fn tip<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    tip: impl Into<Element<'a, M>>,
    side: Side,
) -> Element<'a, M> {
    if !shown() {
        return content.into();
    }
    Element::new(Tip {
        content: content.into(),
        tip: plate(tip),
        side,
        through_press: false,
        beside_box: false,
    })
}

/// Like [`tip`], but a press does not hide the tip: for a part that is dragged and tells in its
/// tip how (the words change while it is held).
pub fn lasting<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    tip: impl Into<Element<'a, M>>,
    side: Side,
) -> Element<'a, M> {
    if !shown() {
        return content.into();
    }
    Element::new(Tip {
        content: content.into(),
        tip: plate(tip),
        side,
        through_press: true,
        beside_box: false,
    })
}

/// Like [`tip`] at [`Side::Left`], for a row inside a box marked by [`boxed`]: the tip stands
/// beside the box at the height of the row, and never on the box.
pub(crate) fn beside_box<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    tip: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    if !shown() {
        return content.into();
    }
    Element::new(Tip {
        content: content.into(),
        tip: plate(tip),
        side: Side::Left,
        through_press: false,
        beside_box: true,
    })
}

thread_local! {
    /// The bounds of the box whose content is being asked for its layers ([`boxed`]).
    static BOX: Cell<Option<Rectangle>> = const { Cell::new(None) };
}

/// Marks `content` as the box that the tips of its rows stand beside ([`beside_box`]). Nothing
/// else about it changes: the wrapper has no state and no tree node of its own.
pub(crate) fn boxed<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    Element::new(Boxed {
        content: content.into(),
    })
}

struct Boxed<'a, M> {
    content: Element<'a, M>,
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Boxed<'_, M> {
    fn tag(&self) -> widget::tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> widget::tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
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
        self.content.as_widget_mut().layout(tree, renderer, limits)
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
            .operate(tree, layout, renderer, operation);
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
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        self.content
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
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
        self.content
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, iced::Theme, iced::Renderer>> {
        let bounds = layout.bounds();
        let outer = BOX.replace(Some(Rectangle::new(
            bounds.position() + translation,
            bounds.size(),
        )));
        let layer =
            self.content
                .as_widget_mut()
                .overlay(tree, layout, renderer, viewport, translation);
        BOX.set(outer);
        layer
    }
}

struct Tip<'a, M> {
    content: Element<'a, M>,
    tip: Element<'a, M>,
    side: Side,
    /// A press leaves the tip open.
    through_press: bool,
    /// The tip stands beside the box around the content ([`beside_box`]).
    beside_box: bool,
}

/// What a tip knows: whether the mouse rests on the button, since when, and whether the tip is
/// open.
#[derive(Debug, Default)]
struct Open {
    /// The mouse is over the button, and since when.
    over: Option<Instant>,
    /// The tip is on the screen.
    open: bool,
    /// A press hid the tip: it stays hidden until the mouse has left the button.
    hushed: bool,
}

impl Open {
    /// Opens or closes the tip, and counts the tips that are open.
    fn set(&mut self, open: bool, now: Instant) {
        match (self.open, open) {
            (false, true) => OPEN.with(|n| n.set(n.get() + 1)),
            (true, false) => {
                OPEN.with(|n| n.set(n.get().saturating_sub(1)));
                CLOSED.with(|closed| closed.set(Some(now)));
            }
            _ => {}
        }
        self.open = open;
    }

    /// The state after an event with the mouse `over` the button at `now`, `pressed` if it was a
    /// press; `true` when the tip opened or closed. Where the tip has to be waited for, the moment
    /// it opens is put in `due`.
    fn follow(
        &mut self,
        pressed: bool,
        over: bool,
        now: Instant,
        due: &mut Option<Instant>,
    ) -> bool {
        let was = self.open;
        if !over {
            self.set(false, now);
            self.over = None;
            self.hushed = false;
        } else {
            let since = *self.over.get_or_insert_with(|| {
                // A neighbour reached while another tip is open, or soon after one has closed,
                // opens at once.
                let soon = OPEN.with(Cell::get) > 0
                    || CLOSED.with(Cell::get).is_some_and(|closed| {
                        now.saturating_duration_since(closed) < crate::standard::duration(SKIP)
                    });
                if soon {
                    now.checked_sub(delay()).unwrap_or(now)
                } else {
                    now
                }
            });
            if pressed {
                self.hushed = true;
                self.set(false, now);
            } else if !self.hushed && !self.open {
                let at = since + delay();
                if now >= at {
                    self.set(true, now);
                } else {
                    *due = Some(at);
                }
            }
        }
        was != self.open
    }
}

impl Drop for Open {
    /// A tip that goes with its view stops counting as open. A thread that is ending has no
    /// count left to keep.
    fn drop(&mut self) {
        if self.open {
            let _ = OPEN.try_with(|n| n.set(n.get().saturating_sub(1)));
        }
    }
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Tip<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content), Tree::new(&self.tip)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.content.as_widget(), self.tip.as_widget()]);
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(Open::default())
    }

    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<Open>()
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
        if let Event::Mouse(_) | Event::Window(window::Event::RedrawRequested(_)) = event {
            let open = tree.state.downcast_mut::<Open>();
            let over = cursor.is_over(layout.bounds());
            let pressed = !self.through_press
                && matches!(event, Event::Mouse(mouse::Event::ButtonPressed(_)));
            let mut due = None;
            if open.follow(pressed, over, motion::now(), &mut due) {
                shell.invalidate_layout();
                if !matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
                    shell.request_redraw();
                }
            }
            // The tip is waited for: wake up when the wait is over.
            if let Some(at) = due {
                shell.request_redraw_at(at);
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
        let open = tree.state.downcast_ref::<Open>().open;
        let [content_tree, tip_tree] = &mut tree.children[..] else {
            return None;
        };
        let content = self.content.as_widget_mut().overlay(
            content_tree,
            layout,
            renderer,
            viewport,
            translation,
        );
        let tip = open.then(|| {
            let bounds = layout.bounds();
            let mut button = Rectangle::new(bounds.position() + translation, bounds.size());
            let around = BOX.get().filter(|_| self.beside_box);
            // Beside the box, at the height of the content.
            if let Some(around) = around {
                button.x = around.x;
                button.width = around.width;
            }
            overlay::Element::new(Box::new(Overlay {
                tip: &mut self.tip,
                tree: tip_tree,
                button,
                side: self.side,
                clear: around.is_some(),
            }))
        });
        if content.is_none() && tip.is_none() {
            return None;
        }
        Some(overlay::Group::with_children(content.into_iter().chain(tip).collect()).overlay())
    }
}

struct Overlay<'a, 'b, M> {
    tip: &'b mut Element<'a, M>,
    tree: &'b mut Tree,
    button: Rectangle,
    side: Side,
    /// The tip may not lie on `button`: with too little room on both sides it wraps narrower.
    clear: bool,
}

impl<M> overlay::Overlay<M, iced::Theme, iced::Renderer> for Overlay<'_, '_, M> {
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        let mut most = bounds;
        if self.clear {
            let at = self.side.place();
            let room = layer::room(self.button, bounds, layer::Side::Left, at).max(layer::room(
                self.button,
                bounds,
                layer::Side::Right,
                at,
            ));
            most.width = most.width.min(room.max(0.0));
        }
        let node = self.tip.as_widget_mut().layout(
            self.tree,
            renderer,
            &layout::Limits::new(Size::ZERO, most),
        );
        let at = place(self.button, node.size(), bounds, self.side);
        node.move_to(at)
    }

    /// The tip's words are visible to widget searches (window tests find it by text).
    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.tip
            .as_widget_mut()
            .operate(self.tree, layout, renderer, operation);
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.tip.as_widget().draw(
            self.tree,
            renderer,
            theme,
            style,
            layout,
            cursor,
            &layout.bounds(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::text;

    const WINDOW: Size = Size::new(1600.0, 900.0);

    /// An ordinary button: the tip's right edge is at the button's right edge, its top 4 below the
    /// tray (tray padding 3).
    #[test]
    fn the_tip_hangs_from_the_right_edge_under_the_tray() {
        let button = Rectangle::new(Point::new(980.0, 480.0), Size::new(28.0, 28.0));
        let tip = Size::new(96.0, 24.0);
        let at = place(button, tip, WINDOW, Side::Below);
        assert_eq!(at.x + tip.width, button.x + button.width);
        assert_eq!(at.y, button.y + button.height + KEYS_PAD + 4.0);
    }

    /// At the left window edge: left edge to the button; exactly 8 from the edge it is still right-aligned.
    #[test]
    fn near_the_left_window_edge_the_tip_flips_to_the_left_edge() {
        let stop = Rectangle::new(Point::new(14.0, 12.0), Size::new(28.0, 28.0));
        let tip = Size::new(44.0, 24.0);
        let at = place(stop, tip, WINDOW, Side::Below);
        assert_eq!(at.x, stop.x);
        let roomy = Rectangle::new(Point::new(24.0, 12.0), Size::new(28.0, 28.0));
        assert_eq!(place(roomy, tip, WINDOW, Side::Below).x, 8.0);
    }

    /// The tip does not leave the window to the right or at the bottom.
    #[test]
    fn the_tip_stays_inside_the_window() {
        let tip = Size::new(120.0, 24.0);
        let corner = Rectangle::new(Point::new(1560.0, 870.0), Size::new(28.0, 28.0));
        let at = place(corner, tip, WINDOW, Side::Below);
        assert!(at.x + tip.width <= WINDOW.width && at.y + tip.height <= WINDOW.height);
        assert!(at.y + tip.height <= corner.y, "above the button");
    }

    /// Above the button (at the bottom of the window): the tip's bottom is above the tray, its right
    /// edge at the button's; at the top of the window it goes below.
    #[test]
    fn above_hangs_over_the_button_and_falls_below_at_the_top() {
        let button = Rectangle::new(Point::new(1500.0, 860.0), Size::new(28.0, 24.0));
        let tip = Size::new(180.0, 24.0);
        let at = place(button, tip, WINDOW, Side::Above);
        assert_eq!(at.y + tip.height, button.y - BELOW);
        assert_eq!(at.x + tip.width, button.x + button.width);
        let top = Rectangle::new(Point::new(400.0, 2.0), Size::new(28.0, 24.0));
        assert_eq!(
            place(top, tip, WINDOW, Side::Above),
            place(top, tip, WINDOW, Side::Below)
        );
    }

    /// With tips off in the look (`Options::tips`), no part opens one: a key, a word, a lamp and a
    /// window's `tip`, `lasting`, `hover` show nothing after the mouse has rested on them; their
    /// names stay.
    #[test]
    fn with_tips_off_no_part_opens_one() {
        use crate::testing::touch::{moved, texts_run};
        let ms = Duration::from_millis;
        let over = Point::new(15.0, 15.0);
        let space = || iced::widget::space().width(40.0).height(30.0);
        let views = || -> Vec<(&str, Element<'static, ()>)> {
            vec![
                (
                    "tip",
                    tip(
                        space(),
                        text("Said").size(crate::standard::text(NAME)),
                        Side::Below,
                    ),
                ),
                (
                    "lasting",
                    lasting(
                        space(),
                        text("Said").size(crate::standard::text(NAME)),
                        Side::Below,
                    ),
                ),
                ("hover", hover(space(), "Said".to_owned())),
                (
                    "key",
                    crate::parts::key::key(crate::icon::Icon::CLOSE)
                        .tip("Said")
                        .on_press(())
                        .into(),
                ),
                (
                    "word",
                    crate::parts::word::word("Go")
                        .tip("Said")
                        .on_press(())
                        .into(),
                ),
            ]
        };
        let tipped = |view: Element<'static, ()>| {
            texts_run(view, ROOM, &[(ms(0), moved(over)), (ms(2000), moved(over))])
                .iter()
                .flatten()
                .any(|w| w == "Said")
        };
        hurry(true);
        crate::testing::update(|choice| choice.tips = false);
        crate::testing::rebuild();
        let opened: Vec<&str> = views()
            .into_iter()
            .filter_map(|(part, view)| tipped(view).then_some(part))
            .collect();
        crate::testing::update(|choice| choice.tips = true);
        crate::testing::rebuild();
        // On by default, as on the web: the same key opens its tip.
        let on = tipped(
            crate::parts::key::key(crate::icon::Icon::CLOSE)
                .tip("Said")
                .on_press(())
                .into(),
        );
        hurry(false);
        assert!(opened.is_empty(), "opened with tips off: {opened:?}");
        assert!(on, "tips are on by default");
    }

    /// Two buttons side by side with tips "A tip" and "B tip", at (20, 20) and (60, 20).
    fn pair() -> Element<'static, ()> {
        let button = |words: &'static str| -> Element<'static, ()> {
            tip(
                iced::widget::space().width(40.0).height(30.0),
                text(words).size(crate::standard::text(NAME)),
                Side::Below,
            )
        };
        iced::widget::container(iced::widget::row![button("A tip"), button("B tip")])
            .padding(10.0)
            .into()
    }

    const ROOM: Size = Size::new(240.0, 120.0);

    fn on_a() -> crate::testing::touch::Step {
        crate::testing::touch::moved(Point::new(20.0, 20.0))
    }

    fn on_b() -> crate::testing::touch::Step {
        crate::testing::touch::moved(Point::new(70.0, 20.0))
    }

    fn off() -> crate::testing::touch::Step {
        crate::testing::touch::moved(Point::new(200.0, 100.0))
    }

    fn shows(words: &[String], tip: &str) -> bool {
        words.iter().any(|w| w == tip)
    }

    /// On a clock that stands still: the tip is not there when the mouse arrives, nor 400 ms later,
    /// and is there once it has rested for [`DELAY`].
    #[test]
    fn a_tip_opens_after_the_mouse_has_rested_for_the_delay() {
        use crate::testing::touch::texts_run;
        let ms = Duration::from_millis;
        let seen = texts_run(
            pair(),
            ROOM,
            &[
                (ms(0), on_a()),
                (ms(400), on_a()),
                (ms(99), on_a()),
                (ms(1), on_a()),
                (ms(2000), on_a()),
            ],
        );
        assert!(!shows(&seen[0], "A tip"), "not at once");
        assert!(!shows(&seen[1], "A tip"), "not at 400 ms");
        assert!(!shows(&seen[2], "A tip"), "not at 499 ms");
        assert!(shows(&seen[3], "A tip"), "at 500 ms");
        assert!(shows(&seen[4], "A tip"), "and it stays");
    }

    /// Leaving closes it, and coming back waits again.
    #[test]
    fn leaving_closes_the_tip_and_coming_back_waits_again() {
        use crate::testing::touch::texts_run;
        let ms = Duration::from_millis;
        let seen = texts_run(
            pair(),
            ROOM,
            &[
                (ms(0), on_a()),
                (ms(500), on_a()),
                (ms(0), off()),
                (ms(1000), off()),
                (ms(0), on_a()),
                (ms(300), on_a()),
            ],
        );
        assert!(shows(&seen[1], "A tip"));
        assert!(!shows(&seen[2], "A tip"), "closed on leaving");
        assert!(
            !shows(&seen[5], "A tip"),
            "and not at once when it comes back"
        );
    }

    /// A button next to the one whose tip is open (or has just closed) opens its tip at once; a
    /// button reached long after waits for the delay.
    #[test]
    fn a_neighbour_opens_its_tip_at_once() {
        use crate::testing::touch::texts_run;
        let ms = Duration::from_millis;
        let seen = texts_run(
            pair(),
            ROOM,
            &[
                (ms(0), on_a()),
                (ms(500), on_a()),
                (ms(100), on_b()),
                (ms(0), off()),
                (ms(1000), off()),
                (ms(0), on_b()),
            ],
        );
        assert!(shows(&seen[1], "A tip"));
        assert!(shows(&seen[2], "B tip"), "no wait on the neighbour");
        assert!(!shows(&seen[2], "A tip"), "and the first one is closed");
        assert!(
            !shows(&seen[5], "B tip"),
            "a button reached long after waits"
        );
    }

    /// A press hides the tip until the mouse has left the button.
    #[test]
    fn a_press_hides_the_tip_until_the_mouse_leaves() {
        use crate::testing::touch::{press, release, texts_run};
        let ms = Duration::from_millis;
        let seen = texts_run(
            pair(),
            ROOM,
            &[
                (ms(0), on_a()),
                (ms(500), on_a()),
                (ms(0), press(Point::new(20.0, 20.0))),
                (ms(0), release(Point::new(20.0, 20.0))),
                (ms(2000), on_a()),
                (ms(0), off()),
                (ms(1000), off()),
                (ms(0), on_a()),
                (ms(500), on_a()),
            ],
        );
        assert!(shows(&seen[1], "A tip"));
        assert!(!shows(&seen[2], "A tip"), "hidden by the press");
        assert!(
            !shows(&seen[4], "A tip"),
            "and it stays hidden under the mouse"
        );
        assert!(shows(&seen[8], "A tip"), "back after the mouse has left");
    }

    /// A tip made with [`lasting`] stays open through a press: the drag words of a volume bar.
    #[test]
    fn a_lasting_tip_stays_through_a_press() {
        use crate::testing::touch::{press, texts_run};
        let ms = Duration::from_millis;
        let view = || -> Element<'static, ()> {
            lasting(
                iced::widget::space().width(40.0).height(30.0),
                text("Drag words").size(crate::standard::text(NAME)),
                Side::Below,
            )
        };
        let seen = texts_run(
            view(),
            ROOM,
            &[
                (ms(0), crate::testing::touch::moved(Point::new(20.0, 20.0))),
                (
                    ms(500),
                    crate::testing::touch::moved(Point::new(20.0, 20.0)),
                ),
                (ms(0), press(Point::new(20.0, 20.0))),
            ],
        );
        assert!(shows(&seen[1], "Drag words"));
        assert!(shows(&seen[2], "Drag words"), "a press does not hide it");
    }
}
