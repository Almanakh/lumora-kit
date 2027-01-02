//! Tests of the menu: what the keys do with a list, where a long list opens, and a menu in a
//! window with the mouse and the keys.

use iced::keyboard::{self, Key, Location, Modifiers, key::Named};
use iced::widget::container;
use iced::{Element, Event, Length, Point, Size};

use super::entry::{
    Kind, centered_offset, current_of, first_of, is_long, item_h, kinds_of, step_of, width,
    width_for,
};
use super::{Entry, context_entries, dropdown};
use crate::testing::touch::{Step, live, moved, press, release, run, run_taken};

fn key(named: Named) -> Step {
    (
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(named),
            modified_key: Key::Named(named),
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat: false,
        }),
        Point::new(20.0, 12.0),
    )
}

fn items(n: usize) -> Vec<Entry<usize>> {
    (0..n)
        .map(|i| Entry::item(format!("Item {i}"), "", i))
        .collect()
}

/// A dropdown with a header 120 × 24 at the top left of a window of 400 × 300.
fn window(entries: Vec<Entry<usize>>) -> Element<'static, usize> {
    let header: Element<'static, usize> = container(iced::widget::text("Header"))
        .width(120)
        .height(24)
        .into();
    container(dropdown(header, entries).id("menu"))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Left)
        .align_y(iced::alignment::Vertical::Top)
        .into()
}

const ROOM: Size = Size::new(400.0, 300.0);
const HEADER: Point = Point::new(20.0, 12.0);

fn press_right(at: Point) -> Step {
    use iced::mouse;
    let press = mouse::Event::ButtonPressed(mouse::Button::Right);
    (Event::Mouse(press), at)
}

/// The point of the middle of the row `k` of a plain menu opened under the header: the box starts at
/// the bottom of the header, with `BOX_PAD[0]` before the first row.
fn row(k: usize) -> Point {
    Point::new(
        40.0,
        24.0 + super::entry::BOX_PAD[0] + (k as f32 + 0.5) * item_h(),
    )
}

#[test]
fn the_keys_pass_what_cannot_be_used() {
    let entries = vec![
        Entry::group("Caption"),
        Entry::item("A", "", 0),
        Entry::item("B", "", 1).disabled(true),
        Entry::Rule,
        Entry::item("C", "", 2),
    ];
    let kinds = kinds_of(&entries);
    assert_eq!(first_of(&kinds), Some(1));
    assert_eq!(step_of(&kinds, Some(1), true), Some(4), "B is passed");
    assert_eq!(step_of(&kinds, Some(4), true), Some(1), "round the list");
    assert_eq!(step_of(&kinds, Some(1), false), Some(4), "and back");
    assert_eq!(
        step_of(&kinds, None, false),
        Some(4),
        "up from nothing is the last"
    );
    assert!(!is_long(&kinds));
}

#[test]
fn a_long_list_opens_at_its_only_tick() {
    let mut entries = items(20);
    assert_eq!(current_of(&entries), None, "no tick, no current");
    entries[7] = Entry::check("Item 7", "", true, 7);
    assert_eq!(current_of(&entries), Some(7));
    entries[9] = Entry::check("Item 9", "", true, 9);
    assert_eq!(current_of(&entries), None, "two ticks are no value");
    // A short list is seen whole: no current.
    let mut short = items(5);
    short[2] = Entry::check("Item 2", "", true, 2);
    assert_eq!(current_of(&short), None);
}

#[test]
fn the_current_row_goes_to_the_middle_and_the_ends_stay_pressed() {
    let (view, content) = (item_h() * 12.0, item_h() * 40.0);
    assert_eq!(centered_offset(0.0, view, content), 0.0);
    assert_eq!(
        centered_offset(item_h() * 20.0, view, content),
        item_h() * 15.0
    );
    assert_eq!(
        centered_offset(item_h() * 39.0, view, content),
        content - view,
        "at the end"
    );
}

#[test]
fn a_menu_is_as_wide_as_its_words_and_never_narrower_than_the_least() {
    let short = items(2);
    assert_eq!(width(&short), crate::standard::MENU_MIN_W);
    let long = vec![Entry::item(
        "A label that is much longer than the least menu",
        "Ctrl+Shift+K",
        0,
    )];
    assert!(width(&long) > crate::standard::MENU_MIN_W);
    assert_eq!(
        width_for(&short, 300.0),
        300.0,
        "a field wider than the least"
    );
    assert!(
        width_for(
            &[Entry::item("A", "", 0).icon(crate::icon::Icon::CHECK)],
            0.0
        ) > width_for(&[Entry::item("A", "", 0)], 0.0),
        "the column of icons takes room"
    );
}

#[test]
fn a_press_on_an_item_gives_its_message_and_closes_the_menu() {
    let steps = [
        moved(HEADER),
        press(HEADER),
        release(HEADER),
        moved(row(1)),
        press(row(1)),
        release(row(1)),
        // Closed: the same place now holds nothing.
        press(row(2)),
        release(row(2)),
    ];
    assert_eq!(run(window(items(4)), ROOM, &steps), vec![1]);
}

/// A closed menu builds no rows: the mouse over the header, a frame drawn — nothing; the box is built
/// when the menu opens, and an item is taken from it (a window of many menus paid for all
/// their rows in every frame).
#[test]
fn a_closed_menu_builds_no_rows() {
    let built = || super::widget::BUILT.with(std::cell::Cell::get);
    let before = built();
    assert!(run(window(items(40)), ROOM, &[moved(HEADER)]).is_empty());
    assert_eq!(built(), before, "a closed menu built its box");
    let steps = [
        moved(HEADER),
        press(HEADER),
        release(HEADER),
        moved(row(1)),
        press(row(1)),
        release(row(1)),
    ];
    assert_eq!(run(window(items(40)), ROOM, &steps), vec![1]);
    assert_eq!(built(), before + 1, "the open menu is built once");
}

/// The entries of a menu of the right button are asked for when it opens, not in every frame: the
/// menu itself, that of a sound's head and that of a device.
#[test]
fn the_entries_of_a_menu_are_made_when_it_opens() {
    use crate::parts::{device, sound_head};
    use std::cell::Cell;
    thread_local! {
        static MADE: Cell<usize> = const { Cell::new(0) };
    }
    fn entries() -> Vec<Entry<usize>> {
        MADE.set(MADE.get() + 1);
        items(3)
    }
    fn check(name: &str, view: impl Fn() -> Element<'static, usize>) {
        let at = Point::new(120.0, 20.0);
        let first = Point::new(
            at.x + 20.0,
            at.y + super::entry::BOX_PAD[0] + item_h() / 2.0,
        );
        MADE.set(0);
        let _ = run(view(), ROOM, &[moved(at), press(at), release(at)]);
        assert_eq!(MADE.get(), 0, "{name}: closed");
        let steps = [
            moved(at),
            press_right(at),
            moved(first),
            press(first),
            release(first),
        ];
        assert_eq!(run(view(), ROOM, &steps), [0], "{name}");
        assert_eq!(MADE.get(), 1, "{name}: open");
    }
    check("menu", || {
        let place = container("Kick").width(Length::Fill).height(48.0);
        super::context_later(place, entries).into()
    });
    check("head", || {
        sound_head::named("Kick").menu_later(entries).into()
    });
    check("device", || {
        device::device("Synth", device::Level::Shut)
            .menu_later(entries)
            .into()
    });
}

