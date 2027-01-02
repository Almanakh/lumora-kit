//! The kit's own catalog of parts: every part of the core with its specimens in all states. The
//! reference sheets of the crate (`golden/`) are drawn from it on the kit's samples; a part without
//! a row here turns `every_part_has_a_row` red. The words in the specimens are the tests' own: the
//! kit itself has none.

#![allow(
    clippy::disallowed_methods,
    reason = "specimens take sample colours, as an application would"
)]

use iced::widget::{column, container, row, text};
use iced::{Color, Element, Length, Size, Theme};

use crate::icon::Icon as Glyph;
use crate::parts::{self, *};
use crate::state::{self, Tone};

/// The height of a tall meter, as in a master strip.
const MASTER_METER_H: f32 = 80.0;
use crate::scheme as look;
use crate::theme;
use crate::*;

/// One specimen: a part in one state. `row` — which part of a group, `state` — the column.
pub struct Specimen {
    pub row: &'static str,
    pub state: String,
    pub view: Element<'static, ()>,
}

/// Colours the specimens light with (a lit cell, a knob arc), set as the catalog's own variables:
/// the kit has no colours of meaning for them, so its tests use the application mechanism too.
pub const DEMO: [look::AppToken; 5] = [
    look::AppToken::surface("demo-1"),
    look::AppToken::surface("demo-2"),
    look::AppToken::surface("demo-3"),
    look::AppToken::surface("demo-4"),
    look::AppToken::surface("demo-5"),
];

#[allow(
    clippy::disallowed_methods,
    reason = "the catalog's own colours are data of its palette"
)]
pub(crate) const DEMO_DARK: [iced::Color; 5] = [
    iced::Color::from_rgb8(0xc6, 0xd4, 0x7e),
    iced::Color::from_rgb8(0x5f, 0xc9, 0xe0),
    iced::Color::from_rgb8(0xb9, 0x96, 0xf0),
    iced::Color::from_rgb8(0xf0, 0x8f, 0xb4),
    iced::Color::from_rgb8(0x9f, 0xb0, 0xcc),
];

#[allow(
    clippy::disallowed_methods,
    reason = "the catalog's own colours are data of its palette"
)]
pub(crate) const DEMO_LIGHT: [iced::Color; 5] = [
    iced::Color::from_rgb8(0x74, 0x85, 0x24),
    iced::Color::from_rgb8(0x14, 0x8c, 0xac),
    iced::Color::from_rgb8(0x80, 0x58, 0xce),
    iced::Color::from_rgb8(0xcc, 0x48, 0x80),
    iced::Color::from_rgb8(0x5c, 0x70, 0x94),
];

pub(crate) fn demo_colors(colours: [iced::Color; 5]) -> look::AppColors {
    let mut table = look::AppColors::EMPTY;
    for (token, colour) in DEMO.into_iter().zip(colours) {
        table = table.with(token, colour);
    }
    table
}

/// Demo colour `k` (cycling through five) of the current look; the dark one where the look was not
/// built from a test sample.
pub fn demo(k: usize) -> iced::Color {
    let k = k % DEMO.len();
    look::with(|look| look.app.get(DEMO[k]).unwrap_or(DEMO_DARK[k]))
}

/// A part for the catalog.
pub struct Part {
    /// The name of its file, `parts/<name>.rs`, when it has one.
    pub name: &'static str,
    /// The cell of a specimen on the sheet, logical pixels.
    pub cell: (f32, f32),
    /// What the sheet lies on.
    pub ground: Ground,
    pub specimens: fn() -> Vec<Specimen>,
}

/// The ground of a sheet: what the part lies on in a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ground {
    Panel,
    Base,
}

pub const CATALOG: &[Part] = &[
    Part {
        name: "island",
        cell: (172.0, 84.0),
        ground: Ground::Base,
        specimens: island,
    },
    Part {
        name: "light",
        // At Glow 200 % the halo reaches about 40 px past the button edges.
        cell: (120.0, 112.0),
        ground: Ground::Base,
        specimens: light,
    },
    Part {
        name: "key",
        // A 30 button plus about 40 px of halo at Glow 200 %; the tray is 100 × 36.
        cell: (120.0, 112.0),
        ground: Ground::Base,
        specimens: keys,
    },
    Part {
        name: "keytray",
        cell: (120.0, 112.0),
        ground: Ground::Base,
        specimens: key_trays,
    },
    Part {
        name: "knob",
        // A 46 knob plus about 12 px of arc light at Glow 200 %.
        cell: (84.0, 84.0),
        ground: Ground::Base,
        specimens: knobs,
    },
    Part {
        name: "knobs",
        // A panel's width: a row of main knobs with their words, or a grid of two lines.
        cell: (340.0, 150.0),
        ground: Ground::Panel,
        specimens: knob_sets,
    },
    Part {
        name: "fader",
        // The square of a knob and the light around the value.
        cell: (84.0, 84.0),
        ground: Ground::Base,
        specimens: faders,
    },
    Part {
        name: "dials",
        // A panel's width: faders in a row, shared words above the cells, a sign, an empty place.
        cell: (340.0, 200.0),
        ground: Ground::Panel,
        specimens: dial_sets,
    },
    Part {
        name: "range_slider",
        cell: (180.0, 36.0),
        ground: Ground::Base,
        specimens: range_sliders,
    },
    Part {
        name: "slider",
        cell: (180.0, 36.0),
        ground: Ground::Base,
        specimens: sliders,
    },
    Part {
        name: "controls",
        cell: (112.0, 36.0),
        ground: Ground::Panel,
        specimens: controls,
    },
    Part {
        name: "controls_slider",
        cell: (152.0, 32.0),
        ground: Ground::Panel,
        specimens: control_sliders,
    },
    Part {
        name: "controls_progress",
        cell: (152.0, 28.0),
        ground: Ground::Panel,
        specimens: control_progress,
    },
    Part {
        name: "name_field",
        cell: (132.0, 40.0),
        ground: Ground::Panel,
        specimens: name_fields,
    },
    Part {
        name: "link",
        cell: (96.0, 36.0),
        ground: Ground::Panel,
        specimens: links,
    },
    Part {
        name: "calm",
        cell: (232.0, 48.0),
        ground: Ground::Panel,
        specimens: calms,
    },
    Part {
        name: "card",
        cell: (232.0, 64.0),
        ground: Ground::Panel,
        specimens: cards,
    },
    Part {
        name: "check",
        cell: (148.0, 32.0),
        ground: Ground::Panel,
        specimens: checks,
    },
    Part {
        name: "radio",
        cell: (148.0, 32.0),
        ground: Ground::Panel,
        specimens: radios,
    },
    Part {
        name: "radio_group",
        // Three options one under another under their caption, or in one line.
        cell: (240.0, 104.0),
        ground: Ground::Panel,
        specimens: radio_groups,
    },
    Part {
        name: "field",
        // A field with words under it, on two lines at the most.
        cell: (216.0, 88.0),
        ground: Ground::Panel,
        specimens: fields,
    },
    Part {
        name: "number_field",
        cell: (156.0, 72.0),
        ground: Ground::Panel,
        specimens: number_fields,
    },
    Part {
        name: "calendar",
        // A page with the numbers of its weeks.
        cell: (256.0, 256.0),
        ground: Ground::Panel,
        specimens: calendars,
    },
    Part {
        name: "date_field",
        // A field with words under it.
        cell: (156.0, 72.0),
        ground: Ground::Panel,
        specimens: date_fields,
    },
    Part {
        name: "popover",
        // The button and the plate under it.
        cell: (240.0, 120.0),
        ground: Ground::Panel,
        specimens: popovers,
    },
    Part {
        name: "multi_select",
        // The plate and the list under it.
        cell: (184.0, 200.0),
        ground: Ground::Panel,
        specimens: multi_selects,
    },
    Part {
        name: "combobox",
        // The field and its suggestions.
        cell: (184.0, 120.0),
        ground: Ground::Panel,
        specimens: comboboxes,
    },
    Part {
        name: "color_picker",
        // The panel, with everything it may have.
        cell: (220.0, 264.0),
        ground: Ground::Panel,
        specimens: color_pickers,
    },
    Part {
        name: "file_field",
        // A field with words under it.
        cell: (264.0, 72.0),
        ground: Ground::Panel,
        specimens: file_fields,
    },
    Part {
        name: "text_area",
        // Four rows and words under them.
        cell: (232.0, 112.0),
        ground: Ground::Panel,
        specimens: text_areas,
    },
    Part {
        name: "prose",
        // A paragraph of four lines, a list of three.
        cell: (264.0, 132.0),
        ground: Ground::Panel,
        specimens: proses,
    },
    Part {
        name: "columns",
        // A paragraph and a list in two columns, or three.
        cell: (360.0, 152.0),
        ground: Ground::Panel,
        specimens: columns_of_text,
    },
    Part {
        name: "frame",
        // A box with a shadow around it.
        cell: (152.0, 104.0),
        ground: Ground::Panel,
        specimens: frames,
    },
    Part {
        // What is done to a box and all that is in it.
        name: "effects",
        cell: (152.0, 88.0),
        ground: Ground::Panel,
        specimens: effects,
    },
    Part {
        // A box laid on what is under it in another way than over it.
        name: "blends",
        cell: (152.0, 104.0),
        ground: Ground::Panel,
        specimens: blends,
    },
    Part {
        // A part of which only a piece is seen.
        name: "mask",
        cell: (152.0, 104.0),
        ground: Ground::Panel,
        specimens: masks,
    },
    Part {
        name: "glass",
        // A plate over stripes of colour that go on beside it.
        cell: (184.0, 120.0),
        ground: Ground::Panel,
        specimens: glasses,
    },
    #[cfg(feature = "flex")]
    Part {
        name: "flex",
        // Three tiles in a row with room to share, two rows of them.
        cell: (184.0, 112.0),
        ground: Ground::Panel,
        specimens: flexes,
    },
    Part {
        name: "sticky",
        // A list of four rows, seen in part.
        cell: (144.0, 120.0),
        ground: Ground::Panel,
        specimens: stickies,
    },
    Part {
        name: "chevron",
        cell: (48.0, 32.0),
        ground: Ground::Panel,
        specimens: chevrons,
    },
    Part {
        name: "scrollbar",
        cell: (64.0, 84.0),
        ground: Ground::Panel,
        specimens: scrollbars,
    },
    Part {
        name: "drop_place",
        // A row of a list as a place for a drop, the gap between two, and the same on a canvas.
        cell: (150.0, 48.0),
        ground: Ground::Panel,
        specimens: drop_places,
    },
    Part {
        name: "sash",
        // A sash between two panels: at rest (only the gap), hovered, dragged.
        cell: (120.0, 48.0),
        ground: Ground::Base,
        specimens: sashes,
    },
    Part {
        name: "plot",
        // A screen of 240 × 96 with lines and points.
        cell: (240.0, 96.0),
        ground: Ground::Panel,
        specimens: plots,
    },
    Part {
        name: "side_key",
        // The keys of the panels at the sides of a window: rest, hover, pressed.
        cell: (96.0, 116.0),
        ground: Ground::Panel,
        specimens: side_keys,
    },
    Part {
        name: "hover",
        // A name in its hover area: rest, hover, pressed, no action.
        cell: (110.0, 32.0),
        ground: Ground::Panel,
        specimens: hover_areas,
    },
    Part {
        name: "marker",
        // A marker on a scale in a strip of 24 (family 1).
        cell: (120.0, 40.0),
        ground: Ground::Panel,
        specimens: markers,
    },
    Part {
        name: "minimap",
        // A scroll bar over the content that opens into a map of it.
        cell: (240.0, 44.0),
        ground: Ground::Panel,
        specimens: minimaps,
    },
    Part {
        name: "lamp",
        // A flat dot of 10 in its square of 20.
        cell: (48.0, 32.0),
        ground: Ground::Panel,
        specimens: lamps,
    },
    Part {
        name: "more",
        // A quiet line under a panel's controls.
        cell: (200.0, 32.0),
        ground: Ground::Panel,
        specimens: more_lines,
    },
    Part {
        name: "device",
        // A panel's width; all of a device: its head, a grid of two lines and "Less".
        cell: (320.0, 230.0),
        ground: Ground::Panel,
        specimens: devices,
    },
    Part {
        name: "sound_head",
        // A panel's width; a tile of 32 and two lines.
        cell: (320.0, 56.0),
        ground: Ground::Panel,
        specimens: sound_heads,
    },
    Part {
        name: "palette",
        // The palette window over a scrim: one list of found rows, and groups in two columns.
        cell: (700.0, 400.0),
        ground: Ground::Base,
        specimens: palettes,
    },
    Part {
        name: "spinner",
        // A row spinner and a busy line, stopped at known places.
        cell: (150.0, 28.0),
        ground: Ground::Panel,
        specimens: spinners,
    },
    Part {
        name: "meter",
        // A 25 × 26 bar and the 20 × 80 Master meter; the light stays inside the bars.
        cell: (60.0, 100.0),
        ground: Ground::Base,
        specimens: meters,
    },
    Part {
        name: "readout",
        // The BAR · BEAT, RATE and TIME readouts (38 high) with room at the sides.
        cell: (340.0, 52.0),
        ground: Ground::Base,
        specimens: readouts,
    },
    Part {
        name: "top_bar",
        // The top bar as one body: a bar 40 high and 900 wide, and the halo of lit keys at
        // Glow 200 % above and below.
        cell: (TOP_BAR_W + 16.0, 72.0),
        ground: Ground::Base,
        specimens: top_bars,
    },
    Part {
        name: "tool_group",
        // Editor header groups with a quiet caption: a row of four groups and the halo of lit
        // keys at Glow 200 % above and below.
        cell: (TOOL_GROUP_W + 16.0, 64.0),
        ground: Ground::Base,
        specimens: tool_groups,
    },
    Part {
        name: "surface",
        // A 140 × 64 surface plus room for shadow and glow.
        cell: (196.0, 112.0),
        ground: Ground::Base,
        specimens: surfaces,
    },
    Part {
        name: "screen",
        // A plate of 200 × 88 with a screen or two in it.
        cell: (232.0, 104.0),
        ground: Ground::Base,
        specimens: screens,
    },
    Part {
        name: "tray",
        cell: (172.0, 44.0),
        ground: Ground::Base,
        specimens: tray,
    },
    Part {
        name: "sample",
        cell: (120.0, 80.0),
        ground: Ground::Panel,
        specimens: samples,
    },
    Part {
        name: "choice_card",
        cell: (192.0, 60.0),
        ground: Ground::Panel,
        specimens: choice_cards,
    },
    Part {
        name: "chips",
        cell: (130.0, 40.0),
        ground: Ground::Panel,
        specimens: choice_chips,
    },
    Part {
        name: "tab",
        cell: (150.0, 40.0),
        ground: Ground::Panel,
        specimens: tab_parts,
    },
    Part {
        name: "segment",
        cell: (320.0, 44.0),
        ground: Ground::Panel,
        specimens: segments,
    },
    Part {
        name: "word",
        cell: (150.0, 40.0),
        ground: Ground::Panel,
        specimens: word_buttons,
    },
    Part {
        name: "swatch_pick",
        // Wider than a specimen with its ring by 8: the sheet squeezes the last column by that much.
        cell: (52.0, 40.0),
        ground: Ground::Panel,
        specimens: swatch_picks,
    },
    Part {
        name: "menu",
        // An open box of 200 with room for a submenu beside it and for a long list under its caption.
        cell: (424.0, 296.0),
        ground: Ground::Panel,
        specimens: menus,
    },
    Part {
        name: "select",
        // A closed list of 176 under its caption, and the open ones with their menus under them.
        cell: (248.0, 168.0),
        ground: Ground::Panel,
        specimens: selects,
    },
    Part {
        name: "list_row",
        // A row of 240 under its caption.
        cell: (264.0, 56.0),
        ground: Ground::Panel,
        specimens: list_rows,
    },
    Part {
        name: "badge",
        // A state line of 184 under its caption.
        cell: (208.0, 64.0),
        ground: Ground::Panel,
        specimens: badges,
    },
    Part {
        name: "dialog",
        // A dialog of 320 with room for its shadow, under its caption.
        cell: (376.0, 248.0),
        ground: Ground::Base,
        specimens: dialogs,
    },
    Part {
        name: "float",
        // A place of a program with a window over it, held by its right bottom corner.
        cell: (288.0, 192.0),
        ground: Ground::Panel,
        specimens: floats,
    },
    Part {
        name: "form_row",
        // A name of 150 and a list of 176, with a note under them.
        cell: (384.0, 96.0),
        ground: Ground::Panel,
        specimens: form_rows,
    },
    Part {
        name: "fold",
        // A head of 24 and a body of three lines, or three folds being reordered.
        cell: (280.0, 168.0),
        ground: Ground::Panel,
        specimens: folds,
    },
    Part {
        name: "divider",
        // Two lines of words with the divider between them.
        cell: (216.0, 80.0),
        ground: Ground::Panel,
        specimens: dividers,
    },
    Part {
        name: "section",
        // A section with its heading and a row under it; both levels together, as tall as seven rows.
        cell: (292.0, 168.0),
        ground: Ground::Panel,
        specimens: sections,
    },
    Part {
        name: "table",
        // A header and three rows (rest, under the mouse, chosen), 480 and 260 wide.
        cell: (500.0, 104.0),
        ground: Ground::Panel,
        specimens: tables,
    },
    Part {
        name: "status",
        // A one-point line and the window status strip.
        cell: (172.0, 25.0),
        ground: Ground::Base,
        specimens: status,
    },
    Part {
        name: "status_line",
        // The last line of a window, with room over it for the panel that rises from it.
        cell: (LINE_W, 84.0),
        ground: Ground::Panel,
        specimens: status_lines,
    },
    Part {
        name: "swatches",
        cell: (84.0, 42.0),
        ground: Ground::Base,
        specimens: swatches,
    },
    Part {
        name: "alert",
        // One line, and one with words under it, a button and a cross.
        cell: (340.0, 132.0),
        ground: Ground::Panel,
        specimens: alerts,
    },
    Part {
        name: "toast",
        // A page a corner of which the toasts stand in.
        cell: (380.0, 200.0),
        ground: Ground::Base,
        specimens: toasts,
    },
    Part {
        name: "breadcrumbs",
        cell: (400.0, 56.0),
        ground: Ground::Panel,
        specimens: crumbs,
    },
    Part {
        name: "pagination",
        cell: (320.0, 56.0),
        ground: Ground::Panel,
        specimens: pages,
    },
    Part {
        name: "stepper",
        // A form's width; upright, four steps with words under each.
        cell: (420.0, 176.0),
        ground: Ground::Panel,
        specimens: steppers,
    },
    Part {
        name: "progress",
        cell: (200.0, 44.0),
        ground: Ground::Panel,
        specimens: progresses,
    },
    Part {
        name: "skeleton",
        // The stand-in of a card: a picture and three lines.
        cell: (260.0, 84.0),
        ground: Ground::Panel,
        specimens: skeletons,
    },
    Part {
        name: "avatar",
        cell: (168.0, 80.0),
        ground: Ground::Panel,
        specimens: avatars,
    },
    Part {
        name: "tree",
        // Six rows, two levels in.
        cell: (240.0, 184.0),
        ground: Ground::Panel,
        specimens: trees,
    },
];

/// Island states: rest and focused; with a title and empty.
fn island() -> Vec<Specimen> {
    let mut all = Vec::new();
    for (row, titled) in [("Titled", true), ("Empty", false)] {
        for (state, focused) in [("rest", false), ("focus", true)] {
            let body: Element<'static, ()> = if titled {
                let (head, mono, t1, t3) = look::with(|look| {
                    (
                        look.fonts.head_strong,
                        look.fonts.mono,
                        look.materials.t1,
                        look.materials.t3,
                    )
                });
                column![
                    text("Documents")
                        .font(head)
                        .size(crate::standard::text(crate::standard::scale::TEXT_BASE))
                        .color(t1),
                    text("4 files")
                        .font(mono)
                        .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                        .color(t3),
                ]
                .spacing(4)
                .into()
            } else {
                text("").into()
            };
            all.push(Specimen {
                row,
                state: state.to_owned(),
                view: island::island_padded(body, focused, if titled { 12.0 } else { 0.0 }),
            });
        }
    }
    all
}

/// Light: a lit and a playing button, a lit step and its flash. They lie on an island (`raise`),
/// as in a window.
fn light() -> Vec<Specimen> {
    use Glyph;
    use parts::light::{on, playing, step};

    let raise = island_ground();
    let on_island = move |view: Element<'static, ()>| -> Element<'static, ()> {
        container(view)
            .center(Length::Fill)
            .style(move |_: &Theme| container::Style {
                background: raise.map(Into::into),
                ..container::Style::default()
            })
            .into()
    };
    let pad = Size::new(40.0, 34.0);
    vec![
        Specimen {
            row: "Key",
            state: "lit".to_owned(),
            view: on_island(on(Glyph::CHECK)),
        },
        Specimen {
            row: "Key",
            state: "playing / hit".to_owned(),
            view: on_island(playing(Glyph::CHEVRON_RIGHT)),
        },
        Specimen {
            row: "Step",
            state: "lit".to_owned(),
            view: on_island(step(pad, demo(0), false)),
        },
        Specimen {
            row: "Step",
            state: "playing / hit".to_owned(),
            view: on_island(step(pad, demo(1), true)),
        },
    ]
}

/// Key buttons: the states of the `KEY · STATES` sample (each in its own tray, as in the sample)
/// and the `TRAYS` trays. They lie on an island (`raise`).
fn keys() -> Vec<Specimen> {
    use Glyph;
    use parts::key::key;

    let raise = island_ground();
    let on_island = move |view: Element<'static, ()>| -> Element<'static, ()> {
        container(view)
            .center(Length::Fill)
            .style(move |_: &Theme| container::Style {
                background: raise.map(Into::into),
                ..container::Style::default()
            })
            .into()
    };
    let mut all = Vec::new();
    // A row per tone, a column per state: every tone in every state, off and on.
    for tone in Tone::ALL {
        for (state, pose) in poses(true) {
            let cap = key::<()>(Glyph::CHECK)
                .tone(tone)
                .checked(pose.checked())
                .on_press(())
                .status(pose.status());
            let cap: Element<'static, ()> = cap.into();
            all.push(Specimen {
                row: tone_row("Key", tone),
                state,
                view: on_island(tray::keys([cap])),
            });
        }
    }
    // The narrow arrow of a key with choices, beside it as in a window.
    for (state, pose) in poses(false) {
        let arrow = parts::key::arrow::<()>().status(pose.status());
        all.push(Specimen {
            row: "Key · with an arrow",
            state,
            view: on_island(tray::keys([
                key::<()>(Glyph::CHECK).on_press(()).into(),
                arrow.into(),
            ])),
        });
    }
    // Keyboard focus: the kit's ring as a layer on top, the resting look under it.
    all.push(Specimen {
        row: tone_row("Key", Tone::Neutral),
        state: "focus".to_owned(),
        view: on_island(tray::keys([key::<()>(Glyph::CHECK)
            .on_press(())
            .focused()
            .into()])),
    });
    all
}

/// The columns of a part's states: every [`Status`](state::Status), and with `checkable` the same
/// again switched on (`:checked`).
pub fn poses(checkable: bool) -> Vec<(String, state::Pseudo)> {
    let mut out = Vec::new();
    for checked in [false, true] {
        if checked && !checkable {
            break;
        }
        for status in state::Status::ALL {
            let name = match (checked, status) {
                (false, status) => status.name().to_owned(),
                (true, state::Status::Rest) => "checked".to_owned(),
                (true, status) => format!("checked + {}", status.name()),
            };
            out.push((name, state::Pseudo::new(status, checked)));
        }
    }
    out
}

