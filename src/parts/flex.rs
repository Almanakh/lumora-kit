//! Boxes laid out by the rules of a style sheet: `display: flex`, `grid` and `block`, with every number
//! they take. A box here is a `<div>`: it stands in others and others stand in it, and all of them are
//! laid out together, so a share of the width, a word too long for its column or a line of words on one
//! height come out as they do in a browser. The names are those of CSS, with `_` for `-`.
//!
//! ```ignore
//! use lumora_kit::parts::flex::{Content, Items, flex, item};
//! use lumora_kit::query;
//!
//! let bar = flex([
//!     item(logo),
//!     item(search).grow(1.0).max_width(480.0),
//!     flex([item(help), item(account)]).gap(scale::SPACE_2),
//! ])
//! .justify_content(Content::SpaceBetween)
//! .align_items(Items::Center)
//! .gap(scale::SPACE_4)
//! // Under so many points one below the other.
//! .column()
//! .at(query::SM, |bar| bar.row());
//!
//! let cards = grid(cards)
//!     .columns([auto_fit([minmax(240.0, Track::Fr(1.0))])])
//!     .gap(scale::SPACE_4);
//! ```
//!
//! [`item`] puts any element into a box. The rows and columns of iced need none of this and are enough
//! for most of a window: take a box where a rule of theirs is not.
//!
//! What is not as in a browser:
//!
//! - every size is that of the whole box, line and inner room with it (`box-sizing: border-box`);
//! - an element that fills its room by its own word (`Length::Fill`) comes in as `flex: 1`, and one of a
//!   given size with that size; both may be said otherwise;
//! - a width in [`Div::at`] is that of the whole layout, not of the window: the rule of a container
//!   (`@container`), which is also right in a panel beside others;
//! - a box over others ([`Div::absolute`], [`Div::z`]) is over the boxes it stands with, not over the
//!   whole window: for that there is a [`popover`](crate::parts::popover);
//! - there is no `float`; what stays in view while a list is scrolled is a [`sticky`](crate::parts::sticky);
//! - there is no `subgrid`: the boxes in a box of a grid have no part in its columns;
//! - columns that come as often as they fit may be as wide as what is in them, see [`auto_fill`]. A browser
//!   takes only numbers there.
//!
//! Where the boxes stand is compared with Chromium in the tests: on pages written for it all of them are
//! where the browser has them, and of 500 pages with rules picked by chance nine in ten are. The rest have
//! one of these in them:
//!
//! - a column that goes on in a second one ([`Div::column`] with [`Div::wrap`]) and takes its width or its
//!   height from what is in it;
//! - shares that make less than one together (`grow(0.4)`) beside a box held by its least width;
//! - a box over several columns of a grid where one of them is as wide as its content or was not named;
//! - a box of a shape ([`Div::aspect_ratio`]) that is itself measured by the shape of another, or a share
//!   of whose height is asked for inside it.
//!
//! The rules are those of the crate Taffy; the feature `flex` of the kit brings it.

use iced::border::Radius;
use iced::{Background, Color, Element, Padding};
use taffy::style as css;
use taffy::{AvailableSpace, MaybeResolve};

use crate::parts::frame::skin::Skin;
use crate::parts::frame::{At, Line};
use crate::standard::ShadowLayer;

mod engine;
mod page;
mod values;
mod words;

#[cfg(test)]
mod browser;
#[cfg(test)]
mod tests;

pub use values::{
    Content, Flow, Items, Len, Lines, Times, Track, auto_fill, auto_fit, line, minmax, repeat, span,
};

/// A box: [`flex`], [`grid`], [`block`] or [`item`]. Becomes an element with `into()`; as one it is as
/// wide as its room, and as high as it needs.
#[must_use]
pub struct Div<'a, M> {
    rules: Rules,
    body: Body<'a, M>,
    /// Other rules by the width of the whole layout.
    widths: Vec<(Widths, Change<'a, M>)>,
    counts: Option<Count<'a, M>>,
}

