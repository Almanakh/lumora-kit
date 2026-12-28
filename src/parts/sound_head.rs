//! The head of a sound: what plays, as one pressable line at the top of a panel — the sound's tile
//! (its icon on its own colour), its name, and under the name the preset it plays. A press on the
//! line asks to replace the sound; ‹ › beside it step through the presets and a key opens the
//! sound's own window. They stand outside the line, so under the mouse they light alone and the
//! line does not. The right button opens the sound's menu.
//!
//! A sum of sounds (a bus, the master) has the same head without a press: the tile, the name and a
//! note under it, no preset, no hover. Like a `<button>` that is a whole card row, with icon buttons
//! after it.

use std::borrow::Cow;

use iced::widget::{Row, column, container};
use iced::{Alignment, Background, Border, Color, Element, Length};

use crate::form::Size as FormSize;
use crate::icon::{self as icons, Icon};
use crate::meaning::{self, Meaning, Role};
use crate::measure::FontKind;
use crate::parts::key::key;
use crate::parts::list_row;
use crate::parts::menu::{self, Entry};
use crate::standard::scale::{SPACE_0_5, SPACE_1, SPACE_2, SPACE_4, SPACE_8};
use crate::state::Status;
use crate::{text, theme};

/// Side of the sound's tile.
pub const TILE: f32 = SPACE_8;

/// Side of the icon on the tile.
pub(crate) const TILE_ICON: f32 = SPACE_4;

/// A sound's head; built by chaining and turned into an element with `into()`.
pub struct SoundHead<'a, M> {
    icon: Icon,
    colour: Color,
    name: Cow<'a, str>,
    note: Option<Cow<'a, str>>,
    on_press: Option<M>,
    steps: Option<(M, M)>,
    window: Option<M>,
    menu: Vec<Entry<M>>,
    quiet: bool,
    status: Option<Status>,
}

/// The head of the sound `name` with `icon` on its colour `colour`.
pub fn sound_head<'a, M>(
    icon: Icon,
    colour: Color,
    name: impl Into<Cow<'a, str>>,
) -> SoundHead<'a, M> {
    SoundHead {
        icon,
        colour,
        name: name.into(),
        note: None,
        on_press: None,
        steps: None,
        window: None,
        menu: Vec::new(),
        quiet: false,
        status: None,
    }
}

impl<'a, M> SoundHead<'a, M> {
    /// The line under the name: the preset it plays, or what a bus is ("Everything you hear").
    /// Without it the name stands alone in the middle (a sample, a sound without presets); the head
    /// is as high as with it, so what is under the head stays where it is.
    #[must_use]
    pub fn note(self, note: impl Into<Cow<'a, str>>) -> Self {
        Self {
            note: Some(note.into()),
            ..self
        }
    }

    /// What a press on the line does (replace the sound). Without it the head only shows.
    #[must_use]
    pub fn on_press(self, message: M) -> Self {
        Self {
            on_press: Some(message),
            ..self
        }
    }

    /// The previous and the next preset: the ‹ › keys.
    #[must_use]
    pub fn steps(self, previous: M, next: M) -> Self {
        Self {
            steps: Some((previous, next)),
            ..self
        }
    }

    /// A key that opens the sound's own window (a plugin's).
    #[must_use]
    pub fn window(self, message: M) -> Self {
        Self {
            window: Some(message),
            ..self
        }
    }

    /// The menu of the right button on the line.
    #[must_use]
    pub fn menu(self, entries: Vec<Entry<M>>) -> Self {
        Self {
            menu: entries,
            ..self
        }
    }

    /// The head of what does not work now, or of a panel that is not the active one: its name is in the
    /// ink `t2`, as the tabs of such a panel ([`Word::quiet`](crate::parts::word::Word::quiet)).
    #[must_use]
    pub fn quiet(self, quiet: bool) -> Self {
        Self { quiet, ..self }
    }

    /// The line drawn in `status` whatever the mouse does (reference sheets).
    #[must_use]
    pub fn status(self, status: Status) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }
}

/// The height of the name and the line under it, there or not.
fn words_height() -> f32 {
    use crate::standard::scale::{TEXT_BASE, TEXT_SM};
    let line = |size: f32| text::line_height(crate::standard::text(size));
    line(TEXT_BASE) + SPACE_0_5 + line(TEXT_SM)
}

