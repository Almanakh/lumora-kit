//! Knobs side by side, each with its name and value under it: a [`knob_row`] of the two to four
//! main ones across the whole width of a panel, and a [`knob_grid`] of all of them, four to a line,
//! where a switch takes a cell and a dropdown two. A [`dial`] is one such control with its words: a
//! [`knob`](crate::parts::knob::knob) or a [`fader`](crate::parts::fader::fader), in the same
//! square, so a line of faders is as high as a line of knobs.
//!
//! The name is in the dim text tone at the label size, the value under it in mono figures in the
//! faint tone, both centred under the control; a name with no room loses its first words, never its
//! middle ([`text::fitted_start`]). An [`away`](Dial::away) dial (its device is off, or the knob has
//! no say now) dims its arc, its name goes faint, and it still turns. The right button on a dial
//! opens its [`menu`](Dial::menu); a small [`mark`](Dial::mark) in the lower right corner of the
//! control says something of the value it holds.
//!
//! A [`choice`] is a dropdown that stands in the line as a knob does: its plate level with the knobs'
//! middles, its name in the line of their names. Its value is on the plate, so there is none under it.
//!
//! What neighbours share stands once above them: dials side by side in one line with the same
//! [`group`](Dial::group) get the word over the middle of their run. A line without groups has no
//! room for them. A cell with nothing in it (`None` in a row, [`Cell::Empty`] in a grid) keeps its
//! place, so the others stand where the hand knows them. Like a CSS grid of `repeat(4, 1fr)` with
//! `grid-column: span 2` for a dropdown.

use iced::widget::{Column, Row, column, container, space, stack};
use iced::{Alignment, Element, Length};

use crate::measure::FontKind;
use crate::parts::fader::Fader;
use crate::parts::knob::{self, Knob};
use crate::parts::menu::{self, Entry};
use crate::parts::select::Select;
use crate::standard::scale::{SPACE_0_5, SPACE_1, SPACE_2};
use crate::{text, theme};

/// How many cells a line of a [`knob_grid`] holds.
pub const COLUMNS: u16 = 4;

/// What the hand moves in a [`dial`]: a [`Knob`] or a [`Fader`].
pub struct Control<'a, M>(Knob<'a, M>);

impl<'a, M> From<Knob<'a, M>> for Control<'a, M> {
    fn from(knob: Knob<'a, M>) -> Self {
        Self(knob)
    }
}

impl<'a, M> From<Fader<'a, M>> for Control<'a, M> {
    fn from(fader: Fader<'a, M>) -> Self {
        Self(fader.into_knob())
    }
}

/// What stands in a cell over the name.
enum Face<'a, M> {
    Turned(Box<Knob<'a, M>>),
    /// A dropdown, drawn once it is known whether it is away.
    List {
        view: Box<dyn FnOnce(bool) -> Element<'a, M> + 'a>,
        /// As wide as its longest option, whatever its cell.
        natural: bool,
    },
}

/// A knob or a fader with its name and its value as the program words it ("1.8 s", "−6.0 dB").
pub struct Dial<'a, M> {
    face: Face<'a, M>,
    name: &'a str,
    value: String,
    group: Option<&'a str>,
    away: bool,
    held: bool,
    menu: Vec<Entry<M>>,
    mark: Option<Element<'a, M>>,
}

/// The knob or fader `control` named `name`, its value worded `value`. The name is also the
/// control's own name for tests and screen readers, unless it has one (a longer one, say).
pub fn dial<'a, M>(
    control: impl Into<Control<'a, M>>,
    name: &'a str,
    value: impl Into<String>,
) -> Dial<'a, M> {
    of(
        Face::Turned(Box::new(control.into().0.or_name(name))),
        name,
        value.into(),
    )
}

/// The dropdown `list` named `name`, standing as a knob does. As wide as its longest option: in a
/// [`knob_row`] it takes that much and the knobs share the rest, so no option is cut. With
/// `Length::Fill`, and in a row with shared words above, it has a cell like the others; in a [`knob_grid`]
/// it takes two. The name is also the list's own, unless it has one.
pub fn choice<'a, T, M>(list: Select<'a, T, M>, name: &'a str) -> Dial<'a, M>
where
    T: ToString + PartialEq + Clone + 'a,
    M: Clone + 'a,
{
    let list = list.or_name(name);
    let face = Face::List {
        natural: list.is_natural(),
        view: Box::new(move |away| list.away(away).into()),
    };
    of(face, name, String::new())
}