/// What a box is told by [`Div::at`]. The box it is told to is empty, so it borrows nothing: a box that
/// outlives the window it is put into still goes in among the others.
type Change<'a, M> = Box<dyn Fn(Div<'static, M>) -> Div<'static, M> + 'a>;

/// The message of [`Div::on_columns`].
type Count<'a, M> = Box<dyn Fn(usize) -> M + 'a>;

/// What is in a box.
enum Body<'a, M> {
    Boxes(Vec<Div<'a, M>>),
    Element(Element<'a, M>),
}

/// For which widths a rule holds.
#[derive(Debug, Clone, Copy)]
enum Widths {
    From(f32),
    Under(f32),
}

impl Widths {
    fn hold(self, width: f32) -> bool {
        match self {
            Self::From(least) => width >= least,
            Self::Under(most) => width < most,
        }
    }
}

/// Everything a box was told but what is in it.
#[derive(Debug, Clone)]
struct Rules {
    css: css::Style,
    /// The shares are kept apart: where nothing is said, the element has a word (`Length::Fill`).
    grow: Option<f32>,
    basis: Option<Len>,
    /// The limits of the width that are a word about the content.
    least: Option<AvailableSpace>,
    most: Option<AvailableSpace>,
    /// The order among its neighbours, before that of the program.
    order: i32,
    /// How high it lies over them.
    z: Option<i32>,
    hidden: bool,
    clip: bool,
    /// The mouse goes through it.
    ghost: bool,
    /// Where its words stand, for an element that has none the kit can see.
    baseline: Option<f32>,
    padding: Padding,
    skin: Skin,
    /// The look while something inside has the focus.
    within: Option<Box<Skin>>,
}

impl Rules {
    fn new(display: css::Display) -> Self {
        Self {
            css: css::Style {
                display,
                ..css::Style::default()
            },
            grow: None,
            basis: None,
            least: None,
            most: None,
            order: 0,
            z: None,
            hidden: false,
            clip: false,
            ghost: false,
            baseline: None,
            padding: Padding::ZERO,
            skin: Skin::default(),
            within: None,
        }
    }
}

/// Boxes in a line, one after the other (`display: flex`). A box takes the room of its content; what is
/// left or missing they share by [`Div::grow`] and [`Div::shrink`].
#[doc(alias("flexbox", "display: flex", "hstack", "vstack", "row", "column"))]
pub fn flex<'a, M>(boxes: impl IntoIterator<Item = Div<'a, M>>) -> Div<'a, M> {
    Div::of(css::Display::Flex, boxes)
}

/// Boxes in rows and columns (`display: grid`). Without [`Div::columns`] it is one column.
#[doc(alias("display: grid", "grid-template-columns", "auto-fit"))]
pub fn grid<'a, M>(boxes: impl IntoIterator<Item = Div<'a, M>>) -> Div<'a, M> {
    Div::of(css::Display::Grid, boxes)
}

/// Boxes one below the other, each as wide as the room (`display: block`). The rooms outside of two
/// neighbours are not added up: the larger one is between them.
#[doc(alias("display: block", "div", "section"))]
pub fn block<'a, M>(boxes: impl IntoIterator<Item = Div<'a, M>>) -> Div<'a, M> {
    Div::of(css::Display::Block, boxes)
}

/// Any element as a box among others. It has the size the rules give the box, less the inner room.
pub fn item<'a, M>(content: impl Into<Element<'a, M>>) -> Div<'a, M> {
    Div {
        rules: Rules::new(css::Display::Block),
        body: Body::Element(content.into()),
        widths: Vec::new(),
        counts: None,
    }
}

/// What a box is among others, and how large.
impl<'a, M> Div<'a, M> {
    fn of(display: css::Display, boxes: impl IntoIterator<Item = Self>) -> Self {
        Self {
            rules: Rules::new(display),
            body: Body::Boxes(boxes.into_iter().collect()),
            widths: Vec::new(),
            counts: None,
        }
    }

