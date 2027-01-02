//! A part's caption cut with "…" by default, like `truncate` in Tailwind (`overflow: hidden;
//! text-overflow: ellipsis; white-space: nowrap`). The caption is one line; when it does not fit the
//! place the layout gives it, its end is replaced with "…" instead of being clipped at the edge or
//! stretching the part.
//!
//! The cut line is computed at layout, not on every frame, and remembered: (text, room, size,
//! face) → line. Line widths are measured by `kit::measure` (which remembers them too).

use std::cell::RefCell;
use std::collections::HashMap;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, Widget};
use iced::widget::text::{LineHeight, Wrapping};
use iced::{Color, Element, Length, Rectangle, Renderer, Shadow, Size, Theme, mouse};

use crate::measure::{self, Face, FontKind};
use crate::standard::ShadowLayer;

/// The fewest signs a cut takes away: "…" is itself about a sign wide, so taking one or two for
/// it loses letters and gains no room. With only one or two too many, three still go.
const CUT_MIN: usize = 3;

/// How many cut lines are remembered; above that the memory is cleared as a whole.
const FITTED_MAX: usize = 20_000;

type Key = (String, u32, u32, iced::Font);

thread_local! {
    /// Cut lines: the view is rebuilt after every message with the same captions, and finding where
    /// to put "…" measures several line starts, which need not be done twice.
    static FITTED: RefCell<HashMap<Key, String>> = RefCell::new(HashMap::new());
}

/// Drops the cut lines: the live token table changed a type size.
#[cfg(feature = "inspect")]
pub(crate) fn forget() {
    FITTED.with(|fitted| fitted.borrow_mut().clear());
}

