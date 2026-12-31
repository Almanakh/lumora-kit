//! A device: one link of a chain of processors (an effect, an instrument) as a card with a head and
//! a body that opens to one of three levels — [`Level::Shut`] (the head only), [`Level::Main`] (the
//! main controls and a quiet "N more" line) and [`Level::All`] (everything, and "Less").
//!
//! The head is one line [`HEAD`] high: a lamp that switches the device, its icon, its name, room at
//! the right for what the program shows there (a reduction bar, a note), a key of its own window,
//! and the arrow at the end that points where the body will go. A press anywhere else on the head
//! folds the body or opens it to the main controls; under the mouse a remove key comes in a cell
//! kept for it, so nothing moves. The right button opens the device's menu.
//!
//! - **The level is the application's.** The device shows `level` and asks to change it
//!   ([`Device::on_level`]); the body moves open and shut as a [`fold`](super::fold) does.
//! - **More under the same.** What `Main` shows may stay in its place at `All` while the rest comes
//!   under it ([`Device::rest`]), or another body takes its place ([`Device::all`]).
//! - **Off is dim, not gone.** An [`away`](Device::away) device keeps its level; its icon and name
//!   go faint. Its knobs dim themselves (`Dial::away`), and still turn.
//! - **Order by the head.** In a `reorder` list with `.head(HEAD)` a device is dragged by its head.
//!
//! Like `<details>` with a third state, in a card.

mod reveal;

use std::borrow::Cow;

use iced::widget::{Column, Row, column, container, space};
use iced::{Alignment, Color, Element, Length, Padding};

use crate::form::Size as FormSize;
use crate::icon::{self as icons, Icon};
use crate::meaning::{self, Meaning, Role};
use crate::parts::chevron::{self, Way};
use crate::parts::fold::{added, drawer};
use crate::parts::key::key;
use crate::parts::lamp::{self, Lamp};
use crate::parts::list_row;
use crate::parts::menu::{self, Entry, Later};
use crate::parts::{card, more};
use crate::standard::scale::{SPACE_1, SPACE_2, SPACE_4, SPACE_7};
use crate::state::{self, Status};
use crate::style::{Case, Part, State};
use crate::unfold::Growth;
use crate::{ink, scheme as look, text, theme};

/// Height of a device head.
pub const HEAD: f32 = SPACE_7;

/// Side of the device's icon in its head.
pub const ICON: f32 = SPACE_4;

/// What the card keeps at its sides around the body. The body has a [`SPACE_1`] of its own inside,
/// so the controls stand 12 from the card's edge, as the icon, the name and the arrow of the head do,
/// and the plate of the "more" line goes over the controls by that step. The head goes from edge to
/// edge: under the mouse the card itself lights there, not a plate on it.
const CARD_PAD: f32 = SPACE_2;

/// How far from the edges of the card its content stands: where the lamp of a head begins and its
/// arrow ends.
pub const INSET: f32 = CARD_PAD + SPACE_1;

/// How far a device is open.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum Level {
    /// The head only.
    Shut,
    /// The head, the main controls under it and the "N more" line.
    #[default]
    Main,
    /// Everything the device shows, and the "Less" line.
    All,
}

impl Level {
    /// The level a press on the head asks for: a shut device opens to its main controls, an open
    /// one shuts.
    #[must_use]
    pub fn pressed(self) -> Self {
        match self {
            Self::Shut => Self::Main,
            Self::Main | Self::All => Self::Shut,
        }
    }

    /// The level the "N more" / "Less" line asks for.
    #[must_use]
    pub fn more(self) -> Self {
        match self {
            Self::All => Self::Main,
            Self::Shut | Self::Main => Self::All,
        }
    }
}

/// A device panel; built by chaining and turned into an element with `into()`.
pub struct Device<'a, M> {
    name: Cow<'a, str>,
    level: Level,
    icon: Option<Icon>,
    lamp: Option<Lamp<'a, M>>,
    trouble: Option<(Icon, String)>,
    aside: Option<Element<'a, M>>,
    window: Option<M>,
    main: Option<Element<'a, M>>,
    all: Option<Element<'a, M>>,
    rest: Option<Element<'a, M>>,
    more: Option<(String, String)>,
    under: Option<Element<'a, M>>,
    on_level: Option<Box<dyn Fn(Level) -> M + 'a>>,
    on_remove: Option<M>,
    menu: Option<Later<'a, M>>,
    away: bool,
    status: Option<Status>,
}

