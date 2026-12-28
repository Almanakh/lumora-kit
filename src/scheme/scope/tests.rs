use std::cell::RefCell;
use std::rc::Rc;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, Widget};
use iced::futures::executor::block_on;
use iced::widget::{container, row};
use iced::{Color, Element, Event, Length, Point, Rectangle, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::{Headless, Style};
use iced_test::runtime::user_interface::{Cache, UserInterface};

use super::*;
use crate::scheme;
use crate::testing;

/// The accent of the panel with its own look.
const RED: Rgb = [0xE5, 0x48, 0x4D];

/// What a probe saw while it was drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Seen {
    name: &'static str,
    accent: Color,
    scale: f32,
    epoch: u64,
}

type Log = Rc<RefCell<Vec<Seen>>>;

/// A part that only notes the look in force when it is drawn.
struct Probe {
    log: Log,
    name: &'static str,
}

fn probe<'a>(log: &Log, name: &'static str) -> Element<'a, ()> {
    Element::new(Probe {
        log: Rc::clone(log),
        name,
    })
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Probe {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(20.0), Length::Fixed(10.0))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(Length::Fixed(20.0), Length::Fixed(10.0), Size::ZERO))
    }

    fn draw(
        &self,
        _tree: &Tree,
        _renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &renderer::Style,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let (accent, scale) = scheme::with(|look| (look.colors.accent_fill, look.choice.scale));
        self.log.borrow_mut().push(Seen {
            name: self.name,
            accent,
            scale,
            epoch: scheme::epoch(),
        });
    }
}

fn seen(log: &Log, name: &str) -> Vec<Seen> {
    log.borrow()
        .iter()
        .filter(|seen| seen.name == name)
        .copied()
        .collect()
}

/// The fill of the main button in the look in force with the accent `rgb`.
fn accent_of(rgb: Rgb) -> Color {
    scheme::with(|look| {
        Look::build(
            look.palette,
            Options {
                accent: Some(rgb),
                ..look.choice
            },
        )
        .colors
        .accent_fill
    })
}

const ROOM: Size = Size::new(200.0, 60.0);

/// A panel with its own `accent`: its parts draw with it, the parts around it with the window's;
/// the window's look is back in force once the frame is drawn.
#[test]
fn a_panel_takes_its_own_accent() {
    let log = Log::default();
    let (window, number) = (
        scheme::with(|look| look.colors.accent_fill),
        scheme::epoch(),
    );
    let view = row![
        probe(&log, "before"),
        scope(probe(&log, "panel")).accent(RED),
        probe(&log, "after"),
    ];
    testing::pixels(view.into(), ROOM, 1.0);
    let [before, panel, after] = ["before", "panel", "after"].map(|name| seen(&log, name)[0]);
    assert_eq!(before.accent, window);
    assert_eq!(after.accent, window);
    assert_eq!(panel.accent, accent_of(RED));
    assert_ne!(panel.accent, window, "the sample accent is not red");
    assert_eq!((before.epoch, after.epoch), (number, number));
    assert_ne!(
        panel.epoch, number,
        "the panel's look has a number of its own"
    );
    assert_eq!(scheme::depth(), 0);
    assert_eq!(scheme::epoch(), number);
    assert_eq!(scheme::with(|look| look.colors.accent_fill), window);
}

/// The same with a real part: a checked box takes the selection colour while it draws, so with a red
/// one in the panel the box there is red and the box beside it is not. The accent alone leaves both
/// as they are: it is for the main button.
#[test]
fn a_checked_box_in_the_panel_is_red() {
    let check = || crate::parts::check::check(true, "", |_| ()).status(crate::state::Status::Rest);
    let red = |vars: &mut Vars| {
        vars.palette.materials.sel = Color::from_rgb8(RED[0], RED[1], RED[2]);
    };
    let view = row![
        container(check()).width(40),
        container(scope(check()).vars(red)).width(40),
        container(scope(check()).accent(RED)).width(40),
    ];
    let pixels = testing::pixels(view.into(), ROOM, 1.0);
    let width = ROOM.width as usize;
    let at = |x: usize, y: usize| {
        let i = (y * width + x) * 4;
        [pixels[i], pixels[i + 1], pixels[i + 2]]
    };
    // Below the tick, inside the box.
    let (window, panel) = (at(3, 11), at(43, 11));
    assert!(
        panel[0] > 180 && panel[1] < 110 && panel[2] < 110,
        "the box in the panel is not red: {panel:?}"
    );
    assert_ne!(window, panel, "the box beside the panel took its colour");
    assert_eq!(window, at(83, 11), "an accent does not colour a box");
}

