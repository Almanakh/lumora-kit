//! Colour math of the look: WCAG contrast, HSL, and the shades of a chosen selection colour.

use iced::Color;

/// A colour as three bytes: red, green, blue.
pub type Rgb = [u8; 3];

/// Shades of a chosen colour for a theme.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Shades {
    /// The accent itself: text, icons, the frame of the selected item, neon.
    pub accent: Color,
    /// Fill of a selected button or tab; white text on it is readable.
    pub fill: Color,
    /// Background of the selected row.
    pub row: Color,
}

/// The colour of three bytes.
pub fn color(rgb: Rgb) -> Color {
    Color::from_rgb8(rgb[0], rgb[1], rgb[2])
}

/// (Hue, saturation, lightness) to a colour; all in 0..1, the hue is a fraction of the circle.
pub fn from_hsl(h: f32, s: f32, l: f32) -> Color {
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let channel = |t: f32| {
        let t = t.rem_euclid(1.0);
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    Color {
        r: channel(h + 1.0 / 3.0),
        g: channel(h),
        b: channel(h - 1.0 / 3.0),
        a: 1.0,
    }
}

/// A colour to (hue, saturation, lightness).
pub fn to_hsl(c: Color) -> (f32, f32, f32) {
    let (r, g, b) = (c.r, c.g, c.b);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let d = max - min;
    if d < 1e-6 {
        return (0.0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let h = if (max - r).abs() < 1e-6 {
        ((g - b) / d).rem_euclid(6.0)
    } else if (max - g).abs() < 1e-6 {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h / 6.0, s, l)
}

/// (Hue, saturation, brightness) to a colour; all in 0..1. Brightness is what a colour picker goes by:
/// at 1 the hue is at its fullest, not white.
pub fn from_hsv(h: f32, s: f32, v: f32) -> Color {
    let l = v * (1.0 - s / 2.0);
    let share = l.min(1.0 - l);
    let colour = from_hsl(h, if share > 0.0 { (v - l) / share } else { 0.0 }, l);
    // A channel past its end by a rounding is not a colour for a renderer.
    Color {
        r: colour.r.clamp(0.0, 1.0),
        g: colour.g.clamp(0.0, 1.0),
        b: colour.b.clamp(0.0, 1.0),
        ..colour
    }
}

/// A colour to (hue, saturation, brightness). A grey has no hue, and black no saturation: both are 0
/// there, so a place that moves in these three keeps them itself.
pub fn to_hsv(c: Color) -> (f32, f32, f32) {
    let v = c.r.max(c.g).max(c.b);
    let d = v - c.r.min(c.g).min(c.b);
    (to_hsl(c).0, if v > 0.0 { d / v } else { 0.0 }, v)
}

/// WCAG contrast of two colours.
pub fn contrast(a: Color, b: Color) -> f32 {
    let light = |c: Color| {
        let lin = |v: f32| {
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
    };
    let (x, y) = (light(a), light(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// A colour for graphic fills (checkbox, switch, slider fill) that is visible against `ground` at
/// 3 : 1 or better. A colour that already is stays unchanged; a weak one goes through the ink
/// function [`crate::ink::fit()`]: first the lightness of the same hue, then black / white.
pub fn graphic(color: Color, ground: Color) -> Color {
    crate::ink::fit(color, &[ground], crate::ink::GRAPHIC_MIN)
}

/// Darkens until white text on the colour is readable (4.5 : 1).
fn readable_fill(h: f32, s: f32, mut l: f32) -> Color {
    let mut fill = from_hsl(h, s, l);
    while contrast(Color::WHITE, fill) < 4.5 && l > 0.05 {
        l -= 0.02;
        fill = from_hsl(h, s, l);
    }
    fill
}

/// Shades of the chosen colour `rgb` for a dark (`light = false`) or a light theme.
///
/// Dark: the accent is the colour itself, the fill is the same hue, darker and calmer (lightness
/// about 0.4, white text on it), the selected row is a very dark tint. Light: accent and fill are
/// the colour darkened until white text is readable, the row is a light tint.
pub fn shades(rgb: Rgb, light: bool) -> Shades {
    let base = color(rgb);
    let (h, s, l) = to_hsl(base);
    if light {
        let fill = readable_fill(h, s, l.min(0.5));
        Shades {
            accent: fill,
            fill,
            row: from_hsl(h, s * 0.6, 0.93),
        }
    } else {
        Shades {
            accent: base,
            fill: readable_fill(h, s * 0.65, 0.4),
            row: from_hsl(h, s * 0.35, 0.22),
        }
    }
}
