use super::*;
use crate::parts::lamp::lamp;
use iced::Size;
use iced::widget::text as words;

const W: f32 = 300.0;
const H: f32 = 160.0;

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Level(Level),
    Remove,
}

fn shot(view: Element<'static, Msg>) -> Vec<u8> {
    crate::testing::pixels(view, Size::new(W, H), 1.0)
}

fn reverb(level: Level) -> Device<'static, Msg> {
    device("Reverb", level)
        .icon(Icon::STAR)
        .lamp(lamp(true, theme::accent()))
        .main(words("main").height(40))
        .all(words("all").height(80))
        .more("5 more", "Less")
        .on_level(Msg::Level)
        .on_remove(Msg::Remove)
}

/// A press on the head opens a shut device to its main controls and shuts an open one; the
/// "more" line goes between main and all.
#[test]
fn the_levels_go_round() {
    assert_eq!(Level::Shut.pressed(), Level::Main);
    assert_eq!(Level::Main.pressed(), Level::Shut);
    assert_eq!(Level::All.pressed(), Level::Shut);
    assert_eq!(Level::Main.more(), Level::All);
    assert_eq!(Level::All.more(), Level::Main);
}

/// Three levels, three drawings: the body follows the level.
#[test]
fn each_level_shows_its_body() {
    let shut = shot(reverb(Level::Shut).into());
    let main = shot(reverb(Level::Main).into());
    let all = shot(reverb(Level::All).into());
    assert_ne!(shut, main);
    assert_ne!(main, all);
    assert_ne!(shut, all);
}

/// Nothing more to show: `All` is drawn as `Main`, and a device without a body is a head alone,
/// whatever its level (an instrument without settings).
#[test]
fn a_level_without_its_body_falls_back() {
    let only_main = |level| {
        shot(
            device("Gain", level)
                .main(words("main").height(40))
                .on_level(Msg::Level)
                .into(),
        )
    };
    assert_eq!(only_main(Level::All), only_main(Level::Main));
    let bare = |level| shot(device::<Msg>("Synth", level).into());
    assert_eq!(bare(Level::Main), bare(Level::Shut));
    assert_eq!(bare(Level::All), bare(Level::Shut));
}

/// The remove key comes under the mouse only, in a cell kept for it: the rest of the head does not
/// move (every other part stands where it stood).
#[test]
fn the_remove_key_comes_under_the_mouse() {
    let found = |status: Option<Status>| {
        let mut d = reverb(Level::Shut);
        if let Some(status) = status {
            d = d.status(status);
        }
        crate::testing::parts(Element::from(d), Size::new(W, H))
            .into_iter()
            .map(|found| (found.meaning.name, found.bounds))
            .collect::<Vec<_>>()
    };
    let rest = found(None);
    let hover = found(Some(Status::Hover));
    let has = |parts: &[(String, iced::Rectangle)]| parts.iter().any(|(name, _)| name == "remove");
    assert!(!has(&rest), "{rest:?}");
    assert!(has(&hover), "{hover:?}");
    let others: Vec<_> = hover
        .into_iter()
        .filter(|(name, _)| name != "remove")
        .collect();
    assert_eq!(others, rest, "nothing moves when the key comes");
}

/// "N more" and "Less" start where the controls of the body do, and their plate stands off the edges
/// of the card.
#[test]
fn the_more_line_starts_at_the_edge_of_the_body() {
    for (level, name) in [(Level::Main, "5 more"), (Level::All, "Less")] {
        // The body is the very same word, so its own bearing is the same.
        let word = || more::tail::<Msg>(name, Way::Down, theme::text());
        let view = || Element::from(reverb(level).main(word()).all(word()));
        let pixels = shot(view());
        let first = |from: usize, to: usize| {
            let at = |x: usize, y: usize| &pixels[(y * W as usize + x) * 4..][..3];
            // Past the card's own edge.
            (SPACE_1 as usize..W as usize)
                .find(|x| {
                    (from..to).any(|y| {
                        let ground = at(SPACE_1 as usize, y);
                        at(*x, y)
                            .iter()
                            .zip(ground)
                            .any(|(a, b)| a.abs_diff(*b) > 24)
                    })
                })
                .expect("ink")
        };
        let parts = crate::testing::parts(view(), Size::new(W, H));
        let bounds = |name: &str| {
            parts
                .iter()
                .find(|part| part.meaning.name == name)
                .expect("a part")
                .bounds
        };
        let (head, line) = (bounds("Reverb"), bounds(name));
        let off = (line.x, line.width + 2.0 * CARD_PAD);
        assert_eq!(off, (head.x + CARD_PAD, head.width), "{name}");
        let (top, bottom) = (line.y as usize, (line.y + line.height) as usize);
        assert_eq!(
            first(HEAD as usize + 1, top),
            first(top, bottom),
            "{name}: the word of the body and the word of the line"
        );
    }
}