    /// One box more, after the others. A box of an [`item`] has no room for another.
    pub fn push(mut self, more: Self) -> Self {
        if let Body::Boxes(boxes) = &mut self.body {
            boxes.push(more);
        }
        self
    }

    /// Other rules where the whole layout is at least `width` wide (`@media (min-width: …)`, `md:`):
    /// `.column().at(query::MD, |it| it.row())`. Of several that hold the last one is the strongest, so
    /// write the narrow window first and go up. What is in the box cannot be changed here; for that there
    /// is [`by_width`](crate::query::by_width).
    pub fn at(
        mut self,
        width: f32,
        change: impl Fn(Div<'static, M>) -> Div<'static, M> + 'a,
    ) -> Self {
        self.widths.push((Widths::From(width), Box::new(change)));
        self
    }

    /// Other rules where the whole layout is narrower than `width` (`@media (width < …)`, `max-md:`).
    pub fn under(
        mut self,
        width: f32,
        change: impl Fn(Div<'static, M>) -> Div<'static, M> + 'a,
    ) -> Self {
        self.widths.push((Widths::Under(width), Box::new(change)));
        self
    }

    /// Another look while a part in it has the focus (`:focus-within`): a field that is written in, a button
    /// that Tab came to. What is not said again stays, and so do the sizes: only what is drawn changes, the
    /// line, the ground, the shadow. Say it after the look at rest.
    #[doc(alias = ":focus-within")]
    pub fn focus_within(mut self, change: impl FnOnce(Div<'static, M>) -> Div<'static, M>) -> Self {
        let other = Div {
            rules: self.rules.clone(),
            body: Body::Boxes(Vec::new()),
            widths: Vec::new(),
            counts: None,
        };
        self.rules.within = Some(Box::new(change(other).rules.skin));
        self
    }

    /// The box is not there: no room, no picture, no mouse (`display: none`).
    pub fn hide(mut self) -> Self {
        self.rules.hidden = true;
        self
    }

    /// It is there again: `.hide().at(query::MD, |it| it.show())`.
    pub fn show(mut self) -> Self {
        self.rules.hidden = false;
        self
    }

    /// Its width; without it that of the room or of the content, by the rules.
    pub fn width(mut self, width: impl Into<Len>) -> Self {
        self.rules.css.size.width = width.into().size();
        self
    }

    /// Its height.
    pub fn height(mut self, height: impl Into<Len>) -> Self {
        self.rules.css.size.height = height.into().size();
        self
    }

    /// The least width (`min-width`). Where nothing is said a box in a line is never narrower than its
    /// longest word: `min_width(0.0)` lets it be, and the words are cut.
    pub fn min_width(mut self, least: impl Into<Len>) -> Self {
        let least = least.into();
        self.rules.css.min_size.width = least.or_auto();
        self.rules.least = least.word();
        self
    }

    /// The least height (`min-height`).
    pub fn min_height(mut self, least: impl Into<Len>) -> Self {
        self.rules.css.min_size.height = least.into().or_auto();
        self
    }

    /// The greatest width (`max-width`).
    pub fn max_width(mut self, most: impl Into<Len>) -> Self {
        let most = most.into();
        self.rules.css.max_size.width = most.or_auto();
        self.rules.most = most.word();
        self
    }

    /// The greatest height (`max-height`).
    pub fn max_height(mut self, most: impl Into<Len>) -> Self {
        self.rules.css.max_size.height = most.into().or_auto();
        self
    }

    /// Its width in shares of its height, for the side that is not given (`aspect-ratio`).
    pub fn aspect_ratio(mut self, ratio: f32) -> Self {
        self.rules.css.aspect_ratio = (ratio.is_finite() && ratio > 0.0).then_some(ratio);
        self
    }

    /// The room outside, on every side (`margin`). One side alone has its own word after this one.
    pub fn margin(self, margin: impl Into<Len>) -> Self {
        let margin = margin.into();
        self.margin_x(margin).margin_y(margin)
    }

    /// The room to the left and to the right; [`Len::Auto`] takes what is left on both, and the box is
    /// in the middle (`margin: 0 auto`).
    pub fn margin_x(self, margin: impl Into<Len>) -> Self {
        let margin = margin.into();
        self.margin_left(margin).margin_right(margin)
    }

    /// The room above and below.
    pub fn margin_y(self, margin: impl Into<Len>) -> Self {
        let margin = margin.into();
        self.margin_top(margin).margin_bottom(margin)
    }

    /// The room above.
    pub fn margin_top(mut self, margin: impl Into<Len>) -> Self {
        self.rules.css.margin.top = margin.into().or_auto();
        self
    }

    /// The room to the right.
    pub fn margin_right(mut self, margin: impl Into<Len>) -> Self {
        self.rules.css.margin.right = margin.into().or_auto();
        self
    }

    /// The room below.
    pub fn margin_bottom(mut self, margin: impl Into<Len>) -> Self {
        self.rules.css.margin.bottom = margin.into().or_auto();
        self
    }

    /// The room to the left; [`Len::Auto`] pushes a box of a line to its end.
    pub fn margin_left(mut self, margin: impl Into<Len>) -> Self {
        self.rules.css.margin.left = margin.into().or_auto();
        self
    }

    /// The room between its edge and what is in it (`padding`).
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.rules.padding = padding.into();
        self
    }

    /// Moved from its place by [`Self::top`] and the like, with the others where they were; and the box
    /// that an [`absolute`](Self::absolute) one inside is measured from (`position: relative`).
    pub fn relative(mut self) -> Self {
        self.rules.css.position = css::Position::Relative;
        self
    }

    /// Out of the line, over the nearest box around it that is [`relative`](Self::relative) or itself
    /// so (`position: absolute`). It stands where [`Self::top`] and the like say.
    pub fn absolute(mut self) -> Self {
        self.rules.css.position = css::Position::Absolute;
        self
    }

    /// Where it belongs, whatever was said before (`position: static`).
    pub fn in_line(mut self) -> Self {
        self.rules.css.position = css::Position::Static;
        self
    }

    /// The distance from the upper edge, for [`absolute`](Self::absolute) and
    /// [`relative`](Self::relative).
    pub fn top(mut self, by: impl Into<Len>) -> Self {
        self.rules.css.inset.top = by.into().or_auto();
        self
    }

    /// The distance from the right edge.
    pub fn right(mut self, by: impl Into<Len>) -> Self {
        self.rules.css.inset.right = by.into().or_auto();
        self
    }

    /// The distance from the lower edge.
    pub fn bottom(mut self, by: impl Into<Len>) -> Self {
        self.rules.css.inset.bottom = by.into().or_auto();
        self
    }

    /// The distance from the left edge.
    pub fn left(mut self, by: impl Into<Len>) -> Self {
        self.rules.css.inset.left = by.into().or_auto();
        self
    }

    /// The distance from all four edges: with `0.0` it covers the box (`inset`).
    pub fn inset(self, by: impl Into<Len>) -> Self {
        let by = by.into();
        self.top(by).right(by).bottom(by).left(by)
    }

    /// How high it lies over the boxes it stands with (`z-index`): one with more is over one with less,
    /// one with a number over one without. Where boxes overlap, the upper one gets the mouse.
    pub fn z(mut self, height: i32) -> Self {
        self.rules.z = Some(height);
        self
    }

    /// The mouse goes through it to what is below (`pointer-events: none`).
    pub fn pass_through(mut self) -> Self {
        self.rules.ghost = true;
        self
    }
}

/// How a box stands in a line of [`flex`].
impl<M> Div<'_, M> {
    /// Its share of the room that is left (`flex-grow`). Nothing by itself.
    pub fn grow(mut self, share: f32) -> Self {
        self.rules.grow = Some(share.max(0.0));
        self
    }

    /// Its share of the room that is missing (`flex-shrink`), 1 by itself: with `0.0` it keeps its size.
    pub fn shrink(mut self, share: f32) -> Self {
        self.rules.css.flex_shrink = share.max(0.0);
        self
    }

    /// The size along the line before the room is shared (`flex-basis`).
    pub fn basis(mut self, size: impl Into<Len>) -> Self {
        self.rules.basis = Some(size.into());
        self
    }

    /// A share of the whole line, whatever is in it: `flex(2.0)` is twice as large as `flex(1.0)`
    /// (`flex: 2`, that is `2 1 0%`).
    pub fn flex(self, share: f32) -> Self {
        self.grow(share).shrink(1.0).basis(Len::Percent(0.0))
    }

    /// Its place among its neighbours: one with less goes first, and the same keep the order they were
    /// written in (`order`). The picture alone changes, not the order for a reader of the window.
    pub fn order(mut self, order: i32) -> Self {
        self.rules.order = order;
        self
    }

    /// Where this box stands across the line, or in the height of its row of a grid (`align-self`).
    pub fn align_self(mut self, align: Items) -> Self {
        self.rules.css.align_self = Some(align.align());
        self
    }

    /// Where this box stands in the width of its column of a grid (`justify-self`).
    pub fn justify_self(mut self, align: Items) -> Self {
        self.rules.css.justify_self = Some(align.align());
        self
    }

    /// Both at once (`place-self`).
    pub fn place_self(self, align: Items) -> Self {
        self.align_self(align).justify_self(align)
    }

    /// Where its words stand, from its upper edge, for [`Items::Baseline`]: only for an element whose
    /// words the kit cannot find by itself. It finds every text, also one inside a button.
    pub fn baseline(mut self, from_top: f32) -> Self {
        self.rules.baseline = Some(from_top);
        self
    }
}

/// How a box lays out those in it.
impl<'a, M> Div<'a, M> {
    /// From left to right (`flex-direction: row`), as by itself.
    pub fn row(self) -> Self {
        self.direction(css::FlexDirection::Row)
    }

