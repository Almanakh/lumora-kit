//! The values of the rules: lengths, tracks of a grid, places in it. What they are called here and
//! what the engine calls them.

use std::ops::{Add, Sub};

use iced::Padding;
use taffy::AvailableSpace;
use taffy::style::{self as css, CalcHandle};
use taffy::style_helpers::{TaffyAuto, TaffyGridLine, TaffyGridSpan, TaffyZero};

/// A length: `200.0` alone is in points.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[non_exhaustive]
pub enum Len {
    /// What the rules of the layout make of it (`auto`).
    #[default]
    Auto,
    /// Points of the window (`px`).
    Px(f32),
    /// A share of the box around it: `Percent(50.0)` is the half (`%`). Of a box whose own size comes
    /// from what is in it there is no share, and it is as if nothing was said.
    Percent(f32),
    /// A share and some points on top, fewer if they are below zero (`calc(100% - 20px)`). It is what
    /// `Percent(100.0) - 20.0` gives.
    Calc {
        /// The share, in percent.
        percent: f32,
        /// The points on top of it.
        points: f32,
    },
    /// As narrow as the content can be: its longest word (`min-content`). For a width, a height and
    /// [`basis`](super::Div::basis).
    MinContent,
    /// As wide as the content is in one line (`max-content`). For the same.
    MaxContent,
    /// As wide as the content, but no wider than the room (`fit-content`). For the same.
    FitContent,
}

impl From<f32> for Len {
    fn from(points: f32) -> Self {
        Self::Px(points)
    }
}

impl From<u32> for Len {
    fn from(points: u32) -> Self {
        Self::Px(points as f32)
    }
}

/// Points more: `Percent(50.0) + 8.0`. Of a word about the content there is no sum, and it stays as it
/// is.
impl Add<f32> for Len {
    type Output = Self;

    fn add(self, more: f32) -> Self {
        match self {
            Self::Px(points) => Self::Px(points + more),
            Self::Percent(percent) => Self::Calc {
                percent,
                points: more,
            },
            Self::Calc { percent, points } => Self::Calc {
                percent,
                points: points + more,
            },
            _ => self,
        }
    }
}

/// Points less: `Percent(100.0) - 20.0`.
impl Sub<f32> for Len {
    type Output = Self;

    fn sub(self, less: f32) -> Self {
        self + -less
    }
}

/// How many parts of a point a [`Len::Calc`] knows, and where they are in the number the engine keeps
/// for it: the lowest three bits are its own, then come 29 for the points and 32 for the share.
const PARTS: f32 = 64.0;

/// A share and points in one number. Nothing at all is not a number the engine takes, and is no sum.
fn packed(percent: f32, points: f32) -> Option<CalcHandle> {
    let parts = (points * PARTS).round() as i32;
    let low = u64::from((parts as u32) << 3);
    let bits = u64::from((percent / 100.0).to_bits()) << 32 | low;
    (bits != 0).then(|| CalcHandle::from_bits(bits))
}

/// The points of a sum made by [`packed`], where the whole is so many.
pub(super) fn sum(sum: CalcHandle, whole: f32) -> f32 {
    let bits = sum.to_bits();
    let share = f32::from_bits((bits >> 32) as u32);
    // Moved up and down again as a number with a sign, so that points below zero stay so.
    let parts = (bits as u32) as i32 >> 3;
    let points = parts as f32 / PARTS;
    if share == f32::INFINITY {
        return points.min(whole);
    }
    share * whole + points
}

/// The lower end of a column: so many points, but no more than the whole grid has
/// (`min(100%, 300px)`). It is kept as a sum with a share beyond all others.
pub(super) fn no_wider_than_the_whole(points: f32) -> css::MinTrackSizingFunction {
    packed(f32::INFINITY, (points * PARTS).ceil() / PARTS).map_or(
        css::MinTrackSizingFunction::length(0.0),
        css::MinTrackSizingFunction::calc,
    )
}

impl Len {
    /// As a width, a height or a basis.
    pub(super) fn size(self) -> css::Dimension {
        match self {
            Self::Auto => css::Dimension::auto(),
            Self::Px(points) => css::Dimension::length(points),
            Self::Percent(share) => css::Dimension::percent(share / 100.0),
            Self::Calc { percent, points } => {
                packed(percent, points).map_or(css::Dimension::length(0.0), css::Dimension::calc)
            }
            Self::MinContent => css::Dimension::min_content(),
            Self::MaxContent => css::Dimension::max_content(),
            Self::FitContent => css::Dimension::fit_content(),
        }
    }

