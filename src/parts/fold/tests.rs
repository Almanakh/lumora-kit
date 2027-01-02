//! Tests of the fold: what the arrow asks for, what a folded body hears, how the height moves.

use std::time::Duration;

use iced::keyboard::{self, Modifiers};
use iced::mouse::Cursor;
use iced::widget::{button, column, container, text};
use iced::{Color, Element, Event, Length, Point, Size};

use super::{Fold, Toggle, fold, under};
use crate::motion;
use crate::parts::list_row::row_of;
use crate::testing::Film;
use crate::testing::touch::{Step, press, release, run};

#[derive(Debug, Clone, PartialEq)]
enum Heard {
    Toggle(Toggle),
    Body,
    Shut,
}

const ROOM: Size = Size::new(300.0, 200.0);
/// The arrow's cell: the first 16 px of the head, which is 24 high at the top of the window.
const ARROW: Point = Point::new(8.0, 12.0);
/// The head's words, past the arrow.
const HEAD: Point = Point::new(80.0, 12.0);
/// Under the head, where an open body lies.
const BODY: Point = Point::new(80.0, 40.0);

fn view(open: bool) -> Element<'static, Heard> {
    let head = container(text("Reverb")).height(24).center_y(24);
    let body = button(text("Body").height(40))
        .on_press(Heard::Body)
        .width(200);
    container(fold(head, body, open).on_toggle(Heard::Toggle))
        .width(280)
        .into()
}

fn alt(held: bool) -> Step {
    let modifiers = if held {
        Modifiers::ALT
    } else {
        Modifiers::empty()
    };
    (
        Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)),
        ARROW,
    )
}

fn click(at: Point) -> [Step; 2] {
    [press(at), release(at)]
}

#[test]
fn the_arrow_asks_to_open_a_folded_fold_and_to_fold_an_open_one() {
    assert_eq!(
        run(view(false), ROOM, &click(ARROW)),
        [Heard::Toggle(Toggle {
            open: true,
            all: false
        })]
    );
    assert_eq!(
        run(view(true), ROOM, &click(ARROW)),
        [Heard::Toggle(Toggle {
            open: false,
            all: false
        })]
    );
}

#[test]
fn alt_on_the_arrow_asks_for_every_fold() {
    let steps = [alt(true), press(ARROW), release(ARROW)];
    assert_eq!(
        run(view(true), ROOM, &steps),
        [Heard::Toggle(Toggle {
            open: false,
            all: true
        })]
    );
    let steps = [alt(true), alt(false), press(ARROW), release(ARROW)];
    assert_eq!(
        run(view(false), ROOM, &steps),
        [Heard::Toggle(Toggle {
            open: true,
            all: false
        })]
    );
}

#[test]
fn the_words_of_the_head_are_not_the_arrow() {
    assert_eq!(run(view(false), ROOM, &click(HEAD)), []);
}

#[test]
fn an_open_body_hears_the_mouse_and_a_folded_one_does_not() {
    assert_eq!(run(view(true), ROOM, &click(BODY)), [Heard::Body]);
    assert_eq!(run(view(false), ROOM, &click(BODY)), []);
}

// ---- how the body moves --------------------------------------------------------------------

/// The colour of a strip right under the fold: where it stands, the fold ends.
const MARK: Color = Color {
    r: 1.0,
    g: 0.0,
    b: 1.0,
    a: 1.0,
};
const FRAME: Duration = Duration::from_micros(16_667);
/// Under the rows, where nothing answers.
const AWAY: Point = Point::new(150.0, 195.0);

/// A fold of `rows` rows with the strip under it.
fn marked(open: bool, rows: usize) -> Element<'static, Heard> {
    let head = container(text("Reverb")).height(24).center_y(24);
    let body = iced::widget::Column::with_children((0..rows).map(|at| {
        row_of(container(text(at.to_string())).height(20))
            .on_press(Heard::Body)
            .width(200)
            .into()
    }));
    let strip = container(iced::widget::space().height(2))
        .width(Length::Fill)
        .style(|_| container::Style::default().background(MARK));
    container(column![
        Element::from(fold(head, body, open).on_toggle(Heard::Toggle)),
        strip
    ])
    .width(280)
    .into()
}

/// The height of the fold in a frame.
fn height(film: &mut Film, open: bool, rows: usize) -> usize {
    let (_, frame) = film.frame(marked(open, rows), &[], Cursor::Unavailable, true);
    (0..ROOM.height as usize)
        .find(|y| {
            let at = (y * ROOM.width as usize + 150) * 4;
            frame[at] > 250 && frame[at + 1] < 5 && frame[at + 2] > 250
        })
        .unwrap_or(ROOM.height as usize)
}

