//! The kit's checkbox: the iced `checkbox` with its own look. Shape, corners,
//! states and theme colours are set here, callers write no style. Box and text size
//! are here too: all checkboxes of the window share them.
//!
//! Look: a square with the corner of the scheme (`Options::check`), at rest a field
//! (`raise`) with a `hair_strong` outline; under the mouse a brighter outline
//! (`t3`); checked, a fill in the theme's selection colour (`sel`) and a tick in
//! the text colour `t1`. A box over a list where some rows are ticked and some are not
//! ([`Check::mixed`]) has the same fill with a dash in it.

use iced::widget::checkbox::{Status, Style};
use iced::widget::{Checkbox, container, space, stack, text};
use iced::{Background, Border, Color, Element, Length, Theme};

use crate::meaning::{Meaning, Role};
use crate::scheme as look;
use crate::standard::scale;
use crate::state;
use crate::theme;

/// Side of the box, logical pixels.
pub const SIZE: f32 = 14.0;

/// The checkbox look for `status`; public so that samples and still frames use the same one.
pub fn style(_theme: &Theme, status: Status) -> Style {
    let (checked, hovered, disabled) = match status {
        Status::Active { is_checked } => (is_checked, false, false),
        Status::Hovered { is_checked } => (is_checked, true, false),
        Status::Disabled { is_checked } => (is_checked, false, true),
    };
    let m = look::with(|look| look.materials);
    let fade = |color: Color| {
        if disabled {
            Color {
                a: color.a * 0.5,
                ..color
            }
        } else {
            color
        }
    };
    let edge = if hovered { m.t2 } else { m.t3 };
    // The fill is at least 3 : 1 against the panel: a selection colour on a light theme is pale.
    let fill = theme::accent::graphic(m.sel, theme::panel());
    Style {
        background: Background::Color(fade(if checked { fill } else { m.raise })),
        icon_color: fade(ink_on(fill)),
        border: Border {
            color: fade(if checked { fill } else { edge }),
            width: crate::standard::hair(),
            radius: look::with(|look| look.choice.check).live().into(),
        },
        text_color: Some(fade(m.t1)),
    }
}

/// Tick colour on the fill `fill`: dark on a light fill, white on a dark one (the selection
/// colour can be light or dark, and anything in a custom theme).
fn ink_on(fill: Color) -> Color {
    crate::ink::extreme(fill)
}

/// Rounding of the focus ring around a checkbox with its label.
pub(crate) fn ring() -> f32 {
    crate::standard::LIST_ROW.live_r()
}
/// Ring margin outside a checkbox with its label: the label fits its bounds tightly, and a ring
/// without a margin would sit on the letters.
pub(crate) const RING_OUTSET: iced::Padding = iced::Padding {
    top: 2.0,
    right: 5.0,
    bottom: 2.0,
    left: 3.0,
};

/// A checkbox with a label; see [`check`].
pub struct Check<'a, M> {
    on: bool,
    mixed: bool,
    label: text::Fragment<'a>,
    on_toggle: Box<dyn Fn(bool) -> M + 'a>,
    status: Option<state::Status>,
    focused: bool,
}

/// A checkbox with the label `label`; `on_toggle` makes the message from the new value. It is in
/// the Tab order: the kit's ring goes around the box and label, Enter toggles.
#[doc(alias = "checkbox")]
pub fn check<'a, M>(
    on: bool,
    label: impl text::IntoFragment<'a>,
    on_toggle: impl Fn(bool) -> M + 'a,
) -> Check<'a, M> {
    Check {
        on,
        mixed: false,
        label: label.into_fragment(),
        on_toggle: Box::new(on_toggle),
        status: None,
        focused: false,
    }
}

impl<M> Check<'_, M> {
    /// Ticked in part (`:indeterminate`): the box stands for several, and only some of them are
    /// on. It shows a dash whatever its own value is, and a press asks for all of them: `on_toggle`
    /// gets `true`.
    #[must_use]
    pub fn mixed(self, mixed: bool) -> Self {
        Self { mixed, ..self }
    }

    /// Switched off (`disabled`): it says its value at half strength and takes no press.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(state::Status::Disabled)
        } else {
            self
        }
    }

    /// Show in state `status` without a mouse (catalogues, reference frames); it has no pressed
    /// look of its own, pressed shows as hover.
    #[must_use]
    pub fn status(self, status: state::Status) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }

    /// Show with the keyboard focus without Tab (catalogues, reference frames).
    #[must_use]
    pub fn focused(self) -> Self {
        Self {
            focused: true,
            ..self
        }
    }
}

