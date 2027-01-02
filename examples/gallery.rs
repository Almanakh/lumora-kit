//! Every part of the kit in all its states, on the two sample themes, like a Storybook page.
//!
//! ```text
//! cargo run --example gallery
//! cargo run --example gallery -- --shot gallery.png              # one frame to a file, no window
//! cargo run --example gallery -- --shot knob.png knob light     # another page, on Light
//! cargo run --example gallery -- --shot i.png variants dark 300 100  # the inspector at a point
//! cargo run --example gallery -- --shot p.png audio_panel       # that example, Dark and Light
//! cargo run --example gallery -- --shot f.png forms             # the same of the form
//! cargo run --example gallery -- --shot f.png effects           # and of the page of effects
//! cargo run --example gallery -- --shot e.png event             # and of the settings of an event
//! cargo run --example gallery -- --shot c.png contrast          # the form, and with more contrast asked for
//! cargo run --example gallery -- --shot f.png files             # and of the window with files
//! cargo run --example gallery -- --shot w.png page              # the page at three widths
//! cargo run --example gallery -- --shot t.png themes            # a window in every ready theme
//! cargo run --example gallery -- --shot r.png reading           # the page to be read, at two widths
//! ```
//!
//! The list on the left and the sheets come from the same catalog the kit's own tests draw their
//! reference frames from (`src/testing/catalog.rs`), so the gallery cannot lag behind the parts.
//! The first page, "Variants", shows `variant` and `size` of the buttons, the way a component
//! library does.

use iced::widget::{Space, column, container, row, scrollable, text};
use iced::{Element, Length, Size, Task};
use lumora_kit::form::{Size as PartSize, Variant};
use lumora_kit::icon::Icon;
use lumora_kit::parts::key::key;
use lumora_kit::parts::menu::{Entry, context_entries, dropdown};
use lumora_kit::parts::segment::{Choice, segment};
use lumora_kit::parts::word::word;
use lumora_kit::scheme::{self, Look, Options, Palette};
use lumora_kit::standard::scale;
use lumora_kit::state::{Status, Tone};
use lumora_kit::theme;
// The catalog addresses the kit as `crate::…`; this brings every module of it here.
use lumora_kit::*;

#[allow(dead_code, reason = "the catalog also serves the kit's tests")]
#[path = "../src/testing/catalog.rs"]
mod catalog;

#[allow(dead_code, reason = "its window is an example of its own")]
#[path = "audio_panel.rs"]
mod audio_panel;

#[allow(dead_code, reason = "it is an example of its own; here it is drawn")]
#[path = "event.rs"]
mod event;

#[allow(dead_code, reason = "it is an example of its own; here it is drawn")]
#[path = "forms.rs"]
mod forms;

#[allow(dead_code, reason = "it is an example of its own; here it is drawn")]
#[path = "effects.rs"]
mod effects;

#[allow(dead_code, reason = "it is an example of its own; here it is drawn")]
#[path = "files.rs"]
mod files;

#[cfg(feature = "flex")]
#[allow(dead_code, reason = "it is an example of its own; here it is drawn")]
#[path = "page.rs"]
mod page;

#[allow(dead_code, reason = "it is an example of its own; here it is drawn")]
#[path = "themes.rs"]
mod home;

#[allow(dead_code, reason = "it is an example of its own; here it is drawn")]
#[path = "reading.rs"]
mod reading;

/// The page of variants and sizes; the other pages are the parts of the catalog.
const VARIANTS: usize = 0;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Theme {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy)]
enum Message {
    Theme(Theme),
    Glow(u16),
    Page(usize),
    /// What the specimens of the catalog send; they are here to be looked at.
    Noop,
}

struct Gallery {
    theme: Theme,
    glow: u16,
    page: usize,
}

/// The look is data: a palette and the person's options, set once and again on every change.
fn apply(theme: Theme, glow: u16) {
    apply_with(theme, glow, scheme::Contrast::NoPreference);
}