#[cfg(any(test, feature = "testing"))]
thread_local! {
    /// The words [`fitted`] had to cut while recording ([`cuts`]); `None` — not recording.
    static CUTS: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

/// Runs `run` and gives the words [`fitted`] cut meanwhile: "1/…" on the screen does not say
/// whether the label is short of room or named so ("Rename…").
#[cfg(any(test, feature = "testing"))]
pub(crate) fn cuts<R>(run: impl FnOnce() -> R) -> (R, Vec<String>) {
    CUTS.with(|cuts| *cuts.borrow_mut() = Some(Vec::new()));
    let result = run();
    let cuts = CUTS.with(|cuts| cuts.borrow_mut().take());
    (result, cuts.unwrap_or_default())
}

/// `words` in `room` points with the font `face`: as is when it fits; otherwise the longest start
/// ending in "…" (found by bisection, widths by measuring), at least three signs shorter. The result
/// is remembered.
pub fn fitted(words: &str, room: f32, face: Face) -> String {
    // Nothing is never cut: no words in no room stay no words, not "…".
    if words.is_empty() || measure::fits(words, room, face) {
        return words.to_owned();
    }
    #[cfg(any(test, feature = "testing"))]
    CUTS.with(|cuts| {
        if let Some(cuts) = cuts.borrow_mut().as_mut() {
            cuts.push(words.to_owned());
        }
    });
    let key = (
        words.to_owned(),
        (room * 4.0).round().max(0.0) as u32,
        face.size.to_bits(),
        face.font(),
    );
    if let Some(cut) = FITTED.with(|fitted| fitted.borrow().get(&key).cloned()) {
        return cut;
    }
    let chars: Vec<char> = words.chars().collect();
    let cut_at = |keep: usize| format!("{}…", chars[..keep].iter().collect::<String>().trim_end());
    // The longest start that fits: `lo` always fits (0 → «…» alone is the floor), `hi` does not
    // or takes away too little.
    let (mut lo, mut hi) = (0, (chars.len() + 1).saturating_sub(CUT_MIN));
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if measure::fits(&cut_at(mid), room, face) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let cut = cut_at(lo);
    FITTED.with(|fitted| {
        let mut fitted = fitted.borrow_mut();
        if fitted.len() >= FITTED_MAX {
            fitted.clear();
        }
        fitted.insert(key, cut.clone());
    });
    cut
}

/// `words` in `room` points with the font `face`, cut in the middle: as is when it fits; otherwise
/// the most signs of its start and end around "…" (as `text-overflow` cutting the middle) — for
/// names whose end tells them apart («Delay 1», «Delay 2»). At least three signs go, and at least
/// a sign stays on each side of "…": with no room for that the end is cut ([`fitted`]) — "…" with
/// nothing on one side does not say whose name it is. Remembered in the same memory as [`fitted`].
pub fn fitted_middle(words: &str, room: f32, face: Face) -> String {
    if words.is_empty() || measure::fits(words, room, face) {
        return words.to_owned();
    }
    // The same memory as `fitted`: the leading mark keeps the two cuts of one line apart.
    let key = (
        format!("\u{1}{words}"),
        (room * 4.0).round().max(0.0) as u32,
        face.size.to_bits(),
        face.font(),
    );
    if let Some(cut) = FITTED.with(|fitted| fitted.borrow().get(&key).cloned()) {
        return cut;
    }
    let chars: Vec<char> = words.chars().collect();
    let around = |head: usize, tail: usize| {
        let start: String = chars[..head].iter().collect();
        let end: String = chars[chars.len() - tail..].iter().collect();
        format!("{}…{}", start.trim_end(), end.trim_start())
    };
    // `keep` signs, the start taking the odd one.
    let halves = |keep: usize| (keep.div_ceil(2), keep / 2);
    // The most signs that fit: `lo` always does (0 → «…» alone is the floor), `hi` does not or
    // takes away too little.
    let (mut lo, mut hi) = (0, (chars.len() + 1).saturating_sub(CUT_MIN));
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        let (head, tail) = halves(mid);
        if measure::fits(&around(head, tail), room, face) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    // Even halves may leave room for one more sign on one side: taken while it fits.
    let (mut head, mut tail) = halves(lo);
    loop {
        if head + tail + CUT_MIN >= chars.len() {
            break;
        }
        if measure::fits(&around(head + 1, tail), room, face) {
            head += 1;
        } else if measure::fits(&around(head, tail + 1), room, face) {
            tail += 1;
        } else {
            break;
        }
    }
    let cut = if head == 0 || tail == 0 {
        fitted(words, room, face)
    } else {
        around(head, tail)
    };
    FITTED.with(|fitted| {
        let mut fitted = fitted.borrow_mut();
        if fitted.len() >= FITTED_MAX {
            fitted.clear();
        }
        fitted.insert(key, cut.clone());
    });
    cut
}

/// The words of a name, each as its place in it: cut at spaces, at " / " and at humps
/// («earlyLateMix» — early, Late, Mix; «LoCut» — Lo, Cut). The signs themselves stay as they were
/// written, so a name can be put together again from any of its words on.
pub fn words(name: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut start = None;
    let mut before = ' ';
    for (at, sign) in name.char_indices() {
        let slash = sign == '/'
            && before.is_whitespace()
            && name[at + sign.len_utf8()..].starts_with(char::is_whitespace);
        let gap = sign.is_whitespace() || slash;
        let hump = sign.is_uppercase() && before.is_lowercase();
        if let Some(from) = start
            && (gap || hump)
        {
            out.push(from..at);
            start = None;
        }
        if !gap && start.is_none() {
            start = Some(at);
        }
        before = sign;
    }
    if let Some(from) = start {
        out.push(from..name.len());
    }
    out
}

/// The first word of `name` and "…", where that is shorter than the name and fits `room`: for a place
/// so narrow that a cut in the middle would leave one letter of the start.
pub fn first_word(name: &str, room: f32, face: Face) -> Option<String> {
    let word = (name.split([' ', '_', '-']).next()).filter(|word| word.chars().count() >= 2)?;
    let cut = format!("{word}…");
    (cut.chars().count() < name.chars().count() && measure::fits(&cut, room, face)).then_some(cut)
}

/// `words` no longer than `most` signs, with "…" for what is left out of the middle: for a line of
/// plain text that is not measured where it is made. What is drawn in a room of its own takes
/// [`fitted_middle`].
pub fn middle_out(words: &str, most: usize) -> String {
    let signs: Vec<char> = words.chars().collect();
    if signs.len() <= most || most < 3 {
        return words.to_owned();
    }
    let tail = (most - 1) / 2;
    let head = most - 1 - tail;
    let mut cut: String = signs[..head].iter().collect();
    cut.push('…');
    cut.extend(&signs[signs.len() - tail..]);
    cut
}

/// `name` in `room` points with the font `face`, cut at its start by whole [`words`]: as is when it
/// fits; otherwise "…" and as many of its last words as fit («FreqModDepth» — «…ModDepth»), for
/// names whose end says what the thing is. Never cut inside a word, except the last one when it
/// does not fit alone: that one loses its end ([`fitted`]).
pub fn fitted_start(name: &str, room: f32, face: Face) -> String {
    if name.is_empty() || measure::fits(name, room, face) {
        return name.to_owned();
    }
    let words = words(name);
    let Some(rest) = words.get(1..).filter(|rest| !rest.is_empty()) else {
        return fitted(name, room, face);
    };
    let mut cut = String::new();
    for word in rest {
        cut = format!("…{}", &name[word.start..]);
        if measure::fits(&cut, room, face) {
            return cut;
        }
    }
    fitted(&cut, room, face)
}

/// `words` made of parts joined by `sep` (a summary: "4.0:1 · −18.0 dB") in `room` points: the
/// longest run of whole parts from the start that fits, nothing cut inside a part; when even the
/// first part does not fit, that part cut at its end ([`fitted`]).
pub fn fitted_parts(words: &str, sep: &str, room: f32, face: Face) -> String {
    if sep.is_empty() || measure::fits(words, room, face) {
        return fitted(words, room, face);
    }
    let parts: Vec<&str> = words.split(sep).collect();
    for kept in (1..parts.len()).rev() {
        let run = parts[..kept].join(sep);
        if measure::fits(&run, room, face) {
            return run;
        }
    }
    fitted(parts[0], room, face)
}

/// Where a caption with no room is cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cut {
    End,
    Middle,
    Start,
}

