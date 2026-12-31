use std::cell::Cell;
use std::rc::Rc;

use super::*;
use crate::parts::list_row::list_row;
use crate::testing::{self, Film};
use iced::keyboard::key::Named::{
    self, ArrowDown as Down, ArrowLeft as Left, ArrowRight as Right, ArrowUp as Up, End, Enter,
    Home, Space, Tab,
};
use iced::{Rectangle, Size};

const ROOM: Size = Size::new(240.0, 300.0);
const AWAY: iced::Point = iced::Point::new(230.0, 290.0);

#[derive(Debug, Clone, PartialEq)]
enum Said {
    Toggle(&'static str),
    Open(&'static str),
}

/// Papers (a branch by its row), Letters inside it (a row with a press of its own) and files.
fn view(papers: bool, letters: bool) -> Element<'static, Said> {
    let file = |name| leaf(list_row(name).on_press(Said::Open(name)));
    tree([
        branch(
            list_row("Papers"),
            papers,
            Said::Toggle("Papers"),
            move || {
                let row = list_row("Letters").on_press(Said::Open("Letters"));
                vec![
                    branch(row, letters, Said::Toggle("Letters"), move || {
                        vec![file("To Ada")]
                    }),
                    file("Plan"),
                ]
            },
        ),
        file("Notes"),
    ])
    .name("Files")
    .into()
}

fn found(papers: bool, letters: bool) -> Vec<(String, Rectangle, Option<bool>)> {
    let parts = testing::parts(view(papers, letters), ROOM);
    let rows = parts.into_iter();
    rows.filter(|part| part.meaning.role == Role::TreeItem)
        .map(|part| (part.meaning.name, part.bounds, part.meaning.state.expanded))
        .collect()
}

fn names(papers: bool, letters: bool) -> Vec<String> {
    let rows = found(papers, letters).into_iter();
    rows.map(|(name, ..)| name).collect()
}

#[test]
fn only_what_is_open_is_there() {
    assert_eq!(names(false, true), ["Papers", "Notes"]);
    assert_eq!(names(true, false), ["Papers", "Letters", "Plan", "Notes"]);
    assert_eq!(
        names(true, true),
        ["Papers", "Letters", "To Ada", "Plan", "Notes"]
    );
    let open: Vec<_> = found(true, false).into_iter().map(|row| row.2).collect();
    assert_eq!(open, [Some(true), Some(false), None, None]);
}

#[test]
fn the_rows_of_a_shut_branch_are_not_asked_for() {
    let asked = Rc::new(Cell::new(0));
    let view = |open: bool| -> Element<'static, ()> {
        let asked = asked.clone();
        let rows = move || {
            asked.set(asked.get() + 1);
            Vec::new()
        };
        tree([branch(list_row("Papers"), open, (), rows)]).into()
    };
    testing::parts(view(false), ROOM);
    assert_eq!(asked.get(), 0);
    testing::parts(view(true), ROOM);
    assert_eq!(asked.get(), 1);
}

#[test]
fn rows_stand_one_gap_apart_whatever_their_level() {
    let step = standard::LIST_ROW.live().height + standard::LIST_ROW.live().gap;
    for (at, (name, bounds, _)) in found(true, true).into_iter().enumerate() {
        assert!(
            (bounds.y - at as f32 * step).abs() < 0.01,
            "{name}: {}",
            bounds.y
        );
        assert!((bounds.width - ROOM.width).abs() < 0.01);
    }
}

#[test]
fn the_arrow_opens_and_the_row_does_its_own() {
    let press = |name: &str, x: f32| {
        let rows = found(true, false);
        let row = rows.iter().find(|row| row.0 == name).expect("a row").1;
        let at = iced::Point::new(x, row.center_y());
        Film::new(ROOM, 1.0).click(view(true, false), at)
    };
    let arrow = |depth: f32| scale::SPACE_1 + (depth + 0.5) * chevron::CELL;
    // A branch with no press of its own opens by the whole row.
    assert_eq!(press("Papers", arrow(0.0)), [Said::Toggle("Papers")]);
    assert_eq!(press("Papers", 150.0), [Said::Toggle("Papers")]);
    // One that has it opens by the arrow alone.
    assert_eq!(press("Letters", arrow(1.0)), [Said::Toggle("Letters")]);
    assert_eq!(press("Letters", 150.0), [Said::Open("Letters")]);
    assert_eq!(press("Plan", 150.0), [Said::Open("Plan")]);
}

/// What stands under a branch goes with its rows, frame by frame, both ways, and comes to rest.
#[test]
fn what_is_below_moves_with_the_rows() {
    let below = iced::widget::Id::new("below");
    let page = |open: bool| -> Element<'static, Said> {
        let mark = iced::widget::container(space().width(ROOM.width).height(scale::SPACE_1));
        iced::widget::column![view(open, false), mark.id(iced::widget::Id::new("below"))].into()
    };
    testing::freeze_now();
    let mut film = Film::new(ROOM, 1.0);
    let away = iced::mouse::Cursor::Unavailable;
    film.frame(page(false), &[], away, false);
    let arrow = iced::Point::new(12.0, 12.0);
    let mut open = false;
    for _ in 0..2 {
        assert_eq!(film.click(page(open), arrow), [Said::Toggle("Papers")]);
        open = !open;
        let mut way = Vec::new();
        for _ in 0..60 {
            film.frame(page(open), &[], away, false);
            way.push(film.bounds_of(page(open), &below).expect("the mark").y);
            testing::advance(std::time::Duration::from_millis(16));
        }
        let (first, last) = (way[0], way[way.len() - 1]);
        let step = standard::LIST_ROW.live().height + standard::LIST_ROW.live().gap;
        assert!(((last - first).abs() - 2.0 * step).abs() < 0.5, "{way:?}");
        assert!(
            way.windows(2)
                .all(|two| (two[1] - two[0]) * (last - first) >= 0.0)
        );
        assert!(
            way.iter()
                .any(|y| (y - first).abs() > step / 2.0 && (y - last).abs() > step / 2.0)
        );
    }
}

