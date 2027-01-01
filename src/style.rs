//! How a part looks in each of its states, as data: the stylesheet of the kit.
//!
//! One [`Style`] says what a part gets in one [`State`]: fill, layers over it, border, ink, icon
//! and shadow, in the words of CSS. The values are names of the palette ([`Name`]) at a share of
//! their own opacity ([`Tint`]), never colours of their own. The parts read the table by their
//! [`Part`]; where the ink has to read on what lies under it, the kit fits it as before
//! (`ink::fit`), so a pale ink of the table is drawn darker or lighter than it is written.
//!
//! The table in the build is `style/table.rs`, written by a generator. With the feature
//! `inspect` an application may hand in another one ([`follow`]), and the parts take it at once.
//!
//! | CSS | Here |
//! |---|---|
//! | `:hover`, `:active`, `:disabled` | [`State::Hover`], [`State::Press`], [`State::Disabled`] |
//! | `:checked`, `:checked:hover` | [`State::On`], [`State::OnHover`] |
//! | `background-color` | [`Style::fill`] |
//! | `background-image`, one flat layer over the colour | [`Style::layers`] |
//! | `background-image: linear-gradient(…)` | [`Style::light`] |
//! | `border` | [`Style::border`], [`Style::border_width`] |
//! | `color`, `box-shadow` | [`Style::ink`], [`Style::shadow`] |

use iced::{Color, Rectangle};

use crate::finish::{Drawn, Flat, Overflow};
use crate::ink::{GRAPHIC_MIN, TEXT_MIN};
use crate::scheme::{Contrast, Look};
use crate::standard::ShadowColor;
use crate::state::{self, Grounds, Shows, Spot, Status, Tone};
use crate::transition::Between;

#[rustfmt::skip]
mod table;

/// A kind of part with looks of its own: a row of the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Part {
    /// A button with a word, on its own.
    Button,
    /// The same in a tray: flat at rest.
    ButtonInTray,
    /// The main button of a window: "do it".
    ButtonMain,
    /// A button that is off and shows the colour of its meaning (`Tone`): «Delete».
    ButtonSignal,
    /// The same said indirectly (`Word::indirect`): quieter.
    ButtonHushed,
    /// A button without a plate at rest (`Word::bare`): a toggle that repeats in every row.
    ButtonLetter,
    /// One choice of a segmented switch; on is the chosen one.
    Segment,
    /// The face of a closed list.
    Select,
    /// The face of a closed list in a tray.
    SelectInTray,
    /// The words of a closed list while nothing is chosen (`::placeholder`): only the ink is read.
    SelectEmpty,
    /// A filter chip.
    Chip,
    /// A tab with a plate.
    TabPlate,
    /// A tab that is a word.
    TabText,
    /// [`Part::TabPlate`] on a panel that is not the active one.
    TabPlateQuiet,
    /// [`Part::TabText`] on a panel that is not the active one.
    TabTextQuiet,
    /// An icon button.
    Key,
    /// An icon button that is off and shows the colour of its meaning in the icon.
    KeyTone,
    /// The sunken place under a group of buttons.
    Tray,
    /// A panel of the window; on is the one the work is in.
    Panel,
    /// The same with the depth of the window off (`PanelOptions::depth`).
    PanelFlat,
    /// An island on the page; on is the one the work is in.
    Island,
    /// A card on a panel.
    Card,
    /// A text field; on is the one that is typed in (`:focus`).
    Field,
    /// Its words while it is empty (`::placeholder`): only the ink is read.
    FieldEmpty,
    /// The thumb of a scrollbar.
    ScrollThumb,
    /// The thumb of a scrollbar over a canvas; hover is the mouse at the bar.
    ScrollThumbCanvas,
    /// The track under a thumb.
    ScrollRail,
    /// A row of a list or a tree; on is the chosen one.
    ListRow,
    /// The plate of an open menu or list.
    Menu,
    /// An item of a menu or of an open list; on is the chosen one.
    MenuRow,
    /// A thin volume bar under a name; hover is the mouse in the row of the name, on is a sound
    /// that plays. Only its opacity is read.
    VolumeBar,
    /// A card one of which is chosen (a theme, a template); on is the chosen one.
    ChoiceCard,
    /// A card that starts something; on is the one in progress.
    ChoiceWay,
    /// A badge: words on a plate tinted by their tone.
    Badge,
    /// A word on the bar of a window, beside its trays.
    ButtonOnBar,
    /// The empty track of a small fader.
    FaderTrack,
    /// The bar at the end of its value.
    FaderThumb,
}

impl Part {
    /// Every part, in the order of the table.
    pub const ALL: [Self; 37] = [
        Self::Button,
        Self::ButtonInTray,
        Self::ButtonMain,
        Self::ButtonSignal,
        Self::ButtonHushed,
        Self::ButtonLetter,
        Self::Segment,
        Self::Select,
        Self::SelectInTray,
        Self::SelectEmpty,
        Self::Chip,
        Self::TabPlate,
        Self::TabText,
        Self::TabPlateQuiet,
        Self::TabTextQuiet,
        Self::Key,
        Self::KeyTone,
        Self::Tray,
        Self::Panel,
        Self::PanelFlat,
        Self::Island,
        Self::Card,
        Self::Field,
        Self::FieldEmpty,
        Self::ScrollThumb,
        Self::ScrollThumbCanvas,
        Self::ScrollRail,
        Self::ListRow,
        Self::Menu,
        Self::MenuRow,
        Self::VolumeBar,
        Self::ChoiceCard,
        Self::ChoiceWay,
        Self::Badge,
        Self::ButtonOnBar,
        Self::FaderTrack,
        Self::FaderThumb,
    ];

