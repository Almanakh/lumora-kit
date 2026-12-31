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
    Wheel(u8),
    Twice(u8),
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

fn marked(n: u8, at: Point, mark: Mark) -> Handle<'static, Said> {
    point(n, at)
        .mark(mark)
        .on_wheel(move |_| Said::Wheel(n))
        .on_double(Said::Twice(n))
}

/// The wheel over a point is the point's, unless a key gives it to the parent; past the point it is nobody's.
/// The second press of a double click is a word of its own and takes no hold.
#[test]
fn a_point_hears_the_wheel_and_a_double_click() {
    let view = || one(marked(1, Point::new(0.5, 0.5), Mark::new(theme::accent())));
    let (at, far) = (on_screen(0.5, 0.5), on_screen(0.7, 0.5));
    let shift = touch::modifiers(at, keyboard::Modifiers::SHIFT);
    let turned = |steps: &[touch::Step]| touch::run_taken(view(), ROOM, steps);
    assert_eq!(
        turned(&[touch::wheel(at, 1.0)]),
        (vec![Said::Wheel(1)], vec![true])
    );
    assert_eq!(turned(&[touch::wheel(far, 1.0)]), (vec![], vec![false]));
    assert_eq!(
        turned(&[shift, touch::wheel(at, 1.0)]),
        (vec![], vec![false, false])
    );
    let twice = [
        touch::press(at),
        touch::release(at),
        touch::press(at),
        touch::moved(far),
        touch::release(far),
    ];
    assert_eq!(touch::run(view(), ROOM, &twice), [Said::Twice(1)]);
}

/// A square mark does not lie under a round one: it stands beside it, on the side it is on, and each is taken
/// where it is drawn. Away from the round ones it stands in its own place; so does a round one always. On a
/// screen narrower than a mark there is nowhere to stand, and that is no reason to fall.
#[test]
fn a_square_mark_stands_beside_a_round_one() {
    let mark = || Mark::new(theme::accent());
    let both = |x: f32| {
        plot(theme::accent())
            .handle(marked(0, Point::new(x, 0.5), mark().square()))
            .handle(marked(1, Point::new(0.5, 0.5), mark().number("1")))
    };
    for (x, side) in [(0.47, -1.0), (0.53, 1.0), (0.5, -1.0)] {
        let screen = both(x);
        let [square, round] = [0, 1].map(|n| screen.dot(&screen.handles[n], ROOM));
        assert_eq!(round, on_screen(0.5, 0.5));
        assert!(
            (square.distance(round) - APART).abs() < 1e-3,
            "{x}: {square:?}"
        );
        assert_eq!((square.x - round.x).signum(), side, "{x}");
        assert_eq!(screen.hit(ROOM, square), Some(0));
        assert_eq!(screen.hit(ROOM, round), Some(1));
    }
    let away = both(0.2);
    assert_eq!(away.dot(&away.handles[0], ROOM), on_screen(0.2, 0.5));
    for width in [1.0, SQUARE, 3.0 * SQUARE] {
        testing::pixels(both(0.47).into(), Size::new(width, 40.0), 1.0);
    }
}

/// The chosen point lies over the others and is the one taken where two stand as near. That is only how they
/// lie: the hand holds a point by its place among them, and choosing one under the hand moves none.
#[test]
fn the_chosen_mark_is_over_the_others() {
    let mark = || Mark::new(theme::accent());
    let place = Point::new(0.5, 0.5);
    for (chosen, order) in [(0, [1, 2, 0]), (1, [0, 2, 1]), (2, [0, 1, 2])] {
        let screen = (0..3).fold(plot(theme::accent()), |screen, n| {
            screen.handle(marked(n, place, mark().chosen(n == chosen)))
        });
        assert_eq!(screen.over(), order);
        assert_eq!(
            screen.hit(ROOM, on_screen(0.5, 0.5)),
            Some(usize::from(chosen))
        );
    }
}

