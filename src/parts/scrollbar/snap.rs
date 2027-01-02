//! Where a view comes to rest: at the start, in the middle or at the end of a thing in it.

use std::time::Duration;

use super::Axis;
use iced::{Rectangle, Size, Vector};

/// Where a thing stands in the view when the view has stopped (`scroll-snap-align`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Snap {
    /// It begins where the view does.
    Start,
    /// It is in the middle.
    Center,
    /// It ends where the view does.
    End,
}

/// A view that sent nothing for so long has stopped: the pieces of a touchpad come closer together.
pub(super) const QUIET: Duration = Duration::from_millis(120);

/// A view that may also stop between two things is drawn to one from this share of its length.
const NEAR: f32 = 1.0 / 3.0;

/// How a view stops.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Rule {
    pub snap: Snap,
    /// Only where a thing is near anyway (`proximity`), else always (`mandatory`).
    pub near: bool,
}

/// The way of a view along one axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Way {
    /// How long the view is, and how far it can go.
    pub view: f32,
    pub end: f32,
    /// Where it was sent, and from where if a notch sent it: a notch goes to the next thing at the least.
    pub to: f32,
    pub from: Option<f32>,
}

impl Rule {
    /// The places a thing from `start`, `size` long, holds the view at. A thing longer than the view has more
    /// than one: the view may stop anywhere inside it, or its middle could not be read.
    fn places(self, way: Way, start: f32, size: f32) -> (f32, f32) {
        let inside = |at: f32| at.clamp(0.0, way.end.max(0.0));
        if size > way.view {
            return (inside(start), inside(start + size - way.view));
        }
        let at = match self.snap {
            Snap::Start => start,
            Snap::Center => start + (size - way.view) / 2.0,
            Snap::End => start + size - way.view,
        };
        (inside(at), inside(at))
    }

    /// Where the view stops, and at which of `things` (start and size along the way).
    pub fn stop(self, way: Way, things: &[(f32, f32)]) -> (f32, Option<usize>) {
        let nearest = |ahead: Option<f32>| {
            (things.iter().enumerate())
                .filter_map(|(at, (start, size))| {
                    let (mut first, mut last) = self.places(way, *start, *size);
                    // Of a notch only what lies further on; half a point is a rounding.
                    match ahead {
                        Some(from) if way.to > from => first = first.max(from + 0.5),
                        Some(from) => last = last.min(from - 0.5),
                        None => {}
                    }
                    (first <= last).then(|| (way.to.clamp(first, last), at))
                })
                .min_by(|(a, _), (b, _)| (a - way.to).abs().total_cmp(&(b - way.to).abs()))
        };
        let from = way.from.filter(|from| *from != way.to);
        match nearest(from).or_else(|| nearest(None)) {
            Some((place, at)) if !self.near || (place - way.to).abs() <= way.view * NEAR => {
                (place, Some(at))
            }
            _ => (way.to, None),
        }
    }
}

/// The things of a view along `axis`, by their places in the content that begins at `content`.
pub(super) fn things(
    axis: Axis,
    content: Rectangle,
    things: impl Iterator<Item = Rectangle>,
) -> Vec<(f32, f32)> {
    things
        .map(|thing| {
            let start = axis.pick(thing.position() - content.position());
            (start, axis.len(thing.size()))
        })
        .collect()
}

/// What a view that stops at its things remembers.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Rest {
    /// The thing the view stands at, for each axis of the bar.
    pub held: [Option<usize>; 2],
    /// It was moved by something that may go on: when it is taken to have stopped.
    pub due: Option<std::time::Instant>,
    /// The sizes of the view and of its content that the place was found for.
    pub sizes: (Size, Size),
}

/// One number for each axis.
pub(super) fn along(axis: Axis, vector: &mut Vector) -> &mut f32 {
    match axis {
        Axis::Vertical => &mut vector.y,
        Axis::Horizontal => &mut vector.x,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: f32 = 100.0;
    const END: f32 = 430.0;

    /// Six things one under the other, 60, 90, 40, 250, 60 and 30 points long.
    fn six() -> Vec<(f32, f32)> {
        let mut start = 0.0;
        [60.0, 90.0, 40.0, 250.0, 60.0, 30.0]
            .map(|size| {
                let thing = (start, size);
                start += size;
                thing
            })
            .to_vec()
    }

    /// Where Chromium stops: `tests/css/snap.cjs` has measured it.
    #[test]
    fn a_view_stops_where_a_browser_does() {
        let measured = include_str!("../../../tests/css/snap.txt");
        assert_eq!(measured.lines().count(), 6);
        for line in measured.lines() {
            let mut words = line.split(' ');
            let snap = match words.next() {
                Some("start") => Snap::Start,
                Some("center") => Snap::Center,
                Some("end") => Snap::End,
                other => panic!("{other:?}"),
            };
            let near = words.next() == Some("proximity");
            let rule = Rule { snap, near };
            for (n, want) in words.enumerate() {
                let want: f32 = want.parse().expect("a number");
                let way = Way {
                    view: VIEW,
                    end: END,
                    to: (n as f32 * 13.0).min(END),
                    from: None,
                };
                let (got, _) = rule.stop(way, &six());
                assert!((got - want).abs() < 0.01, "{line}\nat {}: {got}", way.to);
            }
        }
    }

    /// A notch shorter than half a thing goes to the next one and does not come back.
    #[test]
    fn a_notch_goes_to_the_next_thing() {
        let pages = [(0.0, 300.0), (300.0, 300.0), (600.0, 300.0)];
        let rule = Rule {
            snap: Snap::Start,
            near: false,
        };
        let go = |from: f32, by: f32| {
            let way = Way {
                view: 300.0,
                end: 600.0,
                to: (from + by).clamp(0.0, 600.0),
                from: Some(from),
            };
            rule.stop(way, &pages).0
        };
        assert_eq!(go(0.0, 60.0), 300.0);
        assert_eq!(go(300.0, -60.0), 0.0);
        assert_eq!(go(300.0, 400.0), 600.0);
        assert_eq!(go(600.0, 60.0), 600.0);
        // Inside a thing longer than the view it goes as far as it was sent.
        let long = [(0.0, 900.0), (900.0, 300.0)];
        let way = Way {
            view: 300.0,
            end: 900.0,
            to: 160.0,
            from: Some(100.0),
        };
        assert_eq!(rule.stop(way, &long).0, 160.0);
    }

    /// Nothing to stop at: the view stays where it was sent.
    #[test]
    fn an_empty_view_stops_where_it_is() {
        let rule = Rule {
            snap: Snap::Center,
            near: false,
        };
        let way = Way {
            view: VIEW,
            end: END,
            to: 77.0,
            from: None,
        };
        assert_eq!(rule.stop(way, &[]), (77.0, None));
    }
}
