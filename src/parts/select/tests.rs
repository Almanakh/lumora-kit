//! Tests of the select: the press that opens it, the choice, the width, what it tells and its
//! states on the screen.

use iced::advanced::renderer::Headless;
use iced::advanced::widget::operation::{self, Operation};
use iced::keyboard::{self, Key, Location, Modifiers, key::Named};
use iced::widget::container;
use iced::{Element, Event, Length, Point, Rectangle, Size};
use iced_test::runtime::user_interface::{Cache, UserInterface};

use super::select;
use crate::form;
use crate::icon::Icon;
use crate::meaning::{Collect, Meaning, Role};
use crate::state::Status;
use crate::testing::touch::{Step, moved, press, release, run};

const FORMATS: [&str; 3] = ["PDF", "Plain text", "Web page"];
const ROOM: Size = Size::new(400.0, 300.0);
const PLATE: Point = Point::new(20.0, 12.0);

/// The point of the middle of the row `k` of the menu opened under a plate of the regular size.
fn row(k: usize) -> Point {
    Point::new(40.0, 24.0 + 6.0 + (k as f32 + 0.5) * 20.0)
}

fn corner(part: Element<'static, &'static str>) -> Element<'static, &'static str> {
    container(part)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn formats(selected: Option<&'static str>) -> super::Select<'static, &'static str, &'static str> {
    select(FORMATS, selected).name("Format")
}

fn live() -> Element<'static, &'static str> {
    corner(formats(Some("PDF")).on_select(|format| format).into())
}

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
        PLATE,
    )
}

#[test]
fn a_press_opens_the_list_and_a_row_is_the_choice() {
    let steps = [
        moved(PLATE),
        press(PLATE),
        release(PLATE),
        moved(row(2)),
        press(row(2)),
        release(row(2)),
    ];
    assert_eq!(run(live(), ROOM, &steps), ["Web page"]);
}

#[test]
fn a_select_without_an_action_does_not_open() {
    let steps = [
        moved(PLATE),
        press(PLATE),
        release(PLATE),
        moved(row(2)),
        press(row(2)),
        release(row(2)),
    ];
    let disabled = corner(formats(Some("PDF")).into());
    assert!(run(disabled, ROOM, &steps).is_empty());
    let shown = corner(
        formats(Some("PDF"))
            .on_select(|format| format)
            .status(Status::Disabled)
            .into(),
    );
    assert!(run(shown, ROOM, &steps).is_empty());
}

#[test]
fn an_option_that_cannot_be_chosen_gives_nothing() {
    let view = corner(
        formats(Some("PDF"))
            .on_select(|format| format)
            .entry(|format, entry| {
                if *format == "Web page" {
                    entry.unavailable("offline")
                } else {
                    entry
                }
            })
            .into(),
    );
    let steps = [
        moved(PLATE),
        press(PLATE),
        release(PLATE),
        moved(row(2)),
        press(row(2)),
        release(row(2)),
    ];
    assert!(run(view, ROOM, &steps).is_empty());
}

#[test]
fn a_caption_of_a_group_is_a_row_before_its_options() {
    let view = corner(
        formats(Some("PDF"))
            .on_select(|format| format)
            .group(0, "Documents")
            .into(),
    );
    // The caption takes the first 22 px, so the first option starts under it.
    let first = Point::new(40.0, 24.0 + 6.0 + 22.0 + 10.0);
    let steps = [
        moved(PLATE),
        press(PLATE),
        release(PLATE),
        moved(first),
        press(first),
        release(first),
    ];
    assert_eq!(run(view, ROOM, &steps), ["PDF"]);
}

#[test]
fn escape_closes_the_list_without_a_choice() {
    let steps = [
        moved(PLATE),
        press(PLATE),
        release(PLATE),
        key(Named::Escape),
        moved(row(2)),
        press(row(2)),
        release(row(2)),
    ];
    assert!(run(live(), ROOM, &steps).is_empty());
}

fn renderer() -> iced::Renderer {
    iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        crate::testing::FONT,
        crate::standard::text(crate::standard::scale::TEXT_SM).into(),
        Some("tiny-skia"),
    ))
    .expect("tiny-skia")
}