fn of<'a, M>(face: Face<'a, M>, name: &'a str, value: String) -> Dial<'a, M> {
    Dial {
        face,
        name,
        value,
        group: None,
        away: false,
        held: false,
        menu: Vec::new(),
        mark: None,
    }
}

impl<'a, M> Dial<'a, M> {
    /// Away: dimmed, but it still turns ([`Knob::away`]) or opens.
    #[must_use]
    pub fn away(self, away: bool) -> Self {
        Self { away, ..self }
    }

    /// Its value is moved from another place now, a point of a picture beside it
    /// ([`Handle::on_hold`](crate::parts::plot::Handle::on_hold)): it looks as it does in the hand, and
    /// its name is as bright as its value. It still turns. A dropdown has no such look.
    #[must_use]
    pub fn held(self, held: bool) -> Self {
        Self { held, ..self }
    }

    /// The menu of the right button, over the knob and its words. No entries, no menu.
    #[must_use]
    pub fn menu(self, entries: Vec<Entry<M>>) -> Self {
        Self {
            menu: entries,
            ..self
        }
    }

    /// The word it shares with its neighbours («Filter» of «Cutoff» and «Resonance»), once above
    /// all of them: dials side by side in one line with the same word are one run.
    #[must_use]
    pub fn group(self, words: &'a str) -> Self {
        Self {
            group: Some(words).filter(|words| !words.is_empty()),
            ..self
        }
    }

    /// A small sign in the lower right corner of the control's square — something else moves it, it
    /// differs from the preset. The corner is empty beside a round knob and at the foot of a fader;
    /// the name keeps its whole cell, and the sign takes no mouse from the control.
    #[must_use]
    pub fn mark(self, mark: impl Into<Element<'a, M>>) -> Self {
        Self {
            mark: Some(mark.into()),
            ..self
        }
    }
}

impl<'a, M: Clone + 'a> Dial<'a, M> {
    fn view(self, small: bool) -> Element<'a, M> {
        // Away: both words in the faint tone — still read (the value is set before it is heard), and
        // the dimmed arc already says "away".
        let value_ink = if self.away {
            theme::text_faint()
        } else {
            theme::text()
        };
        let held = self.held && matches!(self.face, Face::Turned(_));
        let name_ink = if held { value_ink } else { theme::text_faint() };
        let size = crate::standard::text(crate::standard::scale::TEXT_XS);
        let (control, side, list): (Element<'a, M>, f32, bool) = match self.face {
            Face::Turned(knob) => {
                let knob = knob.away(self.away).held(held);
                let knob = if small { knob.small() } else { knob };
                let side = knob.side();
                (knob.into(), side, false)
            }
            Face::List { view, .. } => {
                let side = if small { knob::SMALL } else { knob::SIZE };
                let list = container(view(self.away))
                    .padding([0.0, SPACE_0_5])
                    .center_y(side);
                (list.into(), side, true)
            }
        };
        let control = match self.mark {
            Some(mark) => {
                let width = if list { Length::Fill } else { side.into() };
                let mark = container(mark).align_right(width).align_bottom(side);
                stack![control, mark].into()
            }
            None => control,
        };
        // The value is what is read here, the name is its caption; a list says its own.
        let value = (!list).then(|| {
            let size = crate::standard::text(crate::standard::scale::TEXT_SM);
            text::label(self.value, size)
                .font(FontKind::Bold)
                .color(value_ink)
        });
        let view = column![
            control,
            text::label(self.name, size).start().color(name_ink),
            value,
        ]
        .spacing(SPACE_0_5)
        .align_x(Alignment::Center);
        let view: Element<'a, M> = if self.menu.is_empty() {
            view.into()
        } else {
            menu::context_entries(view, self.menu).into()
        };
        // In a card that opens the controls come one after another.
        crate::unfold::arrive(view)
    }
}

/// One cell, or two, of a [`knob_grid`].
#[non_exhaustive]
pub enum Cell<'a, M> {
    /// A knob or a fader with its words, small, or a [`choice`].
    Dial(Dial<'a, M>),
    /// A part in one cell: a switch (`check`).
    One(Element<'a, M>),
    /// A part across two cells: a dropdown (`select`), or a switch whose name does not fit in one.
    Two(Element<'a, M>),
    /// Nothing: the place is kept.
    Empty,
}

impl<'a, M> From<Dial<'a, M>> for Cell<'a, M> {
    fn from(dial: Dial<'a, M>) -> Self {
        Self::Dial(dial)
    }
}

/// `None` is a place with nothing on it.
impl<'a, M> From<Option<Dial<'a, M>>> for Cell<'a, M> {
    fn from(dial: Option<Dial<'a, M>>) -> Self {
        dial.map_or(Self::Empty, Self::Dial)
    }
}

