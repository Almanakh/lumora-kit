//! A word button: a word and, if needed, an icon on its left.
//! States look the same as on a key (`kit::parts::key`): rest, hover, a circle
//! spreading on press, faded when there is no action; a switched-on button is
//! filled and lit (`materials.on`).
//!
//! Two kinds:
//! - **standalone**: the kit's neutral border (`hair_strong`) on a raised fill
//!   (`raise`), for actions such as "Open window" or "Clear filters"; on hover a
//!   `hover` fill and a brighter border;
//! - **in a tray** (`in_tray`): flat at rest, a `hover` fill only on hover (tray
//!   items, the action strip above a block).
//!
//! Colors, radius and timing come only from `Look` and `kit::motion`, so the look
//! is consistent in all themes and in both renderers.

use std::borrow::Cow;

use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::widget::canvas::Frame;
use iced::widget::container;
use iced::{
    Color, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse, touch,
    window,
};

use crate::finish;
pub use crate::form::{Size as PartSize, Variant};
use crate::icon::{self as icons, Icon};
use crate::light::disc_in;
use crate::light::faded;
use crate::meaning::{self, Meaning, Role as Means};
use crate::ripple::{Ripple, Still};
use crate::state::{self, Shows, Spot, Status, Tone};
use crate::style::{Case, Part, State as Pseudo};
use crate::transition::{Between, Fade};
use crate::{ink, motion, scheme as look};

/// The mark of what is left out of a row, the same in every language.
pub(crate) const LEFT_OUT: &str = "…";

/// The height of a regular word button.
pub const HEIGHT: f32 = crate::standard::ROW_CONTROL;
/// The icon to the left of the word.
pub(crate) const ICON: f32 = crate::standard::scale::SPACE_4;
/// The gap between the icon and the word.
const ICON_GAP: f32 = crate::standard::scale::SPACE_1_5;
/// Left and right padding of a standalone button: it needs air before the border.
fn free_pad() -> f32 {
    crate::standard::BUTTON.live().pad_left
}
/// Padding of a tray item: the tray itself already gives room around it.
fn tray_side_pad() -> f32 {
    crate::standard::BUTTON_IN_TRAY.live().pad_left
}

fn side_pad(tray: bool) -> f32 {
    if tray { tray_side_pad() } else { free_pad() }
}

/// The press circle grows to 1.6 button widths (a key uses 2.6 sides: it is square).
const SPREAD: f32 = 1.6;
/// The frozen circle for static reference renders.
const HELD_SPREAD: f32 = 0.8;

/// Room an icon takes before the word, or none.
pub(crate) fn icon_room(icon: bool) -> f32 {
    if icon { ICON + ICON_GAP } else { 0.0 }
}

/// The closed face of a [`select`](super::select): the same plate, with the words at the left and
/// the arrow of a dropdown at the right. It does not take the press: what holds it opens on it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Face {
    pub enabled: bool,
    pub width: Length,
    /// Room of the longest content, icon included: the width of a plate with [`Length::Shrink`].
    pub content: f32,
    /// Nothing is chosen: the words are a placeholder, in the quiet ink.
    pub quiet: bool,
}

impl Face {
    /// Room at the right of the words: the gap, the arrow and the padding after it.
    fn tail(size: PartSize) -> f32 {
        ARROW_GAP + crate::parts::chevron::BOX + Self::arrow_pad(size)
    }

    fn arrow_pad(size: PartSize) -> f32 {
        if size == PartSize::Sm {
            crate::standard::scale::SPACE_1
        } else {
            crate::standard::scale::SPACE_2
        }
    }

    /// Width of a plate of `size` around its longest content.
    pub fn natural(&self, size: PartSize) -> f32 {
        size.button().pad_left + self.content + Self::tail(size)
    }
}

/// Between the words of a face and its arrow.
const ARROW_GAP: f32 = crate::standard::scale::SPACE_1_5;

/// The width of a button with the word `words` at `TEXT_SM` (with an icon if
/// `glyph`): padding, icon, gap and the word as measured by the font. For rows
/// that reserve the room in advance.
pub fn width(words: &str, glyph: bool) -> f32 {
    measure(words, glyph, free_pad(), &[Part::Button])
}

/// The width of a list-row button (`Word::in_row`) with the word `words`: 8 / 8 padding.
pub fn width_in_row(words: &str) -> f32 {
    measure(words, false, ROW.live().pad_left, &[Part::Button])
}

/// The room for a list-row button: the gap to the neighbor on the left plus the
/// button. Rows that reserve room for a name set aside exactly this much.
pub fn row_slot(words: &str) -> f32 {
    ROW.live().gap + width_in_row(words)
}

/// A button in a list row together with its room: a `ROW_BUTTON.gap` gap on the
/// left and a [`PartSize::Sm`] button, [`row_slot`] wide in total. The row that
/// holds it adds no gap of its own before it. `id` goes to the button itself, so
/// tests and automation can find it.
pub fn in_row<'a, M: Clone + 'a>(
    words: &'a str,
    on_press: M,
    tip: &'a str,
    id: iced::widget::Id,
) -> Element<'a, M> {
    iced::widget::row![
        iced::widget::space().width(ROW.live().gap),
        container(word(words).size(PartSize::Sm).on_press(on_press).tip(tip)).id(id),
    ]
    .align_y(iced::Alignment::Center)
    .into()
}

/// The size of a button in a list row.
const ROW: crate::standard::Kind = crate::standard::ROW_BUTTON;

/// The width of a tray item (`in_tray`) with the word `words`: its padding is narrower.
pub fn width_in_tray(words: &str, glyph: bool) -> f32 {
    measure(
        words,
        glyph,
        tray_side_pad(),
        &[Part::ButtonInTray, Part::Segment],
    )
}

/// `parts` are the looks the word may have there: it is measured in the heaviest of their weights.
fn measure(words: &str, glyph: bool, pad: f32, parts: &[Part]) -> f32 {
    let strong = parts.iter().any(|part| {
        let case = Case::from(*part);
        case.is_strong(false) || case.is_strong(true)
    });
    let text = crate::measure::measured(
        words,
        crate::measure::Face::new(
            crate::standard::text(crate::standard::scale::TEXT_SM),
            kind_of(strong),
        ),
    );
    // An icon alone has no gap after it: there is no word to keep it from.
    let gap = if words.is_empty() { 0.0 } else { ICON_GAP };
    pad + if glyph { ICON + gap } else { 0.0 } + text.ceil() + pad
}

/// The look of a tab: whether it is selected, and whether it has a `TAB` plate at
/// rest (a tab of a group) or not (a text tab).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Tab {
    /// The tab is the open one.
    pub active: bool,
    /// The tab has a plate at rest.
    pub filled: bool,
}

/// A word button; built by chaining and turned into an element with `into()`.
pub struct Word<'a, M> {
    words: String,
    /// A quiet tail after the word, such as a counter ("More sounds... 12").
    tail: Option<String>,
    /// The look of the tail: a number in monospace 11, or a mark in the selection
    /// color ("there are results" when there is no room for the number).
    tail_look: TailLook,
    glyph: Option<Icon>,
    /// A colored dot in place of the icon (for example an equalizer band color).
    dot: Option<Color>,
    on_press: Option<M>,
    on: bool,
    /// On its way between off and on ([`Word::checked_share`]).
    way: Option<f32>,
    /// Primary, "do it": filled with the selection color.
    main: bool,
    /// The colour of meaning: lit in it when on; when off, border and word in it (the
    /// destructive button of a "you will lose data" dialog is the `Danger` tone).
    tone: Tone,
    /// The tone holds because of another part ([`Word::indirect`]).
    indirect: bool,
    /// A state shown without a mouse.
    status: Option<Status>,
    /// Bold word (the main button of a question dialog).
    strong: bool,
    /// Bold or not, in the width of the bold word ([`Word::strong_when`]).
    weighs: Option<bool>,
    /// A tab on a panel that is not the active one ([`Word::quiet`]).
    quiet: bool,
    /// The selected item of a segmented control: a raised plate in the tray.
    chosen: bool,
    /// One choice of several ([`Word::chosen`]), chosen or not.
    segment: bool,
    /// A choice chip: `Some(selected)`.
    chip: Option<bool>,
    /// A tab: whether it is selected and has a `TAB` plate at rest.
    tab: Option<Tab>,
    /// Custom side padding (tabs: 12 in a group, 8 as text).
    pad: Option<f32>,
    tray: bool,
    /// It lies on the bar of a window ([`Word::on_bar`]).
    bar: bool,
    height: f32,
    /// Minimum width: buttons of one column have the same width.
    min_width: f32,
    /// It takes the room it is in, or a share of it ([`Word::width`]).
    fills: Option<Length>,
    /// A square of this side with the word in its middle ([`Word::square`]).
    square: Option<f32>,
    /// No plate at rest ([`Word::bare`]).
    bare: bool,
    text_size: f32,
    tip: Option<&'a str>,
    id: Option<&'static str>,
    /// Where the press circle of a shown press stands ([`Word::pressed_at`]).
    circle: Option<Point>,
    /// Focused from the first frame, for the "focus" catalog sample.
    focused: bool,
    /// Its name for tests and MCP where the words do not name it.
    name: Option<Cow<'a, str>>,
    /// A part after the words, inside the plate.
    trailing: Option<Element<'a, M>>,
    /// Its role when it is not a plain button: a choice of segments is a radio.
    role: Option<Means>,
    /// The plate is the closed face of a select.
    face: Option<Face>,
    /// The press is for the part around it ([`Word::opens`]).
    opens: bool,
}

/// A button with the word `words`.
#[doc(alias = "button")]
pub fn word<'a, M>(words: impl Into<String>) -> Word<'a, M> {
    Word {
        words: words.into(),
        tail: None,
        tail_look: TailLook::Quiet,
        glyph: None,
        dot: None,
        on_press: None,
        on: false,
        way: None,
        main: false,
        tone: Tone::Neutral,
        indirect: false,
        status: None,
        strong: false,
        weighs: None,
        quiet: false,
        chosen: false,
        segment: false,
        chip: None,
        tab: None,
        pad: None,
        tray: false,
        bar: false,
        height: HEIGHT,
        min_width: 0.0,
        fills: None,
        square: None,
        bare: false,
        text_size: crate::standard::text(crate::standard::scale::TEXT_SM),
        tip: None,
        id: None,
        circle: None,
        focused: false,
        name: None,
        trailing: None,
        role: None,
        face: None,
        opens: false,
    }
}

impl<'a, M> Word<'a, M> {
    /// The plate is the closed face of a select ([`Face`]). It tells no meaning of its own: the
    /// select does.
    pub(crate) fn face(self, face: Face) -> Self {
        Self {
            face: Some(face),
            ..self
        }
    }

