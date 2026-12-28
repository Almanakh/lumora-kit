//! Window light: the glow of panels (light from inside at the edge and a halo
//! outside) and lamps on the canvas ([`LampPaint`]): buttons that are on or playing
//! and lit steps get light from inside in rings, a halo and a glowing icon in a
//! second pass.
//!
//! Two rules:
//! - light strength = part strength × Glow / 100, and this multiplication lives
//!   only in [`strength`];
//! - finished light comes from a cache keyed by "shape, size, color, strength
//!   step": when light changes every frame (a panel transition, a pulse with the
//!   sound), no new light is built while the step stays the same. There are
//!   [`STEPS`] steps; the end ones (0 and full strength) are exact, so a resting
//!   window looks the same as without the cache.
//!
//! The cache is a `thread_local`, like the look: a window is drawn on one thread,
//! and each test has its own. Color is part of the key, so changing the theme or
//! the accent color just adds new entries; old ones go when the cache is full
//! ([`CAP`]): it is then cleared completely. This keeps it from growing while the
//! window is being resized. The Windows display scale is not in the key: iced
//! scales the rectangles itself. A canvas with its own geometry will need it.

use std::cell::RefCell;
use std::collections::HashMap;

use iced::advanced::renderer::Quad;
use iced::{Border, Color, Rectangle, Shadow, Size, Vector};

use crate::theme;

mod bar;
mod glow;
mod lamp;
mod line;
pub(crate) mod trace;
pub mod world;

pub use bar::{WIDTH as ROLE_BAR_W, role_bar};
pub(crate) use glow::halo_quad;
pub use glow::{rect_glow, rect_rings};
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)] // Lumora's tests; no semver promise.
pub use lamp::built as lamp_built;
pub(crate) use lamp::lit_on;
pub use lamp::{FLASHES, Kind, LampPaint, flash_share};
pub use lamp::{
    LampCache, alpha, brighter, draw_at as lamp_at, faded, phi, signal_ink, signal_on, unlit,
};
pub use lamp::{disc_in, fit_halo};
#[doc(hidden)] // For the light of an application's own part; no semver promise.
pub use lamp::{ellipse_in, lip_path, rounded_into};
pub use line::{line_glow, play_line_as, play_trail, trail_reach};

/// Steps of part strength: 0 is no light, `STEPS - 1` is full strength.
pub const STEPS: u8 = 32;
/// Number of cache entries after which the cache is cleared.
pub const CAP: usize = 256;

/// Shares of the inner light per ring, starting at the edge: an 18 px blur
/// (sigma 9) gives half at the edge and almost zero at 18 px. Rings are cheaper
/// than a blurred shadow: their cost follows the panel's edge, not its area.
const EDGE_RINGS: [f32; 6] = [0.43, 0.31, 0.20, 0.12, 0.067, 0.033];
const RING_W: f32 = theme::GLOW_BLUR / EDGE_RINGS.len() as f32;

/// Light strength: `peak` (opacity at full strength and Glow 100 %) × Glow /
/// 100 × part strength `part` (0–1). The only place with this multiplication.
pub fn strength(peak: f32, part: f32, glow: u16) -> f32 {
    peak * (f32::from(glow) / 100.0) * part
}

/// Opacity of the inner light right at the edge (the first ring of
/// [`edge_in`]) for peak `peak` and Glow `glow`, %: this much color lands on
/// whatever sits flush against the panel's edge, such as a scrollbar.
pub(crate) fn edge_peak(peak: f32, glow: u16) -> f32 {
    strength(peak, 1.0, glow) * EDGE_RINGS[0]
}

/// The step for part strength `part` (0–1).
pub fn step(part: f32) -> u8 {
    let last = f32::from(STEPS - 1);
    // Round, do not truncate: 1.0 is exactly the last step.
    (part.clamp(0.0, 1.0) * last).round() as u8
}

/// Part strength at step `step`: 0 and `STEPS - 1` give exactly 0 and 1.
pub fn level(step: u8) -> f32 {
    f32::from(step.min(STEPS - 1)) / f32::from(STEPS - 1)
}

/// A ring of light: `inset` inward from the edge, with its own radius and color.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Ring {
    /// Distance from the edge inward, in pixels.
    pub inset: f32,
    /// Corner radius of the ring.
    pub radius: f32,
    /// Thickness of the ring, in pixels.
    pub width: f32,
    /// Color of the ring; its alpha carries the strength.
    pub color: Color,
}

