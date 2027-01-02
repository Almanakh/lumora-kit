#![allow(
    clippy::disallowed_methods,
    reason = "the tests write panels and accents, not colours of the look"
)]

use super::*;
use crate::scheme::{Look, Options};

/// Every ground of a palette that a word lies on, or a part is told by.
fn grounds(palette: &Palette) -> [(&'static str, Color); 15] {
    let (t, m) = (&palette.tokens, &palette.materials);
    [
        ("panel", t.panel),
        ("workspace", t.workspace),
        ("card", t.card),
        ("control", t.control),
        ("control_hover", t.control_hover),
        ("hover", t.hover),
        ("selection", t.selection),
        ("edge", t.edge),
        ("grid", t.grid),
        ("base", m.base),
        ("tray", m.tray),
        ("on", m.on),
        ("plate", m.plate[0]),
        ("knob", m.knob[0]),
        ("track", m.track),
    ]
}

fn rgb(of: Color) -> Rgb {
    let [r, g, b, _] = of.into_rgba8();
    [r, g, b]
}

/// The panel of a sample gives the sample back: what a theme says beyond it is its own.
#[test]
fn the_panel_of_a_sample_is_the_sample() {
    for sample in [Palette::dark(), Palette::light()] {
        let made = Seed::new(rgb(sample.tokens.panel)).palette();
        for ((name, want), (_, got)) in grounds(&sample).into_iter().zip(grounds(&made)) {
            let far = oklch::delta_e(want, got);
            assert!(far < 0.02, "{name}: {want:?} and {got:?}, {far:.3} apart");
        }
        for (name, want, got) in [
            ("t1", sample.materials.t1, made.materials.t1),
            ("t2", sample.materials.t2, made.materials.t2),
            ("live", sample.tokens.live, made.tokens.live),
            ("danger", sample.tokens.danger, made.tokens.danger),
            ("accent", sample.tokens.accent, made.tokens.accent),
        ] {
            let far = oklch::delta_e(want, got);
            assert!(far < 0.05, "{name}: {want:?} and {got:?}, {far:.3} apart");
        }
        assert_eq!(made.filled, None, "no accent, no colour of its own");
    }
}

/// Whatever the panel and the accent, the words read on every ground and the signs are seen on the panel.
#[test]
fn any_panel_reads() {
    let accents: [Option<Rgb>; 4] = [
        None,
        Some([0x1f, 0x5f, 0xa8]),
        Some([0xff, 0xd4, 0x00]),
        Some([0x80, 0x80, 0x80]),
    ];
    let mut short = Vec::new();
    for l in 0..=10u8 {
        for hue in [20.0_f32, 110.0, 200.0, 290.0] {
            let panel = rgb(oklch::on_screen(oklch::from_lch(Lch {
                l: f32::from(l) / 10.0,
                c: 0.03,
                h: hue.to_radians(),
            })));
            for accent in accents {
                let mut seed = Seed::new(panel);
                seed.accent = accent;
                let palette = seed.palette();
                let look = Look::build(palette, Options::default());
                let (t, m) = (&look.colors, &look.materials);
                let mut ask = |what: &str, ink: Color, on: Color, floor: f32| {
                    let ratio = ink::contrast(ink, on);
                    if ratio < floor {
                        short.push(format!("{panel:02x?} {accent:02x?} {what}: {ratio:.2}"));
                    }
                };
                for (name, ground) in [
                    ("panel", t.panel),
                    ("workspace", t.workspace),
                    ("window", m.base),
                    ("tray", m.tray),
                    ("plate", m.plate[0]),
                    ("selection", t.selection),
                ] {
                    ask(
                        &format!("the main text on the {name}"),
                        m.t1,
                        ground,
                        TEXT_MIN,
                    );
                }
                ask("the quiet text", m.t3, t.panel, TEXT_MIN);
                ask("the quiet text of a field", m.t3, t.workspace, TEXT_MIN);
                for (name, sign) in [
                    ("accent", t.accent),
                    ("live", t.live),
                    ("danger", t.danger),
                    ("warning", t.warning),
                    ("icon", m.icon),
                ] {
                    ask(name, sign, t.panel, GRAPHIC_MIN);
                }
            }
        }
    }
    assert!(short.is_empty(), "{}: {short:#?}", short.len());
}

/// The accent of a theme is in what is chosen, on and done, as it was given where it is seen.
#[test]
fn the_accent_is_where_something_is_on() {
    let blue = [0x1f, 0x5f, 0xa8];
    let palette = Seed::new([0xfb, 0xf7, 0xef]).accent(blue).palette();
    assert_eq!(palette.tokens.accent, accent::color(blue));
    assert_eq!(palette.tokens.accent_fill, accent::color(blue));
    assert_eq!(palette.filled, Some(accent::color(blue)));
    // Blue mixed into cream is grey.
    let chosen = oklch::lch(palette.tokens.selection);
    let hue = oklch::lch(accent::color(blue)).h;
    let turn = (chosen.h - hue).to_degrees().rem_euclid(360.0);
    assert!(
        chosen.c > 0.015 && turn.min(360.0 - turn) < 12.0,
        "{:?}",
        palette.tokens.selection
    );
}

/// A button on a cream panel is a deeper cream and not a grey.
#[test]
fn the_tint_goes_on_with_the_steps() {
    let seed = Seed::new([0xfb, 0xf7, 0xef]).base([0xe7, 0xdd, 0xcc]);
    let palette = seed.palette();
    let chroma = |of: Color| oklch::lch(of).c;
    let panel = chroma(palette.tokens.panel);
    for (name, ground) in [
        ("control", palette.tokens.control),
        ("knob", palette.materials.knob[0]),
        ("track", palette.materials.track),
    ] {
        assert!(chroma(ground) > panel, "{name}: {ground:?}");
    }
    assert_eq!(palette.materials.base, accent::color([0xe7, 0xdd, 0xcc]));
}

/// A warning is no second danger: on a tinted light panel it goes toward amber.
#[test]
fn a_warning_is_not_danger() {
    for panel in [[0xf6, 0xf9, 0xfc], [0xf4, 0xf7, 0xf0], [0xfb, 0xf7, 0xef]] {
        let look = Look::build(Seed::new(panel).palette(), Options::default());
        let hue = oklch::lch(look.colors.warning).h.to_degrees();
        assert!((50.0..=100.0).contains(&hue), "{panel:02x?}: {hue:.0}°");
    }
}
