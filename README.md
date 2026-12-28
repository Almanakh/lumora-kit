# lumora-kit

**A widget kit for desktop applications in Rust, on [iced](https://github.com/iced-rs/iced) 0.14:
buttons, fields, menus, dialogs, knobs, sliders and meters that already have their states, light and
motion, in a look you can replace with your own.**

![The same panel on the dark and on the light sample: two knobs, a slider, a lit key and a level meter](https://raw.githubusercontent.com/Almanakh/lumora-kit/main/images/audio_panel.png)

iced gives you layout, events and plain widgets. This crate gives you the parts of a finished window:

- **Over forty parts**, each with hover, pressed, focus, disabled and checked states.
- **The look is data.** A palette and a few options build a `Look`; every part reads it while it draws,
  so a new theme is a new palette and not new code. A dark and a light one come with the crate.
- **One table of sizes**, named as in Tailwind: `SPACE_3` is `p-3`, `ROUNDED_MD` is `rounded-md`.
- **Light and motion.** Soft shadows, glow and lamps from
  [`lumora-fx`](https://crates.io/crates/lumora-fx); short transitions that stop when the person asks
  for reduced motion.
- **No words inside.** Every label comes from your application, in your language.
- **Tests without a window.** Find a part by its role and name, press it, compare the frame.

## Install

```toml
[dependencies]
iced = "0.14"
lumora-kit = "0.1"
```

Rust 1.88 or newer. The kit follows iced: 0.1 is for iced 0.14.

## A first window

A field and a button, in the dark look:

```rust,no_run
use iced::widget::{column, container};
use iced::{Element, Length};
use lumora_kit::form::Variant;
use lumora_kit::parts::{field::field, word::word};
use lumora_kit::scheme::{self, Look, Options, Palette};
use lumora_kit::standard::scale;
use lumora_kit::theme;

#[derive(Debug, Clone)]
enum Message {
    Name(String),
    Save,
}

#[derive(Default)]
struct App {
    name: String,
}

impl App {
    fn new() -> Self {
        // The look of the window: once at start, and again whenever the theme changes.
        scheme::set(Look::build(Palette::dark(), Options::default()));
        Self::default()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Name(name) => self.name = name,
            Message::Save => {}
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let form = column![
            field("Project name", &self.name)
                .on_input(Message::Name)
                .width(240),
            word("Save")
                .variant(Variant::Primary)
                .on_press(Message::Save),
        ]
        .spacing(scale::SPACE_2);
        container(form).center(Length::Fill).into()
    }
}

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .style(theme::window)
        .antialiasing(true)
        .run()
}
```

Every part is a function that returns a builder: name what you want to change, then hand it to iced as
any other widget. A control without an action (`.on_press`, `.on_change`) is drawn disabled.

## What is inside

![A page of the gallery example: the variants, sizes and states of a button](https://raw.githubusercontent.com/Almanakh/lumora-kit/main/images/gallery.png)

| For | Parts (in `lumora_kit::parts`) |
|---|---|
| Buttons | `word` (a button with a word), `key` (with an icon), `link`, `tray` and `tool_group` (groups of keys) |
| Choices | `check`, `controls::switch`, `segment`, `chips`, `tab`, `select`, `choice_card`, `swatch_pick` |
| Text | `field`, `name_field` (renaming in place), `palette` (a command palette) |
| Values | `slider`, `knob`, `knobs` (a row or a grid of them), `fader`, `plot` (a curve with points to drag) |
| Showing a value | `meter`, `readout`, `lamp`, `badge`, `spinner`, `controls::progress_bar` |
| Menus and windows | `menu` (dropdown and context), `dialog`, `surface`, `float`, `status` |
| Lists and forms | `list_row`, `table`, `form_row`, `section`, `fold`, `more`, `divider` |
| Panels | `card`, `island`, `top_bar`, `sash` (a splitter), `side_key`, `scrollbar`, `device`, `sound_head` |

Beside the parts:

| Module | What it is |
|---|---|
| `scheme`, `theme` | The look: palettes, options, and the colours for what you draw yourself |
| `standard` | The table of sizes; `standard::scale` has the names of Tailwind |
| `state`, `form` | `Status` and `Tone`; `Variant` and `Size` |
| `lazy_list`, `reorder`, `query` | A list that builds only what is on the screen, rows moved by drag, layout by the room there is |
| `light::world` | [A picture of your own](#a-scene-behind-the-window) behind the panels |
| `motion`, `transition` | One clock for a window, and colours that change smoothly |
| `testing`, `inspect` | Tests without a window and an inspector; [optional features](#features) |

The [docs](https://docs.rs/lumora-kit) find a part by its usual name too: "button", "checkbox", "modal",
"splitter".

**Coming from the web?** [From CSS and Tailwind to lumora-kit](https://github.com/Almanakh/lumora-kit/blob/main/FROM_CSS.md)
is a table of about a hundred lines, "this in HTML and CSS, that in the kit". It also says which of two similar
parts to take, how to put a dialog over the window and how to add an icon of your own.

## Examples

```sh
git clone https://github.com/Almanakh/lumora-kit
cd lumora-kit
cargo run --example gallery       # every part in all its states, dark and light
cargo run --example own_theme     # your own palette and accent colour
cargo run --example audio_panel   # the panel of the first picture
cargo run --example scene         # rain behind the panels
```

On Linux add `--features iced/x11,iced/wayland`.

## Your own look

Start from a sample, change what is yours, and set it. The fill of a main button, the ink on it and the
focus ring are worked out from your accent, so they stay readable:

```rust,no_run
use iced::Color;
use lumora_kit::fonts::Fonts;
use lumora_kit::scheme::{self, Look, Options, Palette};

let mut palette = Palette::dark();
palette.tokens.panel = Color::from_rgb8(0x1f, 0x29, 0x23);
palette.materials.raise = palette.tokens.panel;
palette.fonts = Fonts::every(iced::Font::with_name("Inter"));

let mut options = Options::default();
options.accent = Some([0x6c, 0xc4, 0x8a]);
options.glow = 0; // 0, 100 or 200: how much light the parts give off

scheme::set(Look::build(palette, options));
```

`examples/own_theme.rs` is a whole theme of about thirty lines. Two more things to know:

- **Scale.** If the window's scale factor is not 1, give it in `Options::scale`: hairlines stay one
  pixel of the screen wide.
- **A part of the window with its own values,** as a CSS variable set on a container:
  `scheme::scope(panel).accent([0xE5, 0x48, 0x4D])`. A second window on another monitor is
  `scheme::scope(view).scale(1.5)`. Content that takes a colour while it is built goes inside a closure:
  `scheme::scope_with(|| panel(state))`.

## A scene behind the window

A picture of your own can live behind the panels and show in the gaps between them: rain, stars, a light that
follows the sound. It is a `Scene`: `step` moves it on, `below` draws it under what stands in the window.

```rust,no_run
use std::{cell::RefCell, rc::Rc};

use iced::advanced::{Renderer as _, renderer::Quad};
use iced::{Color, Element, Point, Rectangle, Size};
use lumora_kit::light::world::{self, Place, Scene};

#[derive(Default)]
struct Rain {
    falls: bool,
    time: f32,
}

impl Scene for Rain {
    // `dt` seconds on. `true`: it still moves, draw another frame.
    fn step(&mut self, dt: f32) -> bool {
        self.time += dt;
        self.falls
    }

    // Motion is off, or nobody sees it: this rain just stands.
    fn rest(&mut self) {}

    // Called for each place where it is seen, before the panels in that place are drawn.
    fn below(&self, renderer: &mut iced::Renderer, place: &Place) {
        let drops = if self.falls { 40 } else { 0 };
        for drop in 0..drops {
            let share = |step: f32| (drop as f32 * step).fract();
            let x = share(0.618) * place.window.width;
            let y = (self.time * 0.7 + share(0.37)).fract() * place.window.height;
            let drop = Rectangle::new(Point::new(x, y), Size::new(1.0, 14.0));
            if let Some(bounds) = drop.intersection(&place.bounds) {
                let quad = Quad { bounds, ..Quad::default() };
                renderer.fill_quad(quad, Color::from_rgba8(160, 190, 220, 0.5));
            }
        }
    }
}

struct App {
    rain: Rc<RefCell<Rain>>,
}

impl App {
    fn update(&mut self, falls: bool) {
        self.rain.borrow_mut().falls = falls;
    }

    fn view(&self) -> Element<'_, bool> {
        // The row or column of your panels, with gaps: the rain is seen in them.
        let panels = world::behind(iced::widget::row![/* … */].spacing(40));
        // Once, round the whole window.
        world::around(panels, Some(self.rain.clone()))
    }
}
```

The kit asks for frames while `step` says `true`, and for none after that. Two more things a scene can do: `above`
draws over the panels (`surface::panel`), for a light on their edges, and `world::shade` draws a shader of iced from either of
them. `examples/scene.rs` is the whole window; its rain begins and ends softly.

## Inspector

As in a browser's DevTools: point at a part and see its box, padding and shadow room, its role and
name, variant and size, and the table tokens behind its numbers and colours.

![The inspector over a button of the gallery](https://raw.githubusercontent.com/Almanakh/lumora-kit/main/images/inspector.png)

It is behind the feature `inspect`. Wrap your view in it, in debug builds only if you like:

```toml
lumora-kit = { version = "0.1", features = ["inspect"] }
```

```rust,ignore
let view = column![/* … */];
#[cfg(debug_assertions)]
let view = lumora_kit::inspect::inspector(view);
```

Ctrl+Shift+I (Cmd+Shift+I on macOS) turns it on and off; `inspect::set(true)` turns it on from your
program, for example by an environment variable. In the gallery it is ready. Parts of your own can
tell it about themselves with `inspect::described`. It does not look into menus and tooltips.

With a table of numbers of your own the plate changes them, as the style pane of DevTools does: hand
it over with `inspect::edit_with`, then click a part, click a number, type and press Enter (Esc
writes nothing). While the inspector is on, clicks then choose parts and do not reach the window.

## Testing your window

The feature `testing` finds a part by its role and name and draws a window without a window:

```toml
[dev-dependencies]
lumora-kit = { version = "0.1", features = ["testing"] }
iced_test = "0.14"
```

```rust,ignore
use lumora_kit::meaning::Role;
use lumora_kit::testing::{find::by, pixels};

#[test]
fn save_is_pressed() {
    let app = App::new();
    let mut ui = iced_test::simulator(app.view());
    ui.click(by(Role::Button, "Save")).expect("the key is there");
    assert!(matches!(ui.into_messages().next(), Some(Message::Save)));

    // The frame, four bytes a pixel (RGBA): `size × scale`.
    let frame = pixels(app.view(), iced::Size::new(400.0, 300.0), 1.0);
    assert_eq!(frame.len(), 400 * 300 * 4);
}
```

The view alone is drawn, on no ground of its own. The kit has no PNG codec: to save a frame or to compare it with
a picture in your repository (`testing::golden::References`) give it the functions of the crate you use, such as
`png`.

## Features

| Feature | Default | What it does |
|---|---|---|
| `wgpu`, `tiny-skia` | yes | The renderers of iced; enable at least one. |
| `thread-pool` | yes | iced's executor (iced needs one to build); turn defaults off to use `tokio` or `smol`. |
| `crisp` | yes | iced's `crisp`: edges of panels on whole pixels. **It changes every widget of the application**, not only the kit's — Cargo joins features. Without it the edges of the kit's panels blur. |
| `web-colors` | yes | iced's `web-colors`: colours are blended as a web browser does, so shadows and glow match CSS. **It changes the blending of every widget of the application.** Without it shadows and glow look different from the reference frames. |
| `advanced-shaping` | yes | iced's `advanced-shaping`: text is laid out with kerning and ligatures, in **every** text of the application. Without it the words of the parts are set wider or narrower. |
| `inspect` | no | The `inspect` module: a plate over the window with the box, role, variant and tokens of the part under the mouse (Ctrl+Shift+I). The same API in debug and release builds. The parts describe themselves only after the application calls `inspect::set` or `inspect::inspector`, so a program that never calls them pays nothing. |
| `testing` | no | The `testing` module for the tests of an application: a window without a window (`program`, `pixels`), a choice of look (`Choice`, `update`), frozen clocks (`freeze`, `advance`), a mouse (`touch`), parts found by their meaning (`find`, `parts`) and frames against reference pictures (`golden`). Stable inside 0.1.x. Other hooks that it turns on are hidden from the docs and carry no promise. Implies `headless`. |
| `headless` | no | Finding parts by their meaning in a window without a window (`iced_test`). |

The look of the kit is made for `crisp`, `web-colors` and `advanced-shaping`, and its reference frames
are drawn with them; turning them off gives blurred edges, other blending and no kerning — the kit's
own frame tests will show it.

## Good to know

- **Names may still change** before 1.0; what changed is in the
  [changelog](https://github.com/Almanakh/lumora-kit/blob/main/CHANGELOG.md).
- **It is used and tested on Windows.** Nothing in the code is made for Windows alone, but it has not been
  tested on Linux and macOS: reports are welcome.
- **Not here:** toasts, a date picker, a text area (take iced's `text_editor`).
- **Light letters on a dark ground** are drawn by iced a little thinner than by a web browser. A heavier body
  font (`palette.fonts.body`) evens it out.
- The repository is a snapshot of the folder the crate is developed in, one commit for a release.

## Working on the kit

`cargo test` draws every part in all its states without a window, on Dark and on Light with the font iced
ships, and compares the frames with the sheets in `golden/`. `LUMORA_BLESS=1 cargo test` writes them anew
after a change you meant. The sheets are in the repository only: a test run from the package of crates.io
skips them.

## Used in

[Lumora](https://lumoradaw.com), an audio program for Windows: its whole window is built of these parts. That
is why knobs, faders and meters are here beside the usual buttons and forms.

## License

MIT, see [LICENSE](https://github.com/Almanakh/lumora-kit/blob/main/LICENSE).
