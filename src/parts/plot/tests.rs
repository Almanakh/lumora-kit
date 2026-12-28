use super::*;
use crate::testing::{self, touch};
use iced::widget::{column, container, scrollable};

#[derive(Debug, Clone, PartialEq)]
enum Said {
    /// Of which point, and its values.
    To(u8, f32, f32),
    Done,
    Back,
    Picked,
    /// The hand is on this point, or off it.
    Hand(u8, bool),
}

/// A screen whose picture is 200 × 100: the field is [`PAD`] on each side.
const ROOM: Size = Size::new(200.0 + 2.0 * PAD, 100.0 + 2.0 * PAD);

fn on_screen(x: f32, y: f32) -> Point {
    Point::new(PAD + x * 200.0, PAD + (1.0 - y) * 100.0)
}

fn point(n: u8, at: Point) -> Handle<'static, Said> {
    Handle::new(at, "Knee", "30 ms")
        .across(at.x, 1.0)
        .up(at.y, 1.0)
        .on_change(move |across, up| Said::To(n, across, up))
        .on_release(Said::Done)
}

fn one(handle: Handle<'static, Said>) -> Element<'static, Said> {
    plot(theme::accent()).handle(handle).into()
}

fn middle() -> Handle<'static, Said> {
    point(0, Point::new(0.5, 0.5))
}

/// The point goes with the hand, in both directions, and the end is one: it is one step of undo.
#[test]
fn a_point_goes_with_the_hand_and_ends_once() {
    let (from, to) = (on_screen(0.5, 0.5), on_screen(0.75, 0.9));
    let said = touch::run(
        one(middle()),
        ROOM,
        &[touch::press(from), touch::moved(to), touch::release(to)],
    );
    let [Said::To(0, across, up), Said::Done] = said[..] else {
        panic!("{said:?}");
    };
    assert!(
        (across - 0.75).abs() < 1e-4 && (up - 0.9).abs() < 1e-4,
        "{said:?}"
    );
    let still = [touch::press(from), touch::release(from)];
    assert_eq!(
        touch::run(one(middle()), ROOM, &still),
        [],
        "a click is no change"
    );
}

/// The value goes by its own reach, not by the picture: half of the width for the whole range is twice as
/// fast. What the point does not turn stays at 0, and Shift makes it ten times finer.
#[test]
fn a_value_goes_by_its_reach() {
    let half = || {
        Handle::new(Point::new(0.5, 0.5), "Knee", "")
            .across(0.2, 0.5)
            .on_change(|across, up| Said::To(0, across, up))
    };
    let (from, to) = (on_screen(0.5, 0.5), on_screen(0.6, 0.9));
    let across = |steps: &[touch::Step]| match touch::run(one(half()), ROOM, steps)[..] {
        [Said::To(0, across, up)] => {
            assert_eq!(up, 0.0);
            across
        }
        ref said => panic!("{said:?}"),
    };
    let plain = across(&[touch::press(from), touch::moved(to), touch::release(to)]);
    assert!((plain - 0.4).abs() < 1e-4, "{plain}");
    let fine = across(&[
        touch::modifiers(from, keyboard::Modifiers::SHIFT),
        touch::press(from),
        touch::moved(to),
    ]);
    assert!((fine - 0.22).abs() < 1e-4, "{fine}");
}

/// Esc is the point's: it says where it was taken, or the place's own word.
#[test]
fn esc_puts_the_values_back() {
    let (from, to) = (on_screen(0.5, 0.5), on_screen(0.75, 0.5));
    let steps = [
        touch::press(from),
        touch::moved(to),
        touch::escape(to, false),
        touch::release(to),
    ];
    let (said, taken) = touch::run_taken(one(middle()), ROOM, &steps);
    assert_eq!(said[1..], [Said::To(0, 0.5, 0.5), Said::Done]);
    assert!(taken[2]);
    let said = touch::run(one(middle().on_cancel(Said::Back)), ROOM, &steps);
    assert_eq!(said[1..], [Said::Back]);
}

