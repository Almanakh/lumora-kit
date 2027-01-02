use std::cell::RefCell;
use std::rc::Rc;

use iced::advanced::clipboard::{self, Clipboard};
use iced::keyboard::{self, key};
use iced::{Element, Event, Point, Size, mouse, window};
use iced_test::runtime::user_interface::{Cache, UserInterface};

use super::*;
use crate::testing::texts;
use crate::testing::touch::{Step, moved, press, release, run as touched};

const ROOM: Size = Size::new(240.0, 200.0);
const TEXT: &str = "The boat leaves at nine. Be on the pier a quarter of an hour before, with your \
                    ticket and something warm: it is cold out on the water.";
/// In the first line of a text at the corner of the window.
const LINE: f32 = 10.0;

/// The words that are seen and how high they stand.
fn seen(part: Prose<'static, ()>, width: f32) -> (String, f32) {
    let (words, bounds) = texts(part.into(), Size::new(width, 400.0)).remove(0);
    (words, bounds.height)
}

#[test]
fn a_long_text_ends_in_dots_after_its_lines() {
    let line = seen(paragraph("a"), 240.0).1;
    let (whole, height) = seen(paragraph(TEXT), 240.0);
    assert_eq!(whole, TEXT);
    assert!(height > 3.0 * line - 0.5);
    for most in 1..=2 {
        let (words, height) = seen(paragraph(TEXT).lines(most), 240.0);
        assert!(
            (height - most as f32 * line).abs() < 0.5,
            "{most}: {height}"
        );
        let start = words.strip_suffix('…').expect("the dots");
        assert!(TEXT.starts_with(start), "{words}");
        // As much as fits: the next words would not.
        assert!(start.len() > most * 25, "{words}");
    }
    // With room for it a text is whole, and so is one that is short.
    assert_eq!(seen(paragraph(TEXT).lines(9), 240.0).0, TEXT);
    assert_eq!(seen(paragraph("a").lines(1), 240.0).0, "a");
}

#[test]
fn the_dots_stand_after_a_line_that_ends_by_itself() {
    let (words, _) = seen(paragraph("One\nTwo\nThree").lines(2), 240.0);
    assert_eq!(words, "One\nTwo…");
    // Pieces are cut as one text, and the dots are in the last that is seen.
    let part = paragraph([run("One ").strong(), run("two three four five").mark()]).lines(1);
    let (words, _) = seen(part, 60.0);
    assert!(
        words.starts_with("One tw") && words.ends_with('…'),
        "{words}"
    );
}

/// The text of a window that was made narrower and wider again is what it was.
#[test]
fn the_cut_follows_the_width() {
    let mut renderer = crate::testing::renderer("tiny-skia").expect("tiny-skia");
    let mut cache = Cache::default();
    let mut words = |width: f32| {
        struct Texts(String);
        impl iced::advanced::widget::Operation for Texts {
            fn traverse(
                &mut self,
                operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation),
            ) {
                operate(self);
            }
            fn text(&mut self, _: Option<&iced::widget::Id>, _: iced::Rectangle, text: &str) {
                text.clone_into(&mut self.0);
            }
        }
        let view: Element<'static, ()> = paragraph(TEXT).lines(1).into();
        let mut ui = UserInterface::build(
            view,
            Size::new(width, 100.0),
            std::mem::take(&mut cache),
            &mut renderer,
        );
        let mut texts = Texts(String::new());
        ui.operate(&renderer, &mut texts);
        cache = ui.into_cache();
        texts.0
    };
    let wide = words(240.0);
    let narrow = words(100.0);
    assert!(narrow.len() < wide.len());
    assert_eq!(words(240.0), wide);
}

/// What [`copied_in`] gives in a window as wide as [`ROOM`].
fn copied(part: Prose<'static, ()>, steps: &[Step]) -> Option<String> {
    copied_in(part, ROOM.width, steps)
}

/// Copies what is chosen after `steps` in a window of `part`; Ctrl C is pressed as on a keyboard that
/// types other letters.
pub(in crate::parts) fn copied_in(
    view: impl Into<Element<'static, ()>>,
    width: f32,
    steps: &[Step],
) -> Option<String> {
    struct Kept(Rc<RefCell<Option<String>>>);
    impl Clipboard for Kept {
        fn read(&self, _: clipboard::Kind) -> Option<String> {
            None
        }
        fn write(&mut self, _: clipboard::Kind, contents: String) {
            *self.0.borrow_mut() = Some(contents);
        }
    }
    let copy = Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Character("\u{441}".into()),
        modified_key: keyboard::Key::Character("\u{441}".into()),
        physical_key: key::Physical::Code(key::Code::KeyC),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::COMMAND,
        text: None,
        repeat: false,
    });
    let mut renderer = crate::testing::renderer("tiny-skia").expect("tiny-skia");
    let room = Size::new(width, ROOM.height);
    let mut ui = UserInterface::build(view.into(), room, Cache::default(), &mut renderer);
    let kept = Rc::new(RefCell::new(None));
    let mut clipboard = Kept(Rc::clone(&kept));
    let frame = Event::Window(window::Event::RedrawRequested(crate::motion::now()));
    let last = steps.last().map_or(Point::ORIGIN, |step| step.1);
    for (event, at) in steps.iter().cloned().chain([(copy, last)]) {
        for event in [event, frame.clone()] {
            let _ = ui.update(
                &[event],
                mouse::Cursor::Available(at),
                &mut renderer,
                &mut clipboard,
                &mut Vec::new(),
            );
        }
    }
    kept.take()
}

