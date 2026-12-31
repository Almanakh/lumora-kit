#![allow(
    clippy::disallowed_methods,
    reason = "the colours of the measured pages"
)]

use super::*;
use crate::measured::{apart, colors, compare, over_white};

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb8(r, g, b)
}

const RED: Color = rgb(255, 0, 0);
const LIME: Color = rgb(0, 255, 0);
const BLUE: Color = rgb(0, 0, 255);
const WHITE: Color = Color::WHITE;
const BLACK: Color = Color::BLACK;
const GOLD: Color = rgb(255, 215, 0);
const TEAL: Color = rgb(0, 128, 128);
const NONE: Color = Color::TRANSPARENT;

fn faint(color: Color, a: f32) -> Color {
    crate::motion::fade(color, a)
}

/// The rules of `effects.list` in the words of the kit.
fn rules() -> Vec<(&'static str, Gradient)> {
    use Toward::{BottomLeft, Right, TopRight};
    let three = [RED, WHITE, BLUE];
    let oklch = |hue| linear(90.0, [RED, BLUE]).space(Space::Oklch(hue));
    vec![
        ("linear-gradient(red, blue)", linear(180.0, [RED, BLUE])),
        (
            "linear-gradient(to right, red, lime, blue)",
            linear(Right, [RED, LIME, BLUE]),
        ),
        (
            "linear-gradient(to top right, red, white, blue)",
            linear(TopRight, three),
        ),
        (
            "linear-gradient(to bottom left, red, white 30%, blue)",
            linear(BottomLeft, [stop(RED), stop(WHITE).at(0.3), stop(BLUE)]),
        ),
        (
            "linear-gradient(30deg, red, white, blue)",
            linear(30.0, three),
        ),
        (
            "linear-gradient(200deg, red 10%, white 40% 60%, blue 90%)",
            linear(
                200.0,
                [
                    stop(RED).at(0.1),
                    stop(WHITE).at(0.4).to(0.6),
                    stop(BLUE).at(0.9),
                ],
            ),
        ),
        (
            "linear-gradient(90deg, red 10px, lime 20px 30px, blue)",
            linear(
                90.0,
                [
                    stop(RED).points(10.0),
                    stop(LIME).points(20.0).to_points(30.0),
                    stop(BLUE),
                ],
            ),
        ),
        (
            "linear-gradient(90deg, red, 25%, blue)",
            linear(90.0, [stop(RED), hint(0.25), stop(BLUE)]),
        ),
        (
            "linear-gradient(90deg, red, 80%, blue)",
            linear(90.0, [stop(RED), hint(0.8), stop(BLUE)]),
        ),
        (
            "linear-gradient(90deg, red 0 25%, gold 25% 50%, teal 50%)",
            linear(
                90.0,
                [
                    stop(RED).to(0.25),
                    stop(GOLD).at(0.25).to(0.5),
                    stop(TEAL).at(0.5),
                ],
            ),
        ),
        (
            "linear-gradient(90deg, red 60%, lime 30%, blue)",
            linear(90.0, [stop(RED).at(0.6), stop(LIME).at(0.3), stop(BLUE)]),
        ),
        (
            "linear-gradient(90deg, red, white, black, lime, blue)",
            linear(90.0, [RED, WHITE, BLACK, LIME, BLUE]),
        ),
        (
            "linear-gradient(90deg, red -50%, blue 150%)",
            linear(90.0, [(RED, -0.5), (BLUE, 1.5)]),
        ),
        (
            "linear-gradient(90deg, red, transparent)",
            linear(90.0, [RED, NONE]),
        ),
        (
            "linear-gradient(90deg, rgba(255, 0, 0, 0.2), rgba(0, 0, 255, 0.9))",
            linear(90.0, [faint(RED, 0.2), faint(BLUE, 0.9)]),
        ),
        (
            "linear-gradient(90deg in oklab, red, blue)",
            linear(90.0, [RED, BLUE]).space(Space::Oklab),
        ),
        (
            "linear-gradient(90deg in oklch, red, blue)",
            oklch(Hue::Shorter),
        ),
        (
            "linear-gradient(90deg in oklch longer hue, red, blue)",
            oklch(Hue::Longer),
        ),
        (
            "linear-gradient(90deg in oklch increasing hue, red, blue)",
            oklch(Hue::Increasing),
        ),
        (
            "linear-gradient(90deg in oklch decreasing hue, red, blue)",
            oklch(Hue::Decreasing),
        ),
        (
            "linear-gradient(90deg in oklch, gold, blue)",
            linear(90.0, [GOLD, BLUE]).space(Space::Oklch(Hue::Shorter)),
        ),
        (
            "linear-gradient(90deg in srgb-linear, red, lime)",
            linear(90.0, [RED, LIME]).space(Space::Linear),
        ),
        (
            "linear-gradient(90deg in hsl, red, blue)",
            linear(90.0, [RED, BLUE]).space(Space::Hsl(Hue::Shorter)),
        ),
        (
            "linear-gradient(90deg in hsl longer hue, gold, teal)",
            linear(90.0, [GOLD, TEAL]).space(Space::Hsl(Hue::Longer)),
        ),
        (
            "linear-gradient(90deg in oklab, red, transparent)",
            linear(90.0, [RED, NONE]).space(Space::Oklab),
        ),
        (
            "repeating-linear-gradient(90deg, red, blue 20px)",
            linear(90.0, [stop(RED), stop(BLUE).points(20.0)]).repeating(),
        ),
        (
            "repeating-linear-gradient(45deg, red 0 6px, white 6px 14px)",
            linear(
                45.0,
                [
                    stop(RED).to_points(6.0),
                    stop(WHITE).points(6.0).to_points(14.0),
                ],
            )
            .repeating(),
        ),
        (
            "repeating-linear-gradient(90deg, red 30%, blue 60%)",
            linear(90.0, [(RED, 0.3), (BLUE, 0.6)]).repeating(),
        ),
        ("radial-gradient(red, blue)", radial([RED, BLUE])),
        (
            "radial-gradient(circle, red, blue)",
            radial([RED, BLUE]).circle(),
        ),
        (
            "radial-gradient(closest-side, red, white, blue)",
            radial(three).reach(Reach::ClosestSide),
        ),
        (
            "radial-gradient(circle closest-side at 30% 40%, red, white, blue)",
            radial(three)
                .circle()
                .reach(Reach::ClosestSide)
                .at(0.3, 0.4),
        ),
        (
            "radial-gradient(closest-corner at 30% 40%, red, white, blue)",
            radial(three).reach(Reach::ClosestCorner).at(0.3, 0.4),
        ),
        (
            "radial-gradient(circle closest-corner at 30% 40%, red, white, blue)",
            radial(three)
                .circle()
                .reach(Reach::ClosestCorner)
                .at(0.3, 0.4),
        ),
        (
            "radial-gradient(farthest-side at 30% 40%, red, white, blue)",
            radial(three).reach(Reach::FarthestSide).at(0.3, 0.4),
        ),
        (
            "radial-gradient(circle farthest-side at 30% 40%, red, white, blue)",
            radial(three)
                .circle()
                .reach(Reach::FarthestSide)
                .at(0.3, 0.4),
        ),
        (
            "radial-gradient(farthest-corner at 30% 40%, red, white, blue)",
            radial(three).at(0.3, 0.4),
        ),
        (
            "radial-gradient(circle farthest-corner at 80% 90%, red, white, blue)",
            radial(three).circle().at(0.8, 0.9),
        ),
        (
            "radial-gradient(circle farthest-side at 120% 50%, red, white, blue)",
            radial(three)
                .circle()
                .reach(Reach::FarthestSide)
                .at(1.2, 0.5),
        ),
        (
            "radial-gradient(circle closest-side at 120% 50%, red, white, blue)",
            radial(three)
                .circle()
                .reach(Reach::ClosestSide)
                .at(1.2, 0.5),
        ),
        (
            "radial-gradient(circle 15px, red, blue)",
            radial([RED, BLUE])
                .circle()
                .reach(Reach::Points(15.0, 15.0)),
        ),
        (
            "radial-gradient(20px 10px at 50% 50%, red, blue)",
            radial([RED, BLUE]).reach(Reach::Points(20.0, 10.0)),
        ),
        (
            "radial-gradient(25% 50% at 50% 50%, red, blue)",
            radial([RED, BLUE]).reach(Reach::Shares(0.25, 0.5)),
        ),
        (
            "radial-gradient(circle 0px, red, blue)",
            radial([RED, BLUE]).circle().reach(Reach::Points(0.0, 0.0)),
        ),
        (
            "radial-gradient(circle 20px, red 5px, white 10px, blue)",
            radial([stop(RED).points(5.0), stop(WHITE).points(10.0), stop(BLUE)])
                .circle()
                .reach(Reach::Points(20.0, 20.0)),
        ),
        (
            "radial-gradient(circle 20px, rgba(255, 0, 0, 0.8), transparent)",
            radial([faint(RED, 0.8), NONE])
                .circle()
                .reach(Reach::Points(20.0, 20.0)),
        ),
        (
            "repeating-radial-gradient(circle, red, blue 10px)",
            radial([stop(RED), stop(BLUE).points(10.0)])
                .circle()
                .repeating(),
        ),
        (
            "repeating-radial-gradient(20px 10px, red, white 50%, blue)",
            radial([stop(RED), stop(WHITE).at(0.5), stop(BLUE)])
                .reach(Reach::Points(20.0, 10.0))
                .repeating(),
        ),
        ("conic-gradient(red, blue)", conic([RED, BLUE])),
        (
            "conic-gradient(red, lime, blue, red)",
            conic([RED, LIME, BLUE, RED]),
        ),
        (
            "conic-gradient(from 90deg, red, blue)",
            conic([RED, BLUE]).from(90.0),
        ),
        (
            "conic-gradient(from 45deg at 30% 40%, red, white, blue)",
            conic(three).from(45.0).at(0.3, 0.4),
        ),
        (
            "conic-gradient(red 0 25%, gold 0 60%, teal 0)",
            conic([stop(RED).to(0.25), stop(GOLD).to(0.6), stop(TEAL).at(0.0)]),
        ),
        (
            "conic-gradient(red 90deg, blue 270deg)",
            conic([stop(RED).degrees(90.0), stop(BLUE).degrees(270.0)]),
        ),
        (
            "conic-gradient(in oklch longer hue, red, red)",
            conic([RED, RED]).space(Space::Oklch(Hue::Longer)),
        ),
        (
            "repeating-conic-gradient(red 0 15deg, white 15deg 30deg)",
            conic([
                stop(RED).to(15.0 / 360.0),
                stop(WHITE).degrees(15.0).to(30.0 / 360.0),
            ])
            .repeating(),
        ),
        (
            "repeating-conic-gradient(from 10deg, red, blue 25%)",
            conic([stop(RED), stop(BLUE).at(0.25)])
                .from(10.0)
                .repeating(),
        ),
    ]
}

