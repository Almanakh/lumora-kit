//! The readout board of a top bar: a sunken tray [`HEIGHT`] high holding values, each centred in
//! the tray, with a thin rule between cells. A value has no caption: what it is (a place, a
//! rate) is said by its tip on hover — the digits, a unit or a fraction already read as what
//! they are. Values are in the numbers of the window's own font (`numbers_strong`): its digits have
//! one width, so a running position does not jitter. Digits that run too fast to be read
//! ([`Ink::Small`]) are small and quiet. Separators inside a value ("." of a position, "/" of a time
//! signature) and units ("Hz") are in the quiet `t3`.
//!
//! A value that can be edited (a rate, a ratio) is a text input
//! ([`field`]): at rest it looks like the other values, on hover it gets a
//! `hover` plate, while editing a border in the selection color. So that its
//! digits stay in line with the caption and the plate extends past them, the field
//! is [`INSET`] wider on each side, and a cell with a field is shifted out by the
//! same amount (a negative margin in CSS terms).
//!
//! A board that can be on alert ([`readout_on`], [`bare_on`]) keeps a place for a red dot left of
//! its first value; while on alert the dot is there and a red ring goes round the board, and the
//! alert word is said in the first value's tip. The place is kept when there is no alert too, so
//! the value does not move when the alert comes.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Tree, Widget};
use iced::widget::{Space, container, row, text, text_input};
use iced::{
    Alignment, Background, Border, Color, Element, Length, Padding, Rectangle, Size, Theme, mouse,
};

use crate::measure::{Face, FontKind};
use crate::parts::tray::tray;
use crate::scheme::{self as look, Shape};
use crate::state::Status;

/// The height of the board tray, the row track of the size scale.
pub const HEIGHT: f32 = crate::standard::ROW_TRACK;
/// Side padding of the tray and the gap between cells.
const PAD_X: f32 = crate::standard::scale::SPACE_3_5;
const GAP: f32 = crate::standard::scale::SPACE_3_5;
/// Value size: the readout digits of the type scale, centred in the tray of 32 (7 above and
/// below); the unit is body text.
pub const VALUE_SIZE: f32 = crate::standard::scale::TEXT_LG;
/// The size of a position: the largest number of the window ([`value_in`]).
pub const POSITION_SIZE: f32 = crate::standard::scale::TEXT_XL;
/// Caption size: small caps over the value, as `<dt>` over `<dd>`.
pub const CAPTION_SIZE: f32 = crate::standard::scale::TEXT_XS;
/// From the caption to the value's box (which has 1 above the digits, as a text input).
const CAPTION_GAP: f32 = crate::standard::scale::SPACE_0_5;
/// The alert dot left of the first value, and its gap to the digits.
const DOT: f32 = crate::standard::scale::SPACE_1_5;
const DOT_GAP: f32 = crate::standard::scale::SPACE_1_5;
const UNIT_SIZE: f32 = crate::standard::scale::TEXT_SM;
/// The size of [`Ink::Small`] digits.
pub const SMALL_SIZE: f32 = crate::standard::scale::TEXT_BASE;
/// How far the line of `small` stands over the foot of the line of `large` for both to have one
/// baseline, each line as high as its size. The renderer puts a baseline on a whole pixel of the
/// screen from the top of its line, each line by itself; so the two tops are a whole number of pixels
/// apart, and wherever the board lies the two are cut to a pixel alike.
fn over_foot(large: Face, small: Face) -> f32 {
    let scale = crate::standard::scale();
    let down = |face: Face| (crate::measure::baseline(face) * scale).round();
    // A hair lower: a top a millionth short of a whole pixel would be cut to the one before.
    const HAIR: f32 = 0.01;
    large.size - small.size - (down(large) - down(small) + HAIR) / scale
}
/// The field plate extends past the digits by this much on each side.
pub const INSET: f32 = crate::standard::scale::SPACE_1;
/// Cell divider: 1 x 20.
const RULE_H: f32 = 20.0;
/// The room of a character of a position, as a share of the size: between a digit (about 0.67) and a
/// separator (0.28), so a position whose last digits are [`Ink::Small`] fits with air after it.
const POSITION_ADVANCE: f32 = 0.57;
/// The room of `chars` characters of a position.
fn position_width(chars: usize) -> f32 {
    chars as f32 * POSITION_ADVANCE * crate::standard::text(POSITION_SIZE)
}
/// Room for the caret at the end of a field.
const CARET: f32 = 2.0;
/// How far past the caret a text input keeps its text in sight: iced scrolls the text once the caret
/// and this much do not fit (`text_input`, 5 px). The field's right pad gives it back, so the value
/// typed stays where it stood at rest instead of sliding left and losing its first sign.
const SCROLL_ROOM: f32 = 5.0;

