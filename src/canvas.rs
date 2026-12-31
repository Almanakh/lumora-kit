//! The canvas brush. Canvases — a strip of rows, a grid editor —
//! take whole parts from the kit (a block, a mark), but everything around them they used to draw
//! by hand: four kinds of tips, square ghosts with a 1.0 stroke, capsule scroll thumbs, texts
//! measured by counting letters. The brush is that "around": labels cut with "…" by measurement,
//! one tip, ghosts and lines a screen pixel thick, scroll thumbs and glow — from the token table
//! and the look, the same for every canvas.
//!
//! A canvas starts with [`begin`] (it replaces `standard::canvas_at`): the brush snaps edges to
//! screen pixels from that origin. While a recorder is on (tests only), the brush notes what it
//! drew and where on the window — the canvas frames the look guards read: a canvas text is
//! not a paragraph, so without this the guards could not see it.

pub mod marker;
pub mod minimap;
pub mod sheets;

use std::cell::{Cell, RefCell};

use iced::widget::canvas::{Frame, LineDash, Path, Stroke, Text};
use iced::widget::text::Alignment;
use iced::{Color, Pixels, Point, Rectangle, Size, Vector, alignment};

use super::measure::{self, Face, FontKind};
use super::scheme as look;
use super::standard::{self, CanvasAt};

thread_local! {
    /// Place on the window of the canvas being drawn now ([`begin`]).
    static BOUNDS: Cell<Option<Rectangle>> = const { Cell::new(None) };
    /// What the brush drew while recording ([`recording`]); `None` — not recording.
    static RECORD: RefCell<Option<Vec<Drawn>>> = const { RefCell::new(None) };
    /// Bumped when recording starts: canvas layers built before it hold nothing recorded, so they
    /// are built again ([`epoch`]).
    static EPOCH: Cell<u64> = const { Cell::new(0) };
}

/// A canvas is drawing while this value lives; dropping it restores the previous one.
#[must_use = "the canvas holds only while this value lives: `let _canvas = canvas::begin(bounds);`"]
pub struct Canvas {
    _at: CanvasAt,
    before: Option<Rectangle>,
}

impl Drop for Canvas {
    fn drop(&mut self) {
        BOUNDS.with(|bounds| bounds.set(self.before));
    }
}

/// Start drawing the canvas at `bounds` (its place on the window): the brush snaps to screen
/// pixels from there and notes window places from there.
pub fn begin(bounds: Rectangle) -> Canvas {
    Canvas {
        _at: standard::canvas_at(bounds),
        before: BOUNDS.with(|canvas| canvas.replace(Some(bounds))),
    }
}

/// Generation of canvas layers: a cached layer keyed on it is built again once recording starts.
pub fn epoch() -> u64 {
    EPOCH.with(Cell::get)
}

// ── What was drawn ───────────────────────────────────────────────────────────────────

/// What the brush drew.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(
    not(test),
    allow(dead_code, reason = "read by the look guards in tests")
)]
#[non_exhaustive]
pub enum What {
    /// A text: the words shown (with "…" when cut), its face and ink; `cut` — the words did not
    /// fit their room.
    Label {
        /// The text as shown.
        words: String,
        /// Size and face of the text.
        face: Face,
        /// Color of the text.
        ink: Color,
        /// The words did not fit their room and were cut.
        cut: bool,
    },
    /// The canvas tip and its words.
    Tip {
        /** The text of the tip. */
        words: String,
    },
    /// A ghost: the outline of where something will land, or of a hollow note.
    Ghost,
    /// A scroll thumb.
    Thumb,
    /// A hairline.
    Line,
    /// Glow around a shape.
    Glow,
}

/// One thing the brush drew and its box on the window.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(
    not(test),
    allow(dead_code, reason = "read by the look guards in tests")
)]
#[non_exhaustive]
pub struct Drawn {
    /// What kind of thing it is.
    pub what: What,
    /// Its box on the window.
    pub place: Rectangle,
    /// The canvas it was drawn on, on the window.
    pub canvas: Rectangle,
}