/// Key of a finished light. Numbers are stored as bits: size and color compare exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    width: u32,
    height: u32,
    radius: u32,
    color: [u32; 4],
    peak: u32,
    step: u8,
    glow: u16,
}

#[derive(Default)]
struct Cache {
    edge: HashMap<Key, Box<[Ring]>>,
    /// How many times light was built (tests: never for a frame at the same step).
    built: usize,
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
}

/// Light from inside at the edge of a rounded rectangle `size` (corner radius
/// `radius`): rings of color `color`, strength `peak` × Glow `glow` × part
/// strength `part`. Each ring is passed to `draw`, from the cache if this step
/// was seen before. With no light (strength 0) `draw` is not called.
pub(crate) fn edge_in(
    size: Size,
    radius: f32,
    color: Color,
    peak: f32,
    part: f32,
    glow: u16,
    mut draw: impl FnMut(&Ring),
) {
    let key = Key {
        width: size.width.to_bits(),
        height: size.height.to_bits(),
        radius: radius.to_bits(),
        color: [color.r, color.g, color.b, color.a].map(f32::to_bits),
        peak: peak.to_bits(),
        step: step(part),
        glow,
    };
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if !cache.edge.contains_key(&key) {
            if cache.edge.len() >= CAP {
                cache.edge.clear();
            }
            let rings = edge_rings(size, radius, color, strength(peak, level(key.step), glow));
            cache.edge.insert(key, rings);
            cache.built += 1;
        }
        if let Some(rings) = cache.edge.get(&key) {
            rings.iter().for_each(&mut draw);
        }
    });
}

/// Inner light rings at strength `alpha`; a narrow panel gets as many as fit.
fn edge_rings(size: Size, radius: f32, color: Color, alpha: f32) -> Box<[Ring]> {
    if alpha <= 0.0 {
        return Box::new([]);
    }
    let mut rings = Vec::with_capacity(EDGE_RINGS.len());
    for (i, share) in EDGE_RINGS.iter().enumerate() {
        let inset = i as f32 * RING_W;
        if size.width <= 2.0 * (inset + RING_W) || size.height <= 2.0 * (inset + RING_W) {
            break;
        }
        rings.push(Ring {
            inset,
            radius: radius - inset,
            width: RING_W,
            color: Color {
                a: alpha * share,
                ..color
            },
        });
    }
    rings.into_boxed_slice()
}

/// Ring `ring` around `bounds`, as an iced quad.
pub(crate) fn ring_quad(bounds: Rectangle, ring: &Ring) -> Quad {
    Quad {
        bounds: bounds.shrink(ring.inset),
        border: Border {
            color: ring.color,
            width: ring.width,
            radius: ring.radius.max(0.0).into(),
        },
        ..Quad::default()
    }
}

/// Halo of a lit cell in a miniature view: 12 px × Glow, opacity 0.7 × Glow.
pub fn cell_glow(color: Color, glow: u16) -> Shadow {
    Shadow {
        color: Color {
            a: strength(0.7, 1.0, glow).min(1.0),
            ..color
        },
        offset: Vector::new(0.0, 0.0),
        blur_radius: 12.0 * f32::from(glow) / 100.0,
    }
}

/// Halo of the value of a small fader, a bar of `size`: 4 px × Glow, opacity 0.8 × Glow, half as
/// strong again while it is held — the light of a knob's arc; at Glow 0 there is none.
pub(crate) fn value_glow(size: Size, color: Color, held: bool, glow: u16) -> Shadow {
    let gk = strength(1.0, 1.0, glow) * if held { 1.5 } else { 1.0 };
    if gk <= 0.0 {
        return Shadow::default();
    }
    let (share, blur) = fit_halo(size, 4.0 * gk, 0.0, (0.8 * gk).min(1.0));
    Shadow {
        color: color.scale_alpha(share),
        offset: Vector::ZERO,
        blur_radius: blur,
    }
}

/// Tests: how many times light was built.
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn built() -> usize {
    CACHE.with(|cache| cache.borrow().built)
}

