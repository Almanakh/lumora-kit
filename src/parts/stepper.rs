//! Steps of one job in their order: what is done, what is going on now and what is still ahead.
//!
//! ```ignore
//! stepper([step("Address").on_press(Message::Back(0)), step("Payment"), step("Receipt")], 1)
//! ```
//!
//! The mark of a step is a [round check](super::radio) grown to hold a number: ticked when the step is
//! done. How much of one job is done, with no steps to name, is a [`progress`](super::progress).

use std::borrow::Cow;

use iced::widget::{Column, Row, column, container, row, space, text};
use iced::{Alignment, Background, Border, Color, Element, Length};

use crate::icon::{self, Icon};
use crate::ink;
use crate::meaning::{Meaning, Role, meant};
use crate::parts::{badge, link};
use crate::scheme as look;
use crate::standard::{self, scale};
use crate::theme;

/// The circle of a step.
const MARK: f32 = scale::SPACE_5;
/// A strong line: the way between two steps and the edge of the one going on.
const STRONG: f32 = scale::SPACE_0_5;
/// The least a line between two steps comes to.
const LINE: f32 = scale::SPACE_4;

/// One step; see [`step`].
#[derive(Debug, Clone)]
#[must_use]
pub struct Step<'a, M> {
    words: Cow<'a, str>,
    body: Option<Cow<'a, str>>,
    wrong: bool,
    on_press: Option<M>,
}

/// A step called `words`.
pub fn step<'a, M>(words: impl Into<Cow<'a, str>>) -> Step<'a, M> {
    Step {
        words: words.into(),
        body: None,
        wrong: false,
        on_press: None,
    }
}

impl<'a, M> Step<'a, M> {
    /// Quiet words under the name.
    pub fn body(self, words: impl Into<Cow<'a, str>>) -> Self {
        Self {
            body: Some(words.into()),
            ..self
        }
    }

    /// Something in it is not right.
    pub fn wrong(self, wrong: bool) -> Self {
        Self { wrong, ..self }
    }

    /// It can be gone to. The application gives this to the steps it lets people come back to.
    pub fn on_press(self, message: M) -> Self {
        Self {
            on_press: Some(message),
            ..self
        }
    }
}

/// Where a step is in the order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stand {
    Done,
    Now,
    Ahead,
}

/// The steps; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct Stepper<'a, M> {
    steps: Vec<Step<'a, M>>,
    now: usize,
    upright: bool,
    name: Cow<'a, str>,
}

/// `steps` of which `now`, counted from 0, is going on; those before it are done. With `now` past the
/// last one all of them are.
#[doc(alias("wizard", "steps"))]
pub fn stepper<'a, M>(steps: impl IntoIterator<Item = Step<'a, M>>, now: usize) -> Stepper<'a, M> {
    Stepper {
        steps: steps.into_iter().collect(),
        now,
        upright: false,
        name: "Steps".into(),
    }
}

impl<'a, M> Stepper<'a, M> {
    /// One under another, with room for the words of each.
    pub fn upright(self) -> Self {
        Self {
            upright: true,
            ..self
        }
    }

    /// The name of the whole, in the language of the application.
    pub fn name(self, name: impl Into<Cow<'a, str>>) -> Self {
        Self {
            name: name.into(),
            ..self
        }
    }
}

