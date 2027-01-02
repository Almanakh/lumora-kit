//! The widget of a text to be read. iced draws rich text too, but can neither cut it after some lines
//! nor let its words be chosen; both need the lines as they were laid out, so the text is laid out,
//! drawn and heard here.

use std::borrow::Cow;

use iced::advanced::clipboard::{self, Clipboard};
use iced::advanced::graphics::text::cosmic_text::{Affinity, Cursor};
use iced::advanced::graphics::text::{Paragraph, paragraph::shift};
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::text::{Difference, Paragraph as _, Renderer as _, Span, Text};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Shell, mouse};
use iced::widget::text::{Alignment, LineHeight, Shaping, Wrapping, draw_with_shadows};
use iced::{
    Color, Element, Event, Font, Length, Padding, Point, Rectangle, Renderer, Shadow, Size, Theme,
    alignment, keyboard, touch,
};

use crate::measure::laid_out;
use crate::standard::{self, scale};
use crate::{chosen, focus};

use super::hyphens;

/// A text laid out from `spans`; `M` is what its links say.
pub(super) struct Flow<'a, M> {
    pub spans: Vec<Span<'a>>,
    /// The message of every span that is a link.
    pub links: Vec<Option<M>>,
    pub size: f32,
    /// The height of a line, in points.
    pub line: f32,
    pub font: Font,
    pub color: Option<Color>,
    /// Shadows of the letters and of the lines under them, the first on top.
    pub shadows: Vec<Shadow>,
    pub align: Alignment,
    pub wrapping: Wrapping,
    pub width: Length,
    /// At most so many lines.
    pub lines: Option<usize>,
    /// The colour under chosen words, where they may be chosen.
    pub chosen: Option<Color>,
    /// Letters of the first line that are chosen while nothing else is, for a picture.
    pub still: Option<(usize, usize)>,
}

/// How much a drag takes at once: what the press that began it took.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Grain {
    Letter,
    Word,
    Line,
}

/// Words chosen from one place to another; the first is where the mouse went down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Chosen {
    /// What the press took: both ends of it stay chosen while the mouse is dragged.
    from: (Cursor, Cursor),
    to: (Cursor, Cursor),
}

impl Chosen {
    /// The two ends in the order of the text.
    fn ends(&self) -> (Cursor, Cursor) {
        let key = |at: &Cursor| (at.line, at.index);
        let first = std::cmp::min_by_key(self.from.0, self.to.0, key);
        let last = std::cmp::max_by_key(self.from.1, self.to.1, key);
        (first, last)
    }

    /// The same words after the lines of the text `old` were broken elsewhere, as in `new`.
    fn follow(&mut self, old: &Paragraph, new: &Paragraph) {
        let (old, new) = (&old.buffer().lines, &new.buffer().lines);
        let Self { from, to } = self;
        for at in [&mut from.0, &mut from.1, &mut to.0, &mut to.1] {
            if let (Some(old), Some(new)) = (old.get(at.line), new.get(at.line)) {
                at.index = hyphens::moved(old.text(), new.text(), at.index);
            }
        }
    }
}

/// What a text remembers between two frames.
#[derive(Default)]
struct Kept {
    paragraph: Paragraph,
    /// What the paragraph was laid out from.
    spans: Vec<Span<'static>>,
    lines: Option<usize>,
    room: Size,
    chosen: Option<Chosen>,
    drag: Option<Grain>,
    click: Option<mouse::Click>,
    /// The last press was on this text: the keys of a copy are for it.
    active: bool,
    /// The link under the mouse and the one that was pressed.
    over: Option<usize>,
    pressed: Option<usize>,
    /// The keyboard at each span that is a link.
    stops: Vec<focus::State>,
}

/// The words as they were laid out last, if `tree` is that of a text of this file.
pub(in crate::parts) fn words(tree: &Tree) -> Option<&Paragraph> {
    (tree.tag == tree::Tag::of::<Kept>()).then(|| &tree.state.downcast_ref::<Kept>().paragraph)
}

/// A part of one line that belongs to one span.
struct Piece {
    span: usize,
    bounds: Rectangle,
    /// The line its letters stand on.
    baseline: f32,
}