/// A list of five hundred items builds the rows near the seen ones and no more, wherever it is
/// scrolled; the row under the mouse is the one that is taken.
#[test]
fn a_menu_of_five_hundred_builds_the_rows_that_are_seen() {
    let rows = || super::entry::ROWS_BUILT.with(std::cell::Cell::get);
    let view = || window(items(500));
    let over = iced::mouse::Cursor::Available(row(2));
    crate::motion::freeze_now();
    let mut film = crate::testing::Film::new(Size::new(400.0, 400.0), 1.0);
    let _ = film.click(view(), HEADER);
    let _ = film.frame(view(), &[], over, false);
    let before = rows();
    let _ = film.frame(view(), &[], over, false);
    assert!(rows() > before, "the list is a long one");
    let whole = 3 * super::MAX_ROWS + 2;
    assert!(rows() - before <= whole, "{} rows", rows() - before);
    // To the end by the wheel, a step at a time: a frame builds what it shows.
    let wheel = |y: f32| {
        Event::Mouse(iced::mouse::Event::WheelScrolled {
            delta: iced::mouse::ScrollDelta::Pixels { x: 0.0, y },
        })
    };
    for _ in 0..40 {
        let _ = film.frame(view(), &[wheel(-item_h() * 20.0)], over, false);
    }
    let moved = [moved(row(11)).0];
    let last = iced::mouse::Cursor::Available(row(11));
    let _ = film.frame(view(), &moved, last, false);
    let taken = film.click(view(), row(11));
    crate::motion::freeze(None);
    assert_eq!(taken, vec![499], "the last row at the end of the list");
}

/// A long list of one choice opens at its value: the row in the middle is there in the first frame,
/// and the keys go from it, round the end of the list too.
#[test]
fn a_long_list_opens_at_its_value_with_the_rows_there() {
    let view = |tick: usize| -> Element<'static, usize> {
        let mut entries = items(500);
        entries[tick] = Entry::check(format!("Item {tick}"), "", true, tick);
        let header = container(iced::widget::text("Header"))
            .width(120)
            .height(24);
        container(dropdown(header, entries).one_choice())
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    };
    let open = [moved(HEADER), press(HEADER), release(HEADER)];
    let room = Size::new(400.0, 400.0);
    // The middle of the list: five whole rows stand above the value.
    let mut steps = open.to_vec();
    steps.extend([moved(row(5)), press(row(5)), release(row(5))]);
    assert_eq!(run(view(250), room, &steps), vec![250]);
    // The keys: down from the last row is the first one, up from it is the last again.
    let mut steps = open.to_vec();
    steps.extend([key(Named::ArrowDown), key(Named::Enter)]);
    assert_eq!(run(view(499), room, &steps), vec![0]);
    let mut steps = open.to_vec();
    steps.extend([key(Named::ArrowDown), key(Named::ArrowUp)]);
    steps.extend([moved(row(11)), press(row(11)), release(row(11))]);
    assert_eq!(run(view(499), room, &steps), vec![499]);
}

/// The height a row is counted with before it is built is the height it has: a scroll to a row far
/// down comes to that row.
#[test]
fn a_row_is_as_tall_as_it_is_counted() {
    let entries = || {
        vec![
            Entry::item("Item", "Ctrl+K", 0),
            Entry::Gap,
            Entry::Rule,
            Entry::group("Group"),
            Entry::sub("More", items(2)),
        ]
    };
    let lead = super::entry::Lead::of(&entries());
    for wraps in [false, true] {
        for (at, entry) in entries().into_iter().enumerate() {
            let counted = super::entry::row_h(&entry, wraps);
            let row = super::entry::entry_row(entry, at, lead, wraps, false);
            let row = container(row).width(200).id("row");
            let tall = crate::testing::Film::new(ROOM, 1.0)
                .bounds_of(row.into(), &iced::advanced::widget::Id::new("row"))
                .expect("the row")
                .height;
            assert_eq!(tall, counted, "the row {at}, wraps: {wraps}");
        }
    }
}

#[test]
fn an_item_that_cannot_be_used_gives_nothing() {
    let entries = vec![
        Entry::item("A", "", 0),
        Entry::item("B", "", 1).disabled(true),
    ];
    let steps = [
        moved(HEADER),
        press(HEADER),
        release(HEADER),
        moved(row(1)),
        press(row(1)),
        release(row(1)),
    ];
    assert!(run(window(entries), ROOM, &steps).is_empty());
}

#[test]
fn a_press_outside_closes_the_menu_and_gives_nothing() {
    let outside = Point::new(300.0, 250.0);
    let steps = [
        moved(HEADER),
        press(HEADER),
        release(HEADER),
        press(outside),
        release(outside),
        press(row(0)),
        release(row(0)),
    ];
    assert!(run(window(items(3)), ROOM, &steps).is_empty());
}

#[test]
fn the_keys_choose_and_take_an_item() {
    let entries = vec![
        Entry::item("A", "", 0).disabled(true),
        Entry::item("B", "", 1),
        Entry::item("C", "", 2),
    ];
    let steps = [
        moved(HEADER),
        press(HEADER),
        release(HEADER),
        key(Named::ArrowDown),
        key(Named::ArrowDown),
        key(Named::Enter),
    ];
    assert_eq!(
        run(window(entries), ROOM, &steps),
        vec![2],
        "A is passed, B then C"
    );
}

#[test]
fn escape_closes_the_menu_without_a_message() {
    let steps = [
        moved(HEADER),
        press(HEADER),
        release(HEADER),
        key(Named::ArrowDown),
        key(Named::Escape),
        key(Named::Enter),
    ];
    assert!(run(window(items(3)), ROOM, &steps).is_empty());
}

#[test]
fn the_right_button_opens_a_context_menu_at_the_mouse() {
    let content: Element<'static, usize> = container(iced::widget::text("Area"))
        .width(Length::Fill)
        .height(Length::Fill)
        .into();
    let view: Element<'static, usize> = context_entries(content, items(3)).into();
    let at = Point::new(100.0, 80.0);
    let right = (
        Event::Mouse(iced::mouse::Event::ButtonPressed(
            iced::mouse::Button::Right,
        )),
        at,
    );
    // The first row is `BOX_PAD` below the point, a little to the right of it.
    let first = Point::new(
        at.x + 20.0,
        at.y + super::entry::BOX_PAD[0] + item_h() / 2.0,
    );
    let steps = [moved(at), right, press(first), release(first)];
    assert_eq!(run(view, ROOM, &steps), vec![0]);
}

/// A context menu asked by name opens where a right click at the point would, and its
/// row takes a press; an ask for another name, or for a dropdown, opens nothing.
#[test]
fn a_context_menu_opens_when_asked_by_name() {
    let view = || -> Element<'static, usize> {
        let content: Element<'static, usize> = container(iced::widget::text("Area"))
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        context_entries(content, items(3)).id("sound").into()
    };
    let at = Point::new(100.0, 80.0);
    let first = Point::new(
        at.x + 20.0,
        at.y + super::entry::BOX_PAD[0] + item_h() / 2.0,
    );
    let steps = [moved(first), press(first), release(first)];
    super::open_context("other", Some(at));
    assert!(run(view(), ROOM, &steps).is_empty(), "another name");
    super::open_dropdown("sound");
    assert!(run(view(), ROOM, &steps).is_empty(), "a dropdown ask");
    super::open_context("sound", Some(at));
    assert_eq!(run(view(), ROOM, &steps), vec![0]);
}