/// The row of a part in tone `tone`: the part's name alone for the neutral one.
fn tone_row(part: &'static str, tone: Tone) -> &'static str {
    // Rows are static names; a part has few tones, so they are spelled out.
    match (part, tone) {
        (part, Tone::Neutral) => part,
        ("Key", Tone::Accent) => "Key · accent",
        ("Key", Tone::Live) => "Key · live",
        ("Key", Tone::Warning) => "Key · warning",
        ("Key", Tone::Danger) => "Key · danger",
        ("Word", Tone::Accent) => "Word · accent",
        ("Word", Tone::Live) => "Word · live",
        ("Word", Tone::Warning) => "Word · warning",
        ("Word", Tone::Danger) => "Word · danger",
        (part, _) => part,
    }
}

/// A key that is off.
const OFF: (bool, Tone) = (false, Tone::Neutral);
/// A key that is on.
const ON: (bool, Tone) = (true, Tone::Neutral);
/// A key that is on in the `Live` tone.
const LIVE: (bool, Tone) = (true, Tone::Live);
/// A key that is off in the `Danger` tone: its icon is red.
const RECORD: (bool, Tone) = (false, Tone::Danger);

/// Trays with keys: the `TRAYS` sample.
fn key_trays() -> Vec<Specimen> {
    use Glyph;
    use parts::key::key;

    let raise = island_ground();
    let group = move |keys: Vec<Element<'static, ()>>| -> Element<'static, ()> {
        container(tray::keys(keys))
            .center(Length::Fill)
            .style(move |_: &Theme| container::Style {
                background: raise.map(Into::into),
                ..container::Style::default()
            })
            .into()
    };
    // A key that is off, on, or on in a tone.
    let cap = |glyph: Glyph, (checked, tone): (bool, Tone)| -> Element<'static, ()> {
        key::<()>(glyph)
            .checked(checked)
            .tone(tone)
            .on_press(())
            .into()
    };
    vec![
        Specimen {
            row: "Tray",
            state: "top bar, playing".to_owned(),
            view: group(vec![
                cap(Glyph::CHEVRON_LEFT, OFF),
                cap(Glyph::CHEVRON_RIGHT, LIVE),
                cap(Glyph::CLOSE, RECORD),
            ]),
        },
        Specimen {
            row: "Tray",
            state: "loop · metronome".to_owned(),
            view: group(vec![cap(Glyph::CHECK, ON), cap(Glyph::CHEVRON_UP, OFF)]),
        },
        Specimen {
            row: "Tray",
            state: "part".to_owned(),
            view: group(vec![
                cap(Glyph::CHEVRON_RIGHT, OFF),
                cap(Glyph::CHECK, OFF),
                cap(Glyph::CLOSE, OFF),
            ]),
        },
    ]
}

fn knobs() -> Vec<Specimen> {
    use parts::knob::knob;

    let colour = demo(1);
    let mut out = Vec::new();
    let rows = [
        ("Knob", 0.62, 0.0, false),
        ("Knob · pan", 0.80, 0.5, false),
        ("Knob · small", 0.40, 0.0, true),
        // Where the value does nothing: a knob that stands there, and one below a zero that is not
        // in the middle (a gain from −60 to +12 dB).
        ("Knob · at zero", 0.5, 0.5, false),
        ("Knob · below zero", 0.6, 0.83, true),
    ];
    // With an action, as in a window, so the knob joins the Tab chain.
    let make = |value: f32, origin: f32, small: bool| {
        let mut one = knob::<()>(value, colour).on_change(|_| ()).origin(origin);
        if small {
            one = one.small();
        }
        one
    };
    for (row, value, origin, small) in rows {
        for (state, pose) in poses(false) {
            out.push(Specimen {
                row,
                state,
                view: on_island(make(value, origin, small).status(pose.status()).into()),
            });
        }
        out.push(Specimen {
            row,
            state: "focus".to_owned(),
            view: on_island(make(value, origin, small).focused().into()),
        });
    }
    // A place marked on a plain knob, the arc under it and short of it (a loudness and its 0 dB).
    for (state, value) in [("below", 0.6), ("on it", 0.79), ("above", 0.95)] {
        let one = knob::<()>(value, colour).on_change(|_| ()).notch(0.79);
        out.push(Specimen {
            row: "Knob · notch",
            state: state.to_owned(),
            view: on_island(one.small().into()),
        });
    }
    out
}

fn faders() -> Vec<Specimen> {
    use parts::fader::fader;

    let mut out = Vec::new();
    let rows = [
        ("Fader", Some(0.62), false),
        ("Fader · small", Some(0.40), true),
        ("Fader · at zero", Some(0.0), false),
        ("Fader · full", Some(1.0), true),
        // The value has not come yet: the bare track.
        ("Fader · unknown", None, false),
    ];
    let make = |value: Option<f32>, small: bool| {
        let one = fader::<()>(value, demo(1)).on_change(|_| ());
        if small { one.small() } else { one }
    };
    for (row, value, small) in rows {
        // Without a value nothing happens to it.
        let shown = if value.is_some() { 4 } else { 1 };
        for (state, pose) in poses(false).into_iter().take(shown) {
            out.push(Specimen {
                row,
                state,
                view: on_island(make(value, small).status(pose.status()).into()),
            });
        }
        if value.is_some() {
            out.push(Specimen {
                row,
                state: "focus".to_owned(),
                view: on_island(make(value, small).focused().into()),
            });
        }
    }
    out
}

fn range_sliders() -> Vec<Specimen> {
    use parts::range_slider::{RangeSlider, range_slider};
    let one = |low, high| range_slider::<()>(low, high, demo(1)).on_change(|_, _| ());
    let shown = |row, state: String, part: RangeSlider<'static, ()>| Specimen {
        row,
        state,
        view: on_island(container(Element::from(part)).width(150.0).into()),
    };
    let mut out: Vec<Specimen> = (poses(false).into_iter())
        .map(|(state, pose)| shown("Range", state, one(0.25, 0.7).status(pose.status())))
        .collect();
    out.push(shown("Range", "focus".to_owned(), one(0.25, 0.7).focused()));
    for (state, low, high) in [("whole", 0.0, 1.0), ("one point", 0.5, 0.5)] {
        out.push(shown("Ends", state.to_owned(), one(low, high)));
    }
    out
}

fn sliders() -> Vec<Specimen> {
    use parts::slider::slider;

    let colour = demo(1);
    let mut out = Vec::new();
    // With an action, as in a window, so the slider joins the Tab chain; "focus" is the ring around.
    for (row, value, bipolar) in [("Volume", 0.7, false), ("Pan", 0.3, true)] {
        let states = poses(false)
            .into_iter()
            .map(|(state, pose)| (state, Some(pose.status())))
            .chain([("focus".to_owned(), None)]);
        for (state, status) in states {
            let mut one = slider::<()>(value, colour).on_change(|_| ());
            if bipolar {
                one = one.bipolar();
            }
            let one = match status {
                Some(status) => one.status(status),
                None => one.focused(),
            };
            out.push(Specimen {
                row,
                state,
                view: on_island(
                    container(Element::from(one))
                        .width(Length::Fixed(150.0))
                        .into(),
                ),
            });
        }
    }
    // A track of colours (`slider::track`): the scale end to end, no fill — at its start and end.
    let stops =
        crate::scheme::with(|look| vec![look.colors.accent, look.colors.live, look.colors.danger]);
    for (state, value) in [("start", 0.0), ("end", 1.0), ("disabled", 0.5)] {
        out.push(Specimen {
            row: "Track",
            state: state.to_owned(),
            view: on_island(
                container(Element::from(
                    slider::<()>(value, colour)
                        .track(stops.clone())
                        .on_change(|_| ())
                        .disabled(state == "disabled"),
                ))
                .width(Length::Fixed(150.0))
                .into(),
            ),
        });
    }
    out
}

/// Switch states: every state, off and on (`checked`); a switch has no pressed look of its own, so
/// pressed shows as hover.
fn controls() -> Vec<Specimen> {
    use parts::controls::switch;
    let mut out = Vec::new();
    for (state, pose) in poses(true) {
        let view: Element<'static, ()> = switch(pose.checked())
            .on_toggle(|_| ())
            .status(pose.status())
            .into();
        out.push(Specimen {
            row: "Toggler",
            state,
            view: control_cell(view, 40.0),
        });
    }
    out
}

/// Slider: every state; disabled has no look of its own in iced, so it shows at rest.
fn control_sliders() -> Vec<Specimen> {
    use iced::widget::slider::Status;
    use parts::controls::slider;
    let mut out = Vec::new();
    for (state, pose) in poses(false) {
        let status = match pose.status() {
            state::Status::Hover => Status::Hovered,
            state::Status::Pressed => Status::Dragged,
            _ => Status::Active,
        };
        let one = slider(0.0..=1.0, 0.4, |_| ()).width(Length::Fill);
        // Disabled: the slider's own state, not the rest look.
        let view: Element<'static, ()> = if pose.status() == state::Status::Disabled {
            one.disabled(true).into()
        } else {
            one.style(move |theme, _| theme::fader(theme, status))
                .into()
        };
        out.push(Specimen {
            row: "Slider",
            state,
            view: control_cell(view, 120.0),
        });
    }
    out
}

/// Progress bar: 0, middle, full, in one column without states (it has none).
fn control_progress() -> Vec<Specimen> {
    use parts::controls::progress_bar;
    [
        ("Progress 0", 0.0),
        ("Progress 50", 0.5),
        ("Progress 100", 1.0),
    ]
    .into_iter()
    .map(|(row, value)| Specimen {
        row,
        state: "rest".to_owned(),
        view: control_cell(progress_bar(0.0..=1.0, value).into(), 120.0),
    })
    .collect()
}

/// In-place name field: `Live` has a selection-colored frame for the whole edit, `Field` is an
/// ordinary field; the content and key rules are the same.
fn name_fields() -> Vec<Specimen> {
    use iced::widget::text_input::Status;
    use parts::name_field;
    // Pressed on a field is editing under the mouse; "focus" is editing.
    let states: [(&str, Status); 5] = [
        ("rest", Status::Active),
        ("hover", Status::Hovered),
        ("pressed", Status::Focused { is_hovered: true }),
        ("disabled", Status::Disabled),
        ("focus", Status::Focused { is_hovered: false }),
    ];
    let mut out = Vec::new();
    for row in ["Live", "Field"] {
        for (state, status) in states {
            let field = name_field::input("Name", "Verse", "specimen", |_| (), ())
                .width(Length::Fill)
                .style(move |theme, _| match row {
                    "Live" => name_field::live(theme, status),
                    _ => theme::field(theme, status),
                });
            out.push(Specimen {
                row,
                state: state.to_owned(),
                view: control_cell(field.into(), 100.0),
            });
        }
    }
    // Renamed in place (`name_field::rename`), at the rows' size and a title's: just opened (the
    // name chosen), the caret in the middle, a long name scrolled to the caret at its end.
    const LONG: &str = "Verse before the second chorus, the slower take";
    for (row, title) in [("Rename", false), ("Rename · title", true)] {
        for (state, words, caret) in [
            ("edit · opened", "Verse", None),
            ("edit · caret", "Verse", Some(3)),
            ("edit · long", LONG, Some(LONG.len())),
        ] {
            let field = name_field::rename(words, "specimen", |_| (), (), ());
            let mut field = match caret {
                None => field.opened(),
                Some(chars) => field.caret(chars),
            };
            if title {
                field = field
                    .text_size(crate::standard::scale::TEXT_BASE)
                    .font(crate::theme::font_bold());
            }
            out.push(Specimen {
                row,
                state: state.to_owned(),
                view: control_cell(field.into(), 100.0),
            });
        }
    }
    out
}

/// Link, bare button and chip button: rest, hovered, pressed, disabled.
fn links() -> Vec<Specimen> {
    use iced::widget::button::Status;
    use parts::link::{bare, chip_style, link};
    let states: [(&str, Status); 4] = [
        ("rest", Status::Active),
        ("hover", Status::Hovered),
        ("pressed", Status::Pressed),
        ("disabled", Status::Disabled),
    ];
    let mut out = Vec::new();
    for row in ["Link", "Bare", "Chip"] {
        for (state, status) in states {
            let face: Element<'static, ()> = match row {
                "Link" => parts::link::words(
                    "Only here",
                    crate::standard::text(crate::standard::scale::TEXT_SM),
                    !matches!(status, Status::Disabled),
                ),
                "Bare" => text("◊")
                    .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                    .into(),
                _ => text("AI off")
                    .size(crate::standard::text(crate::standard::scale::TEXT_XS))
                    .into(),
            };
            let padding: iced::Padding = match row {
                "Link" => iced::Padding::ZERO,
                "Bare" => [1.0, 3.0].into(),
                _ => [1.0, 6.0].into(),
            };
            let view: Element<'static, ()> = iced::widget::button(face)
                .padding(padding)
                .style(move |theme, _| match row {
                    "Link" => link(theme, status),
                    "Bare" => bare(theme, status),
                    _ => chip_style(crate::state::Tone::Neutral)(theme, status),
                })
                .on_press(())
                .into();
            out.push(Specimen {
                row,
                state: state.to_owned(),
                view: container(view).center(Length::Fill).into(),
            });
        }
    }
    out
}

/// A calm trouble line: a line with words, one with words and an action, and a frame around any
/// content.
/// Card and well: the two plain plates a window lays its content on.
fn cards() -> Vec<Specimen> {
    let words = || text("Kick · kick_808.wav").size(crate::standard::scale::TEXT_SM);
    let cases: [(&'static str, Element<'static, ()>); 2] = [
        (
            "Card",
            parts::card::card(words())
                .padding(crate::standard::scale::SPACE_2)
                .width(Length::Fill)
                .into(),
        ),
        (
            "Well",
            parts::card::well(words())
                .padding(crate::standard::scale::SPACE_2)
                .width(Length::Fill)
                .into(),
        ),
    ];
    cases
        .into_iter()
        .map(|(row, view)| Specimen {
            row,
            state: "rest".to_owned(),
            view: container(container(view).width(Length::Fixed(200.0)))
                .center(Length::Fill)
                .into(),
        })
        .collect()
}

fn calms() -> Vec<Specimen> {
    use parts::calm;
    let cases: [(&'static str, Element<'static, ()>); 3] = [
        ("Line", calm::line("Sound card lost".to_owned(), None)),
        (
            "Line + action",
            calm::line("2 samples missing".to_owned(), Some(("Find…", ()))),
        ),
        (
            "Framed",
            calm::framed(
                text("Any content").size(crate::standard::text(crate::standard::scale::TEXT_SM)),
            ),
        ),
    ];
    cases
        .into_iter()
        .map(|(row, view)| Specimen {
            row,
            state: "rest".to_owned(),
            view: container(container(view).width(Length::Fixed(200.0)))
                .center(Length::Fill)
                .into(),
        })
        .collect()
}

fn checks() -> Vec<Specimen> {
    use parts::check::check;
    let mut out = Vec::new();
    for (state, pose) in poses(true) {
        out.push(Specimen {
            row: "Check",
            state,
            view: container(check(pose.checked(), "Check", |_| ()).status(pose.status()))
                .center_y(Length::Fill)
                .padding([0, 8])
                .into(),
        });
    }
    // Keyboard focus: a ring around the checkbox with its caption.
    out.push(Specimen {
        row: "Check",
        state: "focus".to_owned(),
        view: container(check(false, "Check", |_| ()).focused())
            .center_y(Length::Fill)
            .padding([0, 8])
            .into(),
    });
    // A box for several of which some are on: its own value does not show.
    for (state, pose) in poses(false) {
        out.push(Specimen {
            row: "Mixed",
            state,
            view: container(
                check(false, "Check", |_| ())
                    .mixed(true)
                    .status(pose.status()),
            )
            .center_y(Length::Fill)
            .padding([0, 8])
            .into(),
        });
    }
    out
}

/// A radio option in every state, with the keyboard focus too.
fn radios() -> Vec<Specimen> {
    use parts::radio::radio;
    let cell = |view: Element<'static, ()>| {
        container(view)
            .center_y(Length::Fill)
            .padding([0, 8])
            .into()
    };
    let mut out: Vec<Specimen> = poses(true)
        .into_iter()
        .map(|(state, pose)| Specimen {
            row: "Radio",
            state,
            view: cell(
                radio("Option", pose.checked(), ())
                    .status(pose.status())
                    .into(),
            ),
        })
        .collect();
    out.push(Specimen {
        row: "Radio",
        state: "focus".to_owned(),
        view: cell(radio("Option", true, ()).focused().into()),
    });
    out
}

/// Groups of options: one under another, in a line, switched off, reached with Tab.
fn radio_groups() -> Vec<Specimen> {
    use parts::radio::{Radio, group, radio};
    let options = |focused: bool| -> [Radio<'static, ()>; 3] {
        let chosen = radio("Every page", true, ());
        [
            if focused { chosen.focused() } else { chosen },
            radio("This page", false, ()),
            radio("Selection", false, ()).disabled(true),
        ]
    };
    vec![
        captioned("Group", "1", "one under another", group(options(false))),
        captioned("Group", "2", "keyboard focus", group(options(true))),
        captioned(
            "Group",
            "3",
            "disabled",
            group(options(false)).disabled(true),
        ),
        captioned("Group", "4", "across", group(options(false)).across()),
    ]
}

/// Fields of a form: what a value that will not do looks like, a password, a unit, a value that is
/// only read.
fn fields() -> Vec<Specimen> {
    use parts::field::{Field, field};
    use state::Status;
    let mail = |value: &'static str| field::<()>("name@example.org", value).on_input(|_| ());
    let mut out = Vec::new();
    let mut add = |row: &'static str, caption: &'static str, field: Field<'static, ()>| {
        let column = out
            .iter()
            .filter(|specimen: &&Specimen| specimen.row == row)
            .count();
        let state = ["1", "2", "3", "4", "5"][column];
        out.push(captioned(row, state, caption, field));
    };
    add(
        "Field",
        "rest",
        mail("ann@example.org").status(Status::Rest),
    );
    add(
        "Field",
        "hover",
        mail("ann@example.org").status(Status::Hover),
    );
    add("Field", "edited", mail("ann@example.org").focused());
    add("Field", "empty", mail("").status(Status::Rest));
    add("Field", "disabled", mail("ann@example.org").disabled(true));
    add(
        "Error",
        "words under it",
        mail("").hint("The bill goes to this address."),
    );
    add(
        "Error",
        "will not do",
        mail("ann@")
            .invalid(true)
            .hint("An address has a name after the @, such as example.org."),
    );
    add(
        "Error",
        "will not do, edited",
        mail("ann@")
            .invalid(true)
            .focused()
            .hint("No such address."),
    );
    add(
        "Error",
        "only read",
        mail("ann@example.org").read_only(true),
    );
    add(
        "Error",
        "with a clear key",
        field("Search", "paper")
            .on_input(|_| ())
            .leading(Glyph::SEARCH)
            .clear(()),
    );
    let secret = || {
        field("Password", "correct horse")
            .on_input(|_| ())
            .password()
    };
    add("Kinds", "password", secret());
    add("Kinds", "password, hidden", secret().reveal(false, ()));
    add("Kinds", "password, shown", secret().reveal(true, ()));
    add(
        "Kinds",
        "words before",
        field("", "example.org").on_input(|_| ()).prefix("https://"),
    );
    add(
        "Kinds",
        "a unit, at the right",
        field("", "72.5")
            .on_input(|_| ())
            .suffix("kg")
            .align_x(iced::alignment::Horizontal::Right),
    );
    out
}

/// Fields for a number: its arrows, a unit, a number at the end of its range, a number that will not do.
fn number_fields() -> Vec<Specimen> {
    use parts::number_field::number_field;
    use state::Status;
    let copies = |value: f64| number_field(value, |_| ()).range(1.0..=99.0);
    vec![
        captioned("Number", "1", "rest", copies(12.0).status(Status::Rest)),
        captioned("Number", "2", "hover", copies(12.0).status(Status::Hover)),
        captioned("Number", "3", "edited", copies(12.0).focused()),
        captioned("Number", "4", "disabled", copies(12.0).disabled(true)),
        captioned("Kinds", "1", "at the end", copies(99.0)),
        captioned(
            "Kinds",
            "2",
            "a unit, by halves",
            number_field(72.5, |_| ()).step(0.5).unit("kg"),
        ),
        captioned(
            "Kinds",
            "3",
            "a currency, no arrows",
            number_field(1250.0, |_| ()).decimals(2).prefix("€").plain(),
        ),
        captioned(
            "Kinds",
            "4",
            "will not do",
            copies(80.0).invalid(true).hint("60 are left."),
        ),
    ]
}

/// Every sheet has the same day today: a sheet drawn tomorrow is the same.
const DAY: &str = "2026-12-17";

#[allow(
    clippy::expect_used,
    reason = "the days are written here, in this file"
)]
fn day(words: &str) -> crate::date::Date {
    words.parse().expect("a date")
}

fn calendars() -> Vec<Specimen> {
    use crate::date::{Month, Words};
    use parts::calendar::{self, calendar};
    static WORDS: Words = Words::ENGLISH;
    let one = |value: Option<&str>| {
        calendar(&WORDS, value.map(day), |_| ())
            .today(day(DAY))
            .between(day("2024-03-10")..=day("2027-06-30"))
    };
    let span = Some((day("2026-12-09"), day("2026-12-22")));
    let stay = || calendar::range(&WORDS, span, |_, _| ()).today(day(DAY));
    vec![
        captioned("Day", "1", "chosen", one(Some("2026-12-24"))),
        captioned("Day", "2", "nothing chosen", one(None)),
        captioned(
            "Day",
            "3",
            "weekdays only",
            one(Some("2026-12-24")).allowed(|day| day.weekday().index() < 5),
        ),
        captioned(
            "Day",
            "4",
            "disabled",
            one(Some("2026-12-24")).disabled(true),
        ),
        captioned("Span", "1", "chosen", stay()),
        captioned(
            "Span",
            "2",
            "from the first end to the mouse",
            stay().still(0, Some(day("2026-12-15")), Some(day("2026-12-05"))),
        ),
        captioned(
            "Span",
            "3",
            "a week, its number",
            calendar::week(&WORDS, day("2026-12-17").week(), |_| ()).still(
                0,
                None,
                Some(day("2026-12-23")),
            ),
        ),
        captioned(
            "Far",
            "1",
            "months",
            one(Some("2026-12-24")).still(1, None, None),
        ),
        captioned(
            "Far",
            "2",
            "years",
            one(Some("2026-12-24")).still(2, None, None),
        ),
        captioned(
            "Far",
            "3",
            "a month is taken",
            calendar::month(&WORDS, Month::new(2027, 2), |_| ()).today(day(DAY)),
        ),
    ]
}

fn date_fields() -> Vec<Specimen> {
    use crate::date::{Month, Order, Time, Words};
    use parts::date_field::{date_field, month_field, time_field, week_field};
    use state::Status;
    static WORDS: Words = Words::ENGLISH;
    static OTHER: Words = Words {
        order: Order::DayMonthYear,
        mark: '.',
        halves: Some([
            std::borrow::Cow::Borrowed("AM"),
            std::borrow::Cow::Borrowed("PM"),
        ]),
        ..Words::ENGLISH
    };
    let due = || date_field(&WORDS, day("2026-12-24"), |_| ()).today(day(DAY));
    vec![
        captioned("Date", "1", "rest", due().status(Status::Rest)),
        captioned("Date", "2", "hover", due().status(Status::Hover)),
        captioned("Date", "3", "edited", due().focused()),
        captioned("Date", "4", "disabled", due().disabled(true)),
        captioned(
            "Kinds",
            "1",
            "in another order",
            date_field(&OTHER, day("2026-12-24"), |_| ()),
        ),
        captioned(
            "Kinds",
            "2",
            "a month",
            month_field(&WORDS, Month::new(2026, 12), |_| ()),
        ),
        captioned(
            "Kinds",
            "3",
            "a week",
            week_field(&WORDS, day("2026-12-24").week(), |_| ()),
        ),
        captioned(
            "Kinds",
            "4",
            "empty",
            date_field(&WORDS, None, |_| ()).placeholder("yyyy-mm-dd"),
        ),
        captioned(
            "Time",
            "1",
            "24 hours",
            time_field(&WORDS, Time::new(21, 30), |_| ()),
        ),
        captioned(
            "Time",
            "2",
            "two halves",
            time_field(&OTHER, Time::new(21, 30), |_| ()),
        ),
        captioned(
            "Time",
            "3",
            "with seconds",
            time_field(&WORDS, Time::new(21, 30), |_| ()).step(1),
        ),
        captioned(
            "Time",
            "4",
            "will not do",
            time_field(&WORDS, Time::new(21, 30), |_| ())
                .invalid(true)
                .hint("Open until 20:00"),
        ),
    ]
}

fn popovers() -> Vec<Specimen> {
    use parts::check::check;
    use parts::popover::popover;
    use parts::word::word;
    let filters = || -> iced::Element<'static, ()> {
        iced::widget::column![
            check(true, "Only mine", |_| ()),
            check(false, "With pictures", |_| ()),
        ]
        .spacing(standard::scale::SPACE_2)
        .into()
    };
    let part = move || popover(word("Filter").opens(), filters);
    vec![
        captioned("Plate", "1", "closed", part()),
        captioned("Plate", "2", "open", part().open(true)),
    ]
}

fn multi_selects() -> Vec<Specimen> {
    use parts::multi_select::{MultiSelect, multi_select};
    use state::Status;
    const DAYS: [&str; 5] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];
    let days = |chosen: &[&'static str]| -> MultiSelect<'static, &'static str, ()> {
        multi_select(DAYS, chosen)
            .placeholder("Any day")
            .on_change(|_| ())
            .width(140.0)
    };
    let two = || days(&["Monday", "Thursday"]);
    vec![
        captioned("Plate", "1", "nothing", days(&[])),
        captioned("Plate", "2", "two", two()),
        captioned("Plate", "3", "all", days(&DAYS)),
        captioned("Plate", "4", "disabled", two().disabled(true)),
        captioned("Open", "1", "list", two().opened()),
        captioned(
            "Open",
            "2",
            "what may be",
            two()
                .allowed(|day| *day != "Monday")
                .clear("Clear")
                .opened(),
        ),
        captioned("Open", "3", "hover", two().status(Status::Hover)),
    ]
}