/// The size the part takes in the room of the tests.
fn size_of(part: Element<'static, &'static str>) -> Size {
    let mut part = part;
    let mut tree = iced::advanced::widget::Tree::new(&part);
    let limits = iced::advanced::layout::Limits::new(Size::ZERO, ROOM);
    part.as_widget_mut()
        .layout(&mut tree, &renderer(), &limits)
        .size()
}

#[test]
fn the_plate_is_as_wide_as_the_longest_option_whatever_is_selected() {
    let width = |selected| size_of(formats(selected).on_select(|f| f).into()).width;
    assert_eq!(width(Some("PDF")), width(Some("Plain text")));
    assert_eq!(width(Some("PDF")), width(None));
    let longer: f32 = size_of(
        select(["PDF", "A format with a much longer name"], Some("PDF"))
            .on_select(|f| f)
            .into(),
    )
    .width;
    assert!(longer > width(Some("PDF")));
}

/// The room a plate keeps for its words takes the longest option whole, at every size: a short
/// option («1/16») is not cut by a part of a pixel.
#[test]
fn the_room_of_a_plate_takes_its_longest_option_whole() {
    use crate::measure::{Face, FontKind, fits};
    for size in [form::Size::Sm, form::Size::Md] {
        let width = |option: &'static str| {
            size_of(
                select([option], Some(option))
                    .size(size)
                    .on_select(|f| f)
                    .into(),
            )
            .width
        };
        for words in ["1/16", "A minor", "C# minor", "Web page"] {
            // An empty option has the plate's sides and the slack alone: add the slack back.
            let room = width(words) - width("") + crate::measure::MEASURE_SLACK;
            let face = Face {
                size: crate::standard::text(crate::standard::scale::TEXT_SM),
                kind: FontKind::Regular,
            };
            assert!(fits(words, room, face), "{size:?}: «{words}» in {room}");
        }
    }
}

#[test]
fn a_given_width_is_the_width_of_the_plate() {
    let long = "A format with a name far too long for a plate this narrow";
    let size = size_of(
        select([long], Some(long))
            .width(160)
            .on_select(|f| f)
            .into(),
    );
    assert_eq!(size, Size::new(160.0, 24.0));
}

#[test]
fn the_sizes_are_the_sizes_of_a_button() {
    for size in [form::Size::Sm, form::Size::Md, form::Size::Lg] {
        let height = size_of(formats(Some("PDF")).size(size).on_select(|f| f).into()).height;
        assert_eq!(height, size.button().height, "{size:?}");
    }
}

/// What the part tells the inspector, after `events` at the plate.
fn told(part: Element<'static, &'static str>, events: &[Event]) -> Vec<Meaning> {
    let mut renderer = renderer();
    let mut ui = UserInterface::build(part, ROOM, Cache::default(), &mut renderer);
    if !events.is_empty() {
        let mut messages = Vec::new();
        let _ = ui.update(
            events,
            iced::mouse::Cursor::Available(PLATE),
            &mut renderer,
            &mut iced::advanced::clipboard::Null,
            &mut messages,
        );
    }
    let mut collect = Collect::default();
    ui.operate(&renderer, &mut operation::black_box(&mut collect));
    let outcome = Operation::finish(&collect);
    let operation::Outcome::Some((parts, _)) = outcome else {
        panic!("the walk has an answer");
    };
    parts
        .into_iter()
        .map(|part| part.meaning)
        .filter(|meaning| meaning.role == Role::ListBox)
        .collect()
}

#[test]
fn it_tells_its_name_its_value_and_whether_it_is_open() {
    let closed = told(live(), &[]);
    let expected = Meaning::new(Role::ListBox, "Format").value("PDF");
    assert_eq!(closed, [expected.clone().expanded(false)]);
    let press = Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left));
    assert_eq!(told(live(), &[press]), [expected.clone().expanded(true)]);
    let disabled = told(corner(formats(Some("PDF")).into()), &[]);
    assert_eq!(disabled, [expected.disabled(true).expanded(false)]);
}