#[test]
fn words_are_chosen_with_the_mouse_and_copied() {
    let far = Point::new(230.0, 190.0);
    let at = |x: f32| Point::new(x, LINE);
    let part = || paragraph("one two\nthree").selectable();
    let drag = |from: Point, to: Point| vec![press(from), moved(to), release(to)];
    assert_eq!(
        copied(part(), &drag(at(0.0), far)).as_deref(),
        Some("one two\nthree")
    );
    // From the end to the start it is the same words.
    assert_eq!(
        copied(part(), &drag(Point::new(46.0, 30.0), at(0.0))).as_deref(),
        Some("one two\nthree")
    );
    let click = |x: f32| [press(at(x)), release(at(x))];
    let twice = [click(4.0), click(4.0)].concat();
    assert_eq!(copied(part(), &twice).as_deref(), Some("one"));
    let thrice = [click(4.0), click(4.0), click(4.0)].concat();
    assert_eq!(copied(part(), &thrice).as_deref(), Some("one two"));
    // A click alone chooses nothing, and a press beside the text lets go of what was chosen.
    assert_eq!(copied(part(), &click(4.0)), None);
    let let_go = [twice.clone(), vec![press(Point::new(200.0, 150.0))]].concat();
    assert_eq!(copied(part(), &let_go), None);
    // A text that was not told so is not chosen.
    assert_eq!(copied(paragraph("one two"), &twice), None);
}

#[test]
fn a_link_answers_a_click_on_its_words() {
    let part = || paragraph([run("Read "), run("the guide").link(7), run(" first")]);
    let click = |x: f32| {
        let at = Point::new(x, LINE);
        touched(part().into(), ROOM, &[press(at), release(at)])
    };
    assert_eq!(click(50.0), [7]);
    assert_eq!(click(8.0), Vec::<i32>::new());
    // Let go beside it, it says nothing.
    let away = [
        press(Point::new(50.0, LINE)),
        release(Point::new(8.0, LINE)),
    ];
    assert_eq!(touched(part().into(), ROOM, &away), Vec::<i32>::new());
}

#[test]
fn a_heading_is_found_by_its_words() {
    let found = crate::testing::parts::<()>(heading(Level::Two, "Boats").into(), ROOM);
    assert_eq!(found[0].meaning.role, Role::Heading);
    assert_eq!(found[0].meaning.name, "Boats");
}

#[test]
fn a_list_stands_in_one_line_and_an_article_has_its_rooms() {
    let left = |list: List<'static, ()>| -> Vec<f32> {
        texts(list.into(), ROOM)
            .iter()
            .filter(|(words, _)| !words.ends_with('.'))
            .map(|(_, bounds)| bounds.x)
            .collect()
    };
    assert_eq!(left(list(["a", "b"])), [INDENT, INDENT]);
    let numbers = left(numbered(["a", "b", "c"]).start(98));
    assert!(numbers[0] > INDENT);
    assert!(numbers.iter().all(|x| *x == numbers[0]), "{numbers:?}");

    let page: Element<'static, ()> = article([
        "a".into(),
        heading(Level::Three, "b").into(),
        "c".into(),
        "d".into(),
        list(["e"]).into(),
    ]);
    let lines = texts(page, ROOM);
    let rooms: Vec<f32> = lines
        .windows(2)
        .map(|pair| (pair[1].1.y - pair[0].1.y - pair[0].1.height).round())
        .collect();
    assert_eq!(rooms, [BEFORE_HEADING, scale::SPACE_1, GAP, scale::SPACE_1]);
}

/// The line of a quote is as high as its words, also where there is more room.
#[test]
fn a_quote_is_as_high_as_its_words() {
    let view: Element<'static, ()> =
        self::column![quote("a"), Element::from(paragraph("b"))].into();
    let lines = texts(view, ROOM);
    assert!((lines[1].1.y - lines[0].1.height).abs() < 0.5, "{lines:?}");
}

