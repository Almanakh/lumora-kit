//! Tests of the edge of a panel and of its place.

use super::*;
use crate::standard::MOTION_SASH;
use crate::testing::Film;
use iced::widget::{Container, button, container, row, space};

const ROOM: Size = Size::new(400.0, 100.0);
const PANEL: f32 = 200.0;
const STRIP: f32 = 20.0;

fn ms(ms: u64) {
    motion::advance(std::time::Duration::from_millis(ms));
}

/// A panel that a hand has just opened or shut.
fn asked(from: bool) -> Slide {
    let mut slide = Slide::still(from);
    unfold::touched();
    slide.follow(!from, MOTION_SASH);
    slide
}

#[derive(Debug, Clone, PartialEq)]
enum Said {
    Strip,
    Panel,
}

/// A window with a panel at its edge and the rest beside it.
fn window(edge: Origin, slide: Slide) -> Element<'static, Said> {
    let rest = Container::new(space())
        .id("rest")
        .width(Length::Fill)
        .height(Length::Fill);
    let place = slot(
        edge,
        slide,
        || one(STRIP, "strip", Said::Strip),
        || one(PANEL, "panel", Said::Panel),
    );
    match edge {
        Origin::Left => row![place, rest].into(),
        Origin::Right => row![rest, place].into(),
        Origin::Top => iced::widget::column![place, rest].into(),
    }
}