#[test]
fn every_state_has_a_look_of_its_own() {
    let frame = |part: super::Select<'static, &'static str, &'static str>| {
        crate::testing::pixels(corner(part.into()), Size::new(200.0, 40.0), 1.0)
    };
    let live = || formats(Some("PDF")).on_select(|f| f);
    let looks = [
        ("rest", frame(live())),
        ("hover", frame(live().status(Status::Hover))),
        ("pressed", frame(live().status(Status::Pressed))),
        ("disabled", frame(formats(Some("PDF")))),
        ("focus", frame(live().focused())),
        ("placeholder", frame(formats(None).on_select(|f| f))),
        ("icon", frame(live().icons(|_| Some(Icon::CHECK)))),
        ("ghost", frame(live().variant(form::Variant::Ghost))),
    ];
    for (at, (name, look)) in looks.iter().enumerate() {
        for (other, seen) in &looks[at + 1..] {
            assert!(look != seen, "{name} looks like {other}");
        }
    }
}

#[test]
fn the_arrow_is_at_the_right_edge() {
    // A plate with no words at all still draws its arrow.
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(120.0, 24.0));
    let pixels = |width: f32| {
        let part: Element<'static, &'static str> = select([""], Some(""))
            .width(width)
            .variant(form::Variant::Ghost)
            .on_select(|f| f)
            .into();
        crate::testing::pixels(corner(part), bounds.size(), 1.0)
    };
    let view = pixels(bounds.width);
    let pixels = view.as_chunks::<4>().0;
    let ground = pixels[0];
    let inked: Vec<usize> = pixels
        .iter()
        .enumerate()
        .filter(|(_, pixel)| **pixel != ground)
        .map(|(at, _)| at % 120)
        .collect();
    assert!(!inked.is_empty(), "the arrow is drawn");
    assert!(inked.iter().all(|x| (98..114).contains(x)), "{inked:?}");
}

/// Fourteen sounds: longer than a menu shows at once, so the list has a search.
const SOUNDS: [&str; 14] = [
    "Kick", "Snare", "Clap", "Hat", "Open hat", "Ride", "Crash", "Tom", "Rim", "Shaker", "Bass",
    "Sub bass", "Pad", "Lead",
];

fn sounds(typed: &str) -> super::Select<'static, &'static str, &'static str> {
    select(SOUNDS, Some("Kick"))
        .name("Sound")
        .on_select(|sound| sound)
        .group(0, "Drums")
        .group(10, "Synths")
        .search(typed, ("Search", "No matches"), |_| "typed")
}

/// A long list with a search: the search row first, then only the options holding what is typed
/// (any case), with the captions of the groups that keep one.
#[test]
fn a_search_keeps_the_options_that_hold_what_is_typed() {
    let part = sounds("BASS");
    let entries = part.entries(&|sound| sound, true);
    assert!(matches!(entries[0], super::Entry::Search(_)));
    let shown: Vec<String> = entries
        .iter()
        .filter_map(|entry| match entry {
            super::Entry::Item(item) => Some(format!("item {}", item.label)),
            super::Entry::Group(label) => Some(format!("group {label}")),
            _ => None,
        })
        .collect();
    assert_eq!(shown, ["group Synths", "item Bass", "item Sub bass"]);
    // Nothing typed: every option, both captions.
    let all = sounds("").entries(&|sound| sound, true);
    assert_eq!(
        all.iter()
            .filter(|entry| matches!(entry, super::Entry::Item(_)))
            .count(),
        SOUNDS.len()
    );
}

/// The words of the items a search for `typed` leaves, where a sound is also found by its tags.
fn found_by_tags(typed: &str) -> Vec<String> {
    let tagged = sounds(typed).tags(|sound| match *sound {
        "Bass" => "Warm short".into(),
        "Pad" => "warm slow".into(),
        _ => String::new(),
    });
    (tagged.entries(&|sound| sound, true).iter())
        .filter_map(|entry| match entry {
            super::Entry::Item(item) => Some(item.label.to_string()),
            _ => None,
        })
        .collect()
}