/// Note `what` at `place` (canvas coordinates) — only while recording, and only inside a canvas
/// begun with [`begin`].
fn note(what: impl FnOnce() -> What, place: Rectangle) {
    RECORD.with(|record| {
        let mut record = record.borrow_mut();
        let Some(list) = record.as_mut() else {
            return;
        };
        let Some(canvas) = BOUNDS.with(Cell::get) else {
            return;
        };
        list.push(Drawn {
            what: what(),
            place: place + Vector::new(canvas.x, canvas.y),
            canvas,
        });
    });
}

#[cfg(any(test, feature = "testing"))]
thread_local! {
    /// Draw the words of labels and tips in no ink ([`without_words`]).
    static WORDLESS: Cell<bool> = const { Cell::new(false) };
}

/// `ink` of canvas words — none while [`without_words`] runs.
fn word_ink(ink: Color) -> Color {
    #[cfg(any(test, feature = "testing"))]
    if WORDLESS.with(Cell::get) {
        return Color::TRANSPARENT;
    }
    ink
}

/// Run `draw` with the words of every canvas in no ink: the ground under canvas texts, for the
/// contrast guard. Cached canvas layers are built again before and after.
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn without_words<R>(draw: impl FnOnce() -> R) -> R {
    EPOCH.with(|epoch| epoch.set(epoch.get() + 1));
    WORDLESS.with(|wordless| wordless.set(true));
    let result = draw();
    WORDLESS.with(|wordless| wordless.set(false));
    EPOCH.with(|epoch| epoch.set(epoch.get() + 1));
    result
}

/// Run `draw` with the recorder on: what every canvas drew meanwhile (canvas layers cached before
/// are built again — [`epoch`]).
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn recording<R>(draw: impl FnOnce() -> R) -> (R, Vec<Drawn>) {
    EPOCH.with(|epoch| epoch.set(epoch.get() + 1));
    let before = RECORD.with(|record| record.replace(Some(Vec::new())));
    let result = draw();
    let drawn = RECORD
        .with(|record| record.replace(before))
        .unwrap_or_default();
    (result, drawn)
}

// ── Labels ───────────────────────────────────────────────────────────────────────────────────

/// A text on a canvas: words at a point, in a face and ink; with a room, words that do not fit are
/// cut at the end with "…" by measurement (`text-overflow: ellipsis`), and nothing is drawn when
/// even "…" does not fit.
#[derive(Debug, Clone, Copy)]
pub struct Label<'a> {
    words: &'a str,
    at: Point,
    face: Face,
    ink: Color,
    room: Option<f32>,
    align_x: Alignment,
    align_y: alignment::Vertical,
}

impl<'a> Label<'a> {
    /// `words` with the left edge at `at.x` and the middle at `at.y`.
    pub fn new(words: &'a str, at: Point, face: Face, ink: Color) -> Self {
        Self {
            words,
            at,
            face,
            ink,
            room: None,
            align_x: Alignment::Left,
            align_y: alignment::Vertical::Center,
        }
    }

    /// Width the words may take.
    pub fn room(self, room: f32) -> Self {
        Self {
            room: Some(room),
            ..self
        }
    }

    /// Where `at` is on the text: horizontally and vertically.
    pub fn align(self, align_x: Alignment, align_y: alignment::Vertical) -> Self {
        Self {
            align_x,
            align_y,
            ..self
        }
    }

    /// Draw it; the box of the drawn words, or `None` when nothing fit.
    pub fn draw(self, frame: &mut Frame) -> Option<Rectangle> {
        let fits = self
            .room
            .is_none_or(|room| measure::fits(self.words, room, self.face));
        let shown = if fits {
            Some(self.words.to_owned())
        } else {
            self.room.and_then(|room| cut(self.words, room, self.face))
        };
        let Some(words) = shown else {
            note(
                || What::Label {
                    words: String::new(),
                    face: self.face,
                    ink: self.ink,
                    cut: true,
                },
                Rectangle::new(self.at, Size::ZERO),
            );
            return None;
        };
        let size = Size::new(
            measure::measured(&words, self.face),
            self.face.size * standard::leading(self.face.size),
        );
        let x = match self.align_x {
            Alignment::Center => self.at.x - size.width / 2.0,
            Alignment::Right => self.at.x - size.width,
            _ => self.at.x,
        };
        let y = match self.align_y {
            alignment::Vertical::Top => self.at.y,
            alignment::Vertical::Center => self.at.y - size.height / 2.0,
            alignment::Vertical::Bottom => self.at.y - size.height,
        };
        let place = Rectangle::new(Point::new(x, y), size);
        note(
            || What::Label {
                words: words.clone(),
                face: self.face,
                ink: self.ink,
                cut: !fits,
            },
            place,
        );
        frame.fill_text(Text {
            content: words,
            position: self.at,
            color: word_ink(self.ink),
            size: Pixels(self.face.size),
            font: self.face.kind.font(),
            align_x: self.align_x,
            align_y: self.align_y,
            // The table's leading, not the canvas default 1.2: the drawn line is the box above.
            line_height: standard::line_height(self.face.size),
            ..Text::default()
        });
        Some(place)
    }
}

