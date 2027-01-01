//! A choice card: a large pressable plate with its own content, for example a welcome
//! screen tile (an action with its key) or a template card in a "New from template"
//! window.

use iced::widget::button;
use iced::{Background, Border, Color, Element, Length, Padding};

use crate::scheme as look;
use crate::state::Status;
use crate::style::{Case, Part, State};

/// How the card looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Face {
    /// A way to act: under the mouse and when `chosen` ("in progress") it has the hover fill.
    Way {
        /// This way is the one in progress.
        chosen: bool,
    },
    /// A template card: the selected one has a line in the selection colour.
    Template {
        /// This template is the selected one.
        selected: bool,
    },
}

impl Face {
    /// Its row of the style table, and whether it is on there.
    const fn case(self) -> (Part, bool) {
        match self {
            Self::Way { chosen } => (Part::ChoiceWay, chosen),
            Self::Template { selected } => (Part::ChoiceCard, selected),
        }
    }
}

/// The look of a card in `state`: one fill and a border, all an iced button draws.
fn style(part: Part, state: State) -> button::Style {
    look::with(|look| {
        let case = Case::from(part);
        button::Style {
            background: Some(Background::Color(case.flat(look, state))),
            text_color: case.ink(look, state),
            border: Border {
                color: case.edge(look, state).unwrap_or(Color::TRANSPARENT),
                width: match (case.edge(look, state), part) {
                    (None, _) => 0.0,
                    // The line of the chosen is as wide as every selection line
                    // (`chosen::LINE_W`): points, not device pixels.
                    (_, Part::ChoiceCard) => crate::style::style(part, state).border_width,
                    _ => case.edge_width(look, state),
                },
                radius: crate::standard::BUTTON.live_r().into(),
            },
            ..button::Style::default()
        }
    })
}

/// A card with the content `content`.
pub struct ChoiceCard<'a, M> {
    content: Element<'a, M>,
    face: Face,
    width: Length,
    height: Length,
    padding: Padding,
    message: M,
    tabbed: bool,
    focused: bool,
    status: Option<Status>,
}

/// A card with `content`; a click sends `message`. Sized by its content until a size is set.
pub fn choice_card<'a, M>(
    content: impl Into<Element<'a, M>>,
    face: Face,
    message: M,
) -> ChoiceCard<'a, M> {
    ChoiceCard {
        content: content.into(),
        face,
        width: Length::Shrink,
        height: Length::Shrink,
        padding: Padding::new(crate::standard::scale::SPACE_3),
        message,
        tabbed: false,
        focused: false,
        status: None,
    }
}

impl<M> ChoiceCard<'_, M> {
    /// Width of the card.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Height of the card.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Padding between the card's edge and its content.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Puts the card in the Tab order.
    #[must_use]
    pub fn tabbed(mut self) -> Self {
        self.tabbed = true;
        self
    }

    /// In the Tab order and focused without Tab, a "focus" catalogue sample.
    #[must_use]
    pub fn focused(mut self) -> Self {
        self.focused = true;
        self.tabbed()
    }

    /// Switched off (`disabled`): the card and all that is in it are at half strength, and it takes no press.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(Status::Disabled)
        } else {
            self
        }
    }

    /// Show in state `status` without a mouse (catalogues, reference frames).
    #[must_use]
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }
}

impl<'a, M: Clone + 'a> From<ChoiceCard<'a, M>> for Element<'a, M> {
    fn from(card: ChoiceCard<'a, M>) -> Self {
        let ChoiceCard {
            content,
            face,
            width,
            height,
            padding,
            message,
            tabbed,
            focused,
            status: shown,
        } = card;
        let off = shown == Some(Status::Disabled);
        let message = (!off).then_some(message);
        let corner = crate::standard::BUTTON.live_r();
        let shown = shown.map(button::Status::from);
        let button = button(content)
            .width(width)
            .height(height)
            .padding(padding)
            .on_press_maybe(message.clone());
        let (part, on) = face.case();
        let button = button.style(move |_, status| {
            let status = crate::state::Status::from(shown.unwrap_or(status));
            // A card always takes a press: only `disabled` switches it off.
            style(
                part,
                State::of(crate::unfold::settled(status, shown.is_none()), on),
            )
        });
        let button = if off {
            crate::finish::veiled(button, corner)
        } else {
            button.into()
        };
        let button = match face {
            Face::Way { .. } => button,
            // The chosen template wears the halo of the chosen (`chosen::halo`): Light only, as
            // every selection line, and only around a line.
            Face::Template { .. } => {
                let lined = crate::style::style(part, State::On).border.is_some();
                crate::chosen::halo(button, corner, on && lined && !off)
            }
        };
        if tabbed {
            crate::focus::press_outset_with(button, message, corner, Padding::ZERO, focused)
        } else {
            button
        }
    }
}