    /// From right to left (`row-reverse`).
    pub fn row_reverse(self) -> Self {
        self.direction(css::FlexDirection::RowReverse)
    }

    /// From the top down (`column`).
    pub fn column(self) -> Self {
        self.direction(css::FlexDirection::Column)
    }

    /// From the bottom up (`column-reverse`).
    pub fn column_reverse(self) -> Self {
        self.direction(css::FlexDirection::ColumnReverse)
    }

    fn direction(mut self, direction: css::FlexDirection) -> Self {
        self.rules.css.flex_direction = direction;
        self
    }

    /// What does not fit goes on in a new line (`flex-wrap: wrap`).
    pub fn wrap(mut self) -> Self {
        self.rules.css.flex_wrap = css::FlexWrap::Wrap;
        self
    }

    /// The same, and a new line is above the last one (`wrap-reverse`).
    pub fn wrap_reverse(mut self) -> Self {
        self.rules.css.flex_wrap = css::FlexWrap::WrapReverse;
        self
    }

    /// One line, as by itself (`nowrap`).
    pub fn no_wrap(mut self) -> Self {
        self.rules.css.flex_wrap = css::FlexWrap::NoWrap;
        self
    }

    /// The room between two boxes, both ways (`gap`).
    pub fn gap(self, gap: impl Into<Len>) -> Self {
        let gap = gap.into();
        self.row_gap(gap).column_gap(gap)
    }