/// What a piece of a value is drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Ink {
    /// Digits, in `t1`.
    Main,
    /// A separator inside a value, in `t3`.
    Dim,
    /// Digits that run too fast to be read: small ([`SMALL_SIZE`]), in `t3`, on the baseline of the
    /// others. For a position ([`value_in`]); a value at [`VALUE_SIZE`] has no use for them.
    Small,
}

/// Width of a field for `shown`: its characters, the plate on both sides and the caret. Every digit
/// has one width, so a value of the same length and shape is as wide whatever its digits.
pub fn field_width(shown: &str) -> f32 {
    width_at(shown, crate::standard::text(VALUE_SIZE))
}

/// Width of a [`row_field`] for `shown`. While a value is typed the field is kept no narrower than
/// a usual value: an empty one is still seen.
pub fn row_field_width(shown: &str) -> f32 {
    width_at(shown, crate::standard::text(UNIT_SIZE))
}

/// [`field_width`] with digits of `size`.
fn width_at(shown: &str, size: f32) -> f32 {
    use crate::measure::measured;
    // Zeros for digits: a number that runs is measured once.
    let shape: String = shown
        .chars()
        .map(|c| if c.is_ascii_digit() { '0' } else { c })
        .collect();
    let face = Face {
        size,
        kind: FontKind::Numbers,
    };
    measured(&shape, face).ceil() + 2.0 * INSET + CARET
}

/// A value made of pieces: `[("1", Main), (".", Dim), ...]`.
pub fn value<'a, M: 'a>(pieces: Vec<(String, Ink)>) -> Element<'a, M> {
    digits(pieces, crate::standard::text(VALUE_SIZE))
}

/// The digits of a value at `size`.
fn digits<'a, M: 'a>(pieces: Vec<(String, Ink)>, size: f32) -> Element<'a, M> {
    let (m, font) = look::with(|look| (look.materials, look.fonts.numbers_strong));
    let small = crate::standard::text(SMALL_SIZE).min(size);
    let line = row(pieces.into_iter().map(|(piece, ink)| {
        let is_small = ink == Ink::Small;
        let own = if is_small { small } else { size };
        let piece = text(piece)
            .size(own)
            .font(font)
            .line_height(text::LineHeight::Absolute(own.into()))
            .color(match ink {
                Ink::Main => m.t1,
                Ink::Dim | Ink::Small => m.t3,
            })
            .wrapping(text::Wrapping::None);
        if is_small {
            let face = |size| Face {
                size,
                kind: FontKind::Numbers,
            };
            let up = over_foot(face(size), face(small));
            container(piece).padding(Padding::ZERO.bottom(up)).into()
        } else {
            piece.into()
        }
    }))
    .align_y(Alignment::End);
    // The same padding as a text input ([`field`]): digits of all cells are on one line.
    container(line)
        .padding(Padding {
            top: 1.0,
            bottom: 1.0,
            ..Padding::ZERO
        })
        .into()
}

/// A position, the largest number of the window ([`POSITION_SIZE`]), in a box `chars` characters
/// wide, left aligned: it changes its number of digits (9.4.960 to 10.1.000), and the board does
/// not change width or move the rest of the top bar.
pub fn value_in<'a, M: 'a>(pieces: Vec<(String, Ink)>, chars: usize) -> Element<'a, M> {
    container(digits(pieces, crate::standard::text(POSITION_SIZE)))
        .width(position_width(chars))
        .into()
}

/// A word in place of a position (for example "Count-in"): the semibold UI font of the
/// same size, `t1`, left aligned in a box as wide as the `chars` characters of the
/// position it replaces: the board does not grow and move the buttons beside it.
pub fn word<'a, M: 'a>(said: &str, chars: usize) -> Element<'a, M> {
    let m = look::with(|look| look.materials);
    container(
        text(said.to_owned())
            .size(crate::standard::text(POSITION_SIZE))
            .font(crate::theme::font_bold())
            .line_height(text::LineHeight::Absolute(
                crate::standard::text(POSITION_SIZE).into(),
            ))
            .color(m.t1)
            .wrapping(text::Wrapping::None),
    )
    .width(position_width(chars))
    .padding(Padding {
        top: 1.0,
        bottom: 1.0,
        ..Padding::ZERO
    })
    .into()
}