/// Of close points the nearest is taken.
#[test]
fn the_nearest_point_is_taken() {
    let two = |a: f32, b: f32| -> Element<'static, Said> {
        plot(theme::accent())
            .handle(point(1, Point::new(a, 0.5)))
            .handle(point(2, Point::new(b, 0.5)))
            .into()
    };
    let taken = |view, x: f32| {
        let (at, to) = (on_screen(x, 0.5), on_screen(x + 0.1, 0.5));
        let said = touch::run(view, ROOM, &[touch::press(at), touch::moved(to)]);
        said.iter()
            .map(|said| match said {
                Said::To(n, ..) => *n,
                _ => 0,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(taken(two(0.50, 0.54), 0.51), [1]);
    assert_eq!(taken(two(0.50, 0.54), 0.53), [2]);
    assert_eq!(taken(two(0.2, 0.3), 0.5), [], "past every point");
}

/// Of points in one place the hand takes the one that can go its way: to the left the first, to any other
/// side the last. The value goes from where it was pressed, and a click changes nothing.
#[test]
fn of_points_in_one_place_the_way_of_the_hand_chooses() {
    let view = || -> Element<'static, Said> {
        let at = Point::new(0.5, 0.5);
        (1..=3)
            .fold(plot(theme::accent()), |screen, n| {
                screen.handle(point(n, at))
            })
            .into()
    };
    let from = on_screen(0.5, 0.5);
    for (n, x, y) in [
        (1, 0.4, 0.5),
        (3, 0.6, 0.5),
        (3, 0.5, 0.7),
        (3, 0.5, 0.3),
        (3, 0.49, 0.3),
    ] {
        let to = on_screen(x, y);
        // The hand shakes first, the other way.
        let shake = from + Vector::new(if n == 1 { 1.0 } else { -1.0 }, 0.0);
        let steps = [
            touch::press(from),
            touch::moved(shake),
            touch::moved(to),
            touch::release(to),
        ];
        let said = touch::run(view(), ROOM, &steps);
        let [Said::To(which, across, up), Said::Done] = said[..] else {
            panic!("{said:?}");
        };
        assert_eq!(which, n, "to {x}, {y}");
        assert!(
            (across - x).abs() < 1e-4 && (up - y).abs() < 1e-4,
            "{said:?}"
        );
    }
    let click = [touch::press(from), touch::release(from)];
    assert_eq!(touch::run(view(), ROOM, &click), []);
}

/// A point that turns nothing up or down does not take a hand that goes there from the one that does.
#[test]
fn of_points_in_one_place_one_that_turns_that_way_is_taken() {
    let from = on_screen(0.5, 0.5);
    let bare = |n: u8| {
        Handle::new(Point::new(0.5, 0.5), "Knee", "30 ms")
            .on_change(move |across, up| Said::To(n, across, up))
            .on_release(Said::Done)
    };
    let view = || -> Element<'static, Said> {
        plot(theme::accent())
            .handle(bare(1).across(0.5, 1.0))
            .handle(bare(2).up(0.5, 1.0))
            .handle(bare(3).across(0.5, 1.0))
            .into()
    };
    for (n, x, y) in [(1, 0.4, 0.5), (3, 0.6, 0.5), (2, 0.5, 0.7), (2, 0.5, 0.3)] {
        let to = on_screen(x, y);
        let steps = [touch::press(from), touch::moved(to), touch::release(to)];
        let said = touch::run(view(), ROOM, &steps);
        let [Said::To(which, ..), Said::Done] = said[..] else {
            panic!("to {x}, {y}: {said:?}");
        };
        assert_eq!(which, n, "to {x}, {y}");
    }
}

/// The point hears the hand at the press and at every end, also when nothing was moved; of points in one
/// place the hand is on one at a time.
#[test]
fn a_point_hears_the_hand_come_and_go() {
    let heard = |n: u8, at: f32| point(n, Point::new(at, 0.5)).on_hold(move |on| Said::Hand(n, on));
    let (from, to) = (on_screen(0.5, 0.5), on_screen(0.75, 0.5));
    let moved = Said::To(0, 0.75, 0.5);
    let (on, off) = (Said::Hand(0, true), Said::Hand(0, false));
    let left = (Event::Window(iced::window::Event::Unfocused), to);
    for (steps, want) in [
        (
            vec![touch::press(from), touch::release(from)],
            vec![on.clone(), off.clone()],
        ),
        (
            vec![touch::press(from), touch::escape(from, false)],
            vec![on.clone(), off.clone()],
        ),
        (
            vec![touch::press(from), touch::moved(to), touch::release(to)],
            vec![on.clone(), moved.clone(), Said::Done, off.clone()],
        ),
        (
            vec![touch::press(from), touch::moved(to), left],
            vec![on, moved, Said::Done, off],
        ),
    ] {
        assert_eq!(touch::run(one(heard(0, 0.5)), ROOM, &steps), want);
    }
    let two: Element<'static, Said> = plot(theme::accent())
        .handle(heard(1, 0.5))
        .handle(heard(2, 0.5))
        .into();
    // The press takes the last of them, and the way to the left is the first one's.
    let to = on_screen(0.4, 0.5);
    let steps = [touch::press(from), touch::moved(to), touch::release(to)];
    let said: Vec<_> = (touch::run(two, ROOM, &steps).into_iter())
        .filter(|said| matches!(said, Said::Hand(..)))
        .collect();
    assert_eq!(
        said,
        [(2, true), (2, false), (1, true), (1, false)].map(|(n, on)| Said::Hand(n, on))
    );
}