/// Every open menu closes on an ask, as with Esc: a press where its row was sends nothing.
#[test]
fn close_menus_closes_an_open_menu() {
    use iced_test::core::clipboard;
    use iced_test::runtime::user_interface::{Cache, UserInterface};
    let content: Element<'static, usize> = container(iced::widget::text("Area"))
        .width(Length::Fill)
        .height(Length::Fill)
        .into();
    let view: Element<'static, usize> = context_entries(content, items(3)).into();
    let mut renderer = iced::futures::executor::block_on(
        <iced::Renderer as iced_test::core::renderer::Headless>::new(
            crate::testing::FONT,
            crate::standard::text(crate::standard::scale::TEXT_SM).into(),
            Some("tiny-skia"),
        ),
    )
    .expect("tiny-skia");
    crate::motion::freeze_now();
    let mut ui = UserInterface::build(view, ROOM, Cache::default(), &mut renderer);
    let mut messages = Vec::new();
    let mut step = |ui: &mut UserInterface<'_, usize, iced::Theme, iced::Renderer>,
                    event: Event,
                    at: Point| {
        let _ = ui.update(
            &[event],
            iced::mouse::Cursor::Available(at),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
    };
    let at = Point::new(100.0, 80.0);
    let redraw = Event::Window(iced::window::Event::RedrawRequested(crate::motion::now()));
    step(&mut ui, redraw.clone(), at);
    step(
        &mut ui,
        Event::Mouse(iced::mouse::Event::ButtonPressed(
            iced::mouse::Button::Right,
        )),
        at,
    );
    step(&mut ui, redraw.clone(), at);
    super::close_menus();
    step(&mut ui, redraw, at);
    let first = Point::new(
        at.x + 20.0,
        at.y + super::entry::BOX_PAD[0] + item_h() / 2.0,
    );
    for (event, at) in [press(first), release(first)] {
        step(&mut ui, event, at);
    }
    crate::motion::freeze(None);
    assert!(messages.is_empty(), "{messages:?}");
}

#[test]
fn the_kinds_tell_the_keys_what_a_row_is() {
    let entries = vec![
        Entry::item("A", "", 0),
        Entry::Gap,
        Entry::sub("S", vec![Entry::item("B", "", 1)]),
    ];
    let kinds = kinds_of(&entries);
    assert!(matches!(kinds[0], Kind::Item(Some(0))));
    assert!(matches!(kinds[1], Kind::Skip));
    assert!(matches!(&kinds[2], Kind::Sub(inner) if inner.len() == 1));
}

#[test]
fn a_submenu_opens_on_the_mouse_and_gives_its_item() {
    let entries = vec![
        Entry::item("A", "", 0),
        Entry::sub(
            "More",
            vec![Entry::item("B", "", 10), Entry::item("C", "", 11)],
        ),
    ];
    let head = row(1);
    // The submenu stands at the right of the menu, its first row level with the head.
    let inner = |k: usize| {
        Point::new(
            super::entry::width(&entries) + 30.0,
            head.y + k as f32 * item_h(),
        )
    };
    let steps = [
        moved(HEADER),
        press(HEADER),
        release(HEADER),
        moved(head),
        // Over the head the submenu is open; the mouse goes into it and takes the second item.
        moved(inner(0)),
        moved(inner(1)),
        press(inner(1)),
        release(inner(1)),
    ];
    assert_eq!(run(window(entries.clone()), ROOM, &steps), vec![11]);
}

#[test]
fn a_press_on_the_head_of_a_submenu_gives_nothing() {
    let entries = vec![Entry::sub("More", vec![Entry::item("B", "", 10)])];
    let head = row(0);
    let steps = [
        moved(HEADER),
        press(HEADER),
        release(HEADER),
        moved(head),
        press(head),
        release(head),
    ];
    assert!(run(window(entries), ROOM, &steps).is_empty());
}

#[test]
fn the_triangle_of_intent_lets_the_mouse_cross_the_rows_under_it() {
    use super::sub::in_triangle;
    let (anchor, top, bottom) = (
        Point::new(100.0, 50.0),
        Point::new(200.0, 20.0),
        Point::new(200.0, 120.0),
    );
    assert!(in_triangle(Point::new(150.0, 70.0), anchor, top, bottom));
    assert!(
        !in_triangle(Point::new(150.0, 10.0), anchor, top, bottom),
        "above it"
    );
    assert!(
        !in_triangle(Point::new(120.0, 130.0), anchor, top, bottom),
        "below it"
    );
}

/// The number of pixels that differ between two frames.
fn distance(a: &[u8], b: &[u8]) -> usize {
    a.chunks(4).zip(b.chunks(4)).filter(|(x, y)| x != y).count()
}

#[test]
fn a_row_goes_into_the_light_over_the_duration_and_at_once_without_motion() {
    use std::time::Duration;
    let view = || -> Element<'static, usize> { super::open_view(items(3), 232.0, None) };
    let room = Size::new(240.0, 100.0);
    let over = Point::new(60.0, 4.0 + super::entry::BOX_PAD[0] + item_h() / 2.0);
    let at = Duration::from_millis;
    let frames = crate::testing::mouse_frames(view(), room, over, &[at(0), at(40), at(300)]);
    assert_eq!(distance(&frames[0], &frames[1]), 0, "it starts at rest");
    let (early, end) = (
        distance(&frames[0], &frames[2]),
        distance(&frames[0], &frames[3]),
    );
    assert!(end > 0, "the row is lit in the end");
    assert!(early > 0, "and it is on its way at 40 ms");
    assert!(
        distance(&frames[2], &frames[3]) > 0,
        "which is not the end yet"
    );
    crate::testing::set_motion(false);
    let at_once = crate::testing::mouse_frames(view(), room, over, &[at(0)]);
    crate::testing::set_motion(true);
    assert_eq!(
        distance(&at_once[1], &frames[3]),
        0,
        "reduced motion: at once"
    );
}

/// The keys of an item are read on the row they stand on, lit too: by the keys and under the mouse.
#[test]
fn the_keys_of_an_item_read_on_a_lit_row() {
    let mut short = Vec::new();
    for theme in crate::testing::Theme::ALL {
        crate::testing::update(|choice| {
            *choice = crate::testing::Choice {
                theme,
                ..crate::testing::Choice::default()
            };
        });
        let (ink, grounds) = super::keys_on_lit_row();
        for (place, ground) in ["keys", "mouse"].into_iter().zip(grounds) {
            let ratio = crate::ink::contrast(ink, ground);
            if ratio < crate::ink::TEXT_MIN {
                short.push(format!("{} · {place}: {ratio:.2}", theme.name()));
            }
        }
    }
    crate::testing::rebuild();
    assert!(short.is_empty(), "{short:#?}");
}

/// The box of a menu at `at` in a window of `window`, and the tip of its second item with the mouse
/// on that item.
fn box_and_tip(rows: usize, at: Point, window: Size) -> (iced::Rectangle, iced::Rectangle) {
    use iced::advanced::Shell;
    use iced::advanced::clipboard;
    use iced::advanced::layout::{Layout, Limits, Node};
    use iced::advanced::renderer::Headless;
    use iced::advanced::widget::Tree;
    use iced::mouse::Cursor;

    let renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        crate::testing::FONT,
        crate::standard::text(crate::standard::scale::TEXT_SM).into(),
        Some("tiny-skia"),
    ))
    .expect("tiny-skia");
    let mut entries = items(rows);
    entries[1] = Entry::item("Copy", "Ctrl+C", 1).tip("Puts a copy on the clipboard");
    let mut view = super::open_view(entries, 200.0, None);
    let mut tree = Tree::new(&view);
    let node: Node = view
        .as_widget_mut()
        .layout(&mut tree, &renderer, &Limits::new(Size::ZERO, window))
        .move_to(at);
    let layout = Layout::new(&node);
    let menu = layout.bounds();
    let mouse = Point::new(
        at.x + 100.0,
        at.y + super::entry::BOX_PAD[0] + 1.5 * item_h(),
    );
    let viewport = iced::Rectangle::with_size(window);
    crate::tip::hurry(true);
    for _ in 0..2 {
        let mut messages = Vec::new();
        view.as_widget_mut().update(
            &mut tree,
            &Event::Window(iced::window::Event::RedrawRequested(crate::motion::now())),
            layout,
            Cursor::Available(mouse),
            &renderer,
            &mut clipboard::Null,
            &mut Shell::new(&mut messages),
            &viewport,
        );
    }
    crate::tip::hurry(false);
    let mut over = view
        .as_widget_mut()
        .overlay(&mut tree, layout, &renderer, &viewport, iced::Vector::ZERO)
        .expect("the tip is open");
    let laid = over.as_overlay_mut().layout(&renderer, window);
    // Groups of layers fill the window; the plate of the tip is the first node that does not.
    let mut node = &laid;
    let mut from = iced::Vector::ZERO;
    while node.size() == window {
        from += node.bounds().position() - Point::ORIGIN;
        node = node.children().first().expect("a layer with the tip in it");
    }
    (menu, node.bounds() + from)
}

