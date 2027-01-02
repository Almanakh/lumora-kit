//! Text to be read: headings, paragraphs, lists, quotes and code, as HTML has them, with pieces of a
//! line that look or act on their own (`<strong>`, `<mark>`, `<code>`, `<a>`). Words of a control are
//! not this: they are one line of [`label`](crate::text::label).
//!
//! ```ignore
//! article([
//!     heading(Level::Two, "Before you start").into(),
//!     paragraph([
//!         "Save the file ".into(),
//!         run("first").strong(),
//!         ", then read ".into(),
//!         run("the guide").link(Message::Guide),
//!         ".".into(),
//!     ])
//!     .into(),
//!     list(["One thing", "Another thing"]).into(),
//!     code_block("cargo run --example forms").into(),
//! ])
//! ```
//!
//! A text of any kind may be cut after some lines ([`Prose::lines`], `line-clamp`) and may be chosen
//! with the mouse and copied ([`Prose::selectable`], `user-select: text`).

use std::borrow::Cow;

use iced::advanced::text::{Highlight, Span};
use iced::widget::text::{Alignment, LineHeight, Wrapping};
use iced::widget::{Space, column, container, row, scrollable};
use iced::{Background, Border, Color, Element, Font, Length, Padding, Shadow, border};

use crate::meaning::{Meaning, Role, meant};
use crate::measure::{laid_out, tracked};
use crate::parts::link;
use crate::scheme as look;
use crate::standard::{self, ShadowLayer, scale};
use crate::state::Tone;
use crate::theme;

mod flow;
mod hyphens;
#[cfg(test)]
pub(super) mod tests;

pub(super) use flow::words;

/// The height of a line of a text to be read, in shares of its size: more than a control has, so that
/// the eye finds the next line.
const READING: f32 = 1.5;
/// The same for a heading, whose lines belong together.
const HEADING: f32 = 1.25;
/// The room between two blocks of an [`article`].
const GAP: f32 = scale::SPACE_2;
/// The room over a heading of an [`article`]: it belongs to what follows it.
const BEFORE_HEADING: f32 = scale::SPACE_5;
/// From the edge of a list to its words: a bullet and the room beside it.
const INDENT: f32 = scale::SPACE_4;
/// How dense the tint under marked words is.
const MARK: f32 = 0.3;
/// The side of a bullet.
const BULLET: f32 = 4.0;

/// A piece of a line with a look or an action of its own; see [`run`].
#[derive(Debug, Clone)]
#[must_use]
pub struct Run<'a, M> {
    text: Cow<'a, str>,
    strong: bool,
    italic: bool,
    small: bool,
    struck: bool,
    underlined: bool,
    dim: bool,
    code: bool,
    mark: bool,
    /// Over the line, or under it.
    moved: Option<Moved>,
    tracking: Option<f32>,
    color: Option<Color>,
    link: Option<M>,
}

/// Where the letters of a small piece stand beside the line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Moved {
    Up,
    Down,
}

impl Moved {
    /// How far up, in shares of the size of the piece: as the usual reset of a page has it
    /// (`position: relative; top: -0.5em`). The line gets no higher.
    fn up(self) -> f32 {
        match self {
            Self::Up => 0.5,
            Self::Down => -0.25,
        }
    }
}

/// A piece of a line: plain until it is told more. Plain words need no `run`: `"words".into()`.
#[doc(alias("span", "strong", "mark", "code", "anchor", "inline"))]
pub fn run<'a, M>(text: impl Into<Cow<'a, str>>) -> Run<'a, M> {
    Run {
        text: text.into(),
        strong: false,
        italic: false,
        small: false,
        struck: false,
        underlined: false,
        dim: false,
        code: false,
        mark: false,
        moved: None,
        tracking: None,
        color: None,
        link: None,
    }
}