    /// Its role when it is not a plain button: `Radio` for a choice of segments.
    #[must_use]
    pub fn role(self, role: Means) -> Self {
        Self {
            role: Some(role),
            ..self
        }
    }

    /// Its name when the words do not name it (a glyph without words, a counter).
    #[allow(dead_code, reason = "the name guard gives names where words do not")]
    #[must_use]
    pub fn name(self, name: impl Into<Cow<'a, str>>) -> Self {
        Self {
            name: Some(name.into()),
            ..self
        }
    }

    /// A part after the words, inside the plate: a count, a small meter, an icon. It is shown
    /// only — a press on it is a press of the button.
    #[must_use]
    pub fn trailing(self, part: impl Into<Element<'a, M>>) -> Self {
        Self {
            trailing: Some(part.into()),
            ..self
        }
    }

    /// A quiet tail: a counter in the `t3` color, same size, after a space.
    #[must_use]
    pub fn tail(self, tail: impl Into<String>) -> Self {
        Self {
            tail: Some(tail.into()),
            ..self
        }
    }

    /// The tail is a number in monospace 11 in the secondary text color (`Mono`)
    /// or a mark in the selection color (`Mark`).
    #[must_use]
    pub(crate) fn tail_look(self, tail_look: TailLook) -> Self {
        Self { tail_look, ..self }
    }

    /// An icon to the left of the word.
    #[must_use]
    pub fn glyph(self, glyph: impl Into<Icon>) -> Self {
        Self {
            glyph: Some(glyph.into()),
            ..self
        }
    }

    /// A colored dot to the left of the word in place of the icon, in its own color.
    #[must_use]
    pub fn dot(self, colour: Color) -> Self {
        Self {
            dot: Some(colour),
            ..self
        }
    }

    /// The look, like a web `variant`: primary is filled with the selection color
    /// and the word color is adjusted to it (for bright selection colors it can
    /// be black); destructive is the regular button plate with the border (3 : 1)
    /// and the word (4.5 : 1) in `danger`, no red fill; quiet is a tray item.
    #[must_use]
    pub fn variant(self, variant: Variant) -> Self {
        Self {
            main: variant == Variant::Primary,
            // The destructive variant is the `Danger` tone; another variant drops it.
            tone: match (variant, self.tone) {
                (Variant::Danger, _) => Tone::Danger,
                (_, Tone::Danger) => Tone::Neutral,
                (_, tone) => tone,
            },
            tray: variant == Variant::Ghost,
            ..self
        }
    }

    /// It lies on the bar of a window, beside the trays of the bar and in none of them: its look is
    /// the row `button-on-bar` of the style table.
    #[must_use]
    pub fn on_bar(self) -> Self {
        Self { bar: true, ..self }
    }

    /// Bold word.
    #[must_use]
    pub fn strong(self) -> Self {
        Self {
            strong: true,
            ..self
        }
    }

    /// Bold when `strong`, and in the width of the bold word either way: what stands beside it does
    /// not move when it changes.
    #[must_use]
    pub fn strong_when(self, strong: bool) -> Self {
        Self {
            weighs: Some(strong),
            ..self
        }
    }

    /// A tab on a panel that is not the active one: its word speaks as quietly as the heading of a
    /// section ([`heading`](crate::parts::section::heading)), open or not, and in full under the
    /// mouse. The plate of the open tab stays. The chosen key of a tray ([`Word::chosen`]) has it too:
    /// its word is as quiet as its neighbours', its plate tells it from them. No other word has it.
    #[must_use]
    pub fn quiet(self, quiet: bool) -> Self {
        Self { quiet, ..self }
    }

    /// Size, like a web `size`: height and padding come from the table ([`PartSize::button`]).
    #[must_use]
    pub fn size(self, size: PartSize) -> Self {
        let kind = size.button();
        Self {
            height: kind.height,
            // Only the row size has its own sides; the others keep what the part set.
            pad: if size == PartSize::Sm {
                Some(kind.pad_left)
            } else {
                self.pad
            },
            ..self
        }
    }

    /// A whole table measure: height and side padding (`Kind`, `kit::standard`).
    /// The size is not set as a number.
    #[must_use]
    pub fn kind(self, kind: crate::standard::Kind) -> Self {
        Self {
            height: kind.height,
            pad: Some(kind.pad_left),
            ..self
        }
    }

    /// Height and side padding as raw numbers, only for negative tests that draw a broken size outside
    /// the table.
    #[cfg(any(test, feature = "testing"))]
    #[doc(hidden)] // Lumora's tests; no semver promise.
    #[must_use]
    pub fn px_for_test(self, height: Option<f32>, pad: Option<f32>) -> Self {
        Self {
            height: height.unwrap_or(self.height),
            pad: pad.or(self.pad),
            ..self
        }
    }

    /// A press sends `message`.
    #[must_use]
    pub fn on_press(self, message: M) -> Self {
        Self {
            on_press: Some(message),
            ..self
        }
    }

    /// The button opens what is around it, a [`popover`](super::popover) or a
    /// [`menu::dropdown`](super::menu::dropdown): it answers the mouse as any other and leaves the
    /// press to it.
    #[must_use]
    pub fn opens(self) -> Self {
        Self {
            opens: true,
            ..self
        }
    }

    /// A press action if there is one; without it the button is faded and inert.
    #[must_use]
    pub fn on_press_maybe(self, message: Option<M>) -> Self {
        Self {
            on_press: message,
            ..self
        }
    }

    /// Switched on (`:checked`): flat — its tone at `state::ON_SHARE` over the button
    /// and the word in the tone, no light at any Glow (a toggle, a selected item, a countdown in
    /// progress).
    #[must_use]
    pub fn checked(self, checked: bool) -> Self {
        Self {
            on: checked,
            way: None,
            ..self
        }
    }

    /// Switched on by `share` of the way from off (0) to on (1): the plate, the word and the icon are
    /// the mix of the two looks, and at the ends exactly one of them. For a button that lights up
    /// together with what it opens.
    #[must_use]
    pub fn checked_share(self, share: f32) -> Self {
        Self {
            on: share >= 0.5,
            way: (share > 0.0 && share < 1.0).then_some(share),
            ..self
        }
    }

    /// The colour of meaning ([`Tone`]), like `.btn-warning`: a button that is on lights in it, one
    /// that is off has its border and word in it. `Danger` is the destructive variant.
    #[must_use]
    pub fn tone(self, tone: Tone) -> Self {
        Self { tone, ..self }
    }

    /// The tone of a button that is off holds because of another part, not of this one (a row
    /// switched off because another row took the focus): its border at half strength and its word in `t2`, quieter than
    /// the same tone set on the button itself.
    #[must_use]
    pub fn indirect(self, indirect: bool) -> Self {
        Self { indirect, ..self }
    }

    /// Show in state `status` without a mouse (catalog, reference renders): hover lays the
    /// highlight, pressed adds the frozen press circle in the middle, disabled fades the button as
    /// if it had no action.
    #[must_use]
    pub fn status(self, status: Status) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }

    /// A choice chip: a `hair_strong` ring, `t2` word; selected is filled with
    /// the selection color with a `sel` ring, `t1` word.
    #[must_use]
    pub(crate) fn chip(self, selected: bool) -> Self {
        Self {
            chip: Some(selected),
            ..self
        }
    }

    /// A tab (`kit::parts::tab`): the selected one is accent with a white word.
    #[must_use]
    pub(crate) fn tab(self, tab: Tab) -> Self {
        Self {
            tab: Some(tab),
            ..self
        }
    }

    /// Custom side padding, for kit parts only (tabs: 12 in a group, 8 as text);
    /// outside the kit use [`Word::kind`].
    #[must_use]
    pub(crate) fn pad(self, pad: f32) -> Self {
        Self {
            pad: Some(pad),
            ..self
        }
    }

    /// The selected item of a segmented control: a raised `plate` with a light top
    /// edge and a shadow; `t1` word.
    #[must_use]
    pub fn chosen(self, chosen: bool) -> Self {
        Self {
            chosen,
            segment: true,
            ..self
        }
    }

    /// Its width. `Length::Fill`: all the room it is in, a cell of a grid or a row of its own, with the word in
    /// the middle (`w-full`). A number: at least so wide, with the word on the left and the rest empty, so that
    /// buttons of one column have the same width.
    #[must_use]
    pub fn width(self, width: impl Into<Length>) -> Self {
        let (min_width, fills) = match width.into() {
            Length::Fixed(width) => (width, None),
            Length::Shrink => (0.0, None),
            fills => (0.0, Some(fills)),
        };
        Self {
            min_width,
            fills,
            ..self
        }
    }

    /// A square of side `side` with the word in its middle: a one-letter toggle of a row (M, S),
    /// whose letters differ in width while the squares of one column line up.
    #[must_use]
    pub fn square(self, side: f32) -> Self {
        Self {
            height: side,
            min_width: side,
            square: Some(side),
            pad: Some(0.0),
            ..self
        }
    }

    /// A square that grew sideways for a longer word, still in its middle: a number of three digits.
    pub(crate) fn wide(self, width: f32) -> Self {
        Self {
            square: Some(width),
            min_width: width,
            ..self
        }
    }

    /// No plate at rest: under the mouse the quiet step of a ghost button, and while the button is on
    /// the plate of its tone. For toggles that repeat in every row of a list, where a column of plates
    /// would be louder than the rows.
    /// The size and the place of the press are the same; its look is the row `button-letter` of the
    /// style table.
    #[must_use]
    pub fn bare(self) -> Self {
        Self { bare: true, ..self }
    }

    /// Word size (`TEXT_SM` by default).
    #[must_use]
    pub fn text_size(self, text_size: f32) -> Self {
        Self { text_size, ..self }
    }

    /// A tooltip on hover.
    #[must_use]
    pub fn tip(self, tip: &'a str) -> Self {
        Self {
            tip: Some(tip),
            ..self
        }
    }

    /// The id of the button frame: window tests find the button by it, and the
    /// window moves focus to it.
    #[must_use]
    pub fn id(self, id: &'static str) -> Self {
        Self {
            id: Some(id),
            ..self
        }
    }

    /// Switched off (`disabled`): it keeps its look at half strength and takes no press, as one without an
    /// action.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(Status::Disabled)
        } else {
            self
        }
    }

    /// Show held down with the press circle from `at` (from the top left corner) instead of the
    /// middle (reference frames).
    #[must_use]
    pub fn pressed_at(self, at: Point) -> Self {
        Self {
            status: Some(Status::Pressed),
            circle: Some(at),
            ..self
        }
    }

    /// Show with keyboard focus without Tab (catalog, reference renders): a
    /// button with an action starts focused; without an action there is no focus.
    #[must_use]
    pub fn focused(self) -> Self {
        Self {
            focused: true,
            ..self
        }
    }
}