/// A device named `name`, open to `level`.
pub fn device<'a, M>(name: impl Into<Cow<'a, str>>, level: Level) -> Device<'a, M> {
    Device {
        name: name.into(),
        level,
        icon: None,
        lamp: None,
        trouble: None,
        aside: None,
        window: None,
        main: None,
        all: None,
        rest: None,
        more: None,
        under: None,
        on_level: None,
        on_remove: None,
        menu: None,
        away: false,
        status: None,
    }
}

impl<'a, M> Device<'a, M> {
    /// Its icon, before the name.
    #[must_use]
    pub fn icon(self, icon: Icon) -> Self {
        Self {
            icon: Some(icon),
            ..self
        }
    }

    /// The lamp at the start of the head that switches the device.
    #[must_use]
    pub fn lamp(self, lamp: Lamp<'a, M>) -> Self {
        Self {
            lamp: Some(lamp),
            ..self
        }
    }

    /// The device is silent by a fault, not by choice: `sign` in the colour of danger stands in
    /// the place of the lamp, so it does not look switched off, and the name stays as it is
    /// ([`Device::away`] does not dim it). The sign switches nothing: it is a part of the head, and
    /// a press on it opens the device, where the way out is. `words` say the fault to a program that
    /// reads the window.
    #[must_use]
    pub fn trouble(self, sign: Icon, words: impl Into<String>) -> Self {
        Self {
            trouble: Some((sign, words.into())),
            ..self
        }
    }

    /// What stands at the right of the name: a reduction bar (`meter::reduction`), a short note,
    /// a sign of trouble. It is seen at every level.
    #[must_use]
    pub fn aside(self, aside: impl Into<Element<'a, M>>) -> Self {
        Self {
            aside: Some(aside.into()),
            ..self
        }
    }

    /// A key that opens the device's own window (a plugin's), before the arrow.
    #[must_use]
    pub fn window(self, message: M) -> Self {
        Self {
            window: Some(message),
            ..self
        }
    }

    /// The main controls, shown at [`Level::Main`] (a `knob_row`).
    #[must_use]
    pub fn main(self, body: impl Into<Element<'a, M>>) -> Self {
        Self {
            main: Some(body.into()),
            ..self
        }
    }

    /// Everything, shown at [`Level::All`] (a screen and a `knob_grid`).
    #[must_use]
    pub fn all(self, body: impl Into<Element<'a, M>>) -> Self {
        Self {
            all: Some(body.into()),
            ..self
        }
    }

    /// What [`Level::All`] adds under the main controls, which stay as they are: the new rows come
    /// under them and the "more" line goes down with the lower edge. For a device whose everything
    /// begins with the same row; one that is laid out anew gives [`Device::all`] instead.
    #[must_use]
    pub fn rest(self, more: impl Into<Element<'a, M>>) -> Self {
        Self {
            rest: Some(more.into()),
            ..self
        }
    }

    /// The words of the line under the main controls (`"5 more"`) and under all of them
    /// (`"Less"`). Without them, or without [`Device::all`] or [`Device::rest`], there is no such
    /// line.
    #[must_use]
    pub fn more(self, more: impl Into<String>, less: impl Into<String>) -> Self {
        Self {
            more: Some((more.into(), less.into())),
            ..self
        }
    }

    /// What stays under the "more" line at both open levels (a switch, a key): new rows grow above
    /// it, at the line that was pressed. Without the line it is right under the controls.
    #[must_use]
    pub fn under(self, foot: impl Into<Element<'a, M>>) -> Self {
        Self {
            under: Some(foot.into()),
            ..self
        }
    }

    /// What a press on the head or on the "more" line asks for. Without it the level only shows.
    #[must_use]
    pub fn on_level(self, on_level: impl Fn(Level) -> M + 'a) -> Self {
        Self {
            on_level: Some(Box::new(on_level)),
            ..self
        }
    }

    /// The remove key that comes under the mouse.
    #[must_use]
    pub fn on_remove(self, message: M) -> Self {
        Self {
            on_remove: Some(message),
            ..self
        }
    }