/// The tip of an item belongs to the whole menu: it stands beside the box, a gap away, at the
/// height of the row; on the right where the left has no room; and never on the box.
#[test]
fn the_tip_of_an_item_stands_beside_the_box() {
    let gap = crate::tip::LEFT_GAP;
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    let wide = Size::new(900.0, 500.0);
    for rows in [3, 20] {
        let (menu, tip) = box_and_tip(rows, Point::new(500.0, 40.0), wide);
        assert!(
            near(tip.x + tip.width + gap, menu.x),
            "{rows}: {tip:?} {menu:?}"
        );
        let row = 40.0 + super::entry::BOX_PAD[0] + 1.5 * item_h();
        assert!((tip.center_y() - row).abs() <= 1.0, "{rows}: {tip:?}");

        let (menu, tip) = box_and_tip(rows, Point::new(20.0, 40.0), wide);
        assert!(
            near(tip.x, menu.x + menu.width + gap),
            "{rows}: {tip:?} {menu:?}"
        );
    }
    let (menu, tip) = box_and_tip(3, Point::new(120.0, 40.0), Size::new(420.0, 500.0));
    assert!(!menu.intersects(&tip), "a narrow window: {tip:?} {menu:?}");
}

#[test]
fn an_item_says_when_the_mouse_comes_onto_it_and_leaves() {
    #[derive(Debug, Clone, PartialEq)]
    enum Said {
        Picked,
        Enter,
        Leave,
    }
    let entries = vec![Entry::item("Copy", "", Said::Picked).hover(Said::Enter, Said::Leave)];
    let size = iced::Size::new(400.0, 200.0);
    let mut ui = iced_test::Simulator::with_size(
        iced::Settings::default(),
        size,
        super::open_view(entries, 220.0, None),
    );
    let at = {
        let found = ui.find("Copy").expect("the item");
        found.visible_bounds().expect("on screen").center()
    };
    let mut to = |point: iced::Point| {
        ui.point_at(point);
        ui.simulate([iced::Event::Mouse(iced::mouse::Event::CursorMoved {
            position: point,
        })]);
    };
    to(at);
    to(at + iced::Vector::new(4.0, 0.0));
    to(iced::Point::new(390.0, 190.0));
    let said: Vec<Said> = ui.into_messages().collect();
    assert_eq!(said, [Said::Enter, Said::Leave]);
}

/// A menu as wide as its content cuts none of its words, whatever their letters: digits and capitals
/// are wider than a letter is on average.
#[test]
fn a_menu_as_wide_as_its_words_cuts_none() {
    let keys = "Ctrl+Shift+W";
    for words in ["1/16T", "Off", "WWWWWW", "0000 / 0000", "MMMM WWWW 100 %"] {
        for entry in [
            Entry::item(words, "", ()),
            Entry::item(words, keys, ()),
            Entry::item(words, keys, ()).icon(crate::icon::Icon::CHECK),
            Entry::Sub(words.into(), "WWW 00".into(), Vec::new()),
        ] {
            let entries = vec![entry];
            let width = super::width_for(&entries, 0.0);
            let view = super::open_view(entries, width, None);
            let room = iced::Size::new(400.0, 60.0);
            let (seen, cut) = crate::testing::cut_words(|| crate::testing::texts::<()>(view, room));
            assert_eq!(cut, Vec::<String>::new(), "{words} in {width}: {seen:?}");
        }
    }
}

#[test]
fn a_long_list_is_wider_by_its_scrollbar() {
    let menu = |items: usize| -> Vec<Entry<()>> {
        (0..items).map(|_| Entry::item("B minor", "", ())).collect()
    };
    let short = super::width_for(&menu(3), 0.0);
    let long = super::width_for(&menu(20), 0.0);
    let gutter = crate::parts::scrollbar::RESERVE;
    assert!(
        (long - short - gutter).abs() <= 1.0,
        "{short} + {gutter} ≈ {long}: the bar of a long list does not take room from the words"
    );
}

/// A dropdown told to stand `below` 40 opens 16 lower than under its header of 24: the menu of a
/// button in a bar stands under the bar.
#[test]
fn a_dropdown_below_a_bar_opens_under_it() {
    let header: Element<'static, usize> = container(iced::widget::text("Header"))
        .width(120)
        .height(24)
        .into();
    let window: Element<'static, usize> =
        container(dropdown(header, items(4)).below(40.0).id("menu"))
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
    let lower = |k: usize| Point::new(row(k).x, row(k).y + 16.0);
    let steps = [
        moved(HEADER),
        press(HEADER),
        release(HEADER),
        moved(lower(1)),
        press(lower(1)),
        release(lower(1)),
    ];
    assert_eq!(run(window, ROOM, &steps), vec![1]);
}

/// The words typed in a menu's field stand on the line of the labels next to them (they stood 12
/// to the right), with and without the icon column.
#[test]
fn a_menu_field_s_words_stand_on_the_labels_line() {
    use iced::advanced::widget::{Id, Operation, operation::TextInput};
    use iced_test::runtime::user_interface::{Cache, UserInterface};
    struct Fields(Vec<iced::Rectangle>);
    impl Operation for Fields {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn text_input(&mut self, _id: Option<&Id>, bounds: iced::Rectangle, _: &mut dyn TextInput) {
            self.0.push(bounds);
        }
    }
    for kind in ["words", "icons", "ticks"] {
        let entries = || {
            let cut = Entry::item("Cut", "Ctrl+X", ());
            vec![
                match kind {
                    "icons" => cut.icon(crate::icon::Icon::CLOSE),
                    "ticks" => Entry::check("Cut", "", false, ()),
                    _ => cut,
                },
                Entry::edit("Draft 2", "F2", |_| (), (), ()),
                Entry::item("Paste", "Ctrl+V", ()),
            ]
        };
        let size = iced::Size::new(240.0, 120.0);
        let labels = crate::testing::texts(super::open_view(entries(), 220.0, None), size);
        let label = labels
            .iter()
            .find(|(text, _)| text == "Paste")
            .map(|(_, at)| at.x)
            .expect("a label");
        let mut renderer = iced::futures::executor::block_on(
            <iced::Renderer as iced_test::core::renderer::Headless>::new(
                crate::testing::FONT,
                crate::standard::text(crate::standard::scale::TEXT_SM).into(),
                Some("tiny-skia"),
            ),
        )
        .expect("tiny-skia");
        let mut ui = UserInterface::build(
            super::open_view(entries(), 220.0, None),
            size,
            Cache::default(),
            &mut renderer,
        );
        let mut fields = Fields(Vec::new());
        ui.operate(&renderer, &mut fields);
        let field = fields.0.first().copied().expect("the field");
        let typed = field.x + crate::theme::pad(1.0, 1.0).left;
        assert!(
            (typed - label).abs() <= 1.0,
            "{kind}: the typed words at {typed}, the labels at {label}"
        );
    }
}

