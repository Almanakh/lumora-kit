//! Tests of the list row and the tree row: the press, the cut of long words, the depth, the ring
//! and the contrast of what is written.

use iced::advanced::renderer::Headless;
use iced::advanced::widget::Id;
use iced::advanced::widget::operation::{self, Operation};
use iced::widget::{button, text};
use iced::{Element, Event, Length, Point, Rectangle, Size, mouse};
use iced_test::runtime::user_interface::{Cache, UserInterface};

use super::{HEIGHT, inks_on_fills, list_row, row_of};
use crate::state::Status;
use crate::testing::touch::{press, release, run};

const ROOM: Size = Size::new(240.0, HEIGHT);

fn pressed_at<T: 'static>(view: Element<'static, T>, at: Point) -> Vec<T> {
    run(view, ROOM, &[press(at), release(at)])
}

#[test]
fn a_press_on_the_row_gives_its_message() {
    let view = list_row("Report").on_press(1).into();
    assert_eq!(pressed_at(view, Point::new(100.0, 10.0)), [1]);
}

#[test]
fn a_row_without_an_action_gives_nothing() {
    let view: Element<'static, u8> = list_row("Report").into();
    assert!(pressed_at(view, Point::new(100.0, 10.0)).is_empty());
}

#[test]
fn a_press_the_trailing_part_takes_is_not_a_press_of_the_row() {
    let view = list_row("Report")
        .trailing(
            button(text("Go"))
                .padding(0)
                .width(40)
                .height(Length::Fill)
                .on_press(2),
        )
        .on_press(1)
        .into();
    let trailing = Point::new(ROOM.width - 30.0, 10.0);
    assert_eq!(pressed_at(view, trailing), [2]);
}

/// The words on the screen and where they stand.
fn words(view: Element<'static, ()>) -> Vec<(String, Rectangle)> {
    struct Words(Vec<(String, Rectangle)>);
    impl Operation for Words {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn text(&mut self, _id: Option<&Id>, bounds: Rectangle, text: &str) {
            self.0.push((text.to_owned(), bounds));
        }
    }
    let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        crate::testing::FONT,
        crate::standard::text(crate::standard::scale::TEXT_SM).into(),
        Some("tiny-skia"),
    ))
    .expect("tiny-skia");
    let mut ui = UserInterface::build(
        view,
        Size::new(ROOM.width, 100.0),
        Cache::default(),
        &mut renderer,
    );
    let mut found = Words(Vec::new());
    ui.operate(&renderer, &mut operation::black_box(&mut found));
    found.0
}

#[test]
fn words_that_do_not_fit_end_in_an_ellipsis() {
    let short = words(list_row("Report").on_press(()).into());
    assert!(short.iter().any(|(w, _)| w == "Report"), "{short:?}");
    let long = "A report with a name far too long for a row this narrow";
    let cut = words(list_row(long).note("12").on_press(()).into());
    let (shown, at) = cut
        .iter()
        .find(|(w, _)| w.starts_with("A report"))
        .expect("the words");
    assert!(shown.ends_with('…'), "{shown}");
    let note = cut.iter().find(|(w, _)| w == "12").expect("the note");
    assert!(at.x + at.width <= note.1.x, "the words end before the note");
}

#[test]
fn the_ring_is_drawn_only_while_the_row_is_found() {
    let shot = |level: f32| {
        let view: Element<'static, ()> = list_row("Report").found(level).on_press(()).into();
        crate::testing::pixels(view, ROOM, 1.0)
    };
    let plain: Element<'static, ()> = list_row("Report").on_press(()).into();
    assert_eq!(shot(0.0), crate::testing::pixels(plain, ROOM, 1.0));
    assert_ne!(shot(1.0), shot(0.0));
    assert_ne!(shot(1.0), shot(0.4));
}

#[test]
fn every_state_of_a_row_has_a_look_of_its_own() {
    let shot = |checked: bool, status: Status| {
        let view: Element<'static, ()> = list_row("Report")
            .checked(checked)
            .status(status)
            .on_press(())
            .into();
        crate::testing::pixels(view, ROOM, 1.0)
    };
    let looks = [
        shot(false, Status::Rest),
        shot(false, Status::Hover),
        shot(true, Status::Rest),
        shot(true, Status::Hover),
        shot(false, Status::Disabled),
    ];
    for (i, a) in looks.iter().enumerate() {
        for b in &looks[i + 1..] {
            assert_ne!(a, b);
        }
    }
    assert_eq!(
        shot(false, Status::Hover),
        shot(false, Status::Pressed),
        "a row has no look of its own while pressed"
    );
}