/// A part's caption: one line, "…" when there is no room — `text-overflow: ellipsis` on the room
/// it is given at layout, not on a count of signs.
pub struct Label<'a, M> {
    full: String,
    face: Face,
    /// Cut by whole parts joined by this ([`Label::by_parts`]); `None` — at a sign.
    sep: Option<String>,
    /// Cut at the end, in the middle ([`Label::middle`]) or at the start ([`Label::start`]).
    cut: Cut,
    color: Option<Color>,
    /// Shadows of its letters, the first on top.
    shadows: Vec<Shadow>,
    shown: String,
    inner: Element<'a, M>,
}

/// The caption `words` at size `size` in the face of the window text.
pub fn label<'a, M: 'a>(words: impl Into<String>, size: f32) -> Label<'a, M> {
    let full = words.into();
    let face = Face::new(size, FontKind::Regular);
    Label {
        inner: line(&full, face, None, &[]),
        shown: full.clone(),
        full,
        face,
        sep: None,
        cut: Cut::End,
        color: None,
        shadows: Vec::new(),
    }
}

impl<'a, M: 'a> Label<'a, M> {
    /// Bold.
    #[must_use]
    pub fn strong(self) -> Self {
        self.font(FontKind::Bold)
    }

    /// In the typeface `kind` (mono figures, the head face, bold).
    #[must_use]
    pub fn font(self, kind: FontKind) -> Self {
        Self {
            face: Face { kind, ..self.face },
            ..self
        }
        .laid()
    }

    /// With so much room between its letters, in shares of their size (`letter-spacing: 0.1em`); less
    /// than nothing brings them together. The place of "…" is measured with it.
    #[doc(alias("letter-spacing"))]
    #[must_use]
    pub fn tracking(self, em: f32) -> Self {
        Self {
            face: self.face.tracking(em),
            ..self
        }
        .laid()
    }

    /// A shadow of its letters (`text-shadow`): your own layers or one of the table
    /// (`scale::SHADOW_SM`); the first lies on top. Each layer is a picture of its own: for a title, not
    /// for every row of a list.
    #[doc(alias("text-shadow"))]
    #[must_use]
    pub fn shadow(mut self, layers: &[ShadowLayer]) -> Self {
        self.shadows.extend(crate::finish::letter_shadows(layers));
        self.laid()
    }

    /// Cut by whole parts joined by `sep` ([`fitted_parts`]): a summary loses its last parts
    /// rather than half a number.
    #[must_use]
    pub fn by_parts(self, sep: impl Into<String>) -> Self {
        Self {
            sep: Some(sep.into()),
            ..self
        }
    }

    /// Cut in the middle ([`fitted_middle`]): a name keeps its start and its end ("Bass Gro…ver 2"),
    /// which tell two similar names apart.
    #[must_use]
    pub fn middle(self) -> Self {
        Self {
            cut: Cut::Middle,
            ..self
        }
    }

    /// Cut at its start by whole words ([`fitted_start`]): a name keeps its last words
    /// («…ModDepth»), which say what the thing is.
    #[must_use]
    pub fn start(self) -> Self {
        Self {
            cut: Cut::Start,
            ..self
        }
    }

    /// Its own color; without it the caption takes the color of the part's state (draw style).
    #[must_use]
    pub fn color(self, color: Color) -> Self {
        Self {
            color: Some(color),
            ..self
        }
        .laid()
    }

    /// With its line made anew from what it was told.
    fn laid(mut self) -> Self {
        self.inner = line(&self.shown, self.face, self.color, &self.shadows);
        self
    }
}