/// The row of the size table a button of `height` with the side padding `pad` takes, and its name.
/// The part keeps the built-in numbers it was given; the live ones are taken when it is drawn.
fn measure_of(
    height: f32,
    pad: Option<f32>,
    tray: bool,
) -> Option<(crate::standard::Kind, &'static str)> {
    use crate::standard::{BUTTON, BUTTON_IN_TRAY, ROW_BUTTON};
    let same = |number: f32, built_in: f32, live: f32| number == built_in || number == live;
    [
        (ROW_BUTTON, "ROW_BUTTON"),
        (BUTTON_IN_TRAY, "BUTTON_IN_TRAY"),
        (BUTTON, "BUTTON"),
    ]
    .into_iter()
    .filter(|(_, name)| tray || *name != "BUTTON_IN_TRAY")
    .find(|(kind, _)| {
        let live = kind.live();
        same(height, kind.height, live.height)
            && same(pad.unwrap_or(side_pad(tray)), kind.pad_left, live.pad_left)
    })
}

/// What the inspector says about this word button.
#[cfg(feature = "inspect")]
fn inspected<M>(word: &Word<'_, M>) -> crate::inspect::Spec {
    use crate::inspect::Spec;
    use crate::standard::BUTTON;
    let body = crate::standard::text(crate::standard::scale::TEXT_SM);
    let measure = measure_of(word.height, word.pad, word.tray);
    let pad = match measure {
        Some((kind, _)) => kind.live().pad_left,
        None => word.pad.unwrap_or(side_pad(word.tray)),
    };
    let plain = word.tab.is_none() && word.chip.is_none();
    let (variant, colours): (_, &'static [(&str, &str)]) = if word.on {
        ("", &[("fill", "on")])
    } else if word.tone == Tone::Danger && !word.main {
        (
            "danger",
            &[("fill", "raise"), ("border", "danger"), ("word", "danger")],
        )
    } else if word.main {
        ("primary", &[("fill", "accent_fill")])
    } else if word.tray {
        ("ghost", &[("fill on hover", "hover")])
    } else if plain {
        ("secondary", &[("fill", "raise"), ("border", "hair_strong")])
    } else {
        ("", &[])
    };
    let (radius, shadow) = look::with(|look| {
        let radius = if word.tray {
            look.shape.key
        } else {
            BUTTON.live_r()
        };
        let shadow = if word.main || word.on || word.chosen {
            Case::from(Part::Segment).room(look)
        } else {
            finish::Overflow::ZERO
        };
        (radius, shadow)
    });
    Spec {
        part: if word.face.is_some() {
            "select"
        } else {
            "word"
        },
        variant: (plain && !variant.is_empty()).then_some(variant),
        size: [
            (PartSize::Sm, "sm"),
            (PartSize::Md, "md"),
            (PartSize::Lg, "lg"),
        ]
        .into_iter()
        .find_map(|(size, name)| (size.button().height == word.height).then_some(name)),
        measure: measure.map(|(_, name)| name),
        // One padding for both sides: the left one of the row.
        tokens: match (measure, word.text_size == body) {
            (Some((_, "ROW_BUTTON")), true) => {
                &[("padding", "kinds.row-button.pl"), ("text", "text.sm.size")]
            }
            (Some((_, "BUTTON_IN_TRAY")), true) => &[
                ("padding", "kinds.button-in-tray.pl"),
                ("text", "text.sm.size"),
            ],
            (Some((_, "BUTTON")), true) => {
                &[("padding", "kinds.button.pl"), ("text", "text.sm.size")]
            }
            (None, true) => &[("text", "text.sm.size")],
            _ => &[],
        },
        padding: iced::Padding::ZERO.left(pad).right(pad),
        radius: Some(radius),
        colours,
        shadow,
    }
}

impl<'a, M: Clone + 'a> From<Word<'a, M>> for Element<'a, M> {
    fn from(word: Word<'a, M>) -> Self {
        #[cfg(feature = "inspect")]
        let spec = inspected(&word);
        let tip = word.tip;
        let id = word.id;
        let face = word.face;
        let size = [PartSize::Sm, PartSize::Md, PartSize::Lg]
            .into_iter()
            .find(|size| size.button().height == word.height)
            .unwrap_or_default();
        let measure = measure_of(word.height, word.pad, word.tray).map(|(kind, _)| kind);
        let disabled = word.inert();
        let meaning = {
            // The words name the button; a glyph alone is named by its tip.
            let name = match (&word.name, word.words.trim()) {
                (Some(name), _) => name.to_string(),
                (None, "") => tip.map_or("", meaning::name_of_tip).to_owned(),
                (None, words) => words.to_owned(),
            };
            match (word.role, word.tab, word.chip) {
                (Some(Means::Radio), ..) => Meaning::new(Means::Radio, name).selected(word.chosen),
                (Some(role), ..) => Meaning::new(role, name),
                (None, Some(tab), _) => Meaning::new(Means::Tab, name).selected(tab.active),
                (None, None, Some(chosen)) => Meaning::new(Means::Toggle, name).pressed(chosen),
                (None, None, None) if word.on => Meaning::new(Means::Button, name).pressed(true),
                (None, None, None) => Meaning::new(Means::Button, name),
            }
            .disabled(disabled)
        };
        // «…» when the room is short (`truncate`): the word never widens the button past it.
        let bare = word.words.is_empty();
        let case = word.case();
        let way = word.way.map(|share| Way {
            ends: [word.case_when(false), word.case_when(true)],
            share,
        });
        let signal = word.signal();
        let spare = if word.strong || bare || word.face.is_some() || word.square.is_some() {
            0.0
        } else if let Some(strong) = word.weighs {
            grown(&word.words, word.text_size, strong, true)
        } else {
            spare(&word.words, word.text_size, case.0, case.1)
        };
        // Nothing beside an icon: no word, no tail, no trailing part — the icon stands alone.
        let alone = bare && word.tail.is_none() && word.trailing.is_none();
        let words = crate::text::label(word.words, word.text_size);
        let strong = word.weighs.unwrap_or(case.0.is_strong(case.1));
        let words = if word.strong || strong {
            words.strong()
        } else {
            words
        };
        // A word without its own color takes the state color from the draw style;
        // the tail is always quiet.
        let label: Element<'a, M> = match word.tail {
            Some(tail) => {
                // The tail sits on the same plate or tray as the word: `t3` is adjusted to it.
                let quiet = look::with(|look| {
                    let (spot, shows) = place_of(word.on, word.chosen, word.tray);
                    state::ink(look, spot, shows, look.materials.t3, ink::TEXT_MIN)
                });
                // A count (Mono) is one step quieter than the word: the second text tone fitted to
                // the place it lies on — the chosen plate too.
                let dim = look::with(|look| {
                    let (spot, shows) = place_of(word.on, word.chosen, word.tray);
                    state::ink(look, spot, shows, look.materials.t2, ink::TEXT_MIN)
                });
                let mono = look::with(|look| look.fonts.mono);
                let (font, color) = match word.tail_look {
                    TailLook::Quiet => (crate::theme::font(), quiet),
                    // A count of a button with no action fades with its word.
                    TailLook::Mono if disabled => (mono, faded(dim)),
                    TailLook::Mono => (mono, dim),
                    TailLook::Mark => (mono, crate::theme::selection()),
                };
                iced::widget::row![
                    words,
                    iced::widget::text(tail)
                        .size(word.text_size)
                        .font(font)
                        .color(color)
                        .wrapping(iced::widget::text::Wrapping::None),
                ]
                .spacing(match word.tail_look {
                    // A count stands 6 from the word.
                    TailLook::Mono => crate::standard::scale::SPACE_1_5,
                    _ => word.text_size * 0.3,
                })
                .into()
            }
            None => words.into(),
        };
        let label = match word.trailing {
            // Without words the part stands alone: no gap before it.
            Some(part) if bare => part,
            Some(part) => iced::widget::row![label, part]
                .spacing(crate::standard::scale::SPACE_1)
                .align_y(iced::Alignment::Center)
                .into(),
            None => label,
        };
        let raw: Element<'a, M> = Element::new(Raw {
            label,
            case,
            way,
            signal,
            quiet: word.quiet,
            spare,
            alone,
            glyph: word.glyph,
            dot: word.dot,
            main: word.main,
            tone: word.tone,
            on_press: if word.status == Some(Status::Disabled) {
                None
            } else {
                word.on_press
            },
            on: word.on,
            chip: word.chip,
            tab: word.tab,
            pad: match measure {
                Some(kind) => word.pad.map(|_| kind.live().pad_left),
                None => word.pad,
            },
            tray: word.tray,
            height: measure.map_or(word.height, |kind| kind.live().height),
            min_width: word.min_width,
            fills: word.fills.filter(|_| word.square.is_none()),
            square: word.square,
            circle: word.circle,
            status: word.status,
            focus_id: id.map(iced::widget::Id::new),
            focused: word.focused,
            face,
            opens: word.opens && word.status != Some(Status::Disabled),
            size,
        });
        let raw = if face.is_some() {
            raw
        } else {
            meaning::meant(raw, meaning)
        };
        #[cfg(feature = "inspect")]
        let raw = crate::inspect::described(raw, spec);
        let raw = match id {
            Some(id) => container(raw).id(id).into(),
            None => raw,
        };
        match tip {
            Some(tip) => crate::tip::tip(raw, crate::tip::words(tip), crate::tip::Side::Below),
            None => raw,
        }
    }
}

impl<M> Word<'_, M> {
    fn inert(&self) -> bool {
        (self.on_press.is_none() && !self.opens) || self.status == Some(Status::Disabled)
    }

    /// Its row of the style table, and whether it is on (chosen, open) there.
    fn case(&self) -> (Case, bool) {
        self.case_when(self.on)
    }

    /// [`Word::case`] of the button switched `on` or off.
    fn case_when(&self, switched: bool) -> (Case, bool) {
        let base = if self.face.is_some() {
            if self.tray {
                Part::SelectInTray
            } else {
                Part::Select
            }
        } else if self.tray {
            Part::ButtonInTray
        } else if self.bare {
            Part::ButtonLetter
        } else if self.bar {
            Part::ButtonOnBar
        } else {
            Part::Button
        };
        let (part, on) = if let Some(tab) = self.tab {
            let part = match (tab.filled, self.quiet) {
                (true, false) => Part::TabPlate,
                (true, true) => Part::TabPlateQuiet,
                (false, false) => Part::TabText,
                (false, true) => Part::TabTextQuiet,
            };
            (part, tab.active)
        } else if let Some(selected) = self.chip {
            (Part::Chip, selected)
        } else if self.main {
            (Part::ButtonMain, false)
        } else if !switched && self.tone != Tone::Neutral {
            let part = if self.indirect {
                Part::ButtonHushed
            } else {
                Part::ButtonSignal
            };
            (part, false)
        } else if switched {
            (base, true)
        } else if self.chosen {
            (Part::Segment, true)
        } else if self.segment && self.tray {
            (Part::Segment, false)
        } else {
            (base, false)
        };
        (Case::new(part, self.tone), on)
    }

    /// The tone of a button that is off and shows it in its border and word; a primary button, a
    /// tab, a chip and a button that is on do not.
    fn signal(&self) -> Option<Tone> {
        let plain = !self.on && !self.main && self.tab.is_none() && self.chip.is_none();
        (plain && self.tone != Tone::Neutral).then_some(self.tone)
    }
}

