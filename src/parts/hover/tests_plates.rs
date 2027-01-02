//! One rule for what lights under the mouse on a plate of the kit (a card, a tray, a menu): the
//! light either has the shape of that plate or stands off its edges on every side. A light that
//! touches the plate above and below and stops short of its sides leaves "ears" there.

use std::time::Duration;

use iced::widget::{Id, column, container, space};
use iced::{Element, Event, Length, Point, Rectangle, Size, mouse};

use crate::form::Size as FormSize;
use crate::icon::Icon;
use crate::parts::device::{self, Level};
use crate::parts::key::key;
use crate::parts::menu::{Entry, open_view};
use crate::parts::segment::{Choice, segment};
use crate::parts::{card, chevron, field, lamp, list_row, more, palette, tab, tool_group, tray};
use crate::testing::Film;
use crate::{motion, theme};

/// The room around the plate in the frame.
const ROOM: f32 = 12.0;
const WINDOW: Size = Size::new(320.0, 220.0);

type View = Box<dyn Fn() -> Element<'static, ()>>;

/// A plate with things to press on it, and the room it is given in the frame.
fn plates() -> Vec<(&'static str, View)> {
    fn of(
        name: &'static str,
        view: impl Fn() -> Element<'static, ()> + 'static,
    ) -> (&'static str, View) {
        (name, Box::new(view))
    }
    let keys = || -> Vec<Element<'static, ()>> {
        [Icon::STAR, Icon::CLOSE]
            .map(|icon| key(icon).size(FormSize::Sm).on_press(()).into())
            .into()
    };
    let rows = || {
        column![
            list_row::list_row("First").on_press(()),
            list_row::list_row("Second").checked(true).on_press(()),
            more::line("3 more", chevron::Way::Down, ()),
        ]
    };
    vec![
        of("device, shut", || device_at(Level::Shut)),
        of("device, main", || device_at(Level::Main)),
        of("device, all", || device_at(Level::All)),
        of("menu", || {
            open_view(
                vec![
                    Entry::item("Cut", "Ctrl+X", ()),
                    Entry::item("Copy", "Ctrl+C", ()),
                ],
                180.0,
                None,
            )
        }),
        of("segment", || {
            segment(
                [
                    Choice::new("First", true, Some(())),
                    Choice::new("Second", false, Some(())),
                ],
                12.0,
            )
        }),
        of("keys in a tray", move || tray::keys(keys())),
        of("tool group", move || {
            tool_group::group(None, keys()).expect("a group with keys")
        }),
        of("tool group in a low strip", move || {
            container(tool_group::group(None, keys()).expect("a group with keys"))
                .height(24)
                .into()
        }),
        of("tabs in a tray", || {
            tray::keys([
                tab::text("First", true).on_press(()).into(),
                tab::text("Second", false).on_press(()).into(),
            ])
        }),
        of("field with a key", || {
            field::field("Search", "Second")
                .on_input(|_| ())
                .clear(())
                .into()
        }),
        of("rows on a card", move || {
            card::card(rows())
                .padding(crate::standard::scale::SPACE_1)
                .width(Length::Fill)
                .into()
        }),
        of("found rows on a card", || {
            card::card(palette::list([
                palette::group_head("Group", 3, ()),
                palette::row("First", palette::Tail::Note("Note"), None, false, ()),
            ]))
            .padding(crate::standard::scale::SPACE_1)
            .into()
        }),
    ]
}

fn device_at(level: Level) -> Element<'static, ()> {
    device::device("Reverb", level)
        .icon(Icon::STAR)
        .lamp(lamp::lamp(true, theme::accent()).on_press(()))
        .main(space().height(40))
        .all(space().height(70))
        .more("5 more", "Less")
        .on_level(|_| ())
        .on_remove(())
        .window(())
        .into()
}

/// The frame of `view` with the mouse at `at`, the fades over.
fn still(view: &View, at: Option<Point>, scale: f32) -> Vec<u8> {
    let mut film = Film::new(WINDOW, scale);
    let cursor = at.map_or(mouse::Cursor::Unavailable, mouse::Cursor::Available);
    let arrives: Vec<Event> = at
        .map(|position| Event::Mouse(mouse::Event::CursorMoved { position }))
        .into_iter()
        .collect();
    for events in [&[], &arrives[..]] {
        let _ = film.frame(placed(view), events, cursor, false);
        motion::advance(Duration::from_secs(1));
    }
    film.frame(placed(view), &[], cursor, true).1
}

fn placed(view: &View) -> Element<'static, ()> {
    container(container(view()).id(Id::new("plate")))
        .padding(ROOM)
        .into()
}

/// The place the light takes, `[left, top, right, bottom]` in pixels: every one that is another than
/// at rest.
fn lit(rest: &[u8], hover: &[u8], width: usize) -> Option<[usize; 4]> {
    let mut place: Option<[usize; 4]> = None;
    let pairs = rest.as_chunks::<4>().0.iter().zip(hover.as_chunks::<4>().0);
    for (at, _) in pairs.enumerate().filter(|(_, (a, b))| a != b) {
        let (x, y) = (at % width, at / width);
        let [left, top, right, bottom] = place.unwrap_or([x, y, x, y]);
        place = Some([left.min(x), top.min(y), right.max(x), bottom.max(y)]);
    }
    place
}