/// A unit after a field ("Hz"): small, `t3`, on the baseline of the value.
pub fn unit<'a, M: 'a>(name: &'static str) -> Element<'a, M> {
    let m = look::with(|look| look.materials);
    let face = |size, kind| Face {
        size: crate::standard::text(size),
        kind,
    };
    let up = over_foot(
        face(VALUE_SIZE, FontKind::Numbers),
        face(UNIT_SIZE, FontKind::Bold),
    );
    container(
        text(name)
            .size(crate::standard::text(UNIT_SIZE))
            .font(crate::theme::font_bold())
            .color(m.t3)
            .line_height(text::LineHeight::Absolute(
                crate::standard::text(UNIT_SIZE).into(),
            )),
    )
    .padding(Padding {
        // The gap to the unit already comes from the plate and caret of the field
        // before it (4 + 2), like a CSS margin after a field with a negative margin.
        left: 0.0,
        // The box of the value has 1 under its line.
        bottom: 1.0 + up,
        ..Padding::ZERO
    })
    .into()
}

fn field_style(status: text_input::Status, quiet: bool) -> text_input::Style {
    // On hover and while editing: the "quiet" layer over the tray; the editing
    // border and the value are adjusted to the tray and the layer.
    let (m, scale, layer, sel, t1) = look::with(|look| {
        use crate::state::{self, Shows, Spot};
        (
            look.materials,
            look.choice.scale,
            state::hover_layer(look, &Spot::Tray.rests(look)),
            state::ink(
                look,
                Spot::Tray,
                Shows::Row,
                look.materials.sel,
                crate::ink::GRAPHIC_MIN,
            ),
            state::ink(
                look,
                Spot::Tray,
                Shows::Row,
                look.materials.t1,
                crate::ink::TEXT_MIN,
            ),
        )
    });
    let focused = matches!(status, text_input::Status::Focused { .. });
    let (background, edge) = match status {
        text_input::Status::Focused { .. } => (layer, sel),
        text_input::Status::Hovered => (layer, Color { a: 0.0, ..sel }),
        _ => (Color { a: 0.0, ..layer }, Color { a: 0.0, ..sel }),
    };
    text_input::Style {
        background: Background::Color(background),
        border: Border {
            color: edge,
            width: Shape::hairline(scale).max(1.0),
            radius: crate::standard::FIELD.live_r().into(),
        },
        icon: m.t3,
        placeholder: m.t3,
        // A quiet field ([`dressed`]) does not draw its own text outside editing:
        // the value under it does, with quiet separators.
        value: if quiet && !focused {
            Color { a: 0.0, ..t1 }
        } else {
            t1
        },
        // One rule for text chosen in every field of the kit (`theme::text_selection`).
        selection: crate::theme::text_selection(crate::state::over(layer, m.tray)),
    }
}

/// A board field: a value that is typed; see [`field`] and [`quiet_field`].
pub struct Field<'a, M> {
    input: text_input::TextInput<'a, M>,
    /// Its text is not drawn until it is edited ([`quiet_field`]).
    quiet: bool,
    /// A state shown without a mouse; `None` — the field follows it.
    status: Option<Status>,
    /// Shown as while it is edited.
    focused: bool,
    /// Whether it takes typing.
    live: bool,
}

/// A board field with the text `shown`: as wide as the text, at [`VALUE_SIZE`].
pub fn field<'a, M: Clone + 'a>(id: &'static str, shown: &str) -> Field<'a, M> {
    let font = look::with(|look| look.fonts.numbers_strong);
    let input = text_input("", shown)
        .id(id)
        .width(field_width(if shown.is_empty() { "0" } else { shown }))
        .size(crate::standard::text(VALUE_SIZE))
        .font(font)
        .line_height(text::LineHeight::Absolute(
            crate::standard::text(VALUE_SIZE).into(),
        ))
        .padding(Padding {
            // The plate is 1 above and below the line.
            top: 1.0,
            bottom: 1.0,
            left: INSET,
            // The plate keeps its inset; inside it the text has the caret's scroll room.
            right: (INSET + CARET - SCROLL_ROOM).max(0.0),
        });
    Field {
        input,
        quiet: false,
        status: None,
        focused: false,
        live: false,
    }
}

/// A field whose separators are quiet at rest (the "/" of "4/4" in `t3`): the field
/// does not draw its text until it is edited, and a [`value`] lies under it; wrap
/// it in [`dressed`]. While the user types, there is nothing under it (`dressed`
/// with empty pieces): the wrapper stays the same and iced keeps the field focus.
pub fn quiet_field<'a, M: Clone + 'a>(id: &'static str, shown: &str) -> Field<'a, M> {
    Field {
        quiet: true,
        ..field(id, shown)
    }
}

/// A board field in a row of a panel, among the values of the other rows: the same behaviour, with
/// digits of the size of their words. As wide as `shown` ([`row_field_width`]).
pub fn row_field<'a, M: Clone + 'a>(id: &'static str, shown: &str) -> Field<'a, M> {
    let size = crate::standard::text(UNIT_SIZE);
    let field = field(id, shown).width(row_field_width(shown));
    Field {
        input: field
            .input
            .size(size)
            .line_height(text::LineHeight::Absolute(size.into())),
        ..field
    }
}

impl<'a, M: Clone + 'a> Field<'a, M> {
    /// Its width; by default that of its text ([`field_width`]).
    #[must_use]
    pub fn width(self, width: impl Into<Length>) -> Self {
        Self {
            input: self.input.width(width),
            ..self
        }
    }

    /// What typing sends; without it the field shows its value and takes nothing.
    #[must_use]
    pub fn on_input(self, on_input: impl Fn(String) -> M + 'a) -> Self {
        Self {
            input: self.input.on_input(on_input),
            live: true,
            ..self
        }
    }

    /// What Enter sends.
    #[must_use]
    pub fn on_submit(self, message: M) -> Self {
        Self {
            input: self.input.on_submit(message),
            ..self
        }
    }

    /// Show in state `status` without a mouse (catalogues, reference frames).
    #[must_use]
    pub fn status(self, status: Status) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }

    /// Show as while it is edited, without a hand (catalogues, reference frames).
    #[must_use]
    pub fn focused(self) -> Self {
        Self {
            focused: true,
            ..self
        }
    }
}

impl<'a, M: Clone + 'a> From<Field<'a, M>> for Element<'a, M> {
    fn from(part: Field<'a, M>) -> Self {
        let (quiet, live, shown) = (
            part.quiet,
            part.live,
            crate::parts::field::shown(part.status, part.focused),
        );
        part.input
            .style(move |_: &Theme, status| {
                let status = crate::parts::field::settled(status, live);
                field_style(shown.unwrap_or(status), quiet)
            })
            .into()
    }
}

/// A quiet field over its value: same place, same font.
pub fn dressed<'a, M: 'a>(
    pieces: Vec<(String, Ink)>,
    input: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    // The field is the base layer, so the pair is as wide as the field — its plate keeps its inset
    // on both sides, and while typing (no pieces) the field keeps its width. The value lies under.
    iced::widget::Stack::new()
        .push(input)
        .push_under(container(value(pieces)).padding(Padding {
            left: INSET,
            ..Padding::ZERO
        }))
        .into()
}

/// A board cell: a value and what it is. `inset` means the value is a field with a plate
/// ([`field`]): the cell moves [`INSET`] outward so its digits stand in line with the others.
#[non_exhaustive]
pub struct Cell<'a, M> {
    /// What the value is, said by its tip on hover ("Rate", "Ratio").
    pub name: &'static str,
    /// The value.
    pub value: Element<'a, M>,
    /// The value is a field with a plate (see [`Cell`]).
    pub inset: bool,
}