    /// As a limit, a room outside or a distance from an edge; a word about the content is no answer
    /// there.
    pub(super) fn or_auto(self) -> css::LengthPercentageAuto {
        match self {
            Self::Px(points) => css::LengthPercentageAuto::length(points),
            Self::Percent(share) => css::LengthPercentageAuto::percent(share / 100.0),
            Self::Calc { percent, points } => packed(percent, points).map_or(
                css::LengthPercentageAuto::length(0.0),
                css::LengthPercentageAuto::calc,
            ),
            _ => css::LengthPercentageAuto::auto(),
        }
    }

    /// The room to ask the content in, for a word about it.
    pub(super) fn word(self) -> Option<AvailableSpace> {
        match self {
            Self::MinContent => Some(AvailableSpace::MinContent),
            Self::MaxContent => Some(AvailableSpace::MaxContent),
            _ => None,
        }
    }

    /// As a gap; without a number it is none.
    pub(super) fn or_none(self) -> css::LengthPercentage {
        match self {
            Self::Px(points) => css::LengthPercentage::length(points),
            Self::Percent(share) => css::LengthPercentage::percent(share / 100.0),
            Self::Calc { percent, points } => packed(percent, points)
                .map_or(css::LengthPercentage::ZERO, css::LengthPercentage::calc),
            _ => css::LengthPercentage::ZERO,
        }
    }
}

/// A row or a column of a grid.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Track {
    /// Points of the window.
    Px(f32),
    /// A share of the grid, in percent.
    Percent(f32),
    /// A share of the room the others leave (`fr`). Never narrower than what is in it: for that take
    /// [`minmax`] from `Px(0.0)`.
    Fr(f32),
    /// As wide as its content asks, and wider where there is room (`auto`).
    Auto,
    /// As narrow as its content can be.
    MinContent,
    /// As wide as its content in one line.
    MaxContent,
    /// As wide as its content, but no wider than so many points (`fit-content(200px)`).
    FitContent(f32),
    /// Between two of the above; see [`minmax`].
    MinMax(Box<Track>, Box<Track>),
    /// The same tracks again and again; see [`repeat`], [`auto_fill`] and [`auto_fit`].
    Repeat(Times, Vec<Track>),
}

/// How often the tracks of a [`Track::Repeat`] come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Times {
    /// So many times.
    Count(u16),
    /// As often as they go into the grid.
    Fill,
    /// The same, and those that stay empty are not there: the others share their room.
    Fit,
}

impl From<f32> for Track {
    fn from(points: f32) -> Self {
        Self::Px(points)
    }
}

/// A track no smaller than `least` and no larger than `most`: `minmax(Px(200.0), Fr(1.0))`.
pub fn minmax(least: impl Into<Track>, most: impl Into<Track>) -> Track {
    Track::MinMax(Box::new(least.into()), Box::new(most.into()))
}

/// `tracks`, `times` times: `repeat(3, [Fr(1.0)])`.
pub fn repeat(times: u16, tracks: impl Into<Vec<Track>>) -> Track {
    Track::Repeat(Times::Count(times), tracks.into())
}

/// `tracks` as often as they go into the grid: `auto_fill([minmax(Px(200.0), Fr(1.0))])` makes as many
/// columns as the width has room for, with no width of the window named anywhere.
///
/// With a word for the lower end, `auto_fill([minmax(Track::MaxContent, Track::Fr(1.0))])`, there are as many as
/// fit with every box whole: each as wide as the widest box asks, and no wider than the grid. With
/// `Track::MinContent` it is the longest word in them. Every box is asked for its width then; a number, where
/// one is known, costs nothing.
pub fn auto_fill(tracks: impl Into<Vec<Track>>) -> Track {
    Track::Repeat(Times::Fill, tracks.into())
}

/// As [`auto_fill`], but a few boxes fill the whole row: the columns that stay empty give their room
/// away.
pub fn auto_fit(tracks: impl Into<Vec<Track>>) -> Track {
    Track::Repeat(Times::Fit, tracks.into())
}

