#![allow(
    clippy::disallowed_methods,
    reason = "the tests write sample panels and accents, not colours of the look"
)]

use iced::Color;

use super::*;
use crate::oklch::{self, Lch};
use crate::theme::accent;
use crate::theme::palette::{DARK, LIGHT, REC};

fn hex(c: Color) -> String {
    let [r, g, b, _] = c.into_rgba8();
    format!("{r:02x}{g:02x}{b:02x}")
}

fn rgb(text: &str) -> Color {
    let byte = |at: usize| u8::from_str_radix(&text[at..at + 2], 16).expect("hex");
    Color::from_rgb8(byte(0), byte(2), byte(4))
}

fn lch(l: f32, c: f32, h: f32) -> Lch {
    Lch {
        l,
        c,
        h: h.to_radians(),
    }
}

/// What Chrome 159 drew for these colours (`--force-color-profile=srgb`, read from its frame):
/// out of sRGB it clips each channel, it does not map the gamut.
#[test]
fn clipping_is_chromes() {
    for (l, c, h, chrome) in [
        (0.78, 0.155, 59.0, "ff9c43"),
        (0.51, 0.155, 59.0, "a34800"),
        (0.9, 0.3, 140.0, "4bff00"),
        (0.5, 0.3, 260.0, "003eff"),
    ] {
        assert_eq!(hex(oklch::clip(lch(l, c, h))), chrome, "oklch({l} {c} {h})");
    }
    let drop = oklch::relative(rgb("ff9c43"), |x| Lch { l: x.l - 0.27, ..x });
    assert_eq!(hex(drop), "a34800");
}

/// Chrome's `contrast-color()` turns from white to black between #757575 and #767676, where the
/// WCAG contrasts of white and black cross; a blue, a red and the kit's danger go the same way.
#[test]
fn contrast_color_is_chromes() {
    for (ground, chrome) in [
        ("757575", Color::WHITE),
        ("767676", Color::BLACK),
        ("1e90ff", Color::BLACK),
        ("2f6bc4", Color::WHITE),
        ("e8394a", Color::BLACK),
        ("7a7a00", Color::BLACK),
        ("d02020", Color::WHITE),
    ] {
        assert_eq!(ink::contrast_color(rgb(ground)), chrome, "{ground}");
    }
}

/// `color-mix(in oklab, red, blue 30%)` as Chrome draws it.
#[test]
fn mix_is_chromes() {
    let mixed = oklch::on_screen(oklch::mix(rgb("ff0000"), rgb("0000ff"), 0.3));
    assert_eq!(hex(mixed), "ba4d79");
}

/// A second application's meanings, to check the rules on more than the kit's own: brighter
/// series, a quiet last one that stands apart, the same orange.
const BRIGHT: Hues = Hues {
    warning: Hue::new(0.78, 0.155, 59.0).corridor(35.0, 65.0),
    series: [
        Hue::new(0.840, 0.111, 116.4),
        Hue::new(0.782, 0.102, 214.0),
        Hue::new(0.739, 0.131, 301.2),
        Hue::new(0.762, 0.125, 356.1),
        Hue::new(0.753, 0.045, 260.4),
        Hue::new(0.695, 0.043, 184.6).corridor(140.0, 190.0).apart(),
    ],
};

/// Panels of several themes, dark and light, warm and cool, up to the lightest dark one a
/// background colour may give; with each, its own accent and live colour.
const PANELS: [(&str, &str, &str); 9] = [
    ("17181b", "7aa7ff", "6cc48a"),
    ("0f1012", "7aa7ff", "6cc48a"),
    ("f3f4f6", "2f6bc4", "2e8a55"),
    ("090d12", "2fe3ff", "3df2a0"),
    ("31312f", "8fb4dc", "62d39a"),
    ("201b18", "f2bb45", "8fd27f"),
    ("3d3d3d", "7aa7ff", "6cc48a"),
    ("2a1414", "7aa7ff", "6cc48a"),
    ("e9eef2", "2f6bc4", "2e8a55"),
];

/// Ready accents a person may pick, and an orange typed in by hand.
const ACCENTS: [&str; 7] = [
    "7aa7ff", "5fd38d", "b996f0", "5fc9e0", "f08fb4", "e6e8ec", "ff8c00",
];

fn grounds() -> Vec<(String, Around)> {
    let mut out = Vec::new();
    for (panel, own, live) in PANELS {
        let dark = ink::contrast_color(rgb(panel)) == Color::WHITE;
        let accents = std::iter::once(own.to_owned()).chain(ACCENTS.map(str::to_owned));
        for (n, a) in accents.enumerate() {
            let accent = if n == 0 || dark {
                rgb(&a)
            } else {
                let [r, g, b, _] = rgb(&a).into_rgba8();
                accent::shades([r, g, b], true).accent
            };
            for chroma in [1.0, 0.65] {
                out.push((
                    format!("panel {panel}, accent {a}, chroma {chroma}"),
                    Around {
                        panel: rgb(panel),
                        accent,
                        live: rgb(live),
                        danger: REC,
                        series_chroma: chroma,
                    },
                ));
            }
        }
    }
    out
}

