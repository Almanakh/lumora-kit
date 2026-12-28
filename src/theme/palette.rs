//! Colour data of the look: the token set (`Tokens`), the materials of the raised-island style
//! (`Materials`), the scroll bar fit and the two sample palettes, dark and light.
//! An application keeps its own palettes and theme names; it may use the samples as its own dark
//! and light themes.

use iced::Color;

/// Colours that have a value of their own in a theme; other colours are derived from them.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Tokens {
    /// Background of panels (sidebar, inspector, toolbars).
    pub panel: Color,
    /// Background of work areas (editors, canvases, text fields).
    pub workspace: Color,
    /// Background of the narrow icon strip on the left, also used for the status bar.
    pub activity: Color,
    /// Background of the title and menu bar.
    pub title: Color,
    /// Background of an inactive tab.
    pub tab: Color,
    /// Border between panels and frame of fields.
    pub edge: Color,
    /// Soft row separator, quieter than `edge`.
    pub edge_soft: Color,
    /// A soft line between inspector sections for themes whose material hides `edge_soft`;
    /// `None` means `edge_soft`.
    pub soft_rule: Option<Color>,
    /// Fill of a button or field on a panel.
    pub control: Color,
    /// Fill of a button under the mouse.
    pub control_hover: Color,
    /// Fill of a tree or list row under the mouse.
    pub hover: Color,
    /// Background of the selected row and of selected text.
    pub selection: Color,
    /// Label of an unavailable menu item.
    pub menu_off: Color,
    /// Shortcut keys of an unavailable menu item, paler than its label.
    pub menu_off_keys: Color,
    /// Normal text.
    pub text: Color,
    /// Secondary labels.
    pub text_dim: Color,
    /// Third-level text: section labels, meta data, counters, disabled text.
    pub text_faint: Color,
    /// Text drawn on top of a bright accent or signal fill.
    pub text_on_accent: Color,
    /// The accent: selection, focus, things that are on. Words in it are fitted to their ground.
    pub accent: Color,
    /// Solid fill of a lit toggle or main button; text on it is white.
    pub accent_fill: Color,
    /// Fill under something live (a lit "running" button), darker than `live` so a white icon
    /// reads on it.
    pub live_fill: Color,
    /// Something live: running, playing, "all is well", the lit part of a level meter.
    pub live: Color,
    /// Danger: an error, something armed or recording, a level that clips.
    pub danger: Color,
    /// Warning: yellow, distinct from orange so that the two signals are not confused.
    pub warning: Color,
    /// Lines of a grid.
    pub grid: Color,
    /// The stronger lines of a grid: every n-th line, group boundaries.
    pub grid_strong: Color,
    /// The finest lines of a grid.
    pub grid_faint: Color,
    /// Deepest background, darker than the work area: the track of a level meter, a row under
    /// an editor.
    pub trough: Color,
    /// Thin "glass" scroll bar over a grid.
    pub scroll_glass: Color,
    /// The same scroll bar, wider and stronger, when the mouse is near it.
    pub scroll_near: Color,
    /// Background of a value tooltip.
    pub tip_bg: Color,
    /// The current position on a strip or in a list that runs by itself.
    pub position: Color,
    /// Backdrop seen in the gaps between panels.
    pub panel_well: Color,
    /// Highlight along the top edge of glass.
    pub glass_top: Color,
    /// Outline of glass.
    pub glass_edge: Color,
    /// Frame of a dialog window.
    pub dialog_edge: Color,
    /// Background of a card, and of a window above the window.
    pub card: Color,
    /// Rail of a slider, and track of a switch that is off.
    pub slider_rail: Color,
    /// Handle of a slider.
    pub slider_handle: Color,
    /// Fill of a slider at rest.
    pub slider_fill: Color,
    /// Colours of a series (chart lines, coloured blocks), taken in turn.
    pub series: [Color; 6],
    /// Quiet series colours for items without a colour of their own: "dust" with a saturation of
    /// 0.04; khaki, sage, denim, mauve, lightness -/+/-/+. None is orange, the warning hue.
    pub series_quiet: [Color; 4],
    /// Frame of a selected item on a canvas.
    pub selected_edge: Color,
    /// Share of the series colour in the fill of its block (a light canvas needs more).
    pub series_fill: f32,
    /// Opacity of the frame of a series block.
    pub series_edge: f32,
    /// How much of its paint a playing series block takes. Below 1 its frame and its notes turn
    /// bright instead.
    pub series_pour: f32,
    /// The colour the paint of every series turns to in a playing block.
    pub series_burn: Color,
    /// How far it turns: 0 — each series plays in its own colour, 1 — all in that one.
    pub series_burn_share: f32,
    /// What is drawn on such a block, once the share is above 0.
    pub series_burn_ink: Color,
    /// Strength of the light the playing line leaves behind it; 0 — none.
    pub trail: f32,
    /// The panels of a window that lies on its scene ([`crate::light::world::ground`]) are of smoked glass with a
    /// clear edge; 0 — they are plain.
    pub glass: f32,
    /// The line of light round a panel; clear — there is none.
    pub rim: Color,
    /// Strength of black shadows and panel outlines: weaker on a light theme.
    pub shade: f32,
}

