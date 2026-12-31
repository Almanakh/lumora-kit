//! One chevron for the whole window.
//!
//! - **drawing**: one 90° chevron, a line `STROKE` wide rounded to whole pixels, rounded ends, a box of [`BOX`];
//! - **closed / open**: the same drawing turned by 90° ([`Way::open`]), not another one;
//! - **dropdown**: the same drawing pointing down, in colour t2 ([`drop`]);
//! - **column**: the arrow sits in a [`CELL`] × [`CELL`] cell, centred on the row height;
//!   nesting shifts the cell by [`CELL`].
//!
//! The drawing lives in `icons` (`Glyph::Chevron*`), so the kit's keys with glow and
//! press circle can use it too. It is always drawn at its own size: whatever space you
//! give it, the box is 12 and the line the same (`icons::outline`). The guard test below
//! keeps `Glyph::Chevron*` from being used past this part, and also forbids text
//! arrows "‹ › ⌄ ▾ ▸" in the window's labels.

use iced::widget::canvas::{self, Frame};
use iced::{Color, Element, Point, Rectangle, Vector};

use crate::icon::{self as icons, Icon};

/// Side of the drawing's box, px.
pub const BOX: f32 = 12.0;
/// Arrow cell, px: the drawing is centred; nesting shifts by the same amount.
pub const CELL: f32 = 16.0;
/// Line width before it is rounded to whole pixels of the screen: the line of every icon.
pub(crate) const STROKE: f32 = crate::icon::LINE;

/// Where the arrow points: "closed" and "next" point right, "open" and dropdowns down,
/// "back" left, "collapse upward" up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// Closed, or "next".
    Right,
    /// Open, or a dropdown.
    Down,
    /// Back.
    Left,
    /// Collapse upward.
    Up,
}

impl Way {
    /// "Open / closed" for an expandable row.
    pub fn open(open: bool) -> Self {
        if open { Self::Down } else { Self::Right }
    }

    /// The key that hides or shows a panel at `edge`: one chevron toward where the
    /// panel goes. Shown, it points to the edge (the press hides it there); hidden, it points away
    /// from the edge (the press brings it out). A left panel: ‹ / ›, a right one: › / ‹, a bottom
    /// one: ⌄ / ⌃.
    pub fn panel(edge: Edge, shown: bool) -> Self {
        let toward = match edge {
            Edge::Left => Self::Left,
            Edge::Right => Self::Right,
            Edge::Bottom => Self::Down,
            Edge::Top => Self::Up,
        };
        if shown { toward } else { toward.back() }
    }

    /// The opposite way.
    pub fn back(self) -> Self {
        match self {
            Self::Right => Self::Left,
            Self::Left => Self::Right,
            Self::Down => Self::Up,
            Self::Up => Self::Down,
        }
    }
}

/// The edge of the window a panel lies at ([`Way::panel`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// A panel at the left edge.
    Left,
    /// A panel at the right edge.
    Right,
    /// A panel at the bottom.
    Bottom,
    /// A panel at the top.
    Top,
}

/// The icon of the arrow `way`, for parts that draw icons themselves (the kit's key, a word with an icon).
pub fn glyph(way: Way) -> Icon {
    match way {
        Way::Right => Icon::CHEVRON_RIGHT,
        Way::Down => Icon::CHEVRON_DOWN,
        Way::Left => Icon::CHEVRON_LEFT,
        Way::Up => Icon::CHEVRON_UP,
    }
}

/// The arrow `way` in colour `color` in a [`CELL`] × [`CELL`] cell.
pub fn chevron<'a, M: 'a>(way: Way, color: Color) -> Element<'a, M> {
    icons::view(glyph(way), CELL, color)
}

/// An arrow next to a word ("Details", "‹ Bass", "3 more", a dropdown): the same drawing in a
/// [`BOX`] cell. A word has no column, and the spare margin of the 16 px cell would only spread the row.
pub fn inline<'a, M: 'a>(way: Way, color: Color) -> Element<'a, M> {
    icons::view(glyph(way), BOX, color)
}