    /// The room between two rows.
    pub fn row_gap(mut self, gap: impl Into<Len>) -> Self {
        self.rules.css.gap.height = gap.into().or_none();
        self
    }

    /// The room between two columns, or two boxes of a row.
    pub fn column_gap(mut self, gap: impl Into<Len>) -> Self {
        self.rules.css.gap.width = gap.into().or_none();
        self
    }

    /// Where the boxes stand across the line, or in the height of their rows (`align-items`).
    pub fn align_items(mut self, align: Items) -> Self {
        self.rules.css.align_items = align.align();
        self
    }

    /// Where the boxes of a grid stand in the width of their columns (`justify-items`).
    pub fn justify_items(mut self, align: Items) -> Self {
        self.rules.css.justify_items = align.align();
        self
    }

    /// Both at once: `place_items(Items::Center)` is the middle of every place (`place-items`).
    pub fn place_items(self, align: Items) -> Self {
        self.align_items(align).justify_items(align)
    }

    /// How the room left along the line, or beside the columns, is shared out (`justify-content`).
    pub fn justify_content(mut self, content: Content) -> Self {
        self.rules.css.justify_content = content.align();
        self
    }

    /// How the room left over and under the lines, or the rows, is shared out (`align-content`).
    pub fn align_content(mut self, content: Content) -> Self {
        self.rules.css.align_content = content.align();
        self
    }