#[cfg(test)]
mod tests {
    use iced::Size;
    use iced::widget::text;

    use super::*;

    fn card(face: Face, shown: Option<Status>) -> Element<'static, u8> {
        let card = choice_card(text("Empty project"), face, 7).width(Length::Fixed(180.0));
        match shown {
            Some(status) => card.status(status).into(),
            None => card.into(),
        }
    }

    /// The chosen template has the halo of the chosen outside its line in Light, none in Dark
    /// (the browser's sample has it, the kit had lost it).
    #[test]
    fn the_chosen_template_has_its_halo_in_light_only() {
        use crate::testing::Theme as ThemeName;
        let size = Size::new(192.0, 60.0);
        for (theme, halo) in [(ThemeName::Light, true), (ThemeName::Dark, false)] {
            crate::testing::update(|choice| choice.theme = theme);
            let view = iced::widget::container(card(Face::Template { selected: true }, None))
                .center(Length::Fill);
            let rgba = crate::testing::pixels(view.into(), size, 1.0);
            crate::testing::update(|choice| *choice = crate::testing::Choice::default());
            // Two pixels left of the card's edge, half way down: the halo or the ground.
            let x = ((192.0 - 180.0) / 2.0 - 2.0) as usize;
            let y = 30usize;
            let at = |x: usize| &rgba[(y * 192 + x) * 4..(y * 192 + x) * 4 + 3];
            let corner = &rgba[0..3];
            assert_eq!(
                at(x) != corner,
                halo,
                "{theme:?}: {:?} vs ground {:?}",
                at(x),
                corner
            );
        }
    }

    /// The line of the chosen card is wider than the edge under the mouse, and another colour.
    #[test]
    fn the_chosen_line_is_not_the_edge_under_the_mouse() {
        let border = |state| style(Part::ChoiceCard, state).border;
        let chosen = border(State::On);
        let hovered = border(State::Hover);
        assert_eq!(chosen.width, crate::chosen::LINE_W);
        assert!(hovered.width < chosen.width);
        assert_ne!(chosen.color, hovered.color);
        assert_ne!(hovered.color, border(State::Rest).color);
    }

    /// Half of the panel lies over the card: the words an application has coloured itself fade too.
    #[test]
    fn a_card_that_is_switched_off_fades_with_its_words_and_takes_no_press() {
        let size = Size::new(192.0, 60.0);
        let card = |off: bool| -> Element<'static, u8> {
            let words = text("Empty project").color(crate::theme::danger());
            let card = choice_card(words, Face::Way { chosen: false }, 7).tabbed();
            card.width(180.0).disabled(off).into()
        };
        let red = |off| {
            let rgba = crate::testing::pixels(card(off), size, 1.0);
            let (pixels, _) = rgba.as_chunks::<4>();
            let reds = pixels.iter().map(|[r, g, _, _]| r.saturating_sub(*g));
            f32::from(reds.max().unwrap_or(0))
        };
        let share = red(true) / red(false);
        assert!((0.4..0.6).contains(&share), "{share} of the red is left");
        let mut ui = iced_test::simulator(card(true));
        ui.click("Empty project").expect("card");
        assert_eq!(ui.into_messages().count(), 0);
    }

    #[test]
    fn hover_and_chosen_look_different_and_a_click_picks_the_card() {
        let size = Size::new(192.0, 60.0);
        let frame = |face, shown| crate::testing::pixels(card(face, shown), size, 1.0);
        for (plain, chosen) in [
            (Face::Way { chosen: false }, Face::Way { chosen: true }),
            (
                Face::Template { selected: false },
                Face::Template { selected: true },
            ),
        ] {
            let rest = frame(plain, None);
            assert_ne!(rest, frame(chosen, None), "{chosen:?}");
            assert_ne!(
                rest,
                frame(plain, Some(Status::Hover)),
                "{plain:?} under the mouse"
            );
            let mut ui = iced_test::simulator(card(plain, None));
            ui.click("Empty project").expect("card");
            assert_eq!(ui.into_messages().collect::<Vec<_>>(), [7]);
        }
    }
}