fn apply_with(theme: Theme, glow: u16, contrast: scheme::Contrast) {
    let palette = match theme {
        Theme::Dark => Palette::dark(),
        Theme::Light => Palette::light(),
    };
    // The kit's tables are `#[non_exhaustive]`: an application sets the fields of a default.
    let mut options = Options::default();
    options.glow = glow;
    options.prefers.contrast = contrast;
    scheme::set(Look::build(palette, options));
}

impl Gallery {
    fn new() -> Self {
        let gallery = Self {
            theme: Theme::Dark,
            glow: scheme::DEFAULT_GLOW,
            page: VARIANTS,
        };
        apply(gallery.theme, gallery.glow);
        gallery
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Theme(theme) => self.theme = theme,
            Message::Glow(glow) => self.glow = glow,
            Message::Page(page) => self.page = page,
            Message::Noop => return Task::none(),
        }
        apply(self.theme, self.glow);
        Task::none()
    }

    /// The page with the kit's inspector over it in a debug build: Ctrl+Shift+I, then point.
    fn window(&self) -> Element<'_, Message> {
        let view = lumora_kit::focus::keyboard(self.view());
        #[cfg(debug_assertions)]
        let view = lumora_kit::inspect::inspector(view);
        view
    }

    fn view(&self) -> Element<'_, Message> {
        let themes = segment(
            [Theme::Dark, Theme::Light].map(|theme| {
                Choice::new(
                    format!("{theme:?}"),
                    self.theme == theme,
                    Some(Message::Theme(theme)),
                )
            }),
            scale::TEXT_SM,
        );
        let glow = segment(
            scheme::GLOW_STEPS.map(|glow| {
                Choice::new(
                    format!("Glow {glow}"),
                    self.glow == glow,
                    Some(Message::Glow(glow)),
                )
            }),
            scale::TEXT_SM,
        );
        let top = row![
            text("lumora-kit gallery").size(scale::TEXT_BASE),
            Space::new().width(Length::Fill),
            glow,
            themes,
        ]
        .spacing(scale::SPACE_3)
        .padding(scale::SPACE_3)
        .align_y(iced::Alignment::Center);

        let names =
            std::iter::once("variants").chain(catalog::CATALOG.iter().map(|part| part.name));
        let list = column(names.enumerate().map(|(page, name)| {
            word(name.replace('_', " "))
                .variant(Variant::Ghost)
                .checked(self.page == page)
                .on_press(Message::Page(page))
                .into()
        }))
        .spacing(scale::SPACE_1)
        .padding(scale::SPACE_2);

        let page: Element<'_, Message> = match self.page.checked_sub(1) {
            None => variants(),
            Some(at) => sheet(&catalog::CATALOG[at]),
        };

        column![
            top,
            row![
                parts::scrollbar::vertical(scrollable(list).height(Length::Fill)),
                parts::scrollbar::both(
                    scrollable(page)
                        .direction(scrollable::Direction::Both {
                            vertical: scrollable::Scrollbar::new(),
                            horizontal: scrollable::Scrollbar::new(),
                        })
                        .width(Length::Fill)
                        .height(Length::Fill),
                ),
            ]
        ]
        .into()
    }
}

/// A part of the catalog: its sheet on the ground it lies on in a window.
fn sheet(part: &catalog::Part) -> Element<'static, Message> {
    let ground = catalog::ground(part);
    container(catalog::sheet(part).map(|()| Message::Noop))
        .style(move |_: &iced::Theme| container::Style {
            background: Some(ground.into()),
            ..container::Style::default()
        })
        .into()
}

