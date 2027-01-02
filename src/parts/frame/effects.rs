//! What is done to a box as to one picture, with all that is in it: `opacity`, `filter`, `transform`, a
//! round `overflow: hidden`; to what lies under it: `backdrop-filter`; and how the two are put together:
//! `mix-blend-mode`.

use iced::advanced::Renderer as _;
use iced::advanced::renderer::{self, Filter, Group};
use iced::border::Radius;
use iced::{Affine, Point, Radians, Rectangle, Renderer, Shadow, Vector, mouse};

use crate::blend::Mode;
use crate::standard::ShadowLayer;

/// How many shadows by its shape a box may have: each draws the box once more.
const SHADOWS: usize = 4;

/// The effects of a box: none, until it is told of one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::parts) struct Effects {
    pub opacity: f32,
    pub filter: Filter,
    pub backdrop: Filter,
    pub translate: Vector,
    pub rotate: Radians,
    pub scale: f32,
    pub transform: Affine,
    /// The point that stays, in shares of the box.
    pub origin: Point,
    pub blend: Mode,
    pub isolate: bool,
    /// Shadows by the shape of what is seen; the first lies on top.
    shadows: [Option<Shadow>; SHADOWS],
}

impl Effects {
    /// None of them.
    pub const NONE: Self = Self {
        opacity: 1.0,
        filter: Filter::NONE,
        backdrop: Filter::NONE,
        translate: Vector::ZERO,
        rotate: Radians(0.0),
        scale: 1.0,
        transform: Affine::IDENTITY,
        origin: Point::new(0.5, 0.5),
        blend: Mode::Normal,
        isolate: false,
        shadows: [None; SHADOWS],
    };

    /// The layers of a shadow by the shape of the box: those inside of it are left out, and none grows.
    pub fn drop(&mut self, layers: &[ShadowLayer]) {
        let mut layers = crate::finish::letter_shadows(layers);
        self.shadows = std::array::from_fn(|_| layers.next());
    }

    /// Whether the box is drawn as one picture. Such a box lies over its neighbours, as one with a
    /// `z-index` of its own does.
    #[cfg(feature = "flex")]
    pub fn any(&self) -> bool {
        *self
            != Self {
                origin: self.origin,
                ..Self::NONE
            }
    }

    /// Where the box goes, in the order of the properties of CSS: `translate`, `rotate`, `scale` and the
    /// rest of `transform`, so the last of them is done first.
    fn way(&self, bounds: Rectangle) -> Affine {
        let origin = Point::new(
            bounds.x + bounds.width * self.origin.x,
            bounds.y + bounds.height * self.origin.y,
        );
        let mut way = self.transform;
        if self.scale != 1.0 {
            way = way.then(Affine::scale(self.scale, self.scale));
        }
        if self.rotate.0 != 0.0 {
            way = way.then(Affine::rotate(self.rotate));
        }
        if way != Affine::IDENTITY {
            way = way.around(origin);
        }
        way.then(Affine::translate(self.translate.x, self.translate.y))
    }