/// Scopes nest: the inner one starts from the outer one's look and changes it further; a scope
/// that changes nothing in effect has the very look it is in.
#[test]
fn scopes_nest() {
    let log = Log::default();
    let view = scope(row![
        probe(&log, "outer"),
        scope(probe(&log, "inner")).scale(1.5),
        scope(probe(&log, "same")).vars(|_| {}),
    ])
    .accent(RED);
    testing::pixels(view.into(), ROOM, 1.0);
    let [outer, inner, same] = ["outer", "inner", "same"].map(|name| seen(&log, name)[0]);
    assert_eq!((outer.accent, outer.scale), (accent_of(RED), 1.0));
    assert_eq!((inner.accent, inner.scale), (accent_of(RED), 1.5));
    assert_eq!((same.accent, same.scale), (outer.accent, outer.scale));
    let rebuilt = scheme::with(|look| Look::build(look.palette, look.choice));
    assert!(
        scheme::with(|look| *look == rebuilt),
        "a look built again from its own variables is the same look"
    );
}

/// `Look::build` runs once for a scope, not on every frame: frames after the first take the look
/// from the tree (or the thread's table) under the same number; a new window look builds it again.
#[test]
fn the_look_of_a_scope_is_built_once() {
    let log = Log::default();
    let view = || -> Element<'_, ()> {
        scope(probe(&log, "panel"))
            .accent([0x12, 0x9A, 0x55])
            .into()
    };
    let built = || BUILT.with(std::cell::Cell::get);
    let start = built();
    let mut renderer = renderer();
    let mut cache = Cache::default();
    for _ in 0..3 {
        let mut ui = UserInterface::build(view(), ROOM, cache, &mut renderer);
        ui.draw(
            &mut renderer,
            &iced::Theme::Dark,
            &style(),
            mouse::Cursor::Unavailable,
        );
        cache = ui.into_cache();
    }
    assert_eq!(
        built() - start,
        1,
        "three frames built the look more than once"
    );
    let numbers: Vec<u64> = seen(&log, "panel").iter().map(|seen| seen.epoch).collect();
    assert_eq!(numbers.len(), 3);
    assert!(numbers.iter().all(|&n| n == numbers[0]), "{numbers:?}");

    testing::update(|choice| choice.glow = 150);
    let mut ui = UserInterface::build(view(), ROOM, cache, &mut renderer);
    ui.draw(
        &mut renderer,
        &iced::Theme::Dark,
        &style(),
        mouse::Cursor::Unavailable,
    );
    testing::update(|choice| *choice = testing::Choice::default());
    assert_eq!(
        built() - start,
        2,
        "a new window look did not reach the scope"
    );
    assert_ne!(seen(&log, "panel")[3].epoch, numbers[0]);
}

/// Content built with `scope_with` reads the scope's look while it is built, and that look is the
/// one it is drawn with, under one number.
#[test]
fn content_built_inside_takes_the_look() {
    let log = Log::default();
    let read = Rc::new(RefCell::new(None));
    let view: Element<'_, ()> = scope_with(|| {
        *read.borrow_mut() = Some((
            scheme::with(|look| look.colors.accent_fill),
            scheme::epoch(),
        ));
        probe(&log, "panel")
    })
    .accent(RED)
    .into();
    assert_eq!(scheme::depth(), 0);
    testing::pixels(view, ROOM, 1.0);
    let panel = seen(&log, "panel")[0];
    assert_eq!(*read.borrow(), Some((panel.accent, panel.epoch)));
    assert_eq!(panel.accent, accent_of(RED));
}

fn renderer() -> iced::Renderer {
    block_on(<iced::Renderer as Headless>::new(
        testing::FONT,
        crate::standard::text(crate::standard::scale::TEXT_SM).into(),
        Some("tiny-skia"),
    ))
    .expect("tiny-skia without a window")
}

fn style() -> Style {
    Style {
        text_color: Color::WHITE,
    }
}