/// The parts of the lines of `paragraph`, span by span.
fn pieces(paragraph: &Paragraph) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    for run in paragraph.buffer().layout_runs() {
        let mut open = false;
        for glyph in run.glyphs {
            match out.last_mut() {
                Some(piece) if open && piece.span == glyph.metadata => {
                    let right = (piece.bounds.x + piece.bounds.width).max(glyph.x + glyph.w);
                    piece.bounds.x = piece.bounds.x.min(glyph.x);
                    piece.bounds.width = right - piece.bounds.x;
                }
                _ => {
                    // A small piece over the line has its plate and its line under it there.
                    let up = shift(paragraph.shifts(), glyph);
                    out.push(Piece {
                        span: glyph.metadata,
                        bounds: Rectangle::new(
                            Point::new(glyph.x, run.line_top - up),
                            Size::new(glyph.w, run.line_height),
                        ),
                        baseline: run.line_y - up,
                    });
                }
            }
            open = true;
        }
    }
    out
}

/// The text of `paragraph` between two places.
fn between(paragraph: &Paragraph, (from, to): (Cursor, Cursor)) -> String {
    let lines = &paragraph.buffer().lines;
    let mut out = String::new();
    for (at, line) in lines.iter().enumerate().take(to.line + 1).skip(from.line) {
        let text = line.text();
        let start = if at == from.line { from.index } else { 0 };
        let end = if at == to.line { to.index } else { text.len() };
        out.push_str(&hyphens::taken(text, start, end));
        if at < to.line {
            out.push('\n');
        }
    }
    out
}

/// What `grain` takes of `paragraph` at `at`.
fn taken(paragraph: &Paragraph, at: Cursor, grain: Grain) -> (Cursor, Cursor) {
    let text = (paragraph.buffer().lines.get(at.line)).map_or("", |line| line.text());
    let place = |index| Cursor::new(at.line, index);
    match grain {
        Grain::Letter => (at, at),
        Grain::Line => (place(0), place(text.len())),
        Grain::Word => {
            let kind = |at: usize, sign: char| {
                if sign.is_alphanumeric() || sign == '_' || hyphens::inside_a_word(text, at) {
                    0
                } else if sign.is_whitespace() {
                    1
                } else {
                    2
                }
            };
            // The sign under the mouse; past the end of the line, the last one.
            let signs = || text.char_indices();
            let under = signs().find(|(place, _)| *place >= at.index);
            let Some(under) = under.or(signs().next_back()) else {
                return (at, at);
            };
            let same = |(at, sign): &(usize, char)| kind(*at, *sign) == kind(under.0, under.1);
            let before = (signs().rev())
                .skip_while(|(place, _)| *place >= at.index)
                .take_while(same)
                .last();
            let after = (signs().skip_while(|(place, _)| *place < at.index))
                .find(|sign| !same(sign))
                .map_or(text.len(), |(place, _)| place);
            (place(before.map_or(at.index, |(at, _)| at)), place(after))
        }
    }
}

impl Piece {
    /// The place of a plate under its letters, which are `size` high. It is as high as the letters with
    /// a little room, not as the line: plates of two lines stay apart.
    fn plate(&self, size: f32, padding: Padding) -> Rectangle {
        let height = size * PLATE;
        let top = self.baseline - size * ABOVE - (height - size) / 2.0;
        Rectangle::new(
            Point::new(self.bounds.x - padding.left, top),
            Size::new(self.bounds.width + padding.x(), height),
        )
    }
}

