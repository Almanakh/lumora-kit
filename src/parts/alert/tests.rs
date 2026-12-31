use super::*;
use crate::testing::{self, Film};
use iced::{Rectangle, Size};

const ROOM: Size = Size::new(320.0, 200.0);

#[derive(Debug, Clone, PartialEq)]
enum Said {
    Again,
    Hide,
}

fn whole() -> Element<'static, Said> {
    alert("The file is not saved")
        .tone(Tone::Danger)
        .body("The disk is full.")
        .action(crate::parts::word::word("Try again").on_press(Said::Again))
        .on_close("Dismiss", Said::Hide)
        .into()
}

fn place(view: Element<'_, Said>, name: &str) -> Rectangle {
    let parts = testing::parts(view, ROOM);
    let part = parts.iter().find(|part| part.meaning.name == name);
    part.unwrap_or_else(|| panic!("no {name}")).bounds
}

#[test]
fn what_went_wrong_is_an_alert_and_the_rest_a_status() {
    for (tone, role) in [
        (Tone::Danger, Role::Alert),
        (Tone::Warning, Role::Alert),
        (Tone::Live, Role::Status),
        (Tone::Neutral, Role::Status),
    ] {
        let view: Element<'_, Said> = alert("Words").tone(tone).body("More").into();
        let parts = testing::parts(view, ROOM);
        assert_eq!(parts[0].meaning.role, role, "{tone:?}");
        assert_eq!(parts[0].meaning.value.as_deref(), Some("More"));
    }
}

#[test]
fn its_button_and_its_cross_say_their_own() {
    for (name, said) in [("Try again", Said::Again), ("Dismiss", Said::Hide)] {
        let at = place(whole(), name).center();
        assert_eq!(Film::new(ROOM, 1.0).click(whole(), at), [said]);
    }
}

#[test]
fn long_words_wrap_and_the_cross_stays_on_the_first_line() {
    let long = "The file is not saved, and there is no room for it on the disk it came from";
    let view = || -> Element<'static, Said> { alert(long).on_close("Dismiss", Said::Hide).into() };
    let short = place(whole(), "Dismiss");
    let cross = place(view(), "Dismiss");
    assert_eq!(cross, short);
    let plate = place(view(), long);
    assert!((plate.width - ROOM.width).abs() < 0.5);
    let one: Element<'_, Said> = alert("Saved").into();
    assert!(plate.height > place(one, "Saved").height + 10.0);
}

/// The words of every tone read on their plate in both samples.
#[test]
fn its_words_read_on_its_plate() {
    for theme in testing::Theme::EVERY {
        testing::update(|choice| choice.theme = theme);
        testing::rebuild();
        for tone in Tone::ALL {
            let (style, words, mark) = badge::plate(tone);
            let ground = ground_of(&style);
            assert!(
                (ground.a - 1.0).abs() < f32::EPSILON,
                "{tone:?} is seen through"
            );
            for (ink, floor) in [(words, ink::TEXT_MIN), (mark, ink::GRAPHIC_MIN)] {
                let contrast = ink::contrast(ink, ground);
                assert!(contrast >= floor - 0.05, "{theme:?} {tone:?}: {contrast}");
            }
        }
    }
}