fn comboboxes() -> Vec<Specimen> {
    use parts::combobox::{Combobox, combobox};
    use state::Status;
    let trees = |value| -> Combobox<'static, &'static str, ()> {
        combobox(value, ["Alder", "Beech", "Birch", "Oak"])
            .placeholder("Tree")
            .on_input(|_| ())
            .width(140.0)
    };
    vec![
        captioned("Field", "1", "empty", trees("")),
        captioned("Field", "2", "hover", trees("Oak").status(Status::Hover)),
        captioned("Field", "3", "disabled", trees("Oak").disabled(true)),
        captioned("Typed", "1", "suggestions", trees("b").focused().opened()),
        captioned(
            "Typed",
            "2",
            "invalid",
            trees("Elmo").invalid(true).hint("There is no such tree"),
        ),
    ]
}

fn color_pickers() -> Vec<Specimen> {
    use parts::color_picker::{Words, color_picker, panel};
    static WORDS: Words = Words::ENGLISH;
    let ink = || demo(1);
    let soft = || crate::light::alpha(demo(2), 0.5);
    let key = |colour| color_picker::<()>(&WORDS, colour).on_change(|_| ());
    vec![
        captioned("Key", "1", "rest", key(ink())),
        captioned("Key", "2", "see-through", key(soft()).alpha(true)),
        captioned("Key", "3", "disabled", key(ink()).disabled(true)),
        captioned(
            "Panel",
            "1",
            "plain",
            panel(&WORDS, ink()).on_change(|_| ()),
        ),
        captioned(
            "Panel",
            "2",
            "with everything",
            panel(&WORDS, soft())
                .alpha(true)
                .swatches((0..6).map(demo).chain([soft()]))
                .on_change(|_| ()),
        ),
        captioned("Panel", "3", "disabled", panel::<()>(&WORDS, ink())),
    ]
}

fn file_fields() -> Vec<Specimen> {
    use parts::file_field::{FileField, file_field};
    let one = |files: &[&str]| -> FileField<'static, ()> {
        file_field("Choose a file", files)
            .placeholder("No file chosen")
            .on_browse(())
            .clear(())
            .width(240.0)
    };
    vec![
        captioned("File", "1", "none", one(&[])),
        captioned("File", "2", "one", one(&["/home/harbour.png"])),
        captioned(
            "File",
            "3",
            "several",
            one(&["harbour in the morning.png", "boats.png", "pier.png"]),
        ),
        captioned("File", "4", "disabled", one(&["boats.png"]).disabled(true)),
        captioned(
            "File",
            "5",
            "invalid",
            one(&["boats.txt"]).invalid(true).hint("Choose a picture"),
        ),
    ]
}

/// Words that leave holes in a narrow line while they are whole.
const LONG_WORDS: &str = "Passengers travelling independently should remember that refreshments, \
                          waterproof clothing and binoculars are unavailable aboard.";

/// Where the words of [`LONG_WORDS`] may be broken: what a crate with the rules of a language gives.
fn syllables(word: &str) -> Vec<usize> {
    const WORDS: [&str; 10] = [
        "Pas-sen-gers",
        "trav-el-ling",
        "in-de-pen-dently",
        "re-mem-ber",
        "re-fresh-ments",
        "wa-ter-proof",
        "cloth-ing",
        "bin-oc-u-lars",
        "un-avail-able",
        "aboard",
    ];
    let Some(known) = WORDS.iter().find(|known| known.replace('-', "") == word) else {
        return Vec::new();
    };
    (known.match_indices('-').enumerate())
        .map(|(before, (at, _))| at - before)
        .collect()
}

fn columns_of_text() -> Vec<Specimen> {
    use iced::widget::text::Alignment;
    use parts::columns::columns;
    use parts::prose::{Block, Level, heading, list, paragraph};
    let blocks = || -> Vec<Block<'static, ()>> {
        vec![
            heading(Level::Three, "The harbour").into(),
            "The boat leaves at nine. Be on the pier a quarter of an hour before, with your \
             ticket and something warm."
                .into(),
            list(["A ticket", "A coat and a hat", "Bread for the gulls"]).into(),
        ]
    };
    let close = || {
        let text = paragraph(LONG_WORDS);
        [text.hyphens(syllables).align(Alignment::Justified).into()]
    };
    vec![
        captioned(
            "Columns",
            "1",
            "two with a line",
            columns(blocks()).rule(1.0, theme::edge_color()),
        ),
        captioned("Columns", "2", "three", columns(blocks()).count(3)),
        captioned(
            "Columns",
            "3",
            "by width, justified",
            columns(close())
                .width(100.0)
                .gap(crate::standard::scale::SPACE_3),
        ),
        captioned(
            "Columns",
            "4",
            "no room for two",
            columns(blocks()).width(200.0),
        ),
    ]
}

fn proses() -> Vec<Specimen> {
    use crate::standard::{ShadowColor, ShadowLayer, scale};
    use parts::prose::{
        Bullet, Level, Prose, Run, article, caption, code_block, heading, list, numbered,
        paragraph, quote, run,
    };
    const TEXT: &str = "The boat leaves at nine. Be on the pier a quarter of an hour before, with \
                        your ticket and something warm: it is cold out on the water, even in July.";
    let words = |runs: Vec<Run<'static, ()>>| -> Prose<'static, ()> { paragraph(runs) };
    vec![
        captioned(
            "Headings",
            "1",
            "one to four",
            column![
                Element::from(heading(Level::One, "The harbour")),
                Element::from(heading(Level::Two, "Boats")),
                Element::from(heading(Level::Three, "Tickets")),
                Element::from(heading(Level::Four, "For children")),
            ]
            .spacing(scale::SPACE_0_5),
        ),
        captioned("Paragraph", "1", "whole", paragraph(TEXT)),
        captioned("Paragraph", "2", "two lines", paragraph(TEXT).lines(2)),
        captioned(
            "Paragraph",
            "3",
            "chosen",
            paragraph(TEXT).lines(3).chosen(4, 62),
        ),
        captioned(
            "Paragraph",
            "4",
            "hyphens",
            paragraph(LONG_WORDS).hyphens(syllables),
        ),
        captioned(
            "Pieces",
            "1",
            "of a line",
            words(vec![
                run("Strong").strong(),
                ", ".into(),
                run("struck").struck(),
                ", ".into(),
                run("underlined").underlined(),
                ", ".into(),
                run("marked").mark(),
                ", ".into(),
                run("small").small(),
                ", ".into(),
                run("quiet").dim(),
                ", ".into(),
                run("code").code(),
                " and ".into(),
                run("a link").link(()),
                ".".into(),
            ]),
        ),
        captioned(
            "Pieces",
            "2",
            "caption",
            caption("The pier from the north, 1931"),
        ),
        captioned(
            "Pieces",
            "3",
            "over and under the line",
            words(vec![
                "Sea water is H".into(),
                run("2").sub(),
                "O and salt, 35 g/kg".into(),
                run("[1]").sup().link(()),
                "; the deck is 120 m".into(),
                run("2").sup(),
                " and the lines stay as far from each other as they are.".into(),
            ]),
        ),
        captioned(
            "Letters",
            "1",
            "with more room",
            caption("DEPARTURES TODAY").tracking(0.15),
        ),
        captioned(
            "Letters",
            "2",
            "with less",
            heading(Level::One, "The harbour").tracking(-0.04),
        ),
        captioned(
            "Letters",
            "3",
            "with a shadow",
            heading(Level::One, "The harbour").shadow(&[ShadowLayer::new(
                0.0,
                2.0,
                4.0,
                ShadowColor::Black(0.9),
            )]),
        ),
        captioned(
            "Letters",
            "4",
            "with a light",
            heading(Level::One, "The harbour").shadow(&[
                ShadowLayer::new(0.0, 0.0, 4.0, ShadowColor::Own(theme::series(0))),
                ShadowLayer::new(0.0, 0.0, 14.0, ShadowColor::Own(theme::series(0))),
            ]),
        ),
        captioned(
            "Lists",
            "1",
            "bullets",
            list(vec![
                "A ticket".into(),
                article([
                    "Something warm".into(),
                    list(["A coat", "A hat"]).bullet(Bullet::Circle).into(),
                ])
                .into(),
            ] as Vec<parts::prose::Block<'static, ()>>),
        ),
        captioned(
            "Lists",
            "2",
            "numbers",
            numbered(["Come to the pier", "Show the ticket", "Sit down"]).start(9),
        ),
        captioned("Plates", "1", "quote", quote(TEXT)),
        captioned(
            "Plates",
            "2",
            "code",
            code_block("fn main() {\n    println!(\"It leaves at {}\", nine());\n}"),
        ),
        captioned(
            "Plates",
            "3",
            "article",
            article([
                heading(Level::Three, "Tickets").into(),
                "At the pier or on board.".into(),
                heading(Level::Three, "Dogs").into(),
                "Welcome on deck.".into(),
            ]),
        ),
    ]
}

/// Lists scrolled to their end, with what stays in view at each edge.
fn stickies() -> Vec<Specimen> {
    use crate::standard::scale;
    use iced::widget::{Space, scrollable};
    use parts::sticky::{Sticky, sticky};
    const ROW: f32 = 20.0;
    let line = |words: &'static str| {
        container(
            text(words)
                .size(crate::standard::text(scale::TEXT_SM))
                .line_height(crate::standard::line_height(scale::TEXT_SM)),
        )
        .height(ROW)
        .padding([2.0, scale::SPACE_2])
    };
    let head = |words: &'static str| {
        line(words)
            .width(Length::Fill)
            .style(|_| container::Style::default().color(theme::text()))
    };
    let rows = |names: &[&'static str]| {
        let quiet = |_: &Theme| container::Style::default().color(theme::text_dim());
        column(names.iter().map(|name| line(name).style(quiet).into()))
    };
    // Where a list stands when it is first drawn: at its start or at its end.
    let bar = scrollable::Scrollbar::hidden;
    let seen_from = |end: scrollable::Anchor, list: Element<'static, ()>| {
        let along = scrollable::Direction::Vertical(bar().anchor(end));
        container(scrollable(list).direction(along))
            .width(128.0)
            .height(4.0 * ROW + 2.0)
            .padding(1.0)
            .style(|_| container::Style {
                border: iced::Border {
                    color: theme::edge_color(),
                    width: 1.0,
                    radius: scale::ROUNDED_SM.into(),
                },
                ..container::Style::default()
            })
    };
    let seen = |list: Element<'static, ()>| seen_from(scrollable::Anchor::End, list);
    let across = |table: Sticky<'static, ()>, end: scrollable::Anchor| {
        let along = scrollable::Direction::Horizontal(bar().anchor(end));
        container(scrollable(table).direction(along)).width(128.0)
    };
    let table = || {
        sticky(
            column([head("Name"), head("Anna"), head("Boris")].map(|it| it.width(56.0).into())),
            row(["May", "June", "July"].map(|month| rows(&[month, "12", "14"]).width(56.0).into())),
        )
    };
    let six = ["one", "two", "three", "four", "five", "six"];
    vec![
        captioned(
            "Edge",
            "1",
            "top",
            seen(sticky(head("Heading"), rows(&six)).into()),
        ),
        captioned(
            "Edge",
            "2",
            "bottom",
            seen_from(
                scrollable::Anchor::Start,
                sticky(head("Sum"), rows(&six)).bottom(0.0).into(),
            ),
        ),
        captioned(
            "Edge",
            "3",
            "left",
            across(table().left(0.0), scrollable::Anchor::End),
        ),
        captioned(
            "Edge",
            "4",
            "right",
            across(table().right(0.0), scrollable::Anchor::Start),
        ),
        captioned(
            "Section",
            "1",
            "in its place",
            seen(sticky(head("Heading"), rows(&six[..3])).into()),
        ),
        captioned(
            "Section",
            "2",
            "pushed out",
            seen(
                column![
                    sticky(head("First"), rows(&six[..3])),
                    sticky(head("Second"), rows(&six[..2])),
                    Space::new().height(6.0)
                ]
                .into(),
            ),
        ),
        captioned(
            "Section",
            "3",
            "one under another",
            seen(sticky(head("Whole"), sticky(head("Part"), rows(&six)).top(ROW)).into()),
        ),
        captioned(
            "Section",
            "4",
            "own ground",
            seen(
                sticky(head("Heading"), rows(&six))
                    .ground(theme::control())
                    .line(false)
                    .into(),
            ),
        ),
    ]
}

/// Boxes under the rules of a style sheet: a row, a grid and what lies over them.
#[cfg(feature = "flex")]
fn flexes() -> Vec<Specimen> {
    use crate::standard::scale;
    use parts::flex::{
        Content, Div, Items, Track, auto_fill, block, flex, grid, item, line, minmax, span,
    };
    use parts::frame::Line;
    let tile = |words: &'static str| -> Div<'static, ()> {
        item(
            text(words)
                .size(crate::standard::text(scale::TEXT_SM))
                .line_height(crate::standard::line_height(scale::TEXT_SM)),
        )
        .padding([2.0, 6.0])
        .background(theme::control())
        .radius(scale::ROUNDED_SM)
    };
    let three = || [tile("One"), tile("Two"), tile("Three")];
    // The box itself, seen by its line.
    let edge = |it: Div<'static, ()>| {
        it.width(160.0)
            .padding(5.0)
            .gap(4.0)
            .border(Line::Dashed, 1.0, theme::text_dim())
            .radius(scale::ROUNDED_MD)
    };
    vec![
        captioned(
            "Row",
            "1",
            "space-between",
            edge(flex(three())).justify_content(Content::SpaceBetween),
        ),
        captioned(
            "Row",
            "2",
            "flex: 1",
            edge(flex([tile("One"), tile("Two").flex(1.0), tile("Three")])),
        ),
        captioned(
            "Row",
            "3",
            "wrap, center",
            edge(flex([
                tile("One"),
                tile("Two"),
                tile("Three"),
                tile("Four"),
                tile("Five"),
            ]))
            .wrap()
            .justify_content(Content::Center),
        ),
        captioned(
            "Row",
            "4",
            "order, stretch",
            edge(flex([
                tile("One").order(1),
                tile("Two\nlines"),
                tile("Three").align_self(Items::End),
            ])),
        ),
        captioned(
            "Grid",
            "1",
            "48px 1fr 2fr",
            edge(grid(three())).columns([Track::from(48.0), Track::Fr(1.0), Track::Fr(2.0)]),
        ),
        captioned(
            "Grid",
            "2",
            "auto-fill, minmax",
            edge(grid([
                tile("One"),
                tile("Two"),
                tile("Three"),
                tile("Four"),
                tile("Five"),
            ]))
            .columns([auto_fill([minmax(44.0, Track::Fr(1.0))])]),
        ),
        captioned(
            "Grid",
            "3",
            "span",
            edge(grid([
                tile("One").grid_column(span(2)),
                tile("Two"),
                tile("Three"),
                tile("Four").grid_column(line(2).to(-1)),
            ]))
            .columns([Track::Fr(1.0), Track::Fr(1.0), Track::Fr(1.0)]),
        ),
        captioned(
            "Grid",
            "4",
            "areas",
            edge(grid([
                tile("Head").area("head"),
                tile("Side").area("side"),
                tile("Body").area("body"),
            ]))
            .areas(["head head", "side body"])
            .columns([Track::Auto, Track::Fr(1.0)]),
        ),
        captioned(
            "Over",
            "1",
            "absolute",
            edge(block([
                tile("One").height(44.0),
                tile("Two")
                    .ring(1.0, theme::accent(), 0.0)
                    .absolute()
                    .top(-6.0)
                    .right(-6.0),
            ]))
            .relative(),
        ),
        captioned(
            "Over",
            "2",
            "margin, z-index",
            edge(flex([
                tile("One").z(1).ring(1.0, theme::accent(), 0.0),
                tile("Two").margin_left(-14.0),
                tile("Three"),
            ])),
        ),
        captioned(
            "Over",
            "3",
            "auto margin",
            edge(flex([
                tile("One"),
                tile("Two"),
                tile("Three").margin_left(parts::flex::Len::Auto),
            ])),
        ),
        captioned(
            "Over",
            "4",
            "aspect-ratio",
            edge(flex([
                tile("One").aspect_ratio(1.0).height(44.0),
                tile("Two").aspect_ratio(16.0 / 9.0).height(44.0),
            ])),
        ),
    ]
}

fn frames() -> Vec<Specimen> {
    use crate::standard::scale;
    use parts::frame::{At, Framed, Line, frame};
    let words = || {
        text("Content")
            .size(crate::standard::text(scale::TEXT_SM))
            .line_height(crate::standard::line_height(scale::TEXT_SM))
    };
    let plain = || -> Framed<'static, ()> {
        frame(words())
            .padding(scale::SPACE_3)
            .radius(scale::ROUNDED_MD)
    };
    let edge = theme::text_dim();
    let ground = theme::control();
    vec![
        captioned("Line", "1", "solid", plain().border(Line::Solid, 1.0, edge)),
        captioned(
            "Line",
            "2",
            "dashed",
            plain().border(Line::Dashed, 1.0, edge),
        ),
        captioned(
            "Line",
            "3",
            "dotted",
            plain().border(Line::Dotted, 1.0, edge),
        ),
        captioned(
            "Line",
            "4",
            "double",
            plain().border(Line::Double, 3.0, edge),
        ),
        captioned(
            "Thick",
            "1",
            "solid",
            plain().border(Line::Solid, 3.0, edge),
        ),
        captioned(
            "Thick",
            "2",
            "dashed",
            plain().border(Line::Dashed, 2.0, edge),
        ),
        captioned(
            "Thick",
            "3",
            "dotted",
            plain().border(Line::Dotted, 3.0, edge),
        ),
        captioned(
            "Thick",
            "4",
            "one edge",
            plain().radius(0.0).side(At::Bottom, 2.0, theme::accent()),
        ),
        captioned("Around", "1", "ground", plain().background(ground)),
        captioned(
            "Around",
            "2",
            "outline",
            plain().background(ground).ring(2.0, theme::accent(), 2.0),
        ),
        captioned(
            "Around",
            "3",
            "shadow",
            plain().background(ground).shadow(scale::SHADOW_FLOAT),
        ),
        captioned(
            "Around",
            "4",
            "inset shadow",
            plain().background(ground).shadow(scale::INSET_SHADOW_SM),
        ),
        captioned(
            "Size",
            "1",
            "16 to 9",
            plain()
                .background(ground)
                .width(Length::Fixed(96.0))
                .aspect_ratio(16.0 / 9.0)
                .center(),
        ),
        captioned(
            "Size",
            "2",
            "at least 120",
            plain().background(ground).min_width(120.0),
        ),
        captioned(
            "Size",
            "3",
            "at most 40",
            plain().background(ground).max_width(40.0).clip(),
        ),
        captioned(
            "Size",
            "4",
            "four corners",
            plain()
                .background(ground)
                .border(Line::Solid, 1.0, edge)
                .radius(iced::border::radius(0.0).top_left(14.0).bottom_right(14.0)),
        ),
    ]
}

/// A box with a button in it and a shadow, and what may be done to all of it at once.
fn effects() -> Vec<Specimen> {
    use crate::form::Variant;
    use crate::standard::scale;
    use iced::{Affine, Degrees, Filter};
    use parts::frame::{Framed, frame};
    use parts::word::word;
    let plate = || -> Framed<'static, ()> {
        let button = word("Save").variant(Variant::Primary).on_press(());
        frame(container(button).padding(scale::SPACE_2))
            .background(theme::control())
            .radius(scale::ROUNDED_MD)
            .shadow(scale::SHADOW_FLOAT)
    };
    // Stripes wider and higher than the box: it cuts them on the right and below.
    let cut = || -> Framed<'static, ()> {
        let stripes = column(stripes()).width(96).height(48);
        frame(stripes)
            .width(72)
            .height(32)
            .background(theme::control())
    };
    let none = Filter::NONE;
    vec![
        captioned("Seen", "1", "whole", plate()),
        captioned("Seen", "2", "opacity 0.6", plate().opacity(0.6)),
        captioned("Seen", "3", "opacity 0.3", plate().opacity(0.3)),
        captioned("Seen", "4", "blur 1.5", plate().filter(none.blur(1.5))),
        captioned("Filter", "1", "grey", plate().filter(none.grayscale(1.0))),
        captioned(
            "Filter",
            "2",
            "darker",
            plate().filter(none.brightness(0.6)),
        ),
        captioned("Filter", "3", "inverted", plate().filter(none.invert(1.0))),
        captioned(
            "Filter",
            "4",
            "another hue",
            plate().filter(none.hue_rotate(Degrees(120.0))),
        ),
        captioned("Placed", "1", "turned", plate().rotate(Degrees(-8.0))),
        captioned("Placed", "2", "smaller", plate().scale(0.75)),
        captioned("Placed", "3", "moved", plate().translate(24.0, 6.0)),
        captioned(
            "Placed",
            "4",
            "slanted",
            plate().transform(Affine::skew(Degrees(-12.0), Degrees(0.0))),
        ),
        captioned("Cut", "1", "square", cut().clip()),
        captioned("Cut", "2", "round", cut().clip().radius(scale::ROUNDED_MD)),
        captioned("Cut", "3", "pill", cut().clip().radius(16.0)),
        captioned(
            "Cut",
            "4",
            "one corner",
            (cut().clip()).radius(iced::border::radius(0.0).bottom_right(20.0)),
        ),
    ]
}

/// A film of one colour over stripes of five, in some of the modes.
fn blends() -> Vec<Specimen> {
    use crate::blend::Mode;
    use crate::standard::scale;
    use iced::widget::stack;
    use parts::frame::{Framed, frame};
    let film = || -> Framed<'static, ()> {
        let all = iced::widget::Space::new().width(72).height(56);
        frame(all)
            .background(theme::series(4))
            .radius(scale::ROUNDED_MD)
            .margin(scale::SPACE_3)
    };
    let over = |film: Framed<'static, ()>| stack![column(stripes()).width(112), film];
    let of = |mode| over(film().blend(mode));
    // Inside of a box of its own the film sees nothing under it, and stays the colour it is.
    let alone = frame(film().blend(Mode::Multiply)).isolate();
    vec![
        captioned("Blend", "1", "multiply", of(Mode::Multiply)),
        captioned("Blend", "2", "screen", of(Mode::Screen)),
        captioned("Blend", "3", "overlay", of(Mode::Overlay)),
        captioned("Blend", "4", "difference", of(Mode::Difference)),
        captioned("Blend", "5", "hue", of(Mode::Hue)),
        captioned(
            "Blend",
            "6",
            "a little light added",
            over(film().blend(Mode::PlusLighter).opacity(0.15)),
        ),
        captioned(
            "With",
            "1",
            "opacity 0.5",
            over(film().blend(Mode::Multiply).opacity(0.5)),
        ),
        captioned("With", "2", "isolated", over(alone)),
    ]
}

/// Stripes of colour seen through a mask, with edges that fade, and cut by shapes.
fn masks() -> Vec<Specimen> {
    use crate::standard::{self, scale};
    use iced::widget::canvas::Path;
    use parts::frame::frame;
    use parts::mask::{Shape, clip_path, fade, mask};
    let picture = || column(stripes()).width(96);
    let words = || {
        text("Kit")
            .size(standard::text(scale::TEXT_XL))
            .font(theme::font_bold())
    };
    let drop = || [(0.5, 0.0), (1.0, 0.6), (0.5, 1.0), (0.0, 0.6)];
    // The shadow is that of what is left, and not of the box.
    let shaded = |cut: Element<'static, ()>| frame(cut).drop_shadow(scale::SHADOW_FLOAT);
    vec![
        captioned("Mask", "1", "letters", mask(picture(), words())),
        captioned("Mask", "2", "fades below", fade(picture()).bottom(32.0)),
        captioned(
            "Mask",
            "3",
            "fades on both sides",
            fade(picture()).left(24.0).right(24.0),
        ),
        captioned(
            "Mask",
            "4",
            "fades all round",
            fade(picture())
                .top(20.0)
                .right(20.0)
                .bottom(20.0)
                .left(20.0),
        ),
        captioned("Cut", "1", "circle", clip_path(picture(), Shape::circle())),
        captioned(
            "Cut",
            "2",
            "ellipse",
            clip_path(picture(), Shape::ellipse()),
        ),
        captioned(
            "Cut",
            "3",
            "polygon",
            clip_path(picture(), Shape::polygon(drop())),
        ),
        captioned(
            "Cut",
            "4",
            "inset",
            clip_path(picture(), Shape::inset(12.0, 8.0)),
        ),
        captioned(
            "Shadow",
            "1",
            "circle",
            shaded(clip_path(picture(), Shape::circle())),
        ),
        captioned(
            "Shadow",
            "2",
            "polygon",
            shaded(clip_path(picture(), Shape::polygon(drop()))),
        ),
        captioned("Shadow", "3", "letters", shaded(mask(picture(), words()))),
        captioned(
            "Shadow",
            "4",
            "a path",
            shaded(clip_path(
                picture(),
                Shape::path(|room| {
                    let (w, h) = (room.width, room.height);
                    Path::new(|path| {
                        path.move_to(iced::Point::new(0.0, h * 0.5));
                        path.quadratic_curve_to(
                            iced::Point::new(w * 0.25, -h * 0.25),
                            iced::Point::new(w * 0.5, h * 0.5),
                        );
                        path.quadratic_curve_to(
                            iced::Point::new(w * 0.75, h * 1.25),
                            iced::Point::new(w, h * 0.5),
                        );
                        path.line_to(iced::Point::new(w, h));
                        path.line_to(iced::Point::new(0.0, h));
                        path.close();
                    })
                }),
            )),
        ),
    ]
}

