use iced::{Color, Element, Point, Size, mouse};
use std::time::Duration;

use super::{Follow, Of};
use crate::motion;
use crate::parts::{fader::fader, knob::knob, slider};
use crate::testing::Film;

const ROOM: Size = Size::new(120.0, 60.0);
const COLOUR: Color = Color::WHITE;
const FRAME: Duration = Duration::from_millis(8);

type Part = fn(f32, &'static str) -> Element<'static, f32>;

const PARTS: [(&str, Part); 3] = [
    ("knob", |value, name| {
        knob(value, COLOUR).name(name).on_change(|v| v).into()
    }),
    ("fader", |value, name| {
        fader(value, COLOUR).name(name).on_change(|v| v).into()
    }),
    ("slider", |value, name| {
        slider::slider(value, COLOUR)
            .name(name)
            .on_change(|v| v)
            .into()
    }),
];

/// A frame of a part with this value, and whether it asks for the next one.
fn frame(film: &mut Film, part: Part, value: f32, name: &'static str) -> (Vec<u8>, bool) {
    let (_, pixels) = film.frame(part(value, name), &[], mouse::Cursor::Unavailable, true);
    (pixels, film.wants_frame)
}

/// The same part as a window draws it that has just been made: nothing in it is on its way.
fn still(part: Part, value: f32) -> Vec<u8> {
    let mut film = Film::new(ROOM, 1.0);
    let _ = frame(&mut film, part, value, "Level");
    frame(&mut film, part, value, "Level").0
}

/// A value that came from elsewhere is gone to: the part is between the two for a while, asks for
/// frames until it is there, and then stands and asks for no more.
#[test]
fn a_value_from_elsewhere_is_gone_to() {
    for (name, part) in PARTS {
        motion::freeze_now();
        let (from, to) = (still(part, 0.2), still(part, 0.8));
        let mut film = Film::new(ROOM, 1.0);
        let (first, asks) = frame(&mut film, part, 0.2, "Level");
        assert!(first == from && !asks, "{name}: at once when it appears");
        let mut ways = 0;
        loop {
            let (now, asks) = frame(&mut film, part, 0.8, "Level");
            if !asks {
                assert!(now == to, "{name}: there");
                break;
            }
            assert!(now != to, "{name}: still on its way");
            assert!(ways == 0 || now != from, "{name}: it has set off");
            ways += 1;
            motion::advance(FRAME);
        }
        assert_eq!(ways, 7, "{name}: 50 ms of frames");
        motion::freeze(None);
    }
}

/// The hand on the part itself is not waited for: a drag, a wheel, a value set back by a double click.
#[test]
fn under_the_mouse_it_is_there_at_once() {
    use iced::Event::Mouse;
    use iced::mouse::{Button, Event};
    let at = Point::new(16.0, 12.0);
    let moved = Point::new(24.0, 2.0);
    let drag = [
        vec![Mouse(Event::ButtonPressed(Button::Left))],
        vec![Mouse(Event::CursorMoved { position: moved })],
    ];
    let wheel = [vec![Mouse(Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
    })]];
    for (name, part) in PARTS {
        for (what, events) in [("drag", &drag[..]), ("wheel", &wheel[..])] {
            motion::freeze_now();
            let mut film = Film::new(ROOM, 1.0);
            let mut value = 0.2;
            let _ = frame(&mut film, part, value, "Level");
            for events in events {
                let to = if matches!(events[0], Mouse(Event::CursorMoved { .. })) {
                    moved
                } else {
                    at
                };
                let cursor = mouse::Cursor::Available(to);
                let (said, _) = film.frame(part(value, "Level"), events, cursor, false);
                value = said.last().copied().unwrap_or(value);
            }
            assert!((value - 0.2).abs() > 0.01, "{name}, {what}: {value}");
            let cursor = mouse::Cursor::Available(moved);
            let mut shown = || film.frame(part(value, "Level"), &[], cursor, true).1;
            let now = shown();
            motion::advance(Duration::from_secs(1));
            // The number above the part goes out in the meantime; there is none here.
            assert!(now == shown(), "{name}, {what}: under the hand");
            motion::freeze(None);
        }
    }
}

/// Another thing in the same place has nothing to go from, and without motion nothing goes at all.
#[test]
fn another_thing_and_no_motion_are_there_at_once() {
    for (name, part) in PARTS {
        let to = still(part, 0.8);
        let mut film = Film::new(ROOM, 1.0);
        let _ = frame(&mut film, part, 0.2, "Level");
        let (now, asks) = frame(&mut film, part, 0.8, "Pan");
        assert!(now == to && !asks, "{name}: another thing");
        crate::testing::update(|choice| choice.reduced_motion = true);
        let _ = frame(&mut film, part, 0.2, "Pan");
        let (now, asks) = frame(&mut film, part, 0.8, "Pan");
        assert!(now == to && !asks, "{name}: no motion");
        crate::testing::update(|choice| choice.reduced_motion = false);
    }
}