    /// The menu of the right button on the head.
    #[must_use]
    pub fn menu(self, entries: Vec<Entry<M>>) -> Self
    where
        M: 'a,
    {
        if entries.is_empty() {
            return Self { menu: None, ..self };
        }
        self.menu_later(move || entries)
    }

    /// [`Self::menu`] whose entries `make` gives when it opens: a long one costs nothing while it
    /// is closed.
    #[must_use]
    pub fn menu_later(self, make: impl FnOnce() -> Vec<Entry<M>> + 'a) -> Self {
        Self {
            menu: Some(Box::new(make)),
            ..self
        }
    }

    /// Off: the icon and the name go faint; the level stays.
    #[must_use]
    pub fn away(self, away: bool) -> Self {
        Self { away, ..self }
    }

    /// The head drawn in `status` whatever the mouse does (reference sheets): hover shows the
    /// plate and the remove key.
    #[must_use]
    pub fn status(self, status: Status) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }
}

impl<M> Device<'_, M> {
    /// The level shown: [`Level::All`] without anything more to show is [`Level::Main`], and an
    /// open device with no body at all is shut.
    fn shown(&self) -> Level {
        match self.level {
            Level::All if !self.has_more() => self.shown_main(),
            Level::Main => self.shown_main(),
            level => level,
        }
    }

    fn shown_main(&self) -> Level {
        if self.opens() {
            Level::Main
        } else {
            Level::Shut
        }
    }

    fn opens(&self) -> bool {
        self.main.is_some() || self.has_more() || self.under.is_some()
    }

    fn has_more(&self) -> bool {
        self.all.is_some() || self.rest.is_some()
    }
}

/// `want` fitted to the card and to the head's step under the mouse: it reads on both and does not
/// jump there.
fn on_head(want: Color, floor: f32) -> Color {
    look::with(|look| {
        let card = look.colors.card;
        let step = Case::from(Part::ListRow).flat(look, State::Hover);
        ink::fit(want, &[card, state::over(step, card)], floor)
    })
}

