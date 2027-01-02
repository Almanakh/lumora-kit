//! What a style sheet draws and moves without a picture file: gradients, filters, blend modes, colour
//! mixes, cuts, masks and keyframes. The picture on it is made of three gradients.
//!
//! ```text
//! cargo run --example effects
//! ```

#![allow(
    clippy::disallowed_methods,
    reason = "a drawing has colours of its own, as an application would"
)]

use iced::widget::{Row, column, container, image, space, stack, text};
use iced::{Alignment, Color, Element, Length, Size, Vector};
use lumora_kit::blend::{self, Hue, Mode, Space};
use lumora_kit::filter::{Filter, Picture};
use lumora_kit::gradient::{Gradient, Reach, Toward, conic, linear, radial, stop};
use lumora_kit::keyframes::{Direction, Ease, Jump, Repeat, keyframes, play};
use lumora_kit::parts::frame::frame;
use lumora_kit::parts::mask::{Shape, clip_path, fade, mask};
use lumora_kit::parts::prose;
use lumora_kit::scheme::{self, Look, Options, Palette};
use lumora_kit::standard::{ShadowColor, ShadowLayer, scale};
use lumora_kit::{motion, theme};

const SKY: Color = Color::from_rgb8(0x1d, 0x4e, 0xd8);
const DUSK: Color = Color::from_rgb8(0xf4, 0x3f, 0x5e);
const SUN: Color = Color::from_rgb8(0xfa, 0xcc, 0x15);
const LEAF: Color = Color::from_rgb8(0x10, 0xb9, 0x81);
const LIGHT: Color = Color::from_rgb8(0xd4, 0xd4, 0xd4);
const DARK: Color = Color::from_rgb8(0x52, 0x52, 0x52);

/// A tile of the page.
const TILE: Size = Size::new(112.0, 72.0);

pub struct Page {
    /// The picture as it is, and what a filter or a blend mode made of it, with its name.
    filtered: Vec<(&'static str, Picture)>,
    blended: Vec<(&'static str, Picture)>,
}

impl Page {
    /// The pictures are made once, here: a view only shows them.
    #[allow(clippy::new_without_default, reason = "iced asks for a function")]
    pub fn new() -> Self {
        let scale = 2.0;
        let sky = linear(Toward::Bottom, [SKY, DUSK]).picture(TILE, scale);
        let sun = radial([stop(SUN).to_points(8.0), stop(Color::TRANSPARENT)])
            .circle()
            .reach(Reach::Points(26.0, 26.0))
            .at(0.68, 0.45)
            .picture(TILE, scale);
        let hills = radial([stop(LEAF).to(0.98), stop(Color::TRANSPARENT)])
            .reach(Reach::Shares(0.6, 0.6))
            .at(0.25, 1.2)
            .picture(TILE, scale);
        let picture = Mode::Normal.picture(&Mode::Screen.picture(&sky, &sun), &hills);
        let rays = conic([stop(LIGHT).to(0.05), stop(DARK).at(0.05).to(0.1)])
            .repeating()
            .picture(TILE, scale);
        let filters = [
            ("as it is", Filter::new()),
            ("blur", Filter::new().blur(8.0)),
            ("sepia", Filter::new().sepia(1.0)),
            ("hue-rotate", Filter::new().hue_rotate(120.0)),
        ];
        let shade = motion::fade(Color::BLACK, 0.8);
        let shade = Filter::new().drop_shadow(5.0, 6.0, 3.0, shade);
        // The shadow of a shape: a ring, with nothing inside it and around it.
        let ring = [
            stop(Color::TRANSPARENT).to(0.6),
            stop(SUN).at(0.65).to(0.93),
            stop(Color::TRANSPARENT).at(0.98),
        ];
        let ring = (radial(ring).circle().reach(Reach::Points(26.0, 26.0))).picture(TILE, scale);
        let modes = [
            ("multiply", Mode::Multiply),
            ("overlay", Mode::Overlay),
            ("difference", Mode::Difference),
            ("soft-light", Mode::SoftLight),
            ("luminosity", Mode::Luminosity),
        ];
        Self {
            filtered: (filters.into_iter())
                .map(|(name, filter)| (name, filter.picture(&picture)))
                .chain([("drop-shadow", shade.picture(&ring))])
                .collect(),
            blended: (modes.into_iter())
                .map(|(name, mode)| (name, mode.picture(&picture, &rays)))
                .collect(),
        }
    }

    /// Nothing on the page says anything: what moves, moves by itself.
    pub fn update(&mut self, (): ()) {}

    pub fn view(&self) -> Element<'_, ()> {
        let pie = conic([stop(SKY).to(0.45), stop(LEAF).to(0.7), stop(SUN).to(1.0)]);
        let wheel = conic([DUSK, DUSK]).space(Space::Oklch(Hue::Longer));
        let gradients = [
            ("linear", linear(Toward::BottomRight, [SKY, DUSK])),
            (
                "in oklch",
                linear(Toward::BottomRight, [SKY, SUN]).space(Space::Oklch(Hue::Shorter)),
            ),
            ("radial", radial([SUN, DUSK, SKY]).at(0.3, 0.3)),
            ("conic", wheel),
            ("sharp edges", pie),
        ];
        let page = column![
            line(
                "Gradients",
                gradients.map(|(name, gradient)| tile(name, ground(gradient)))
            ),
            line(
                "Filters",
                (self.filtered.iter()).map(|(name, made)| tile(name, shown(made)))
            ),
            line(
                "Blend modes",
                (self.blended.iter()).map(|(name, made)| tile(name, shown(made)))
            ),
            line("Cuts, masks and blending", self.cut()),
            line("Keyframes", moving()),
        ];
        container(page.spacing(scale::SPACE_5))
            .padding(scale::SPACE_6)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Page {
    /// Living parts: each could hold a button or a film as well, and is made anew in every frame.
    fn cut(&self) -> [Element<'_, ()>; 5] {
        let picture = || shown(&self.filtered[0].1);
        let star: Vec<(f32, f32)> = (0..10)
            .map(|at| {
                let reach = if at % 2 == 0 { 0.5 } else { 0.22 };
                let (sin, cos) = (f32::from(at as u8) * std::f32::consts::PI / 5.0).sin_cos();
                (
                    0.5 + reach * sin * TILE.height / TILE.width,
                    0.5 - reach * cos,
                )
            })
            .collect();
        let shade = [ShadowLayer::new(2.0, 4.0, 8.0, ShadowColor::Black(0.8))];
        let word = || {
            let letters = text("iced")
                .size(40)
                .font(theme::font_bold())
                .color(Color::WHITE);
            container(letters).center(Length::Fill)
        };
        let film =
            container(space().width(TILE.width).height(TILE.height / 2.0)).style(|_| LIGHT.into());
        [
            tile(
                "clip-path",
                frame(clip_path(picture(), Shape::polygon(star)))
                    .drop_shadow(&shade)
                    .into(),
            ),
            tile(
                "fading edges",
                fade(picture()).left(40.0).right(40.0).into(),
            ),
            tile("mask", mask(picture(), word())),
            tile(
                "difference",
                stack![picture(), frame(word()).blend(Mode::Difference)].into(),
            ),
            tile(
                "saturation",
                stack![picture(), frame(film).blend(Mode::Saturation)].into(),
            ),
        ]
    }
}

/// A heading and its tiles.
fn line<'a>(name: &'a str, tiles: impl IntoIterator<Item = Element<'a, ()>>) -> Element<'a, ()> {
    let tiles = Row::with_children(tiles).spacing(scale::SPACE_3);
    column![prose::heading(prose::Level::Three, name), tiles]
        .spacing(scale::SPACE_2)
        .into()
}

fn tile<'a>(name: &'a str, of: Element<'a, ()>) -> Element<'a, ()> {
    column![of, prose::caption(name)]
        .spacing(scale::SPACE_1)
        .align_x(Alignment::Center)
        .into()
}

fn ground(gradient: Gradient) -> Element<'static, ()> {
    let room = space().width(TILE.width).height(TILE.height);
    gradient.behind(room).radius(scale::ROUNDED_LG).into()
}

fn shown(picture: &Picture) -> Element<'static, ()> {
    image(picture.handle.clone())
        .width(TILE.width)
        .height(TILE.height)
        .border_radius(scale::ROUNDED_LG)
        .into()
}

/// A square of `color`, `by` from its place, in a tile of its own.
fn square(color: Color, by: Vector) -> Element<'static, ()> {
    let mark = container(space().width(scale::SPACE_6).height(scale::SPACE_6)).style(move |_| {
        container::Style::default()
            .background(color)
            .border(iced::border::rounded(scale::ROUNDED_MD))
    });
    container(mark)
        .width(TILE.width)
        .height(TILE.height)
        .padding(iced::Padding::ZERO.left(by.x).top(by.y))
        .style(|_| {
            container::Style::default()
                .background(theme::panel())
                .border(iced::border::rounded(scale::ROUNDED_LG))
        })
        .into()
}

