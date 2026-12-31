//! How a panel that is not the active one goes dimmer: every spot of it toward its own ground.
//!
//! The plate fades toward the window it lies on. A display sunk into it, a card, a list with a ground
//! of its own each fade toward the ground they are painted with, so a near black display on a light
//! plate stays black: one veil over the whole panel would turn it grey. Only what is on the ground
//! gets quieter. A list that is the plate itself under its veil fades with the plate.
//!
//! While a panel draws its content, the places in it ([`crate::scheme::lying`]) say where they lie
//! ([`note`]); then the panel lays its veil in pieces ([`veil`]). The pieces of two neighbours meet
//! on the pixel grid and share the pixels of a round corner between them, so there is no seam.
//! A palette without places of its own ([`crate::scheme::Palette::places`]) has one veil over the
//! whole panel. What keeps its own light ([`crate::scheme::Scope::lit`]) is left out of either.

use std::cell::RefCell;
use std::rc::Rc;

use iced::advanced::Renderer as _;
use iced::advanced::renderer::Quad;
use iced::{Color, Rectangle, Vector};

/// A spot of a panel with a ground of its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Spot {
    /// The spot, in the coordinates of the window.
    pub(crate) area: Rectangle,
    /// Its corners.
    pub(crate) radius: f32,
    /// The part of the window it shows in.
    pub(crate) seen: Rectangle,
    /// What it fades toward.
    pub(crate) ground: Color,
}

/// The ground of a spot with no veil on it.
pub(crate) const NO_VEIL: Color = Color::TRANSPARENT;

/// The spots noted while one panel draws, the outer before the inner, and how far what is drawn
/// now is scrolled.
#[derive(Default)]
struct Gathering {
    spots: Vec<Spot>,
    scrolled: Vector,
}

thread_local! {
    static OPEN: RefCell<Option<Gathering>> = const { RefCell::new(None) };
}

/// The spots `draw` notes.
pub(crate) fn gather(draw: impl FnOnce()) -> Vec<Spot> {
    let outer = OPEN.with(|open| open.replace(Some(Gathering::default())));
    draw();
    OPEN.with(|open| open.replace(outer))
        .map(|gathering| gathering.spots)
        .unwrap_or_default()
}

/// Notes a spot at `area` of the layout, of which `viewport` shows.
pub(crate) fn note(area: Rectangle, radius: f32, viewport: &Rectangle, ground: Color) {
    OPEN.with(|open| {
        if let Some(open) = open.borrow_mut().as_mut()
            && let Some(seen) = area.intersection(viewport)
        {
            open.spots.push(Spot {
                area: area - open.scrolled,
                radius,
                seen: seen - open.scrolled,
                ground,
            });
        }
    });
}

/// `draw` paints content scrolled by `offset`: iced moves the picture, the layout stays.
pub(crate) fn scrolled(offset: Vector, draw: impl FnOnce()) {
    let shift = |by: Vector| {
        OPEN.with(|open| {
            if let Some(open) = open.borrow_mut().as_mut() {
                open.scrolled += by;
            }
        });
    };
    shift(offset);
    draw();
    shift(offset * -1.0);
}

/// Lays the veil of strength `dim` over the panel `plate` and the `spots` on it.
pub(crate) fn veil(
    renderer: &mut iced::Renderer,
    plate: Spot,
    spots: &[Spot],
    dim: f32,
    scale: f32,
) {
    let shapes: Vec<Shape> = std::iter::once(&plate)
        .chain(spots)
        .map(|spot| Shape::of(spot, scale))
        .collect();
    let cut = cut(shapes);
    for &([x0, y0, x1, y1], shape, share) in cut.iter() {
        let ground = if shape == 0 {
            plate.ground
        } else {
            spots[shape - 1].ground
        };
        renderer.fill_quad(
            Quad {
                bounds: Rectangle {
                    x: x0 as f32 / scale,
                    y: y0 as f32 / scale,
                    width: (x1 - x0) as f32 / scale,
                    height: (y1 - y0) as f32 / scale,
                },
                ..Quad::default()
            },
            ground.scale_alpha(dim * share),
        );
    }
}

/// A rectangle of the veil: its left, top, right and bottom, the number of the shape it belongs to and
/// the share of it.
type Piece = ([i32; 4], usize, f32);

/// A panel with its places, and the pieces it was cut into.
type Cut = (Vec<Shape>, Rc<[Piece]>);

/// How many panels' cuts a thread keeps: more than a window shows dimmed at once.
const CUTS: usize = 12;

thread_local! {
    /// The cuts made lately, the latest first. A panel lies still from frame to frame.
    static CUT: RefCell<Vec<Cut>> = const { RefCell::new(Vec::new()) };
}