/// A box all of which is a button.
fn one(width: f32, id: &'static str, said: Said) -> Element<'static, Said> {
    let all = button(space().width(Length::Fill).height(Length::Fill)).on_press(said);
    container(all).id(id).width(width).into()
}

fn bounds(film: &mut Film, edge: Origin, slide: Slide, id: &'static str) -> Rectangle {
    film.bounds_of(window(edge, slide), &id.into())
        .expect("it is in the window")
}

/// Nine tenths of the way open in 140 ms and shut in 130, and no more frames after 200.
#[test]
fn the_edge_comes_and_goes_in_its_time() {
    motion::freeze_now();
    for (from, most) in [(false, 140), (true, 130)] {
        let slide = asked(from);
        let gone = |slide: Slide| {
            if from {
                1.0 - slide.share()
            } else {
                slide.share()
            }
        };
        assert_eq!(gone(slide), 0.0);
        assert!(slide.moving() && slide.seen());
        ms(most / 2);
        assert!((0.3..0.9).contains(&gone(slide)), "{}", gone(slide));
        ms(most / 2 + 5);
        assert!(gone(slide) >= 0.9, "{}", gone(slide));
        ms(200 - most);
        assert!(!slide.moving());
        assert_eq!(gone(slide), 1.0);
        assert_eq!(slide.seen(), !from);
    }
    motion::freeze(None);
}

/// The steps of an edge in pixels of the screen, frame by frame: `way` points long, begun `late` after a
/// frame, in a window of `scale` and `rate` frames a second.
fn steps(
    open: bool,
    pace: Pace,
    way: f32,
    told: f32,
    (scale, rate, late): (f32, f32, f32),
) -> Vec<i32> {
    crate::testing::update(|look| look.scale = scale);
    motion::freeze_now();
    let mut slide = Slide::still(!open);
    unfold::touched();
    slide.follow_over(open, pace, told);
    let frame = std::time::Duration::from_secs_f32(1.0 / rate);
    let at = |time| {
        motion::advance(time);
        let pixels = slide.between(0.0, way) * scale;
        assert!(
            !slide.moving() || (pixels - pixels.round()).abs() < 0.01,
            "{pixels}"
        );
        (pixels, slide.moving())
    };
    let mut places = vec![if open { 0.0 } else { way * scale }];
    let mut wait = frame.mul_f32(late);
    loop {
        let (place, moving) = at(wait);
        wait = frame;
        places.push(place);
        if !moving {
            break;
        }
    }
    motion::freeze(None);
    crate::testing::update(|look| look.scale = 1.0);
    places
        .windows(2)
        .map(|w| (w[1] - w[0]).abs().round() as i32)
        .collect()
}

/// After the fastest place no step is longer than the one before it, none is empty but the last ones, and
/// the edge does not leap at its end.
fn brakes(steps: &[i32]) -> bool {
    let most = steps.iter().max().expect("steps");
    let top = steps
        .iter()
        .rposition(|step| step == most)
        .expect("it is there");
    let mut tail = &steps[top..];
    while let [rest @ .., 0] = tail {
        tail = rest;
    }
    tail.is_sorted_by(|a, b| a >= b) && !tail.contains(&0)
}

/// The edge comes and stands: on every screen, whatever moment of a frame it was asked at.
#[test]
fn the_edge_brakes_and_never_creeps() {
    use crate::standard::MOTION_SHELF;
    // On its spring the edge crept: 1.25 pixels to a point, 120 frames a second.
    assert!(!brakes(&[4, 4, 4, 2, 3, 3, 1, 1, 1, 0, 1, 0, 2, 0, 0, 1]));
    let mut wrong = Vec::new();
    for (name, pace, way, told) in [
        ("a line", MOTION_SASH, 28.0, 28.0),
        ("a row", MOTION_SASH, 80.0, 80.0),
        ("a low panel", MOTION_SASH, 160.0, 160.0),
        ("a panel", MOTION_SASH, 204.0, WAY),
        ("a wide panel", MOTION_SASH, 248.0, WAY),
        ("half the window", MOTION_SASH, 420.0, WAY),
        ("the whole width", MOTION_SHELF, 900.0, WAY),
    ] {
        for open in [false, true] {
            for (scale, rate) in [1.0, 1.25, 1.5]
                .into_iter()
                .flat_map(|s| [(s, 60.0), (s, 120.0)])
            {
                for late in 1..=20 {
                    let screen = (scale, rate, late as f32 / 20.0);
                    let steps = steps(open, pace, way, told, screen);
                    if !brakes(&steps) {
                        wrong.push(format!("{name} open {open} {screen:?}: {steps:?}"));
                    }
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of them:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// All the way the edge of the place is the panel or the strip under it: no hole opens beside the rest
/// of the window, there and back.
#[test]
fn the_panel_is_glued_to_the_edge_of_its_place() {
    motion::freeze_now();
    for edge in [Origin::Left, Origin::Right] {
        for from in [false, true] {
            let mut film = Film::new(ROOM, 1.0);
            let slide = asked(from);
            for _ in 0..12 {
                ms(16);
                if !slide.moving() {
                    break;
                }
                let rest = bounds(&mut film, edge, slide, "rest");
                let view = window(edge, slide);
                let rgba = film.frame(view, &[], mouse::Cursor::Unavailable, true).1;
                let ink = |x: f32| rgba[(50 * 400 + x as usize) * 4..][..4].to_vec();
                let (panel, inside) = match edge {
                    Origin::Left => (rest.x - 1.0, rest.x + 1.0),
                    Origin::Right => (rest.x + rest.width, rest.x + rest.width - 2.0),
                    Origin::Top => unreachable!("its own test"),
                };
                assert_ne!(ink(panel), ink(inside), "{edge:?}, from open: {from}");
            }
        }
    }
    motion::freeze(None);
}

/// The strip goes with the edge of the place and the panel uncovers it: where they stop, the panel is
/// wholly past the edge of the window and the strip is in its place, so nothing is left to change. The
/// panel comes back from there.
#[test]
fn the_panel_uncovers_the_strip_on_its_way() {
    motion::freeze_now();
    for edge in [Origin::Left, Origin::Right] {
        for from in [true, false] {
            let mut film = Film::new(ROOM, 1.0);
            let slide = asked(from);
            let mut seen = Vec::new();
            while slide.moving() {
                let rest = bounds(&mut film, edge, slide, "rest");
                // Only one of the two is there for the others; the other one is a picture.
                let (panel, strip) = if from {
                    (None, Some(bounds(&mut film, edge, slide, "strip")))
                } else {
                    (Some(bounds(&mut film, edge, slide, "panel")), None)
                };
                let past = |b: Rectangle| match edge {
                    Origin::Left => b.x + b.width - rest.x,
                    Origin::Right => rest.width - b.x,
                    Origin::Top => unreachable!("its own test"),
                };
                if let Some(strip) = strip {
                    assert_eq!(past(strip), 0.0, "{edge:?}: glued to the edge");
                }
                seen.extend(panel.map(past));
                ms(4);
            }
            if !from {
                assert_eq!(seen[0], -(STRIP + PAST), "{edge:?}: it comes from outside");
                assert!(seen.is_sorted(), "{seen:?}");
            }
        }
    }
    motion::freeze(None);
}

/// A frame of 80 ms on the way moves the edge no further than one of 20.
#[test]
fn a_long_frame_does_not_leap_over_the_way() {
    let way = |long: u64| {
        motion::freeze_now();
        motion::by_frames();
        let mut film = Film::new(ROOM, 1.0);
        let mut go = |time: u64, slide: Slide| {
            ms(time);
            let view = crate::unfold::presence(
                Some(window(Origin::Left, slide)),
                crate::unfold::Growth::Window,
            );
            film.frame(view, &[], mouse::Cursor::Unavailable, false);
            slide.share()
        };
        go(16, Slide::still(false));
        let slide = asked(false);
        let first = go(long, slide);
        let next = go(long, slide);
        motion::freeze(None);
        (first, next)
    };
    let (usual, long) = (way(20), way(80));
    assert!(
        usual.0 > 0.0 && usual.1 > usual.0 && usual.1 < 0.5,
        "{usual:?}"
    );
    assert!(
        (usual.0 - long.0).abs() < 1e-3 && (usual.1 - long.1).abs() < 1e-3,
        "{usual:?} {long:?}"
    );
}

/// Turned midway, the edge goes back from where it is.
#[test]
fn a_turn_midway_starts_from_where_the_edge_is() {
    motion::freeze_now();
    let mut slide = asked(false);
    ms(60);
    let was = slide.share();
    unfold::touched();
    slide.follow(false, MOTION_SASH);
    assert!((slide.share() - was).abs() < 1e-3);
    assert!(slide.moving() && !slide.open());
    ms(600);
    assert!(!slide.moving() && !slide.seen());
    motion::freeze(None);
}

/// Long after the hand, the edge is there at once.
#[test]
fn without_a_hand_it_is_there_at_once() {
    motion::freeze_now();
    unfold::touched();
    ms(2000);
    let mut slide = Slide::still(false);
    slide.follow(true, MOTION_SASH);
    assert!(!slide.moving());
    assert_eq!(slide.share(), 1.0);
    motion::freeze(None);
}

/// The place goes from the strip to the panel and the rest of the window has what is left; the panel
/// is as wide as it will stand all the way, and comes from past the edge of the window.
#[test]
fn the_place_grows_and_the_panel_does_not() {
    motion::freeze_now();
    for edge in [Origin::Left, Origin::Right] {
        let mut film = Film::new(ROOM, 1.0);
        let shut = bounds(&mut film, edge, Slide::still(false), "rest");
        assert_eq!(shut.width, ROOM.width - STRIP);
        let slide = asked(false);
        ms(60);
        let rest = bounds(&mut film, edge, slide, "rest");
        assert!(rest.width < shut.width && rest.width > ROOM.width - PANEL);
        assert_eq!(rest.width, rest.width.round());
        let panel = bounds(&mut film, edge, slide, "panel");
        assert_eq!(panel.width, PANEL);
        match edge {
            Origin::Left => assert!(panel.x < 0.0 && panel.x + PANEL <= rest.x),
            Origin::Right => assert!(panel.x + PANEL > ROOM.width && panel.x >= rest.width),
            Origin::Top => unreachable!("its own test"),
        }
        ms(600);
        let rest = bounds(&mut film, edge, slide, "rest");
        assert_eq!(rest.width, ROOM.width - PANEL);
    }
    motion::freeze(None);
}

/// A row comes from above: its lower edge is the upper edge of what is under it, there and back, and it
/// is as wide as its place and as high as it will stand.
#[test]
fn a_row_comes_from_above_with_what_is_under_it() {
    motion::freeze_now();
    const HIGH: f32 = 40.0;
    let view = |slide: Slide| -> Element<'static, Said> {
        let row = container(space()).id("row").width(Length::Fill);
        let rest = container(space()).id("rest").height(Length::Fill);
        iced::widget::column![
            slot(
                Origin::Top,
                slide,
                || space().into(),
                || row.height(HIGH).into()
            ),
            rest
        ]
        .into()
    };
    let mut film = Film::new(ROOM, 1.0);
    let mut top = |slide| {
        film.bounds_of(view(slide), &"rest".into())
            .expect("it is there")
            .y
    };
    assert_eq!(top(Slide::still(false)), 0.0);
    assert_eq!(top(Slide::still(true)), HIGH);
    for from in [false, true] {
        let slide = asked(from);
        ms(60);
        let edge = top(slide);
        assert!(edge > 0.0 && edge < HIGH, "{edge}");
        ms(600);
        assert_eq!(top(slide), if from { 0.0 } else { HIGH });
    }
    let slide = asked(false);
    ms(60);
    let edge = film.bounds_of(view(slide), &"rest".into()).expect("rest").y;
    let row = film.bounds_of(view(slide), &"row".into()).expect("row");
    assert_eq!((row.width, row.height), (ROOM.width, HIGH));
    assert_eq!(row.y + row.height, edge);
    motion::freeze(None);
}

/// What comes takes a click from its first frame, what leaves takes none.
#[test]
fn what_comes_hears_the_mouse_and_what_leaves_does_not() {
    motion::freeze_now();
    for (from, said) in [(false, Said::Panel), (true, Said::Strip)] {
        let mut film = Film::new(ROOM, 1.0);
        let slide = asked(from);
        ms(60);
        let id = if from { "strip" } else { "panel" };
        let there = bounds(&mut film, Origin::Right, slide, id);
        let at = Point::new(there.x.max(0.0) + 5.0, 50.0);
        let heard = film.click(window(Origin::Right, slide), at);
        assert_eq!(heard, vec![said], "from open: {from}");
        let other = if from { "panel" } else { "strip" };
        assert!(
            film.bounds_of(window(Origin::Right, slide), &other.into())
                .is_none()
        );
    }
    motion::freeze(None);
}

/// What grows from the bottom is laid out for its whole height, and a click below its lower edge is
/// not its own.
#[test]
fn what_is_held_keeps_its_height_and_hears_only_what_is_seen() {
    let view = || -> Element<'static, Said> {
        let whole = container(one(100.0, "held", Said::Panel)).height(Length::Fill);
        iced::widget::column![
            container(held(whole, 80.0)).height(30.0),
            space().height(Length::Fill)
        ]
        .into()
    };
    let mut film = Film::new(ROOM, 1.0);
    let whole = film.bounds_of(view(), &"held".into()).expect("held");
    assert!(whole.height <= 80.0);
    assert_eq!(film.click(view(), Point::new(10.0, 5.0)), vec![Said::Panel]);
    assert!(film.click(view(), Point::new(10.0, 60.0)).is_empty());
}

/// What leaves is laid out as what is held, and is only a picture: nothing in it is found or pressed.
#[test]
fn what_leaves_is_only_a_picture() {
    let view = |leaves: bool| -> Element<'static, Said> {
        let whole = container(one(100.0, "held", Said::Panel)).height(Length::Fill);
        let body = if leaves {
            leaving(whole, 80.0)
        } else {
            held(whole, 80.0)
        };
        iced::widget::column![container(body).height(30.0), space().height(Length::Fill)].into()
    };
    let mut film = Film::new(ROOM, 1.0);
    assert!(film.bounds_of(view(true), &"held".into()).is_none());
    assert!(film.click(view(true), Point::new(10.0, 5.0)).is_empty());
    let shot = |film: &mut Film, view| film.frame(view, &[], mouse::Cursor::Unavailable, true).1;
    assert_eq!(shot(&mut film, view(true)), shot(&mut film, view(false)));
}

/// Notes all that a window tells it: events with the mouse, the shape of the mouse, its place and the
/// place of its menu.
struct Probe(std::rc::Rc<std::cell::RefCell<Vec<String>>>);

impl Probe {
    fn note(&self, what: &str, layout: Layout<'_>, more: impl std::fmt::Debug) {
        let line = format!("{what} {:?} {more:?}", layout.bounds());
        self.0.borrow_mut().push(line);
    }
}

impl Widget<(), Theme, iced::Renderer> for Probe {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn update(
        &mut self,
        _tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        _shell: &mut Shell<'_, ()>,
        viewport: &Rectangle,
    ) {
        if !matches!(event, Event::Window(_)) {
            self.note("hears", layout, (event, cursor, viewport));
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.note("shape", layout, (cursor, viewport));
        mouse::Interaction::Grabbing
    }

    fn draw(
        &self,
        _tree: &Tree,
        _renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.note("drawn", layout, (cursor, viewport));
    }

    fn overlay<'b>(
        &'b mut self,
        _tree: &'b mut Tree,
        layout: Layout<'b>,
        _renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, (), Theme, iced::Renderer>> {
        self.note("menu", layout, (viewport, translation));
        None
    }
}

/// While nothing moves, what holds a content is not there for it: the mouse, the wheel, the menu and
/// the shape of the mouse are as without it, in the content and past every edge of it: a drag begun
/// inside goes on outside.
#[test]
fn at_rest_what_holds_changes_nothing() {
    type Hold = fn(Element<'static, ()>) -> Element<'static, ()>;
    // At rest the size is either not said or the very size of the place.
    let holds: [(&str, Hold); 5] = [
        ("bare", |content| content),
        ("held", |content| held(content, 0.0)),
        ("held whole", |content| held(content, 30.0)),
        ("across", |content| held_across(content, 0.0)),
        ("across whole", |content| held_across(content, 100.0)),
    ];
    let told = |hold: Hold| {
        let notes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut film = Film::new(ROOM, 1.0);
        for (x, y) in [
            (150.0, 45.0),
            (150.0, 5.0),
            (150.0, 80.0),
            (20.0, 45.0),
            (350.0, 45.0),
        ] {
            let probe = hold(Element::new(Probe(notes.clone())));
            let view = container(container(probe).width(100.0).height(30.0))
                .padding(iced::Padding::ZERO.left(100.0).top(30.0));
            let position = Point::new(x, y);
            let events = [
                mouse::Event::CursorMoved { position },
                mouse::Event::ButtonPressed(mouse::Button::Left),
                mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
                },
                mouse::Event::ButtonReleased(mouse::Button::Left),
            ]
            .map(iced::Event::Mouse);
            film.frame(
                view.into(),
                &events,
                mouse::Cursor::Available(position),
                false,
            );
        }
        notes.take()
    };
    let bare = told(holds[0].1);
    for what in ["hears", "WheelScrolled", "shape", "menu", "drawn"] {
        assert!(bare.iter().any(|line| line.contains(what)), "{what}");
    }
    for (name, hold) in &holds[1..] {
        assert_eq!(told(*hold), bare, "{name}");
    }
}

/// What is uncovered sideways is laid out for its whole width; past the edge it is neither drawn nor
/// heard.
#[test]
fn what_is_held_across_is_cut_at_the_edge() {
    let view = |width: f32| -> Element<'static, Said> {
        row![
            container(held_across(one(PANEL, "held", Said::Panel), PANEL)).width(width),
            space().width(Length::Fill)
        ]
        .into()
    };
    let mut film = Film::new(ROOM, 1.0);
    let whole = film.bounds_of(view(50.0), &"held".into()).expect("held");
    assert_eq!(whole.width, PANEL);
    assert_eq!(
        film.click(view(50.0), Point::new(10.0, 5.0)),
        vec![Said::Panel]
    );
    assert!(film.click(view(50.0), Point::new(60.0, 5.0)).is_empty());
    let shot = |film: &mut Film, view| film.frame(view, &[], mouse::Cursor::Unavailable, true).1;
    let (part, all) = (shot(&mut film, view(50.0)), shot(&mut film, view(PANEL)));
    let bare = shot(&mut film, view(0.0));
    let pixel = |rgba: &[u8], x: usize| rgba[(50 * 400 + x) * 4..][..4].to_vec();
    assert_ne!(
        pixel(&part, 25),
        pixel(&bare, 25),
        "it is seen up to the edge"
    );
    assert_eq!(pixel(&part, 60), pixel(&bare, 60), "and not past it");
    assert_ne!(pixel(&all, 60), pixel(&bare, 60));
}