impl<'a, M: Clone + 'a> Cell<'a, M> {
    /// How many cells of its line it takes; `small` — the line is of a grid.
    fn span(&self, small: bool) -> u16 {
        match self {
            Self::Two(_) => 2,
            Self::Dial(dial) if small && matches!(dial.face, Face::List { .. }) => 2,
            Self::Dial(_) | Self::One(_) | Self::Empty => 1,
        }
    }

    /// The room it takes in the line above the cells.
    fn over(&self, small: bool) -> Over<'a> {
        let (words, away) = match self {
            Self::Dial(dial) => (dial.group, dial.away),
            _ => (None, false),
        };
        Over {
            span: self.span(small),
            words,
            away,
        }
    }

    /// The cell of a line of small ones or not; `free` — a list may be wider or narrower than a cell.
    fn view(self, small: bool, free: bool) -> Element<'a, M> {
        let span = self.span(small);
        let width = Length::FillPortion(span);
        match self {
            Self::Dial(dial) if free && matches!(dial.face, Face::List { natural: true, .. }) => {
                container(dial.view(small)).width(Length::Shrink).into()
            }
            Self::Dial(dial) => container(dial.view(small)).center_x(width).into(),
            // A switch or a dropdown stands level with the knobs' middles, not their tops.
            Self::One(part) | Self::Two(part) => container(crate::unfold::arrive(part))
                .width(width)
                .padding([0.0, SPACE_0_5])
                .center_y(Length::Fixed(knob::SMALL))
                .into(),
            Self::Empty => space().width(width).into(),
        }
    }
}

/// A run of cells in the line above them: how many columns, the word they share, and whether all of
/// them are away.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Over<'a> {
    span: u16,
    words: Option<&'a str>,
    away: bool,
}

/// The runs of a line: neighbours with the same word are one.
fn runs<'a>(cells: impl IntoIterator<Item = Over<'a>>) -> Vec<Over<'a>> {
    let mut out: Vec<Over<'a>> = Vec::new();
    for cell in cells {
        match out.last_mut() {
            Some(run) if run.words == cell.words => {
                run.span += cell.span;
                run.away &= cell.away;
            }
            _ => out.push(cell),
        }
    }
    out
}

/// One line of cells across the whole width, the shared words above it if it has any; `columns` —
/// how many it is cut into, the ones past the last cell stay empty.
fn line<'a, M: Clone + 'a>(cells: Vec<Cell<'a, M>>, columns: u16, small: bool) -> Element<'a, M> {
    let mut over: Vec<Over<'a>> = cells.iter().map(|cell| cell.over(small)).collect();
    let used: u16 = over.iter().map(|cell| cell.span).sum();
    let plain = over.iter().all(|cell| cell.words.is_none());
    let mut below: Vec<Element<'a, M>> = (cells.into_iter())
        .map(|cell| cell.view(small, plain && !small))
        .collect();
    if used < columns {
        let span = columns - used;
        below.push(space().width(Length::FillPortion(span)).into());
        over.push(Over {
            span,
            words: None,
            away: false,
        });
    }
    let below = Row::with_children(below)
        .width(Length::Fill)
        .align_y(Alignment::Start);
    if plain {
        return below.into();
    }
    let size = crate::standard::text(crate::standard::scale::TEXT_XS);
    let above = runs(over).into_iter().map(|run| {
        let width = Length::FillPortion(run.span);
        match run.words {
            Some(words) => container(text::label(words, size).color(theme::text_faint()))
                .center_x(width)
                .into(),
            None => space().width(width).into(),
        }
    });
    column![Row::with_children(above).width(Length::Fill), below]
        .spacing(SPACE_1)
        .width(Length::Fill)
        .into()
}

/// The main knobs of a panel, two to four, sharing its whole width evenly; full size. `None` in
/// the place of a dial keeps it empty.
pub fn knob_row<'a, M: Clone + 'a, D: Into<Option<Dial<'a, M>>>>(
    dials: impl IntoIterator<Item = D>,
) -> Element<'a, M> {
    let cells = dials.into_iter().map(|dial| Cell::from(dial.into()));
    line(cells.collect(), 0, false)
}