/// A tag finds an option whose own words do not hold it, in any case, and is not shown.
#[test]
fn an_option_is_found_by_its_tags() {
    assert_eq!(found_by_tags("wARM"), ["Bass", "Pad"]);
    assert_eq!(found_by_tags("bass"), ["Bass", "Sub bass"]);
    assert!(found_by_tags("glass").is_empty());
}

/// Each word is looked for by itself: one may be a tag and the other a part of the name.
#[test]
fn the_words_of_a_search_stand_in_any_order() {
    assert_eq!(found_by_tags("slow warm"), ["Pad"]);
    assert_eq!(found_by_tags("warm  bass"), ["Bass"]);
    assert_eq!(found_by_tags("hat open"), ["Open hat"]);
    assert!(found_by_tags("warm kick").is_empty());
}

/// A short list is seen whole: no search row.
#[test]
fn a_short_list_has_no_search() {
    let part = formats(Some("PDF")).on_select(|format| format).search(
        "",
        ("Search", "No matches"),
        |_| "typed",
    );
    let entries = part.entries(&|format| format, true);
    assert!(
        !entries
            .iter()
            .any(|entry| matches!(entry, super::Entry::Search(_)))
    );
}

/// Enter with nothing chosen takes the first option found; closing the menu empties the search.
#[test]
fn enter_takes_the_first_option_found_and_empties_the_search() {
    let steps = [
        moved(PLATE),
        press(PLATE),
        release(PLATE),
        key(Named::Enter),
    ];
    assert_eq!(
        run(corner(sounds("hat").into()), ROOM, &steps),
        ["Hat", "typed"]
    );
}

/// The search field has the focus once the list is open: a letter goes into it.
#[test]
fn typing_in_an_open_list_goes_to_its_search() {
    let letter = (
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Character("s".into()),
            modified_key: Key::Character("s".into()),
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: Location::Standard,
            modifiers: Modifiers::empty(),
            text: Some("s".into()),
            repeat: false,
        }),
        PLATE,
    );
    let steps = [
        moved(PLATE),
        press(PLATE),
        release(PLATE),
        moved(row(3)),
        letter,
    ];
    assert!(run(corner(sounds("").into()), ROOM, &steps).contains(&"typed"));
}

/// Nothing found: no option is left, and Enter takes nothing.
#[test]
fn nothing_found_takes_nothing_on_enter() {
    let entries = sounds("zz").entries(&|sound| sound, true);
    assert!(
        !entries
            .iter()
            .any(|entry| matches!(entry, super::Entry::Item(_)))
    );
    let steps = [
        moved(PLATE),
        press(PLATE),
        release(PLATE),
        key(Named::Enter),
    ];
    assert!(run(corner(sounds("zz").into()), ROOM, &steps).is_empty());
}

/// A menu with the face of a select: as tall and as wide as a select of the same words, and a press
/// opens its menu; an item gives its message.
#[test]
fn a_menu_with_the_face_of_a_select_opens_its_menu() {
    use crate::parts::menu::Entry;
    let menu = || {
        super::dropdown(
            "Filter",
            vec![
                Entry::check("Drums", "", true, "drums"),
                Entry::item("Clear filters", "", "clear"),
            ],
        )
        .name("Filter")
    };
    let face = size_of(menu().into());
    let like = size_of(select(["Filter"], Some("Filter")).on_select(|_| "x").into());
    assert_eq!(face, like);
    let steps = [
        moved(PLATE),
        press(PLATE),
        release(PLATE),
        moved(row(1)),
        press(row(1)),
        release(row(1)),
    ];
    assert_eq!(run(corner(menu().into()), ROOM, &steps), ["clear"]);
}

/// A menu with nothing chosen says its placeholder in the ink of a select with nothing chosen; words of
/// its own take the place of it.
#[test]
fn a_menu_face_with_nothing_chosen_is_quiet() {
    use crate::parts::menu::Entry;
    let menu = |words: &'static str| {
        super::dropdown(words, vec![Entry::item("Warm", "", "warm")])
            .placeholder("Preset")
            .width(118.0)
    };
    let shot = |part: Element<'static, &'static str>| {
        crate::testing::pixels(corner(part), Size::new(160.0, 40.0), 1.0)
    };
    let empty = shot(menu("").into());
    let like = select(["Warm"], None).placeholder("Preset").width(118.0);
    assert!(empty == shot(like.on_select(|_| "warm").into()));
    let said = select(["Preset"], Some("Preset")).width(118.0);
    let said = shot(said.on_select(|_| "warm").into());
    assert!(empty != said);
    assert!(shot(menu("Preset").into()) == said);
}

