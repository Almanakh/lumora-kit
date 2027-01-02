//! Guards of the public crate. It depends on iced and `lumora-fx` only, and nothing in its folder
//! gives away the application it is developed in: no crates of that application (the compiler keeps
//! its code out, this guard its names), no internal notes, task numbers or people of its project, no
//! text in other languages than English, and no words of the application's own field: the kit is a general library.

// A guard that cannot read the crate has to stop, in its helpers as much as in its tests.
#![allow(clippy::expect_used)]

mod source;

use std::path::{Path, PathBuf};

/// What the crate may depend on.
/// `iced_test` is optional: it finds parts in a window without a window, for tests of applications.
/// `taffy` is optional too: the rules of flex and grid, which draw nothing.
const ALLOWED: [&str; 4] = ["iced", "lumora-fx", "iced_test", "taffy"];

/// Internal names that must not appear anywhere in the folder: whole words, in any case. The last
/// two are people of the project: a comment gives the reason, not who asked for it.
const INTERNAL: [&str; 4] = [
    concat!("element", "studio"),
    concat!("ad", "r"),
    concat!("auth", "or"),
    concat!("design", "er"),
];

/// Dependency names of every `…dependencies]` section of the manifest, `dev-dependencies` aside.
fn dependencies(manifest: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut inside = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line.ends_with("dependencies]") && !line.contains("dev-dependencies");
            continue;
        }
        if !inside || line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((name, _)) = line.split_once('=') {
            names.push(name.trim().split('.').next().unwrap_or("").to_owned());
        }
    }
    names
}

/// The name of a crate of the application (the `es` prefix, then `-` or `_`) or an internal name
/// found in the line.
fn leak(line: &str) -> Option<&str> {
    line.split(|c: char| !c.is_ascii_alphanumeric())
        .find(|word| INTERNAL.iter().any(|name| word.eq_ignore_ascii_case(name)))
        .or_else(|| crate_name(line))
}

/// A number of a task or a pull request: after the word "task" or a to-do marker; `#` and four
/// digits (a colour of the web has three or six); a year-sized number with a letter of a part, as
/// tasks are cut. The planted examples are glued from halves, so this file does not trip its guard.
fn task_number(line: &str) -> Option<String> {
    let digits = |text: &str| text.chars().take_while(char::is_ascii_digit).count();
    let lower = line.to_ascii_lowercase();
    for marker in [concat!("ta", "sk"), concat!("to", "do(")] {
        for (at, _) in lower.match_indices(marker) {
            let rest = lower[at + marker.len()..].trim_start_matches([' ', '#', '-', ':']);
            if digits(rest) >= 3 {
                return Some("task number".to_owned());
            }
        }
    }
    let words = |keep: fn(char) -> bool| lower.split(move |c: char| !keep(c));
    let hash = words(|c| c.is_ascii_alphanumeric() || c == '#')
        .filter_map(|word| word.strip_prefix('#'))
        .find(|word| word.len() == 4 && digits(word) == 4 && !word.starts_with('0'));
    let part = words(|c| c.is_ascii_alphanumeric() || c == '_').find(|word| {
        word.len() == 5
            && word.starts_with(['1', '2'])
            && digits(word) == 4
            && !word.ends_with(['p', 'k', 's', '_'])
    });
    hash.or(part).map(|word| format!("task number `{word}`"))
}

/// The name of a crate of the application (the `es` prefix, then `-` or `_`) found in the line.
fn crate_name(line: &str) -> Option<&str> {
    let bytes = line.as_bytes();
    let part_of_name = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-';
    for at in 0..bytes.len().saturating_sub(3) {
        if bytes[at..].starts_with(b"es")
            && matches!(bytes[at + 2], b'-' | b'_')
            && bytes[at + 3].is_ascii_lowercase()
            && (at == 0 || !part_of_name(bytes[at - 1]))
        {
            let end = (at + 3..bytes.len())
                .find(|&next| !part_of_name(bytes[next]))
                .unwrap_or(bytes.len());
            return Some(&line[at..end]);
        }
    }
    None
}

fn is_cyrillic(c: char) -> bool {
    matches!(c, '\u{0400}'..='\u{052F}')
}

/// Every text file of the crate folder, build output aside, and the licences of the fonts: their words
/// are not ours to choose.
fn text_files(dir: &Path, found: &mut Vec<(PathBuf, String)>) {
    for entry in std::fs::read_dir(dir).expect("crate folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            if !matches!(entry.file_name().to_str(), Some("target" | ".git")) {
                text_files(&path, found);
            }
        } else if path.to_string_lossy().ends_with("-LICENSE.txt") {
            continue;
        } else if let Ok(text) = std::fs::read_to_string(&path) {
            // Binary files (the screenshot) are not valid UTF-8 and are skipped.
            found.push((path, text));
        }
    }
}

/// Every file and folder inside the crate folder by its path from it, build output aside: the
/// pictures too, which [`text_files`] does not read.
fn names(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("crate folder").flatten() {
        if matches!(entry.file_name().to_str(), Some("target" | ".git")) {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            names(&path, found);
        }
        found.push(path);
    }
}