#[test]
fn every_point_is_as_in_a_browser() {
    compare("gradient", &rules(), |gradient, numbers| {
        let picture = gradient.picture(Size::new(60.0, 40.0), 1.0);
        let row = 4 * picture.width as usize;
        let ours: Vec<[u8; 3]> = (2..40_usize)
            .step_by(4)
            .flat_map(|y| (2..60_usize).step_by(4).map(move |x| y * row + 4 * x))
            .map(|at| over_white(crate::blend::read(&picture.pixels()[at..])))
            .collect();
        // The browser puts nine colours in place of the curve of a hint and goes straight between them.
        let hinted = gradient.stops.iter().any(|stop| stop.color.is_none());
        let (most, further) = apart(&ours, &colors(numbers), if hinted { 17 } else { 2 });
        // A browser rounds a sharp edge to one side or the other of a point; there may be a few such.
        if further > 2 {
            return Err(format!("{further} of {} points, up to {most}", ours.len()));
        }
        Ok(())
    });
}

/// A window of 40 by 20 with `view` in it, by its points.
fn shot(view: Element<'_, ()>) -> impl Fn(usize, usize) -> [u8; 3] {
    let mut film = crate::testing::Film::new(Size::new(40.0, 20.0), 1.0);
    let pixels = film.frame(view, &[], mouse::Cursor::Unavailable, true).1;
    move |x, y| {
        let at = 4 * (y * 40 + x);
        [pixels[at], pixels[at + 1], pixels[at + 2]]
    }
}