/// Five stripes of colour, one under another.
fn stripes() -> [Element<'static, ()>; 5] {
    let inks = [
        theme::accent(),
        theme::text(),
        theme::live(),
        theme::series(3),
        theme::danger(),
    ];
    inks.map(|ink| {
        let all = iced::widget::Space::new().width(Length::Fill).height(16);
        parts::frame::frame(all).background(ink).into()
    })
}

/// Plates of glass over stripes of colour with a word on them.
fn glasses() -> Vec<Specimen> {
    use crate::standard::scale;
    use iced::Filter;
    use iced::widget::stack;
    use parts::frame::Framed;
    use parts::glass::glass;
    let plate = || -> Framed<'static, ()> {
        let words = text("On the glass")
            .size(crate::standard::text(scale::TEXT_SM))
            .line_height(crate::standard::line_height(scale::TEXT_SM));
        glass(words)
            .padding(scale::SPACE_3)
            .margin(scale::SPACE_3)
            .width(Length::Fill)
    };
    let over = |plate: Framed<'static, ()>| stack![column(stripes()), plate];
    vec![
        captioned("Glass", "1", "as it is", over(plate())),
        captioned(
            "Glass",
            "2",
            "with a shadow",
            over(plate().shadow(scale::SHADOW_FLOAT)),
        ),
        captioned(
            "Glass",
            "3",
            "less blur, a pill",
            over(
                plate()
                    .backdrop(Filter::NONE.blur(4.0))
                    .radius(scale::ROUNDED_XL + 6.0),
            ),
        ),
    ]
}

/// Fields of several lines: empty, with a text, one that has grown, one with an error.
fn text_areas() -> Vec<Specimen> {
    use parts::text_area::{Content, text_area};
    use state::Status;
    const TEXT: &str = "Two copies on thick paper.\nThe rest as last time, please.";
    // The text of a specimen lives as long as the sheet: the tests end with it.
    let text = |words: &str| -> &'static Content { Box::leak(Box::new(Content::with_text(words))) };
    let area = |words: &str| {
        text_area("What to change", text(words))
            .rows(3)
            .on_action(|_| ())
    };
    vec![
        captioned("Text", "1", "rest", area(TEXT).status(Status::Rest)),
        captioned("Text", "2", "hover", area(TEXT).status(Status::Hover)),
        captioned("Text", "3", "edited", area(TEXT).focused()),
        captioned("Text", "4", "disabled", area(TEXT).disabled(true)),
        captioned("More", "1", "empty", area("").status(Status::Rest)),
        captioned(
            "More",
            "2",
            "words under it",
            area(TEXT).rows(2).hint("The printer reads it."),
        ),
        captioned(
            "More",
            "3",
            "will not do",
            area("").rows(2).invalid(true).hint("Say what to change."),
        ),
        captioned(
            "More",
            "4",
            "grown to four rows",
            area("One\nTwo\nThree\nFour\nFive").rows(1).max_rows(4),
        ),
    ]
}

/// Chevrons in the four directions, in each of the three text inks.
fn chevrons() -> Vec<Specimen> {
    use parts::chevron::{Way, chevron};
    let mut out = Vec::new();
    for (row, way) in [
        ("Right", Way::Right),
        ("Down", Way::Down),
        ("Left", Way::Left),
        ("Up", Way::Up),
    ] {
        for (state, ink) in [
            ("t1", theme::text()),
            ("t2", theme::text_dim()),
            ("t3", theme::text_faint()),
        ] {
            out.push(Specimen {
                row,
                state: state.to_owned(),
                view: container(chevron(way, ink)).center(Length::Fill).into(),
            });
        }
    }
    out
}

/// The kit's scrollbar: rest, hovered, dragged.
fn scrollbars() -> Vec<Specimen> {
    use iced::widget::scrollable::{Direction, Scrollbar};
    use iced::widget::{scrollable, space};
    use parts::scrollbar::{both, vertical};
    use state::Status;

    let states = [
        ("rest", Status::Rest),
        ("hover", Status::Hover),
        ("drag", Status::Pressed),
    ];
    let mut out = Vec::new();
    for (row, content) in [("Long list", 2000.0), ("Short list", 120.0)] {
        for (state, status) in states {
            let bar = vertical(
                scrollable(space().width(Length::Fill).height(content))
                    .direction(Direction::Vertical(Scrollbar::new()))
                    .height(72.0),
            )
            .status(status);
            out.push(Specimen {
                row,
                state: state.to_owned(),
                view: container(container(Element::from(bar)).width(Length::Fixed(40.0)))
                    .center(Length::Fill)
                    .into(),
            });
        }
    }
    // "Over content": bright striped content lies under the bar; the bar column is empty, the gap
    // and the ends show the sheet background.
    for (state, status) in states {
        let lit = look::with(|look| look.materials.sel);
        let stripe = move |at: usize| -> Element<'static, ()> {
            container(space().width(Length::Fill).height(Length::Fixed(8.0)))
                .style(move |_: &Theme| container::Style {
                    background: at.is_multiple_of(2).then_some(lit.into()),
                    ..container::Style::default()
                })
                .into()
        };
        let bar = vertical(
            scrollable(iced::widget::column((0..24).map(stripe)))
                .direction(Direction::Vertical(Scrollbar::new()))
                .width(Length::Fill)
                .height(72.0),
        )
        .status(status);
        out.push(Specimen {
            row: "Over content",
            state: state.to_owned(),
            view: container(container(Element::from(bar)).width(Length::Fixed(52.0)))
                .center(Length::Fill)
                .into(),
        });
    }
    // Both axes: each track is shorter by the thickness of the other, the corner is free.
    for (state, status) in states {
        let bar = both(
            scrollable(space().width(400.0).height(300.0))
                .direction(Direction::Both {
                    vertical: Scrollbar::new(),
                    horizontal: Scrollbar::new(),
                })
                .width(52.0)
                .height(72.0),
        )
        .status(status);
        out.push(Specimen {
            row: "Both axes",
            state: state.to_owned(),
            view: container(bar).center(Length::Fill).into(),
        });
    }
    out
}

/// The keys at the sides of a window: the left panel is hidden, the right one shown; at rest, under the
/// mouse, held down.
fn side_keys() -> Vec<Specimen> {
    use crate::slide::Slide;
    use parts::side_key::{Pose, key, posed};
    [
        ("rest", Pose::Rest),
        ("hover", Pose::Hover),
        ("pressed", Pose::Press),
    ]
    .into_iter()
    .map(|(state, pose)| Specimen {
        row: "Side key",
        state: state.to_owned(),
        view: posed(
            iced::widget::Space::new()
                .width(Length::Fill)
                .height(Length::Fill),
            key(Slide::still(false), ()),
            key(Slide::still(true), ()),
            pose,
        ),
    })
    .collect()
}

/// A sash lying between two panels, across: at rest, under the mouse, dragged.
fn sashes() -> Vec<Specimen> {
    use parts::sash::{Pose, posed, sash};
    [
        ("rest", None),
        ("hover", Some(Pose::Hover)),
        ("pressed", Some(Pose::Dragged)),
    ]
    .into_iter()
    .map(|(state, pose)| {
        let gap: Element<'static, ()> = match pose {
            Some(pose) => posed(true, pose),
            None => sash(true, |_| ()),
        };
        Specimen {
            row: "Sash",
            state: state.to_owned(),
            view: container(gap).center(Length::Fill).into(),
        }
    })
    .collect()
}

/// A marker on a scale (family 1): named and an end without a name, at rest, under the mouse and
/// dragged, in a strip of 24 as on the ribbon's ruler.
fn drop_places() -> Vec<Specimen> {
    use drop_place::{Drop, on_canvas};
    use iced::widget::canvas::{self, Canvas, Frame, Geometry};

    /// Two blocks of a list one under another, and what is dragged over them.
    struct Rows(fn(iced::Rectangle) -> Option<on_canvas::Place>, bool);

    impl canvas::Program<()> for Rows {
        type State = ();

        fn draw(
            &self,
            _: &(),
            renderer: &iced::Renderer,
            _: &iced::Theme,
            bounds: iced::Rectangle,
            _: iced::mouse::Cursor,
        ) -> Vec<Geometry> {
            let _canvas = crate::canvas::begin(bounds);
            let mut frame = Frame::new(renderer, bounds.size());
            let half = bounds.height / 2.0;
            for (row, y) in [0.0, half].into_iter().enumerate() {
                frame.fill_rectangle(
                    iced::Point::new(0.0, y),
                    Size::new(bounds.width * 0.6, half - 1.0),
                    crate::motion::fade(demo(row), 0.5),
                );
            }
            if self.1 {
                on_canvas::gap(&mut frame, 0.0, bounds.width, half);
            }
            let area = iced::Rectangle::with_size(bounds.size());
            if let Some(place) = (self.0)(area) {
                place.draw(&mut frame);
            }
            vec![frame.into_geometry()]
        }
    }

    const W: f32 = 120.0;
    const H: f32 = 28.0;
    let words = || -> Element<'static, ()> {
        container(text("Kick"))
            .padding([0.0, 8.0])
            .center_y(H)
            .into()
    };
    let radius = crate::standard::Radius::Control.live();
    let framed = |view: Element<'static, ()>| -> Element<'static, ()> {
        container(view).width(W).height(H).into()
    };
    let mut all = Vec::new();
    let mut add = |row: &'static str, state: &str, view: Element<'static, ()>| {
        all.push(Specimen {
            row,
            state: state.to_owned(),
            view: framed(view),
        });
    };
    for (row, drop) in [("New", Drop::New), ("Replace", Drop::Replace)] {
        let place = || drop_place::drop_place(words()).does(drop).radius(radius);
        add(row, "waiting", place().into());
        add(row, "hot", place().hot(true).into());
    }
    for (state, hot) in [("waiting", false), ("hot", true)] {
        let gap = container(drop_place::gap(hot)).center_y(H);
        add("Gap", state, gap.into());
    }
    let canvas =
        |rows: Rows| -> Element<'static, ()> { Canvas::new(rows).width(W).height(H).into() };
    add(
        "On a canvas",
        "new",
        canvas(Rows(|area| Some(on_canvas::Place::new(area)), false)),
    );
    add(
        "On a canvas",
        "lit",
        canvas(Rows(
            |area| Some(on_canvas::Place::new(half_of(area)).lit()),
            false,
        )),
    );
    add(
        "On a canvas",
        "of a colour",
        canvas(Rows(
            |area| {
                let colour = crate::motion::fade(demo(0), 0.35);
                Some(
                    on_canvas::Place::new(half_of(area))
                        .body(colour)
                        .radius(4.0),
                )
            },
            false,
        )),
    );
    add(
        "On a canvas",
        "in a gap",
        canvas(Rows(
            |area| {
                let mut place = half_of(area);
                place.y = area.height / 4.0;
                Some(on_canvas::Place::new(place).lit().solid())
            },
            true,
        )),
    );
    all
}

/// The upper row of the rows of [`drop_places`], from under the end of its block.
fn half_of(area: iced::Rectangle) -> iced::Rectangle {
    iced::Rectangle::new(
        iced::Point::new(area.width * 0.4, 0.0),
        Size::new(area.width * 0.4, area.height / 2.0),
    )
}

fn markers() -> Vec<Specimen> {
    use crate::canvas::marker::Marker;
    use crate::state::Status;
    use iced::widget::canvas::{self, Canvas, Frame, Geometry};

    struct Strip {
        words: &'static str,
        status: Status,
        bound: bool,
    }

    impl canvas::Program<()> for Strip {
        type State = ();

        fn draw(
            &self,
            _: &(),
            renderer: &iced::Renderer,
            _: &iced::Theme,
            bounds: iced::Rectangle,
            _: iced::mouse::Cursor,
        ) -> Vec<Geometry> {
            let _canvas = crate::canvas::begin(bounds);
            let mut frame = Frame::new(renderer, bounds.size());
            // A bound goes on under its scale, through the content.
            let high = if self.bound { 24.0 } else { bounds.height };
            let marker = Marker::new(12.0, 0.0, high, self.words).status(self.status);
            if self.bound {
                marker.bound(bounds.height).draw(&mut frame);
            } else {
                marker.draw(&mut frame);
            }
            vec![frame.into_geometry()]
        }
    }

    let mut all = Vec::new();
    for (row, words, bound) in [
        ("Named", "Verse", false),
        ("End", "", false),
        ("Bound", "", true),
    ] {
        for (state, held) in [
            ("rest", Status::Rest),
            ("hover", Status::Hover),
            ("held", Status::Pressed),
        ] {
            all.push(Specimen {
                row,
                state: state.to_owned(),
                view: container(
                    Canvas::new(Strip {
                        words,
                        status: held,
                        bound,
                    })
                    .width(Length::Fill)
                    .height(Length::Fixed(if bound { 36.0 } else { 24.0 })),
                )
                .center_y(Length::Fill)
                .into(),
            });
        }
    }
    all
}

/// The scroll bar that opens into a map: a thin thumb in its strip, the mouse on it, and the open map
/// with a frame round what is on the screen; in a content four and forty times as long as the screen.
fn minimaps() -> Vec<Specimen> {
    use crate::canvas::minimap::{Door, Map, paint};
    use crate::parts::scrollbar::on_canvas::Scroll;
    use iced::widget::canvas::{self, Canvas, Frame, Geometry};

    struct Strip {
        door: Door,
        near: bool,
        whole: f64,
    }

    impl canvas::Program<()> for Strip {
        type State = ();

        fn draw(
            &self,
            _: &(),
            renderer: &iced::Renderer,
            _: &iced::Theme,
            bounds: iced::Rectangle,
            _: iced::mouse::Cursor,
        ) -> Vec<Geometry> {
            let _canvas = crate::canvas::begin(bounds);
            let mut frame = Frame::new(renderer, bounds.size());
            let strip =
                iced::Rectangle::with_size(iced::Size::new(bounds.width, self.door.height()));
            let whole = self.whole;
            if self.door.seen() {
                let map = Map::new(strip, whole, 5.0);
                for at in 0..20_u8 {
                    let from = f64::from(at) * whole / 20.0;
                    let row = f32::from(at * 3 % 5);
                    map.mark(&mut frame, (from, from + whole / 22.0), row, demo(0));
                }
            }
            if let Some(scroll) = Scroll::new(whole, 100.0, whole * 0.3) {
                paint(&mut frame, strip, &scroll, &self.door, self.near);
            }
            vec![frame.into_geometry()]
        }
    }

    let mut all = Vec::new();
    for (row, whole) in [("Minimap", 400.0), ("Minimap · long", 4000.0)] {
        for (state, open, near) in [
            ("rest", false, false),
            ("near", false, true),
            ("open", true, true),
        ] {
            let strip = Strip {
                door: Door::still(open),
                near,
                whole,
            };
            all.push(Specimen {
                row,
                state: state.to_owned(),
                view: container(
                    Canvas::new(strip)
                        .width(Length::Fill)
                        .height(Length::Fixed(28.0)),
                )
                .center_y(Length::Fill)
                .into(),
            });
        }
    }
    all
}

/// The lamp: off (a faint ring) and on in two colours, each at rest, under the mouse and pressed.
fn lamps() -> Vec<Specimen> {
    use parts::lamp::lamp;
    use state::Status;
    let at = |view: Element<'static, ()>| container(view).center(Length::Fill).into();
    let mut all = Vec::new();
    for (row, colour) in [("Lamp", demo(0)), ("Lamp · other colour", demo(2))] {
        for on in [false, true] {
            let word = if on { "on" } else { "off" };
            for (suffix, status) in [
                ("", Status::Rest),
                (" + hover", Status::Hover),
                (" + pressed", Status::Pressed),
            ] {
                all.push(Specimen {
                    row,
                    state: format!("{word}{suffix}"),
                    view: at(lamp::<()>(on, colour).on_press(()).status(status).into()),
                });
            }
        }
    }
    all
}

/// The hover area: a name in it at rest, under the mouse, pressed, and with no action.
fn hover_areas() -> Vec<Specimen> {
    use parts::hover::area;
    use state::Status;
    let name = || {
        container(
            text("Reverb")
                .size(crate::standard::scale::TEXT_XS)
                .color(crate::theme::text()),
        )
        .padding([4, 8])
    };
    let at = |view: Element<'static, ()>| container(view).center(Length::Fill).into();
    [
        ("rest", Status::Rest, false),
        ("hover", Status::Hover, false),
        ("pressed", Status::Pressed, false),
        ("no action", Status::Hover, true),
    ]
    .into_iter()
    .map(|(state, status, disabled)| Specimen {
        row: "Area",
        state: state.to_owned(),
        view: at(area(name()).status(status).disabled(disabled).into()),
    })
    .collect()
}

/// "Show more" lines: closed ("3 more", arrow down) and open ("Less", arrow up), each at rest,
/// under the mouse and pressed.
fn more_lines() -> Vec<Specimen> {
    use parts::chevron::Way;
    let mut all = Vec::new();
    for (row, words, way) in [("More", "3 more", Way::Down), ("Less", "Less", Way::Up)] {
        for status in [
            state::Status::Rest,
            state::Status::Hover,
            state::Status::Pressed,
        ] {
            all.push(Specimen {
                row,
                state: status.name().to_owned(),
                view: container(parts::more::shown(words, way, (), status))
                    .center_y(Length::Fill)
                    .into(),
            });
        }
    }
    all
}

/// Devices: shut at rest, under the mouse (the remove key), pressed and off; open to the main knobs
/// and to all of them; a plugin with its window key and a reduction bar; an instrument without
/// settings (a head alone).
fn devices() -> Vec<Specimen> {
    devices_in(demo)
}

/// The same specimens in the colour `colour` of what they belong to (an application's catalog).
fn devices_in(colour: fn(usize) -> Color) -> Vec<Specimen> {
    use parts::device::{Level, device};
    use parts::knob::knob;
    use parts::knobs::{Cell, dial, knob_grid, knob_row};
    use parts::lamp::lamp;
    const WORDS: [(&str, f32, &str); 8] = [
        ("Size", 0.6, "60 %"),
        ("Depth", 0.6, "2.40 s"),
        ("Mix", 0.25, "25 %"),
        ("Tone", 0.5, "0.0 dB"),
        ("Speed", 0.2, "120 ms"),
        ("Gain", 0.6, "+3.5 dB"),
        ("Width", 1.0, "100 %"),
        ("Shape", 0.45, "45 %"),
    ];
    let one = move |k: usize, away: bool| {
        let (name, value, words) = WORDS[k % WORDS.len()];
        dial(knob::<()>(value, colour(1)).on_change(|_| ()), name, words).away(away)
    };
    let panel = move |level: Level, on: bool| {
        device::<()>("Space", level)
            .icon(Glyph::STAR)
            .lamp(lamp(on, colour(1)).on_press(()))
            .main(knob_row((0..3).map(move |k| one(k, !on))))
            .all(knob_grid((0..8).map(move |k| Cell::from(one(k, !on)))))
            .more("5 more", "Less")
            .on_level(|_| ())
            .on_remove(())
            .away(!on)
    };
    let top = |view: Element<'static, ()>| container(view).align_top(Length::Fill).into();
    let mut all = Vec::new();
    for (state, status, on) in [
        ("rest", None, true),
        ("hover", Some(state::Status::Hover), true),
        ("pressed", Some(state::Status::Pressed), true),
        ("off", None, false),
    ] {
        let mut shut = panel(Level::Shut, on);
        if let Some(status) = status {
            shut = shut.status(status);
        }
        all.push(Specimen {
            row: "Shut",
            state: state.to_owned(),
            view: top(shut.into()),
        });
    }
    for (state, on) in [("rest", true), ("off", false)] {
        all.push(Specimen {
            row: "Main",
            state: state.to_owned(),
            view: top(panel(Level::Main, on).into()),
        });
    }
    all.push(Specimen {
        row: "All",
        state: "rest".to_owned(),
        view: top(panel(Level::All, true).into()),
    });
    let plugin = |status: Option<state::Status>| {
        let mut d = device::<()>("Squeeze Pro", Level::Shut)
            .icon(Glyph::FILTER)
            .lamp(lamp(true, colour(1)).on_press(()))
            .aside(parts::meter::reduction(-6.0))
            .window(())
            .main(knob_row((0..3).map(move |k| one(k, false))))
            .on_level(|_| ())
            .on_remove(());
        if let Some(status) = status {
            d = d.status(status);
        }
        top(d.into())
    };
    all.push(Specimen {
        row: "Plugin, reduction",
        state: "rest".to_owned(),
        view: plugin(None),
    });
    all.push(Specimen {
        row: "Plugin, reduction",
        state: "hover".to_owned(),
        view: plugin(Some(state::Status::Hover)),
    });
    let fallen = |level: Level, status: state::Status| {
        device::<()>("Squeeze Pro", level)
            .icon(Glyph::FILTER)
            .lamp(lamp(false, colour(1)).on_press(()))
            .trouble(Glyph::CLOSE, "Stopped")
            .away(true)
            .main(
                row![
                    parts::badge::badge("Stopped").tone(Tone::Danger).dot(),
                    iced::widget::Space::new().width(Length::Fill),
                    parts::word::word("Start again").on_press(()),
                ]
                .align_y(iced::Alignment::Center),
            )
            .on_level(|_| ())
            .on_remove(())
            .status(status)
    };
    for (row, level) in [
        ("In trouble, shut", Level::Shut),
        ("In trouble, open", Level::Main),
    ] {
        for (state, status) in [
            ("rest", state::Status::Rest),
            ("hover", state::Status::Hover),
        ] {
            all.push(Specimen {
                row,
                state: state.to_owned(),
                view: top(fallen(level, status).into()),
            });
        }
    }
    all.push(Specimen {
        row: "No settings",
        state: "rest".to_owned(),
        view: top(device::<()>("Plain voice", Level::Main)
            .icon(Glyph::ADD)
            .into()),
    });
    all
}

/// Sound heads: a sound with a preset at rest, under the mouse and pressed; a plugin with its
/// window key; a sample without presets; a long name cut in the middle; a bus.
fn sound_heads() -> Vec<Specimen> {
    sound_heads_in(demo)
}

/// The same specimens in the colour `colour` of the sound (an application's catalog).
fn sound_heads_in(colour: fn(usize) -> Color) -> Vec<Specimen> {
    use parts::sound_head::{named, sound_head};
    let at = |view: Element<'static, ()>| container(view).center_y(Length::Fill).into();
    let keys = || {
        let key = |letter| {
            parts::word::word(letter)
                .square(crate::standard::scale::SPACE_5)
                .bare()
                .strong()
                .on_press(())
        };
        iced::widget::row![key("M"), key("S")].spacing(crate::standard::scale::SPACE_1)
    };
    let mut all = Vec::new();
    for status in [
        state::Status::Rest,
        state::Status::Hover,
        state::Status::Pressed,
    ] {
        all.push(Specimen {
            row: "Preset",
            state: status.name().to_owned(),
            view: at(sound_head::<()>(Glyph::STAR, colour(1), "Bass")
                .note("Deep sub")
                .on_press(())
                .steps((), ())
                .status(status)
                .into()),
        });
    }
    all.push(Specimen {
        row: "Plugin",
        state: "rest".to_owned(),
        view: at(sound_head::<()>(Glyph::FILTER, colour(2), "Lead")
            .note("Glass lead")
            .on_press(())
            .steps((), ())
            .window(())
            .into()),
    });
    all.push(Specimen {
        row: "No presets",
        state: "rest".to_owned(),
        view: at(sound_head::<()>(Glyph::SCISSORS, colour(3), "Kick")
            .on_press(())
            .into()),
    });
    all.push(Specimen {
        row: "Long name",
        state: "rest".to_owned(),
        view: at(sound_head::<()>(
            Glyph::STAR,
            colour(1),
            "Warm analogue bass with a long name 2",
        )
        .note("A preset with a very long name as well, take 3")
        .on_press(())
        .steps((), ())
        .into()),
    });
    all.push(Specimen {
        row: "Bus",
        state: "rest".to_owned(),
        view: at(sound_head::<()>(Glyph::EXTERNAL, colour(4), "Master")
            .note("Everything you hear")
            .into()),
    });
    // Without icons: the colour is a strip, a sum of sounds has none.
    for (row, head) in [
        ("Strip", named::<()>("Bass").strip(colour(1)).on_press(())),
        (
            "Strip and preset",
            named("Lead")
                .strip(colour(2))
                .note("Glass lead")
                .on_press(())
                .steps((), ()),
        ),
        ("Name alone", named("Master")),
        (
            "Keys at the end",
            named("Lead")
                .strip(colour(2))
                .on_press(())
                .steps((), ())
                .aside(keys()),
        ),
    ] {
        all.push(Specimen {
            row,
            state: "rest".to_owned(),
            view: at(head.into()),
        });
    }
    all
}

