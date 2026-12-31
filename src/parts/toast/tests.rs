use super::*;
use crate::testing::{self, Film, advance, freeze_now};
use iced::{Point, Rectangle, Size, mouse};

const ROOM: Size = Size::new(500.0, 400.0);

#[derive(Debug, Clone, PartialEq)]
enum Said {
    Gone(u64),
    Undo,
}

fn view(said: Vec<Toast<Said>>) -> Element<'static, Said> {
    toasts(iced::widget::space(), said, Said::Gone).into()
}

/// A frame after `wait` with the mouse at `at`: what was said.
fn after(film: &mut Film, wait: f32, said: &[Toast<Said>], at: mouse::Cursor) -> Vec<Said> {
    advance(Duration::from_secs_f32(wait));
    film.frame(view(said.to_vec()), &[], at, false).0
}

/// Where the parts called `name` are.
fn places(said: &[Toast<Said>], name: &str) -> Vec<Rectangle> {
    let parts = testing::parts(view(said.to_vec()), ROOM);
    let found = parts.iter().filter(|part| part.meaning.name == name);
    found.map(|part| part.bounds).collect()
}

const AWAY: mouse::Cursor = mouse::Cursor::Unavailable;

#[test]
fn it_goes_when_its_time_is_over_and_says_so_once() {
    freeze_now();
    let said = [toast(1, "Copied"), toast(2, "Kept").stays()];
    let mut film = Film::new(ROOM, 1.0);
    assert!(after(&mut film, 0.0, &said, AWAY).is_empty());
    assert!(
        film.wants_frame && !film.moves,
        "one frame, when it is over"
    );
    assert!(after(&mut film, 3.9, &said, AWAY).is_empty());
    assert_eq!(after(&mut film, 0.2, &said, AWAY), [Said::Gone(1)]);
    // The application is slow to take it off, or forgets.
    assert!(after(&mut film, 9.0, &said, AWAY).is_empty());
    assert!(!film.wants_frame, "what stays asks for no frame");
}

#[test]
fn more_to_read_or_to_press_gives_twice_the_time() {
    let plain = toast::<Said>(1, "Copied");
    assert_eq!(plain.life(), Some(PASSING));
    assert_eq!(plain.clone().body("To the board").life(), Some(2 * PASSING));
    assert_eq!(plain.action("Undo", Said::Undo).life(), Some(2 * PASSING));
}

#[test]
fn its_time_stands_while_the_mouse_is_over_the_pile() {
    freeze_now();
    let said = [toast(1, "Copied"), toast(2, "Moved")];
    let over = mouse::Cursor::Available(places(&said, "Copied")[0].center());
    let mut film = Film::new(ROOM, 1.0);
    after(&mut film, 0.0, &said, AWAY);
    after(&mut film, 3.0, &said, AWAY);
    // Over the first one, both stand.
    after(&mut film, 0.0, &said, over);
    assert!(after(&mut film, 60.0, &said, over).is_empty());
    assert!(!film.wants_frame, "nothing goes on under the mouse");
    after(&mut film, 0.0, &said, AWAY);
    assert!(after(&mut film, 0.9, &said, AWAY).is_empty());
    let gone = after(&mut film, 0.2, &said, AWAY);
    assert_eq!(gone, [Said::Gone(1), Said::Gone(2)]);
}

