#![allow(clippy::disallowed_methods, reason = "the colours of the test itself")]

use std::borrow::Cow;

use iced::advanced::clipboard;
use iced::advanced::renderer::{Headless, Style};
use iced::widget::container;
use iced::{Element, Event, Length, mouse, window};
use iced_test::runtime::user_interface::{Cache, UserInterface};
use lumora_fx::sheet::{Field, Layer, Light};
use lumora_fx::slab::Bevel;

use super::*;
use crate::motion;
use crate::parts::surface::{PanelOptions, panel};
use crate::scheme::{Look, Options, Palette};

/// A bright texture, so that a cut cannot be taken for a flat fill.
const fn rough(tone: Rgb) -> Recipe {
    Recipe::new(
        tone,
        Cow::Borrowed(&[Layer::Field {
            field: Field::Fine { size: 3.0 },
            seed: 7,
            light: [255.0; 3],
            light_alpha: 0.4,
            dark: [0.0; 3],
            dark_alpha: 0.4,
        }]),
        Light::NONE,
    )
}

static ROUGH: Recipe = rough([120.0, 90.0, 60.0]);
static OTHER: Recipe = rough([40.0, 60.0, 90.0]);
static DESK_TONE: Recipe = Recipe::flat([20.0, 20.0, 20.0]);

const PLATE: Slab = Slab::new([0.1, 0.1], [0.4, 0.4], Some(Bevel::new(2.0, 0.2, 0.4)));

fn cast(slab: &'static Recipe) -> Cast {
    Cast {
        slab,
        desk: &DESK_TONE,
        plate: PLATE,
        veil: Color::BLACK,
    }
}

fn need(look: Option<Cast>, coming: Option<Cast>, size: [u32; 2]) -> Need {
    Need {
        look,
        coming,
        size,
        scale: 1.0,
    }
}

