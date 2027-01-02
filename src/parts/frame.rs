//! A box around anything, with everything a `<div>` takes from a style sheet: room outside and
//! inside, the least and the greatest size, a shape of given sides, a line around it of any kind, an
//! outline beyond it, a ground and a shadow. The ready boxes of a window are other parts: a
//! [`card`](crate::parts::card::card), an [`island`](crate::parts::island::island).
//!
//! ```ignore
//! frame(content)
//!     .padding(scale::SPACE_3)
//!     .border(Line::Dashed, 1.0, theme::edge_color())
//!     .radius(scale::ROUNDED_MD)
//!     .min_width(200.0)
//! ```
//!
//! Its size is the whole box, as with `box-sizing: border-box`: the line and the inner room are
//! inside it, the outer room is beside it.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::border::Radius;
use iced::{
    Alignment, Background, Color, Element, Event, Length, Padding, Point, Rectangle, Renderer,
    Size, Theme, Vector, alignment, mouse,
};

use crate::focus;
use crate::standard::{self, ShadowLayer};

pub(super) mod effects;
pub(super) mod skin;

use skin::Skin;

/// The kind of the line around a box (`border-style`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Line {
    /// One whole line.
    #[default]
    Solid,
    /// Dashes: something is not here yet, or may be dropped here.
    Dashed,
    /// Dots.
    Dotted,
    /// Two thin lines with a gap; it needs three points and more.
    Double,
}

/// An edge of a box, for a line at one of them ([`Framed::side`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, reason = "the names say it")]
pub enum At {
    Top,
    Right,
    Bottom,
    Left,
}

/// A box around `content`; see [`frame`]. Becomes an element with `into()`.
#[must_use]
pub struct Framed<'a, M> {
    content: Element<'a, M>,
    margin: Padding,
    padding: Padding,
    size: Size<Length>,
    least: Size,
    most: Size,
    /// The width of the box in shares of its height.
    aspect: Option<f32>,
    align: (alignment::Horizontal, alignment::Vertical),
    clip: bool,
    skin: Skin,
    /// The look while something inside has the focus, and whether it has.
    within: Option<Box<Skin>>,
    focused: bool,
}

/// A box around `content`, which shows nothing until it is told what. It is as large as the content,
/// or fills the room if the content does.
#[doc(alias(
    "div",
    "box",
    "border",
    "outline",
    "ring",
    "margin",
    "min-width",
    "max-width",
    "aspect-ratio",
    "dashed"
))]
pub fn frame<'a, M>(content: impl Into<Element<'a, M>>) -> Framed<'a, M> {
    let content = content.into();
    let size = content.as_widget().size_hint();
    Framed {
        content,
        margin: Padding::ZERO,
        padding: Padding::ZERO,
        size: Size::new(size.width.fluid(), size.height.fluid()),
        least: Size::ZERO,
        most: Size::INFINITE,
        aspect: None,
        align: (alignment::Horizontal::Left, alignment::Vertical::Top),
        clip: false,
        skin: Skin::default(),
        within: None,
        focused: false,
    }
}

impl<'a, M: 'a> Framed<'a, M> {
    /// Another look while a part inside has the focus (`:focus-within`): a field that is written in, a button
    /// that Tab came to. What is not said again stays, and so do the sizes: only what is drawn changes.
    ///
    /// ```ignore
    /// frame(field("Name", &self.name))
    ///     .padding(scale::SPACE_3)
    ///     .border(Line::Solid, 1.0, theme::edge_color())
    ///     .focus_within(|it| it.border(Line::Solid, 1.0, theme::accent()))
    /// ```
    #[doc(alias = ":focus-within")]
    pub fn focus_within(mut self, change: impl FnOnce(Self) -> Self) -> Self {
        let mut other = frame(iced::widget::space());
        other.skin = self.skin;
        self.within = Some(Box::new(change(other).skin));
        self
    }
}