impl Track {
    /// As the lower end of a track.
    fn least(&self) -> css::MinTrackSizingFunction {
        match self {
            Self::Px(points) => css::MinTrackSizingFunction::length(*points),
            Self::Percent(share) => css::MinTrackSizingFunction::percent(share / 100.0),
            Self::MinContent => css::MinTrackSizingFunction::min_content(),
            Self::MaxContent => css::MinTrackSizingFunction::max_content(),
            Self::MinMax(least, _) => least.least(),
            // A share of what is left is no lower end.
            _ => css::MinTrackSizingFunction::auto(),
        }
    }

    /// As the upper end of a track.
    fn most(&self) -> css::MaxTrackSizingFunction {
        match self {
            Self::Px(points) => css::MaxTrackSizingFunction::length(*points),
            Self::Percent(share) => css::MaxTrackSizingFunction::percent(share / 100.0),
            Self::Fr(share) => css::MaxTrackSizingFunction::fr(*share),
            Self::MinContent => css::MaxTrackSizingFunction::min_content(),
            Self::MaxContent => css::MaxTrackSizingFunction::max_content(),
            Self::FitContent(points) => css::MaxTrackSizingFunction::fit_content_px(*points),
            Self::MinMax(_, most) => most.most(),
            Self::Auto | Self::Repeat(..) => css::MaxTrackSizingFunction::auto(),
        }
    }

    /// One track; a repeated one is only its first.
    fn one(&self) -> css::TrackSizingFunction {
        match self {
            Self::Repeat(_, tracks) => tracks.first().unwrap_or(&Self::Auto).one(),
            _ => taffy::MinMax {
                min: self.least(),
                max: self.most(),
            },
        }
    }

    /// As a part of a template.
    pub(super) fn part(&self) -> css::GridTemplateComponent<String> {
        match self {
            Self::Repeat(times, tracks) => {
                css::GridTemplateComponent::Repeat(css::GridTemplateRepetition {
                    count: match times {
                        Times::Count(count) => css::RepetitionCount::Count(*count),
                        Times::Fill => css::RepetitionCount::AutoFill,
                        Times::Fit => css::RepetitionCount::AutoFit,
                    },
                    tracks: tracks.iter().map(Self::one).collect(),
                    line_names: Vec::new(),
                })
            }
            _ => css::GridTemplateComponent::Single(self.one()),
        }
    }

    /// As a track the grid adds by itself.
    pub(super) fn added(&self) -> css::TrackSizingFunction {
        self.one()
    }
}

/// Which lines of a grid a box lies between; see [`line()`] and [`span`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Lines {
    from: End,
    to: End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum End {
    Auto,
    Line(i16),
    Span(u16),
}

/// From the line `number`, over one track. The first line is 1; -1 is the last one, -2 the one before.
pub fn line(number: i16) -> Lines {
    Lines {
        from: End::Line(number),
        to: End::Auto,
    }
}

/// Over so many `tracks`, wherever they are free (`span 2`).
pub fn span(tracks: u16) -> Lines {
    Lines {
        from: End::Span(tracks),
        to: End::Auto,
    }
}

impl Lines {
    /// Up to the line `number`: `line(1).to(-1)` is the whole width (`1 / -1`).
    #[must_use]
    pub fn to(mut self, number: i16) -> Self {
        self.to = End::Line(number);
        self
    }

    /// Over so many `tracks` from here: `line(2).span(3)` (`2 / span 3`).
    #[must_use]
    pub fn span(mut self, tracks: u16) -> Self {
        self.to = End::Span(tracks);
        self
    }

    pub(super) fn place(self) -> taffy::Line<css::GridPlacement<String>> {
        let end = |end| match end {
            End::Auto | End::Line(0) => css::GridPlacement::AUTO,
            End::Line(number) => css::GridPlacement::from_line_index(number),
            End::Span(tracks) => css::GridPlacement::from_span(tracks.max(1)),
        };
        taffy::Line {
            start: end(self.from),
            end: end(self.to),
        }
    }
}