/// Turns `press` until it has nothing to wait for; the clock of the test stands.
fn settle(press: &mut Press, now: Instant, need: Need) {
    let began = motion::now();
    while let Some(wait) = press.turn(now, need, false) {
        assert_eq!(wait, POLL, "nothing is to rest here");
        assert!(began.elapsed() < Duration::from_secs(20), "never painted");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn shown(press: &Press) -> Option<([u32; 2], Cast)> {
    press
        .shown
        .as_ref()
        .map(|sheet| (sheet.order.size, sheet.order.cast))
}

/// The coming look is painted beside the one on the screen and takes its place when the window is
/// drawn with it — at once, with nothing between them.
#[test]
fn the_coming_sheet_waits_until_the_look_is_taken() {
    let (old, new) = (cast(&ROUGH), cast(&OTHER));
    let mut press = Press::default();
    let now = motion::now();
    settle(&mut press, now, need(Some(old), None, [64, 40]));
    assert_eq!(shown(&press), Some(([64, 40], old)));

    assert!(!press.ready(new));
    settle(&mut press, now, need(Some(old), Some(new), [64, 40]));
    assert!(press.ready(new));
    assert_eq!(shown(&press), Some(([64, 40], old)), "too early");

    assert_eq!(
        press.turn(now, need(Some(new), None, [64, 40]), false),
        None
    );
    assert_eq!(shown(&press), Some(([64, 40], new)));
    assert!(press.next.is_none() && press.job.is_none());
}

/// Quick clicks over looks do not queue: a new order stops the one before, and its picture never
/// comes.
#[test]
fn a_newer_order_stops_the_older_one() {
    let (old, new) = (cast(&ROUGH), cast(&OTHER));
    let mut press = Press::default();
    let now = motion::now();
    // A picture that takes long enough to be caught at work.
    let size = [2400, 1600];
    assert_eq!(
        press.turn(now, need(None, Some(old), size), false),
        Some(POLL)
    );
    let stop = Arc::clone(&press.job.as_ref().expect("a job").stop);
    assert!(!stop.load(Ordering::Relaxed));
    assert_eq!(
        press.turn(now, need(None, Some(new), size), false),
        Some(POLL)
    );
    assert!(stop.load(Ordering::Relaxed), "the older one works on");
    settle(&mut press, now, need(None, Some(new), size));
    assert!(press.ready(new) && !press.ready(old));

    // The person went back to the look on the screen: nothing is painted any more.
    assert_eq!(
        press.turn(now, need(None, Some(old), size), false),
        Some(POLL)
    );
    let stop = Arc::clone(&press.job.as_ref().expect("a job").stop);
    assert_eq!(press.turn(now, need(None, None, size), false), None);
    assert!(stop.load(Ordering::Relaxed) && press.next.is_none());
}

/// While the window is stretched the old picture is stretched with it; a new one is painted when
/// the size has rested.
#[test]
fn a_new_size_waits_for_the_window_to_rest() {
    let steel = cast(&ROUGH);
    let mut press = Press::default();
    let now = motion::now();
    settle(&mut press, now, need(Some(steel), None, [64, 40]));
    let mut at = now;
    for width in [70, 80, 90] {
        at += REST / 2;
        let wait = press.turn(at, need(Some(steel), None, [width, 40]), false);
        assert_eq!(wait, Some(REST), "the clock starts again with every size");
        assert!(press.job.is_none());
        assert_eq!(shown(&press), Some(([64, 40], steel)));
    }
    let last = need(Some(steel), None, [90, 40]);
    assert_eq!(
        press.turn(at + REST / 3, last, false),
        Some(REST - REST / 3)
    );
    assert_eq!(press.turn(at + REST, last, false), Some(POLL));
    settle(&mut press, at + REST, last);
    assert_eq!(shown(&press), Some(([90, 40], steel)));
}

/// A window with no size — minimised — and a palette without a cast order nothing.
#[test]
fn nothing_is_painted_for_nobody() {
    let steel = cast(&ROUGH);
    let mut press = Press::default();
    let now = motion::now();
    assert_eq!(
        press.turn(now, need(Some(steel), None, [0, 0]), false),
        None
    );
    assert_eq!(press.turn(now, need(None, None, [64, 40]), false), None);
    assert!(press.job.is_none() && press.shown.is_none());
    settle(&mut press, now, need(Some(steel), None, [64, 40]));
    assert_eq!(
        press.turn(now, need(Some(steel), None, [0, 0]), false),
        None
    );
    assert!(
        press.shown.is_some(),
        "it is still there when the window is back"
    );
    assert_eq!(press.turn(now, need(None, None, [64, 40]), false), None);
    assert!(press.shown.is_none(), "the memory is given back");
}

/// The application is told once that a look may be taken, however many frames it needs to take it;
/// the same look asked for again later is told again.
#[test]
fn the_news_comes_once() {
    let (old, new) = (cast(&ROUGH), cast(&OTHER));
    let mut press = Press::default();
    let now = motion::now();
    let waiting = need(Some(old), Some(new), [64, 40]);
    assert!(!press.tell(Some(new), true), "nothing is painted yet");
    settle(&mut press, now, waiting);
    assert!(press.tell(Some(new), true));
    for _ in 0..3 {
        assert_eq!(press.turn(now, waiting, false), None);
        assert!(!press.tell(Some(new), true));
    }
    assert!(!press.tell(None, true));
    assert!(press.tell(Some(new), true));
    // Sheets are off: there is nothing to wait for, and still one word is enough.
    assert!(press.tell(Some(old), false) && !press.tell(Some(old), false));
}

const SIZE: iced::Size = iced::Size::new(240.0, 160.0);

fn look_of(cast: Option<Cast>, sheets: bool) -> Look {
    let palette = Palette {
        cast,
        ..Palette::dark()
    };
    let options = Options {
        sheets,
        ..Options::default()
    };
    Look::build(palette, options)
}

/// One panel in a window.
fn view<'a>(coming: Option<Cast>) -> Element<'a, &'static str> {
    let content = container(panel(
        iced::widget::Space::new()
            .width(Length::Fill)
            .height(Length::Fill),
        0.0,
        PanelOptions::default(),
        false,
        None,
    ))
    .padding(20);
    match coming {
        Some(cast) => crate::body::preparing(content, cast, "ready"),
        None => crate::body::body(content),
    }
}

struct Window {
    renderer: iced::Renderer,
    cache: Option<Cache>,
}

impl Window {
    fn new() -> Self {
        let make = <iced::Renderer as Headless>::new(
            iced::Font::DEFAULT,
            iced::Pixels(12.0),
            Some("tiny-skia"),
        );
        Self {
            renderer: iced::futures::executor::block_on(make).expect("tiny-skia"),
            cache: Some(Cache::default()),
        }
    }

    /// A frame of `view` as a window draws it, and the messages that came with it.
    fn frame(&mut self, view: Element<'_, &'static str>) -> (Vec<u8>, Vec<&'static str>) {
        let cursor = mouse::Cursor::Unavailable;
        let cache = self.cache.take().unwrap_or_default();
        let mut ui = UserInterface::build(view, SIZE, cache, &mut self.renderer);
        let mut messages = Vec::new();
        let redraw = Event::Window(window::Event::RedrawRequested(motion::now()));
        let _ = ui.update(
            &[redraw],
            cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        let style = Style {
            text_color: Color::WHITE,
        };
        ui.draw(&mut self.renderer, &iced::Theme::Dark, &style, cursor);
        self.cache = Some(ui.into_cache());
        let size = iced::Size::new(SIZE.width as u32, SIZE.height as u32);
        let frame = self.renderer.screenshot(size, 1.0, Color::BLACK);
        (frame, messages)
    }
}

fn pixel(frame: &[u8], x: usize, y: usize) -> [u8; 3] {
    let i = (y * SIZE.width as usize + x) * 4;
    [frame[i], frame[i + 1], frame[i + 2]]
}

/// How many different colours a line across the middle of the panel has.
fn colours(frame: &[u8]) -> usize {
    let mut seen: Vec<_> = (40..200).map(|x| pixel(frame, x, 80)).collect();
    seen.sort_unstable();
    seen.dedup();
    seen.len()
}

/// The whole way of a click on a look: the window stays as it was until the sheet is ready, the
/// message comes once, and the first frame of the new look has its texture.
#[test]
fn a_look_changes_without_an_empty_frame() {
    look::set(look_of(None, true));
    let mut window = Window::new();
    let steel = cast(&ROUGH);
    let (before, _) = window.frame(view(None));
    let began = motion::now();
    loop {
        let (frame, messages) = window.frame(view(Some(steel)));
        assert!(frame == before, "the old look must stand still");
        if !messages.is_empty() {
            assert_eq!(messages, ["ready"]);
            break;
        }
        assert!(began.elapsed() < Duration::from_secs(20), "never ready");
        std::thread::sleep(Duration::from_millis(1));
    }
    look::set(look_of(Some(steel), true));
    let (after, _) = window.frame(view(None));
    assert!(colours(&after) > 10, "a flat first frame");
    look::set(look_of(None, true));
    let (back, _) = window.frame(view(None));
    assert!(back == before, "and back at once");
    PRESS.with(|press| {
        assert!(press.borrow().held.is_none(), "the picture is let go");
    });
    look::reset(look_of(None, true));
}

/// The same look asked for again, after one of plain colours, is told of again: a window that draws no
/// look to come between the two is all the kit has to know it by.
#[test]
fn the_same_look_comes_a_second_time() {
    let mut window = Window::new();
    let steel = cast(&ROUGH);
    for time in ["first", "second"] {
        look::set(look_of(None, true));
        let (_, none) = window.frame(view(None));
        assert!(none.is_empty());
        let began = motion::now();
        let mut told = 0;
        while told == 0 {
            told = window.frame(view(Some(steel))).1.len();
            assert!(began.elapsed() < Duration::from_secs(20), "the {time} time");
            std::thread::sleep(Duration::from_millis(1));
        }
        look::set(look_of(Some(steel), true));
        let _ = window.frame(view(None));
    }
    look::reset(look_of(None, true));
}

/// A panel shows the sheet itself: the same pixels at the same place, wherever it stands.
#[test]
fn a_panel_is_cut_from_the_sheet() {
    inline(true);
    let steel = Cast {
        plate: Slab::default(),
        ..cast(&ROUGH)
    };
    look::set(look_of(Some(steel), true));
    let (frame, _) = Window::new().frame(view(None));
    let (w, h) = (SIZE.width as u32, SIZE.height as u32);
    let sheet = ROUGH.bake(Area::window(w, h, 1.0), 1);
    // An idle panel is dimmed a little: compare the shape of the texture, not its tone.
    let dim = PanelOptions::default().recede;
    let veil = look::with(|look| look.veil);
    for (x, y) in [(60, 60), (100, 80), (180, 120), (24, 80)] {
        let i = (y * w as usize + x) * 4;
        for (c, veil) in [veil.r, veil.g, veil.b].into_iter().enumerate() {
            let bare = f32::from(sheet[i + c]);
            let want = bare + (veil * 255.0 - bare) * f32::from(dim) / 100.0;
            let got = f32::from(pixel(&frame, x, y)[c]);
            assert!((want - got).abs() <= 1.5, "{x}, {y}: {got} for {want}");
        }
    }
    assert_eq!(pixel(&frame, 5, 5), [20; 3], "the desk");
    inline(false);
    look::reset(look_of(None, true));
}

/// On a weak computer the look keeps its colours and loses its pictures; a coming one is taken at
/// once.
#[test]
fn without_sheets_the_tones_stay() {
    look::set(look_of(Some(cast(&ROUGH)), false));
    let mut window = Window::new();
    let (frame, messages) = window.frame(view(Some(cast(&OTHER))));
    assert_eq!(messages, ["ready"]);
    assert_eq!(colours(&frame), 1);
    let [r, g, b] = pixel(&frame, 100, 80);
    assert!(r > g && g > b, "the tone of the material: {r} {g} {b}");
    PRESS.with(|press| assert!(press.borrow().job.is_none(), "nothing is painted"));
    look::reset(look_of(None, true));
}

/// Text is fitted to the material with the light of the plate on it.
#[test]
fn the_ends_hold_the_light_of_the_plate() {
    let bare = Cast {
        plate: Slab::default(),
        ..cast(&ROUGH)
    };
    let (bare, lit) = (bare.ends(), cast(&ROUGH).ends());
    assert!(lit.light.r > bare.light.r && lit.dark.r < bare.dark.r);
    look::set(look_of(Some(cast(&ROUGH)), true));
    look::with(|look| assert_eq!(look.ground, lit));
    look::reset(look_of(None, true));
}

/// A desk with a picture on it.
pub(super) static RIDGES: Recipe = {
    let mut desk = Recipe::flat([20.0, 20.0, 20.0]);
    desk.view = Some(lumora_fx::sheet::View::Ridges {
        sky: [[30.0, 40.0, 60.0], [60.0, 80.0, 110.0]],
        glow: [220.0, 140.0, 100.0],
        sun: [0.5, 0.4],
        power: 0.7,
        mist: [110.0, 125.0, 150.0],
        near: [10.0, 12.0, 18.0],
        count: 5,
        stand: [0.4, 0.95],
        seed: 3,
    });
    desk
};

/// The look of a window of glass over a picture.
fn glass(sheets: bool) -> Look {
    let cast = Cast {
        desk: &RIDGES,
        ..cast(&ROUGH)
    };
    let mut palette = Palette {
        sheer: Some(cast.ends()),
        ..look_of(Some(cast), sheets).palette
    };
    palette.tokens.panel = tone(ROUGH.tone);
    let options = Options {
        sheets,
        ..Options::default()
    };
    Look::build(palette, options)
}

fn near(a: Color, b: Color) -> bool {
    let [a, b] = [a, b].map(Color::into_rgba8);
    (a.iter().zip(b)).all(|(a, b)| a.abs_diff(b) <= 1)
}

/// A film over what it was made for is the colour asked for, and there is no thinner one: one of its channels is
/// black or white.
#[test]
fn a_film_gives_its_colour() {
    let grey = |v: u8| Color::from_rgb8(v, v, v);
    let (panel, warm) = (Color::from_rgb8(47, 50, 56), Color::from_rgb8(200, 90, 40));
    for (under, color) in [
        (panel, Color::from_rgb8(22, 25, 31)),
        (panel, Color::from_rgb8(70, 74, 82)),
        (panel, warm),
        (warm, panel),
        (grey(255), grey(240)),
        (grey(0), grey(12)),
    ] {
        let film = film(under, color);
        let seen = crate::state::over(film, under);
        assert!(near(seen, color), "{under:?} {color:?}: {seen:?}");
        let ends = [film.r, film.g, film.b];
        assert!(
            ends.iter().any(|end| *end < 1e-3 || *end > 1.0 - 1e-3),
            "{film:?}"
        );
    }
    assert_eq!(
        film(panel, panel).a,
        0.0,
        "nothing is laid on its own colour"
    );
    let see_through = Color::WHITE.scale_alpha(0.1);
    assert_eq!(film(panel, see_through), see_through);
}

/// On glass a ground lets the panel through and is still its colour over the plain tone of it; words are asked
/// to read on every spot. With materials off, and in any other look, it is the colour itself.
#[test]
fn what_lies_on_glass_lets_it_through() {
    let asked = || {
        let look = look::with(|look| *look);
        let color = look.colors.workspace;
        (laid(color), color, look.colors.panel, spots(color))
    };
    look::set(glass(true));
    let (film, color, panel, [flat, dark, light]) = asked();
    assert!(film.a > 0.0 && film.a < 1.0, "{film:?}");
    assert!(near(crate::state::over(film, panel), color));
    assert_eq!(flat, color);
    assert!(dark.r < color.r && light.r > color.r, "{dark:?} {light:?}");
    for look in [glass(false), look_of(Some(cast(&ROUGH)), true)] {
        look::set(look);
        let (laid, color, _, spots) = asked();
        assert_eq!((laid, spots), (color, [color; 3]));
    }
    look::reset(look_of(None, true));
}

/// A plain desk is light alone and is painted small; one with a picture is as sharp as the window.
#[test]
fn a_desk_with_a_picture_is_as_large_as_the_window() {
    let size = |desk| {
        let order = Order {
            cast: Cast {
                desk,
                ..cast(&ROUGH)
            },
            size: [200, 120],
            scale: 1.0,
        };
        let sheet = order.paint(&AtomicBool::new(false)).expect("painted");
        match sheet.desk {
            Handle::Rgba { width, height, .. } => [width, height],
            _ => panic!("pixels"),
        }
    };
    assert_eq!(size(&DESK_TONE), DESK);
    assert_eq!(size(&RIDGES), [200, 120]);
}

/// The panel that rises from the last line stands on the desk; where there is a picture on the desk it is a plate
/// of the material, and its words do not lie on the picture.
#[test]
fn over_a_picture_a_risen_panel_is_a_plate() {
    inline(true);
    let risen = || {
        let room = iced::widget::Space::new()
            .width(Length::Fill)
            .height(Length::Fill);
        crate::body::body(container(crate::parts::surface::risen(room, None)).padding(20))
    };
    let rough_at = |look| {
        look::set(look);
        let (frame, _) = Window::new().frame(risen());
        colours(&frame)
    };
    assert_eq!(
        rough_at(look_of(Some(cast(&ROUGH)), true)),
        1,
        "the plain desk"
    );
    assert!(rough_at(glass(true)) > 10, "the texture of the panels");
    assert_eq!(rough_at(glass(false)), 1, "no pictures, no plate of them");
    inline(false);
    look::reset(look_of(None, true));
}

/// What is laid over something is whole on glass too: nothing under it shows through.
#[test]
fn a_layer_over_something_is_not_see_through() {
    inline(true);
    look::set(glass(true));
    let plate = |over: bool| {
        let card = || {
            let room = iced::widget::Space::new().width(200).height(120);
            crate::parts::card::card(room).into()
        };
        let room = iced::widget::Space::new().width(200).height(120);
        let under = crate::parts::frame::frame(room).background(Color::from_rgb8(250, 60, 60));
        let content = if over {
            crate::layer::over(under, Some(card()))
        } else {
            iced::widget::stack![under, card()].into()
        };
        let (frame, _) = Window::new().frame(crate::body::body(container(content).padding(20)));
        pixel(&frame, 120, 80)
    };
    let card = look::with(|look| look.colors.card).into_rgba8();
    let (through, whole) = (plate(false), plate(true));
    assert!(
        through[0] > card[0] + 30,
        "a card alone is glass: {through:?}"
    );
    assert_eq!(whole, [card[0], card[1], card[2]]);
    inline(false);
    look::reset(look_of(None, true));
}