/// A menu with the face of a select that opens to the left: its right edge at the plate's right
/// edge, so a press left of the plate lands on its rows.
#[test]
fn a_menu_face_can_open_to_the_left() {
    use crate::parts::menu::Entry;
    let view = iced::widget::container(
        super::dropdown("Folders", vec![Entry::item("Fold all", "", "fold")])
            .name("Folders")
            .open_left()
            .menu_width(200.0),
    )
    .width(Length::Fill)
    .align_x(iced::alignment::Horizontal::Right)
    .into();
    let plate = Point::new(ROOM.width - 20.0, 12.0);
    let row = Point::new(ROOM.width - 180.0, 24.0 + 6.0 + 10.0);
    let steps = [
        moved(plate),
        press(plate),
        release(plate),
        moved(row),
        press(row),
        release(row),
    ];
    assert_eq!(run(view, ROOM, &steps), ["fold"]);
}

/// A menu face with an icon and no words is an icon and its arrow: no "…" for the empty words, and
/// it is no wider than the icon, the arrow and the pads.
#[test]
fn a_menu_face_of_an_icon_alone_shows_no_ellipsis() {
    use crate::parts::menu::Entry;
    let face = || -> Element<'static, &'static str> {
        super::dropdown("", vec![Entry::item("Fold all", "", "fold")])
            .glyph(Icon::ADD)
            .name("Folders")
            .into()
    };
    let mut words = crate::testing::texts(face(), ROOM);
    // Squeezed narrower than itself, it still cuts nothing.
    words.extend(crate::testing::texts(
        container(face()).width(20.0).into(),
        ROOM,
    ));
    assert!(
        !words.iter().any(|(w, _)| w.contains('…')),
        "an ellipsis on an icon face: {words:?}"
    );
    let with_words = size_of(
        super::dropdown("Folders", vec![Entry::item("Fold all", "", "fold")])
            .glyph(Icon::ADD)
            .into(),
    );
    assert!(size_of(face()).width < with_words.width);
}

/// A menu face that is on says so (`aria-pressed`): pressed in its meaning; off by default.
#[test]
fn a_menu_face_can_be_on() {
    use crate::parts::menu::Entry;
    let face = |on: bool| -> Element<'static, &'static str> {
        super::dropdown("", vec![Entry::item("Clear filters", "", "clear")])
            .glyph(Icon::ADD)
            .name("Filter")
            .checked(on)
            .into()
    };
    let pressed = |view| {
        crate::testing::parts(view, ROOM)
            .into_iter()
            .find(|part| part.meaning.name == "Filter")
            .map(|part| part.meaning.state.pressed)
    };
    assert_eq!(pressed(face(true)), Some(Some(true)));
    assert_eq!(pressed(face(false)), Some(None));
}

/// A closed list asks its options for nothing but the shown one when its width is given: a window of
/// lists over hundreds of names pays for their plates only.
#[test]
fn a_closed_list_does_not_go_through_its_options() {
    use std::cell::Cell;
    use std::rc::Rc;

    let asked = Rc::new(Cell::new(0));
    let list = |asked: &Rc<Cell<usize>>| -> Element<'static, usize> {
        let asked = Rc::clone(asked);
        container(
            select((0..500).collect::<Vec<usize>>(), Some(7))
                .width(200)
                .on_select(move |option| {
                    asked.set(asked.get() + 1);
                    option
                }),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    };
    assert!(run(list(&asked), ROOM, &[moved(PLATE)]).is_empty());
    assert_eq!(asked.get(), 0);
    let open = [moved(PLATE), press(PLATE), release(PLATE)];
    assert!(run(list(&asked), ROOM, &open).is_empty());
    assert_eq!(asked.get(), 500, "an open one goes through them once");
}
