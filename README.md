# lumora-kit

**A widget kit for desktop applications in Rust, on [iced](https://github.com/iced-rs/iced):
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
- **Glass, blur and turns.** A plate of frosted glass over a film, a page out of focus under a dialog, a whole
  card at half strength or turned: what CSS does with `backdrop-filter`, `filter`, `opacity` and `rotate`.
- **No words inside.** Every label comes from your application, in your language.
- **Tests without a window.** Find a part by its role and name, press it, compare the frame.

## Install

```toml
[dependencies]
iced = { package = "lumora-iced", version = "0.14" }
lumora-kit = "0.4"
```

Rust 1.88 or newer.

The kit stands on [`lumora-iced`](https://crates.io/crates/lumora-iced), a fork of iced 0.14 that can draw a part of a
window into a picture; that is what glass, blur and turns are made with. In your code it is still `iced`, and a program
written for iced 0.14 needs no change but the line above. A widget of another crate that stands on iced itself does
not fit in: for the compiler it is another library.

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

![The example forms, dark and light: fields with a mistake shown, a password, numbers, a date and a time, a calendar with a span of days, checkboxes and radio options](https://raw.githubusercontent.com/Almanakh/lumora-kit/main/images/forms.png)

![The example files, dark and light: a tree of folders, crumbs, avatars, a warning, steps, a progress bar, a list with pages and two notes in the corner](https://raw.githubusercontent.com/Almanakh/lumora-kit/main/images/files.png)

| For | Parts (in `lumora_kit::parts`) |
|---|---|
| Buttons | `word` (a button with a word), `key` (with an icon), `link`, `tray` and `tool_group` (groups of keys) |
| Choices | `check`, `radio`, `controls::switch`, `segment`, `chips`, `tab`, `select`, `multi_select`, `combobox` (any words, with suggestions), `choice_card`, `swatch_pick`, `color_picker`, `file_field` |
| Text and numbers | `field`, `number_field`, `text_area`, `name_field` (renaming in place), `palette` (a command palette) |
| Dates | `calendar`, `date_field` (with `month_field`, `week_field`, `time_field`) |
| Text to be read | `prose`: headings, paragraphs, lists, quotes and code, with words in a line that look or act on their own; cut after some lines, broken with hyphens, chosen with the mouse. `columns`: a text in columns |
| A box of your own | `frame`: `margin`, `min-width`, `aspect-ratio`, a line of any kind, an outline, a shadow, a filter, a blend mode |
| A piece of a part | `mask`: edges that fade away, a cut by a circle or any shape, another element as a mask |
| Layout as in a browser | `flex` with `grid` and `block`, a [feature](#features): every rule of `display: flex` and `grid`, other rules at other widths |
| Values | `slider`, `range_slider` (two thumbs), `knob`, `knobs` (a row or a grid of them), `fader`, `plot` (lines, stems and a scale; points to drag) |
| Showing a value | `meter`, `readout`, `lamp`, `badge`, `avatar` |
| Waiting | `progress` (known, or a piece that goes along), `spinner`, `skeleton` (a stand-in for what is on its way) |
| News | `toast` (in a corner, goes by itself), `alert` (stays in the page), `status` (a line at the foot) |
| Finding the way | `breadcrumbs`, `pagination`, `stepper`, `tab`, `tree` |
| Menus and windows | `menu` (dropdown and context), `popover`, `dialog`, `surface`, `float` |
| Lists and forms | `list_row`, `table`, `sticky` (a heading that stays in view), `form_row`, `section`, `fold`, `more`, `divider` |
| Panels | `card`, `island`, `top_bar`, `sash` (a splitter), `side_key`, `scrollbar`, `device`, `sound_head` |
| Dragging | `drop_place` (a place that takes what is dragged, the gap between two rows; also on a canvas) |
| On a canvas | `canvas::marker` (a place on a scale), `canvas::minimap` (a scroll bar that opens into a map) |

Beside the parts:

| Module | What it is |
|---|---|
| `themes` | [Ready themes](#ready-themes), four light and five dark |
| `scheme`, `theme` | The look: palettes, options, and the colours for what you draw yourself |
| `standard` | The table of sizes; `standard::scale` has the names of Tailwind |
| `state`, `form` | `Status` and `Tone`; `Variant` and `Size` |
| `lazy_list`, `reorder`, `query` | A list that builds only what is on the screen, rows moved by drag, layout by the room there is |
| `light::world` | [A picture of your own](#a-scene-behind-the-window) behind the panels |
| `motion`, `transition` | One clock for a window, and colours that change smoothly |
| `keyframes` | Motion through several states, once or without end: `@keyframes` with every word of `animation` |
| `gradient` | Grounds along a line, out of a point and round it, in any colour space, repeated |
| `filter`, `blend` | A picture made soft, grey or of another hue; two colours or two pictures in a blend mode; `color-mix` |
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
cargo run --example forms         # a form with everything a form of HTML has, with the keyboard on
cargo run --example event         # the parts that choose: suggestions, several of a list, a colour, a file
cargo run --example files         # a tree, the way to a page, toasts, a warning, a job step by step
cargo run --example page --features flex   # a page that is laid out anew at every width
cargo run --example effects       # gradients, filters, blend modes, masks and keyframes
cargo run --example themes        # one window in every ready theme
cargo run --example own_theme     # a theme of your own from four colours
cargo run --example reading       # a text in columns, pictures that stop at each, a box that lights up
cargo run --example audio_panel   # the panel of the first picture
cargo run --example scene         # rain behind the panels
```

On Linux add `--features iced/x11,iced/wayland`.

## The keyboard

The keyboard is off until you turn it on, with one wrapper round the root of the view:

```rust,ignore
fn view(&self) -> Element<'_, Message> {
    lumora_kit::focus::keyboard(self.page())
}
```

Tab then goes over everything that is pressed with the mouse, as in a browser: buttons, fields, links, rows of a
list, the heads of folds, menus under a button. Enter and Space press, the arrows go over the options of a group, the days of a calendar
and the values of a slider, Esc closes what is open. A dialog keeps Tab inside, and the focus comes back when it closes.
Keys that no part took go on to your application, so its shortcuts work as before. The ring shows only when a key
brought the focus, not after a click. Only a menu under the right button, the border between two panes and the points
of a graph still need the mouse.

A program that moves the focus itself needs none of this: [`focus`](https://docs.rs/lumora-kit/latest/lumora_kit/focus/)
has the pieces one by one.

## Ready themes

![One window in the nine ready themes: Light, Paper, Mist and Sage are light, Dark, Harbor, Pine, Ember and Plum are dark](https://raw.githubusercontent.com/Almanakh/lumora-kit/main/images/themes.png)

```rust,no_run
use lumora_kit::scheme::{self, Look, Options};
use lumora_kit::themes::Theme;

scheme::set(Look::build(Theme::Pine.palette(), Options::default()));
```

`Theme::ALL` is the list for a settings page, `theme.name()` the word of one in it; `examples/themes.rs` is this
window, with a `select` of the themes.

## Your own look

Say your panel and what else is yours, and the rest is counted from it: every other ground stands from the panel as
far as in the samples, the words are moved until they read, a warning and the colours of a chart are fitted to your
panel too. It is a dark theme when white words read better on the panel.

```rust,no_run
use lumora_kit::fonts::Fonts;
use lumora_kit::scheme::{self, Look, Options, Seed};

const FOREST: Seed = Seed::new([0x1f, 0x29, 0x23]) // the panels
    .base([0x10, 0x16, 0x12]) // the window under them
    .ink([0xe7, 0xf0, 0xe9]) // the words
    .accent([0x8e, 0xd6, 0x9f]); // the main button, what is on

let mut palette = FOREST.palette();
palette.fonts = Fonts::every(iced::Font::with_name("Inter"));
// Any of its colours may be changed by its name: `palette.tokens.card = …`.

let mut options = Options::default();
options.glow = 0; // 0, 100 or 200: how much light the parts give off

scheme::set(Look::build(palette, options));
```

Only the panel has to be said. An accent that a person chooses goes into `Options::accent`: it paints the main button.
Two more things to know:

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
lumora-kit = { version = "0.4", features = ["inspect"] }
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
lumora-kit = { version = "0.4", features = ["testing"] }
iced_test = { package = "lumora-iced-test", version = "0.14" }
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
| `flex` | no | `parts::flex`: boxes laid out as a browser does it, `display: flex`, `grid` and `block` with everything they take ([the table](https://github.com/Almanakh/lumora-kit/blob/main/FROM_CSS.md#flex-and-grid)). It brings one crate more, [Taffy](https://github.com/DioxusLabs/taffy); an application that has enough of the rows and columns of iced leaves it off. |
| `testing` | no | The `testing` module for the tests of an application: a window without a window (`program`, `pixels`), a choice of look (`Choice`, `update`), frozen clocks (`freeze`, `advance`), a mouse (`touch`), parts found by their meaning (`find`, `parts`) and frames against reference pictures (`golden`). Stable inside 0.4.x. Other hooks that it turns on are hidden from the docs and carry no promise. Implies `headless`. |
| `headless` | no | Finding parts by their meaning in a window without a window (`iced_test`). |

The look of the kit is made for `crisp`, `web-colors` and `advanced-shaping`, and its reference frames
are drawn with them; turning them off gives blurred edges, other blending and no kerning — the kit's
own frame tests will show it.

## Glass, blur and turns

A box, `frame` or any of `parts::flex`, is taken as one picture with all that is in it:

```rust,ignore
// A plate over a film, a badge on its corner, and the whole card paler while it is being sent.
let card = frame(stack![
    film,
    glass(title).margin(scale::SPACE_3),
    frame(badge).rotate(Degrees(-8.0)).translate(-6.0, -6.0),
])
.radius(scale::ROUNDED_LG)
.clip()
.opacity(if self.sending { 0.5 } else { 1.0 });
```

`surface::modal_blurred` puts the page under a dialog out of focus. Every word of a box, next to its CSS, is in
[the table](https://github.com/Almanakh/lumora-kit/blob/main/FROM_CSS.md#a-box-as-one-picture).

## Good to know

- **Names may still change** before 1.0; what changed is in the
  [changelog](https://github.com/Almanakh/lumora-kit/blob/main/CHANGELOG.md).
- **A few things of CSS are not here**, such as text from right to left. The list, with what there is in their place, is
  [at the end of the table from CSS](https://github.com/Almanakh/lumora-kit/blob/main/FROM_CSS.md#what-is-not-here).
- **It is used and tested on Windows.** Nothing in the code is made for Windows alone, but it has not been
  tested on Linux and macOS: reports are welcome.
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
