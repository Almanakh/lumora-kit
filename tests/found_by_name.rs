//! A stranger looks for a part by the word they know from the web or from iced. The search of the docs
//! finds a part by its `#[doc(alias)]`, so each of these words leads to one.

// A guard that cannot read the crate has to stop.
#![allow(clippy::expect_used)]

use std::path::Path;

/// The words, as they are typed.
const WORDS: [&str; 18] = [
    "badge",
    "button",
    "checkbox",
    "chip",
    "dropdown",
    "input",
    "modal",
    "popover",
    "progress",
    "radio",
    "range",
    "separator",
    "slider",
    "switch",
    "tabs",
    "textarea",
    "toggle",
    "tooltip",
];

fn read(dir: &Path, all: &mut String) {
    for entry in std::fs::read_dir(dir).expect("source folder") {
        let path = entry.expect("source entry").path();
        if path.is_dir() {
            read(&path, all);
        } else if path.extension().is_some_and(|end| end == "rs") {
            all.push_str(&std::fs::read_to_string(&path).expect("source file"));
        }
    }
}

/// Every word is the name of a function of the kit or an alias of one.
#[test]
fn a_part_is_found_by_its_usual_name() {
    let mut source = String::new();
    read(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut source,
    );
    let aliases: String = source
        .lines()
        .filter(|line| line.trim_start().starts_with("#[doc(alias"))
        .collect();
    let lost: Vec<&str> = WORDS
        .into_iter()
        .filter(|word| {
            !aliases.contains(&format!("\"{word}\""))
                && !source.contains(&format!("\npub fn {word}<"))
        })
        .collect();
    assert!(lost.is_empty(), "no part is found by {lost:?}");
}