/// After a click on the arrow the body opens over time; a click midway turns it back from where it
/// is, and at rest it asks for no frames.
#[test]
fn the_body_opens_after_a_click_and_turns_back_from_where_it_is() {
    motion::freeze_now();
    let mut film = Film::new(ROOM, 1.0);
    let shut = height(&mut film, false, 4);
    assert!(!film.wants_frame);
    assert_eq!(film.click(marked(false, 4), ARROW).len(), 1);
    assert_eq!(
        height(&mut film, true, 4),
        shut,
        "nothing jumps on the click"
    );
    let mut was = shut;
    for _ in 0..3 {
        motion::advance(FRAME);
        let now = height(&mut film, true, 4);
        assert!(now > was, "{was} → {now}");
        was = now;
    }
    let whole = shut + 4 + 4 * 20;
    assert!(was < whole, "midway: {was}");
    // Folded again midway: it shuts from where it was, not from fully open.
    let _ = film.click(marked(true, 4), ARROW);
    assert_eq!(height(&mut film, false, 4), was);
    while film.wants_frame {
        motion::advance(FRAME);
        let now = height(&mut film, false, 4);
        assert!(now.abs_diff(was) < 24, "{was} → {now}");
        was = now;
    }
    assert_eq!(was, shut);
    motion::freeze(None);
}

/// A row is taken on the first frame, at the place it will have.
#[test]
fn a_row_hears_the_first_click_while_the_body_opens() {
    motion::freeze_now();
    let mut film = Film::new(ROOM, 1.0);
    let _ = height(&mut film, false, 4);
    let _ = film.click(marked(false, 4), ARROW);
    let _ = height(&mut film, true, 4);
    motion::advance(FRAME * 2);
    let _ = height(&mut film, true, 4);
    assert!(film.wants_frame, "still on its way");
    let first = Point::new(80.0, 30.0);
    assert_eq!(film.click(marked(true, 4), first), [Heard::Body]);
    motion::freeze(None);
}

/// What was not asked by a click in the fold is there at once: another item in its place, an undo,
/// Alt + click on every fold. So is everything with reduced motion.
#[test]
fn a_change_that_comes_by_itself_is_there_at_once() {
    motion::freeze_now();
    let open = |film: &mut Film| {
        let now = height(film, true, 4);
        assert!(!film.wants_frame);
        now
    };
    let mut film = Film::new(ROOM, 1.0);
    let shut = height(&mut film, false, 4);
    let whole = open(&mut film);
    assert_eq!(whole, shut + 4 + 4 * 20);

    // A click elsewhere is not a click here.
    let _ = height(&mut film, false, 4);
    let _ = film.click(marked(false, 4), AWAY);
    assert_eq!(open(&mut film), whole);

    // Nor is one long ago.
    let _ = height(&mut film, false, 4);
    let _ = film.click(marked(false, 4), HEAD);
    motion::advance(Duration::from_secs(2));
    assert_eq!(open(&mut film), whole);

    let _ = height(&mut film, false, 4);
    let held = Event::Keyboard(keyboard::Event::ModifiersChanged(Modifiers::ALT));
    let _ = film.frame(marked(false, 4), &[held], Cursor::Unavailable, false);
    let _ = film.click(marked(false, 4), ARROW);
    assert_eq!(open(&mut film), whole);
    let free = Event::Keyboard(keyboard::Event::ModifiersChanged(Modifiers::empty()));
    let _ = film.frame(marked(true, 4), &[free], Cursor::Unavailable, false);

    let _ = height(&mut film, false, 4);
    crate::testing::set_motion(false);
    let _ = film.click(marked(false, 4), ARROW);
    assert_eq!(open(&mut film), whole);
    crate::testing::set_motion(true);
    motion::freeze(None);
}