    /// Its key in the table.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::ButtonInTray => "button-in-tray",
            Self::ButtonMain => "button-main",
            Self::ButtonSignal => "button-signal",
            Self::ButtonHushed => "button-hushed",
            Self::ButtonLetter => "button-letter",
            Self::Segment => "segment",
            Self::Select => "select",
            Self::SelectInTray => "select-in-tray",
            Self::SelectEmpty => "select-empty",
            Self::Chip => "chip",
            Self::TabPlate => "tab-plate",
            Self::TabText => "tab-text",
            Self::TabPlateQuiet => "tab-plate-quiet",
            Self::TabTextQuiet => "tab-text-quiet",
            Self::Key => "key",
            Self::KeyTone => "key-tone",
            Self::Tray => "tray",
            Self::Panel => "panel",
            Self::PanelFlat => "panel-flat",
            Self::Island => "island",
            Self::Card => "card",
            Self::Field => "field",
            Self::FieldEmpty => "field-empty",
            Self::ScrollThumb => "scroll-thumb",
            Self::ScrollThumbCanvas => "scroll-thumb-on-canvas",
            Self::ScrollRail => "scroll-rail",
            Self::ListRow => "list-row",
            Self::Menu => "menu",
            Self::MenuRow => "menu-row",
            Self::VolumeBar => "volume-bar",
            Self::ChoiceCard => "choice-card",
            Self::ChoiceWay => "choice-way",
            Self::Badge => "badge",
            Self::ButtonOnBar => "button-on-bar",
            Self::FaderTrack => "fader-track",
            Self::FaderThumb => "fader-thumb",
        }
    }

    /// Whether the part ever stands in `state`: a table that styles another one says nothing.
    pub const fn has(self, state: State) -> bool {
        match self {
            Self::Tray | Self::Card | Self::ScrollRail | Self::Menu | Self::Badge => {
                matches!(state, State::Rest)
            }
            // A card always does something when pressed.
            Self::ChoiceCard | Self::ChoiceWay => {
                !matches!(state, State::Disabled | State::OnDisabled)
            }
            Self::VolumeBar => matches!(state, State::Rest | State::Hover | State::On),
            Self::Panel | Self::PanelFlat | Self::Island => {
                matches!(state, State::Rest | State::On)
            }
            Self::Field => !matches!(state, State::Press | State::OnPress | State::OnDisabled),
            Self::SelectEmpty | Self::FieldEmpty | Self::FaderTrack | Self::FaderThumb => {
                !state.is_on()
            }
            Self::ScrollThumb => matches!(state, State::Rest | State::Hover | State::Press),
            Self::ScrollThumbCanvas => matches!(state, State::Rest | State::Hover),
            _ => true,
        }
    }

    /// Whether the part draws `property` (its key in the table) in `state`.
    pub fn takes(self, state: State, property: &str) -> bool {
        let boxed = matches!(
            property,
            "fill" | "light" | "layer" | "border" | "border-width" | "shadow"
        );
        match self {
            Self::Panel | Self::PanelFlat | Self::Island | Self::Menu => {
                (boxed && property != "layer") || property == "top"
            }
            Self::Card => boxed || property == "ink",
            Self::Tray => boxed,
            Self::Field | Self::ChoiceCard | Self::ChoiceWay | Self::Badge => {
                matches!(
                    property,
                    "fill" | "layer" | "border" | "border-width" | "ink"
                )
            }
            Self::SelectEmpty | Self::FieldEmpty => property == "ink",
            Self::ScrollThumb | Self::ScrollThumbCanvas => matches!(property, "fill" | "width"),
            Self::ScrollRail => property == "fill",
            Self::FaderTrack => matches!(property, "fill" | "layer" | "width"),
            Self::FaderThumb => matches!(property, "fill" | "width" | "height"),
            Self::VolumeBar => property == "opacity",
            // The words of a row are coloured before the mouse comes: they have no ink of their
            // own under it.
            Self::ListRow | Self::MenuRow => match property {
                "ink" => matches!(
                    state,
                    State::Rest | State::Disabled | State::On | State::OnDisabled
                ),
                "icon" => {
                    self == Self::ListRow
                        && matches!(
                            state,
                            State::Rest | State::Disabled | State::On | State::OnDisabled
                        )
                }
                "shadow" => false,
                _ => boxed || property == "mark",
            },
            Self::Key | Self::KeyTone | Self::Select | Self::SelectInTray => {
                boxed || matches!(property, "ink" | "icon")
            }
            // A word is set in its weight before the mouse comes.
            _ => {
                boxed
                    || matches!(property, "ink" | "icon")
                    || (property == "weight" && matches!(state, State::Rest | State::On))
            }
        }
    }

    /// A row of a list or a menu: its words read on every fill it can have.
    const fn is_row(self) -> bool {
        matches!(self, Self::ListRow | Self::MenuRow)
    }

    /// It lies in a tray: its ground is the floor of the tray, not the panel.
    const fn in_tray(self) -> bool {
        matches!(
            self,
            Self::ButtonInTray | Self::Segment | Self::SelectInTray | Self::Key | Self::KeyTone
        )
    }
}

/// A state of a part, as the CSS pseudo-classes name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum State {
    /// Nothing happens to it.
    #[default]
    Rest,
    /// `:hover`.
    Hover,
    /// `:active`; it is under the mouse as well.
    Press,
    /// `:disabled`.
    Disabled,
    /// `:checked`: switched on, chosen, open.
    On,
    /// `:checked:hover`.
    OnHover,
    /// `:checked:active`.
    OnPress,
    /// `:checked:disabled`.
    OnDisabled,
}

impl State {
    /// Every state, in the order of the table.
    pub const ALL: [Self; 8] = [
        Self::Rest,
        Self::Hover,
        Self::Press,
        Self::Disabled,
        Self::On,
        Self::OnHover,
        Self::OnPress,
        Self::OnDisabled,
    ];

    /// Its key in the table.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Rest => "rest",
            Self::Hover => "hover",
            Self::Press => "press",
            Self::Disabled => "disabled",
            Self::On => "on",
            Self::OnHover => "on-hover",
            Self::OnPress => "on-press",
            Self::OnDisabled => "on-disabled",
        }
    }

    /// The state this one starts from: what it does not say is taken there.
    pub const fn base(self) -> Option<Self> {
        match self {
            Self::Rest => None,
            Self::Hover | Self::Disabled | Self::On => Some(Self::Rest),
            Self::Press => Some(Self::Hover),
            Self::OnHover | Self::OnDisabled => Some(Self::On),
            Self::OnPress => Some(Self::OnHover),
        }
    }

    /// The state of a part in `status`, switched on or not.
    pub const fn of(status: Status, on: bool) -> Self {
        match (status, on) {
            (Status::Rest, false) => Self::Rest,
            (Status::Hover, false) => Self::Hover,
            (Status::Pressed, false) => Self::Press,
            (Status::Disabled, false) => Self::Disabled,
            (Status::Rest, true) => Self::On,
            (Status::Hover, true) => Self::OnHover,
            (Status::Pressed, true) => Self::OnPress,
            (Status::Disabled, true) => Self::OnDisabled,
        }
    }

    pub(crate) const fn is_on(self) -> bool {
        matches!(
            self,
            Self::On | Self::OnHover | Self::OnPress | Self::OnDisabled
        )
    }
}

