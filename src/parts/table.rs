//! A table of a list: columns of values beside a name, as `<table>` with its `<thead>`. One
//! decision ([`fit`]) says which columns stand at a width and how wide each is; the header
//! ([`header`]) and every row's cells ([`cells`]) take it, so a column stands at one place from the
//! header to the last row. A row's look, states and press are the list row's: the cells go inside
//! [`list_row::row_of`].
//!
//! The columns enter by importance while the name keeps its room (the container's rule,
//! [`query`](crate::query)); a column with no value in the list is not shown at all, so it does not
//! blink in and out while the list scrolls. The column that takes the rest (the name) is laid out
//! left of the others; the others are counted from the right edge, so the depth of a tree does not
//! move them.

use std::borrow::Cow;

use iced::widget::{Row, Space, container, row, text};
use iced::{Alignment, Element, Font, Length};

use crate::measure::{self, FontKind};
use crate::parts::chevron::{self, Way};
use crate::parts::list_row;
use crate::scheme as look;
use crate::standard::{self, scale};
use crate::theme;

/// Between two columns, and between the last column and what trails the row.
pub const GAP: f32 = scale::SPACE_2;
/// The height of the header's row: a list row's.
pub(crate) const HEADER_H: f32 = standard::ROW_LIST;
/// The size of the header's words.
pub(crate) const HEADER_SIZE: f32 = crate::standard::scale::TEXT_XS;
/// The size of a value in a cell: the list's text.
pub const VALUE_SIZE: f32 = crate::standard::scale::TEXT_SM;
/// Room at the sides of a header's word and of a value: they stand one under the other.
const CELL_PAD: f32 = scale::SPACE_1;

/// Which side of its column a value stands at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    /// At the left: words (a key, a name).
    #[default]
    Start,
    /// At the right: numbers, so their digits line up.
    End,
}

/// The order of a sorted column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// Smallest first (▲).
    Up,
    /// Largest first (▼).
    Down,
}

/// How wide a column is.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Width {
    /// What is left of the row (the name).
    Rest,
    /// As wide as its widest value or its header's word.
    Fixed(f32),
}

/// One column of a table.
#[derive(Debug, Clone)]
pub struct Column<'a> {
    title: Cow<'a, str>,
    width: Width,
    align: Align,
    importance: u8,
    empty: bool,
}

impl<'a> Column<'a> {
    /// The column that takes what is left of the row (the name); there is one.
    pub fn rest(title: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title.into(),
            width: Width::Rest,
            align: Align::Start,
            importance: 0,
            empty: false,
        }
    }

    /// A column as wide as the widest of `values` in `font` (or its header's word): measured once
    /// for the whole list, so the column does not change its width while the list scrolls. With no
    /// value the column is empty and not shown.
    pub fn fit<S: AsRef<str>>(
        title: impl Into<Cow<'a, str>>,
        values: impl IntoIterator<Item = S>,
        font: FontKind,
    ) -> Self {
        let title = title.into();
        let mut empty = true;
        let widest = values.into_iter().fold(0.0_f32, |widest, value| {
            empty = false;
            widest.max(measure::measured(
                value.as_ref(),
                measure::Face {
                    size: standard::text(VALUE_SIZE),
                    kind: font,
                },
            ))
        });
        let head = measure::measured(
            &title,
            measure::Face {
                size: standard::text(HEADER_SIZE),
                kind: FontKind::Regular,
            },
        );
        // Room for the chevron of the order in every column, sorted or not: the columns do not
        // move when the list is sorted by another one.
        let head = head + scale::SPACE_0_5 + chevron::BOX;
        Self {
            title,
            // Whole points: every row lays its columns out at the same places.
            width: Width::Fixed((widest.max(head) + 2.0 * CELL_PAD).ceil()),
            align: Align::Start,
            importance: 1,
            empty,
        }
    }

    /// Which side its values stand at; the start by default.
    #[must_use]
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Its place in the order the columns enter: smaller first.
    #[must_use]
    pub fn importance(mut self, importance: u8) -> Self {
        self.importance = importance;
        self
    }
}

/// Which columns stand at a width and how wide each is: one decision for the header and every
/// row of a list.
#[derive(Debug, Clone, PartialEq)]
pub struct Fit {
    /// Per column: its width when it stands, `None` when it does not; the rest column has `None`
    /// here too and takes what is left.
    widths: Vec<Option<f32>>,
    /// The index of the column that takes the rest.
    rest: Option<usize>,
    /// Room kept at the right of the row for what trails it (actions), with its gap.
    trailing: f32,
}

impl Fit {
    /// Whether column `index` stands.
    pub fn shows(&self, index: usize) -> bool {
        Some(index) == self.rest || self.widths.get(index).copied().flatten().is_some()
    }

    /// The width of column `index` when it stands at a fixed width; `None` for the rest column and
    /// for one that does not stand.
    pub fn width(&self, index: usize) -> Option<f32> {
        self.widths.get(index).copied().flatten()
    }
}

