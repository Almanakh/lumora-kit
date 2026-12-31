//! Tests of an application built on the kit, without a window (feature `testing`): the frame of a
//! view ([`program`], [`pixels`]), the look to draw it in ([`Choice`], [`update`]), frozen clocks
//! ([`freeze`], [`advance`]), a mouse ([`touch`]), the parts found by their meaning ([`find`],
//! [`parts`]) and frames compared with reference pictures ([`golden`]). They draw on the kit's neutral
//! samples (dark and light) with the font iced ships when its `fira-sans` feature is on and the bold
//! weight of it that this module brings, so a frame is the same on every machine; the choice of look
//! mirrors what an application does: a sample, options, `scheme::set`. This module is stable inside
//! 0.1.x; the other hooks that the feature turns on are hidden from the docs and carry no promise.

#![allow(
    clippy::expect_used,
    reason = "helpers of tests: a missing renderer or a broken view stops the test with a message"
)]

use std::cell::Cell;

use iced::futures::executor::block_on;
use iced::{Element, Font, Rectangle, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::{Headless, Style};
use iced_test::runtime::user_interface::{Cache, UserInterface};

use crate::fonts::Fonts;
use crate::scheme::{self, Options, Palette, Prefers};
use crate::theme::{self, LightMode, accent::Rgb};

// The catalog of the kit's own frames: it needs the dev-dependencies, so it is for the kit's tests.
#[cfg(test)]
pub(crate) mod catalog;
mod film;
pub(crate) mod fonts;
pub mod golden;
pub mod touch;

pub use film::Film;

pub use crate::meaning::find;
pub use crate::motion::{advance, freeze, freeze_now};
pub use crate::scheme::{DEFAULT_GLOW, DEFAULT_RECEDE, Look, with};

/// The font of the tests: the one iced embeds with its `fira-sans` feature. Its bold weight is loaded
/// with the first [`Theme::palette`].
#[allow(
    clippy::disallowed_methods,
    reason = "the tests name the one font they draw with"
)]
pub const FONT: Font = Font::with_name("Fira Sans");

#[cfg(test)]
pub(crate) use catalog::demo;

/// The kit's samples.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    /// The dark sample.
    Dark,
    /// The light sample.
    Light,
}

impl Theme {
    /// Both samples.
    pub const EVERY: [Theme; 2] = [Theme::Dark, Theme::Light];

    /// The sample with the test font in every role. In the kit's own tests it also has the colours
    /// of the catalog as variables of the application; elsewhere it has none.
    pub fn palette(self) -> Palette {
        fonts::load();
        let base = match self {
            Theme::Dark => Palette::dark(),
            Theme::Light => Palette::light(),
        };
        Palette {
            fonts: Fonts::every(FONT),
            app: match self {
                #[cfg(test)]
                Theme::Dark => catalog::demo_colors(catalog::DEMO_DARK),
                #[cfg(test)]
                Theme::Light => catalog::demo_colors(catalog::DEMO_LIGHT),
                #[cfg(not(test))]
                _ => crate::scheme::AppColors::EMPTY,
            },
            ..base
        }
    }

    /// `dark` or `light`.
    pub fn name(self) -> &'static str {
        match self {
            Theme::Dark => "dark",
            Theme::Light => "light",
        }
    }
}

/// What a test chooses: a sample and the options, as an application's settings would.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choice {
    /// The sample.
    pub theme: Theme,
    /// The accent of the look; `None` is the sample's own.
    pub accent: Option<Rgb>,
    /// Glow, in percent.
    pub glow: u16,
    /// Whether the light follows the signal.
    pub light_follows_signal: bool,
    /// Interface scale.
    pub scale: f32,
    /// How far unfocused panels recede, in percent.
    pub recede: u8,
    /// Neon edges.
    pub neon: bool,
    /// The mode of the light.
    pub light: LightMode,
    /// `prefers-reduced-motion`: no motion.
    pub reduced_motion: bool,
    /// Hover tips open.
    pub tips: bool,
}

impl Default for Choice {
    fn default() -> Self {
        let options = Options::default();
        Self {
            theme: Theme::Dark,
            accent: options.accent,
            glow: options.glow,
            light_follows_signal: options.light_follows_signal,
            scale: options.scale,
            recede: options.recede,
            neon: options.neon,
            light: options.light,
            reduced_motion: options.prefers.reduced_motion,
            tips: options.tips,
        }
    }
}

impl Choice {
    fn options(&self) -> Options {
        let prefers = Prefers {
            reduced_motion: self.reduced_motion,
            ..Prefers::default()
        };
        Options {
            prefers,
            accent: self.accent,
            glow: self.glow,
            light_follows_signal: self.light_follows_signal,
            scale: self.scale,
            recede: self.recede,
            neon: self.neon,
            light: self.light,
            tips: self.tips,
            ..Options::default()
        }
    }
}