/// `variant` × `size` of the word button, its states, and the sizes of the icon key.
fn variants() -> Element<'static, Message> {
    let label = |words: String| {
        container(text(words).size(scale::TEXT_SM).color(theme::text_dim())).width(90)
    };
    let cell = |view: Element<'static, Message>| container(view).width(100).center_y(32);
    let button = |variant: Variant, size: PartSize| {
        word("Button")
            .variant(variant)
            .size(size)
            .on_press(Message::Noop)
    };

    let mut grid = column![text("Buttons: variant × size").size(scale::TEXT_BASE)]
        .spacing(scale::SPACE_2)
        .padding(scale::SPACE_3);
    let mut header = row![label(String::new())].spacing(scale::SPACE_2);
    for size in [PartSize::Sm, PartSize::Md, PartSize::Lg] {
        header = header.push(cell(label(format!("{size:?}")).into()));
    }
    for state in ["hover", "pressed", "focus", "disabled"] {
        header = header.push(cell(label(state.to_owned()).into()));
    }
    grid = grid.push(header);
    for variant in [
        Variant::Primary,
        Variant::Secondary,
        Variant::Ghost,
        Variant::Danger,
    ] {
        let mut line = row![label(format!("{variant:?}"))]
            .spacing(scale::SPACE_2)
            .align_y(iced::Alignment::Center);
        for size in [PartSize::Sm, PartSize::Md, PartSize::Lg] {
            line = line.push(cell(button(variant, size).into()));
        }
        line = line
            .push(cell(
                button(variant, PartSize::Md).status(Status::Hover).into(),
            ))
            .push(cell(
                button(variant, PartSize::Md).status(Status::Pressed).into(),
            ))
            .push(cell(button(variant, PartSize::Md).focused().into()))
            // No action — disabled, as a button without a handler.
            .push(cell(word("Button").variant(variant).into()));
        grid = grid.push(line);
    }

    grid = grid.push(text("Icon keys: size × tone, off and on").size(scale::TEXT_BASE));
    for (tone, checked) in [
        (Tone::Neutral, false),
        (Tone::Neutral, true),
        (Tone::Live, true),
        (Tone::Accent, true),
        (Tone::Danger, false),
    ] {
        let mut line = row![label(format!(
            "{tone:?}{}",
            if checked { " on" } else { "" }
        ))]
        .spacing(scale::SPACE_2)
        .align_y(iced::Alignment::Center);
        for size in [PartSize::Sm, PartSize::Md] {
            line = line.push(cell(
                key(Icon::CHECK)
                    .size(size)
                    .tone(tone)
                    .checked(checked)
                    .name("Confirm")
                    .on_press(Message::Noop)
                    .into(),
            ));
        }
        grid = grid.push(line);
    }
    // A menu that works: a press opens it, the keys go through it, the right button on the text
    // opens the context one. The closed look is the same as the sheet "menu".
    grid = grid.push(
        text("Menus: press the button, or the right button on the words").size(scale::TEXT_BASE),
    );
    let entries = || {
        vec![
            Entry::item("Open", "Ctrl+O", Message::Noop).icon(Icon::CHEVRON_RIGHT),
            Entry::check("Snap", "", true, Message::Noop),
            Entry::Rule,
            Entry::item("Paste", "Ctrl+V", Message::Noop).disabled(true),
            Entry::sub(
                "More",
                vec![
                    Entry::item("First", "", Message::Noop),
                    Entry::item("Second", "", Message::Noop),
                ],
            ),
        ]
    };
    grid = grid.push(
        row![
            dropdown(
                container(
                    row![
                        text("Menu").size(scale::TEXT_SM),
                        parts::chevron::drop(theme::text_dim()),
                    ]
                    .spacing(scale::SPACE_2)
                    .align_y(iced::Alignment::Center),
                )
                .padding([scale::SPACE_1, scale::SPACE_3]),
                entries(),
            ),
            context_entries(text("A context menu opens on these words"), entries()),
        ]
        .spacing(scale::SPACE_4)
        .align_y(iced::Alignment::Center),
    );
    // A dropdown list that works: it opens, and a row is the choice.
    grid = grid.push(text("Select").size(scale::TEXT_BASE));
    grid = grid.push(
        row![
            parts::select::select(["PDF", "Plain text", "Web page"], Some("PDF"))
                .name("Format")
                .on_select(|_| Message::Noop),
            parts::select::select(["Small", "Medium", "Large"], None)
                .name("Size")
                .placeholder("Choose a size")
                .width(200)
                .on_select(|_| Message::Noop),
            parts::select::select(["PDF"], Some("PDF")).name("Without an action"),
        ]
        .spacing(scale::SPACE_4)
        .align_y(iced::Alignment::Center),
    );
    // Rows of a form with a divider between them, and badges that say how it went.
    grid = grid.push(text("Form rows, divider and badges").size(scale::TEXT_BASE));
    grid = grid.push(
        column![
            parts::form_row::form_row(
                "Format",
                parts::select::select(["PDF", "Plain text"], Some("PDF"))
                    .width(200)
                    .on_select(|_| Message::Noop),
            )
            .note("New reports are saved in it."),
            parts::divider::divider(),
            parts::form_row::form_row(
                "Status",
                row![
                    parts::badge::badge("Saved").tone(Tone::Live).dot(),
                    parts::badge::badge("Low on space").tone(Tone::Warning),
                    parts::badge::count(12).tone(Tone::Accent),
                ]
                .spacing(scale::SPACE_2)
                .align_y(iced::Alignment::Center),
            ),
            parts::badge::badge("The printer is offline")
                .tone(Tone::Danger)
                .dot()
                .wide(),
        ]
        .width(420),
    );
    // Rows of a list, live: put the mouse on them.
    grid = grid.push(text("List rows").size(scale::TEXT_BASE));
    grid = grid.push(
        column![
            parts::list_row::list_row("Invoices")
                .note("12")
                .on_press(Message::Noop),
            parts::list_row::list_row("Notes, the chosen row")
                .note("3")
                .checked(true)
                .on_press(Message::Noop),
            parts::list_row::list_row("A row without an action"),
        ]
        .width(280)
        .spacing(scale::SPACE_PX),
    );
    grid = grid.push(text("Meaning colours: one meaning, each panel").size(scale::TEXT_BASE));
    grid = grid.push(meanings());
    grid.into()
}