    /// The mouse for the box `bounds` and what is in it: a turned box is pressed where it is seen.
    pub fn cursor(&self, bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Cursor {
        let way = self.way(bounds);
        if way == Affine::IDENTITY {
            return cursor;
        }
        let Some(back) = way.inverse() else {
            return mouse::Cursor::Unavailable;
        };
        match cursor {
            mouse::Cursor::Available(at) => mouse::Cursor::Available(back.apply(at)),
            mouse::Cursor::Levitating(at) => mouse::Cursor::Levitating(back.apply(at)),
            mouse::Cursor::Unavailable => mouse::Cursor::Unavailable,
        }
    }

    /// How far what opens from the box goes with it. A menu is not turned with its button.
    pub fn moved(&self, bounds: Rectangle) -> Vector {
        self.way(bounds).apply(bounds.center()) - bounds.center()
    }

    /// What of the box may be seen in `viewport`: also what a blur carries into it.
    pub fn view(&self, bounds: Rectangle, viewport: &Rectangle) -> Rectangle {
        match self.way(bounds).inverse() {
            Some(back) => back.around_bounds(*viewport).expand(self.filter.reach()),
            None => *viewport,
        }
    }

    /// Draws the box `bounds`, `paint`, with everything that is done to it.
    pub fn draw(
        &self,
        renderer: &mut Renderer,
        bounds: Rectangle,
        radius: Radius,
        viewport: &Rectangle,
        paint: impl Fn(&mut Renderer, &Rectangle),
    ) {
        let group = Group {
            radius,
            opacity: self.opacity,
            filter: self.filter,
            backdrop: self.backdrop,
            transform: self.way(bounds),
            blend: self.blend.into(),
            isolate: self.isolate,
            ..Group::new(bounds)
        };
        let view = self.view(bounds, viewport);
        let shadows: Vec<Shadow> = self.shadows.iter().flatten().copied().collect();
        renderer::draw_with_shadows(renderer, group, &shadows, &view, paint);
    }
}

/// Draws `paint` so that only what is inside `bounds` and its round corners is seen.
pub(super) fn cut(
    renderer: &mut Renderer,
    bounds: Rectangle,
    radius: Radius,
    viewport: &Rectangle,
    paint: impl FnOnce(&mut Renderer, &Rectangle),
) {
    let Some(view) = viewport.intersection(&bounds) else {
        return;
    };
    if radius == Radius::default() {
        crate::finish::lifted(renderer, &view, |renderer| paint(renderer, &view));
        return;
    }
    let group = Group {
        clip: true,
        radius,
        ..Group::new(bounds)
    };
    renderer.with_group(group, |renderer| paint(renderer, &view));
}

/// The words of the effects for a box whose `Effects` are in the given field: a `frame` and a box of
/// `flex` have the same ones.
macro_rules! words {
    ($($field:ident).+) => {
        /// How much of the box is seen, from 0 to 1, with all that is in it and its shadow (`opacity`): where
        /// its parts overlap, the lower ones do not show through. What is not seen at all is still
        /// pressed, as in a browser.
        pub fn opacity(mut self, opacity: f32) -> Self {
            self.$($field).+.opacity = opacity;
            self
        }

        /// What is done to the box as to a picture (`filter`):
        /// `Filter::NONE.grayscale(1.0).blur(2.0)`. The filter is that of iced, `iced::Filter`.
        pub fn filter(mut self, filter: iced::Filter) -> Self {
            self.$($field).+.filter = filter;
            self
        }

        /// A shadow of what is seen of the box, by its shape (`filter: drop-shadow()`): of a cut picture, of
        /// letters without a ground, of the hole in a ring. `.shadow(…)` is that of the box itself, and
        /// cheaper: here all of the box is drawn once more for each layer, and there may be four.
        ///
        /// The layers are those of `.shadow(…)` and as soft as they are there, where the third number of
        /// `drop-shadow()` is half as large. They do not grow, and one inside of the box is left out.
        pub fn drop_shadow(mut self, layers: &[crate::standard::ShadowLayer]) -> Self {
            self.$($field).+.drop(layers);
            self
        }

        /// How the box is laid on what is under it (`mix-blend-mode`): `Mode::Multiply` is a film over a
        /// picture. It sees what has been drawn under it as far as the nearest box around that is a
        /// picture of its own: one with an effect, or told to be one with `isolate`.
        pub fn blend(mut self, mode: crate::blend::Mode) -> Self {
            self.$($field).+.blend = mode;
            self
        }

        /// What is blended inside of the box does not see what is under it (`isolation: isolate`).
        pub fn isolate(mut self) -> Self {
            self.$($field).+.isolate = true;
            self
        }

        /// What is done to the part of the window under the box, within its corners (`backdrop-filter`):
        /// `Filter::NONE.blur(12.0)` under a ground that lets it through is frosted glass. The ready plate
        /// is [`glass`](crate::parts::glass::glass).
        pub fn backdrop(mut self, filter: iced::Filter) -> Self {
            self.$($field).+.backdrop = filter;
            self
        }

        /// A turn clockwise (`rotate`): `Degrees(-6.0)`. The box keeps its place in the layout, and is
        /// pressed where it is seen.
        pub fn rotate(mut self, angle: impl Into<iced::Radians>) -> Self {
            self.$($field).+.rotate = angle.into();
            self
        }

        /// Larger or smaller, without moving its neighbours (`scale`). It is a picture that is stretched: what
        /// grows much is not sharp.
        pub fn scale(mut self, by: f32) -> Self {
            self.$($field).+.scale = by;
            self
        }

        /// A move from its place, without moving its neighbours (`translate`).
        pub fn translate(mut self, x: f32, y: f32) -> Self {
            self.$($field).+.translate = iced::Vector::new(x, y);
            self
        }

        /// Anything else (`transform`), done before the scale, the turn and the move:
        /// `Affine::skew(Degrees(10.0), Degrees(0.0))`.
        pub fn transform(mut self, transform: iced::Affine) -> Self {
            self.$($field).+.transform = transform;
            self
        }

        /// The point that stays when the box turns or grows, in shares of it (`transform-origin`); its
        /// middle by default.
        pub fn origin(mut self, x: f32, y: f32) -> Self {
            self.$($field).+.origin = iced::Point::new(x, y);
            self
        }
    };
}
pub(in crate::parts) use words;

#[cfg(test)]
mod tests {
    use iced::widget::{button, container, space};
    use iced::{Color, Degrees, Element, Size};

