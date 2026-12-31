//! Radio options (`<input type="radio">`): one is chosen of several, and all of them are seen at
//! once with their words. An option is the [`check`](crate::parts::check) box made round, with a dot
//! for the tick: the same size, gap and states.
//!
//! ```ignore
//! radio::group([
//!     radio("Whole page", scope == Scope::Page, Message::Scope(Scope::Page)),
//!     radio("Selection", scope == Scope::Selection, Message::Scope(Scope::Selection)),
//! ])
//! .name("What to print")
//! ```
//!
//! The group is one stop of Tab, and the arrows choose in it. For two or three short words in a row
//! of keys take [`segment`](crate::parts::segment), for a long list
//! [`select`](crate::parts::select).

use iced::Element;
use iced::widget::{Column, Row, text};

use crate::focus;
use crate::meaning::{Meaning, Role, meant};
use crate::parts::check::{Face, Mark, RING_OUTSET, ring};
use crate::standard::scale;
use crate::state::Status;

/// One option; see the [module](self). Becomes an element with `into()`, or goes into a [`group`].
#[must_use]
pub struct Radio<'a, M> {
    label: text::Fragment<'a>,
    chosen: bool,
    on_choose: M,
    status: Option<Status>,
    focused: bool,
}

/// The option `label`, the `chosen` one or not; a press says `on_choose`. The chosen one says
/// nothing: it cannot be put out by a press, only by the choice of another.
pub fn radio<'a, M>(
    label: impl text::IntoFragment<'a>,
    chosen: bool,
    on_choose: M,
) -> Radio<'a, M> {
    Radio {
        label: label.into_fragment(),
        chosen,
        on_choose,
        status: None,
        focused: false,
    }
}

impl<'a, M: Clone + 'a> Radio<'a, M> {
    /// Switched off (`disabled`): it is shown at half strength and cannot be chosen.
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(Status::Disabled)
        } else {
            self
        }
    }

    /// Show in state `status` without a mouse (catalogues, reference frames); pressed shows as
    /// hover.
    pub fn status(self, status: Status) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }

    /// Show with the keyboard focus without Tab (catalogues, reference frames).
    pub fn focused(self) -> Self {
        Self {
            focused: true,
            ..self
        }
    }

    /// What choosing it says; `None` — it is switched off.
    fn message(&self) -> Option<M> {
        (self.status != Some(Status::Disabled)).then(|| self.on_choose.clone())
    }

    /// The option with no place of its own in the Tab order.
    fn bare(self) -> Element<'a, M> {
        let message = self.message().filter(|_| !self.chosen);
        let meaning = Meaning::new(Role::Radio, self.label.to_string())
            .selected(self.chosen)
            .disabled(self.status == Some(Status::Disabled));
        let face = Face {
            ticked: false,
            filled: self.chosen,
            mark: self.chosen.then_some(Mark::Dot),
            round: true,
            label: self.label,
            on_toggle: message.map(|message| Box::new(move |_| message.clone()) as _),
            shown: self.status,
        };
        meant(face.view(), meaning)
    }
}

impl<'a, M: Clone + 'a> From<Radio<'a, M>> for Element<'a, M> {
    fn from(part: Radio<'a, M>) -> Self {
        let (message, focused) = (part.message(), part.focused);
        focus::press_outset_with(part.bare(), message, ring(), RING_OUTSET, focused)
    }
}

/// Options of which one is chosen; see [`group`].
#[must_use]
pub struct RadioGroup<'a, M> {
    options: Vec<Radio<'a, M>>,
    name: String,
    across: bool,
    disabled: bool,
}

/// `options` one under another as one group: one stop of Tab, the arrows choose the next one and
/// the one before.
#[doc(alias("radiogroup", "fieldset"))]
pub fn group<'a, M>(options: impl IntoIterator<Item = Radio<'a, M>>) -> RadioGroup<'a, M> {
    RadioGroup {
        options: options.into_iter().collect(),
        name: String::new(),
        across: false,
        disabled: false,
    }
}