/// Writes [`Name`], its keys and its list in one place, so a name cannot miss its key.
macro_rules! names {
    ($($(#[$doc:meta])* $variant:ident = $key:literal,)*) => {
        /// A colour the table may name, like a CSS custom property. The last ones are not colours
        /// of the palette but rules of the kit that find one.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Name {
            $($(#[$doc])* $variant,)*
        }

        impl Name {
            /// Every name.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)*];

            /// Its key in the table.
            pub const fn key(self) -> &'static str {
                match self {
                    $(Self::$variant => $key,)*
                }
            }
        }
    };
}

names! {
    /// Main text.
    T1 = "t1",
    /// Second-level text.
    T2 = "t2",
    /// Quiet text.
    T3 = "t3",
    /// An icon at rest.
    Icon = "icon",
    /// Normal text of a panel.
    Text = "text",
    /// Secondary labels of a panel.
    TextDim = "text-dim",
    /// Background of the window.
    Base = "base",
    /// A raised panel.
    Raise = "raise",
    /// The floor of a tray.
    Tray = "tray",
    /// Background of panels.
    Panel = "panel",
    /// Background of work areas and text fields.
    Workspace = "workspace",
    /// Background of a card.
    Card = "card",
    /// Fill of a button or field on a panel.
    Control = "control",
    /// The same under the mouse.
    ControlHover = "control-hover",
    /// Plate of a tab.
    Tab = "tab",
    /// Separators and grid.
    Hair = "hair",
    /// Outline of buttons and fields, a little more visible.
    HairStrong = "hair-strong",
    /// Outline of a button plate.
    PlateEdge = "plate-edge",
    /// Border between panels and frame of fields.
    Edge = "edge",
    /// Soft row separator.
    EdgeSoft = "edge-soft",
    /// Black at the palette's shadow strength.
    Shade = "shade",
    /// Shade inside a tray and under a plate in it.
    TrayShade = "tray-shade",
    /// Light lip under a tray.
    TrayLip = "tray-lip",
    /// Light cut along the top of a raised plate.
    Lip = "lip",
    /// The selection colour.
    Sel = "sel",
    /// The accent.
    Accent = "accent",
    /// Background of the selected row.
    Selection = "selection",
    /// Something live.
    Live = "live",
    /// Something that needs attention.
    Warning = "warning",
    /// Something that cannot be taken back.
    Danger = "danger",
    /// The plate of a button: the palette's gradient, top to bottom. A fill only.
    Plate = "plate",
    /// Fill of the main button: the selection colour, moved until its word reads.
    Main = "main",
    /// The word on [`Name::Main`].
    MainInk = "main-ink",
    /// The quiet step under the mouse, found by contrast with what it lies on. A layer only.
    Hover = "hover",
    /// The colour of a part that is on: a layer of the strength the kit finds, or its word.
    Tone = "tone",
    /// The same layer quieter: on, and it cannot be pressed.
    ToneQuiet = "tone-quiet",
    /// The colour of the meaning of a part that is off, readable where it stands.
    Signal = "signal",
    /// The plate under a signal, only where the signal does not read without one. A fill only.
    SignalPlate = "signal-plate",
    /// The same under the mouse: a step away from the signal. A fill only.
    SignalHover = "signal-hover",
    /// The border of a chip: `hair-strong`, moved until it is seen (3 : 1).
    ChipRing = "chip-ring",
    /// The border of a chosen chip: `sel`, moved until it is seen (3 : 1).
    ChipRingOn = "chip-ring-on",
    /// Light: white in every theme.
    White = "white",
    /// Text that cannot be used now.
    TextFaint = "text-faint",
    /// The border of a field that is off: half way to its fill.
    EdgeOff = "edge-off",
    /// The outline of a panel and the light line on its top.
    GlassEdge = "glass-edge",
    /// See [`Name::GlassEdge`].
    GlassTop = "glass-top",
    /// The outline of the active panel with neon: `accent`, dark where the material has a halo.
    NeonEdge = "neon-edge",
    /// The outline of an island: its shade.
    IslandShade = "island-shade",
    /// The light line on the top of an island.
    IslandTop = "island-top",
    /// The outline of the island in use: `sel`, moved until it is seen (3 : 1).
    FocusEdge = "focus-edge",
    /// The thumb of a scrollbar at rest, moved until it is seen (3 : 1).
    Thumb = "thumb",
    /// The same under the mouse.
    ThumbHover = "thumb-hover",
    /// The track of a scrollbar.
    Rail = "rail",
    /// The empty track of a slider, a meter and a fader, moved until it is seen.
    Track = "track",
    /// `selection` under the mouse: a quiet step toward `accent`, so the row keeps looking chosen.
    SelectionHover = "selection-hover",
    /// The words of a row that cannot be used.
    MenuOff = "menu-off",
    /// The quiet words of such a row.
    MenuOffKeys = "menu-off-keys",
    /// The edge of a choice card under the mouse: lighter, not the selection.
    ChoiceEdge = "choice-edge",
    /// The line around the chosen one of several cards.
    ChosenLine = "chosen-line",
    /// A plate tinted by the tone of the part, or by `text-dim` without one.
    ToneTint = "tone-tint",
    /// The edge of that plate.
    ToneTintEdge = "tone-tint-edge",
    /// The tone itself, moved toward `text` until it reads.
    ToneWord = "tone-word",
    /// The plate of a button that is on and has none at rest: the tone, as strong as it takes to stand
    /// out in its row, chosen or not. A fill only.
    TonePlate = "tone-plate",
    /// The same under the mouse: a step away from the word on it. A fill only.
    TonePlateHover = "tone-plate-hover",
    /// The word on [`Name::TonePlate`].
    ToneSign = "tone-sign",
}

/// A colour of the palette at a share of its own opacity: `{accent}/16`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tint {
    /// Which colour.
    pub name: Name,
    /// The share of its opacity, 0 to 1.
    pub share: f32,
}

impl Tint {
    /// The colour `name` at `share` of its opacity.
    pub const fn new(name: Name, share: f32) -> Self {
        Self { name, share }
    }
}

/// Light across a part from one corner, over its fill: `linear-gradient(135deg, from, transparent, to)`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Beam {
    /// Where it goes, degrees as in CSS: 180 is down, 135 from the top left corner.
    pub angle: f32,
    /// The colour of the corner it comes from.
    pub from: Tint,
    /// The colour of the opposite corner.
    pub to: Tint,
}

impl Beam {
    /// Light going at `angle` between two colours, nothing half way.
    pub const fn new(angle: f32, from: Tint, to: Tint) -> Self {
        Self { angle, from, to }
    }
}

/// One shadow of a part: a shadow token (`xs`, `inset-2xs`) in a colour of the palette.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Shade {
    /// The key of the token ([`crate::standard::shadow`]).
    pub token: &'static str,
    /// Its colour; `None`: the colours the token itself names.
    pub tint: Option<Tint>,
}

impl Shade {
    /// The token `token` in the colour `tint`.
    pub const fn new(token: &'static str, tint: Option<Tint>) -> Self {
        Self { token, tint }
    }
}

/// `font-weight` of ordinary words.
pub const REGULAR: u16 = 500;
/// The contrast the words of a badge are moved to on their plate, under the veil of a panel that is not
/// the active one too: a drawn letter loses a few hundredths to its edges, and what is read must still
/// have 4.5 : 1.
pub(crate) const TONE_WORD_MIN: f32 = 4.7;

/// How many times clearer the words of a part are than the words that stand there while nothing is
/// chosen or written.
const EMPTY_APART: f32 = 1.5;

/// The contrast the words of an empty part keep: the floor of text and what the picture takes when it
/// rounds a colour.
const EMPTY_MIN: f32 = TEXT_MIN + 0.1;
/// `font-weight` of strong words.
pub const STRONG: u16 = 600;

/// What a part gets in one state. `None` is `none` of CSS.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Style {
    /// `background-color`.
    pub fill: Option<Tint>,
    /// `background-image`: light from a corner over the fill, under the border.
    pub light: Option<Beam>,
    /// Flat layers over the fill and the border, the first at the bottom.
    pub layers: [Option<Tint>; 2],
    /// `border-color`.
    pub border: Option<Tint>,
    /// `border-width` in points; a point is whole device pixels at any scale of the window.
    pub border_width: f32,
    /// A light line along the top, over the border.
    pub top: Option<Tint>,
    /// A short bar at the left edge of a row.
    pub mark: Option<Tint>,
    /// `opacity` of the whole part, 0 to 1.
    pub opacity: f32,
    /// `font-weight` of the words: [`REGULAR`] or [`STRONG`].
    pub weight: u16,
    /// `width` in points: how thick the thumb of a scrollbar or the track of a fader is, how long
    /// the bar of a fader.
    pub width: f32,
    /// `height` in points: how thick the bar of a fader is.
    pub height: f32,
    /// `color`: the words, and the icon where [`Style::icon`] says nothing.
    pub ink: Tint,
    /// The icon; on a closed list, its arrow.
    pub icon: Option<Tint>,
    /// `box-shadow`, the first on top.
    pub shadow: [Option<Shade>; 2],
}