/// Record red, one for all themes and materials: signals are not part of the material.
pub const REC: Color = Color::from_rgb8(0xe8, 0x39, 0x4a);
/// Hairline edge around the red dot of a board on alert (`readout`). The recording line has the
/// canvas colour at its sides instead (`light::line`).
pub(crate) const REC_KEYLINE: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.45,
};

/// Dark theme. Neutral, a ladder of tone and no borders: the window, a panel, a card on it and a
/// button are each a step lighter than the one before; edges and lips are clear.
pub const DARK: Tokens = Tokens {
    panel: Color::from_rgb8(0x1f, 0x21, 0x25),
    workspace: Color::from_rgb8(0x1a, 0x1c, 0x20),
    activity: Color::from_rgb8(0x05, 0x05, 0x06),
    title: Color::from_rgb8(0x05, 0x05, 0x06),
    tab: Color::from_rgb8(0x1f, 0x21, 0x25),
    edge: Color::from_rgb8(0x29, 0x2b, 0x31),
    edge_soft: Color::from_rgb8(0x1f, 0x21, 0x25),
    soft_rule: Some(Color::from_rgba8(0x1f, 0x21, 0x25, 0.0)),
    control: Color::from_rgb8(0x30, 0x33, 0x3a),
    control_hover: Color::from_rgb8(0x39, 0x3c, 0x44),
    hover: Color::from_rgb8(0x28, 0x2a, 0x2f),
    selection: Color::from_rgb8(0x3b, 0x3e, 0x45),
    menu_off: Color::from_rgb8(0x5f, 0x64, 0x6d),
    menu_off_keys: Color::from_rgb8(0x4a, 0x4e, 0x55),
    text: Color::from_rgb8(0xf1, 0xf2, 0xf4),
    text_dim: Color::from_rgb8(0xb2, 0xb6, 0xbe),
    text_faint: Color::from_rgb8(0x9d, 0xa3, 0xac),
    text_on_accent: Color::from_rgb8(0x11, 0x12, 0x15),
    accent: Color::from_rgb8(0xe9, 0xea, 0xec),
    accent_fill: Color::from_rgb8(0xe9, 0xea, 0xec),
    live_fill: Color::from_rgb8(0x3d, 0x7a, 0x52),
    live: Color::from_rgb8(0x6c, 0xc4, 0x8a),
    danger: REC,
    // `warning` and the series are what the template `theme::hue` derives for this panel from
    // `Hues::STANDARD` (a test holds them equal).
    warning: Color::from_rgb8(0xff, 0x9c, 0x43),
    grid: Color::from_rgb8(0x21, 0x23, 0x27),
    grid_strong: Color::from_rgb8(0x34, 0x36, 0x3d),
    grid_faint: Color::from_rgb8(0x1d, 0x1f, 0x23),
    trough: Color::from_rgb8(0x14, 0x15, 0x18),
    scroll_glass: Color::from_rgba8(0xff, 0xff, 0xff, 0.1),
    scroll_near: Color::from_rgba8(0xff, 0xff, 0xff, 0.35),
    tip_bg: Color::from_rgba8(0x0b, 0x0c, 0x0e, 0.94),
    position: Color::from_rgb8(0xe8, 0xea, 0xed),
    panel_well: Color::from_rgb8(0x05, 0x05, 0x06),
    glass_top: Color::from_rgba8(0xff, 0xff, 0xff, 0.0),
    glass_edge: Color::from_rgba8(0xff, 0xff, 0xff, 0.0),
    // The tone of a button: a window over the window may not dim it, and the plates under it are
    // almost of its tone.
    dialog_edge: Color::from_rgb8(0x30, 0x33, 0x3a),
    card: Color::from_rgb8(0x29, 0x2b, 0x31),
    slider_rail: Color::from_rgb8(0x2c, 0x2f, 0x35),
    slider_handle: Color::from_rgb8(0xe4, 0xe6, 0xea),
    slider_fill: Color::from_rgb8(0xc9, 0xcc, 0xd2),
    series: [
        Color::from_rgb8(0x9c, 0xad, 0x74),
        Color::from_rgb8(0x6f, 0xb5, 0xc4),
        Color::from_rgb8(0xb5, 0x8c, 0xc8),
        Color::from_rgb8(0xd0, 0x8f, 0x9c),
        Color::from_rgb8(0x92, 0x98, 0xaa),
        Color::from_rgb8(0x6a, 0x8f, 0x86),
    ],
    series_quiet: [
        Color::from_rgb8(0x93, 0x8e, 0x73),
        Color::from_rgb8(0xa0, 0xc1, 0xb5),
        Color::from_rgb8(0x7b, 0x90, 0xa5),
        Color::from_rgb8(0xc5, 0xb1, 0xc9),
    ],
    selected_edge: Color::WHITE,
    series_fill: 0.255,
    series_edge: 0.0,
    series_pour: 1.0,
    series_burn: Color::WHITE,
    series_burn_share: 0.0,
    series_burn_ink: Color::BLACK,
    trail: 0.0,
    glass: 0.0,
    rim: Color::TRANSPARENT,
    shade: 1.0,
};