/// The tip of a button in the panel takes the panel's look: iced lays out and draws pop-up layers
/// after the tree, when the scope has returned, so the scope wraps them too.
#[test]
fn a_tip_of_the_panel_takes_its_look() {
    let log = Log::default();
    let view = || -> Element<'_, ()> {
        container(
            scope(crate::tip::tip(
                probe(&log, "button"),
                probe(&log, "tip"),
                crate::tip::Side::Below,
            ))
            .accent(RED),
        )
        .padding(20)
        .into()
    };
    let room = Size::new(300.0, 200.0);
    let at = Point::new(30.0, 25.0);
    let cursor = mouse::Cursor::Available(at);
    let mut renderer = renderer();
    crate::motion::freeze_now();
    let mut ui = UserInterface::build(view(), room, Cache::default(), &mut renderer);
    let moved = Event::Mouse(mouse::Event::CursorMoved { position: at });
    let redraw = Event::Window(window::Event::RedrawRequested(crate::motion::now()));
    let _ = ui.update(
        &[moved, redraw.clone()],
        cursor,
        &mut renderer,
        &mut clipboard::Null,
        &mut Vec::new(),
    );
    // The tip opens once the mouse has rested on the button for the delay.
    crate::motion::advance(crate::tip::DELAY);
    let redraw = Event::Window(window::Event::RedrawRequested(crate::motion::now()));
    let _ = ui.update(
        std::slice::from_ref(&redraw),
        cursor,
        &mut renderer,
        &mut clipboard::Null,
        &mut Vec::new(),
    );
    let cache = ui.into_cache();
    // A window lays its pop-up layers out in `update`, then draws them.
    let mut ui = UserInterface::build(view(), room, cache, &mut renderer);
    let _ = ui.update(
        &[redraw],
        cursor,
        &mut renderer,
        &mut clipboard::Null,
        &mut Vec::new(),
    );
    ui.draw(&mut renderer, &iced::Theme::Dark, &style(), cursor);
    crate::motion::freeze(None);

    let tip = seen(&log, "tip");
    assert!(!tip.is_empty(), "the tip did not open");
    let button = *seen(&log, "button").last().expect("the button is drawn");
    assert_eq!(button.accent, accent_of(RED));
    let last = tip[tip.len() - 1];
    assert_eq!((last.accent, last.epoch), (button.accent, button.epoch));
    assert_eq!(scheme::depth(), 0);
}

/// Two windows on two monitors, 100 % and 150 %, drawn one after another on one thread, each a
/// scope with its own scale: a one-point line is one sharp device pixel in both. Without the
/// scope the 150 % window would draw it with the window look's scale, 1.5 pixels, half-toned.
#[test]
fn two_windows_100_and_150_draw_one_pixel_lines() {
    let room = Size::new(60.0, 30.0);
    let line = |scale: Option<f32>| -> Element<'static, ()> {
        let content: Element<'static, ()> =
            container(crate::finish::hairline(Color::WHITE, 40.0, false))
                .padding(10)
                .into();
        match scale {
            Some(scale) => scope(content).scale(scale).into(),
            None => content,
        }
    };
    // The rows of the column at x = 30 points: how many are white, how many are half-toned.
    let rows = |pixels: &[u8], scale: f32| {
        let width = (room.width * scale).round() as usize;
        let height = (room.height * scale).round() as usize;
        let x = (30.0 * scale) as usize;
        let (mut white, mut half) = (0, 0);
        for y in 0..height {
            let red = pixels[(y * width + x) * 4];
            if red == 255 {
                white += 1;
            } else if red > 60 {
                half += 1;
            }
        }
        (white, half)
    };
    assert_eq!(scheme::with(|look| look.choice.scale), 1.0);
    let first = testing::pixels(line(Some(1.0)), room, 1.0);
    let second = testing::pixels(line(Some(1.5)), room, 1.5);
    let again = testing::pixels(line(Some(1.0)), room, 1.0);
    assert_eq!(rows(&first, 1.0), (1, 0), "100 %");
    assert_eq!(rows(&second, 1.5), (1, 0), "150 %");
    assert!(first == again, "the 150 % window changed the 100 % one");
    assert_eq!(scheme::with(|look| look.choice.scale), 1.0);
    let unscoped = testing::pixels(line(None), room, 1.5);
    assert_ne!(
        rows(&unscoped, 1.5),
        (1, 0),
        "without its scope the 150 % line should not be one pixel"
    );
}