/// The ellipsis a cut text ends with.
pub(crate) const ELLIPSIS: char = '…';

/// The longest start of `words` that fits `room` with "…" after it; `None` — not even "…" fits.
pub fn cut(words: &str, room: f32, face: Face) -> Option<String> {
    let ends: Vec<usize> = words.char_indices().map(|(at, _)| at).skip(1).collect();
    let with_dots = |end: usize| format!("{}{ELLIPSIS}", words[..end].trim_end());
    // Binary search over char boundaries: a longer start is never narrower.
    let (mut low, mut high) = (0, ends.len());
    while low < high {
        let mid = (low + high).div_ceil(2);
        if measure::fits(&with_dots(ends[mid - 1]), room, face) {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    if low > 0 {
        Some(with_dots(ends[low - 1]))
    } else {
        let dots = ELLIPSIS.to_string();
        measure::fits(&dots, room, face).then_some(dots)
    }
}

// ── The tip ──────────────────────────────────────────────────────────────────────────────────

/// How a word of a tip reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TipWord {
    /// What it is about ("Bass"): quieter.
    Quiet,
    /// The point of the tip ("Vel 96").
    Main,
    /// A number that changes while dragging: figures of one width (mono), so the tip does not
    /// jump.
    Number,
}

/// Size of tip words: the widget tip's (`kit::tip::NAME`).
const TIP_TEXT: f32 = super::tip::NAME;
/// Space between the words of a tip.
const TIP_GAP: f32 = standard::scale::SPACE_1;

fn tip_face(tone: TipWord) -> Face {
    Face {
        size: TIP_TEXT,
        kind: match tone {
            TipWord::Number => FontKind::Mono,
            TipWord::Quiet | TipWord::Main => FontKind::Regular,
        },
    }
}

/// Size of the tip with `words`: the "tip" row of the table (height and side padding).
pub fn tip_size(words: &[(&str, TipWord)]) -> Size {
    let tip = standard::TIP;
    let text: f32 = words
        .iter()
        .map(|(word, tone)| measure::measured(word, tip_face(*tone)))
        .sum();
    let gaps = TIP_GAP * words.len().saturating_sub(1) as f32;
    Size::new(
        tip.pad_left + text + gaps + tip.pad_right + measure::MEASURE_SLACK,
        tip.height,
    )
}

/// Room between a tip and what it is about.
pub(crate) const TIP_AWAY: f32 = standard::scale::SPACE_1;

/// Top-left corner of a tip of `size` about `anchor`: above it, or below when there is no room
/// above; left edge at the anchor's, kept inside `room`.
pub fn tip_place(anchor: Rectangle, size: Size, room: Rectangle) -> Point {
    let above = anchor.y - TIP_AWAY - size.height;
    let y = if above >= room.y {
        above
    } else {
        anchor.y + anchor.height + TIP_AWAY
    };
    let right = room.x + room.width - size.width;
    Point::new(anchor.x.min(right).max(room.x), y)
}

/// The canvas tip with its top-left corner at `at` — the look of the widget tip
/// (`surface::tip_skin`): the "on" ground, a hairline of `hair_strong`, the "tip" radius, words in
/// `t1` (quiet ones in `t2`). The one tip of every canvas (it was four). Returns its box.
pub fn tip(frame: &mut Frame, at: Point, words: &[(&str, TipWord)]) -> Rectangle {
    let shape = standard::snap_canvas(Rectangle::new(at, tip_size(words)));
    let (ground, edge, main, quiet) = look::with(|look| {
        let m = &look.materials;
        (m.on, m.hair_strong, m.t1, m.t2)
    });
    let radius = standard::TIP.live_r();
    frame.fill(&rounded(shape, radius), ground);
    let hair = standard::hair();
    frame.stroke(
        &rounded(inset(shape, hair / 2.0), (radius - hair / 2.0).max(0.0)),
        Stroke::default().with_color(edge).with_width(hair),
    );
    let mut x = shape.x + standard::TIP.live().pad_left;
    let mid = shape.y + shape.height / 2.0;
    let mut said = Vec::with_capacity(words.len());
    for (word, tone) in words {
        let face = tip_face(*tone);
        frame.fill_text(Text {
            content: (*word).to_owned(),
            position: Point::new(x, mid),
            color: word_ink(if *tone == TipWord::Quiet { quiet } else { main }),
            size: Pixels(face.size),
            font: face.kind.font(),
            align_y: alignment::Vertical::Center,
            line_height: standard::line_height(face.size),
            ..Text::default()
        });
        x += measure::measured(word, face) + TIP_GAP;
        said.push(*word);
    }
    note(
        || What::Tip {
            words: said.join(" "),
        },
        shape,
    );
    shape
}

// ── Ghosts, thumbs, lines, glow ──────────────────────────────────────────────────────────────

/// How a ghost's outline is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum GhostLine {
    /// A screen pixel, solid.
    Hair,
    /// A screen pixel, dashed 4 / 3.
    Dashed,
    /// A thicker dashed line (a trace of the hand, a file being dropped): 1.5, dashed `dash`.
    Bold(&'static [f32]),
    /// The line of the selection ([`chosen::LINE_W`](crate::chosen::LINE_W)), solid.
    Chosen,
}

/// Weight of [`GhostLine::Bold`].
const BOLD: f32 = 1.5;
/// The dash of what is not here yet: where something will land, what is still to sound
/// ([`GhostLine::Dashed`], [`dashed`]).
pub const DASH: [f32; 2] = [4.0, 3.0];
/// The short dash of a scale: a threshold, a zero line, a mark over a curve ([`dashed`]).
pub const DASH_SCALE: [f32; 2] = [2.0, 3.0];

/// A dashed stroke `width` thick in `ink` for a line of any shape: `dash` is [`DASH`] or
/// [`DASH_SCALE`], points of ink and of gap. An outline is [`ghost`].
///
/// A level or upright line a pixel thick is sharp only with its middle half a pixel in.
pub fn dashed(ink: Color, width: f32, dash: &[f32]) -> Stroke<'_> {
    Stroke {
        line_dash: LineDash {
            segments: dash,
            offset: 0,
        },
        ..Stroke::default().with_color(ink).with_width(width)
    }
}