/// A long line of code is not broken: the plate has the width it is given and scrolls.
#[test]
fn a_line_of_code_is_whole() {
    let long = "let mut something_very_long = another_thing.that_is_even_longer(than_this);";
    let (words, bounds) = texts::<()>(code_block(long).into(), ROOM).remove(0);
    assert_eq!(words, long);
    assert!(bounds.width > ROOM.width);
    assert_eq!(bounds.height, paragraph::<()>("a").line());
}

/// Pieces over the line and under it leave the lines of a text where they were, as in a page where
/// `sub` and `sup` have no height of their own.
#[test]
fn a_piece_over_the_line_moves_no_line() {
    let words = |how: fn(Run<'static, ()>) -> Run<'static, ()>| {
        let piece = || how(run("2"));
        paragraph([
            "The deck is 120 m".into(),
            piece(),
            " of oak, and the rest of it, 40 m".into(),
            piece(),
            ", is pine from the north".into(),
        ])
    };
    let plain = seen(words(|run| run), 200.0);
    assert_eq!(seen(words(Run::sup), 200.0), plain);
    assert_eq!(seen(words(Run::sub), 200.0), plain);
}

/// The number of a note is pressed where it is seen: over the line.
#[test]
fn a_link_over_the_line_is_pressed_there() {
    let note = || paragraph(["".into(), run("[1]").sup().link(())]);
    let size = standard::text(scale::TEXT_BASE);
    let (_, height) = seen(note(), 240.0);
    // The middle of its figures, from the top of the text.
    let up = height / 2.0 - 0.5 * MOVED * size;
    let at = Point::new(4.0, up);
    let sent = touched(note().into(), ROOM, &[press(at), release(at)]);
    assert_eq!(sent.len(), 1);
}

/// Room between the letters makes a text wider, by so much after each, and a cut text has fewer words.
#[test]
fn letters_with_room_between_them_take_more_of_the_line() {
    let wide = |em| {
        let part: Element<'static, ()> = paragraph("Departures").tracking(em).into();
        texts(part, ROOM).remove(0).1.width
    };
    let size = standard::text(scale::TEXT_BASE);
    assert!((wide(0.1) - wide(0.0) - 10.0 * 0.1 * size).abs() < 0.1);
    assert!(wide(-0.05) < wide(0.0));
    let cut = |em| seen(paragraph(TEXT).lines(1).tracking(em), 240.0).0.len();
    assert!(cut(0.2) < cut(0.0));
    // A piece has its own room, whatever the text says.
    let own: Prose<'static, ()> = paragraph([run("Departures").tracking(0.0)]).tracking(0.1);
    assert!((texts(own.into(), ROOM).remove(0).1.width - wide(0.0)).abs() < 0.1);
}

/// A word broken at the end of a line is one word for the mouse, the clipboard and a reader of the window.
#[test]
fn a_broken_word_is_taken_and_copied_whole() {
    let words = "Unbelievable circumstances, notwithstanding";
    let places = |word: &str| (2..word.len()).step_by(2).collect::<Vec<_>>();
    let part = || paragraph(words).hyphens(places).selectable();
    let (read, height) = seen(part(), 120.0);
    assert_eq!(read, words);
    let (_, plain) = seen(paragraph(words), 120.0);
    assert!(height <= plain, "{height} in place of {plain}");
    // The second line begins with the other half of the word.
    let under = Point::new(4.0, LINE + 24.0);
    let click = |at| [press(at), release(at)];
    let twice = [click(under), click(under)].concat();
    let word = copied_in(part(), 120.0, &twice).expect("a word");
    assert!(words.contains(&word) && word.len() > 10, "{word}");
    let far = Point::new(118.0, 190.0);
    let all = [press(Point::new(0.0, LINE)), moved(far), release(far)];
    assert_eq!(copied_in(part(), 120.0, &all).as_deref(), Some(words));
}

/// A text aligned in its room stands there in the room, not only its lines among themselves.
#[test]
fn the_lines_stand_where_they_are_aligned() {
    let ends = |align: Alignment| {
        let view: Element<'static, ()> = paragraph("aaaa aaaa aaaa\nbbb").align(align).into();
        let seen = crate::testing::pixels(view, Size::new(300.0, 60.0), 1.0);
        let inked = |x: usize, rows: std::ops::Range<usize>| {
            rows.into_iter()
                .any(|y| seen[(y * 300 + x) * 4..][..3] != seen[..3])
        };
        // The first line and the second.
        [1..20, 21..40].map(|rows| {
            let mut ink = (0..300).filter(|x| inked(*x, rows.clone()));
            let first = ink.next().expect("a line");
            (first, 300 - ink.next_back().unwrap_or(first))
        })
    };
    for (left, _) in ends(Alignment::Left) {
        assert!(left < 3, "{left}");
    }
    for (_, right) in ends(Alignment::Right) {
        assert!(right < 4, "{right}");
    }
    for (left, right) in ends(Alignment::Center) {
        assert!(left.abs_diff(right) < 4 && left > 90, "{left} {right}");
    }
}