impl<'a, M: Clone + 'a> From<Check<'a, M>> for Element<'a, M> {
    fn from(part: Check<'a, M>) -> Self {
        // A dash is no tick: the box under it is empty, and a press on it says `true`.
        let on = part.on && !part.mixed;
        let disabled = part.status == Some(state::Status::Disabled);
        let flip = (!disabled).then(|| (part.on_toggle)(!on));
        let meaning = Meaning::new(Role::CheckBox, part.label.to_string())
            .pressed(on)
            .mixed(part.mixed)
            .disabled(disabled);
        let face = Face {
            ticked: on,
            filled: on || part.mixed,
            mark: part.mixed.then_some(Mark::Dash),
            round: false,
            label: part.label,
            on_toggle: (!disabled).then_some(part.on_toggle),
            shown: part.status,
        };
        crate::meaning::meant(
            crate::focus::press_outset_with(face.view(), flip, ring(), RING_OUTSET, part.focused),
            meaning,
        )
    }
}

/// What lies in a filled box in place of a tick.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Mark {
    /// Some of them are on.
    Dash,
    /// The chosen one of several ([`crate::parts::radio`]).
    Dot,
}

impl Mark {
    /// Width and height: both leave a whole number of pixels on every side of the box.
    const fn size(self) -> (f32, f32) {
        match self {
            Self::Dash => (scale::SPACE_2, scale::SPACE_0_5),
            Self::Dot => (scale::SPACE_1_5, scale::SPACE_1_5),
        }
    }
}

/// The box with its label, as a checkbox and a radio option draw it: one size, one gap, one set of
/// states for both.
pub(crate) struct Face<'a, M> {
    /// The box has a tick: iced draws it.
    pub ticked: bool,
    /// The box has the fill of a chosen one.
    pub filled: bool,
    /// Drawn in the box over the fill.
    pub mark: Option<Mark>,
    /// A circle rather than a square.
    pub round: bool,
    pub label: text::Fragment<'a>,
    /// `None` — it takes no press; how it looks then is up to `shown`.
    pub on_toggle: Option<Box<dyn Fn(bool) -> M + 'a>>,
    /// The state it is shown in; `None` — it follows the mouse.
    pub shown: Option<state::Status>,
}

impl<'a, M: 'a> Face<'a, M> {
    pub(crate) fn view(self) -> Element<'a, M> {
        let (shown, filled, round) = (self.shown, self.filled, self.round);
        let live = shown != Some(state::Status::Disabled);
        let checkbox = Checkbox::new(self.ticked)
            .label(self.label)
            .on_toggle_maybe(self.on_toggle)
            .size(SIZE)
            .text_size(crate::standard::text(scale::TEXT_SM))
            .style(move |theme, status| {
                let status = state::Pseudo::of_checkbox(status).status();
                let mut style = style(
                    theme,
                    pose(
                        shown.unwrap_or(crate::unfold::settled(status, live)),
                        filled,
                    ),
                );
                if round {
                    style.border.radius = (SIZE / 2.0).into();
                }
                style
            });
        let Some(mark) = self.mark else {
            return checkbox.into();
        };
        let (width, height) = mark.size();
        let ink = style(&Theme::Dark, pose(shown.unwrap_or_default(), true)).icon_color;
        // Over the box and not in it: iced puts only a letter of a font there, and a font need not
        // have a dash of this very size.
        let mark = container(space().width(width).height(height)).style(move |_| {
            container::Style::default()
                .background(ink)
                .border(iced::border::rounded(height / 2.0))
        });
        stack![
            checkbox,
            container(mark)
                .width(SIZE)
                .height(Length::Fill)
                .center_x(SIZE)
                .center_y(Length::Fill)
        ]
        .into()
    }
}

/// The iced state of a box in state `status`.
fn pose(status: state::Status, is_checked: bool) -> Status {
    match status {
        state::Status::Rest => Status::Active { is_checked },
        state::Status::Hover | state::Status::Pressed => Status::Hovered { is_checked },
        state::Status::Disabled => Status::Disabled { is_checked },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Theme as ThemeName;
    use crate::testing::{self as look, Choice};
    use crate::theme::accent::contrast;

    /// The outline of an empty checkbox at rest is at least 3 : 1 against its background and
    /// the panel, in every theme, one of extreme colours too.
    #[test]
    fn the_empty_box_edge_reads_3_to_1_in_every_theme() {
        let choices = vec![(ThemeName::Dark, [0, 0, 0]), (ThemeName::Light, [0, 0, 0])];
        for (theme_name, bg) in choices {
            look::update(|choice| {
                *choice = Choice {
                    theme: theme_name,
                    ..Choice::default()
                }
            });
            let edge = style(&Theme::Dark, Status::Active { is_checked: false })
                .border
                .color;
            let (fill, panel) = look::with(|look| (look.materials.raise, look.colors.panel));
            for (what, under) in [("field", fill), ("panel", panel)] {
                let ratio = contrast(edge, under);
                assert!(
                    ratio >= 3.0,
                    "{theme_name:?} {bg:?}: outline against background ({what}) {ratio:.2} : 1"
                );
            }
        }
        look::update(|choice| *choice = Choice::default());
    }
}
