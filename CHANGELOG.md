# Changelog

## 0.4.0 — 2027-01-02

Needs `lumora-iced` 0.14.2.

- Room between letters, `letter-spacing`: `tracking` of a `prose` text, of a `run` in it, of a `text::label` and of a
  `measure::Face`, so that "…" stands where the wider words end.
- `run("2").sub()` and `.sup()`: small letters under the line and over it. The lines of the text stay where they were, and
  a link among them, the number of a note, is pressed where it is seen.
- A shadow of letters, `text-shadow`: `shadow` of a `prose` text and of a `text::label`, with the layers a `frame` takes.
- `blend` of a `frame` and of every box of `flex`: how the box is laid on what is under it, `mix-blend-mode`, with the
  seventeen modes of `blend::Mode`. `isolate` keeps it inside of a box, `isolation: isolate`.
- `drop_shadow` of the same: a shadow by the shape of what is seen and not by the box, `filter: drop-shadow()`.
- `mask::fade`: edges that fade away, for a list that goes on or a line longer than its room.
- `mask::clip_path`: a part cut by a circle, an ellipse, a polygon, a smaller box or a path, `clip-path`. What is cut away
  is not pressed either. `mask::mask`: a part seen through any other element, `mask-image`.
- `ShadowColor::Own`: a layer of a shadow in a colour of your own.
- Ready themes, `themes::Theme`: Light, Paper, Mist, Sage, Dark, Harbor, Pine, Ember and Plum. `Theme::ALL` is the list
  for a settings page; `examples/themes.rs` is one window in all of them.
- `scheme::Seed`: a theme of your own from a few colours. The panel is enough; the window, the words and the accent are
  yours to say, and the hundred other colours are counted from them so that everything reads. Before, each was written by
  hand, and what was forgotten stayed the grey of the sample.
- `Palette::filled`: the colour of a switch that is on and of a bar that is done. A theme of a `Seed` gives them its
  accent; in the samples they are grey as before.
- `theme::window` paints the window in the colour that lies under the panels, `materials.base`. It was the ground of a
  field, and light panels were hardly seen on it.
- `testing::Theme` is `themes::Theme`, so a test can be drawn in any ready theme. `testing::SAMPLES` are the two it had,
  `testing::palette(theme)` is a palette in the font of the tests.
- `oklch::seen` and `oklch::unseen`: lightness as the eye takes it, where a step near black is as large as one near white.
- `columns`: a text in columns of a width or of a number, even and with a line between them (`columns`, `column-rule`).
  A heading stays with its text, and no line of a paragraph is left alone.
- `Prose::hyphens`: words broken at the ends of the lines, where a function of the application says so. A soft hyphen in the
  words (`&shy;`) is enough too; it was a break without a hyphen before.
- `Bar::snap` and `Bar::snap_near`: a view that comes to rest at the things in it (`scroll-snap-type`, `mandatory` and
  `proximity`), at their start, middle or end. A notch of the wheel goes to the next one.
- `focus_within` of a `frame` and of every box of `flex`: another look while a part inside has the focus.
- A text with `.align(Alignment::Center)` or `Right` stands there in its room. Only its lines were aligned to each other, and
  all of them stood at the left.
- The lines of a text are a whole number of pixels high, so they are equally far from each other.
- `grid`: columns as wide as the longest of what is in them, `auto_fill([minmax(Track::MaxContent, Track::Fr(1.0))])`. As
  many stand as fit with every name whole, and a single one is no wider than the grid. Before, such columns were one.
- `Div::on_columns` tells how many columns stand in a grid, at first and when it changes: the arrow down goes so many
  boxes on. `query::columns` counts those of a least width before the layout.
- A `word` and a `chip` take all the room with `.width(Length::Fill)`, the word in the middle: a button as wide as its
  cell. A number is a least width as before.
- `segment::tabs(…).wide()`: tabs that share the room equally.
- `Fold::on_shut`: a fold says that its body has gone, as `transitionend` does. What waits for an empty place, such as a
  cell that was as wide as its grid, goes back then and not under a body that still folds.
- An element that fills the width of its box is laid out once or twice instead of three or four times. A window with a
  grid of 300 rows is laid out in a quarter less time, and stands where it stood.

## 0.3.0 — 2027-01-01