impl Style {
    /// Nothing but its words: what a state starts from before the table says anything.
    pub const BARE: Self = Self {
        fill: None,
        light: None,
        layers: [None; 2],
        border: None,
        border_width: 1.0,
        top: None,
        mark: None,
        opacity: 1.0,
        weight: REGULAR,
        width: 0.0,
        height: 0.0,
        ink: Tint::new(Name::T1, 1.0),
        icon: None,
        shadow: [None; 2],
    };
}

/// The styles of one part, one for each of [`State::ALL`].
pub type Styles = [Style; State::ALL.len()];
/// The whole table, a row for each of [`Part::ALL`].
pub type Table = [Styles; Part::ALL.len()];

pub use table::TABLE;

#[cfg(feature = "inspect")]
thread_local! {
    /// The table the application handed in for this thread.
    static LIVE: std::cell::RefCell<Option<Box<Table>>> = const { std::cell::RefCell::new(None) };
    /// How many times it was handed in.
    static HANDED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// The number of the table the parts read: another table gives other answers in the same look.
fn table_number() -> u32 {
    #[cfg(feature = "inspect")]
    return HANDED.with(std::cell::Cell::get);
    #[cfg(not(feature = "inspect"))]
    0
}

/// A question to the memory of a look ([`crate::scheme::worn`]): everything a colour of the table
/// depends on besides the look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Asked {
    case: Case,
    state: State,
    name: Name,
    share: u32,
    r#as: As,
    table: u32,
}

/// What a colour is for: an ink is moved until it reads, a fill is not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum As {
    Fill,
    Word,
    /// The words that stand where nothing is chosen or written yet.
    Empty,
    Icon,
}

impl Name {
    /// Whether the colour as a fill is found by a search and not just read from the look: only then
    /// is it worth remembering. A name missing here costs time, never a wrong colour.
    const fn is_searched_for(self) -> bool {
        matches!(
            self,
            Self::T1
                | Self::Main
                | Self::MainInk
                | Self::Hover
                | Self::Tone
                | Self::ToneQuiet
                | Self::TonePlate
                | Self::TonePlateHover
                | Self::ToneSign
                | Self::Signal
                | Self::SignalPlate
                | Self::SignalHover
                | Self::EdgeOff
                | Self::FocusEdge
                | Self::Track
                | Self::SelectionHover
                | Self::ChipRing
                | Self::ChipRingOn
        )
    }
}

/// With the feature `inspect` the parts of this thread take their looks from `table` (`None`: from
/// the table of the build again). Called by the application when its live file is read.
#[cfg(feature = "inspect")]
pub fn follow(table: Option<Box<Table>>) {
    LIVE.with(|slot| *slot.borrow_mut() = table);
    HANDED.with(|handed| handed.set(handed.get().wrapping_add(1)));
}

/// The look of `part` in `state`: the live table's with `inspect`, or the one of the build.
pub fn style(part: Part, state: State) -> Style {
    #[cfg(feature = "inspect")]
    if let Some(style) = LIVE.with(|slot| {
        slot.borrow()
            .as_ref()
            .map(|table| table[part as usize][state as usize])
    }) {
        return style;
    }
    TABLE[part as usize][state as usize]
}

/// A part on the screen: its row of the table and the colour of its meaning. It turns the names of
/// the table into colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Case {
    /// Its row.
    pub part: Part,
    /// The colour of its meaning.
    pub tone: Tone,
}

impl From<Part> for Case {
    fn from(part: Part) -> Self {
        Self {
            part,
            tone: Tone::Neutral,
        }
    }
}

impl Case {
    /// `part` in the colour of `tone`.
    pub const fn new(part: Part, tone: Tone) -> Self {
        Self { part, tone }
    }

    fn style(self, state: State) -> Style {
        style(self.part, state)
    }

    /// What the part itself lies on: the floor of the tray, or the panel.
    fn lies(self, look: &Look) -> (Grounds, Color) {
        let panel = (Spot::Raise.rests(look), look.materials.raise);
        if !self.part.in_tray() {
            return panel;
        }
        // A tray with no fill is not there: its buttons lie on the panel.
        match style(Part::Tray, State::Rest).fill {
            None => panel,
            Some(floor) => {
                let grounds = Self::from(Part::Tray).filled(look, Some(floor));
                let flat = grounds.as_slice().first().copied().unwrap_or(panel.1);
                (grounds, flat)
            }
        }
    }

    /// The colours under the ink of the part with the fill `fill`.
    fn filled(self, look: &Look, fill: Option<Tint>) -> Grounds {
        let Some(tint) = fill else {
            return self.lies(look).0;
        };
        match tint.name {
            Name::Plate => Spot::Plate.rests(look),
            Name::SignalPlate | Name::SignalHover => Spot::Signal(self.tone).rests(look),
            _ => {
                // Only a part that is on is filled with a tint of its words.
                let state = State::of(Status::Rest, tint.name == Name::T1);
                let colour = self.colour(look, state, tint);
                Grounds::of(&[if colour.a < 1.0 {
                    state::over(colour, self.lies(look).1)
                } else {
                    colour
                }])
            }
        }
    }

    /// The colours the part has at rest, off or on, under its layers.
    fn rests(self, look: &Look, on: bool) -> Grounds {
        self.filled(look, self.style(State::of(Status::Rest, on)).fill)
    }

    /// What the tone of a part that is on lies over: its fill; in a tray also the raised fill of a
    /// floating strip, since a flat button sits in either and one share of the tone has to do.
    pub fn on_base(self, look: &Look) -> Grounds {
        let rests = self.rests(look, true);
        let ghost = matches!(self.part, Part::ButtonInTray | Part::SelectInTray)
            && self.style(State::On).fill.is_none();
        if ghost {
            let mut both = rests;
            both.push(look.materials.raise);
            both
        } else {
            rests
        }
    }

    /// How the part shows the mouse, off or on: this decides what its ink has to read on.
    fn shows(self, on: bool) -> Shows {
        // These have no press circle; their fills in every state are grounds already (`fit`).
        if matches!(
            self.part,
            Part::Field | Part::ChoiceCard | Part::ChoiceWay | Part::Badge
        ) {
            return Shows::Still;
        }
        let (rest, hover) = (
            self.style(State::of(Status::Rest, on)),
            self.style(State::of(Status::Hover, on)),
        );
        if hover
            .fill
            .is_some_and(|fill| matches!(fill.name, Name::SignalHover | Name::TonePlateHover))
        {
            Shows::Away
        } else if rest.layers == hover.layers {
            Shows::Circle
        } else {
            Shows::Layer
        }
    }

    /// The share of the fill and the held press circle of a part whose fill, off or on, is a tint of the
    /// main words it carries ([`state::own_tint`]). A part that also takes a layer under the mouse is
    /// not one of these: its words are fitted to all of its grounds.
    pub(crate) fn own_tint(self, look: &Look, on: bool) -> Option<(f32, Color)> {
        let style = self.style(State::of(Status::Rest, on));
        let fill = style.fill?;
        let still = style.layers == self.style(State::of(Status::Hover, on)).layers;
        if fill.name != Name::T1 || style.ink.name != Name::T1 || fill.share >= 1.0 || !still {
            return None;
        }
        let off = self.flat(look, State::Rest);
        let (rests, middle) = match self.own_plate(look) {
            Some(plate) => (Grounds::of(&[plate]), plate),
            None => self.lies(look),
        };
        state::own_tint(look, look.materials.t1, fill.share, (&rests, middle), off)
    }

