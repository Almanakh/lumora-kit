#![allow(
    clippy::disallowed_methods,
    reason = "the colours of the measured pages"
)]

use super::*;
use crate::measured::compare;

const FROM: (f32, f32) = (0.0, 0.0);
const TO: (f32, f32) = (1.0, 100.0);

fn two() -> Keyframes<f32> {
    keyframes([FROM, TO])
}

fn three() -> Keyframes<f32> {
    keyframes([FROM, (0.3, 80.0), TO])
}

fn ms(count: u64) -> Duration {
    Duration::from_millis(count)
}

fn rules() -> Vec<(&'static str, Keyframes<f32>)> {
    let second = || two().lasts(ms(1000));
    let long = || three().lasts(ms(1000));
    let short = || three().lasts(ms(400));
    let steps = |count, jump| second().ease(Ease::Steps(count, jump));
    let endless = || {
        three()
            .lasts(ms(300))
            .ease(Ease::LINEAR)
            .repeat(Repeat::Forever)
    };
    vec![
        (
            "from { width: 0 } to { width: 100px } | 1000ms linear",
            second().ease(Ease::LINEAR),
        ),
        ("from { width: 0 } to { width: 100px } | 1000ms", second()),
        (
            "from { width: 0 } to { width: 100px } | 1000ms ease-in-out",
            second().ease(Ease::EASE_IN_OUT),
        ),
        (
            "from { width: 0 } to { width: 100px } | 1000ms cubic-bezier(0.3, 1.6, 0.5, 1)",
            second().ease(Ease::Curve([0.3, 1.6, 0.5, 1.0])),
        ),
        (
            "from { width: 0 } to { width: 100px } | 1000ms linear(0, 0.2, 0.9 40%, 1)",
            second().ease(Ease::Points(vec![
                (0.0, 0.0),
                (0.2, 0.2),
                (0.4, 0.9),
                (1.0, 1.0),
            ])),
        ),
        (
            "from { width: 0 } to { width: 100px } | 1000ms steps(4)",
            steps(4, Jump::End),
        ),
        (
            "from { width: 0 } to { width: 100px } | 1000ms steps(4, start) 225ms both",
            steps(4, Jump::Start).delay(ms(225)).fill(Fill::Both),
        ),
        (
            "from { width: 0 } to { width: 100px } | 1000ms steps(4, start) 225ms reverse both",
            (steps(4, Jump::Start).delay(ms(225)).fill(Fill::Both)).direction(Direction::Reverse),
        ),
        (
            "from { width: 0 } to { width: 100px } | 1000ms steps(4, jump-none)",
            steps(4, Jump::None),
        ),
        (
            "from { width: 0 } to { width: 100px } | 1000ms steps(4, jump-both)",
            steps(4, Jump::Both),
        ),
        (
            "50% { width: 100px } | 1000ms linear",
            keyframes([(0.5, 100.0)]).lasts(ms(1000)).ease(Ease::LINEAR),
        ),
        (
            "20% { width: 60px } 40% { width: 100px; animation-timing-function: steps(2) } | 1000ms linear",
            keyframes([
                frame(0.2, 60.0),
                frame(0.4, 100.0).ease(Ease::Steps(2, Jump::End)),
            ])
            .lasts(ms(1000))
            .ease(Ease::LINEAR),
        ),
        (
            "from { width: 0 } 30% { width: 80px } to { width: 100px } | 1000ms ease 300ms",
            long().delay(ms(300)),
        ),
        (
            "from { width: 0 } 30% { width: 80px } to { width: 100px } | 1000ms ease 300ms forwards",
            long().delay(ms(300)).fill(Fill::Forwards),
        ),
        (
            "from { width: 0 } 30% { width: 80px } to { width: 100px } | 1000ms ease 300ms backwards",
            long().delay(ms(300)).fill(Fill::Backwards),
        ),
        (
            "from { width: 0 } 30% { width: 80px } to { width: 100px } | 1000ms ease -300ms both",
            long().skip(ms(300)).fill(Fill::Both),
        ),
        (
            "from { width: 0 } 30% { width: 80px } to { width: 100px } | 600ms ease reverse both",
            (three().lasts(ms(600)).fill(Fill::Both)).direction(Direction::Reverse),
        ),
        (
            "from { width: 0 } 30% { width: 80px } to { width: 100px } | 400ms ease 3 alternate both",
            (short().repeat(Repeat::Times(3.0)).fill(Fill::Both)).direction(Direction::Alternate),
        ),
        (
            "from { width: 0 } 30% { width: 80px } to { width: 100px } | 400ms ease 2 alternate forwards",
            (short().repeat(Repeat::Times(2.0)).fill(Fill::Forwards))
                .direction(Direction::Alternate),
        ),
        (
            "from { width: 0 } 30% { width: 80px } to { width: 100px } | 400ms ease 2 alternate-reverse forwards",
            (short().repeat(Repeat::Times(2.0)).fill(Fill::Forwards))
                .direction(Direction::AlternateReverse),
        ),
        (
            "from { width: 0 } 30% { width: 80px } to { width: 100px } | 400ms ease 2.5 forwards",
            short().repeat(Repeat::Times(2.5)).fill(Fill::Forwards),
        ),
        (
            "from { width: 0 } 30% { width: 80px } to { width: 100px } | 400ms ease 0 forwards",
            short().repeat(Repeat::Times(0.0)).fill(Fill::Forwards),
        ),
        (
            "from { width: 0 } 30% { width: 80px } to { width: 100px } | 300ms linear infinite",
            endless(),
        ),
        (
            "from { width: 0 } 30% { width: 80px } to { width: 100px } | 300ms linear infinite alternate",
            endless().direction(Direction::Alternate),
        ),
        (
            "from { width: 0 } to { width: 100px } | 0ms linear both",
            two().ease(Ease::LINEAR).fill(Fill::Both),
        ),
    ]
}

