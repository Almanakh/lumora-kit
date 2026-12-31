use super::*;
use crate::testing::{self, Film};
use iced::Size;

const ROOM: Size = Size::new(400.0, 200.0);

fn view(now: usize, upright: bool) -> Element<'static, u8> {
    let steps = stepper(
        [
            step("Address").on_press(0),
            step("Payment").body("A card").wrong(now == 1),
            step("Receipt"),
        ],
        now,
    );
    if upright { steps.upright() } else { steps }.into()
}

#[test]
fn the_one_going_on_is_the_chosen_one_and_a_fault_is_told() {
    for upright in [false, true] {
        let parts = testing::parts(view(1, upright), ROOM);
        assert_eq!(parts[0].meaning.role, Role::Navigation);
        let state = |name: &str| {
            let part = parts.iter().find(|part| part.meaning.name == name);
            part.expect("a step").meaning.state
        };
        assert_eq!(state("Payment").selected, Some(true));
        assert!(state("Payment").invalid && !state("Address").invalid);
        assert_eq!(state("Receipt").selected, Some(false));
    }
    let done = testing::parts(view(3, false), ROOM);
    assert!(
        done.iter()
            .all(|part| part.meaning.state.selected != Some(true))
    );
}

#[test]
fn only_a_step_with_a_press_can_be_gone_to() {
    for upright in [false, true] {
        let parts = testing::parts(view(1, upright), ROOM);
        for (name, said) in [
            ("Address", vec![0]),
            ("Payment", vec![]),
            ("Receipt", vec![]),
        ] {
            let part = parts.iter().find(|part| part.meaning.name == name);
            let at = part.expect("a step").bounds.center();
            let heard = Film::new(ROOM, 1.0).click(view(1, upright), at);
            assert_eq!(heard, said, "{name}, upright {upright}");
        }
    }
}

#[test]
fn in_a_row_they_take_the_whole_width_and_upright_their_own_height() {
    let bounds = |upright: bool, name: &str| {
        let parts = testing::parts(view(0, upright), ROOM);
        let part = parts.iter().find(|part| part.meaning.name == name);
        part.expect("a step").bounds
    };
    let last = bounds(false, "Receipt");
    assert!((last.x + last.width - ROOM.width).abs() < 1.0);
    assert!((bounds(false, "Address").y - last.y).abs() < 0.5);
    // Upright the marks stand under each other, one step of words apart.
    let (first, second) = (bounds(true, "Address"), bounds(true, "Payment"));
    assert!((first.x - second.x).abs() < 0.5);
    assert!(second.y >= first.y + first.height - 0.5);
    let last = bounds(true, "Receipt");
    assert!(last.y + last.height < ROOM.height);
}
