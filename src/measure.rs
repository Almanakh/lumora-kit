//! Text measuring: the real width of a line in the fonts of the look.
//! Parts cut names by this width, so it uses the same text layout as the window.

use iced::widget::text;

/// Room kept beyond the measured width: glyph edge smoothing and layout rounding.
pub const MEASURE_SLACK: f32 = 1.0;

/// How many measurements to remember: thousands of names at several widths need no more, and the
/// memory does not grow without end.
const WIDTHS_MAX: usize = 50_000;

/// Font of a line, for measuring its width.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Face {
    /// Font size in logical pixels.
    pub size: f32,
    /// Typeface of the line.
    pub kind: FontKind,
    /// Room between its letters, in shares of the size (`letter-spacing`, em).
    pub tracking: f32,
}

impl Face {
    /// The typeface `kind` at `size`.
    pub const fn new(size: f32, kind: FontKind) -> Self {
        Self {
            size,
            kind,
            tracking: 0.0,
        }
    }

    /// With so much room between its letters, in shares of the size; less than nothing brings them
    /// together.
    #[must_use]
    pub const fn tracking(self, em: f32) -> Self {
        Self {
            tracking: em,
            ..self
        }
    }

    /// The font of this line in the look in force, with the room between its letters.
    pub fn font(self) -> iced::Font {
        tracked(self.kind.font(), self.tracking)
    }
}

/// `font` with `em` more room between its letters than it has in the look.
pub(crate) fn tracked(font: iced::Font, em: f32) -> iced::Font {
    if em == 0.0 {
        return font;
    }
    font.letter_spacing(font.letter_spacing.get() + em)
}

/// Typeface of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FontKind {
    /// The regular window font.
    Regular,
    /// The bold window font.
    Bold,
    /// The rate column.
    Mono,
    /// Pack name in a list: Medium, as block and sound names.
    Head,
    /// Numbers of a readout: strong, with digits of one width.
    Numbers,
}

impl FontKind {
    /// The font of this typeface in the look in force.
    pub fn font(self) -> iced::Font {
        crate::scheme::with(|look| match self {
            Self::Regular => look.fonts.body,
            Self::Bold => look.fonts.body_strong,
            Self::Mono => look.fonts.mono,
            Self::Head => look.fonts.head,
            Self::Numbers => look.fonts.numbers_strong,
        })
    }
}

type Lines = std::collections::HashMap<String, f32>;

thread_local! {
    /// Measured lines: a view is rebuilt after every message (and mouse move over a row) with the
    /// same names, so the text is not laid out again. One map per size and font (the font itself, not its
    /// kind: a new look brings other fonts under the same kind): a line is looked up by
    /// `&str`, without a copy per measurement.
    static WIDTHS: std::cell::RefCell<std::collections::HashMap<(u32, iced::Font), Lines>> =
        std::cell::RefCell::default();
}

thread_local! {
    /// Baselines, by the size and the font of a line.
    static BASELINES: std::cell::RefCell<std::collections::HashMap<(u32, iced::Font), f32>> =
        std::cell::RefCell::default();
}

/// From the top of a line as high as its size to its baseline: what the font says, not a share that
/// fits one font alone.
pub(crate) fn baseline(face: Face) -> f32 {
    use iced::advanced::text::{self as core_text, Paragraph as _};
    let font = face.font();
    let laid = || {
        iced::advanced::graphics::text::Paragraph::with_text(core_text::Text {
            content: "0",
            bounds: iced::Size::INFINITE,
            size: iced::Pixels(face.size),
            line_height: text::LineHeight::Absolute(face.size.into()),
            font,
            align_x: core_text::Alignment::Default,
            align_y: iced::alignment::Vertical::Top,
            shaping: text::Shaping::default(),
            wrapping: text::Wrapping::None,
        })
        .buffer()
        .layout_runs()
        .next()
        .map_or(face.size, |line| line.line_y)
    };
    BASELINES.with(|known| {
        let mut known = known.borrow_mut();
        *known
            .entry((face.size.to_bits(), font))
            .or_insert_with(laid)
    })
}

/// Drops the measured lines: the live token table changed a type size.
#[cfg(feature = "inspect")]
pub(crate) fn forget() {
    WIDTHS.with(|widths| widths.borrow_mut().clear());
}

/// Real width of `line` in `face` — from the text layout, with the window's own font (a per-letter
/// estimate took the worst case and cut names that fit).
pub fn measured(line: &str, face: Face) -> f32 {
    let font = face.font();
    let face_key = (face.size.to_bits(), font);
    let known = WIDTHS.with(|widths| {
        widths
            .borrow()
            .get(&face_key)
            .and_then(|lines| lines.get(line).copied())
    });
    if let Some(width) = known {
        return width;
    }
    let width = laid_out(line, font, face.size);
    WIDTHS.with(|widths| {
        let mut widths = widths.borrow_mut();
        if widths
            .values()
            .map(std::collections::HashMap::len)
            .sum::<usize>()
            >= WIDTHS_MAX
        {
            widths.clear();
        }
        widths
            .entry(face_key)
            .or_default()
            .insert(line.to_owned(), width);
    });
    width
}

/// The width of `line` in this very `font`, laid out anew: for a role of the look that has no
/// [`FontKind`], as the value beside a control.
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn laid_out(line: &str, font: iced::Font, size: f32) -> f32 {
    use iced::advanced::text::{self as core_text, Paragraph as _};
    type Paragraph = <iced::Renderer as core_text::Renderer>::Paragraph;
    #[cfg(any(test, feature = "testing"))]
    crate::testing::fonts::measured_in(font);
    Paragraph::with_text(core_text::Text {
        content: line,
        bounds: iced::Size::INFINITE,
        size: iced::Pixels(size),
        line_height: crate::standard::line_height(size),
        font,
        align_x: core_text::Alignment::Default,
        align_y: iced::alignment::Vertical::Top,
        shaping: text::Shaping::default(),
        wrapping: text::Wrapping::None,
    })
    .min_width()
}

/// Whether `line` fits in `room`, by measurement.
pub fn fits(line: &str, room: f32, face: Face) -> bool {
    measured(line, face) + MEASURE_SLACK <= room
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fonts::Fonts;
    use crate::scheme::{self, Look, Options, Palette};

    /// A look with other fonts under the same kind measures anew: the memory is keyed by the font.
    #[test]
    fn a_new_font_is_not_measured_from_the_memory_of_the_old_one() {
        let face = Face::new(14.0, FontKind::Regular);
        let line = "iiiiiiiiiiWWWWWWWWWW";
        let look = |font| {
            let palette = Palette {
                fonts: Fonts::every(font),
                ..Palette::dark()
            };
            Look::build(palette, Options::default())
        };
        let ours = crate::testing::palette(crate::testing::Theme::Dark).fonts;
        scheme::set(look(ours.body));
        let first = measured(line, face);
        scheme::set(look(ours.body_strong));
        let other = measured(line, face);
        assert!((first - other).abs() > 1.0, "{first} vs {other}");
    }
}