/// The named areas of a grid, a line of names for each row, a dot where there is none.
pub(super) fn areas(rows: &[impl AsRef<str>]) -> Option<css::GridTemplateAreas<String>> {
    let mut areas: Vec<css::GridTemplateArea<String>> = Vec::new();
    let mut columns = 0;
    for (row, names) in (1_u16..).zip(rows) {
        for (column, name) in (1_u16..).zip(names.as_ref().split_whitespace()) {
            columns = columns.max(column);
            if name.chars().all(|sign| sign == '.') {
                continue;
            }
            match areas.iter_mut().find(|area| area.name == name) {
                Some(area) => {
                    area.row_end = area.row_end.max(row + 1);
                    area.column_start = area.column_start.min(column);
                    area.column_end = area.column_end.max(column + 1);
                }
                None => areas.push(css::GridTemplateArea {
                    name: name.to_owned(),
                    row_start: row,
                    row_end: row + 1,
                    column_start: column,
                    column_end: column + 1,
                }),
            }
        }
    }
    (columns > 0).then_some(css::GridTemplateAreas {
        areas,
        row_count: rows.len() as u16,
        column_count: columns,
    })
}

/// Both lines of an area by its name.
pub(super) fn area(name: &str) -> taffy::Line<css::GridPlacement<String>> {
    // Without a number the name is that of an area, not of a line.
    let place = css::GridPlacement::NamedLine(name.to_owned(), 0);
    taffy::Line {
        start: place.clone(),
        end: place,
    }
}

/// Where the boxes stand across the line they are in (`align-items`, `justify-items` and the `-self`
/// of one box).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Items {
    /// At the beginning: the top or the left edge.
    Start,
    /// At the end.
    End,
    /// Where the line begins: the other edge if it is reversed.
    FlexStart,
    /// Where the line ends.
    FlexEnd,
    /// In the middle.
    Center,
    /// The words of all stand on one line.
    Baseline,
    /// Each as large as the line, if it has no size of its own. So it is where nothing is said.
    Stretch,
}

impl Items {
    pub(super) fn align(self) -> css::AlignItems {
        match self {
            Self::Start => css::AlignItems::START,
            Self::End => css::AlignItems::END,
            Self::FlexStart => css::AlignItems::FLEX_START,
            Self::FlexEnd => css::AlignItems::FLEX_END,
            Self::Center => css::AlignItems::CENTER,
            Self::Baseline => css::AlignItems::BASELINE,
            Self::Stretch => css::AlignItems::STRETCH,
        }
    }
}

/// How the room that is left is shared out along a line of boxes, or between the lines
/// (`justify-content`, `align-content`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Content {
    /// All of it after the boxes.
    Start,
    /// All of it before them.
    End,
    /// After them in the direction of the line: before them on the page if it is reversed.
    FlexStart,
    /// Before them in the direction of the line.
    FlexEnd,
    /// Half of it on each side.
    Center,
    /// The lines, or the tracks that have no size of their own, take it.
    Stretch,
    /// Between the boxes, none at the edges.
    SpaceBetween,
    /// Around each of them: at the edges half as much as between two.
    SpaceAround,
    /// The same between them and at the edges.
    SpaceEvenly,
}

impl Content {
    pub(super) fn align(self) -> css::AlignContent {
        match self {
            Self::Start => css::AlignContent::START,
            Self::End => css::AlignContent::END,
            Self::FlexStart => css::AlignContent::FLEX_START,
            Self::FlexEnd => css::AlignContent::FLEX_END,
            Self::Center => css::AlignContent::CENTER,
            Self::Stretch => css::AlignContent::STRETCH,
            Self::SpaceBetween => css::AlignContent::SPACE_BETWEEN,
            Self::SpaceAround => css::AlignContent::SPACE_AROUND,
            Self::SpaceEvenly => css::AlignContent::SPACE_EVENLY,
        }
    }
}

/// How a grid fills its free places (`grid-auto-flow`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Flow {
    /// Row by row.
    #[default]
    Rows,
    /// Column by column.
    Columns,
    /// Row by row, and a later small box goes back into a hole (`dense`).
    RowsDense,
    /// Column by column, and the holes are filled.
    ColumnsDense,
}

impl Flow {
    pub(super) fn flow(self) -> css::GridAutoFlow {
        match self {
            Self::Rows => css::GridAutoFlow::Row,
            Self::Columns => css::GridAutoFlow::Column,
            Self::RowsDense => css::GridAutoFlow::RowDense,
            Self::ColumnsDense => css::GridAutoFlow::ColumnDense,
        }
    }
}

/// The room inside a box, in the words of the engine.
pub(super) fn inner(padding: Padding) -> taffy::Rect<css::LengthPercentage> {
    let side = |points: f32| css::LengthPercentage::length(points.max(0.0));
    taffy::Rect {
        left: side(padding.left),
        right: side(padding.right),
        top: side(padding.top),
        bottom: side(padding.bottom),
    }
}