/// A held point without words is drawn as it is held, with nothing beside it; its name stays its own.
#[test]
fn a_wordless_point_says_nothing_beside_it() {
    let told = |handle, held| -> Option<String> {
        let screen = plot(theme::accent()).handle(handle);
        screen.told(held).map(|handle| handle.name.clone())
    };
    assert_eq!(told(middle(), Some(0)).as_deref(), Some("Knee"));
    assert_eq!(told(middle().held(), None).as_deref(), Some("Knee"));
    assert_eq!(told(middle(), None), None);
    assert_eq!(told(middle().wordless(), Some(0)), None);
    assert_eq!(told(middle().held().wordless(), None), None);
    let shot = |handle| testing::pixels(one(handle), ROOM, 1.0);
    let bare = shot(middle().held().wordless());
    assert!(bare != shot(middle().held()), "no plate");
    assert!(
        bare != shot(middle()),
        "the point is as large as in the hand"
    );
    let named = testing::parts(one(middle().wordless()), ROOM);
    assert!(named.iter().any(|part| part.meaning.name == "Knee"));
}

/// The right button opens the menu of the nearest point alone.
#[test]
fn the_right_button_opens_the_menu_of_the_point() {
    let entries = || vec![Entry::item("Automate", "", Said::Picked)];
    let view = || {
        let screen: Element<'static, Said> = plot(theme::accent())
            .handle(point(1, Point::new(0.5, 0.5)))
            .handle(point(2, Point::new(0.54, 0.5)).menu(entries()))
            .into();
        // The picture is at the corner of a window with room for the menu.
        container(screen)
            .width(ROOM.width)
            .height(ROOM.height)
            .into()
    };
    let opens = |x: f32| {
        let press = mouse::Event::ButtonPressed(mouse::Button::Right);
        let step = (Event::Mouse(press), on_screen(x, 0.5));
        let steps = [(std::time::Duration::from_millis(500), step)];
        let seen = touch::texts_run(view(), Size::new(400.0, 300.0), &steps);
        seen[0].iter().any(|word| word == "Automate")
    };
    assert!(opens(0.54));
    assert!(!opens(0.51), "the nearest one has no menu");
}

/// In a scrolled panel the point does not jump by the scroll.
#[test]
fn a_scrolled_point_does_not_jump() {
    let screen = plot(theme::accent()).height(ROOM.height).handle(middle());
    let view = scrollable(column![
        space().height(200),
        Element::from(screen),
        space().height(200)
    ]);
    // One notch of the wheel is 60: the point comes up by it.
    let at = on_screen(0.5, 0.5) + Vector::new(0.0, 140.0);
    let to = at + Vector::new(2.0, 0.0);
    let steps = [
        touch::wheel(at, -1.0),
        touch::press(at),
        touch::moved(to),
        touch::release(to),
    ];
    let said = touch::run(view.into(), Size::new(ROOM.width, 300.0), &steps);
    let [Said::To(0, across, up), Said::Done] = said[..] else {
        panic!("{said:?}");
    };
    assert!(
        (across - 0.51).abs() < 1e-3 && (up - 0.5).abs() < 1e-3,
        "{said:?}"
    );
}

/// While a point is held its name and value stand beside it, and leave with the hand.
#[test]
fn a_held_point_says_its_value() {
    let at = on_screen(0.5, 0.5);
    let step = |step| (std::time::Duration::ZERO, step);
    let steps = [step(touch::press(at)), step(touch::release(at))];
    let seen = touch::texts_run(one(middle()), ROOM, &steps);
    let says = |words: &[String]| words.iter().any(|word| word == "Knee 30 ms");
    assert!(says(&seen[0]) && !says(&seen[1]), "{seen:?}");
}

