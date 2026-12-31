#![allow(clippy::disallowed_methods, reason = "a test names its own colours")]

use super::*;
use crate::testing::{self, Film, touch};
use iced::widget::{column, scrollable, space};

#[derive(Debug, Clone, PartialEq)]
enum Said {
    Left,
    Right,
    Under,
}

const ROOM: Size = Size::new(1536.0, 800.0);

/// A body with one button under everything, so whatever a key does not take is seen.
fn body() -> Element<'static, Said> {
    iced::widget::mouse_area(space().width(Length::Fill).height(Length::Fill))
        .on_press(Said::Under)
        .into()
}

fn keyed(content: Element<'static, Said>) -> Element<'static, Said> {
    over(
        content,
        key(Slide::still(false), Said::Left),
        key(Slide::still(true), Said::Right),
    )
}

fn click(content: Element<'static, Said>, at: Point) -> Vec<Said> {
    touch::run(
        keyed(content),
        ROOM,
        &[touch::moved(at), touch::press(at), touch::release(at)],
    )
}

/// The key takes the press from the very edge of the window to twelve points of it, ninety up and down
/// from its middle; a point further is the window's.
#[test]
fn the_edge_takes_the_press_and_nothing_past_it() {
    let half = CATCH / 2.0;
    for (edge, inner, past, says) in [
        (0.0, 11.5, 12.5, Said::Left),
        (1535.5, 1524.5, 1523.5, Said::Right),
    ] {
        for (x, y, takes) in [
            (edge, 400.0, true),
            (inner, 400.0, true),
            (edge, 401.0 - half, true),
            (edge, 399.0 + half, true),
            (past, 400.0, false),
            (edge, 399.0 - half, false),
            (edge, 401.0 + half, false),
        ] {
            let said = click(body(), Point::new(x, y));
            let want = if takes { says.clone() } else { Said::Under };
            assert_eq!(said, [want], "{x} {y}");
        }
    }
}

/// A clip brought to the edge and let go there opens nothing, and the key does not show meanwhile: the
/// frame is the one without a mouse.
#[test]
fn a_hand_that_carries_something_meets_no_key() {
    for x in [5.0, 1531.0] {
        let (clip, edge) = (Point::new(600.0, 400.0), Point::new(x, 400.0));
        let said = touch::run(
            keyed(body()),
            ROOM,
            &[
                touch::moved(clip),
                touch::press(clip),
                touch::moved(edge),
                touch::release(edge),
            ],
        );
        assert_eq!(said, [Said::Under], "{x}");
        let steps = [touch::moved(clip), touch::press(clip), touch::moved(edge)];
        assert_eq!(after(&steps), after(&[touch::moved(clip)]), "{x}: no plate");
        assert_ne!(after(&[touch::moved(edge)]), after(&[touch::moved(clip)]));
    }
}

/// The last frame after `steps`, its motions done.
fn after(steps: &[touch::Step]) -> Vec<u8> {
    let mut film = Film::new(ROOM, 1.0);
    testing::freeze_now();
    let mut last = Vec::new();
    for (events, cursor) in steps {
        let cursor = iced::mouse::Cursor::Available(*cursor);
        let _ = film.frame(keyed(body()), std::slice::from_ref(events), cursor, false);
        testing::advance(std::time::Duration::from_secs(1));
        last = film.frame(keyed(body()), &[], cursor, true).1;
    }
    testing::freeze(None);
    last
}

/// A press let go past the key does nothing.
#[test]
fn a_press_let_go_elsewhere_opens_nothing() {
    let (on, off) = (Point::new(4.0, 400.0), Point::new(300.0, 400.0));
    let steps = [
        touch::moved(on),
        touch::press(on),
        touch::moved(off),
        touch::release(off),
    ];
    assert_eq!(touch::run(keyed(body()), ROOM, &steps), []);
}

/// The wheel over a key turns what stands beside it, a panel that begins past the key too.
#[test]
fn the_wheel_is_not_the_keys() {
    for x in [2.0, 1534.0] {
        let at = Point::new(x, 400.0);
        let panel = iced::widget::mouse_area(space().width(Length::Fill).height(Length::Fill))
            .on_scroll(|_| Said::Under);
        let under = iced::widget::container(panel).padding([0.0, DEEP]);
        let wheel = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
        });
        let said = touch::run(keyed(under.into()), ROOM, &[touch::moved(at), (wheel, at)]);
        assert_eq!(said, [Said::Under], "{x}");
    }
}