/// So it does while a button in it has the keyboard, and goes on when Tab has left.
#[test]
fn its_time_stands_while_the_keyboard_is_in_it() {
    use crate::testing::touch::{Step, key, live_timed};
    use iced::keyboard::key::Named::{Enter, Tab};
    let page = |(): &()| -> Element<'static, Said> {
        let said = vec![toast(1, "Moved").action("Undo", Said::Undo)];
        let away = crate::parts::word::word("Page").on_press(Said::Gone(9));
        crate::focus::keyboard(toasts(away, said, Said::Gone))
    };
    let says = |steps: &[(f32, Step)]| {
        let timed = steps.iter().cloned();
        let steps: Vec<_> = timed
            .map(|(wait, step)| (Duration::from_secs_f32(wait), step))
            .collect();
        live_timed(&mut (), page, |(), _| {}, ROOM, &steps)
    };
    let at = |named| key(Point::new(1.0, 1.0), named);
    // The page, then "Undo": a minute later it is still there to be pressed.
    let undo = [(0.0, at(Tab)), (0.1, at(Tab)), (60.0, at(Enter))];
    assert_eq!(says(&undo), [Said::Undo, Said::Gone(1)]);
    // A mouse that moves elsewhere meanwhile changes nothing.
    let away = || crate::testing::touch::moved(Point::new(1.0, 1.0));
    let kept = [
        (0.0, at(Tab)),
        (0.1, at(Tab)),
        (30.0, away()),
        (30.0, away()),
    ];
    assert_eq!(says(&kept), []);
    // Round to the page: the time goes on, and the toast with it.
    let left = [
        (0.0, at(Tab)),
        (0.1, at(Tab)),
        (60.0, at(Tab)),
        (0.1, at(Tab)),
        (0.1, at(Tab)),
    ];
    assert_eq!(says(&left), []);
    let mut gone = left[..4].to_vec();
    gone.push((9.0, away()));
    assert_eq!(says(&gone), [Said::Gone(1)]);
}

#[test]
fn those_that_wait_have_not_begun() {
    freeze_now();
    let mut said: Vec<_> = (1..=3).map(|key| toast(key, "Copied")).collect();
    let view = |said: &[Toast<Said>]| -> Element<'static, Said> {
        toasts(iced::widget::space(), said.to_vec(), Said::Gone)
            .most(2)
            .into()
    };
    let mut film = Film::new(ROOM, 1.0);
    film.frame(view(&said), &[], AWAY, false);
    advance(PASSING);
    let gone = film.frame(view(&said), &[], AWAY, false).0;
    assert_eq!(gone, [Said::Gone(1), Said::Gone(2)]);
    said.drain(..2);
    film.frame(view(&said), &[], AWAY, false);
    advance(PASSING / 2);
    assert!(film.frame(view(&said), &[], AWAY, false).0.is_empty());
    advance(PASSING / 2);
    assert_eq!(film.frame(view(&said), &[], AWAY, false).0, [Said::Gone(3)]);
}

#[test]
fn its_cross_and_its_button_close_it() {
    let said = [toast(7, "Deleted").action("Undo", Said::Undo)];
    let mut film = Film::new(ROOM, 1.0);
    let press = places(&said, "Undo")[0].center();
    let heard = film.click(view(said.to_vec()), press);
    assert_eq!(heard, [Said::Undo, Said::Gone(7)]);
    let mut film = Film::new(ROOM, 1.0);
    let close = places(&said, "Close")[0].center();
    assert_eq!(film.click(view(said.to_vec()), close), [Said::Gone(7)]);
}

#[test]
fn the_newest_is_nearest_to_the_edge_and_the_page_is_free_around() {
    let said = [toast(1, "First"), toast(2, "Second")];
    let low = |name| places(&said, name)[0];
    assert!(low("First").y < low("Second").y);
    let edge = low("Second");
    assert!((ROOM.width - edge.x - edge.width - EDGE).abs() < 0.5);
    assert!((ROOM.height - edge.y - edge.height - EDGE).abs() < 0.5);
    let above = toasts(iced::widget::space(), said.to_vec(), Said::Gone).corner(Corner::TopLeft);
    let parts = testing::parts(above.into(), ROOM);
    let place = |name| {
        let part = parts.iter().find(|part| part.meaning.name == name);
        part.expect("a toast").bounds
    };
    assert_eq!(place("Second").position(), Point::new(EDGE, EDGE));
    assert!(place("First").y > place("Second").y);
}

#[test]
fn a_click_beside_the_pile_goes_to_the_page() {
    let page = || {
        iced::widget::mouse_area(iced::widget::space().width(ROOM.width).height(ROOM.height))
            .on_press(Said::Undo)
    };
    let view =
        || -> Element<'static, Said> { toasts(page(), [toast(1, "Copied")], Said::Gone).into() };
    let mut film = Film::new(ROOM, 1.0);
    let heard = film.click(view(), Point::new(20.0, 20.0));
    assert_eq!(heard, [Said::Undo]);
    // And what is under a toast does not hear it.
    let at = places(&[toast(1, "Copied")], "Copied")[0];
    let mut film = Film::new(ROOM, 1.0);
    let heard = film.click(view(), at.center());
    assert!(heard.is_empty(), "{heard:?}");
}