impl<'a, M> Cell<'a, M> {
    /// The value `value`, called `name` on hover.
    pub fn new(name: &'static str, value: impl Into<Element<'a, M>>) -> Self {
        Self {
            name,
            value: value.into(),
            inset: false,
        }
    }

    /// The value is a field with a plate.
    #[must_use]
    pub fn inset(self) -> Self {
        Self {
            inset: true,
            ..self
        }
    }
}

/// A line of one point between the cells: one sharp device pixel at every scale (1 logical
/// point would be a half-tone pair at 125 %).
fn rule<'a, M: 'a>() -> Element<'a, M> {
    let colour = look::with(|look| look.materials.hair_strong);
    crate::finish::hairline(colour, RULE_H, true)
}

/// The alert dot: 6 px of the theme's `danger` with its light (the light of a recording); `None` —
/// its empty place.
fn dot<'a, M: 'a>(on: bool) -> Element<'a, M> {
    let place = Space::new().width(DOT).height(DOT);
    if !on {
        return place.into();
    }
    let (glow, rec) = look::with(|look| (look.choice.glow, look.colors.danger));
    container(place)
        .style(move |_: &Theme| container::Style {
            background: Some(rec.into()),
            border: Border {
                radius: (DOT / 2.0).into(),
                color: crate::theme::palette::REC_KEYLINE,
                width: crate::standard::hair(),
            },
            shadow: iced::Shadow {
                color: Color {
                    // Glow goes up to 200 %, but alpha must not exceed 1, or tiny-skia
                    // (screenshots, a window without a GPU) panics with "Convert color".
                    a: (0.8 * f32::from(glow) / 100.0).min(1.0),
                    ..rec
                },
                offset: iced::Vector::ZERO,
                blur_radius: 6.0 * f32::from(glow) / 100.0,
            },
            ..container::Style::default()
        })
        .into()
}

/// A red ring around the board on alert: 1.5 px of the theme's `danger` and a 14 px halo,
/// alpha 0.5 x Glow. The halo is outside the board only: a shadow of a see-through box lies under
/// the values too in one of the two renderers, and they would be read there on red.
struct Ring;

impl<M> Widget<M, Theme, iced::Renderer> for Ring {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let (radius, glow, rec) =
            look::with(|look| (look.shape.tray, look.choice.glow, look.colors.danger));
        let halo = Color {
            a: (0.5 * f32::from(glow) / 100.0).min(1.0),
            ..rec
        };
        crate::finish::halo(renderer, layout.bounds(), radius, 14.0, 0.0, halo);
        renderer.fill_quad(
            Quad {
                bounds: layout.bounds(),
                border: Border {
                    color: rec,
                    width: 1.5,
                    radius: radius.into(),
                },
                ..Quad::default()
            },
            Color::TRANSPARENT,
        );
    }
}

