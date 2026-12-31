//! The places of a window that lie apart from its panels: each may have inks and steps of its own.
//!
//! One set of colours is enough while every ground of a window is near the others. A window of a
//! real material has a light plate, near black displays in it and a dark desk around: no text colour
//! reads on all of them. So a palette may dress its places ([`Palette::places`](super::Palette)):
//! the panels take the palette itself, and what lies in a place takes the dress of that place.
//!
//! ```ignore
//! // The row of buttons over the panels lies on the desk.
//! scheme::on(Place::Desk, toolbar)
//! ```
//!
//! A place is a [`scope`](super::scope()): its content is laid out and drawn with the dress. In a
//! palette without dresses a place changes nothing, but for the chosen row of a list on the desk: its
//! fill is made for a panel, and where the desk is nearly of that tone it takes another. Places do not
//! add up: a card in a display has the dress of the card. A menu opened from a place floats over the
//! window: it has the colours of the panels.

use iced::{Color, Element};

use super::app::AppColors;
use super::scope::{Scope, Vars, scope, scope_with};
use crate::theme::palette::{Materials, Tokens};

/// A place of a window apart from its panels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Place {
    /// A panel: for what is opened from another place and floats over it, as a menu does.
    Panel,
    /// The window around the panels: the bar over them and the status line under them.
    Desk,
    /// A list on a panel, under a veil of the panel's tone ([`crate::cast::veiled`]).
    List,
    /// A display sunk into a panel: a canvas, an editor.
    Well,
    /// A card on a panel.
    Card,
}

/// The colours of one place.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Dress {
    /// The general tokens.
    pub tokens: Tokens,
    /// The materials.
    pub materials: Materials,
    /// The application's own variables.
    pub app: AppColors,
    /// The ground of empty room ([`super::Palette::empty`]).
    pub empty: Option<Color>,
}

impl Dress {
    /// A dress whose empty room is its own ground.
    pub const fn new(tokens: Tokens, materials: Materials, app: AppColors) -> Self {
        Self {
            tokens,
            materials,
            app,
            empty: None,
        }
    }
}

/// The dresses of the places of a window.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Places {
    /// [`Place::Panel`].
    pub panel: Dress,
    /// [`Place::Desk`].
    pub desk: Dress,
    /// [`Place::List`].
    pub list: Dress,
    /// [`Place::Well`].
    pub well: Dress,
    /// [`Place::Card`].
    pub card: Dress,
}

impl Places {
    /// `dress` in every place; set the places that differ.
    pub const fn all(dress: Dress) -> Self {
        Self {
            desk: dress,
            list: dress,
            well: dress,
            card: dress,
            panel: dress,
        }
    }
}

impl Places {
    /// The dress of `place`.
    pub fn of(&self, place: Place) -> &Dress {
        match place {
            Place::Panel => &self.panel,
            Place::Desk => &self.desk,
            Place::List => &self.list,
            Place::Well => &self.well,
            Place::Card => &self.card,
        }
    }

    /// Whether `place` on a panel has a ground of its own. A list may have none: then it is the
    /// panel itself under its veil.
    fn grounded(&self, place: Place) -> bool {
        match place {
            Place::Panel | Place::Desk => false,
            Place::Well | Place::Card => true,
            Place::List => self.list.tokens.panel != self.panel.tokens.panel,
        }
    }
}

/// Dresses `vars` for `place`. The colours of a dress stand as they are given: no meaning is
/// derived again, and the ground of a place is flat.
fn dress(vars: &mut Vars, place: Place) {
    let palette = &mut vars.palette;
    if let Some(places) = palette.places {
        let dress = places.of(place);
        palette.tokens = dress.tokens;
        palette.materials = dress.materials;
        palette.app = dress.app;
        palette.empty = dress.empty;
        palette.hues = None;
        palette.cast = None;
        palette.flat = true;
        // What has a ground of its own does not lie on the window: when the panel is not the active
        // one, what is in it fades toward that ground.
        if places.grounded(place) {
            palette.materials.base = dress.tokens.panel;
        }
    } else if place == Place::Desk {
        let tokens = &mut palette.tokens;
        tokens.selection = crate::state::chosen_on(tokens.activity, tokens.selection, tokens.text);
    }
}

/// The ink of plain words in `place`.
pub(crate) fn text_in(place: Place) -> Color {
    let places = super::with(|look| look.palette.places);
    places.map_or_else(crate::theme::text, |places| places.of(place).tokens.text)
}

/// `content` lying in `place`.
pub fn on<'a, M: 'a>(place: Place, content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    in_place(scope(content), place)
}

/// The same for content that reads the look while it is built (skins made in `view`): `build` runs
/// with the dress of the place in force.
pub fn on_with<'a, M: 'a>(
    place: Place,
    build: impl FnOnce() -> Element<'a, M> + 'a,
) -> Element<'a, M> {
    in_place(scope_with(build), place)
}

/// The corners of a ground that has none: a display that is a canvas filled to its edges
/// ([`lying`]).
pub const SQUARE: f32 = 0.0;

/// The same for `content` that is the ground of the place itself, from edge to edge, with corners of
/// `radius`: a display with its fill, the plate of a card. In a panel that is not the active one it
/// fades toward this ground, not toward the window as the plate around it does; a list without a
/// ground of its own fades with the plate.
pub fn lying<'a, M: 'a>(
    place: Place,
    radius: f32,
    content: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    scope(content)
        .place(place, move |vars| dress(vars, place))
        .ground(radius)
        .into()
}

fn in_place<'a, M: 'a>(scope: Scope<'a, M>, place: Place) -> Element<'a, M> {
    scope.place(place, move |vars| dress(vars, place)).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ink::contrast;
    use crate::scheme::{Options, Palette};
    use crate::state::{CHOSEN_APART, over};

    /// The fill of a chosen row in `place` of a plain `palette`.
    fn chosen(palette: Palette, place: Place) -> Color {
        let choice = Options::default();
        let mut vars = Vars { palette, choice };
        dress(&mut vars, place);
        vars.palette.tokens.selection
    }

    #[test]
    fn a_chosen_row_is_seen_on_the_desk() {
        for mut palette in [Palette::dark(), Palette::light()] {
            let desk = palette.tokens.activity;
            palette.tokens.selection = desk;
            let seen = over(chosen(palette, Place::Desk), desk);
            assert!(contrast(seen, desk) >= CHOSEN_APART, "{seen:?} on {desk:?}");
            // A panel's own stays, and so does one that is seen on the desk.
            assert_eq!(chosen(palette, Place::Panel), desk);
            palette.tokens.selection = palette.tokens.text;
            assert_eq!(chosen(palette, Place::Desk), palette.tokens.text);
        }
    }
}