/// A menu floats over the window: opened from a display with inks of its own it is the menu of a
/// panel, its words too.
#[test]
fn a_menu_opened_from_a_display_has_the_words_of_a_panel() {
    use crate::scheme::{Dress, Palette, Place, Places, on, scope};
    use crate::testing::{Theme, palette};

    let dress = |palette: Palette| Dress {
        tokens: palette.tokens,
        materials: palette.materials,
        app: palette.app,
        empty: palette.empty,
    };
    let (light, dark) = (dress(palette(Theme::Light)), dress(palette(Theme::Dark)));
    let places: &'static Places = Box::leak(Box::new(Places {
        panel: light,
        desk: light,
        list: light,
        well: dark,
        card: light,
    }));
    let frame = |place: Place| {
        let entries = vec![
            Entry::item("Play from here", "Space", 0),
            Entry::inert("Split", ""),
            Entry::group("Clip"),
            Entry::sub("Color", items(2)).note("Lime"),
        ];
        // As the window gives it: the box is built when the menu opens, with the look of its place.
        let menu = crate::scheme::on_with(place, move || super::open_view(entries, 200.0, None));
        let view: Element<'_, usize> = scope(on(place, menu))
            .vars(move |vars| {
                vars.palette = Palette {
                    places: Some(places),
                    ..palette(Theme::Light)
                };
            })
            .into();
        crate::testing::pixels(view, Size::new(200.0, 120.0), 1.0)
    };
    assert!(
        frame(Place::Well) == frame(Place::Panel),
        "the same menu from a display and from a panel"
    );
}

/// The menu comes and is gone.
mod moving {
    use std::time::Duration;

    use iced::widget::{button, column, stack};
    use iced::{keyboard::key::Named, mouse};

    use super::*;
    use crate::motion;
    use crate::testing::Film;

    const UNDER: usize = 99;

    /// The window of these tests with one big button under the menu.
    fn over_a_button(entries: Vec<Entry<usize>>) -> Element<'static, usize> {
        let below = button(iced::widget::space())
            .on_press(UNDER)
            .width(Length::Fill)
            .height(Length::Fill);
        stack![
            column![iced::widget::space().height(24), below],
            window(entries)
        ]
        .into()
    }

    /// `content` in a window with a place for what opens over it, as a program has: that place moves
    /// the clock of all that is on its way.
    fn in_a_window(content: Element<'static, usize>) -> Element<'static, usize> {
        use crate::unfold::{Growth, presence};
        stack![content, presence(None, Growth::Window)].into()
    }

    fn still(film: &mut Film, view: Element<'_, usize>) -> Vec<u8> {
        film.frame(view, &[], mouse::Cursor::Unavailable, true).1
    }

    /// The plate is never seen empty: the first row is there in the first frame and is read by the
    /// third, all of them are in place by 135 ms; closed, the menu is gone in the same frame.
    #[test]
    fn a_menu_is_never_an_empty_plate() {
        let view = || over_a_button(items(12));
        let ms = Duration::from_millis;
        motion::freeze_now();
        let mut film = Film::new(ROOM, 1.0);
        let shut = still(&mut film, view());
        let _ = film.click(view(), HEADER);
        let ground = crate::theme::panel();
        let at = |i: usize| {
            let middle = row(i);
            iced::Rectangle::new(
                Point::new(middle.x - 40.0, middle.y - 8.0),
                iced::Size::new(80.0, 16.0),
            )
        };
        let first = still(&mut film, view());
        assert!(
            film.ink(&first, at(0), ground) > 1.5,
            "words from the first frame"
        );
        motion::advance(ms(33));
        let third = still(&mut film, view());
        assert!(
            film.ink(&third, at(0), ground) >= 4.5,
            "the first row is read"
        );
        motion::advance(ms(135 - 33));
        let all = still(&mut film, view());
        motion::advance(Duration::from_secs(1));
        let _ = still(&mut film, view());
        assert!(still(&mut film, view()) == all, "all of them are in place");
        assert!(!film.wants_frame, "an open menu is at rest");
        assert_eq!(film.click(view(), row(0)), [0]);
        assert!(still(&mut film, view()) == shut, "gone at once");
        assert!(!film.wants_frame);
        motion::freeze(None);
    }

    /// The mouse opens a menu and stands still, as a hand does after a press of the right button: all
    /// its rows come by the frames the window asks for itself, and then it is at rest. The menu of the
    /// right button opens under the mouse, a dropdown beside it, a submenu under the mouse again.
    #[test]
    fn a_menu_comes_under_a_still_mouse() {
        let entries = || {
            let mut entries = items(8);
            entries[1] = Entry::sub("Arrange", items(3));
            entries
        };
        let context = || -> Element<'static, usize> {
            let ground = container(iced::widget::text("Ground"))
                .width(Length::Fill)
                .height(Length::Fill);
            in_a_window(context_entries(ground, entries()).into())
        };
        let dropped = || in_a_window(window(entries()));
        let over = Point::new(60.0, 60.0);
        let head = Point::new(over.x + 40.0, over.y + row(1).y - 24.0);
        type Window<'a> = &'a dyn Fn() -> Element<'static, usize>;
        let ways: [(&str, Window<'_>, Vec<Step>); 3] = [
            (
                "the right button",
                &context,
                vec![moved(over), press_right(over)],
            ),
            (
                "a submenu",
                &context,
                vec![moved(over), press_right(over), moved(head)],
            ),
            ("a dropdown", &dropped, vec![moved(HEADER), press(HEADER)]),
        ];
        for (name, view, steps) in ways {
            motion::freeze_now();
            motion::by_frames();
            let mut film = Film::new(ROOM, 1.0);
            let _ = still(&mut film, view());
            for (event, at) in &steps {
                let here = mouse::Cursor::Available(*at);
                let _ = film.frame(view(), std::slice::from_ref(event), here, false);
            }
            let here = mouse::Cursor::Available(steps[steps.len() - 1].1);
            let (frames, open) = film.by_itself(view, here);
            assert!(frames > 1, "{name}: it comes");
            motion::advance(Duration::from_secs(1));
            let later = film.frame(view(), &[], here, true).1;
            assert!(later == open, "{name}: nothing was still to come");
            motion::freeze(None);
        }
    }

    /// The first frame of a menu works: a row is where it will stand, wherever it is drawn yet; and
    /// right after the choice the mouse is for what was under the menu.
    #[test]
    fn a_menu_takes_a_click_from_its_first_frame() {
        let view = || over_a_button(items(6));
        motion::freeze_now();
        let mut film = Film::new(ROOM, 1.0);
        let _ = film.click(view(), HEADER);
        assert_eq!(film.click(view(), row(3)), [3]);
        assert_eq!(film.click(view(), row(3)), [UNDER]);
        motion::freeze(None);
    }

    /// Opened again before its rows have come, it brings them anew.
    #[test]
    fn a_menu_opened_again_brings_its_rows_anew() {
        let view = || over_a_button(items(6));
        motion::freeze_now();
        let mut film = Film::new(ROOM, 1.0);
        let _ = film.click(view(), HEADER);
        let first = still(&mut film, view());
        motion::advance(Duration::from_millis(40));
        assert!(still(&mut film, view()) != first);
        let _ = film.click(view(), HEADER);
        let _ = film.click(view(), HEADER);
        assert!(still(&mut film, view()) == first);
        motion::freeze(None);
    }

    /// The keys light the row they are on, → opens its submenu with the first item chosen, and Enter
    /// takes that item and closes both; opened again, the menu has no submenu.
    #[test]
    fn the_keys_light_a_row_and_go_into_a_submenu() {
        for long in [false, true] {
            let view = || {
                let mut entries = items(if long { 30 } else { 4 });
                entries[1] = Entry::sub("Arrange", vec![Entry::item("Front", "", 70)]);
                window(entries)
            };
            motion::freeze_now();
            let mut film = Film::new(ROOM, 1.0);
            let _ = film.click(view(), HEADER);
            motion::advance(Duration::from_secs(1));
            let open = still(&mut film, view());
            let press = |film: &mut Film, named| {
                let (event, _) = key(named);
                let (said, _) = film.frame(view(), &[event], mouse::Cursor::Unavailable, false);
                motion::advance(Duration::from_secs(1));
                said
            };
            assert_eq!(press(&mut film, Named::ArrowDown), []);
            let first = still(&mut film, view());
            assert!(first != open, "the first row is lit");
            assert_eq!(press(&mut film, Named::ArrowDown), []);
            let second = still(&mut film, view());
            assert!(second != first, "the light went on to the next row");
            assert_eq!(press(&mut film, Named::ArrowRight), []);
            assert!(still(&mut film, view()) != second, "the submenu is open");
            let (event, _) = key(Named::Enter);
            let (said, _) = film.frame(view(), &[event], mouse::Cursor::Unavailable, false);
            assert_eq!(said, [70]);
            let _ = film.click(view(), HEADER);
            motion::advance(Duration::from_secs(1));
            assert!(still(&mut film, view()) == open, "without a submenu");
            motion::freeze(None);
        }
    }

    /// Without motion a menu is there and gone at once.
    #[test]
    fn without_motion_a_menu_is_there_and_gone_at_once() {
        let view = || over_a_button(items(6));
        crate::testing::set_motion(false);
        motion::freeze_now();
        let mut film = Film::new(ROOM, 1.0);
        let shut = still(&mut film, view());
        let _ = film.click(view(), HEADER);
        let open = still(&mut film, view());
        assert!(open != shut && !film.wants_frame);
        motion::advance(Duration::from_secs(1));
        assert!(still(&mut film, view()) == open);
        let _ = film.click(view(), row(0));
        assert!(still(&mut film, view()) == shut);
        motion::freeze(None);
        crate::testing::set_motion(true);
    }

    /// The neighbour a key goes to along the bar is there at once.
    #[test]
    fn the_neighbour_of_a_bar_is_there_at_once() {
        let view = || -> Element<'static, usize> {
            let head = || {
                container(iced::widget::text("Header"))
                    .width(120)
                    .height(24)
            };
            iced::widget::row![
                dropdown(head(), items(3)).in_bar(0, 2),
                dropdown(head(), items(5)).in_bar(1, 2),
            ]
            .into()
        };
        motion::freeze_now();
        let mut film = Film::new(ROOM, 1.0);
        let _ = film.click(view(), HEADER);
        motion::advance(Duration::from_secs(1));
        let _ = still(&mut film, view());
        let (event, _) = key(Named::ArrowRight);
        let _ = film.frame(view(), &[event], mouse::Cursor::Unavailable, false);
        let next = still(&mut film, view());
        motion::advance(Duration::from_secs(1));
        assert!(still(&mut film, view()) == next, "it stood in its place");
        motion::freeze(None);
    }

    /// Frames for the eye: `LUMORA_FILM=<folder>`, `--run-ignored only`.
    #[test]
    #[ignore = "frames for the eye: LUMORA_FILM=<folder>"]
    fn write_a_film_of_a_menu() {
        let dir = std::path::PathBuf::from(std::env::var_os("LUMORA_FILM").expect("LUMORA_FILM"));
        std::fs::create_dir_all(&dir).unwrap();
        let view = || {
            let mut entries = items(7);
            if let Entry::Item(item) = &mut entries[2] {
                item.checked = Some(true);
            }
            entries[4] = Entry::sub("Arrange", items(3));
            window(entries)
        };
        motion::freeze_now();
        let mut film = Film::new(ROOM, 2.0);
        let (width, height) = film.pixels();
        let shoot = |film: &mut Film, name: String, cursor: mouse::Cursor| {
            let (_, rgba) = film.frame(view(), &[], cursor, true);
            let frame = crate::testing::Frame {
                width,
                height,
                rgba,
            };
            crate::testing::write_png(&dir.join(format!("menu-{name}.png")), &frame).unwrap();
        };
        let _ = film.click(view(), HEADER);
        for step in 0..14 {
            shoot(
                &mut film,
                format!("a{:03}", step * 25),
                mouse::Cursor::Available(HEADER),
            );
            motion::advance(Duration::from_millis(25));
        }
        motion::advance(Duration::from_secs(1));
        let over = mouse::Cursor::Available(row(4));
        let (event, _) = moved(row(4));
        let _ = film.frame(view(), &[event], over, false);
        for step in 0..5 {
            shoot(&mut film, format!("b{:03}", step * 25), over);
            motion::advance(Duration::from_millis(25));
        }
        motion::advance(Duration::from_secs(1));
        let _ = film.click(view(), Point::new(390.0, 290.0));
        for step in 0..6 {
            shoot(
                &mut film,
                format!("c{:03}", step * 15),
                mouse::Cursor::Unavailable,
            );
            motion::advance(Duration::from_millis(15));
        }
        motion::freeze(None);
    }

    /// The time a frame of a moving menu takes to build, lay out and draw.
    #[test]
    #[ignore = "a measure: run by hand in release"]
    fn time_the_frames_of_a_menu() {
        let view = || over_a_button(items(12));
        motion::freeze_now();
        let mut film = Film::new(ROOM, 1.0);
        let _ = film.click(view(), HEADER);
        let mut worst = Duration::ZERO;
        for _ in 0..25 {
            motion::advance(Duration::from_millis(16));
            let _ = film.frame(view(), &[], mouse::Cursor::Unavailable, false);
            worst = worst.max(film.took);
        }
        println!("a menu of 12 rows: the longest frame {worst:?}");
        motion::freeze(None);
        assert!(worst <= Duration::from_millis(8), "{worst:?}");
    }
}