/// Light theme: the same ladder the other way, each step darker: a white panel on the window
/// `#E6E8EC`, a card `#F3F4F6`, a button `#ECEEF1`; accent `#16181C`. Signal colours are darker so
/// that they read on a light background.
pub const LIGHT: Tokens = Tokens {
    panel_well: Color::from_rgb8(0xee, 0xf0, 0xf3),
    panel: Color::WHITE,
    workspace: Color::from_rgb8(0xfb, 0xfb, 0xfc),
    activity: Color::from_rgb8(0xe6, 0xe8, 0xec),
    title: Color::from_rgb8(0xe6, 0xe8, 0xec),
    tab: Color::WHITE,
    edge: Color::from_rgb8(0xf4, 0xf5, 0xf7),
    edge_soft: Color::WHITE,
    soft_rule: Some(Color::from_rgba8(0xff, 0xff, 0xff, 0.0)),
    control: Color::from_rgb8(0xec, 0xee, 0xf1),
    control_hover: Color::from_rgb8(0xe6, 0xe8, 0xec),
    hover: Color::from_rgb8(0xf0, 0xf1, 0xf4),
    selection: Color::from_rgb8(0xe9, 0xeb, 0xee),
    menu_off: Color::from_rgb8(0x9a, 0xa0, 0xa9),
    menu_off_keys: Color::from_rgb8(0xb3, 0xb8, 0xbf),
    text: Color::from_rgb8(0x11, 0x13, 0x18),
    text_dim: Color::from_rgb8(0x47, 0x4c, 0x55),
    text_faint: Color::from_rgb8(0x58, 0x5d, 0x66),
    text_on_accent: Color::from_rgb8(0x11, 0x13, 0x18),
    accent: Color::from_rgb8(0x16, 0x18, 0x1c),
    accent_fill: Color::from_rgb8(0x16, 0x18, 0x1c),
    live_fill: Color::from_rgb8(0x2e, 0x7d, 0x4f),
    live: Color::from_rgb8(0x2e, 0x8a, 0x55),
    danger: REC,
    // Derived by the template, as in `DARK`: the light side of the same meanings.
    warning: Color::from_rgb8(0xa3, 0x4d, 0x00),
    grid: Color::from_rgb8(0xf1, 0xf2, 0xf4),
    grid_strong: Color::from_rgb8(0xc9, 0xcd, 0xd3),
    grid_faint: Color::from_rgb8(0xf7, 0xf8, 0xf9),
    trough: Color::from_rgb8(0xf1, 0xf2, 0xf5),
    scroll_glass: Color::from_rgba8(0x00, 0x00, 0x00, 0.1),
    scroll_near: Color::from_rgba8(0x00, 0x00, 0x00, 0.35),
    tip_bg: Color::from_rgba8(0xff, 0xff, 0xff, 0.96),
    position: Color::from_rgb8(0x1d, 0x20, 0x24),
    glass_top: Color::from_rgba8(0x00, 0x00, 0x00, 0.0),
    glass_edge: Color::from_rgba8(0x00, 0x00, 0x00, 0.0),
    dialog_edge: Color::WHITE,
    card: Color::from_rgb8(0xf3, 0xf4, 0xf6),
    slider_rail: Color::from_rgb8(0xd3, 0xd6, 0xdb),
    slider_handle: Color::WHITE,
    slider_fill: Color::from_rgb8(0x8a, 0x90, 0x99),
    selected_edge: Color::from_rgb8(0x1d, 0x20, 0x24),
    series: [
        Color::from_rgb8(0x53, 0x62, 0x2c),
        Color::from_rgb8(0x1e, 0x69, 0x77),
        Color::from_rgb8(0x69, 0x43, 0x7a),
        Color::from_rgb8(0x81, 0x47, 0x55),
        Color::from_rgb8(0x4b, 0x50, 0x60),
        Color::from_rgb8(0x30, 0x49, 0x38),
    ],
    series_fill: 0.28,
    series_edge: 0.0,
    series_pour: 1.0,
    series_burn: Color::WHITE,
    series_burn_share: 0.0,
    series_burn_ink: Color::BLACK,
    trail: 0.0,
    glass: 0.0,
    rim: Color::TRANSPARENT,
    shade: 0.48,
    series_quiet: [
        Color::from_rgb8(0x6c, 0x68, 0x4d),
        Color::from_rgb8(0x79, 0x99, 0x8d),
        Color::from_rgb8(0x56, 0x69, 0x7e),
        Color::from_rgb8(0x9c, 0x89, 0xa0),
    ],
    ..DARK
};

