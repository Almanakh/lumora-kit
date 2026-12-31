use super::*;
use crate::testing::{self, Film};
use iced::{Rectangle, Size};

const ROOM: Size = Size::new(500.0, 40.0);

/// The row in words: numbers from 1, `…` for a gap.
fn row(page: usize, count: usize, around: usize) -> String {
    let places = places(page, count, around);
    let words = places.iter().map(|place| match place {
        Some(page) => (page + 1).to_string(),
        None => "…".to_owned(),
    });
    words.collect::<Vec<_>>().join(" ")
}

#[test]
fn a_few_are_all_seen_and_of_many_those_near_and_the_ends() {
    assert_eq!(row(0, 1, 1), "1");
    assert_eq!(row(3, 7, 1), "1 2 3 4 5 6 7");
    assert_eq!(row(0, 8, 1), "1 2 3 4 5 … 8");
    assert_eq!(row(3, 9, 1), "1 2 3 4 5 … 9");
    assert_eq!(row(4, 9, 1), "1 … 4 5 6 … 9");
    assert_eq!(row(5, 9, 1), "1 … 5 6 7 8 9");
    assert_eq!(row(8, 9, 1), "1 … 5 6 7 8 9");
    assert_eq!(row(10, 24, 0), "1 … 11 … 24");
    assert_eq!(row(10, 24, 2), "1 … 9 10 11 12 13 … 24");
}

/// Any page of any count: the open one is there, no page comes twice, a gap stands for two pages at
/// least, and the number of places is the same on every page.
#[test]
fn the_row_holds_for_every_page() {
    for around in 0..4 {
        for count in 1..40 {
            let long = places(0, count, around).len();
            for page in 0..count {
                let places = places(page, count, around);
                assert_eq!(places.len(), long, "page {page} of {count}");
                assert!(places.contains(&Some(page)));
                let mut last = None;
                let mut gap = false;
                for place in places {
                    let Some(at) = place else {
                        gap = true;
                        continue;
                    };
                    let from = last.map_or(0, |last: usize| last + 1);
                    assert!(
                        if gap { at >= from + 2 } else { at == from },
                        "{page}/{count}"
                    );
                    (last, gap) = (Some(at), false);
                }
                assert_eq!(last, Some(count - 1));
            }
        }
    }
}

fn place(page: usize, count: usize, name: &str) -> Rectangle {
    let view: Element<'_, usize> = pagination(page, count, |page| page).into();
    let parts = testing::parts(view, ROOM);
    let part = parts.iter().find(|part| part.meaning.name == name);
    part.unwrap_or_else(|| panic!("no {name}")).bounds
}

fn press(page: usize, count: usize, name: &str) -> Vec<usize> {
    let at = place(page, count, name).center();
    let view = pagination(page, count, |page| page).into();
    Film::new(ROOM, 1.0).click(view, at)
}

#[test]
fn a_number_and_an_arrow_say_the_page_they_go_to() {
    assert_eq!(press(3, 24, "5"), [4]);
    assert_eq!(press(3, 24, "24"), [23]);
    assert_eq!(press(3, 24, "Previous"), [2]);
    assert_eq!(press(3, 24, "Next"), [4]);
    assert_eq!(
        press(0, 24, "Previous"),
        [0_usize; 0],
        "there is none before"
    );
    assert_eq!(press(23, 24, "Next"), [0_usize; 0], "nor after");
    assert_eq!(
        press(99, 24, "Previous"),
        [22],
        "a page past the end is the last"
    );
}

#[test]
fn the_arrows_stand_still_on_every_page() {
    let first = place(0, 124, "Next");
    for page in [1, 4, 60, 119, 123] {
        assert_eq!(place(page, 124, "Next"), first, "page {page}");
    }
}

/// One stop of Tab: the arrows open the page before and the next one, and go no further than the ends.
#[test]
fn the_arrows_open_the_page_beside() {
    use crate::testing::touch::{key, live};
    use Named::{ArrowLeft, ArrowRight, End, Home, Tab};
    let away = iced::Point::new(490.0, 38.0);
    let said = |page: usize, keys: &[Named]| {
        let mut page = page;
        let steps: Vec<_> = keys.iter().map(|named| key(away, *named)).collect();
        let view = |page: &usize| {
            let row = pagination(*page, 24, |page| page);
            let end = word("End").on_press(99);
            crate::focus::keyboard(iced::widget::column![row, end])
        };
        live(&mut page, view, |page, to| *page = *to, ROOM, &steps)
    };
    assert_eq!(
        said(
            3,
            &[Tab, ArrowRight, ArrowRight, ArrowLeft, End, ArrowRight]
        ),
        [4, 5, 4, 23]
    );
    assert_eq!(said(3, &[Tab, Home, ArrowLeft, Home, ArrowRight]), [0, 1]);
    assert_eq!(said(3, &[Tab, Tab, Named::Enter]), [99], "one stop");
}