/// The outline of `shape` in `ink` with corners `radius`, inside its bounds: where something will
/// land, an empty part, a hollow note.
pub fn ghost(frame: &mut Frame, shape: Rectangle, radius: f32, ink: Color, edge: GhostLine) {
    let shape = standard::snap_canvas(shape);
    let (width, dash): (f32, &[f32]) = match edge {
        GhostLine::Hair => (standard::hair(), &[]),
        GhostLine::Dashed => (standard::hair(), &DASH),
        GhostLine::Bold(dash) => (BOLD, dash),
        GhostLine::Chosen => (crate::chosen::LINE_W, &[]),
    };
    let line = inset(shape, width / 2.0);
    if line.width <= 0.0 || line.height <= 0.0 {
        return;
    }
    frame.stroke(
        &rounded(line, (radius - width / 2.0).max(0.0)),
        dashed(ink, width, dash),
    );
    note(|| What::Ghost, shape);
}

/// Fill `shape` on a `screen` (`parts::surface::screen`), both in the coordinates of the frame: what
/// of it falls into a corner of the screen follows that corner, its other corners are square. Away
/// from the corners it is the plain rectangle, to the pixel.
pub fn fill_on_screen(frame: &mut Frame, shape: Rectangle, screen: Rectangle, ink: Color) {
    let Some(shape) = shape.intersection(&screen) else {
        return;
    };
    let radius = super::parts::surface::screen_radius()
        .min(screen.width / 2.0)
        .min(screen.height / 2.0);
    if !corners(screen, radius).any(|(corner, _)| shape.intersects(&corner)) {
        frame.fill_rectangle(shape.position(), shape.size(), ink);
        return;
    }
    let outline = cut_to(round(screen, radius), shape);
    let Some((first, rest)) = outline.split_first() else {
        return;
    };
    let path = Path::new(|path| {
        path.move_to(*first);
        for point in rest {
            path.line_to(*point);
        }
        path.close();
    });
    frame.fill(&path, ink);
}

