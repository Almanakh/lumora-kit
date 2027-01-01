use std::borrow::Cow;
use std::time::Duration;

use iced::futures::executor::block_on;
use iced_test::core::renderer::{Headless, Style};
use iced_test::runtime::user_interface::{Cache, State, UserInterface};
use lumora_fx::sheet::{Field, Layer, Light, Recipe};
use lumora_fx::slab::Slab;

use super::*;
use crate::cast::{Cast, inline};
use crate::testing;

/// Light and dark grains, so that a cut cannot be taken for a flat fill.
static ROUGH: Recipe = Recipe::new(
    [120.0, 90.0, 60.0],
    Cow::Borrowed(&[Layer::Field {
        field: Field::Fine { size: 3.0 },
        seed: 7,
        light: [255.0; 3],
        light_alpha: 0.4,
        dark: [0.0; 3],
        dark_alpha: 0.4,
    }]),
    Light::NONE,
);
static DESK_TONE: Recipe = Recipe::flat([20.0, 20.0, 20.0]);

fn material() -> Palette {
    Palette {
        cast: Some(Cast {
            slab: &ROUGH,
            desk: &DESK_TONE,
            plate: Slab::new([0.0, 0.0], [0.4, 0.4], None),
            veil: Color::TRANSPARENT,
        }),
        ..Palette::dark()
    }
}

fn frame(sample: Sample, scale: f32) -> Vec<u8> {
    inline(true);
    testing::update(|choice| choice.scale = scale);
    let view: Element<'_, ()> = sample.into();
    let frame = testing::pixels(view, SIZE, scale);
    testing::update(|choice| choice.scale = 1.0);
    inline(false);
    frame
}

fn dot(frame: &[u8], x: usize, y: usize) -> [u8; 3] {
    let i = (y * SIZE.width as usize + x) * 4;
    [frame[i], frame[i + 1], frame[i + 2]]
}

fn near(got: [u8; 3], want: Color) -> bool {
    let [r, g, b, _] = want.into_rgba8();
    got.iter().zip([r, g, b]).all(|(a, b)| a.abs_diff(b) <= 2)
}

/// The sample is in its own colours, not in those of the window: a light one in a dark window.
#[test]
fn a_sample_has_the_colours_of_its_own_look() {
    let light = Palette::light();
    let frame = frame(sample(light, Icon::CHECK).series(2), 1.0);
    assert!(near(dot(&frame, 60, 20), light.tokens.panel), "the plate");
    assert!(
        near(dot(&frame, 80, 62), light.tokens.workspace),
        "the display"
    );
    let tile = light.tokens.series[2];
    assert!(near(dot(&frame, 24, 57), tile), "the tile of the sound");
    let veil = mix(light.tokens.workspace, tile, light.tokens.series_fill);
    assert!(near(dot(&frame, 60, 57), veil), "the clip");
    let ground = look::with(|look| look.colors.workspace);
    assert!(near(dot(&frame, 0, 0), ground), "the corner is cut off");
}

/// A program gives the clip its own colours, and they make another picture.
#[test]
fn a_clip_takes_the_colours_it_is_given() {
    let palette = Palette::dark();
    let [fill, notes] = [palette.tokens.warning, palette.tokens.text];
    let frame = frame(sample(palette, Icon::CHECK).clip(fill, notes), 1.0);
    assert!(near(dot(&frame, 60, 57), fill), "the clip");
    assert!(near(dot(&frame, 61, 50), notes), "a note");
}

/// A material that sets its lists off its plates shows the names of the sounds on a display.
#[test]
fn the_names_lie_on_a_display_where_lists_are_set_off() {
    let mut palette = material();
    let plain = frame(sample(palette, Icon::CHECK), 1.0);
    let veil = Color::BLACK.scale_alpha(0.3);
    palette.cast = palette.cast.map(|cast| Cast { veil, ..cast });
    let set_off = frame(sample(palette, Icon::CHECK), 1.0);
    assert!(near(dot(&set_off, 30, 38), palette.tokens.workspace));
    assert!(!near(dot(&plain, 30, 38), palette.tokens.workspace));
}

/// The plate is cut from the sheet at the place asked for, pixel for pixel.
#[test]
fn the_plate_is_a_piece_of_the_sheet() {
    let palette = material();
    let frame = frame(sample(palette, Icon::CHECK).from(0.5, 0.25), 1.0);
    let (w, h) = (WINDOW.width as u32, WINDOW.height as u32);
    let piece = ROUGH.bake(Area::window(w, h, 1.0).part(w / 2, h / 4, 96, 56), 1);
    for (x, y) in [(40, 20), (60, 25), (80, 30)] {
        let i = ((y - 8) * 96 + (x - 8)) * 4;
        let want = super::tone([piece[i], piece[i + 1], piece[i + 2]].map(f32::from));
        assert!(near(dot(&frame, x, y), want), "{x}, {y}");
    }
    let elsewhere = self::frame(sample(palette, Icon::CHECK), 1.0);
    assert!(frame != elsewhere, "another place is another piece");
    let _ = self::frame(sample(palette, Icon::CHECK).from(1.0, 1.0), 1.25);
}