    /// The plate that stays under a part when it goes on, where the panel is glass
    /// ([`Palette::sheer`](crate::scheme::Palette::sheer)): a tint of the words alone would let through what is
    /// behind the panel, and no share of it reads on a dark spot and on a light one. `None` — the tint lies on
    /// the panel.
    fn own_plate(self, look: &Look) -> Option<Color> {
        look.sheer()?;
        // One that is off on a tint of its words too has no plate.
        let fill = (self.style(State::Rest).fill).filter(|fill| fill.name != Name::T1)?;
        Some(self.colour(look, State::Rest, fill)).filter(|plate| plate.a >= 1.0)
    }

    /// `want` moved until it reads at `floor` : 1 on everything it lies on in this state of on.
    fn fit(self, look: &Look, on: bool, want: Color, floor: f32) -> Color {
        let mut rests = self.rests(look, on);
        let fill = self.style(State::of(Status::Rest, on)).fill;
        for status in [Status::Hover, Status::Pressed] {
            let other = self.style(State::of(status, on)).fill;
            if other != fill && other.is_none_or(|fill| fill.name != Name::SignalHover) {
                for ground in self.filled(look, other).as_slice() {
                    rests.push(*ground);
                }
            }
        }
        let grounds = state::grounds(look, self.shows(on), &rests);
        crate::ink::fit(want, grounds.as_slice(), floor)
    }

    /// Word, border and plate of the signal of the part.
    fn signal(self, look: &Look) -> state::Danger {
        match self.tone.colour(look) {
            Some(colour) => state::signal(look, colour),
            None => state::danger(look),
        }
    }

    /// The question of the colour of `tint` in `state`, for the memory of the look.
    fn asked(self, state: State, tint: Tint, r#as: As) -> Asked {
        Asked {
            case: self,
            state,
            name: tint.name,
            share: tint.share.to_bits(),
            r#as,
            table: table_number(),
        }
    }

    /// The question of its ink, for the test of the memory.
    #[cfg(test)]
    pub(crate) fn ink_question(self, state: State) -> Asked {
        self.asked(state, self.style(state).ink, As::Word)
    }

    /// The colour of `tint` as a fill, a layer or a shadow in `state`.
    fn colour(self, look: &Look, state: State, tint: Tint) -> Color {
        if tint.name.is_searched_for() {
            let asked = self.asked(state, tint, As::Fill);
            crate::scheme::worn::colour(look, asked, || self.work_colour(look, state, tint))
        } else {
            self.work_colour(look, state, tint)
        }
    }

    /// The fill of the box as it is laid: on glass a tray and a card are films ([`crate::cast::laid`]). A field
    /// that is typed in stays whole: it may lie on a picture, as the field of a new name does on a clip.
    fn laid(self, look: &Look, state: State, tint: Tint) -> Color {
        let colour = self.colour(look, state, tint);
        match tint.name {
            Name::Tray if self.part == Part::Field && state.is_on() => colour,
            Name::Tray | Name::Card => crate::cast::laid_in(look, colour),
            _ => colour,
        }
    }

    fn work_colour(self, look: &Look, state: State, tint: Tint) -> Color {
        let (m, c) = (&look.materials, &look.colors);
        let clear = Color::TRANSPARENT;
        let colour = match tint.name {
            // A tint of the main words on smoked glass: as warm as a key that is on.
            Name::T1 if c.glass > 0.0 && self.style(state).fill == Some(tint) => look.neutral,
            Name::T1 => m.t1,
            Name::T2 => m.t2,
            Name::T3 => m.t3,
            Name::Icon => m.icon,
            Name::Text => c.text,
            Name::TextDim => c.text_dim,
            Name::Base => m.base,
            Name::Raise => m.raise,
            Name::Tray => m.tray,
            Name::Panel => c.panel,
            Name::Workspace => c.workspace,
            Name::Card => c.card,
            Name::Control => c.control,
            Name::ControlHover => c.control_hover,
            Name::Tab => c.tab,
            Name::Hair => m.hair,
            Name::HairStrong => m.hair_strong,
            Name::PlateEdge => m.plate_edge,
            Name::Edge => c.edge,
            Name::EdgeSoft => c.edge_soft,
            Name::Shade => Color::BLACK.scale_alpha(crate::theme::shade()),
            Name::TrayShade => m.tray_shade,
            Name::TrayLip => m.tray_lip,
            Name::Lip => m.lip,
            Name::Sel => m.sel,
            Name::Accent => c.accent,
            Name::Selection => c.selection,
            Name::Live => c.live,
            Name::Warning => c.warning,
            Name::Danger => c.danger,
            // A gradient has no one colour: where one is asked for, its top.
            Name::Plate => m.plate[0],
            Name::Main => state::main_fill(look),
            Name::MainInk => state::main_ink(look),
            Name::Hover => self.hover(look, state),
            Name::Tone => state::on_layer(look, self.tone, &self.on_base(look), true),
            Name::ToneQuiet => state::on_layer(look, self.tone, &self.on_base(look), false),
            Name::Signal => self.signal(look).edge,
            Name::SignalPlate => self.signal(look).plate.unwrap_or(clear),
            Name::SignalHover => {
                let rests = Spot::Signal(self.tone).rests(look);
                let (layer, _) = state::away(look, &rests);
                state::over(layer, self.signal(look).under(look))
            }
            Name::White => Color::WHITE,
            Name::TextFaint => c.text_faint,
            Name::EdgeOff => state::disabled(c.edge, c.workspace),
            Name::GlassEdge => crate::theme::glass_edge(),
            Name::GlassTop => crate::theme::glass_top(),
            Name::NeonEdge => match look.material.active.halo {
                Some(_) => m.island_edge,
                None => c.accent.scale_alpha(crate::theme::NEON_EDGE),
            },
            Name::IslandShade => m.island_shade,
            Name::IslandTop => m.island_edge,
            Name::FocusEdge => crate::chosen::island_edge(look),
            Name::Thumb => look.bar.rest,
            Name::ThumbHover => look.bar.hover,
            Name::Rail => look.bar.track,
            Name::Track => crate::theme::track_of(m, c.panel),
            Name::SelectionHover => state::hover_step(
                state::over(c.selection, c.panel),
                state::Toward::Hue(c.accent),
            ),
            Name::MenuOff => c.menu_off,
            Name::MenuOffKeys => c.menu_off_keys,
            Name::ChoiceEdge => crate::theme::choice_hover_edge(),
            Name::ChosenLine => crate::chosen::of(look).line,
            Name::ToneTint => crate::theme::tinted(self.toned(look)).0,
            Name::ToneTintEdge => crate::theme::tinted(self.toned(look)).1,
            Name::ToneWord => self.toned(look),
            Name::TonePlate => state::bare_plate(look, self.tone).0,
            Name::TonePlateHover => {
                let (plate, _) = state::bare_plate(look, self.tone);
                state::over(state::bare_steps(look, self.tone).0, plate)
            }
            Name::ToneSign => state::bare_plate(look, self.tone).1,
            Name::ChipRing => crate::parts::word::rest_ring_of(look),
            Name::ChipRingOn => crate::parts::word::ring_of(look),
        };
        if tint.name != Name::T1 || self.style(state).fill != Some(tint) {
            return colour.scale_alpha(tint.share);
        }
        let share = self
            .own_tint(look, state.is_on())
            .map_or(tint.share, |(share, _)| share);
        let tint = colour.scale_alpha(share);
        match self.own_plate(look).filter(|_| state.is_on()) {
            Some(plate) => state::over(tint, plate),
            None => tint,
        }
    }