/// `theme::hue`: the kit's meanings (`warning`, then the six series colours) derived for several
/// panels and accents. The colours follow the panel: as written on a dark one, a step darker on a
/// light one, and moved apart where a neighbour is too close (an orange accent pushes `warning`
/// toward a lighter orange).
#[allow(
    clippy::disallowed_methods,
    reason = "sample panels and accents to derive from, not colours of the look"
)]
fn meanings() -> Element<'static, Message> {
    use iced::Color;
    use lumora_kit::theme::hue::{Around, Hues};
    use lumora_kit::theme::palette::{DARK, LIGHT};
    let mut warm = Around::of(&DARK, 0.65);
    warm.panel = Color::from_rgb8(0x20, 0x1b, 0x18);
    warm.accent = Color::from_rgb8(0xf2, 0xbb, 0x45);
    let mut orange = Around::of(&DARK, 1.0);
    orange.accent = Color::from_rgb8(0xff, 0x8c, 0x00);
    let panels = [
        ("Dark", Around::of(&DARK, 1.0)),
        ("Light", Around::of(&LIGHT, 1.0)),
        ("Warm, quiet", warm),
        ("Orange accent", orange),
    ];
    let swatch = |color: Color, size: f32| {
        container(Space::new())
            .width(size)
            .height(size)
            .style(move |_: &iced::Theme| container::Style {
                background: Some(color.into()),
                border: iced::Border::default().rounded(3),
                ..container::Style::default()
            })
    };
    row(panels.map(|(name, around)| {
        let derived = Hues::STANDARD.derive(&around);
        let words = lumora_kit::ink::contrast_color(around.panel);
        let series = row(derived.series.map(|c| swatch(c, 16.0).into())).spacing(scale::SPACE_1);
        let panel = around.panel;
        container(
            column![
                text(name).size(scale::TEXT_SM).color(words),
                row![swatch(derived.warning, 16.0), swatch(around.accent, 16.0)]
                    .spacing(scale::SPACE_1),
                series,
            ]
            .spacing(scale::SPACE_2),
        )
        .padding(scale::SPACE_3)
        .style(move |_: &iced::Theme| container::Style {
            background: Some(panel.into()),
            ..container::Style::default()
        })
        .into()
    }))
    .spacing(scale::SPACE_2)
    .into()
}