/// The picture behind the window is small on a sample: the gap beside the plate goes from the light of the sky to
/// the near mountains, where a piece as large as life would be one colour.
#[test]
fn a_picture_behind_the_window_is_small_on_a_sample() {
    let mut palette = material();
    palette.cast = palette.cast.map(|cast| Cast {
        desk: &crate::cast::tests::RIDGES,
        ..cast
    });
    let frame = frame(sample(palette, Icon::CHECK).from(0.4, 0.36), 1.0);
    let light = |y: usize| dot(&frame, 3, y).iter().map(|v| u32::from(*v)).sum::<u32>();
    let gap: Vec<u32> = (8..56).map(light).collect();
    let (dark, bright) = (gap.iter().min(), gap.iter().max());
    assert!(bright > dark.map(|dark| dark * 3 / 2).as_ref(), "{gap:?}");
}

/// Off the drawing thread: nothing at first, the picture soon after, and the next time at once.
#[test]
fn a_picture_comes_from_a_thread_and_is_kept() {
    let order = sample(material(), Icon::CHECK).order();
    let mut shelf = Shelf::default();
    assert!(
        shelf.ask(&order, false).is_none(),
        "nothing is painted here"
    );
    let other = Order { series: 1, ..order };
    assert!(shelf.ask(&other, false).is_none(), "one at a time");
    let first = shelf.job.as_ref().map(|(order, _)| *order);
    assert_eq!(first, Some(order));
    let mut waited = 0;
    let picture = loop {
        if let Some(picture) = shelf.ask(&order, false) {
            break picture;
        }
        waited += 1;
        assert!(waited < 4000, "the picture never came");
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    assert_eq!(picture.order, order);
    assert!(shelf.job.is_none());
    assert!(shelf.ask(&order, false).is_some(), "kept");
}

/// The shelf holds a list of looks and forgets what was not asked for the longest.
#[test]
fn the_shelf_forgets_the_oldest() {
    let first = sample(Palette::dark(), Icon::CHECK).order();
    let mut shelf = Shelf::default();
    let _ = shelf.ask(&first, true);
    for series in 1..KEPT + 10 {
        let _ = shelf.ask(&Order { series, ..first }, true);
        let _ = shelf.ask(&first, true);
    }
    assert_eq!(shelf.done.len(), KEPT);
    assert!(shelf.done.iter().any(|picture| picture.order == first));
}

/// A wave stands in the middle of its tile: at 125 % both are an odd number of pixels wide, and the
/// two halves left over were once both rounded to the right.
#[test]
fn a_wave_stands_in_the_middle_of_its_tile() {
    const WAVE: Icon = Icon::line("wave", "M2 11C4 11 4 5 6 5C8 5 8 11 10 11C12 11 12 5 14 5");
    for scale in [1.0, 1.25, 2.0] {
        let palette = Palette::dark();
        let frame = frame(sample(palette, WAVE), scale);
        let width = (SIZE.width * scale) as usize;
        let edge = |points: f32| (points * scale).round() as usize;
        let ground = palette.tokens.series[0].into_rgba8();
        let ink = |x: usize| {
            // Away from the round corners.
            (edge(TILE.y + 5.0)..edge(TILE.y + 15.0)).any(|y| {
                let i = (y * width + x) * 4;
                // Strong ink: the soft edge of a slanted line is not counted.
                (0..3).any(|c| frame[i + c].abs_diff(ground[c]) > 90)
            })
        };
        let across = edge(TILE.x)..edge(TILE.x + TILE.width);
        let left = across.clone().take_while(|x| !ink(*x)).count();
        let right = across.rev().take_while(|x| !ink(*x)).count();
        // An odd ink on an even tile leaves one pixel over.
        assert!(left.abs_diff(right) <= 1, "at {scale}: {left} and {right}");
    }
}

/// A row of samples on the screen, frame after frame, on a clock that stands still.
struct Row {
    renderer: iced::Renderer,
    cache: Option<Cache>,
}

const ROW: Size = Size::new(SIZE.width * 3.0, SIZE.height);

impl Row {
    fn new() -> Self {
        motion::freeze_now();
        Self {
            renderer: block_on(<iced::Renderer as Headless>::new(
                iced::Font::DEFAULT,
                14.0.into(),
                Some("tiny-skia"),
            ))
            .expect("tiny-skia without a window"),
            cache: Some(Cache::default()),
        }
    }

    /// The display of each sample in the next frame, `after` the one before, and whether the row
    /// asks for another.
    fn frame(&mut self, set: &Samples, after: u64) -> (Vec<[u8; 3]>, bool) {
        motion::advance(Duration::from_millis(after));
        let tiles = set.0.samples.iter().map(|sample| set.show(*sample));
        let view: Element<'_, ()> = iced::widget::Row::with_children(tiles).into();
        let cache = self.cache.take().unwrap_or_default();
        let mut ui = UserInterface::build(view, ROW, cache, &mut self.renderer);
        let redraw = Event::Window(window::Event::RedrawRequested(motion::now()));
        let (state, _) = ui.update(
            &[redraw],
            mouse::Cursor::Unavailable,
            &mut self.renderer,
            &mut iced::advanced::clipboard::Null,
            &mut Vec::new(),
        );
        let more = match state {
            State::Outdated => true,
            State::Updated { redraw_request, .. } => redraw_request != window::RedrawRequest::Wait,
        };
        let style = Style {
            text_color: Color::WHITE,
        };
        let cursor = mouse::Cursor::Unavailable;
        ui.draw(&mut self.renderer, &iced::Theme::Dark, &style, cursor);
        self.cache = Some(ui.into_cache());
        let size = Size::new(ROW.width as u32, ROW.height as u32);
        let frame = Headless::screenshot(&mut self.renderer, size, 1.0, Color::BLACK);
        let displays = (0..3).map(|n| {
            let i = (62 * ROW.width as usize + n * SIZE.width as usize + 80) * 4;
            [frame[i], frame[i + 1], frame[i + 2]]
        });
        (displays.collect(), more)
    }
}

/// Three looks nobody asked for before: `mark` keeps the sets of the tests apart.
fn three(mark: f32) -> Samples {
    let colours = [50.0, 130.0, 200.0].map(|red| super::tone([red, mark, 100.0]));
    Samples::new(colours.map(|panel| {
        let mut palette = Palette::light();
        palette.tokens.panel = panel;
        sample(palette, Icon::CHECK)
    }))
}

/// Paints the whole set ahead, as an application does while it rests.
fn painted(set: &Samples) {
    let mut waited = 0;
    while !set.prepare() {
        waited += 1;
        assert!(waited < 4000, "the pictures never came");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Not painted ahead, the samples of a set are flat until the last one is ready; then all of them
/// come out in step, and at the end nothing asks for a frame any more.
#[test]
fn the_samples_of_a_set_come_together() {
    let set = three(30.0);
    let flat: Vec<[u8; 3]> = (set.0.samples.iter())
        .map(|sample| {
            let [r, g, b, _] = sample.flat().into_rgba8();
            [r, g, b]
        })
        .collect();
    let display = Palette::light().tokens.workspace;
    let whole = |dots: &[[u8; 3]]| dots.iter().all(|dot| near(*dot, display));
    let mut row = Row::new();
    let (first, more) = row.frame(&set, 16);
    assert_eq!(first, flat, "the first frame has no picture");
    assert!(more, "the row waits");
    // One of them is painted, the others are not: still no picture.
    let one = set.0.samples[0].order();
    while SHELF.with(|shelf| {
        let mut shelf = shelf.borrow_mut();
        shelf.take();
        !shelf.done.iter().any(|picture| picture.order == one)
    }) {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(row.frame(&set, 16).0, flat, "one picture is not the set");
    painted(&set);
    let (start, more) = row.frame(&set, 16);
    assert_eq!(start, flat, "they start from the flat tone");
    assert!(more, "they are coming");
    let (middle, more) = row.frame(&set, 60);
    assert!(more);
    for (dot, flat) in middle.iter().zip(&flat) {
        assert!(dot != flat && !near(*dot, display), "{dot:?} is half way");
    }
    assert!(whole(&row.frame(&set, 100).0), "all are there");
    let (rest, more) = row.frame(&set, 16);
    assert!(whole(&rest) && !more, "and at rest");
    motion::freeze(None);
}

/// Painted ahead, the pictures are there in the first frame, whole.
#[test]
fn a_set_painted_ahead_opens_with_its_pictures() {
    let set = three(60.0);
    painted(&set);
    let (first, more) = Row::new().frame(&set, 16);
    let display = Palette::light().tokens.workspace;
    assert!(first.iter().all(|dot| near(*dot, display)), "{first:?}");
    assert!(!more, "nothing is coming");
    motion::freeze(None);
}

/// Without motion the pictures are there in the frame they are ready.
#[test]
fn without_motion_a_set_comes_at_once() {
    testing::set_motion(false);
    let set = three(90.0);
    let mut row = Row::new();
    let _ = row.frame(&set, 16);
    painted(&set);
    let (dots, more) = row.frame(&set, 16);
    testing::set_motion(true);
    motion::freeze(None);
    let display = Palette::light().tokens.workspace;
    assert!(dots.iter().all(|dot| near(*dot, display)), "{dots:?}");
    assert!(!more);
}

/// What a sample does not show does not have it painted again: the strength of the light, the
/// depth, the accent are not on the picture.
#[test]
fn only_the_scale_and_the_texture_change_a_picture() {
    let plain = sample(material(), Icon::CHECK).order();
    let odd = Order {
        choice: Options {
            accent: Some([200, 40, 40]),
            glow: 200,
            recede: 60,
            neon: true,
            hover_floor: 2.0,
            ..plain.choice
        },
        ..plain
    };
    let bytes = |order: Order| match paint(order).handle {
        Handle::Rgba { pixels, .. } => pixels,
        other => panic!("{other:?}"),
    };
    assert!(bytes(plain) == bytes(odd));
}

/// A scene of the application is under the plate and over the picture, and a ready picture is kept by its name.
#[test]
fn a_scene_of_the_application_is_on_the_sample() {
    const INK: Color = Color {
        g: 1.0,
        ..Color::BLACK
    };
    const DOT: Rectangle = at(60.0, 14.0, 10.0, 10.0);
    const OVER: Small = Small::new("over").over(|frame, out| {
        frame.fill_rectangle(DOT.position(), DOT.size(), motion::fade(INK, out));
    });
    const UNDER: Small = Small::new("under").ground(|_, _, _| INK);
    let plain = sample(material(), Icon::CHECK);
    let mut glass = material();
    glass.tokens.glass = 1.0;
    let glass = sample(glass, Icon::CHECK);
    let desk = |shot: &[u8]| dot(shot, 80, 3);
    let plate = |shot: &[u8]| dot(shot, 65, 19);
    let bare = frame(plain, 1.0);

    let over = frame(plain.scene(OVER), 1.0);
    assert!(near(plate(&over), INK) && desk(&over) == desk(&bare));

    let under = frame(plain.scene(UNDER), 1.0);
    assert!(near(desk(&under), INK), "{:?}", desk(&under));
    assert_eq!(plate(&under), plate(&bare), "a plate that is not of glass");
    let [r, g, b] = plate(&frame(glass.scene(UNDER), 1.0));
    assert!(
        g > 180 && r < 60 && b < 60,
        "through the glass: {r} {g} {b}"
    );

    assert!(plain.scene(OVER).order() == plain.scene(OVER).order());
    assert!(plain.scene(OVER).order() != plain.scene(UNDER).order());
    assert!(plain.scene(OVER).order() != plain.order());
}

/// The line of light round the plate, if the theme has one, goes round all of it, beside the list too.
#[test]
fn a_look_shows_its_lit_edge() {
    let shot = |rim: f32| {
        let mut palette = Palette::dark();
        palette.tokens.rim = motion::fade(Color::WHITE, rim);
        frame(sample(palette, Icon::CHECK), 1.0)
    };
    let (bare, lit) = (shot(0.0), shot(0.3));
    let wide = SIZE.width as usize;
    let differs = |at: &usize| bare[at * 4..at * 4 + 4] != lit[at * 4..at * 4 + 4];
    let changed: Vec<usize> = (0..bare.len() / 4).filter(differs).collect();
    let far = Radius::Panel.live() as usize + PLATE.x as usize;
    let list = LIST.y as usize;
    assert!(changed.iter().all(|at| at / wide < list || at % wide < far));
    let [above, beside] = [false, true].map(|low| {
        let there = |at: &&usize| (*at / wide > list) == low;
        changed.iter().filter(there).count()
    });
    assert!(above > 40 && beside > 20, "{above} {beside}");
}

/// Without an icon the colour of the sound is a strip at the edge of the list, as high as the clip.
#[test]
fn a_plain_sample_has_a_strip_in_place_of_the_tile() {
    let palette = Palette::dark();
    let frame = frame(plain(palette).series(2), 1.0);
    let colour = palette.tokens.series[2];
    for (x, y) in [(16, 40), (18, 59), (30, 53)] {
        assert!(near(dot(&frame, x, y), colour), "{x}, {y}");
    }
    for (x, y) in [(19, 50), (24, 45), (17, 61)] {
        assert!(!near(dot(&frame, x, y), colour), "{x}, {y}");
    }
}