#[test]
fn the_ground_is_under_its_content_and_has_its_corners() {
    use iced::widget::{container, space};
    let plate = crate::parts::frame::frame(space().width(10.0).height(10.0)).background(WHITE);
    let room = container(plate).center_x(40.0).center_y(20.0);
    let way = linear(90.0, [RED, BLUE]).behind(room).radius(8.0);
    let point = shot(way.into());
    assert_eq!(point(20, 10), [255; 3], "the plate is over the ground");
    let ([r, _, b], [r2, _, b2]) = (point(1, 10), point(38, 10));
    assert!(r > 230 && b < 25 && r2 < 25 && b2 > 230, "from red to blue");
    let plain = shot(space().into());
    assert_eq!(point(0, 0), plain(0, 0), "nothing is in the corner");
}

/// The corners are in the picture itself, whatever the renderer makes of it.
#[test]
fn the_corners_are_cut_in_the_picture() {
    let alphas = |size: Size, radius: Radius| {
        let picture = rounded(linear(90.0, [RED, BLUE]).picture(size, 1.0), radius);
        let points = picture.pixels().to_vec();
        move |x: usize, y: usize| points[4 * (y * size.width as usize + x) + 3]
    };
    let one = alphas(Size::new(40.0, 20.0), Radius::default().bottom_right(8.0));
    assert_eq!(
        [one(0, 0), one(39, 0), one(0, 19), one(39, 19)],
        [255, 255, 255, 0]
    );
    assert_eq!(
        [one(31, 19), one(39, 11)],
        [255; 2],
        "where the corner begins"
    );
    // As much is cut as a circle leaves of its square.
    let cut: f32 = (0..20)
        .flat_map(|y| (0..40).map(move |x| (x, y)))
        .map(|(x, y)| 1.0 - f32::from(one(x, y)) / 255.0)
        .sum();
    let left = (1.0 - std::f32::consts::FRAC_PI_4) * 64.0;
    assert!((cut - left).abs() < 0.5, "{cut} of {left}");
    // Corners larger than the box: a pill, as in CSS.
    let pill = alphas(Size::new(40.0, 20.0), Radius::new(100.0));
    let like = alphas(Size::new(40.0, 20.0), Radius::new(10.0));
    for (x, y) in (0..20).flat_map(|y| (0..40).map(move |x| (x, y))) {
        assert_eq!(pill(x, y), like(x, y), "{x} {y}");
    }
}