/// Lines of a controller's knobs and faders: a line of main faders, one of them away and one with no
/// value yet; words neighbours share above their cells; a sign in the corner of a control; an empty
/// place; a name that loses its first words; a dropdown in the place of a knob.
fn dial_sets() -> Vec<Specimen> {
    use iced::widget::space;
    use parts::fader::fader;
    use parts::knob::knob;
    use parts::knobs::{Cell, Dial, choice, dial, knob_grid, knob_row};
    use parts::select::select;
    type One = Dial<'static, ()>;
    let turn = |name: &'static str, value: f32, words: &'static str| -> One {
        dial(knob(value, demo(1)).on_change(|_| ()), name, words)
    };
    let push = |name: &'static str, value: Option<f32>, words: &'static str| -> One {
        dial(fader(value, demo(1)).on_change(|_| ()), name, words)
    };
    let sign = || {
        container(space())
            .width(crate::standard::scale::SPACE_1_5)
            .height(crate::standard::scale::SPACE_1_5)
            .style(|_| container::background(crate::theme::text_dim()))
    };
    let at = |view: Element<'static, ()>| container(view).center_y(Length::Fill).into();
    let filter = move || {
        [
            turn("Cutoff", 0.55, "1.2 kHz").group("Filter"),
            turn("Resonance", 0.18, "18 %").group("Filter").mark(sign()),
            turn("Env Amount", 0.45, "45 %")
                .group("Filter")
                .mark(sign()),
            turn("Env Decay", 0.3, "320 ms").group("Filter"),
        ]
    };
    let phrase = [
        push("Dynamics", Some(0.62), "62 %"),
        push("Expression", Some(1.0), "100 %"),
        push("Vibrato", Some(0.2), "20 %").away(true),
        push("Release", None, ""),
    ];
    let mics = [
        Some(turn("Reverb", 0.3, "30 %")),
        Some(turn("FreqModDepth", 0.35, "35 %")),
        Some(turn("1 level", 0.8, "\u{2212}2.0 dB").group("Mic")),
        Some(turn("2 level", 0.7, "\u{2212}4.5 dB").group("Mic")),
        Some(push("Attack", Some(0.05), "5 ms").group("Amplifier")),
        Some(push("Decay", Some(0.4), "410 ms").group("Amplifier")),
        None,
        Some(push("Release", Some(0.45), "450 ms").mark(sign())),
    ];
    let moved = |away: bool| {
        let list = select(["Size", "Colour", "Loudness"], Some("Loudness")).on_select(|_| ());
        [
            turn("Rate", 0.55, "2.0 Hz").away(away),
            turn("Amount", 0.3, "30 %").away(away),
            choice(list, "Target").away(away),
        ]
    };
    let of = |row: &'static str, view: Element<'static, ()>| Specimen {
        row,
        state: "rest".to_owned(),
        view: at(view),
    };
    vec![
        of("Row \u{b7} faders", knob_row(phrase)),
        of("Row \u{b7} a shared word", knob_row(filter())),
        of("Row \u{b7} a dropdown", knob_row(moved(false))),
        of("Row \u{b7} a dropdown, away", knob_row(moved(true))),
        // As narrow as a card of a wide window: the list keeps its room.
        of(
            "Row \u{b7} a dropdown, narrow",
            container(knob_row(moved(false))).width(190).into(),
        ),
        of(
            "Grid \u{b7} a dropdown",
            knob_grid(moved(false).map(Cell::from)),
        ),
        of("Grid \u{b7} knobs, faders", knob_grid(mics.map(Cell::from))),
    ]
}

/// Knobs with their words: a row of two, three and four main knobs across a panel, one away; a
/// grid of eight small knobs, and one with a switch and a dropdown across two cells.
fn knob_sets() -> Vec<Specimen> {
    knob_sets_in(demo)
}

/// The same specimens in the colour `colour` of what they belong to (an application's catalog).
fn knob_sets_in(colour: fn(usize) -> Color) -> Vec<Specimen> {
    use parts::knob::knob;
    use parts::knobs::{Cell, dial, knob_columns, knob_grid, knob_row};
    const WORDS: [(&str, f32, &str); 8] = [
        ("Size", 0.7, "70 %"),
        ("Depth", 0.55, "1.8 s"),
        ("Mix", 0.32, "32 %"),
        ("Tone", 0.5, "0.0 dB"),
        ("Speed", 0.2, "120 ms"),
        ("Gain", 0.6, "+3.5 dB"),
        ("Width", 1.0, "100 %"),
        ("Shape", 0.45, "45 %"),
    ];
    let one = move |k: usize, away: bool| {
        let (name, value, words) = WORDS[k % WORDS.len()];
        dial(knob::<()>(value, colour(1)).on_change(|_| ()), name, words).away(away)
    };
    let at = |view: Element<'static, ()>| container(view).center_y(Length::Fill).into();
    let mut all = Vec::new();
    for (row, count, away) in [
        ("Row · two", 2, false),
        ("Row · three", 3, false),
        ("Row · four", 4, false),
        ("Row · three, away", 3, true),
    ] {
        all.push(Specimen {
            row,
            state: "rest".to_owned(),
            view: at(knob_row((0..count).map(|k| one(k, away)))),
        });
    }
    // The same three on the columns of the grid under them.
    all.push(Specimen {
        row: "Columns · three",
        state: "rest".to_owned(),
        view: at(knob_columns((0..3).map(|k| one(k, false)))),
    });
    all.push(Specimen {
        row: "Grid · eight",
        state: "rest".to_owned(),
        view: at(knob_grid((0..8).map(|k| Cell::from(one(k, false))))),
    });
    let mixed = || {
        vec![
            Cell::from(one(0, false)),
            Cell::from(one(1, false)),
            Cell::from(one(2, false)),
            // A knob with no say now: dimmed, as when a switch takes it over.
            Cell::from(one(4, true)),
            Cell::One(parts::check::check(true, "Auto", |_| ()).into()),
            Cell::Two(
                parts::select::select(["Fast", "Slow"], Some("Fast"))
                    .width(Length::Fill)
                    .on_select(|_| ())
                    .into(),
            ),
        ]
    };
    all.push(Specimen {
        row: "Grid · switch, dropdown",
        state: "rest".to_owned(),
        view: at(knob_grid(mixed())),
    });
    all
}

/// The command palette: found rows (keys, a switch on and off, a note, icons and the empty icon
/// cell, the chosen row), and groups side by side with their heads, one folded.
fn palettes() -> Vec<Specimen> {
    use parts::palette::{Tail, columns, foot, group_head, list, row, window};
    let field =
        || Element::from(parts::field::field::<()>("Type a command", "fi").on_input(|_| ()));
    let found = list([
        row(
            "Open file",
            Tail::Keys("Ctrl+O"),
            Some(Some(Glyph::EXTERNAL)),
            true,
            (),
        ),
        row("Save file", Tail::Keys("Ctrl+S"), Some(None), false, ()),
        row(
            "Show the file bar",
            Tail::Switch(true),
            Some(None),
            false,
            (),
        ),
        row(
            "Fit the file list",
            Tail::Switch(false),
            Some(Some(Glyph::CHECK)),
            false,
            (),
        ),
        row("Open: Notes", Tail::Note("recent"), Some(None), false, ()),
    ]);
    let group = |name: &'static str,
                 more: usize,
                 rows: [(&'static str, &'static str); 2],
                 at: Option<usize>| {
        let mut all = vec![group_head(name, more, ())];
        for (index, (words, keys)) in rows.into_iter().enumerate() {
            all.push(row(words, Tail::Keys(keys), None, at == Some(index), ()));
        }
        list(all)
    };
    let groups = columns(
        [
            group(
                "File",
                4,
                [("Open file", "Ctrl+O"), ("Save file", "Ctrl+S")],
                Some(1),
            ),
            group("Edit", 0, [("Undo", "Ctrl+Z"), ("Redo", "Ctrl+Y")], None),
        ],
        [group(
            "View",
            2,
            [("Zoom in", "Ctrl+="), ("Zoom out", "Ctrl+-")],
            None,
        )],
    );
    vec![
        Specimen {
            row: "List",
            state: "rest".to_owned(),
            view: window(
                field(),
                found,
                Some(foot("Up and down to choose", Some("5 of 40".to_owned()))),
                false,
                (),
            ),
        },
        Specimen {
            row: "Groups",
            state: "rest".to_owned(),
            view: window(
                field(),
                groups,
                Some(foot("Left and right for a group", None)),
                true,
                (),
            ),
        },
    ]
}

/// The spinner and the busy line, stopped at the start of a turn and at three eighths.
fn spinners() -> Vec<Specimen> {
    use parts::spinner::{SIZE, line, spinner};
    let mut out: Vec<Specimen> = [("start", 0.0), ("turning", 0.375)]
        .into_iter()
        .map(|(state, turn)| Specimen {
            row: "Spinner",
            state: state.to_owned(),
            view: container(Element::from(spinner(SIZE).at(turn)))
                .center(Length::Fill)
                .into(),
        })
        .collect();
    for (state, turn) in [("start", 0.0), ("turning", 0.375)] {
        out.push(Specimen {
            row: "Busy",
            state: state.to_owned(),
            view: container(line(spinner(SIZE).at(turn), "Loading…"))
                .center(Length::Fill)
                .into(),
        });
    }
    out
}

/// Output meter: silence, quiet, playing, loud (yellow and the start of red), overload (to the
/// top).
fn meters() -> Vec<Specimen> {
    use parts::meter::meter;

    [
        ("silent", 0.0, 0.0),
        ("quiet", 0.40, 0.35),
        ("playing", 0.62, 0.58),
        ("loud", 0.93, 0.90),
        ("clip", 1.0, 1.0),
    ]
    .into_iter()
    .map(|(state, left, right)| Specimen {
        row: "Output",
        state: state.to_owned(),
        view: container(Element::from(meter(left, right)))
            .center(Length::Fill)
            .into(),
    })
    // The Master meter of the inspector: two tall bars with the same scale.
    .chain(
        [
            ("silent", 0.0, 0.0),
            ("quiet", 0.40, 0.35),
            ("playing", 0.62, 0.58),
            ("loud", 0.93, 0.90),
            ("clip", 1.0, 1.0),
        ]
        .into_iter()
        .map(|(state, left, right)| Specimen {
            row: "Master",
            state: state.to_owned(),
            view: container(Element::from(parts::meter::pair(
                left,
                right,
                MASTER_METER_H,
            )))
            .center(Length::Fill)
            .into(),
        }),
    )
    // A reduction: the share taken away, from the right.
    .chain(
        [
            ("silent", 0.0),
            ("quiet", 0.15),
            ("playing", 0.35),
            ("loud", 0.7),
            ("clip", 1.0),
        ]
        .into_iter()
        .map(|(state, taken)| Specimen {
            row: "Reduction",
            state: state.to_owned(),
            view: container(Element::from(
                parts::meter::strip(taken, false, 4.0).reduction(),
            ))
            .width(Length::Fill)
            .center_y(Length::Fill)
            .into(),
        }),
    )
    // The reduction bar of a device head: decibels taken away, from the right.
    .chain(
        [
            ("0 dB", 0.0),
            ("−3 dB", -3.0),
            ("−6 dB", -6.0),
            ("−12 dB", -12.0),
            ("−24 dB", -24.0),
        ]
        .into_iter()
        .map(|(state, db)| Specimen {
            row: "Reduction · head",
            state: state.to_owned(),
            view: container(Element::from(parts::meter::reduction(db)))
                .center(Length::Fill)
                .into(),
        }),
    )
    .collect()
}

/// Readouts of the top bar: BAR · BEAT, RATE with Hz, TIME; the rate field at rest, hovered and
/// being edited.
fn readouts() -> Vec<Specimen> {
    use parts::readout::{self, Cell, Ink};
    use state::Status;

    let piece = |text: &str, ink| (text.to_owned(), ink);
    // Under captions there is no room for the large position: it is a value as the others.
    let cells = |(status, typing): (Status, bool), large: bool| {
        let rate = readout::field("rate", "120").status(status);
        let rate = if typing { rate.focused() } else { rate };
        let position = vec![
            piece("1", Ink::Main),
            piece(".", Ink::Dim),
            piece("1", Ink::Main),
            piece(".", Ink::Dim),
            piece("000", if large { Ink::Small } else { Ink::Main }),
        ];
        let time = vec![
            piece("4", Ink::Main),
            piece("/", Ink::Dim),
            piece("4", Ink::Main),
        ];
        vec![
            Cell::new(
                "BAR · BEAT",
                if large {
                    readout::value_in(position, 7)
                } else {
                    readout::value(position)
                },
            ),
            Cell::new(
                "RATE",
                row![rate, readout::unit("Hz")].align_y(iced::Alignment::End),
            )
            .inset(),
            Cell::new(
                "TIME",
                readout::dressed(
                    time,
                    readout::quiet_field("time", "4/4").status(Status::Rest),
                ),
            )
            .inset(),
        ]
    };
    let states = [
        ("rest", (Status::Rest, false), None),
        ("hover", (Status::Hover, false), None),
        ("edit", (Status::Rest, true), None),
        ("on alert", (Status::Rest, false), Some("REC")),
    ];
    let bare = states.into_iter().map(|(state, shown, alert)| Specimen {
        row: "Top bar",
        state: state.to_owned(),
        // A board that is never on alert keeps no place for the dot; the alert cell can be.
        view: container(match alert {
            None => readout::readout::<()>(cells(shown, true)),
            Some(_) => readout::readout_on::<()>(cells(shown, true), alert),
        })
        .center(Length::Fill)
        .into(),
    });
    // The board as a description list (the default): each value under its caption; on alert the
    // dot and the word in the first caption.
    let captioned = states.into_iter().map(|(state, shown, alert)| {
        let mut board = readout::board::<()>(cells(shown, false));
        if alert.is_some() {
            board = board.alert(alert);
        }
        Specimen {
            row: "Captions",
            state: state.to_owned(),
            view: container(board).center(Length::Fill).into(),
        }
    });
    bare.chain(captioned).collect()
}

/// The top bar as one body: rest; Loop and count-in on, shown as filled keys; recording, with a
/// readout ring and a lit ●.
fn top_bars() -> Vec<Specimen> {
    let specimen = top_bar_specimen;
    [
        ("rest", false, false),
        ("lit", true, false),
        ("recording", true, true),
    ]
    .into_iter()
    .map(|(state, on, recording)| Specimen {
        row: "Top bar",
        state: state.to_owned(),
        view: container(specimen(TOP_BAR_W, on, recording))
            .center(Length::Fill)
            .into(),
    })
    .collect()
}

/// Editor header groups: rest; Snap to scale, Audition and Follow on, shown as filled keys in
/// trays; without captions, as in a cramped row.
fn tool_groups() -> Vec<Specimen> {
    let specimen = tool_group_specimen;
    [
        ("rest", false, true),
        ("lit", true, true),
        ("tight", true, false),
    ]
    .into_iter()
    .map(|(state, on, captions)| Specimen {
        row: "Tool groups",
        state: state.to_owned(),
        view: container(specimen(on, captions))
            .width(TOOL_GROUP_W)
            .center(Length::Fill)
            .into(),
    })
    .collect()
}

/// Surfaces: a window panel at rest and active, a window over a window, menus (including a menu bar
/// menu with a square corner) and tips. Empty and with content filled to the edges, which shows
/// that it ends inside the shape.
fn surfaces() -> Vec<Specimen> {
    fn body(full: bool) -> Element<'static, ()> {
        let inner = container(
            text(if full { "" } else { "Panel" })
                .size(crate::standard::text(crate::standard::scale::TEXT_SM)),
        )
        .width(Length::Fill)
        .height(Length::Fill);
        if full {
            inner.style(workspace).into()
        } else {
            inner.into()
        }
    }
    // The words lie `px-2 py-1` from the edge, as in the sample: the padding of the surface;
    // filled content goes right to the corner's room.
    let pad = |full: bool| -> iced::Padding {
        if full {
            iced::Padding::ZERO
        } else {
            iced::Padding::from([4, 8])
        }
    };
    // A window panel takes no padding of its own: the words lie `px-2 py-1` from its edge, the
    // corner's room included (`surface::offsets`) — the panel's room is added by the panel.
    let panel_body = |full: bool| -> Element<'static, ()> {
        let d = surface::panel_inset();
        let p = surface::offsets(d, pad(full));
        container(body(full))
            .padding(iced::Padding {
                top: p.top - d.y,
                right: p.right - d.x,
                bottom: p.bottom - d.y,
                left: p.left - d.x,
            })
            .into()
    };
    let framed = |view: Element<'static, ()>| -> Element<'static, ()> {
        container(container(view).width(140).height(64))
            .center(Length::Fill)
            .into()
    };
    let look = surface::PanelOptions::default();
    let mut all = Vec::new();
    for (state, full) in [("empty", false), ("full", true)] {
        let kinds: [(&'static str, Element<'static, ()>); 8] = [
            (
                "Panel",
                surface::panel(panel_body(full), 0.0, look, false, None),
            ),
            (
                "Panel active",
                surface::panel(panel_body(full), 1.0, look, false, None),
            ),
            (
                "Dialog",
                surface::padded(body(full), surface::dialog_skin(), pad(full)),
            ),
            (
                "Menu",
                surface::padded(body(full), surface::menu_skin(false), pad(full)),
            ),
            (
                "Bar menu",
                surface::padded(body(full), surface::menu_skin(true), pad(full)),
            ),
            (
                "Tip",
                surface::padded(body(full), surface::tip_skin(), pad(full)),
            ),
            (
                "Note",
                surface::padded(body(full), surface::hint_skin(), pad(full)),
            ),
            (
                "Tiles",
                surface::padded(body(full), surface::tiles_skin(), pad(full)),
            ),
        ];
        for (row, view) in kinds {
            all.push(Specimen {
                row,
                state: state.to_owned(),
                view: framed(view),
            });
        }
        // A window with a scrim over the whole cell: the backdrop shows under it, the window lies
        // in the center.
        // The window is 96 × 48 outside, as `sample-w96 sample-h48` of the sample.
        let skin = surface::dialog_skin();
        let o = surface::offsets(skin.inset(), pad(full));
        all.push(Specimen {
            row: "Modal",
            state: state.to_owned(),
            view: surface::modal(surface::padded(
                container(body(full))
                    .width(Length::Fixed(96.0 - o.left - o.right))
                    .height(Length::Fixed(48.0 - o.top - o.bottom)),
                skin,
                pad(full),
            )),
        });
    }
    all
}

/// A screen sunk into a plate: one, and two side by side with their gap; empty, and with a canvas
/// whose fills reach the corners — a ruler along the top and the ground at the right. The plate is a
/// plain box of the panel's tone and corner with a header of 20.
fn screens() -> Vec<Specimen> {
    use iced::widget::canvas::{self, Canvas, Frame, Geometry};
    use iced::{Point, Rectangle};

    struct Fills;
    impl canvas::Program<()> for Fills {
        type State = ();
        fn draw(
            &self,
            (): &(),
            renderer: &iced::Renderer,
            _theme: &Theme,
            bounds: Rectangle,
            _cursor: iced::mouse::Cursor,
        ) -> Vec<Geometry> {
            let _canvas = crate::canvas::begin(bounds);
            let mut frame = Frame::new(renderer, bounds.size());
            let screen = Rectangle::with_size(bounds.size());
            let ruler = Rectangle::with_size(Size::new(screen.width, 12.0));
            let end = Rectangle::new(
                Point::new(screen.width - 24.0, 12.0),
                Size::new(24.0, screen.height - 12.0),
            );
            crate::canvas::fill_on_screen(&mut frame, ruler, screen, theme::control());
            crate::canvas::fill_on_screen(
                &mut frame,
                end,
                screen,
                look::with(|look| look.materials.tray),
            );
            vec![frame.into_geometry()]
        }
    }
    let screen = |width: Length, filled: bool| -> Element<'static, ()> {
        let inside: Element<'static, ()> = if filled {
            Canvas::new(Fills).width(width).height(Length::Fill).into()
        } else {
            iced::widget::Space::new()
                .width(width)
                .height(Length::Fill)
                .into()
        };
        surface::screen(inside)
    };
    let pad = surface::plate_pad();
    let plate = |inside: Element<'static, ()>| -> Element<'static, ()> {
        let plate = container(inside)
            .width(200)
            .height(88)
            .padding(iced::Padding::from(pad).top(20))
            .style(|_: &Theme| container::Style {
                background: Some(theme::panel().into()),
                border: iced::border::rounded(crate::standard::PANEL.live_r()),
                ..container::Style::default()
            });
        container(plate).center(Length::Fill).into()
    };
    let mut all = Vec::new();
    for (state, filled) in [("empty", false), ("filled", true)] {
        let two = row![
            screen(Length::Fixed(64.0), filled),
            screen(Length::Fill, filled),
        ]
        .spacing(surface::screen_gap());
        for (row, inside) in [("One", screen(Length::Fill, filled)), ("Two", two.into())] {
            all.push(Specimen {
                row,
                state: state.to_owned(),
                view: plate(inside),
            });
        }
    }
    all
}

fn tray() -> Vec<Specimen> {
    let mut all = Vec::new();
    for (row, on_island) in [("On base", false), ("On island", true)] {
        for (state, label) in [("empty", ""), ("with text", "Play  Stop")] {
            let t2 = look::with(|look| look.materials.t2);
            let inside: Element<'static, ()> = container(
                text(label)
                    .font(look::with(|look| look.fonts.head))
                    .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                    .color(t2),
            )
            .center(Length::Fill)
            .into();
            let view = if on_island {
                island::island_padded(tray::tray(inside, Length::Fill, Length::Fill), false, 8.0)
            } else {
                tray::tray(inside, Length::Fill, Length::Fill)
            };
            all.push(Specimen {
                row,
                state: state.to_owned(),
                view,
            });
        }
    }
    all
}

/// A corner of a window in a look of its own: flat ones and one of a material.
fn samples() -> Vec<Specimen> {
    use crate::cast::{Cast, sample};
    use crate::scheme::Palette;
    use lumora_fx::sheet::{Field, Layer, Light, Recipe};
    use lumora_fx::slab::{Bevel, Slab};

    static SHEET: Recipe = Recipe::new(
        [122.0, 128.0, 138.0],
        std::borrow::Cow::Borrowed(&[Layer::Field {
            field: Field::Fine { size: 2.0 },
            seed: 11,
            light: [255.0; 3],
            light_alpha: 0.12,
            dark: [0.0; 3],
            dark_alpha: 0.12,
        }]),
        Light::NONE,
    );
    static DESK: Recipe = Recipe::flat([24.0, 26.0, 30.0]);
    let mut material = Palette::dark();
    material.cast = Some(Cast::new(
        &SHEET,
        &DESK,
        Slab::new([0.08, 0.08], [0.3, 0.3], Some(Bevel::new(1.0, 0.3, 0.3))),
        Color::BLACK.scale_alpha(0.3),
    ));
    [
        ("Dark", Palette::dark()),
        ("Light", Palette::light()),
        ("Material", material),
    ]
    .into_iter()
    .map(|(row, palette)| Specimen {
        row,
        state: "rest".to_owned(),
        view: sample(palette, crate::icon::Icon::STAR).into(),
    })
    .collect()
}