/// The line between two of its points, before the first and past the last.
#[test]
fn a_line_is_known_between_its_points() {
    let line = Line::new([(0.0, 0.0), (0.5, 1.0), (0.5, 0.2), (1.0, 0.2)].map(Point::from));
    for (x, y) in [(-1.0, 0.0), (0.25, 0.5), (0.75, 0.2), (2.0, 0.2)] {
        assert!((line.at(x).unwrap() - y).abs() < 1e-6, "{x}");
    }
    let (been, ahead) = line.split(0.25);
    assert_eq!((been.len(), ahead.len()), (2, 4));
    assert_eq!(been[1], ahead[0]);
    assert_eq!(Line::new([Point::new(f32::NAN, 0.0)]).at(0.5), None);
    // Nothing to draw is no reason to fall.
    let empty: Element<'static, Said> = plot(theme::accent())
        .line(Line::new([]).fill(0.0).running(Some(0.5)))
        .now(Some(0.3))
        .into();
    testing::pixels(empty, ROOM, 1.0);
}

/// How many pixels of a frame differ between two screens.
fn differ(a: Plot<'static, Said>, b: Plot<'static, Said>) -> usize {
    let (a, b) = (
        testing::pixels(a.into(), ROOM, 1.0),
        testing::pixels(b.into(), ROOM, 1.0),
    );
    a.chunks(4).zip(b.chunks(4)).filter(|(a, b)| a != b).count()
}

/// Light is for a line that works now, by Glow: with Glow 0 a lit line is a plain one, and a quiet line
/// has no light at any.
#[test]
fn only_a_lit_line_has_light() {
    let line = || Line::new([(0.0, 0.2), (1.0, 0.8)].map(Point::from));
    let screen = |line: Line, lit| plot(theme::accent()).line(line).lit(lit);
    testing::update(|choice| choice.glow = 100);
    assert!(differ(screen(line(), true), screen(line(), false)) > 200);
    assert_eq!(
        differ(screen(line().quiet(), true), screen(line().quiet(), false)),
        0
    );
    testing::update(|choice| choice.glow = 0);
    assert_eq!(differ(screen(line(), true), screen(line(), false)), 0);
    testing::update(|choice| *choice = testing::Choice::default());
}

/// A screen on a plate has the corners of a card there: its ground is the ground of
/// [`screen`](crate::parts::surface::screen), and nothing of the picture is out on the plate.
#[test]
fn a_rounded_screen_keeps_to_its_corners() {
    const SCALE: f32 = 4.0;
    const PLATE: Color = Color {
        r: 1.0,
        g: 0.0,
        ..Color::WHITE
    };
    let drawn = |screen: Element<'static, Said>| {
        let plate = container(screen).style(|_| container::background(PLATE));
        testing::pixels(plate.into(), ROOM, SCALE)
    };
    let full = || {
        let line = Line::new([(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)].map(Point::from));
        let screen = plot(theme::accent()).rule(0.0).ticks([0.0, 1.0]);
        let screen = screen.line(line.fill(0.0)).now(Some(0.0));
        [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)]
            .into_iter()
            .fold(screen, |screen, at| {
                screen.handle(point(0, Point::from(at)).held())
            })
            .rounded()
    };
    for (name, choice) in testing::themes() {
        testing::update(|now| *now = choice);
        let empty = space().width(ROOM.width).height(ROOM.height);
        let round = drawn(crate::parts::surface::screen(empty));
        let ground = drawn(plot(theme::accent()).rounded().into());
        for (n, (a, b)) in ground.chunks(4).zip(round.chunks(4)).enumerate() {
            let near = a.iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= 64);
            assert!(near, "{name}: {a:?}, not {b:?} at {n}");
        }
        for glow in [0, 100] {
            testing::update(|choice| choice.glow = glow);
            for screen in [full(), full().wide(), full().lit(true)] {
                let out = drawn(screen.into());
                // An edge is a little out where a point touches the arc; light goes a little further.
                let most = if glow == 0 { 20 } else { 40 };
                let far = (out.chunks(4).zip(round.chunks(4)))
                    .filter(|(_, round)| *round == [255, 0, 255, 255])
                    .flat_map(|(out, round)| out.iter().zip(round).map(|(a, b)| a.abs_diff(*b)))
                    .max();
                assert!(far <= Some(most), "{name}, glow {glow}: {far:?} is out");
            }
        }
    }
    testing::update(|choice| *choice = testing::Choice::default());
}