    use super::*;
    use crate::parts::frame::{Framed, frame};
    use crate::standard::ShadowColor;
    use crate::standard::scale;
    use crate::testing::pixels;
    use crate::testing::touch::{press, release, run};

    const ROOM: Size = Size::new(80.0, 80.0);

    #[allow(
        clippy::disallowed_methods,
        reason = "colours with numbers that are easy to tell apart"
    )]
    fn ink(rgb: u32) -> Color {
        let [_, r, g, b] = rgb.to_be_bytes();
        Color::from_rgb8(r, g, b)
    }

    /// A box 40 × 20 in the middle of [`ROOM`], red with a dark half.
    fn halves() -> Framed<'static, ()> {
        let dark = container(space().width(20).height(20)).style(move |_| ink(0x20_10_00).into());
        frame(dark).width(40).height(20).background(ink(0xe0_30_20))
    }

    fn shown(framed: Framed<'static, ()>) -> Vec<u8> {
        let view: Element<'static, ()> = container(framed)
            .center(ROOM.width)
            .style(move |_| ink(0x40_80_c0).into())
            .into();
        pixels(view, ROOM, 1.0)
    }

    fn at(shown: &[u8], x: usize, y: usize) -> [u8; 3] {
        let point = (y * ROOM.width as usize + x) * 4;
        [shown[point], shown[point + 1], shown[point + 2]]
    }

    /// Half of a box is the mean of the box and of what is under it at every point of it, its shadow and
    /// the overlap of its parts too.
    #[test]
    fn opacity_is_of_the_whole_box() {
        let box_ = || halves().shadow(scale::SHADOW_MD).radius(6.0);
        let (whole, half) = (shown(box_()), shown(box_().opacity(0.5)));
        let none = shown(box_().opacity(0.0));
        for (at, seen) in half.iter().enumerate() {
            let mean = (u16::from(whole[at]) + u16::from(none[at])) / 2;
            let off = u16::from(*seen).abs_diff(mean);
            assert!(off <= 2, "point {at}: {seen}, the mean is {mean}");
        }
    }

    /// A quarter of a turn stands the box on end: the dark half, on the left before, is on top.
    #[test]
    fn a_box_turns_around_its_middle() {
        let shown = shown(halves().rotate(Degrees(90.0)));
        assert_eq!(at(&shown, 40, 25), [0x20, 0x10, 0x00]);
        assert_eq!(at(&shown, 40, 55), [0xe0, 0x30, 0x20]);
        assert_eq!(
            at(&shown, 25, 40),
            [0x40, 0x80, 0xc0],
            "nothing where it lay"
        );
    }

    /// The scale is done before the turn and the turn before the move, as the properties of CSS are.
    #[test]
    fn the_order_is_that_of_css() {
        let turned = halves()
            .translate(0.0, -10.0)
            .rotate(Degrees(90.0))
            .scale(1.5);
        let shown = shown(turned);
        // 30 wide and 60 high, ten points higher: from 0 to 60, and dark as far as 30.
        assert_eq!(at(&shown, 27, 2), [0x20, 0x10, 0x00]);
        assert_eq!(at(&shown, 52, 27), [0x20, 0x10, 0x00]);
        assert_eq!(at(&shown, 52, 57), [0xe0, 0x30, 0x20]);
        assert_eq!(at(&shown, 52, 63), [0x40, 0x80, 0xc0]);
    }

    /// What is in the box does not show past its round corners, and the line around it is whole.
    #[test]
    fn round_corners_cut_the_content() {
        let content =
            || container(space().width(40).height(40)).style(move |_| ink(0xff_ff_ff).into());
        let round = |cut: bool| {
            let framed = frame(content()).width(40).height(40).radius(20.0);
            shown(if cut { framed.clip() } else { framed })
        };
        assert_eq!(at(&round(false), 21, 21), [0xff; 3]);
        assert_eq!(at(&round(true), 21, 21), [0x40, 0x80, 0xc0]);
        assert_eq!(at(&round(true), 40, 40), [0xff; 3]);
    }

    /// A living box is laid on the window by the numbers of [`Mode::color`], half clear too. In a box of its
    /// own it has nothing under it, and stays as it is.
    #[test]
    fn a_box_is_blended_as_two_colours_are() {
        let (under, over) = (ink(0x40_80_c0), ink(0xe0_30_20));
        for mode in Mode::ALL {
            for share in [1.0, 0.5] {
                let seen = at(&shown(halves().blend(mode).opacity(share)), 52, 40);
                let want = mode.color(under, over.scale_alpha(share)).into_rgba8();
                let near = (0..3).all(|channel| seen[channel].abs_diff(want[channel]) <= 2);
                assert!(
                    near,
                    "{mode:?} at {share}: {seen:?}, two colours are {want:?}"
                );
            }
            let alone = frame(halves().blend(mode)).isolate();
            assert_eq!(at(&shown(alone), 52, 40), [0xe0, 0x30, 0x20], "{mode:?}");
        }
    }

    /// The shadow is that of what is seen: of the dark half alone, and not of the box. The first layer
    /// lies over the second.
    #[test]
    fn a_shadow_by_the_shape_has_the_shape() {
        let layer = |x, y, rgb| ShadowLayer::new(x, y, 0.0, ShadowColor::Own(ink(rgb)));
        let dark = container(space().width(20).height(20)).style(move |_| ink(0x20_10_00).into());
        let layers = [layer(0.0, 20.0, 0xff_ff_ff), layer(10.0, 20.0, 0x00_ff_00)];
        // The box goes from 20 to 60 and from 30 to 50; the half ends at 40.
        let shown = shown(frame(dark).width(40).height(20).drop_shadow(&layers));
        assert_eq!(at(&shown, 30, 40), [0x20, 0x10, 0x00]);
        assert_eq!(at(&shown, 35, 60), [0xff; 3], "the first lies on top");
        assert_eq!(
            at(&shown, 45, 60),
            [0x00, 0xff, 0x00],
            "the second beside it"
        );
        assert_eq!(
            at(&shown, 55, 60),
            [0x40, 0x80, 0xc0],
            "nothing of the empty half"
        );
    }

    /// A button in a turned box is pressed where it is seen, and not where it was laid.
    #[test]
    fn a_turned_box_is_pressed_where_it_is_seen() {
        let view = || -> Element<'static, u8> {
            let key = button(space().width(40).height(20)).padding(0).on_press(1);
            container(frame(key).rotate(Degrees(90.0)))
                .center(ROOM.width)
                .into()
        };
        let pressed = |x: f32, y: f32| {
            let place = Point::new(x, y);
            run(view(), ROOM, &[press(place), release(place)])
        };
        assert_eq!(pressed(40.0, 23.0), [1], "on its end");
        assert!(pressed(23.0, 40.0).is_empty(), "where it lay");
    }
}
