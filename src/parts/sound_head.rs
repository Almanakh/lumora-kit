//! The head of a sound: what plays, as one pressable line at the top of a panel — the sound's tile
//! (its icon on its own colour), its name, and under the name the preset it plays. A press on the
//! line asks to replace the sound; ‹ › beside it step through the presets and a key opens the
//! sound's own window. They stand outside the line, so under the mouse they light alone and the
//! line does not. The right button opens the sound's menu.
//!
//! An application whose sounds have no icons says the name alone ([`named`]) and gives it the colour as a
//! thin strip before it ([`SoundHead::strip`]); [`strip`] is that strip alone.
//!
//! A sum of sounds (a bus, the master) has the same head without a press: the tile, the name and a
//! note under it, no preset, no hover. Like a `<button>` that is a whole card row, with icon buttons
//! after it.

use std::borrow::Cow;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{Tree, Widget};
use iced::widget::{Row, column, container};
use iced::{
    Alignment, Background, Border, Color, Element, Length, Rectangle, Renderer, Size, Theme, mouse,
};

use crate::form::Size as FormSize;
use crate::icon::{self as icons, Icon};
use crate::meaning::{self, Meaning, Role};
use crate::measure::FontKind;
use crate::parts::key::key;
use crate::parts::list_row;
use crate::parts::menu::{self, Entry, Later};
use crate::standard::scale::{SPACE_0_5, SPACE_1, SPACE_2, SPACE_4, SPACE_8};
use crate::state::Status;
use crate::{text, theme};

/// Side of the sound's tile.
pub const TILE: f32 = SPACE_8;

/// Side of the icon on the tile.
pub(crate) const TILE_ICON: f32 = SPACE_4;

/// Width of the strip of the sound's colour.
pub const STRIP: f32 = 3.0;

/// The strip beside a name that stands alone; beside two lines it is as high as they are.
const STRIP_HEIGHT: f32 = SPACE_4 + SPACE_0_5;

/// What stands before the name.
#[derive(Debug, Clone, Copy)]
enum Mark {
    None,
    Tile(Icon, Color),
    Strip(Color),
}

/// A sound's head; built by chaining and turned into an element with `into()`.
pub struct SoundHead<'a, M> {
    mark: Mark,
    name: Cow<'a, str>,
    note: Option<Cow<'a, str>>,
    on_press: Option<M>,
    steps: Option<(M, M)>,
    window: Option<M>,
    aside: Option<Element<'a, M>>,
    menu: Option<Later<'a, M>>,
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
        mark: Mark::Tile(icon, colour),
        ..named(name)
    }
}

/// The head of the sound `name` with nothing before the name: of a sum of sounds, which has no colour of
/// its own, or of a sound whose colour is a [`strip`](SoundHead::strip).
pub fn named<'a, M>(name: impl Into<Cow<'a, str>>) -> SoundHead<'a, M> {
    SoundHead {
        mark: Mark::None,
        name: name.into(),
        note: None,
        on_press: None,
        steps: None,
        window: None,
        aside: None,
        menu: None,
        quiet: false,
        status: None,
    }
}

impl<'a, M> SoundHead<'a, M> {
    /// The colour of the sound as a thin strip before the name, in place of the tile.
    #[must_use]
    pub fn strip(self, colour: Color) -> Self {
        Self {
            mark: Mark::Strip(colour),
            ..self
        }
    }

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

    /// What stands at the right end of the head whatever the sound plays: its keys (M and S).
    #[must_use]
    pub fn aside(self, aside: impl Into<Element<'a, M>>) -> Self {
        Self {
            aside: Some(aside.into()),
            ..self
        }
    }

    /// The menu of the right button on the line.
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

/// The strip: the colour alone, square, as the edge of a clip.
/// The strip of a sound's colour, for every place that names the sound: [`STRIP`] wide and `height` tall, on
/// whole pixels of the screen at any scale. Not pressed.
pub fn strip<'a, M: 'a>(colour: Color, height: f32) -> Element<'a, M> {
    Element::new(Strip { colour, height })
}

struct Strip {
    colour: Color,
    height: f32,
}

impl<M> Widget<M, Theme, Renderer> for Strip {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(STRIP), Length::Fixed(self.height))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, STRIP, self.height)
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        renderer.fill_quad(
            renderer::Quad {
                bounds: crate::standard::snap_rect(layout.bounds()),
                ..renderer::Quad::default()
            },
            self.colour,
        );
    }
}