impl<'a, M: Clone + 'a> From<Stepper<'a, M>> for Element<'a, M> {
    fn from(part: Stepper<'a, M>) -> Self {
        let last = part.steps.len().saturating_sub(1);
        let thick = Length::Fixed(STRONG);
        let mut parts = Vec::new();
        for (at, step) in part.steps.into_iter().enumerate() {
            let stand = match at.cmp(&part.now) {
                std::cmp::Ordering::Less => Stand::Done,
                std::cmp::Ordering::Equal => Stand::Now,
                std::cmp::Ordering::Greater => Stand::Ahead,
            };
            let (words, press, wrong) = (step.words.clone(), step.on_press.clone(), step.wrong);
            let mark = mark(at + 1, stand, wrong);
            let said = said(step, stand);
            // A line under the mark of an upright step is as long as its words are high.
            let view: Element<'a, M> = if part.upright {
                let mut rail = column![mark].align_x(Alignment::Center);
                let mut said = column![said];
                if at < last {
                    rail = rail
                        .push(space().height(scale::SPACE_1))
                        .push(way(stand == Stand::Done, thick, Length::Fill))
                        .push(space().height(scale::SPACE_1));
                    said = said.push(space().height(LINE));
                }
                row![rail, said]
                    .spacing(scale::SPACE_2)
                    .height(Length::Shrink)
                    .into()
            } else {
                row![mark, said].spacing(scale::SPACE_2).into()
            };
            let locked = press.is_none() && stand == Stand::Ahead;
            let view = match press {
                Some(message) => link::bare_button(view, message),
                None => view,
            };
            let mut meaning = Meaning::new(Role::Link, words.as_ref())
                .selected(stand == Stand::Now)
                .disabled(locked);
            if wrong {
                meaning = meaning.invalid(true);
            }
            parts.push(meant(view, meaning));
            if at < last && !part.upright {
                let line = container(way(stand == Stand::Done, Length::Fill, thick)).center_y(MARK);
                parts.push(
                    line.padding([0.0, scale::SPACE_2])
                        .width(Length::Fill)
                        .into(),
                );
            }
        }
        let view: Element<'a, M> = if part.upright {
            Column::with_children(parts).into()
        } else {
            Row::with_children(parts).into()
        };
        meant(view, Meaning::new(Role::Navigation, part.name.as_ref()))
    }
}

/// The words beside the mark.
fn said<'a, M: 'a>(step: Step<'a, M>, stand: Stand) -> Element<'a, M> {
    let size = standard::text(scale::TEXT_SM);
    let quiet = theme::text_dim();
    let (ink, font) = match stand {
        Stand::Now => (theme::text(), theme::font_bold()),
        Stand::Done => (theme::text(), theme::font()),
        Stand::Ahead => (quiet, theme::font()),
    };
    let ink = if step.wrong {
        ink::fit(
            danger(),
            &[theme::panel(), theme::workspace()],
            ink::TEXT_MIN,
        )
    } else {
        ink
    };
    let words = text(step.words).size(size).font(font).color(ink);
    let words = container(words).center_y(MARK).height(Length::Shrink);
    let mut said = column![words.height(MARK)];
    if let Some(body) = step.body {
        said = said.push(text(body).size(size).color(quiet));
    }
    said.into()
}

fn danger() -> Color {
    look::with(|look| look.colors.danger)
}

/// The circle: a number, a tick for what is done, a cross where something is not right.
fn mark<'a, M: 'a>(number: usize, stand: Stand, wrong: bool) -> Element<'a, M> {
    let m = look::with(|look| look.materials);
    let ground = theme::panel();
    let filled = theme::accent::graphic(m.sel, ground);
    let (fill, edge, ink) = match stand {
        _ if wrong => {
            let red = theme::accent::graphic(danger(), ground);
            (None, red, red)
        }
        Stand::Done => (Some(filled), filled, ink::extreme(filled)),
        Stand::Now => (None, filled, m.t1),
        Stand::Ahead => (None, m.t3, m.t2),
    };
    let inside: Element<'a, M> = match stand {
        _ if wrong => icon::view(Icon::CLOSE, scale::SPACE_3, ink),
        Stand::Done => icon::view(Icon::CHECK, scale::SPACE_3, ink),
        _ => text(number.to_string())
            .size(standard::text(scale::TEXT_XS))
            .color(ink)
            .into(),
    };
    // The one going on has a line twice as strong: its colour alone is not seen by everybody.
    let width = if stand == Stand::Now {
        STRONG
    } else {
        standard::hair()
    };
    container(inside)
        .center_x(MARK)
        .center_y(MARK)
        .style(move |_| container::Style {
            background: fill.map(Background::Color),
            border: Border {
                color: edge,
                width,
                ..badge::circle(MARK)
            },
            ..container::Style::default()
        })
        .into()
}

/// The way from one step to the next, as the bar of a [`progress`](super::progress): walked or not yet.
fn way<'a, M: 'a>(done: bool, width: Length, height: Length) -> Element<'a, M> {
    let ink = look::with(|look| if done { look.bar.rest } else { look.bar.track });
    container(space().width(width).height(height))
        .style(move |_| container::Style {
            background: Some(Background::Color(ink)),
            ..container::Style::default()
        })
        .into()
}

#[cfg(test)]
mod tests;