/// `file:line: what` for every line, file name and folder name of the crate that `check` objects to.
fn offences(check: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let mut files = Vec::new();
    text_files(Path::new(env!("CARGO_MANIFEST_DIR")), &mut files);
    assert!(files.len() >= 10, "the guard did not find the crate files");
    let mut found = Vec::new();
    let mut paths = Vec::new();
    names(Path::new(env!("CARGO_MANIFEST_DIR")), &mut paths);
    for path in &paths {
        if let Some(what) = check(&path.file_name().unwrap_or_default().to_string_lossy()) {
            found.push(format!("{}: name: {what}", path.display()));
        }
    }
    for (path, text) in &files {
        for (number, line) in text.lines().enumerate() {
            if let Some(what) = check(line) {
                found.push(format!("{}:{}: {what}", path.display(), number + 1));
            }
        }
    }
    found
}

#[test]
fn depends_only_on_iced_and_lumora_fx() {
    let manifest = include_str!("../Cargo.toml");
    let names = dependencies(manifest);
    assert!(names.contains(&"iced".to_owned()), "{names:?}");
    let strays: Vec<&String> = names
        .iter()
        .filter(|name| !ALLOWED.contains(&name.as_str()))
        .collect();
    assert!(
        strays.is_empty(),
        "only iced, lumora-fx, iced_test and taffy are allowed, but Cargo.toml also has {strays:?}"
    );
}

