//! What of a part is seen through a mask and a shape, and where it is pressed.

use iced::widget::{button, container, space};

use super::*;
use crate::testing::pixels;
use crate::testing::touch::{press, release, run};

const ROOM: Size = Size::new(80.0, 40.0);

/// White as large as [`ROOM`], on black.
fn white() -> Element<'static, ()> {
    container(space().width(ROOM.width).height(ROOM.height))
        .style(|_| Color::WHITE.into())
        .into()
}

/// How much of `part` is seen at each point, from 0 to 255.
fn seen(part: impl Into<Element<'static, ()>>) -> impl Fn(usize, usize) -> u8 {
    let view = container(part).style(|_| Color::BLACK.into());
    let shown = pixels(view.into(), ROOM, 1.0);
    move |x, y| shown[(y * ROOM.width as usize + x) * 4]
}

/// An edge goes from nothing to everything in the depth it is told, evenly; the others are left alone.
#[test]
fn an_edge_fades_as_deep_as_it_is_told() {
    let below = seen(fade(white()).bottom(20.0));
    for y in 0..20 {
        assert_eq!(below(40, y), 255, "line {y}");
    }
    for y in 20..40 {
        // The middle of the line, in shares of the depth.
        let want = 255.0 * (39.5 - y as f32) / 20.0;
        assert!((f32::from(below(40, y)) - want).abs() <= 2.0, "line {y}");
    }
    let sides = seen(fade(white()).left(10.0).right(40.0));
    assert!(sides(2, 20).abs_diff(64) <= 2 && sides(30, 20) == 255);
    assert!(sides(60, 20).abs_diff(124) <= 2);
    // In a corner both edges fade.
    let corner = seen(fade(white()).left(40.0).top(20.0));
    assert!(corner(20, 10).abs_diff(69) <= 3, "{}", corner(20, 10));
}

/// Two edges deeper than the room share it, and nothing that fades is as it was.
#[test]
fn edges_meet_where_there_is_no_room_for_both() {
    let both = seen(fade(white()).top(60.0).bottom(60.0));
    assert!(both(40, 0) < 12 && both(40, 39) < 12);
    assert!(both(40, 19) > 240 && both(40, 20) > 240);
    let plain = seen(fade(white()));
    assert_eq!((plain(0, 0), plain(79, 39)), (255, 255));
}

/// Each shape shows its middle and hides what is past it, where CSS has its edge.
#[test]
fn a_shape_is_where_css_puts_it() {
    let triangle = [(0.5, 0.0), (1.0, 1.0), (0.0, 1.0)];
    type Points = [(usize, usize); 2];
    // A shape, points that are seen and points that are not.
    let cases: [(Shape<'_>, Points, Points); 4] = [
        (Shape::circle(), [(21, 20), (40, 1)], [(18, 20), (25, 3)]),
        (Shape::ellipse(), [(2, 20), (40, 1)], [(5, 5), (76, 36)]),
        (
            Shape::polygon(triangle),
            [(40, 4), (3, 38)],
            [(30, 4), (60, 10)],
        ),
        (
            Shape::inset([5.0, 10.0], 10.0),
            [(20, 5), (10, 20)],
            [(11, 6), (8, 20)],
        ),
    ];
    for (number, (shape, inside, outside)) in cases.into_iter().enumerate() {
        let seen = seen(clip_path(white(), shape));
        for (x, y) in inside {
            assert_eq!(seen(x, y), 255, "shape {number} at {x}, {y}");
        }
        for (x, y) in outside {
            assert_eq!(seen(x, y), 0, "shape {number} at {x}, {y}");
        }
    }
}

/// The colours of a mask mean nothing, and a mask with nothing in it hides everything.
#[test]
fn a_mask_is_how_opaque_it_is() {
    let half = container(space().width(40).height(40)).style(|_| {
        let red = Color {
            g: 0.0,
            b: 0.0,
            ..Color::WHITE
        };
        red.scale_alpha(0.5).into()
    });
    let shown = seen(mask(white(), half));
    assert!(shown(20, 20).abs_diff(128) <= 1 && shown(60, 20) == 0);
    assert_eq!(seen(mask(white(), space()))(20, 20), 0);
}

/// A button cut by a shape is pressed only inside of it; under a mask it is pressed as before.
#[test]
fn what_is_cut_away_is_not_pressed() {
    let key = || -> Element<'static, u8> {
        let all = space().width(ROOM.width).height(ROOM.height);
        button(all).padding(0).on_press(1).into()
    };
    let pressed = |view: Element<'static, u8>, x: f32, y: f32| {
        let place = Point::new(x, y);
        !run(view, ROOM, &[press(place), release(place)]).is_empty()
    };
    for shape in [Shape::circle, Shape::ellipse] {
        assert!(pressed(clip_path(key(), shape()), 40.0, 20.0));
        assert!(!pressed(clip_path(key(), shape()), 3.0, 3.0));
    }
    assert!(pressed(clip_path(key(), Shape::ellipse()), 5.0, 20.0));
    assert!(!pressed(clip_path(key(), Shape::circle()), 5.0, 20.0));
    assert!(pressed(fade(key()).left(40.0).into(), 1.0, 20.0));
}

/// The corners of a plate are round for the mouse too, and no rounder than it has room for.
#[test]
fn a_round_corner_does_not_hold_what_is_past_it() {
    let plate = Rectangle::new(Point::new(10.0, 10.0), Size::new(40.0, 20.0));
    let held = |radius, x, y| holds(plate, radius, Point::new(x, y));
    assert!(held(0.0, 10.5, 10.5) && !held(8.0, 10.5, 10.5));
    assert!(held(8.0, 13.0, 13.0) && held(8.0, 30.0, 10.5) && held(8.0, 10.5, 20.0));
    assert!(held(100.0, 10.5, 20.0) && !held(100.0, 12.0, 12.0));
    assert!(!held(0.0, 9.0, 20.0) && !held(0.0, 30.0, 31.0));
}