impl<'a, M: Clone + 'a> From<Device<'a, M>> for Element<'a, M> {
    fn from(device: Device<'a, M>) -> Self {
        let level = device.shown();
        let opens = device.opens();
        let has_more = device.has_more();
        let open = level != Level::Shut;
        let (name_ink, icon_ink) = if device.away && device.trouble.is_none() {
            (theme::text_faint(), theme::text_faint())
        } else {
            (theme::text(), theme::text_dim())
        };
        let key_side = FormSize::Sm.key_side();

        let mut line = Row::new()
            .spacing(SPACE_1)
            .align_y(Alignment::Center)
            .height(HEAD);
        if let Some((sign, words)) = device.trouble {
            line = line.push(meaning::meant(
                container(icons::view(
                    sign,
                    ICON,
                    on_head(theme::danger(), ink::GRAPHIC_MIN),
                ))
                .center(lamp::HIT),
                Meaning::new(Role::Status, words),
            ));
        } else if let Some(lamp) = device.lamp {
            line = line.push(lamp);
        }
        if let Some(icon) = device.icon {
            line = line.push(icons::view(icon, ICON, icon_ink));
        }
        line = line.push(
            container(
                text::label(
                    device.name.clone().into_owned(),
                    crate::standard::text(crate::standard::scale::TEXT_SM),
                )
                .middle()
                .color(name_ink),
            )
            .width(Length::Fill),
        );
        if let Some(aside) = device.aside {
            line = line.push(aside);
        }
        // The remove key's cell, empty until the mouse comes.
        let mut right = 0.0;
        if device.on_remove.is_some() {
            line = line.push(space().width(key_side));
        }
        if let Some(message) = device.window {
            line = line.push(
                key(Icon::EXTERNAL)
                    .size(FormSize::Sm)
                    .name("window")
                    .on_press(message),
            );
            right += key_side + SPACE_1;
        }
        if opens {
            line = line.push(chevron::turning(
                open,
                chevron::BOX,
                on_head(theme::text_faint(), ink::TEXT_MIN),
                on_head(theme::text_dim(), ink::TEXT_MIN),
            ));
            right += chevron::BOX + SPACE_1;
        }
        // The whole head is one place for the mouse, the room at its sides too.
        let line = container(line).padding([0.0, INSET]);
        let hovered = device.status.map(|status| status == Status::Hover);
        let content: Element<'a, M> = match device.on_remove {
            Some(message) => reveal::reveal(
                line,
                key(Icon::CLOSE)
                    .size(FormSize::Sm)
                    .name("remove")
                    .on_press(message),
                INSET + right,
                hovered,
            )
            .into(),
            None => line.into(),
        };
        let press = match &device.on_level {
            Some(on_level) if opens => Some(on_level(level.pressed())),
            _ => None,
        };
        let pressable = press.is_some();
        let mut head = list_row::row_of(content)
            .width(Length::Fill)
            .height(HEAD)
            .crown(super::surface::screen_radius())
            .on_press_maybe(press);
        // A head with nothing to do has no hover to show, on a sheet either.
        if let Some(status) = device.status
            && pressable
        {
            head = head.status(status);
        }
        let head = meaning::meant(
            Element::from(head),
            Meaning::new(Role::Button, device.name.into_owned()).expanded(open),
        );
        let head: Element<'a, M> = match device.menu {
            Some(make) => menu::context_later(head, make).into(),
            None => head,
        };
        let head = crate::outset::sideways(head, CARD_PAD);

        let line_of = |words: String, way: Way, to: Level| -> Option<Element<'a, M>> {
            let on_level = device.on_level.as_ref()?;
            // The words at the edge of the body, where its controls start; the plate goes over them
            // and stands off the edges of the card on every side.
            Some(more::hanging(words, way, on_level(to), SPACE_1))
        };
        let (more_words, less_words) = match device.more {
            Some((more, less)) if has_more => (Some(more), Some(less)),
            _ => (None, None),
        };
        if !opens {
            return card::card(column![head])
                .padding([0.0, CARD_PAD])
                .width(Length::Fill)
                .into();
        }
        // Both bodies are here at every level: one leaves while the other comes. What is under the
        // line belongs to both, so it stands at the foot of the card.
        let footed = device.under.is_some();
        let padded = |inside: Element<'a, M>, bottom: f32| -> Element<'a, M> {
            container(inside)
                .padding(Padding {
                    top: 0.0,
                    bottom,
                    left: SPACE_1,
                    right: SPACE_1,
                })
                .into()
        };
        let body = |controls: Option<Element<'a, M>>, line: Option<Element<'a, M>>| {
            let bottom = match (footed, controls.is_some() || line.is_some()) {
                (false, _) => SPACE_2,
                (true, true) => SPACE_1,
                (true, false) => 0.0,
            };
            padded(
                Column::new()
                    .push(controls)
                    .push(line)
                    .spacing(SPACE_1)
                    .into(),
                bottom,
            )
        };
        if let Some(rest) = device.rest {
            debug_assert!(device.all.is_none(), "`rest` or `all`, not both");
            // The main controls stay in their place: only what is under them opens and shuts.
            let whole = level == Level::All;
            let line = if whole {
                less_words.and_then(|words| line_of(words, Way::Up, Level::Main))
            } else {
                more_words.and_then(|words| line_of(words, Way::Down, Level::All))
            };
            let rest = container(rest)
                .padding(Padding::ZERO.bottom(if line.is_some() { SPACE_1 } else { 0.0 }))
                .into();
            let controls = Column::new()
                .push(device.main)
                .push(added(rest, line, whole).holds(!open));
            let bottom = if footed { SPACE_1 } else { SPACE_2 };
            let inside = drawer(
                head,
                [padded(controls.into(), bottom)],
                usize::from(open),
                Growth::Device,
            )
            .foot(device.under.map(|under| padded(under, SPACE_2)));
            return card::card(inside)
                .padding([0.0, CARD_PAD])
                .width(Length::Fill)
                .into();
        }
        let main = body(
            device.main,
            more_words.and_then(|words| line_of(words, Way::Down, Level::All)),
        );
        let all = device.all.map(|all| {
            body(
                Some(all),
                less_words.and_then(|words| line_of(words, Way::Up, Level::Main)),
            )
        });
        let shown = match level {
            Level::Shut => 0,
            Level::Main => 1,
            Level::All => 2,
        };
        let inside = drawer(
            head,
            std::iter::once(main).chain(all),
            shown,
            Growth::Device,
        )
        .foot(device.under.map(|under| padded(under, SPACE_2)));
        card::card(inside)
            .padding([0.0, CARD_PAD])
            .width(Length::Fill)
            .into()
    }
}

#[cfg(test)]
mod tests;
