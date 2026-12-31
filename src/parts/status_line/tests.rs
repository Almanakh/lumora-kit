#![allow(clippy::disallowed_methods, reason = "a test names its own colours")]

use super::*;
use crate::form::Size as PartSize;
use crate::parts::{status, tab, word};
use crate::testing::{self, touch};
use iced::widget::{container, row, space};

#[derive(Debug, Clone, PartialEq)]
enum Said {
    Tab(&'static str),
    Undo,
    Left,
}

/// Where the tabs of these windows stand.
const AT: f32 = 160.0;
const UNDO: &str = "Undo: Add a very long name of a reverb";

fn left(words: &'static str) -> Element<'static, Said> {
    group([
        item(word::word(words).size(PartSize::Sm).on_press(Said::Left)).leaves(2),
        item(status::said("3 ms")).leaves(1),
    ])
}

fn tabs() -> Element<'static, Said> {
    let tab = |name| {
        tab::text(name, false)
            .size(PartSize::Sm)
            .on_press(Said::Tab(name))
    };
    row![tab("Console"), tab("History")].into()
}

fn right() -> Element<'static, Said> {
    group([
        item(word::word("U").size(PartSize::Sm).on_press(Said::Undo)),
        item(status::said(UNDO)).near().leaves(1),
        item(status::said("100 %")),
    ])
}

fn view(words: &'static str) -> Element<'static, Said> {
    status::strip(
        status_line(left(words), status::said_fit("Saved".to_owned()), right())
            .tabs(tabs(), |_| AT),
    )
}

fn window(width: f32) -> Size {
    Size::new(width, HEIGHT)
}

fn seen(view: Element<'static, Said>, width: f32) -> Vec<(String, Rectangle)> {
    testing::texts(view, window(width))
}

fn place(seen: &[(String, Rectangle)], words: &str) -> Option<Rectangle> {
    (seen.iter().find(|(said, _)| said == words)).map(|(_, place)| *place)
}

/// What comes at the left does not move the tabs, long or short.
#[test]
fn the_tabs_stand_where_they_are_put() {
    let quiet = place(&seen(view(""), 1200.0), "History").expect("the tab");
    for words in [
        "Recording",
        "The sound card is lost, the sound went to the other",
    ] {
        let now = place(&seen(view(words), 1200.0), "History").expect("the tab");
        assert_eq!(now, quiet, "{words}");
    }
}

/// The words of the left never reach the tabs: they leave, and what cannot is cut.
#[test]
fn the_left_ends_before_the_tabs() {
    let found = seen(
        view("The sound card is lost, the sound went to the other"),
        1200.0,
    );
    assert!(place(&found, "3 ms").is_none(), "{found:?}");
    let long = group([item(status::said(
        "No autosave because the disk is full of samples",
    ))]);
    let cut = |long: Element<'static, Said>| {
        let line = status_line(long, space(), right()).tabs(tabs(), |_| AT);
        testing::pixels(container(line).into(), window(1200.0), 1.0)
    };
    let none = cut(group([]));
    let some = cut(long);
    // Pixels from the gap before the tabs on are as with nothing at the left.
    let from = (AT - GAP) as usize + 1;
    for y in 0..HEIGHT as usize {
        let line = |shot: &[u8]| shot[(y * 1200 + from) * 4..(y + 1) * 1200 * 4].to_vec();
        assert!(line(&some) == line(&none), "row {y}");
    }
}

/// A narrow window: the name of the step goes first and whole, the key, the zoom and the tabs stay,
/// and the message has its room.
#[test]
fn the_name_of_the_step_leaves_first() {
    let wide = seen(view(""), 1200.0);
    assert!(place(&wide, UNDO).is_some());
    let narrow = seen(view(""), 620.0);
    assert!(place(&narrow, UNDO).is_none(), "{narrow:?}");
    for words in ["U", "100 %", "Console", "History", "Saved"] {
        assert!(place(&narrow, words).is_some(), "{words}: {narrow:?}");
    }
    let zoom = |found: &[(String, Rectangle)]| {
        let place = place(found, "100 %").expect("the zoom");
        place.x + place.width
    };
    assert!((zoom(&wide) - 1188.0).abs() < 1.0, "at the right edge");
    assert!((zoom(&narrow) - 608.0).abs() < 1.0, "at the right edge");
}