/// The example `audio_panel` as it plays, on Dark and on Light side by side, for the picture in the
/// README.
fn shot_audio_panel(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut panel = audio_panel::Panel::new();
    panel.update(audio_panel::Message::Play);
    for _ in 0..8 {
        panel.update(audio_panel::Message::Frame);
    }
    let mut frames = Vec::new();
    for theme in [Theme::Dark, Theme::Light] {
        apply(theme, scheme::DEFAULT_GLOW);
        frames.push(draw(panel.view(), Size::new(420.0, 300.0), None)?);
    }
    write(path, &frames)
}

/// The example `forms` on Dark and on Light side by side.
fn shot_forms(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let form = forms::Form::new();
    let mut frames = Vec::new();
    for theme in [Theme::Dark, Theme::Light] {
        apply(theme, scheme::DEFAULT_GLOW);
        frames.push(draw(form.view(), Size::new(656.0, 504.0), None)?);
    }
    write(path, &frames)
}

/// The example `forms` as it is, with the keyboard on its third part, and where the person asks for more
/// contrast.
fn shot_contrast(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let form = forms::Form::new();
    let mut frames = Vec::new();
    for theme in [Theme::Dark, Theme::Light] {
        for contrast in [scheme::Contrast::NoPreference, scheme::Contrast::More] {
            apply_with(theme, scheme::DEFAULT_GLOW, contrast);
            frames.push(draw_after(form.view(), Size::new(656.0, 504.0), None, 3)?);
        }
    }
    write(path, &frames)
}

/// The example `effects` as it begins.
fn shot_effects(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    apply(Theme::Dark, scheme::DEFAULT_GLOW);
    let page = effects::Page::new();
    write(path, &[draw(page.view(), Size::new(656.0, 680.0), None)?])
}

/// The example `event` on Dark and on Light side by side.
fn shot_event(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let event = event::Event::new();
    let mut frames = Vec::new();
    for theme in [Theme::Dark, Theme::Light] {
        apply(theme, scheme::DEFAULT_GLOW);
        frames.push(draw(event.view(), Size::new(464.0, 400.0), None)?);
    }
    write(path, &frames)
}

/// The example `files` on Dark and on Light side by side.
fn shot_files(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let files = files::Files::new();
    let mut frames = Vec::new();
    for theme in [Theme::Dark, Theme::Light] {
        apply(theme, scheme::DEFAULT_GLOW);
        let size = Size::new(720.0, 560.0);
        if frames.is_empty() {
            // The clock of the bar without an end starts with its first frame: a still one would show it empty.
            draw(files.view(), size, None)?;
            std::thread::sleep(std::time::Duration::from_millis(600));
        }
        frames.push(draw(files.view(), size, None)?);
    }
    write(path, &frames)
}

/// The example `reading` at two widths: in a light theme, and in a dark one with the keyboard on its note.
fn shot_reading(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    use lumora_kit::themes::Theme as Ready;
    let page = reading::Page::default();
    let mut frames = Vec::new();
    for (theme, share, tabs) in [(Ready::Paper, 1.0, 0), (Ready::Harbor, 0.8, 1)] {
        scheme::set(Look::build(theme.palette(), Options::default()));
        let size = Size::new(reading::WINDOW.width * share, 640.0);
        frames.push(draw_after(page.view(), size, None, tabs)?);
    }
    write(path, &frames)
}

