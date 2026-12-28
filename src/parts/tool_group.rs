//! A group of tools with a quiet caption: for example, an editor header splits its
//! icons into four groups, GRID, SCALE, NOTES and HEAR. Each group has a caps caption
//! in colour `t3` and a tray under its keys; a switched-on one is a filled key inside
//! the tray (`key::Key::checked`), a switched-off one is empty. The caption replaces
//! guessing by icons: you see what is where and what is on.
//!
//! The same language as the top bar (`top_bar`): groups are separated by gaps, not
//! frames, with a 1 px rule only before panel buttons. Sizes follow the density scale:
//! key 24, tray is a key plus 1 above and below, key gap 2 (`tray::KEYS_GAP`),
//! caption 4 before the tray, groups 8 apart.

use iced::widget::{Row, row, text};
use iced::{Alignment, Element, Length};

use super::tray;
use crate::scheme as look;
use crate::theme;

/// Tray margin around the keys: the tray is 2 taller than a key, so its edge shows but the row does not grow.
pub const TRAY_PAD: f32 = crate::standard::scale::SPACE_PX;
/// Gap between keys and lists in a tray.
pub const KEY_GAP: f32 = tray::KEYS_GAP;
/// From the caption to the tray.
pub(crate) const CAPTION_GAP: f32 = crate::standard::scale::SPACE_1;
/// Between groups (the tray of one to the caption of the next).
pub const GROUP_GAP: f32 = crate::standard::scale::SPACE_2;
/// Size of the caption: the smallest font of the scale, caps.
pub(crate) const CAPTION: f32 = crate::standard::scale::TEXT_XS;

/// Caption font, for measuring width.
fn caption_face() -> crate::measure::Face {
    crate::measure::Face {
        size: crate::standard::text(CAPTION),
        kind: crate::measure::FontKind::Bold,
    }
}

/// Width of the caption `caption` with the gap to the tray.
pub fn caption_width(caption: &str) -> f32 {
    crate::measure::measured(caption, caption_face()) + CAPTION_GAP
}

/// Width of a tray with content of width `inner` (keys and the gaps between them).
pub fn tray_width(inner: f32) -> f32 {
    inner + 2.0 * TRAY_PAD
}

/// A group caption: caps, bold, colour `t3`, quieter than any word in the row.
pub fn caption<'a, M: 'a>(words: &'static str) -> Element<'a, M> {
    let ink = look::with(|look| look.materials.t3);
    text(words)
        .size(crate::standard::text(CAPTION))
        .font(theme::font_bold())
        .color(ink)
        .wrapping(text::Wrapping::None)
        .into()
}

/// A group: a caption (`Some` if there is room) and a tray with `keys`. An empty group is not
/// drawn at all: a caption without keys has nothing to name.
pub fn group<'a, M: 'a>(
    words: Option<&'static str>,
    keys: Vec<Element<'a, M>>,
) -> Option<Element<'a, M>> {
    if keys.is_empty() {
        return None;
    }
    let inner = Row::with_children(keys)
        .spacing(KEY_GAP)
        .align_y(Alignment::Center);
    // The field above and below the keys is the centring in the tray, not padding: on free room
    // the tray is the key and 1 above and below, as before; in a row lower than that (the strip
    // of an editor, 24) the tray is squeezed to the row and the keys fill it exactly instead
    // of hanging out of it (lit keys hung 2 px below the tray).
    let tray = tray::tray(
        iced::widget::container(inner)
            .padding([0.0, TRAY_PAD])
            .center_y(Length::Fill),
        Length::Shrink,
        Length::Fixed(crate::standard::ROW_CONTROL + 2.0 * TRAY_PAD),
    );
    // The group is named by its caption, as the person reads it («VIEW» → «View» is the program's).
    let meaning =
        crate::meaning::Meaning::new(crate::meaning::Role::Group, words.unwrap_or_default());
    Some(crate::meaning::meant(
        match words {
            Some(words) => row![caption(words), tray]
                .spacing(CAPTION_GAP)
                .align_y(Alignment::Center)
                .into(),
            None => tray,
        },
        meaning,
    ))
}

/// A row of groups [`GROUP_GAP`] apart: empty ones (`None`) are skipped.
pub fn line<'a, M: 'a>(groups: impl IntoIterator<Item = Option<Element<'a, M>>>) -> Row<'a, M> {
    Row::with_children(groups.into_iter().flatten())
        .spacing(GROUP_GAP)
        .align_y(Alignment::Center)
}
