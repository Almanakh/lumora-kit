//! Words broken at the end of a line (`hyphens`). A soft hyphen, U+00AD, says where a word may be broken;
//! the engine of the text breaks there and draws nothing, so the hyphen of a broken word is put in here.

use std::borrow::Cow;

use iced::advanced::graphics::text::Paragraph;
use iced::advanced::text::Span;

/// Where a word may be broken.
pub(super) const SOFT: char = '\u{AD}';
/// A place where it is broken.
const BROKEN: &str = "-\u{AD}";

/// A word shorter than this is not broken, and so many letters stay on each side of a break.
const SHORTEST: usize = 5;
const LEFT: usize = 2;

/// In a room of less than so many hyphens no word is broken by its places.
const NARROW: f32 = 4.0;

/// Whether anything in `spans` may be broken.
pub(super) fn any(spans: &[Span<'_>]) -> bool {
    spans.iter().any(|span| span.text.contains(SOFT))
}

/// `text` with a soft hyphen at every place that `split` gives for a word of it, in bytes of the word.
pub(super) fn softened<'a>(
    text: Cow<'a, str>,
    split: &mut impl FnMut(&str) -> Vec<usize>,
) -> Cow<'a, str> {
    let mut places = Vec::new();
    let mut start = 0;
    for word in text.split(|sign: char| !(sign.is_alphabetic() || sign == SOFT)) {
        // One whose places the text itself has keeps them (`hyphens: auto` does so too).
        if word.chars().count() >= SHORTEST && !word.contains(SOFT) {
            let fits = |at: &usize| {
                let halves = word.split_at_checked(*at);
                halves.is_some_and(|(a, b)| {
                    a.chars().nth(LEFT - 1).is_some() && b.chars().nth(LEFT - 1).is_some()
                })
            };
            let mut of_word = split(word);
            of_word.retain(fits);
            of_word.sort_unstable();
            of_word.dedup();
            places.extend(of_word.into_iter().map(|at| start + at));
        }
        start += word.len();
        start += text[start..].chars().next().map_or(0, char::len_utf8);
    }
    if places.is_empty() {
        return text;
    }
    let mut out = String::with_capacity(text.len() + places.len() * SOFT.len_utf8());
    let mut from = 0;
    for at in places {
        out.push_str(&text[from..at]);
        out.push(SOFT);
        from = at;
    }
    out.push_str(&text[from..]);
    out.into()
}

/// `text` as it was written: without the places where it may be broken and the hyphens put in.
pub(super) fn plain(text: &str) -> Cow<'_, str> {
    if text.contains(SOFT) {
        text.replace(BROKEN, "").replace(SOFT, "").into()
    } else {
        text.into()
    }
}

/// The part of `text` from `start` to `end`, as it was written.
pub(super) fn taken(text: &str, start: usize, end: usize) -> Cow<'_, str> {
    // An end between a hyphen and its place is an end before the hyphen.
    let inside = text.get(..end).is_some_and(|text| text.ends_with('-'))
        && text.get(end..).is_some_and(|text| text.starts_with(SOFT));
    let end = if inside { end - 1 } else { end };
    plain(text.get(start..end.max(start)).unwrap_or_default())
}

/// Where `text` ends before `end` if nothing of a break and no room is left at its end.
pub(super) fn before(text: &str, end: usize) -> usize {
    let text = &text[..end];
    let whole = (text.strip_suffix(BROKEN).or(text.strip_suffix(SOFT))).unwrap_or(text);
    whole.trim_end().len()
}

/// Whether the sign at `at` in `text` is inside a word only for a break of it.
pub(super) fn inside_a_word(text: &str, at: usize) -> bool {
    text[at..].starts_with(SOFT) || text[at..].starts_with(BROKEN)
}

/// The place in `new` that `at` is in `old`: the same text with breaks in other places.
pub(super) fn moved(old: &str, new: &str, at: usize) -> usize {
    let written = |text: &str, place: usize, sign: char| {
        let own = !inside_a_word(text, place);
        if own { sign.len_utf8() } else { 0 }
    };
    let before: usize = (old.char_indices().take_while(|(place, _)| *place < at))
        .map(|(place, sign)| written(old, place, sign))
        .sum();
    let mut passed = 0;
    for (place, sign) in new.char_indices() {
        if passed >= before {
            return place;
        }
        passed += written(new, place, sign);
    }
    new.len()
}