/// A turning hand on a controller, a step of 128 every 10 or 30 ms, on a screen of 60 or 120 frames a
/// second: the part never goes back and never stands while the hand turns, and it comes to the last
/// value and asks for no more.
#[test]
fn the_steps_of_a_controller_are_one_way() {
    for (rate, every) in [(60.0, 10.0), (60.0, 30.0), (120.0, 10.0), (120.0, 30.0)] {
        motion::freeze_now();
        let frame = 1000.0 / rate;
        let mut follow = Follow::still(OF, 0.0);
        let mut places = Vec::new();
        let last = 40.0;
        let frames = ((last * every + 200.0) / frame) as usize;
        for n in 0..frames {
            let step = (n as f32 * frame / every).floor().min(last) / 128.0;
            let asks = redraw(&mut follow, step, false, 300.0);
            places.push(follow.shown(step));
            assert!(n + 1 < frames || !asks, "it stands and asks for frames");
            motion::advance(Duration::from_secs_f32(frame / 1000.0));
        }
        motion::freeze(None);
        assert_eq!(places.last(), Some(&(last / 128.0)));
        let way: Vec<f32> = places.windows(2).map(|w| w[1] - w[0]).collect();
        // Past the first steps, before the last one.
        let turning = (3.0 * every / frame) as usize + 1..(last * every / frame) as usize;
        let even = frame / every / 128.0;
        for step in &way[turning] {
            assert!(*step > 0.0, "{rate} Hz, {every} ms: it stands or goes back");
            assert!(
                *step < 2.0 * even,
                "{rate} Hz, {every} ms: it leaps, {step}"
            );
        }
    }
}

/// A value that is another one on every frame, for ten seconds: the part is behind it by the length of
/// the way and never by more, slow or fast.
#[test]
fn a_value_that_never_rests_does_not_run_away() {
    for rate in [60.0, 120.0] {
        for speed in [0.05_f32, 1.0] {
            motion::freeze_now();
            let mut follow = Follow::still(OF, 0.0);
            for n in 0..(10.0 * rate) as usize {
                let value = n as f32 / rate * speed;
                redraw(&mut follow, value, false, 300.0);
                let behind = (value - follow.shown(value)) / speed;
                assert!(
                    (-1e-3..0.052).contains(&behind),
                    "{rate} Hz: {behind} s behind"
                );
                motion::advance(Duration::from_secs_f32(1.0 / rate));
            }
            motion::freeze(None);
        }
    }
}

const OF: Of<'static> = (None, Some("Level"), COLOUR, true);

/// A frame of the window for `follow`: whether it asks for another one.
fn redraw(follow: &mut Follow, value: f32, at_once: bool, points: f32) -> bool {
    let mut messages = Vec::<f32>::new();
    let mut shell = iced::advanced::Shell::new(&mut messages);
    follow.redraw(OF, value, at_once, points, &mut shell);
    shell.redraw_request() == iced::window::RedrawRequest::NextFrame
}

/// Taken by a hand on its way, or with nothing between its values, it is at the value itself; a way
/// shorter than half a pixel takes no frames.
#[test]
fn what_is_not_gone_to() {
    motion::freeze_now();
    let mut follow = Follow::still(OF, 0.0);
    assert!(redraw(&mut follow, 0.8, false, 100.0), "on its way");
    motion::advance(FRAME);
    assert!(follow.shown(0.8) < 0.5);
    assert!(
        !redraw(&mut follow, 0.8, true, 100.0),
        "a hand has taken it"
    );
    assert_eq!(follow.shown(0.8), 0.8);
    assert!(!redraw(&mut follow, 0.804, false, 100.0), "0.4 of a pixel");
    assert_eq!(follow.shown(0.804), 0.804);
    // The answer to the hand is there at once, a late one of the sound is gone to.
    follow.said();
    assert!(!redraw(&mut follow, 0.5, false, 100.0), "the hand's own");
    motion::advance(Duration::from_millis(60));
    assert!(redraw(&mut follow, 0.4, false, 100.0), "an answer later");
    let stepped: [fn(f32) -> Element<'static, f32>; 5] = [
        |value| knob(value, COLOUR).stepped(true).into(),
        |value| fader(value, COLOUR).stepped(true).into(),
        |value| knob(value, COLOUR).steps(5).into(),
        |value| fader(value, COLOUR).steps(5).into(),
        |value| slider::slider(value, COLOUR).step(0.2).into(),
    ];
    for part in stepped {
        let mut film = Film::new(ROOM, 1.0);
        for value in [0.2, 0.8] {
            let _ = film.frame(part(value), &[], mouse::Cursor::Unavailable, false);
            assert!(!film.wants_frame, "nothing between two steps");
        }
    }
    motion::freeze(None);
}
