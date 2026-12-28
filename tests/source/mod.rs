//! What the guards read of a source file: its program code, without the tests.

/// The lines of `text` that are the program's, with their numbers from 1. Left out: the modules and
/// the functions of tests (`#[cfg(test)]` and then `mod … {` or `fn …`, `#[test] fn …`), each to the
/// bracket alone at its own indent, as rustfmt puts it. A declaration (`#[cfg(test)] mod x;`) or an
/// import for the tests hides nothing below it.
pub fn program_lines(text: &str) -> Vec<(usize, &str)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut kept = Vec::new();
    // The closing line of the test item being left out.
    let mut until: Option<String> = None;
    for (at, line) in lines.iter().enumerate() {
        if let Some(end) = &until {
            if line.trim_end() == end {
                until = None;
            }
            continue;
        }
        let trimmed = line.trim_start();
        let test = trimmed.starts_with("#[cfg(test)]")
            || trimmed.starts_with("#[cfg(all(test,")
            || trimmed.starts_with("#[test]");
        // The item under the attribute, past the other attributes of one line.
        let item = lines[at + 1..]
            .iter()
            .map(|line| line.trim())
            .find(|line| !line.starts_with("#["))
            .filter(|item| {
                let words: Vec<&str> = item.split_whitespace().collect();
                test && (words.contains(&"fn") || words.contains(&"mod") && !item.ends_with(';'))
            });
        if let Some(item) = item {
            let indent = &line[..line.len() - trimmed.len()];
            until = Some(if item.ends_with('}') {
                format!("{indent}{item}")
            } else {
                format!("{indent}}}")
            });
            continue;
        }
        kept.push((at + 1, *line));
    }
    kept
}