/// What is `under` the "more" line stands below it at both open levels, one step apart as the line
/// is from the controls, and takes nothing away from them; it opens a device that has nothing else.
#[test]
fn what_is_under_the_more_line_stays_below_it() {
    let parts = |device: Device<'static, Msg>| {
        crate::testing::parts(Element::from(device), Size::new(W, H + 60.0))
    };
    let foot = || key(Icon::STAR).name("remember").on_press(Msg::Remove);
    for (level, name) in [(Level::Main, "5 more"), (Level::All, "Less")] {
        let bounds = |parts: &[crate::meaning::find::Found], name: &str| {
            parts
                .iter()
                .find(|part| part.meaning.name == name)
                .map(|part| part.bounds)
        };
        let with = parts(reverb(level).under(foot()));
        let line = bounds(&with, name).expect("the line");
        let under = bounds(&with, "remember").expect("what is under it");
        assert_eq!(under.y, line.y + line.height + SPACE_1, "{name}");
        assert_eq!(
            Some(line),
            bounds(&parts(reverb(level)), name),
            "{name}: the line stands where it stood"
        );
    }
    let alone = |level| {
        shot(
            device("Synth", level)
                .under(foot())
                .on_level(Msg::Level)
                .into(),
        )
    };
    assert_eq!(alone(Level::All), alone(Level::Main));
    assert_ne!(alone(Level::Main), alone(Level::Shut));
}

/// What is on the card stands 12 from its edges: the arrow at the right, the controls at the left
/// and at the right; the head goes from edge to edge of the card.
#[test]
fn what_is_on_the_card_stands_evenly_from_its_edges() {
    let control = || {
        crate::meaning::meant(
            container(iced::widget::Space::new())
                .width(Length::Fill)
                .height(20.0),
            crate::meaning::Meaning::new(crate::meaning::Role::Group, "controls"),
        )
    };
    let view = Element::from(reverb(Level::Main).main(control()));
    let parts = crate::testing::parts(view, Size::new(W, H));
    let sides = |name: &str| {
        let place = parts
            .iter()
            .find(|part| part.meaning.name == name)
            .expect("a part")
            .bounds;
        (place.x, W - place.x - place.width)
    };
    assert_eq!(INSET, 12.0);
    assert_eq!(sides("controls"), (INSET, INSET));
    assert_eq!(sides("Reverb"), (0.0, 0.0));
}

/// A device that is silent by a fault does not look switched off: the sign takes the place of the
/// lamp, the name keeps its ink, and nothing else moves. A press on the sign opens the device.
#[test]
fn a_device_in_trouble_is_not_one_switched_off() {
    use crate::testing::touch::{press, release, run};
    use iced::{Event, Point, mouse};
    let fallen = |level| reverb(level).away(true).trouble(Icon::CLOSE, "crashed");
    let room = Size::new(W, H);
    let parts = crate::testing::parts(Element::from(fallen(Level::Shut)), room);
    let sign = parts
        .iter()
        .find(|part| part.meaning.name == "crashed")
        .expect("the sign")
        .bounds;
    assert_eq!((sign.x, sign.width), (INSET, lamp::HIT));

    // Right of the lamp the head is that of a device that is on.
    let right = |view: Element<'static, Msg>| -> Vec<u8> {
        shot(view)
            .chunks(W as usize * 4)
            .flat_map(|row| row[(INSET + lamp::HIT) as usize * 4..].to_vec())
            .collect()
    };
    let on = right(reverb(Level::Shut).into());
    assert_eq!(right(fallen(Level::Shut).into()), on);
    assert_ne!(right(reverb(Level::Shut).away(true).into()), on);

    let at = Point::new(sign.center_x(), sign.center_y());
    let said = run(
        container(Element::from(fallen(Level::Shut)))
            .width(W)
            .into(),
        room,
        &[
            (Event::Mouse(mouse::Event::CursorMoved { position: at }), at),
            press(at),
            release(at),
        ],
    );
    assert_eq!(said, vec![Msg::Level(Level::Main)]);
}

