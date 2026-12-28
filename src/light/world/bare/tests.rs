use iced::{Point, Size};

use super::*;

/// The bare places as rectangles: none lies over another, all of them are bare, and all that is bare is in
/// one.
#[test]
fn the_pieces_are_what_is_bare() {
    let rect = |x: f32, y: f32, width: f32, height: f32| {
        Rectangle::new(Point::new(x, y), Size::new(width, height))
    };
    const EDGE: f32 = 9.6;
    let all = rect(0.0, 0.0, 400.0, 300.0);
    let mut places = Bare::of(all, all);
    for b in [
        rect(5.0, 5.0, 250.0, 200.0),
        rect(5.0, 210.0, 250.0, 85.0),
        rect(260.0, 5.0, 135.0, 290.0),
    ] {
        places.plate(b, 12.0);
    }
    places.hole(rect(270.0, 180.0, 115.0, 105.0), true);
    let (opened, _) = places.holes().next().expect("the foot");
    assert_eq!(opened, [260.0, 180.0, 395.0, 295.0], "on to the edges");
    {
        let out: Vec<Edges> = places.pieces(EDGE).collect();
        assert!(out.len() < 24, "{}", out.len());
        for x in 0..400 {
            for y in 0..300 {
                let at = [x as f32 + 0.5, y as f32 + 0.5];
                let inside = |(plate, _): (Rectangle, f32)| holds(edges(plate.shrink(EDGE)), at);
                let covered = places.plates().any(inside);
                let bare = holds(opened, at) || !covered;
                let times = out.iter().filter(|one| holds(**one, at)).count();
                assert_eq!(times, usize::from(bare), "{at:?}");
            }
        }
    }
}