impl<M> Run<'_, M> {
    /// Bold (`<strong>`).
    pub fn strong(mut self) -> Self {
        self.strong = true;
        self
    }

    /// Slanted (`<em>`), in the italic face of the font, which the application loads as it does the
    /// others; without one the letters stand upright.
    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    /// A step smaller (`<small>`).
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    /// Small and over the line (`<sup>`): a power, the number of a note. The lines of the text stay as
    /// far from each other as they are.
    #[doc(alias("superscript", "vertical-align"))]
    pub fn sup(mut self) -> Self {
        self.moved = Some(Moved::Up);
        self
    }

    /// Small and under the line (`<sub>`), as in H₂O.
    #[doc(alias("subscript", "vertical-align"))]
    pub fn sub(mut self) -> Self {
        self.moved = Some(Moved::Down);
        self
    }

    /// With so much room between its letters, in shares of their size (`letter-spacing: 0.1em`).
    #[doc(alias("letter-spacing"))]
    pub fn tracking(mut self, em: f32) -> Self {
        self.tracking = Some(em);
        self
    }

    /// Crossed out (`<s>`, `<del>`).
    pub fn struck(mut self) -> Self {
        self.struck = true;
        self
    }

    /// Underlined (`<u>`, `<ins>`). A link is underlined by itself.
    pub fn underlined(mut self) -> Self {
        self.underlined = true;
        self
    }

    /// In the quiet ink of the window.
    pub fn dim(mut self) -> Self {
        self.dim = true;
        self
    }

    /// Code inside a line (`<code>`): the monospace font on a plate.
    pub fn code(mut self) -> Self {
        self.code = true;
        self
    }

    /// Marked words (`<mark>`), such as what a search has found.
    pub fn mark(mut self) -> Self {
        self.mark = true;
        self
    }

    /// In a colour of its own.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// A link (`<a>`): underlined, a click says `message`.
    pub fn link(mut self, message: M) -> Self {
        self.link = Some(message);
        self
    }
}

impl<'a, M> From<&'a str> for Run<'a, M> {
    fn from(text: &'a str) -> Self {
        run(text)
    }
}

impl<M> From<String> for Run<'_, M> {
    fn from(text: String) -> Self {
        run(text)
    }
}

/// The words of a text: a line of plain words or [`run`]s.
#[derive(Debug, Clone)]
pub struct Runs<'a, M>(Vec<Run<'a, M>>);

impl<'a, M> From<&'a str> for Runs<'a, M> {
    fn from(text: &'a str) -> Self {
        Self(vec![text.into()])
    }
}

impl<M> From<String> for Runs<'_, M> {
    fn from(text: String) -> Self {
        Self(vec![text.into()])
    }
}

impl<'a, M> From<Run<'a, M>> for Runs<'a, M> {
    fn from(run: Run<'a, M>) -> Self {
        Self(vec![run])
    }
}

impl<'a, M, const N: usize> From<[Run<'a, M>; N]> for Runs<'a, M> {
    fn from(runs: [Run<'a, M>; N]) -> Self {
        Self(runs.into())
    }
}

impl<'a, M> From<Vec<Run<'a, M>>> for Runs<'a, M> {
    fn from(runs: Vec<Run<'a, M>>) -> Self {
        Self(runs)
    }
}

/// How high a heading stands: `<h1>` to `<h4>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Level {
    /// The title of a window or a page.
    One,
    /// A chapter.
    Two,
    /// A section.
    Three,
    /// A group inside a section.
    Four,
}

/// What a text is, which says its look where nothing else was told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum What {
    Paragraph,
    Caption,
    Heading(Level),
    Code,
}

/// A text to be read; see the [module](self). Becomes an element with `into()`.
#[derive(Debug, Clone)]
#[must_use]
pub struct Prose<'a, M> {
    runs: Vec<Run<'a, M>>,
    what: What,
    size: Option<f32>,
    leading: Option<f32>,
    tracking: f32,
    shadows: Vec<Shadow>,
    color: Option<Color>,
    align: Alignment,
    lines: Option<usize>,
    selectable: bool,
    chosen: Option<(usize, usize)>,
}

fn prose<'a, M>(what: What, words: impl Into<Runs<'a, M>>) -> Prose<'a, M> {
    Prose {
        runs: words.into().0,
        what,
        size: None,
        leading: None,
        tracking: 0.0,
        shadows: Vec::new(),
        color: None,
        align: Alignment::Default,
        lines: None,
        selectable: false,
        chosen: None,
    }
}