/// The line of a label, in shares of its size.
const LINE: LineHeight = LineHeight::Relative(1.3);

/// The height of a label of `size`: what a part leaves for a line that comes and goes.
pub(crate) fn line_height(size: f32) -> f32 {
    LINE.to_absolute(size.into()).0
}

fn line<'a, M: 'a>(
    words: &str,
    face: Face,
    color: Option<Color>,
    shadows: &[Shadow],
) -> Element<'a, M> {
    let text = iced::widget::text(words.to_owned())
        .size(face.size)
        .line_height(LINE)
        .wrapping(Wrapping::None);
    // The plain face is the window's default font, as with `text()`; only others are named.
    let text = match face.kind {
        FontKind::Regular if face.tracking == 0.0 => text,
        _ => text.font(face.font()),
    };
    let text = (shadows.iter()).fold(text, |text, shadow| text.shadow(*shadow));
    match color {
        Some(color) => text.color(color).into(),
        None => text.into(),
    }
}

impl<'a, M: 'a> Widget<M, Theme, Renderer> for Label<'a, M> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.inner)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.inner));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let room = limits.max().width;
        let shown = if room.is_finite() {
            match &self.sep {
                Some(sep) => fitted_parts(&self.full, sep, room, self.face),
                None => match self.cut {
                    Cut::End => fitted(&self.full, room, self.face),
                    Cut::Middle => fitted_middle(&self.full, room, self.face),
                    Cut::Start => fitted_start(&self.full, room, self.face),
                },
            }
        } else {
            self.full.clone()
        };
        if shown != self.shown {
            // The text's state (its paragraph) takes the new words at its own layout.
            self.inner = line(&shown, self.face, self.color, &self.shadows);
            self.shown = shown;
        }
        let node = self
            .inner
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        layout::Node::with_children(node.size(), vec![node])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced::advanced::widget::Operation,
    ) {
        // Tests, MCP and the guards read the words that are shown.
        if let Some(child) = layout.children().next() {
            self.inner
                .as_widget_mut()
                .operate(&mut tree.children[0], child, renderer, operation);
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if let Some(child) = layout.children().next() {
            self.inner.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                child,
                cursor,
                viewport,
            );
        }
    }
}

