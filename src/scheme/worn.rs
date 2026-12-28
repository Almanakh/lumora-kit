//! A look in force together with what has been worked out of it.
//!
//! A part asks for its colours on every frame, and many of them are searched for: an ink is moved
//! until it reads on everything it may lie on, a tint until the words on it do. The answer depends on
//! the look and the question alone, so it is kept with the look itself. A look never changes in place:
//! another accent, glow, scale or material is another look, and that one has not been asked anything
//! yet. So there is nothing to clear and no list of reasons to do it.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use iced::Color;

use super::place::Place;
use super::scope::Resolved;
use super::{LOOK, Look};
use crate::style::Asked;

/// A place, and the reference-sheet ink its look was built under.
type At = (Place, Option<[u32; 4]>);

/// A look and the answers found for it.
#[derive(Debug)]
pub(super) struct Worn {
    pub(super) look: Look,
    colours: RefCell<HashMap<Asked, Color>>,
    /// The looks of the places in it; an inner `None` — the place changes nothing here.
    places: RefCell<HashMap<At, Option<Resolved>>>,
}

impl Worn {
    pub(super) fn new(look: Look) -> Rc<Self> {
        Rc::new(Self {
            look,
            colours: RefCell::default(),
            places: RefCell::default(),
        })
    }
}

fn in_force() -> Rc<Worn> {
    LOOK.with(|worn| Rc::clone(&worn.borrow()))
}

/// The answer to `asked` in `look`: the one found before, or `work`. A look that is not the one in
/// force has no memory; it is worked out every time.
pub(crate) fn colour(look: &Look, asked: Asked, work: impl FnOnce() -> Color) -> Color {
    let worn = in_force();
    if !std::ptr::eq(look, &raw const worn.look) {
        return work();
    }
    let known = worn.colours.borrow().get(&asked).copied();
    known.unwrap_or_else(|| {
        // Not under the borrow: an answer may ask for others.
        let found = work();
        worn.colours.borrow_mut().insert(asked, found);
        found
    })
}

/// The look of `place` in the look in force: the one made before, or `make`.
pub(super) fn placed(place: Place, make: impl FnOnce() -> Option<Resolved>) -> Option<Resolved> {
    let worn = in_force();
    let ink = super::sheet_ink().map(|ink| [ink.r, ink.g, ink.b, ink.a].map(f32::to_bits));
    let known = worn.places.borrow().get(&(place, ink)).cloned();
    known.unwrap_or_else(|| {
        let made = make();
        worn.places.borrow_mut().insert((place, ink), made.clone());
        made
    })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::style::{Case, Part, State};
    use crate::testing;

    /// How many times the look in force had to find the ink of a main button anew.
    fn searches(look: &Look) -> usize {
        let searched = Cell::new(0);
        let asked = Case::from(Part::ButtonMain).ink_question(State::Rest);
        for _ in 0..3 {
            let _ = colour(look, asked, || {
                searched.set(searched.get() + 1);
                Color::BLACK
            });
        }
        searched.get()
    }

    /// One search for a look, and a new one for the next look; the same options leave the look and
    /// its memory as they are.
    #[test]
    fn a_look_remembers_and_another_look_does_not() {
        for scale in [1.0, 1.25] {
            testing::update(|now| now.scale = scale);
            super::super::with(|look| assert_eq!(searches(look), 1, "at {scale}"));
            testing::update(|now| now.scale = scale);
            super::super::with(|look| assert_eq!(searches(look), 0, "again at {scale}"));
        }
        testing::rebuild();
        super::super::with(|look| assert_eq!(searches(look), 1, "after a reset"));
    }

    /// A look that is not in force is worked out every time: its answers are not those of the window.
    #[test]
    fn a_look_beside_the_window_has_no_memory() {
        super::super::with(|look| {
            let beside = *look;
            assert_eq!(searches(&beside), 3);
        });
    }
}