/// A paragraph (`<p>`): it goes to the next line where the room ends.
#[doc(alias("p", "text", "rich text"))]
pub fn paragraph<'a, M>(words: impl Into<Runs<'a, M>>) -> Prose<'a, M> {
    prose(What::Paragraph, words)
}

/// Small quiet words under a picture or a table (`<figcaption>`, `<small>`).
#[doc(alias("figcaption"))]
pub fn caption<'a, M>(words: impl Into<Runs<'a, M>>) -> Prose<'a, M> {
    prose(What::Caption, words)
}

/// A heading of a text (`<h1>`). The head of a panel of controls is
/// [`section`](crate::parts::section::section).
#[doc(alias("h1", "h2", "h3", "title"))]
pub fn heading<'a, M>(level: Level, words: impl Into<Runs<'a, M>>) -> Prose<'a, M> {
    prose(What::Heading(level), words)
}

/// Lines of code (`<pre><code>`) on a plate: they are not broken where the room ends, a long one is
/// scrolled.
#[doc(alias("pre", "code"))]
pub fn code_block<'a, M>(words: impl Into<Runs<'a, M>>) -> Prose<'a, M> {
    prose(What::Code, words)
}

impl<M> Prose<'_, M> {
    /// The size of its letters, in place of that of its kind.
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    /// The height of a line, in shares of the size (`line-height: 1.6`).
    pub fn leading(mut self, leading: f32) -> Self {
        self.leading = Some(leading);
        self
    }

    /// The room between its letters, in shares of their size (`letter-spacing: 0.1em`); less than
    /// nothing brings them together, as a large heading likes it.
    #[doc(alias("letter-spacing"))]
    pub fn tracking(mut self, em: f32) -> Self {
        self.tracking = em;
        self
    }

    /// A shadow of its letters (`text-shadow`): your own layers or one of the table
    /// (`scale::SHADOW_SM`); the first lies on top. Each layer is a picture of its own: for a heading,
    /// not for every row of a list.
    #[doc(alias("text-shadow"))]
    pub fn shadow(mut self, layers: &[ShadowLayer]) -> Self {
        self.shadows.extend(crate::finish::letter_shadows(layers));
        self
    }

    /// Its colour. Without it a text has the colour of the words around it, a caption the quiet one.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Where its lines stand (`text-align`); `Alignment::Justified` too.
    pub fn align(mut self, align: impl Into<Alignment>) -> Self {
        self.align = align.into();
        self
    }

    /// At most so many lines, the last one ending in "…" where there is more (`line-clamp`).
    #[doc(alias("line-clamp"))]
    pub fn lines(mut self, most: usize) -> Self {
        self.lines = Some(most.max(1));
        self
    }

    /// Its words may be broken at the end of a line (`hyphens: auto`): `split` gives the places of a word, in
    /// bytes from its start. The library knows no language, so the rules come from the application: a crate
    /// with the rules of its language, or a list of its own. Code is not broken, nor a word shorter than
    /// five letters; two letters at least stay on each side.
    ///
    /// ```ignore
    /// paragraph(words).hyphens(|word| rules.places(word))
    /// ```
    ///
    /// A word can also say its places itself, with the sign U+00AD (`&shy;`) between its letters; it needs no
    /// word here. What is copied has neither those signs nor the hyphens of the lines.
    #[doc(alias("hyphenate", "soft hyphen", "shy", "word-break"))]
    pub fn hyphens(mut self, mut split: impl FnMut(&str) -> Vec<usize>) -> Self {
        for run in self.runs.iter_mut().filter(|run| !run.code) {
            run.text = hyphens::softened(std::mem::take(&mut run.text), &mut split);
        }
        self
    }

    /// Its words may be chosen with the mouse (a double click takes a word, a third one the paragraph)
    /// and copied with Ctrl C (`user-select: text`). Each text is chosen by itself: a selection does
    /// not go on in the next one.
    #[doc(alias("user-select", "copy"))]
    pub fn selectable(mut self) -> Self {
        self.selectable = true;
        self
    }

    /// With the letters from `start` to `end` of its first paragraph chosen, for a picture of it.
    #[doc(hidden)] // Sheets of a catalogue; no semver promise.
    pub fn chosen(mut self, start: usize, end: usize) -> Self {
        self.chosen = Some((start, end));
        self.selectable()
    }

    fn own_size(&self) -> f32 {
        if let Some(size) = self.size {
            return standard::text(size);
        }
        match self.what {
            What::Paragraph | What::Code | What::Heading(Level::Three) => {
                standard::text(scale::TEXT_BASE)
            }
            What::Caption | What::Heading(Level::Four) => standard::text(scale::TEXT_SM),
            What::Heading(Level::One) => standard::text(scale::TEXT_XL),
            What::Heading(Level::Two) => standard::text(scale::TEXT_LG),
        }
    }

    fn own_leading(&self) -> f32 {
        self.leading.unwrap_or(match self.what {
            What::Heading(_) => HEADING,
            _ => READING,
        })
    }

    /// The height of a line, in whole pixels of the screen: the lines are equally far from each other, and
    /// those of two columns stand side by side.
    fn line(&self) -> f32 {
        standard::snap(self.own_size() * self.own_leading())
    }

    fn font(&self) -> Font {
        look::with(|look| match self.what {
            What::Paragraph | What::Caption => look.fonts.body,
            What::Heading(_) => look.fonts.head_strong,
            What::Code => look.fonts.mono,
        })
    }

    /// The words as they are read.
    fn words(&self) -> String {
        let words = |run: &Run<'_, M>| hyphens::plain(&run.text).into_owned();
        self.runs.iter().map(words).collect()
    }
}