/// An away device dims its name: what is off is not lit.
#[test]
fn an_away_device_is_dim() {
    let on = shot(reverb(Level::Shut).into());
    let off = shot(reverb(Level::Shut).away(true).into());
    assert_ne!(on, off);
}

/// Presses: the head asks for the next level, the "more" line for the other one, the remove key
/// (under the mouse) for removal.
#[test]
fn presses_ask_for_levels() {
    use crate::testing::touch::{press, release, run};
    use iced::{Event, Point, mouse};
    let room = Size::new(W, H);
    let click = |level: Level, at: Point| -> Vec<Msg> {
        let view = container(Element::from(reverb(level))).width(W);
        run(
            view.into(),
            room,
            &[
                (Event::Mouse(mouse::Event::CursorMoved { position: at }), at),
                press(at),
                release(at),
            ],
        )
    };
    // The middle of the name.
    let head = Point::new(W / 2.0, HEAD / 2.0);
    assert_eq!(click(Level::Shut, head), vec![Msg::Level(Level::Main)]);
    assert_eq!(click(Level::Main, head), vec![Msg::Level(Level::Shut)]);
    // The remove key: its cell is left of the arrow and a 4 gap, inside the
    // card's inset.
    let side = FormSize::Sm.key_side();
    let remove = Point::new(W - INSET - chevron::BOX - SPACE_1 - side / 2.0, HEAD / 2.0);
    assert_eq!(click(Level::Shut, remove), vec![Msg::Remove]);
    // The "N more" line under the main controls (40) — past the head, the gap and the body.
    let more = Point::new(40.0, HEAD + SPACE_1 + 40.0 + SPACE_1 + 8.0);
    assert_eq!(click(Level::Main, more), vec![Msg::Level(Level::All)]);
}

// ---- how the card moves --------------------------------------------------------------------

mod moving {
    use std::time::Duration;

    use iced::widget::{column, container, space};
    use iced::{Color, Length, Point, Size, mouse};

    use super::super::*;
    use crate::motion;
    use crate::parts::knob::knob;
    use crate::parts::knobs::{dial, knob_grid, knob_row};
    use crate::testing::Film;