fn mix(from: Color, toward: Color, share: f32) -> Color {
    Color {
        r: from.r + (toward.r - from.r) * share,
        g: from.g + (toward.g - from.g) * share,
        b: from.b + (toward.b - from.b) * share,
        a: from.a,
    }
}

/// WCAG contrast of two colours: picks Dark or Light text for a custom theme.
fn contrast(a: Color, b: Color) -> f32 {
    super::accent::contrast(a, b)
}

/// Contrast as the screen will show it: both colours rounded to 8 bits per channel (without
/// rounding, a small margin of the quiet text was lost).
pub fn on_screen(a: Color, b: Color) -> f32 {
    let eight_bit = |c: Color| {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Color::from_rgb8(q(c.r), q(c.g), q(c.b))
    };
    contrast(eight_bit(a), eight_bit(b))
}

/// Materials of the raised-island style: matte islands, sunken trays, edges and shadows. These
/// are the raw values of a theme: only `crate::scheme` reads them, parts take them from the look.
/// A layer next to [`Tokens`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Materials {
    /// Window background.
    pub base: Color,
    /// Island panel.
    pub raise: Color,
    /// Sunken tray under groups of buttons.
    pub tray: Color,
    /// Status bar.
    pub status: Color,
    /// Separators and grid.
    pub hair: Color,
    /// Outline of buttons and fields, a little more visible than `hair`.
    pub hair_strong: Color,
    /// Top edge of an island (a light cut).
    pub island_edge: Color,
    /// Outline of an island and its soft shadow below.
    pub island_shade: Color,
    /// Shadow inside a tray, from the top.
    pub tray_shade: Color,
    /// Light edge under a tray.
    pub tray_lip: Color,
    /// Plate under the cursor.
    pub hover: Color,
    /// Button icon at rest.
    pub icon: Color,
    /// Main text.
    pub t1: Color,
    /// Second-level text.
    pub t2: Color,
    /// Quiet text.
    pub t3: Color,
    /// Something live, as light: the glow of a lit "running" button. Same meaning as
    /// `Tokens::live`; a theme may give the light its own shade.
    // TODO: one value with `Tokens::live`; the themes in use still differ.
    pub live: Color,
    /// Selection (default).
    pub sel: Color,
    /// A button that is on: its backing; see `on_glow` for its light and `lip` for the light cut at
    /// the top.
    pub on: Color,
    /// Colour of the light of a button that is on.
    pub on_glow: Color,
    /// Light cut at the top of a button that is on.
    pub lip: Color,
    /// Backing of a lit "running" button under the `live` light.
    // TODO: one value with `Tokens::live_fill`; the themes in use still differ.
    pub live_fill: Color,
    /// Cell of a grid of toggles: backing gradient, top to bottom.
    pub cell: [Color; 2],
    /// Press ripple: a light circle (dark on a light theme) from the click point. `ripple` is the
    /// live one, which fades out towards the end; `ripple_hold` is the still one of a held press.
    pub ripple: Color,
    /// The ripple frozen in the middle of its motion (see `ripple`).
    pub ripple_hold: Color,
    /// Knob and slider: body of the knob and the slider cap, gradient top to bottom.
    pub knob: [Color; 2],
    /// Track under the knob arc and under a slider.
    pub track: Color,
    /// Slider thumb: gradient top to bottom; the same in all sample themes.
    pub thumb: [Color; 2],
    /// Body of a role pad: gradient top to bottom.
    pub ctl: [Color; 2],
    /// Plate of a button with a word and of a closed list: gradient top to bottom (the ring is
    /// `plate_edge`). One material for both, so that they do not drift apart.
    pub plate: [Color; 2],
    /// Ring around the plate.
    pub plate_edge: Color,
    /// Output meter: bottom to top green, yellow, red. All three are darker on a light theme, to
    /// keep 3 : 1 against the track.
    pub level: [Color; 3],
    /// The position line as light: white, dark on a light theme; its glow and the ring of the
    /// current cell have the same colour.
    // TODO: one value with `Tokens::position`; the themes in use still differ.
    pub position: Color,
    /// Line under the header and above the status bar: `None` is the theme's usual border; a theme
    /// may set its own, glowing with `frame_glow`.
    pub frame: Option<Color>,
    /// Glow of the `frame` line (its strength at Glow 100 %).
    pub frame_glow: Color,
    /// Opacity of the outline of an island "at work", before its fit to 3 : 1.
    pub focus_ring: f32,
    /// Opacity of the dashed outline of a target that waits for a sample: 0.55, and 0.8 in Light.
    pub waiting: f32,
    /// Share of black in the line of the selection: 0, and 0.4 in Light, where the plain colour is
    /// too pale for a line.
    pub sel_ink: f32,
    /// Opacity of the halo around the line of the selection; 0 — there is none.
    pub sel_halo: f32,
}