/// The size of small words beside those of `size`: a step of the scale down.
fn smaller(size: f32) -> f32 {
    let steps = standard::TEXT_SCALE.map(standard::text);
    let below = steps.into_iter().rev().find(|step| *step < size);
    below.unwrap_or(size)
}

/// How large a piece over the line or under it is beside the words around it.
const MOVED: f32 = 0.75;

/// `run` as the renderer takes it, in a text of `size` and `font` with `tracking` between its letters.
fn span<'a, M>(
    run: Run<'a, M>,
    size: f32,
    line: f32,
    font: Font,
    tracking: f32,
) -> (Span<'a>, Option<M>) {
    let mut face = if run.code {
        look::with(|look| look.fonts.mono)
    } else {
        font
    };
    if run.strong {
        face = if face == look::with(|look| look.fonts.body) {
            look::with(|look| look.fonts.body_strong)
        } else {
            Font {
                weight: iced::font::Weight::Bold,
                ..face
            }
        };
    }
    if run.italic {
        face.style = iced::font::Style::Italic;
    }
    let ink = run.color.or(match (run.mark, run.dim) {
        // On its own plate a mark is read in the ink of that plate.
        (true, _) => Some(look::with(|look| look.colors.text)),
        (_, true) => Some(theme::text_dim()),
        _ => None,
    });
    let plate = match (run.mark, run.code) {
        (true, _) => Some(link::chip_fill(Tone::Warning, MARK)),
        (_, true) => Some(theme::track()),
        _ => None,
    };
    let face = tracked(face, run.tracking.unwrap_or(tracking));
    let mut span = Span::new(run.text)
        .font_maybe((face != tracked(font, tracking)).then_some(face))
        .color_maybe(ink)
        .underline(run.underlined || run.link.is_some())
        .strikethrough(run.struck);
    let own = if run.small { smaller(size) } else { size };
    let own = run.moved.map_or(own, |_| own * MOVED);
    if own != size {
        // The line stays as high as the ones around it.
        span = span
            .size(own)
            .line_height(LineHeight::Absolute(line.into()))
            .baseline_shift(run.moved.map_or(0.0, Moved::up));
    }
    if let Some(plate) = plate {
        span.highlight = Some(Highlight {
            background: Background::Color(plate),
            border: border::rounded(scale::ROUNDED_XS),
        });
        span.padding = Padding::from([0.0, scale::SPACE_0_5]);
    }
    (span, run.link)
}