fn choice_cards() -> Vec<Specimen> {
    use parts::choice_card::{ChoiceCard, Face, choice_card};

    let card = |face: Face| -> ChoiceCard<'static, ()> {
        let words = column![
            text("Empty project").size(crate::standard::text(crate::standard::scale::TEXT_SM)),
            text("Nothing but Master")
                .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                .color(theme::text_dim()),
        ]
        .spacing(crate::standard::scale::SPACE_1);
        choice_card(words, face, ()).width(Length::Fixed(180.0))
    };
    let mut out = Vec::new();
    for row in ["way", "template"] {
        let face = |checked: bool| match row {
            "way" => Face::Way { chosen: checked },
            _ => Face::Template { selected: checked },
        };
        for (state, pose) in poses(true) {
            out.push(Specimen {
                row,
                state,
                view: card(face(pose.checked())).status(pose.status()).into(),
            });
        }
        out.push(Specimen {
            row,
            state: "focus".to_owned(),
            view: card(face(false)).focused().into(),
        });
    }
    out
}

/// Choice chips: every state, unselected and selected (`checked`).
fn choice_chips() -> Vec<Specimen> {
    use parts::chips::chip;
    let mut all = Vec::new();
    for (state, pose) in poses(true) {
        let button = chip::<()>("Verse", pose.checked())
            .on_press(())
            .status(pose.status());
        all.push(Specimen {
            row: "Chip",
            state,
            view: container(button).center(Length::Fill).into(),
        });
    }
    // Keyboard focus: the kit's ring outside, the resting look under it.
    all.push(Specimen {
        row: "Chip",
        state: "focus".to_owned(),
        view: container(chip::<()>("Verse", false).on_press(()).focused())
            .center(Length::Fill)
            .into(),
    });
    all
}

/// Tabs: group, small and text kinds × every state, closed and open (`checked`).
fn tab_parts() -> Vec<Specimen> {
    use parts::tab;
    let mut all = Vec::new();
    for (row, kind) in [("Group", 0), ("Small", 1), ("Text", 2)] {
        let make = |active: bool| match kind {
            0 => tab::group::<()>("Editor", active),
            1 => tab::small::<()>("Whole page", active),
            _ => tab::text::<()>("History", active),
        };
        for (state, pose) in poses(true) {
            let button = make(pose.checked()).on_press(()).status(pose.status());
            all.push(Specimen {
                row,
                state,
                view: container(button).center(Length::Fill).into(),
            });
        }
        // Keyboard focus on a resting tab.
        all.push(Specimen {
            row,
            state: "focus".to_owned(),
            view: container(make(false).on_press(()).focused())
                .center(Length::Fill)
                .into(),
        });
    }
    // On a panel that is not the active one.
    for (row, kind) in [("Group, quiet", 0), ("Text, quiet", 1)] {
        for (state, pose) in poses(true) {
            let tab = match kind {
                0 => tab::group::<()>("Editor", pose.checked()),
                _ => tab::text::<()>("History", pose.checked()),
            };
            let button = tab.quiet(true).on_press(()).status(pose.status());
            all.push(Specimen {
                row,
                state,
                view: container(button).center(Length::Fill).into(),
            });
        }
    }
    all
}

/// Segments: the chosen item (`checked`) and an unchosen one in every state; the first, middle and
/// last chosen.
fn segments() -> Vec<Specimen> {
    use parts::segment::{Choice, segment};
    let words = ["50", "100", "150"];
    let mut all = Vec::new();
    let one = |chosen: usize, shown: usize, status: Option<state::Status>, focus: bool| {
        segment(
            words.iter().enumerate().map(|(i, words)| {
                let choice = Choice::new(*words, i == chosen, Some(()));
                let choice = match status {
                    Some(status) if i == shown => choice.status(status),
                    _ => choice,
                };
                if focus && i == chosen {
                    choice.focused()
                } else {
                    choice
                }
            }),
            crate::standard::text(crate::standard::scale::TEXT_SM),
        )
    };
    // The state is shown on the middle item; `checked` makes it the chosen one.
    for (state, pose) in poses(true) {
        let chosen = if pose.checked() { 1 } else { 0 };
        all.push(Specimen {
            row: "Segment",
            state,
            view: container(one(chosen, 1, Some(pose.status()), false))
                .center(Length::Fill)
                .into(),
        });
    }
    for (row, chosen) in [("Chosen first", 0), ("Chosen last", 2)] {
        all.push(Specimen {
            row,
            state: "checked".to_owned(),
            view: container(one(chosen, chosen, None, false))
                .center(Length::Fill)
                .into(),
        });
    }
    // "focus" is keyboard focus on the chosen item.
    all.push(Specimen {
        row: "Segment",
        state: "focus".to_owned(),
        view: container(one(1, 1, None, true)).center(Length::Fill).into(),
    });
    // A count after the words: the kit's count badge, ordinary case.
    all.push(Specimen {
        row: "With count",
        state: "checked".to_owned(),
        view: container(segment(
            [("Samples", 24), ("Instruments", 8), ("Effects", 3)]
                .into_iter()
                .enumerate()
                .map(|(i, (words, count))| Choice::new(words, i == 0, Some(())).count(count)),
            crate::standard::text(crate::standard::scale::TEXT_SM),
        ))
        .center(Length::Fill)
        .into(),
    });
    // Tabs in less and less room: all the counts, those of the others, marks, icons.
    for (state, room) in [
        ("wide", 400.0),
        ("less", 210.0),
        ("little", 185.0),
        ("least", 120.0),
    ] {
        let choices = [("Files", 24), ("Letters", 118), ("Pictures", 36)]
            .into_iter()
            .zip([Glyph::SEARCH, Glyph::ADD, Glyph::CHECK])
            .enumerate()
            .map(|(i, ((words, count), icon))| {
                Choice::new(words, i == 0, Some(())).count(count).icon(icon)
            });
        all.push(Specimen {
            row: "Tabs",
            state: state.to_owned(),
            view: container(Element::from(parts::segment::tabs(choices, room)))
                .center(Length::Fill)
                .into(),
        });
    }
    all
}

/// Word button: standalone, in a tray and on a floating plate × rest, hover, press, on, without an action.
fn word_buttons() -> Vec<Specimen> {
    use Glyph;
    use parts::word::word;
    let mut all = Vec::new();
    let rows = [
        ("Word", false, false, Tone::Neutral),
        ("Word in a tray", true, false, Tone::Neutral),
        ("Word on a float", true, true, Tone::Neutral),
    ]
    .into_iter()
    .chain(
        Tone::ALL
            .into_iter()
            .skip(1)
            .map(|tone| (tone_row("Word", tone), false, false, tone)),
    );
    for (row, in_tray, float, tone) in rows {
        let mut states: Vec<(String, Option<state::Pseudo>)> = poses(true)
            .into_iter()
            .map(|(name, pose)| (name, Some(pose)))
            .collect();
        if tone == Tone::Neutral {
            states.push(("focus".to_owned(), None));
        }
        for (state, pose) in states {
            let mut button = word::<()>("Another")
                .glyph(Glyph::CHEVRON_DOWN)
                .tone(tone)
                .on_press(());
            if in_tray {
                button = button.variant(form::Variant::Ghost);
            }
            match pose {
                Some(pose) => button = button.checked(pose.checked()).status(pose.status()),
                // Keyboard focus: the kit's ring outside, the resting look under it.
                None => button = button.focused(),
            }
            let button: Element<'static, ()> = button.into();
            let button = if float {
                tray::float_keys([button])
            } else if in_tray {
                tray::keys([button])
            } else {
                button
            };
            all.push(Specimen {
                row,
                state,
                view: container(button).center(Length::Fill).into(),
            });
        }
    }
    all
}

fn swatch_picks() -> Vec<Specimen> {
    use parts::swatch_pick::{Form, swatch_pick};

    // Fills are tokens of the look: a bright one (selection color) and one that merges with the
    // background (the edge).
    let (fill, dark) = look::with(|look| (look.materials.sel, look.materials.base));
    let mut out = Vec::new();
    for (row, shape, fill) in [
        ("dot", Form::Dot, fill),
        ("square", Form::Square, fill),
        ("dark dot", Form::Dot, dark),
    ] {
        let pick = move || swatch_pick(fill, 20.0, shape, ()).contrast();
        let states = poses(true)
            .into_iter()
            .map(|(state, pose)| {
                let view: Element<'static, ()> =
                    pick().checked(pose.checked()).status(pose.status()).into();
                (state, view)
            })
            .chain([("focus".to_owned(), pick().focused().into())]);
        for (state, view) in states {
            out.push(Specimen {
                row,
                state,
                view: container(view)
                    .padding(crate::standard::scale::SPACE_2)
                    .into(),
            });
        }
    }
    out
}

fn status() -> Vec<Specimen> {
    ["Ready", "Saved 12:04", "48 kHz · 256 smp"]
        .into_iter()
        .map(|message| Specimen {
            row: "Status bar",
            state: message.to_owned(),
            view: status::status(message),
        })
        .collect()
}

/// How wide the window of a [`status_lines`] sample is.
const LINE_W: f32 = 640.0;

/// The last line of a window at rest, with the panel its tabs open, with long words at the left, and in a
/// narrow window: the name of the step back has left it.
fn status_lines() -> Vec<Specimen> {
    use crate::parts::status_line::{group, item, status_line};
    use crate::standard::scale::{SPACE_2, SPACE_3, TEXT_SM};
    let line = |left: &'static str, open: bool| {
        let small = crate::form::Size::Sm;
        let left = group([
            item(status::said(left)),
            item(status::said("3 ms")).leaves(1),
        ]);
        let tab = |name, open| tab::text(name, open).size(small).on_press(());
        let tabs = row![tab("Console", false), tab("History", open)];
        let key = |words| {
            let ghost = word::word(words).variant(crate::form::Variant::Ghost);
            ghost.size(small).on_press(())
        };
        let right = group([
            item(key("Undo")),
            item(status::said("Rename")).near().leaves(1),
            item(key("100 %")),
        ]);
        let line = status_line(left, status::said_fit("Saved 12:04".to_owned()), right);
        status::strip(line.tabs(tabs, |_| 120.0))
    };
    let list = || {
        let step = |words| text(words).size(crate::standard::text(TEXT_SM));
        let steps = column![step("Rename"), step("Add a file")].spacing(SPACE_2);
        container(steps)
            .padding([SPACE_3, 12.0 + 120.0 + SPACE_2])
            .width(Length::Fill)
    };
    let rows: [(&'static str, Element<'static, ()>, f32); 4] = [
        ("Closed", line("Ready", false), LINE_W),
        (
            "Open",
            column![surface::risen(list(), None), line("Ready", true)].into(),
            LINE_W,
        ),
        (
            "Long words at the left",
            line("The disk is full of samples", false),
            LINE_W,
        ),
        ("Narrow", line("Ready", false), 480.0),
    ];
    (rows.into_iter())
        .map(|(row, view, width)| Specimen {
            row,
            state: String::new(),
            view: container(view).width(width).into(),
        })
        .collect()
}

/// An open menu in its looks, three to a row. The top row is the menu itself; the second is what
/// a row can be besides an item; the third is what opens or scrolls. The captions are in the cells,
/// the columns only count them.
/// A sample under its caption, at the top left of its cell.
fn captioned(
    row: &'static str,
    state: &'static str,
    caption: &'static str,
    view: impl Into<Element<'static, ()>>,
) -> Specimen {
    Specimen {
        row,
        state: state.to_owned(),
        view: container(
            column![
                text(caption)
                    .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                    .color(theme::text_dim()),
                view.into(),
            ]
            .spacing(crate::standard::scale::SPACE_2),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(crate::standard::scale::SPACE_2)
        .into(),
    }
}

/// Alerts: every tone in one line, and with all it takes.
fn alerts() -> Vec<Specimen> {
    use crate::parts::alert::alert;
    let words = [
        "A new version is ready",
        "Shared with the team",
        "The report is sent",
        "The disk is almost full",
        "The file is not saved",
    ];
    let columns = ["1", "2", "3", "4", "5"];
    let mut all = Vec::new();
    for (i, tone) in Tone::ALL.into_iter().enumerate() {
        let (column, name) = (columns[i], tone.name());
        all.push(captioned("Line", column, name, alert(words[i]).tone(tone)));
        let whole = alert(words[i])
            .tone(tone)
            .body("There is no room for it on this disk. Free some and save it again.")
            .action(parts::word::word("Try again").on_press(()))
            .on_close("Dismiss", ());
        all.push(captioned("Whole", column, name, whole));
    }
    all
}

/// Toasts in a corner of a page: one of each kind, a pile, another corner.
fn toasts() -> Vec<Specimen> {
    use crate::parts::toast::{Corner, toast, toasts};
    let page = || iced::widget::space();
    let plain = || toast(1, "Copied to the clipboard");
    let undo = || toast(2, "The page is deleted").action("Undo", ());
    let told = || {
        toast(3, "The file is not saved")
            .tone(Tone::Danger)
            .body("The disk is full. Free some room and save again.")
    };
    let done = || toast(4, "The report is sent").tone(Tone::Live);
    let shown = |state: &str, view: toast::Toasts<'static, ()>| Specimen {
        row: "Toast",
        state: state.to_owned(),
        view: view.into(),
    };
    vec![
        shown("plain", toasts(page(), [plain()], |_| ())),
        shown("action", toasts(page(), [undo()], |_| ())),
        shown("body", toasts(page(), [told()], |_| ())),
        shown("pile", toasts(page(), [plain(), undo(), done()], |_| ())),
        shown(
            "above",
            toasts(page(), [plain(), done()], |_| ()).corner(Corner::Top),
        ),
    ]
}

/// The way to a page: short, with icons, a long one with its middle under a sign.
fn crumbs() -> Vec<Specimen> {
    use crate::parts::breadcrumbs::{breadcrumbs, crumb};
    let way = |words: &[&'static str]| {
        let last = words.len() - 1;
        let steps = words.iter().enumerate().map(|(at, words)| {
            if at == last {
                crumb(*words)
            } else {
                crumb(*words).on_press(())
            }
        });
        steps.collect::<Vec<_>>()
    };
    let long = ["Home", "Reports", "2026", "Spring", "March"];
    let marked = [
        crumb("Home").icon(Glyph::STAR).on_press(()),
        crumb("Reports").on_press(()),
        crumb("March").icon(Glyph::CALENDAR),
    ];
    vec![
        captioned("Way", "1", "short", breadcrumbs(way(&long[..3]))),
        captioned("Way", "2", "icons", breadcrumbs(marked)),
        captioned("Way", "3", "long", breadcrumbs(way(&long))),
        captioned("Way", "4", "at most 3", breadcrumbs(way(&long)).most(3)),
    ]
}

/// Pages: few of them, and the beginning, the middle and the end of many.
fn pages() -> Vec<Specimen> {
    use crate::parts::pagination::pagination;
    let at = |column, caption, page, count| {
        captioned("Pages", column, caption, pagination(page, count, |_| ()))
    };
    vec![
        at("1", "few", 1, 4),
        at("2", "first", 0, 24),
        at("3", "middle", 11, 24),
        at("4", "last", 23, 24),
        at("5", "hundreds", 150, 300),
    ]
}

/// Steps in a row and one under another; one that is wrong, and all done.
fn steppers() -> Vec<Specimen> {
    use crate::parts::stepper::{step, stepper};
    let steps = || {
        [
            step("Address").on_press(()),
            step("Payment"),
            step("Receipt"),
        ]
    };
    let told = || {
        [
            step("Address").body("12 Oak Street"),
            step("Payment").body("Pick a card or an invoice"),
            step("Receipt").body("By mail"),
        ]
    };
    let mut wrong = steps();
    wrong[1] = step("Payment").wrong(true);
    vec![
        captioned("Steps", "1", "second", stepper(steps(), 1)),
        captioned("Steps", "2", "wrong", stepper(wrong, 1)),
        captioned("Steps", "3", "all done", stepper(steps(), 3)),
        captioned("Steps", "4", "upright", stepper(told(), 1).upright()),
    ]
}

/// How far: some shares, the tones, and the piece that goes along at two moments.
fn progresses() -> Vec<Specimen> {
    use crate::parts::progress::progress;
    use std::time::Duration;
    let mut all = Vec::new();
    for (column, caption, share) in [
        ("1", "nothing", 0.0),
        ("2", "a third", 0.33),
        ("3", "all", 1.0),
    ] {
        all.push(captioned("Known", column, caption, progress(share)));
    }
    for (column, caption, at) in [
        ("1", "begins", 350),
        ("2", "middle", 700),
        ("3", "ends", 1050),
    ] {
        let bar = progress(None).at(Duration::from_millis(at));
        all.push(captioned("Unknown", column, caption, bar));
    }
    for (column, tone) in [("1", Tone::Accent), ("2", Tone::Live), ("3", Tone::Danger)] {
        all.push(captioned(
            "Tone",
            column,
            tone.name(),
            progress(0.6).tone(tone),
        ));
    }
    all
}

/// The stand-in of a card, at its full colour and at its palest.
fn skeletons() -> Vec<Specimen> {
    use crate::parts::skeleton::{lines_at, skeleton};
    use crate::standard::scale;
    use std::time::Duration;
    let card = |at: u64| {
        let at = Duration::from_millis(at);
        row![
            skeleton(scale::SPACE_10, scale::SPACE_10).round().at(at),
            lines_at(3, Some(at)),
        ]
        .spacing(scale::SPACE_3)
    };
    vec![
        captioned("Skeleton", "1", "full", card(0)),
        captioned("Skeleton", "2", "pale", card(1000)),
    ]
}

/// Letters in the colour of the name, a picture, a dot, sizes, several in a row.
fn avatars() -> Vec<Specimen> {
    use crate::parts::avatar::{avatar, cut, group};
    use crate::standard::scale;
    let names = ["Ada Lovelace", "Alan Turing", "Grace Hopper", "Linus"];
    // A picture wider than high: two halves of the sky.
    let points = (0..60 * 40).flat_map(|at| {
        let light = at % 60 > 30;
        if light {
            [240, 190, 90, 255]
        } else {
            [70, 110, 160, 255]
        }
    });
    let sky = crate::filter::Picture::from_rgba(60, 40, points.collect());
    let picture = move || cut(&sky, 40).handle;
    let all = row(names.iter().map(|name| avatar(*name).into())).spacing(scale::SPACE_2);
    let marked = row![
        avatar(names[0]).mark(Tone::Live),
        avatar(names[1]).picture(picture()).mark(Tone::Warning),
        avatar(names[2]).mark(Tone::Neutral),
    ]
    .spacing(scale::SPACE_2);
    let sizes = row![
        avatar(names[0]).side(scale::SPACE_5),
        avatar(names[0]),
        avatar(names[0]).side(scale::SPACE_10),
        avatar(names[1]).side(scale::SPACE_10).picture(picture()),
    ]
    .spacing(scale::SPACE_2);
    let many = names
        .map(avatar)
        .into_iter()
        .chain([avatar("Kay").picture(picture())]);
    let pictures = (0..3).map(|_| avatar("Kay").picture(picture()));
    vec![
        captioned("Avatar", "1", "names", all),
        captioned("Avatar", "2", "marked", marked),
        captioned("Avatar", "3", "sizes", sizes),
        captioned("Group", "1", "three and more", group(many.clone(), 3)),
        captioned("Group", "2", "all", group(many, 9)),
        captioned("Group", "3", "pictures", group(pictures, 3)),
    ]
}

/// Folders with files: icons, a chosen row, a shut folder, rows with a press of their own.
fn trees() -> Vec<Specimen> {
    use crate::parts::list_row::list_row;
    use crate::parts::tree::{branch, leaf, tree};
    let file = |words: &'static str| list_row(words).on_press(());
    let plain = tree([
        branch(list_row("Papers"), true, (), move || {
            vec![
                branch(list_row("Letters"), true, (), move || {
                    vec![
                        leaf(file("To the bank").checked(true)),
                        leaf(file("To Ada")),
                    ]
                }),
                leaf(file("Plan")),
            ]
        }),
        branch(list_row("Pictures"), false, (), Vec::new),
    ]);
    let full = tree([
        branch(
            file("Papers").icon(Glyph::STAR).note("3"),
            true,
            (),
            move || {
                vec![
                    leaf(file("Plan").icon(Glyph::CALENDAR).note("2 KB")),
                    leaf(list_row("Locked").icon(Glyph::EYE_OFF)),
                ]
            },
        ),
        branch(
            file("Pictures").icon(Glyph::STAR).note("12"),
            false,
            (),
            Vec::new,
        ),
    ]);
    vec![
        captioned("Tree", "1", "words", plain),
        captioned("Tree", "2", "icons and notes", full),
    ]
}

fn badges() -> Vec<Specimen> {
    use crate::parts::badge::{badge, count};
    let words = ["Draft", "Shared", "Saved", "Low on space", "Not saved"];
    let numbers = [3, 8, 12, 47, 120];
    let marks = ["set by the AI", "default", "auto", "3 places", "locked"];
    let columns = ["1", "2", "3", "4", "5"];
    let mut all = Vec::new();
    for (i, tone) in Tone::ALL.into_iter().enumerate() {
        let (column, name, words) = (columns[i], tone.name(), words[i]);
        all.push(captioned("Words", column, name, badge(words).tone(tone)));
        all.push(captioned(
            "Dot",
            column,
            name,
            badge(words).tone(tone).dot(),
        ));
        all.push(captioned(
            "Wide",
            column,
            name,
            badge(words).tone(tone).dot().wide(),
        ));
        all.push(captioned(
            "Count",
            column,
            name,
            count(numbers[i]).tone(tone),
        ));
        // A small mark is neutral: the columns only change its words.
        all.push(captioned("Small", column, name, badge(marks[i]).small()));
    }
    // A sheet is read by rows.
    all.sort_by_key(|specimen| {
        ["Words", "Dot", "Wide", "Count", "Small"]
            .iter()
            .position(|row| *row == specimen.row)
    });
    all
}

fn dialogs() -> Vec<Specimen> {
    use crate::form::Variant;
    use crate::parts::form_row::form_row;
    use crate::parts::select::select;
    use crate::parts::surface::dialog;
    use crate::parts::word::word;
    const W: f32 = 320.0;
    let cancel = || word("Cancel").on_press(());
    let ask = dialog("Save the changes?")
        .width(W)
        .text("The report was edited after it was last saved.")
        .action(cancel())
        .action(word("Save").variant(Variant::Primary).on_press(()));
    let danger = dialog("Delete the report?")
        .width(W)
        .text("It is removed for everyone it is shared with. This cannot be undone.")
        .aside(word("Help").variant(Variant::Ghost).on_press(()))
        .action(cancel())
        .action(word("Delete").variant(Variant::Danger).on_press(()));
    let body = dialog("Export")
        .width(W)
        .body(
            form_row(
                "Format",
                select(["PDF", "Plain text"], Some("PDF"))
                    .width(W / 2.0)
                    .on_select(|_| ()),
            )
            .label_width(W / 4.0),
        )
        .action(cancel())
        .action(word("Export").variant(Variant::Primary).on_press(()));
    let told = dialog("The printer is offline")
        .width(W)
        .text("Turn it on and try again.")
        .action(word("OK").on_press(()));
    vec![
        captioned("Ask", "1", "a question", ask),
        captioned("Ask", "2", "one that cannot be taken back", danger),
        captioned("More", "1", "with a form", body),
        captioned("More", "2", "one answer", told),
    ]
}