thread_local! {
    static CHOSEN: Cell<Choice> = Cell::new(Choice::default());
}

/// The look of `choice`.
pub fn build(choice: Choice) -> Look {
    Look::build(choice.theme.palette(), choice.options())
}

/// The choice of this thread.
pub fn chosen() -> Choice {
    CHOSEN.with(Cell::get)
}

/// Changes the choice and sets its look for this thread.
pub fn update(change: impl FnOnce(&mut Choice)) {
    let mut choice = chosen();
    change(&mut choice);
    CHOSEN.with(|chosen| chosen.set(choice));
    scheme::set(build(choice));
}

/// Turns motion on or off for this thread, through the choice, as the application's setting does.
pub fn set_motion(on: bool) {
    update(|choice| choice.reduced_motion = !on);
}

/// The colour of the smoked glass in a panel of the colour `panel`, in a look whose panels are of glass: what the things
/// on that panel lie on.
pub fn smoked_glass(panel: iced::Color) -> iced::Color {
    crate::light::world::smoke_of(panel)
}

/// Builds the look of the chosen choice again, even when it did not change.
pub fn rebuild() {
    scheme::reset(build(chosen()));
}

/// Every sample with its name, for tests that go through all of them.
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn themes() -> Vec<(&'static str, Choice)> {
    Theme::EVERY
        .iter()
        .map(|&theme| {
            (
                theme.name(),
                Choice {
                    theme,
                    ..Choice::default()
                },
            )
        })
        .collect()
}

/// One wgpu device at a time in this process: `cargo test` runs a crate's tests as threads of one
/// process, and several wgpu devices made at once crash the driver (0xc0000005 in the NVIDIA
/// driver's thread). Under nextest each test is its own process and the
/// `gpu` group of `.config/nextest.toml` keeps them one at a time.
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn gpu_turn(backend: &str) -> Option<std::sync::MutexGuard<'static, ()>> {
    static GPU: std::sync::Mutex<()> = std::sync::Mutex::new(());
    (backend == "wgpu").then(|| {
        GPU.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    })
}

/// The font and the size of a text that names none, where a program does not say its own.
fn plain_font() -> (Font, f32) {
    let size = crate::standard::text(crate::standard::scale::TEXT_SM);
    (FONT, size)
}

pub(crate) fn renderer(backend: &str) -> Option<iced::Renderer> {
    renderer_in(plain_font(), backend)
}

/// The same for a window whose texts are in `font` of `size` when they name none.
fn renderer_in((font, size): (Font, f32), backend: &str) -> Option<iced::Renderer> {
    block_on(<iced::Renderer as Headless>::new(
        font,
        size.into(),
        Some(backend),
    ))
}

/// The frame of `view` in RGBA pixels: layout at the logical `size`, the frame at `size × scale`.
pub fn pixels<Message>(view: Element<'_, Message>, size: Size, scale: f32) -> Vec<u8> {
    pixels_on(view, size, scale, "tiny-skia").expect("tiny-skia without a window")
}

/// The same on the renderer `backend` (`tiny-skia` or `wgpu`); `None` — there is none.
pub fn pixels_on<Message>(
    view: Element<'_, Message>,
    size: Size,
    scale: f32,
    backend: &str,
) -> Option<Vec<u8>> {
    let _turn = gpu_turn(backend);
    let mut renderer = renderer(backend)?;
    draw(&mut renderer, view, size, scale)
}

/// Several frames on one renderer: many wgpu devices made one after another crash the driver.
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn pixels_each<'a, Message: 'a>(
    views: impl IntoIterator<Item = Element<'a, Message>>,
    size: Size,
    scale: f32,
    backend: &str,
) -> Option<Vec<Vec<u8>>> {
    let _turn = gpu_turn(backend);
    let mut renderer = renderer(backend)?;
    views
        .into_iter()
        .map(|view| draw(&mut renderer, view, size, scale))
        .collect()
}

fn draw<Message>(
    renderer: &mut iced::Renderer,
    view: Element<'_, Message>,
    size: Size,
    scale: f32,
) -> Option<Vec<u8>> {
    let cursor = mouse::Cursor::Unavailable;
    // The time of the frame is that before the layout: a field counts the blink of its caret from the
    // moment it is built, and a slow layout would put the caret out.
    let redraw = iced::Event::Window(window::Event::RedrawRequested(crate::motion::now()));
    let mut ui = UserInterface::build(view, size, Cache::default(), renderer);
    let _ = ui.update(
        &[redraw],
        cursor,
        renderer,
        &mut clipboard::Null,
        &mut Vec::new(),
    );
    let style = Style {
        text_color: theme::text(),
    };
    ui.draw(renderer, &iced::Theme::Dark, &style, cursor);
    let physical = Size::new(
        (size.width * scale).round() as u32,
        (size.height * scale).round() as u32,
    );
    if physical.width == 0 || physical.height == 0 {
        return None;
    }
    Some(Headless::screenshot(
        renderer,
        physical,
        scale,
        theme::workspace(),
    ))
}

