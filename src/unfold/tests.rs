//! Tests of the motion itself: the spring, the tween and the queue.

use super::*;

const ALL: [Growth; 4] = [Growth::Device, Growth::Rows, Growth::Plate, Growth::Window];

/// A spring from rest goes to its target without passing it, and stands there.
#[test]
fn a_spring_goes_to_its_target_without_a_bounce() {
    let at = motion::freeze_now();
    let mut spring = Spring::still(0.0);
    spring.retarget(at, 200.0, 15.0, Duration::ZERO);
    let mut was = 0.0;
    for _ in 0..90 {
        motion::advance(Duration::from_millis(10));
        let x = spring.value(motion::now());
        assert!(x >= was - 1e-3 && x <= 200.0 + 1e-3, "{was} → {x}");
        was = x;
    }
    assert!(spring.resting(motion::now()));
    assert_eq!(spring.value(motion::now()), 200.0);
    motion::freeze(None);
}

/// Turned back midway, a spring keeps its place and its speed: the next frame is beside the
/// last one, and it still goes the old way for a moment before it turns.
#[test]
fn a_spring_turned_midway_keeps_its_place_and_speed() {
    let at = motion::freeze_now();
    let mut spring = Spring::still(0.0);
    spring.retarget(at, 200.0, 15.0, Duration::ZERO);
    motion::advance(Duration::from_millis(80));
    let now = motion::now();
    let (x, v) = spring.state(now);
    assert!(v > 200.0, "midway it moves: {v}");
    spring.retarget(now, 0.0, 24.0, Duration::ZERO);
    let (same, speed) = spring.state(now);
    assert!((same - x).abs() < 1e-3 && (speed - v).abs() < 0.1);
    motion::advance(Duration::from_millis(4));
    let next = spring.value(motion::now());
    assert!(next > x, "still the old way: {x} → {next}");
    assert!(next - x < v * 0.004 + 0.01, "and slower");
    motion::advance(Duration::from_millis(900));
    assert_eq!(spring.value(motion::now()), 0.0);
    motion::freeze(None);
}

/// A target after a wait: the spring keeps going where it went until then, and an end that changes
/// its size meanwhile does not start it early.
#[test]
fn a_target_after_a_wait_takes_over_later() {
    let at = motion::freeze_now();
    let mut spring = Spring::still(200.0);
    spring.retarget(at, 0.0, 24.0, Duration::from_millis(100));
    motion::advance(Duration::from_millis(50));
    spring.aim(motion::now(), 10.0);
    motion::advance(Duration::from_millis(49));
    assert_eq!(spring.state(motion::now()).0, 200.0);
    assert!(!spring.resting(motion::now()), "it has yet to go");
    motion::advance(Duration::from_millis(60));
    assert!(spring.value(motion::now()) < 180.0);
    motion::advance(Duration::from_secs(1));
    assert_eq!(spring.value(motion::now()), 10.0);
    motion::freeze(None);
}

/// A tween starts again from its value of the moment.
#[test]
fn a_tween_turned_midway_starts_from_where_it_is() {
    let ms = Duration::from_millis;
    let at = motion::freeze_now();
    let mut tween = Tween::still(0.0);
    tween.retarget(at, 1.0, ms(50), ms(200), scale::EASE_OUT);
    assert_eq!(tween.value(motion::now()), 0.0);
    motion::advance(ms(150));
    let now = motion::now();
    let half = tween.value(now);
    assert!(half > 0.3 && half < 1.0, "{half}");
    tween.retarget(now, 0.0, Duration::ZERO, ms(100), scale::EASE_OUT);
    assert!((tween.value(now) - half).abs() < 1e-6);
    motion::advance(ms(100));
    assert_eq!(tween.value(motion::now()), 0.0);
    assert!(tween.resting(motion::now()));
    motion::freeze(None);
}

/// The things come one after another, an arc after its knob and the light after the arc has begun.
#[test]
fn things_come_in_turn_and_the_light_last() {
    let pace = Growth::Device.pace();
    let since = Duration::from_millis(120);
    let first = Item::of(&pace, since, 1.0, Color::BLACK);
    let second = Item::of(&pace, since - pace.step, 1.0, Color::BLACK);
    assert!(first.arrive > second.arrive && second.arrive > 0.0);
    assert!(first.sweep > 0.0 && first.sweep < first.arrive);
    assert_eq!(first.light, 0.0, "the light waits for the arc");
    for growth in ALL {
        let pace = growth.pace();
        assert!(
            Item::of(&pace, growth.queue(1), 1.0, Color::BLACK).resting(),
            "{growth:?}"
        );
        // The light is the last thing to end.
        assert!(pace.light_wait + pace.light >= pace.item, "{growth:?}");
        assert!(
            pace.light_wait + pace.light >= pace.sweep_wait + pace.sweep,
            "{growth:?}"
        );
    }
}