/// The main knobs of a panel on the columns of a [`knob_grid`]: full size, [`COLUMNS`] places however
/// few the knobs are, so that they stand right over the grid that opens under them and in line with
/// those of the panels above and below. `None` in the place of a dial keeps it empty.
pub fn knob_columns<'a, M: Clone + 'a, D: Into<Option<Dial<'a, M>>>>(
    dials: impl IntoIterator<Item = D>,
) -> Element<'a, M> {
    let cells = dials.into_iter().map(|dial| Cell::from(dial.into()));
    line(cells.collect(), COLUMNS, false)
}

/// All the controls of a panel, [`COLUMNS`] cells to a line: small knobs with their words, a
/// switch in a cell, a dropdown in two. A dropdown that does not fit at the end of a line starts
/// the next; the last line keeps its cells the width of the others.
pub fn knob_grid<'a, M: Clone + 'a>(
    cells: impl IntoIterator<Item = Cell<'a, M>>,
) -> Element<'a, M> {
    let cells: Vec<Cell<'a, M>> = cells.into_iter().collect();
    let mut lines: Vec<Vec<Cell<'a, M>>> = Vec::new();
    let mut taken = cut(cells.iter().map(|cell| cell.span(true))).into_iter();
    let mut left = 0;
    for cell in cells {
        if left == 0 {
            left = taken.next().map_or(usize::MAX, |(count, _)| count);
            lines.push(Vec::new());
        }
        left -= 1;
        if let Some(line) = lines.last_mut() {
            line.push(cell);
        }
    }
    let lines = lines
        .into_iter()
        .filter(|cells| !cells.is_empty())
        .map(|cells| line(cells, COLUMNS, true));
    Column::with_children(lines)
        .spacing(SPACE_2)
        .width(Length::Fill)
        .into()
}