    /// The colour of its tone; without one, of the secondary words.
    fn toned(self, look: &Look) -> Color {
        self.tone.colour(look).unwrap_or(look.colors.text_dim)
    }

    /// The step under the mouse over the part as it is off or on.
    fn hover(self, look: &Look, state: State) -> Color {
        let toned = self
            .style(State::On)
            .layers
            .iter()
            .flatten()
            .any(|layer| matches!(layer.name, Name::Tone | Name::ToneQuiet));
        if state.is_on() && toned {
            state::on_hover(look, self.tone, &self.on_base(look))
        } else {
            state::hover_layer(look, &self.rests(look, state.is_on()))
        }
    }

    /// The contrast an ink has to reach.
    fn floor(tint: Tint, graphic: bool) -> f32 {
        if tint.name == Name::ToneWord {
            return TONE_WORD_MIN;
        }
        let coloured = matches!(
            tint.name,
            Name::Icon
                | Name::Sel
                | Name::Accent
                | Name::Live
                | Name::Warning
                | Name::Danger
                | Name::Tone
                | Name::Signal
        );
        if graphic && coloured {
            GRAPHIC_MIN
        } else {
            TEXT_MIN
        }
    }

    /// The fills of a row besides the bare surface, as they are seen over the panel.
    pub(crate) fn lit(self, look: &Look) -> Vec<Color> {
        [State::Hover, State::On, State::OnHover]
            .into_iter()
            .map(|state| self.flat(look, state))
            .filter(|fill| fill.a > 0.0)
            .map(|fill| state::over(fill, look.colors.panel))
            .collect()
    }

    /// The ink `tint` of the part in `state`, fitted to what it lies on: 4.5 : 1 for words, 3 : 1
    /// for an icon (`graphic`) in a colour that is not one of text.
    fn inked(self, look: &Look, state: State, tint: Tint, graphic: bool) -> Color {
        let r#as = if graphic { As::Icon } else { As::Word };
        crate::scheme::worn::colour(look, self.asked(state, tint, r#as), || {
            self.work_ink(look, state, tint, graphic)
        })
    }

    fn work_ink(self, look: &Look, state: State, tint: Tint, graphic: bool) -> Color {
        let floor = Self::floor(tint, graphic);
        let on = state.is_on();
        let ink = match tint.name {
            Name::Tone if state == State::OnDisabled => {
                state::on_ink_quiet(look, self.tone, &self.on_base(look), floor)
            }
            Name::Tone => state::on_ink(look, self.tone, &self.on_base(look), floor),
            Name::Signal if self.part == Part::KeyTone => {
                let want = self.tone.colour(look).unwrap_or(look.materials.icon);
                self.fit(look, on, want, floor)
            }
            // The signal is found together with its plate: it already reads there.
            Name::Signal => self.signal(look).ink,
            Name::ToneSign => state::bare_plate(look, self.tone).1,
            Name::ToneWord => {
                let grounds = self.filled(look, self.style(state).fill);
                let ground = grounds.as_slice().first().copied();
                self.tone_word(look, ground.unwrap_or(look.colors.panel), floor)
            }
            name => {
                let want = self.colour(look, state, Tint::new(name, 1.0));
                // A disabled part is outside the contrast rule, and on a list a fitted ink would
                // be brighter than the same words of a list beside it.
                let raw = state == State::Disabled
                    && matches!(self.part, Part::Select | Part::SelectInTray | Part::Field);
                if self.part.is_row() {
                    if matches!(state, State::Disabled | State::OnDisabled) {
                        want
                    } else {
                        let rests = Spot::Raise.rests(look);
                        let mut grounds =
                            state::grounds(look, Shows::Row, &rests).as_slice().to_vec();
                        grounds.extend(self.lit(look));
                        crate::ink::fit(want, &grounds, TEXT_MIN)
                    }
                } else if raw || (name == Name::T1 && self.own_tint(look, on).is_some()) {
                    // On a tint of itself the word stays: the fill and the circle gave way.
                    want
                } else {
                    self.fit(look, on, want, floor)
                }
            }
        };
        ink.scale_alpha(tint.share)
    }

    /// The colour of meaning as a word on `ground`: moved toward the text only as far as it takes to
    /// read at `floor` : 1, also when the panel is not the active one. Its veil takes the word and the
    /// ground toward what they lie on, which a badge does not know: it reads under the veil of any place.
    fn tone_word(self, look: &Look, ground: Color, floor: f32) -> Color {
        const STEPS: u8 = 20;
        let (tone, toward, c) = (self.toned(look), look.colors.text, &look.colors);
        let dim = f32::from(look.choice.recede.min(crate::theme::RECEDE_MAX)) / 100.0;
        let veils = [look.veil, c.panel, c.card, c.workspace];
        let reads = |ink: Color| {
            let under = |veil: Color| {
                let seen = |colour: Color| crate::theme::mix(colour, veil, dim);
                crate::ink::contrast(seen(ink), seen(ground)) >= floor
            };
            crate::ink::contrast(ink, ground) >= floor && veils.into_iter().all(under)
        };
        (0..=STEPS)
            .map(|step| crate::theme::mix(tone, toward, f32::from(step) / f32::from(STEPS)))
            .find(|ink| reads(*ink))
            .unwrap_or(toward)
    }

    /// The colour of the words in `state`.
    pub fn ink(self, look: &Look, state: State) -> Color {
        self.inked(look, state, self.style(state).ink, false)
    }

    /// The colour of the icon in `state`; without one of its own, of the words.
    pub fn icon(self, look: &Look, state: State) -> Color {
        match self.style(state).icon {
            Some(icon) => self.inked(look, state, icon, true),
            None => self.ink(look, state),
        }
    }

    /// The contrast the ink of the words (of the icon) was moved to in `state`; `None`: the colour of
    /// the table reads there as it is. An application says it next to an edit of the table.
    #[cfg(feature = "inspect")]
    pub fn moved(self, look: &Look, state: State, icon: bool) -> Option<f32> {
        // The words of an empty part lie on the part itself.
        let host = match self.part {
            Part::SelectEmpty => Part::Select,
            Part::FieldEmpty => Part::Field,
            part => part,
        };
        let style = self.style(state);
        let tint = if icon { style.icon? } else { style.ink };
        let on = Self { part: host, ..self };
        // Found by the kit from the start: there is no colour of the table to move.
        if matches!(
            tint.name,
            Name::Tone | Name::Signal | Name::ToneWord | Name::ToneSign
        ) {
            return None;
        }
        let whole = Tint::new(tint.name, 1.0);
        (on.inked(look, state, whole, icon) != on.colour(look, state, whole))
            .then(|| Self::floor(tint, icon))
    }