/// Pictures of a few values: a shape over time, a wave under a grey outline, a part of a scale with a pale
/// place behind; each at rest, at work, with a point in the hand, and with nothing to say.
fn plots() -> Vec<Specimen> {
    use crate::parts::plot::{Handle, Line, Mark, Plot, plot};
    use iced::Point;
    const STEPS: u16 = 160;
    let along = |f: &dyn Fn(f32) -> f32| {
        Line::new((0..=STEPS).map(|n| {
            let x = f32::from(n) / f32::from(STEPS);
            Point::new(x, f(x))
        }))
    };
    // The state of a specimen: at work, held, silent.
    let states = [
        ("rest", false, false, false),
        ("lit", true, false, false),
        ("held", false, true, false),
        ("quiet", false, false, true),
    ];
    let points = |screen: Plot<'static, ()>, at: &[(f32, f32)], held: bool| {
        let last = at.len().min(2) - 1;
        (at.iter().enumerate()).fold(screen, |screen, (n, at)| {
            let point = Handle::new(Point::from(*at), "Knee", "30 ms").on_change(|_, _| ());
            screen.handle(if held && n == last {
                point.held()
            } else {
                point
            })
        })
    };
    let said = |line: Line, quiet: bool| if quiet { line.quiet() } else { line };
    let mut all = Vec::new();
    let mut say = |row: &'static str, state: &str, screen: Plot<'static, ()>| {
        all.push(Specimen {
            row,
            state: state.to_owned(),
            view: screen.into(),
        });
    };
    let corners = [
        (0.0, 0.0),
        (0.15, 1.0),
        (0.45, 0.55),
        (0.75, 0.55),
        (1.0, 0.0),
    ];
    for (state, lit, held, quiet) in states {
        let line = Line::new(corners.map(Point::from)).fill(0.0);
        let line = said(line, quiet).running(lit.then_some(0.6));
        let screen = plot(demo(1)).line(line).lit(lit);
        say("Shape", state, points(screen, &corners[1..], held));
    }
    let level = |x: f32| (x * 8.0).min(1.0) * (1.0 - x).powf(0.7);
    let wave = |size: f32, x: f32| 0.5 + size * level(x) * 0.5 * (x * 75.0).sin();
    for (state, lit, held, quiet) in states {
        let screen = plot(demo(1))
            .rule(0.5)
            .line(along(&|x| wave(1.0, x)).fill(0.5).shade())
            .line(along(&|x| 0.5 + level(x) * 0.5).quiet())
            .line(said(along(&|x| wave(0.7, x)).fill(0.5), quiet))
            .now(lit.then_some(0.4))
            .lit(lit);
        let at = [0.125, 0.5].map(|x| (x, 0.5 + level(x) * 0.5));
        say("Time", state, points(screen, &at, held));
    }
    let slope = |x: f32, knee: f32| 0.75 - ((x - knee).max(0.0) * 2.4).powi(2).min(0.75);
    for (state, lit, held, quiet) in states {
        let far = along(&|x| slope(x, 0.7)).fill(0.0);
        let screen = plot(demo(1))
            .wide()
            .ticks([0.25, 0.5, 0.75])
            .line(if quiet { far.quiet() } else { far.pale() })
            .line(said(along(&|x| slope(x, 0.55)).fill(0.0), quiet))
            .lit(lit);
        say("Range", state, points(screen, &[(0.55, 0.75)], held));
    }
    // By itself on a plate: the corners of a card, and a point at the very corner is whole.
    for (state, lit, held, quiet) in states {
        let line = Line::new(corners.map(Point::from)).fill(0.0);
        let screen = plot(demo(1)).line(said(line, quiet)).lit(lit).rounded();
        let at = [(0.0, 0.0), (0.15, 1.0), (1.0, 0.0)];
        say("On a plate", state, points(screen, &at, held));
    }
    // Several things of one picture: a mark each, the scale in words over them.
    for (state, lit, held, quiet) in states {
        let marks = [
            (0.12, Mark::new(demo(0)).square()),
            (0.2, Mark::new(demo(1)).number("1").hollow(quiet)),
            (0.55, Mark::new(demo(2)).number("2").chosen(!quiet)),
            (0.8, Mark::new(demo(3)).number("3").hollow(true)),
        ];
        let height = |x: f32| 0.5 + 0.3 * (-((x - 0.55) * 7.0).powi(2)).exp();
        let screen = plot(crate::theme::text())
            .wide()
            .rule(0.5)
            .top("+6")
            .tick(0.3, "100")
            .tick(0.7, "1k")
            .line(along(&height).fill(0.5).shade().ink(demo(2)))
            .line(said(along(&height), quiet))
            .lit(lit);
        let screen = marks.into_iter().fold(screen, |screen, (x, mark)| {
            let point = Handle::new(Point::new(x, height(x)), "Peak", "1 kHz")
                .on_change(|_, _| ())
                .mark(mark);
            screen.handle(if held && x == 0.55 {
                point.held()
            } else {
                point
            })
        });
        say("Marks", state, screen);
    }
    let states = [
        ("rest", false, false),
        ("lit", true, false),
        ("off", false, true),
    ];
    // A line with what it is compared with: how it was, two more with their names, where it ends.
    for (state, lit, off) in states {
        let falls = |to: f32| Line::new([(0.05, 1.0), (to, 0.0)].map(Point::from));
        let first = [(0.07, 0.8), (0.1, 0.65), (0.14, 0.5)].map(Point::from);
        let screen = plot(demo(1))
            .head()
            .rule(0.0)
            .tick(0.0, "0")
            .tick(0.4, "1 s")
            .tick(0.8, "2 s")
            .guide(0.75, "1.90 s")
            .line(Line::new(first).stems(0.0).quiet())
            .line(falls(0.75).fill(0.0))
            .line(falls(0.4).quiet().dashed().named("short"))
            .line(falls(0.95).quiet().dotted().named("long"))
            .lit(lit)
            .disabled(off);
        say("Compared", state, screen);
    }
    // Things that happen one by one, on two sides of the middle.
    for (state, lit, off) in states {
        let quieter = |n: u16| 0.7_f32.powi(n.into());
        let up = (0..6).map(|n| (0.15 * f32::from(n), 0.5 + 0.5 * quieter(n)));
        let down = (0..5).map(|n| (0.075 + 0.15 * f32::from(n), 0.5 - 0.4 * quieter(n)));
        let screen = plot(demo(1))
            .head()
            .rule(0.5)
            .level(1.0, "L")
            .level(0.0, "R")
            .ticks([0.25, 0.75])
            .tick(0.0, "1")
            .tick(0.5, "2")
            .guide(0.15, "1/8")
            .line(Line::new(up.chain(down).map(Point::from)).stems(0.5))
            .lit(lit)
            .disabled(off);
        say("Stems", state, screen);
    }
    // What was and what was taken from it, from the bottom and from the top; a threshold over both.
    for (state, lit, off) in states {
        let screen = plot(demo(1))
            .level(1.0, "GR")
            .rule(0.75)
            .level(0.5, "\u{2212}12")
            .rule(0.25)
            .level(0.0, "In")
            .line(along(&|x| 0.35 + 0.25 * (x * 21.0).sin()).fill(0.0).shade())
            .line(along(&|x| 1.0 - 0.3 * (x * 21.0).sin().max(0.0)).fill(1.0))
            .line(
                Line::new([(0.0, 0.45), (1.0, 0.45)].map(Point::from))
                    .quiet()
                    .dashed(),
            )
            .lit(lit)
            .disabled(off);
        say("Strip", state, screen);
    }
    all
}

/// A window over a place: at its corner, grown from the same corner, and too large for it.
fn floats() -> Vec<Specimen> {
    use crate::parts::float::{Corner, float, head};
    use crate::parts::list_row::list_row;
    use crate::parts::surface::float_framed;
    use iced::widget::{Column, column, space, stack};
    let corner = Corner {
        right: 40.0,
        bottom: 24.0,
    };
    [
        ("shown", 128.0, 88.0, corner),
        ("grown", 208.0, 136.0, corner),
        (
            "no room",
            208.0,
            136.0,
            Corner {
                right: 160.0,
                ..corner
            },
        ),
    ]
    .into_iter()
    .map(|(state, width, height, corner)| {
        let under =
            Column::with_children((0..7).map(|n| list_row(format!("Row {}", n + 1)).into()));
        let title = text("Details").size(crate::standard::text(crate::standard::scale::TEXT_SM));
        let inside = column![head(title), space().height(Length::Fill)];
        let window = iced::widget::container(float_framed(inside, Some(width))).height(height);
        Specimen {
            row: "Window",
            state: state.to_owned(),
            view: stack![under, float(window, corner, |_| ())].into(),
        }
    })
    .collect()
}

fn form_rows() -> Vec<Specimen> {
    use crate::parts::form_row::form_row;
    use crate::parts::select::select;
    let list = |on: bool| {
        let list = select(["PDF", "Plain text"], Some("PDF")).width(176);
        if on { list.on_select(|_| ()) } else { list }
    };
    vec![
        captioned("Rows", "1", "rest", form_row("Format", list(true))),
        captioned(
            "Rows",
            "2",
            "disabled",
            form_row("Format", list(false)).disabled(true),
        ),
        captioned(
            "More",
            "1",
            "with a note",
            form_row("Format", list(true)).note("New reports are saved in it."),
        ),
        captioned(
            "More",
            "2",
            "a long name",
            form_row("Format of the files that are attached", list(true)),
        ),
        captioned(
            "Form",
            "1",
            "must be given",
            form_row("Format", list(true)).required(true),
        ),
        captioned(
            "Form",
            "2",
            "the name over it",
            form_row("Format", list(true)).required(true).stacked(),
        ),
    ]
}

/// A fold folded, open and with the mouse on its arrow; three folds while one is dragged by its head.
fn folds() -> Vec<Specimen> {
    use crate::parts::fold::fold;
    use iced::widget::{Space, row};
    const W: f32 = 248.0;
    let head = |name: &'static str, value: &'static str| -> Element<'static, ()> {
        row![
            text(name)
                .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                .color(theme::text()),
            Space::new().width(Length::Fill),
            text(value)
                .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                .color(theme::text_dim()),
        ]
        .align_y(iced::Alignment::Center)
        .height(24)
        .into()
    };
    let body = |lines: &[&'static str]| -> Element<'static, ()> {
        iced::widget::Column::with_children(lines.iter().map(|line| {
            text(*line)
                .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                .color(theme::text_dim())
                .into()
        }))
        .spacing(crate::standard::scale::SPACE_1)
        .padding(iced::Padding {
            left: crate::parts::chevron::CELL + crate::standard::scale::SPACE_1,
            ..iced::Padding::ZERO
        })
        .into()
    };
    let page = |open: bool| {
        fold(
            head("Page", "A4 · 2 cm"),
            body(&["Size  A4", "Margins  2 cm", "Columns  1"]),
            open,
        )
        .on_toggle(|_| ())
    };
    let sized = |view: Element<'static, ()>| container(view).width(W).into();
    let arrow = iced::Point::new(crate::parts::chevron::CELL / 2.0, 12.0);
    let hovered = Scripted::settled(
        sized(page(true).into()),
        vec![iced::Event::Mouse(iced::mouse::Event::CursorMoved {
            position: arrow,
        })],
        arrow,
    );
    // Three open folds; the second is taken by its head and carried up over the first.
    let list = || -> Element<'static, ()> {
        crate::reorder::reorder(
            vec![
                fold(head("Page", "A4"), body(&["Size  A4"]), true).into(),
                fold(
                    head("Print", "2 copies"),
                    body(&["Copies  2", "Sides  both"]),
                    true,
                )
                .into(),
                fold(head("Paper", "plain"), body(&["Tray  1"]), true).into(),
            ],
            |_, _| (),
        )
        .spacing(crate::standard::scale::SPACE_1)
        .head(24.0)
        .into()
    };
    let at = |y: f32| iced::Point::new(120.0, y);
    let moved = |y: f32| {
        (
            iced::Event::Mouse(iced::mouse::Event::CursorMoved { position: at(y) }),
            at(y),
        )
    };
    let press = (
        iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
        at(60.0),
    );
    let lifted = Scripted::walked(
        sized(list()),
        vec![press, moved(52.0), moved(30.0), moved(6.0)],
    );
    // The heads of groups in a list: folded, open with where the group lies, under the mouse.
    let groups: Element<'static, ()> = {
        use crate::parts::fold::head;
        let row = |words: &'static str| crate::parts::list_row::list_row(words).on_press(());
        column![
            head("Invoices", false).on_press(()),
            head("Letters", true).after("· 2026 / May").on_press(()),
            row("To the bank"),
            row("To the landlord"),
            head("Receipts", false)
                .status(state::Status::Hover)
                .on_press(()),
        ]
        .into()
    };
    vec![
        captioned("Fold", "1", "folded", sized(page(false).into())),
        captioned("Fold", "2", "open", sized(page(true).into())),
        captioned("Fold", "3", "hover on the arrow", hovered),
        captioned("Reorder", "1", "lifted by its head", lifted),
        captioned("Head", "1", "groups of a list", sized(groups)),
    ]
}

fn dividers() -> Vec<Specimen> {
    use crate::parts::divider::divider;
    let line = |words: &'static str| {
        text(words)
            .size(crate::standard::text(crate::standard::scale::TEXT_SM))
            .color(theme::text())
    };
    vec![captioned(
        "Divider",
        "1",
        "between two rows",
        column![line("Page size"), divider(), line("Margins")],
    )]
}

fn sections() -> Vec<Specimen> {
    sections_of()
}

/// Width of a section cell: an inspector's.
const SECTION_W: f32 = 260.0;

/// The section part's cells: a section with a row under it; a key beside its heading, at rest and
/// under the mouse, as the application has it; a count, as the kit can; both levels together.
fn sections_of() -> Vec<Specimen> {
    use crate::parts::section::{heading, section};
    let line = |words: &'static str| -> Element<'static, ()> {
        container(
            text(words)
                .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                .color(theme::text()),
        )
        .height(crate::standard::scale::SPACE_5)
        .center_y(crate::standard::scale::SPACE_5)
        .into()
    };
    let count = || -> Element<'static, ()> {
        text("3")
            .size(crate::standard::text(crate::standard::scale::TEXT_SM))
            .color(crate::scheme::with(|look| look.materials.t3))
            .into()
    };
    let key = |hover: bool| -> Element<'static, ()> {
        let key = crate::parts::key::key::<()>(Glyph::ADD).on_press(());
        if hover {
            key.status(state::Status::Hover).into()
        } else {
            key.into()
        }
    };
    let cell = |state: &str, view: Element<'static, ()>| Specimen {
        row: "Section",
        state: state.to_owned(),
        view: container(view).width(SECTION_W).into(),
    };
    vec![
        cell("heading", section("Sends", line("Reverb")).into()),
        cell(
            "active",
            section("Sends", line("Reverb")).active(true).into(),
        ),
        cell(
            "active, bold",
            section("Sends", line("Reverb"))
                .active(true)
                .strong(true)
                .into(),
        ),
        cell(
            "with a key",
            section("Sends", line("Reverb")).aside(key(false)).into(),
        ),
        cell(
            "key, hover",
            section("Sends", line("Reverb")).aside(key(true)).into(),
        ),
        cell(
            "with a count",
            section("Sends", line("Reverb")).aside(count()).into(),
        ),
        // The two levels together: the gap between groups is on the sheet, not a word alone.
        cell(
            "levels",
            section(
                "Library",
                column![
                    heading("Recent").group().first(),
                    line("Notes"),
                    line("Drafts"),
                    heading("Shared").group(),
                    line("Photos"),
                ],
            )
            .into(),
        ),
    ]
}

/// The table: a header sorted by its second column, and three rows — at rest, under the mouse,
/// chosen — at two widths: every column stands at 480, the last goes at 260.
fn tables() -> Vec<Specimen> {
    use crate::measure::FontKind;
    use crate::parts::{list_row, table};
    const ROWS: [(&str, &str, &str, &str); 3] = [
        ("Quarterly report", "2.4 MB", "PDF", "12 Mar"),
        ("Invoices", "860 KB", "Folder", "3 Feb"),
        ("Notes", "4 KB", "Text", "1 Jan"),
    ];
    let columns = || {
        vec![
            table::Column::rest("Name"),
            table::Column::fit("Size", ROWS.map(|r| r.1), FontKind::Mono)
                .align(table::Align::End)
                .importance(1),
            table::Column::fit("Type", ROWS.map(|r| r.2), FontKind::Regular).importance(2),
            table::Column::fit("Modified", ROWS.map(|r| r.3), FontKind::Regular).importance(3),
        ]
    };
    [("480", 480.0), ("260", 260.0)]
        .into_iter()
        .map(|(state, width)| {
            let columns = columns();
            let fit = table::fit(&columns, width, 110.0, 0.0);
            let head = table::header(&columns, &fit, Some((1, table::Order::Up)), |_| ());
            let mut list = iced::widget::Column::new().push(head);
            for (at, (name, size, kind, date)) in ROWS.into_iter().enumerate() {
                let cells = table::cells(
                    &columns,
                    &fit,
                    [
                        table::name(name),
                        table::value(size, true),
                        table::value(kind, false),
                        table::value(date, false),
                    ],
                    None,
                );
                let row = list_row::row_of(cells)
                    .height(crate::standard::ROW_LIST)
                    .on_press(());
                list = list.push(match at {
                    1 => row.status(crate::state::Status::Hover),
                    2 => row.checked(true),
                    _ => row,
                });
            }
            Specimen {
                row: "Table",
                state: state.to_owned(),
                view: container(list).width(width).into(),
            }
        })
        .collect()
}

fn selects() -> Vec<Specimen> {
    use crate::parts::select::{Select, select};
    const W: f32 = 176.0;
    const FORMATS: [&str; 4] = ["PDF", "Plain text", "Web page", "Spreadsheet"];
    let formats = |selected: Option<&'static str>| -> Select<'static, &'static str, ()> {
        select(FORMATS, selected).width(W).on_select(|_| ())
    };
    let cell = |row: &'static str,
                state: &'static str,
                caption: &'static str,
                view: Element<'static, ()>| Specimen {
        row,
        state: state.to_owned(),
        view: container(column![
            text(caption)
                .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                .color(theme::text_dim()),
            container(view).padding(iced::Padding {
                top: 8.0,
                ..iced::Padding::ZERO
            }),
        ])
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(8)
        .into(),
    };
    // An open list is the live part after a press on its plate; the mouse then stands at `at`.
    let opened = |part: Select<'static, &'static str, ()>, at: iced::Point| {
        let press =
            iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left));
        Scripted::settled(part.into(), vec![press], at)
    };
    let plate = iced::Point::new(W / 2.0, crate::form::Size::Md.button().height / 2.0);
    let icon = |format: &&'static str| Some(if *format == "Web page" { FOLDER } else { PAPER });
    let long = "Comma-separated values with a header row";
    let filters = || {
        use crate::parts::menu::Entry;
        crate::parts::select::dropdown(
            "Filter",
            vec![
                Entry::group("Kind"),
                Entry::check("Drums", "", true, ()),
                Entry::check("Bass", "", false, ()),
                Entry::Rule,
                Entry::item("Clear filters", "", ()),
            ],
        )
        .name("Filter")
        .width(W)
    };
    // The same menu behind an icon alone: the icon and its arrow, no words.
    let icon_face = || {
        use crate::parts::menu::Entry;
        crate::parts::select::dropdown("", vec![Entry::item("Clear filters", "", ())])
            .glyph(Glyph::ADD)
            .name("Filter")
    };

    vec![
        cell("Closed", "1", "rest", formats(Some("PDF")).into()),
        cell(
            "Closed",
            "2",
            "hover",
            formats(Some("PDF")).status(state::Status::Hover).into(),
        ),
        cell(
            "Closed",
            "3",
            "pressed",
            formats(Some("PDF")).status(state::Status::Pressed).into(),
        ),
        cell("More", "1", "focus", formats(Some("PDF")).focused().into()),
        cell(
            "More",
            "2",
            "disabled",
            select(FORMATS, Some("PDF")).width(W).into(),
        ),
        cell(
            "More",
            "3",
            "a long value",
            select([long], Some(long)).width(W).on_select(|_| ()).into(),
        ),
        cell(
            "Words",
            "1",
            "nothing chosen",
            formats(None).placeholder("Choose a format").into(),
        ),
        cell(
            "Words",
            "2",
            "with an icon",
            formats(Some("Web page")).icons(icon).into(),
        ),
        cell(
            "Words",
            "3",
            "ghost",
            formats(Some("PDF"))
                .variant(crate::form::Variant::Ghost)
                .into(),
        ),
        // A menu of several sections with the face of a select: filters, folders.
        cell("Menu face", "1", "rest", filters().into()),
        cell(
            "Menu face",
            "2",
            "hover",
            filters().status(state::Status::Hover).into(),
        ),
        cell(
            "Menu face",
            "3",
            "open",
            Scripted::settled(
                filters().into(),
                vec![iced::Event::Mouse(iced::mouse::Event::ButtonPressed(
                    iced::mouse::Button::Left,
                ))],
                plate,
            ),
        ),
        cell("Icon face", "1", "rest", icon_face().into()),
        cell("Icon face", "2", "on", icon_face().checked(true).into()),
        cell(
            "Icon face",
            "3",
            "ghost",
            icon_face().variant(crate::form::Variant::Ghost).into(),
        ),
        cell(
            "Open",
            "1",
            "open",
            opened(formats(Some("Plain text")), plate),
        ),
        cell(
            "Open",
            "2",
            "open, with icons",
            opened(formats(Some("Web page")).icons(icon), plate),
        ),
        cell(
            "Open",
            "3",
            "open, an option that cannot be chosen",
            opened(
                formats(Some("PDF")).entry(|format, entry| {
                    if *format == "Spreadsheet" {
                        entry.unavailable("no data")
                    } else {
                        entry
                    }
                }),
                plate,
            ),
        ),
    ]
}

fn menus() -> Vec<Specimen> {
    use menu::Entry;
    const W: f32 = 200.0;
    let plain = || -> Vec<Entry<()>> {
        vec![
            Entry::item("Cut", "Ctrl+X", ()),
            Entry::item("Copy", "Ctrl+C", ()),
            Entry::check("Snap", "", true, ()),
            Entry::Rule,
            Entry::item("Undo", "Ctrl+Z", ()).note("Moved"),
            Entry::item("Paste", "Ctrl+V", ()).disabled(true),
            Entry::item("Select all", "Ctrl+A", ()).unavailable("empty"),
            Entry::Gap,
            Entry::group("View"),
            Entry::sub("Zoom", vec![Entry::item("100 %", "", ())]).note("100 %"),
        ]
    };
    let icons = || -> Vec<Entry<()>> {
        vec![
            Entry::item("Open", "Ctrl+O", ()),
            Entry::check("Pinned", "", true, ()),
            Entry::item("Close", "Ctrl+W", ()).icon(Glyph::CLOSE),
        ]
    };
    let long = || -> Vec<Entry<()>> {
        (1..=20)
            .map(|n| Entry::item(format!("Item {n}"), "Ctrl+K", ()))
            .collect()
    };
    // A long list with its search: what the window shows for `typed` (`select(..).search`).
    let searched = |typed: &'static str| -> Vec<Entry<()>> {
        std::iter::once(Entry::search(
            typed,
            menu::SearchWords::new("Search", "No matches"),
            |_| (),
        ))
        .chain(
            (1..=40)
                .filter(|n| n.to_string().contains(typed))
                .map(|n| Entry::item(format!("Item {n}"), "Ctrl+K", ())),
        )
        .collect()
    };
    // The list a window drives: twenty rows in two groups, every third starred, the ninth ticked.
    let stars = |only: bool, mouse: Option<iced::Point>| -> Element<'static, ()> {
        let mut entries = vec![
            Entry::search("", menu::SearchWords::new("Search", "No matches"), |_| ()).only(
                Glyph::STAR_FILLED,
                only,
                "Only favourites",
                (),
            ),
        ];
        for (at, group) in ["First", "Second"].into_iter().enumerate() {
            entries.push(Entry::group(group));
            entries.extend(
                (at * 10 + 1..=at * 10 + 10)
                    .filter(|n| !only || n % 3 == 0)
                    .map(|n| {
                        Entry::check(format!("Item {n}"), "", n == 9, ()).star(
                            n % 3 == 0,
                            "Favourite",
                            (),
                        )
                    }),
            );
        }
        let list = menu::list(entries, W).height(menu::height_for(10, 1));
        let list: Element<'static, ()> = container(list).width(W).into();
        match mouse {
            Some(at) => Scripted::settled(
                list,
                vec![iced::Event::Mouse(iced::mouse::Event::CursorMoved {
                    position: at,
                })],
                at,
            ),
            None => list,
        }
    };
    // Where the middle of the plain row `k` is, from the top left of the box.
    let row_at = |k: usize| iced::Point::new(100.0, 6.0 + 20.0 * k as f32 + 10.0);
    let moved =
        |at: iced::Point| iced::Event::Mouse(iced::mouse::Event::CursorMoved { position: at });

    let cell = |row: &'static str,
                state: &'static str,
                caption: &'static str,
                left: f32,
                view: Element<'static, ()>| Specimen {
        row,
        state: state.to_owned(),
        view: container(column![
            text(caption)
                .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                .color(theme::text_dim()),
            container(view).padding(iced::Padding {
                top: 8.0,
                left,
                ..iced::Padding::ZERO
            }),
        ])
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(4)
        .into(),
    };
    let still = |entries, hover| menu::open_view(entries, W, hover);

    let tipped = vec![
        Entry::item("Cut", "Ctrl+X", ()),
        Entry::item("Copy", "Ctrl+C", ()).tip("Puts a copy on the clipboard"),
        Entry::item("Paste", "Ctrl+V", ()),
    ];
    let with_sub = vec![
        Entry::item("Cut", "Ctrl+X", ()),
        Entry::item("Copy", "Ctrl+C", ()),
        Entry::sub(
            "Arrange",
            vec![
                Entry::item("To front", "", ()),
                Entry::item("To back", "", ()),
                Entry::item("Align left", "", ()),
            ],
        ),
        Entry::item("Paste", "Ctrl+V", ()),
    ];
    let field = vec![
        Entry::item("Cut", "Ctrl+X", ()),
        Entry::edit("Draft 2", "F2", |_| (), (), ()),
        Entry::item("Paste", "Ctrl+V", ()),
    ];
    // Items that stand for things with colours of their own: a dot each in the icon column.
    let dots = vec![
        Entry::check("Off", "", false, ()),
        Entry::group("Follow"),
        Entry::item("North", "", ()).dot(demo(0)),
        Entry::item("South", "", ()).dot(demo(1)),
        Entry::item("East", "", ())
            .dot(demo(2))
            .unavailable("itself"),
    ];

    vec![
        cell("Menu", "1", "rest", 0.0, still(plain(), None)),
        cell("Menu", "2", "hover", 0.0, still(plain(), Some(1))),
        cell("Menu", "3", "icons", 0.0, still(icons(), Some(2))),
        cell(
            "Rows",
            "1",
            "hover on a disabled item",
            0.0,
            still(plain(), Some(5)),
        ),
        cell("Rows", "2", "a row with a field", 0.0, still(field, None)),
        cell("Dots", "1", "dots of colour", 0.0, still(dots, Some(2))),
        // A context menu open on a row: the row it is about keeps a ring of the selection colour.
        cell(
            "Dots",
            "2",
            "a context menu's target",
            0.0,
            Scripted::of(
                menu::context_entries(
                    crate::parts::list_row::list_row("North").on_press(()),
                    vec![
                        Entry::item("Rename", "F2", ()),
                        Entry::item("Remove", "Del", ()),
                    ],
                )
                .marks_target()
                .into(),
                vec![
                    iced::Event::Mouse(iced::mouse::Event::ButtonPressed(
                        iced::mouse::Button::Right,
                    )),
                    iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                        iced::mouse::Button::Right,
                    )),
                ],
                iced::Point::new(60.0, 10.0),
            ),
        ),
        cell(
            "Rows",
            "3",
            "the tip of an item",
            210.0,
            Scripted::of(still(tipped, Some(1)), vec![moved(row_at(1))], row_at(1)),
        ),
        cell(
            "Open",
            "1",
            "a submenu",
            0.0,
            Scripted::of(still(with_sub, None), vec![moved(row_at(2))], row_at(2)),
        ),
        cell(
            "Open",
            "2",
            "a long list, at the top",
            0.0,
            still(long(), None),
        ),
        cell(
            "Open",
            "3",
            "a long list, scrolled, a row lit",
            0.0,
            Scripted::of(
                still(long(), Some(9)),
                vec![iced::Event::Mouse(iced::mouse::Event::WheelScrolled {
                    delta: iced::mouse::ScrollDelta::Pixels { x: 0.0, y: -80.0 },
                })],
                // Over the bar: the wheel scrolls, and no row is under the mouse on the way.
                iced::Point::new(W - 14.0, row_at(5).y),
            ),
        ),
        // The search of a long list: empty, typed (the window keeps the rows found),
        // and a row of the found ones lit.
        cell(
            "Search",
            "1",
            "a search, empty",
            0.0,
            still(searched(""), None),
        ),
        cell(
            "Search",
            "2",
            "typed, scrolled down",
            0.0,
            Scripted::of(
                still(searched("1"), None),
                vec![iced::Event::Mouse(iced::mouse::Event::WheelScrolled {
                    delta: iced::mouse::ScrollDelta::Pixels { x: 0.0, y: -200.0 },
                })],
                // Over the bar: the wheel scrolls the rows; the search stays above them.
                iced::Point::new(W - 14.0, row_at(6).y),
            ),
        ),
        cell(
            "Search",
            "3",
            "nothing found",
            0.0,
            still(searched("zz"), None),
        ),
        // The list a window drives: at its tick, with stars and the key beside the search.
        cell("List", "1", "at its tick, stars", 0.0, stars(false, None)),
        cell(
            "List",
            "2",
            "a star on the row under the mouse",
            0.0,
            stars(false, Some(row_at(2))),
        ),
        cell("List", "3", "only the starred", 0.0, stars(true, None)),
        // Right of the star: the padding of the row and of the box, and the bar.
        cell(
            "List",
            "4",
            "the mouse on the star",
            0.0,
            stars(false, Some(iced::Point::new(W - 37.0, row_at(2).y))),
        ),
    ]
}