/// The typeface of a weight.
const fn kind_of(strong: bool) -> crate::measure::FontKind {
    if strong {
        crate::measure::FontKind::Bold
    } else {
        crate::measure::FontKind::Regular
    }
}

/// The room a word keeps beside it for its other weight: a word that is strong only when it is on
/// (or off) stands in the width of the wider one, so the row around it does not move.
fn spare(words: &str, size: f32, case: Case, on: bool) -> f32 {
    grown(words, size, case.is_strong(on), case.is_strong(!on))
}

/// How much wider the word is in the weight `to` than in the weight `now`; nothing if it is not.
fn grown(words: &str, size: f32, now: bool, to: bool) -> f32 {
    if now == to {
        return 0.0;
    }
    let width = |strong: bool| {
        let kind = kind_of(strong);
        crate::measure::measured(words, crate::measure::Face::new(size, kind)).ceil()
    };
    (width(to) - width(now)).max(0.0)
}

#[derive(Default)]
struct State {
    pressed: bool,
    hovered: bool,
    ripple: Option<Ripple>,
    /// Keyboard focus, as on a kit key: Tab / Shift + Tab, Enter presses, Esc and
    /// a click elsewhere remove the focus.
    focused: bool,
    /// The status the colours are on their way from (`transition-colors`).
    fade: Fade,
    /// The icon and the arrow as they were drawn last.
    icon: icons::Kept,
    arrow: icons::Kept,
}

impl iced::advanced::widget::operation::Focusable for State {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

struct Raw<'a, M> {
    /// The word is nested text: text search and screen reading see it.
    label: Element<'a, M>,
    /// Its row of the style table, and whether it is on there.
    case: (Case, bool),
    /// On its way between off and on: the two rows and how far it has gone.
    way: Option<Way>,
    /// The tone it shows while it is off.
    signal: Option<Tone>,
    /// Its panel is not the active one ([`Word::quiet`]).
    quiet: bool,
    /// The room kept for its other weight ([`spare`]).
    spare: f32,
    /// An icon or a dot with nothing beside it: no gap after it, in the middle of a square.
    alone: bool,
    glyph: Option<Icon>,
    dot: Option<Color>,
    on_press: Option<M>,
    on: bool,
    main: bool,
    tone: Tone,
    tab: Option<Tab>,
    pad: Option<f32>,
    chip: Option<bool>,
    tray: bool,
    height: f32,
    min_width: f32,
    fills: Option<Length>,
    square: Option<f32>,
    /// Where the press circle of a shown press stands ([`Word::pressed_at`]).
    circle: Option<Point>,
    status: Option<Status>,
    /// Id for focus: the window focuses the button with a `focus(id)` task; it is
    /// the same id as the frame's.
    focus_id: Option<iced::widget::Id>,
    focused: bool,
    face: Option<Face>,
    opens: bool,
    size: PartSize,
}

/// A button between off and on.
#[derive(Clone, Copy)]
struct Way {
    /// Its rows of the style table, off and on.
    ends: [(Case, bool); 2],
    /// How far it has gone from off.
    share: f32,
}

impl<M> Raw<'_, M> {
    /// What `of` gives for the button as it is; on the way between off and on — the `mix` of both.
    fn mixed<T>(&self, of: impl Fn((Case, bool)) -> T, mix: impl FnOnce(T, T, f32) -> T) -> T {
        match self.way {
            Some(Way {
                ends: [off, on],
                share,
            }) => mix(of(off), of(on), share),
            None => of(self.case),
        }
    }

    fn enabled(&self) -> bool {
        match self.face {
            Some(face) => face.enabled,
            None => self.on_press.is_some() || self.opens,
        }
    }

    /// The status it shows. The open tab without an action is not switched off, there is nowhere to go
    /// from it: only one that is [disabled](Word::disabled) fades. A quiet one is as the table has it.
    fn stands(&self, hovered: bool, held: bool) -> Status {
        let here = self.tab.is_some_and(|tab| tab.active) && !self.quiet;
        if here && !self.enabled() && self.status.is_none() {
            Status::Rest
        } else {
            Status::of(self.enabled(), hovered, held)
        }
    }

    /// Whether the press stays with the button: a face leaves it to the select around it, a button
    /// that [opens](Word::opens) something to that.
    fn keeps_press(&self) -> bool {
        self.face.is_none() && !self.opens
    }

    /// Plate rounding: in a tray as a kit key, standalone as a field or a list.
    fn radius(&self, look: &look::Look) -> f32 {
        if self.tray {
            look.shape.key
        } else {
            crate::standard::BUTTON.live_r()
        }
    }

    fn pad(&self) -> f32 {
        self.pad.unwrap_or(side_pad(self.tray))
    }

    fn icon_w(&self) -> f32 {
        match (self.glyph.is_some() || self.dot.is_some(), self.alone) {
            (false, _) => 0.0,
            (true, true) => ICON,
            (true, false) => ICON + ICON_GAP,
        }
    }
}

