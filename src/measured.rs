//! What Chromium gives for the rules of `tests/css/effects.list`, for the tests that say the same rules in
//! the words of the kit. The numbers are written by `tests/css/effects.cjs`.

use iced::Color;

const MEASURED: &str = include_str!("../tests/css/effects.txt");

/// Every rule of a kind with what was measured for it, in the order of the list.
fn of(kind: &str) -> Vec<(&'static str, &'static str)> {
    let mut lines = MEASURED.lines();
    let mut out = Vec::new();
    while let Some(line) = lines.next() {
        if let Some((own, rule)) = line.split_once("  ")
            && own == kind
        {
            out.push((rule, lines.next().expect("the numbers of a rule").trim()));
        }
    }
    out
}

/// Asks `same` about every rule of `kind` with the words of the kit for it; a rule without them, or words
/// without a rule, is a mistake of the list.
pub(crate) fn compare<T>(
    kind: &str,
    ours: &[(&str, T)],
    same: impl Fn(&T, &str) -> Result<(), String>,
) {
    let measured = of(kind);
    let rules: Vec<_> = measured.iter().map(|(rule, _)| *rule).collect();
    let words: Vec<_> = ours.iter().map(|(rule, _)| *rule).collect();
    assert_eq!(words, rules, "the rules of the test and of the list");
    let wrong: Vec<_> = (ours.iter().zip(measured))
        .filter_map(|((rule, ours), (_, numbers))| {
            same(ours, numbers)
                .err()
                .map(|how| format!("{rule}: {how}"))
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "not as in a browser:\n{}",
        wrong.join("\n")
    );
}

/// The colours of a line of measured points.
pub(crate) fn colors(numbers: &str) -> Vec<[u8; 3]> {
    let digit = |at: usize| u8::from_str_radix(&numbers[at..at + 2], 16).expect("hex");
    (0..numbers.len())
        .step_by(6)
        .map(|at| [digit(at), digit(at + 2), digit(at + 4)])
        .collect()
}

/// `color` over white, as it is on the measured page.
pub(crate) fn over_white(color: Color) -> [u8; 3] {
    let over = |channel: f32| 255.0 * (channel * color.a + 1.0 - color.a);
    [color.r, color.g, color.b].map(|channel| over(channel).round() as u8)
}

/// The farthest a channel of `ours` is from the measured one, and how many of the points are further than
/// `near` from theirs.
pub(crate) fn apart(ours: &[[u8; 3]], theirs: &[[u8; 3]], near: u8) -> (u8, usize) {
    assert_eq!(ours.len(), theirs.len(), "the count of points");
    let far = |(ours, theirs): (&[u8; 3], &[u8; 3])| {
        let one = |at: usize| ours[at].abs_diff(theirs[at]);
        one(0).max(one(1)).max(one(2))
    };
    let all: Vec<u8> = ours.iter().zip(theirs).map(far).collect();
    let most = all.iter().copied().max().unwrap_or(0);
    (most, all.iter().filter(|far| **far > near).count())
}