impl<M> Flow<'_, M> {
    fn text<C>(&self, content: C, bounds: Size) -> Text<C> {
        Text {
            content,
            bounds,
            size: self.size.into(),
            line_height: LineHeight::Absolute(self.line.into()),
            font: self.font,
            align_x: self.align,
            align_y: alignment::Vertical::Top,
            shaping: Shaping::Advanced,
            wrapping: self.wrapping,
        }
    }

    /// The text in `room`, cut after its last line if it has one.
    fn laid(&self, room: Size) -> Paragraph {
        let lay = |spans: &[Span<'_>], height| {
            Paragraph::with_spans(self.text(spans, Size::new(room.width, height)))
        };
        // Of a long text only the lines that may be seen are laid out, and one to know of the rest.
        let seen = self.lines.map(|most| (most as f32 + 1.0) * self.line);
        let broken = self.breaks().then(|| {
            let height = seen.unwrap_or(f32::INFINITY);
            hyphens::put_in(
                &self.spans,
                room.width,
                |spans| {
                    Paragraph::with_spans(Text {
                        align_x: Alignment::Default,
                        ..self.text(spans, Size::new(room.width, height))
                    })
                },
                |span| {
                    let size = span.size.map_or(self.size, |size| size.0);
                    laid_out("-", span.font.unwrap_or(self.font), size)
                },
            )
        });
        let spans = broken.as_deref().unwrap_or(&self.spans);
        let (Some(most), Some(height)) = (self.lines, seen) else {
            return lay(spans, room.height);
        };
        let whole = lay(spans, height);
        let lines = |laid: &Paragraph| laid.buffer().layout_runs().take(most + 1).count();
        if lines(&whole) <= most {
            return whole;
        }
        let Some((start, end)) = last_line(&whole, most) else {
            return whole;
        };
        let full: String = spans.iter().map(|span| span.text.as_ref()).collect();
        let cut = |end: usize| lay(&cut_at(spans, hyphens::before(&full, end)), height);
        // The longest start whose "…" still stands in the last line.
        let places: Vec<usize> = full[start..end]
            .char_indices()
            .map(|(at, _)| start + at)
            .chain([end])
            .collect();
        let fits = places.partition_point(|at| lines(&cut(*at)) <= most);
        cut(places[fits.saturating_sub(1)])
    }

    /// Whether a line may end inside a word with a hyphen.
    fn breaks(&self) -> bool {
        self.wrapping != Wrapping::None && hyphens::any(&self.spans)
    }

    /// What is at `at`, in points of the text: a link.
    fn link(&self, paragraph: &Paragraph, at: Point) -> Option<usize> {
        pieces(paragraph)
            .iter()
            .find(|piece| {
                piece.bounds.contains(at) && self.links.get(piece.span).is_some_and(Option::is_some)
            })
            .map(|piece| piece.span)
    }
}

/// Where the line number `most` of `laid` begins and ends in the whole text.
fn last_line(laid: &Paragraph, most: usize) -> Option<(usize, usize)> {
    let buffer = laid.buffer();
    let run = buffer.layout_runs().nth(most - 1)?;
    let before: usize = (buffer.lines.iter().take(run.line_i))
        .map(|line| line.text().len() + line.ending().as_str().len())
        .sum();
    let start = run.glyphs.iter().map(|glyph| glyph.start).min();
    let end = run.glyphs.iter().map(|glyph| glyph.end).max();
    Some((before + start.unwrap_or(0), before + end.unwrap_or(0)))
}

