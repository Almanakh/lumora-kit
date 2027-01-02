# From CSS and Tailwind to lumora-kit

If you come from the web, this is where things live. The kit's names follow the web where the web
has the same idea; layout is iced's own `row!` and `column!`, or [flex and grid](#flex-and-grid) by the
rules of a browser.

| In the web | In lumora-kit |
|---|---|
| `<button class="btn-primary">` | `word("Save").variant(Variant::Primary).on_press(msg)`; `w-full`, or the whole cell of a grid — `.width(Length::Fill)` |
| `variant="secondary / ghost / destructive"` | `Variant::Secondary` (default) / `Ghost` / `Danger` |
| `size="sm / default / lg"` | `.size(Size::Sm / Md / Lg)` (16 / 24 / 32 px) |
| `disabled` | `.disabled(true)`; a part without an action (`.on_press`, `.on_change`) is disabled too |
| icon button with `aria-label` | `key(Icon::CHECK).name("Confirm").on_press(msg)` |
| `<input>` renamed in place (focused while shown) | `name_field::rename(typed, id, on_input, accept, cancel).text_size(13.0)` |
| `<section>` with `<h3>` | `section("Sends", body).aside(count)`; a group's `<h4>`: `heading("Drums").group()` |
| `<dl>` of values (`<dt>` caption over `<dd>` value) | `readout::board(cells)`; `.captions(false)` for values alone |
| `position: sticky; top: 0`, a `<thead>` that stays in view | `sticky(heading, rows)`; `.bottom(0.0)` for a foot, `.left(0.0)` for a first column, `.right(0.0)`; `.top(24.0)` under another one that stays; `.ground(…)` when the list does not lie on a panel. For a table: `sticky(table::header(…), rows)` |
| `position: absolute` over a `relative` box that keeps its size | `layer::over(base, Some(content))` |
| Lucide `calendar`, `scissors`, `external-link`, `pipette`, `funnel`, `search`, `star` (and `fill`), `info`, `circle-check`, `triangle-alert`, `circle-x` | `Icon::CALENDAR`, `Icon::SCISSORS`, `Icon::EXTERNAL`, `Icon::EYEDROPPER`, `Icon::FILTER`, `Icon::SEARCH`, `Icon::STAR` / `Icon::STAR_FILLED`, `Icon::INFO`, `Icon::DONE`, `Icon::WARNING`, `Icon::FAILED` (all in `Icon::ALL`) |
| `aria-pressed="true"`, `:checked` | `.checked(true)` |
| `.btn-warning`, `.btn-success`, `.btn-danger` | `.tone(Tone::Warning / Live / Danger)`, `Tone::Accent`; on a `word` and a `key` |
| `title="…"` | `.tip("…")`: opens after 500 ms of rest, at once next to an open one, a press hides it |
| `<h1>` | `text("Settings").size(scale::TEXT_BASE)` |
| `<input placeholder="Name">` | `field("Name", &value).on_input(msg).on_submit(msg)` |
| `<label>` over an input | `form_row("Name", field(…)).stacked()` (the first argument of `field` is only the placeholder) |
| `:invalid`, an error under an input (`aria-describedby`) | `field(…).invalid(bad).hint("An address has a name after the @.")`: a red edge and red words; without `invalid` the words are quiet. The rule and the words are yours, the kit judges nothing |
| `<label>` with `required` | `form_row("Name", field(…)).required(true)`; `.stacked()` puts the name over the control |
| `readonly`, `maxlength="8"`, `text-align: right` | `field(…).read_only(true)`, `.max_length(8)`, `.align_x(Horizontal::Right)` |
| `<input type="password">`, an eye that shows it | `field(…).password().reveal(self.shown, Message::Reveal)` (`Icon::EYE`, `Icon::EYE_OFF`) |
| an input with `https://` before the value or `kg` after it | `field(…).prefix("https://")`, `field(…).suffix("kg")` |
| `<input type="number" min max step>` | `number_field(self.copies, Message::Copies).range(1.0..=99.0)`, `.step(0.5).unit("kg")`; `.on_empty(msg)` when it may be left out; `.plain()` without the arrows |
| `<input type="email / url / tel">` | `field(…)`: the shape of the value is checked by your own rule, see `.invalid` |
| `<textarea rows="3">`, `field-sizing: content` | `text_area("Notes", &self.notes).rows(3).on_action(msg)`, where `notes` is a `text_area::Content`; `.max_rows(8)` lets it grow with the text |
| `<input type="date" min max>` | `date_field(&WORDS, self.due, Message::Due).today(self.now).range(first..=last)`; `.allowed(\|day\| …)` for days off. `WORDS` is a `date::Words`: the names of months and days, the order of the numbers and the first day of a week, `Words::ENGLISH` or your own |
| `<input type="month / week">` | `month_field(&WORDS, …)`, `week_field(&WORDS, …)` |
| `<input type="time" step="900">` | `time_field(&WORDS, self.starts, Message::Starts).step(900)` |
| `<input type="datetime-local">` | `date_field` and `time_field` side by side |
| a date picker always in view, a span of days | `calendar(&WORDS, self.day, Message::Day)`; `calendar::range(&WORDS, self.stay, Message::Stay).months(2)`, `calendar::week`, `calendar::month` |
| `new Date()`, `date-fns` | `date::Date` counts for a form: `plus_days`, `plus_months` (31 January and a month is the last day of February), `days_since_1970` and `from_days_since_1970` for a clock or another crate; `Time::MIDNIGHT`, `with_second`, `from_seconds`. Said in words of yours: `WORDS.date(day)`, `month_of_year`, `month_in_numbers` |
| `<h1>` to `<h4>`, `<p>`, `<figcaption>` | `prose::heading(Level::One, "…")`, `prose::paragraph("…")`, `prose::caption("…")`; one under another with the room a page has between them — `prose::article([…])` |
| `<strong>`, `<em>`, `<mark>`, `<code>`, `<small>`, `<s>`, `<u>`, `<a>` inside a line | `paragraph(["Save ".into(), run("first").strong(), run("the guide").link(msg)])`; also `.italic()` (load the italic face of your font), `.mark()`, `.code()`, `.small()`, `.struck()`, `.underlined()`, `.dim()`, `.color(…)` |
| `<sub>`, `<sup>` | `run("2").sub()`, `run("[1]").sup().link(msg)`: three quarters of the size, and the lines stay as far from each other as they were |
| `<ul>`, `<ol start="3">`, `list-style-type` | `prose::list(["One", "Two"]).bullet(Bullet::Circle)`, `prose::numbered([…]).start(3)`; a list in a list — an `article` as the item |
| `<blockquote>`, `<pre><code>` | `prose::quote("…")`, `prose::code_block("…")` |
| `line-clamp: 2` | `prose::paragraph("…").lines(2)`; one line of a control — `text::label("…", size)`, which may be cut in the middle or at the start too |
| `user-select: text` | `prose::paragraph("…").selectable()`: a drag, a double and a triple click, Ctrl C. Each text by itself: a selection does not go on in the next one |
| `hyphens: auto`, `&shy;` | `prose::paragraph("…").hyphens(\|word\| places)`: the function says where a word may be broken, as the library knows no language; U+00AD in the words works by itself. What is copied has no hyphens of the lines in it |
| `columns: 220px 3`, `column-count`, `column-width`, `column-gap`, `column-rule` | `columns::columns([…]).width(220.0).count(3)`, `.gap(24.0)`, `.rule(1.0, theme::edge_color())` round the blocks of an `article`. They are balanced; a heading stays with its text, two lines of a paragraph at least stay together (`orphans`, `widows`), everything else is whole (`break-inside: avoid`). What `column-span: all` is for stands above the columns |
| `text-align`, `line-height`, `font-size` of a text | `.align(Alignment::Center)`, `.leading(1.6)`, `.size(…)` |
| `letter-spacing: 0.1em` | `.tracking(0.1)` of a `prose` text, of a `run` in it and of a `label`; less than nothing brings the letters together. For the whole window — `Font::letter_spacing` in the `Fonts` of your palette and in the default font of the application |
| `text-shadow: 0 2px 4px rgb(0 0 0 / 60%), 0 0 12px gold` | `heading(…).shadow(&[ShadowLayer::new(0.0, 2.0, 4.0, ShadowColor::Black(0.6)), ShadowLayer::new(0.0, 0.0, 12.0, ShadowColor::Own(gold))])`; also of a `label`. A layer is a picture of its own in every frame: for a title, not for every row of a list |
| `<div style="…">`: `margin`, `padding`, `min-width`, `min-height`, `max-height`, `aspect-ratio`, `overflow: hidden` | `frame::frame(content).margin(8.0).padding(12.0).min_width(200.0).min_height(40.0).aspect_ratio(16.0 / 9.0).clip()` |
| `border: 1px dashed`, `dotted`, `double`; `border-bottom`; `outline`, `outline-offset`; `box-shadow` | `frame(…).border(Line::Dashed, 1.0, theme::edge_color())`, `.side(At::Bottom, 1.0, …)`, `.ring(2.0, theme::accent(), 2.0)`, `.shadow(scale::SHADOW_MD)`; on a canvas — `canvas::ghost`, `canvas::dashed` |
| `<button popovertarget="…">`, `<div popover>` | `popover(word("Filter").opens(), \|\| filters())`; `.open(self.shown).on_toggle(msg)` when the application holds it; `.side(…).align(…)` for `position-area` |
| `<input type="checkbox">` | `check(on, "Label", msg)` |
| `indeterminate` of a checkbox over a list | `check(all, "Every file", msg).mixed(some && !all)`: a dash; a press asks for all of them |
| `<input type="radio">` in a `<fieldset>` | `radio::group([radio("Every page", scope == All, Message::Scope(All)), …]).name("Pages")`, one under another; `.across()` in a line. One stop of Tab, the arrows choose |
| switch | `controls::switch(on).tone(Tone::Accent).on_toggle(msg)` |
| `<input type="range" min max step>` | `controls::slider(0.0..=100.0_f32, value, msg).step(1.0_f32)`; see [Which slider](#which-slider) |
| the same as a share from 0 to 1, in a colour of its own, with a value to return to | `slider::slider(share, colour).default_value(0.7).on_change(msg)`, also `.step(0.25)`, `.bipolar()` |
| two thumbs on one track, "from" and "to" (HTML has none) | `range_slider(from, to, colour).names("From", "To").on_change(msg)`; `.least(0.05)` keeps them apart, `.step(0.1)` |
| `<input type="search">` | `field("Search", &query).on_input(msg).leading(SEARCH).clear(Message::Cleared)` — `SEARCH` is [an icon of yours](#an-icon-of-your-own) |
| `<li>` with an icon, a row that is chosen | `list_row::list_row("March.txt").icon(PAPER).note("2 MB").checked(on).on_press(msg)`; content of your own: `list_row::row_of(content).measure(standard::LIST_ROW)` |
| (no web equivalent) a knob | `knob(value, colour)`, `.bipolar()` for pan, `.origin(0.83)` for a zero elsewhere (0 dB of a gain), `.notch(0.79)` for a mark on a plain one (0 dB of a loudness) |
| a row of knobs, each with its name and value under it | `knobs::knob_row([knobs::dial(knob(..), "Mix", "32 %"), …])` — two to four across the width; `.away(true)` dims one that still turns, `.menu(entries)` — the right button, `.mark(sign)` — a small sign in the corner of the control |
| a `<select>` in that row, standing as a knob does | `knobs::choice(select(options, selected).on_select(msg), "Target")` — the plate level with the knobs, the name in the line of names |
| a `<fieldset>` with its `<legend>` over neighbours in such a row | `.group("Filter")` on each of them: the word stands once over the middle of the run |
| an empty grid cell | `None` in a `knob_row`, `Cell::Empty` in a `knob_grid` |
| an upright `<input type="range">` the size of a knob | `fader::fader(value, colour)`, moved as a knob; `fader(None, colour)` while the value is not known; in a row — `dial(fader(..), "Attack", "5 ms")` |
| `text-overflow` that keeps the end | `text::label(name, size).start()`: «…ModDepth», cut by whole words |
| `display: grid; grid-template-columns: repeat(4, 1fr)` of controls, `grid-column: span 2` | `knobs::knob_grid([Cell::from(dial(..)), Cell::One(check(..)), Cell::Two(select(..).into())])` — small knobs; `knobs::knob_columns([dial(..), ..])` — the main ones, full size, on the same four columns |
| `<details>` and its `transitionend` | `fold::fold(head, body, open).on_toggle(msg)`, a head of your own — `fold::under(head, body, open)`; `.on_shut(msg)` says that the body has gone |
| `<details><summary>3 more</summary>` | `more::line("3 more", Way::Down, msg)`, `more::line("Less", Way::Up, msg)`; among the rows of a form — `more::form_line`; the words and arrow alone — `more::tail` |
| a card with a `<details>` of three states (shut, main, all) and a switch | `device::device("Reverb", level).lamp(lamp(on, c)).icon(i).main(knob_row(..)).all(knob_grid(..)).more("5 more", "Less").on_level(msg).on_remove(msg)`; `.under(switch)` — what stays below the "more" line; `.aside(meter::reduction(db))`, `.window(msg)`, `.menu(entries)`, `.away(true)`; drag by the head in `reorder(..).head(device::HEAD)` |
| a whole card row that is a `<button>`, icon buttons after it | `sound_head::sound_head(icon, colour, "Bass").note("Deep sub").on_press(msg).steps(prev, next).window(msg)`; `.aside(keys)` — keys of your own at the right end; without `on_press` — a bus: no hover; `named("Bass").strip(colour)` — no icon, the colour alone |
| a thin gain reduction bar | `meter::reduction(db)` — 32 × 3, from the right, linear to 24 dB |
| an `<svg>` of a curve with circles that are dragged | `plot::plot(colour).line(Line::new(points).fill(0.0)).handle(Handle::new(at, "Knee", "30 %").across(value, 1.0).on_change(msg).on_release(msg))`; `.now(x)`, `.lit(on)`, `.rounded()` on a plate of its own; a point beside a knob with the same number: `.wordless()`, and `.on_hold(msg)` for that knob's `dial(..).held(on)`; a line `.pale()`, `.quiet()`, `.running(x)` |
| `stroke-dasharray` on a line of a chart, `border-style: dashed` and `dotted` | `Line::new(points).dashed()`, `.dotted()`: what the main line is compared with |
| the bars of a chart, a list of thin `<div>`s with a height each | `Line::new(points).stems(base)`: each point stands on the height `base`, up or down |
| the labels of an axis in a column beside the chart | `plot(..).level(y, "-12")` for the heights, `.tick(x, "1 s")` for the places across; `.head()` keeps the lines out of the row of the words |
| a label at a line, placed by hand so that it covers nothing | `Line::new(points).named("before")`, and `plot(..).guide(x, "2.4 s")` for a dashed line down the picture with its value |
| a menu of the right button (`contextmenu`) | `menu::context_later(row, move \|\| entries_of(id))`: the entries are made when it opens, so every row of a list may have one; `context_entries(row, entries)` takes them ready. `sound_head` and `device` have `.menu_later(make)` |
| a button with a menu (`aria-haspopup="menu"`) | `menu::dropdown(key(Icon::ADD).face(), entries).name("Add").on_open(msg)`; a long one starts with `Entry::search(typed, words, msg)`, filtered by `menu::finds` |
| `role="listbox"` the window opens and steps through itself | `menu::list(entries, width).height(menu::height_for(12, 2)).typing(true)`; rows with `Entry::check(..).star(on, "Favourite", msg)`, `Entry::search(..).only(icon, on, "Only favourites", msg)` |
| `<progress value="0.4">`, `<progress>` without a value (`:indeterminate`) | `progress(0.4).name("Uploading")`, `progress(None)`: a piece goes along the track; `.tone(Tone::Danger)`, `.height(…)`; `controls::progress_bar(0.0..=1.0, value)` is that of iced in the same colours |
| a skeleton, `aria-busy` on a card | `skeleton(40.0, 40.0).round()` for a picture, `skeleton::lines(3)` for a text: they grow pale and back together |
| a resizable split's handle | `sash::sash(vertical, on_event)` — the gap between panels |
| a drop target (`dragover`), the mark of where a dragged thing lands | `drop_place::drop_place(row).hot(over).does(Drop::Replace).radius(r)`: it waits in a dash, `hot` closes it into the line of the selection; `Drop::New` is an outline alone. Between two rows — `drop_place::gap(over)`. On a canvas — `drop_place::on_canvas::Place::new(shape).lit().draw(frame)` and `on_canvas::gap` |
| the key of a panel at the side of the window; a hidden panel takes no room | `side_key::over(body, key(slide, msg), key(slide, msg))`; `side_key::seam(gap)` around the gaps between panels |
| a small `<span class="badge">` beside a line | `badge::badge("set by the AI").small()` |
| a spinner, `aria-busy` | `spinner::spinner(spinner::SIZE)`; with words — `spinner::busy("Loading…")` |
| a command palette | search: `palette::matches(names, query, aliases)` and `palette::Cursor`; look: `palette::window(field, palette::list(rows), Some(palette::foot(..)), false, on_close)` with `palette::row` (or `palette::row_of` for a content of your own) and `palette::group_head`; the rows scroll by themselves |
| `<meter>` | `meter::pair(left, right, height)` |
| `<meter>` across, a share taken away | `meter::strip(share, false, height).reduction()` — from the right, neutral on the slider's rail, not the live green |
| `<input type="range" disabled>` | `controls::slider(…).disabled(true)` |
| a radio group of short words in one bar, segmented control | `segment([Choice::new("List", chosen, Some(msg)), …], scale::TEXT_SM)` |
| tabs | `tab::group("Files", active)` |
| tabs over a list, in a narrow panel | `segment::tabs(choices, width)`: counts, then words give way to icons; `grid grid-cols-3 w-full` — `.wide()`, equal shares of the width |
| filter chips | `chips::chip("Drums", selected)` |
| `<a href>` | `link::link_button("Read more", scale::TEXT_SM, msg)` |
| card | `island::island(content)`: it fills the room it is given, so put it in a sized `container`; one that is as tall as its content is `card::card(content)` |
| `<dialog>` | `surface::dialog(title).text(…).action(…)`; `surface::window(content)` for a bare one; either goes over the page in `surface::modal(…)`, see [A dialog over the window](#a-dialog-over-the-window) |
| a `<dialog>` shown with `show()` that stays open over the page and is dragged by its title | `float::float(window, corner, on_move)` in a `stack!` over the panels, `surface::float_framed(content, width)` as its frame and `float::head(title)` inside it; the window is held by its right bottom corner and stays whole inside |
| a toast, a snackbar (`role="status"` in a corner) | `toasts(page, self.said.iter().cloned(), Message::Gone)` with `toast(key, "Deleted").action("Undo", msg)`, also `.tone(…)`, `.body(…)`, `.lasts(…)`, `.stays()`; `.corner(Corner::Top)`, `.most(3)`, `.close_name("Fermer")` for its cross in your language; its time stands while the mouse is on the pile or the keyboard in it |
| `role="alert"`, a callout in the page | `alert("The disk is full").tone(Tone::Danger).body("…").action(button).on_close("Dismiss", msg)` |
| `<nav aria-label="Breadcrumb">` | `breadcrumbs([crumb("Home").on_press(msg), crumb("Reports")]).most(4)`: the middle of a long way is in a menu under `…` |
| a row of page numbers | `pagination(self.page, 24, Message::Page)`, pages from 0; `.around(2)` shows more of them |
| the steps of a wizard (`aria-current="step"`) | `stepper([step("Address").on_press(msg), step("Payment")], 1)`; `.upright()`, `.wrong(true)` on a step |
| an avatar (`<img>` in a circle), a stack of them | `avatar("Ada Lovelace")`, `.picture(…)` with one `avatar::cut` made, `.mark(Tone::Live)`; `avatar::group(people, 3)` |
| `role="tree"`, folders | `tree([branch(list_row("Papers"), open, msg, \|\| rows), leaf(list_row("Notes.txt").on_press(msg))])`: the rows of a shut branch are not built |
| status bar at the bottom of a window | `status::status("Saved")` |
| `<footer>` of an application: words at the left, tabs, a message, keys at the right | `status::strip(status_line(left, status::said_fit(message), right).tabs(tabs, \|width\| x))`, `left` and `right` are a `status_line::group` of `item`s: `.leaves(1)` goes first when there is no room, as in a priority nav |
| a drawer that opens upward from that footer | `surface::risen(content, None)` right over the strip: one ground with it, round only at the top |
| `::before { inset: -4px 0 }`, a larger hit area of a small button | `reach::tall(content, height)` |
| `<select multiple>` | `multi_select(Day::ALL, &self.days).placeholder("Any day").on_change(Message::Days)`: the plate names what is chosen, the list stays open while it is ticked; `.face(…)` for other words, `.allowed(…)`, `.search(…)`, `.clear("Clear")`. A list that is always open (`size="6"`) is `menu::list(entries, width)` in the page |
| `<input list="…">` with a `<datalist>` | `combobox(&self.city, CITIES).on_input(Message::City)`: any words, with suggestions that have them; `.on_select(msg)` tells which one was taken |
| `<input type="color">` | `color_picker(&WORDS, self.ink).on_change(Message::Ink)`; `.alpha(true)`, `.swatches(colours)`; the panel in the page or in a `popover` of yours is `color_picker::panel(…)`; ready colours alone — `swatch_pick` |
| `<input type="file">` | `file_field("Choose a file", &self.files).on_browse(msg)`: the window of the system is yours to open; `.on_drop(Message::File)` takes files dragged from another program, `.accept(&["png"])`, `.multiple(true)`. Any part takes them inside `file_field::file_drop(content, msg)` |
| `<select>` | `select::select(["WAV", "FLAC"], Some(format)).on_select(Message::Format)`, `None` while nothing is chosen; a long list — `.search(..)`, words it is also found by — `.tags(..)` |
| `overflow: auto` with a styled bar | `scrollbar::vertical(scrollable(content))` |
| `scroll-snap-type: y mandatory` with `scroll-snap-align: start` | `scrollbar::vertical(…).snap(Snap::Start)`, or `Snap::Center`, `Snap::End`; the same of `scrollbar::both`. The places are the children of the column or the row in the `scrollable` |
| `scroll-snap-type: y proximity` | `.snap_near(Snap::Start)`: only where it stops near one |
| `scroll-behavior: smooth` | `glide::allow(true)` once: every `scrollbar` glides after the wheel; a canvas of your own keeps a `glide::Glide` |
| the minimap of a code editor, as the bar along the top of a canvas | `canvas::minimap`: a `Door` in the state of the canvas, `minimap::paint` for the thumb and the frame, `Map` for the picture |

| In CSS / Tailwind | In lumora-kit and iced |
|---|---|
| `display: flex` (row, column) | `row![…]`, `column![…]` |
| `gap-2`, `p-3` | `.spacing(scale::SPACE_2)`, `.padding(scale::SPACE_3)` |
| `flex: 1` | `.width(Length::Fill)` |
| `justify-content: space-between` | `Space::new().width(Length::Fill)` between the two; or `flex([…]).justify_content(Content::SpaceBetween)` |
| `align-items: center` | `.align_y(Alignment::Center)` |
| `rounded-md`, `text-sm` | `scale::ROUNDED_MD`, `scale::TEXT_SM` |
| `duration-150 ease-out` | `scale::DURATION_150`, `scale::EASE_OUT` |
| `transition-colors duration-150` | automatic in `word` (a chip too), `key`, the scrollbar and `link::chip`/`news`; your own iced button: `.style(\|_, status\| transition::button_style(status, \|s\| …))` inside `transition::watch(…)` |
| `shadow-md` | parts bring their own shadows; for a box of your own `frame(…).shadow(scale::SHADOW_MD)` |
| `:root { --… }` | a `scheme::Palette`, set with `scheme::set(Look::build(…))` |
| a ready theme, `data-theme="forest"`; `--background`, `--card`, `--foreground`, `--primary` of your own | `themes::Theme::Pine.palette()`; `Seed::new(card).base(background).ink(foreground).accent(primary).palette()` |
| `.panel { --accent: …; }` | `scheme::scope(panel).accent(rgb)`, any variable with `.vars(\|v\| …)` |
| `body { background; color }` | `.style(theme::window)` on `iced::application` |
| `var(--chart-1)` … | `theme::series(0)` …, counted round; in a part that takes a tone — `Tone::Series(0)` |
| `var(--accent)`, muted text | `theme::accent()`, `theme::text_dim()`; the accent a person chooses paints the main button only |
| card and page backgrounds | `theme::panel()`, `theme::workspace()` |
| `linear-gradient(90deg, …)` | two to eight colours — `iced::gradient::Linear` as a background; more of them, sharp edges, a hint, `in oklch`, `repeating-…` — `gradient::linear(90.0, [red, blue]).behind(content)` |
| `radial-gradient(circle at 30% 40%, …)`, `conic-gradient(from 90deg, red 0 25%, gold 0)` | `gradient::radial([…]).circle().at(0.3, 0.4)`, `gradient::conic([stop(red).to(0.25), stop(gold).at(0.25)]).from(90.0)`; the ground of anything with `.behind(content).radius(…)`, or a picture with `.picture(size, scale)` |
| `filter: blur(6px) brightness(0.8)` on a picture | `Filter::new().blur(6.0).brightness(0.8).picture(&picture)`: made once and shown with iced's `image`; also `.grayscale(1.0)`, `.sepia(1.0)`, `.hue_rotate(90.0)`, `.drop_shadow(0.0, 4.0, 6.0, shade)` and the others; `.color(color)` does the same to one colour. On a living part — [a box as one picture](#a-box-as-one-picture) |
| `mix-blend-mode`, `background-blend-mode` | `blend::Mode::Multiply.color(below, above)` of two colours, `.picture(&below, &above)` of two pictures; a living part over whatever is under it — [a box as one picture](#a-box-as-one-picture) |
| `color-mix(in oklch, red 30%, blue)` | `blend::mix(Space::Oklch(Hue::Shorter), red, blue, 0.7)` |
| `@keyframes`, `animation: pulse 1s ease 2 alternate` | `play(keyframes([(0.0, 1.0), (0.5, 0.4), (1.0, 1.0)]).lasts(second).repeat(Repeat::Times(2.0)).direction(Direction::Alternate), 1.0, \|light\| …)` in `keyframes`; `animation-play-state` — `.paused(…)`, `animationend` — `.on_end(message)`; `ease-in`, `ease-out`, `ease-in-out`, `linear` — `.ease(Ease::EASE_IN)`, `EASE_OUT`, `EASE_IN_OUT`, `LINEAR` |
| `prefers-color-scheme` | `Options::prefers.color_scheme`; `scheme::color_scheme_changes()` tells when the system switches; the palette is the application's, a light and a dark one of `themes::Theme`, then `scheme::set` again |
| `prefers-reduced-motion` | `Options::prefers.reduced_motion`: every duration is 0 and no frames are asked for (`motion::enabled()`) |
| `prefers-contrast: more` | `Options::prefers.contrast = Contrast::More`: words, icons and lines stand further from their grounds, and fields and buttons get a line round them |
| the text size of the system, zoom | `.scale_factor(…)` of `iced::application`, multiplied by `Options::prefers.zoom()` |
| `:hover`, `:active`, `:disabled` | automatic in every part; one `state::Status` for all of them |
| the keyboard of a page: Tab, Enter, Space, Esc, the arrows | off until you turn it on: `focus::keyboard(view)` round the root of the window |
| `.box:focus-within { border-color: … }` | `frame(…).focus_within(\|it\| it.border(Line::Solid, 1.0, theme::accent()))`, the same of every box of `flex`: what is drawn changes, the sizes do not |
| `:focus-visible` | the ring of the kit, drawn by the part when a key brought the focus; for a part of your own — `focus::press(content, msg, radius)` |
| `tabindex="0"`, `tabindex="-1"` | `focus::press(…)`; `focus::untabbed(content)` |
| `inert` on the rest of the page | a dialog in `surface::modal(…)` has it; for a layer of your own — `focus::scope(content)` |
| `autofocus` | a scope begins with the part that has the id `focus::AUTOFOCUS`, or else with its first one |
| DevTools "force state" | `.status(Status::Hover / Pressed / Disabled)` on every part that takes the mouse |
| one colour per state | `state::States::of(rest, ground).at(status)` |
| `onClick={…}` | `.on_press(message)`, handled in `update` |

The parts live in `lumora_kit::parts`, `Variant` and `Size` in `lumora_kit::form`, `scale` in
`lumora_kit::standard`, `Icon` in `lumora_kit::icon`, `Tone` and `Status` in `lumora_kit::state`. Take
sizes from `scale::…` and colours from `theme::…()`: a size has one name, its step on the scale.

## A box as one picture

What is done to an element with all that is in it. The words stand in a `frame(…)` and in every box of `parts::flex`:

| In CSS | In lumora-kit |
|---|---|
| `opacity: 0.5` | `.opacity(0.5)`: of the box, its shadow and all that is in it |
| `filter: grayscale(1) blur(2px)` | `.filter(Filter::NONE.grayscale(1.0).blur(2.0))`, the filter of iced and not the one for pictures; all of CSS but `url()`; `opacity()` is the word above |
| `filter: drop-shadow(0 4px 6px #0008)` | `.drop_shadow(scale::SHADOW_MD)`: by the shape of what is seen, with the layers of `.shadow(…)`, whose blur is twice the number of CSS; up to four |
| `mix-blend-mode: multiply` | `.blend(Mode::Multiply)`, with `Mode` of `blend`: over what has been drawn under the box |
| `isolation: isolate` | `.isolate()` |
| `backdrop-filter: blur(12px)` | `.backdrop(Filter::NONE.blur(12.0))`, within the corners of the box |
| `backdrop-blur-md bg-white/70 border` | `glass::glass(content)`: as much of the panel in it as keeps the words readable over anything |
| `rotate: -6deg`, `scale: 1.05`, `translate: 4px 0` | `.rotate(Degrees(-6.0))`, `.scale(1.05)`, `.translate(4.0, 0.0)`; the neighbours stay, and a button in it is pressed where it is seen |
| `transform: skew(10deg)`, `matrix(…)` | `.transform(Affine::skew(Degrees(10.0), Degrees(0.0)))`, `Affine { a, b, c, d, x, y }` |
| `transform-origin: top left` | `.origin(0.0, 0.0)` |
| `overflow: hidden` with `border-radius` | `.clip().radius(12.0)` |
| `clip-path: circle()`, `ellipse()`, `inset(8px round 12px)`, `polygon(50% 0, 100% 100%, 0 100%)`, `path(…)` | `mask::clip_path(content, Shape::circle())`, `Shape::ellipse()`, `Shape::inset(8.0, 12.0)`, `Shape::polygon([(0.5, 0.0), (1.0, 1.0), (0.0, 1.0)])`, `Shape::path(\|room\| …)`; what is cut away is not pressed |
| `mask: linear-gradient(#000 calc(100% - 24px), transparent)` | `mask::fade(content).bottom(24.0)`, also `.top`, `.left` and `.right` |
| `mask: url(star.svg)` | `mask::mask(content, star)`: any element, seen or not seen by how opaque it is |
| `::backdrop { backdrop-filter: blur(4px) }` | `surface::modal_blurred(window, 4.0)` |

Among the boxes of `parts::flex` such a box lies over the others, as in a browser. A change in time is that of any value: `keyframes::play` and
`keyframes::Tween`. A box without any of these words costs nothing more; without a graphics card a large blur does:
a plate of glass 400 × 300 takes about 5 ms and one of 1000 × 700 about 30, each time something changes under it.

## What is not here

A few things of CSS the renderer has nothing for, or can do only to what is known beforehand, and the kit says so instead
of drawing something near them:

| Not here | What there is |
|---|---|
| `mask-type: luminance`, `mask-repeat`, `mask-composite` | a mask is an element of your own: repeat it there; one `mask` inside another is their `intersect` |
| `font-feature-settings` | iced has no such words for a text; other figures are another font, `Fonts::numbers` |
| `vertical-align` of a picture among words | the picture beside the text, `flex` with `Items::Baseline` |
| `direction: rtl`, `writing-mode` | — |
| `float` | a grid, or `columns` |
| `grid-template-columns: subgrid` | the same `.columns(…)` of numbers in both grids, or a [`table`](https://docs.rs/lumora-kit/latest/lumora_kit/parts/table/) |
| a screen reader | parts have their roles and names (`Meaning`) for tests and tools; iced does not hand them to the system yet |

## Flex and grid

The feature `flex` of the kit (`lumora-kit = { version = "…", features = ["flex"] }`) brings boxes that
are laid out as a browser does it. Every box is a `<div>`: they stand in one another, and all of them are
laid out together. Where a box stands is compared with Chromium: on 141 pages written for it everything is
where the browser has it, and of 500 pages with rules picked by chance nine in ten are. What is not is listed
in the documentation of `parts::flex`.

```css
.bar   { display: flex; align-items: center; gap: 8px; flex-direction: column; }
.name  { flex: 1; max-width: 360px; }
.cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: 16px; }
@media (min-width: 640px) { .bar { flex-direction: row; } }
```

```rust,ignore
let bar = flex([item(logo), item(name).flex(1.0).max_width(360.0), item(save)])
    .align_items(Items::Center)
    .gap(8.0)
    .column()
    .at(query::SM, |bar| bar.row());
let cards = grid(cards)
    .columns([auto_fill([minmax(180.0, Track::Fr(1.0))])])
    .gap(16.0);
let page: Element<_> = block([bar, cards]).into();
```

| In CSS | In `parts::flex` |
|---|---|
| `<div>` with `display: flex / grid / block` | `flex([…])`, `grid([…])`, `block([…])`, one more with `.push(…)`; `item(element)` is any element of iced or of the kit in a box |
| `flex-direction`, `flex-wrap` | `.row()`, `.column()`, `.row_reverse()`, `.column_reverse()`; `.wrap()`, `.wrap_reverse()`, `.no_wrap()` |
| `flex: 1`; `flex-grow`, `flex-shrink`, `flex-basis` | `.flex(1.0)`; `.grow(1.0)`, `.shrink(0.0)`, `.basis(200.0)` |
| `gap`, `row-gap`, `column-gap` | `.gap(8.0)`, `.row_gap(8.0)`, `.column_gap(16.0)` |
| `justify-content`, `align-content`, `place-content` | `.justify_content(Content::SpaceBetween)`, `.align_content(…)`, `.place_content(…)` |
| `align-items`, `justify-items`, `place-items`; `align-self`, `justify-self`, `place-self` | `.align_items(Items::Baseline)`, `.justify_items(…)`, `.place_items(…)`; `.align_self(Items::End)`, `.justify_self(…)`, `.place_self(…)`. A picture or a canvas has no words to stand on: `.baseline(12.0)` says where its line is |
| `order`, `z-index` | `.order(1)`, `.z(1)`: among the boxes it stands with |
| `grid-template-columns: 200px 1fr`, `repeat(3, 1fr)`, `repeat(auto-fit, minmax(180px, 1fr))` | `.columns([Track::from(200.0), Track::Fr(1.0)])`, `[repeat(3, [Track::Fr(1.0)])]`, `[auto_fit([minmax(180.0, Track::Fr(1.0))])]`, `auto_fill` too; `.rows(…)` the same |
| the same with columns as wide as the longest of the names in them, which a style sheet cannot say: `repeat(auto-fill, minmax(max-content, 1fr))` is no rule there | `.columns([auto_fill([minmax(Track::MaxContent, Track::Fr(1.0))])])` |
| how many columns there are now: `getComputedStyle(grid).gridTemplateColumns.split(" ").length` | `.on_columns(Message::Columns)`, told at first and when it changes; before the layout, for columns of a least width — `query::columns(room, 180.0, 16.0)` |
| `grid-auto-rows`, `grid-auto-columns`, `grid-auto-flow: column dense` | `.auto_rows(…)`, `.auto_columns(…)`, `.auto_flow(Flow::ColumnDense)` |
| `grid-column: 1 / -1`, `span 2` | `.grid_column(line(1).to(-1))`, `.grid_column(span(2))`, `.grid_row(…)` |
| `grid-template-areas: "head head" "side body"`, `grid-area: head` | `.areas(["head head", "side body"])`, `.area("head")` |
| `width: 50%`, `calc(100% - 20px)`, `min-content`, `max-content`, `fit-content` | `.width(Len::Percent(50.0))`, `Len::Percent(100.0) - 20.0`, `Len::MinContent`, `Len::MaxContent`, `Len::FitContent` |
| `min-width`, `max-width`, `min-height`, `max-height`, `aspect-ratio` | `.min_width(…)`, `.max_width(…)`, `.min_height(…)`, `.max_height(…)`, `.aspect_ratio(16.0 / 9.0)` |
| `margin`, `margin: 0 auto`, `margin-left: auto`; `padding` | `.margin(8.0)`, `.margin_x(Len::Auto)`, `.margin_left(Len::Auto)`, `.margin_right(…)`; `.padding([8.0, 16.0])` |
| `position: relative / absolute`, `top`, `right`, `bottom`, `left`, `inset: 0` | `.relative()`, `.absolute()`, `.top(8.0)`, `.right(8.0)`, `.bottom(0.0)`, `.left(0.0)`, `.inset(0.0)`; back in the line — `.in_line()` |
| `display: none`, `overflow: hidden`, `pointer-events: none` | `.hide()` and `.show()`, `.clip()`, `.pass_through()` |
| `background`, `border`, `border-radius`, `box-shadow`, `outline`, `color` | `.background(…)`, `.border(Line::Solid, 1.0, …)`, `.side(At::Bottom, 1.0, …)`, `.radius(…)`, `.shadow(scale::SHADOW_MD)`, `.ring(…)`, `.color(…)` |
| `@media (min-width: 768px)`, `md:` | `.at(query::MD, \|it\| it.row())`; `@media (width < 768px)`, `max-md:` — `.under(query::MD, …)`. The steps are `query::SM` 640, `MD` 768, `LG` 1024, `XL` 1280, `XXL` 1536 |
| `@container`, another content for another width | the width in `.at` is that of the whole layout and not of the window, so it is `@container` already; for another content — `query::by_width(\|width\| …)` |

What is not as in a browser: a size is always that of the whole box (`box-sizing: border-box`); there is
no `float`; an element that fills its room by its own word
(`Length::Fill`) comes in as `flex: 1`. A whole page is in `examples/page.rs`.

## Which plate, which fade

Some parts look alike. What each is for:

| You have | Take |
|---|---|
| the ground of the whole window, under everything | `body::body(content)` |
| panels cut from one sheet of steel, wood or stone | a `cast::Cast` in `Palette::cast`; to change it, `body::preparing` |
| a list with small words on such a panel | `cast::veiled(content)` |
| a page of frosted glass over a picture, `backdrop-filter: blur()` on every panel | a `cast::Cast` with a `view` on its desk and behind its glass, `Palette::sheer` for what lies on the panels, `cast::laid(color)` for a ground of your own. Fit its words to `cast::spots(color)`; to work out the tones of the theme — `Recipe::ends_between`, `cast::film` |
| a film or a picture that stays bright while its panel dims | `scheme::scope(content).lit(radius)` |
| a panel of the window that can be the active one | `surface::panel(content, focus, options, …)` |
| a matte block of a page that is never active | `island::island(content)` |
| one thing on a panel: a sound, a choice, a row of an export | `card::card(content)` |
| a list that lies lower than the panel around it | `card::well(content)` |
| a dialog or a window over the window | `surface::modal(surface::dialog(title))`; bare: `surface::modal(surface::window(content))` |
| a plate over a picture or a film that lets it through | `glass::glass(content)` |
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