impl<M> RadioGroup<'_, M> {
    /// What is chosen (`<legend>`), for a reader of the window; it is not drawn: a heading or the
    /// name of the row stands beside the group already.
    pub fn name(self, name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..self
        }
    }

    /// In a row, one beside another; those with no room go to the next line.
    pub fn across(self) -> Self {
        Self {
            across: true,
            ..self
        }
    }

    /// Switched off whole (`<fieldset disabled>`).
    pub fn disabled(self, disabled: bool) -> Self {
        Self { disabled, ..self }
    }
}

impl<'a, M: Clone + 'a> From<RadioGroup<'a, M>> for Element<'a, M> {
    fn from(part: RadioGroup<'a, M>) -> Self {
        let options: Vec<Radio<'a, M>> = part
            .options
            .into_iter()
            .map(|option| option.disabled(part.disabled))
            .collect();
        let keys = focus::Group {
            options: options.iter().map(Radio::message).collect(),
            at: options.iter().position(|option| option.chosen),
            ring: (ring(), RING_OUTSET),
            focused: options.iter().any(|option| option.focused),
        };
        let options = options.into_iter().map(Radio::bare);
        let content: Element<'a, M> = if part.across {
            Row::with_children(options)
                .spacing(scale::SPACE_4)
                .wrap()
                .vertical_spacing(scale::SPACE_2)
                .into()
        } else {
            Column::with_children(options)
                .spacing(scale::SPACE_2)
                .into()
        };
        meant(
            focus::roving(content, keys),
            Meaning::new(Role::RadioGroup, part.name).disabled(part.disabled),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::touch::{press, release, run};
    use iced::{Point, Size};

    const ROOM: Size = Size::new(200.0, 80.0);

    fn three(chosen: usize) -> Element<'static, usize> {
        group(
            (0..3).map(|at| radio(["One", "Two", "Three"][at], at == chosen, at).disabled(at == 2)),
        )
        .name("Count")
        .into()
    }

    /// The middle of the option number `at` of [`three`].
    fn middle(at: usize) -> Point {
        let parts = crate::testing::parts(three(0), ROOM);
        parts
            .iter()
            .filter(|part| part.meaning.role == Role::Radio)
            .nth(at)
            .expect("an option")
            .bounds
            .center()
    }

    /// A press chooses an option; the chosen one and one switched off say nothing.
    #[test]
    fn a_press_chooses_and_the_chosen_one_is_silent() {
        let says = |chosen, at| {
            run(
                three(chosen),
                ROOM,
                &[press(middle(at)), release(middle(at))],
            )
        };
        assert_eq!(says(0, 1), vec![1]);
        assert_eq!(says(1, 1), Vec::<usize>::new());
        assert_eq!(says(0, 2), Vec::<usize>::new());
    }

    /// The group and its options tell what they are and which one is chosen.
    #[test]
    fn the_group_tells_its_name_and_the_chosen_one() {
        let parts = crate::testing::parts(three(1), ROOM);
        assert_eq!(parts[0].meaning.role, Role::RadioGroup);
        assert_eq!(parts[0].meaning.name, "Count");
        let options: Vec<_> = parts[1..]
            .iter()
            .map(|part| (part.meaning.name.as_str(), part.meaning.state.selected))
            .collect();
        assert_eq!(
            options,
            [
                ("One", Some(false)),
                ("Two", Some(true)),
                ("Three", Some(false))
            ]
        );
    }

    /// The arrows choose while the group has the focus: past an option that is switched off, round
    /// the end. Without the focus they are the window's.
    #[test]
    fn the_arrows_choose_in_a_focused_group() {
        use crate::testing::touch::{key, run_taken};
        use iced::keyboard::key::Named;
        let view = |focused: bool| {
            let first = radio("One", true, 0_usize);
            let first = if focused { first.focused() } else { first };
            Element::from(group([
                first,
                radio("Two", false, 1).disabled(true),
                radio("Three", false, 2),
            ]))
        };
        let away = Point::new(190.0, 70.0);
        let steps = [key(away, Named::ArrowDown), key(away, Named::Enter)];
        assert_eq!(
            run_taken(view(true), ROOM, &steps),
            (vec![2], vec![true, false])
        );
        assert_eq!(
            run_taken(view(false), ROOM, &steps),
            (vec![], vec![false, false])
        );
    }
}