impl Materials {
    /// Values of the dark theme.
    pub const DARK: Self = Self {
        base: Color::from_rgb8(0x05, 0x05, 0x06),
        raise: Color::from_rgb8(0x1f, 0x21, 0x25),
        tray: Color::from_rgb8(0x17, 0x18, 0x1b),
        status: Color::from_rgb8(0x05, 0x05, 0x06),
        hair: Color::from_rgba8(0xff, 0xff, 0xff, 0.0),
        hair_strong: Color::from_rgba8(0xff, 0xff, 0xff, 0.0),
        island_edge: Color::from_rgba8(0xff, 0xff, 0xff, 0.0),
        island_shade: Color::from_rgba8(0x00, 0x00, 0x00, 0.0),
        tray_shade: Color::from_rgba8(0x00, 0x00, 0x00, 0.0),
        tray_lip: Color::from_rgba8(0xff, 0xff, 0xff, 0.0),
        hover: Color::from_rgba8(0xff, 0xff, 0xff, 0.07),
        icon: Color::from_rgb8(0xb2, 0xb6, 0xbe),
        t1: Color::from_rgb8(0xf4, 0xf5, 0xf7),
        t2: Color::from_rgb8(0xb2, 0xb6, 0xbe),
        t3: Color::from_rgb8(0x9d, 0xa3, 0xac),
        live: Color::from_rgb8(0x5f, 0xd3, 0x8d),
        sel: Color::from_rgb8(0x97, 0x9c, 0xa5),
        on: Color::from_rgb8(0x34, 0x37, 0x3d),
        on_glow: Color::from_rgb8(0xe9, 0xea, 0xec),
        lip: Color::from_rgba8(0xff, 0xff, 0xff, 0.0),
        live_fill: Color::from_rgb8(0x2a, 0x7a, 0x4c),
        cell: [
            Color::from_rgb8(0x1a, 0x1c, 0x20),
            Color::from_rgb8(0x15, 0x16, 0x1a),
        ],
        ripple: Color::from_rgba8(0xff, 0xff, 0xff, 0.22),
        ripple_hold: Color::from_rgba8(0xff, 0xff, 0xff, 0.11),
        knob: [
            Color::from_rgb8(0x3c, 0x3f, 0x47),
            Color::from_rgb8(0x3c, 0x3f, 0x47),
        ],
        track: Color::from_rgb8(0x34, 0x37, 0x3e),
        thumb: [
            Color::from_rgb8(0xf4, 0xf5, 0xf7),
            Color::from_rgb8(0xc9, 0xcc, 0xd2),
        ],
        ctl: [
            Color::from_rgb8(0x30, 0x33, 0x3a),
            Color::from_rgb8(0x30, 0x33, 0x3a),
        ],
        plate: [
            Color::from_rgb8(0x30, 0x33, 0x3a),
            Color::from_rgb8(0x30, 0x33, 0x3a),
        ],
        plate_edge: Color::from_rgba8(0xff, 0xff, 0xff, 0.0),
        level: [
            Color::from_rgb8(0x5f, 0xd3, 0x8d),
            Color::from_rgb8(0xe6, 0xd3, 0x6a),
            Color::from_rgb8(0xff, 0x6b, 0x63),
        ],
        position: Color::WHITE,
        frame: None,
        frame_glow: Color::from_rgba8(0x00, 0x00, 0x00, 0.0),
        focus_ring: 0.18,
        waiting: 0.55,
        sel_ink: 0.0,
        sel_halo: 0.0,
    };