/// The four corner squares of `shape`, clockwise from the top left, each with the angle its arc
/// starts at.
fn corners(shape: Rectangle, radius: f32) -> impl Iterator<Item = (Rectangle, f32)> {
    let size = Size::new(radius, radius);
    let right = shape.x + shape.width - radius;
    let bottom = shape.y + shape.height - radius;
    [
        (Point::new(shape.x, shape.y), 2.0),
        (Point::new(right, shape.y), 3.0),
        (Point::new(right, bottom), 0.0),
        (Point::new(shape.x, bottom), 1.0),
    ]
    .into_iter()
    .map(move |(at, quarter)| {
        (
            Rectangle::new(at, size),
            quarter * std::f32::consts::FRAC_PI_2,
        )
    })
}

/// The outline of `shape` with corners `radius`, clockwise from the top left.
fn round(shape: Rectangle, radius: f32) -> Vec<Point> {
    /// Straight pieces of one corner: at a radius of 7 the outline is within a hundredth of a
    /// point of the arc.
    const PIECES: u16 = 16;
    let middle = shape.center();
    corners(shape, radius)
        .flat_map(|(corner, start)| {
            // The arc is drawn round the vertex of the square nearest the middle of the shape.
            let x = if corner.center_x() < middle.x {
                corner.x + radius
            } else {
                corner.x
            };
            let y = if corner.center_y() < middle.y {
                corner.y + radius
            } else {
                corner.y
            };
            (0..=PIECES).map(move |piece| {
                let share = f32::from(piece) / f32::from(PIECES);
                let angle = start + share * std::f32::consts::FRAC_PI_2;
                Point::new(x + radius * angle.cos(), y + radius * angle.sin())
            })
        })
        .collect()
}

/// The part of a convex `outline` inside `shape`: cut by its four sides, one after another.
fn cut_to(outline: Vec<Point>, shape: Rectangle) -> Vec<Point> {
    let (right, bottom) = (shape.x + shape.width, shape.y + shape.height);
    // How far inside a side a point is.
    let sides: [&dyn Fn(Point) -> f32; 4] = [
        &|at| at.x - shape.x,
        &|at| right - at.x,
        &|at| at.y - shape.y,
        &|at| bottom - at.y,
    ];
    sides.into_iter().fold(outline, |outline, inside| {
        let mut kept = Vec::with_capacity(outline.len() + 1);
        for (index, &to) in outline.iter().enumerate() {
            let from = outline[(index + outline.len() - 1) % outline.len()];
            let (was, is) = (inside(from), inside(to));
            if (was < 0.0) != (is < 0.0) {
                kept.push(from + (to - from) * (was / (was - is)));
            }
            if is >= 0.0 {
                kept.push(to);
            }
        }
        kept
    })
}

/// A scroll thumb `shape` in `ink`: corners of a mark (no capsules).
pub fn thumb(frame: &mut Frame, shape: Rectangle, ink: Color) {
    let shape = standard::snap_canvas(shape);
    frame.fill(&rounded(shape, standard::Radius::Mark.live()), ink);
    note(|| What::Thumb, shape);
}

/// A horizontal line a screen pixel thick, its middle on `y`, from `x` `width` long.
pub fn hline(frame: &mut Frame, x: f32, width: f32, y: f32, ink: Color) {
    line(frame, hline_box(x, width, y), ink);
}

/// A vertical line a screen pixel thick, its middle on `x`, from `y` `height` long.
pub fn vline(frame: &mut Frame, x: f32, y: f32, height: f32, ink: Color) {
    line(frame, vline_box(x, y, height), ink);
}