/// However many things there are, all of them start within the time of the queue: the controls of a
/// card share it, of a list only the first eight rows come in turn.
#[test]
fn all_things_start_within_the_queue() {
    for growth in ALL {
        let pace = growth.pace();
        for items in [1, 5, 8, 20, 500] {
            let last = growth.start(&pace, items - 1, items);
            assert!(last <= pace.within, "{growth:?}: {items} things, {last:?}");
        }
    }
    let rows = Growth::Rows.pace();
    let start = |at| Growth::Rows.start(&rows, at, 500);
    assert!(start(6) < start(7));
    assert_eq!(start(7), start(8));
    assert_eq!(start(7), start(499));
    let card = Growth::Device.pace();
    assert!(
        Growth::Device.start(&card, 18, 20) < Growth::Device.start(&card, 19, 20),
        "every control of a card has a turn of its own"
    );
}

/// It shuts quicker than it opened, at every size.
#[test]
fn it_shuts_quicker_than_it_opens() {
    for growth in ALL {
        let pace = growth.pace();
        assert!(pace.leave <= pace.come, "{growth:?}");
        assert!(pace.turn_shut < pace.turn_open, "{growth:?}");
        assert!(pace.shut >= pace.open, "{growth:?}");
        assert!(growth.queue(1) > pace.leave_wait + pace.leave, "{growth:?}");
    }
}

/// A thing inside a thing comes with it; a body at rest inside a moving one takes part in its queue.
#[test]
fn a_thing_inside_a_thing_takes_no_turn() {
    let stage = Stage {
        growth: Growth::Rows,
        since: Some(Duration::from_millis(30)),
        light: 1.0,
        ground: Color::BLACK,
        items: 3,
        next: 0,
    };
    let counted = staged(Some(stage), || {
        let (item, _) = next_item().expect("on a stage");
        ITEM.with(|cell| cell.set(Some(item)));
        assert!(next_item().is_none(), "inside the first thing");
        ITEM.with(|cell| cell.set(None));
        assert_eq!(staged(None, || assert!(next_item().is_some())), 0);
    });
    assert_eq!(counted, 2);
    assert!(next_item().is_none(), "no stage is left behind");
}

/// A window in its place over the rest ([`presence`]).
mod windows {
    use iced::keyboard::{self, Key, key::Named};
    use iced::widget::{button, stack};
    use iced::{Event, Length, Point};

    use super::*;
    use crate::parts::{dialog::dialog, surface, word};
    use crate::testing::Film;

    #[derive(Debug, Clone, PartialEq)]
    enum Said {
        Under,
        Delete,
        Key,
    }

    const ROOM: Size = Size::new(500.0, 320.0);
    /// On the dimmed window, outside the plate.
    const ASIDE: Point = Point::new(10.0, 10.0);