    /// Light: its own surfaces and text, roles darker so that they read on a light background.
    /// The gaps between islands are `base`.
    pub const LIGHT: Self = Self {
        base: Color::from_rgb8(0xe6, 0xe8, 0xec),
        raise: Color::WHITE,
        tray: Color::from_rgb8(0xf1, 0xf2, 0xf5),
        status: Color::from_rgb8(0xe6, 0xe8, 0xec),
        hair: Color::from_rgba8(0x14, 0x19, 0x23, 0.0),
        hair_strong: Color::from_rgba8(0x14, 0x19, 0x23, 0.0),
        island_edge: Color::from_rgba8(0xff, 0xff, 0xff, 0.0),
        island_shade: Color::from_rgba8(0x14, 0x19, 0x23, 0.0),
        tray_shade: Color::from_rgba8(0x14, 0x19, 0x23, 0.0),
        tray_lip: Color::from_rgba8(0xff, 0xff, 0xff, 0.0),
        hover: Color::from_rgba8(0x14, 0x19, 0x23, 0.06),
        icon: Color::from_rgb8(0x4b, 0x50, 0x59),
        t1: Color::from_rgb8(0x0e, 0x10, 0x14),
        t2: Color::from_rgb8(0x47, 0x4c, 0x55),
        t3: Color::from_rgb8(0x58, 0x5d, 0x66),
        // Quieter than a graphic needs on white: what has to be seen (a ring, a line, a tick) is
        // fitted to its ground by the part that draws it.
        sel: Color::from_rgb8(0x73, 0x78, 0x82),
        on: Color::from_rgb8(0xe1, 0xe4, 0xe8),
        on_glow: Color::from_rgb8(0x46, 0x6e, 0xc8),
        lip: Color::from_rgba8(0xff, 0xff, 0xff, 0.0),
        cell: [
            Color::from_rgb8(0xec, 0xee, 0xf2),
            Color::from_rgb8(0xe3, 0xe6, 0xeb),
        ],
        // Press ripple: starts at .22 white (Dark) / .14 dark (Light) and fades; the still "pressed"
        // frame is the middle of the motion (a circle of 1.25 button sizes, about 0.52 of the initial
        // opacity): .11 / .07.
        ripple: Color::from_rgba8(0x14, 0x19, 0x23, 0.14),
        ripple_hold: Color::from_rgba8(0x14, 0x19, 0x23, 0.07),
        level: [
            Color::from_rgb8(0x1f, 0x8a, 0x4c),
            Color::from_rgb8(0x88, 0x75, 0x00),
            Color::from_rgb8(0xd2, 0x3b, 0x32),
        ],
        knob: [
            Color::from_rgb8(0xe9, 0xeb, 0xee),
            Color::from_rgb8(0xe9, 0xeb, 0xee),
        ],
        track: Color::from_rgb8(0xe1, 0xe4, 0xe8),
        thumb: [
            Color::from_rgb8(0xf4, 0xf5, 0xf7),
            Color::from_rgb8(0xc9, 0xcc, 0xd2),
        ],
        ctl: [
            Color::from_rgb8(0xec, 0xee, 0xf1),
            Color::from_rgb8(0xec, 0xee, 0xf1),
        ],
        plate: [
            Color::from_rgb8(0xec, 0xee, 0xf1),
            Color::from_rgb8(0xec, 0xee, 0xf1),
        ],
        plate_edge: Color::from_rgba8(0x14, 0x19, 0x23, 0.0),
        position: Color::from_rgb8(0x15, 0x17, 0x1c),
        focus_ring: 0.2,
        waiting: 0.8,
        sel_ink: 0.4,
        sel_halo: 0.28,
        ..Self::DARK
    };
}