    const W: f32 = 300.0;
    const H: f32 = 420.0;
    const FRAME: Duration = Duration::from_micros(16_667);
    /// The name of the head.
    const PRESS: Point = Point::new(100.0, HEAD / 2.0);

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Level(Level),
        Set(f32),
        Foot,
    }

    /// The colour of a strip right under the card: where it stands, the card ends.
    const MARK: Color = Color {
        r: 1.0,
        g: 0.0,
        b: 1.0,
        a: 1.0,
    };

    fn one(name: &'static str, value: f32) -> crate::parts::knobs::Dial<'static, Msg> {
        dial(
            knob(value, theme::accent()).on_change(Msg::Set),
            name,
            "10 ms",
        )
    }

    fn card(level: Level, footed: bool) -> Element<'static, Msg> {
        let mut card = device("Compressor", level)
            .main(knob_row([
                one("Threshold", 0.4),
                one("Ratio", 0.6),
                one("Attack", 0.8),
            ]))
            .all(knob_grid([
                one("Threshold", 0.4).into(),
                one("Ratio", 0.6).into(),
                one("Attack", 0.8).into(),
                one("Release", 0.3).into(),
                one("Knee", 0.5).into(),
                one("Makeup", 0.2).into(),
                one("Mix", 1.0).into(),
            ]))
            .more("4 more", "Less")
            .on_level(Msg::Level);
        if footed {
            card = card.under(key(Icon::STAR).name("remember").on_press(Msg::Foot));
        }
        let mark = container(space().height(2))
            .width(Length::Fill)
            .style(|_| container::Style::default().background(MARK));
        container(column![Element::from(card), mark])
            .width(W)
            .into()
    }

    fn view(level: Level) -> Element<'static, Msg> {
        card(level, false)
    }

    fn shoot(film: &mut Film, level: Level) -> Vec<u8> {
        film.frame(view(level), &[], mouse::Cursor::Unavailable, true)
            .1
    }

    /// The hand presses the head: the application answers with another level, drawn next.
    fn press(film: &mut Film, level: Level) {
        assert_eq!(
            film.click(view(level), PRESS),
            [Msg::Level(level.pressed())]
        );
    }

    /// The height of the card in a frame: the row the strip under it starts at.
    fn height(frame: &[u8]) -> usize {
        let x = (W / 2.0) as usize;
        (0..H as usize)
            .find(|y| {
                let at = (y * W as usize + x) * 4;
                frame[at] > 250 && frame[at + 1] < 5 && frame[at + 2] > 250
            })
            .expect("the strip under the card is in the frame")
    }

    /// The card opens over time on one spring, a press midway turns it back from where it is —
    /// no frame is far from the one before it — and at rest it is drawn as a card built there,
    /// and asks for no more frames.
    #[test]
    fn it_opens_and_turns_back_from_where_it_is() {
        motion::freeze_now();
        let mut film = Film::new(Size::new(W, H), 1.0);
        let shut = height(&shoot(&mut film, Level::Shut));
        assert!(!film.wants_frame, "a card at rest asks for no frames");
        let main_at_rest = height(&crate::testing::pixels(
            view(Level::Main),
            Size::new(W, H),
            1.0,
        ));
        assert!(main_at_rest > shut + 60);

        press(&mut film, Level::Shut);
        let mut was = height(&shoot(&mut film, Level::Main));
        assert_eq!(was, shut, "nothing jumps on the press");
        assert!(film.wants_frame);
        let mut fastest = 0;
        for _ in 0..6 {
            motion::advance(FRAME);
            let now = height(&shoot(&mut film, Level::Main));
            assert!(now >= was, "it opens: {was} → {now}");
            fastest = fastest.max(now - was);
            was = now;
        }
        assert!(was > shut + 10 && was < main_at_rest, "midway: {was}");

        // A press midway: the frame of the press is the frame before it, the next ones go on from
        // there — first slower the old way, then back, never faster than a card shuts from open.
        press(&mut film, Level::Main);
        let whole = (main_at_rest - shut) as f32;
        let pace = Growth::Device.pace();
        let limit = (whole * pace.shut / std::f32::consts::E / 60.0).ceil() as usize + 1;
        let mut turned = false;
        for frame in 0..90 {
            let now = height(&shoot(&mut film, Level::Shut));
            let step = now.abs_diff(was);
            if frame == 0 {
                assert_eq!(now, was, "the press itself moves nothing");
            } else if !turned && now >= was {
                assert!(step <= fastest, "it slows before it turns, {was} → {now}");
            }
            assert!(step <= limit, "frame {frame}: {was} → {now}, a jump");
            turned |= now < was;
            was = now;
            if !film.wants_frame {
                break;
            }
            motion::advance(FRAME);
        }
        assert!(turned);
        assert_eq!(was, shut, "it came back");
        assert!(!film.wants_frame, "and stands");
        motion::freeze(None);
    }

    /// Every way between the levels ends in the card as built at that level, and then stands.
    #[test]
    fn every_way_ends_at_rest_as_built() {
        for footed in [false, true] {
            motion::freeze_now();
            let mut film = Film::new(Size::new(W, H), 1.0);
            let shoot = |film: &mut Film, level: Level| {
                film.frame(card(level, footed), &[], mouse::Cursor::Unavailable, true)
                    .1
            };
            let mut level = Level::Shut;
            let _ = shoot(&mut film, level);
            for to in [
                Level::Main,
                Level::All,
                Level::Main,
                Level::All,
                Level::Shut,
            ] {
                let from = height(&shoot(&mut film, level));
                let _ = film.click(card(level, footed), PRESS);
                level = to;
                let mut last = shoot(&mut film, level);
                assert_eq!(height(&last), from, "to {to:?}: the press moves nothing");
                let mut frames = 0;
                while film.wants_frame {
                    motion::advance(FRAME);
                    last = shoot(&mut film, level);
                    frames += 1;
                    assert!(frames < 240, "to {to:?} never ends");
                }
                assert!(frames > 8, "to {to:?}: it took time, {frames} frames");
                assert_eq!(
                    last,
                    crate::testing::pixels(card(level, footed), Size::new(W, H), 1.0),
                    "to {to:?}, footed {footed}"
                );
            }
            motion::freeze(None);
        }
    }

    /// A knob is taken while the card still opens: the body shown hears the mouse from the start.
    #[test]
    fn a_knob_is_taken_while_the_card_opens() {
        motion::freeze_now();
        let mut film = Film::new(Size::new(W, H), 1.0);
        let _ = shoot(&mut film, Level::Shut);
        press(&mut film, Level::Shut);
        let _ = shoot(&mut film, Level::Main);
        for _ in 0..7 {
            motion::advance(FRAME);
            let _ = shoot(&mut film, Level::Main);
        }
        assert!(film.wants_frame, "still on its way");
        // The first knob of the row: a third of the way across, under the head.
        let at = Point::new(W / 6.0 + 4.0, HEAD + SPACE_1 + 20.0);
        let up = Point::new(at.x, at.y - 30.0);
        let moved = |to| iced::Event::Mouse(mouse::Event::CursorMoved { position: to });
        let down = iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let cursor = mouse::Cursor::Available(at);
        let (said, _) = film.frame(view(Level::Main), &[moved(at), down], cursor, false);
        assert_eq!(said, []);
        motion::advance(FRAME);
        let cursor = mouse::Cursor::Available(up);
        let (said, _) = film.frame(view(Level::Main), &[moved(up)], cursor, false);
        assert!(
            matches!(said.as_slice(), [Msg::Set(value)] if *value > 0.4),
            "{said:?}"
        );
        motion::freeze(None);
    }

    /// Without a press in the card (another sound shown in its place), and with reduced motion, the
    /// card is at its level at once and asks for no frames.
    #[test]
    fn what_no_hand_asked_for_is_there_at_once() {
        for reduced in [false, true] {
            crate::testing::set_motion(!reduced);
            motion::freeze_now();
            let mut film = Film::new(Size::new(W, H), 1.0);
            let _ = shoot(&mut film, Level::Shut);
            let mut was = Level::Shut;
            for level in [Level::Main, Level::All, Level::Shut] {
                if reduced {
                    press(&mut film, was);
                }
                assert_eq!(
                    shoot(&mut film, level),
                    crate::testing::pixels(view(level), Size::new(W, H), 1.0),
                    "{level:?}"
                );
                assert!(!film.wants_frame);
                was = level;
            }
            motion::freeze(None);
            crate::testing::set_motion(true);
        }
    }

    /// The controls come one after another: midway the last of the row is further from its place
    /// than the first.
    #[test]
    fn the_controls_come_one_after_another() {
        motion::freeze_now();
        let mut film = Film::new(Size::new(W, H), 1.0);
        let _ = shoot(&mut film, Level::Shut);
        press(&mut film, Level::Shut);
        let _ = shoot(&mut film, Level::Main);
        for _ in 0..12 {
            motion::advance(FRAME);
            let _ = shoot(&mut film, Level::Main);
        }
        let midway = shoot(&mut film, Level::Main);
        let rest = crate::testing::pixels(view(Level::Main), Size::new(W, H), 1.0);
        let apart = |cell: usize| -> u64 {
            let third = W as usize / 3;
            (HEAD as usize + 4..HEAD as usize + 30)
                .flat_map(|y| (cell * third + 8..(cell + 1) * third - 8).map(move |x| (x, y)))
                .map(|(x, y)| {
                    let at = (y * W as usize + x) * 4;
                    (0..3)
                        .map(|c| u64::from(midway[at + c].abs_diff(rest[at + c])))
                        .sum::<u64>()
                })
                .sum()
        };
        assert!(
            apart(0) < apart(1) && apart(1) < apart(2),
            "{} {} {}",
            apart(0),
            apart(1),
            apart(2)
        );
        motion::freeze(None);
    }

    /// The time a frame of a moving card takes to build, lay out and draw.
    #[test]
    #[ignore = "a measure: run by hand in release"]
    fn time_the_frames_of_a_card() {
        motion::freeze_now();
        let mut film = Film::new(Size::new(W, H), 1.0);
        let mut level = Level::Shut;
        // The fonts are loaded and the pictures of the open card are made.
        for level in [Level::Shut, Level::All, Level::Shut] {
            let _ = film.frame(card(level, true), &[], mouse::Cursor::Unavailable, false);
            motion::advance(Duration::from_secs(1));
        }
        let mut worst = Duration::ZERO;
        for to in [Level::All, Level::Shut] {
            let _ = film.click(card(level, true), PRESS);
            level = to;
            for _ in 0..40 {
                motion::advance(Duration::from_millis(16));
                let view = card(level, true);
                let _ = film.frame(view, &[], mouse::Cursor::Unavailable, false);
                worst = worst.max(film.took);
            }
        }
        println!("a card: the longest frame {worst:?}");
        motion::freeze(None);
        assert!(worst <= Duration::from_millis(8), "{worst:?}");
    }

    /// Frames for the eye: `LUMORA_FILM=<folder>`, `--run-ignored only`.
    #[test]
    #[ignore = "frames for the eye: LUMORA_FILM=<folder>"]
    fn write_a_film_of_the_card() {
        let dir = std::path::PathBuf::from(std::env::var_os("LUMORA_FILM").expect("LUMORA_FILM"));
        std::fs::create_dir_all(&dir).unwrap();
        motion::freeze_now();
        let mut film = Film::new(Size::new(W, H), 2.0);
        let (width, height) = film.pixels();
        let mut level = Level::Shut;
        let mut n = 0;
        for to in [
            Level::Shut,
            Level::Main,
            Level::All,
            Level::Main,
            Level::Shut,
        ] {
            let _ = film.click(card(level, true), PRESS);
            level = to;
            for _ in 0..60 {
                let view = card(level, true);
                let (_, rgba) = film.frame(view, &[], mouse::Cursor::Unavailable, true);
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
        // The card whose main row stays: "2 more" and "Less" under the mouse.
        let mut film = Film::new(Size::new(W, H), 2.0);
        for (from, to, y) in [
            (Level::Main, Level::All, 124.0),
            (Level::All, Level::Main, 193.0),
        ] {
            let _ = film.frame(staying(from, false), &[], mouse::Cursor::Unavailable, false);
            let _ = film.click(staying(from, false), Point::new(30.0, y));
            for _ in 0..60 {
                let view = staying(to, false);
                let (_, rgba) = film.frame(view, &[], mouse::Cursor::Unavailable, true);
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

    /// The card whose main row stays at every level.
    fn staying(level: Level, whole: bool) -> Element<'static, Msg> {
        let main = || knob_row([one("Threshold", 0.4), one("Ratio", 0.6), one("Attack", 0.8)]);
        let rest = || knob_grid([one("Release", 0.3).into(), one("Knee", 0.5).into()]);
        let card = device("Compressor", level)
            .main(main())
            .more("2 more", "Less")
            .on_level(Msg::Level);
        let card = if whole {
            card.all(column![Element::from(main()), Element::from(rest())].spacing(SPACE_1))
        } else {
            card.rest(rest())
        };
        let mark = container(space().height(2))
            .width(Length::Fill)
            .style(|_| container::Style::default().background(MARK));
        container(column![Element::from(card), mark])
            .width(W)
            .into()
    }

    /// What `rest` adds stands where it would stand in a body of its own.
    #[test]
    fn the_rest_under_the_main_row_stands_as_in_one_body() {
        let shot = |view: Element<'static, Msg>| crate::testing::pixels(view, Size::new(W, H), 1.0);
        for level in [Level::Shut, Level::Main, Level::All] {
            assert!(
                shot(staying(level, false)) == shot(staying(level, true)),
                "{level:?}"
            );
        }
    }

    /// Under the mouse the plate of the "more" line is whole, as in a body of its own.
    #[test]
    fn the_plate_of_the_more_line_is_not_cut() {
        for (level, y) in [(Level::Main, 124.0), (Level::All, 193.0)] {
            let at = Point::new(30.0, y);
            let hover = [iced::Event::Mouse(mouse::Event::CursorMoved {
                position: at,
            })];
            let shot = |whole: bool| {
                motion::freeze_now();
                let mut film = Film::new(Size::new(W, H), 1.0);
                let cursor = mouse::Cursor::Available(at);
                let _ = film.frame(staying(level, whole), &[], cursor, false);
                let _ = film.frame(staying(level, whole), &hover, cursor, false);
                motion::advance(Duration::from_secs(1));
                let _ = film.frame(staying(level, whole), &hover, cursor, false);
                motion::advance(Duration::from_secs(1));
                let frame = film.frame(staying(level, whole), &[], cursor, true).1;
                motion::freeze(None);
                frame
            };
            let bare = crate::testing::pixels(staying(level, false), Size::new(W, H), 1.0);
            let stays = shot(false);
            assert!(stays != bare, "{level:?}: the plate is there");
            assert!(stays == shot(true), "{level:?}");
        }
    }

    /// "N more" leaves the main row alone: not a pixel of it changes while the new rows come under it
    /// and go. The line goes down with the lower edge.
    #[test]
    fn the_main_row_stays_while_the_rest_comes() {
        motion::freeze_now();
        let mut film = Film::new(Size::new(W, H), 1.0);
        let shoot = |film: &mut Film, level| {
            film.frame(staying(level, false), &[], mouse::Cursor::Unavailable, true)
                .1
        };
        let main = shoot(&mut film, Level::Main);
        let edge = height(&main);
        let line = Point::new(60.0, edge as f32 - SPACE_2 - 8.0);
        // Above the plate of the line and the gap over it.
        let row = (line.y as usize - 20) * W as usize * 4;
        for (from, to, end) in [
            (Level::Main, Level::All, None),
            (Level::All, Level::Main, Some(edge)),
        ] {
            let was = height(&shoot(&mut film, from));
            let at = Point::new(line.x, was as f32 - SPACE_2 - 8.0);
            assert_eq!(film.click(staying(from, false), at), [Msg::Level(to)]);
            let mut last = was;
            let mut frames = 0;
            while frames == 0 || film.wants_frame {
                let frame = shoot(&mut film, to);
                // The head has the hover of the mouse and its arrow: the row is under it.
                let head = (HEAD as usize + 2) * W as usize * 4;
                assert!(frame[head..row] == main[head..row], "frame {frames}");
                let now = height(&frame);
                assert!(now.abs_diff(last) < 40, "{last} → {now}");
                last = now;
                frames += 1;
                motion::advance(FRAME);
            }
            assert!(frames > 6, "it moves: {frames}");
            assert_ne!(last, was);
            assert!(end.is_none_or(|end| end == last));
        }
        motion::freeze(None);
    }

    /// Shut from "all", it goes with all that was open: the first frame is the one before it. Opened
    /// again it is at its main row.
    #[test]
    fn a_card_shut_from_all_goes_with_the_rest() {
        motion::freeze_now();
        let mut film = Film::new(Size::new(W, H), 1.0);
        let shoot = |film: &mut Film, level| {
            film.frame(staying(level, false), &[], mouse::Cursor::Unavailable, true)
                .1
        };
        let main = height(&shoot(&mut film, Level::Main));
        let all = height(&shoot(&mut film, Level::All));
        assert!(all > main + 40, "a command: at once");
        for (from, to) in [(Level::All, Level::Shut), (Level::Shut, Level::Main)] {
            let was = height(&shoot(&mut film, from));
            assert_eq!(film.click(staying(from, false), PRESS), [Msg::Level(to)]);
            assert_eq!(height(&shoot(&mut film, to)), was);
            let mut last = was;
            while film.wants_frame {
                motion::advance(FRAME);
                let now = height(&shoot(&mut film, to));
                assert!(now.abs_diff(last) < 45, "{last} → {now}");
                last = now;
            }
            let rest = crate::testing::pixels(staying(to, false), Size::new(W, H), 1.0);
            assert_eq!(last, height(&rest), "{to:?}");
        }
        motion::freeze(None);
    }
}