/// How the grid cuts cells of these spans into lines: per line, how many cells and how many
/// columns they take. A cell that does not fit at the end of a line starts the next.
fn cut(spans: impl IntoIterator<Item = u16>) -> Vec<(usize, u16)> {
    let mut out: Vec<(usize, u16)> = Vec::new();
    for span in spans {
        match out.last_mut() {
            Some((count, used)) if *used + span <= COLUMNS => {
                *count += 1;
                *used += span;
            }
            _ => out.push((1, span)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::knob::knob;
    use iced::Size;

    const W: f32 = 320.0;

    fn shot(view: Element<'static, ()>, height: f32) -> Vec<u8> {
        crate::testing::pixels(view, Size::new(W, height), 1.0)
    }

    fn one(value: f32) -> Dial<'static, ()> {
        dial(
            knob(value, theme::accent()).on_change(|_| ()),
            "Mix",
            "32 %",
        )
    }

    /// Whether a pixel differs from the ground (the top left corner) by more than a trace.
    fn differs(p: &[u8; 4], ground: &[u8; 4]) -> bool {
        p.iter().zip(ground).any(|(a, b)| a.abs_diff(*b) > 12)
    }

    /// The columns of the drawing that hold anything but the empty ground.
    fn inked_columns(pixels: &[u8], width: usize) -> Vec<bool> {
        let all = pixels.as_chunks::<4>().0;
        let ground = all[0];
        let mut out = vec![false; width];
        for (i, p) in all.iter().enumerate() {
            if differs(p, &ground) {
                out[i % width] = true;
            }
        }
        out
    }

    /// The row spreads its knobs over the whole width: with three, ink stands in each third.
    #[test]
    fn the_row_spreads_over_the_width() {
        let pixels = shot(knob_row([one(0.3), one(0.5), one(0.7)]), 90.0);
        let inked = inked_columns(&pixels, W as usize);
        let third = W as usize / 3;
        for k in 0..3 {
            let middle = third * k + third / 2;
            assert!(
                inked[middle - 4..middle + 4].iter().any(|&x| x),
                "nothing in third {k}"
            );
        }
        // And the knobs are apart: the middle of the gap between the first two is empty.
        assert!(!inked[third - 2..third + 2].iter().any(|&x| x));
    }

    /// The main knobs on the columns of the grid stand right over its cells, however few they are, and are
    /// as large as in a row; an empty place in the middle stays empty.
    #[test]
    fn the_columns_of_the_main_knobs_are_those_of_the_grid() {
        let middles = |view: Element<'static, ()>| {
            let pixels = shot(view, 110.0);
            let inked = inked_columns(&pixels, W as usize);
            let column = W as usize / COLUMNS as usize;
            (0..COLUMNS as usize)
                .map(|k| {
                    let of = |x: &usize| inked[*x];
                    let first = (column * k..column * (k + 1)).find(of)?;
                    let last = (column * k..column * (k + 1)).rfind(of)?;
                    Some(((first + last) / 2, last - first))
                })
                .collect::<Vec<_>>()
        };
        let main = middles(knob_columns([one(0.3), one(0.5), one(0.7)]));
        let grid = middles(knob_grid([one(0.3), one(0.5), one(0.7)].map(Cell::from)));
        let row = middles(knob_row([one(0.3), one(0.5), one(0.7), one(0.7)]));
        assert_eq!(main[3], None, "the fourth place is empty");
        for k in 0..3 {
            let ((main, wide), (grid, _)) = (main[k].expect("a knob"), grid[k].expect("a cell"));
            assert!(main.abs_diff(grid) <= 1, "{k}: {main} over {grid}");
            assert_eq!(wide, row[k].expect("a knob").1, "{k}: as large as in a row");
        }
        let gap = middles(knob_columns([Some(one(0.3)), None, Some(one(0.7))]));
        assert!(gap[1].is_none() && gap[2].is_some());
    }

    /// The grid cuts lines of four; a dropdown that does not fit starts the next line.
    #[test]
    fn the_grid_cuts_lines_of_four() {
        let used = |spans: &[u16]| {
            cut(spans.iter().copied())
                .into_iter()
                .map(|l| l.1)
                .collect::<Vec<_>>()
        };
        assert_eq!(used(&[1, 1, 1, 1, 1]), [4, 1]);
        assert_eq!(used(&[1, 1, 1, 2, 1]), [3, 3]);
        assert_eq!(used(&[2, 2, 1]), [4, 1]);
        assert_eq!(cut([1, 2, 2]), [(2, 3), (1, 2)]);
    }

    /// The grid draws its knobs small: four in a line of the grid take less height than the same
    /// four in a row.
    #[test]
    fn the_grid_knobs_are_small() {
        let tall = |view: Element<'static, ()>| {
            let pixels = shot(view, 120.0);
            let all = pixels.as_chunks::<4>().0;
            let ground = all[0];
            all.chunks(W as usize)
                .rposition(|line| line.iter().any(|p| differs(p, &ground)))
                .unwrap_or(0)
        };
        let row_height = tall(knob_row([one(0.5), one(0.5), one(0.5), one(0.5)]));
        let grid_height = tall(knob_grid(
            [one(0.5), one(0.5), one(0.5), one(0.5)].map(Cell::from),
        ));
        assert!(
            grid_height + 8 <= row_height,
            "grid {grid_height} vs row {row_height}"
        );
    }

    /// The right button on a dial — its knob or its words — opens its menu, in a row and in a grid;
    /// a dial without entries has none.
    #[test]
    fn the_right_button_opens_the_menu_of_a_dial() {
        use crate::testing::touch::{moved, press, release, run};
        use iced::{Event, Point, mouse};
        let room = Size::new(W, 200.0);
        let named = |entries: Vec<Entry<u8>>| {
            dial(knob(0.5, theme::accent()).on_change(|_| 9), "Mix", "32 %").menu(entries)
        };
        let choose = || vec![Entry::item("Choose parameter…", "", 1)];
        let steps = |at: Point| {
            let right = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
            // The first item, under the point and a little to the right of it.
            let item = at + iced::Vector::new(20.0, 14.0);
            [
                moved(at),
                (right, at),
                moved(item),
                press(item),
                release(item),
            ]
        };
        // Both stand in the middle of their cell: half the width of the row, an eighth in the grid.
        for (at, grid) in [
            (Point::new(W / 2.0, 12.0), false),
            (Point::new(W / 8.0, 12.0), true),
        ] {
            let view = |entries: Vec<Entry<u8>>| -> Element<'static, u8> {
                if grid {
                    knob_grid([Cell::from(named(entries))])
                } else {
                    knob_row([named(entries)])
                }
            };
            assert_eq!(run(view(choose()), room, &steps(at)), [1], "grid: {grid}");
            assert!(!run(view(Vec::new()), room, &steps(at)).contains(&1));
        }
    }

    /// A dropdown stands as a knob does: its plate level with the knob's middle, its name in the line of
    /// the knob's name, one value on the plate and none under it; it opens and answers, away as well.
    #[test]
    fn a_dropdown_stands_as_a_knob_does() {
        use crate::parts::select::select;
        use crate::testing::touch::{moved, press, release, run};
        use iced::Point;
        let room = Size::new(W, 200.0);
        let view = |grid: bool, away: bool| -> Element<'static, u8> {
            let knob = dial(knob(0.5, theme::accent()).on_change(|_| 9), "Mix", "32 %");
            let list =
                select(["Up", "Down"], Some("Up")).on_select(|to| if to == "Down" { 2 } else { 1 });
            let list = choice(list, "Way").away(away);
            if grid {
                knob_grid([Cell::from(knob), Cell::from(list)])
            } else {
                knob_row([knob, list])
            }
        };
        for (grid, side) in [(false, knob::SIZE), (true, knob::SMALL)] {
            let words = crate::testing::texts(view(grid, false), room);
            let at = |word: &str| {
                let mut found = words.iter().filter(|(words, _)| words == word);
                let one = found.next().map(|(_, at)| *at);
                assert!(
                    one.is_some() && found.next().is_none(),
                    "{word} once: {words:?}"
                );
                one.unwrap_or_default()
            };
            assert_eq!(at("Way").y, at("Mix").y);
            assert!((at("Up").center_y() - side / 2.0).abs() < 2.0, "{words:?}");
            let x = at("Way").center_x();
            let on = Point::new(x, side / 2.0);
            // The second row of the menu under the plate.
            let row = Point::new(x, side / 2.0 + 48.0);
            for away in [false, true] {
                let steps = [
                    moved(on),
                    press(on),
                    release(on),
                    moved(row),
                    press(row),
                    release(row),
                ];
                assert_eq!(
                    run(view(grid, away), room, &steps),
                    [2],
                    "grid {grid}, away {away}"
                );
            }
        }
    }

    /// In a row a dropdown takes the room of its longest option and the knobs share the rest: no option is
    /// cut and no knob leaves its place. With shared words above the cells are even.
    #[test]
    fn a_dropdown_takes_its_own_width_in_a_row() {
        use crate::parts::select::select;
        let words = |width: f32, group: &'static str, chosen: &'static str| {
            let list = select(["Pitch", "Loudness"], Some(chosen)).on_select(|_| ());
            let row = knob_row([one(0.3).group(group), one(0.5), choice(list, "Target")]);
            crate::testing::texts(row, Size::new(width, 90.0))
        };
        let middles = |seen: &[(String, iced::Rectangle)], word: &str| -> Vec<f32> {
            let of = seen.iter().filter(|(words, _)| words == word);
            of.map(|(_, at)| at.center_x()).collect()
        };
        // The narrowest one leaves each knob little more than its own size.
        for width in [184.0, 214.0, 320.0] {
            let seen = words(width, "", "Loudness");
            assert_eq!(
                middles(&seen, "Loudness").len(),
                1,
                "cut at {width}: {seen:?}"
            );
            let short = words(width, "", "Pitch");
            for word in ["Mix", "Target"] {
                assert_eq!(
                    middles(&short, word),
                    middles(&seen, word),
                    "another choice moves the row"
                );
            }
            let (names, target) = (middles(&seen, "Mix"), middles(&seen, "Target")[0]);
            // The knobs stand evenly in what the list leaves, whole.
            let list = 2.0 * (width - target);
            let cell = (width - list) / 2.0;
            assert!(cell >= knob::SIZE, "{width}: {cell}");
            assert!((names[0] - cell / 2.0).abs() < 1.0, "{width}: {seen:?}");
            assert!((names[1] - cell * 1.5).abs() < 1.0, "{width}: {seen:?}");
        }
        let list = select(["Pitch", "Loudness"], Some("Loudness")).on_select(|_| ());
        let grid = knob_grid([Cell::from(one(0.3)), choice(list, "Target").into()]);
        let seen = crate::testing::texts(grid, Size::new(240.0, 90.0));
        assert_eq!(middles(&seen, "Loudness").len(), 1, "cut: {seen:?}");
        assert!(
            (middles(&seen, "Target")[0] - 120.0).abs() < 1.0,
            "two cells: {seen:?}"
        );
        let even = words(320.0, "Way", "Loudness");
        assert!(
            (middles(&even, "Target")[0] - 320.0 * 5.0 / 6.0).abs() < 1.0,
            "{even:?}"
        );
    }

    /// A sign stands in the lower right corner of its control, a knob or a fader, large or small;
    /// no word moves for it, and it takes no press from the control.
    #[test]
    #[allow(
        clippy::disallowed_methods,
        reason = "a colour no look has, to find the sign by"
    )]
    fn a_mark_stands_in_the_corner_and_moves_no_word() {
        use crate::parts::fader::fader;
        use crate::parts::knob::{SIZE, SMALL};
        use crate::testing::touch::{moved, press, release, run};
        use iced::{Color, Point};
        const SIGN: f32 = 7.0;
        let room = Size::new(W, 120.0);
        let view = |marked: bool, faders: bool, grid: bool| -> Element<'static, u8> {
            let part: Control<'static, u8> = if faders {
                fader(0.5, theme::accent()).on_change(|_| 9).into()
            } else {
                knob(0.5, theme::accent()).on_change(|_| 9).into()
            };
            let mut one = dial(part, "Env Amount", "32 %");
            if marked {
                let sign = container(space().width(SIGN).height(SIGN))
                    .style(|_| container::background(Color::from_rgb(1.0, 0.0, 1.0)));
                one = one.mark(sign);
            }
            if grid {
                knob_grid([Cell::from(one)])
            } else {
                knob_row([one])
            }
        };
        for (faders, grid) in [(false, false), (false, true), (true, false), (true, true)] {
            let words = |marked| crate::testing::texts(view(marked, faders, grid), room);
            assert_eq!(words(false), words(true), "faders {faders}, grid {grid}");
            let pixels = crate::testing::pixels(view(true, faders, grid), room, 1.0);
            let sign: Vec<(usize, usize)> = pixels
                .as_chunks::<4>()
                .0
                .iter()
                .enumerate()
                .filter(|(_, p)| p[0] > 250 && p[1] < 5 && p[2] > 250)
                .map(|(at, _)| (at % W as usize, at / W as usize))
                .collect();
            let (side, middle) = if grid {
                (SMALL, W / 8.0)
            } else {
                (SIZE, W / 2.0)
            };
            let corner = ((middle + side / 2.0) as usize - 1, side as usize - 1);
            assert_eq!(sign.len(), (SIGN * SIGN) as usize);
            assert_eq!(sign.last(), Some(&corner), "faders {faders}, grid {grid}");
            // Pressed on the sign and dragged: the control moves.
            let at = Point::new(corner.0 as f32 - 2.0, corner.1 as f32 - 2.0);
            let up = at - iced::Vector::new(0.0, 15.0);
            let got = run(
                view(true, faders, grid),
                room,
                &[moved(at), press(at), moved(up), release(up)],
            );
            assert_eq!(got, [9], "faders {faders}, grid {grid}");
        }
    }

    /// Neighbours with one word get it once, over the middle of their run; a line without words
    /// has no room for them; a run ends with its line.
    #[test]
    fn a_shared_word_stands_once_over_its_run() {
        let room = Size::new(W, 300.0);
        let cell = W / 4.0;
        let of = |group: &'static str| Some(one(0.5).group(group));
        let words = |view: Element<'static, ()>| crate::testing::texts(view, room);
        let middle = |of: &iced::Rectangle| of.x + of.width / 2.0;
        let plain = words(knob_row([of(""), of(""), of(""), of("")]));
        assert_eq!(plain.len(), 8, "a name and a value under each: {plain:?}");
        let seen = words(knob_row([of(""), of("Mic"), of("Mic"), of("Env")]));
        let above: Vec<_> = seen[..2]
            .iter()
            .map(|(word, at)| (word.as_str(), middle(at)))
            .collect();
        assert_eq!(above[0].0, "Mic");
        assert!((above[0].1 - 2.0 * cell).abs() < 1.0, "{above:?}");
        assert_eq!(above[1].0, "Env");
        assert!((above[1].1 - 3.5 * cell).abs() < 1.0, "{above:?}");
        // The names stay under their knobs and go down by the line of the words.
        assert!((middle(&seen[2].1) - middle(&plain[0].1)).abs() < 0.01);
        assert!(seen[2].1.y > plain[0].1.y + SPACE_1);
        // An empty place parts a run, and so does the end of a line of the grid.
        let count = |view| {
            let seen = words(view);
            seen.iter().filter(|(word, _)| word == "Mic").count()
        };
        assert_eq!(count(knob_row([of("Mic"), None, of("Mic")])), 2);
        let grid = [of("Mic"), of("Mic"), of("Mic"), of("Mic"), of("Mic")];
        assert_eq!(count(knob_grid(grid.map(Cell::from))), 2);
    }

    /// A place with nothing on it is kept: the others stand where they stood.
    #[test]
    fn an_empty_cell_keeps_its_place() {
        let room = Size::new(W, 300.0);
        let lefts = |cells: [Option<Dial<'static, ()>>; 4], grid: bool| -> Vec<f32> {
            let view = if grid {
                knob_grid(cells.map(Cell::from))
            } else {
                knob_row(cells)
            };
            let names = crate::testing::texts(view, room);
            names
                .into_iter()
                .filter(|(word, _)| word == "Mix")
                .map(|(_, at)| at.x)
                .collect()
        };
        let full = || Some(one(0.5));
        for grid in [false, true] {
            let all = lefts([full(), full(), full(), full()], grid);
            assert_eq!(lefts([full(), None, full(), None], grid), [all[0], all[2]]);
            assert_eq!(lefts([None, None, None, full()], grid), [all[3]]);
        }
    }

    /// A line of faders is as high as a line of knobs, its words at the same heights.
    #[test]
    fn a_line_of_faders_stands_as_a_line_of_knobs() {
        use crate::parts::fader::fader;
        let room = Size::new(W, 120.0);
        let part = || dial(fader(0.5, theme::accent()).on_change(|_| ()), "Mix", "32 %");
        let words = |view: Element<'static, ()>| crate::testing::texts(view, room);
        assert_eq!(
            words(knob_row([part(), part()])),
            words(knob_row([one(0.5), one(0.5)]))
        );
        assert_eq!(
            words(knob_grid([Cell::from(part())])),
            words(knob_grid([Cell::from(one(0.5))]))
        );
    }

    /// A long name loses its first words, not its end.
    #[test]
    fn a_long_name_keeps_its_last_words() {
        let long = dial(
            knob(0.5, theme::accent()).on_change(|_| ()),
            "Low frequency damping",
            "32 %",
        );
        let seen = crate::testing::texts(knob_grid([Cell::from(long)]), Size::new(W, 120.0));
        assert_eq!(seen[0].0, "…damping");
    }

    /// A dial whose value is moved from another place is drawn as one in the hand, its name as bright as
    /// its value, and it still turns; an away one stays faint.
    #[test]
    fn a_held_dial_looks_as_in_the_hand_and_turns() {
        use crate::testing::touch::{moved, press, release, run};
        use iced::Point;
        let names = |dial: Dial<'static, ()>| {
            let all = shot(knob_row([dial]), 90.0);
            let line = W as usize * 4;
            // The line of the name, between the knob and its value.
            let from = knob::SIZE as usize + 2;
            let brightest = |rows: std::ops::Range<usize>| {
                let pixels = all[rows.start * line..rows.end * line].as_chunks::<4>().0;
                pixels.iter().map(|p| p[1]).max().unwrap_or(0)
            };
            (all.clone(), brightest(from..from + 12))
        };
        let (rest, faint) = names(one(0.6));
        let (held, bright) = names(one(0.6).held(true));
        assert!(bright > faint + 40, "{bright} over {faint}");
        let knob_part = knob::SIZE as usize * W as usize * 4;
        assert!(
            rest[..knob_part] != held[..knob_part],
            "the rim of the hand"
        );
        let (_, away) = names(one(0.6).away(true).held(true));
        assert!(away.abs_diff(faint) < 10, "{away} and {faint}");
        let view = knob_row([dial(
            knob(0.5, theme::accent()).on_change(|value| value > 0.5),
            "Mix",
            "32 %",
        )
        .held(true)]);
        let (at, to) = (Point::new(W / 2.0, 20.0), Point::new(W / 2.0, 5.0));
        let said = run(
            view,
            Size::new(W, 90.0),
            &[press(at), moved(to), release(to)],
        );
        assert_eq!(said, [true]);
    }

    /// An away dial looks different (dimmed) but is the same size.
    #[test]
    fn an_away_dial_is_dimmed() {
        let on = shot(knob_row([one(0.6)]), 90.0);
        let off = shot(knob_row([one(0.6).away(true)]), 90.0);
        assert_ne!(on, off);
    }
}
