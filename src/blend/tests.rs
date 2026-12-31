#![allow(
    clippy::disallowed_methods,
    reason = "the colours of the measured pages"
)]

use super::*;
use crate::measured::{apart, colors, compare, over_white};

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    crate::motion::fade(Color::from_rgb8(r, g, b), a)
}

/// The pairs of the measured page: what is below and what is above.
fn pairs() -> [(Color, Color); 11] {
    let rust = rgba(200, 60, 20, 1.0);
    let sky = rgba(40, 120, 220, 1.0);
    let cream = rgba(250, 240, 200, 1.0);
    let pine = rgba(20, 40, 30, 1.0);
    let leaf = rgba(90, 200, 110, 1.0);
    [
        (rust, sky),
        (sky, rust),
        (cream, pine),
        (pine, cream),
        (rgba(128, 128, 128, 1.0), rgba(255, 0, 90, 1.0)),
        (Color::BLACK, Color::WHITE),
        (Color::WHITE, Color::BLACK),
        (leaf, leaf),
        (rgba(200, 60, 20, 0.6), sky),
        (rust, rgba(40, 120, 220, 0.4)),
        (rgba(200, 60, 20, 0.6), rgba(40, 120, 220, 0.4)),
    ]
}

#[test]
fn every_mode_is_as_in_a_browser() {
    let names = [
        "normal",
        "multiply",
        "screen",
        "overlay",
        "darken",
        "lighten",
        "color-dodge",
        "color-burn",
        "hard-light",
        "soft-light",
        "difference",
        "exclusion",
        "hue",
        "saturation",
        "color",
        "luminosity",
        "plus-lighter",
    ];
    let modes: Vec<_> = names.into_iter().zip(Mode::ALL).collect();
    compare("blend", &modes, |mode, numbers| {
        let ours = pairs().map(|(below, above)| over_white(mode.color(below, above)));
        let theirs = colors(numbers);
        match apart(&ours, &theirs, 2) {
            (_, 0) => Ok(()),
            (most, _) => Err(format!("up to {most}: {ours:?} and {theirs:?}")),
        }
    });
}

#[test]
fn every_mix_is_as_in_a_browser() {
    let (red, lime, blue) = (
        rgba(255, 0, 0, 1.0),
        rgba(0, 255, 0, 1.0),
        rgba(0, 0, 255, 1.0),
    );
    let (gold, teal) = (rgba(255, 215, 0, 1.0), rgba(0, 128, 128, 1.0));
    let white = Color::WHITE;
    let oklch = Space::Oklch;
    let mixes = [
        ("in srgb, red 30%, blue", mix(Space::Srgb, red, blue, 0.7)),
        (
            "in srgb, red 50%, rgba(0, 0, 255, 0.4)",
            mix(Space::Srgb, red, rgba(0, 0, 255, 0.4), 0.5),
        ),
        (
            "in srgb-linear, red, lime",
            mix(Space::Linear, red, lime, 0.5),
        ),
        ("in oklab, gold, teal", mix(Space::Oklab, gold, teal, 0.5)),
        (
            "in oklab, red 80%, transparent",
            mix(Space::Oklab, red, Color::TRANSPARENT, 0.2),
        ),
        (
            "in oklch, gold, teal",
            mix(oklch(Hue::Shorter), gold, teal, 0.5),
        ),
        (
            "in oklch, red 20%, blue",
            mix(oklch(Hue::Shorter), red, blue, 0.8),
        ),
        (
            "in oklch longer hue, red 20%, blue",
            mix(oklch(Hue::Longer), red, blue, 0.8),
        ),
        (
            "in oklch increasing hue, gold 40%, teal",
            mix(oklch(Hue::Increasing), gold, teal, 0.6),
        ),
        (
            "in oklch decreasing hue, gold 40%, teal",
            mix(oklch(Hue::Decreasing), gold, teal, 0.6),
        ),
        (
            "in oklch, white, blue",
            mix(oklch(Hue::Shorter), white, blue, 0.5),
        ),
        (
            "in hsl, gold, teal",
            mix(Space::Hsl(Hue::Shorter), gold, teal, 0.5),
        ),
        (
            "in hsl longer hue, gold 25%, teal",
            mix(Space::Hsl(Hue::Longer), gold, teal, 0.75),
        ),
        (
            "in hsl, white 40%, red",
            mix(Space::Hsl(Hue::Shorter), white, red, 0.6),
        ),
    ];
    compare("mix", &mixes, |mixed, numbers| {
        let (ours, theirs) = ([over_white(*mixed)], colors(numbers));
        match apart(&ours, &theirs, 1) {
            (_, 0) => Ok(()),
            (most, _) => Err(format!("up to {most}: {ours:?} and {theirs:?}")),
        }
    });
}
