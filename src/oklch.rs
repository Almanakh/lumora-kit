//! OKLab and OKLCH: a colour space close to the eye, the one
//! Tailwind 4 builds its palette in. Equal steps of lightness `L` look equal whatever the hue, and
//! a step keeps the hue, where a step in sRGB toward white or black washes a colour out and turns
//! it (blue goes violet on the way to white). The state colours of the kit are steps here
//! (`kit::state`).
//!
//! The matrices are Björn Ottosson's (public domain): sRGB → linear → LMS → cube root →
//! OKLab. A colour out of the sRGB gamut keeps its lightness and hue and loses chroma until it
//! fits, as CSS Color 4 maps a gamut.

use iced::Color;

/// A colour in OKLab: lightness `l` 0…1, and the two opponent axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lab {
    /// Lightness, 0 (black) to 1 (white).
    pub l: f32,
    /// Green to red axis (negative is green, positive is red).
    pub a: f32,
    /// Blue to yellow axis (negative is blue, positive is yellow).
    pub b: f32,
}

/// A colour in OKLCH: lightness `l` 0…1, chroma `c` (0 is grey) and hue `h` in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lch {
    /// Lightness, 0 (black) to 1 (white).
    pub l: f32,
    /// Chroma: how strong the color is, 0 is grey.
    pub c: f32,
    /// Hue angle in radians.
    pub h: f32,
}

