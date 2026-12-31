use super::*;
use crate::testing::{self, Film, touch};
use iced::Size;

const ROOM: Size = Size::new(500.0, 200.0);

fn way(count: usize, most: usize) -> Element<'static, usize> {
    let last = count - 1;
    let steps = (0..count).map(move |at| {
        let step = crumb(format!("Step {at}"));
        if at == last { step } else { step.on_press(at) }
    });
    breadcrumbs(steps).most(most).into()
}

/// The names of the steps that are seen, in their order.
fn seen(count: usize, most: usize) -> Vec<String> {
    let parts = testing::parts(way(count, most), ROOM);
    let steps = parts.iter().filter(|part| {
        let name = &part.meaning.name;
        name.starts_with("Step") || name == "More"
    });
    let mut names: Vec<String> = steps.map(|part| part.meaning.name.clone()).collect();
    names.dedup();
    names
}

#[test]
fn a_press_on_a_step_goes_there_and_the_open_one_says_nothing() {
    let parts = testing::parts(way(3, 9), ROOM);
    let find = |name: &str| parts.iter().find(|part| part.meaning.name == name);
    for (name, said) in [("Step 0", vec![0]), ("Step 1", vec![1]), ("Step 2", vec![])] {
        let part = find(name).expect("a step");
        assert_eq!(part.meaning.role, Role::Link);
        let at = part.bounds.center();
        assert_eq!(Film::new(ROOM, 1.0).click(way(3, 9), at), said, "{name}");
    }
    let open = find("Step 2").expect("the last one");
    assert_eq!(open.meaning.state.selected, Some(true));
}

#[test]
fn a_long_way_keeps_its_first_and_its_last_steps() {
    assert_eq!(seen(3, 3), ["Step 0", "Step 1", "Step 2"]);
    assert_eq!(seen(6, 3), ["Step 0", "More", "Step 4", "Step 5"]);
    assert_eq!(seen(6, 2), ["Step 0", "More", "Step 5"]);
    assert_eq!(seen(6, 0), ["Step 0", "More", "Step 5"], "two is the least");
}

#[test]
fn the_hidden_ones_are_in_the_menu() {
    let parts = testing::parts(way(6, 3), ROOM);
    let more = parts.iter().find(|part| part.meaning.name == "More");
    let at = more.expect("the sign").bounds.center();
    let open = [
        (std::time::Duration::ZERO, touch::press(at)),
        (std::time::Duration::from_millis(50), touch::release(at)),
        (std::time::Duration::from_millis(300), touch::moved(at)),
    ];
    let texts = touch::texts_run(way(6, 3), ROOM, &open);
    let last = texts.last().expect("a frame");
    for name in ["Step 1", "Step 2", "Step 3"] {
        assert!(last.iter().any(|text| text == name), "{name} in {last:?}");
    }
}

#[test]
fn no_steps_and_one_step_are_a_way_too() {
    let none: Element<'_, ()> = breadcrumbs([]).into();
    assert_eq!(testing::parts(none, ROOM).len(), 1);
    assert_eq!(seen(1, 1), ["Step 0"]);
}