/// Which `columns` stand in a row `width` wide: the rest column keeps at least `rest_min` (the
/// room of the name), `trailing` is kept at the right for what trails the row (0 for nothing).
/// Columns with a value enter by importance while the rest keeps its room; the first that does
/// not fit stops the rest of them, so a less important column never stands without a more
/// important one.
pub fn fit(columns: &[Column<'_>], width: f32, rest_min: f32, trailing: f32) -> Fit {
    let trailing = if trailing > 0.0 { trailing + GAP } else { 0.0 };
    let rest = columns.iter().position(|c| c.width == Width::Rest);
    let mut room = width - trailing;
    let mut widths = vec![None; columns.len()];
    let mut order: Vec<usize> = (0..columns.len())
        .filter(|&i| !columns[i].empty && Some(i) != rest)
        .collect();
    order.sort_by_key(|&i| columns[i].importance);
    for index in order {
        let Width::Fixed(own) = columns[index].width else {
            continue;
        };
        if room - own - GAP < rest_min {
            break;
        }
        room -= own + GAP;
        widths[index] = Some(own);
    }
    Fit {
        widths,
        rest,
        trailing,
    }
}

/// The header of a table: each standing column's word, 10 in `t2`; the sorted column in `t1` with
/// the chevron of its order. A word is a row of the list under the mouse (its hover layer, the
/// hand), and a press says `on_sort` of its column.
#[doc(alias("grid", "thead"))]
pub fn header<'a, M: Clone + 'a>(
    columns: &[Column<'a>],
    fit: &Fit,
    sorted: Option<(usize, Order)>,
    on_sort: impl Fn(usize) -> M,
) -> Element<'a, M> {
    let (t1, t2) = look::with(|look| (look.materials.t1, look.materials.t2));
    let mut line = Row::new().spacing(GAP).align_y(Alignment::Center);
    for (index, column) in columns.iter().enumerate() {
        if !fit.shows(index) {
            continue;
        }
        let order = sorted.and_then(|(at, order)| (at == index).then_some(order));
        let ink = if order.is_some() { t1 } else { t2 };
        let words = text(column.title.clone())
            .size(HEADER_SIZE)
            .line_height(line_in(HEADER_SIZE, HEADER_H))
            .color(ink)
            .wrapping(text::Wrapping::None);
        let mut word = row![words]
            .spacing(scale::SPACE_0_5)
            .align_y(Alignment::Center);
        if let Some(order) = order {
            let way = match order {
                Order::Up => Way::Up,
                Order::Down => Way::Down,
            };
            word = word.push(chevron::inline(way, ink));
        }
        let word = container(word)
            .padding([0.0, CELL_PAD])
            .width(Length::Fill)
            .height(HEADER_H)
            .align_x(match column.align {
                Align::Start => Alignment::Start,
                Align::End => Alignment::End,
            })
            .center_y(HEADER_H);
        let cell = list_row::row_of(word)
            .on_press(on_sort(index))
            .height(HEADER_H)
            .width(width_of(fit, index));
        line = line.push(cell);
    }
    if fit.trailing > 0.0 {
        line = line.push(Space::new().width(fit.trailing - GAP));
    }
    line.into()
}

/// The cells of a row: `values` one per column, in the columns' order (a value of a column that
/// does not stand is dropped), and `trailing` (the row's actions) in the room kept at the right.
/// The row itself is the caller's [`list_row::row_of`] around this, with its height
/// ([`standard::ROW_LIST`] for one line): the cells fill it and stand in its middle, as
/// `items-center`.
pub fn cells<'a, M: 'a>(
    columns: &[Column<'_>],
    fit: &Fit,
    values: impl IntoIterator<Item = Element<'a, M>>,
    trailing: Option<Element<'a, M>>,
) -> Element<'a, M> {
    let mut line = Row::new()
        .spacing(GAP)
        .height(Length::Fill)
        .align_y(Alignment::Center);
    for ((index, column), value) in columns.iter().enumerate().zip(values) {
        if !fit.shows(index) {
            continue;
        }
        line = line.push(
            container(value)
                .padding([0.0, CELL_PAD])
                .width(width_of(fit, index))
                .align_x(match column.align {
                    Align::Start => Alignment::Start,
                    Align::End => Alignment::End,
                }),
        );
    }
    if fit.trailing > 0.0 {
        let room = Length::Fixed(fit.trailing - GAP);
        line = line.push(match trailing {
            Some(trailing) => container(trailing)
                .width(room)
                .align_x(Alignment::End)
                .into(),
            None => Element::from(Space::new().width(room)),
        });
    }
    line.into()
}

/// The name of a row, in the rest column: the list's text in the first tone, fitted to the row at
/// rest, under the mouse and chosen.
pub fn name<'a, M: 'a>(words: impl Into<Cow<'a, str>>) -> Element<'a, M> {
    let ink = look::with(|look| look.materials.t1);
    words_in(words, ink, theme::font())
}

/// A value in a cell: the list's text in the second tone, fitted to the row at rest, under the
/// mouse and chosen; `mono` for numbers (their digits line up).
pub fn value<'a, M: 'a>(words: impl Into<Cow<'a, str>>, mono: bool) -> Element<'a, M> {
    let ink = look::with(|look| look.materials.t2);
    let font: Font = if mono {
        look::with(|look| look.fonts.mono)
    } else {
        theme::font()
    };
    words_in(words, ink, font)
}

fn words_in<'a, M: 'a>(
    words: impl Into<Cow<'a, str>>,
    want: iced::Color,
    font: Font,
) -> Element<'a, M> {
    let ink = list_row::row::ink_on(want, &list_row::row::list_grounds(), crate::ink::TEXT_MIN);
    text(words.into())
        .size(VALUE_SIZE)
        .line_height(line_in(VALUE_SIZE, standard::ROW_LIST))
        .font(font)
        .color(ink)
        .wrapping(text::Wrapping::None)
        .into()
}

/// The line of words of `size` in a row `row` high: the text's own line (1.3) grown so the room
/// above and below it is whole points. The baseline stays where the browser puts it (the half
/// leading moves with the line), and the words do not land half a pixel higher.
fn line_in(size: f32, row: f32) -> text::LineHeight {
    let room = ((row - size * 1.3) / 2.0).floor().max(0.0);
    text::LineHeight::Absolute((row - 2.0 * room).into())
}

fn width_of(fit: &Fit, index: usize) -> Length {
    if Some(index) == fit.rest {
        Length::Fill
    } else {
        fit.widths
            .get(index)
            .copied()
            .flatten()
            .map_or(Length::Shrink, Length::Fixed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::Size;

    fn columns(size: &[&str], kind: &[&str], date: &[&str]) -> Vec<Column<'static>> {
        vec![
            Column::rest("Name"),
            Column::fit("Size", size.to_vec(), FontKind::Mono)
                .align(Align::End)
                .importance(1),
            Column::fit("Type", kind.to_vec(), FontKind::Regular).importance(2),
            Column::fit("Modified", date.to_vec(), FontKind::Mono)
                .align(Align::End)
                .importance(3),
        ]
    }

    /// The columns enter by importance while the name keeps its room; an empty column never stands.
    #[test]
    fn columns_enter_by_importance_and_an_empty_one_never() {
        let full = columns(
            &["2.4 MB", "860 KB"],
            &["PDF", "Folder"],
            &["12 Mar", "3 Feb"],
        );
        let at = |width: f32| {
            let fit = fit(&full, width, 110.0, 32.0);
            (1..4).map(|i| fit.shows(i)).collect::<Vec<_>>()
        };
        assert_eq!(at(180.0), [false, false, false]);
        assert_eq!(at(480.0), [true, true, true]);
        let some = at(260.0);
        assert!(some[0], "the most important enters first: {some:?}");
        assert!(
            !some[2] || some[1],
            "a less important never without a more important"
        );
        let no_size = columns(&[], &["PDF", "Folder"], &["3 Feb"]);
        let fit = fit(&no_size, 480.0, 20.0, 32.0);
        assert!(!fit.shows(1), "an empty column never stands");
        assert!(fit.shows(2) && fit.shows(3));
        assert!(fit.shows(0), "the name always stands");
    }

    /// The header's words and every row's cells stand in the same columns, to the point: one
    /// decision lays them out.
    #[test]
    fn the_header_and_the_cells_stand_in_one_column() {
        let full = columns(
            &["2.4 MB", "860 KB"],
            &["PDF", "Folder"],
            &["12 Mar", "3 Feb"],
        );
        for width in [320.0, 480.0] {
            let fit = fit(&full, width, 110.0, 32.0);
            let header: Element<'_, ()> = header(&full, &fit, Some((1, Order::Up)), |_| ());
            let row: Element<'_, ()> = cells(
                &full,
                &fit,
                [
                    value("Quarterly report", false),
                    value("2.4 MB", true),
                    value("PDF", false),
                    value("12 Mar", false),
                ],
                Some(Space::new().width(32.0).into()),
            );
            let of = |mut element: Element<'_, ()>| {
                use iced::advanced::layout::Limits;
                use iced::advanced::widget::Tree;
                let renderer = iced::futures::executor::block_on(
                    <iced::Renderer as iced_test::core::renderer::Headless>::new(
                        iced::Font::DEFAULT,
                        iced::Pixels(12.0),
                        Some("tiny-skia"),
                    ),
                )
                .expect("tiny-skia");
                let mut tree = Tree::new(&element);
                let node = element.as_widget_mut().layout(
                    &mut tree,
                    &renderer,
                    &Limits::new(Size::ZERO, Size::new(width, 40.0)),
                );
                node.children()
                    .iter()
                    .map(|child| (child.bounds().x, child.bounds().width))
                    .collect::<Vec<_>>()
            };
            let (head, cells) = (of(header), of(row));
            assert_eq!(head.len(), cells.len(), "{width}: {head:?} | {cells:?}");
            for ((hx, hw), (cx, cw)) in head.iter().zip(&cells) {
                assert!(
                    (hx - cx).abs() < 0.01 && (hw - cw).abs() < 0.01,
                    "{width}: {head:?} | {cells:?}"
                );
                assert_eq!(
                    hx.fract(),
                    0.0,
                    "{width}: a column on a whole point: {head:?}"
                );
            }
        }
    }
}