impl<'a, M: Clone + 'a> From<Prose<'a, M>> for Element<'a, M> {
    fn from(part: Prose<'a, M>) -> Self {
        let (what, words) = (part.what, part.words());
        let (size, line, font) = (part.own_size(), part.line(), part.font());
        let code = what == What::Code;
        let (spans, links) = part
            .runs
            .into_iter()
            .map(|run| span(run, size, line, font, part.tracking))
            .unzip();
        let ground = if code { theme::track() } else { theme::panel() };
        let flow = Element::new(flow::Flow {
            spans,
            links,
            size,
            line,
            font: tracked(font, part.tracking),
            shadows: part.shadows,
            color: part
                .color
                .or_else(|| (what == What::Caption).then(theme::text_dim)),
            align: part.align,
            wrapping: if code {
                Wrapping::None
            } else {
                Wrapping::WordOrGlyph
            },
            // A text stretched to its room takes the whole of it; code is as wide as its lines.
            width: match part.align {
                Alignment::Justified if !code => Length::Fill,
                _ => Length::Shrink,
            },
            lines: part.lines,
            chosen: part.selectable.then(|| theme::text_selection(ground)),
            still: part.chosen,
        });
        // The lines are aligned among themselves by the renderer, and all of them together here.
        let side = match part.align {
            Alignment::Center => Some(iced::alignment::Horizontal::Center),
            Alignment::Right => Some(iced::alignment::Horizontal::Right),
            _ => None,
        };
        let flow = match side.filter(|_| !code) {
            Some(side) => container(flow).width(Length::Fill).align_x(side).into(),
            None => flow,
        };
        match what {
            What::Heading(_) => meant(flow, Meaning::new(Role::Heading, words)),
            What::Code => plate(flow, ground),
            _ => flow,
        }
    }
}

/// `lines` of code on their plate, scrolled where they are longer than it.
fn plate<'a, M: 'a>(lines: Element<'a, M>, ground: Color) -> Element<'a, M> {
    use iced::widget::scrollable::{Direction, Scrollbar};
    let lines = container(lines).padding([scale::SPACE_2, scale::SPACE_3]);
    let scrolled = crate::parts::scrollbar::both(scrollable(lines).direction(Direction::Both {
        vertical: Scrollbar::new(),
        horizontal: Scrollbar::new(),
    }));
    container(Element::from(scrolled))
        .width(Length::Fill)
        .clip(true)
        .style(move |_| container::Style {
            background: Some(ground.into()),
            border: Border {
                radius: standard::CHIP.live_r().into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

/// A part of an [`article`] or of a [`list`]: a text, a list, or any element. Made with `into()`.
pub struct Block<'a, M> {
    body: Body<'a, M>,
    /// The height of its first line: a bullet stands in its middle.
    line: f32,
    kind: Kind,
}

/// What a block is made of.
enum Body<'a, M> {
    One(Part<'a, M>),
    /// The items of a list and the room between them.
    Rows(Vec<Part<'a, M>>, f32),
}

/// A piece of a text that stands over or under the others.
pub(super) struct Part<'a, M> {
    pub content: Element<'a, M>,
    /// It is a text, or a row that ends with one: a column may end between its lines.
    pub lines: bool,
    /// The room over it.
    pub room: f32,
    /// It belongs to what follows: no column ends after it.
    pub leads: bool,
}

impl<'a, M: 'a> Part<'a, M> {
    fn new(content: impl Into<Element<'a, M>>, lines: bool) -> Self {
        Self {
            content: content.into(),
            lines,
            room: 0.0,
            leads: false,
        }
    }
}

impl<'a, M: 'a> Block<'a, M> {
    fn into_part(self) -> Part<'a, M> {
        match self.body {
            Body::One(part) => part,
            Body::Rows(rows, gap) => {
                let rows = rows.into_iter().map(|row| row.content);
                Part::new(
                    iced::widget::Column::with_children(rows).spacing(gap),
                    false,
                )
            }
        }
    }
}

/// What a block is to its neighbours in an [`article`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Heading,
    List,
    Text,
}

/// The first line of a block that is not a text.
fn plain_line() -> f32 {
    standard::snap(standard::text(scale::TEXT_BASE) * READING)
}