/// The body says once that it has gone: when its motion is over, and in the next frame if there is none.
#[test]
fn the_body_says_that_it_has_gone() {
    let view = |open: bool| -> Element<'static, Heard> {
        let body = container(text("Body")).height(80);
        fold(container(text("Reverb")).height(24), body, open)
            .on_toggle(Heard::Toggle)
            .on_shut(Heard::Shut)
            .into()
    };
    motion::freeze_now();
    let mut film = Film::new(ROOM, 1.0);
    let said =
        |film: &mut Film, open: bool| film.frame(view(open), &[], Cursor::Unavailable, false).0;
    assert_eq!(said(&mut film, false), [], "it was shut from the start");
    let _ = said(&mut film, true);
    let _ = film.click(view(true), ARROW);
    let mut frames = 0;
    let gone = loop {
        motion::advance(FRAME);
        let gone = said(&mut film, false);
        assert_eq!(
            gone.is_empty(),
            film.wants_frame,
            "not before the last frame"
        );
        if !gone.is_empty() {
            break gone;
        }
        frames += 1;
    };
    assert_eq!(gone, [Heard::Shut]);
    assert!(frames > 3, "{frames}");
    assert_eq!(said(&mut film, false), [], "once");

    // By itself: no motion, and it is said all the same.
    let _ = said(&mut film, true);
    assert_eq!(said(&mut film, false), [Heard::Shut]);
    motion::freeze(None);
}

/// A long body does not travel whole: what goes on past the window is there at once, and shutting
/// starts from the window's edge.
#[test]
fn a_long_body_moves_only_where_it_is_seen() {
    motion::freeze_now();
    let rows = 300;
    let mut film = Film::new(ROOM, 1.0);
    let shut = height(&mut film, false, rows);
    let _ = film.click(marked(false, rows), ARROW);
    let _ = height(&mut film, true, rows);
    motion::advance(FRAME);
    let first = height(&mut film, true, rows);
    // As a body that ends at the window's edge moves, not one of 6000 points.
    assert!(first > shut && first < shut + 40, "{first}");
    while film.wants_frame {
        motion::advance(FRAME);
        let _ = height(&mut film, true, rows);
    }
    let _ = film.click(marked(true, rows), ARROW);
    let _ = height(&mut film, false, rows);
    motion::advance(FRAME * 2);
    let going = height(&mut film, false, rows);
    assert!(going < ROOM.height as usize && going > shut, "{going}");
    motion::freeze(None);
}

/// A fold built open is open at once: nothing slides when a list first appears.
#[test]
fn a_new_fold_shows_its_state_at_once() {
    let mut film = Film::new(ROOM, 1.0);
    let whole = height(&mut film, true, 4);
    assert!(!film.wants_frame);
    assert_eq!(whole, 24 + 4 + 4 * 20);
}

/// Rows of 20 points under a head of 24.
fn rows(count: usize) -> Element<'static, Heard> {
    iced::widget::Column::with_children(
        (0..count).map(|at| container(text(at.to_string())).height(20).into()),
    )
    .into()
}

fn head(words: &'static str) -> Element<'static, Heard> {
    container(text(words)).height(24).width(Length::Fill).into()
}

/// A folder in an open folder opens as fast as one that lies by itself: the edge of the outer one,
/// which only follows it, is not the edge of the window.
#[test]
fn a_fold_inside_a_fold_opens_as_fast_as_any() {
    motion::freeze_now();
    let room = Size::new(300.0, 500.0);
    let height = |nested: bool| {
        let view = |open: bool| {
            let inner = under(head("Drums"), rows(10), open);
            let list = if nested {
                under(head("Project"), inner, true)
            } else {
                inner
            };
            let strip = container(iced::widget::space().height(2))
                .width(Length::Fill)
                .style(|_| container::Style::default().background(MARK));
            Element::from(column![Element::from(list), strip])
        };
        let mut film = Film::new(room, 1.0);
        let _ = film.frame(view(false), &[], Cursor::Unavailable, false);
        let at = Point::new(80.0, if nested { 40.0 } else { 12.0 });
        let _ = film.click(view(false), at);
        let _ = film.frame(view(true), &[], Cursor::Unavailable, false);
        [6, 13].map(|frames| {
            for _ in 0..frames {
                motion::advance(FRAME);
                let _ = film.frame(view(true), &[], Cursor::Unavailable, false);
            }
            let (_, frame) = film.frame(view(true), &[], Cursor::Unavailable, true);
            (0..room.height as usize)
                .find(|y| frame[(y * room.width as usize + 150) * 4 + 1] < 5)
                .expect("the strip under the fold")
        })
    };
    let (alone, nested) = (height(false), height(true));
    // The outer head and the gap under it.
    assert_eq!(nested, alone.map(|height| height + 28));
    assert!(alone[1] > 24 + 4 + 190, "it is open by then: {alone:?}");
    motion::freeze(None);
}

/// The gap is the caller's: a folder whose rows go on from its head stands as the list does.
#[test]
fn the_gap_under_the_head_is_the_callers() {
    let height = |fold: Fold<'static, Heard>| {
        let mut ui = iced_test::simulator::Simulator::with_size(
            iced_test::core::Settings::default(),
            ROOM,
            Element::from(fold),
        );
        ui.find("0").expect("the first row").bounds().y
    };
    let fold = || under(head("Drums"), rows(2), true);
    assert_eq!(height(fold().gap(1.0)) + 3.0, height(fold()));
}

