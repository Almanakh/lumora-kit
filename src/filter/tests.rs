#![allow(
    clippy::disallowed_methods,
    reason = "the colours of the measured pages"
)]

use super::*;
use crate::measured::{apart, colors, compare, over_white};

/// The picture the page has: a ramp of two colours, a hole, and an edge that lets through.
fn ramp() -> Picture {
    let point = |x: u8, y: u8| {
        let hole = (8..12).contains(&x) && (5..11).contains(&y);
        let a = match () {
            () if hole => 0,
            () if x >= 18 => 128,
            () => 255,
        };
        [10 * x, 255 - 15 * y, 80, a]
    };
    let points = (0..16).flat_map(|y| (0..24).map(move |x| (x, y)));
    let bytes = points.flat_map(|(x, y)| point(x, y)).collect();
    Picture::from_rgba(24, 16, bytes)
}

fn rules() -> Vec<(&'static str, Filter)> {
    let new = Filter::new;
    let black = Color::BLACK;
    let red = Color::from_rgb8(255, 0, 0);
    let blue = Color::from_rgb8(0, 0, 255);
    let navy = Color::from_rgb8(0, 0, 128);
    vec![
        ("brightness(0.5)", new().brightness(0.5)),
        ("brightness(1.7)", new().brightness(1.7)),
        ("contrast(0.4)", new().contrast(0.4)),
        ("contrast(1.8)", new().contrast(1.8)),
        ("grayscale(1)", new().grayscale(1.0)),
        ("grayscale(0.4)", new().grayscale(0.4)),
        ("sepia(1)", new().sepia(1.0)),
        ("sepia(0.6)", new().sepia(0.6)),
        ("saturate(0.3)", new().saturate(0.3)),
        ("saturate(2.5)", new().saturate(2.5)),
        ("hue-rotate(90deg)", new().hue_rotate(90.0)),
        ("hue-rotate(-140deg)", new().hue_rotate(-140.0)),
        ("invert(1)", new().invert(1.0)),
        ("invert(0.3)", new().invert(0.3)),
        ("opacity(0.4)", new().opacity(0.4)),
        (
            "sepia(1) hue-rotate(60deg) contrast(1.4)",
            new().sepia(1.0).hue_rotate(60.0).contrast(1.4),
        ),
        (
            "contrast(1.4) hue-rotate(60deg) sepia(1)",
            new().contrast(1.4).hue_rotate(60.0).sepia(1.0),
        ),
        ("blur(1px)", new().blur(1.0)),
        ("blur(3px)", new().blur(3.0)),
        ("blur(2px) brightness(0.6)", new().blur(2.0).brightness(0.6)),
        (
            "drop-shadow(4px 3px 0 black)",
            new().drop_shadow(4.0, 3.0, 0.0, black),
        ),
        (
            "drop-shadow(-3px 5px 2px rgba(0, 0, 0, 0.6))",
            new().drop_shadow(-3.0, 5.0, 2.0, crate::motion::fade(black, 0.6)),
        ),
        (
            "drop-shadow(3px 0 0 red) drop-shadow(0 4px 0 blue)",
            new()
                .drop_shadow(3.0, 0.0, 0.0, red)
                .drop_shadow(0.0, 4.0, 0.0, blue),
        ),
        (
            "opacity(0.5) drop-shadow(4px 3px 1px navy)",
            new().opacity(0.5).drop_shadow(4.0, 3.0, 1.0, navy),
        ),
    ]
}

/// Every second point of the measured page, from the second: the picture with 12 points around it.
fn seen(picture: &Picture, room: Padding) -> Vec<[u8; 3]> {
    let (left, top) = (12 - room.left as i32, 12 - room.top as i32);
    let row = 4 * picture.width as usize;
    let point = |x: i32, y: i32| {
        let (x, y) = (
            usize::try_from(x - left).ok()?,
            usize::try_from(y - top).ok()?,
        );
        (4 * x < row && y < picture.height as usize)
            .then(|| over_white(read(&picture.pixels()[y * row + 4 * x..])))
    };
    (1..40)
        .step_by(2)
        .flat_map(|y| (1..48).step_by(2).map(move |x| (x, y)))
        .map(|(x, y)| point(x, y).unwrap_or([255; 3]))
        .collect()
}

#[test]
fn every_point_is_as_in_a_browser() {
    let ramp = ramp();
    compare("filter", &rules(), |filter, numbers| {
        let room = filter.beyond();
        let ours = seen(&filter.whole(&ramp), room);
        // The browser does not spread by the bell curve itself but by two or three plain sums that are
        // near it: a line one point wide keeps a third of its light at a blur of 1 where the curve says 0.4.
        let spread = filter.steps.iter().any(|step| match step {
            Step::Blur(blur) | Step::Cast { blur, .. } => *blur > 0.0,
            Step::Channels(..) | Step::Opacity(_) => false,
        });
        let (most, further) = apart(&ours, &colors(numbers), if spread { 14 } else { 2 });
        if further > 0 {
            return Err(format!("{further} of {} points, up to {most}", ours.len()));
        }
        Ok(())
    });
}

#[test]
fn a_filter_keeps_the_size_and_the_whole_is_larger_by_what_it_says() {
    let ramp = ramp();
    let soft = Filter::new()
        .blur(2.0)
        .drop_shadow(-3.0, 5.0, 0.0, Color::BLACK);
    let cut = soft.picture(&ramp);
    assert_eq!((cut.width, cut.height), (24, 16));
    let room = soft.beyond();
    assert_eq!(
        (room.top, room.right, room.bottom, room.left),
        (6.0, 6.0, 11.0, 9.0)
    );
    let whole = soft.whole(&ramp);
    assert_eq!((whole.width, whole.height), (24 + 15, 16 + 17));
}

#[test]
fn a_colour_goes_the_same_way_as_a_point() {
    let filter = Filter::new().sepia(0.5).hue_rotate(40.0).opacity(0.5);
    let color = Color::from_rgb8(40, 120, 220);
    let point = Picture::from_rgba(1, 1, color.into_rgba8().to_vec());
    let there = filter.picture(&point).pixels().to_vec();
    let here = filter.color(color).into_rgba8();
    let far = here
        .iter()
        .zip(there)
        .map(|(here, there)| here.abs_diff(there));
    assert!(far.max() <= Some(1));
}