/// A specimen that has lived through a few events: the first frame hands `events` to the part with
/// the mouse at `at` (from the part's top left corner), so a sheet shows what only the mouse opens
/// or moves: a submenu, a tip, a scrolled list.
struct Scripted {
    content: Element<'static, ()>,
    events: Vec<iced::Event>,
    at: iced::Point,
    /// Where the mouse is at each event (empty: at `at` for all); the mouse ends at `at`.
    path: Vec<iced::Point>,
    /// The events happened long enough ago for their motion to be over, and the mouse is still
    /// where they left it.
    settled: bool,
}

impl Scripted {
    /// The same as [`Scripted::of`], but the frame is taken after the press circle and the fades
    /// have run out, with the mouse still at `at`.
    fn settled(
        content: Element<'static, ()>,
        events: Vec<iced::Event>,
        at: iced::Point,
    ) -> Element<'static, ()> {
        Element::new(Self {
            content,
            events,
            at,
            path: Vec::new(),
            settled: true,
        })
    }

    /// A hand that moves: each event with the mouse at its own point (a drag), the frame taken with
    /// the mouse at the last point.
    fn walked(
        content: Element<'static, ()>,
        steps: Vec<(iced::Event, iced::Point)>,
    ) -> Element<'static, ()> {
        let at = steps.last().map_or(iced::Point::ORIGIN, |(_, at)| *at);
        let (events, path) = steps.into_iter().unzip();
        Element::new(Self {
            content,
            events,
            at,
            path,
            settled: true,
        })
    }

    fn of(
        content: Element<'static, ()>,
        events: Vec<iced::Event>,
        at: iced::Point,
    ) -> Element<'static, ()> {
        Element::new(Self {
            content,
            events,
            at,
            path: Vec::new(),
            settled: false,
        })
    }
}

impl iced::advanced::Widget<(), Theme, iced::Renderer> for Scripted {
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn state(&self) -> iced::advanced::widget::tree::State {
        iced::advanced::widget::tree::State::new(false)
    }

    fn tag(&self) -> iced::advanced::widget::tree::Tag {
        iced::advanced::widget::tree::Tag::of::<bool>()
    }

    fn children(&self) -> Vec<iced::advanced::widget::Tree> {
        vec![iced::advanced::widget::Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut iced::advanced::widget::Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &mut self,
        tree: &mut iced::advanced::widget::Tree,
        renderer: &iced::Renderer,
        limits: &iced::advanced::layout::Limits,
    ) -> iced::advanced::layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn update(
        &mut self,
        tree: &mut iced::advanced::widget::Tree,
        event: &iced::Event,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn iced::advanced::Clipboard,
        shell: &mut iced::advanced::Shell<'_, ()>,
        viewport: &iced::Rectangle,
    ) {
        let done = tree.state.downcast_mut::<bool>();
        if *done {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
            return;
        }
        *done = true;
        // A tip waits for the mouse to rest; a sheet is one frame.
        #[cfg(any(test, feature = "testing"))]
        crate::tip::hurry(true);
        let at = layout.position() + (self.at - iced::Point::ORIGIN);
        #[cfg(any(test, feature = "testing"))]
        if self.settled {
            let ago = crate::motion::RIPPLE * 2;
            crate::motion::freeze(crate::motion::now().checked_sub(ago));
        }
        for (k, event) in self.events.iter().chain(std::iter::once(event)).enumerate() {
            let mut messages = Vec::new();
            let mut own = iced::advanced::Shell::new(&mut messages);
            let here = self.path.get(k).map_or(at, |point| {
                layout.position() + (*point - iced::Point::ORIGIN)
            });
            // What the mouse opened is shown open, not on its way.
            #[cfg(any(test, feature = "testing"))]
            crate::testing::set_motion(
                self.settled
                    || !matches!(
                        event,
                        iced::Event::Mouse(
                            iced::mouse::Event::ButtonPressed(_)
                                | iced::mouse::Event::CursorMoved { .. }
                        )
                    ),
            );
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                layout,
                iced::mouse::Cursor::Available(here),
                renderer,
                clipboard,
                &mut own,
                viewport,
            );
        }
        #[cfg(any(test, feature = "testing"))]
        {
            crate::tip::hurry(false);
            crate::testing::set_motion(true);
            if self.settled {
                crate::motion::freeze(None);
            }
        }
        shell.invalidate_layout();
    }

    fn draw(
        &self,
        tree: &iced::advanced::widget::Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &iced::advanced::renderer::Style,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::mouse::Cursor,
        viewport: &iced::Rectangle,
    ) {
        let cursor = if self.settled {
            iced::mouse::Cursor::Available(layout.position() + (self.at - iced::Point::ORIGIN))
        } else {
            cursor
        };
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut iced::advanced::widget::Tree,
        layout: iced::advanced::Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &iced::Rectangle,
        translation: iced::Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, (), Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

/// Icons of the row sheets: a folder and a sheet of paper.
const FOLDER: Glyph = Glyph::line("folder", "M2.5 4.5h4l1.5 1.5h5.5v6.5h-11z");
const PAPER: Glyph = Glyph::line("paper", "M4.5 2.5h4.5l2.5 2.5v8.5h-7zM9 2.5v2.5h2.5");

/// A cell of the row sheets: what it shows in words, and under them the rows, 240 wide.
fn rows_cell(
    row: &'static str,
    state: &'static str,
    caption: &'static str,
    rows: Vec<Element<'static, ()>>,
) -> Specimen {
    Specimen {
        row,
        state: state.to_owned(),
        view: container(column![
            text(caption)
                .size(crate::standard::text(crate::standard::scale::TEXT_SM))
                .color(theme::text_dim()),
            container(
                column(rows)
                    .width(240)
                    .spacing(crate::standard::LIST_ROW.live().gap)
            )
            .padding(iced::Padding {
                top: 8.0,
                ..iced::Padding::ZERO
            }),
        ])
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(4)
        .into(),
    }
}

/// A list row in each of its states, and with what it can hold.
fn list_rows() -> Vec<Specimen> {
    use crate::parts::list_row::list_row;
    let plain = |status| {
        list_row("Quarterly report")
            .icon(PAPER)
            .note("2 MB")
            .status(status)
            .on_press(())
    };
    let one = |row, state, caption, part: crate::parts::list_row::ListRow<'static, ()>| {
        rows_cell(row, state, caption, vec![part.into()])
    };
    vec![
        one("Row", "1", "rest", plain(state::Status::Rest)),
        one("Row", "2", "hover", plain(state::Status::Hover)),
        one("Row", "3", "disabled", plain(state::Status::Disabled)),
        one(
            "Chosen",
            "1",
            "chosen",
            plain(state::Status::Rest).checked(true),
        ),
        one(
            "Chosen",
            "2",
            "chosen, hover",
            plain(state::Status::Hover).checked(true),
        ),
        one(
            "Chosen",
            "3",
            "chosen, disabled",
            plain(state::Status::Disabled).checked(true),
        ),
        one(
            "Found",
            "1",
            "just found",
            plain(state::Status::Rest).found(1.0),
        ),
        one(
            "Found",
            "2",
            "found, going out",
            plain(state::Status::Rest).found(0.4),
        ),
        one(
            "Found",
            "3",
            "found and chosen",
            plain(state::Status::Rest).checked(true).found(1.0),
        ),
        one(
            "Words",
            "1",
            "words alone",
            list_row("Quarterly report")
                .status(state::Status::Rest)
                .on_press(()),
        ),
        one(
            "Words",
            "2",
            "a long name",
            list_row("Quarterly report for the northern region, final")
                .icon(PAPER)
                .note("2 MB")
                .status(state::Status::Rest)
                .on_press(()),
        ),
        one(
            "Words",
            "3",
            "a part at the end, hover",
            list_row("Quarterly report for the northern region")
                .icon(PAPER)
                .trailing(icon::view(Glyph::CLOSE, chevron::CELL, theme::text_dim()))
                .status(state::Status::Hover)
                .on_press(()),
        ),
    ]
}

/// All the look's tokens as swatches, five in a row.
fn swatches() -> Vec<Specimen> {
    let m = look::with(|look| look.materials);
    let rows: [(&'static str, [(&'static str, Color); 5]); 4] = [
        (
            "Surface",
            [
                ("base", m.base),
                ("raise", m.raise),
                ("tray", m.tray),
                ("status", m.status),
                ("edge", m.island_edge),
            ],
        ),
        (
            "Text and lines",
            [
                ("t1", m.t1),
                ("t2", m.t2),
                ("t3", m.t3),
                ("icon", m.icon),
                ("hair", m.hair),
            ],
        ),
        (
            "Signal",
            [
                ("live", m.live),
                ("danger", look::with(|look| look.colors.danger)),
                ("sel", m.sel),
                ("warning", look::with(|look| look.colors.warning)),
                ("hover", m.hover),
            ],
        ),
        (
            "Own",
            [
                ("demo-1", demo(0)),
                ("demo-2", demo(1)),
                ("demo-3", demo(2)),
                ("demo-4", demo(3)),
                ("demo-5", demo(4)),
            ],
        ),
    ];
    let mut all = Vec::new();
    for (row, swatches) in rows {
        for (at, (name, color)) in swatches.into_iter().enumerate() {
            all.push(Specimen {
                row,
                state: (at + 1).to_string(),
                view: swatches::swatch(name, color),
            });
        }
    }
    all
}

/// Backing of an "on an island" specimen: `raise`, and none on a reference sheet.
fn island_ground() -> Option<Color> {
    (!BARE.get()).then(|| look::with(|look| look.materials.raise))
}

/// A specimen on an island (`raise`): knobs and sliders live on panels.
fn on_island(view: Element<'static, ()>) -> Element<'static, ()> {
    let raise = island_ground();
    container(view)
        .center(Length::Fill)
        .style(move |_: &Theme| container::Style {
            background: raise.map(Into::into),
            ..container::Style::default()
        })
        .into()
}

/// A specimen cell: the view centered, `width` wide.
fn control_cell(view: Element<'static, ()>, width: f32) -> Element<'static, ()> {
    container(container(view).width(Length::Fixed(width)))
        .center(Length::Fill)
        .into()
}

/// Width of the top bar specimen: half a window and help with a mark, without the command field.
const TOP_BAR_W: f32 = 900.0;

/// Width of the editor header group specimen: four groups with captions and room at the edges.
const TOOL_GROUP_W: f32 = 600.0;

/// A bar of keys in groups with rules between them, as an application's top bar; `on` lights the
/// keys that can be on, `recording` the key that records.
fn top_bar_specimen(width: f32, on: bool, recording: bool) -> Element<'static, ()> {
    use parts::key::key;
    use parts::top_bar::{Piece, body, group, line, rule};
    let lit = |icon: Glyph| -> Element<'static, ()> { key(icon).checked(on).on_press(()).into() };
    let flat = |icon: Glyph| -> Element<'static, ()> { key(icon).on_press(()).into() };
    let record: Element<'static, ()> = key(Glyph::CLOSE)
        .checked(recording)
        .tone(if recording { Tone::Live } else { Tone::Neutral })
        .on_press(())
        .into();
    container(body(line([
        Piece::from(group([
            flat(Glyph::CHEVRON_LEFT),
            flat(Glyph::CHEVRON_RIGHT),
        ])),
        Piece::from(rule()),
        Piece::from(group([lit(Glyph::CHECK), record, lit(Glyph::CHEVRON_UP)])),
        Piece::from(rule()),
        Piece::from(group([flat(Glyph::CHEVRON_DOWN)])),
    ])))
    .width(width)
    .into()
}

/// Groups of keys in trays with captions, as a tool strip; `on` lights the first key of each
/// group, without `captions` the groups stand bare, as in a tight row.
fn tool_group_specimen(on: bool, captions: bool) -> Element<'static, ()> {
    use parts::key::key;
    use parts::tool_group::{group, line};
    let keys = |icons: &[Glyph]| -> Vec<Element<'static, ()>> {
        icons
            .iter()
            .enumerate()
            .map(|(at, &icon)| key(icon).checked(on && at == 0).on_press(()).into())
            .collect()
    };
    let words = |caption: &'static str| captions.then_some(caption);
    line([
        group(words("VIEW"), keys(&[Glyph::CHECK, Glyph::CLOSE])),
        group(
            words("MOVE"),
            keys(&[Glyph::CHEVRON_LEFT, Glyph::CHEVRON_UP, Glyph::CHEVRON_RIGHT]),
        ),
    ])
    .into()
}

thread_local! {
    /// A sheet that lays specimens straight on the panel, without the island under them; the
    /// application's theme sheet sets it, the kit's own sheets never do.
    static BARE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The window's ground under a specimen.
fn workspace(_: &Theme) -> container::Style {
    container::Style {
        background: Some(theme::workspace().into()),
        ..container::Style::default()
    }
}

/// The gap around a sheet and between its cells, logical pixels.
const PAD: f32 = 12.0;
const GAP: f32 = 8.0;
/// The column of row names and the line of state names.
const LABEL_W: f32 = 120.0;
const HEADER_H: f32 = 20.0;

/// The names of a sheet's rows and columns, in the order they first come.
fn dimensions(specimens: &[Specimen]) -> (Vec<&'static str>, Vec<String>) {
    let mut rows = Vec::new();
    let mut columns: Vec<String> = Vec::new();
    for specimen in specimens {
        if !rows.contains(&specimen.row) {
            rows.push(specimen.row);
        }
        if !columns.contains(&specimen.state) {
            columns.push(specimen.state.clone());
        }
    }
    (rows, columns)
}

/// The logical size of a part's sheet: just the grid.
pub fn sheet_size(part: &Part) -> Size {
    let (rows, columns) = dimensions(&(part.specimens)());
    let width = 2.0 * PAD + LABEL_W + columns.len() as f32 * (part.cell.0 + GAP);
    let height = 2.0 * PAD + HEADER_H + rows.len() as f32 * (part.cell.1 + GAP);
    Size::new(width.ceil(), height.ceil())
}

/// The colour a part's sheet lies on: the panel or the window's base.
pub fn ground(part: &Part) -> Color {
    look::with(|look| match part.ground {
        Ground::Panel => theme::panel(),
        Ground::Base => look.materials.base,
    })
}

/// A part's sheet: its specimens in a grid, a row per `row` and a column per `state`, with
/// their names; an empty cell where a row has no such state.
pub fn sheet(part: &Part) -> Element<'static, ()> {
    let mut specimens = (part.specimens)();
    let (rows, columns) = dimensions(&specimens);
    let (w, h) = part.cell;
    let label = |words: String| {
        text(words)
            .size(crate::standard::text(crate::standard::scale::TEXT_SM))
            .color(theme::text_dim())
    };
    let mut header = row![container(text("")).width(LABEL_W)].spacing(GAP);
    for state in &columns {
        header = header.push(container(label(state.clone())).width(w));
    }
    let mut grid = column![container(header).height(HEADER_H)].spacing(GAP);
    for name in rows {
        let mut line =
            row![container(label(name.to_owned())).width(LABEL_W).center_y(h)].spacing(GAP);
        for state in &columns {
            let at = specimens
                .iter()
                .position(|specimen| specimen.row == name && &specimen.state == state);
            let view: Element<'static, ()> = match at {
                Some(at) => specimens.remove(at).view,
                None => text("").into(),
            };
            line = line.push(container(view).width(w).height(h).center(Length::Fill));
        }
        grid = grid.push(line);
    }
    container(grid).padding(PAD).into()
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::testing::golden::{Files, References};
    use crate::testing::{self, Choice};

    pub(crate) fn golden_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("golden")
    }

    /// The reference sheets. What differs is drawn beside the other pictures of the workspace, and for a copy of
    /// the crate on its own among the temporary files.
    pub(crate) fn references() -> References {
        let files = Files {
            read: testing::read_png,
            write: testing::write_png,
            picture: testing::write_png,
        };
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let diff = if workspace.join("Cargo.lock").is_file() && workspace.join("crates").is_dir() {
            workspace.join("render-out/golden-diff/lumora-kit")
        } else {
            std::env::temp_dir().join("lumora-kit-golden-diff")
        };
        References::new(golden_dir(), diff, "LUMORA_BLESS", files)
    }

    /// Parts that take the mouse, and whether they can be switched on (`:checked`).
    const INTERACTIVE: [(&str, bool); 16] = [
        ("key", true),
        ("word", true),
        ("chips", true),
        ("tab", true),
        ("segment", true),
        ("check", true),
        ("radio", true),
        ("controls", true),
        ("choice_card", true),
        ("swatch_pick", true),
        ("knob", false),
        ("fader", false),
        ("slider", false),
        ("controls_slider", false),
        ("link", false),
        ("name_field", false),
    ];

    /// Parts that carry a [`Tone`]: the toggle and the button.
    const TONED: [(&str, &str); 2] = [("key", "Key"), ("word", "Word")];

    /// Like the pseudo-classes of a style sheet, every part that takes the mouse shows every state
    /// (`rest`, `hover`, `pressed`, `disabled`) and, if it can be on, the same switched on; the
    /// toggle and the button show every tone.
    #[test]
    fn every_part_shows_its_states_and_tones() {
        let mut missing = Vec::new();
        for (name, checkable) in INTERACTIVE {
            let part = CATALOG
                .iter()
                .find(|part| part.name == name)
                .expect("an interactive part has a row");
            let specimens = (part.specimens)();
            let (rows, columns) = dimensions(&specimens);
            for (state, _) in poses(checkable) {
                if !columns.contains(&state) {
                    missing.push(format!("{name}: no column `{state}`"));
                }
            }
            if let Some((_, row)) = TONED.iter().find(|(part, _)| *part == name) {
                for tone in Tone::ALL {
                    let wanted = tone_row(row, tone);
                    if !rows.contains(&wanted) {
                        missing.push(format!("{name}: no row `{wanted}`"));
                    }
                    for (state, _) in poses(true) {
                        let shown = specimens
                            .iter()
                            .any(|specimen| specimen.row == wanted && specimen.state == state);
                        if !shown {
                            missing.push(format!("{name}: `{wanted}` has no `{state}`"));
                        }
                    }
                }
            }
        }
        assert!(missing.is_empty(), "{missing:#?}");
    }

    /// What is switched off does not look alive: in every row that shows `disabled`, on or not, the
    /// picture is another one than at rest.
    #[test]
    fn what_is_switched_off_does_not_look_alive() {
        let mut alike = Vec::new();
        for part in CATALOG {
            let shown = |row: &str, state: &str| {
                let found = (part.specimens)().into_iter();
                let mut found = found.filter(|one| one.row == row && one.state == state);
                let size = Size::new(part.cell.0, part.cell.1);
                Some(testing::pixels(found.next()?.view, size, 1.0))
            };
            let (rows, _) = dimensions(&(part.specimens)());
            for row in rows {
                for (rest, off) in [("rest", "disabled"), ("checked", "checked + disabled")] {
                    if let (Some(rest), Some(off)) = (shown(row, rest), shown(row, off))
                        && rest == off
                    {
                        alike.push((part.name, row));
                    }
                }
            }
        }
        assert!(alike.is_empty(), "look alive when switched off: {alike:#?}");
    }

    /// Every part of the core has a row in the catalog: a part file without one fails here.
    #[test]
    fn every_part_has_a_row() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/parts");
        let named: Vec<&str> = CATALOG.iter().map(|part| part.name).collect();
        // Not parts to look at: pieces of other parts.
        let pieces = ["mod", "number"];
        let mut missing = Vec::new();
        for entry in std::fs::read_dir(&dir).expect("parts") {
            let path = entry.expect("file").path();
            let Some(name) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            if path.extension().is_some_and(|ext| ext == "rs")
                && !pieces.contains(&name)
                && !named.contains(&name)
            {
                missing.push(name.to_owned());
            }
        }
        assert!(
            missing.is_empty(),
            "parts without a row in the catalog: {missing:?}"
        );
    }

    /// The kit's reference sheets: every part of the catalog in the samples Dark and Light at
    /// ×1, against `golden/<part>-<theme>.png` (`LUMORA_BLESS=1` writes them anew). The look of the parts is the
    /// kit's own: an application that changes it sees it here first.
    #[test]
    fn every_part_matches_its_sheet() {
        // The package on crates.io has no sheets (`exclude` in Cargo.toml): nothing to compare.
        if !golden_dir().is_dir() {
            return;
        }
        let references = references();
        let mut failures = Vec::new();
        // A sample is painted on the spot: a sheet does not depend on when its thread is done.
        crate::cast::inline(true);
        for theme in testing::SAMPLES {
            testing::update(|choice| {
                *choice = Choice {
                    theme,
                    ..Choice::default()
                };
            });
            for part in CATALOG {
                let size = sheet_size(part);
                let actual = testing::program(sheet(part), size, ground(part), (0.0, 0.0));
                let name = format!("{}-{}", part.name, theme.name().to_lowercase());
                failures.extend(references.check(&name, &actual).err());
            }
        }
        testing::rebuild();
        assert!(failures.is_empty(), "{failures:#?}");
    }
}
