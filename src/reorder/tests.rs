use super::*;
use crate::testing::touch::{moved, press, release, run};
use iced::widget::{container, text};

#[derive(Debug, Clone, PartialEq)]
enum Heard {
    Move(usize, usize),
    Drop(usize),
}

const ROOM: Size = Size::new(300.0, 300.0);

/// A row of 24, a panel of a 24 head and an 80 body, and a row of 24: at y 0, 24 and 128.
fn rows() -> Vec<Element<'static, Heard>> {
    let row = |words: &'static str, height: f32| {
        container(text(words))
            .width(Length::Fill)
            .height(height)
            .into()
    };
    vec![row("Delay", 24.0), row("Reverb", 104.0), row("Comp", 24.0)]
}

fn panels(outside: bool) -> Element<'static, Heard> {
    reorder(rows(), Heard::Move)
        .head(24.0)
        .outside(outside, Heard::Drop)
        .into()
}

/// A drag from `from` to `to` in steps, as a hand does it.
fn drag(from: Point, to: Point) -> Vec<(Event, Point)> {
    let mut steps = vec![press(from)];
    steps.extend((1..=6).map(|k| {
        let t = k as f32 / 6.0;
        moved(Point::new(
            from.x + (to.x - from.x) * t,
            from.y + (to.y - from.y) * t,
        ))
    }));
    steps.push(release(to));
    steps
}

/// A tall row is taken by its head; a press in its body is the body's (a knob there turns).
#[test]
fn a_panel_is_taken_by_its_head_not_its_body() {
    assert_eq!(
        run(
            panels(false),
            ROOM,
            &drag(Point::new(100.0, 36.0), Point::new(100.0, 2.0))
        ),
        [Heard::Move(1, 0)]
    );
    assert!(
        run(
            panels(false),
            ROOM,
            &drag(Point::new(100.0, 90.0), Point::new(100.0, 2.0))
        )
        .is_empty()
    );
}

/// While a panel is lifted only its head is seen, so the row under it moves up: a drop just
/// under the head lands past that row.
#[test]
fn a_lifted_panel_shows_only_its_head() {
    // Comp now lies at 48..72 (its middle at 60); with the body seen it would be at 128..152.
    assert_eq!(
        run(
            panels(false),
            ROOM,
            &drag(Point::new(100.0, 36.0), Point::new(100.0, 66.0))
        ),
        [Heard::Move(1, 2)]
    );
}

/// Something from elsewhere dropped between rows: the place before the row under the line.
#[test]
fn something_dragged_in_drops_between_the_rows() {
    let drop_at = |y: f32| {
        run(
            panels(true),
            ROOM,
            &[moved(Point::new(100.0, y)), release(Point::new(100.0, y))],
        )
    };
    assert_eq!(drop_at(5.0), [Heard::Drop(0)]);
    assert_eq!(drop_at(130.0), [Heard::Drop(2)]);
    assert_eq!(drop_at(150.0), [Heard::Drop(3)]);
    // Nothing dragged in: a release is only a release.
    assert!(run(panels(false), ROOM, &[release(Point::new(100.0, 130.0))]).is_empty());
}

/// Insertion place before row `gap` maps to the index after the move; next to the row it stays put.
#[test]
fn a_gap_next_to_the_row_moves_nothing() {
    assert_eq!(landing(1, 1), None);
    assert_eq!(landing(1, 2), None);
    assert_eq!(landing(1, 0), Some(0));
    assert_eq!(landing(1, 3), Some(2));
    assert_eq!(landing(0, 3), Some(2));
    assert_eq!(landing(2, 0), Some(0));
}

/// Rows with keys, each a bar of its own colour 20 high, 4 apart.
mod keyed {
    use std::time::Duration;

    use iced::mouse::Cursor;
    use iced::widget::{column, space};

    use super::*;
    use crate::testing::Film;

    const FRAME: Duration = Duration::from_micros(16_667);
    const HAND: Point = Point::new(50.0, 190.0);
    const LIST: Size = Size::new(100.0, 200.0);
    const STEP: f32 = 24.0;