/// The chosen row under the mouse still looks chosen: a quiet step in brightness, the same hue, no
/// less colour.
#[test]
fn the_chosen_row_under_the_mouse_stays_in_the_colour_of_selection() {
    /// A neutral selection has next to no colour to lose: a rounding of its chroma is not a loss.
    const GREY: f32 = 0.002;
    let mut wrong = Vec::new();
    for theme in crate::testing::Theme::EVERY {
        crate::testing::update(|choice| {
            *choice = crate::testing::Choice {
                theme,
                ..crate::testing::Choice::default()
            };
        });
        let (_, [_, chosen, lit]) = inks_on_fills();
        let step = crate::ink::contrast(lit, chosen);
        let (from, to) = (crate::oklch::lch(chosen), crate::oklch::lch(lit));
        let turn = (to.h - from.h).to_degrees().rem_euclid(360.0);
        let turn = turn.min(360.0 - turn);
        if !(1.1..=1.25).contains(&step) || turn > 10.0 || to.c < from.c - GREY {
            wrong.push(format!(
                "{}: step {step:.2}, hue turns {turn:.1}°, chroma {:.3} → {:.3}",
                theme.name(),
                from.c,
                to.c
            ));
        }
    }
    crate::testing::rebuild();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What is written in a row is read in every state of the row, in both themes of the kit.
#[test]
fn the_words_and_the_note_read_on_every_fill() {
    let mut short = Vec::new();
    for theme in crate::testing::Theme::EVERY {
        crate::testing::update(|choice| {
            *choice = crate::testing::Choice {
                theme,
                ..crate::testing::Choice::default()
            };
        });
        let (inks, fills) = inks_on_fills();
        for (what, ink) in ["words", "note"].into_iter().zip(inks) {
            for (place, fill) in ["mouse", "chosen", "chosen, mouse"].into_iter().zip(fills) {
                let ratio = crate::ink::contrast(ink, fill);
                if ratio < crate::ink::TEXT_MIN {
                    short.push(format!("{} · {what} · {place}: {ratio:.2}", theme.name()));
                }
            }
        }
    }
    crate::testing::rebuild();
    assert!(short.is_empty(), "{short:#?}");
}

#[test]
fn a_row_on_down_says_the_press_at_once_and_the_drag_past_a_few_points() {
    #[derive(Debug, Clone, PartialEq)]
    enum Said {
        Press,
        Drag,
    }
    let view = || -> Element<'static, Said> {
        iced::widget::container(
            super::row_of(iced::widget::text("kick.wav"))
                .on_press_maybe(Some(Said::Press))
                .on_down(Some(Said::Drag)),
        )
        .width(200)
        .into()
    };
    let run = |moves: &[f32]| -> Vec<Said> {
        let mut ui = iced_test::Simulator::with_size(
            iced::Settings::default(),
            Size::new(300.0, 100.0),
            view(),
        );
        let at = Point::new(40.0, 10.0);
        ui.point_at(at);
        ui.simulate([Event::Mouse(mouse::Event::CursorMoved { position: at })]);
        ui.simulate([Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        ))]);
        for dx in moves {
            let to = Point::new(at.x + dx, at.y);
            ui.point_at(to);
            ui.simulate([Event::Mouse(mouse::Event::CursorMoved { position: to })]);
        }
        ui.simulate([Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        ))]);
        ui.into_messages().collect()
    };
    // A click: the press goes down at once, and the release says nothing more.
    assert_eq!(run(&[]), [Said::Press]);
    // A shake of the hand is not a drag.
    assert_eq!(run(&[2.0, 3.0]), [Said::Press]);
    // Past the threshold: one drag, however far it goes.
    assert_eq!(run(&[2.0, 6.0, 40.0]), [Said::Press, Said::Drag]);
}