/// The words of the scale are in the upper row, whole inside the screen, each before the next hairline; those
/// with no room are not there at all.
#[test]
fn the_words_of_the_scale_are_whole_in_the_upper_row() {
    let words = |room: Size| {
        let screen: Plot<'static, Said> = plot(theme::accent())
            .top("+18")
            .tick(0.25, "100")
            .tick(0.5, "1k")
            .tick(0.95, "10k");
        let ((), drawn) = crate::canvas::recording(|| {
            testing::pixels(screen.wide().into(), room, 1.0);
        });
        (drawn.into_iter())
            .filter_map(|drawn| match drawn.what {
                crate::canvas::What::Label { words, cut, .. } => {
                    let (place, canvas) = (drawn.place, drawn.canvas);
                    assert!(!cut && place.is_within(&canvas), "{words}: {place:?}");
                    assert!(place.y < SPACE_1, "{words}: {place:?}");
                    Some(words)
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        words(Size::new(400.0, 40.0)),
        ["+18", "100", "1k"],
        "10k has no room"
    );
    assert_eq!(words(Size::new(800.0, 40.0)), ["+18", "100", "1k", "10k"]);
    assert_eq!(words(Size::new(60.0, 40.0)), ["1k"]);
}

/// The number reads over the colour of its mark and over the ground of a hollow one, in every theme; it is
/// inside the circle with a point to spare (a figure is about 0.73 of its size high).
#[test]
fn the_number_of_a_mark_reads_and_fits() {
    for theme in testing::Theme::EVERY {
        testing::update(|choice| choice.theme = theme);
        let inks = Inks::of(theme::accent());
        for n in 0..8 {
            let ink = seen(theme::series(n));
            for (hollow, ground) in [(false, ink), (true, inks.ground)] {
                let reads = ink::contrast(number_ink(ink, inks.ground, hollow), ground);
                assert!(reads >= TEXT_MIN, "{theme:?} {n}, hollow {hollow}: {reads}");
            }
        }
    }
    testing::update(|choice| *choice = testing::Choice::default());
    let face = Face::new(crate::standard::text(TEXT_XS), FontKind::Bold);
    for number in ["1", "2", "3", "4", "8"] {
        let wide = measure::measured(number, face);
        let corner = (wide / 2.0).hypot(0.73 * face.size / 2.0);
        assert!(corner <= MARK - 1.0, "{number}: {corner}");
    }
}

/// The words that a picture drew on a screen of `room`, and where.
fn words_of(screen: Plot<'static, Said>, room: Size) -> Vec<(String, Rectangle)> {
    let ((), drawn) = crate::canvas::recording(|| {
        testing::pixels(screen.into(), room, 1.0);
    });
    (drawn.into_iter())
        .filter_map(|drawn| match drawn.what {
            crate::canvas::What::Label { words, cut, .. } => {
                let (place, canvas) = (drawn.place, drawn.canvas);
                assert!(!cut && place.is_within(&canvas), "{words}: {place:?}");
                Some((words, place))
            }
            _ => None,
        })
        .collect()
}

/// The words of the levels stand in a column of their own: each at its height, whole inside the screen, and the
/// picture ends before them. Those that would cover others are not there.
#[test]
fn no_line_enters_the_column_of_the_levels() {
    let screen = || -> Plot<'static, Said> {
        plot(theme::accent())
            .level(1.0, "GR")
            .level(0.5, "\u{2212}12")
            .level(0.0, "In")
    };
    let size = Size::new(200.0, 100.0);
    let area = screen().area(size);
    let words = words_of(screen(), size);
    let [(_, top), (_, middle), (_, low)] = &words[..] else {
        panic!("{words:?}");
    };
    for place in [top, middle, low] {
        assert!(place.x >= area.x + area.width, "{place:?} in {area:?}");
    }
    assert!((middle.center_y() - area.center_y()).abs() < 0.01);
    assert!(top.y < middle.y && middle.y < low.y);
    let near = words_of(screen().level(0.52, "over"), size);
    assert_eq!(near.len(), 3, "{near:?}");
    let plain: Plot<'static, Said> = plot(theme::accent()).rule(0.5);
    assert_eq!(
        plain.area(size).width,
        size.width - 2.0 * PAD,
        "no column without words"
    );
}

/// The words of a guide are at its top on the side that has room, and the words of the scale give way to them.
#[test]
fn the_words_of_a_guide_come_before_the_scale() {
    let words = |at: f32| {
        let screen = plot(theme::accent())
            .tick(0.0, "0")
            .tick(0.5, "1 s")
            .guide(at, "2.40 s");
        words_of(screen, Size::new(200.0, 60.0))
    };
    let x = |at: f32| PAD + at * (200.0 - 2.0 * PAD);
    let said = words(0.7);
    let names: Vec<&str> = said.iter().map(|(words, _)| words.as_str()).collect();
    assert_eq!(names, ["2.40 s", "0", "1 s"]);
    assert!(said[0].1.x > x(0.7), "{said:?}");
    let said = words(0.95);
    assert!(said[0].1.x + said[0].1.width < x(0.95), "{said:?}");
    let said = words(0.52);
    assert_eq!(said.len(), 2, "«1 s» would lie under the guide: {said:?}");
}

/// With a row of their own the words are over all the lines, wherever those go.
#[test]
fn a_head_is_of_the_words_alone() {
    let size = Size::new(200.0, 60.0);
    let screen = || plot::<Said>(theme::accent()).head().top("Out");
    let words = words_of(screen(), size);
    let area = screen().area(size);
    assert!(
        words[0].1.y + words[0].1.height <= area.y + 0.01,
        "{words:?}"
    );
    assert_eq!(area.y + area.height, size.height - PAD);
}

/// A dashed line is its line with gaps, and a dotted one has less ink still; neither has light.
#[test]
fn a_line_to_compare_with_is_broken() {
    let along = || Line::new([(0.0, 0.5), (1.0, 0.5)].map(Point::from)).quiet();
    let empty = || plot(theme::accent()).height(40.0);
    let [solid, dashed, dotted] = [along(), along().dashed(), along().dotted()]
        .map(|line| differ(empty(), empty().line(line)));
    assert!(
        solid > dashed && dashed > 0 && dotted > 0,
        "{solid} {dashed} {dotted}"
    );
    let main = || Line::new([(0.0, 0.5), (1.0, 0.5)].map(Point::from)).dashed();
    assert_eq!(
        differ(empty().line(main()), empty().line(main()).lit(true)),
        0
    );
}

/// Stems stand on their base, up and down, and nothing joins them.
#[test]
fn stems_stand_on_their_base() {
    let size = ROOM;
    let points = [(0.25, 1.0), (0.75, 0.0)].map(Point::from);
    let screen: Element<'static, Said> = (plot(theme::accent()))
        .line(Line::new(points).stems(0.5))
        .into();
    let pixels = testing::pixels(screen, size, 1.0);
    let ink = |at: Point| {
        let n = (at.y as usize * size.width as usize + at.x as usize) * 4;
        pixels[n..n + 4].to_vec()
    };
    let ground = ink(on_screen(0.5, 0.5));
    for (x, there, not) in [(0.25, 0.8, 0.2), (0.75, 0.2, 0.8)] {
        assert_ne!(ink(on_screen(x, there)), ground, "{x}");
        assert_eq!(ink(on_screen(x, not)), ground, "{x}");
    }
}

/// Whatever the lines and the width of the screen, a name is nearest to its own line, stands on no word and no
/// guide, and the names come together or not at all.
#[test]
fn a_name_is_read_with_its_own_line() {
    let falls = |to: f32| {
        Line::new([(0.05, 1.0), (to.min(1.0), (1.0 - 1.0 / to).max(0.0))].map(Point::from))
    };
    let (mut both, mut none) = (0, 0);
    for width in [150.0, 180.0, 220.0, 260.0, 320.0, 420.0] {
        let size = Size::new(width, 112.0);
        for (short, long) in [
            (0.5, 0.7),
            (0.25, 0.8),
            (0.4, 0.5),
            (0.2, 1.3),
            (0.7, 0.3),
            (0.06, 0.07),
        ] {
            let ends = [0.85, short, long];
            let screen = |named: bool| {
                let name = |line: Line, name| if named { line.named(name) } else { line };
                plot::<Said>(theme::accent())
                    .head()
                    .guide(0.85, "2.40 s")
                    .line(falls(ends[0]).fill(0.0))
                    .line(name(falls(ends[1]).quiet().dashed(), "highs"))
                    .line(name(falls(ends[2]).quiet().dotted(), "lows"))
            };
            let words = words_of(screen(true), size);
            let case = format!("{width}: {short}, {long}: {words:?}");
            let names = &words[1..];
            assert_ne!(names.len(), 1, "{case}");
            both += usize::from(names.len() == 2);
            none += usize::from(names.is_empty());
            let area = screen(false).area(size);
            let way = |end: f32| names::dense(falls(end).points.iter().map(|at| placed(area, *at)));
            let away = |end: f32, place: Rectangle| {
                (way(end).iter())
                    .map(|at| place.distance(*at))
                    .fold(f32::INFINITY, f32::min)
            };
            for (name, place) in names {
                let own = if name == "highs" { short } else { long };
                for other in ends.into_iter().filter(|end| *end != own) {
                    assert!(away(own, *place) < away(other, *place), "{case}: {name}");
                }
                assert!(!words[0].1.intersects(place), "{case}: {name}");
            }
            if let [(_, a), (_, b)] = names {
                assert!(!a.intersects(b), "{case}");
            }
        }
    }
    assert!(both > 15, "the names are there where there is room: {both}");
    assert!(none > 0, "and not where the lines are too short");
}

/// Switched off, a picture is itself nearer to its ground: every ink of it, and no light.
#[test]
fn a_picture_of_what_is_off_goes_toward_the_ground() {
    for theme in testing::Theme::EVERY {
        testing::update(|choice| choice.theme = theme);
        let on = Inks::of(theme::accent());
        let off = on.disabled(true);
        assert_eq!(off.ground, on.ground);
        for (on, off) in [
            (on.line, off.line),
            (on.words, off.words),
            (on.quiet, off.quiet),
            (on.dot, off.dot),
        ] {
            let [was, now] =
                [on, off].map(|ink| ink::contrast(ink, Inks::of(theme::accent()).ground));
            assert!(now < was && now > 1.0, "{theme:?}: {was} to {now}");
        }
    }
    testing::update(|choice| *choice = testing::Choice::default());
    let off = |lit| {
        let line = Line::new([(0.0, 0.5), (1.0, 0.5)].map(Point::from));
        plot(theme::accent())
            .height(40.0)
            .line(line)
            .lit(lit)
            .disabled(true)
    };
    assert_eq!(differ(off(false), off(true)), 0);
}

/// iced prepares the words of a ready drawing once and cuts them by the place they were seen in: a
/// screen that was half in sight and then whole has all its words still.
#[test]
fn a_screen_that_comes_in_sight_has_its_words_on_wgpu() {
    let _turn = testing::gpu_turn("wgpu");
    let last = |heights: &[f32]| {
        let mut film = testing::Film::new(TALL, 1.0).on("wgpu")?;
        let mut frames = heights.iter().map(|height| {
            let view: Element<'_, Said> = scrollable(worded()).height(*height).into();
            film.frame(view, &[], iced::mouse::Cursor::Unavailable, true)
                .1
        });
        frames.by_ref().last()
    };
    let Some(whole) = last(&[TALL.height]) else {
        eprintln!("SKIPPED: no graphics card");
        return;
    };
    assert!(last(&[40.0, TALL.height]).expect("wgpu") == whole);
}

const TALL: Size = Size::new(300.0, 120.0);

fn worded() -> Plot<'static, Said> {
    let screen = plot(theme::accent()).height(TALL.height);
    screen
        .level(0.2, "low")
        .level(0.8, "high")
        .guide(0.5, "mid")
}

/// The same without a graphics card: more in sight is a new drawing, and as much or less is not.
#[test]
fn more_in_sight_is_drawn_anew() {
    let part = Screen {
        plot: worded(),
        spots: Vec::new(),
    };
    let (mut kept, state) = (Kept::default(), State::default());
    let renderer = testing::renderer("tiny-skia").expect("tiny-skia without a window");
    let made = [40.0, 40.0, 120.0, 60.0].map(|height| {
        let seen = Rectangle::with_size(Size::new(TALL.width, height));
        let made = std::cell::Cell::new(false);
        let drawing = part.drawing(&state, Rectangle::with_size(TALL));
        let (_, ready) = kept.ready(drawing, seen);
        let _ = ready.draw(&renderer, TALL, |_| made.set(true));
        made.get()
    });
    assert_eq!(made, [true, false, true, false]);
}

/// A screen that moves with its panel is not drawn anew: as much of it is in sight as before.
#[test]
fn a_screen_that_moves_is_as_much_in_sight() {
    let window = Rectangle::with_size(Size::new(1920.0, 1080.0));
    let at = |y: f32| in_sight(Rectangle::new(Point::new(0.3, y), TALL), window);
    let whole = Rectangle::with_size(TALL);
    for step in 0..800 {
        assert_eq!(at(step as f32 * 1.07), whole);
    }
    assert!(at(-20.0).is_within(&whole) && !whole.is_within(&at(-20.0)));
    assert_eq!(at(-200.0), Rectangle::default());
}