pub(crate) fn to_linear(channel: f32) -> f32 {
    if channel <= 0.040_45 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

pub(crate) fn from_linear(channel: f32) -> f32 {
    if channel <= 0.003_130_8 {
        channel * 12.92
    } else {
        1.055 * channel.powf(1.0 / 2.4) - 0.055
    }
}

/// OKLab of an sRGB colour (alpha is not part of it).
pub fn lab(color: Color) -> Lab {
    let (r, g, b) = (to_linear(color.r), to_linear(color.g), to_linear(color.b));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    Lab {
        l: 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        a: 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        b: 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    }
}

/// Linear sRGB of an OKLab colour, unclamped: a channel out of 0…1 means out of gamut.
pub(crate) fn linear_of(lab: Lab) -> [f32; 3] {
    let l = (lab.l + 0.396_337_78 * lab.a + 0.215_803_76 * lab.b).powi(3);
    let m = (lab.l - 0.105_561_346 * lab.a - 0.063_854_17 * lab.b).powi(3);
    let s = (lab.l - 0.089_484_18 * lab.a - 1.291_485_5 * lab.b).powi(3);
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
}

/// Whether an OKLab colour is inside sRGB (with the slack of float rounding).
fn fits(lab: Lab) -> bool {
    linear_of(lab)
        .iter()
        .all(|channel| (-1e-4..=1.0 + 1e-4).contains(channel))
}

/// sRGB of an OKLab colour, opaque. Out of gamut it keeps lightness and hue and loses chroma.
pub fn color(lab: Lab) -> Color {
    let lab = if fits(lab) {
        lab
    } else {
        let lch = lch_of(lab);
        let l = lch.l.clamp(0.0, 1.0);
        // Chroma that fits, found by halving: 20 rounds is far below one step of 8 bits.
        let (mut low, mut high) = (0.0, lch.c);
        for _ in 0..20 {
            let middle = (low + high) / 2.0;
            if fits(lab_of(Lch {
                l,
                c: middle,
                h: lch.h,
            })) {
                low = middle;
            } else {
                high = middle;
            }
        }
        lab_of(Lch {
            l,
            c: low,
            h: lch.h,
        })
    };
    let [r, g, b] = linear_of(lab);
    // A colour computed from another, not a colour of the look: built field by field.
    Color {
        r: from_linear(r.clamp(0.0, 1.0)),
        g: from_linear(g.clamp(0.0, 1.0)),
        b: from_linear(b.clamp(0.0, 1.0)),
        a: 1.0,
    }
}

fn lch_of(lab: Lab) -> Lch {
    Lch {
        l: lab.l,
        c: lab.a.hypot(lab.b),
        h: lab.b.atan2(lab.a),
    }
}

pub(crate) fn lab_of(lch: Lch) -> Lab {
    Lab {
        l: lch.l,
        a: lch.c * lch.h.cos(),
        b: lch.c * lch.h.sin(),
    }
}

/// OKLCH of an sRGB colour.
pub fn lch(color: Color) -> Lch {
    lch_of(lab(color))
}

/// sRGB of an OKLCH colour, opaque (see [`color`]).
pub fn from_lch(lch: Lch) -> Color {
    color(lab_of(lch))
}

/// Lightness as the eye takes it, 0…1, from the lightness of OKLab: a step near black looks as large as the
/// same step near white. OKLab is stretched there: a tenth from black is black still. The toe is
/// Ottosson's (`bottosson.github.io/posts/colorpicker`, L with a reference white).
pub fn seen(l: f32) -> f32 {
    let x = TOE[2] * l - TOE[0];
    0.5 * (x + (x * x + 4.0 * TOE[1] * TOE[2] * l).sqrt())
}

/// The lightness of OKLab that looks as `seen`: [`seen`] the other way.
pub fn unseen(seen: f32) -> f32 {
    (seen * seen + TOE[0] * seen) / (TOE[2] * (seen + TOE[1]))
}

const TOE: [f32; 3] = [0.206, 0.03, 1.206 / 1.03];

/// `from` moved toward `to` by `share` (0 — `from`, 1 — `to`) in OKLab, as CSS
/// `color-mix(in oklab, …)`: the way between two colours looks even. Opaque.
pub fn mix(from: Color, to: Color, share: f32) -> Color {
    let (x, y) = (lab(from), lab(to));
    let t = share.clamp(0.0, 1.0);
    color(Lab {
        l: x.l + (y.l - x.l) * t,
        a: x.a + (y.a - x.a) * t,
        b: x.b + (y.b - x.b) * t,
    })
}

/// `from` with its lightness moved toward `l` by `share`, hue kept: a step of a Tailwind 4 palette
/// (500 → 600). Chroma shrinks with the way left to black or white, so a colour fades into them
/// instead of leaving the gamut on the way. Opaque.
pub(crate) fn toward_lightness(from: Color, l: f32, share: f32) -> Color {
    let lch = lch(from);
    let t = share.clamp(0.0, 1.0);
    let to = lch.l + (l - lch.l) * t;
    from_lch(Lch {
        l: to,
        c: lch.c * (1.0 - t),
        h: lch.h,
    })
}

/// sRGB of an OKLCH colour as Chrome shows it: each channel clipped to 0…1, then rounded to
/// 8 bits. CSS Color 4 asks for a gamut mapping that keeps lightness and hue (that is
/// [`from_lch`]); Chrome 159 clips, and the browser is the reference of the kit, so colours that
/// must equal a browser's use this one. Opaque.
pub fn clip(lch: Lch) -> Color {
    let [r, g, b] = linear_of(lab_of(lch));
    on_screen(Color {
        r: from_linear(r.clamp(0.0, 1.0)),
        g: from_linear(g.clamp(0.0, 1.0)),
        b: from_linear(b.clamp(0.0, 1.0)),
        a: 1.0,
    })
}

/// CSS `oklch(from <origin> l c h)`, the relative colour syntax of CSS Color 5: `channels` gets
/// the lightness, chroma and hue of `origin` and returns the new ones (`calc(l - 0.25)` is
/// `Lch { l: lch.l - 0.25, ..lch }`). Out of sRGB it is clipped as Chrome does ([`clip`]).
pub fn relative(origin: Color, channels: impl FnOnce(Lch) -> Lch) -> Color {
    clip(channels(lch(origin)))
}

/// A colour rounded to 8 bits per channel: what the screen and a browser's frame hold.
pub fn on_screen(color: Color) -> Color {
    let eight = |v: f32| f32::from((v.clamp(0.0, 1.0) * 255.0).round() as u8) / 255.0;
    Color {
        r: eight(color.r),
        g: eight(color.g),
        b: eight(color.b),
        a: color.a,
    }
}

/// Distance of two colours in OKLab, both at 8 bits: `deltaEOK` of CSS Color 4 (the measure its
/// gamut mapping uses). About 0.02 is the smallest difference the eye sees side by side.
pub fn delta_e(a: Color, b: Color) -> f32 {
    let (x, y) = (lab(on_screen(a)), lab(on_screen(b)));
    ((x.l - y.l).powi(2) + (x.a - y.a).powi(2) + (x.b - y.b).powi(2)).sqrt()
}

#[cfg(test)]
#[allow(
    clippy::disallowed_methods,
    reason = "the tests convert sample colours, not colours of the look"
)]
mod tests {
    use super::*;