The kit stands on [`lumora-iced`](https://crates.io/crates/lumora-iced) now, a fork of iced 0.14, and no longer on iced
itself. What changes for a program:

- In `Cargo.toml`: `iced = { package = "lumora-iced", version = "0.14" }`, and `iced_test` in the same way with
  `lumora-iced-test`. In the code it is `iced` as before.
- `parts::glass`, `surface::modal_blurred` and the words `opacity`, `filter`, `backdrop`, `rotate`, `scale`, `translate`,
  `transform` and `origin` of `frame` and `flex` are always there. The feature `lumora-iced` is gone.
- `clip` always cuts by the round corners.
- `testing::golden::References::over` is gone: one kit has one set of reference frames.

And what is new:

- Panels of frosted glass over a picture. A `cast::Cast` whose desk has a `view` is painted as large as the window, so
  the picture is sharp around the panels; the same picture out of focus is in the glass of its slab.
- `Palette::sheer`: a display, a card, a tray and a field are glass too and let the panel through. Their colours are said
  as before. `cast::laid` gives the film for a ground that an application paints itself, `cast::spots` the colours its
  words have to read on, `cast::film` the film alone.
- What covers something stays whole there: a layer of `layer::over` lets nothing through, and a chip that is on keeps its
  plate. Over a desk with a picture `surface::risen` is a plate as the panels are.
- A sample of such a look (`cast::sample`) shows the picture small, so that it is known there.
- Nothing changes in a look that is not `sheer` and has no `view`.
- A menu with nothing in it does not open: it was an empty strip. The press goes on to what lies behind, and a menu that
  has lost all its rows while it was open closes. Rows that come in answer to the press, with `on_open` or a message of
  the content, are waited for. A submenu with nothing in it is drawn as what cannot be used.

## 0.2.2 — 2027-01-01

- The feature `lumora-iced`, for a program that takes [`lumora-iced`](https://crates.io/crates/lumora-iced), a fork of iced
  that can draw a part of a window into a picture, through `[patch.crates-io]`. On iced itself nothing changes.
- With it `frame` and every box of `flex` have `opacity`, `filter`, `backdrop`, `rotate`, `scale`, `translate`,
  `transform` and `origin`, done to the box with all that is in it, as in a browser; what is turned is pressed where it is
  seen. `clip` cuts by the round corners.
- `glass`: a plate of frosted glass whose words are read over anything.
- `surface::modal_blurred`: a window over a page that is out of focus.
- The kit builds with Rust 1.88 again, as it says. 0.2.0 and 0.2.1 asked for 1.95.
- `clip` of a `frame` and of a box of `flex` cuts inside the line around it and not over it.

## 0.2.1 — 2027-01-01

- `glide`: a notch of the wheel brings a view over in a few frames instead of a jump (`scroll-behavior: smooth`).
  `glide::allow` turns it on for the window, and then everything in a `scrollbar` glides; `glide::Glide` does the same
  for a canvas that scrolls its own content. A touchpad is as before, and so is a window with reduced motion.
- What is switched off looks so in every part. `ChoiceCard::disabled` and `SwatchPick::disabled` are new: the part is at
  half strength, with all that is in it, and takes no press. A chip of `link`, a field of `name_field::live` without
  `on_input` and an open `tab` that is `disabled` fade too; they looked as they do at rest. The open tab that only has no
  action stays bright: there is nowhere to go from it.

## 0.2.0 — 2026-12-31

The kit goes on to be everything CSS and the forms of HTML have, for any program. What it still has not is told in the
[table from CSS](https://github.com/Almanakh/lumora-kit/blob/main/FROM_CSS.md#what-is-not-here).

An application written for 0.1 builds as it is. What will look or behave otherwise in it:

- A checkbox is square, to be told from a radio option before its word is read. The corner is in the scheme,
  `Options::check`; at `Radius::Control` the box is a circle, as in 0.1.
- The icons of the kit are drawn with one thinner line.
- The wheel stays with the list it scrolls until the mouse moves or presses, and no longer for half a second.
- A `slider`, a `knob` and a `fader` that are switched off, or have no `on_change`, are half of themselves and give no
  light. They looked as they do at rest.
- `surface::DOCK_H` and `surface::dock_strip_h` are deprecated: a panel at the bottom is `surface::risen` now.

New for any program:

- `radio`: a radio option, and `radio::group`, where one of several is chosen: one stop of Tab, the arrows choose.
- `Check::mixed`: a dash in the box, for one that stands for several of which some are on (`indeterminate`).
- `field`: `invalid` with a red edge, `hint` with words under it, `read_only`, `password` with `reveal`, `prefix` and
  `suffix`, `max_length`, `align_x` and a `name` for a reader of the window.
- `number_field`: a number that is typed or goes by steps, with the arrows at its right, Up, Down, Page Up and Page
  Down, and the wheel while it is edited. It says only numbers in its range.
- `text_area`: a field of several lines that may grow with its text.
- `popover`: a plate with any parts at the thing that opened it, by itself or held by the application. `Word::opens` is
  the look of a button for it.
- `date`: `Date`, `Month`, `Week` and `Time`, written and read as HTML does, and `Words`, how they are said in the
  language of the application.
- `calendar` for a day, `calendar::range` for a span over one or more months, `calendar::week` and `calendar::month`.
- `date_field`, `month_field`, `week_field` and `time_field`: typed, stepped with the keys, taken from a calendar.
- `Icon::CALENDAR`.
- `prose`: text to be read. `heading`, `paragraph`, `caption`, `list`, `numbered`, `quote`, `code_block` and `article`,
  which puts them one under another; `run` is a piece of a line: strong, marked, code, struck, small, a link. A text
  may be cut after some lines (`Prose::lines`) and chosen with the mouse and copied (`Prose::selectable`).
- `frame`: a box of your own with everything a `<div>` takes: `margin`, the least and the greatest size, `aspect_ratio`,
  a solid, dashed, dotted or double line around it or a line at one edge, an outline beyond it, a ground, a shadow.
- `flex`, a feature that is off by itself: `parts::flex` lays boxes out as a browser does it, by the rules of the crate
  Taffy. `flex`, `grid` and `block` take every property of `display: flex` and `display: grid`, percents and `calc`,
  `min-content` and its like, `position: absolute`, `z-index`, and other rules at other widths (`Div::at`). Where the
  boxes stand is compared with Chromium in the tests: on 141 pages written for it all of them are as in the browser, and
  of 400 pages with rules picked by chance 356 are. What the others have in them is told in the words of the module.
- `gradient`: `linear`, `radial` and `conic`, with places, sharp edges, hints, repeated, mixed in any space of `blend`.
  A gradient is the ground of any content (`behind`) or a picture.
- `filter`: the filters of CSS over a picture or a colour, one after another, `drop_shadow` of its shape too.
- `blend`: the seventeen blend modes for two colours or two pictures, and `mix`, which is `color-mix`.
- `keyframes`: a table of states with every word of `animation`, `play`, a view that runs through it by itself, and
  `Tween` for a value of your own. All four are compared with Chromium in the tests: 57 gradients point by point, 24
  filters, every blend mode, and 25 animations moment by moment. A blur is the exact bell curve, where a browser takes
  one near it.
- `cargo run --example effects`: a page of them.
- `sticky`: a heading that stays in view while its section is scrolled, or a foot, or a first column.
- `range_slider`: a slider with two thumbs, from and to.
- `multi_select`: several of a list, ticked one after another while it stays open.
- `combobox`: a field where any words may be typed, with suggestions under it.
- `color_picker` and its `panel`: saturation and brightness, hue, opacity, the code and colours at hand.
  `accent::from_hsv` and `accent::to_hsv` for the same in a program of your own.
- `file_field`: a key that asks for a file, its name, and a place for files dragged from another program; `file_drop`
  makes such a place of any part.
- `toast` and `toasts`: words in a corner that go by themselves. Their time stands while the mouse or the
  keyboard is on them, a button on one closes it, and of many the first few are seen and the rest wait.
- `alert`: the same words as a plate of the page, with a tone, a text, buttons and a cross.
- `breadcrumbs`, `pagination` and `stepper`: the way to a page, the pages of a list, the steps of a job.
- `tree`: rows that open into more rows. The rows of a shut branch are not built. With the keyboard on it is one stop of
  Tab, the arrows go over the rows and open and shut the branches; `pagination` is one too, and they go over the pages.
- `progress`, known or not (`:indeterminate`), and `skeleton`, a stand-in for what is on its way.
- `avatar`: a picture or letters in the colour of the name, a dot, and `avatar::group`.
- Icons `INFO`, `DONE`, `WARNING` and `FAILED`; the roles `Alert`, `Link`, `Navigation`, `ProgressBar`, `Image`, `Tree`
  and `TreeItem` of `Meaning`.
- `cargo run --example files`: a window with all of these.
- `query::by_width`: another content for another width of its room (`@container`), and the widths where a layout is
  usually changed, `query::SM` to `query::XXL`.
- `cargo run --example page --features flex`: a page that goes into another order as the window gets narrower.
- The keyboard of a whole window, off until it is asked for: `focus::keyboard` round the root of the view. Tab goes over
  everything the mouse can press, Enter and Space press it, Esc closes what is open, and a dialog keeps the focus inside
  and gives it back. `focus::scope` is the same for a layer of your own, `focus::AUTOFOCUS` the part it begins with. An
  application that moves the focus itself sees the chain it had.
- Keys for the parts that had none: the arrows, Home, End, Page Up and Page Down in a calendar and its months, Alt and Down
  to open the calendar of a date, the arrows in `multi_select` and over the square of `color_picker`, Enter and Space for a
  `popover` and a menu under a button.
- `Contrast::More` is followed: words of the look keep 7 : 1, icons 4.5 : 1, the lines 3 : 1, and what is told from the panel
  by its fill alone gets a line round it. Nothing changes where the system asks for nothing.
- `Prefers::zoom`: how much larger a window is for the text size of the system.
- `FormRow::required` marks a value that must be given; `FormRow::stacked` puts the name over the control.
- Icons `EYE` and `EYE_OFF`.
- `Meaning::mixed` and `Meaning::invalid`: the two states for a reader of the window.
- `cargo run --example forms` and `--example event`: two whole forms of these parts.

And the rest:

- `drop_place`: a place for what is dragged with the mouse. It waits in a dashed outline, and under the mouse the
  outline closes into the line of the selection; what a drop takes the place of is lit whole. `drop_place::gap` is
  the line between two rows, and `drop_place::on_canvas` draws the same on a canvas, seen over a block of any colour.
  `GhostLine::Chosen` is that line for an outline of your own.
- `menu::context_later`, `SoundHead::menu_later`, `Device::menu_later`: a menu of the right button whose entries are
  made when it opens. A list with a long menu at every row paid for all of them in every frame.
- `plot`: its words are whole when more of it comes in sight, a panel that opens; before, on a graphics card, they
  stayed cut by the place they were first seen in.
- `Scope::lit`: a film or a picture keeps its own light when the panel it is in goes dimmer because another panel is
  in use.
- A row with `on_down` gives the release that ends a drag to the place under the mouse; before, the row took it
  and no place heard the drop.
- `Knob::steps` and `Fader::steps`: a value with positions. A notch of the wheel goes to the next position; before,
  a step of 2 % was rounded back by an application with fewer than 26 of them, and the knob stood still.
- `Knob::notch`: a mark on the track of a plain knob, whose arc still goes from the start; `Knob::catch` lets a drag
  stand on it. `Knob::step_by`: the application's own step for the wheel and the keys, for a value whose steps are not
  even along the track. `Knob::value_text`: the value as words for a reader of the window, with no number above the
  knob, for a place where the number stands beside it.
- `badge::Dot::hollow`: a dot empty inside, for a state that is off or away. It takes the room of the full one.
- `sound_head::named` and `SoundHead::strip`: a head without an icon, with the colour of the sound as a thin strip
  before its name; `sound_head::strip` is that strip alone, for a row of the sound.
  `cast::plain`: the same on the sample of a look.
- `SoundHead::aside`: keys at the right end of a head, after `‹ ›`; the name gives them the room.
- `knobs::knob_columns`: the main knobs of a panel on the four columns of a `knob_grid`, however few they are, so that
  they stand right over the grid that opens under them and in line with those of the panels above and below.
- `plot` for a picture of several things: `Mark` gives a point a colour and a number of its own (round, square,
  hollow, chosen), `Handle::on_wheel` and `Handle::on_double` hear the wheel and a double click over it,
  `Line::ink` gives a line its colour, `Plot::tick` and `Plot::top` put the words of the scale in the upper row.
- `plot` for a picture with its scale and what it is compared with: `Line::dashed`, `Line::dotted` and `Line::stems`;
  `Line::named` puts the name of a line where it is read with no other, or in a gap of the line itself;
  `Plot::level` is a hairline with words in a column the lines do not enter, `Plot::guide` a dashed line with its value
  at its top, `Plot::head` a row for the words alone. `Plot::rule` may be called many times, for a hairline each.
  `Plot::disabled` draws the picture of what is switched off: as dim as its knobs and with no light.
- The wheel stays with the list it scrolls until the mouse moves or presses, not for half a second: a knob that
  slid under a still mouse no longer takes it after a pause. `wheel::mouse` tells where the mouse is (`scrollbar`
  tells its own), `wheel::view_at_its_end` keeps the wheel at the end of a list.
- Icons are drawn with one line: a pixel and a half at 100 and 125 % and two from 150 to 200 %; it was two and three.
  The outer edge of a line is on the pixels and the half falls inside the icon, so a level line, a circle and a cross
  are equally strong. The kit's own icons are redrawn for it, with a clear pixel between their strokes.
- `fold::Head::lead`: the left field of a head, for a list whose rows start nearer to its edge; `fold::head_room_with`
  is the room for the words of such a head.
- An icon that mirrors itself about a line in its middle, as a plus does, stays so at every scale. So does one with no
  line there: the point of a star, a dot or a circle on the middle stays on the middle, and both sides are drawn alike.
- An icon whose middle line is an odd number of pixels wide stands in the middle of its place at 125 and 150 %:
  it could be a pixel off.
- `testing`: a sample brings the bold weight of its font, which iced has not: strong words were drawn in a font of the
  machine, and a frame differed from one to another. `LUMORA_KIT_FONTS=own` in the environment of the tests takes the
  fonts of the system away, and stops a test that measures a word in a font that is not loaded. The kit's own tests
  always run so.
- `cargo test` of the crate on its own builds on Linux.
- `status_line`: the last line of a window with words at the left, tabs at a place of their own, a message in the
  middle and keys at the right. Parts leave a narrow one in the order the application gives (`status_line::item`);
  one that may leave and shorten ends in «…» first and goes when nothing but the «…» would be left.
- `surface::risen`: a panel that opens upward from that line, on one ground with it. In a scheme without colours
  for the places the chosen row of a list on that ground (`Place::Desk`) is seen even where the panel's is not.
- `canvas::minimap`: a scroll bar for the upper edge of a canvas that opens into a map of the whole content under
  a mouse that stays on it. `scrollbar::on_canvas::Scroll` is the way from the content to a thumb and back.
- `marker::Marker::bound`: the end of what is edited, seen among the lines of a scale, with a line through the
  content.
- `Slider::on_default`: a message a double click and Home say in place of the default value, for a slider that stands
  for several values at once.
- `surface::panel_over`: a side panel over the window casts the shadow of a menu in every scheme, not of a dialog:
  the words of the last line beside it stay readable.
- A slider on a scale of colours (`Slider::track`) is half of itself when it is disabled; it shone as a live one.
- `reach::tall`: a small part takes the mouse in a taller place than its plate.
- A message of `status::said_fit` and `status::said_tailed` stands in the middle of the line down too; it stood at
  the top.

## 0.1.0 — 2026-12-28

The first release, for iced 0.14 and `lumora-fx` 0.3.

- **Parts**: buttons with a word or an icon, checkboxes, switches, segments, chips, tabs, selects, fields, a
  command palette, sliders, knobs, faders, a curve with points to drag, meters, readouts, badges, spinners,
  menus, dialogs, floating windows, lists, tables, forms, folds, cards and panels. Every one that takes the mouse
  has its states: hover, pressed, focus, disabled and, where it can be on, checked.
- **The look as data**: `scheme::Palette` and `scheme::Options` build a `Look`, set for the window or for a part
  of it (`scheme::scope`). A dark and a light sample.
- **One table of sizes** with the names of Tailwind, `standard::scale`.
- **States in OKLCH**: hover and press step the lightness of a colour and keep its hue.
- **Light and motion**: shadows, glow and lamps from `lumora-fx`, one clock for a window, smooth changes of
  colour, reduced motion.
- **A scene behind the window**, `light::world`: a picture of the application's own (`Scene`) in the gaps between the
  panels, or the ground the whole window lies on, with panels of glass.
- **For lists and layouts**: `lazy_list`, `reorder`, `query`, `slide`.
- **`testing`** (a feature): a window without a window, parts found by role and name, frozen clocks, frames
  against reference pictures.
- **`inspect`** (a feature): a plate over the window with the box, the role and the tokens of the part under the
  mouse.
- **Room to grow**: types with public fields and enums are `#[non_exhaustive]`, so a field or a variant added
  later breaks no application.
