//! A colour swatch: a square or a dot filled with the colour on offer, a click picks it;
//! the picked one has a 2 px ring in the text colour. For quick accent and background
//! colours, custom colour and the like. In the Tab order.

use iced::widget::{button, container, space};
use iced::{Border, Color, Element, Length, Padding, Theme};

use crate::theme;

/// Form of the swatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Form {
    /// A dot: ready-made colours.
    Dot,
    /// A square: a custom colour.
    Square,
}

/// Rim of an unpicked swatch. The swatch is a graphic and needs 3 : 1 against the section
/// background: if the fill does not give it (light grey on a light theme), the rim is the kit's
/// `t3` (`hair_strong` gives only about 1.4 : 1), otherwise the usual `EDGE`, so Dark stays the same.
pub fn swatch_edge(fill: Color) -> Color {
    let (bg, strong) = crate::scheme::with(|look| (look.materials.raise, look.materials.t3));
    if crate::theme::accent::contrast(fill, bg) >= 3.0 {
        theme::edge_color()
    } else {
        strong
    }
}

/// A swatch of `fill` with side `size`.
pub struct SwatchPick<M> {
    fill: Color,
    size: f32,
    shape: Form,
    contrast: bool,
    ring: bool,
    focused: bool,
    status: Option<crate::state::Status>,
    message: M,
}

/// A swatch of colour `fill`, `size` pixels a side, that sends `message` when clicked.
#[doc(alias = "color_picker")]
pub fn swatch_pick<M>(fill: Color, size: f32, shape: Form, message: M) -> SwatchPick<M> {
    SwatchPick {
        fill,
        size,
        shape,
        contrast: false,
        ring: false,
        focused: false,
        status: None,
        message,
    }
}

impl<M> SwatchPick<M> {
    /// Switched on (`:checked`): picked (or its colour picker is open), with the ring.
    #[must_use]
    pub fn checked(self, checked: bool) -> Self {
        Self {
            ring: checked,
            ..self
        }
    }

    /// Switched off (`disabled`): it is shown at half strength and cannot be picked.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(crate::state::Status::Disabled)
        } else {
            self
        }
    }

    /// Show in state `status` without a mouse (catalogues, reference frames).
    #[must_use]
    pub fn status(self, status: crate::state::Status) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }

    /// Keep the rim visible even where the fill blends into the background ([`swatch_edge`]).
    #[must_use]
    pub fn contrast(self) -> Self {
        Self {
            contrast: true,
            ..self
        }
    }

    /// Keyboard focus without Tab, a "focus" catalogue sample.
    #[must_use]
    pub fn focused(self) -> Self {
        Self {
            focused: true,
            ..self
        }
    }
}

impl<'a, M: Clone + 'a> From<SwatchPick<M>> for Element<'a, M> {
    fn from(pick: SwatchPick<M>) -> Self {
        let SwatchPick {
            fill,
            size,
            shape,
            contrast,
            ring,
            focused,
            status,
            message,
        } = pick;
        let at = status.unwrap_or_default();
        let message = at.is_enabled().then_some(message);
        let face = container(space())
            .width(size)
            .height(size)
            .style(move |_: &Theme| container::Style {
                background: Some(at.dim(fill).into()),
                border: Border {
                    color: at.dim(if ring {
                        theme::text()
                    } else if contrast {
                        swatch_edge(fill)
                    } else {
                        theme::edge_color()
                    }),
                    width: if ring { 2.0 } else { 1.0 },
                    radius: match shape {
                        Form::Dot => (size / 2.0).into(),
                        Form::Square => crate::standard::LIST_ROW.live_r().into(),
                    },
                },
                ..container::Style::default()
            });
        // The focus ring follows the swatch shape, 2 px off it: a button padding of 2 plus a ring
        // inset of 1 would give 3, so the ring goes one pixel inward. It does not move the layout.
        let radius = match shape {
            Form::Dot => size / 2.0,
            Form::Square => crate::standard::LIST_ROW.live_r(),
        } + 1.0;
        let style = theme::bare_button;
        let button = button(face)
            .padding(crate::standard::scale::SPACE_0_5)
            .width(Length::Shrink)
            .style(move |theme, now| style(theme, status.map_or(now, Into::into)))
            .on_press_maybe(message.clone());
        crate::focus::press_outset_with(
            button,
            message,
            radius,
            Padding::new(-crate::standard::scale::SPACE_PX),
            focused,
        )
    }
}

#[cfg(test)]
mod tests {
    use iced::{Point, Size};

    use super::*;

    fn pick(ring: bool) -> Element<'static, u8> {
        swatch_pick(Color::WHITE, 20.0, Form::Dot, 7)
            .checked(ring)
            .into()
    }

    #[test]
    fn a_chosen_swatch_looks_different_and_a_click_picks_it() {
        let size = Size::new(32.0, 32.0);
        assert_ne!(
            crate::testing::pixels(pick(false), size, 1.0),
            crate::testing::pixels(pick(true), size, 1.0),
            "the picked one has a ring"
        );
        let mut ui = iced_test::simulator(pick(false));
        ui.click(Point::new(12.0, 12.0))
            .expect("swatch under the mouse");
        assert_eq!(ui.into_messages().collect::<Vec<_>>(), [7]);
        let off = swatch_pick(Color::WHITE, 20.0, Form::Dot, 7).disabled(true);
        let mut ui = iced_test::simulator::<u8, _, _>(off);
        ui.click(Point::new(12.0, 12.0)).expect("the same place");
        assert_eq!(ui.into_messages().count(), 0, "switched off");
    }
}
