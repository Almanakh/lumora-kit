use super::*;
use crate::testing;
use iced::Size;

#[test]
fn the_letters_are_those_of_the_first_and_the_last_word() {
    for (name, letters) in [
        ("Ada Lovelace", "AL"),
        ("ada", "A"),
        ("Jean-Luc van der Berg", "JB"),
        ("  Grace   Hopper ", "GH"),
        ("Émile Zola", "ÉZ"),
        ("(new) member", "NM"),
        ("", ""),
        ("…", ""),
    ] {
        assert_eq!(initials(name), letters, "{name:?}");
    }
}

#[test]
fn a_name_keeps_its_colour_and_names_share_out_all_of_them() {
    assert_eq!(tone_of("Ada Lovelace"), tone_of("Ada Lovelace"));
    let mut counts = [0; SERIES as usize];
    for at in 0..600 {
        let Tone::Series(n) = tone_of(&format!("Person {at}")) else {
            panic!("a colour of the series");
        };
        counts[usize::from(n)] += 1;
    }
    assert!(
        counts.iter().all(|count| (60..150).contains(count)),
        "{counts:?}"
    );
}

/// The letters of every colour read on their circle in both samples.
#[test]
fn the_letters_read_on_their_circle() {
    for theme in testing::Theme::EVERY {
        testing::update(|choice| choice.theme = theme);
        testing::rebuild();
        let tones = (0..SERIES as u8).map(Tone::Series).chain([Tone::Neutral]);
        for tone in tones {
            let (fill, ink) = colours(tone);
            let contrast = crate::ink::contrast(ink, fill);
            assert!(
                contrast >= crate::ink::TEXT_MIN - 0.05,
                "{theme:?} {tone:?}: {contrast}"
            );
        }
    }
}

#[test]
fn a_group_says_how_many_are_not_seen() {
    let room = Size::new(300.0, 40.0);
    let people = |count: usize| (0..count).map(|at| avatar(format!("Person {at}")));
    let names = |count, most| -> Vec<String> {
        let view: Element<'_, ()> = group(people(count), most);
        let parts = testing::parts(view, room);
        parts.into_iter().map(|part| part.meaning.name).collect()
    };
    assert_eq!(names(2, 3), ["Person 0", "Person 1"]);
    assert_eq!(names(3, 3).len(), 3);
    assert_eq!(names(9, 2), ["Person 0", "Person 1", "+7"]);
    assert!(names(0, 3).is_empty());
    let view: Element<'_, ()> = group(people(3), 3);
    let parts = testing::parts(view, room);
    let step = parts[1].bounds.x - parts[0].bounds.x;
    assert!(
        step > SIDE / 2.0 && step < SIDE,
        "each over the one before: {step}"
    );
}

#[test]
fn a_cut_picture_is_the_middle_of_it_in_a_circle() {
    // Three upright bands, 60 × 20: only the middle one is seen.
    let points = (0..60 * 20).flat_map(|at| match at % 60 {
        0..20 => [255, 0, 0, 255],
        20..40 => [0, 255, 0, 255],
        _ => [0, 0, 255, 255],
    });
    let picture = Picture::from_rgba(60, 20, points.collect());
    let cut = cut(&picture, 10);
    assert_eq!((cut.width, cut.height), (10, 10));
    let points = cut.pixels().as_chunks::<4>().0;
    assert_eq!(points[5 * 10 + 5], [0, 255, 0, 255]);
    assert_eq!(points[0][3], 0, "a corner is empty");
    assert!(points.iter().all(|point| point[3] == 0 || point[1] == 255));
    // Never larger than the picture is.
    assert_eq!(super::cut(&picture, 500).width, 20);
}

#[test]
fn half_seen_points_do_not_darken_their_neighbours() {
    // White beside nothing at all: the mean of the two is half-seen white, not grey.
    let points = (0..4).flat_map(|at| if at % 2 == 0 { [255; 4] } else { [0; 4] });
    let picture = Picture::from_rgba(2, 2, points.collect());
    let cut = cut(&picture, 1);
    assert_eq!(cut.pixels()[..3], [255; 3]);
    assert_eq!(cut.pixels()[3], 128);
}

/// The next of a group does not lie over the letters: a wide capital of a bold font is 0.85 of its size.
#[test]
fn the_next_of_a_group_leaves_the_letters_whole() {
    let letters = 2.0 * 0.85 * LETTERS;
    assert!(letters <= 1.0 - 2.0 * UNDER, "{letters}");
}