    /// The colour of the bar `key`: its green is the key.
    fn bar(key: u8) -> Element<'static, Heard> {
        let ink = Color {
            r: 200.0 / 255.0,
            g: f32::from(20 * key) / 255.0,
            b: 0.0,
            a: 1.0,
        };
        container(space().width(Length::Fill).height(20.0))
            .style(move |_| container::background(ink))
            .into()
    }

    fn list(keys: &[u8], which: u8, dragged: bool) -> Element<'static, Heard> {
        let list = if dragged {
            reorder(keys.iter().map(|key| bar(*key)).collect(), Heard::Move)
                .keyed(keys, Growth::Rows)
        } else {
            crate::unfold::rows(keys.iter().map(|key| (*key, bar(*key))), Growth::Rows)
        };
        // The mark stands under the list.
        column![Element::from(list.spacing(4.0).list(which)), bar(0)].into()
    }

    /// The tops of the bars seen in full in a frame, and of the mark under the list (key 0).
    fn tops(film: &mut Film, keys: &[u8], which: u8) -> Vec<(u8, usize)> {
        let (_, frame) = film.frame(list(keys, which, false), &[], Cursor::Unavailable, true);
        let at = |y: usize| &frame[(y * LIST.width as usize + 50) * 4..][..3];
        let mut found: Vec<(u8, usize)> = Vec::new();
        for y in 0..LIST.height as usize {
            let ink = at(y);
            if ink[0] == 200 && ink[2] == 0 && ink[1] % 20 == 0 {
                let key = ink[1] / 20;
                if found.last().is_none_or(|(last, _)| *last != key) {
                    found.push((key, y));
                }
            }
        }
        found
    }

    fn at_rest(keys: &[u8]) -> Vec<(u8, usize)> {
        let step = STEP as usize;
        let mut tops: Vec<_> = keys
            .iter()
            .enumerate()
            .map(|(at, key)| (*key, at * step))
            .collect();
        tops.push((0, (keys.len() * step).saturating_sub(4)));
        tops
    }

    /// After a press `from` becomes `to`: the first frame, and that all of it comes to rest.
    fn change(from: &[u8], to: &[u8]) -> Vec<(u8, usize)> {
        let mut film = Film::new(LIST, 1.0);
        assert_eq!(tops(&mut film, from, 0), at_rest(from));
        let _ = film.click(list(from, 0, false), HAND);
        let first = tops(&mut film, to, 0);
        let mut frames = 0;
        let mut last = first.clone();
        while film.wants_frame {
            motion::advance(FRAME);
            last = tops(&mut film, to, 0);
            frames += 1;
            assert!(frames < 60);
        }
        assert_eq!(last, at_rest(to), "{from:?} → {to:?}");
        first
    }

    /// A new row opens its place from nothing and the place of a row that went closes empty: the
    /// first frame leaves the neighbours where they were.
    #[test]
    fn neighbours_part_for_a_new_row_and_close_after_one_that_went() {
        motion::freeze_now();
        let was = at_rest(&[1, 2, 3]);
        let without =
            |key: u8| -> Vec<_> { was.iter().copied().filter(|(it, _)| *it != key).collect() };
        for at in 0..=3 {
            let mut to = vec![1, 2, 3];
            to.insert(at, 5);
            assert_eq!(change(&[1, 2, 3], &to), was, "a row at {at}");
        }
        for key in 1..=3 {
            let to: Vec<u8> = [1, 2, 3].into_iter().filter(|it| *it != key).collect();
            assert_eq!(change(&[1, 2, 3], &to), without(key), "without {key}");
        }
        assert_eq!(change(&[], &[1]), at_rest(&[]));
        assert_eq!(change(&[1], &[]), [(0, 20)]);
        motion::freeze(None);
    }

    /// A place half open or half closed goes on through the next change.
    #[test]
    fn a_change_midway_goes_on_from_there() {
        motion::freeze_now();
        let mut film = Film::new(LIST, 1.0);
        let _ = tops(&mut film, &[1, 2, 3], 0);
        let mark = |tops: &[(u8, usize)]| tops.last().expect("the mark").1;
        let mut last = mark(&at_rest(&[1, 2, 3]));
        let mut now: &[u8] = &[1, 2, 3];
        for to in [&[2, 3][..], &[2, 5, 3], &[2, 3], &[2, 3, 6]] {
            let _ = film.click(list(now, 0, false), HAND);
            now = to;
            for _ in 0..3 {
                let at = mark(&tops(&mut film, to, 0));
                assert!(at.abs_diff(last) < 14, "{to:?}: {last} → {at}");
                last = at;
                motion::advance(FRAME);
            }
        }
        while film.wants_frame {
            motion::advance(FRAME);
            last = mark(&tops(&mut film, now, 0));
        }
        assert_eq!(last, mark(&at_rest(now)));
        motion::freeze(None);
    }

    /// A new order, the rows of another list, other rows altogether, an undo and a command from
    /// outside are there at once.
    #[test]
    fn what_no_hand_did_to_a_row_is_there_at_once() {
        motion::freeze_now();
        let undo = Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Character("z".into()),
            modified_key: keyboard::Key::Character("z".into()),
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::KeyZ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::COMMAND,
            text: None,
            repeat: false,
        });
        let cases: [(&[u8], u8, bool, bool); 5] = [
            (&[3, 1, 2], 0, true, false),
            (&[1, 2, 3, 4], 1, true, false),
            (&[4, 5], 0, true, false),
            (&[1, 2], 0, true, true),
            (&[1, 2, 3, 4], 0, false, false),
        ];
        for (to, which, pressed, undone) in cases {
            let mut film = Film::new(LIST, 1.0);
            let _ = tops(&mut film, &[1, 2, 3], 0);
            motion::advance(Duration::from_secs(2));
            if pressed {
                let _ = film.click(list(&[1, 2, 3], 0, false), HAND);
            }
            if undone {
                let events = [undo.clone()];
                let _ = film.frame(
                    list(&[1, 2, 3], 0, false),
                    &events,
                    Cursor::Unavailable,
                    false,
                );
            }
            assert_eq!(tops(&mut film, to, which), at_rest(to));
            assert!(!film.wants_frame, "{to:?}");
        }
        motion::freeze(None);
    }

    /// Rows with keys are dragged as those without, and at rest are drawn as they are.
    #[test]
    fn rows_with_keys_are_dragged_as_well() {
        let steps = drag(Point::new(50.0, 10.0), Point::new(50.0, 60.0));
        assert_eq!(
            run(list(&[1, 2, 3], 0, true), LIST, &steps),
            [Heard::Move(0, 2)]
        );
        assert!(run(list(&[1, 2, 3], 0, false), LIST, &steps).is_empty());
    }

    /// A chain of cards: "Reverb" is open, the others are shut.
    fn chain(names: &[&'static str]) -> Element<'static, Heard> {
        use crate::parts::device::{Level, device};
        use crate::parts::{knob::knob, knobs};
        let dial = |name, value| {
            knobs::dial(
                knob(value, theme::accent()).on_change(|_| Heard::Drop(0)),
                name,
                "10 ms",
            )
        };
        let cards = names.iter().map(|name| {
            let level = if *name == "Reverb" {
                Level::Main
            } else {
                Level::Shut
            };
            device(*name, level)
                .main(knobs::knob_row([
                    dial("Size", 0.4),
                    dial("Decay", 0.6),
                    dial("Mix", 0.8),
                ]))
                .on_level(|_| Heard::Drop(0))
                .into()
        });
        reorder(cards.collect(), Heard::Move)
            .spacing(4.0)
            .head(24.0)
            .keyed(names, Growth::Device)
            .into()
    }

    /// The knobs of a card on its way are seen through the card: beside a knob that has yet to come
    /// there is the card alone, all across its row.
    #[test]
    fn a_card_on_its_way_has_no_boxes_around_its_knobs() {
        motion::freeze_now();
        let room = Size::new(300.0, 200.0);
        let mut film = Film::new(room, 1.0);
        let _ = film.frame(chain(&[]), &[], Cursor::Unavailable, false);
        let _ = film.click(chain(&[]), Point::new(150.0, 190.0));
        let mut seen = 0;
        for _ in 0..20 {
            let (_, frame) = film.frame(chain(&["Reverb"]), &[], Cursor::Unavailable, true);
            // Under the head, over the dials: only the card, and the boxes of the dials if any.
            let row = &frame[36 * 300 * 4..][20 * 4..280 * 4];
            let tone = |at: usize| f32::from(row[at * 4 + 1]);
            let card = tone(75);
            let darkest = (0..260).map(tone).fold(f32::INFINITY, f32::min);
            assert!(card - darkest < 2.0, "{card} {darkest}");
            seen += usize::from(film.wants_frame);
            motion::advance(FRAME);
        }
        assert!(seen > 10, "it was on its way");
        motion::freeze(None);
    }

    /// Frames of a chain of cards for the eye: a card comes, another goes. The folder is `LUMORA_FILM`.
    #[test]
    #[ignore = "writes a film"]
    fn write_a_film_of_a_chain() {
        let dir = std::path::PathBuf::from(std::env::var_os("LUMORA_FILM").expect("LUMORA_FILM"));
        std::fs::create_dir_all(&dir).unwrap();
        motion::freeze_now();
        let mut film = Film::new(Size::new(300.0, 340.0), 2.0);
        let (width, height) = film.pixels();
        let mut now: &[&'static str] = &["Delay", "Compressor", "Limiter"];
        let mut n = 0;
        for to in [
            &["Delay", "Reverb", "Compressor", "Limiter"][..],
            &["Delay", "Compressor", "Limiter"],
        ] {
            let _ = film.frame(chain(now), &[], Cursor::Unavailable, false);
            let _ = film.click(chain(now), Point::new(150.0, 330.0));
            now = to;
            for _ in 0..60 {
                let (_, rgba) = film.frame(chain(now), &[], Cursor::Unavailable, true);
                let frame = crate::testing::Frame {
                    width,
                    height,
                    rgba,
                };
                crate::testing::write_png(&dir.join(format!("{n:04}.png")), &frame).unwrap();
                n += 1;
                motion::advance(FRAME);
            }
        }
        motion::freeze(None);
    }

    /// Shut cards with a key each, over a white strip.
    fn shut(names: &[&'static str]) -> Element<'static, Heard> {
        use crate::icon::Icon;
        use crate::parts::device::{Level, device};
        let cards = names.iter().map(|name| {
            device(*name, Level::Shut)
                .icon(Icon::CLOSE)
                .window(Heard::Drop(0))
                .on_level(|_| Heard::Drop(0))
                .into()
        });
        let list = reorder(cards.collect(), Heard::Move)
            .spacing(8.0)
            .head(24.0)
            .keyed(names, Growth::Device);
        let strip = container(space().width(Length::Fill).height(20.0))
            .style(|_| container::background(Color::WHITE));
        column![Element::from(list), strip].into()
    }

    /// The key of a card on its way ends with the card: nothing of it is drawn past the lower edge.
    #[test]
    fn a_card_on_its_way_keeps_its_key_inside() {
        motion::freeze_now();
        let width = 240;
        let mut film = Film::new(Size::new(width as f32, 120.0), 1.0);
        let _ = film.frame(shut(&["Comp"]), &[], Cursor::Unavailable, false);
        let _ = film.click(shut(&["Comp"]), Point::new(150.0, 110.0));
        let mut seen = 0;
        for at in 0..24 {
            let (_, frame) = film.frame(shut(&["Comp", "Reverb"]), &[], Cursor::Unavailable, true);
            let row = |y: usize| &frame[y * width * 4..][..width * 4];
            let top = (20..100)
                .find(|y| row(*y)[..4] == [255; 4])
                .expect("the strip");
            for y in top + 1..top + 18 {
                assert!(
                    row(y).iter().all(|tone| *tone == 255),
                    "frame {at}: something at {y}, the list ends at {top}"
                );
            }
            seen += usize::from(film.wants_frame);
            motion::advance(FRAME);
        }
        assert!(seen > 10, "it was on its way: {seen}");
        motion::freeze(None);
    }
}