    fn view(open: bool) -> Element<'static, Said> {
        let under = button(iced::widget::space())
            .on_press(Said::Under)
            .width(Length::Fill)
            .height(Length::Fill);
        let window = open.then(|| {
            surface::modal(
                dialog("Delete 3 clips?")
                    .text("They are used in two places.")
                    .action(
                        word::word("Delete")
                            .variant(crate::form::Variant::Primary)
                            .on_press(Said::Delete),
                    ),
            )
        });
        stack![under, presence(window, Growth::Window)].into()
    }

    fn still(film: &mut Film, open: bool) -> Vec<u8> {
        film.frame(view(open), &[], mouse::Cursor::Unavailable, true)
            .1
    }

    /// The plate is never seen empty: the title is there in the first frame and is read by the third;
    /// closed, the window is gone in the same frame, and what is left of its dimming holds nothing.
    #[test]
    fn a_window_is_never_an_empty_plate() {
        motion::freeze_now();
        let mut film = Film::new(ROOM, 1.0);
        let shut = still(&mut film, false);
        assert_eq!(film.click(view(false), ASIDE), [Said::Under]);
        let ground = crate::theme::panel();
        // The upper half of the plate: the title and the words, without the buttons.
        let words = Rectangle::new(Point::new(130.0, 105.0), Size::new(240.0, 45.0));
        let first = still(&mut film, true);
        assert!(
            film.ink(&first, words, ground) > 1.5,
            "words from the first frame"
        );
        motion::advance(Duration::from_millis(33));
        let third = still(&mut film, true);
        assert!(film.ink(&third, words, ground) >= 4.5, "the title is read");
        assert!(film.wants_frame);
        motion::advance(Duration::from_secs(1));
        let _ = still(&mut film, true);
        let open = still(&mut film, true);
        assert!(open != third && !film.wants_frame);
        assert_eq!(
            film.click(view(true), ASIDE),
            [],
            "the window holds the mouse"
        );
        for _ in 0..3 {
            let left = still(&mut film, false);
            assert!(left != shut && left != open, "the dimming goes out");
            // Where the plate and its shadow were there is one colour, that of what is under them.
            let pixel = |x: usize, y: usize| {
                let at = (y * ROOM.width as usize + x) * 4;
                [left[at], left[at + 1], left[at + 2]]
            };
            assert!(
                (40..280).all(|y| (40..460).all(|x| pixel(x, y) == pixel(40, 40))),
                "nothing but the dimming is left"
            );
            motion::advance(Duration::from_millis(16));
        }
        assert_eq!(film.click(view(false), ASIDE), [Said::Under]);
        motion::advance(Duration::from_secs(1));
        let _ = still(&mut film, false);
        assert!(still(&mut film, false) == shut && !film.wants_frame);
        motion::freeze(None);
    }

    /// A window that dims nothing (Settings) leaves nothing and asks for no frames.
    #[test]
    fn a_window_that_dims_nothing_is_gone_at_once() {
        let view = |open: bool| -> Element<'static, Said> {
            presence(
                open.then(|| {
                    surface::modal_clear(dialog::<Said>("Settings").text("Nothing is dimmed."), 0.0)
                }),
                Growth::Window,
            )
        };
        motion::freeze_now();
        let mut film = Film::new(ROOM, 1.0);
        let shot = |film: &mut Film, open| {
            film.frame(view(open), &[], mouse::Cursor::Unavailable, true)
                .1
        };
        let shut = shot(&mut film, false);
        let _ = film.click(view(false), ASIDE);
        assert!(shot(&mut film, true) != shut);
        let _ = film.click(view(true), ASIDE);
        assert!(shot(&mut film, false) == shut && !film.wants_frame);
        motion::freeze(None);
    }

    /// Nobody pressed anything (a command from outside, the start of the program), or there is no
    /// motion: it is there and gone at once.
    #[test]
    fn a_window_that_no_hand_opened_is_there_at_once() {
        motion::freeze_now();
        let mut film = Film::new(ROOM, 1.0);
        let shut = still(&mut film, false);
        let open = still(&mut film, true);
        assert!(open != shut && !film.wants_frame);
        motion::advance(Duration::from_secs(1));
        assert!(still(&mut film, true) == open);
        assert!(still(&mut film, false) == shut);
        crate::testing::set_motion(false);
        let shut = still(&mut film, false);
        let _ = film.click(view(false), ASIDE);
        let open = still(&mut film, true);
        motion::advance(Duration::from_secs(1));
        assert!(still(&mut film, true) == open);
        assert!(still(&mut film, false) == shut);
        crate::testing::set_motion(true);
        motion::freeze(None);
    }

    /// The keys and the main button are the window's from its first frame.
    #[test]
    fn a_window_hears_the_keys_and_the_mouse_from_its_first_frame() {
        struct Hears;
        impl Widget<Said, Theme, Renderer> for Hears {
            fn size(&self) -> Size<Length> {
                Size::new(Length::Fill, Length::Fill)
            }
            fn layout(
                &mut self,
                _: &mut Tree,
                _: &Renderer,
                limits: &layout::Limits,
            ) -> layout::Node {
                layout::Node::new(limits.max())
            }
            fn update(
                &mut self,
                _: &mut Tree,
                event: &Event,
                _: Layout<'_>,
                _: mouse::Cursor,
                _: &Renderer,
                _: &mut dyn Clipboard,
                shell: &mut Shell<'_, Said>,
                _: &Rectangle,
            ) {
                if matches!(event, Event::Keyboard(_)) {
                    shell.publish(Said::Key);
                }
            }
            fn draw(
                &self,
                _: &Tree,
                _: &mut Renderer,
                _: &Theme,
                _: &renderer::Style,
                _: Layout<'_>,
                _: mouse::Cursor,
                _: &Rectangle,
            ) {
            }
        }
        let keyed = |open: bool| -> Element<'static, Said> {
            presence(open.then(|| Element::new(Hears)), Growth::Window)
        };
        motion::freeze_now();
        for named in [Named::Enter, Named::Escape] {
            let mut film = Film::new(ROOM, 1.0);
            let _ = film.click(keyed(false), ASIDE);
            let event = Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(named),
                modified_key: Key::Named(named),
                physical_key: keyboard::key::Physical::Unidentified(
                    keyboard::key::NativeCode::Unidentified,
                ),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::empty(),
                text: None,
                repeat: false,
            });
            let (said, _) = film.frame(keyed(true), &[event], mouse::Cursor::Unavailable, false);
            assert_eq!(said, [Said::Key], "{named:?}");
        }
        // The main button: at its place before the plate has risen to it.
        let mut film = Film::new(ROOM, 1.0);
        let _ = film.click(view(false), ASIDE);
        let _ = still(&mut film, true);
        let hit = (0..ROOM.height as usize / 6).any(|row| {
            (0..ROOM.width as usize / 12).any(|column| {
                let at = Point::new(column as f32 * 12.0, row as f32 * 6.0);
                film.click(view(true), at) == [Said::Delete]
            })
        });
        assert!(hit, "the main button takes a click in the first frame");
        motion::freeze(None);
    }

    /// The time a frame of a moving window takes to build, lay out and draw.
    #[test]
    #[ignore = "a measure: run by hand in release"]
    fn time_the_frames_of_a_window() {
        motion::freeze_now();
        let mut film = Film::new(ROOM, 1.0);
        let _ = film.click(view(false), ASIDE);
        // A program has loaded its fonts long before a window opens.
        let words = iced::widget::text::<Theme, Renderer>("Words");
        let _ = film.frame::<Said>(words.into(), &[], mouse::Cursor::Unavailable, false);
        println!("the first words: {:?}", film.took);
        let _ = film.click(view(false), ASIDE);
        for time in ["first", "second"] {
            let mut frames = Vec::new();
            for _ in 0..30 {
                motion::advance(Duration::from_millis(16));
                let _ = film.frame(view(true), &[], mouse::Cursor::Unavailable, false);
                frames.push(film.took);
            }
            println!("a window, the {time} time: {frames:?}");
            let _ = film.click(view(true), ASIDE);
            for _ in 0..10 {
                motion::advance(Duration::from_millis(16));
                let _ = film.frame(view(false), &[], mouse::Cursor::Unavailable, false);
                frames.push(film.took);
            }
            // The very first frame bakes the shadow of a window, once in the life of the program.
            let baked = usize::from(time == "first");
            let worst = frames[baked..].iter().max().expect("frames");
            assert!(*worst <= Duration::from_millis(8), "{time}: {worst:?}");
            let _ = film.click(view(false), ASIDE);
        }
        motion::freeze(None);
    }

    /// Pictures of a menu's plate and a window on their way, for the eye.
    #[test]
    #[ignore = "writes pictures: LUMORA_FILM=<folder>"]
    fn write_a_film_of_a_window() {
        let Ok(folder) = std::env::var("LUMORA_FILM") else {
            return;
        };
        motion::freeze_now();
        let mut film = Film::new(ROOM, 1.0);
        let (width, height) = film.pixels();
        let shoot = |film: &mut Film, name: String, open: bool| {
            let rgba = still(film, open);
            let file = std::path::Path::new(&folder).join(format!("window-{name}.png"));
            let frame = crate::testing::Frame {
                width,
                height,
                rgba,
            };
            crate::testing::write_png(&file, &frame).unwrap();
        };
        let _ = film.click(view(false), ASIDE);
        for step in 0..13 {
            shoot(&mut film, format!("a{:03}", step * 40), true);
            motion::advance(Duration::from_millis(40));
        }
        motion::advance(Duration::from_secs(1));
        shoot(&mut film, "b-open".into(), true);
        let _ = film.click(view(true), ASIDE);
        for step in 0..6 {
            shoot(&mut film, format!("c{:03}", step * 20), false);
            motion::advance(Duration::from_millis(20));
        }
        motion::freeze(None);
    }
}