/// A menu keeps the column of the ticks when an item of it can be ticked, ticked now or not; a menu
/// that never has a tick begins its words at the edge of its rows and is narrower by the column.
#[test]
fn the_ticks_take_room_only_where_they_can_be() {
    let menu = |first: Entry<()>| {
        vec![
            Entry::group("Group"),
            first,
            Entry::item("Paste", "", ()),
            Entry::Sub("More".into(), "".into(), Vec::new()),
        ]
    };
    let words = |first: fn() -> Entry<()>| {
        let room = Size::new(240.0, 200.0);
        let texts = crate::testing::texts(super::open_view(menu(first()), 200.0, None), room);
        let at = |label: &str| {
            let (_, at) = texts
                .iter()
                .find(|(text, _)| text == label)
                .expect("a label");
            at.x
        };
        (
            ["Group", "Cut", "Paste", "More"].map(at),
            super::width_for(&menu(first()), 0.0),
        )
    };
    let (plain, narrow) = words(|| Entry::item("Cut", "", ()));
    let (off, wide) = words(|| Entry::check("Cut", "", false, ()));
    let (on, same) = words(|| Entry::check("Cut", "", true, ()));
    assert_eq!((off, wide), (on, same), "the tick moves nothing");
    let edge = super::entry::BOX_PAD[1] + crate::standard::MENU_ROW.pad_left;
    assert_eq!(plain, [edge; 4]);
    let column = crate::standard::scale::SPACE_4;
    assert_eq!(off, [edge + column; 4]);
    assert!((wide - narrow - column).abs() <= 1.0, "{narrow} and {wide}");
}