/// Box of a horizontal line with its middle on `y`: on a begun canvas one screen pixel thick on
/// screen pixels (`hair`), elsewhere a point thick on whole points (the old rule of
/// `roll::hline`, which canvases outside the brush still use).
pub fn hline_box(x: f32, width: f32, y: f32) -> Rectangle {
    if BOUNDS.with(Cell::get).is_none() {
        return Rectangle::new(Point::new(x, (y - 0.5).round()), Size::new(width, 1.0));
    }
    let hair = standard::hair();
    let snapped = standard::snap_canvas(Rectangle::new(
        Point::new(x, y - hair / 2.0),
        Size::new(width, hair),
    ));
    Rectangle {
        height: hair,
        ..snapped
    }
}

/// Box of a vertical line with its middle on `x` — as [`hline_box`].
pub fn vline_box(x: f32, y: f32, height: f32) -> Rectangle {
    if BOUNDS.with(Cell::get).is_none() {
        return Rectangle::new(Point::new((x - 0.5).round(), y), Size::new(1.0, height));
    }
    let hair = standard::hair();
    let snapped = standard::snap_canvas(Rectangle::new(
        Point::new(x - hair / 2.0, y),
        Size::new(hair, height),
    ));
    Rectangle {
        width: hair,
        ..snapped
    }
}

/// A line `shape` (already on screen pixels).
fn line(frame: &mut Frame, shape: Rectangle, ink: Color) {
    frame.fill_rectangle(shape.position(), shape.size(), ink);
    note(|| What::Line, shape);
}

/// Glow `blur` wide around `shape` (corners `radius`) in `colour` — the light service's
/// (`kit::light::rect_glow`) on the snapped shape, so the glow sits on the body it lights.
pub fn glow(frame: &mut Frame, shape: Rectangle, radius: f32, blur: f32, colour: Color) {
    let shape = standard::snap_canvas(shape);
    super::light::rect_glow(frame, shape, radius, blur, colour);
    note(|| What::Glow, shape);
}

pub(crate) fn rounded(shape: Rectangle, radius: f32) -> Path {
    Path::rounded_rectangle(shape.position(), shape.size(), radius.into())
}