fn moving() -> [Element<'static, ()>; 5] {
    let middle = Vector::new(44.0, 24.0);
    let second = std::time::Duration::from_secs(1);
    let pulse = keyframes([(0.5, 0.25)])
        .lasts(second)
        .repeat(Repeat::Forever);
    let way = |ease| {
        let ends = [
            (0.0, Vector::new(8.0, 24.0)),
            (1.0, Vector::new(80.0, 24.0)),
        ];
        (keyframes(ends).lasts(second).ease(ease))
            .direction(Direction::Alternate)
            .repeat(Repeat::Forever)
    };
    let round = [
        (8.0, 8.0),
        (80.0, 8.0),
        (80.0, 40.0),
        (8.0, 40.0),
        (8.0, 8.0),
    ];
    let round = (0..)
        .zip(round)
        .map(|(at, (x, y))| (at as f32 / 4.0, Vector::new(x, y)));
    let colors = [(0.0, SKY), (0.33, DUSK), (0.66, SUN), (1.0, SKY)];
    [
        tile(
            "pulse",
            play(pulse, 1.0, move |light| {
                square(motion::fade(LEAF, light), middle)
            })
            .into(),
        ),
        tile(
            "alternate",
            play(way(Ease::EASE), middle, |by| square(SKY, by)).into(),
        ),
        tile(
            "steps(4)",
            play(way(Ease::Steps(4, Jump::None)), middle, |by| {
                square(DUSK, by)
            })
            .into(),
        ),
        tile(
            "five states",
            play(
                keyframes(round).lasts(4 * second).repeat(Repeat::Forever),
                middle,
                |by| square(SUN, by),
            )
            .into(),
        ),
        tile(
            "colours",
            play(
                (keyframes(colors).lasts(3 * second))
                    .ease(Ease::LINEAR)
                    .repeat(Repeat::Forever),
                SKY,
                move |color| square(blend::mix(Space::Oklab, color, Color::WHITE, 0.1), middle),
            )
            .into(),
        ),
    ]
}

fn main() -> iced::Result {
    scheme::set(Look::build(Palette::dark(), Options::default()));
    iced::application(Page::new, Page::update, Page::view)
        .title("Effects")
        .style(theme::window)
        .window_size((656.0, 680.0))
        .antialiasing(true)
        .run()
}