/// Frames of a drag: the left button down at `from`, a frame after each move to `to`, and one
/// after the release.
#[doc(hidden)] // The kit's tests; no semver promise.
pub fn drag_frames<Message>(
    view: Element<'_, Message>,
    size: Size,
    from: iced::Point,
    to: &[iced::Point],
) -> Vec<Vec<u8>> {
    let mut renderer = renderer("tiny-skia").expect("tiny-skia without a window");
    crate::motion::freeze_now();
    let mut ui = UserInterface::build(view, size, Cache::default(), &mut renderer);
    let style = Style {
        text_color: theme::text(),
    };
    let mut shoot = |ui: &mut UserInterface<'_, Message, iced::Theme, iced::Renderer>,
                     events: &[iced::Event],
                     at: iced::Point| {
        let cursor = mouse::Cursor::Available(at);
        let _ = ui.update(
            events,
            cursor,
            &mut renderer,
            &mut clipboard::Null,
            &mut Vec::new(),
        );
        ui.draw(&mut renderer, &iced::Theme::Dark, &style, cursor);
        Headless::screenshot(
            &mut renderer,
            Size::new(size.width.round() as u32, size.height.round() as u32),
            1.0,
            theme::workspace(),
        )
    };
    let moved = |at| iced::Event::Mouse(mouse::Event::CursorMoved { position: at });
    let _ = shoot(
        &mut ui,
        &[
            moved(from),
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        ],
        from,
    );
    let mut frames = Vec::new();
    let mut last = from;
    for &at in to {
        frames.push(shoot(&mut ui, &[moved(at)], at));
        last = at;
    }
    frames.push(shoot(
        &mut ui,
        &[iced::Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        ))],
        last,
    ));
    frames
}

/// Frames of `view` as the mouse arrives: first without a mouse, then with the cursor at `at`
/// after each of `times` (from the arrival) on a clock that stands still between them. The
/// frames are RGBA pixels at scale 1.
pub fn mouse_frames<Message>(
    view: Element<'_, Message>,
    size: Size,
    at: iced::Point,
    times: &[std::time::Duration],
) -> Vec<Vec<u8>> {
    let mut renderer = renderer("tiny-skia").expect("tiny-skia without a window");
    crate::motion::freeze_now();
    let mut ui = UserInterface::build(view, size, Cache::default(), &mut renderer);
    let style = Style {
        text_color: theme::text(),
    };
    let mut shoot = |ui: &mut UserInterface<'_, Message, iced::Theme, iced::Renderer>,
                     events: &[iced::Event],
                     cursor: mouse::Cursor| {
        let _ = ui.update(
            events,
            cursor,
            &mut renderer,
            &mut clipboard::Null,
            &mut Vec::new(),
        );
        ui.draw(&mut renderer, &iced::Theme::Dark, &style, cursor);
        Headless::screenshot(
            &mut renderer,
            Size::new(size.width.round() as u32, size.height.round() as u32),
            1.0,
            theme::workspace(),
        )
    };
    let redraw = || iced::Event::Window(window::Event::RedrawRequested(crate::motion::now()));
    let mut frames = vec![shoot(&mut ui, &[redraw()], mouse::Cursor::Unavailable)];
    let here = mouse::Cursor::Available(at);
    let arrival = iced::Event::Mouse(mouse::Event::CursorMoved { position: at });
    let mut passed = std::time::Duration::ZERO;
    let mut first = true;
    for &time in times {
        crate::motion::advance(time.saturating_sub(passed));
        passed = time;
        let events = if first {
            vec![arrival.clone(), redraw()]
        } else {
            vec![redraw()]
        };
        first = false;
        frames.push(shoot(&mut ui, &events, here));
    }
    crate::motion::freeze(None);
    frames
}

/// Every text of `view` at the logical `size` with the box the layout gave it.
pub fn texts<Message>(view: Element<'_, Message>, size: Size) -> Vec<(String, Rectangle)> {
    use iced_test::core::widget::Operation;

    struct Texts(Vec<(String, Rectangle)>);
    impl Operation for Texts {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn text(&mut self, _id: Option<&iced::widget::Id>, bounds: Rectangle, text: &str) {
            self.0.push((text.to_owned(), bounds));
        }
    }

    let mut renderer = renderer("tiny-skia").expect("tiny-skia without a window");
    let mut ui = UserInterface::build(view, size, Cache::default(), &mut renderer);
    let mut texts = Texts(Vec::new());
    ui.operate(&renderer, &mut texts);
    texts.0
}

