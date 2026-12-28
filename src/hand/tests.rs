//! Every part held by the mouse, asked the same questions: whose Esc is, what it puts back, what
//! Shift does on the way, and when the hand is gone. A new part that is dragged joins [`parts`].

use iced::keyboard::Modifiers;
use iced::widget::container;
use iced::{Color, Element, Length, Point, Size};

use crate::parts::{fader, knob, slider};
use crate::testing::touch::{
    Step, escape, modifiers, moved, press, release, run, run_taken, unfocused,
};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Set(f32),
    Done,
    Back,
}

const ROOM: Size = Size::new(200.0, 200.0);
const MIDDLE: Point = Point::new(100.0, 100.0);
/// Up and to the right: a knob, a fader and a slider all go up.
const NEAR: Point = Point::new(120.0, 80.0);
const FAR: Point = Point::new(160.0, 40.0);
const START: f32 = 0.3;

/// The parts under test at [`START`], each in the middle of the window; `cancel` — the place gave
/// a message of its own for Esc.
fn parts(cancel: bool) -> Vec<(&'static str, Element<'static, Msg>)> {
    let mut knob = knob::knob(START, Color::WHITE)
        .on_change(Msg::Set)
        .on_release(Msg::Done);
    let mut fader = fader::fader(START, Color::WHITE)
        .on_change(Msg::Set)
        .on_release(Msg::Done);
    // A step the start does not stand on: what comes back is the value, not the nearest step.
    let mut slider = slider::slider(START, Color::WHITE)
        .step(0.25)
        .on_change(Msg::Set)
        .on_release(Msg::Done);
    if cancel {
        knob = knob.on_cancel(Msg::Back);
        fader = fader.on_cancel(Msg::Back);
        slider = slider.on_cancel(Msg::Back);
    }
    [
        ("knob", Element::from(knob)),
        ("fader", fader.into()),
        ("slider", slider.into()),
    ]
    .into_iter()
    .map(|(name, part)| (name, container(part).center(Length::Fill).into()))
    .collect()
}

/// A place that said nothing about Esc: the part takes the key, puts back the value the drag began
/// from and ends the gesture itself; the mouse that goes on and lets go says nothing more.
#[test]
fn escape_is_the_parts_and_puts_the_value_back() {
    let steps = [
        press(MIDDLE),
        moved(NEAR),
        moved(FAR),
        escape(FAR, false),
        moved(NEAR),
        release(NEAR),
    ];
    for (name, view) in parts(false) {
        let (got, taken) = run_taken(view, ROOM, &steps);
        assert!(taken[3], "{name}: Esc does not go on to the window");
        assert_eq!(
            got[got.len() - 2..],
            [Msg::Set(START), Msg::Done],
            "{name}: {got:?}"
        );
        let ends = got.iter().filter(|message| **message == Msg::Done).count();
        assert_eq!(ends, 1, "{name}: one gesture, one end: {got:?}");
    }
}

/// A place with a message of its own for Esc hears only that message.
#[test]
fn a_place_with_its_own_cancel_hears_only_that() {
    let steps = [
        press(MIDDLE),
        moved(FAR),
        escape(FAR, false),
        moved(NEAR),
        release(NEAR),
    ];
    for (name, view) in parts(true) {
        let got = run(view, ROOM, &steps);
        assert_eq!(got.last(), Some(&Msg::Back), "{name}: {got:?}");
        assert!(!got.contains(&Msg::Done), "{name}: {got:?}");
    }
}

/// Esc held down comes again and again: only the first one cancels the drag, and none of the rest
/// reaches the window. Pressed anew, the key is not the part's.
#[test]
fn a_held_escape_does_not_reach_the_window() {
    let steps = [
        press(MIDDLE),
        moved(FAR),
        escape(FAR, false),
        escape(FAR, true),
        escape(FAR, true),
        escape(FAR, true),
    ];
    for (name, view) in parts(false) {
        let (_, taken) = run_taken(view, ROOM, &steps);
        assert_eq!(taken[2..], [true; 4], "{name}");
    }
}

/// Nothing is held: Esc goes on to the window.
#[test]
fn escape_without_a_drag_goes_on() {
    for (name, view) in parts(false) {
        let (got, taken) = run_taken(view, ROOM, &[moved(MIDDLE), escape(MIDDLE, false)]);
        assert_eq!((got.len(), taken[1]), (0, false), "{name}");
    }
}

/// Esc pressed before the mouse moved: the key is the part's, and nothing has changed to tell of.
#[test]
fn escape_before_any_move_says_nothing() {
    for (name, view) in parts(false).into_iter().take(2) {
        let (got, taken) = run_taken(view, ROOM, &[press(MIDDLE), escape(MIDDLE, false)]);
        assert_eq!((got.len(), taken[1]), (0, true), "{name}: {got:?}");
    }
}

/// The window is left with the button down, so the button comes up elsewhere: the gesture ends where
/// it was, and the mouse that is back without a button moves nothing.
#[test]
fn a_lost_mouse_ends_the_gesture_where_it_was() {
    let steps: [Step; 5] = [
        press(MIDDLE),
        moved(NEAR),
        unfocused(NEAR),
        moved(FAR),
        release(FAR),
    ];
    for (name, view) in parts(false) {
        let got = run(view, ROOM, &steps);
        assert_eq!(got.last(), Some(&Msg::Done), "{name}: {got:?}");
        assert_eq!(got.len(), 2, "{name}: one value and one end: {got:?}");
    }
}

/// A button that goes down while the part is held: its release was lost. The old gesture ends, and
/// the press elsewhere does not drag the part along.
#[test]
fn a_second_press_ends_a_gesture_whose_release_was_lost() {
    let corner = Point::new(2.0, 2.0);
    let steps = [
        press(MIDDLE),
        moved(NEAR),
        press(corner),
        moved(FAR),
        release(FAR),
    ];
    for (name, view) in parts(false) {
        let got = run(view, ROOM, &steps);
        assert_eq!(got.last(), Some(&Msg::Done), "{name}: {got:?}");
        assert_eq!(got.len(), 2, "{name}: one value and one end: {got:?}");
    }
}

/// Shift and Ctrl make the way from here on ten times finer, pressed or let go in the middle of a
/// drag; the way already gone stays as it was.
#[test]
fn a_fine_key_changes_only_the_way_ahead() {
    let at = |up: f32| Point::new(100.0, 100.0 - up);
    for key in [Modifiers::SHIFT, Modifiers::CTRL] {
        let steps = [
            press(MIDDLE),
            moved(at(30.0)),
            modifiers(at(30.0), key),
            moved(at(31.0)),
            moved(at(60.0)),
            modifiers(at(60.0), Modifiers::empty()),
            moved(at(61.0)),
            release(at(61.0)),
        ];
        // Only the parts with a fine way of their own.
        for (name, view) in parts(false).into_iter().take(2) {
            let got = run(view, ROOM, &steps);
            let values: Vec<f32> = got
                .iter()
                .filter_map(|message| match message {
                    Msg::Set(value) => Some(*value),
                    _ => None,
                })
                .collect();
            let one = (values[0] - START) / 30.0;
            let way = [30.0, 30.1, 33.0, 34.0].map(|points| START + one * points);
            assert_eq!(values.len(), way.len(), "{name} {key:?}: {got:?}");
            for (value, expected) in values.iter().zip(way) {
                assert!(
                    (value - expected).abs() < 1e-4,
                    "{name} {key:?}: {values:?}, not {way:?}"
                );
            }
        }
    }
}