impl<M: Clone> Widget<M, Theme, Renderer> for Raw<'_, M> {
    fn size(&self) -> Size<Length> {
        let width = self.face.map(|face| face.width).or(self.fills);
        Size::new(width.unwrap_or(Length::Shrink), Length::Fixed(self.height))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            focused: self.focused && self.on_press.is_some(),
            ..State::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.label)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.label));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        // The label gets the room the button has inside its pads, so a long word ends in «…»
        // instead of pushing the button wider than its place.
        let face_width = self.face.map(|face| match face.width {
            Length::Fixed(width) => width.min(limits.max().width),
            Length::Shrink => face.natural(self.size).min(limits.max().width),
            Length::Fill | Length::FillPortion(_) => limits.max().width,
        });
        let room = match face_width {
            Some(width) => width - self.pad() - self.icon_w() - Face::tail(self.size),
            None => limits.max().width - 2.0 * self.pad() - self.icon_w() - self.spare,
        };
        let loose = layout::Limits::new(Size::ZERO, Size::new(room.max(0.0), f32::INFINITY));
        let label = self
            .label
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &loose);
        let size = label.size();
        let pad = self.pad();
        let own =
            || (pad + self.icon_w() + size.width.ceil() + self.spare + pad).max(self.min_width);
        // Where the room is asked to be no larger than what is in it, there is nothing to fill.
        let fills = self.fills.is_some() && !limits.compression().width;
        let filled = Some(limits.max().width).filter(|width| fills && width.is_finite());
        let width = (self.square.or(face_width)).or(filled).unwrap_or_else(own);
        // In a square, and in the room it fills, the icon and the word stand in the middle together.
        let x = match self.square.or(filled) {
            Some(width) => ((width - self.icon_w() - size.width) / 2.0).max(0.0) + self.icon_w(),
            None => pad + self.icon_w() + (self.spare / 2.0).floor(),
        };
        let label = label.move_to(Point::new(x, ((self.height - size.height) / 2.0).max(0.0)));
        layout::Node::with_children(Size::new(width, self.height), vec![label])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced::advanced::widget::Operation,
    ) {
        if let Some(label) = layout.children().next() {
            self.label
                .as_widget_mut()
                .operate(&mut tree.children[0], label, renderer, operation);
        }
        // Tab focus traversal: only a button with an action.
        if self.on_press.is_some() {
            let state = tree.state.downcast_mut::<State>();
            operation.focusable(self.focus_id.as_ref(), layout.bounds(), state);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        let over = cursor.is_over(bounds);
        // The colours start to change when the mouse arrives or leaves, not when the next frame is
        // drawn (`transition-colors`).
        if self.status.is_none() {
            state.fade.observe(self.stands(over, false));
        }
        // Keyboard focus: Enter presses, Esc removes the focus, so does a click
        // elsewhere. Space is left to the application as a global shortcut, the
        // button does not take it.
        if state.focused {
            match event {
                Event::Keyboard(iced::keyboard::Event::KeyPressed { key, .. }) => {
                    use iced::keyboard::{Key, key::Named};
                    match key {
                        Key::Named(Named::Enter) => {
                            if let Some(message) = self.on_press.clone() {
                                shell.publish(message);
                                if motion::enabled() {
                                    state.ripple = Some(keyboard_ripple(bounds.size()));
                                    shell.request_redraw();
                                }
                            }
                            shell.capture_event();
                            return;
                        }
                        Key::Named(Named::Escape) => {
                            state.focused = false;
                            shell.request_redraw();
                            shell.capture_event();
                            return;
                        }
                        _ => {}
                    }
                }
                Event::Mouse(mouse::Event::ButtonPressed(_)) if !over => {
                    state.focused = false;
                    shell.request_redraw();
                }
                _ => {}
            }
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if self.enabled() && over =>
            {
                state.pressed = true;
                shell.request_redraw();
                if motion::enabled() {
                    let at = cursor
                        .position_in(bounds)
                        .unwrap_or_else(|| Point::new(bounds.width / 2.0, bounds.height / 2.0));
                    state.ripple = Some(Ripple::new(at));
                    shell.request_redraw();
                }
                if self.keeps_press() {
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
                if state.pressed =>
            {
                state.pressed = false;
                shell.request_redraw();
                // A lost finger (the system took the touch) is a cancelled press, not a click.
                let lost = matches!(event, Event::Touch(touch::Event::FingerLost { .. }));
                if over
                    && !lost
                    && let Some(message) = self.on_press.clone()
                {
                    shell.publish(message);
                }
                if self.keeps_press() {
                    shell.capture_event();
                }
            }
            Event::Window(window::Event::RedrawRequested(_)) => {
                state.hovered = over;
                if state.fade.running() {
                    shell.request_redraw();
                }
                if let Some(ripple) = &state.ripple {
                    if ripple.running() && motion::enabled() {
                        shell.request_redraw();
                    } else {
                        state.ripple = None;
                    }
                }
            }
            _ => {
                if state.hovered != over {
                    shell.request_redraw();
                }
            }
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.enabled() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    /// The focus ring is a layer above the window if the button is fully visible
    /// (`chosen::focus_ring_layer`): a tray plate or a tight row does not clip it.
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        _renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, M, Theme, Renderer>> {
        if !tree.state.downcast_ref::<State>().focused {
            return None;
        }
        let bounds = layout.bounds();
        let radius = look::with(|look| self.radius(look));
        crate::chosen::focus_ring_layer(
            Rectangle::new(bounds.position() + translation, bounds.size()),
            viewport,
            radius,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        // A plate with a shadow or a lip (baked images; the chosen one of a segment has both): the
        // whole word goes into a layer of its own, so its label lies over them and the tray's shade
        // does not (`finish::lifted`).
        let (case, on) = self.case;
        let raised = match self.way {
            Some(way) => way.ends.iter().any(|(case, on)| case.is_raised(*on)),
            None => case.is_raised(on),
        };
        if raised {
            // Its frame reaches past the parent's viewport by the plate's ink overflow, so a
            // scroll area or panel the tray is flush against does not cut the shadow.
            let frame = crate::scheme::with(|look| {
                finish::frame(*viewport, layout.bounds(), case.room(look))
            });
            finish::lifted(renderer, &frame, |renderer| {
                self.paint(tree, renderer, theme, style, layout, cursor, viewport);
            });
        } else {
            // Cut by a clipping parent like the rest of its row (`finish::within`).
            finish::within(renderer, layout.bounds(), viewport, |renderer| {
                self.paint(tree, renderer, theme, style, layout, cursor, viewport);
            });
        }
    }
}

impl<M: Clone> Raw<'_, M> {
    #[allow(clippy::too_many_arguments, reason = "the arguments of `Widget::draw`")]
    fn paint(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        // Edges on whole screen pixels: no blurred line at 125 % scale.
        let bounds = crate::standard::snap_rect(layout.bounds());
        let enabled = self.enabled();
        let hovered = match self.shown(bounds) {
            Some(still) => still.hover,
            None => enabled && cursor.is_over(bounds),
        };
        // Where the colours are between two statuses (`transition-colors`): a part shown in a
        // status of the catalog stands there.
        let (case, on) = self.case;
        // A press is the hover and the circle, unless the table gives it a look of its own.
        let held = state.pressed || self.status == Some(Status::Pressed);
        let status = self.stands(hovered, hovered && held && case.press_shows(on));
        let between = if self.status.is_some() {
            Between::still(status)
        } else {
            state.fade.observe(status)
        };
        look::with(|look| {
            let radius = self.radius(look);
            // Fill, layers, border and shadow of the state are a row of the style table.
            self.mixed(
                |(case, on)| case.between(look, between, on),
                crate::finish::Drawn::mix,
            )
            .paint(renderer, look, bounds, self.corners(look));
            // The main button of a window that opens lights up last.
            if self.main
                && let Some(item) = crate::unfold::item().filter(|item| item.light < 1.0)
            {
                renderer.fill_quad(
                    Quad {
                        bounds,
                        border: iced::Border {
                            radius: self.corners(look),
                            ..iced::Border::default()
                        },
                        ..Quad::default()
                    },
                    item.dusk(),
                );
            }
            self.draw_ripple(state, renderer, bounds, radius);
            // The ink is fitted to its place: rest, highlight and press circle. A closed list with
            // nothing chosen has the quiet ink of its empty row.
            let empty = self.face.is_some_and(|face| face.quiet);
            let ink_of = |(case, on): (Case, bool)| {
                between.colour(|s| {
                    let state = Pseudo::of(s, on);
                    if empty {
                        case.empty_ink(look, state)
                    } else if matches!(case.part, Part::TabPlateQuiet | Part::TabTextQuiet) {
                        quiet_ink(look, case, state, case.ink(look, state))
                    } else if self.quiet && case.part == Part::Segment && state == Pseudo::On {
                        quiet_ink(look, case, state, look.materials.t2)
                    } else {
                        case.ink(look, state)
                    }
                })
            };
            let ink = self.mixed(ink_of, crate::transition::mix);
            // The icon (or dot) stands just before the word, wherever the layout put it.
            let icon_x = layout.children().next().map_or(self.pad(), |label| {
                label.bounds().x - bounds.x - self.icon_w()
            });
            if let Some(colour) = self.dot {
                let side = crate::theme::DOT;
                let centre = Point::new(icon_x + ICON / 2.0, self.height / 2.0);
                renderer.fill_quad(
                    Quad {
                        bounds: Rectangle::new(
                            Point::new(
                                bounds.x + centre.x - side / 2.0,
                                bounds.y + centre.y - side / 2.0,
                            ),
                            Size::new(side, side),
                        ),
                        border: crate::parts::badge::round_dot(),
                        ..Quad::default()
                    },
                    colour,
                );
            }
            let _canvas = crate::standard::canvas_at(bounds);
            if let Some(glyph) = self.glyph {
                let place = Rectangle::new(
                    Point::new(icon_x, (self.height - ICON) / 2.0),
                    Size::new(ICON, ICON),
                );
                // On a closed list the icon of the row is its arrow; the glyph is one of the words.
                let icon = if self.face.is_some() {
                    ink
                } else {
                    let of = |(case, on): (Case, bool)| {
                        between.colour(|s| case.icon(look, Pseudo::of(s, on)))
                    };
                    self.mixed(of, crate::transition::mix)
                };
                let drawn = state.icon.draw(renderer, bounds.size(), glyph, place, icon);
                renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
                    renderer.draw_geometry(drawn);
                });
            }
            if self.face.is_some() {
                // The arrow is quieter than the words, and as clear as they are under the mouse.
                let arrow = between.colour(|s| case.icon(look, Pseudo::of(s, on)));
                let side = crate::parts::chevron::BOX;
                let place = Rectangle::new(
                    Point::new(
                        bounds.width - Face::arrow_pad(self.size) - side,
                        (self.height - side) / 2.0,
                    ),
                    Size::new(side, side),
                );
                let glyph = Icon::CHEVRON_DOWN;
                let drawn = state
                    .arrow
                    .draw(renderer, bounds.size(), glyph, place, arrow);
                renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
                    renderer.draw_geometry(drawn);
                });
            }
            if let Some(label) = layout.children().next() {
                // The word color comes from the state: the text takes it from the draw style.
                self.label.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    &renderer::Style { text_color: ink },
                    label,
                    cursor,
                    viewport,
                );
            }
            // Keyboard focus: a fully visible button gets its ring as a layer above
            // the window (`overlay`, so a plate over a tray does not cut it); here
            // it is drawn only for a button clipped by an edge.
            if state.focused && !crate::chosen::fully_inside(bounds, viewport) {
                crate::chosen::paint_focus_ring(renderer, bounds, radius);
            }
        });
    }
}

/// The ink of a tab on a panel that is not the active one, a step toward the main text where the word
/// would not read. The panel dims over the tab, its plate and its word alike, and takes a part of the
/// contrast between them with it: the ink is fitted as it is seen under that layer.
fn quiet_ink(look: &look::Look, case: Case, state: Pseudo, quiet: Color) -> Color {
    /// A shade over the floor: the renderer rounds a blended colour to 8 bits.
    const FLOOR: f32 = ink::TEXT_MIN + 0.1;
    if matches!(state, Pseudo::Disabled | Pseudo::OnDisabled) {
        return quiet;
    }
    let dim = f32::from(look.choice.recede.min(crate::theme::RECEDE_MAX)) / 100.0;
    let seen = |colour: Color| crate::theme::mix(colour, look.veil, dim);
    let plate = case.flat(look, state);
    let panels = Spot::Raise.rests(look);
    let reads = |ink: Color| {
        panels
            .as_slice()
            .iter()
            .all(|panel| ink::contrast(seen(ink), seen(state::over(plate, *panel))) >= FLOOR)
    };
    let main = look.materials.t1;
    (0..20u8)
        .map(|step| crate::theme::mix(quiet, main, f32::from(step) / 20.0))
        .find(|ink| reads(*ink))
        .unwrap_or(main)
}

/// The press circle for a keyboard press: from the button center, as Enter has no point.
fn keyboard_ripple(size: Size) -> Ripple {
    Ripple::new(Point::new(size.width / 2.0, size.height / 2.0))
}

/// The ring of a selected chip: the selection color, a graphic (3 : 1) against
/// its fill and the press circle.
pub fn ring_of(look: &look::Look) -> Color {
    state::ink(
        look,
        Spot::SelTint,
        Shows::Circle,
        look.materials.sel,
        ink::GRAPHIC_MIN,
    )
}

/// The ring of an unchosen chip: `hair_strong` fitted to 3 : 1 against where the chip lies (the
/// panel's spread, also under the press circle) — the edge that shows a chip is there is a graphic
/// (rule 7 of the first light), not a hair; where it already holds, as it is.
pub fn rest_ring_of(look: &look::Look) -> Color {
    // `hair_strong` is a layer: what the eye sees is it over the ground, so that is what is fitted.
    let rests = Spot::Raise.rests(look);
    let seen = state::over(look.materials.hair_strong, rests.as_slice()[0]);
    state::ink(look, Spot::Raise, Shows::Circle, seen, ink::GRAPHIC_MIN)
}

/// Where the button sits and how it shows the mouse.
fn place_of(on: bool, chosen: bool, tray: bool) -> (Spot, Shows) {
    // A button that is on is flat: its place is the one it has at rest, the tone lies
    // over it (`state::on_rests`).
    if on && tray {
        (Spot::Tray, Shows::Layer)
    } else if on || chosen {
        (Spot::Plate, Shows::Layer)
    } else if tray {
        (Spot::Tray, Shows::Layer)
    } else {
        (Spot::Plate, Shows::Layer)
    }
}