impl<M> Framed<'_, M> {
    /// The room beside the box, not a part of it (`margin`).
    pub fn margin(mut self, margin: impl Into<Padding>) -> Self {
        self.margin = margin.into();
        self
    }

    /// The room between the edge of the box and its content (`padding`).
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Its width; without it that of the content.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.size.width = width.into();
        self
    }

    /// Its height; without it that of the content.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.size.height = height.into();
        self
    }

    /// The least width (`min-width`). A box never grows past the room it is given.
    pub fn min_width(mut self, least: f32) -> Self {
        self.least.width = least;
        self
    }

    /// The least height (`min-height`).
    pub fn min_height(mut self, least: f32) -> Self {
        self.least.height = least;
        self
    }

    /// The greatest width (`max-width`).
    pub fn max_width(mut self, most: f32) -> Self {
        self.most.width = most;
        self
    }

    /// The greatest height (`max-height`).
    pub fn max_height(mut self, most: f32) -> Self {
        self.most.height = most;
        self
    }

    /// The shape of the box: its width in shares of its height, `16.0 / 9.0` (`aspect-ratio`). The
    /// height follows the width that was given, or the width the height; the box is made smaller
    /// where one of them has not the room.
    pub fn aspect_ratio(mut self, ratio: f32) -> Self {
        self.aspect = (ratio.is_finite() && ratio > 0.0).then_some(ratio);
        self
    }

    /// Where the content stands in a wider box.
    pub fn align_x(mut self, align: impl Into<alignment::Horizontal>) -> Self {
        self.align.0 = align.into();
        self
    }

    /// Where the content stands in a taller box.
    pub fn align_y(mut self, align: impl Into<alignment::Vertical>) -> Self {
        self.align.1 = align.into();
        self
    }

    /// The content in the middle of the box, both ways (`place-items: center`).
    pub fn center(self) -> Self {
        self.align_x(Alignment::Center).align_y(Alignment::Center)
    }

    /// What does not fit in the box is not seen (`overflow: hidden`); the round corners cut it too.
    pub fn clip(mut self) -> Self {
        self.clip = true;
        self
    }

    /// The colour of the words inside (`color`).
    pub fn color(mut self, ink: Color) -> Self {
        self.skin.ink = Some(ink);
        self
    }

    /// The ground of the box: a colour or a gradient.
    pub fn background(mut self, ground: impl Into<Background>) -> Self {
        self.skin.ground = Some(ground.into());
        self
    }

    /// Its corners, one number or one for each (`border-radius`).
    pub fn radius(mut self, radius: impl Into<Radius>) -> Self {
        self.skin.radius = radius.into();
        self
    }

    /// A line around the box, `width` points thick, inside its size (`border`).
    pub fn border(mut self, line: Line, width: f32, color: Color) -> Self {
        self.skin.border(line, width, color);
        self
    }

    /// A whole line at one edge only (`border-bottom`); it takes no room from the content.
    pub fn side(mut self, at: At, width: f32, color: Color) -> Self {
        self.skin.side(at, width, color);
        self
    }

    /// A line beyond the box, `offset` points from it (`outline`, `ring`). It takes no room: it lies
    /// over what is beside the box.
    pub fn ring(mut self, width: f32, color: Color, offset: f32) -> Self {
        self.skin.ring(width, color, offset);
        self
    }

    /// A shadow of the table (`scale::SHADOW_MD`) or of your own layers (`box-shadow`); an inset one
    /// falls into the box. Four layers at the most each way.
    pub fn shadow(mut self, layers: &[ShadowLayer]) -> Self {
        self.skin.shadow(layers);
        self
    }

    effects::words!(skin.effects);

    /// The look of now.
    fn worn(&self) -> &Skin {
        let within = self.within.as_deref().filter(|_| self.focused);
        within.unwrap_or(&self.skin)
    }

    /// The box of the asked shape in `limits`; `natural` is the size of the content with its room.
    fn shaped(&self, ratio: f32, limits: &layout::Limits, natural: impl FnOnce() -> Size) -> Size {
        let room = limits.max();
        let (wide, tall) = (
            self.size.width != Length::Shrink && room.width.is_finite(),
            self.size.height != Length::Shrink && room.height.is_finite(),
        );
        let width = if wide {
            limits.width(self.size.width).max().width
        } else if tall {
            limits.height(self.size.height).max().height * ratio
        } else {
            let natural = natural();
            natural.width.max(natural.height * ratio)
        };
        let least = limits.min().width.max(limits.min().height * ratio);
        let most = room.width.min(room.height * ratio);
        let width = width.max(least).min(most);
        Size::new(width, width / ratio)
    }
}

