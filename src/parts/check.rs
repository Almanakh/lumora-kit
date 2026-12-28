//! The kit's checkbox: the iced `checkbox` with its own look. Shape, corners,
//! states and theme colours are set here, callers write no style. Box and text size
//! are here too: all checkboxes of the window share them.
//!
//! Look: a square rounded by `crate::standard::LIST_ROW.r()`, at rest a field
//! (`raise`) with a `hair_strong` outline; under the mouse a brighter outline
//! (`t3`); checked, a fill in the theme's selection colour (`sel`) and a tick in
//! the text colour `t1`.

use iced::widget::checkbox::{Status, Style};
use iced::widget::{Checkbox, text};
use iced::{Background, Border, Color, Element, Theme};

use crate::scheme as look;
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
            radius: crate::standard::LIST_ROW.live_r().into(),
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
fn ring() -> f32 {
    crate::standard::LIST_ROW.live_r()
}
/// Ring margin outside a checkbox with its label: the label fits its bounds tightly, and a ring
/// without a margin would sit on the letters.
const RING_OUTSET: iced::Padding = iced::Padding {
    top: 2.0,
    right: 5.0,
    bottom: 2.0,
    left: 3.0,
};

/// A checkbox with a label; see [`check`].
pub struct Check<'a, M> {
    on: bool,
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
        label: label.into_fragment(),
        on_toggle: Box::new(on_toggle),
        status: None,
        focused: false,
    }
}

impl<M> Check<'_, M> {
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
        let (on, shown) = (part.on, part.status);
        let disabled = shown == Some(state::Status::Disabled);
        let flip = (!disabled).then(|| (part.on_toggle)(!on));
        let meaning =
            crate::meaning::Meaning::new(crate::meaning::Role::CheckBox, part.label.to_string())
                .pressed(on)
                .disabled(disabled);
        let checkbox = Checkbox::new(on)
            .label(part.label)
            .on_toggle_maybe((!disabled).then_some(part.on_toggle))
            .size(SIZE)
            .text_size(crate::standard::text(crate::standard::scale::TEXT_SM))
            .style(move |theme, status| {
                let status = state::Pseudo::of_checkbox(status).status();
                style(
                    theme,
                    pose(
                        shown.unwrap_or(crate::unfold::settled(status, !disabled)),
                        on,
                    ),
                )
            });
        crate::meaning::meant(
            crate::focus::press_outset_with(checkbox, flip, ring(), RING_OUTSET, part.focused),
            meaning,
        )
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