/// The example `themes` in every ready theme, three in a line, or in the one called `only`.
fn shot_themes(path: &str, only: Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    use lumora_kit::themes::Theme as Ready;
    lumora_kit::cast::inline(true);
    let asked = |theme: &Ready| {
        let name = theme.name();
        only.as_ref()
            .is_none_or(|only| only.eq_ignore_ascii_case(name))
    };
    let mut lines = Vec::new();
    for line in Ready::ALL
        .into_iter()
        .filter(asked)
        .collect::<Vec<_>>()
        .chunks(3)
    {
        let mut frames = Vec::new();
        for theme in line {
            let home = home::Home::new(*theme);
            frames.push(draw(home.view(), home::WINDOW, None)?);
        }
        lines.push(beside(&frames)?);
    }
    save(path, &under(&lines)?)
}

/// The example `page` in windows of three widths.
#[cfg(feature = "flex")]
fn shot_page(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let page = page::Page::new();
    apply(Theme::Dark, scheme::DEFAULT_GLOW);
    let mut frames = Vec::new();
    for width in [380.0, 720.0, 1100.0] {
        frames.push(draw(page.view(), Size::new(width, 640.0), None)?);
    }
    write(path, &frames)
}

/// One page of the gallery, for the picture in the README.
fn shot(
    path: &str,
    page: Option<String>,
    light: bool,
    point: Option<iced::Point>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut gallery = Gallery::new();
    if let Some(page) = page {
        let at = catalog::CATALOG
            .iter()
            .position(|part| part.name == page)
            .ok_or("no part of that name")?;
        let _ = gallery.update(Message::Page(at + 1));
    }
    if light {
        let _ = gallery.update(Message::Theme(Theme::Light));
    }
    // A point to inspect: the mouse rests there with the inspector on.
    #[cfg(debug_assertions)]
    lumora_kit::inspect::set(point.is_some());
    let frame = draw(gallery.window(), Size::new(1100.0, 440.0), point)?;
    write(path, &[frame])
}

/// A drawn frame: its size in pixels and the pixels, four bytes each (RGBA).
struct Frame {
    size: Size<u32>,
    rgba: Vec<u8>,
}

/// One frame of `view` in a window of `size` without a window, the mouse at `point`.
fn draw<M>(
    view: Element<'_, M>,
    size: Size,
    point: Option<iced::Point>,
) -> Result<Frame, Box<dyn std::error::Error>> {
    draw_after(view, size, point, 0)
}

/// The same after `tabs` presses of Tab.
fn draw_after<M>(
    view: Element<'_, M>,
    size: Size,
    point: Option<iced::Point>,
    tabs: usize,
) -> Result<Frame, Box<dyn std::error::Error>> {
    use iced::keyboard::{self, Key, key};
    use iced_test::core::clipboard;
    use iced_test::core::renderer::{Headless, Style};
    use iced_test::runtime::user_interface::{Cache, UserInterface};

    let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        iced::Font::DEFAULT,
        lumora_kit::standard::scale::TEXT_SM.into(),
        Some("tiny-skia"),
    ))
    .ok_or("no tiny-skia renderer")?;
    let mut ui = UserInterface::build(view, size, Cache::default(), &mut renderer);
    let cursor = point.map_or(
        iced::mouse::Cursor::Unavailable,
        iced::mouse::Cursor::Available,
    );
    let redraw = iced::Event::Window(iced::window::Event::RedrawRequested(motion::now()));
    let named = Key::Named(key::Named::Tab);
    let tab = iced::Event::Keyboard(keyboard::Event::KeyPressed {
        key: named.clone(),
        modified_key: named,
        physical_key: key::Physical::Code(key::Code::Tab),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
        text: None,
        repeat: false,
    });
    let mut events = vec![tab; tabs];
    events.push(redraw);
    let _ = ui.update(
        &events,
        cursor,
        &mut renderer,
        &mut clipboard::Null,
        &mut Vec::new(),
    );
    let style = Style {
        text_color: theme::text(),
    };
    ui.draw(&mut renderer, &iced::Theme::Dark, &style, cursor);
    // Twice the pixels, so the picture stays sharp on a high-density screen.
    let scale = 2.0;
    let size = Size::new((size.width * scale) as u32, (size.height * scale) as u32);
    let rgba = renderer.screenshot(size, scale, theme::workspace());
    Ok(Frame { size, rgba })
}