/// A board of `cells`, as a description list (`<dl>`): each value under its caption, in a tray.
/// [`Board::captions`]`(false)` shows the values alone, what each is said by its tip;
/// [`Board::alert`] lets it be on alert; [`Board::tray`]`(false)` lays it in the body around.
#[doc(alias = "display")]
pub fn board<'a, M: 'a>(cells: Vec<Cell<'a, M>>) -> Board<'a, M> {
    Board {
        cells,
        alert: Alert::Never,
        captions: true,
        tray: true,
    }
}

/// A board of cells; see [`board`].
pub struct Board<'a, M> {
    cells: Vec<Cell<'a, M>>,
    alert: Alert<'a>,
    captions: bool,
    tray: bool,
}

impl<'a, M: 'a> Board<'a, M> {
    /// Captions over the values (the default, as `<dt>` over `<dd>`); without them a value's tip
    /// says what it is — for values that read as what they are (digits, a unit, a fraction).
    #[must_use]
    pub fn captions(mut self, captions: bool) -> Self {
        self.captions = captions;
        self
    }

    /// The board can be on alert (the application is doing something that must not be missed): a
    /// red ring and a red dot — beside the first caption with the `alert` word, or, without
    /// captions, left of the first value with the word in its tip. `None` is not on alert; the
    /// dot's place stays, so nothing moves when it comes.
    #[must_use]
    pub fn alert(mut self, alert: Option<&'a str>) -> Self {
        self.alert = Alert::Can(alert);
        self
    }

    /// In its own tray (the default), or right in the body around it, 8 from the sides.
    #[must_use]
    pub fn tray(mut self, tray: bool) -> Self {
        self.tray = tray;
        self
    }
}

impl<'a, M: 'a> From<Board<'a, M>> for Element<'a, M> {
    fn from(part: Board<'a, M>) -> Self {
        let on = part.alert.word().is_some();
        let edge = if part.tray {
            PAD_X
        } else {
            crate::standard::scale::SPACE_2
        };
        let line = cells_line(part.cells, part.alert, edge, part.captions);
        let board: Element<'a, M> = if part.tray {
            tray(
                container(line).height(Length::Fill).center_y(Length::Fill),
                Length::Shrink,
                Length::Fixed(HEIGHT),
            )
        } else {
            container(line)
                .height(Length::Fixed(HEIGHT))
                .center_y(Length::Fixed(HEIGHT))
                .into()
        };
        ringed(board, on)
    }
}

/// A board of `cells` in a tray, without captions ([`board`]`(cells).captions(false)`).
pub fn readout<'a, M: 'a>(cells: Vec<Cell<'a, M>>) -> Element<'a, M> {
    board(cells).captions(false).into()
}

/// A board without captions that can be on alert ([`Board::alert`]).
pub fn readout_on<'a, M: 'a>(cells: Vec<Cell<'a, M>>, alert: Option<&'a str>) -> Element<'a, M> {
    board(cells).captions(false).alert(alert).into()
}

/// Whether a board can be on alert, and whether it is.
#[derive(Clone, Copy)]
enum Alert<'a> {
    Never,
    Can(Option<&'a str>),
}

impl<'a> Alert<'a> {
    fn word(self) -> Option<&'a str> {
        match self {
            Self::Never => None,
            Self::Can(word) => word,
        }
    }
}

/// A board without captions and without its own tray: the cells lie right in the body of the top
/// bar (`top_bar::body`). Side padding is 8, so the field plate ([`INSET`] wider than the digits)
/// and the ring of an alert do not touch. `alert` as in [`Board::alert`].
pub fn bare_on<'a, M: 'a>(cells: Vec<Cell<'a, M>>, alert: Option<&'a str>) -> Element<'a, M> {
    board(cells).captions(false).tray(false).alert(alert).into()
}

/// The caption of a value; on alert (`alert` the word) the red dot and the word in its place.
fn caption<'a, M: 'a>(name: &'static str, alert: Option<&'a str>, inset: bool) -> Element<'a, M> {
    let (t1, t3) = look::with(|look| (look.materials.t1, look.materials.t3));
    let words = |words: &'a str, colour| {
        text(words)
            .size(crate::standard::text(CAPTION_SIZE))
            .font(crate::theme::font_bold())
            .color(colour)
            .line_height(text::LineHeight::Absolute(
                crate::standard::text(CAPTION_SIZE).into(),
            ))
    };
    let line: Element<'a, M> = match alert {
        Some(word) => row![dot(true), words(word, t1)]
            .spacing(crate::standard::scale::SPACE_1)
            .align_y(Alignment::Center)
            .into(),
        None => words(name, t3).into(),
    };
    container(line)
        .padding(Padding {
            left: if inset { INSET } else { 0.0 },
            // The value's box has 1 above its digits, as a text input: the same 2 to the digits.
            bottom: CAPTION_GAP - 1.0,
            ..Padding::ZERO
        })
        .into()
}