/// The tile: the sound's paint, as it is, with the icon in an ink of the same tone that reads on
/// it. One paint, one sound: the same in every theme and material, whatever Glow is.
fn tile<'a, M: 'a>(icon: Icon, colour: Color) -> Element<'a, M> {
    let radius = crate::scheme::with(|look| look.shape.key);
    let ink = crate::ink::fit(colour, &[colour], crate::ink::TEXT_MIN);
    container(icons::view(icon, TILE_ICON, ink))
        .center(TILE)
        .style(move |_| container::Style {
            background: Some(Background::Color(colour)),
            border: Border {
                radius: radius.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

impl<'a, M: Clone + 'a> From<SoundHead<'a, M>> for Element<'a, M> {
    fn from(head: SoundHead<'a, M>) -> Self {
        let name = head.name.into_owned();
        let mut words = column![
            text::label(
                name.clone(),
                crate::standard::text(crate::standard::scale::TEXT_BASE)
            )
            .font(FontKind::Bold)
            .middle()
            .color(if head.quiet {
                theme::text_dim()
            } else {
                theme::text()
            })
        ]
        .spacing(SPACE_0_5);
        if let Some(note) = head.note {
            words = words.push(
                text::label(
                    note.into_owned(),
                    crate::standard::text(crate::standard::scale::TEXT_SM),
                )
                .middle()
                .color(theme::text_dim()),
            );
        }
        let content = Row::new()
            .push(tile(head.icon, head.colour))
            .push(
                container(words)
                    .width(Length::Fill)
                    .center_y(Length::Fixed(words_height())),
            )
            .spacing(SPACE_2)
            .align_y(Alignment::Center);
        let pressable = head.on_press.is_some();
        let line: Element<'a, M> = if pressable {
            let mut row = list_row::row_of(content)
                .padding(SPACE_1)
                .width(Length::Fill)
                .on_press_maybe(head.on_press);
            if let Some(status) = head.status {
                row = row.status(status);
            }
            meaning::meant(Element::from(row), Meaning::new(Role::Button, name))
        } else {
            // A bus: the same place, no plate and no press.
            container(content)
                .padding(SPACE_1)
                .width(Length::Fill)
                .into()
        };
        let line: Element<'a, M> = if head.menu.is_empty() {
            line
        } else {
            menu::context_entries(line, head.menu).into()
        };
        let mut out = Row::new()
            .push(line)
            .spacing(SPACE_0_5)
            .align_y(Alignment::Center)
            .width(Length::Fill);
        if let Some((previous, next)) = head.steps {
            out = out
                .push(
                    key(Icon::CHEVRON_LEFT)
                        .size(FormSize::Sm)
                        .name("previous")
                        .on_press(previous),
                )
                .push(
                    key(Icon::CHEVRON_RIGHT)
                        .size(FormSize::Sm)
                        .name("next")
                        .on_press(next),
                );
        }
        if let Some(message) = head.window {
            out = out.push(
                key(Icon::EXTERNAL)
                    .size(FormSize::Sm)
                    .name("window")
                    .on_press(message),
            );
        }
        out.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::Size;

    const W: f32 = 300.0;

    fn shot(view: Element<'static, ()>) -> Vec<u8> {
        crate::testing::pixels(view, Size::new(W, 48.0), 1.0)
    }

    fn bass() -> SoundHead<'static, ()> {
        sound_head(Icon::ADD, theme::accent(), "Bass")
    }

    /// The line takes the mouse; a bus's does not: a hovered sound has a plate, a bus never.
    #[test]
    fn a_bus_has_no_plate() {
        let rest = shot(bass().note("Deep sub").on_press(()).into());
        let hover = shot(
            bass()
                .note("Deep sub")
                .on_press(())
                .status(Status::Hover)
                .into(),
        );
        assert_ne!(rest, hover, "a sound's head lights under the mouse");
        let bus = shot(bass().note("Everything you hear").into());
        let bus_hover = shot(
            bass()
                .note("Everything you hear")
                .status(Status::Hover)
                .into(),
        );
        assert_eq!(bus, bus_hover, "a bus has no hover");
    }

    /// On a panel that is not the active one the name goes quiet, the tile does not.
    #[test]
    fn a_quiet_head_keeps_its_tile() {
        let (full, quiet) = (shot(bass().into()), shot(bass().quiet(true).into()));
        assert_ne!(full, quiet);
        let tile = |rgba: &[u8]| -> Vec<u8> {
            let at = |y: usize| y * W as usize * 4;
            (0..48)
                .flat_map(|y| rgba[at(y)..at(y) + 36 * 4].to_vec())
                .collect()
        };
        assert_eq!(tile(&full), tile(&quiet));
    }

    /// No preset — no ‹ ›: the keys come only with `steps`.
    #[test]
    fn the_steps_come_with_presets() {
        let plain = shot(bass().on_press(()).into());
        let stepped = shot(bass().on_press(()).steps((), ()).into());
        assert_ne!(plain, stepped);
    }

    /// The room kept for the words is the height of the words themselves.
    #[test]
    fn the_room_is_as_high_as_the_words() {
        use crate::standard::scale::{TEXT_BASE, TEXT_SM};
        let words = iced::widget::column![
            text::label("Bass", TEXT_BASE).font(FontKind::Bold).middle(),
            text::label("Deep sub", TEXT_SM).middle(),
        ]
        .spacing(SPACE_0_5);
        let under = container(iced::widget::Space::new().height(6))
            .width(Length::Fill)
            .style(|_| container::background(Color::WHITE));
        let rgba = shot(iced::widget::column![words, under].into());
        let right = |line: &[u8]| line[line.len() - 4..][..3].iter().all(|of| *of > 250);
        let high = rgba.chunks(4 * W as usize).position(right).unwrap();
        assert!((high as f32 - words_height()).abs() <= 1.0, "{high}");
    }

    /// The line under the name comes and goes, and what is under the head does not move.
    #[test]
    fn the_head_is_as_high_without_the_line() {
        let below = |head: SoundHead<'static, ()>| {
            let under = container(iced::widget::Space::new().height(6))
                .width(Length::Fill)
                .style(move |_| container::background(Color::WHITE));
            let rgba = shot(iced::widget::column![Element::from(head), under].into());
            // White at the very left is only the mark's: the head starts with its padding.
            rgba.chunks(4 * W as usize)
                .position(|line| line[..3].iter().all(|channel| *channel > 250))
                .expect("the mark under the head")
        };
        assert_eq!(below(bass()), below(bass().note("Deep sub")));
        assert_eq!(
            below(bass().on_press(())),
            below(bass().note("Deep sub").on_press(()))
        );
    }

    /// A long name is cut in the middle: its end stays.
    #[test]
    fn a_long_name_keeps_its_end() {
        let face = crate::measure::Face {
            size: crate::standard::scale::TEXT_BASE,
            kind: FontKind::Bold,
        };
        let cut = text::fitted_middle("Bass Groover Deluxe 2", 90.0, face);
        assert!(cut.contains('…') && cut.ends_with('2'), "{cut}");
    }
}