/// The order of leaving is the one the program gave, not the one the parts stand in; a part that is
/// gone takes no gap.
#[test]
fn parts_leave_in_their_order() {
    use crate::meaning::{Meaning, Role, meant};
    let block = |name: &'static str, width: f32| {
        meant::<Said>(
            space().width(width).height(10.0),
            Meaning::new(Role::Group, name),
        )
    };
    let there = |room: f32| {
        let group = group([
            item(block("wide", 100.0)).leaves(2),
            item(block("first", 50.0)).leaves(1),
            block("stays", 30.0).into(),
        ]);
        let found = testing::parts(container(group).into(), Size::new(room, 20.0));
        (found.iter())
            .map(|part| (part.meaning.name.to_string(), part.bounds.x))
            .collect::<Vec<_>>()
    };
    let at = |name: &str, x: f32| (name.to_owned(), x);
    let (second, third) = (100.0 + GAP, 150.0 + 2.0 * GAP);
    assert_eq!(
        there(third + 30.0),
        [at("wide", 0.0), at("first", second), at("stays", third)]
    );
    assert_eq!(there(third + 29.0), [at("wide", 0.0), at("stays", second)]);
    assert_eq!(there(second + 29.0), [at("stays", 0.0)]);
}

/// Words that shorten end in «…» in the room that is left, when everything that leaves has left.
#[test]
fn words_that_shorten_do_it_last() {
    let why = "No autosave because the disk is full";
    let line = |width: f32| {
        let left = group([
            item(crate::text::label(why, 12.0)).shortens(),
            item(status::said("3 ms")).leaves(1),
        ]);
        let line = status_line(left, space(), space()).tabs(tabs(), move |_| width);
        seen(line.into(), 1200.0)
    };
    assert!(place(&line(400.0), "3 ms").is_some());
    let tight = line(120.0);
    assert!(place(&tight, "3 ms").is_none(), "{tight:?}");
    let cut = tight.iter().find(|(said, _)| said.starts_with("No auto"));
    let (said, place) = cut.expect("the words are there");
    assert!(said.ends_with('…') || place.width <= 120.0 - GAP, "{said}");
}

/// Words that shorten and leave do both in their turn: first less of them, then none, and what leaves
/// after them is there until then.
#[test]
fn words_shorten_in_their_turn() {
    let (name, time) = ("A sound with a long name", "0:12");
    let line = |width: f32| {
        let left = group([
            item(status::said("Recording")),
            item(crate::text::label(name, 12.0)).leaves(1).shortens(),
            item(status::said(time)).leaves(2),
        ]);
        let line = status_line(left, space(), space()).tabs(tabs(), move |_| width);
        seen(line.into(), 1200.0)
    };
    let says = |found: &[(String, Rectangle)]| {
        let has = |start: &str| found.iter().any(|(said, _)| said.starts_with(start));
        (place(found, name).is_some(), has("A s"), has(time))
    };
    assert_eq!(says(&line(400.0)), (true, true, true));
    assert_eq!(says(&line(190.0)), (false, true, true), "less of the name");
    assert_eq!(says(&line(130.0)), (false, false, true), "none of it");
    assert_eq!(says(&line(80.0)), (false, false, false));
}

/// Two that shorten share the room: neither pushes the other out, and a short one stays whole.
#[test]
fn words_that_shorten_share_the_room() {
    let line = |first: &'static str, second: &'static str| {
        let words = |words| item(crate::text::label(words, 12.0)).shortens();
        let left = group([words(first), words(second)]);
        let line = status_line(left, space(), space()).tabs(tabs(), |_| 200.0);
        let found = seen(line.into(), 1200.0);
        let wide = |start: &str| {
            let place = found.iter().find(|(said, _)| said.starts_with(start));
            place
                .unwrap_or_else(|| panic!("{start}: {found:?}"))
                .1
                .width
        };
        (wide(&first[..3]), wide(&second[..3]))
    };
    let (card, disk) = ("Card lost, trying again", "No autosave, the disk is full");
    let (first, second) = line(card, disk);
    assert!((first - second).abs() < 16.0, "{first} and {second}");
    let (short, long) = line("Card", disk);
    assert!(short < 40.0 && long > 120.0, "{short} and {long}");
}