/// Wherever the seam between two panels is, and a second one under it, the place of the keys ends eight
/// points from it and is as high as ever while there is room for it.
#[test]
fn the_keys_keep_off_every_seam() {
    for height in [560.0, 800.0, 1300.0] {
        let mut whole = 0;
        for seam in 0..height as u32 {
            for lower in [None, Some(height - 240.0), Some(height - 38.0)] {
                let mut seams = vec![(seam as f32, seam as f32 + 4.0)];
                seams.extend(lower.map(|top| (top, top + 4.0)));
                let place = Place::find(height, &seams);
                let (top, bottom) = (
                    place.middle - place.high / 2.0,
                    place.middle + place.high / 2.0,
                );
                assert!(top >= -0.01 && bottom <= height + 0.01, "{seam}: {place:?}");
                for (from, to) in seams {
                    assert!(
                        bottom <= from - CLEAR + 0.01 || top >= to + CLEAR - 0.01,
                        "{height}, seam {seam}: {place:?}"
                    );
                }
                whole += u32::from(place.high == CATCH);
            }
        }
        assert!(whole > 0, "{height}");
    }
    assert_eq!(Place::find(800.0, &[]).middle, 400.0);
    assert_eq!(Place::find(800.0, &[(300.0, 304.0)]).middle, 402.0);
}

/// Both keys step aside together: a seam found in the content moves the two.
#[test]
fn both_keys_step_aside_together() {
    let split = || -> Element<'static, Said> {
        column![
            container(body()).height(400.0),
            seam(space().width(Length::Fill).height(4.0)),
            body()
        ]
        .into()
    };
    for (x, says) in [(2.0, Said::Left), (1534.0, Said::Right)] {
        assert_eq!(click(split(), Point::new(x, 402.0)), [], "the seam itself");
        // The nearest side: over the seam the place ends eight points from it.
        assert_eq!(click(split(), Point::new(x, 390.0)), [says], "{x}");
        assert_eq!(click(split(), Point::new(x, 420.0)), [Said::Under], "{x}");
    }
}

/// A scroll bar in the frame at the right edge keeps its place: the key has the outer five points, and
/// no arrow lies on the bar at rest.
#[test]
fn a_scroll_bar_keeps_its_place() {
    let long = |high: f32| -> Element<'static, Said> {
        container(
            scrollable(container(body()).height(high))
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .padding(iced::Padding::ZERO.right(9.0))
        .into()
    };
    let arrow = |content: Element<'static, Said>| {
        let rgba = testing::pixels(keyed(content), ROOM, 1.0);
        let at = |x: usize, y: usize| rgba[(y * ROOM.width as usize + x) * 4];
        let ground = at(1300, 400);
        (380..420).any(|y| (1528..1536).any(|x| at(x, y) != ground))
    };
    assert!(arrow(long(100.0)), "a short one has no bar");
    assert!(!arrow(long(3000.0)), "a long one has");
    assert_eq!(
        click(long(3000.0), Point::new(1533.0, 400.0)),
        [Said::Right]
    );
    assert_eq!(click(long(3000.0), Point::new(1529.0, 400.0)), []);
    assert_eq!(click(long(100.0), Point::new(1529.0, 400.0)), [Said::Right]);
}

/// At rest the arrow is a graphic of 3 : 1 on the panels of the kit's samples.
#[test]
fn the_pale_arrow_is_seen() {
    for (name, choice) in testing::themes() {
        testing::update(|now| *now = choice);
        let ground = testing::with(|look| look.materials.raise);
        let ink = crate::state::over(motion::fade(crate::theme::text(), PALE), ground);
        let ratio = crate::ink::fit::contrast(ink, ground);
        assert!(ratio >= 3.0, "{name}: {ratio:.2}");
    }
    testing::update(|now| *now = testing::Choice::default());
}

/// The arrow turns with the edge of its panel and has no clock of its own: a panel that is there at
/// once has its arrow turned at once.
#[test]
fn the_arrow_turns_with_the_panel() {
    let shot = |film: &mut Film, slide: Slide| {
        let keys = [(); 2].map(|()| key(slide, Said::Left));
        let [left, right] = keys;
        film.frame(
            over(body(), left, right),
            &[],
            mouse::Cursor::Unavailable,
            true,
        )
        .1
    };
    let mut film = Film::new(ROOM, 1.0);
    let shut = shot(&mut film, Slide::still(false));
    let open = shot(&mut film, Slide::still(true));
    assert_ne!(shut, open);
    let anew = shot(&mut Film::new(ROOM, 1.0), Slide::still(true));
    assert_eq!(open, anew, "the first frame is the last one");
}

/// With the keyboard on, a key is a stop, it is drawn when it has the focus, and Enter presses it.
#[test]
fn the_keyboard_presses_a_key() {
    use iced::keyboard::key::Named;
    let away = Point::new(700.0, 100.0);
    let tab = || touch::key(away, Named::Tab);
    let enter = || touch::key(away, Named::Enter);
    let page = || crate::focus::keyboard(keyed(body()));
    assert_eq!(
        touch::run(page(), ROOM, &[tab(), enter(), tab(), enter()]),
        [Said::Left, Said::Right]
    );
    assert_eq!(touch::run(keyed(body()), ROOM, &[tab(), enter()]), []);
}