/// The [`pieces`] of `shapes`: those cut before for the very same shapes, or cut now.
fn cut(shapes: Vec<Shape>) -> Rc<[Piece]> {
    CUT.with(|kept| {
        let mut kept = kept.borrow_mut();
        let found = match kept.iter().position(|(held, _)| *held == shapes) {
            Some(at) => kept.remove(at),
            None => {
                let mut out = Vec::new();
                pieces(&shapes, |area, shape, share| out.push((area, shape, share)));
                (shapes, out.into())
            }
        };
        let cut = Rc::clone(&found.1);
        kept.insert(0, found);
        kept.truncate(CUTS);
        cut
    })
}

/// A spot in device pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Shape {
    /// Left, top, right, bottom.
    area: [i32; 4],
    seen: [i32; 4],
    radius: f32,
}

impl Shape {
    fn of(spot: &Spot, scale: f32) -> Self {
        let pixels = |r: Rectangle| {
            [r.x, r.y, r.x + r.width, r.y + r.height].map(|edge| (edge * scale).round() as i32)
        };
        let area = pixels(spot.area);
        let side = (area[2] - area[0]).min(area[3] - area[1]).max(0);
        Self {
            area,
            seen: pixels(spot.seen),
            radius: (spot.radius * scale).min(side as f32 / 2.0),
        }
    }

    /// How many rows and columns a corner takes.
    fn corner(&self) -> i32 {
        self.radius.ceil() as i32
    }

    /// How much of the pixel the shape covers.
    fn covers(&self, x: i32, y: i32) -> f32 {
        let within = |[x0, y0, x1, y1]: [i32; 4]| x >= x0 && x < x1 && y >= y0 && y < y1;
        if !within(self.area) || !within(self.seen) {
            return 0.0;
        }
        // How far the middle of the pixel is past the centre of the nearest corner.
        let past = |at: i32, from: i32, to: i32| {
            let at = at as f32 + 0.5;
            (from as f32 + self.radius - at)
                .max(at - (to as f32 - self.radius))
                .max(0.0)
        };
        let [x0, y0, x1, y1] = self.area;
        let (dx, dy) = (past(x, x0, x1), past(y, y0, y1));
        if dx > 0.0 && dy > 0.0 {
            (self.radius + 0.5 - dx.hypot(dy)).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// The edges along one axis (0 — across, 1 — down) where the cover may change: the sides, and
    /// every pixel of the corners when they are in play.
    fn edges(&self, axis: usize, corners: bool, into: &mut Vec<i32>) {
        let (from, to) = (self.area[axis], self.area[axis + 2]);
        into.extend([from, to, self.seen[axis], self.seen[axis + 2]]);
        if corners {
            let corner = self.corner();
            into.extend((from..=from + corner).chain(to - corner..=to));
        }
    }

    /// Whether the row goes through a corner.
    fn round_at(&self, y: i32) -> bool {
        y < self.area[1] + self.corner() || y >= self.area[3] - self.corner()
    }
}

/// Edges sorted, without repeats, inside `from..=to`.
fn sorted(edges: &mut Vec<i32>, from: i32, to: i32) {
    edges.retain(|edge| (from..=to).contains(edge));
    edges.sort_unstable();
    edges.dedup();
}

/// Cuts the first of `shapes` into rectangles of device pixels, each belonging to the topmost shape
/// there — a later one lies over an earlier one; `each` gets the rectangle, the number of the shape
/// and the share of it. In a pixel two shapes share the shares add up to the whole.
fn pieces(shapes: &[Shape], mut each: impl FnMut([i32; 4], usize, f32)) {
    let Some(first) = shapes.first() else {
        return;
    };
    let [left, top, right, bottom] = first.area;
    let mut rows = Vec::new();
    for shape in shapes {
        shape.edges(1, true, &mut rows);
    }
    sorted(&mut rows, top, bottom);
    let mut columns = Vec::new();
    // Rectangles of this row that wait for a neighbour of the same share, one for each shape.
    let mut open: Vec<Option<(i32, i32, f32)>> = vec![None; shapes.len()];
    for row in rows.windows(2) {
        let (y0, y1) = (row[0], row[1]);
        columns.clear();
        for shape in shapes {
            if y0 >= shape.area[1] && y0 < shape.area[3] {
                shape.edges(0, shape.round_at(y0), &mut columns);
            }
        }
        sorted(&mut columns, left, right);
        for column in columns.windows(2) {
            let (x0, x1) = (column[0], column[1]);
            let mut rest = 1.0;
            for (number, shape) in shapes.iter().enumerate().rev() {
                let share = rest * shape.covers(x0, y0);
                rest -= share;
                let waits = &mut open[number];
                match waits {
                    Some((_, to, held)) if *held == share => *to = x1,
                    _ => {
                        if let Some((from, to, held)) = waits.take() {
                            each([from, y0, to, y1], number, held);
                        }
                        if share > 0.0 {
                            *waits = Some((x0, x1, share));
                        }
                    }
                }
            }
        }
        for (number, waits) in open.iter_mut().enumerate() {
            if let Some((from, to, held)) = waits.take() {
                each([from, y0, to, y1], number, held);
            }
        }
    }
}

#[cfg(test)]
mod tests;