/// Every panel × accent × chroma, for the kit's meanings and another application's: the floors
/// hold against the panel, every distance of the rules holds and nothing gave way, and a colour
/// the rules moved keeps a hue in its corridor.
#[test]
fn the_rules_hold_on_every_panel_and_accent() {
    let mut bad = Vec::new();
    for (name, around) in grounds() {
        for (set, hues) in [("kit", Hues::STANDARD), ("bright", BRIGHT)] {
            let d = hues.derive(&around);
            let mut fail = |what: String| bad.push(format!("{set}, {name}: {what}"));
            if ink::contrast(d.warning, around.panel) < ink::TEXT_MIN {
                fail(format!("warning {} below 4.5 : 1", hex(d.warning)));
            }
            if d.warning_gave_way || d.series_gave_way.iter().any(|g| *g) {
                fail("a rule gave way".to_owned());
            }
            let far = |a: Color, b: Color, min: f32| oklch::delta_e(a, b) >= min - 1e-4;
            if !far(d.warning, around.accent, WARNING_ACCENT) {
                fail("warning ~ accent".to_owned());
            }
            if !far(d.warning, around.danger, WARNING_DANGER) {
                fail("warning ~ danger".to_owned());
            }
            for (i, s) in d.series.iter().enumerate() {
                if ink::contrast(*s, around.panel) < ink::GRAPHIC_MIN {
                    fail(format!("series {i} below 3 : 1"));
                }
                if !far(d.warning, *s, WARNING_SERIES) {
                    fail(format!("warning ~ series {i}"));
                }
                for (j, t) in d.series.iter().enumerate().skip(i + 1) {
                    if !far(*s, *t, SERIES) {
                        fail(format!("series {i} ~ series {j}"));
                    }
                }
                let hue = hues.series[i];
                if hue.apart {
                    for (what, n) in [
                        ("accent", around.accent),
                        ("live", around.live),
                        ("danger", around.danger),
                    ] {
                        if !far(*s, n, SERIES) {
                            fail(format!("series {i} ~ {what}"));
                        }
                    }
                }
                let moved = oklch::delta_e(*s, hues.base(&around).1[i]) > 1e-4;
                if moved && !in_corridor(oklch::lch(*s), hue.corridor) {
                    let h = oklch::lch(*s).h.to_degrees();
                    fail(format!("series {i} hue {h:.1} out of its corridor"));
                }
            }
            let moved = oklch::delta_e(d.warning, hues.base(&around).0) > 1e-4;
            let h = oklch::lch(d.warning).h.to_degrees();
            if moved && !in_corridor(oklch::lch(d.warning), hues.warning.corridor) {
                fail(format!("warning hue {h:.1} out of its corridor"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// On the kit's own panels the CSS part alone already holds the floors: the kit's rules only
/// check there, and the colours are what a browser computes from the same CSS.
#[test]
fn on_the_kits_panels_the_floors_need_no_search() {
    for tokens in [DARK, LIGHT] {
        let around = Around::of(&tokens, 1.0);
        let (warning, series) = Hues::STANDARD.base(&around);
        assert!(ink::contrast(warning, tokens.panel) >= ink::TEXT_MIN);
        for s in series {
            assert!(ink::contrast(s, tokens.panel) >= ink::GRAPHIC_MIN);
        }
    }
}

/// The kit's own themes are the template's numbers: `DARK` and `LIGHT` write the
/// `warning` and the series that [`Hues::STANDARD`] derives for their panels, so the samples look as
/// an application on the template does, and the light series holds 3 : 1 (it took the dark one
/// before, 2.1–2.5 : 1).
#[test]
fn the_kits_themes_are_the_templates_numbers() {
    for (name, tokens) in [("DARK", DARK), ("LIGHT", LIGHT)] {
        let derived = Hues::STANDARD.derive(&Around::of(&tokens, 1.0));
        assert_eq!(hex(tokens.warning), hex(derived.warning), "{name}.warning");
        assert_eq!(
            tokens.series.map(hex),
            derived.series.map(hex),
            "{name}.series"
        );
    }
}

/// The derivation is the same every time, and a kept colour stays bit for bit.
#[test]
fn kept_colours_stay_and_the_result_is_stable() {
    let around = Around::of(&DARK, 1.0);
    let own = rgb("4f8dff");
    let hues = Hues::STANDARD.with_series(0, Hue::new(0.7, 0.1, 120.0).keep(own));
    let a = hues.derive(&around);
    assert_eq!(a, hues.derive(&around));
    assert_eq!(a.series[0], own);
}

/// The look derives the colours only when the palette gives meanings: without them the tokens
/// stay as written (an application that has not moved to the template looks the same).
#[test]
fn the_look_derives_only_with_meanings() {
    use crate::scheme::{Look, Options, Palette};
    let plain = Look::build(Palette::dark(), Options::default());
    assert_eq!(plain.colors.warning, DARK.warning);
    let mut palette = Palette::dark();
    palette.hues = Some(Hues::STANDARD);
    let derived = Look::build(palette, Options::default());
    let expected = Hues::STANDARD.derive(&Around::of(&DARK, 1.0));
    assert_eq!(derived.colors.warning, expected.warning);
    assert_eq!(derived.colors.series, expected.series);
    // A chosen accent is a neighbour: the colours are derived after it.
    let options = Options {
        accent: Some([0xff, 0x8c, 0x00]),
        ..Options::default()
    };
    let orange = Look::build(palette, options);
    assert!(oklch::delta_e(orange.colors.warning, orange.colors.accent) >= WARNING_ACCENT - 1e-4);
}

/// The table of derived colours on the sample panels: `cargo nextest run -p lumora-kit hue::tests::print --run-ignored only --no-capture`.
#[test]
#[ignore = "prints the table of derived colours"]
fn print_the_table() {
    for (panel, own, live) in PANELS {
        let around = Around {
            panel: rgb(panel),
            accent: rgb(own),
            live: rgb(live),
            danger: REC,
            series_chroma: 1.0,
        };
        for (set, hues) in [("kit", Hues::STANDARD), ("bright", BRIGHT)] {
            let (bw, bs) = hues.base(&around);
            let d = hues.derive(&around);
            let series: Vec<String> = d
                .series
                .iter()
                .zip(bs)
                .map(|(s, b)| {
                    if *s == b {
                        hex(*s)
                    } else {
                        format!("{}→{}", hex(b), hex(*s))
                    }
                })
                .collect();
            let warning = if d.warning == bw {
                hex(bw)
            } else {
                format!("{}→{}", hex(bw), hex(d.warning))
            };
            println!(
                "{panel} {set}: warning {warning} ({:.2}) | {}",
                ink::contrast(d.warning, around.panel),
                series.join(" ")
            );
        }
    }
}

/// Side of a cell of the browser sample, px.
const CELL: u32 = 16;

/// The rows of the browser sample: a panel, the meanings and the theme's chroma.
fn sample_rows() -> Vec<(&'static str, &'static str, Hues, f32)> {
    let mut rows = Vec::new();
    for (panel, ..) in PANELS {
        rows.push((panel, "kit", Hues::STANDARD, 1.0));
        rows.push((panel, "kit", Hues::STANDARD, 0.65));
        rows.push((panel, "bright", BRIGHT, 1.0));
    }
    rows
}

/// One meaning as CSS: `light-dark()` of two relative colours of the `oklch()` meaning.
fn css_of(hue: Hue, k: f32) -> String {
    format!(
        "--m: oklch({} {} {}); --k: {k}; background: light-dark(oklch(from var(--m) calc(l - {LIGHT_DROP}) calc(c * var(--k)) h), oklch(from var(--m) l calc(c * var(--k)) h))",
        hue.l, hue.c, hue.h
    )
}

/// The browser sample, written from the kit's own data: each row is a panel with
/// `contrast-color()` of it, then `warning` and the six series colours as CSS computes them.
/// The scheme of the row is the one the kit chose by `contrast-color()`; the first cell shows the
/// browser agrees.
fn sample_html() -> String {
    let mut html = String::from(
        "<!DOCTYPE html>\n<html>\n<!-- Written by `theme::hue` tests (lumora-kit): the CSS part of the meaning colours.\n     Each row: contrast-color(panel), warning, series 0-5. Do not edit; run the write test. -->\n<head>\n<meta charset=\"utf-8\">\n<style>\nbody { margin: 0; background: #000; }\n.row { display: flex; }\n.row div { width: 16px; height: 16px; }\n</style>\n</head>\n<body>\n",
    );
    for (panel, _, hues, k) in sample_rows() {
        let dark = ink::contrast_color(rgb(panel)) == Color::WHITE;
        let scheme = if dark { "dark" } else { "light" };
        html.push_str(&format!(
            "<div class=\"row\" style=\"color-scheme: {scheme}; --panel: #{panel}\">\n  <div style=\"background: contrast-color(var(--panel))\"></div>\n  <div style=\"{}\"></div>\n",
            css_of(hues.warning, 1.0)
        ));
        for hue in hues.series {
            html.push_str(&format!("  <div style=\"{}\"></div>\n", css_of(hue, k)));
        }
        html.push_str("</div>\n");
    }
    // Colour functions on their own: color-mix() and clipping out of sRGB.
    html.push_str("<div class=\"row\">\n  <div style=\"background: color-mix(in oklab, #ff0000, #0000ff 30%)\"></div>\n  <div style=\"background: color-mix(in oklab, #17181b, #ff9c43 40%)\"></div>\n  <div style=\"background: oklch(0.9 0.3 140)\"></div>\n  <div style=\"background: oklch(0.5 0.3 260)\"></div>\n</div>\n</body>\n</html>\n");
    html
}

/// What the kit computes for each cell of the sample, row by row.
fn kit_cells() -> Vec<Vec<Color>> {
    let mut rows = Vec::new();
    for (panel, _, hues, k) in sample_rows() {
        let around = Around {
            panel: rgb(panel),
            accent: Color::WHITE,
            live: Color::WHITE,
            danger: REC,
            series_chroma: k,
        };
        let (warning, series) = hues.base(&around);
        let mut row = vec![ink::contrast_color(rgb(panel)), warning];
        row.extend(series);
        rows.push(row);
    }
    rows.push(vec![
        oklch::on_screen(oklch::mix(rgb("ff0000"), rgb("0000ff"), 0.3)),
        oklch::on_screen(oklch::mix(rgb("17181b"), rgb("ff9c43"), 0.4)),
        oklch::clip(lch(0.9, 0.3, 140.0)),
        oklch::clip(lch(0.5, 0.3, 260.0)),
    ]);
    rows
}

fn sample_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("golden/browser")
}

/// The sample on disk is the one the kit writes now (it cannot drift from the kit's data), and
/// every cell of Chrome's frame of it is the colour the kit computes, to the 8-bit value.
#[test]
fn the_css_part_is_what_chrome_draws() {
    let dir = sample_dir();
    let written = std::fs::read_to_string(dir.join("hues.html")).expect("golden/browser/hues.html");
    assert_eq!(
        written.replace("\r\n", "\n"),
        sample_html(),
        "the sample is old: LUMORA_BROWSER_WRITE=1 cargo nextest run -p lumora-kit write_the_browser_sample --run-ignored only"
    );
    let frame = crate::testing::read_png(&dir.join("hues.png")).expect("golden/browser/hues.png");
    let mut bad = Vec::new();
    for (y, row) in kit_cells().iter().enumerate() {
        for (x, kit) in row.iter().enumerate() {
            let (px, py) = (x as u32 * CELL + CELL / 2, y as u32 * CELL + CELL / 2);
            let at = ((py * frame.width + px) * 4) as usize;
            let chrome = &frame.rgba[at..at + 3];
            let [r, g, b, _] = kit.into_rgba8();
            let off = chrome
                .iter()
                .zip([r, g, b])
                .map(|(c, k)| c.abs_diff(k))
                .max()
                .unwrap_or(0);
            if off > 1 {
                bad.push(format!(
                    "row {y} cell {x}: kit {}, Chrome {:02x}{:02x}{:02x}",
                    hex(*kit),
                    chrome[0],
                    chrome[1],
                    chrome[2]
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Writes the sample and, with Chrome (`CHROME=<path>` for another place), its frame.
#[test]
#[ignore = "LUMORA_BROWSER_WRITE=1 cargo nextest run -p lumora-kit write_the_browser_sample --run-ignored only"]
fn write_the_browser_sample() {
    if std::env::var_os("LUMORA_BROWSER_WRITE").is_none() {
        return;
    }
    let dir = sample_dir();
    std::fs::create_dir_all(&dir).expect("golden/browser");
    let page = dir.join("hues.html");
    std::fs::write(&page, sample_html()).expect("write the sample");
    let chrome = std::env::var_os("CHROME").map_or_else(
        || std::path::PathBuf::from(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
        std::path::PathBuf::from,
    );
    assert!(chrome.exists(), "Chrome (CHROME=<path>)");
    let rows = kit_cells().len() as u32;
    let url = format!(
        "file:///{}",
        page.canonicalize()
            .expect("the sample")
            .display()
            .to_string()
            .replace('\\', "/")
            .trim_start_matches("//?/")
    );
    let shot = dir.join("hues.png");
    let status = std::process::Command::new(chrome)
        .args([
            "--headless=new",
            "--disable-gpu",
            "--hide-scrollbars",
            "--force-device-scale-factor=1",
            "--force-color-profile=srgb",
            &format!("--window-size={},{}", 8 * CELL + 16, rows * CELL + 16),
            &format!("--screenshot={}", shot.display()),
            &url,
        ])
        .stderr(std::process::Stdio::null())
        .status()
        .expect("Chrome");
    assert!(status.success(), "Chrome: {status}");
}