/// The tree with the keyboard, after `keys` were pressed in it: what was said and how it stands.
fn pressed(open: (bool, bool), keys: &[Named]) -> (Vec<Said>, (bool, bool)) {
    use crate::testing::touch::{key, live};
    let mut state = open;
    let steps: Vec<_> = (keys.iter()).map(|named| key(AWAY, *named)).collect();
    let said = live(
        &mut state,
        |(papers, letters)| crate::focus::keyboard(view(*papers, *letters)),
        |(papers, letters), said| match said {
            Said::Toggle("Papers") => *papers = !*papers,
            Said::Toggle(_) => *letters = !*letters,
            Said::Open(_) => {}
        },
        ROOM,
        &steps,
    );
    (said, state)
}

/// The arrows open a branch, go into it, over the rows of every level and back out.
#[test]
fn the_arrows_go_over_the_tree() {
    let opened = |names: &[&'static str]| -> Vec<Said> {
        names.iter().map(|name| Said::Open(name)).collect()
    };
    let toggled = |name| Said::Toggle(name);
    let (said, state) = pressed(
        (false, false),
        &[Tab, Right, Right, Enter, Right, Right, Enter],
    );
    let wanted = [
        toggled("Papers"),
        Said::Open("Letters"),
        toggled("Letters"),
        Said::Open("To Ada"),
    ];
    assert_eq!((said, state), (wanted.to_vec(), (true, true)));
    // Down goes over what is seen, whatever its level, and stops at the end.
    let down = [
        Tab, Down, Down, Enter, Down, Enter, Down, Enter, Down, Enter,
    ];
    assert_eq!(
        pressed((true, true), &down).0,
        opened(&["To Ada", "Plan", "Notes", "Notes"])
    );
    assert_eq!(
        pressed((true, true), &[Tab, End, Enter, Up, Enter]).0,
        opened(&["Notes", "Plan"])
    );
    // Left goes to the branch around the row, and shuts it.
    let (said, state) = pressed((true, true), &[Tab, Down, Down, Left, Left, Left, Left]);
    assert_eq!(said, [toggled("Letters"), toggled("Papers")]);
    assert_eq!(state, (false, false));
    let space = pressed((true, true), &[Tab, End, Home, Space]);
    assert_eq!(space.0, [toggled("Papers")], "a branch with no press");
}

/// Tab comes to the tree once, to the chosen row, and leaves it with the next press.
#[test]
fn it_is_one_stop() {
    use crate::parts::word::word;
    use crate::testing::touch::{Step, key, live, moved, press, release};
    let page = |chosen: Option<&'static str>| -> Element<'static, Said> {
        let file = |name| {
            let row = list_row(name).checked(chosen == Some(name));
            leaf(row.on_press(Said::Open(name)))
        };
        let end = word("End").on_press(Said::Toggle("End"));
        let key = word("Key").on_press(Said::Toggle("Key"));
        let last = leaf(list_row("Last").trailing(key).on_press(Said::Open("Last")));
        let files = tree([file("One"), file("Two"), file("Three"), last]);
        crate::focus::keyboard(iced::widget::column![files, end])
    };
    let says = |chosen, steps: &[Step]| live(&mut (), |()| page(chosen), |(), _| {}, ROOM, steps);
    let keys = |keys: &[Named]| -> Vec<Step> { keys.iter().map(|one| key(AWAY, *one)).collect() };
    assert_eq!(
        says(None, &keys(&[Tab, Enter, Tab, Enter, Tab, Enter])),
        [Said::Open("One"), Said::Toggle("Key"), Said::Toggle("End")],
        "a button in a row is a stop of its own"
    );
    assert_eq!(
        says(Some("Two"), &keys(&[Tab, Enter, Down, Enter])),
        [Said::Open("Two"), Said::Open("Three")]
    );
    // After a press of the mouse the keys go on from the row that was pressed.
    let step = standard::LIST_ROW.live().height + standard::LIST_ROW.live().gap;
    let third = iced::Point::new(60.0, 2.5 * step);
    let mut steps = vec![moved(third), press(third), release(third)];
    // The button in the last row, the one under the tree, and round to the tree.
    steps.extend(keys(&[Tab, Tab, Tab, Enter]));
    assert_eq!(
        says(None, &steps),
        [Said::Open("Three"), Said::Open("Three")]
    );
}

/// What the keys go to comes into sight.
#[test]
fn the_list_scrolls_to_the_row() {
    use crate::testing::touch::{key, live, moved, press, release};
    let page = || -> Element<'static, usize> {
        let rows = (0..40).map(|at| leaf(list_row(format!("Row {at}")).on_press(at)));
        crate::focus::keyboard(iced::widget::scrollable(tree(rows.collect::<Vec<_>>())))
    };
    // The last row is at the foot of the window after End: a press there says so.
    let foot = iced::Point::new(60.0, ROOM.height - 20.0);
    let steps = [
        key(AWAY, Tab),
        key(AWAY, End),
        moved(foot),
        press(foot),
        release(foot),
    ];
    assert_eq!(live(&mut (), |()| page(), |(), _| {}, ROOM, &steps), [39]);
}