/// The release that ends a drag is heard by the place under the mouse, as a `drop`; the release of a
/// press that went nowhere is the row's.
#[test]
fn a_drag_is_dropped_on_the_place_under_the_mouse() {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Said {
        Press,
        Drag,
        Drop,
    }
    let said = |to: iced::Point| {
        let row = row_of(iced::widget::text("a"))
            .on_press(Said::Press)
            .on_down(Some(Said::Drag));
        let place = iced::widget::mouse_area(iced::widget::space().width(200).height(200))
            .on_release(Said::Drop);
        let view = iced::widget::column![iced::widget::container(row).width(200).height(40), place];
        let mut ui =
            iced_test::Simulator::with_size(iced::Settings::default(), (200.0, 240.0), view);
        let mouse = |event| [iced::Event::Mouse(event)];
        let from = iced::Point::new(20.0, 10.0);
        ui.point_at(from);
        let _ = ui.simulate(mouse(iced::mouse::Event::ButtonPressed(
            iced::mouse::Button::Left,
        )));
        ui.point_at(to);
        let _ = ui.simulate(mouse(iced::mouse::Event::CursorMoved { position: to }));
        let _ = ui.simulate(mouse(iced::mouse::Event::ButtonReleased(
            iced::mouse::Button::Left,
        )));
        ui.into_messages().collect::<Vec<_>>()
    };
    assert_eq!(
        said(iced::Point::new(20.0, 120.0)),
        [Said::Press, Said::Drag, Said::Drop]
    );
    assert_eq!(said(iced::Point::new(21.0, 10.0)), [Said::Press]);
}

/// The ghost of a drag stands right of and below the mouse: the pointer and what is above it stay
/// in sight.
#[test]
fn the_ghost_follows_the_mouse_right_of_and_below_it() {
    for at in [Point::new(100.0, 50.0), Point::new(240.0, 300.0)] {
        let ghost = super::ghost_place(at);
        assert!(ghost.x > at.x && ghost.y > at.y, "{ghost:?} of {at:?}");
        assert_eq!(ghost, at + super::GHOST_OFFSET);
    }
}

/// The ghost is drawn only while the row is dragged: past the threshold, and gone on release.
#[test]
fn the_ghost_is_there_only_while_the_row_is_dragged() {
    let size = Size::new(300.0, 200.0);
    let view = || -> Element<'static, u8> {
        iced::widget::container(
            super::row_of(iced::widget::text("kick.wav"))
                .on_press_maybe(Some(0))
                .on_down(Some(1)),
        )
        .width(200)
        .into()
    };
    // Far from the row, where only the ghost can be: does anything differ from the empty frame?
    let far = Point::new(150.0, 150.0);
    let frames = crate::testing::drag_frames(
        view(),
        size,
        Point::new(40.0, 10.0),
        &[Point::new(42.0, 11.0), far],
    );
    let empty = crate::testing::pixels(view(), size, 1.0);
    let at = |frame: &[u8]| {
        let probe = super::ghost_place(far) + iced::Vector::new(10.0, 2.0);
        let i = (probe.y as usize * size.width as usize + probe.x as usize) * 4;
        frame[i..i + 4].to_vec()
    };
    assert_eq!(at(&frames[0]), at(&empty), "a shake is not a drag");
    assert_ne!(at(&frames[1]), at(&empty), "the ghost is at the mouse");
    assert_eq!(at(&frames[2]), at(&empty), "released: no ghost");
}

/// A row of content of its own takes the form of the table: its height, its sides, the middle.
#[test]
fn a_measured_row_has_the_form_of_the_table() {
    for kind in [crate::standard::LIST_ROW, crate::standard::LIST_ROW_TALL] {
        let room = Size::new(240.0, 100.0);
        let press = |y: f32| {
            let row = row_of(text("Report").size(10)).width(Length::Fill);
            let view: Element<'static, u8> = row.measure(kind).on_press(1).into();
            let at = Point::new(100.0, y);
            run(view, room, &[press(at), release(at)]).len()
        };
        assert_eq!((press(kind.height - 1.0), press(kind.height + 1.0)), (1, 0));

        let row = row_of(text("Report").size(10)).width(Length::Fill);
        let (_, at) = words(row.measure(kind).on_press(()).into()).remove(0);
        assert_eq!(at.x, kind.pad_left);
        assert!((at.center_y() - kind.height / 2.0).abs() < 0.6, "{at:?}");
    }
}
