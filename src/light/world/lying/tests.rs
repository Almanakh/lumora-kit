use iced::{Point, Size};

use super::*;

/// What is smoked in a panel leaves a clear edge, and all of the empty foot. A scene hears of it when the window
/// is drawn.
#[test]
fn a_panel_of_glass_is_clear_at_its_edge_and_its_foot() {
    let all = Rectangle::new(Point::ORIGIN, Size::new(800.0, 600.0));
    let b = Rectangle::new(Point::new(500.0, 40.0), Size::new(280.0, 500.0));
    let plate = Laid {
        b,
        radius: 12.0,
        low: false,
    };
    let mut lain = Lain::on(all, None);
    lain.plates[0] = Some(plate);
    let (whole, radius) = lain.smoked(&plate);
    assert_eq!((whole.x, whole.y, radius), (507.2, 43.2, 4.8));
    assert!((whole.y + whole.height - 532.8).abs() < 1e-3);
    let foot = Rectangle::new(Point::new(500.0, 300.0), Size::new(280.0, 240.0));
    lain.foot = Some(foot);
    let (short, _) = lain.smoked(&plate);
    assert!((short.y + short.height - 300.0).abs() < 1e-3);
    let lying = Lying::wait();
    assert_eq!(lying.plates().count(), 0, "not known yet");
    lying.is(lain);
    let plates: Vec<Plate> = lying.plates().collect();
    assert_eq!(
        (plates.len(), plates[0].bounds, plates[0].smoked),
        (1, b, short)
    );
    assert_eq!(Lying::NOTHING.plates().count(), 0);
}