impl<'a, M: Clone + 'a> From<SoundHead<'a, M>> for Element<'a, M> {
    fn from(head: SoundHead<'a, M>) -> Self {
        let name = head.name.into_owned();
        let mark = match head.mark {
            Mark::None => None,
            Mark::Tile(icon, colour) => Some(tile(icon, colour)),
            Mark::Strip(colour) if head.note.is_some() => Some(strip(colour, words_height())),
            Mark::Strip(colour) => Some(strip(colour, STRIP_HEIGHT)),
        };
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
            .push(mark)
            .push(
                container(words)
                    .width(Length::Fill)
                    .center_y(Length::Fixed(words_height())),
            )
            .spacing(SPACE_2)
            .align_y(Alignment::Center)
            // As high with a tile as without it.
            .height(TILE.max(words_height()));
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
        let line: Element<'a, M> = match head.menu {
            Some(make) => menu::context_later(line, make).into(),
            None => line,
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
        out.push(head.aside).into()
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

    /// The strip is the colour alone, whole, at the left edge of the head's inside; a head without a mark
    /// begins there with its name, and all three heads are as high.
    #[test]
    fn a_strip_stands_where_the_tile_did() {
        let colour = theme::accent();
        let [r, g, b, _] = colour.into_rgba8();
        let head = |mark: fn(SoundHead<'static, ()>, Color) -> SoundHead<'static, ()>| {
            mark(named("Bass"), colour)
        };
        let rgba = shot(head(|head, colour| head.strip(colour)).into());
        let of = |x: usize, y: usize| &rgba[(y * W as usize + x) * 4..][..3];
        let top = (SPACE_1 + (TILE.max(words_height()) - STRIP_HEIGHT) / 2.0).round() as usize;
        for y in top + 1..top + STRIP_HEIGHT as usize - 1 {
            for x in 0..3 {
                assert_eq!(of(SPACE_1 as usize + x, y), [r, g, b], "{x}, {y}");
            }
            assert_ne!(of(SPACE_1 as usize + 3, y), [r, g, b], "{y}");
        }
        let ink = |head: SoundHead<'static, ()>| {
            let rgba = shot(head.into());
            let bare = rgba[..3].to_vec();
            (0..W as usize)
                .find(|x| (0..48).any(|y| rgba[(y * W as usize + x) * 4..][..3] != bare[..]))
        };
        let first = ink(named("Bass")).expect("the name");
        assert!((4..=6).contains(&first), "{first}");
        let high = |head: SoundHead<'static, ()>| {
            let mut film = crate::testing::Film::new(Size::new(W, 100.0), 1.0);
            let id = iced::widget::Id::new("head");
            let view = container(Element::from(head)).id(id.clone());
            film.bounds_of(view.into(), &id).expect("the head").height
        };
        assert_eq!(high(bass()), high(named("Bass")));
        assert_eq!(
            high(bass()),
            high(named("Bass").strip(colour).note("Deep sub"))
        );
    }

    /// No preset — no ‹ ›: the keys come only with `steps`.
    #[test]
    fn the_steps_come_with_presets() {
        let plain = shot(bass().on_press(()).into());
        let stepped = shot(bass().on_press(()).steps((), ()).into());
        assert_ne!(plain, stepped);
    }

    /// The keys of the head stand at its right end, after ‹ ›, and keep it as high; the name gives them
    /// the room.
    #[test]
    fn the_keys_stand_at_the_right_end() {
        let id = iced::widget::Id::new("keys");
        let keys = || container(iced::widget::Space::new().width(48).height(22)).id(id.clone());
        let mut film = crate::testing::Film::new(Size::new(W, 100.0), 1.0);
        let mut place = |head: SoundHead<'static, ()>| {
            let whole = iced::widget::Id::new("head");
            let view = |head| Element::from(container(Element::from(head)).id(whole.clone()));
            let bare = film.bounds_of(view(bass()), &whole).expect("a head");
            let at = film
                .bounds_of(view(head.aside(keys())), &id)
                .expect("the keys");
            (at, bare)
        };
        let long = || named("Warm analogue bass with a very long name 2");
        for head in [bass(), long(), long().on_press(()).steps((), ())] {
            let (at, bare) = place(head);
            assert_eq!(at.width, 48.0, "whole");
            assert!((W - (at.x + at.width)).abs() <= 1.0, "{at:?}");
            assert!((at.center_y() - bare.center_y()).abs() <= 1.0, "{at:?}");
        }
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