    fn near(a: Color, b: Color) -> bool {
        [(a.r, b.r), (a.g, b.g), (a.b, b.b)]
            .iter()
            .all(|(x, y)| (x - y).abs() < 1.0 / 512.0)
    }

    /// Reference values of the CSS Color 4 sample: white, black and pure red.
    #[test]
    fn the_known_colours_land_where_css_puts_them() {
        let white = lab(Color::WHITE);
        assert!((white.l - 1.0).abs() < 1e-3 && white.a.abs() < 1e-3 && white.b.abs() < 1e-3);
        assert!(lab(Color::BLACK).l.abs() < 1e-6);
        // oklch(62.8% 0.2577 29.23deg) is #ff0000.
        let red = lch(Color::from_rgb(1.0, 0.0, 0.0));
        assert!((red.l - 0.628).abs() < 1e-3, "{red:?}");
        assert!((red.c - 0.2577).abs() < 1e-3, "{red:?}");
        assert!((red.h.to_degrees() - 29.23).abs() < 0.1, "{red:?}");
    }

    #[test]
    fn a_colour_comes_back_from_oklab_unchanged() {
        for (r, g, b) in [
            (0x12, 0x13, 0x16),
            (0x3b, 0x82, 0xf6),
            (0xef, 0x44, 0x44),
            (0xf3, 0xf4, 0xf6),
            (0x22, 0xc5, 0x5e),
        ] {
            let color = Color::from_rgb8(r, g, b);
            assert!(near(super::color(lab(color)), color), "{color:?}");
        }
    }

    /// The reason for OKLCH: a step toward white in sRGB turns blue violet; a lightness step keeps
    /// the hue.
    #[test]
    fn a_lightness_step_keeps_the_hue() {
        let blue = Color::from_rgb8(0x3b, 0x82, 0xf6);
        let hue = lch(blue).h;
        for share in [0.1, 0.3, 0.6] {
            let step = toward_lightness(blue, 1.0, share);
            assert!((lch(step).h - hue).abs() < 0.02, "{share}: {step:?}");
            assert!(lch(step).l > lch(blue).l);
        }
    }

    #[test]
    fn out_of_gamut_keeps_lightness_and_hue() {
        let wide = Lch {
            l: 0.7,
            c: 0.4,
            h: 2.5,
        };
        let back = lch(from_lch(wide));
        assert!((back.l - 0.7).abs() < 2e-3, "{back:?}");
        assert!((back.h - 2.5).abs() < 0.02, "{back:?}");
        assert!(back.c < 0.4);
    }

    #[test]
    fn the_mix_ends_at_both_colours() {
        let (a, b) = (
            Color::from_rgb8(0x10, 0x20, 0x30),
            Color::from_rgb8(0xe0, 0xd0, 0x40),
        );
        assert!(near(mix(a, b, 0.0), a));
        assert!(near(mix(a, b, 1.0), b));
    }
}
