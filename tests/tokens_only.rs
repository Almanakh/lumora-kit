//! Parts take only variables, as a style sheet takes `var(--…)`: the program code of the parts
//! (`src/parts`) and of the light (`src/light`) builds no colour of its own and writes no pixel
//! measure past the table (`standard`). Colours live in the palettes, measures in `standard` and its
//! scale (`standard::scale`). Tests are not counted.
//!
//! What it catches:
//! - `colour` — a colour built by number: `Color::from_rgb…`, `Color::new(`, `Color { r: …`;
//! - `px` — a number other than 0 in a measure: `.width(`, `.height(`, `.padding(`, `.spacing(`,
//!   `Length::Fixed(`, `Size::new(`, `Padding::new(`, `radius:`;
//! - `space` — a spacing constant (`…PAD…`, `…GAP…`, `…INSET…`, `…MARGIN…`, `…SPACE…`) given as a
//!   number rather than from the scale;
//! - `built` — a number of the table taken from its constant where the part is drawn: `BUTTON.height`,
//!   `CHIP.r()`, `Radius::Mark.px()`, `scale::TEXT_SM` outside `standard::text(…)`. Such a place keeps
//!   the built-in number while the window follows the live table (feature `inspect`): ask
//!   `BUTTON.live()`, `CHIP.live_r()`, `Radius::Mark.live()`, `standard::text(…)`.
//!
//! A few measures are off the scale on purpose; they are listed in [`DEBT`] with a reason. The list
//! can only shrink: a new place fails the test, and so does a place that is gone.

// A guard that cannot read the crate has to stop.
#![allow(clippy::expect_used)]

mod source;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Places off the scale on purpose: `(file, rule, count, why)`.
const DEBT: [(&str, &str, usize, &str); 8] = [
    (
        "src/parts/key.rs",
        "px",
        2,
        "the lit dot is 5 px: a mark smaller than the smallest step of the scale",
    ),
    (
        "src/parts/meter.rs",
        "space",
        1,
        "the meter bars are 3 px apart: a mark finer than the scale",
    ),
    (
        "src/light/lamp.rs",
        "px",
        1,
        "the default size of a free lamp, 30 px; every part sets its own",
    ),
    (
        "src/light/lamp.rs",
        "space",
        1,
        "the canvas of a lamp reaches 3 px past it for the outline and the icon glow: light",
    ),
    (
        "src/parts/list_row/mod.rs",
        "built",
        1,
        "a public constant for an application's `const`; the row asks `LIST_ROW.live()`",
    ),
    (
        "src/parts/surface.rs",
        "built",
        1,
        "a public constant for an application's `const`; the skins ask the live radius",
    ),
    (
        "src/parts/top_bar.rs",
        "built",
        1,
        "a public constant for an application's `const`; the bar asks `BUTTON.live()`",
    ),
    (
        "src/parts/tray.rs",
        "built",
        1,
        "a public constant for an application's `const`; the tray asks `TRAY.live()`",
    ),
];

/// The folders whose program code is guarded.
const GUARDED: [&str; 2] = ["src/parts", "src/light"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The guarded Rust files, test files aside, with their path from the crate root.
fn files(dir: &Path, found: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).expect("crate folder").flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "tests" {
                files(&path, found);
            }
        } else if name.ends_with(".rs") && !name.starts_with("tests") {
            let text = std::fs::read_to_string(&path).expect("source");
            let relative = path
                .strip_prefix(root())
                .expect("inside the crate")
                .to_string_lossy()
                .replace('\\', "/");
            found.push((relative, text));
        }
    }
}

/// The program lines of a file: all but its tests, without line comments.
fn program(text: &str) -> Vec<&str> {
    source::program_lines(text)
        .into_iter()
        .map(|(_, line)| line.split("//").next().unwrap_or(""))
        .collect()
}