#[test]
fn a_ground_is_made_again_only_for_another_one() {
    let size = Size::new(40.0, 20.0);
    let ground =
        |to| linear(90.0, [RED, to]).behind(iced::widget::space().width(40.0).height(20.0));
    let first: Ground<'_, ()> = ground(BLUE);
    let tree = Tree {
        tag: first.tag(),
        state: first.state(),
        children: Vec::new(),
    };
    let made = |ground: &Ground<'_, ()>, size| {
        let kept = tree.state.downcast_ref::<Kept>();
        ground.ready(kept, size).map(|handle| handle.id())
    };
    let once = made(&first, size);
    assert!(once.is_some());
    assert_eq!(made(&ground(BLUE), size), once, "the same one again");
    let round = made(&ground(BLUE).radius(4.0), size);
    assert_ne!(round, once, "other corners");
    let once = made(&ground(BLUE), size);
    assert_ne!(made(&ground(LIME), size), once, "another colour");
    let again = made(&first, size);
    assert_ne!(made(&first, Size::new(41.0, 20.0)), again, "another size");
    assert_eq!(made(&first, Size::ZERO), None);
}

#[test]
fn no_colours_and_one_are_no_mistake() {
    let none: [Color; 0] = [];
    let size = Size::new(4.0, 4.0);
    assert!(
        linear(0.0, none)
            .picture(size, 1.0)
            .pixels()
            .iter()
            .all(|byte| *byte == 0)
    );
    let one = conic([GOLD]).repeating().picture(size, 1.0);
    assert!(
        one.pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .all(|point| *point == [255, 215, 0, 255])
    );
}