    /// Both at once (`place-content`).
    pub fn place_content(self, content: Content) -> Self {
        self.justify_content(content).align_content(content)
    }

    /// The columns of a grid (`grid-template-columns`): `columns([Px(240.0), Fr(1.0)])`.
    pub fn columns(mut self, tracks: impl IntoIterator<Item = Track>) -> Self {
        self.rules.css.grid_template_columns = tracks.into_iter().map(|t| t.part()).collect();
        self
    }

    /// Tells how many columns stand in this grid: once at first, and again when it is another number. So the
    /// program knows where the arrow down goes: as many boxes on.
    ///
    /// ```ignore
    /// grid(cards).columns([auto_fill([minmax(Px(200.0), Fr(1.0))])]).on_columns(Message::Columns)
    /// ```
    ///
    /// It is not for [`Div::at`]. Of several grids in one layout the first is the first also after one came
    /// or went before it; where they do, each is better an element of its own in a
    /// [`keyed`](iced::widget::keyed) column.
    pub fn on_columns(mut self, message: impl Fn(usize) -> M + 'a) -> Self {
        self.counts = Some(Box::new(message));
        self
    }

    /// The rows of a grid (`grid-template-rows`); without it as many as are needed, each as high as its
    /// content.
    pub fn rows(mut self, tracks: impl IntoIterator<Item = Track>) -> Self {
        self.rules.css.grid_template_rows = tracks.into_iter().map(|t| t.part()).collect();
        self
    }

    /// The columns beyond those that were named (`grid-auto-columns`).
    pub fn auto_columns(mut self, tracks: impl IntoIterator<Item = Track>) -> Self {
        self.rules.css.grid_auto_columns = tracks.into_iter().map(|t| t.added()).collect();
        self
    }

    /// The rows beyond those that were named (`grid-auto-rows`).
    pub fn auto_rows(mut self, tracks: impl IntoIterator<Item = Track>) -> Self {
        self.rules.css.grid_auto_rows = tracks.into_iter().map(|t| t.added()).collect();
        self
    }

    /// How the free places are filled (`grid-auto-flow`).
    pub fn auto_flow(mut self, flow: Flow) -> Self {
        self.rules.css.grid_auto_flow = flow.flow();
        self
    }

    /// Names for the places of a grid, a line of them for every row, a dot for a free one
    /// (`grid-template-areas`): `areas(["head head", "side main"])`. A name over several places has to
    /// make a rectangle. A box takes one with [`Self::area`].
    pub fn areas<S: AsRef<str>>(mut self, rows: impl IntoIterator<Item = S>) -> Self {
        let rows: Vec<S> = rows.into_iter().collect();
        self.rules.css.grid_template_areas = values::areas(&rows);
        self
    }

    /// The place of this box in the grid around it, by its name (`grid-area`).
    pub fn area(mut self, name: &str) -> Self {
        self.rules.css.grid_row = values::area(name);
        self.rules.css.grid_column = values::area(name);
        self
    }