/// Runs `run` and gives the captions that did not fit their room meanwhile and were cut with "…".
pub fn cut_words<R>(run: impl FnOnce() -> R) -> (R, Vec<String>) {
    crate::text::cuts(run)
}

/// Every part of `view` that tells its meaning, with where it is, in the order of the walk.
pub fn parts<Message>(view: Element<'_, Message>, size: Size) -> Vec<crate::meaning::find::Found> {
    use iced_test::core::widget::Operation;
    use iced_test::core::widget::operation::Outcome;

    let mut renderer = renderer("tiny-skia").expect("tiny-skia without a window");
    let mut ui = UserInterface::build(view, size, Cache::default(), &mut renderer);
    let mut collect = crate::meaning::Collect::default();
    ui.operate(
        &renderer,
        &mut iced_test::core::widget::operation::black_box(&mut collect),
    );
    let collected = match collect.finish() {
        Outcome::Some(collected) => collected,
        _ => (Vec::new(), Size::ZERO),
    };
    collected
        .0
        .into_iter()
        .map(|part| crate::meaning::find::Found {
            meaning: part.meaning,
            bounds: part.bounds,
            visible_bounds: part.visible,
        })
        .collect()
}

/// Is the colour orange: hue 15–45°, clear saturation, neither near black nor near white.
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn is_orange([r, g, b]: [u8; 3]) -> bool {
    let [r, g, b] = [r, g, b].map(|c| f32::from(c) / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let light = (max + min) / 2.0;
    if delta == 0.0 || !(0.2..=0.85).contains(&light) {
        return false;
    }
    let saturation = delta / (1.0 - (2.0 * light - 1.0).abs());
    if saturation < 0.35 || max != r {
        return false;
    }
    let hue = 60.0 * ((g - b) / delta);
    (15.0..=45.0).contains(&hue)
}

/// A frame in pixels with its size.
pub struct Frame {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Pixels, four bytes each: red, green, blue, alpha.
    pub rgba: Vec<u8>,
}

/// `view` on a ground of the colour `ground`, moved by `at` from the top left corner.
pub fn program(
    view: Element<'static, ()>,
    size: Size,
    ground: iced::Color,
    at: (f32, f32),
) -> Frame {
    use iced::Length;
    use iced::widget::{Space, column, container, row};

    let placed = container(column![
        Space::new().height(at.1),
        row![Space::new().width(at.0), view]
    ])
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_: &iced::Theme| container::Style {
        background: Some(ground.into()),
        ..container::Style::default()
    });
    Frame {
        width: size.width as u32,
        height: size.height as u32,
        rgba: pixels(placed.into(), size, 1.0),
    }
}

/// Settings of a simulated window: the test font at the body size.
pub fn settings() -> iced::Settings {
    iced::Settings {
        default_font: FONT,
        default_text_size: crate::standard::text(crate::standard::scale::TEXT_SM).into(),
        ..iced::Settings::default()
    }
}

/// A PNG file as a frame of RGBA pixels.
#[cfg(test)]
pub fn read_png(path: &std::path::Path) -> Result<Frame, String> {
    let fail = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
    let file = std::fs::File::open(path).map_err(|e| fail(&e))?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| fail(&e))?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| fail(&"PNG size"))?;
    let mut buffer = vec![0; size];
    let info = reader.next_frame(&mut buffer).map_err(|e| fail(&e))?;
    buffer.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => buffer,
        png::ColorType::Rgb => buffer
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[r, g, b]| [r, g, b, 0xff])
            .collect(),
        other => return Err(fail(&format!("colour type {other:?}"))),
    };
    Ok(Frame {
        width: info.width,
        height: info.height,
        rgba,
    })
}

/// Writes `frame` as a PNG file, making its folder.
#[cfg(test)]
pub fn write_png(path: &std::path::Path, frame: &Frame) -> Result<(), String> {
    let fail = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| fail(&e))?;
    }
    let file = std::fs::File::create(path).map_err(|e| fail(&e))?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), frame.width, frame.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);
    let mut writer = encoder.write_header().map_err(|e| fail(&e))?;
    writer.write_image_data(&frame.rgba).map_err(|e| fail(&e))
}

/// A window opens anew in the same thread: a press in the one before it is no hand here.
pub fn no_hand() {
    crate::unfold::no_hand();
}

/// A hand has just pressed something: what opens now answers it, and moves.
pub fn hand() {
    crate::unfold::touched();
}