impl<'a, M: 'a> From<Label<'a, M>> for Element<'a, M> {
    fn from(label: Label<'a, M>) -> Self {
        Element::new(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No words in no room stay no words: there is nothing to cut, so no "…".
    #[test]
    fn the_first_word_stands_for_a_name_only_where_it_is_shorter() {
        let face = Face::new(12.0, FontKind::Regular);
        assert_eq!(first_word("Pad swell", 60.0, face).as_deref(), Some("Pad…"));
        // No room for the word, a word of one letter, a name that is one word.
        assert_eq!(first_word("Pad swell", 4.0, face), None);
        assert_eq!(first_word("A swell", 60.0, face), None);
        assert_eq!(first_word("Pad", 60.0, face), None);
    }

    #[test]
    fn the_middle_of_a_long_line_goes() {
        assert_eq!(middle_out("Kick_909_Short", 20), "Kick_909_Short");
        assert_eq!(middle_out("Kick_909_Very_Long_Name_Deep", 9), "Kick…Deep");
        assert_eq!(middle_out("Kick", 2), "Kick");
    }

    #[test]
    fn empty_words_are_never_cut() {
        let face = Face::new(12.0, crate::measure::FontKind::Regular);
        assert_eq!(fitted("", 0.0, face), "");
        assert_eq!(fitted_middle("", 0.0, face), "");
    }

    const FACE: Face = Face::new(13.0, FontKind::Regular);

    /// As is when it fits; otherwise a start with "…" that fits; a repeat comes from memory.
    #[test]
    fn a_long_line_ends_in_an_ellipsis_that_fits() {
        assert_eq!(fitted("Kick", 200.0, FACE), "Kick");
        let long = "Kick Punchy Long Name From A Pack 01";
        let room = 90.0;
        let cut = fitted(long, room, FACE);
        assert!(cut.ends_with('…') && cut.len() < long.len(), "{cut}");
        assert!(measure::fits(&cut, room, FACE), "{cut}");
        // The very next sign of the line: another one may be narrower. A space at the cut is dropped.
        let kept = cut.trim_end_matches('…');
        let rest = long[kept.len()..].trim_start();
        let next = rest.chars().next().map_or(0, char::len_utf8);
        let longer = format!("{}…", &long[..long.len() - rest.len() + next]);
        assert!(!measure::fits(&longer, room, FACE), "{longer} fits too");
        assert_eq!(fitted(long, room, FACE), cut);
    }

    /// A middle cut keeps both ends, fits, takes every sign that fits, and is remembered apart from
    /// the end cut of the same line.
    #[test]
    fn a_middle_cut_keeps_both_ends_and_fits() {
        assert_eq!(fitted_middle("Delay 2", 200.0, FACE), "Delay 2");
        let long = "Low frequency damping amount 2";
        let room = 110.0;
        let cut = fitted_middle(long, room, FACE);
        let (start, end) = cut.split_once('…').expect("an ellipsis in the middle");
        assert!(
            long.starts_with(start.trim_end()) && long.ends_with(end),
            "{cut}"
        );
        assert!(end.ends_with('2'), "the telling end stays: {cut}");
        assert!(measure::fits(&cut, room, FACE), "{cut}");
        let more = format!("{start}{}…{end}", &long[start.len()..=start.len()]);
        assert!(
            !measure::fits(&more, room, FACE),
            "room for one more sign: {cut}"
        );
        assert_eq!(fitted_middle(long, room, FACE), cut);
        assert_ne!(fitted(long, room, FACE), cut, "the end cut is another line");
    }

    /// A cut takes away at least three signs, even when one or two too many (both cuts, every
    /// room up to the whole line).
    #[test]
    fn a_cut_takes_at_least_three_signs() {
        let words = "Reverb Hall";
        let signs = words.chars().count();
        let whole = measure::measured(words, FACE);
        let mut room = 1.0;
        while room < whole {
            for cut in [fitted(words, room, FACE), fitted_middle(words, room, FACE)] {
                if cut != words {
                    let kept = cut.chars().filter(|&c| c != '…').count();
                    assert!(
                        kept + CUT_MIN <= signs,
                        "{room}: {cut} keeps {kept} of {signs}"
                    );
                }
            }
            room += 0.5;
        }
    }

    /// A middle cut keeps a sign on each side of "…"; with no room for that it is the end cut.
    #[test]
    fn a_middle_cut_keeps_a_sign_each_side_or_cuts_the_end() {
        let words = "Delay feedback 2";
        let whole = measure::measured(words, FACE);
        let mut room = 1.0;
        let mut both = false;
        while room < whole {
            let cut = fitted_middle(words, room, FACE);
            let (start, end) = cut.split_once('…').expect("an ellipsis");
            if end.is_empty() {
                assert_eq!(cut, fitted(words, room, FACE), "{room}");
            } else {
                assert!(
                    !start.is_empty(),
                    "{room}: nothing before the ellipsis in {cut}"
                );
                both = true;
            }
            room += 0.5;
        }
        assert!(both, "a roomy cut keeps both ends");
    }

    /// A name is cut into words where its writer parted them, and nowhere else.
    #[test]
    fn a_name_is_cut_at_spaces_slashes_and_humps() {
        let said = |name: &'static str| -> Vec<&str> {
            words(name).into_iter().map(|word| &name[word]).collect()
        };
        assert_eq!(said("Filter Env Amount"), ["Filter", "Env", "Amount"]);
        assert_eq!(
            said("VCF1 / FreqModDepth"),
            ["VCF1", "Freq", "Mod", "Depth"]
        );
        assert_eq!(said("earlyLateMix"), ["early", "Late", "Mix"]);
        assert_eq!(said("Delay Dry/Wet"), ["Delay", "Dry/Wet"]);
        assert_eq!(said("LFO 2"), ["LFO", "2"]);
        assert_eq!(said(" Ünder/ /over  "), ["Ünder/", "/over"]);
        assert_eq!(said(""), [""; 0]);
    }

    /// A start cut drops whole words, keeps the most that fit and never shows half of one — but for
    /// the last, which has nothing left to drop.
    #[test]
    fn a_start_cut_drops_whole_words() {
        let name = "FreqModDepth";
        let room = |words: &str| measure::measured(words, FACE) + 1.0;
        assert_eq!(fitted_start(name, 200.0, FACE), name);
        assert_eq!(fitted_start(name, room("…ModDepth"), FACE), "…ModDepth");
        assert_eq!(fitted_start(name, room("…Depth"), FACE), "…Depth");
        let short = fitted_start(name, room("…Depth") - 4.0, FACE);
        assert!(
            short.starts_with("…D") && short.ends_with('…'),
            "the last word loses its end: {short}"
        );
        // One word has no first ones to lose.
        let one = room("Resonance") - 4.0;
        assert_eq!(
            fitted_start("Resonance", one, FACE),
            fitted("Resonance", one, FACE)
        );
        // The caption does the same at the room it is given.
        let view: Element<'_, ()> = iced::widget::container(label(name, FACE.size).start())
            .width(room("…ModDepth"))
            .into();
        let shown = crate::testing::texts(view, Size::new(200.0, 40.0));
        assert_eq!(shown[0].0, "…ModDepth");
    }

    /// A summary loses whole parts from its end, never half a number; a first part that does not
    /// fit alone is cut at its end; the caption does the same at its room.
    #[test]
    fn a_summary_is_cut_by_whole_parts() {
        let words = "4.0:1 · −18.0 dB · 12 ms";
        let sep = " · ";
        assert_eq!(fitted_parts(words, sep, 400.0, FACE), words);
        let two = measure::measured("4.0:1 · −18.0 dB", FACE) + 1.0;
        assert_eq!(fitted_parts(words, sep, two, FACE), "4.0:1 · −18.0 dB");
        let one = measure::measured("4.0:1", FACE) + 1.0;
        assert_eq!(fitted_parts(words, sep, one, FACE), "4.0:1");
        let none = fitted_parts(words, sep, 12.0, FACE);
        assert!(none.ends_with('…') || none.is_empty(), "{none}");
        let shown = crate::testing::texts::<()>(
            iced::widget::container(label(words, 13.0).by_parts(sep))
                .width(two)
                .into(),
            Size::new(400.0, 20.0),
        );
        assert_eq!(
            shown.first().map(|(w, _)| w.as_str()),
            Some("4.0:1 · −18.0 dB")
        );
    }

    /// No room at all: «…» alone, as the end cut.
    #[test]
    fn a_middle_cut_with_no_room_is_the_ellipsis() {
        assert_eq!(fitted_middle("Feedback", 1.0, FACE), "…");
    }

    /// A caption in a narrow place is no wider than it, and in a roomy one shows the whole line.
    #[test]
    fn the_label_is_no_wider_than_its_room() {
        let long = "Kick Punchy Long Name From A Pack 01";
        let wide = crate::testing::texts::<()>(
            iced::widget::container(label(long, 13.0)).width(400).into(),
            Size::new(400.0, 20.0),
        );
        assert_eq!(wide.first().map(|(w, _)| w.as_str()), Some(long));
        let narrow = crate::testing::texts::<()>(
            iced::widget::container(label(long, 13.0)).width(90).into(),
            Size::new(400.0, 20.0),
        );
        let (words, at) = narrow.first().expect("label");
        assert!(words.ends_with('…'), "{words}");
        assert!(at.width <= 90.5, "{} > 90", at.width);
    }

    /// A label with room between its letters is cut by its real width: what is left fits, and is less
    /// than of a plain one.
    #[test]
    fn a_label_with_room_between_letters_is_cut_by_its_own_width() {
        let long = "Kick Punchy Long Name From A Pack 01";
        let wide = FACE.tracking(0.2);
        let cut = fitted(long, 120.0, wide);
        assert!(cut.len() < fitted(long, 120.0, FACE).len(), "{cut}");
        assert!(measure::fits(&cut, 120.0, wide), "{cut}");
        let drawn = |em| {
            let label: Element<'static, ()> = label("Kick 01", FACE.size).tracking(em).into();
            crate::testing::texts(label, Size::new(400.0, 40.0))[0]
                .1
                .width
        };
        assert!((drawn(0.2) - measure::measured("Kick 01", wide)).abs() < 0.1);
        assert!(drawn(0.2) > drawn(0.0) + 7.0 * 0.19 * FACE.size);
    }
}
