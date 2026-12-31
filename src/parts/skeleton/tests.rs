use super::*;
use crate::testing::{self, Film};

const ROOM: Size = Size::new(200.0, 60.0);

fn view() -> Element<'static, ()> {
    iced::widget::row![skeleton(40.0, 40.0).round(), lines(3)]
        .spacing(scale::SPACE_2)
        .into()
}

/// The pixels of a frame, by columns that differ from the ground in row `y`.
fn lit(at: Option<Duration>, y: usize) -> usize {
    let view: Element<'static, ()> = lines_at(3, at);
    let pixels = testing::pixels(view, ROOM, 1.0);
    let ground = testing::pixels(Element::<()>::from(iced::widget::space()), ROOM, 1.0);
    let row = |pixels: &[u8]| {
        let row = &pixels.as_chunks::<4>().0[y * ROOM.width as usize..][..ROOM.width as usize];
        row.to_vec()
    };
    let (shown, ground) = (row(&pixels), row(&ground));
    shown.iter().zip(&ground).filter(|(a, b)| a != b).count()
}

#[test]
fn it_breathes_while_it_is_seen_and_stands_with_reduced_motion() {
    let mut film = Film::new(ROOM, 1.0);
    film.frame(view(), &[], mouse::Cursor::Unavailable, false);
    assert!(film.moves);
    testing::set_motion(false);
    film.frame(view(), &[], mouse::Cursor::Unavailable, false);
    let wants = film.wants_frame;
    testing::set_motion(true);
    assert!(!wants);
}

#[test]
fn its_lines_take_the_room_of_a_text_and_the_last_is_shorter() {
    let line = theme::line_h(standard::text(scale::TEXT_SM));
    let middle = |at: usize| ((at as f32 + 0.5) * line) as usize;
    let still = Some(Duration::ZERO);
    assert_eq!(lit(still, middle(0)), 200);
    assert_eq!(lit(still, middle(1)), 200);
    assert_eq!(lit(still, middle(2)), 120);
    assert_eq!(lit(still, (3.0 * line) as usize + 2), 0);
}