/// Opened from another place — a menu, a key — a fold moves only if it was told to answer that.
#[test]
fn a_fold_opened_from_elsewhere_moves_when_it_is_told_to() {
    motion::freeze_now();
    let moves = |by_hand: bool, pressed: bool| {
        let view = |open: bool| {
            let fold = under(head("Drums"), rows(4), open);
            Element::from(if by_hand { fold.by_hand() } else { fold })
        };
        let mut film = Film::new(ROOM, 1.0);
        let _ = film.frame(view(false), &[], Cursor::Unavailable, false);
        motion::advance(Duration::from_secs(2));
        if pressed {
            let _ = film.click(view(false), AWAY);
        }
        let _ = film.frame(view(true), &[], Cursor::Unavailable, false);
        film.wants_frame
    };
    assert!(moves(true, true));
    assert!(!moves(true, false), "a command from outside");
    assert!(!moves(false, true));
    motion::freeze(None);
}

/// Rows on their way are seen through the colour the fold lies on; a fold in the body of another
/// lies on the same.
#[test]
fn the_ground_under_the_rows_is_that_of_the_outer_fold() {
    motion::freeze_now();
    let view = |open: bool| {
        let body = || {
            container(text("Words"))
                .width(200)
                .height(60)
                .style(|_| container::Style::default().background(Color::BLACK))
        };
        let inner = under(head("Drums"), body(), open);
        Element::from(under(head("Project"), inner, true).ground(MARK))
    };
    let mut film = Film::new(ROOM, 1.0);
    let _ = film.frame(view(false), &[], Cursor::Unavailable, false);
    let _ = film.click(view(false), Point::new(80.0, 40.0));
    let _ = film.frame(view(true), &[], Cursor::Unavailable, false);
    motion::advance(FRAME * 4);
    let (_, frame) = film.frame(view(true), &[], Cursor::Unavailable, true);
    let at = (60 * ROOM.width as usize + 190) * 4;
    let [r, g, b] = [frame[at], frame[at + 1], frame[at + 2]];
    assert!(r > 10 && b == r && g == 0, "{r} {g} {b}");
    motion::freeze(None);
}

/// The plus of a list under it turns into a cross with the list: at rest these are the two icons
/// themselves, midway neither.
#[test]
fn a_plus_turns_into_a_cross_with_its_list() {
    use crate::icon::Icon;
    use crate::parts::key::key;
    motion::freeze_now();
    let room = Size::new(60.0, 160.0);
    let view = |open: bool, turning: bool| -> Element<'static, Heard> {
        let plus = if turning {
            key(Icon::ADD).turning(open)
        } else {
            key(if open { Icon::CLOSE } else { Icon::ADD })
        };
        under(plus.on_press(Heard::Body), rows(4), open).into()
    };
    let mut film = Film::new(room, 1.0);
    let head = |film: &mut Film, open: bool, turning: bool| {
        let (_, frame) = film.frame(view(open, turning), &[], Cursor::Unavailable, true);
        frame[..30 * 60 * 4].to_vec()
    };
    let [plus, cross] = [false, true].map(|open| head(&mut Film::new(room, 1.0), open, false));
    assert!(head(&mut film, false, true) == plus);
    let _ = film.click(view(false, true), Point::new(12.0, 12.0));
    let _ = head(&mut film, true, true);
    motion::advance(Duration::from_secs(2));
    assert!(head(&mut film, true, true) == cross, "at rest");
    let _ = film.click(view(true, true), Point::new(12.0, 12.0));
    let _ = head(&mut film, false, true);
    motion::advance(FRAME * 4);
    let midway = head(&mut film, false, true);
    assert!(film.wants_frame && midway != plus && midway != cross);
    motion::freeze(None);
}

