//! The bare places of a window: where they are, what lies in them, and what of them is seen.

use iced::Rectangle;

/// A hole this near to the edge of its plate goes on to it.
const TOUCHES: f32 = 16.0;

/// A rectangle by its edges: left, top, right, bottom, logical points.
pub type Edges = [f32; 4];

fn edges(b: Rectangle) -> Edges {
    [b.x, b.y, b.x + b.width, b.y + b.height]
}

fn holds([left, top, right, bottom]: Edges, [x, y]: [f32; 2]) -> bool {
    x >= left && x < right && y >= top && y < bottom
}

/// An outermost bare place with all that lies in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bare {
    bounds: Rectangle,
    window: Rectangle,
    /// The plates in it and the radius of their corners.
    plates: [Option<(Rectangle, f32)>; Bare::PLATES],
    holes: [Option<(Rectangle, bool)>; Bare::HOLES],
}

impl Bare {
    /// The most plates, holes and pieces there are of a place: a shader has room for so many.
    pub const PLATES: usize = 8;
    /// See [`PLATES`](Self::PLATES).
    pub const HOLES: usize = 6;
    /// See [`PLATES`](Self::PLATES).
    pub const PIECES: usize = 96;

    /// A place that is bare all over.
    pub(super) const fn of(bounds: Rectangle, window: Rectangle) -> Self {
        Self {
            bounds,
            window,
            plates: [None; Self::PLATES],
            holes: [None; Self::HOLES],
        }
    }

    pub(super) fn plate(&mut self, bounds: Rectangle, radius: f32) {
        super::put(&mut self.plates, (bounds, radius));
    }

    pub(super) fn hole(&mut self, bounds: Rectangle, is_foot: bool) {
        super::put(&mut self.holes, (bounds, is_foot));
    }

    /// All of the place.
    pub const fn bounds(&self) -> Rectangle {
        self.bounds
    }

    /// The window it is in.
    pub const fn window(&self) -> Rectangle {
        self.window
    }

    /// The panels that lie over it ([`surface::panel`](crate::parts::surface::panel)) and how round their corners are.
    pub fn plates(&self) -> impl Iterator<Item = (Rectangle, f32)> {
        self.plates.iter().flatten().copied()
    }

    /// What those panels leave empty: it is bare too. One that nearly touches an edge of its panel goes on to it.
    /// `true` — it is the foot of a panel ([`under`](super::under)), not a place inside of one
    /// ([`behind`](super::behind)).
    pub fn holes(&self) -> impl Iterator<Item = (Edges, bool)> {
        self.holes.iter().flatten().map(|(hole, is_foot)| {
            let mut own = edges(*hole);
            let middle = [hole.center_x(), hole.center_y()];
            let mut plates = self.plates().map(|(plate, _)| edges(plate));
            if let Some(plate) = plates.find(|plate| holds(*plate, middle)) {
                for (own, edge) in own.iter_mut().zip(plate) {
                    if (*own - edge).abs() < TOUCHES {
                        *own = edge;
                    }
                }
            }
            (own, *is_foot)
        })
    }

    /// What is bare, cut into at most [`PIECES`](Self::PIECES) rectangles that do not lie over each other. The `edge` of
    /// a plate, so many logical points of it, is bare too: it catches the light.
    pub fn pieces(&self, edge: f32) -> impl Iterator<Item = Edges> {
        let mut out = [[0.0; 4]; Self::PIECES];
        let all = edges(self.bounds);
        let mut xs = Cuts::between(all[0], all[2]);
        let mut ys = Cuts::between(all[1], all[3]);
        let mut cut = |[left, top, right, bottom]: Edges| {
            xs.at(left);
            xs.at(right);
            ys.at(top);
            ys.at(bottom);
        };
        let inside = |plate: Rectangle| edges(plate.shrink(edge));
        for (plate, _) in self.plates() {
            cut(inside(plate));
        }
        for (hole, _) in self.holes() {
            cut(hole);
        }
        let (xs, ys) = (xs.sorted(), ys.sorted());
        let bare = |at: [f32; 2]| {
            self.holes().any(|(hole, _)| holds(hole, at))
                || !self.plates().any(|(plate, _)| holds(inside(plate), at))
        };
        let mut count = 0;
        let mut above = 0..0;
        for y in ys.windows(2) {
            let row = count;
            let mut run: Option<Edges> = None;
            for x in xs.windows(2) {
                let is_bare = bare([(x[0] + x[1]) / 2.0, (y[0] + y[1]) / 2.0]);
                match &mut run {
                    Some(run) if is_bare => run[2] = x[1],
                    None if is_bare => run = Some([x[0], y[0], x[1], y[1]]),
                    _ => {}
                }
                let ends = !is_bare || x[1] >= all[2];
                if let Some(run) = run.take_if(|_| ends) {
                    // One right under the same one above makes it longer.
                    let longer = above
                        .clone()
                        .find(|&i| [out[i][0], out[i][2], out[i][3]] == [run[0], run[2], run[1]]);
                    if let Some(i) = longer {
                        out[i][3] = run[3];
                    } else if count < Self::PIECES {
                        out[count] = run;
                        count += 1;
                    }
                }
            }
            if count > row {
                above = 0..count;
            }
        }
        out.into_iter().take(count)
    }
}

/// Where a side is cut: at most as often as there are edges.
struct Cuts {
    at: [f32; Cuts::MOST],
    count: usize,
    ends: [f32; 2],
}

impl Cuts {
    const MOST: usize = 2 * (Bare::PLATES + Bare::HOLES) + 2;

    fn between(from: f32, to: f32) -> Self {
        let mut cuts = Self {
            at: [0.0; Self::MOST],
            count: 2,
            ends: [from, to],
        };
        cuts.at[..2].copy_from_slice(&[from, to]);
        cuts
    }

    fn at(&mut self, at: f32) {
        if at > self.ends[0] && at < self.ends[1] && self.count < Self::MOST {
            self.at[self.count] = at;
            self.count += 1;
        }
    }

    fn sorted(&mut self) -> &[f32] {
        let cuts = &mut self.at[..self.count];
        cuts.sort_unstable_by(f32::total_cmp);
        cuts
    }
}

#[cfg(test)]
mod tests;
