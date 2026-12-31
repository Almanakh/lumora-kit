use super::*;
use crate::testing::{self, Film, advance, freeze_now};

const ROOM: Size = Size::new(100.0, 4.0);

fn view(share: Option<f32>) -> Element<'static, ()> {
    progress(share).name("Uploading").into()
}

#[test]
fn a_known_share_is_told_and_asks_for_no_frames() {
    let parts = testing::parts(view(Some(0.426)), ROOM);
    assert_eq!(parts[0].meaning.role, Role::ProgressBar);
    assert_eq!(parts[0].meaning.value.as_deref(), Some("43%"));
    let mut film = Film::new(ROOM, 1.0);
    film.frame(view(Some(0.4)), &[], mouse::Cursor::Unavailable, false);
    assert!(!film.wants_frame);
    assert_eq!(testing::parts(view(None), ROOM)[0].meaning.value, None);
}

#[test]
fn a_share_outside_the_track_is_its_end() {
    assert_eq!(progress(7.0).filled(), (0.0, 1.0));
    assert_eq!(progress(-1.0).filled(), (0.0, 0.0));
}

#[test]
fn an_unknown_one_goes_from_end_to_end_and_again() {
    freeze_now();
    let mut film = Film::new(ROOM, 1.0);
    film.frame(view(None), &[], mouse::Cursor::Unavailable, false);
    assert!(film.moves, "it asks for the next frame while it is seen");
    let at = |share: f32| progress(None).at(WAY.mul_f32(share)).filled();
    assert_eq!(at(0.0), (0.0, 0.0), "it comes from behind the left end");
    assert!(at(0.3).0 < at(0.5).0 && at(0.5).0 < at(0.7).0);
    assert!(
        (at(0.5).1 - at(0.5).0 - PIECE).abs() < 0.01,
        "whole in the middle"
    );
    assert!(at(0.999).0 > 0.99, "and goes behind the right one");
    assert!((at(1.4).0 - at(0.4).0).abs() < 0.001);
    // Two that began at different moments go together.
    let one = progress(None).filled();
    advance(Duration::from_millis(300));
    assert_ne!(progress(None).filled(), one);
}

#[test]
fn with_reduced_motion_it_stands_in_the_middle() {
    testing::set_motion(false);
    let (from, to) = progress(None).filled();
    let mut film = Film::new(ROOM, 1.0);
    film.frame(view(None), &[], mouse::Cursor::Unavailable, false);
    let wants = film.wants_frame;
    testing::set_motion(true);
    assert!((from - (1.0 - to)).abs() < 0.001 && from > 0.2);
    assert!(!wants);
}