/// The field of a search stands 8 inside the box and 8 over the rows, and still while a person types:
/// with every row, with a part of them, with nothing found, with icons, dots and without.
#[test]
fn the_field_of_a_search_keeps_its_edges_whatever_is_found() {
    const W: f32 = 220.0;
    let plain = |n: usize| Entry::item(format!("Item {n}"), "", ());
    const FIELD_H: f32 = crate::standard::FIELD.height;
    let place = |rows: usize, look: &dyn Fn(Entry<()>) -> Entry<()>| {
        let words = super::SearchWords {
            name: "Search",
            nothing: "No matches",
        };
        let mut entries = vec![Entry::search("a", words, |_| ())];
        entries.extend((0..rows).map(|n| look(plain(n))));
        let mut ui = iced_test::Simulator::with_size(
            iced::Settings::default(),
            Size::new(400.0, 600.0),
            super::open_view(entries, W, None),
        );
        let field = iced::widget::Id::new(super::MENU_SEARCH);
        ui.find(field).expect("the field").bounds()
    };
    let side = crate::standard::scale::SPACE_2;
    let (dot, icon) = (
        |entry: Entry<()>| entry.dot(iced::Color::WHITE),
        |entry: Entry<()>| entry.icon(crate::icon::Icon::CHECK),
    );
    let looks: [&dyn Fn(Entry<()>) -> Entry<()>; 3] = [&|entry| entry, &dot, &icon];
    for (kind, look) in looks.into_iter().enumerate() {
        for rows in [40, 3, 0] {
            let field = place(rows, look);
            assert_eq!(
                (field.x, field.y, field.width, field.height),
                (side, side, W - 2.0 * side, FIELD_H),
                "look {kind}, {rows} rows"
            );
        }
    }
}

const FIND: super::SearchWords = super::SearchWords::new("Search", "No matches");
/// A list of 200 the window drives: a search, five hundred rows, the tick at `tick`.
fn driven(tick: Option<usize>, found: usize, height: f32) -> Element<'static, usize> {
    let mut entries = vec![Entry::search("", FIND, |_| 9_000).only(
        crate::icon::Icon::STAR_FILLED,
        false,
        "Only favourites",
        9_001,
    )];
    entries.extend((0..found).map(|n| {
        Entry::check(format!("Item {n}"), "", tick == Some(n), n).star(
            n % 2 == 0,
            "Favourite",
            1_000 + n,
        )
    }));
    container(super::list(entries, 200.0).height(height))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// The middle of the row `k` seen in [`driven`], at `x`.
fn driven_row(k: usize, x: f32) -> Point {
    let top = super::height_for(0, 0) - super::entry::BOX_PAD[0];
    Point::new(x, top + (k as f32 + 0.5) * item_h())
}

fn tap(at: Point) -> [Step; 3] {
    [moved(at), press(at), release(at)]
}

/// A list the window drives opens at its tick, five rows above it, and goes to a new one when the
/// window ticks another; what the search finds does not change its height.
#[test]
fn a_driven_list_stands_at_its_tick_and_keeps_its_height() {
    const ROWS: usize = 11;
    let height = super::height_for(ROWS, 0);
    let room = Size::new(400.0, 400.0);
    let middle = driven_row(ROWS / 2, 60.0);
    assert_eq!(
        run(driven(Some(250), 500, height), room, &tap(middle)),
        vec![250]
    );
    // The tick moves in the same window: the list follows it.
    let mut film = crate::testing::Film::new(room, 1.0);
    crate::motion::freeze_now();
    let _ = film.click(driven(Some(250), 500, height), Point::new(390.0, 390.0));
    let away = iced::mouse::Cursor::Unavailable;
    let _ = film.frame(driven(Some(40), 500, height), &[], away, false);
    let _ = film.frame(
        driven(Some(40), 500, height),
        &[moved(middle).0],
        iced::mouse::Cursor::Available(middle),
        false,
    );
    let taken = film.click(driven(Some(40), 500, height), middle);
    crate::motion::freeze(None);
    assert_eq!(taken, vec![40]);
    let tall = |found: usize| {
        let entries = std::iter::once(Entry::search("", FIND, |_| 0)).chain(items(found));
        let list: Element<'static, usize> =
            super::list(entries.collect(), 200.0).height(height).into();
        let mut ui = iced_test::Simulator::with_size(
            iced::Settings::default(),
            room,
            container(list).id("box"),
        );
        ui.find(iced::widget::Id::new("box"))
            .expect("the box")
            .bounds()
            .height
    };
    assert_eq!([500, 3, 0].map(tall), [height; 3]);
}

/// The search of a driven list has the letters from the start; the keys of the list stay the window's.
#[test]
fn a_driven_list_leaves_its_keys_to_the_window() {
    use iced::keyboard::key::Named;
    let entries = vec![
        Entry::search("", super::SearchWords::new("Search", "None"), |_| 9_000),
        Entry::item("One", "", 1),
    ];
    let list: Element<'static, usize> = super::list(entries, 200.0).typing(true).into();
    let mut ui =
        iced_test::Simulator::with_size(iced::Settings::default(), Size::new(400.0, 400.0), list);
    let _ = ui.typewrite("a");
    for key in [
        Named::ArrowUp,
        Named::ArrowDown,
        Named::Enter,
        Named::Escape,
    ] {
        assert_eq!(ui.tap_key(key), iced::event::Status::Ignored, "{key:?}");
    }
    let _ = ui.typewrite("b");
    assert_eq!(
        ui.into_messages().collect::<Vec<_>>(),
        [9_000, 9_000],
        "the field is still in focus"
    );
}

/// A star takes its own press, not its row's; the key beside the search too.
#[test]
fn a_star_is_a_key_of_its_own() {
    let room = Size::new(400.0, 400.0);
    let list = || driven(None, 5, super::height_for(5, 0));
    let star = star_x(200.0);
    assert_eq!(run(list(), room, &tap(driven_row(1, star))), vec![1_001]);
    assert_eq!(run(list(), room, &tap(driven_row(2, star))), vec![1_002]);
    assert_eq!(run(list(), room, &tap(driven_row(2, 60.0))), vec![2]);
    assert_eq!(run(list(), room, &tap(Point::new(star, 20.0))), vec![9_001]);
}

/// The middle of the stars in a box `width` wide: the place of the scroll bar, the right padding of a
/// row and half the star from its edge.
fn star_x(width: f32) -> f32 {
    let inner = width - super::entry::BOX_PAD[1] - crate::parts::scrollbar::RESERVE;
    inner - 12.0 - crate::parts::link::STAR_W / 2.0
}

/// The stars stand in one column under the key beside the search, whether the list scrolls or not.
#[test]
fn the_stars_stand_under_their_key() {
    let height = super::height_for(8, 0);
    for found in [500, 3] {
        let parts = crate::testing::parts(driven(None, found, height), Size::new(400.0, 400.0));
        let keys: Vec<f32> = parts
            .iter()
            .filter(|part| ["Favourite", "Only favourites"].contains(&part.meaning.name.as_ref()))
            .map(|part| part.bounds.center_x())
            .collect();
        assert!(keys.len() > 3, "{found} rows: {keys:?}");
        let at = star_x(200.0);
        assert!(
            keys.iter().all(|x| (x - at).abs() < 0.01),
            "{found} rows, {at}: {keys:?}"
        );
    }
}

/// A menu has a square corner at its header: the left one, or the right one of a menu that opens
/// left. The corner of a round box shows what is under it.
#[test]
fn the_square_corner_is_at_the_header() {
    let view = |left: bool| {
        let header = container(iced::widget::text("+")).width(24).height(24);
        let menu = dropdown(header, items(3));
        let menu = if left { menu.open_left() } else { menu };
        container(menu)
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
    };
    crate::motion::freeze_now();
    // The middle of the window: the menu has room on either side of its header.
    let (room, key) = (
        Size::new(600.0, 300.0),
        iced::Rectangle::new(Point::new(288.0, 0.0), Size::new(24.0, 24.0)),
    );
    let width = width(&items(3));
    let square = |left: bool| {
        let mut film = crate::testing::Film::new(room, 1.0);
        let _ = film.click(view(left).into(), key.center());
        crate::motion::freeze(Some(
            crate::motion::now() + std::time::Duration::from_secs(2),
        ));
        let away = iced::mouse::Cursor::Unavailable;
        let _ = film.frame(view(left).into(), &[], away, false);
        let (_, rgba) = film.frame(view(left).into(), &[], away, true);
        let x = if left {
            key.x + key.width - width
        } else {
            key.x
        };
        let ink = |x: f32| {
            let at = (24 * room.width as usize + x as usize) * 4;
            [rgba[at], rgba[at + 1], rgba[at + 2]]
        };
        // The edge of the box half way along its top is the ink of a square corner.
        let edge = ink(x + width / 2.0);
        [ink(x) == edge, ink(x + width - 1.0) == edge]
    };
    let got = [square(false), square(true)];
    crate::motion::freeze(None);
    assert_eq!(got, [[true, false], [false, true]]);
}

