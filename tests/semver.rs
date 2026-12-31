//! What keeps the crate's API open to growth: a type with public fields cannot be built field by
//! field from outside and an enum cannot be matched without `_`, so what is added later does not
//! break an application. What stays closed is listed with its reason. A table starts from a default.

// A guard that cannot read the crate has to stop.
#![allow(clippy::expect_used)]

use std::path::Path;

use lumora_kit::fonts::Fonts;
use lumora_kit::scheme::{AppColors, Options, Palette, Shape};
use lumora_kit::theme::palette::{Materials, Tokens};

/// What stays closed, and why.
const CLOSED: [(&str, &[&str]); 4] = [
    (
        "Written as `Words { first, ..Words::ENGLISH }`: a new field has a value there already.",
        &["date.rs:Words", "parts/color_picker.rs:Words"],
    ),
    (
        "Whole as it is: the sides, the ends, the two orders, a point, a colour,
         the days of a week.",
        &[
            "canvas/sheets.rs:Sheet",
            "date.rs:Weekday",
            "icon.rs:Segment",
            "layer.rs:Align",
            "layer.rs:Side",
            "oklch.rs:Lab",
            "parts/frame.rs:At",
            "oklch.rs:Lch",
            "parts/chevron.rs:Edge",
            "parts/chevron.rs:Way",
            "parts/divider.rs:Weight",
            "parts/float.rs:Corner",
            "parts/scrollbar.rs:Axis",
            "parts/surface.rs:Inset",
            "parts/table.rs:Align",
            "parts/table.rs:Order",
            "slide.rs:Origin",
            "style.rs:Tint",
            "icon.rs:Polyline",
        ],
    ),
    (
        "Not seen outside: the module is private.",
        &["edge.rs:Band", "edge.rs:TopEdge"],
    ),
    (
        "Who asks has to answer every one, so a new one is meant to stop the build.",
        &["hand.rs:End", "parts/sash.rs:Event"],
    ),
];

/// The types of `src` that a new field or variant would break an application by, as `file:Type`:
/// a `pub struct` with a public field and a `pub enum`, without `#[non_exhaustive]`. Only the types
/// at the start of a line are looked at, as rustfmt puts those of a file; `testing` is for tests and promises nothing.
fn closed_types(dir: &Path, root: &Path, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).expect("source folder") {
        let path = entry.expect("source entry").path();
        let name = path
            .strip_prefix(root)
            .expect("inside the crate")
            .to_string_lossy()
            .replace('\\', "/");
        if path.is_dir() {
            if !matches!(name.as_str(), "testing" | "tests") {
                closed_types(&path, root, found);
            }
        } else if name.ends_with(".rs") {
            let text = std::fs::read_to_string(&path).expect("source file");
            found.extend(closed_in(&text).map(|kind| format!("{name}:{kind}")));
        }
    }
}

/// The names of the same types in one file.
fn closed_in(text: &str) -> impl Iterator<Item = &str> {
    let lines: Vec<&str> = text.lines().collect();
    (0..lines.len()).filter_map(move |at| {
        let line = lines[at];
        let (rest, of_struct) = match line.strip_prefix("pub struct ") {
            Some(rest) => (rest, true),
            None => (line.strip_prefix("pub enum ")?, false),
        };
        let name = rest
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .next()?;
        let open = lines[..at]
            .iter()
            .rev()
            .take_while(|line| line.starts_with("#[") || line.starts_with("//"))
            .any(|line| *line == "#[non_exhaustive]");
        let fields = if line.ends_with('{') {
            lines[at..]
                .iter()
                .take_while(|line| **line != "}")
                .any(|line| line.starts_with("    pub "))
        } else {
            line.contains("(pub ") || line.contains(", pub ")
        };
        (!open && (fields || !of_struct)).then_some(name)
    })
}

/// Every type can grow, or is on the list with a reason; and the list has nothing out of date.
#[test]
fn every_open_type_can_grow() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    closed_types(&root, &root, &mut found);
    let listed: Vec<&str> = CLOSED
        .iter()
        .flat_map(|(_, types)| *types)
        .copied()
        .collect();
    let new: Vec<&String> = found
        .iter()
        .filter(|name| !listed.contains(&name.as_str()))
        .collect();
    assert!(
        new.is_empty(),
        "a field or a variant added to these breaks every application: `#[non_exhaustive]` and a \
         constructor, or a line in `CLOSED` with the reason: {new:?}"
    );
    let gone: Vec<&&str> = listed
        .iter()
        .filter(|name| !found.iter().any(|have| have == *name))
        .collect();
    assert!(gone.is_empty(), "take these out of `CLOSED`: {gone:?}");
}

/// The scan sees what it is for.
#[test]
fn the_scan_tells_closed_types_from_open_ones() {
    let text = "pub struct A {\n    pub x: f32,\n}\n\npub struct B {\n    x: f32,\n}\n\n\
                #[non_exhaustive]\npub struct C {\n    pub x: f32,\n}\n\n#[derive(Debug)]\n\
                pub enum D {\n    One,\n}\n\npub struct E(pub f32);\npub struct F(f32);\n\
                pub(crate) struct G {\n    pub x: f32,\n}\n";
    assert_eq!(closed_in(text).collect::<Vec<_>>(), ["A", "D", "E"]);
}

/// Every table starts from a default, which is its sample: dark, the standard radii, iced's font.
#[test]
fn every_table_has_a_default() {
    assert_eq!(Tokens::default(), Tokens::dark());
    assert_eq!(Materials::default(), Materials::DARK);
    assert_eq!(Palette::default(), Palette::dark());
    assert_eq!(Shape::default(), Shape::STANDARD);
    assert_eq!(Fonts::default(), Fonts::ICED);
    assert_eq!(AppColors::default(), AppColors::EMPTY);
    let _ = Options::default();
}

/// An application sets the fields of a default: the way a table is filled from outside.
#[test]
fn a_table_is_filled_field_by_field() {
    let mut tokens = Tokens::default();
    tokens.panel = Tokens::light().panel;
    assert_ne!(tokens, Tokens::dark());
    assert_eq!(tokens.text, Tokens::dark().text);
}

/// `Pseudo` is built with `Pseudo::new` and read with its methods: a pseudo-class added later
/// (`:focus-visible`, `:invalid`) is one more private field, not a break.
#[test]
fn pseudo_has_no_public_fields() {
    use lumora_kit::state::{Pseudo, Status};
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/state.rs"))
        .expect("source file");
    let body = text
        .split("pub struct Pseudo {")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .expect("`Pseudo` is in src/state.rs");
    assert!(
        !body
            .lines()
            .any(|line| line.trim_start().starts_with("pub ")),
        "`Pseudo` has a public field"
    );
    let pose = Pseudo::new(Status::Hover, true);
    assert_eq!((pose.status(), pose.checked()), (Status::Hover, true));
}