/// A card may stand in the head of a fold: when that fold opens, the arrow of the card stays.
#[test]
fn an_arrow_turns_with_its_own_body_only() {
    use crate::parts::chevron;
    motion::freeze_now();
    let view = |open: bool| {
        let ink = crate::theme::text();
        let arrow = chevron::turning(true, chevron::BOX, ink, ink);
        let card = under(arrow, rows(1), true);
        let head = column![card, container(text("Effects")).height(24)];
        Element::from(under(head, rows(3), open))
    };
    let mut film = Film::new(ROOM, 1.0);
    let mut card = |open: bool| {
        let (_, frame) = film.frame(view(open), &[], Cursor::Unavailable, true);
        (
            frame[..20 * ROOM.width as usize * 4].to_vec(),
            film.wants_frame,
        )
    };
    let rest = card(false).0;
    let _ = film.click(view(false), Point::new(80.0, 10.0));
    let mut card = |open: bool| {
        let (_, frame) = film.frame(view(open), &[], Cursor::Unavailable, true);
        (
            frame[..20 * ROOM.width as usize * 4].to_vec(),
            film.wants_frame,
        )
    };
    for frame in 0..8 {
        let (now, moves) = card(true);
        assert!(moves, "frame {frame}");
        assert!(now == rest, "frame {frame}");
        motion::advance(FRAME);
    }
    motion::freeze(None);
}

/// The tone of a column of pixels, how far each is from the first of them.
fn tones(frame: &[u8], x: usize, rows: std::ops::Range<usize>) -> Vec<u16> {
    let at = |y: usize| {
        let at = (y * ROOM.width as usize + x) * 4;
        [frame[at], frame[at + 1], frame[at + 2]]
    };
    let ground = at(ROOM.height as usize - 1);
    rows.map(|y| {
        at(y)
            .iter()
            .zip(ground)
            .map(|(a, b)| u16::from(a.abs_diff(b)))
            .sum()
    })
    .collect()
}

/// A thing filled to its edges — a button, a chosen row — comes with no bright line under it: what is
/// below its place is not seen clearer than the rest.
#[test]
fn a_filled_thing_on_its_way_has_no_line_under_it() {
    motion::freeze_now();
    for block in [true, false] {
        let view = |open: bool| {
            let body: Element<'static, Heard> = if block {
                crate::unfold::arrive(
                    container(text(""))
                        .width(200)
                        .height(40)
                        .style(|_| container::background(Color::WHITE)),
                )
            } else {
                row_of(text("")).checked(true).height(40).width(200).into()
            };
            // Room under it, or the edge of the fold would cut what is below its place.
            let body = column![body, iced::widget::space().height(90)];
            Element::from(under(head("Drums"), body, open).ground(Color::BLACK))
        };
        let on_black = |open: bool| {
            container(view(open))
                .width(Length::Fill)
                .height(Length::Fill)
                .style(|_| container::background(Color::BLACK))
                .into()
        };
        let mut film = Film::new(ROOM, 1.0);
        let _ = film.frame(on_black(false), &[], Cursor::Unavailable, false);
        let _ = film.click(on_black(false), HEAD);
        let mut seen = 0;
        for frame in 0..20 {
            let (_, shot) = film.frame(on_black(true), &[], Cursor::Unavailable, true);
            // The place of the thing: 28–68.
            let column = tones(&shot, 100, 28..80);
            let middle = column[16];
            let below = column[32..].iter().copied().max().unwrap_or(0);
            assert!(
                below <= middle + 6,
                "block {block}, frame {frame}: {column:?}"
            );
            seen += usize::from(middle > 0 && film.wants_frame);
            motion::advance(FRAME);
        }
        assert!(seen > 3, "it was on its way");
    }
    motion::freeze(None);
}

/// A plate that is the body of a fold is cut by no edge on the way: its lower corners are round in
/// every frame, as at rest.
#[test]
fn the_plate_under_a_head_keeps_its_corners_round() {
    use crate::parts::tray::tray;
    motion::freeze_now();
    let view = |open: bool| {
        let body = tray(
            iced::widget::space().height(100),
            Length::Fixed(200.0),
            Length::Shrink,
        );
        container(under(head("Drums"), body, open).ground(Color::WHITE))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::background(Color::WHITE))
            .into()
    };
    let mut film = Film::new(ROOM, 1.0);
    let _ = film.frame(view(false), &[], Cursor::Unavailable, false);
    let _ = film.click(view(false), HEAD);
    let mut seen = 0;
    for frame in 0..40 {
        let (_, shot) = film.frame(view(true), &[], Cursor::Unavailable, true);
        let middle = tones(&shot, 100, 28..180);
        let side = tones(&shot, 0, 28..180);
        let end = |column: &[u16]| column.iter().rposition(|tone| *tone > 6).unwrap_or(0);
        if end(&middle) > 30 {
            assert!(
                end(&side) + 2 <= end(&middle),
                "frame {frame}: the corner ends at {}, the plate at {}",
                end(&side),
                end(&middle)
            );
            seen += usize::from(film.wants_frame);
        }
        motion::advance(FRAME);
    }
    assert!(seen > 3, "it was on its way: {seen}");
    motion::freeze(None);
}
