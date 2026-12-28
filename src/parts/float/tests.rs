use super::*;
use crate::testing::touch;
use iced::widget::{column, container, mouse_area, space, stack};

#[derive(Debug, Clone, PartialEq)]
enum Said {
    Moved(Corner),
    /// The key in the head.
    Key,
    /// A press on what lies under the window, and the wheel there.
    Under,
    Wheel,
    /// The mouse went there, and the button came up there.
    Led,
    Dropped,
}

const PLACE: Size = Size::new(800.0, 600.0);
const SMALL: Size = Size::new(200.0, 100.0);
const AT: Corner = Corner {
    right: 40.0,
    bottom: 20.0,
};
/// The window of [`SMALL`] at [`AT`] stands here.
const X: f32 = 560.0;
const Y: f32 = 480.0;

/// A window with a head 30 high under a field of 10, a key at the left end of the head.
fn window() -> Element<'static, Said> {
    let key = mouse_area(space().width(20).height(30)).on_press(Said::Key);
    let content = column![
        head(container(key).width(Length::Fill)),
        space().height(Length::Fill)
    ];
    container(content)
        .padding(10)
        .width(SMALL.width)
        .height(SMALL.height)
        .into()
}

/// The window over a place that tells of what it hears.
fn placed() -> Element<'static, Said> {
    let under = mouse_area(space().width(Length::Fill).height(Length::Fill))
        .on_press(Said::Under)
        .on_scroll(|_| Said::Wheel);
    stack![under, float(window(), AT, Said::Moved)].into()
}

fn run(steps: &[touch::Step]) -> Vec<Said> {
    touch::run(placed(), PLACE, steps)
}

fn drag(from: Point, to: Point) -> Vec<Said> {
    let half = Point::new((from.x + to.x) / 2.0, (from.y + to.y) / 2.0);
    run(&[
        touch::moved(from),
        touch::press(from),
        touch::moved(half),
        touch::moved(to),
        touch::release(to),
    ])
}

/// The corner stays when the window grows and when the place is resized; with no room the window moves in
/// and comes back with the room.
#[test]
fn the_corner_holds_the_window() {
    let foot = |size: Size, place: Size| {
        let at = AT.stands(size, place);
        (at.x + size.width, at.y + size.height)
    };
    assert_eq!(AT.stands(SMALL, PLACE), Point::new(X, Y));
    assert_eq!(foot(SMALL, PLACE), foot(Size::new(700.0, 400.0), PLACE));
    let low = Size::new(500.0, 300.0);
    assert_eq!(foot(SMALL, low), (460.0, 280.0));
    // No room at the corner: whole inside, at the far edge.
    let wide = Size::new(790.0, 590.0);
    assert_eq!(AT.stands(wide, PLACE), Point::ORIGIN);
    // No room at all: from the left top, where its head is.
    assert_eq!(AT.stands(PLACE, low), Point::ORIGIN);
}

/// The head moves the window, from the top of the window to its foot and from side to side; the place
/// hears once, of the corner it was let go at.
#[test]
fn the_head_moves_it_and_the_place_hears_once() {
    let moved = [Said::Moved(Corner {
        right: 140.0,
        bottom: 70.0,
    })];
    for from in [
        Point::new(X + 100.0, Y + 25.0),
        // The field over the head and at its side.
        Point::new(X + 100.0, Y + 1.0),
        Point::new(X + 1.0, Y + 25.0),
    ] {
        let to = Point::new(from.x - 100.0, from.y - 50.0);
        assert_eq!(drag(from, to), moved, "{from:?}");
    }
}

/// A key in the head is a key, the rest of the window moves nothing, and a click on the head is no move.
#[test]
fn only_the_free_part_of_the_head_is_a_handle() {
    let far = Point::new(300.0, 300.0);
    assert_eq!(drag(Point::new(X + 15.0, Y + 25.0), far), [Said::Key]);
    assert_eq!(drag(Point::new(X + 100.0, Y + 60.0), far), []);
    let head = Point::new(X + 100.0, Y + 25.0);
    assert_eq!(run(&[touch::press(head), touch::release(head)]), []);
}

/// The window does not leave the place, however far the hand goes, and stands under the hand that comes
/// back.
#[test]
fn it_stays_whole_inside() {
    let head = Point::new(X + 100.0, Y + 25.0);
    let gone = Said::Moved(Corner {
        right: 600.0,
        bottom: 500.0,
    });
    assert_eq!(drag(head, Point::new(-900.0, -900.0)), [gone]);
    let back = Point::new(head.x - 10.0, head.y);
    let steps = [
        touch::press(head),
        touch::moved(Point::new(2000.0, 2000.0)),
        touch::moved(back),
        touch::release(back),
    ];
    let near = Said::Moved(Corner { right: 50.0, ..AT });
    assert_eq!(run(&steps), [near]);
}

/// Esc puts the window back and says nothing; it is the window's while the key is down. A program that is
/// left keeps the window where it is.
#[test]
fn esc_puts_it_back_and_a_lost_hold_keeps_it() {
    let head = Point::new(X + 100.0, Y + 25.0);
    let away = Point::new(head.x - 30.0, head.y);
    let steps = [
        touch::press(head),
        touch::moved(away),
        touch::escape(away, false),
        touch::escape(away, true),
        touch::release(away),
    ];
    let (said, taken) = touch::run_taken(placed(), PLACE, &steps);
    assert_eq!(said, []);
    assert!(taken[2] && taken[3], "{taken:?}");
    let steps = [
        touch::press(head),
        touch::moved(away),
        touch::unfocused(away),
    ];
    let kept = Said::Moved(Corner { right: 70.0, ..AT });
    assert_eq!(run(&steps), [kept]);
}

/// Beside the window the mouse is the place's; over it the place hears of nothing.
#[test]
fn it_is_no_hole_and_no_veil() {
    let beside = Point::new(X - 2.0, Y + 60.0);
    let over = Point::new(X + 100.0, Y + 60.0);
    let steps = |at| {
        [
            touch::moved(at),
            touch::press(at),
            touch::release(at),
            touch::wheel(at, 1.0),
        ]
    };
    assert_eq!(run(&steps(beside)), [Said::Under, Said::Wheel]);
    assert_eq!(run(&steps(over)), []);
}

/// What a hand leads over the panels goes on under the window and is let go there; the window hears of the
/// mouse again right after.
#[test]
fn a_hand_from_beside_goes_on_under_it() {
    let view = || -> Element<'static, Said> {
        let under = mouse_area(space().width(Length::Fill).height(Length::Fill))
            .on_press(Said::Under)
            .on_move(|_| Said::Led)
            .on_release(Said::Dropped);
        stack![under, float(window(), AT, Said::Moved)].into()
    };
    let (beside, over) = (
        Point::new(X - 50.0, Y + 60.0),
        Point::new(X + 100.0, Y + 60.0),
    );
    let key = Point::new(X + 15.0, Y + 25.0);
    let steps = [
        touch::press(beside),
        touch::moved(over),
        touch::release(over),
        touch::moved(Point::new(over.x + 1.0, over.y)),
        touch::press(key),
    ];
    let said = touch::run(view(), PLACE, &steps);
    // The place hears of the mouse at the press as well.
    use Said::{Dropped, Key, Led, Under};
    assert_eq!(said, [Led, Under, Led, Dropped, Key]);
    // With no hand at work nothing under the window sees the mouse.
    assert_eq!(touch::run(view(), PLACE, &[touch::moved(over)]), []);
}