/// Tests: number of cache entries.
#[cfg(test)]
fn cached() -> usize {
    CACHE.with(|cache| cache.borrow().edge.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;

    const PANEL: Size = Size::new(400.0, 300.0);

    fn rings(part: f32, glow: u16) -> Vec<Ring> {
        let mut out = Vec::new();
        edge_in(
            PANEL,
            6.0,
            theme::accent(),
            theme::NEON_IN,
            part,
            glow,
            |ring| {
                out.push(*ring);
            },
        );
        out
    }

    #[test]
    fn strength_is_part_times_glow() {
        assert_eq!(strength(0.28, 1.0, 100), 0.28);
        assert!((strength(0.28, 1.0, 200) - 0.56).abs() < 1e-6);
        assert!((strength(0.28, 0.5, 100) - 0.14).abs() < 1e-6);
        assert_eq!(strength(0.28, 1.0, 0), 0.0, "Glow 0 % means no light");
    }

    #[test]
    fn end_steps_are_exact() {
        assert_eq!(step(0.0), 0);
        assert_eq!(step(1.0), STEPS - 1);
        assert_eq!(step(2.0), STEPS - 1);
        assert_eq!(step(-1.0), 0);
        assert_eq!(level(0), 0.0);
        assert_eq!(level(STEPS - 1), 1.0);
        assert_eq!(level(u8::MAX), 1.0);
        // Steps are in order and never skip more than one step of strength.
        for s in 0..STEPS {
            assert_eq!(step(level(s)), s);
        }
    }

    /// Full strength from the cache gives the same rings as a direct build: a
    /// resting panel looks as it did without the cache.
    #[test]
    fn full_strength_rings_match_the_direct_ones() {
        let direct = edge_rings(PANEL, 6.0, theme::accent(), theme::NEON_IN * 1.0 * 1.0);
        assert_eq!(rings(1.0, 100), direct.to_vec());
        assert_eq!(rings(1.0, 100).len(), EDGE_RINGS.len());
        assert!(rings(0.0, 100).is_empty(), "strength 0: no rings");
        assert!(rings(1.0, 0).is_empty(), "Glow 0 %: no rings");
    }

    /// Light changes every frame but is built only on a new step.
    #[test]
    fn a_frame_on_the_same_step_builds_nothing() {
        let _ = rings(0.5, 100);
        let before = built();
        for _ in 0..10 {
            let _ = rings(0.5, 100);
            // Same step: 0.5 and 0.505 differ by less than half a step.
            let _ = rings(0.505, 100);
        }
        assert_eq!(built(), before, "same step comes from the cache");
        let _ = rings(0.6, 100);
        assert_eq!(built(), before + 1, "a new step is built once");
        // Another color (theme change) is another entry, not the old light.
        let mut other = Vec::new();
        edge_in(PANEL, 6.0, Color::BLACK, theme::NEON_IN, 0.5, 100, |ring| {
            other.push(*ring);
        });
        assert_eq!(other[0].color.r, 0.0);
        assert_eq!(built(), before + 2);
    }

    /// The window is dragged by its edge: each size is a new entry, but the cache
    /// does not grow past `CAP`.
    #[test]
    fn the_cache_stays_bounded_while_the_window_resizes() {
        for w in 0..(CAP as u32 * 3) {
            let size = Size::new(300.0 + w as f32, 200.0);
            edge_in(size, 6.0, theme::accent(), theme::NEON_IN, 1.0, 100, |_| {});
        }
        assert!(cached() <= CAP, "{}", cached());
        // After clearing, light is still drawn.
        assert_eq!(rings(1.0, 100).len(), EDGE_RINGS.len());
    }

    /// A narrow panel gets as many rings as fit, none turned inside out.
    #[test]
    fn a_narrow_panel_gets_fewer_rings() {
        let mut out = Vec::new();
        edge_in(
            Size::new(20.0, 300.0),
            6.0,
            theme::accent(),
            theme::NEON_IN,
            1.0,
            100,
            |ring| out.push(*ring),
        );
        assert!(out.len() < EDGE_RINGS.len());
        assert!(
            out.iter()
                .all(|ring| 2.0 * (ring.inset + ring.width) < 20.0)
        );
    }
}

#[cfg(test)]
mod tests_lamp {
    // Tests of light on the canvas: cache keyed by state, no banding, Glow 0,
    // no flashes with motion off, both renderers, frame time.

    use iced::widget::{column, container, row};
    use iced::{Element, Length, Size};

    use crate::icon::Icon as Glyph;
    use crate::light::lamp::{RINGS, built, ladder};
    use crate::light::{Kind, LampPaint, level, step};
    use crate::motion;
    use crate::parts::light as part;
    use crate::testing as frame;
    use crate::testing::Theme as ThemeName;
    use crate::testing::{self as look, Choice};

    const PAD: Size = Size::new(40.0, 34.0);
    /// Room around the lamp: the halo at Glow 200 % fits.
    const ROOM: f32 = 50.0;

    fn alone(lamp: LampPaint) -> Element<'static, ()> {
        container(part::lamp(lamp)).center(Length::Fill).into()
    }

    fn room(lamp: LampPaint) -> Size {
        Size::new(lamp.size.width + 2.0 * ROOM, lamp.size.height + 2.0 * ROOM)
    }

    /// A frame of one lamp in the middle of empty space at Glow `glow` and scale `scale`.
    fn shot(lamp: LampPaint, glow: u16, scale: f32, theme: ThemeName) -> Vec<u8> {
        look::update(|choice| {
            *choice = Choice {
                theme,
                glow,
                scale,
                reduced_motion: choice.reduced_motion,
                ..Choice::default()
            }
        });
        let pixels = frame::pixels(alone(lamp), room(lamp), scale);
        look::update(|choice| {
            *choice = Choice {
                reduced_motion: choice.reduced_motion,
                ..Choice::default()
            }
        });
        pixels
    }

    fn at(pixels: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * width + x) * 4) as usize;
        [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]]
    }

    /// Nested rings with `ladder` shares give exactly the requested strength in each band.
    #[test]
    fn the_ladder_composites_to_its_targets() {
        let targets: Vec<f32> = (0..RINGS)
            .map(|i| 0.02 + 0.6 * i as f32 / RINGS as f32)
            .collect();
        let shares = ladder(&targets);
        let mut covered = 0.0_f32;
        for (target, share) in targets.iter().zip(&shares) {
            covered = covered + share * (1.0 - covered);
            assert!((covered - target).abs() < 1e-5, "{covered} ≠ {target}");
        }
        // Strength does not grow inward: a ring adds nothing rather than subtracting.
        assert_eq!(ladder(&[0.5, 0.3]), vec![0.5, 0.0]);
    }

    /// Consecutive frames of one window (as in iced: the widget tree and its
    /// state live between frames): view `view(frame)`, returns how many times
    /// geometry was built after the first frame.
    fn built_after_first(frames: usize, view: impl Fn(usize) -> Element<'static, ()>) -> usize {
        use iced::futures::executor::block_on;
        use iced::{mouse, window};
        use iced_test::core::clipboard;
        use iced_test::core::renderer::{Headless, Style};
        use iced_test::runtime::user_interface::{Cache, UserInterface};
        let mut renderer = block_on(<iced::Renderer as Headless>::new(
            crate::testing::FONT,
            crate::standard::text(crate::standard::scale::TEXT_SM).into(),
            Some("tiny-skia"),
        ))
        .expect("tiny-skia");
        let mut cache = Cache::default();
        let mut before = 0;
        for frame in 0..frames {
            if frame == 1 {
                before = built();
            }
            let mut ui =
                UserInterface::build(view(frame), Size::new(1200.0, 400.0), cache, &mut renderer);
            let redraw = iced::Event::Window(window::Event::RedrawRequested(motion::now()));
            let _ = ui.update(
                &[redraw],
                mouse::Cursor::Unavailable,
                &mut renderer,
                &mut clipboard::Null,
                &mut Vec::new(),
            );
            let style = Style {
                text_color: crate::theme::text(),
            };
            ui.draw(
                &mut renderer,
                &iced::Theme::Dark,
                &style,
                mouse::Cursor::Unavailable,
            );
            cache = ui.into_cache();
        }
        built() - before
    }

    /// The cache follows the state, not the frame: a frame in the same state
    /// builds no geometry; neither does a pulse with the sound (step strength
    /// changes every frame), since it changes only the halo; a hit rebuilds only
    /// the step that was hit.
    #[test]
    fn the_cache_is_by_state_not_by_frame() {
        let row_of = |frame: usize, pulse: bool, hit_at: Option<usize>| -> Element<'static, ()> {
            let mut line: iced::widget::Row<'static, ()> = row![].spacing(4);
            for s in 0..16 {
                let part = if pulse {
                    0.5 + 0.5 * ((frame + s) as f32 * 0.7).sin()
                } else {
                    1.0
                };
                let lamp = LampPaint::step(PAD, crate::testing::demo(s % 5))
                    .part(part)
                    .hit(hit_at == Some(s));
                line = line.push(part::lamp(lamp));
            }
            line.push(part::on(Glyph::CHECK)).into()
        };
        assert_eq!(
            built_after_first(10, |f| row_of(f, false, None)),
            0,
            "at rest"
        );
        assert_eq!(built_after_first(40, |f| row_of(f, true, None)), 0, "pulse");
        // The hit walks along the steps: each frame one step fades and another lights up.
        let hits = built_after_first(11, |f| row_of(f, true, Some(f % 16)));
        assert!(hits <= 2 * 10, "a hit rebuilds only its own steps: {hits}");
        // Identical lamps each have their own geometry (on wgpu a shared mesh
        // would be drawn only at the last position).
        let before = built();
        let eight: iced::widget::Row<'static, ()> =
            row((0..8).map(|_| part::lamp(LampPaint::step(PAD, crate::testing::demo(0)))));
        let _ = frame::pixels(eight.into(), Size::new(400.0, 40.0), 1.0);
        assert_eq!(built() - before, 8);
        assert_eq!(step(level(step(0.42))), step(0.42));
    }

    /// Glow 0 % means no light outside at all, yet what is on still looks
    /// different: by its fill and white icon. Glow 200 % reaches farther than 100 %.
    #[test]
    fn glow_zero_has_no_halo_and_glow_scales_the_reach() {
        let lamp = LampPaint::key(Kind::On, Glyph::CHECK);
        let size = room(lamp);
        let w = size.width as u32;
        // A point 8 px left of the button, at mid height.
        let (x, y) = ((ROOM - 8.0) as u32, (ROOM + 15.0) as u32);
        let ground = |pixels: &[u8]| at(pixels, w, 2, 2);
        let zero = shot(lamp, 0, 1.0, ThemeName::Dark);
        assert_eq!(at(&zero, w, x, y), ground(&zero), "Glow 0: no halo");
        // The button fill differs from the background even at Glow 0.
        let inside = at(&zero, w, (ROOM + 4.0) as u32, (ROOM + 4.0) as u32);
        assert_ne!(inside, ground(&zero));

        let hundred = shot(lamp, 100, 1.0, ThemeName::Dark);
        let two = shot(lamp, 200, 1.0, ThemeName::Dark);
        // Lift above the background (sum of channels) `d` px left of the button.
        let lift = |p: &[u8], d: f32| {
            let (a, b) = (at(p, w, (ROOM - d) as u32, y), ground(p));
            (0..3)
                .map(|c| i32::from(a[c]) - i32::from(b[c]))
                .sum::<i32>()
        };
        let near: Vec<(i32, i32)> = [1.0, 4.0, 7.0, 10.0, 13.0, 16.0]
            .map(|d| (lift(&hundred, d), lift(&two, d)))
            .to_vec();
        println!("halo lift (100 %, 200 %) at 1/4/7/10/13/16 px: {near:?}");
        assert!(near[0].0 > 0, "Glow 100 has a halo");
        // As designed: at 200 % the light by the edge is no brighter than at
        // 100 % (spread -8 px instead of -4), and farther out brighter and wider.
        assert!(near[4].1 > near[4].0, "200 % reaches farther: {near:?}");
        assert!(near[5].1 > 0, "200 % still lights 16 px out: {near:?}");
    }

    /// With motion off (the same setting the program's settings use) a hit does
    /// not flash: the light stays steady.
    #[test]
    fn motion_off_keeps_the_light_steady() {
        let lamp = LampPaint::step(PAD, crate::testing::demo(0));
        let calm = shot(lamp, 100, 1.0, ThemeName::Dark);
        let flash = shot(lamp.hit(true), 100, 1.0, ThemeName::Dark);
        assert_ne!(calm, flash, "motion on: a hit flashes");
        crate::testing::set_motion(false);
        let steady = shot(lamp.hit(true), 100, 1.0, ThemeName::Dark);
        crate::testing::set_motion(true);
        assert_eq!(calm, steady, "motion off: no flashes");
    }

    /// No banding: at 200 %, from the halo's edge to the lamp and from a step's
    /// edge to its center, neighboring pixels differ by no more than 3 of 255
    /// (on a dark background the eye sees a step from about 4).
    #[test]
    fn the_light_has_no_steps_at_200_percent() {
        for theme in [ThemeName::Dark, ThemeName::Light] {
            // Role color of the theme being drawn.
            look::update(|choice| choice.theme = theme);
            for lamp in [
                LampPaint::key(Kind::On, Glyph::CHECK),
                LampPaint::step(PAD, crate::testing::demo(0)),
            ] {
                let scale = 2.0;
                let pixels = shot(lamp, 200, scale, theme);
                let w = (room(lamp).width * scale) as u32;
                let y = ((ROOM + lamp.size.height * 0.5) * scale) as u32;
                // Halo: from the left edge of the room to the lamp.
                // Stops before the drop shadow and outline (4 px from the button: real edges, not banding).
                let edge = ((ROOM - 4.0) * scale) as u32;
                let (mut worst, mut worst_at) = (0, 0);
                for x in 1..edge {
                    let (a, b) = (at(&pixels, w, x - 1, y), at(&pixels, w, x, y));
                    for c in 0..3 {
                        if a[c].abs_diff(b[c]) > worst {
                            worst = a[c].abs_diff(b[c]);
                            worst_at = x;
                        }
                    }
                }
                assert!(
                    worst <= 3,
                    "{theme:?} {:?}: banding in the halo {worst} ({worst_at})",
                    lamp.kind
                );
                // Inner light: vertically through the middle of the step, past the icon.
                if lamp.kind == Kind::Step {
                    let x = ((ROOM + lamp.size.width * 0.5) * scale) as u32;
                    let top = ((ROOM + 3.0) * scale) as u32;
                    let bottom = ((ROOM + lamp.size.height - 3.0) * scale) as u32;
                    let mut worst = 0;
                    for y in top + 1..bottom {
                        let (a, b) = (at(&pixels, w, x, y - 1), at(&pixels, w, x, y));
                        for c in 0..3 {
                            worst = worst.max(a[c].abs_diff(b[c]));
                        }
                    }
                    // On light the eye notices a step from about 5–6 levels, on dark from about 4.
                    let limit = if theme == ThemeName::Light { 4 } else { 3 };
                    assert!(worst <= limit, "{theme:?}: banding in the fill {worst}");
                }
            }
        }
    }

    /// A sheet with lamps in every form, for comparing the renderers.
    fn board() -> (Element<'static, ()>, Size) {
        let view = column![
            row![
                part::on(Glyph::CHECK),
                // Two identical ones: on wgpu each needs its own mesh.
                part::on(Glyph::CHECK),
                part::playing(Glyph::CHEVRON_RIGHT)
            ]
            .spacing(40),
            row![
                part::step(PAD, crate::testing::demo(0), false),
                part::step(PAD, crate::testing::demo(1), false),
                part::step(PAD, crate::testing::demo(1), false),
                part::step(PAD, crate::testing::demo(3), true)
            ]
            .spacing(40),
        ]
        .spacing(70)
        .padding(50);
        (view.into(), Size::new(400.0, 260.0))
    }

    /// A frame of the lamp sheet on renderer `backend` (`None` if it is absent).
    fn board_on(theme: ThemeName, glow: u16, scale: f32, backend: &str) -> Option<Vec<u8>> {
        look::update(|choice| {
            *choice = Choice {
                theme,
                glow,
                scale,
                ..Choice::default()
            }
        });
        let (view, size) = board();
        let pixels = frame::pixels_on(view, size, scale, backend);
        look::update(|choice| *choice = Choice::default());
        pixels
    }

    /// The light itself is the same in wgpu and tiny-skia. Windowless wgpu draws
    /// without antialiasing (a live window uses MSAA), so its shape edges are
    /// jagged and cannot be compared with tiny-skia pixel by pixel. What is
    /// compared is the light: "frame at Glow N minus frame at Glow 0" for each
    /// renderer; edges cancel out and the halo, inner light and icon glow remain.
    /// The mean light difference is below 1 of 255, and fewer than 3 % of pixels
    /// differ by more than 4 (edges of the icon glow rings; measured mean
    /// 0.14–0.29, above 4 in 0.1–1.5 %). Without a graphics card the test does
    /// nothing.
    #[test]
    #[ignore = "needs a graphics card: cargo test -p lumora-kit --lib light_matches_on_wgpu -- --ignored --nocapture"]
    fn light_matches_on_wgpu() {
        for theme in [ThemeName::Dark, ThemeName::Light] {
            for scale in [1.0, 1.25, 1.5, 2.0] {
                let Some(card_dark) = board_on(theme, 0, scale, "wgpu") else {
                    eprintln!("no wgpu: comparison skipped");
                    return;
                };
                let skia_dark = board_on(theme, 0, scale, "tiny-skia").expect("tiny-skia");
                // Sharp edges (icon, outline, fill edge) and the pixel around them:
                // light shows through tiny-skia's antialiased edge there, but not
                // through wgpu without MSAA. That is antialiasing, not light; the rest is compared.
                let (_, size) = board();
                let w = (size.width * scale).round() as usize;
                let h = skia_dark.len() / 4 / w;
                let sharp = |x: usize, y: usize| {
                    let at = |x: usize, y: usize, c: usize| skia_dark[(y * w + x) * 4 + c];
                    (x + 1 < w && (0..3).any(|c| at(x, y, c).abs_diff(at(x + 1, y, c)) > 12))
                        || (y + 1 < h && (0..3).any(|c| at(x, y, c).abs_diff(at(x, y + 1, c)) > 12))
                };
                let mut edge = vec![false; w * h];
                for y in 0..h {
                    for x in 0..w {
                        if sharp(x, y) {
                            for yy in y.saturating_sub(2)..=(y + 2).min(h - 1) {
                                for xx in x.saturating_sub(2)..=(x + 2).min(w - 1) {
                                    edge[yy * w + xx] = true;
                                }
                            }
                        }
                    }
                }
                for glow in [100, 200] {
                    let card = board_on(theme, glow, scale, "wgpu").expect("wgpu");
                    let skia = board_on(theme, glow, scale, "tiny-skia").expect("tiny-skia");
                    let (mut sum, mut far, mut worst, mut n) = (0_u64, 0_usize, 0_i32, 0_usize);
                    for i in (0..skia.len()).step_by(4) {
                        if edge[i / 4] {
                            continue;
                        }
                        let d = (0..3)
                            .map(|c| {
                                let a = i32::from(skia[i + c]) - i32::from(skia_dark[i + c]);
                                let b = i32::from(card[i + c]) - i32::from(card_dark[i + c]);
                                (a - b).abs()
                            })
                            .max()
                            .unwrap_or(0);
                        sum += d as u64;
                        worst = worst.max(d);
                        far += usize::from(d > 4);
                        n += 1;
                    }
                    let mean = sum as f64 / n as f64;
                    let share = far as f64 / n as f64;
                    println!(
                        "{theme:?} glow {glow} @{scale}: light differs by mean {mean:.3}, >4 on {:.3} %, max {worst}",
                        share * 100.0
                    );
                    assert!(mean < 1.0 && share < 0.03, "{theme:?} {glow} {scale}");
                }
            }
        }
    }

    /// Measures `frame_time_first_light`: a 1920 × 1080 window at Glow 200 %,
    /// eight sounds of 16 steps each, all steps pulsing with the sound (strength
    /// changes every frame, hits flash), plus run and stop buttons. Median time to
    /// build and draw a frame, without rasterizing (the window draws on the
    /// graphics card) and with it (tiny-skia, an upper bound). Measure in
    /// release: `cargo test --release -p lumora-kit --lib frame_time_first_light -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing: --release -- --ignored --nocapture"]
    fn frame_time_first_light() {
        use iced::futures::executor::block_on;
        use iced::{mouse, window};
        use iced_test::core::clipboard;
        use iced_test::core::renderer::{Headless, Style};
        use iced_test::runtime::user_interface::{Cache, UserInterface};

        const WINDOW: Size = Size::new(1920.0, 1080.0);
        const FRAMES: usize = 120;
        look::update(|choice| choice.glow = 200);
        let view = |frame: usize| -> Element<'static, ()> {
            let mut rows = column![
                row![
                    part::on(Glyph::CHECK),
                    part::on(Glyph::CLOSE),
                    part::playing(Glyph::CHEVRON_RIGHT)
                ]
                .spacing(8)
            ]
            .spacing(10)
            .padding(40);
            for sound in 0..8 {
                let mut line = row![].spacing(6);
                for s in 0..16 {
                    // A step plays and fades: strength follows a sine of the frame, the hit is on its "own" step.
                    let phase = (frame + sound * 3 + s * 5) as f32 * 0.21;
                    let lamp =
                        LampPaint::step(Size::new(64.0, 34.0), crate::testing::demo(sound % 5))
                            .part(0.5 + 0.5 * phase.sin())
                            .hit((frame / 4) % 16 == s);
                    line = line.push(part::lamp(lamp));
                }
                rows = rows.push(line);
            }
            rows.into()
        };
        for (backend, pixels) in [("tiny-skia", false), ("tiny-skia", true), ("wgpu", true)] {
            let _turn = crate::testing::gpu_turn(backend);
            let Some(mut renderer) = block_on(<iced::Renderer as Headless>::new(
                crate::testing::FONT,
                crate::standard::text(crate::standard::scale::TEXT_SM).into(),
                Some(backend),
            )) else {
                println!("frame_time_first_light: no {backend}");
                continue;
            };
            let mut cache = Cache::default();
            let mut times = Vec::with_capacity(FRAMES);
            let before = built();
            for frame in 0..FRAMES + 1 {
                #[allow(clippy::disallowed_methods, reason = "measures real frame time")]
                let started = std::time::Instant::now();
                let mut ui = UserInterface::build(view(frame), WINDOW, cache, &mut renderer);
                let redraw = iced::Event::Window(window::Event::RedrawRequested(motion::now()));
                let _ = ui.update(
                    &[redraw],
                    mouse::Cursor::Unavailable,
                    &mut renderer,
                    &mut clipboard::Null,
                    &mut Vec::new(),
                );
                let style = Style {
                    text_color: crate::theme::text(),
                };
                ui.draw(
                    &mut renderer,
                    &iced::Theme::Dark,
                    &style,
                    mouse::Cursor::Unavailable,
                );
                cache = ui.into_cache();
                if pixels {
                    let _ = renderer.screenshot(
                        Size::new(WINDOW.width as u32, WINDOW.height as u32),
                        1.0,
                        crate::theme::workspace(),
                    );
                }
                // The first frame builds layout and caches from scratch and is not measured.
                if frame > 0 {
                    times.push(started.elapsed());
                }
            }
            times.sort();
            let ms = |d: std::time::Duration| d.as_secs_f64() * 1000.0;
            println!(
                "frame_time_first_light ({}): median {:.2} ms, p95 {:.2} ms, worst {:.2} ms; built {} lights in {FRAMES} frames",
                if pixels {
                    format!("{backend}, pixels")
                } else {
                    format!("{backend}, build + draw")
                },
                ms(times[FRAMES / 2]),
                ms(times[FRAMES * 95 / 100]),
                ms(times[FRAMES - 1]),
                built() - before,
            );
            if !pixels {
                // UI budget is 8 ms of 16.6: light comes only from the cache.
                assert!(ms(times[FRAMES / 2]) < 8.0, "median over budget");
            }
        }
        look::update(|choice| *choice = Choice::default());
    }

    /// The halo fit is keyed by size in whole pixels: blocks on a canvas under smooth
    /// zoom change size by fractions of a pixel every frame, and the fit is not
    /// repeated.
    #[test]
    fn the_halo_fit_is_by_whole_pixels() {
        let before = crate::light::lamp::halos();
        let first = crate::light::fit_halo(Size::new(120.2, 30.0), 22.0, 0.0, 0.45);
        for k in 0..10 {
            let width = 119.6 + k as f32 * 0.08;
            assert_eq!(
                crate::light::fit_halo(Size::new(width, 30.0), 22.0, 0.0, 0.45),
                first,
                "{width}"
            );
        }
        assert_eq!(crate::light::lamp::halos() - before, 1, "a single fit");
    }
}