/// In a custom theme, how many times at least the contrast of the second text `t2` against
/// each surface exceeds that of the quiet `t3`: otherwise on light colours the quiet text caught
/// up with the second one.
pub const T2_OVER_T3: f32 = 1.25;

/// Minimum contrast of the scroll bar thumb at rest against its track and the panels under it
/// (3 : 1, the minimum for graphics).
pub(crate) const BAR_REST: f32 = 3.0;

/// Margin of the fit above [`BAR_REST`]: mix shares move in steps, the screen rounds colour to
/// 8 bits, and layers lie over the bar.
const BAR_AIM: f32 = BAR_REST + 0.2;

/// How far the texture of a material shifts a point under the bar, as a fraction of a channel: 2 out of
/// 255 either way.
pub(crate) const BAR_GRAIN: f32 = 2.0 / 255.0;

/// A layer over the bar: colour and opacity; the dimming of an inactive panel (black) or the neon
/// light at the edge of the active one (selection colour).
pub type Veil = (Color, f32);

/// Contrast of `thumb` against `ground` as the screen shows it under the layer `veil`, at the
/// worst point of the grain: the two points are shifted towards each other by the grain. The
/// layer is blended per sRGB channel, as rendering without a GPU does, which darkens the bar the
/// most.
pub fn bar_contrast(thumb: Color, ground: Color, veil: Option<Veil>) -> f32 {
    let under = |c: Color| veil.map_or(c, |(color, share)| mix(c, color, share));
    let (thumb, ground) = (under(thumb), under(ground));
    let pull = |a: f32, b: f32| {
        let gap = b - a;
        a + gap.signum() * BAR_GRAIN.min(gap.abs() / 2.0)
    };
    let closer =
        |a: Color, b: Color| Color::from_rgb(pull(a.r, b.r), pull(a.g, b.g), pull(a.b, b.b));
    on_screen(closer(thumb, ground), closer(ground, thumb))
}