/// `spans` with a hyphen at the end of every line that ends inside a word, `room` points wide. `lay` lays
/// them out aligned at the left, `hyphen` is how wide the hyphen of a span is.
pub(super) fn put_in<'s>(
    spans: &'s [Span<'_>],
    room: f32,
    lay: impl Fn(&[Span<'_>]) -> Paragraph,
    hyphen: impl Fn(&Span<'_>) -> f32,
) -> Vec<Span<'s>> {
    let narrow = spans.iter().any(|span| hyphen(span) * NARROW > room);
    let mut spans: Vec<Span<'s>> = (spans.iter())
        .map(|span| {
            let text = span.text.as_ref();
            Span {
                text: if narrow {
                    plain(text)
                } else if text.contains(BROKEN) {
                    // A hyphen is a place to break at without a soft one after it.
                    text.replace(BROKEN, "-").into()
                } else {
                    text.into()
                },
                ..span.clone()
            }
        })
        .collect();
    // Every turn but the last takes one place away.
    loop {
        let laid = lay(&spans);
        let ends = ends(&laid);
        let full: String = spans.iter().map(|span| span.text.as_ref()).collect();
        // A hyphen that the line had no room for after all stands inside the next one.
        let astray = (full.match_indices(BROKEN).map(|(at, _)| at))
            .find(|at| !ends.iter().any(|(end, _)| at + BROKEN.len() == *end));
        if let Some(at) = astray {
            change(&mut spans, at, BROKEN.len(), "");
            continue;
        }
        let mut fit = Vec::new();
        let mut crowded = None;
        for (end, width) in ends {
            let Some(at) = end.checked_sub(SOFT.len_utf8()) else {
                continue;
            };
            if !full[..end].ends_with(SOFT) || full[..end].ends_with(BROKEN) {
                continue;
            }
            let of = owner(&spans, at).map_or(0.0, |(span, _)| hyphen(&spans[span]));
            if width + of <= room {
                fit.push(at);
            } else {
                // The lines after this one will be others.
                crowded = Some(at);
                break;
            }
        }
        if let Some(at) = crowded {
            change(&mut spans, at, SOFT.len_utf8(), "");
        }
        let done = crowded.is_none() && fit.is_empty();
        // From the last one: the places before it stay where they are.
        for at in fit.into_iter().rev() {
            change(&mut spans, at, 0, "-");
        }
        if done {
            return spans;
        }
    }
}

/// Where the lines of `laid` that go on in the next one end in the whole text, and how wide they are.
fn ends(laid: &Paragraph) -> Vec<(usize, f32)> {
    let buffer = laid.buffer();
    let mut before = Vec::with_capacity(buffer.lines.len());
    let mut sum = 0;
    for line in &buffer.lines {
        before.push(sum);
        sum += line.text().len() + line.ending().as_str().len();
    }
    let runs: Vec<_> = buffer.layout_runs().collect();
    (runs.windows(2))
        .filter(|pair| pair[0].line_i == pair[1].line_i)
        .filter_map(|pair| {
            // The next line begins where this one ends, whatever its last sign has for a glyph.
            let next = pair[1].glyphs.iter().map(|glyph| glyph.start).min()?;
            Some((before[pair[0].line_i] + next, pair[0].line_w))
        })
        .collect()
}

/// The span that the byte `at` of the whole text is in, and where in it.
fn owner(spans: &[Span<'_>], at: usize) -> Option<(usize, usize)> {
    let mut left = at;
    for (n, span) in spans.iter().enumerate() {
        if left < span.text.len() {
            return Some((n, left));
        }
        left -= span.text.len();
    }
    None
}

/// Puts `new` in place of `len` bytes of the whole text from `at` on.
fn change(spans: &mut [Span<'_>], at: usize, len: usize, new: &str) {
    if let Some((span, at)) = owner(spans, at) {
        let text = spans[span].text.to_mut();
        let end = (at + len).min(text.len());
        text.replace_range(at..end, new);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::Size;
    use iced::advanced::text::{Alignment, Paragraph as _, Text};

    const SIZE: f32 = 14.0;
    const TEXT: &str = "Everything considered, hyphenation is particularly important wherever \
                        newspapers, dictionaries and instruction manuals have narrow columns.";

    /// Breaks after every second letter, whatever the language: more places than any rules give.
    fn every_second(word: &str) -> Vec<usize> {
        word.char_indices()
            .map(|(at, _)| at)
            .skip(2)
            .step_by(2)
            .collect()
    }

    fn lay(spans: &[Span<'_>], room: f32) -> Paragraph {
        Paragraph::with_spans(Text {
            content: spans,
            bounds: Size::new(room, f32::INFINITY),
            size: SIZE.into(),
            line_height: iced::Pixels(20.0).into(),
            font: crate::testing::FONT,
            align_x: Alignment::Default,
            align_y: iced::alignment::Vertical::Top,
            shaping: iced::widget::text::Shaping::Advanced,
            wrapping: iced::widget::text::Wrapping::WordOrGlyph,
        })
    }

    fn broken<'s>(spans: &'s [Span<'_>], room: f32) -> Vec<Span<'s>> {
        let hyphen = |_: &Span<'_>| crate::measure::laid_out("-", crate::testing::FONT, SIZE);
        put_in(spans, room, |spans| lay(spans, room), hyphen)
    }

    fn whole(spans: &[Span<'_>]) -> String {
        spans.iter().map(|span| span.text.as_ref()).collect()
    }

    /// A line that ends inside a word ends in a hyphen and is no wider than the room; there is none anywhere
    /// else, and the words are what they were.
    #[test]
    fn a_hyphen_stands_where_a_line_ends_inside_a_word() {
        let soft = softened(TEXT.into(), &mut every_second);
        // In two pieces, the seam inside a word.
        let (one, two) = soft.split_at(soft.find("ul").expect("the word"));
        let spans = [Span::new(one), Span::new(two)];
        let mut hyphens = 0;
        for room in (70..260).step_by(9).map(|room| room as f32) {
            let broken = broken(&spans, room);
            let text = whole(&broken);
            assert_eq!(plain(&text), TEXT, "{room}");
            let laid = lay(&broken, room);
            let ends = ends(&laid);
            for (end, width) in &ends {
                assert!(*width <= room, "{room}: {width}");
                let line = &text[..*end];
                assert!(
                    line.ends_with(' ') || line.ends_with(BROKEN),
                    "{room}: {line:?}"
                );
            }
            let of_lines = ends
                .iter()
                .filter(|(end, _)| text[..*end].ends_with(BROKEN))
                .count();
            assert_eq!(text.matches(BROKEN).count(), of_lines, "{room}: {text:?}");
            hyphens += of_lines;
            // No line is shorter than it had to be.
            let plain = lay(&[Span::new(TEXT)], room);
            let lines = |laid: &Paragraph| laid.buffer().layout_runs().count();
            assert!(lines(&laid) <= lines(&plain), "{room}");
        }
        assert!(hyphens > 50, "{hyphens}");
    }

    #[test]
    fn a_room_of_a_few_letters_breaks_no_word_by_its_places() {
        let soft = softened(TEXT.into(), &mut every_second);
        let spans = [Span::new(soft)];
        assert_eq!(whole(&broken(&spans, 10.0)), TEXT);
        // A hyphen of the text itself stays.
        let spans = [Span::new("well-\u{AD}known")];
        let own = broken(&spans, 300.0);
        assert_eq!(whole(&own), "well-known");
    }

    #[test]
    fn a_word_is_softened_where_it_may_be() {
        let soft = |text: &'static str| softened(text.into(), &mut every_second).replace(SOFT, "|");
        assert_eq!(soft("The boat leaves"), "The boat le|av|es");
        // One letter is never alone, a short word is whole, and a word that says its places keeps them.
        assert_eq!(soft("house cats, 12345"), "ho|use cats, 12345");
        assert_eq!(soft("wa\u{AD}rehouse"), "wa|rehouse");
        // Letters of two bytes, and places that are none.
        assert_eq!(soft("élèves"), "él|èv|es");
        let mut wild = |_: &str| vec![900, 3, 4, 4, 0];
        assert_eq!(softened("éèàtes".into(), &mut wild), "éè\u{AD}àtes");
    }

    #[test]
    fn what_is_taken_has_no_signs_of_a_break() {
        let text = "news-\u{AD}pa\u{AD}pers and well-known";
        assert_eq!(taken(text, 0, text.len()), "newspapers and well-known");
        assert_eq!(taken(text, 0, 5), "news");
        assert_eq!(taken(text, 7, 9), "pa");
        assert_eq!(&text[..before(text, 7)], "news");
        // The same letter after the lines were broken elsewhere.
        let other = "news\u{AD}pa-\u{AD}pers and well-known";
        for (sign, at) in [("rs", 2), ("and", 0), ("known", 3)] {
            let (old, new) = (text.find(sign).unwrap(), other.find(sign).unwrap());
            assert_eq!(moved(text, other, old + at), new + at, "{sign}");
        }
        assert_eq!(moved(text, other, text.len()), other.len());
    }
}