fn inset(shape: Rectangle, by: f32) -> Rectangle {
    Rectangle::new(
        Point::new(shape.x + by, shape.y + by),
        Size::new(
            (shape.width - 2.0 * by).max(0.0),
            (shape.height - 2.0 * by).max(0.0),
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn renderer() -> iced::Renderer {
        use iced_test::core::renderer::Headless as _;
        iced_test::futures::futures::executor::block_on(iced_test::renderer::Renderer::new(
            iced::Font::DEFAULT,
            Pixels(11.0),
            Some("tiny-skia"),
        ))
        .expect("tiny-skia")
    }

    const FACE: Face = Face {
        size: 11.0,
        kind: FontKind::Regular,
    };

    /// Whatever `shape` is, [`fill_on_screen`] leaves of it exactly what the round screen holds: a
    /// strip thinner than the corner and a shape that begins inside the corner too. Away from the
    /// corners it is the plain rectangle.
    #[test]
    fn a_fill_follows_the_corner_of_its_screen() {
        const ROOM: Size = Size::new(60.0, 40.0);
        const SCALE: f32 = 4.0;
        let screen = Rectangle::new(Point::new(5.0, 5.0), Size::new(50.0, 30.0));
        type Draw = Box<dyn Fn(&mut Frame)>;
        struct Drawing(Draw);
        impl iced::widget::canvas::Program<()> for Drawing {
            type State = ();
            fn draw(
                &self,
                (): &(),
                renderer: &iced::Renderer,
                _theme: &iced::Theme,
                bounds: Rectangle,
                _cursor: iced::mouse::Cursor,
            ) -> Vec<iced::widget::canvas::Geometry> {
                let mut frame = Frame::new(renderer, bounds.size());
                frame.fill_rectangle(Point::ORIGIN, bounds.size(), Color::BLACK);
                (self.0)(&mut frame);
                vec![frame.into_geometry()]
            }
        }
        let drawn = |draw: Draw| -> Vec<u8> {
            let view = iced::widget::canvas::Canvas::new(Drawing(draw))
                .width(ROOM.width)
                .height(ROOM.height);
            let view: iced::Element<'_, ()> = view.into();
            crate::testing::pixels(view, ROOM, SCALE)
                .chunks(4)
                .map(|pixel| pixel[0])
                .collect()
        };
        let whole = drawn(Box::new(move |frame| {
            let radius = crate::parts::surface::screen_radius();
            frame.fill(&rounded(screen, radius), Color::WHITE);
        }));
        let at = |x: f32, y: f32, width: f32, height: f32| {
            Rectangle::new(Point::new(x, y), Size::new(width, height))
        };
        for shape in [
            screen,
            at(0.0, 0.0, 60.0, 40.0),
            at(5.0, 5.0, 50.0, 2.0),
            at(5.0, 33.0, 50.0, 2.0),
            at(5.0, 5.0, 3.0, 30.0),
            at(6.0, 6.0, 20.0, 20.0),
            at(40.0, 20.0, 15.0, 15.0),
            at(5.0, 14.0, 50.0, 10.0),
            at(14.0, 5.0, 30.0, 30.0),
        ] {
            let got = drawn(Box::new(move |frame| {
                fill_on_screen(frame, shape, screen, Color::WHITE);
            }));
            let width = (ROOM.width * SCALE) as usize;
            for (index, (&got, &whole)) in got.iter().zip(&whole).enumerate() {
                let spot = Point::new(
                    ((index % width) as f32 + 0.5) / SCALE,
                    ((index / width) as f32 + 0.5) / SCALE,
                );
                let want = if shape.contains(spot) { whole } else { 0 };
                // A quarter of a device pixel: the renderer counts coverage in coarse steps.
                assert!(
                    got.abs_diff(want) <= 64,
                    "{shape:?} at {spot:?}: {got}, not {want}"
                );
            }
        }
        // Off the pixel grid, away from the corners: the same as a plain fill.
        let shape = at(14.3, 5.0, 20.45, 30.0);
        assert_eq!(
            drawn(Box::new(move |frame| {
                fill_on_screen(frame, shape, screen, Color::WHITE);
            })),
            drawn(Box::new(move |frame| {
                frame.fill_rectangle(shape.position(), shape.size(), Color::WHITE);
            })),
        );
    }

    /// Along a level line a dash is its points of ink, then its points of gap, over and over.
    #[test]
    fn a_dashed_line_has_ink_and_gaps_of_its_dash() {
        struct Line([f32; 2]);
        impl iced::widget::canvas::Program<()> for Line {
            type State = ();
            fn draw(
                &self,
                (): &(),
                renderer: &iced::Renderer,
                _theme: &iced::Theme,
                bounds: Rectangle,
                _cursor: iced::mouse::Cursor,
            ) -> Vec<iced::widget::canvas::Geometry> {
                let mut frame = Frame::new(renderer, bounds.size());
                frame.fill_rectangle(Point::ORIGIN, bounds.size(), Color::BLACK);
                frame.stroke(
                    &Path::line(Point::new(0.0, 1.5), Point::new(bounds.width, 1.5)),
                    dashed(Color::WHITE, 1.0, &self.0),
                );
                vec![frame.into_geometry()]
            }
        }
        for dash in [DASH, DASH_SCALE] {
            let view = iced::widget::canvas(Line(dash)).width(28.0).height(3.0);
            let rgba = crate::testing::pixels::<()>(view.into(), Size::new(28.0, 3.0), 1.0);
            let period = dash[0] + dash[1];
            for x in 0..28_u8 {
                let lit = rgba[(28 + usize::from(x)) * 4] > 128;
                assert_eq!(lit, f32::from(x) % period < dash[0], "{dash:?}, x {x}");
            }
        }
    }

    #[test]
    fn a_long_text_is_cut_at_the_end_with_dots_and_fits() {
        let words = "Warm Analog Pad With Slow Attack";
        let room = measure::measured(words, FACE) / 2.0;
        let short = cut(words, room, FACE).expect("half the room holds a start");
        assert!(short.ends_with(ELLIPSIS), "{short}");
        assert!(
            words.starts_with(short.trim_end_matches(ELLIPSIS)),
            "{short}"
        );
        assert!(measure::fits(&short, room, FACE), "{short} in {room}");
        // One letter more would not fit: the start is the longest.
        let more = &words[..short.trim_end_matches(ELLIPSIS).len() + 1];
        assert!(!measure::fits(&format!("{more}{ELLIPSIS}"), room, FACE));
        assert_eq!(cut(words, 1.0, FACE), None, "not even the dots fit");
    }

    #[test]
    fn the_brush_notes_what_it_drew_on_the_window_only_while_recording() {
        let renderer = renderer();
        let bounds = Rectangle::new(Point::new(100.0, 50.0), Size::new(400.0, 300.0));
        let mut frame = Frame::new(&renderer, bounds.size());
        // Not recording: nothing is kept.
        let (_, drawn) = recording(|| ());
        assert!(drawn.is_empty());
        let ((), drawn) = recording(|| {
            let _canvas = begin(bounds);
            Label::new("Bass", Point::new(10.0, 20.0), FACE, Color::WHITE).draw(&mut frame);
            Label::new(
                "Warm Analog Pad",
                Point::new(10.0, 40.0),
                FACE,
                Color::WHITE,
            )
            .room(30.0)
            .draw(&mut frame);
            tip(
                &mut frame,
                Point::new(5.0, 5.0),
                &[("Vel", TipWord::Quiet), ("96", TipWord::Number)],
            );
        });
        // Outside a canvas the brush notes nothing.
        let ((), outside) = recording(|| {
            Label::new("Bass", Point::ORIGIN, FACE, Color::WHITE).draw(&mut frame);
        });
        assert!(outside.is_empty());
        assert_eq!(drawn.len(), 3, "{drawn:?}");
        let What::Label { words, cut, .. } = &drawn[0].what else {
            panic!("a label first: {drawn:?}");
        };
        assert_eq!((words.as_str(), *cut), ("Bass", false));
        // The place is on the window: the canvas origin is added, the middle is on the point.
        let place = drawn[0].place;
        assert_eq!(place.x, 110.0);
        assert!((place.center_y() - 70.0).abs() < 0.01, "{place:?}");
        assert_eq!(drawn[0].canvas, bounds);
        let What::Label { words, cut, .. } = &drawn[1].what else {
            panic!("a label second: {drawn:?}");
        };
        assert!(*cut && words.ends_with(ELLIPSIS), "{words}");
        assert!(drawn[1].place.width <= 30.0, "{:?}", drawn[1].place);
        assert_eq!(
            drawn[2].what,
            What::Tip {
                words: "Vel 96".to_owned()
            }
        );
        assert_eq!(drawn[2].place.height, standard::TIP.live().height);
    }

    #[test]
    fn a_tip_goes_above_what_it_is_about_and_below_when_there_is_no_room() {
        let room = Rectangle::new(Point::new(0.0, 0.0), Size::new(200.0, 200.0));
        let size = Size::new(50.0, standard::TIP.live().height);
        let note = Rectangle::new(Point::new(40.0, 100.0), Size::new(20.0, 10.0));
        let above = tip_place(note, size, room);
        assert_eq!(above, Point::new(40.0, 100.0 - TIP_AWAY - size.height));
        let top = Rectangle { y: 2.0, ..note };
        assert_eq!(tip_place(top, size, room).y, 12.0 + TIP_AWAY);
        // At the right edge the tip moves left to stay inside.
        let edge = Rectangle { x: 190.0, ..note };
        assert_eq!(tip_place(edge, size, room).x, 150.0);
    }

    #[test]
    fn a_tip_is_the_tip_row_of_the_table() {
        let one = tip_size(&[("Vel 96", TipWord::Main)]);
        let two = tip_size(&[("Bass", TipWord::Quiet), ("64", TipWord::Number)]);
        assert_eq!(one.height, standard::TIP.live().height);
        assert_eq!(two.height, standard::TIP.live().height);
        let words = measure::measured("Vel 96", tip_face(TipWord::Main));
        assert_eq!(
            one.width,
            standard::TIP.live().pad_left
                + words
                + standard::TIP.live().pad_right
                + measure::MEASURE_SLACK
        );
    }
}