impl<M> Raw<'_, M> {
    /// The corners of its box: a tab with a plate is rounded at the top only.
    fn corners(&self, look: &look::Look) -> iced::border::Radius {
        match (self.tab, self.chip) {
            (Some(tab), _) if tab.filled => iced::border::top(crate::standard::BUTTON.live_r()),
            (Some(_), _) => crate::standard::BUTTON.live_r().into(),
            (None, Some(_)) => crate::standard::CHIP.live_r().into(),
            (None, None) => self.radius(look).into(),
        }
    }

    /// The look of the shown state on a part of bounds `bounds`; `None` — it follows the mouse.
    fn shown(&self, bounds: Rectangle) -> Option<Still> {
        self.status
            .map(|status| Still::of(status, self.circle, bounds.size()))
    }

    /// The press circle: from the press point to [`SPREAD`] widths, fading to zero.
    fn draw_ripple(&self, state: &State, renderer: &mut Renderer, bounds: Rectangle, radius: f32) {
        let found = look::with(|look| {
            let m = &look.materials;
            // Destructive: the circle uses the signal color; on dark, black of the same strength.
            let (tint, ripple_hold) = if let Some(tone) = self.signal {
                let (_, hold) = state::away(look, &Spot::Signal(tone).rests(look));
                let mut tint = hold;
                tint.a = m.ripple.a;
                (tint, hold)
            } else if self.on && self.case.0.part == Part::ButtonLetter {
                // Its word reads on the plate alone: the circle goes away from it.
                let (_, hold) = state::bare_steps(look, self.tone);
                let mut ripple = hold;
                ripple.a = m.ripple.a * hold.a / m.ripple_hold.a.max(f32::EPSILON);
                (ripple, hold)
            } else if self.on && self.chip.is_none() && self.tab.is_none() && !self.main {
                // Over a flat word that is on the circle gives way to the word
                // (`state::on_circle`).
                let hold = state::on_circle(look, self.tone, &self.case.0.on_base(look));
                let k = hold.a / m.ripple_hold.a.max(f32::EPSILON);
                (m.ripple.scale_alpha(k), hold)
            } else if let Some((_, hold)) = self.case.0.own_tint(look, self.case.1) {
                // Over a chosen chip as well.
                let k = hold.a / m.ripple_hold.a.max(f32::EPSILON);
                (m.ripple.scale_alpha(k), hold)
            } else {
                (m.ripple, m.ripple_hold)
            };
            if let Some(at) = self.shown(bounds).and_then(|still| still.circle) {
                return Some((at, HELD_SPREAD, ripple_hold));
            }
            let ripple = state.ripple.as_ref().filter(|_| motion::enabled())?;
            if !ripple.running() {
                return None;
            }
            let p = ripple.progress();
            let fading = Color {
                a: tint.a * (1.0 - p),
                ..tint
            };
            Some((ripple.at, SPREAD * p, fading))
        });
        let Some((at, scale, colour)) = found else {
            return;
        };
        let Some(path) = disc_in(bounds.size(), radius, at, bounds.width * scale / 2.0) else {
            return;
        };
        let mut frame = Frame::new(renderer, bounds.size());
        frame.fill(&path, colour);
        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_geometry(frame.into_geometry());
        });
    }
}
/// The look of the quiet tail after the word ([`Word::tail_look`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TailLook {
    /// A counter in the `t3` color in the word font.
    Quiet,
    /// A monospace number in the secondary text color.
    Mono,
    /// A mark in the selection color.
    Mark,
}

#[cfg(test)]
mod tests {
    // Word button: press, press circle, states are distinct, words are readable.

    use iced::widget::container;

    use super::*;