#[test]
fn the_folder_does_not_name_the_application() {
    let found = offences(|line| crate_name(line).map(str::to_owned));
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn the_folder_has_no_internal_notes() {
    let found = offences(|line| leak(line).map(str::to_owned));
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn the_folder_has_no_task_numbers() {
    let found = offences(task_number);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn the_folder_has_no_cyrillic() {
    let found = offences(|line| {
        line.chars()
            .any(is_cyrillic)
            .then(|| "Cyrillic text".to_owned())
    });
    assert!(found.is_empty(), "{found:#?}");
}

/// Places that exist only where the crate is developed: a reader of the crate has none of them. Glued
/// from halves, as the names above.
const PLACES: [&str; 5] = [
    concat!("docs/", "design"),
    concat!("too", "ls/"),
    concat!("ven", "dor/"),
    concat!(".p", "s1"),
    concat!(":/", "Dev/"),
];

/// A place of the application's repository or of the machine it is developed on.
fn place(line: &str) -> Option<&str> {
    let line = line.replace('\\', "/");
    PLACES.into_iter().find(|place| line.contains(place))
}

#[test]
fn the_folder_names_no_place_outside_it() {
    let found = offences(|line| place(line).map(str::to_owned));
    assert!(found.is_empty(), "{found:#?}");
}

/// Words of the application's field that the general kit does not use: it is a library for any
/// application, and what that field needs is the application's own variables and parts. Glued from
/// halves, so this file does not trip its own guard. Two words stay out because the kit's own
/// samples and its dependency still carry them as text and identifiers: `beat` in a readout sample
/// and `STEEL` in `lumora-fx`.
const FIELD: [&str; 25] = [
    concat!("mu", "te"),
    concat!("so", "lo"),
    concat!("play", "head"),
    concat!("pia", "no"),
    concat!("velo", "city"),
    concat!("ton", "ic"),
    concat!("oct", "ave"),
    concat!("trans", "port"),
    concat!("so", "ng"),
    concat!("da", "w"),
    concat!("mix", "er"),
    concat!("cho", "rd"),
    concat!("melo", "dy"),
    concat!("voc", "al"),
    concat!("tem", "po"),
    concat!("bp", "m"),
    concat!("mi", "di"),
    concat!("sound", "ing"),
    concat!("mu", "sic"),
    concat!("mu", "sical"),
    concat!("time", "line"),
    concat!("la", "ne"),
    concat!("play", "list"),
    concat!("pat", "tern"),
    concat!("el", "der"),
];

/// Names in code that belong to the field only as names: `note` and `clip` are plain words in text (a note
/// to the reader, a view that clips), but an item named with one of them and an underscore is
/// about that field.
const FIELD_NAMES: [&str; 2] = [concat!("note", "_"), concat!("clip", "_")];

/// Names that begin so and are words of CSS: `clip-path` cuts a picture by a shape.
const CSS_NAMES: [&str; 1] = ["clip_path"];

/// The first word of the field in the line: a whole word of [`FIELD`] in any case (with a plural
/// `s`), or a code name of [`FIELD_NAMES`].
fn field_word(line: &str) -> Option<String> {
    let lower = line.to_lowercase();
    let words = lower.split(|c: char| !c.is_ascii_alphanumeric());
    for word in words {
        let single = word.strip_suffix('s').unwrap_or(word);
        if FIELD.contains(&word) || FIELD.contains(&single) {
            return Some(word.to_owned());
        }
    }
    let names = line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
    for name in names {
        if FIELD_NAMES.iter().any(|start| name.starts_with(start)) && !CSS_NAMES.contains(&name) {
            return Some(name.to_owned());
        }
    }
    None
}

#[test]
fn the_folder_has_no_words_of_the_field() {
    let found = offences(|line| field_word(line).map(|word| format!("word of the field `{word}`")));
    assert!(found.is_empty(), "{found:#?}");
}

/// Names of public functions are `snake_case`: a function named like a constant needs an allow
/// of `non_snake_case`, and the kit has none.
#[test]
fn the_kit_names_follow_rust() {
    let found: Vec<String> = program_lines()
        .into_iter()
        .filter(|line| line.contains(concat!("non_snake", "_case")))
        .collect();
    assert!(found.is_empty(), "{found:#?}");
}

/// The program lines of the kit under `src` — no tests, no sample catalog — without comments.
fn program_lines() -> Vec<String> {
    fn walk(dir: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("crate folder").flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                if name != "tests" && name != "testing" {
                    walk(&path, out);
                }
            } else if name.ends_with(".rs") && !name.starts_with("tests") {
                let text = std::fs::read_to_string(&path).expect("source");
                for (number, line) in source::program_lines(&text) {
                    let code = line.split("//").next().unwrap_or("");
                    out.push(format!("{name}:{number}: {code}"));
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut out);
    out
}

/// The kit has no words of the interface: no `label()` that hands out a word for the window, and
/// no text literal drawn by a part. What a part says (a caption, a state's name) comes from the
/// application as an argument. The one literal wording the kit keeps is the description of a
/// state for screen readers (`meaning`).
#[test]
fn the_kit_has_no_interface_words() {
    let found: Vec<String> = program_lines()
        .into_iter()
        .filter(|line| {
            let drawn = line.contains("text(\"") && !line.contains("text(\"\")");
            drawn || line.contains("pub fn label(self)")
        })
        .collect();
    assert!(found.is_empty(), "{found:#?}");
    // The guard sees what it is meant to see.
    assert!(
        program_lines().len() > 1000,
        "the guard did not find the kit"
    );
}

/// One table of curves: a part's motion goes along `scale::EASE_*` through `motion::progress`, not
/// along an easing of the animation library (it has its own `ease-out`, which is not the table's).
#[test]
fn motion_has_one_table_of_curves() {
    let found: Vec<String> = program_lines()
        .into_iter()
        .filter(|line| line.contains("animation::Easing") || line.contains("Easing::"))
        .collect();
    assert!(found.is_empty(), "{found:#?}");
}

/// The guards see what they are meant to see.
#[test]
fn the_guards_see_planted_offences() {
    let planted = "[package]\nname = \"x\"\n[dependencies]\niced.workspace = true\nsome-model.workspace = true\n[target.'cfg(windows)'.dependencies]\nrfd = \"1\"\n[dev-dependencies]\npng = \"1\"\n";
    assert_eq!(dependencies(planted), ["iced", "some-model", "rfd"]);

    let dependency = concat!("es", "-model.workspace = true");
    assert_eq!(leak(dependency), Some(concat!("es", "-model")));
    let path = concat!("use es", "_ui::kit;");
    assert_eq!(leak(path), Some(concat!("es", "_ui")));
    assert!(leak(concat!("see Element", "Studio")).is_some());
    for name in [
        concat!("golden/", "ad", "r-094"),
        concat!("(the auth", "or: too low)"),
        concat!("the least a Design", "er takes"),
    ] {
        assert!(leak(name).is_some(), "{name}");
    }
    assert_eq!(leak("a quadrant, authors = [], the design of a part"), None);

    for number in [
        concat!("reads as one (18", "54d)"),
        concat!("as a key does (#", "2090)"),
        concat!("(live table, ta", "sk 1719)"),
        concat!("TO", "DO(1719): later"),
    ] {
        assert!(task_number(number).is_some(), "{number}");
    }
    for plain in [
        "#000, #0006, #ffffff1a",
        "1920 x 1080p at 1600.0",
        "0x1e2f3a4b",
    ] {
        assert_eq!(task_number(plain), None, "{plain}");
    }
    assert!(place(concat!("made by `too", "ls/tokens`")).is_some());
    assert!(place(concat!("C:\\", "Dev\\x")).is_some());
    assert_eq!(place("docs.rs/lumora-kit, examples/gallery.rs"), None);
    assert_eq!(leak("shades-of grey, images_cache, es-ES"), None);

    assert_eq!(
        field_word(concat!("the play", "head moves")).as_deref(),
        Some(concat!("play", "head"))
    );
    assert_eq!(
        field_word(concat!("Mu", "tes and so", "los")).as_deref(),
        Some(concat!("mu", "tes"))
    );
    assert_eq!(
        field_word(concat!("fn note", "_skin()")).as_deref(),
        Some(concat!("note", "_skin"))
    );
    assert_eq!(
        field_word(concat!("fn clip", "_path_of()")).as_deref(),
        Some(concat!("clip", "_path_of"))
    );
    assert_eq!(field_word("clip_path(photo, Shape::circle())"), None);
    assert_eq!(
        field_word("a note to the reader; the viewport clips it"),
        None
    );
    assert_eq!(
        field_word("a muted label, the transportation of words"),
        None
    );

    assert!("\u{043f}".chars().any(is_cyrillic));
    assert!(!"glow — 2σ".chars().any(is_cyrillic));
}