impl<'a, M: Clone + 'a> From<Prose<'a, M>> for Block<'a, M> {
    fn from(part: Prose<'a, M>) -> Self {
        Self {
            line: part.line(),
            kind: match part.what {
                What::Heading(_) => Kind::Heading,
                _ => Kind::Text,
            },
            body: Body::One({
                // A heading is never the last of a column, and code stays on its one plate.
                let leads = matches!(part.what, What::Heading(_));
                let lines = matches!(part.what, What::Paragraph | What::Caption);
                Part {
                    leads,
                    ..Part::new(part, lines)
                }
            }),
        }
    }
}

impl<'a, M: Clone + 'a> From<&'a str> for Block<'a, M> {
    fn from(words: &'a str) -> Self {
        paragraph(words).into()
    }
}

impl<'a, M: Clone + 'a> From<String> for Block<'a, M> {
    fn from(words: String) -> Self {
        paragraph(words).into()
    }
}

impl<'a, M: 'a> From<List<'a, M>> for Block<'a, M> {
    fn from(list: List<'a, M>) -> Self {
        let gap = list.gap;
        Self {
            body: Body::Rows(list.rows(), gap),
            line: plain_line(),
            kind: Kind::List,
        }
    }
}

impl<'a, M: 'a> From<Element<'a, M>> for Block<'a, M> {
    fn from(content: Element<'a, M>) -> Self {
        Self {
            body: Body::One(Part::new(content, false)),
            line: plain_line(),
            kind: Kind::Text,
        }
    }
}

/// Blocks of a text one under another, with the room between them that a page has: more over a
/// heading than under it.
#[doc(alias("prose", "typography"))]
pub fn article<'a, M: 'a>(blocks: impl IntoIterator<Item = Block<'a, M>>) -> Element<'a, M> {
    let mut page = column![];
    let mut above = None;
    for block in blocks {
        let room = room(above, block.kind);
        above = Some(block.kind);
        let content = block.into_part().content;
        page = page.push(container(content).padding(Padding::ZERO.top(room)));
    }
    page.into()
}

/// The room over a block of `kind` under one of the kind `above`.
fn room(above: Option<Kind>, kind: Kind) -> f32 {
    match (above, kind) {
        (None, _) => 0.0,
        // What follows a heading, and a list its words announce, belong to them.
        (Some(Kind::Heading), _) | (_, Kind::List) => scale::SPACE_1,
        (_, Kind::Heading) => BEFORE_HEADING,
        _ => GAP,
    }
}

/// The pieces of `blocks` one under another with the room of an [`article`] over each: an item of a list
/// is one of its own.
pub(super) fn parts<'a, M: 'a>(blocks: impl IntoIterator<Item = Block<'a, M>>) -> Vec<Part<'a, M>> {
    let mut out = Vec::new();
    let mut above = None;
    for block in blocks {
        let room = room(above, block.kind);
        above = Some(block.kind);
        let (rows, gap) = match block.body {
            Body::One(part) => (vec![part], 0.0),
            Body::Rows(rows, gap) => (rows, gap),
        };
        out.extend(rows.into_iter().enumerate().map(|(at, part)| Part {
            room: if at == 0 { room } else { gap },
            ..part
        }));
    }
    out
}

/// The words of somebody else (`<blockquote>`): quiet, with a line at their left.
#[doc(alias("blockquote"))]
pub fn quote<'a, M: 'a>(content: impl Into<Block<'a, M>>) -> Element<'a, M> {
    let bar = theme::text_faint();
    let ink = theme::text_dim();
    row![
        container(Space::new().width(scale::SPACE_0_5))
            .height(Length::Fill)
            .style(move |_| container::background(bar)),
        container(content.into().into_part().content).style(move |_| container::Style {
            text_color: Some(ink),
            ..container::Style::default()
        }),
    ]
    .spacing(scale::SPACE_3)
    // The line is as high as the words, whatever room there is.
    .height(Length::Shrink)
    .into()
}

/// What stands before an item of a [`list`] (`list-style-type`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Bullet {
    /// A full circle.
    #[default]
    Disc,
    /// An empty circle, for a list inside a list.
    Circle,
    /// A square.
    Square,
    /// Nothing.
    None,
}

/// The mark of an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Marks {
    Bullets(Bullet),
    /// Numbers from this one on.
    Numbers(usize),
}

/// A list of items; see [`list`] and [`numbered`]. Becomes an element with `into()`.
#[must_use]
pub struct List<'a, M> {
    items: Vec<Block<'a, M>>,
    marks: Marks,
    gap: f32,
}