    /// The words of a closed list with nothing chosen, or of an empty field, on the plate of this part.
    /// Only their tone says that nothing is there, so they stand off the words of the part itself: a
    /// panel of a middle tone has one ink for all its words, and a plate on it has room for two.
    pub(crate) fn empty_ink(self, look: &Look, state: State) -> Color {
        let part = if self.part == Part::Field {
            Part::FieldEmpty
        } else {
            Part::SelectEmpty
        };
        let tint = style(part, state).ink;
        let quiet = self.inked(look, state, tint, false);
        if matches!(state, State::Disabled | State::OnDisabled) {
            return quiet;
        }
        crate::scheme::worn::colour(look, self.asked(state, tint, As::Empty), || {
            self.apart(look, state, quiet)
        })
    }

    /// `quiet` moved toward the plate until the words of the part are [`EMPTY_APART`] times clearer, as
    /// far as it reads there, also on a panel that is not the active one. It is found
    /// for the plate of each state: the plate is a step nearer to the words under the mouse.
    fn apart(self, look: &Look, state: State, quiet: Color) -> Color {
        const STEPS: u8 = 40;
        let dim = f32::from(look.choice.recede.min(crate::theme::RECEDE_MAX)) / 100.0;
        let seen = |colour: Color| crate::theme::mix(colour, look.veil, dim);
        let plate = match self.part {
            Part::Field => {
                crate::theme::under_words(self.flat(look, state), self.flat(look, State::Rest))
            }
            _ => self.flat(look, state),
        };
        let rests = Spot::Raise.rests(look);
        let grounds: Vec<Color> = (rests.as_slice().iter())
            .map(|rest| state::over(plate, *rest))
            .collect();
        let on_all = |of: &dyn Fn(Color) -> f32| {
            (grounds.iter()).fold(f32::INFINITY, |least, ground| least.min(of(*ground)))
        };
        let clear = |ink: Color| on_all(&|ground| crate::ink::contrast(ink, ground));
        let reads = |ink: Color| {
            clear(ink) >= EMPTY_MIN
                && on_all(&|ground| crate::ink::contrast(seen(ink), seen(ground))) >= EMPTY_MIN
        };
        let words = clear(self.ink(look, state));
        let plate = state::over(plate, look.materials.raise);
        let mut found = quiet;
        for step in 0..STEPS {
            let ink = crate::theme::mix(quiet, plate, f32::from(step) / f32::from(STEPS));
            if step > 0 && !reads(ink) {
                break;
            }
            found = ink;
            if words >= clear(ink) * EMPTY_APART {
                break;
            }
        }
        found
    }

    /// Whether the part throws a shadow, or has light or shade inside, in some state of on: then
    /// it is drawn in a layer of its own, above the shade of what it lies in.
    pub(crate) fn is_raised(self, on: bool) -> bool {
        [
            Status::Rest,
            Status::Hover,
            Status::Pressed,
            Status::Disabled,
        ]
        .into_iter()
        .any(|status| {
            self.style(State::of(status, on))
                .shadow
                .iter()
                .any(Option::is_some)
        })
    }

    /// The colour of a layer of `shade` that names `own` itself.
    fn shade_colour(self, look: &Look, state: State, shade: Shade, own: ShadowColor) -> Color {
        match (shade.tint, own) {
            (Some(tint), _) => self.colour(look, state, tint),
            (None, own) => crate::finish::shadow_ink(look, own),
        }
    }

    /// The fill of the part in `state` as one flat colour with its layers over it: for a widget
    /// that takes one background and no more. A gradient gives its top.
    pub fn flat(self, look: &Look, state: State) -> Color {
        let style = self.style(state);
        let fill = style
            .fill
            .map_or(Color::TRANSPARENT, |tint| self.colour(look, state, tint));
        style.layers.iter().flatten().fold(fill, |under, tint| {
            let layer = self.colour(look, state, *tint);
            if under.a > 0.0 {
                state::over(layer, under)
            } else {
                layer
            }
        })
    }

    /// The border of the part in `state`; `None`: it has none.
    pub(crate) fn edge(self, look: &Look, state: State) -> Option<Color> {
        let (tint, _) = self.outline(look, state);
        tint.map(|tint| self.colour(look, state, tint))
    }

    /// Its border in the table, and where the person asks for more contrast one round every part that is
    /// told from its ground only by its fill; that of a field that is typed in is the one of the focus.
    fn outline(self, look: &Look, state: State) -> (Option<Tint>, f32) {
        let filled = matches!(
            self.part,
            Part::Button
                | Part::ButtonInTray
                | Part::Select
                | Part::SelectInTray
                | Part::Chip
                | Part::Tray
                | Part::Menu
                | Part::Field
        );
        let style = self.style(state);
        let own = style.border.filter(|_| style.border_width > 0.0);
        let seen = |tint: Tint| self.colour(look, state, tint).a > 0.0;
        if filled && look.choice.prefers.contrast == Contrast::More && !own.is_some_and(seen) {
            let typed = self.part == Part::Field && matches!(state, State::On | State::OnHover);
            let (name, width) = if typed {
                (Name::Sel, 2.0)
            } else {
                (Name::HairStrong, 1.0)
            };
            (Some(Tint::new(name, 1.0)), width)
        } else {
            (style.border, style.border_width)
        }
    }

    /// The light line along the top of the part in `state`.
    pub(crate) fn top(self, look: &Look, state: State) -> Option<Color> {
        self.style(state)
            .top
            .map(|tint| self.colour(look, state, tint))
    }

    /// The width of its border, points at one device pixel or more each.
    pub(crate) fn edge_width(self, look: &Look, state: State) -> f32 {
        let (_, width) = self.outline(look, state);
        crate::scheme::Shape::hairline(look.choice.scale) * width
    }

    /// The bar at its left edge on the way between two statuses.
    pub(crate) fn mark(self, look: &Look, between: Between, on: bool) -> Color {
        between.colour(|status| {
            let state = State::of(status, on);
            self.style(state)
                .mark
                .map_or(Color::TRANSPARENT, |tint| self.colour(look, state, tint))
        })
    }

    /// Its opacity in `state`.
    pub fn opacity(self, state: State) -> f32 {
        self.style(state).opacity
    }

    /// Whether its words are strong, off or on.
    pub(crate) fn is_strong(self, on: bool) -> bool {
        self.style(State::of(Status::Rest, on)).weight >= STRONG
    }

    /// How thick it is in `state`.
    pub(crate) fn width(self, state: State) -> f32 {
        self.style(state).width
    }

    /// How tall it is in `state`.
    pub(crate) fn height(self, state: State) -> f32 {
        self.style(state).height
    }

    /// The box of the part in `state`.
    pub fn drawn(self, look: &Look, state: State) -> Drawn {
        let style = self.style(state);
        let (ring, ring_width) = self.outline(look, state);
        let mut drawn = Drawn {
            fill: match style.fill {
                None => Flat::None,
                Some(Tint {
                    name: Name::Plate,
                    share,
                }) => {
                    let [top, bottom] = look.materials.plate;
                    Flat::Two {
                        // From the top down, as in CSS.
                        angle: 180.0,
                        from: top.scale_alpha(share),
                        to: bottom.scale_alpha(share),
                    }
                }
                Some(tint) => Flat::One(self.laid(look, state, tint)),
            },
            ring: ring.map(|tint| match tint.name {
                // On a border the tone is a line, not a layer: the colour of the words.
                Name::Tone => self.inked(look, state, tint, true),
                _ => self.colour(look, state, tint),
            }),
            ring_width,
            light: style.light.map(|beam| {
                (
                    beam.angle,
                    self.colour(look, state, beam.from),
                    self.colour(look, state, beam.to),
                )
            }),
            layers: style
                .layers
                .map(|tint| tint.map(|tint| self.colour(look, state, tint))),
            ..Drawn::NOTHING
        };
        for shade in style.shadow.iter().flatten() {
            for layer in crate::standard::shadow(shade.token).iter() {
                drawn.shadow(
                    look,
                    layer,
                    self.shade_colour(look, state, *shade, layer.color),
                );
            }
        }
        drawn
    }