    /// A lit word half under the edge of a clipping list: its light and shadow stop at the edge
    /// as its plate does.
    #[test]
    fn a_lit_word_cut_by_its_list_keeps_its_light_inside() {
        crate::testing::update(|choice| choice.glow = 100);
        let ground = crate::scheme::with(|look| look.materials.raise);
        let (width, height, edge) = (80usize, 80usize, 30usize);
        let view: Element<'static, ()> = container(
            container(
                iced::widget::column![
                    iced::widget::Space::new().height(18.0),
                    word::<()>("M")
                        .square(24.0)
                        .strong()
                        .checked(true)
                        .tone(Tone::Warning)
                        .on_press(()),
                ]
                .padding([0, 28]),
            )
            .height(edge as f32)
            .clip(true),
        )
        .width(iced::Fill)
        .height(iced::Fill)
        .style(move |_| container::background(ground))
        .into();
        let pixels = crate::testing::pixels(view, Size::new(width as f32, height as f32), 1.0);
        let ground = ground.into_rgba8();
        let lit_above = (0..edge * width)
            .filter(|at| pixels[at * 4..at * 4 + 3] != ground[..3])
            .count();
        let spilled = (edge * width..height * width)
            .filter(|at| pixels[at * 4..at * 4 + 3] != ground[..3])
            .count();
        assert!(
            lit_above > 100,
            "the word is drawn above the edge ({lit_above} px)"
        );
        assert_eq!(spilled, 0, "light or shadow below the edge of the list");
    }

    #[test]
    fn a_trailing_part_stands_inside_the_plate() {
        let width = |part: Option<f32>| {
            let mut button = word::<()>("Files").on_press(());
            if let Some(width) = part {
                button = button.trailing(iced::widget::Space::new().width(width).height(8.0));
            }
            let mut element: Element<'static, ()> = button.into();
            let renderer = iced::futures::executor::block_on(
                <iced::Renderer as iced_test::core::renderer::Headless>::new(
                    iced::Font::DEFAULT,
                    iced::Pixels(12.0),
                    Some("tiny-skia"),
                ),
            )
            .expect("tiny-skia");
            let mut tree = Tree::new(&element);
            let limits = layout::Limits::new(Size::ZERO, Size::new(400.0, 40.0));
            let node = element
                .as_widget_mut()
                .layout(&mut tree, &renderer, &limits);
            node.size().width
        };
        let grew = width(Some(40.0)) - width(None);
        let want = 40.0 + crate::standard::scale::SPACE_1;
        assert!((grew - want).abs() <= 1.0, "{grew} instead of {want}");
    }

    /// A button that fills its room is as wide as it, with the word in the middle, and is as wide as its word
    /// where the room is only what is in it. A number is a least width, and the word stays on the left.
    #[test]
    fn a_button_fills_the_room_it_is_told_to() {
        let middle = |view: Element<'static, ()>| {
            let texts = crate::testing::texts(view, Size::new(300.0, 40.0));
            (texts.iter().map(|(_, at)| at.x + at.width / 2.0)).collect::<Vec<_>>()
        };
        let near = |found: Vec<f32>, right: &[f32]| {
            assert_eq!(found.len(), right.len());
            for (found, right) in found.iter().zip(right) {
                assert!((found - right).abs() <= 1.0, "{found} and not {right}");
            }
        };
        let wide = |words: &str| word::<()>(words).on_press(()).width(Length::Fill);
        near(middle(wide("Save").into()), &[150.0]);
        near(middle(wide("Save").tip("Keeps it").into()), &[150.0]);
        let row = iced::widget::row![wide("No"), wide("Anything at all"), wide("Yes")];
        near(middle(row.into()), &[50.0, 150.0, 250.0]);
        let chip = crate::parts::chips::chip("Verse", true).width(Length::FillPortion(2));
        near(
            middle(iced::widget::row![wide("No"), chip].into()),
            &[50.0, 200.0],
        );
        assert!(middle(word::<()>("Save").width(300.0).into())[0] < 40.0);
        // What is too long is cut at the end, inside its share.
        let long = wide("Words that do not fit into a third");
        let texts = crate::testing::texts(
            iced::widget::row![wide("A"), long, wide("B")].into(),
            Size::new(300.0, 40.0),
        );
        assert!(
            texts[1].1.x > 100.0 && texts[1].1.x + texts[1].1.width < 200.0,
            "{texts:?}"
        );
        let natural = width_of(word("Save"));
        let shrunk = container(wide("Save")).width(Length::Shrink);
        let all = crate::testing::texts(
            iced::widget::row![shrunk, word::<()>("B").on_press(())].into(),
            Size::new(300.0, 40.0),
        );
        assert!(
            (all[1].1.x - natural - free_pad()).abs() <= 1.5,
            "{all:?}, {natural}"
        );
    }

    /// The width a word button takes in the window's own font.
    fn width_of(word: Word<'static, ()>) -> f32 {
        let renderer = iced::futures::executor::block_on(
            <iced::Renderer as iced_test::core::renderer::Headless>::new(
                look::with(|look| look.fonts.body),
                iced::Pixels(12.0),
                Some("tiny-skia"),
            ),
        )
        .expect("tiny-skia");
        let mut element: Element<'static, ()> = word.on_press(()).into();
        let mut tree = Tree::new(&element);
        let limits = layout::Limits::new(Size::ZERO, Size::new(400.0, 40.0));
        let node = element
            .as_widget_mut()
            .layout(&mut tree, &renderer, &limits);
        node.size().width
    }

    /// A tab that is strong only when it is open keeps one width, open or not: the row of tabs does
    /// not move, and the width a row reserves for a word is the wide one.
    #[cfg(feature = "inspect")]
    #[test]
    fn a_word_strong_only_when_on_keeps_its_width() {
        use crate::style::{self, STRONG, State as Look};
        let words = "Instruments";
        let width = |active: bool| {
            let tab = Tab {
                active,
                filled: true,
            };
            width_of(word(words).tab(tab))
        };
        let plain = (width(false), width(true));
        assert_eq!(plain.0, plain.1, "one weight");
        let reserved = super::width(words, false);
        let mut table = Box::new(style::TABLE);
        for part in [Part::TabPlate, Part::Button] {
            table[part as usize][Look::On as usize].weight = STRONG;
        }
        style::follow(Some(table));
        let (off, on) = (width(false), width(true));
        let wide = super::width(words, false);
        style::follow(None);
        assert_eq!(off, on, "strong when it is open");
        assert!(on > plain.1, "{on} is the width of the strong word");
        assert!(wide > reserved, "the reserved width is the strong one");
    }

    /// A tab of a panel that is not the active one speaks as a heading does and keeps its plate; bold
    /// or not, it takes the room of the bold word.
    #[test]
    fn a_quiet_tab_is_a_heading_with_a_plate() {
        use crate::{parts::tab, style};
        for (part, quiet) in [
            (Part::TabPlate, Part::TabPlateQuiet),
            (Part::TabText, Part::TabTextQuiet),
        ] {
            for on in [style::State::Rest, style::State::On] {
                let of = |part: Part| style::TABLE[part as usize][on as usize];
                assert_eq!(of(quiet).fill, of(part).fill);
                assert_eq!(of(quiet).layers, of(part).layers);
                look::with(|look| {
                    let ink = Case::from(quiet).ink(look, on);
                    assert!(crate::ink::contrast(ink, look.colors.panel) >= ink::TEXT_MIN);
                    assert_ne!(ink, Case::from(quiet).ink(look, style::State::OnHover));
                });
            }
        }
        let said = |quiet: bool| {
            let tab = tab::text::<()>("Instruments", true).on_press(());
            let found = crate::testing::parts(tab.quiet(quiet).into(), Size::new(200.0, 40.0));
            format!("{:?}", found[0].meaning)
        };
        assert_eq!(said(true), said(false), "it is the open tab still");
        let tab = |strong: bool| tab::text::<()>("Instruments", true).strong_when(strong);
        assert_eq!(width_of(tab(true)), width_of(tab(false)));
        assert!(width_of(tab(false)) > width_of(tab::text("Instruments", true)));
    }

    /// The chosen key of a tray goes quiet with its panel: the word only, in every theme; the plate
    /// stays, and in the full ink the word stands where it stood.
    #[test]
    fn a_quiet_key_of_a_tray_keeps_its_plate() {
        let size = Size::new(120.0, 40.0);
        for (name, choice) in crate::testing::themes() {
            crate::testing::update(|now| *now = choice);
            let shot = |quiet: bool| {
                let key = word::<()>("Samples").chosen(true).quiet(quiet).on_press(());
                crate::testing::pixels(key.into(), size, 1.0)
            };
            let (full, quiet) = (shot(false), shot(true));
            assert_ne!(full, quiet, "{name}");
            // A dot of the plate beside the word.
            let at = (20 * 120 + 5) * 4;
            assert_eq!(full[at..at + 4], quiet[at..at + 4], "{name}: the plate");
        }
        crate::testing::update(|now| *now = crate::testing::Choice::default());
    }

    /// The panel of a quiet tab dims: its word reads on its plate as the two are seen then, open or
    /// not, and is still quieter than the word of a tab on the active panel.
    #[test]
    fn a_quiet_tab_reads_when_its_panel_dims() {
        use crate::testing::{self as kit, Choice, Theme};
        for theme in [Theme::Dark, Theme::Light] {
            for recede in [0, 12, 20] {
                kit::update(|choice| {
                    *choice = Choice {
                        theme,
                        recede,
                        ..Choice::default()
                    };
                });
                look::with(|look| {
                    let dim = f32::from(recede) / 100.0;
                    let seen = |colour| crate::theme::mix(colour, look.veil, dim);
                    for part in [Part::TabPlateQuiet, Part::TabTextQuiet] {
                        for state in [Pseudo::Rest, Pseudo::On] {
                            let case = Case::from(part);
                            let ink = quiet_ink(look, case, state, case.ink(look, state));
                            let plate = state::over(case.flat(look, state), look.colors.panel);
                            let c = ink::contrast(seen(ink), seen(plate));
                            assert!(c >= ink::TEXT_MIN, "{theme:?} {recede} {state:?}: {c:.2}");
                            let loud = ink::contrast(look.materials.t1, plate);
                            assert!(
                                loud > 1.3 * ink::contrast(ink, plate),
                                "{theme:?} {recede} {state:?}: as loud as the active one"
                            );
                        }
                    }
                });
            }
        }
        kit::update(|choice| *choice = Choice::default());
    }

    /// A word in a container that clips is cut by it like the rest of the row: nothing of it is
    /// drawn past the container's edge (the last row of a list, half under its edge). The halo of
    /// a lit one is an iced quad shadow, which tiny-skia does not clip to a layer (wgpu does): the
    /// guard takes the parts without light.
    #[test]
    fn a_word_is_cut_by_a_clipping_parent() {
        for (on, square) in [(false, true), (false, false)] {
            let button = word::<()>("M").on_press(()).checked(on);
            let button = if square { button.square(24.0) } else { button };
            let cut: Element<'static, ()> = container(button).height(10.0).clip(true).into();
            let view: Element<'static, ()> = container(cut).padding(8).into();
            let rgba = crate::testing::pixels(view, Size::new(80.0, 48.0), 1.0);
            let width = 80;
            // Below the clip (y 8 + 10) and its antialiased row, the frame is the empty ground.
            let ground = &rgba[0..4];
            for y in 20..48 {
                for x in 0..width {
                    let at = (y * width + x) * 4;
                    assert_eq!(
                        &rgba[at..at + 4],
                        ground,
                        "on {on}, square {square}: ({x}, {y})"
                    );
                }
            }
        }
    }

    /// On its way from off to on a button is neither, and at the ends it is exactly one of them.
    #[test]
    fn a_button_half_way_to_on_is_between_the_two() {
        let shot = |button: Word<'static, ()>| {
            let view: Element<'static, ()> = button.on_press(()).square(24.0).into();
            crate::testing::pixels(view, Size::new(24.0, 24.0), 1.0)
        };
        let (off, on) = (
            shot(word("M").checked(false)),
            shot(word("M").checked(true)),
        );
        assert_ne!(off, on);
        assert_eq!(shot(word("M").checked_share(0.0)), off);
        assert_eq!(shot(word("M").checked_share(1.0)), on);
        // The plate beside the letter: every channel stands between its two ends.
        let at = (12 * 24 + 4) * 4;
        for share in [0.3, 0.7] {
            let way = shot(word("M").checked_share(share));
            assert!(way != off && way != on);
            for channel in 0..3 {
                let (a, b) = (off[at + channel], on[at + channel]);
                assert!(
                    (a.min(b)..=a.max(b)).contains(&way[at + channel]),
                    "{share}: {a} {} {b}",
                    way[at + channel]
                );
            }
        }
    }

    /// A bare button is its letter alone at rest and without an action; under the mouse and switched on
    /// it has a plate, and switched on the plate of its tone, in every tone.
    #[test]
    fn a_bare_button_has_its_plate_under_the_mouse_and_while_on() {
        let shot = |bare: bool, on: bool, status: Option<Status>| {
            let button = word::<()>("M").square(24.0).checked(on).tone(if on {
                Tone::Warning
            } else {
                Tone::Neutral
            });
            let button = if bare { button.bare() } else { button };
            let button = match status {
                Some(status) => button.status(status),
                None => button,
            };
            let view: Element<'static, ()> = button.on_press(()).into();
            crate::testing::pixels(view, Size::new(24.0, 24.0), 1.0)
        };
        let nothing = crate::testing::pixels::<()>(
            iced::widget::Space::new().into(),
            Size::new(24.0, 24.0),
            1.0,
        );
        // A point of the plate beside the letter.
        let at = (4 * 24 + 12) * 4;
        let plate = |pixels: &[u8]| pixels[at..at + 4].to_vec();
        for status in [None, Some(Status::Disabled)] {
            assert_eq!(
                plate(&shot(true, false, status)),
                plate(&nothing),
                "{status:?}"
            );
            assert_ne!(plate(&shot(false, false, status)), plate(&nothing));
        }
        for status in [Status::Hover, Status::Pressed] {
            assert_ne!(plate(&shot(true, false, Some(status))), plate(&nothing));
        }
        for status in [None, Some(Status::Hover), Some(Status::Disabled)] {
            assert_ne!(plate(&shot(true, true, status)), plate(&nothing));
        }
    }

    /// A square word button is `side` on each side whatever its letter, with the letter in the
    /// middle: M and S of a column line up.
    #[test]
    fn a_square_word_is_its_side_with_the_letter_in_the_middle() {
        let node = |letter: &str| {
            let mut element: Element<'static, ()> =
                word::<()>(letter).square(20.0).on_press(()).into();
            let renderer = iced::futures::executor::block_on(
                <iced::Renderer as iced_test::core::renderer::Headless>::new(
                    iced::Font::DEFAULT,
                    iced::Pixels(12.0),
                    Some("tiny-skia"),
                ),
            )
            .expect("tiny-skia");
            let mut tree = Tree::new(&element);
            let limits = layout::Limits::new(Size::ZERO, Size::new(400.0, 40.0));
            element
                .as_widget_mut()
                .layout(&mut tree, &renderer, &limits)
        };
        for letter in ["M", "S", "W"] {
            let node = node(letter);
            assert_eq!(node.size(), Size::new(20.0, 20.0), "{letter}");
            let label = node.children()[0].bounds();
            let left = label.x;
            let right = 20.0 - label.x - label.width;
            assert!((left - right).abs() <= 0.5, "{letter}: {left} | {right}");
        }
    }
    /// An icon with no word in a square stands in its middle (the gap after the icon stayed with an empty
    /// word and pushed it 3 pt to the left):
    /// the centre of its ink is the square's ±0.5 px at 100, 125 and 150 %.
    #[test]
    fn an_icon_alone_stands_in_the_middle_of_its_square() {
        const SIDE: f32 = 20.0;
        for scale in [1.0, 1.25, 1.5] {
            // The icon is put on the pixels of the window it is drawn in.
            crate::testing::update(|now| now.scale = scale);
            let view: Element<'static, ()> = iced::widget::container(
                word::<()>("")
                    .glyph(crate::icon::Icon::ADD)
                    .square(SIDE)
                    .on_press(()),
            )
            .style(|_| iced::widget::container::Style {
                background: Some(Color::BLACK.into()),
                ..iced::widget::container::Style::default()
            })
            .into();
            let rgba = crate::testing::pixels(view, Size::new(SIDE, SIDE), scale);
            let w = (SIDE * scale).round() as usize;
            let (mut left, mut right) = (usize::MAX, 0);
            for (at, pixel) in rgba.as_chunks::<4>().0.iter().enumerate() {
                // The icon's ink: bright against the black ground (the plate is darker).
                if u16::from(pixel[0]) + u16::from(pixel[1]) + u16::from(pixel[2]) > 300 {
                    let x = at % w;
                    left = left.min(x);
                    right = right.max(x);
                }
            }
            assert!(left <= right, "{scale}: no ink");
            let centre = (left + right + 1) as f32 / 2.0;
            let middle = SIDE * scale / 2.0;
            assert!(
                (centre - middle).abs() <= 0.5 * scale.max(1.0),
                "{scale}: the icon's centre {centre} against the square's {middle}"
            );
        }
        crate::testing::update(|now| now.scale = 1.0);
    }

    use crate::icon::Icon as Glyph;
    use crate::parts::tray;
    use crate::testing as look;

    const ROOM: Size = Size::new(160.0, 60.0);

    fn view(
        on: bool,
        tray_kind: bool,
        enabled: bool,
        shown: Option<Status>,
    ) -> Element<'static, ()> {
        let mut button = word::<()>("Another").glyph(Glyph::CHEVRON_DOWN).checked(on);
        if tray_kind {
            button = button.variant(crate::form::Variant::Ghost);
        }
        if enabled {
            button = button.on_press(());
        }
        if let Some(status) = shown {
            button = button.status(status);
        }
        let button: Element<'static, ()> = button.into();
        let inner: Element<'static, ()> = if tray_kind {
            tray::keys([button])
        } else {
            button
        };
        container(inner).center(Length::Fill).into()
    }

    fn frame_of(view: Element<'static, ()>) -> Vec<u8> {
        crate::testing::pixels(view, ROOM, 1.0)
    }

    /// The sum of the differences of two frames, per channel.
    fn distance(a: &[u8], b: &[u8]) -> u64 {
        a.iter()
            .zip(b)
            .map(|(x, y)| u64::from(x.abs_diff(*y)))
            .sum()
    }

    /// `transition-colors`: when the mouse arrives the plate and the word go from their rest look
    /// to their hover look along ease-out over 150 ms; with reduced motion they are there at once.
    #[test]
    fn a_word_changes_its_colours_over_150_ms_and_at_once_with_reduced_motion() {
        use std::time::Duration;
        let over = Point::new(80.0, 30.0);
        for tray_kind in [false, true] {
            let at = |ms: u64| Duration::from_millis(ms);
            let frames = crate::testing::mouse_frames(
                view(false, tray_kind, true, None),
                ROOM,
                over,
                &[at(0), at(40), at(150), at(300)],
            );
            let (rest, start, early, end, later) =
                (&frames[0], &frames[1], &frames[2], &frames[3], &frames[4]);
            let off = distance(rest, start);
            assert!(
                off == 0,
                "it starts from its rest look (tray {tray_kind}): {off}"
            );
            assert!(end == later, "and stays in its hover look");
            let (to_early, to_end) = (distance(rest, early), distance(rest, end));
            assert!(to_early > 0, "it is on its way at 40 ms");
            assert!(
                to_early < to_end,
                "and not there yet: {to_early} of {to_end}"
            );

            crate::testing::set_motion(false);
            let at_once = crate::testing::mouse_frames(
                view(false, tray_kind, true, None),
                ROOM,
                over,
                &[at(0)],
            );
            crate::testing::set_motion(true);
            let off = distance(&at_once[1], end);
            assert!(
                off == 0,
                "reduced motion: at once (tray {tray_kind}): {off}"
            );
        }
    }

    /// Rest, hover, press, switched on and no action give different pictures; in a
    /// tray rest has no border and differs from standalone.
    #[test]
    fn the_states_differ_in_the_picture() {
        for tray_kind in [false, true] {
            let rest = frame_of(view(false, tray_kind, true, None));
            let hover = frame_of(view(false, tray_kind, true, Some(Status::Hover)));
            let pressed = frame_of(view(false, tray_kind, true, Some(Status::Pressed)));
            assert_ne!(rest, hover, "hover, tray {tray_kind}");
            assert_ne!(hover, pressed, "press circle, tray {tray_kind}");
            assert_ne!(
                rest,
                frame_of(view(true, tray_kind, true, None)),
                "switched on"
            );
            assert_ne!(
                rest,
                frame_of(view(false, tray_kind, false, None)),
                "no action"
            );
        }
    }

    /// Buttons are flat: neither a switched-on nor a switched-off one changes with
    /// Glow — light is for what is live, not for a button.
    #[test]
    fn the_on_button_is_flat_at_any_glow() {
        let at = |glow: u16, on: bool| {
            crate::testing::update(|choice| choice.glow = glow);
            crate::testing::rebuild();
            frame_of(view(on, false, true, None))
        };
        let (dark_on, lit_on) = (at(0, true), at(100, true));
        let (dark_off, lit_off) = (at(0, false), at(100, false));
        crate::testing::update(|choice| *choice = crate::testing::Choice::default());
        crate::testing::rebuild();
        assert_eq!(dark_on, lit_on, "switched on does not change with Glow");
        assert_eq!(dark_off, lit_off, "switched off does not change with Glow");
    }

    /// The word is readable: at rest and on hover at least 4.5 : 1 on the raised
    /// fill, the tray and the hover fill, and on the lit fill too; the standalone
    /// border is visible (1.5 : 1 or more, a boundary, not text), in all themes.
    #[test]
    fn the_words_read_in_every_theme() {
        use crate::testing::Theme as ThemeName;
        use crate::theme::accent::contrast;
        for theme in [ThemeName::Dark, ThemeName::Light] {
            look::update(|choice| {
                *choice = look::Choice {
                    theme,
                    ..look::Choice::default()
                }
            });
            look::with(|look| {
                let m = &look.materials;
                // Standalone sits on the kit plate; hover is no darker than rest.
                let over_plate =
                    |plate: Color| crate::theme::mix(plate, Color { a: 1.0, ..m.hover }, m.hover.a);
                for plate in m.plate {
                    assert!(contrast(m.t1, plate) >= 4.5, "{theme:?}: word on the plate");
                    assert!(
                        contrast(m.t1, over_plate(plate)) >= 4.5,
                        "{theme:?}: hovered on the plate"
                    );
                    if theme != ThemeName::Light {
                        assert!(
                            contrast(over_plate(plate), Color::BLACK)
                                >= contrast(plate, Color::BLACK),
                            "{theme:?}: hover darker than rest"
                        );
                    }
                }
                // The hover fill is translucent: measure over the raised fill and tray.
                let over = |ground: Color| {
                    crate::theme::mix(ground, Color { a: 1.0, ..m.hover }, m.hover.a)
                };
                for (name, ground) in [("raise", m.raise), ("tray", m.tray)] {
                    assert!(contrast(m.t2, ground) >= 4.5, "{theme:?}: word on {name}");
                    assert!(
                        contrast(m.t1, over(ground)) >= 4.5,
                        "{theme:?}: hovered on {name}"
                    );
                }
                assert!(contrast(m.t1, m.on) >= 4.5, "{theme:?}: on the lit fill");
            });
        }
        look::update(|choice| *choice = look::Choice::default());
    }

    /// Enter presses with the press circle from the button center.
    #[test]
    fn the_keyboard_press_rings_from_the_middle() {
        let ripple = keyboard_ripple(Size::new(80.0, 32.0));
        assert_eq!(ripple.at, Point::new(40.0, 16.0));
        assert!(ripple.running(), "circle runs");
    }

    /// A bright colour put straight into the palette keeps its fill, and the word on the primary
    /// button is dark and clearly readable — not a gray on a whitened button.
    #[test]
    #[allow(
        clippy::disallowed_methods,
        reason = "the test puts bright colours into a palette by number"
    )]
    fn a_bright_palette_colour_gets_a_dark_word() {
        use crate::scheme::{Look, Options, Palette};
        use crate::theme::accent::contrast;
        for fill in [Color::from_rgb8(255, 224, 0), Color::from_rgb8(0, 229, 255)] {
            for mut palette in [Palette::dark(), Palette::light()] {
                palette.tokens.accent_fill = fill;
                palette.materials.sel = fill;
                let look = Look::build(palette, Options::default());
                assert_eq!(state::main_fill(&look), fill, "the fill keeps its colour");
                let ink = state::ink(
                    &look,
                    Spot::Accent,
                    Shows::Layer,
                    state::main_ink(&look),
                    ink::TEXT_MIN,
                );
                assert!(
                    contrast(ink, fill) >= 7.0,
                    "{ink:?} on {fill:?}: {}",
                    contrast(ink, fill)
                );
            }
        }
    }

    /// Primary and destructive: primary has its own fill, unlike a regular button;
    /// a disabled primary is faded and does not look pressable; destructive looks
    /// different from primary (border and word in `danger`, no selection fill).
    #[test]
    fn main_and_danger_look_their_own() {
        let one = |main: bool, danger: bool, enabled: bool| {
            let mut button = word::<()>("Delete");
            if main {
                button = button.variant(crate::form::Variant::Primary);
            }
            if danger {
                button = button.variant(crate::form::Variant::Danger);
            }
            if enabled {
                button = button.on_press(());
            }
            let button: Element<'static, ()> = button.into();
            frame_of(container(button).center(Length::Fill).into())
        };
        let plain = one(false, false, true);
        let main = one(true, false, true);
        let danger = one(false, true, true);
        assert_ne!(plain, main, "primary is filled with the selection color");
        assert_ne!(plain, danger, "destructive has a border and word in record");
        assert_ne!(main, danger, "destructive is not filled");
        assert_ne!(main, one(true, false, false), "a disabled primary is paler");
    }

    /// The primary word is readable on its fill and under the hover layer in all
    /// themes (4.5 : 1 or more), the destructive word on the plate.
    #[test]
    fn main_and_danger_words_read_in_every_theme() {
        use crate::testing::Theme as ThemeName;
        use crate::theme::accent::contrast;
        for theme in ThemeName::ALL {
            crate::testing::update(|choice| choice.theme = theme);
            crate::testing::rebuild();
            look::with(|look| {
                let main = state::ink(
                    look,
                    Spot::Accent,
                    Shows::Layer,
                    state::main_ink(look),
                    ink::TEXT_MIN,
                );
                let grounds = state::grounds(look, Shows::Layer, &Spot::Accent.rests(look));
                for ground in grounds.as_slice() {
                    assert!(
                        contrast(main, *ground) >= 4.5,
                        "{theme:?}: primary {main:?} on {ground:?}: {}",
                        contrast(main, *ground)
                    );
                }
                let danger = state::danger(look);
                let grounds = state::grounds(look, Shows::Away, &Spot::Danger.rests(look));
                for ground in grounds.as_slice() {
                    assert!(
                        contrast(danger.ink, *ground) >= 4.5,
                        "{theme:?}: destructive {:?} {:?} {ground:?} {}",
                        danger,
                        look.colors.panel,
                        contrast(danger.ink, *ground)
                    );
                    assert!(contrast(danger.edge, *ground) >= 3.0, "{theme:?}: border");
                }
                // `danger` is a signal: it does not lighten towards white.
                let lum = |c: Color| crate::theme::accent::to_hsl(c).2;
                assert!(
                    lum(danger.ink) <= lum(look.colors.danger) + 1e-4,
                    "{theme:?}"
                );
            });
        }
        crate::testing::update(|choice| *choice = crate::testing::Choice::default());
        crate::testing::rebuild();
    }
}

#[cfg(test)]
mod chip_ring_tests {
    use super::*;
    use crate::testing::{self as kit, Choice, Theme};

    /// The ring of an unchosen chip holds 3 : 1 against where the chip lies, at rest and under the
    /// press circle, in both themes (it stood at 1.27 in Light).
    #[test]
    fn an_unchosen_chip_s_ring_is_seen() {
        for theme in Theme::ALL {
            kit::update(|c| {
                *c = Choice {
                    theme,
                    ..Choice::default()
                }
            });
            look::with(|look| {
                let ring = rest_ring_of(look);
                let rests = Spot::Raise.rests(look);
                for ground in state::grounds(look, Shows::Circle, &rests).as_slice() {
                    let ratio = ink::contrast(ring, *ground);
                    assert!(ratio >= ink::GRAPHIC_MIN - 0.005, "{theme:?}: {ratio:.2}");
                }
            });
        }
        kit::update(|c| *c = Choice::default());
    }
}