/// Colours of the kit's scroll bar: the track, and the thumb at rest and under the mouse. Raw
/// values, read by `crate::scheme`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct ScrollBar {
    /// The track the thumb runs in.
    pub track: Color,
    /// Thumb at rest: neutral, a mix of the track and the main text; in a custom theme the track
    /// takes the theme's colour, so some colour remains, but the bar does not look "on".
    pub rest: Color,
    /// Thumb under the mouse and while dragged: the selection colour.
    pub hover: Color,
}

impl ScrollBar {
    /// Picks colours so that the thumb at rest keeps `BAR_REST` against the track and each of
    /// `surfaces` (panels, window, islands). `panel` is the background the bar lies on; `ink` is the
    /// theme's main text; `veils` are layers that may lie over the bar (the minimum holds both
    /// without and under each of them), and grain is always taken at its worst point
    /// ([`bar_contrast`]).
    pub fn fit(
        panel: Color,
        ink: Color,
        accent: Color,
        surfaces: &[Color],
        veils: &[Veil],
    ) -> Self {
        let worst = |thumb: Color, track: Color| {
            let mut low = f32::MAX;
            for veil in std::iter::once(None).chain(veils.iter().copied().map(Some)) {
                for &ground in std::iter::once(&track).chain(surfaces) {
                    low = low.min(bar_contrast(thumb, ground, veil));
                }
            }
            low
        };
        // The track is the panel shifted slightly towards the text; if there is no room for 3 : 1
        // (mid-grey background), the track stays closer to the panel.
        let mut best = None;
        'tracks: for track_share in [0.08, 0.05, 0.02, 0.0] {
            let track = mix(panel, ink, track_share);
            // Thumb: as quiet as possible but not below the minimum: from about a third of the way to
            // the text, in steps of 2 %.
            for step in 15..=50 {
                let rest = mix(track, ink, step as f32 * 0.02);
                if worst(rest, track) >= BAR_AIM {
                    best = Some((track, rest));
                    break 'tracks;
                }
            }
        }
        let (track, rest) = best.unwrap_or((panel, ink));
        // The selection colour must read on the track too: if it does not, pull it towards the
        // text.
        let mut hover = accent;
        let mut step = 0;
        while step < 60 && worst(hover, track) < BAR_AIM {
            hover = mix(hover, ink, 0.05);
            step += 1;
        }
        Self { track, rest, hover }
    }
}

impl Default for Tokens {
    /// The dark sample ([`DARK`]).
    fn default() -> Self {
        DARK
    }
}

impl Default for Materials {
    /// The dark sample ([`Materials::DARK`]).
    fn default() -> Self {
        Self::DARK
    }
}

impl Tokens {
    /// The dark sample palette.
    pub const fn dark() -> Self {
        DARK
    }

    /// The light sample palette.
    pub const fn light() -> Self {
        LIGHT
    }
}