/// The number that starts `rest` (after spaces and an opening bracket), if any.
fn number_at(rest: &str) -> Option<f64> {
    let rest = rest.trim_start().trim_start_matches('(').trim_start();
    let rest = rest.strip_prefix('-').unwrap_or(rest);
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '_'))
        .unwrap_or(rest.len());
    let digits = rest[..end].trim_end_matches('.').replace('_', "");
    if digits.is_empty() {
        return None;
    }
    // `2.0.into()` reads as 2.0: the method after the number is not part of it.
    let digits = match digits.match_indices('.').nth(1) {
        Some((at, _)) => digits[..at].to_owned(),
        None => digits,
    };
    digits.parse().ok()
}

/// How many measures in `line` are a number other than 0.
fn pixels(line: &str) -> usize {
    const CALLS: [&str; 8] = [
        ".width(",
        ".height(",
        ".padding(",
        ".spacing(",
        "Length::Fixed(",
        "Size::new(",
        "Padding::new(",
        "radius:",
    ];
    let mut count = 0;
    for call in CALLS {
        for (at, _) in line.match_indices(call) {
            // `blur_radius:` is a shadow, drawn by the finish, not a measure of the part.
            if call == "radius:" && line[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_')
            {
                continue;
            }
            if number_at(&line[at + call.len()..]).is_some_and(|n| n != 0.0) {
                count += 1;
            }
        }
    }
    count
}

/// Whether `line` builds a colour by number.
fn colour(line: &str) -> bool {
    let compact: String = line.split_whitespace().collect();
    compact.contains("Color::from_rgb")
        || compact.contains("Color::new(")
        || compact.contains("Color{r:")
}

/// Whether `line` declares a spacing constant as a number.
fn space(line: &str) -> bool {
    let Some(at) = line.find("const ") else {
        return false;
    };
    let rest = &line[at + "const ".len()..];
    let Some((name, value)) = rest.split_once(':') else {
        return false;
    };
    let spacing = ["PAD", "GAP", "INSET", "MARGIN", "SPACE"]
        .iter()
        .any(|word| name.contains(word));
    let Some((kind, value)) = value.split_once('=') else {
        return false;
    };
    spacing && kind.trim() == "f32" && number_at(value).is_some()
}

/// How many numbers of the table `line` takes from a constant: a field or the radius of a kind, the
/// radius of a role, a type size not asked through `standard::text`.
fn built(line: &str) -> usize {
    let word_before = |at: usize| line[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_');
    let mut count = 0;
    for field in [
        ".height",
        ".pad_left",
        ".pad_right",
        ".margin",
        ".gap",
        ".r()",
    ] {
        for (at, _) in line.match_indices(field) {
            let after = &line[at + field.len()..];
            if after.starts_with(|c: char| c.is_alphanumeric() || c == '_') {
                continue;
            }
            let kind = line[..at]
                .rsplit(|c: char| !(c.is_ascii_uppercase() || c == '_'))
                .next()
                .unwrap_or("");
            // A constant's name (`BUTTON`), not a value called `row` and not a call's result.
            if kind.len() > 1 && !word_before(at - kind.len()) {
                count += 1;
            }
        }
    }
    for radius in ["R_MARK", "R_CONTROL", "R_TRAY"] {
        count += line
            .match_indices(radius)
            .filter(|(at, _)| !word_before(*at))
            .count();
    }
    count += line
        .match_indices("Radius::")
        .filter(|(at, _)| {
            line[at + "Radius::".len()..]
                .trim_start_matches(|c: char| c.is_alphanumeric())
                .starts_with(".px()")
        })
        .count();
    if !line.contains("const ") {
        for size in ["theme::FONT_", "theme::TEXT_", "scale::TEXT_"] {
            count += line
                .match_indices(size)
                .filter(|(at, _)| {
                    let before = line[..*at].trim_end_matches("crate::");
                    let before = before.trim_end_matches("standard::");
                    let before = before.trim_end_matches("crate::");
                    !before.ends_with("text(") || before.ends_with(".text(")
                })
                .count();
        }
    }
    count
}

/// Every place the rules find: `(file, rule) → count`.
fn found() -> BTreeMap<(String, &'static str), usize> {
    let mut sources = Vec::new();
    for dir in GUARDED {
        files(&root().join(dir), &mut sources);
    }
    let mut out = BTreeMap::new();
    for (path, text) in &sources {
        for line in program(text) {
            let mut add = |rule: &'static str, count: usize| {
                if count > 0 {
                    *out.entry((path.clone(), rule)).or_insert(0) += count;
                }
            };
            add("colour", usize::from(colour(line)));
            add("px", pixels(line));
            add("space", usize::from(space(line)));
            add("built", built(line));
        }
    }
    out
}

#[test]
fn parts_take_only_variables() {
    let found = found();
    let allowed: BTreeMap<(String, &str), usize> = DEBT
        .iter()
        .map(|(path, rule, count, _)| (((*path).to_owned(), *rule), *count))
        .collect();
    let mut wrong = Vec::new();
    for ((path, rule), count) in &found {
        match allowed.get(&(path.clone(), *rule)) {
            Some(listed) if listed == count => {}
            Some(listed) => wrong.push(format!(
                "{path} | {rule}: {count} places, the list says {listed}"
            )),
            None => wrong.push(format!(
                "{path} | {rule}: {count} new — take the colour from the look and the measure \
                 from `standard`"
            )),
        }
    }
    for ((path, rule), _) in allowed {
        if !found.contains_key(&(path.clone(), rule)) {
            wrong.push(format!("{path} | {rule}: gone — remove it from the list"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The rules see what they should, and nothing else.
#[test]
fn the_rules_read_lines_as_meant() {
    assert_eq!(pixels("container(space()).width(2).height(Fill)"), 1);
    assert_eq!(pixels(".padding(0).width(scale::SPACE_2)"), 0);
    assert_eq!(pixels("radius: 3.0.into(),"), 1);
    assert_eq!(pixels("blur_radius: 2.2,"), 0);
    assert_eq!(pixels("Size::new(0.0, track.height)"), 0);
    assert_eq!(pixels("Padding::new(-1.0)"), 1);
    assert!(colour("Color::from_rgb8(1, 2, 3)"));
    assert!(colour("Color { r: 1.0, g: 0.0, b: 0.0, a: 1.0 }"));
    assert!(!colour("Color { a: 0.5, ..base }"));
    assert!(space("const GROUP_PAD: f32 = 12.0;"));
    assert!(!space("const GROUP_PAD: f32 = scale::SPACE_3;"));
    assert!(!space("const ICON: f32 = 16.0;"));
    assert_eq!(built("let h = standard::BUTTON.height + ROW.gap;"), 2);
    assert_eq!(built("let h = standard::BUTTON.live().height;"), 0);
    assert_eq!(built("radius: CHIP.r().into(),"), 1);
    assert_eq!(built("radius: CHIP.live_r().into(),"), 0);
    assert_eq!(built("let h = bounds.height + size.height_of;"), 0);
    assert_eq!(built("let r = Radius::Mark.px() + R_TRAY;"), 2);
    assert_eq!(built("let r = Radius::Mark.live();"), 0);
    assert_eq!(built("text::label(words, scale::TEXT_SM)"), 1);
    assert_eq!(built("text(words).size(standard::text(scale::TEXT_SM))"), 0);
    assert_eq!(built("standard::text(crate::standard::scale::TEXT_SM)"), 0);
}

/// An import or a module file for the tests at the top of a file, or a module of tests in its
/// middle, does not hide the code below it; the tests themselves are not counted.
#[test]
fn code_below_test_only_code_is_guarded() {
    for top in [
        "#[cfg(test)]\nuse crate::x::Y;\n",
        "#[cfg(test)]\nmod reference;\n",
        "#[cfg(test)]\nmod tests {\n    fn t() {\n        a(\"{\");\n    }\n}\n",
        "#[test]\nfn t() {\n    a();\n}\n",
    ] {
        let kept = program(&format!("{top}fn a() {{ x.width(12.0); }}\n")).join("\n");
        assert_eq!(kept.lines().map(pixels).sum::<usize>(), 1, "{top}");
        assert!(!kept.contains("fn t()"), "{top}");
    }
}