/// The tabs take the press in the whole height of the line, to the last pixel of the window.
#[test]
fn a_tab_is_as_tall_as_the_line() {
    let found = place(&seen(view(""), 1200.0), "History").expect("the tab");
    for y in [0.1, HEIGHT / 2.0, HEIGHT - 0.1] {
        let at = Point::new(found.center_x(), y);
        let said = touch::run(
            view(""),
            window(1200.0),
            &[touch::moved(at), touch::press(at), touch::release(at)],
        );
        assert_eq!(said, [Said::Tab("History")], "{y}");
    }
}

/// A key cut off by the tabs is not pressed through them.
#[test]
fn what_is_cut_hears_no_press() {
    let long = || {
        let key = word::word("The sound card is lost, the sound went to the other")
            .size(PartSize::Sm)
            .on_press(Said::Left);
        let line = status_line(group([item(key)]), space(), space());
        line.tabs(space().width(300.0).height(4.0), |_| AT)
    };
    let press = |x: f32| {
        let at = Point::new(x, HEIGHT / 2.0);
        touch::run(
            Element::from(long()),
            window(1200.0),
            &[touch::moved(at), touch::press(at), touch::release(at)],
        )
    };
    assert_eq!(press(AT - GAP - 4.0), [Said::Left]);
    assert_eq!(press(AT + 20.0), []);
}

/// The message stands on the line of its neighbours, not above it.
#[test]
fn a_message_is_in_the_middle_of_the_line() {
    let found = seen(view(""), 1200.0);
    let middle = |words: &str| place(&found, words).expect("the words").center_y();
    assert!(
        (middle("Saved") - middle("100 %")).abs() < 0.51,
        "{found:?}"
    );
}

/// No tabs: the message has all of the room between the words at the sides.
#[test]
fn a_line_without_tabs() {
    let line = status_line(left(""), status::said_fit("Saved".to_owned()), right());
    let found = seen(line.into(), 1200.0);
    assert!(place(&found, "3 ms").is_some());
    let saved = place(&found, "Saved").expect("the message");
    let (from, to) = (
        place(&found, "3 ms").map_or(0.0, |place| place.x + place.width),
        place(&found, "U").map_or(1200.0, |place| place.x),
    );
    assert!(saved.x > from && saved.x + saved.width < to, "{found:?}");
}

/// The second line over a scrim: the message stands where it stands in the whole line, and nothing else
/// is drawn or pressed.
#[test]
fn the_message_alone() {
    let line = |alone| {
        let line = status_line(left(""), status::said_fit("Saved".to_owned()), right());
        status::strip(line.tabs(tabs(), |_| AT).message_alone(alone))
    };
    let (whole, alone) = (seen(line(false), 1200.0), seen(line(true), 1200.0));
    assert!(whole.len() > 4, "{whole:?}");
    assert_eq!(place(&whole, "Saved"), place(&alone, "Saved"));
    let at = place(&whole, "History").expect("the tab").center();
    let press = |alone| {
        let presses = [touch::moved(at), touch::press(at), touch::release(at)];
        touch::run(line(alone), window(1200.0), &presses)
    };
    assert_eq!(press(false), [Said::Tab("History")]);
    assert_eq!(press(true), []);
    let only = status::strip::<Said>(
        status_line(space(), status::said_fit("Saved".to_owned()), space()).tabs(space(), |_| AT),
    );
    let shot = |view| testing::pixels(view, window(1200.0), 1.0);
    let (seen, none) = (shot(line(true)), shot(only));
    // Left of the message, where the words, the tabs and the keys of the whole line are.
    for y in 0..HEIGHT as usize {
        let row = |shot: &[u8]| shot[y * 1200 * 4..(y * 1200 + 400) * 4].to_vec();
        assert!(row(&seen) == row(&none), "row {y}");
    }
}
