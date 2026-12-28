# From CSS and Tailwind to lumora-kit

If you come from the web, this is where things live. The kit's names follow the web where the web
has the same idea; layout is iced's own `row!` and `column!`.

| In the web | In lumora-kit |
|---|---|
| `<button class="btn-primary">` | `word("Save").variant(Variant::Primary).on_press(msg)` |
| `variant="secondary / ghost / destructive"` | `Variant::Secondary` (default) / `Ghost` / `Danger` |
| `size="sm / default / lg"` | `.size(Size::Sm / Md / Lg)` (16 / 24 / 32 px) |
| `disabled` | `.disabled(true)`; a part without an action (`.on_press`, `.on_change`) is disabled too |
| icon button with `aria-label` | `key(Icon::CHECK).name("Confirm").on_press(msg)` |
| `<input>` renamed in place (focused while shown) | `name_field::rename(typed, id, on_input, accept, cancel).text_size(13.0)` |
| `<section>` with `<h3>` | `section("Sends", body).aside(count)`; a group's `<h4>`: `heading("Drums").group()` |
| `<dl>` of values (`<dt>` caption over `<dd>` value) | `readout::board(cells)`; `.captions(false)` for values alone |
| `position: absolute` over a `relative` box that keeps its size | `layer::over(base, Some(content))` |
| Lucide `scissors`, `external-link`, `pipette`, `funnel`, `search`, `star` (and `fill`) | `Icon::SCISSORS`, `Icon::EXTERNAL`, `Icon::EYEDROPPER`, `Icon::FILTER`, `Icon::SEARCH`, `Icon::STAR` / `Icon::STAR_FILLED` (all in `Icon::ALL`) |
| `aria-pressed="true"`, `:checked` | `.checked(true)` |
| `.btn-warning`, `.btn-success`, `.btn-danger` | `.tone(Tone::Warning / Live / Danger)`, `Tone::Accent`; on a `word` and a `key` |
| `title="…"` | `.tip("…")`: opens after 500 ms of rest, at once next to an open one, a press hides it |
| `<h1>` | `text("Settings").size(scale::TEXT_BASE)` |
| `<input placeholder="Name">` | `field("Name", &value).on_input(msg).on_submit(msg)` |
| `<label>` over an input | `column![text("Name").size(scale::TEXT_SM), field(…)]` (the first argument is only the placeholder) |
| `<input type="checkbox">` | `check(on, "Label", msg)` |
| switch | `controls::switch(on).tone(Tone::Accent).on_toggle(msg)` |
| `<input type="range" min max step>` | `controls::slider(0.0..=100.0_f32, value, msg).step(1.0_f32)`; see [Which slider](#which-slider) |
| the same as a share from 0 to 1, in a colour of its own, with a value to return to | `slider::slider(share, colour).default_value(0.7).on_change(msg)`, also `.step(0.25)`, `.bipolar()` |
| `<input type="search">` | `field("Search", &query).on_input(msg).leading(SEARCH).clear(Message::Cleared)` — `SEARCH` is [an icon of yours](#an-icon-of-your-own) |
| `<li>` with an icon, a row that is chosen | `list_row::list_row("March.txt").icon(PAPER).note("2 MB").checked(on).on_press(msg)`; content of your own: `list_row::row_of(content).measure(standard::LIST_ROW)` |
| (no web equivalent) a knob | `knob(value, colour)`, `.bipolar()` for pan, `.origin(0.83)` for a zero elsewhere (0 dB of a gain) |
| a row of knobs, each with its name and value under it | `knobs::knob_row([knobs::dial(knob(..), "Mix", "32 %"), …])` — two to four across the width; `.away(true)` dims one that still turns, `.menu(entries)` — the right button, `.mark(sign)` — a small sign in the corner of the control |
| a `<select>` in that row, standing as a knob does | `knobs::choice(select(options, selected).on_select(msg), "Target")` — the plate level with the knobs, the name in the line of names |
| a `<fieldset>` with its `<legend>` over neighbours in such a row | `.group("Filter")` on each of them: the word stands once over the middle of the run |
| an empty grid cell | `None` in a `knob_row`, `Cell::Empty` in a `knob_grid` |
| an upright `<input type="range">` the size of a knob | `fader::fader(value, colour)`, moved as a knob; `fader(None, colour)` while the value is not known; in a row — `dial(fader(..), "Attack", "5 ms")` |
| `text-overflow` that keeps the end | `text::label(name, size).start()`: «…ModDepth», cut by whole words |
| `display: grid; grid-template-columns: repeat(4, 1fr)` of controls, `grid-column: span 2` | `knobs::knob_grid([Cell::from(dial(..)), Cell::One(check(..)), Cell::Two(select(..).into())])` — small knobs |
| `<details><summary>3 more</summary>` | `more::line("3 more", Way::Down, msg)`, `more::line("Less", Way::Up, msg)`; among the rows of a form — `more::form_line`; the words and arrow alone — `more::tail` |
| a card with a `<details>` of three states (shut, main, all) and a switch | `device::device("Reverb", level).lamp(lamp(on, c)).icon(i).main(knob_row(..)).all(knob_grid(..)).more("5 more", "Less").on_level(msg).on_remove(msg)`; `.under(switch)` — what stays below the "more" line; `.aside(meter::reduction(db))`, `.window(msg)`, `.menu(entries)`, `.away(true)`; drag by the head in `reorder(..).head(device::HEAD)` |
| a whole card row that is a `<button>`, icon buttons after it | `sound_head::sound_head(icon, colour, "Bass").note("Deep sub").on_press(msg).steps(prev, next).window(msg)`; without `on_press` — a bus: no hover |
| a thin gain reduction bar | `meter::reduction(db)` — 32 × 3, from the right, linear to 24 dB |
| an `<svg>` of a curve with circles that are dragged | `plot::plot(colour).line(Line::new(points).fill(0.0)).handle(Handle::new(at, "Knee", "30 %").across(value, 1.0).on_change(msg).on_release(msg))`; `.now(x)`, `.lit(on)`, `.rounded()` on a plate of its own; a point beside a knob with the same number: `.wordless()`, and `.on_hold(msg)` for that knob's `dial(..).held(on)`; a line `.pale()`, `.quiet()`, `.running(x)` |
| a button with a menu (`aria-haspopup="menu"`) | `menu::dropdown(key(Icon::ADD).face(), entries).name("Add").on_open(msg)`; a long one starts with `Entry::search(typed, words, msg)`, filtered by `menu::finds` |
| `role="listbox"` the window opens and steps through itself | `menu::list(entries, width).height(menu::height_for(12, 2)).typing(true)`; rows with `Entry::check(..).star(on, "Favourite", msg)`, `Entry::search(..).only(icon, on, "Only favourites", msg)` |
| `<progress>` | `controls::progress_bar(0.0..=1.0, value)` |
| a resizable split's handle | `sash::sash(vertical, on_event)` — the gap between panels |
| the key of a panel at the side of the window; a hidden panel takes no room | `side_key::over(body, key(slide, msg), key(slide, msg))`; `side_key::seam(gap)` around the gaps between panels |
| a small `<span class="badge">` beside a line | `badge::badge("set by the AI").small()` |
| a spinner, `aria-busy` | `spinner::spinner(spinner::SIZE)`; with words — `spinner::busy("Loading…")` |
| a command palette | search: `palette::matches(names, query, aliases)` and `palette::Cursor`; look: `palette::window(field, palette::list(rows), Some(palette::foot(..)), false, on_close)` with `palette::row` (or `palette::row_of` for a content of your own) and `palette::group_head`; the rows scroll by themselves |
| `<meter>` | `meter::pair(left, right, height)` |
| `<meter>` across, a share taken away | `meter::strip(share, false, height).reduction()` — from the right, neutral on the slider's rail, not the live green |
| `<input type="range" disabled>` | `controls::slider(…).disabled(true)` |
| radio group, segmented control | `segment([Choice::new("List", chosen, Some(msg)), …], scale::TEXT_SM)` |
| tabs | `tab::group("Files", active)` |
| filter chips | `chips::chip("Drums", selected)` |
| `<a href>` | `link::link_button("Read more", scale::TEXT_SM, msg)` |
| card | `island::island(content)`: it fills the room it is given, so put it in a sized `container`; one that is as tall as its content is `card::card(content)` |
| `<dialog>` | `surface::dialog(title).text(…).action(…)`; `surface::window(content)` for a bare one; either goes over the page in `surface::modal(…)`, see [A dialog over the window](#a-dialog-over-the-window) |
| a `<dialog>` shown with `show()` that stays open over the page and is dragged by its title | `float::float(window, corner, on_move)` in a `stack!` over the panels, `surface::float_framed(content, width)` as its frame and `float::head(title)` inside it; the window is held by its right bottom corner and stays whole inside |
| status bar at the bottom of a window | `status::status("Saved")` (there is no toast yet) |
| `<select>` | `select::select(["WAV", "FLAC"], Some(format)).on_select(Message::Format)`, `None` while nothing is chosen; a long list — `.search(..)`, words it is also found by — `.tags(..)` |
| `overflow: auto` with a styled bar | `scrollbar::vertical(scrollable(content))` |

| In CSS / Tailwind | In lumora-kit and iced |
|---|---|
| `display: flex` (row, column) | `row![…]`, `column![…]` |
| `gap-2`, `p-3` | `.spacing(scale::SPACE_2)`, `.padding(scale::SPACE_3)` |
| `flex: 1` | `.width(Length::Fill)` |
| `justify-content: space-between` | `Space::new().width(Length::Fill)` between the two |
| `align-items: center` | `.align_y(Alignment::Center)` |
| `rounded-md`, `text-sm` | `scale::ROUNDED_MD`, `scale::TEXT_SM` |
| `duration-150 ease-out` | `scale::DURATION_150`, `scale::EASE_OUT` |
| `transition-colors duration-150` | automatic in `word` (a chip too), `key`, the scrollbar and `link::chip`/`news`; your own iced button: `.style(\|_, status\| transition::button_style(status, \|s\| …))` inside `transition::watch(…)` |
| `shadow-md` | parts bring their own shadows; the layers are `scale::SHADOW_MD` |
| `:root { --… }` | a `scheme::Palette`, set with `scheme::set(Look::build(…))` |
| `.panel { --accent: …; }` | `scheme::scope(panel).accent(rgb)`, any variable with `.vars(\|v\| …)` |
| `body { background; color }` | `.style(theme::window)` on `iced::application` |
| `var(--chart-1)` … | `theme::series(0)` …, counted round; in a part that takes a tone — `Tone::Series(0)` |
| `var(--accent)`, muted text | `theme::accent()`, `theme::text_dim()`; the accent a person chooses paints the main button only |
| card and page backgrounds | `theme::panel()`, `theme::workspace()` |
| `prefers-color-scheme` | `Options::prefers.color_scheme`; `scheme::color_scheme_changes()` tells when the system switches; the palette is the application's: `Palette::dark()` / `Palette::light()`, then `scheme::set` again |
| `prefers-reduced-motion` | `Options::prefers.reduced_motion`: every duration is 0 and no frames are asked for (`motion::enabled()`) |
| `prefers-contrast` | `Options::prefers.contrast` (a field the application reads; the parts do not follow it yet) |
| `:hover`, `:active`, `:disabled` | automatic in every part; one `state::Status` for all of them |
| DevTools "force state" | `.status(Status::Hover / Pressed / Disabled)` on every part that takes the mouse |
| one colour per state | `state::States::of(rest, ground).at(status)` |
| `onClick={…}` | `.on_press(message)`, handled in `update` |

The parts live in `lumora_kit::parts`, `Variant` and `Size` in `lumora_kit::form`, `scale` in
`lumora_kit::standard`, `Icon` in `lumora_kit::icon`, `Tone` and `Status` in `lumora_kit::state`. Take
sizes from `scale::…` and colours from `theme::…()`: a size has one name, its step on the scale.

## Which plate, which fade

Some parts look alike. What each is for:

| You have | Take |
|---|---|
| the ground of the whole window, under everything | `body::body(content)` |
| panels cut from one sheet of steel, wood or stone | a `cast::Cast` in `Palette::cast`; to change it, `body::preparing` |
| a list with small words on such a panel | `cast::veiled(content)` |
| a panel of the window that can be the active one | `surface::panel(content, focus, options, …)` |
| a matte block of a page that is never active | `island::island(content)` |
| one thing on a panel: a sound, a choice, a row of an export | `card::card(content)` |
| a list that lies lower than the panel around it | `card::well(content)` |
| a dialog or a window over the window | `surface::modal(surface::dialog(title))`; bare: `surface::modal(surface::window(content))` |
| a group of icon buttons | `tray::keys(keys)`; over a canvas: `tray::float_keys(keys)` |
| several groups in one header, each with a small caption | `tool_group::group(caption, keys)` in `tool_group::line` |
| a sunken place around something else than buttons | `tray::tray(content, width, height)` |

| You want | Take |
|---|---|
| a colour at a given opacity (`text-white/40`) | `light::alpha(colour, 0.4)` |
| a colour some share weaker than it is (`opacity-40`) | `motion::fade(colour, 0.4)` |
| the look of what takes no press (`disabled:opacity-45`) | `.disabled(true)`; in your own part: `light::faded(colour)` |
| keeps its room, not drawn (`visibility: hidden`, `invisible`) | `layer::hidden(content)` |
| `border-dashed` on a canvas: a place something will land | `canvas::ghost(frame, shape, radius, ink, GhostLine::Dashed)` |
| a dashed line on a canvas (`stroke-dasharray`) | `canvas::dashed(ink, width, &canvas::DASH)`; a threshold or a zero line: `&canvas::DASH_SCALE` |

## Which slider

There are two, and they look much alike:

- `parts::slider::slider(share, colour)` — the main one. Its value is a share from 0 to 1 (the program turns it
  into its units), it has a colour, a value to return to by a double click, a middle to start from
  (`.bipolar()`), `.status(…)` for a sheet and a name for tests.
- `parts::controls::slider(range, value, on_change)` — for a form: any range of numbers, whole ones too, as
  iced's own `slider`, with the wheel (`.wheel_step`) and `.on_release`.

## A dialog over the window

`surface::dialog` is the window alone. `surface::modal` puts it in the middle, dims the page and keeps the mouse
off it, as `::backdrop` of `showModal()` does:

```rust,ignore
let done = self.asks.then(|| {
    surface::modal(
        surface::dialog("Export finished")
            .text("Four files are in the folder.")
            .action(word("OK").variant(Variant::Primary).on_press(Message::Close)),
    )
});
// A `stack!` is as large as its first layer, so the page fills the window.
stack![container(self.page()).width(Length::Fill).height(Length::Fill), done].into()
```

## An icon of your own

An icon is a name and an SVG path on a grid of 16 × 16, drawn as a line; `Drawing` has a filled path and
another grid. Every part that takes an icon takes yours, in the colour of the part:

```rust
use lumora_kit::icon::{Drawing, Icon};

const SEARCH: Icon = Icon::line("search", "M7 2.5a4.5 4.5 0 1 1 0 9a4.5 4.5 0 1 1 0-9zM10.5 10.5l3 3");
const PLAY: Icon = Icon::new("play", Drawing::new(16.0, "", "M5.5 3.5v9l7-4.5z"));
```

The kit brings only the icons its parts need and a few common ones (`Icon::ALL`).

## The same buttons, in HTML and in the kit

```html
<div class="flex gap-2 p-3">
  <button class="btn btn-primary btn-sm" title="Write the file">Save</button>
  <button class="btn" disabled>Revert</button>
</div>
```

```rust,ignore
row![
    word("Save")
        .variant(Variant::Primary)
        .size(Size::Sm)
        .tip("Write the file")
        .on_press(Message::Save),
    // No `on_press`: disabled.
    word("Revert"),
]
.spacing(scale::SPACE_2)
.padding(scale::SPACE_3)
```