/// Frames of one height side by side.
fn beside(frames: &[Frame]) -> Result<Frame, Box<dyn std::error::Error>> {
    let height = frames.first().ok_or("nothing to write")?.size.height;
    let width = frames.iter().map(|frame| frame.size.width).sum();
    let mut rgba = Vec::new();
    for y in 0..height as usize {
        for frame in frames {
            let line = frame.size.width as usize * 4;
            rgba.extend_from_slice(&frame.rgba[y * line..(y + 1) * line]);
        }
    }
    let size = Size::new(width, height);
    Ok(Frame { size, rgba })
}

/// Frames one under another; a narrower one leaves the rest of its line clear.
fn under(frames: &[Frame]) -> Result<Frame, Box<dyn std::error::Error>> {
    let width = frames.iter().map(|frame| frame.size.width).max();
    let width = width.ok_or("nothing to write")?;
    let mut rgba = Vec::new();
    for frame in frames {
        for line in frame.rgba.chunks(frame.size.width as usize * 4) {
            rgba.extend_from_slice(line);
            rgba.resize(rgba.len() + (width - frame.size.width) as usize * 4, 0);
        }
    }
    let height = frames.iter().map(|frame| frame.size.height).sum();
    let size = Size::new(width, height);
    Ok(Frame { size, rgba })
}

/// Writes frames of one height side by side as one PNG.
fn write(path: &str, frames: &[Frame]) -> Result<(), Box<dyn std::error::Error>> {
    save(path, &beside(frames)?)
}

fn save(path: &str, frame: &Frame) -> Result<(), Box<dyn std::error::Error>> {
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut encoder = png::Encoder::new(file, frame.size.width, frame.size.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&frame.rgba)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--shot") {
        let path = args.next().ok_or("--shot needs a file name")?;
        let page = args.next().filter(|page| page != "variants");
        if page.as_deref() == Some("audio_panel") {
            return shot_audio_panel(&path);
        }
        if page.as_deref() == Some("forms") {
            return shot_forms(&path);
        }
        if page.as_deref() == Some("contrast") {
            return shot_contrast(&path);
        }
        if page.as_deref() == Some("effects") {
            return shot_effects(&path);
        }
        if page.as_deref() == Some("event") {
            return shot_event(&path);
        }
        if page.as_deref() == Some("files") {
            return shot_files(&path);
        }
        if page.as_deref() == Some("reading") {
            return shot_reading(&path);
        }
        if page.as_deref() == Some("themes") {
            return shot_themes(&path, args.next());
        }
        #[cfg(feature = "flex")]
        if page.as_deref() == Some("page") {
            return shot_page(&path);
        }
        let light = args.next().as_deref() == Some("light");
        let mut number = || args.next().and_then(|n| n.parse().ok());
        let point = number().zip(number()).map(|(x, y)| iced::Point::new(x, y));
        return shot(&path, page, light, point);
    }
    iced::application(Gallery::new, Gallery::update, Gallery::window)
        .title("lumora-kit gallery")
        .theme(|gallery: &Gallery| match gallery.theme {
            Theme::Dark => iced::Theme::Dark,
            Theme::Light => iced::Theme::Light,
        })
        .style(theme::window)
        .window_size((1100.0, 720.0))
        .antialiasing(true)
        .run()?;
    Ok(())
}