/// A list with a bullet before every item (`<ul>`). An item is a text, or an [`article`] with a list
/// inside.
#[doc(alias("ul", "bullets"))]
pub fn list<'a, M: 'a, B: Into<Block<'a, M>>>(items: impl IntoIterator<Item = B>) -> List<'a, M> {
    List {
        items: items.into_iter().map(Into::into).collect(),
        marks: Marks::Bullets(Bullet::Disc),
        gap: scale::SPACE_0_5,
    }
}

/// A list whose items are numbered (`<ol>`).
#[doc(alias("ol"))]
pub fn numbered<'a, M: 'a, B: Into<Block<'a, M>>>(
    items: impl IntoIterator<Item = B>,
) -> List<'a, M> {
    List {
        marks: Marks::Numbers(1),
        ..list(items)
    }
}

impl<M> List<'_, M> {
    /// What stands before the items of a list without numbers.
    pub fn bullet(mut self, bullet: Bullet) -> Self {
        self.marks = Marks::Bullets(bullet);
        self
    }

    /// The number of the first item (`start`).
    pub fn start(mut self, first: usize) -> Self {
        self.marks = Marks::Numbers(first);
        self
    }

    /// The room between two items.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
}

impl<'a, M: 'a> From<List<'a, M>> for Element<'a, M> {
    fn from(list: List<'a, M>) -> Self {
        Block::from(list).into_part().content
    }
}

impl<'a, M: 'a> List<'a, M> {
    /// Its items, each with its mark.
    fn rows(self) -> Vec<Part<'a, M>> {
        let list = self;
        let (size, font) = (
            standard::text(scale::TEXT_BASE),
            look::with(|look| look.fonts.numbers),
        );
        let number = |at: usize, first: usize| format!("{}.", first + at);
        // The numbers end at one line, so the last one, the widest, says where the words begin.
        let indent = match list.marks {
            Marks::Bullets(_) => INDENT,
            Marks::Numbers(first) => {
                let last = number(list.items.len().saturating_sub(1), first);
                (laid_out(&last, font, size).ceil() + scale::SPACE_1_5).max(INDENT)
            }
        };
        let ink = theme::text_dim();
        let items = list.items.into_iter().enumerate().map(|(at, item)| {
            let mark: Element<'a, M> = match list.marks {
                Marks::Bullets(bullet) => dot(bullet, ink),
                Marks::Numbers(first) => {
                    let words = iced::widget::text(number(at, first))
                        .size(size)
                        .font(font)
                        .line_height(LineHeight::Absolute(item.line.into()))
                        .color(ink);
                    container(words)
                        .align_right(Length::Fill)
                        .padding(Padding::ZERO.right(scale::SPACE_1_5))
                        .into()
                }
            };
            let mark = container(mark).width(indent).center_y(item.line);
            let item = item.into_part();
            Part::new(row![mark, item.content], item.lines)
        });
        items.collect()
    }
}

/// A bullet in `ink`, drawn and not written: a font may have no such sign.
fn dot<'a, M: 'a>(bullet: Bullet, ink: Color) -> Element<'a, M> {
    let radius = match bullet {
        Bullet::None => return Space::new().into(),
        Bullet::Square => 0.0,
        Bullet::Disc | Bullet::Circle => BULLET / 2.0,
    };
    let hollow = bullet == Bullet::Circle;
    crate::snapped::snapped(
        container(Space::new().width(BULLET).height(BULLET)).style(move |_| container::Style {
            background: (!hollow).then_some(ink.into()),
            border: Border {
                color: ink,
                width: if hollow { standard::hair() } else { 0.0 },
                radius: radius.into(),
            },
            ..container::Style::default()
        }),
    )
}