/// The arrow of a head whose body opens: right in `shut` when it is shut, down in `opened` when it is
/// open, and turning between them with the body while that moves ([`crate::unfold`]). `cell` is
/// [`CELL`] in a column of arrows and [`BOX`] beside a word.
pub fn turning<'a, M: 'a>(open: bool, cell: f32, shut: Color, opened: Color) -> Element<'a, M> {
    iced::widget::Canvas::new(Turning { open, shut, opened })
        .width(cell)
        .height(cell)
        .into()
}

struct Turning {
    open: bool,
    shut: Color,
    opened: Color,
}

impl<M> canvas::Program<M> for Turning {
    type State = icons::Kept;

    fn draw(
        &self,
        kept: &icons::Kept,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let turn = crate::unfold::turn()
            .unwrap_or(f32::from(u8::from(self.open)))
            .clamp(0.0, 1.0);
        let ink = crate::theme::mix(self.shut, self.opened, turn);
        // At rest these are the two drawings themselves; between them one of them is turned.
        if turn <= 0.0 || turn >= 1.0 {
            return icons::drawn(kept, glyph(Way::open(turn >= 1.0)), ink, renderer, bounds);
        }
        let mut frame = Frame::new(renderer, bounds.size());
        let on_grid = crate::standard::snap_rect(bounds);
        frame.translate(Vector::new(on_grid.x - bounds.x, on_grid.y - bounds.y));
        let place = Rectangle::with_size(bounds.size());
        let angle = turn * std::f32::consts::FRAC_PI_2;
        icons::draw_turned(&mut frame, glyph(Way::Right), place, angle, 1.0, ink);
        vec![frame.into_geometry()]
    }
}

/// Dropdown arrow: pointing down, in colour `color` (usually t2, paler for a disabled list).
pub fn drop<'a, M: 'a>(color: Color) -> Element<'a, M> {
    inline(Way::Down, color)
}

/// A disclosure link "› Details" / "⌄ Details": an arrow before words styled like the kit's link
/// (`kit::parts::link`); a click on the arrow or the words sends `on_press`. Collapsed: arrow
/// right, t3; expanded: down, t2.
pub fn disclosure<'a, M: Clone + 'a>(
    words: &str,
    size: f32,
    open: bool,
    on_press: M,
) -> Element<'a, M> {
    let ink = if open {
        crate::theme::text_dim()
    } else {
        crate::theme::text_faint()
    };
    let face = iced::widget::row![
        inline(Way::open(open), ink),
        crate::parts::link::words(words, size, true),
    ]
    .spacing(crate::standard::scale::SPACE_1)
    .align_y(iced::Alignment::Center);
    let button = iced::widget::button(face)
        .padding(0)
        .style(|theme, status| {
            use crate::parts::link::{link, settled};
            link(theme, settled(status, true))
        })
        .on_press(on_press.clone());
    crate::parts::link::ringed(button, Some(on_press))
}

/// The arrow `way` on someone else's canvas, centred at `center`: the same drawing as [`chevron`]
/// (for canvases that draw it themselves, without a widget).
pub fn draw(frame: &mut Frame, center: Point, way: Way, color: Color) {
    let cell = Rectangle {
        x: center.x - CELL / 2.0,
        y: center.y - CELL / 2.0,
        width: CELL,
        height: CELL,
    };
    icons::draw(frame, glyph(way), cell, color);
}

/// The box of the tall arrow ([`tall`]): it stands alone at the edge of a window, where a press of a
/// whole side is taken.
const TALL_W: f32 = 5.0;
/// See [`TALL_W`].
pub(crate) const TALL_H: f32 = 18.0;

