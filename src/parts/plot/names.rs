//! Where the names of the lines of a picture stand: each is read with its own line and with no other.

use iced::{Point, Rectangle, Size, Vector};

use crate::standard::scale::{SPACE_0_5, SPACE_1};

/// The room between a line and its name.
const GAP: f32 = SPACE_1;
/// A name is nearer to its own line than to any other by this much.
const NEARER: f32 = SPACE_0_5;
/// Points of a line are no farther from each other than this: no word slips between two of them.
const STEP: f32 = 2.0;
/// Where along its line a name is tried, the best place first.
const ALONG: [f32; 9] = [0.5, 0.65, 0.35, 0.8, 0.2, 0.58, 0.42, 0.72, 0.28];
/// A line that is shorter than so many of its names has none.
const SHORT: f32 = 1.5;
/// A line that climbs less than this for a point of its way is level: its name stands over or under it.
const LEVEL: f32 = 0.2;

/// A line as it is drawn, in points of the screen ([`dense`]), and the size of its name if it has one. A line
/// that is not there for the eye has no points.
pub(super) struct Named {
    pub line: Vec<Point>,
    pub name: Option<Size>,
}

/// The line through `points` with more of them: [`STEP`] apart at the most.
pub(super) fn dense(points: impl IntoIterator<Item = Point>) -> Vec<Point> {
    let mut all: Vec<Point> = Vec::new();
    for to in points {
        if let Some(from) = all.last().copied() {
            let steps = (from.distance(to) / STEP).ceil().max(1.0);
            let by = (to - from) * (1.0 / steps);
            let mut at = from;
            for _ in 1..steps as u32 {
                at += by;
                all.push(at);
            }
        }
        all.push(to);
    }
    all
}

/// How far `place` is from the line; 0 — the line goes through it.
fn away(line: &[Point], place: Rectangle) -> f32 {
    (line.iter())
        .map(|at| place.distance(*at))
        .fold(f32::INFINITY, f32::min)
}

/// Where the name of the line `own` can stand, the best place first: beside it anywhere along it comes before
/// on it.
fn places(lines: &[Named], own: usize, taken: &[Rectangle], area: Rectangle) -> Vec<Rectangle> {
    let Named {
        line,
        name: Some(name),
    } = &lines[own]
    else {
        return Vec::new();
    };
    let (Some(first), Some(last)) = (line.first(), line.last()) else {
        return Vec::new();
    };
    if (last.x - first.x).abs() < SHORT * name.width {
        return Vec::new();
    }
    let spots = ALONG.map(|share| {
        let n = (share * (line.len() - 1) as f32) as usize;
        let next = (n + 1).min(line.len() - 1);
        (line[n], line[next] - line[n.saturating_sub(1)])
    });
    let (right, left) = (GAP, -GAP - name.width);
    let beside = spots.into_iter().flat_map(|(at, way)| {
        let by = if way.y.abs() < LEVEL * way.x.abs() {
            let middle = -name.width / 2.0;
            [(middle, -GAP - name.height), (middle, GAP)]
        } else if way.y * way.x > 0.0 {
            // It goes down to the right: over it on its right, under it on its left.
            [(right, -name.height), (left, 0.0)]
        } else {
            [(left, -name.height), (right, 0.0)]
        };
        by.map(|(x, y)| (Rectangle::new(at + Vector::new(x, y), *name), false))
    });
    let on_it = spots.into_iter().map(|(at, _)| {
        let corner = at - Vector::new(name.width / 2.0, name.height / 2.0);
        (Rectangle::new(corner, *name), true)
    });
    let stands = |place: &Rectangle, on_it: bool| {
        let to_own = away(line, *place);
        let others = lines.iter().enumerate().filter(|(n, _)| *n != own);
        place.is_within(&area)
            && (on_it || to_own > 0.0)
            && !taken.iter().any(|other| other.intersects(place))
            // Its own line is plainly the nearest one.
            && others.into_iter().all(|(_, other)| away(&other.line, *place) >= to_own + NEARER)
    };
    beside
        .chain(on_it)
        .filter(|(place, on_it)| stands(place, *on_it))
        .map(|(place, _)| place)
        .collect()
}

/// Gives a place to each of the names left in `wanted`, none over another; `false` — there is no such way.
fn seat(wanted: &[(usize, Vec<Rectangle>)], out: &mut Vec<Option<Rectangle>>) -> bool {
    let Some(((own, places), rest)) = wanted.split_first() else {
        return true;
    };
    for place in places {
        if out.iter().flatten().any(|other| other.intersects(place)) {
            continue;
        }
        out[*own] = Some(*place);
        if seat(rest, out) {
            return true;
        }
        out[*own] = None;
    }
    false
}

/// Where the name of each line stands inside `area`, off the places that are `taken`: all of them, or none.
pub(super) fn seats(
    lines: &[Named],
    taken: &[Rectangle],
    area: Rectangle,
) -> Vec<Option<Rectangle>> {
    let named = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.name.is_some());
    let wanted: Vec<_> = named
        .map(|(own, _)| (own, places(lines, own, taken, area)))
        .collect();
    let mut out = vec![None; lines.len()];
    seat(&wanted, &mut out);
    out
}

/// The line through `points` without what lies under its `name`.
pub(super) fn broken(
    points: impl IntoIterator<Item = Point>,
    name: Option<Rectangle>,
) -> Vec<Vec<Point>> {
    let Some(name) = name else {
        return vec![points.into_iter().collect()];
    };
    let gap = Rectangle {
        x: name.x - GAP / 2.0,
        width: name.width + GAP,
        ..name
    };
    (dense(points).split(|at| gap.contains(*at)))
        .filter(|run| run.len() > 1)
        .map(<[Point]>::to_vec)
        .collect()
}