/// The mouse goes over the whole of every plate: whatever lights there keeps the rule.
#[test]
fn a_light_has_the_shape_of_its_plate_or_stands_off_it() {
    motion::freeze_now();
    let mut wrong = std::collections::BTreeSet::new();
    for ((theme, choice), scale) in crate::testing::themes().into_iter().zip([1.25, 1.0]) {
        crate::testing::update(|chosen| *chosen = crate::testing::Choice { scale, ..choice });
        for (name, view) in plates() {
            let plate = Film::new(WINDOW, scale)
                .bounds_of(placed(&view), &Id::new("plate"))
                .expect("the plate");
            let rest = still(&view, None, scale);
            let mut seen = 0;
            for at in places(plate) {
                let hover = still(&view, Some(at), scale);
                let width = (WINDOW.width * scale) as usize;
                let Some(light) = lit(&rest, &hover, width) else {
                    continue;
                };
                seen += 1;
                let gaps = gaps(plate, light, scale);
                let [left, top, right, bottom] = gaps.map(|gap| gap < 1.0);
                if left != right || ((top || bottom) && !left) {
                    wrong.insert(format!("{theme}, {scale}, {name}: {gaps:?}"));
                }
            }
            assert!(seen > 0, "{name}: nothing lights");
        }
    }
    motion::freeze(None);
    assert!(wrong.is_empty(), "left, top, right, bottom: {wrong:#?}");
}

/// Where the mouse stops on `plate`: close enough to be on every part of it once.
fn places(plate: Rectangle) -> Vec<Point> {
    let along = |from: f32, size: f32, step: f32| {
        let count = (size / step).ceil().max(1.0);
        (0..count as usize).map(move |at| from + size * (at as f32 + 0.5) / count)
    };
    along(plate.y, plate.height, 12.0)
        .flat_map(|y| along(plate.x, plate.width, 24.0).map(move |x| Point::new(x, y)))
        .collect()
}

/// How far the light `[left, top, right, bottom]` stands from the edges of `plate`, in pixels.
fn gaps(plate: Rectangle, [left, top, right, bottom]: [usize; 4], scale: f32) -> [f32; 4] {
    [
        left as f32 - plate.x * scale,
        top as f32 - plate.y * scale,
        (plate.x + plate.width) * scale - right as f32 - 1.0,
        (plate.y + plate.height) * scale - bottom as f32 - 1.0,
    ]
}

/// The head of a card lights as the card itself, its corners too, at rest and in every frame of its
/// way open and shut: no pixel of the head keeps the colour of the card, and the corners of the card
/// stay round.
#[test]
fn a_lit_head_is_the_head_of_the_card() {
    for (theme, choice) in crate::testing::themes() {
        crate::testing::update(|chosen| *chosen = choice);
        for level in [Level::Shut, Level::Main, Level::All] {
            motion::freeze_now();
            let now = std::cell::Cell::new(level);
            let view = || device_at(now.get());
            // Between the name and the keys there is nothing but the card.
            let bare = Point::new(150.0, device::HEAD / 2.0);
            let mut film = Film::new(WINDOW, 1.0);
            let pixel = |frame: &[u8], x: usize, y: usize| {
                let at = (y * WINDOW.width as usize + x) * 4;
                [frame[at], frame[at + 1], frame[at + 2]]
            };
            let of_bare = |frame: &[u8]| pixel(frame, bare.x as usize, bare.y as usize);
            let rest = film.frame(view(), &[], mouse::Cursor::Unavailable, true).1;
            let card = of_bare(&rest);
            let foot = device::HEAD as usize - 1;
            let ground = pixel(&rest, 0, 0);
            let cursor = mouse::Cursor::Available(bare);
            let arrives = [Event::Mouse(mouse::Event::CursorMoved { position: bare })];
            let _ = film.frame(view(), &arrives, cursor, false);
            motion::advance(Duration::from_secs(1));
            let whole = |frame: &[u8], when: &str| {
                assert_ne!(
                    of_bare(frame),
                    card,
                    "{theme}, {level:?}, {when}: it lights"
                );
                let ears = (0..device::HEAD as usize)
                    .flat_map(|y| (0..WINDOW.width as usize).map(move |x| (x, y)))
                    // A card of a light in it has more than one colour, and a lit place may have that of
                    // another one at rest: what did not change is what counts.
                    .filter(|(x, y)| [frame, &rest].iter().all(|of| pixel(of, *x, *y) == card))
                    .count();
                // A pixel on the round of a corner is mixed, and the mix may be that colour too.
                assert!(
                    ears <= 2,
                    "{theme}, {level:?}, {when}: the head keeps the card's colour in {ears} places"
                );
                let round = pixel(frame, 0, 0) == ground
                    && (now.get() != Level::Shut
                        || when != "at rest"
                        || pixel(frame, 0, foot) == ground);
                assert!(round, "{theme}, {level:?}, {when}: lit past the corners");
            };
            whole(&film.frame(view(), &[], cursor, true).1, "at rest");
            let _ = film.click(view(), bare);
            now.set(level.pressed());
            let mut frames = 0;
            loop {
                let (_, frame) = film.frame(view(), &[], cursor, true);
                whole(&frame, &format!("frame {frames}"));
                frames += 1;
                motion::advance(Duration::from_millis(16));
                if !film.wants_frame {
                    break;
                }
            }
            assert!(frames > 6, "it moves: {frames}");
            motion::freeze(None);
        }
    }
}