/// On alert, a red ring over the board.
fn ringed<'a, M: 'a>(board: Element<'a, M>, alert: bool) -> Element<'a, M> {
    if alert {
        iced::widget::stack![board, Element::new(Ring)]
            .width(Length::Shrink)
            .height(Length::Fixed(HEIGHT))
            .into()
    } else {
        board
    }
}

/// A row of cells with rules between; `edge` is the padding before the first and
/// after the last cell.
fn cells_line<'a, M: 'a>(
    cells: Vec<Cell<'a, M>>,
    alert: Alert<'a>,
    edge: f32,
    captions: bool,
) -> Element<'a, M> {
    let count = cells.len();
    let mut line = row![].align_y(Alignment::Center);
    let mut before = edge;
    for (index, cell) in cells.into_iter().enumerate() {
        let shift = if cell.inset { INSET } else { 0.0 };
        line = line.push(Space::new().width(before - shift));
        if captions {
            // The caption says what the value is: no dot's place beside the value, no tip.
            let word = if index == 0 { alert.word() } else { None };
            line = line.push(
                container(iced::widget::column![
                    caption(cell.name, word, cell.inset),
                    cell.value
                ])
                .height(Length::Fill)
                .center_y(Length::Fill),
            );
            before = if index + 1 == count {
                edge - shift
            } else {
                line = line.push(Space::new().width(GAP - shift));
                line = line.push(rule());
                GAP
            };
            continue;
        }
        let mut value = row![].align_y(Alignment::Center);
        let mut said = cell.name.to_owned();
        if index == 0
            && let Alert::Can(word) = alert
        {
            // The dot's place is kept with no alert: the value does not move when it comes.
            value = value.push(dot(word.is_some()));
            value = value.push(Space::new().width(DOT_GAP));
            if let Some(word) = word {
                said = format!("{word} · {said}");
            }
        }
        let value = value.push(cell.value);
        line = line.push(crate::tip::hover(
            container(value).height(Length::Fill).center_y(Length::Fill),
            said,
        ));
        before = if index + 1 == count {
            edge - shift
        } else {
            line = line.push(Space::new().width(GAP - shift));
            line = line.push(rule());
            GAP
        };
    }
    line.push(Space::new().width(before)).into()
}

/// An editable value that takes a click (`editable`): at rest it looks like the other values, under
/// the mouse it gets the field's hover plate and the text cursor, and a press says `on_edit` — the
/// program then starts typing ([`start`]: focus and the whole value selected, so a new one replaces
/// it). While `editing` the wrapper steps aside and the field takes every event itself. Hold the
/// field without `on_input` at rest: it shows its value and takes nothing.
pub fn editable<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    editing: bool,
    on_edit: M,
) -> Element<'a, M> {
    Element::new(Editable {
        content: content.into(),
        editing,
        on_edit,
    })
}

/// Starts typing in the field `id` of an [`editable`] value: focus, and the whole value selected.
pub fn start<M: Send + 'static>(id: &'static str) -> iced::Task<M> {
    let id = iced::widget::Id::new(id);
    iced::widget::operation::focus(id.clone()).chain(iced::widget::operation::select_all(id))
}

struct Editable<'a, M> {
    content: Element<'a, M>,
    editing: bool,
    on_edit: M,
}

/// Whether the mouse is over an [`editable`] value at rest.
#[derive(Debug, Default)]
struct Over(bool);

mod editable_widget {
    use super::{Editable, Over};
    use iced::advanced::layout::{self, Layout};
    use iced::advanced::overlay;
    use iced::advanced::renderer::{self, Quad};
    use iced::advanced::widget::{Operation, Tree, tree};
    use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
    use iced::{Border, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse};

    use crate::scheme as look;
    use crate::state::{self, Spot};

    impl<M: Clone> Widget<M, Theme, Renderer> for Editable<'_, M> {
        fn tag(&self) -> tree::Tag {
            tree::Tag::of::<Over>()
        }

        fn state(&self) -> tree::State {
            tree::State::new(Over::default())
        }

        fn children(&self) -> Vec<Tree> {
            vec![Tree::new(&self.content)]
        }

        fn diff(&self, tree: &mut Tree) {
            tree.diff_children(std::slice::from_ref(&self.content));
        }

        fn size(&self) -> Size<Length> {
            self.content.as_widget().size()
        }

        fn size_hint(&self) -> Size<Length> {
            self.content.as_widget().size_hint()
        }

