//! The parts of the kit: each is a file here and a line in `catalog::CATALOG`.
//! The base materials (island, tray, status bar) and the token and font samples live
//! here too, so that reference images pin down how they look.

pub mod badge;
pub mod calm;
pub mod card;
pub mod check;
pub mod chevron;
pub mod chips;
pub mod choice_card;
pub mod controls;
pub mod device;
pub mod dialog;
pub mod divider;
pub mod fader;
pub mod field;
pub mod float;
pub mod fold;
pub mod form_row;
pub mod hover;
pub mod island;
pub mod key;
pub mod knob;
pub mod knobs;
pub mod lamp;
pub mod light;
pub mod link;
pub mod list_row;
pub mod menu;
pub mod meter;
pub mod more;
pub mod name_field;
pub mod number;
pub mod palette;
pub mod plot;
pub mod readout;
pub mod sash;
pub mod scrollbar;
pub mod section;
pub mod segment;
pub mod select;
pub mod side_key;
pub mod slider;
pub mod sound_head;
pub mod spinner;
pub mod status;
pub mod surface;
pub mod swatch_pick;
// Specimens of the palette for the sheets of a catalogue, not a part of a window.
#[doc(hidden)]
pub mod swatches;
pub mod tab;
pub mod table;
pub mod tool_group;
pub mod top_bar;
pub mod tray;
pub mod word;