/// The tall arrow at `center`: the chevron of a panel at the side of a window
/// ([`side_key`](super::side_key)). `bend` 1 points right, −1 left, and between them it turns inside out
/// through a straight line, as the panel goes.
pub(crate) fn tall(renderer: &mut iced::Renderer, center: Point, bend: f32, color: Color) {
    use iced::advanced::Renderer as _;
    use iced::advanced::graphics::geometry::Renderer as _;
    // Room for the rounded ends.
    let room = iced::Size::new(TALL_W + 2.0 * BOX, TALL_H + 2.0 * BOX);
    let corner = Vector::new(center.x - room.width / 2.0, center.y - room.height / 2.0);
    renderer.with_translation(corner, |renderer| {
        let mut frame = Frame::new(renderer, room);
        let at = |x: f32, y: f32| Point::new(room.width / 2.0 + x, room.height / 2.0 + y);
        let (x, y) = (TALL_W / 2.0 * bend, TALL_H / 2.0);
        let line = canvas::Path::new(|path| {
            path.move_to(at(-x, -y));
            path.line_to(at(x, 0.0));
            path.line_to(at(-x, y));
        });
        let scale = crate::standard::scale();
        let width = icons::full_line(icons::line_of(STROKE * scale)) / scale;
        frame.stroke(&line, icons::line_stroke(color, width));
        renderer.draw_geometry(frame.into_geometry());
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shown panel's key points to its edge, a hidden one's away from it.
    #[test]
    fn a_panel_key_points_where_the_panel_goes() {
        assert_eq!(Way::panel(Edge::Left, true), Way::Left);
        assert_eq!(Way::panel(Edge::Left, false), Way::Right);
        assert_eq!(Way::panel(Edge::Right, true), Way::Right);
        assert_eq!(Way::panel(Edge::Right, false), Way::Left);
        assert_eq!(Way::panel(Edge::Bottom, true), Way::Down);
        assert_eq!(Way::panel(Edge::Bottom, false), Way::Up);
        assert_eq!(Way::panel(Edge::Top, true), Way::Up);
    }

    fn square(side: f32) -> Rectangle {
        Rectangle {
            x: 0.0,
            y: 0.0,
            width: side,
            height: side,
        }
    }

    /// Points of the arrow `way` drawing in its cell.
    fn points(way: Way) -> Vec<Point> {
        crate::icon::outline(glyph(way), square(CELL))
            .lines
            .iter()
            .flat_map(|line| line.points.iter().copied())
            .collect()
    }

    /// Turning keeps the drawing: each direction is "right" turned around the cell centre by a
    /// quarter turn (clockwise: down, left, up); the 3.5 × 7 drawing fits the 12 box, a 90° angle.
    #[test]
    fn chevrons_are_one_drawing_turned() {
        let c = CELL / 2.0;
        let turn = |p: Point| Point::new(c - (p.y - c), c + (p.x - c));
        let close = |a: &[Point], b: &[Point]| {
            a.len() == b.len()
                && a.iter()
                    .zip(b)
                    .all(|(a, b)| (a.x - b.x).abs() < 1e-4 && (a.y - b.y).abs() < 1e-4)
        };
        let mut was = points(Way::Right);
        for way in [Way::Down, Way::Left, Way::Up] {
            let turned: Vec<Point> = was.iter().copied().map(turn).collect();
            let now = points(way);
            assert!(close(&turned, &now), "{way:?}: {now:?} ≠ {turned:?}");
            was = now;
        }
        let right = points(Way::Right);
        let span = |pick: fn(&Point) -> f32| {
            let values: Vec<f32> = right.iter().map(pick).collect();
            values.iter().copied().fold(f32::MIN, f32::max)
                - values.iter().copied().fold(f32::MAX, f32::min)
        };
        assert_eq!(
            (span(|p| p.x), span(|p| p.y)),
            (3.5, 7.0),
            "drawing 3.5 × 7"
        );
        assert!(span(|p| p.y) <= BOX);
        // 90° angle: the arms are perpendicular.
        let (a, v, b) = (right[0], right[1], right[2]);
        let dot = (a.x - v.x) * (b.x - v.x) + (a.y - v.y) * (b.y - v.y);
        assert!(dot.abs() < 1e-4, "angle is not 90°");
        assert_eq!(Way::open(false), Way::Right);
        assert_eq!(Way::open(true), Way::Down);
    }

    /// Whatever space it gets, the arrow is the same: box 12 and the line of every icon at 11, 16 and
    /// 40; in an odd space it moves whole to the nearest pixel.
    #[test]
    fn a_chevron_keeps_its_size_in_any_place() {
        let at = |side: f32| {
            let outline = crate::icon::outline(Icon::CHEVRON_RIGHT, square(side));
            let points: Vec<Point> = outline
                .lines
                .iter()
                .flat_map(|line| line.points.iter().copied())
                .collect();
            let first = points[0];
            // The slanted line goes through the middles of pixels, which puts the drawing a quarter of
            // a point off the middle; an odd space adds half a pixel.
            let middle = (points[0].x + points[1].x) / 2.0;
            assert!((middle - side / 2.0).abs() <= 0.75, "off the middle");
            let shape: Vec<_> = points.iter().map(|p| *p - first).collect();
            (shape, outline.width)
        };
        let base = at(CELL);
        assert_eq!(base.1, 1.5);
        for side in [11.0, 12.0, 14.0, 40.0] {
            assert_eq!(at(side), base, "space {side}");
        }
    }

    /// Lines of window code without tests: file, line number, text. Test modules (`tests/`,
    /// `tests.rs`, everything after `#[cfg(test)]`) are not taken.
    fn ui_lines() -> Vec<(String, usize, String)> {
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).expect("src folder").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if path.file_name().is_some_and(|name| name != "tests") {
                        walk(&path, out);
                    }
                } else if path.extension().is_some_and(|ext| ext == "rs")
                    && path.file_name().is_some_and(|name| name != "tests.rs")
                {
                    out.push(path);
                }
            }
        }
        // The kit's own sources; the application guards its own the same way.
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        walk(&src, &mut files);
        let mut lines = Vec::new();
        for path in files {
            let name = path
                .strip_prefix(&src)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            let code = std::fs::read_to_string(&path).expect("file");
            for (number, line) in code.lines().enumerate() {
                if line.trim_start().starts_with("#[cfg(test)]") {
                    break;
                }
                lines.push((name.clone(), number + 1, line.to_owned()));
            }
        }
        lines
    }

    /// Text arrows: a label that starts or ends with an arrow ("‹ Bass", "Details ›",
    /// "3 more ›", a lone "›"). An arrow in the middle of a phrase and " › " with spaces around
    /// is a path separator ("Settings › Audio"), not a button: the guard leaves it alone.
    fn text_arrows(line: &str) -> Vec<String> {
        const ARROWS: [char; 9] = ['‹', '›', '⌄', '▾', '▸', '◂', '▴', '❮', '❯'];
        let code = line.split("//").next().unwrap_or("");
        let mut found = Vec::new();
        let mut rest = code;
        while let Some(start) = rest.find('"') {
            let after = &rest[start + 1..];
            let Some(end) = after.find('"') else { break };
            let literal = &after[..end];
            let words = literal.trim();
            let separator = literal.starts_with(' ') && literal.ends_with(' ');
            if !separator && (words.starts_with(ARROWS) || words.ends_with(ARROWS)) {
                found.push(literal.to_owned());
            }
            rest = &after[end + 1..];
        }
        found
    }

    /// Guard: an arrow in the window is this part only. No `Glyph::Chevron*` past it and no
    /// text "‹ › ⌄" in labels.
    #[test]
    fn arrows_go_only_through_the_chevron_part() {
        let mut wrong = Vec::new();
        for (file, number, line) in ui_lines() {
            let own = file == "parts/chevron.rs" || file == "icon.rs";
            let glyph = line.contains("Glyph::Chevron")
                && !line.contains("Glyph::ChevronsRight")
                && !line.contains("Glyph::ChevronsLeft");
            if !own && glyph {
                wrong.push(format!(
                    "{file}:{number}: arrow icon used past the chevron part: {line}"
                ));
            }
            for literal in text_arrows(&line) {
                wrong.push(format!(
                    "{file}:{number}: text arrow \"{literal}\"; use the chevron from `kit::parts::chevron`"
                ));
            }
        }
        assert!(wrong.is_empty(), "one arrow only:\n{}", wrong.join("\n"));
    }

    /// The reverse check: the guard catches what it should and lets a path separator through.
    #[test]
    fn the_guard_catches_text_arrows() {
        for caught in [
            r#"text(format!("‹ {}", track))"#,
            r#"word("Details ›")"#,
            r#"format!("{more} more ›")"#,
            r#"text("›")"#,
            r#"text("Choose ▾")"#,
        ] {
            assert!(!text_arrows(caught).is_empty(), "not caught: {caught}");
        }
        for passed in [
            r#"dim("Off — turn it on in Settings › Audio.")"#,
            r#"parts.join(" › ")"#,
            r#"text("Bass") // ‹ in a comment"#,
        ] {
            assert!(
                text_arrows(passed).is_empty(),
                "caught by mistake: {passed}"
            );
        }
    }
}