/// The first `len` bytes of `spans` and "…" in the look of the last of them.
fn cut_at<'s>(spans: &'s [Span<'_>], len: usize) -> Vec<Span<'s>> {
    let mut left = len;
    let mut out = Vec::new();
    for span in spans {
        let text = &span.text[..span.text.len().min(left)];
        left -= text.len();
        let last = left == 0;
        out.push(Span {
            text: if last {
                Cow::Owned(format!("{text}…"))
            } else {
                Cow::Borrowed(text)
            },
            ..span.clone()
        });
        if last {
            break;
        }
    }
    out
}

/// The two edges of a line of ink `width` thick under `y`, on whole pixels of the screen.
fn stroke(x: f32, y: f32, length: f32, width: f32) -> Rectangle {
    let height = standard::snap(width).max(standard::hair());
    Rectangle::new(Point::new(x, standard::snap(y)), Size::new(length, height))
}

impl<M: Clone> Widget<M, Theme, Renderer> for Flow<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let kept = tree.state.downcast_mut::<Kept>();
        layout::sized(limits, self.width, Length::Shrink, |limits| {
            let room = limits.max();
            let said = kept.spans == self.spans;
            // Compared in its own room: the paragraph of a cut text is never as high as the limits.
            let own = kept.paragraph.bounds();
            let same = said
                && kept.lines == self.lines
                && kept.paragraph.compare(self.text((), own)) == Difference::None;
            if !same || (kept.room != room && (self.lines.is_some() || self.breaks())) {
                let laid = self.laid(room);
                if let Some(chosen) = kept.chosen.as_mut().filter(|_| said && self.breaks()) {
                    chosen.follow(&kept.paragraph, &laid);
                }
                kept.paragraph = laid;
            } else if kept.room != room {
                kept.paragraph.resize(room);
            }
            if !said {
                kept.spans = self.spans.iter().cloned().map(Span::to_static).collect();
                kept.chosen = None;
                kept.drag = None;
                kept.over = None;
                kept.pressed = None;
            }
            kept.lines = self.lines;
            kept.room = room;
            kept.paragraph.min_bounds()
        })
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        // A reader of the window has the words that are seen.
        let kept = tree.state.downcast_mut::<Kept>();
        let lines = &kept.paragraph.buffer().lines;
        let words: Vec<_> = (lines.iter())
            .map(|line| hyphens::plain(line.text()))
            .collect();
        operation.text(None, layout.bounds(), &words.join("\n"));
        if self.links.iter().all(Option::is_none) {
            return;
        }
        kept.stops.resize_with(self.links.len(), Default::default);
        let pieces = pieces(&kept.paragraph);
        let origin = layout.position() - Point::ORIGIN;
        for (span, link) in self.links.iter().enumerate() {
            // One that was cut off with the last lines is not there.
            let place = (pieces.iter().filter(|piece| piece.span == span))
                .map(|piece| piece.bounds)
                .reduce(|all, one| all.union(&one));
            if let (Some(_), Some(place)) = (link, place) {
                kept.stops[span].tell(place + origin, operation);
            }
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        let kept = tree.state.downcast_mut::<Kept>();
        let bounds = layout.bounds();
        let inside = cursor.position_in(bounds);
        let links = self.links.iter().any(Option::is_some);
        for (stop, link) in kept.stops.iter_mut().zip(&self.links) {
            if stop.pressed(event)
                && let Some(message) = link.clone()
            {
                shell.publish(message);
                shell.capture_event();
            }
        }
        if links && !matches!(event, Event::Keyboard(_)) {
            kept.over = inside.and_then(|at| self.link(&kept.paragraph, at));
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                let had = kept.chosen.take().is_some();
                kept.active = false;
                if kept.over.is_some() {
                    kept.pressed = kept.over;
                    shell.capture_event();
                } else if let (Some(_), Some(at)) = (self.chosen, inside) {
                    let click = mouse::Click::new(at, mouse::Button::Left, kept.click);
                    let grain = match click.kind() {
                        mouse::click::Kind::Single => Grain::Letter,
                        mouse::click::Kind::Double => Grain::Word,
                        mouse::click::Kind::Triple => Grain::Line,
                    };
                    kept.click = Some(click);
                    kept.active = true;
                    if let Some(at) = kept.paragraph.buffer().hit(at.x, at.y) {
                        let taken = taken(&kept.paragraph, at, grain);
                        kept.drag = Some(grain);
                        kept.chosen = Some(Chosen {
                            from: taken,
                            to: taken,
                        });
                    }
                    shell.capture_event();
                    shell.request_redraw();
                }
                if had {
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                kept.drag = None;
                let pressed = kept.pressed.take();
                if pressed.is_some()
                    && pressed == kept.over
                    && let Some(Some(message)) = pressed.and_then(|at| self.links.get(at))
                {
                    shell.publish(message.clone());
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { position })
            | Event::Touch(touch::Event::FingerMoved { position, .. }) => {
                let (Some(grain), Some(chosen)) = (kept.drag, kept.chosen.as_mut()) else {
                    return;
                };
                let at = crate::pointer::here(cursor, *position) - bounds.position();
                if let Some(at) = kept.paragraph.buffer().hit(at.x, at.y) {
                    let to = taken(&kept.paragraph, at, grain);
                    if chosen.to != to {
                        chosen.to = to;
                        shell.request_redraw();
                    }
                }
                shell.capture_event();
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                physical_key,
                modifiers,
                ..
            }) if kept.active && modifiers.command() => match key.to_latin(*physical_key) {
                Some('c') => {
                    let words = (kept.chosen)
                        .map(|chosen| between(&kept.paragraph, chosen.ends()))
                        .filter(|words| !words.is_empty());
                    if let Some(words) = words {
                        clipboard.write(clipboard::Kind::Standard, words);
                        shell.capture_event();
                    }
                }
                Some('a') => {
                    let lines = &kept.paragraph.buffer().lines;
                    let last = lines.len().saturating_sub(1);
                    let end = lines.last().map_or(0, |line| line.text().len());
                    let all = (Cursor::new(0, 0), Cursor::new(last, end));
                    kept.chosen = Some(Chosen { from: all, to: all });
                    shell.capture_event();
                    shell.request_redraw();
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        let kept = tree.state.downcast_ref::<Kept>();
        if kept.drag.is_some() {
            mouse::Interaction::Text
        } else if !cursor.is_over(layout.bounds()) {
            mouse::Interaction::None
        } else if kept.over.is_some() {
            mouse::Interaction::Pointer
        } else if self.chosen.is_some() {
            mouse::Interaction::Text
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let kept = tree.state.downcast_ref::<Kept>();
        // A letter over the first line or under the last one comes out of the text.
        let raised = kept.paragraph.shifts().iter().map(|by| by.abs());
        let letters = bounds.expand(Padding::from([raised.fold(0.0, f32::max), 0.0]));
        if self.shadows.is_empty() && !letters.intersects(viewport) {
            return;
        }
        let origin = bounds.position() - Point::ORIGIN;
        let ink = self.color.unwrap_or(style.text_color);
        let dressed = (self.spans.iter())
            .any(|span| span.highlight.is_some() || span.underline || span.strikethrough);
        let pieces = if dressed {
            pieces(&kept.paragraph)
        } else {
            Vec::new()
        };
        for piece in &pieces {
            let Some(span) = self.spans.get(piece.span) else {
                continue;
            };
            if let Some(plate) = span.highlight {
                let size = span.size.map_or(self.size, |size| size.0);
                let bounds = piece.plate(size, span.padding);
                renderer.fill_quad(
                    Quad {
                        bounds: standard::snap_rect(bounds + origin),
                        border: plate.border,
                        ..Quad::default()
                    },
                    plate.background,
                );
            }
        }
        let still = (self.still).map(|(from, to)| (Cursor::new(0, from), Cursor::new(0, to)));
        let ends = kept.chosen.map(|chosen| chosen.ends()).or(still);
        if let (Some(fill), Some((mut from, mut to))) = (self.chosen, ends) {
            from.affinity = Affinity::After;
            to.affinity = Affinity::Before;
            for run in kept.paragraph.buffer().layout_runs() {
                let Some((x, width)) = run.highlight(from, to).filter(|(_, width)| *width > 0.0)
                else {
                    continue;
                };
                let bounds = Rectangle::new(
                    Point::new(x, run.line_top),
                    Size::new(width, run.line_height),
                );
                renderer.fill_quad(
                    Quad {
                        bounds: standard::snap_rect(bounds + origin),
                        ..Quad::default()
                    },
                    fill,
                );
            }
        }
        // The letters and the lines under them, in `shade` for a shadow of them.
        let ink = |renderer: &mut Renderer, shade: Option<Color>, viewport: &Rectangle| {
            for piece in &pieces {
                let Some(span) = self.spans.get(piece.span) else {
                    continue;
                };
                let size = span.size.map_or(self.size, |size| size.0);
                let mut line = |down: f32| {
                    let at = piece.bounds.position() + origin;
                    let y = piece.baseline + down * size + origin.y;
                    renderer.fill_quad(
                        Quad {
                            bounds: stroke(at.x, y, piece.bounds.width, size * STROKE),
                            ..Quad::default()
                        },
                        shade.or(span.color).unwrap_or(ink),
                    );
                };
                if span.underline {
                    line(UNDER);
                }
                if span.strikethrough {
                    line(-THROUGH);
                }
            }
            if let Some(clip) = letters.intersection(viewport) {
                let ink = shade.unwrap_or(ink);
                renderer.fill_paragraph(&kept.paragraph, bounds.position(), ink, clip);
            }
        };
        draw_with_shadows(renderer, &self.shadows, bounds, viewport, ink);
        // A link that goes over the end of a line has a ring in each.
        let ringed = |piece: &&Piece| (kept.stops.get(piece.span)).is_some_and(focus::State::ring);
        for piece in pieces.iter().filter(ringed) {
            let size = (self.spans.get(piece.span)).and_then(|span| span.size);
            let room = Padding::from([0.0, scale::SPACE_0_5]);
            let plate = piece.plate(size.map_or(self.size, |size| size.0), room);
            let corner = standard::Radius::Mark.live();
            chosen::paint_focus_ring(renderer, plate + origin, corner);
        }
    }
}

/// In shares of the size of the letters: the height of a plate under some of them, how far over their
/// line the letters go, how thick a line of ink is, how far under the letters it lies and how far
/// over their line it crosses them out.
const PLATE: f32 = 1.3;
const ABOVE: f32 = 0.86;
const STROKE: f32 = 0.07;
const UNDER: f32 = 0.12;
const THROUGH: f32 = 0.27;

impl<'a, M: Clone + 'a> From<Flow<'a, M>> for Element<'a, M> {
    fn from(flow: Flow<'a, M>) -> Self {
        Element::new(flow)
    }
}