    /// Between which columns of the grid around it this box lies (`grid-column`):
    /// `grid_column(span(2))`, `grid_column(line(1).to(-1))`.
    pub fn grid_column(mut self, lines: Lines) -> Self {
        self.rules.css.grid_column = lines.place();
        self
    }

    /// Between which rows of the grid around it this box lies (`grid-row`).
    pub fn grid_row(mut self, lines: Lines) -> Self {
        self.rules.css.grid_row = lines.place();
        self
    }
}

/// How a box looks: nothing, until it is told what. The same words as those of a
/// [`frame`](crate::parts::frame::frame).
impl<M> Div<'_, M> {
    /// The colour of the words inside (`color`).
    pub fn color(mut self, ink: Color) -> Self {
        self.rules.skin.ink = Some(ink);
        self
    }

    /// The ground of the box: a colour or a gradient.
    pub fn background(mut self, ground: impl Into<Background>) -> Self {
        self.rules.skin.ground = Some(ground.into());
        self
    }

    /// Its corners, one number or one for each (`border-radius`).
    pub fn radius(mut self, radius: impl Into<Radius>) -> Self {
        self.rules.skin.radius = radius.into();
        self
    }

    /// A line around the box, `width` points thick, inside its size (`border`).
    pub fn border(mut self, line: Line, width: f32, color: Color) -> Self {
        self.rules.skin.border(line, width, color);
        self
    }

    /// A whole line at one edge only (`border-bottom`); it takes no room from the content.
    pub fn side(mut self, at: At, width: f32, color: Color) -> Self {
        self.rules.skin.side(at, width, color);
        self
    }

    /// A line beyond the box, `offset` points from it (`outline`, `ring`). It takes no room.
    pub fn ring(mut self, width: f32, color: Color, offset: f32) -> Self {
        self.rules.skin.ring(width, color, offset);
        self
    }

    /// A shadow of the table (`scale::SHADOW_MD`) or of your own layers (`box-shadow`).
    pub fn shadow(mut self, layers: &[ShadowLayer]) -> Self {
        self.rules.skin.shadow(layers);
        self
    }

    /// What does not fit in the box is not seen, and does not keep it from being smaller
    /// (`overflow: hidden`); its round corners cut it too.
    pub fn clip(mut self) -> Self {
        self.rules.clip = true;
        self
    }

    crate::parts::frame::effects::words!(rules.skin.effects);
}

impl Rules {
    /// The rules in the words of the engine, for a box that is there.
    fn engine(&self) -> css::Style {
        let mut css = self.css.clone();
        let line = css::LengthPercentage::length(self.skin.line());
        css.border = taffy::Rect {
            left: line,
            right: line,
            top: line,
            bottom: line,
        };
        css.padding = values::inner(self.padding);
        // No box is smaller than its line and its inner room, whatever it was told.
        let edges = [self.padding.x(), self.padding.y()].map(|room| room + 2.0 * self.skin.line());
        for (least, edge) in [&mut css.min_size.width, &mut css.min_size.height]
            .into_iter()
            .zip(edges)
        {
            if least
                .maybe_resolve(None, values::sum)
                .is_some_and(|least| least < edge)
            {
                *least = css::LengthPercentageAuto::length(edge);
            }
        }
        for (size, edge) in [&mut css.size.width, &mut css.size.height]
            .into_iter()
            .zip(edges)
        {
            if size
                .maybe_resolve(None, values::sum)
                .is_some_and(|size| size < edge)
            {
                *size = css::Dimension::length(edge);
            }
        }
        if self.clip {
            css.overflow = taffy::Point {
                x: css::Overflow::Hidden,
                y: css::Overflow::Hidden,
            };
        }
        css.flex_grow = self.grow.unwrap_or(0.0);
        css.flex_basis = self.basis.unwrap_or_default().size();
        css
    }
}