impl<M> Widget<M, Theme, Renderer> for Framed<'_, M> {
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.size
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let margin = self.margin;
        let limits = limits
            .shrink(margin)
            .max_width(self.most.width)
            .max_height(self.most.height)
            .min_width(self.least.width)
            .min_height(self.least.height);
        let line = self.skin.line();
        let padding = Padding {
            top: self.padding.top + line,
            right: self.padding.right + line,
            bottom: self.padding.bottom + line,
            left: self.padding.left + line,
        };
        let (limits, size) = match self.aspect {
            None => (limits, self.size),
            Some(ratio) => {
                let content = &mut self.content;
                let natural = {
                    let free = limits.loose().shrink(padding);
                    content.as_widget_mut().layout(tree, renderer, &free).size()
                };
                let size = self.shaped(ratio, &limits, || natural.expand(padding));
                (
                    layout::Limits::new(size, size),
                    Size::new(Length::Fixed(size.width), Length::Fixed(size.height)),
                )
            }
        };
        let (align_x, align_y) = self.align;
        let node = layout::positioned(
            &limits,
            size.width,
            size.height,
            padding,
            |limits| {
                self.content
                    .as_widget_mut()
                    .layout(tree, renderer, &limits.loose())
            },
            |content, size| content.align(align_x.into(), align_y.into(), size),
        );
        let whole = node.size().expand(margin);
        layout::Node::with_children(
            whole,
            vec![node.move_to(Point::new(margin.left, margin.top))],
        )
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(tree, inside(layout), renderer, operation);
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
        let bounds = boxed(layout).bounds();
        let effects = self.worn().effects;
        let cursor = effects.cursor(bounds, cursor);
        let viewport = &effects.view(bounds, viewport);
        // What is cut away is not pressed either.
        let cursor = if self.clip && !cursor.is_over(bounds) {
            cursor.levitate()
        } else {
            cursor
        };
        self.content.as_widget_mut().update(
            tree,
            event,
            inside(layout),
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if self.within.is_some() {
            let content = &mut self.content;
            let focused = focus::within(|operation| {
                let content = content.as_widget_mut();
                content.operate(tree, inside(layout), renderer, operation);
            });
            let was = std::mem::replace(&mut self.focused, focused);
            // The picture that is asked for now has the new look already.
            if focused != was && !focus::is_frame(event) {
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
        let bounds = boxed(layout).bounds();
        let effects = self.worn().effects;
        let cursor = effects.cursor(bounds, cursor);
        let viewport = &effects.view(bounds, viewport);
        if self.clip && !cursor.is_over(bounds) {
            return mouse::Interaction::None;
        }
        self.content
            .as_widget()
            .mouse_interaction(tree, inside(layout), cursor, viewport, renderer)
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
        let skin = self.worn();
        let cursor = skin.effects.cursor(boxed(layout).bounds(), cursor);
        let bounds = standard::snap_rect(boxed(layout).bounds());
        let style = skin.style(style);
        skin.draw(renderer, bounds, viewport, self.clip, |renderer, view| {
            self.content.as_widget().draw(
                tree,
                renderer,
                theme,
                &style,
                inside(layout),
                cursor,
                view,
            );
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        let translation = translation + self.worn().effects.moved(boxed(layout).bounds());
        self.content
            .as_widget_mut()
            .overlay(tree, inside(layout), renderer, viewport, translation)
    }
}

/// The box itself, without the room beside it.
fn boxed(layout: Layout<'_>) -> Layout<'_> {
    layout.children().next().unwrap_or(layout)
}

/// The content of the box.
fn inside(layout: Layout<'_>) -> Layout<'_> {
    boxed(boxed(layout))
}

impl<'a, M: 'a> From<Framed<'a, M>> for Element<'a, M> {
    fn from(framed: Framed<'a, M>) -> Self {
        Element::new(framed)
    }
}

#[cfg(test)]
pub(in crate::parts) mod tests {
    use iced::widget::{row, space};

    use super::*;
    use crate::standard::scale;
    use crate::testing::pixels;
    use crate::testing::touch::{press, release, run};

    const ROOM: Size = Size::new(200.0, 120.0);

    /// What `view`, with a field at its left and a key at its right in a window 200 by 40, has near its lower
    /// left corner: at rest, after a click on the field, on the key, and after one more on the field and Tab.
    pub(in crate::parts) fn corners(view: impl Fn() -> Element<'static, ()>) -> [[u8; 3]; 4] {
        use iced::{Event, keyboard, mouse};
        let mut film = crate::testing::Film::new(Size::new(200.0, 40.0), 1.0);
        let (field, key) = (Point::new(40.0, 20.0), Point::new(150.0, 20.0));
        let tab = crate::testing::touch::key(key, keyboard::key::Named::Tab).0;
        let mut corner = |events: &[Event], at: Point| {
            let (_, seen) = film.frame(view(), events, mouse::Cursor::Available(at), true);
            let pixel = (38 * 200 + 12) * 4;
            [seen[pixel], seen[pixel + 1], seen[pixel + 2]]
        };
        let click = |at| [press(at).0, release(at).0];
        let rest = corner(&[], key);
        let written = corner(&click(field), field);
        let left = corner(&click(key), key);
        let _ = corner(&click(field), field);
        [rest, written, left, corner(&[tab], field)]
    }

    /// A box with a part that has the focus in it looks another way, and only then: with the keyboard it
    /// goes on to the next stop, which may be in the box or not.
    #[test]
    fn a_box_around_the_focus_looks_another_way() {
        use crate::focus::keyboard;
        use iced::widget::{button, text, text_input};
        let field = || {
            let field = text_input("", "a").on_input(|_| ()).width(90.0);
            frame(field)
                .height(40.0)
                .background(Color::BLACK)
                .focus_within(|it| it.background(Color::WHITE))
        };
        let key = || crate::focus::press(button(text("a")).on_press(()), Some(()), 4.0);
        let (dark, light) = ([0, 0, 0], [255, 255, 255]);
        let seen = corners(move || keyboard(row![field(), key()]));
        assert_eq!(seen, [dark, light, dark, dark]);
        // Around both it goes on with the focus.
        let both = move || {
            let inner = row![text_input("", "a").on_input(|_| ()).width(90.0), key()];
            let both = frame(inner).background(Color::BLACK).width(200.0);
            keyboard(
                both.height(40.0)
                    .focus_within(|it| it.background(Color::WHITE)),
            )
        };
        let seen = corners(both);
        assert_eq!((seen[0], seen[1], seen[3]), (dark, light, light));
    }

    /// Where the box and its content stand in a window of [`ROOM`].
    fn laid(framed: Framed<'static, ()>) -> (Rectangle, Rectangle) {
        let mut element = Element::from(framed);
        let renderer = crate::testing::renderer("tiny-skia").expect("tiny-skia");
        let mut tree = Tree::new(&element);
        let limits = layout::Limits::new(Size::ZERO, ROOM);
        let node = element
            .as_widget_mut()
            .layout(&mut tree, &renderer, &limits);
        let layout = Layout::new(&node);
        (boxed(layout).bounds(), inside(layout).bounds())
    }

    fn at(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
        Rectangle::new(Point::new(x, y), Size::new(width, height))
    }

    fn block(width: f32, height: f32) -> Framed<'static, ()> {
        frame(space().width(width).height(height))
    }

    #[test]
    fn the_room_outside_is_beside_the_box_and_the_line_is_inside_it() {
        let framed = block(20.0, 10.0).margin([4.0, 6.0]).padding(8.0).border(
            Line::Solid,
            2.0,
            Color::WHITE,
        );
        let (outer, inner) = laid(framed);
        assert_eq!(outer, at(6.0, 4.0, 40.0, 30.0));
        assert_eq!(inner, at(16.0, 14.0, 20.0, 10.0));
        // A width that was given is that of the whole box.
        let given = block(20.0, 10.0).padding(8.0).width(100.0);
        assert_eq!(laid(given).0.width, 100.0);
    }

    #[test]
    fn the_least_and_the_greatest_size_hold() {
        let size = |framed| {
            let (outer, _) = laid(framed);
            (outer.width, outer.height)
        };
        let small = || block(20.0, 10.0);
        assert_eq!(size(small().min_width(50.0).min_height(30.0)), (50.0, 30.0));
        let large = || frame(space().width(Length::Fill).height(Length::Fill));
        assert_eq!(size(large()), (200.0, 120.0));
        assert_eq!(size(large().max_width(80.0).max_height(40.0)), (80.0, 40.0));
        // The room it is given is stronger.
        assert_eq!(size(small().min_width(500.0)).0, 200.0);
    }

    #[test]
    fn the_shape_follows_the_side_that_is_given() {
        let size = |framed: Framed<'static, ()>, ratio| {
            let (outer, _) = laid(framed.aspect_ratio(ratio));
            (outer.width, outer.height)
        };
        let small = || block(20.0, 10.0);
        assert_eq!(size(small().width(80.0), 2.0), (80.0, 40.0));
        assert_eq!(size(small().height(30.0), 2.0), (60.0, 30.0));
        assert_eq!(size(small().width(Length::Fill), 4.0), (200.0, 50.0));
        // The height has not the room: the box is smaller and of the same shape.
        assert_eq!(size(small().width(Length::Fill), 1.0), (120.0, 120.0));
        // Nothing is given: around the content.
        assert_eq!(size(small(), 1.0), (20.0, 20.0));
        assert_eq!(size(small(), 4.0), (40.0, 10.0));
        assert_eq!(size(small().max_width(30.0), 1.0), (20.0, 20.0));
        assert_eq!(
            size(small().width(80.0).max_height(20.0), 2.0),
            (40.0, 20.0)
        );
    }

    #[test]
    fn a_box_in_a_scroll_has_its_shape_too() {
        let view: Element<'static, ()> = iced::widget::scrollable(
            frame(crate::parts::prose::paragraph("a"))
                .width(Length::Fill)
                .aspect_ratio(2.0)
                .center(),
        )
        .into();
        let (_, words) = crate::testing::texts(view, ROOM).remove(0);
        assert!((words.center_y() - 50.0).abs() < 1.0, "{words:?}");
    }

    #[test]
    fn what_is_cut_away_is_not_pressed() {
        let key = || {
            iced::widget::button(space().width(100.0).height(20.0))
                .padding(0)
                .on_press(())
        };
        let pressed = |framed: Framed<'static, ()>, x: f32| {
            let at = Point::new(x, 5.0);
            let view = row![framed].into();
            run(view, ROOM, &[press(at), release(at)]).len()
        };
        let narrow = || frame(key().width(100.0)).max_width(40.0);
        assert_eq!(pressed(narrow().clip(), 20.0), 1);
        assert_eq!(pressed(narrow().clip(), 60.0), 0);
    }

    /// Which points of a picture of `framed` are not the ground of the window, line by line.
    fn lit(framed: Framed<'static, ()>, size: Size, scale: f32) -> Vec<bool> {
        let empty = pixels(Element::<()>::from(space()), size, scale);
        let framed = pixels(framed.into(), size, scale);
        (framed.as_chunks::<4>().0.iter())
            .zip(empty.as_chunks::<4>().0)
            .map(|(dot, ground)| {
                dot.iter()
                    .zip(ground)
                    .map(|(a, b)| u32::from(a.abs_diff(*b)))
                    .sum::<u32>()
                    > 6
            })
            .collect()
    }

    /// How many of them there are.
    fn inked(framed: Framed<'static, ()>, scale: f32) -> usize {
        let lit = lit(framed, Size::new(80.0, 60.0), scale);
        lit.into_iter().filter(|dot| *dot).count()
    }

    #[test]
    fn every_line_is_drawn_and_a_broken_one_has_less_ink() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            crate::testing::update(|choice| choice.scale = scale);
            let ink = |line, width| {
                let framed = block(60.0, 40.0)
                    .radius(crate::standard::scale::ROUNDED_MD)
                    .border(line, width, Color::WHITE);
                inked(framed, scale)
            };
            let solid = ink(Line::Solid, 3.0);
            for line in [Line::Dashed, Line::Dotted, Line::Double] {
                let part = ink(line, 3.0);
                assert!(
                    part * 10 > solid * 3,
                    "{line:?} at {scale}: {part} of {solid}"
                );
                assert!(
                    part * 10 < solid * 9,
                    "{line:?} at {scale}: {part} of {solid}"
                );
            }
        }
        crate::testing::update(|choice| choice.scale = 1.0);
        assert_eq!(
            inked(block(60.0, 40.0), 1.0),
            0,
            "a box shows nothing by itself"
        );
    }

    /// The line of the table and one of a layer of its own: outside the box and inside it.
    #[test]
    fn a_shadow_falls_beside_the_box_and_an_outline_takes_no_room() {
        let plain = || block(30.0, 20.0).margin(16.0).background(Color::WHITE);
        let own = inked(plain(), 1.0);
        assert_eq!(own, 30 * 20);
        let ring = plain().ring(2.0, Color::WHITE, 0.0);
        assert_eq!(inked(ring, 1.0), 34 * 24);
        assert!(inked(plain().shadow(scale::SHADOW_FLOAT), 1.0) > own + 100);
        assert_eq!(inked(plain().shadow(scale::INSET_SHADOW_SM), 1.0), own);
    }

    #[test]
    fn a_line_at_one_edge_lies_there() {
        for (at, x, y) in [
            (At::Top, 15, 0_usize),
            (At::Right, 29, 10),
            (At::Bottom, 15, 19),
            (At::Left, 0, 10),
        ] {
            let framed = block(30.0, 20.0).side(at, 1.0, Color::WHITE);
            let picture = lit(framed, Size::new(30.0, 20.0), 1.0);
            assert!(picture[y * 30 + x], "{at:?}");
            assert!(!picture[10 * 30 + 15], "{at:?}");
        }
    }
}