/// In a menu that opens itself a star leaves the menu open: the next press takes a row.
#[test]
fn a_star_leaves_a_menu_open() {
    let entries: Vec<_> = (0..4)
        .map(|n| Entry::item(format!("Item {n}"), "", n).star(true, "Favourite", 100 + n))
        .collect();
    let width = width(&entries);
    let star = Point::new(star_x(width), row(2).y);
    let mut steps = tap(HEADER).to_vec();
    steps.extend(tap(star));
    steps.extend(tap(row(1)));
    assert_eq!(run(window(entries), ROOM, &steps), vec![102, 1]);
}

/// A menu says that it has opened, once: by the mouse and by its name.
#[test]
fn a_menu_says_that_it_opens() {
    let view = || -> Element<'static, usize> {
        let header = container(iced::widget::text("Header"))
            .width(120)
            .height(24);
        container(dropdown(header, items(3)).id("menu").on_open(77))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    };
    let mut steps = tap(HEADER).to_vec();
    steps.extend(tap(row(1)));
    assert_eq!(run(view(), ROOM, &steps), vec![77, 1]);
    super::open_dropdown("menu");
    assert_eq!(run(view(), ROOM, &tap(row(2))), vec![77, 2]);
}

/// Every typed word is looked for by itself, in any case and any of the words given.
#[test]
fn a_search_finds_by_every_word() {
    let found = |typed: &str| super::finds(typed, &["Warm Sub", "Bass"]);
    assert!(found("") && found("  ") && found("bass WARM") && found("su"));
    assert!(!found("warm lead"));
}

/// Nothing to read in a menu: it does not open, however it is asked to, and a press goes on to what
/// lies behind, here to the menu of the whole place.
#[test]
fn an_empty_menu_does_not_open() {
    let place = || iced::widget::space().width(200).height(100);
    let (right, first) = (
        press_right(HEADER),
        Point::new(
            HEADER.x + 20.0,
            HEADER.y + super::entry::BOX_PAD[0] + item_h() / 2.0,
        ),
    );
    for entries in [vec![], vec![Entry::Gap, Entry::Rule]] {
        let inner = context_entries(place(), entries.clone()).id("menu");
        let both = context_entries(inner, items(3)).into();
        let steps = [right.clone(), press(first), release(first)];
        assert_eq!(run(both, ROOM, &steps), [0], "the one behind opens");

        let mut steps = tap(HEADER).to_vec();
        steps.push(press(Point::new(300.0, 200.0)));
        // An open menu takes the press that closes it.
        let taken = |view| run_taken(view, ROOM, &steps).1;
        assert_eq!(taken(window(entries.clone())), [false; 4], "a dropdown");
        super::open_dropdown("menu");
        assert_eq!(taken(window(entries.clone())), [false; 4], "by its name");
        super::open_context("menu", None);
        let alone = context_entries(place(), entries.clone()).id("menu").into();
        assert_eq!(taken(alone), [false; 4], "under the right button");

        let field = dropdown(place(), entries).focusable().focused_now().into();
        let enter = [key(Named::Enter), press(Point::new(20.0, 200.0))];
        assert_eq!(run_taken(field, ROOM, &enter).1, [false; 2], "by a key");
    }
}

/// A menu whose rows are all gone while it is open closes: no empty strip is left of it.
#[test]
fn a_menu_that_has_lost_its_rows_closes() {
    crate::motion::freeze_now();
    let after = |opened: bool| {
        let mut film = crate::testing::Film::new(ROOM, 1.0);
        if opened {
            let _ = film.click(window(items(3)), HEADER);
        }
        let away = iced::mouse::Cursor::Unavailable;
        let _ = film.frame(window(vec![]), &[], away, false);
        film.frame(window(vec![]), &[], away, true).1
    };
    let (lost, never) = (after(true), after(false));
    crate::motion::freeze(None);
    assert!(lost == never);
}

/// A submenu with nothing in it is an item that cannot be used: the keys pass it, and the mouse opens
/// nothing at it.
#[test]
fn an_empty_submenu_is_an_item_that_cannot_be_used() {
    let entries = || vec![Entry::sub("Nothing", vec![]), Entry::item("A", "", 7)];
    assert_eq!(first_of(&kinds_of(&entries())), Some(1));
    let mut steps = tap(HEADER).to_vec();
    steps.extend([
        moved(row(0)),
        key(Named::ArrowRight),
        moved(row(1)),
        press(row(1)),
        release(row(1)),
    ]);
    assert_eq!(run(window(entries()), ROOM, &steps), [7]);
}

/// A press that is a message too is answered with a new view, and the rows of the menu may come with it:
/// the menu waits for that view, and closes if it brings none.
#[test]
fn a_menu_may_get_its_rows_with_the_view_that_answers_its_press() {
    /// A place that tells its window where it was pressed, and leaves the press to the menu.
    struct Place;
    impl<Theme> iced::widget::canvas::Program<usize, Theme> for Place {
        type State = ();
        fn update(
            &self,
            (): &mut (),
            event: &Event,
            _bounds: iced::Rectangle,
            _cursor: iced::mouse::Cursor,
        ) -> Option<iced::widget::canvas::Action<usize>> {
            use iced::mouse::Event::ButtonPressed;
            matches!(event, Event::Mouse(ButtonPressed(_)))
                .then(|| iced::widget::canvas::Action::publish(77))
        }
        fn draw(
            &self,
            (): &(),
            _renderer: &iced::Renderer,
            _theme: &Theme,
            _bounds: iced::Rectangle,
            _cursor: iced::mouse::Cursor,
        ) -> Vec<iced::widget::canvas::Geometry> {
            vec![]
        }
    }

    let header = || iced::widget::space().width(120).height(24);
    let says = |rows: &usize| -> Element<'static, usize> {
        let menu = dropdown(header(), items(*rows)).id("menu").on_open(77);
        container(menu).width(Length::Fill).into()
    };
    let hears = |rows: &usize| -> Element<'static, usize> {
        let place = iced::widget::canvas(Place).width(120).height(24);
        container(dropdown(place, items(*rows)))
            .width(Length::Fill)
            .into()
    };
    let said = |view: &dyn Fn(&usize) -> Element<'static, usize>, comes, steps: &[Step]| {
        let update = |rows: &mut usize, said: &usize| {
            if *said == 77 {
                *rows = comes;
            }
        };
        live(&mut 0, view, update, ROOM, steps)
    };
    let mut steps = tap(HEADER).to_vec();
    steps.extend(tap(row(1)));
    // None came: the second press opens it anew, for no menu is there to take it.
    let twice = [tap(HEADER), tap(HEADER)].concat();
    for view in [&says as &dyn Fn(&usize) -> _, &hears] {
        assert_eq!(said(view, 3, &steps), [77, 1]);
        assert_eq!(said(view, 0, &twice), [77, 77]);
    }
    super::open_dropdown("menu");
    assert_eq!(said(&says, 3, &steps[3..]), [77, 1], "by its name");
}