    /// The box of the part on its way between two statuses.
    pub fn between(self, look: &Look, between: Between, on: bool) -> Drawn {
        let to = self.drawn(look, State::of(between.to, on));
        if between.is_still() {
            return to;
        }
        self.drawn(look, State::of(between.from, on))
            .mix(to, between.progress)
    }

    /// How far the shadows of the part reach past its box, in every state. Light is not counted: it
    /// spills onto the neighbours, and it follows the Glow setting, which must not move the layout.
    pub fn room(self, look: &Look) -> Overflow {
        let mut room = Overflow::ZERO;
        for state in State::ALL {
            for shade in self.style(state).shadow.iter().flatten() {
                for layer in crate::standard::shadow(shade.token).iter() {
                    if layer.inset || matches!(layer.color, ShadowColor::Glow(_)) {
                        continue;
                    }
                    room = room.max(crate::finish::reach(
                        layer,
                        self.shade_colour(look, state, *shade, layer.color),
                    ));
                }
            }
        }
        room
    }

    /// Whether pressing changes the box or the ink: otherwise a press is the hover and the circle.
    pub(crate) fn press_shows(self, on: bool) -> bool {
        self.style(State::of(Status::Pressed, on)) != self.style(State::of(Status::Hover, on))
    }
}

/// Draws the box of `part` in `state` on `bounds` with corner `radius`.
pub fn paint(
    renderer: &mut iced::Renderer,
    bounds: Rectangle,
    radius: f32,
    part: impl Into<Case>,
    state: State,
) {
    let case = part.into();
    crate::scheme::with(|look| {
        let drawn = case.drawn(look, state);
        // A card is as high as its content, a fraction of a pixel too: its fill is moved to whole
        // pixels by the renderer, together with the words on it.
        if case.part == Part::Card {
            drawn.paint_as_laid(renderer, look, bounds, radius.into());
        } else {
            drawn.paint(renderer, look, bounds, radius.into());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ink::contrast;

    /// A chosen chip on a plate of a middle tone: the word stays the main text colour and reads at
    /// rest and under the press circle; the circle and the fill give way. In the kit's own palettes
    /// they are what the table says.
    ///
    /// The colours are of the look Cognac: its plate has dark and light veins, and the chip that is off
    /// is not the colour of the plate.
    #[test]
    #[allow(
        clippy::disallowed_methods,
        reason = "the measured colours of a look that is not the kit's own"
    )]
    fn a_chosen_chip_keeps_its_word_on_a_middle_tone() {
        let chip = Case::from(Part::Chip);
        crate::scheme::with(|look| {
            assert_eq!(
                chip.own_tint(look, true),
                Some((0.22, look.materials.ripple_hold))
            );
            assert_eq!(chip.own_tint(look, false), None, "off it is a plain fill");
        });
        let middle = Color::from_rgb8(0x80, 0x4a, 0x20);
        let off = Color::from_rgb8(0x8f, 0x54, 0x29);
        let veins = (
            Color::from_rgb8(0x4d, 0x29, 0x0f),
            Color::from_rgb8(0x8b, 0x56, 0x2d),
        );
        // Under the words of the chips in Export, measured in the window.
        let under_a_word = Color::from_rgb8(0x86, 0x50, 0x22);
        for (dark, light, word) in [(middle, middle, middle), (veins.0, veins.1, under_a_word)] {
            crate::scheme::with(|look| {
                let mut look = *look;
                look.materials.t1 = Color::WHITE;
                look.materials.raise = middle;
                look.colors.control = off;
                look.ground = crate::scheme::Span { dark, light };
                look.veil = middle;
                for state in [State::On, State::OnHover, State::OnPress] {
                    assert_eq!(chip.ink(&look, state), Color::WHITE, "{state:?}");
                }
                let (share, circle) = chip.own_tint(&look, true).expect("reads");
                assert!(share <= 0.22 && circle.a < look.materials.ripple_hold.a);
                let lit = state::over(Color::WHITE.scale_alpha(share), word);
                assert!(contrast(lit, off) >= state::CHIP_ON_APART);
                assert!(contrast(Color::WHITE, state::over(circle, lit)) >= TEXT_MIN);
            });
        }
    }

    /// Where panels are glass over a picture, a chip that goes on keeps its plate and is a lighter one: no share
    /// of white alone is seen on a dark spot and reads on a light one.
    #[test]
    fn a_chosen_chip_on_glass_is_a_plate() {
        let chip = Case::from(Part::Chip);
        crate::scheme::with(|look| {
            let mut look = *look;
            let (dark, light) = (
                crate::theme::mix(look.colors.panel, Color::BLACK, 0.7),
                crate::theme::mix(look.colors.panel, Color::WHITE, 0.4),
            );
            look.ground = crate::scheme::Span { dark, light };
            look.palette.sheer = Some(look.ground);
            let fill = |look: &Look, state: State| {
                let tint = chip.style(state).fill.expect("a fill");
                chip.colour(look, state, tint)
            };
            let (off, on) = (fill(&look, State::Rest), fill(&look, State::On));
            assert!(on.a >= 1.0, "{on:?}");
            assert!(
                contrast(on, off) >= state::NEUTRAL_ON_APART,
                "{on:?} {off:?}"
            );
            assert!(contrast(chip.ink(&look, State::On), on) >= TEXT_MIN);
            // Materials are off: nothing is behind the panel, and the chip is as in any look.
            look.choice.sheets = false;
            assert!(fill(&look, State::On).a < 1.0);
        });
    }

    /// On a panel of a middle tone every word is one ink; on a light plate there the words of a
    /// list with nothing chosen are quieter all the same, and still read.
    #[test]
    #[allow(
        clippy::disallowed_methods,
        reason = "the measured colours of a look that is not the kit's own"
    )]
    fn nothing_chosen_is_quieter_on_a_middle_tone() {
        let ground = Color::from_rgb8(0xb9, 0xbb, 0xbd);
        let ink = Color::from_rgb8(0x0f, 0x10, 0x13);
        crate::scheme::with(|look| {
            let mut look = *look;
            (look.materials.t1, look.materials.t2, look.materials.t3) = (ink, ink, ink);
            look.colors.text = ink;
            look.materials.raise = ground;
            let plate = Color::from_rgb8(0xd0, 0xd1, 0xd3);
            look.materials.plate = [plate; 2];
            look.ground = crate::scheme::Span {
                dark: ground,
                light: ground,
            };
            look.veil = Color::from_rgb8(0xab, 0xac, 0xaf);
            let list = Case::from(Part::Select);
            for state in [State::Rest, State::Hover] {
                let plate = state::over(list.flat(&look, state), ground);
                let words = contrast(list.ink(&look, state), plate);
                let empty = contrast(list.empty_ink(&look, state), plate);
                assert!(empty >= TEXT_MIN, "{state:?}: {empty:.2}");
                assert!(words >= empty * 1.4, "{state:?}: {words:.2}, {empty:.2}");
            }
        });
    }
}