#[test]
fn every_moment_is_as_in_a_browser() {
    compare("animation", &rules(), |frames, numbers| {
        for (at, theirs) in numbers.split(' ').enumerate() {
            let moment = ms(50 * at as u64);
            let theirs: f32 = theirs.parse().expect("a number");
            let ours = frames.value(moment, &40.0);
            // A browser keeps widths in 64ths of a point.
            if (ours - theirs).abs() > 0.05 {
                return Err(format!("{theirs} at {moment:?}, here {ours}"));
            }
        }
        Ok(())
    });
}

/// A window with a [`Play`] in it: what its view was given last, and what it said.
struct Stage {
    film: crate::testing::Film,
    seen: std::rc::Rc<std::cell::Cell<f32>>,
    said: Vec<&'static str>,
}

impl Stage {
    fn new() -> Self {
        motion::freeze_now();
        Self {
            film: crate::testing::Film::new(Size::new(40.0, 20.0), 1.0),
            seen: std::rc::Rc::default(),
            said: Vec::new(),
        }
    }

    /// `after` the last frame there is another, of the view with `play` made from the table.
    fn frame(
        &mut self,
        after: u64,
        frames: Keyframes<f32>,
        play: impl FnOnce(Play<'static, f32, &'static str>) -> Play<'static, f32, &'static str>,
    ) -> f32 {
        motion::advance(ms(after));
        let seen = self.seen.clone();
        let run = super::play(frames, 40.0, move |value| {
            seen.set(value);
            iced::widget::space().width(value).into()
        });
        let away = iced::mouse::Cursor::Unavailable;
        let said = self.film.frame(play(run).into(), &[], away, false).0;
        self.said.extend(said);
        self.seen.get()
    }
}

#[test]
fn it_runs_by_itself_and_asks_for_no_frame_when_it_is_over() {
    let table = || two().lasts(ms(100)).ease(Ease::LINEAR).fill(Fill::Forwards);
    let mut stage = Stage::new();
    // The time begins with the first frame, however long the window took to come to it.
    assert_eq!(stage.frame(500, table(), |play| play.on_end("over")), 0.0);
    assert!(stage.film.moves);
    assert_eq!(stage.frame(25, table(), |play| play.on_end("over")), 25.0);
    // In a pause the time does not go, and nobody asks for frames.
    assert_eq!(stage.frame(25, table(), |play| play.paused(true)), 25.0);
    assert!(!stage.film.moves);
    assert_eq!(stage.frame(900, table(), |play| play.on_end("over")), 25.0);
    assert_eq!(stage.frame(50, table(), |play| play.on_end("over")), 75.0);
    assert!(stage.said.is_empty());
    assert_eq!(stage.frame(50, table(), |play| play.on_end("over")), 100.0);
    assert_eq!(stage.said, ["over"]);
    stage.frame(50, table(), |play| play.on_end("over"));
    assert!(!stage.film.moves);
    assert_eq!(stage.said, ["over"], "the end is said once");
    // Another name begins it anew.
    assert_eq!(stage.frame(50, table(), |play| play.name(1)), 0.0);
    assert!(stage.film.moves);
    motion::freeze(None);
}

#[test]
fn with_reduced_motion_it_is_at_its_end_and_an_endless_one_is_not_there() {
    crate::testing::set_motion(false);
    let ends = || two().lasts(ms(100)).fill(Fill::Forwards);
    let mut stage = Stage::new();
    assert_eq!(stage.frame(0, ends(), |play| play.on_end("over")), 100.0);
    stage.frame(20, ends(), |play| play.on_end("over"));
    assert_eq!(stage.said, ["over"]);
    assert!(!stage.film.moves);
    let mut stage = Stage::new();
    let endless = two().lasts(ms(100)).repeat(Repeat::Forever);
    assert_eq!(stage.frame(30, endless, |play| play), 40.0);
    assert!(!stage.film.moves);
    crate::testing::set_motion(true);
    motion::freeze(None);
}

#[test]
fn values_of_every_kind_go_together() {
    let from = (Color::BLACK, Point::new(0.0, 10.0), [1.0, 2.0]);
    let to = (Color::WHITE, Point::new(10.0, 0.0), [3.0, 0.0]);
    let (color, place, numbers) = from.tween(&to, 0.5);
    assert_eq!(color, Color::from_rgb(0.5, 0.5, 0.5));
    assert_eq!(place, Point::new(5.0, 5.0));
    assert_eq!(numbers, [2.0, 1.0]);
    let once = keyframes([(0.0, 0.0), (1.0, 1.0)])
        .lasts(ms(100))
        .delay(ms(20));
    assert_eq!(once.length(), Some(ms(120)));
    assert!(once.running(ms(119)) && !once.running(ms(120)));
    assert_eq!(once.repeat(Repeat::Forever).length(), None);
}
