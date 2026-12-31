//! What lies on a scene that is the ground of a window: the panels and the low plates under a few words.

use std::sync::{Arc, OnceLock};

use iced::{Color, Rectangle};

/// The most plates on a ground: a shader has room for so many.
pub const PLATES: usize = 16;

/// A plate on the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Plate {
    /// All of it.
    pub bounds: Rectangle,
    /// How round its corners are.
    pub radius: f32,
    /// What of it is smoked if it is of glass; the rest is clear.
    pub smoked: Rectangle,
    /// How round the corners of that are.
    pub smoked_radius: f32,
    /// It is a low one under a few words, not a panel.
    pub is_low: bool,
}

/// What lies on the ground. It is known when the window has been drawn, and the ground is drawn first: a shader
/// keeps this and asks it when the card is, in `prepare`. Until then there is nothing.
#[derive(Debug, Clone)]
pub struct Lying(Option<Arc<OnceLock<Lain>>>);

impl Lying {
    /// For a place that is no ground.
    pub(super) const NOTHING: Self = Self(None);

    pub(super) fn wait() -> Self {
        Self(Some(Arc::default()))
    }

    pub(super) fn is(&self, lain: Lain) {
        if let Some(place) = &self.0 {
            let _ = place.set(lain);
        }
    }

    /// The plates, at most [`PLATES`], in the order they were drawn in.
    pub fn plates(&self) -> impl Iterator<Item = Plate> {
        let lain = self.0.as_ref().and_then(|place| place.get());
        lain.into_iter().flat_map(|lain| {
            lain.plates.iter().flatten().map(|plate| {
                let (smoked, smoked_radius) = lain.smoked(plate);
                Plate {
                    bounds: plate.b,
                    radius: plate.radius,
                    smoked,
                    smoked_radius,
                    is_low: plate.low,
                }
            })
        })
    }
}

/// A plate as it is laid: a panel, or a low one under a few words.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Laid {
    pub(super) b: Rectangle,
    pub(super) radius: f32,
    pub(super) low: bool,
}

/// How wide the clear edge is under a line of words, and at the sides and the foot of a panel.
pub(super) const CLEAR_LOW: f32 = 2.4;
pub(super) const CLEAR_PANEL: f32 = 7.2;

impl Laid {
    /// How wide its clear edge is, logical points: at the sides and the foot, and at the head, where the
    /// keys of a panel are near.
    fn clear(&self) -> [f32; 2] {
        match (self.low, self.b.height) {
            (true, ..=24.0) => [CLEAR_LOW; 2],
            (true, _) => [4.0; 2],
            (false, ..=48.0) => [super::CLEAR_FOOT; 2],
            (false, _) => [CLEAR_PANEL, 3.2],
        }
    }
}

/// What lies on the ground of a window.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Lain {
    pub(super) all: Rectangle,
    /// The colour of its smoked glass, if the panels on it are of glass.
    pub(super) glass: Option<Color>,
    pub(super) plates: [Option<Laid>; PLATES],
    /// The empty foot of a panel: it is clear glass all over.
    pub(super) foot: Option<Rectangle>,
}

impl Lain {
    pub(super) const fn on(all: Rectangle, glass: Option<Color>) -> Self {
        Self {
            all,
            glass,
            plates: [None; PLATES],
            foot: None,
        }
    }

    /// What is smoked in a plate of glass, and how round it is.
    pub(super) fn smoked(&self, plate: &Laid) -> (Rectangle, f32) {
        let b = plate.b;
        let [side, head] = plate.clear();
        let foot = self.foot.filter(|foot| b.contains(foot.center()));
        let end = foot.map_or(b.y + b.height - side, |foot| foot.y);
        let inside = Rectangle {
            x: b.x + side,
            y: b.y + head,
            width: (b.width - 2.0 * side).max(0.0),
            height: (end - b.y - head).max(0.0),
        };
        (inside, (plate.radius - side).max(4.0))
    }
}

/// How much of the colour of a panel is left in smoked glass, and the light of the ground in it.
const SMOKE: f32 = 0.58;
const THROUGH: [f32; 3] = [0.011, 0.0095, 0.009];

/// Smoked glass in a panel of the colour `panel`.
pub(crate) fn smoke(panel: Color) -> Color {
    let [r, g, b] = THROUGH;
    Color {
        r: SMOKE * panel.r + r,
        g: SMOKE * panel.g + g,
        b: SMOKE * panel.b + b,
        a: 1.0,
    }
}

#[cfg(test)]
mod tests;