        fn layout(
            &mut self,
            tree: &mut Tree,
            renderer: &Renderer,
            limits: &layout::Limits,
        ) -> layout::Node {
            self.content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, limits)
        }

        fn operate(
            &mut self,
            tree: &mut Tree,
            layout: Layout<'_>,
            renderer: &Renderer,
            operation: &mut dyn Operation,
        ) {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                operation,
            );
        }

        fn update(
            &mut self,
            tree: &mut Tree,
            event: &Event,
            layout: Layout<'_>,
            cursor: mouse::Cursor,
            renderer: &Renderer,
            clipboard: &mut dyn Clipboard,
            shell: &mut Shell<'_, M>,
            viewport: &Rectangle,
        ) {
            let over = cursor.is_over(layout.bounds());
            let state = tree.state.downcast_mut::<Over>();
            if state.0 != (over && !self.editing) {
                state.0 = over && !self.editing;
                shell.request_redraw();
            }
            if !self.editing
                && over
                && matches!(
                    event,
                    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                )
            {
                // The click starts typing; the field at rest does not get it.
                shell.publish(self.on_edit.clone());
                shell.capture_event();
                return;
            }
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }

        fn mouse_interaction(
            &self,
            tree: &Tree,
            layout: Layout<'_>,
            cursor: mouse::Cursor,
            viewport: &Rectangle,
            renderer: &Renderer,
        ) -> mouse::Interaction {
            if !self.editing && cursor.is_over(layout.bounds()) {
                return mouse::Interaction::Text;
            }
            self.content.as_widget().mouse_interaction(
                &tree.children[0],
                layout,
                cursor,
                viewport,
                renderer,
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
            if !self.editing && tree.state.downcast_ref::<Over>().0 {
                // The field's own hover plate (`field_style`, Hovered): the tray's quiet layer.
                look::with(|look| {
                    renderer.fill_quad(
                        Quad {
                            bounds: layout.bounds(),
                            border: Border {
                                radius: crate::standard::FIELD.live_r().into(),
                                ..Border::default()
                            },
                            ..Quad::default()
                        },
                        state::hover_layer(look, &Spot::Tray.rests(look)),
                    );
                });
            }
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
            );
        }

        fn overlay<'b>(
            &'b mut self,
            tree: &'b mut Tree,
            layout: Layout<'b>,
            renderer: &Renderer,
            viewport: &Rectangle,
            translation: Vector,
        ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
            self.content.as_widget_mut().overlay(
                &mut tree.children[0],
                layout,
                renderer,
                viewport,
                translation,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board_of(alert: Option<&'static str>) -> Element<'static, ()> {
        let cells = vec![
            Cell {
                name: "Position",
                value: value(vec![
                    ("1".to_owned(), Ink::Main),
                    (".".to_owned(), Ink::Dim),
                ]),
                inset: false,
            },
            Cell {
                name: "Rate",
                value: value(vec![("120".to_owned(), Ink::Main)]),
                inset: false,
            },
        ];
        bare_on(cells, alert)
    }

    fn width_of(view: Element<'static, ()>) -> f32 {
        use iced::advanced::layout;
        use iced::advanced::widget::Tree;
        let mut view = view;
        let renderer = iced::futures::executor::block_on(
            <iced::Renderer as iced_test::core::renderer::Headless>::new(
                iced::Font::DEFAULT,
                iced::Pixels(crate::standard::text(crate::standard::scale::TEXT_SM)),
                Some("tiny-skia"),
            ),
        )
        .expect("a renderer without a window");
        let mut tree = Tree::new(&view);
        view.as_widget_mut()
            .layout(
                &mut tree,
                &renderer,
                &layout::Limits::new(iced::Size::ZERO, iced::Size::new(400.0, 100.0)),
            )
            .size()
            .width
    }

    /// A board that can be on alert keeps the dot's place: the alert does not move the values. On
    /// alert the red dot is drawn (red pixels appear), at rest it is not.
    #[test]
    fn an_alert_adds_a_dot_and_moves_nothing() {
        assert_eq!(width_of(board_of(None)), width_of(board_of(Some("REC"))));
        let room = iced::Size::new(240.0, HEIGHT);
        let red = |pixels: Vec<u8>| {
            let rec = look::with(|look| look.colors.danger);
            pixels
                .chunks(4)
                .filter(|px| {
                    (f32::from(px[0]) / 255.0 - rec.r).abs() < 0.05
                        && (f32::from(px[1]) / 255.0 - rec.g).abs() < 0.05
                        && (f32::from(px[2]) / 255.0 - rec.b).abs() < 0.05
                })
                .count()
        };
        let rest = red(crate::testing::pixels(board_of(None), room, 1.0));
        let alert = red(crate::testing::pixels(board_of(Some("REC")), room, 1.0));
        assert_eq!(rest, 0);
        assert!(alert > 0, "no red dot on alert");
    }

    /// The values stand on the same ground on alert as at rest: the halo of the ring is outside.
    #[test]
    fn the_alert_does_not_tint_the_ground_of_the_values() {
        let room = iced::Size::new(240.0, HEIGHT);
        let [rest, alert] =
            [None, Some("REC")].map(|word| crate::testing::pixels(board_of(word), room, 1.0));
        // Past the dot and its light, and inside the ring.
        let (left, right) = (40, width_of(board_of(None)) as usize - 6);
        let other: Vec<(usize, usize)> = (6..HEIGHT as usize - 6)
            .flat_map(|y| (left..right).map(move |x| (x, y)))
            .filter(|(x, y)| {
                let at = (y * room.width as usize + x) * 4;
                rest[at..at + 4] != alert[at..at + 4]
            })
            .collect();
        assert!(right > left + 20, "{left}..{right}");
        assert!(
            other.is_empty(),
            "{} of {left}..{right}: {other:?}",
            other.len()
        );
    }

    /// The lowest row of each of `views` with a good share of ink — a soft edge is no line — in a room
    /// `top` lower than the edge of a pixel, on a screen of `scale`.
    fn lines(views: [Element<'static, ()>; 2], scale: f32, top: f32) -> [Option<usize>; 2] {
        let size = iced::Size::new(90.0, 44.0);
        let empty = crate::testing::pixels::<()>(Space::new().into(), size, scale);
        let row_of = (size.width * scale).round() as usize * 4;
        views.map(|view| {
            let view = container(view).padding(Padding::ZERO.top(top));
            let shot = crate::testing::pixels(view.into(), size, scale);
            let mut rows = shot.chunks(row_of).zip(empty.chunks(row_of));
            rows.rposition(|(a, b)| a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > 60))
        })
    }

    /// The small pieces of a board stand on the line of the large digits: a unit after its value, the
    /// quick digits of a position. At every scale of the window, wherever the board lies between two
    /// pixels of the screen.
    #[test]
    fn small_pieces_stand_on_the_line_of_the_digits() {
        type Pair = [Element<'static, ()>; 2];
        let unit_of = || -> Pair {
            [("1", ""), ("", "M")].map(|(digits, name)| {
                row![field::<()>("rate", digits).width(50.0), unit(name)]
                    .align_y(Alignment::End)
                    .into()
            })
        };
        let quick = || -> Pair {
            [("1", " "), (" ", "1")].map(|(large, small)| {
                let pieces = [(large, Ink::Main), (small, Ink::Small)];
                value_in(pieces.map(|(said, ink)| (said.to_owned(), ink)).into(), 4)
            })
        };
        let mut off = Vec::new();
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
            crate::testing::update(|choice| choice.scale = scale);
            for top in [0.0, 0.5, 1.0, 2.0, 3.0] {
                for (what, pair) in [("unit", unit_of()), ("quick", quick())] {
                    let [large, small] = lines(pair, scale, top);
                    if large != small || large.is_none() {
                        off.push(format!("{what}, {scale} at {top}: {large:?}, {small:?}"));
                    }
                }
            }
        }
        crate::testing::update(|choice| choice.scale = 1.0);
        assert!(off.is_empty(), "{off:#?}");
    }

    /// A quiet field over its value is as wide as the field, at rest and while typing: the
    /// plate keeps its inset on both sides, and with nothing under it (typing) the field does not
    /// shrink, so what is typed stays in sight.
    #[test]
    fn a_dressed_field_keeps_its_width_while_typing() {
        let rest = || -> Element<'static, ()> {
            dressed(
                vec![
                    ("4".to_owned(), Ink::Main),
                    ("/".to_owned(), Ink::Dim),
                    ("4".to_owned(), Ink::Main),
                ],
                quiet_field::<()>("ratio", "4/4").on_input(|_| ()),
            )
        };
        let typing = || -> Element<'static, ()> {
            dressed(
                Vec::new(),
                quiet_field::<()>("ratio", "4/4").on_input(|_| ()).focused(),
            )
        };
        let field = field_width("4/4");
        assert!(
            (width_of(rest()) - field).abs() < 0.5,
            "at rest: {}",
            width_of(rest())
        );
        assert!(
            (width_of(typing()) - field).abs() < 0.5,
            "while typing: {}",
            width_of(typing())
        );
    }

    #[test]
    fn the_field_fits_its_text_and_the_plate() {
        assert_eq!(field_width("120"), field_width("888"));
        assert!(field_width("120.00") > field_width("120"));
        assert!(field_width("0") > 2.0 * INSET + CARET);
    }

    /// At rest a click on an editable value says `on_edit` and does not reach the field; while
    /// editing the wrapper lets the click through.
    #[test]
    fn a_click_on_a_value_at_rest_starts_editing() {
        use crate::testing::touch::{press, release, run};
        use iced::widget::mouse_area;
        use iced::{Point, Size};
        let view = |editing: bool| {
            editable(
                mouse_area(Space::new().width(40).height(20)).on_press(1),
                editing,
                2,
            )
        };
        let at = Point::new(10.0, 10.0);
        assert_eq!(
            run(
                view(false),
                Size::new(40.0, 20.0),
                &[press(at), release(at)]
            ),
            vec![2]
        );
        assert_eq!(
            run(view(true), Size::new(40.0, 20.0), &[press(at), release(at)]),
            vec![1]
        );
    }
}
