//! Surface: the panel border by `focus` and `look`, the content inset and the
//! corners. The main check is "a corner does not depend on the content": the same
//! surface with empty content and with content filled to the edges gives a
//! bit-identical frame outside the content rectangle. So a child can neither draw
//! a square corner nor leave the shape, in all themes and at all scales.

use iced::widget::{Space, container};
use iced::{Color, Element, Length, Size};

use super::*;
use crate::testing as frame;
use crate::testing as look;
use crate::testing::Choice;
use crate::testing::Theme as ThemeName;
use crate::theme;
use lumora_fx::gauss::shadow_falloff as halo_falloff;

#[test]
fn the_active_panel_is_lifted_and_the_others_are_dimmed() {
    let look = PanelOptions::default();
    let on = Paint::of(1.0, look);
    let off = Paint::of(0.0, look);
    // A panel stands apart by its tone: it has no border, in use or not, and no light of one.
    for paint in [on, off] {
        assert_eq!((paint.edge.a, paint.top.a), (0.0, 0.0));
        assert_eq!((paint.glow_in, paint.glow_out, paint.halo), (0.0, 0.0, 0.0));
    }
    assert_eq!((on.lift, off.lift), (1.0, 0.0));
    assert_eq!((on.rest, off.rest), (0.0, 1.0));
    assert_eq!(on.dim, 0.0, "the active one is not dimmed");
    assert!((off.dim - 0.12).abs() < 1e-6, "inactive: 12 %");
}

#[test]
fn neon_and_depth_off_give_flat_glass_like_zero_percent() {
    let look = PanelOptions {
        neon: false,
        depth: false,
        ..PanelOptions::default()
    };
    // Without neon and depth the active panel looks like the others.
    assert_eq!(Paint::of(1.0, look), Paint::of(0.0, look));
    assert_eq!(Paint::of(0.0, look).dim, 0.0);
    let zero = PanelOptions {
        recede: 0,
        ..PanelOptions::default()
    };
    assert_eq!(Paint::of(0.0, zero).dim, 0.0);
}

#[test]
fn glow_scales_the_light_of_a_ring_and_without_a_ring_there_is_none() {
    let close = |a: (f32, f32, f32), b: (f32, f32, f32)| {
        (a.0 - b.0).abs() + (a.1 - b.1).abs() + (a.2 - b.2).abs() < 1e-6
    };
    let (inward, outward) = (theme::NEON_IN, theme::NEON_OUT);
    assert!(close(ring_light(true, 1.0, 100), (inward, outward, 0.0)));
    assert!(close(
        ring_light(true, 1.0, 200),
        (2.0 * inward, 2.0 * outward, 0.0)
    ));
    assert!(close(ring_light(true, 0.0, 200), (0.0, 0.0, 0.0)));
    assert!(close(ring_light(false, 1.0, 200), (0.0, 0.0, 0.0)));
}

/// A `0 0 18px -4px` halo: about a third of the peak at the edge, then weaker,
/// nearly gone by the last ring.
#[test]
fn halo_falls_off_like_a_blurred_shadow() {
    let halo = Halo {
        peak: 0.18,
        blur: 18.0,
        spread: -4.0,
        rings: 16,
    };
    let at = |t: f32| halo_falloff(t, halo.blur, halo.spread);
    assert!((at(0.0) - 0.33).abs() < 0.01, "{}", at(0.0));
    assert!((halo_falloff(0.0, 18.0, 0.0) - 0.5).abs() < 1e-3);
    assert!(at(5.0) < at(1.0));
    assert!(at(f32::from(halo.rings)) < 0.02);
}

/// The corner of the content rectangle lies inside the shape for any radius and
/// border width (no farther than `radius` from the arc center), and along straight
/// edges content does not go under the border.
#[test]
fn the_content_corner_is_inside_the_shape() {
    for radius in (0..=32).map(|r| r as f32 * 0.5) {
        for ring in [0.5_f32, 2.0 / 3.0, 0.8, 1.0, 4.0 / 3.0, 2.0] {
            let d = inset(radius, ring);
            for (axis, value) in [("x", d.x), ("y", d.y)] {
                assert!(
                    value >= ring,
                    "{radius}/{ring}: {axis} = {value} is thinner than the border"
                );
                assert_eq!(value, value.round(), "{radius}/{ring}: {axis} is not whole");
            }
            let from_centre = (radius - d.x).max(0.0).hypot((radius - d.y).max(0.0));
            assert!(
                from_centre <= radius + 1e-4,
                "{radius}/{ring}: content corner {from_centre} from the arc center"
            );
        }
    }
    assert_eq!(
        inset(crate::standard::PANEL.r(), 1.0),
        Inset { x: 5.0, y: 4.0 }
    );
    assert_eq!(
        inset(crate::standard::DIALOG.live_r(), 1.0),
        Inset { x: 6.0, y: 4.0 }
    );
    // The strip of a window panel holds a header of 24 below that inset.
    assert_eq!(strip_h(), crate::standard::ROW_CONTROL);
}

/// A surface to check: name, look, whether all corners are rounded.
type Kind = (&'static str, fn() -> Skin, bool);

/// The surfaces being checked.
fn kinds() -> Vec<Kind> {
    fn rest() -> Skin {
        Paint::of(0.0, PanelOptions::default()).skin(PanelOptions::default(), false)
    }
    fn active() -> Skin {
        Paint::of(1.0, PanelOptions::default()).skin(PanelOptions::default(), false)
    }
    fn cheap() -> Skin {
        Paint::of(0.0, PanelOptions::default()).skin(PanelOptions::default(), true)
    }
    fn deep() -> Skin {
        let look = PanelOptions {
            depth: true,
            ..PanelOptions::default()
        };
        Paint::of(0.0, look).skin(look, false)
    }
    fn bar_menu() -> Skin {
        menu_skin(true)
    }
    fn menu() -> Skin {
        menu_skin(false)
    }
    fn island() -> Skin {
        island_skin(false, true)
    }
    vec![
        ("panel", rest as fn() -> Skin, true),
        ("panel-active", active, true),
        ("panel-cheap", cheap, true),
        ("panel-depth", deep, true),
        ("dialog", dialog_skin, true),
        ("menu", menu, true),
        // Menu of the menu bar: the top left corner is square by design.
        ("menu-from-bar", bar_menu, false),
        ("tip", tip_skin, true),
        ("note", hint_skin, true),
        ("island", island, true),
    ]
}

const SIZE: Size = Size::new(200.0, 120.0);
/// Room around the surface, where shadow and glow are visible.
const MARGIN: f32 = 40.0;
/// How far mirrored pixels may differ: tiny-skia anti-aliasing is not strictly
/// symmetric (up to 6 at the edge of an arc); a seam or a square corner gives tens.
const MIRROR: u8 = 6;
/// How many corner pixels may exceed `MIRROR`: the bright border of an active
/// panel at 150 and 200 % gives up to 14 such anti-aliasing pixels on four corners.
const MIRROR_PIXELS: usize = 24;
/// Even anti-aliasing never differs more than this: it is a seam.
const SEAM: u8 = 40;
/// How much the step at the shape may exceed twice the next one: more is a line, not a shadow.
/// A CSS shadow (Gaussian) is steepest at the shape; outside a straight edge each step
/// is at most about half of the previous one, so the check allows twice the next step.
const LINE: u8 = 6;

/// A frame of the surface `skin` on a backdrop; `full` fills the content to the
/// edges with a bright color that no theme has.
fn shot(skin: Skin, full: bool, scale: f32) -> Vec<u8> {
    let well = theme::tk(|t| t.panel_well);
    let body: Element<'static, ()> = if full {
        Element::new(Spill)
    } else {
        Space::new().width(Length::Fill).height(Length::Fill).into()
    };
    let view: Element<'static, ()> = container(surface(body, skin))
        .padding(MARGIN)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_: &iced::Theme| container::Style {
            background: Some(well.into()),
            ..container::Style::default()
        })
        .into();
    frame::pixels(view, SIZE, scale)
}

fn pixel(rgba: &[u8], width: usize, x: usize, y: usize) -> [u8; 4] {
    let at = (y * width + x) * 4;
    [rgba[at], rgba[at + 1], rgba[at + 2], rgba[at + 3]]
}

fn far(a: [u8; 4], b: [u8; 4], by: u8) -> bool {
    a.iter().zip(b).any(|(a, b)| a.abs_diff(b) > by)
}

/// The four corners of every surface in all themes at 100 / 150 / 200 %:
/// - outside the content rectangle the frame does not depend on the content, bit
///   for bit (no square hidden by a mask and nothing leaves the shape);
/// - the corner is rounded: the outermost corner pixel differs from the pixel in
///   the middle of the same edge;
/// - no dark line at the edge: the pixel right past a straight edge is nearly like
///   two pixels further (the shadow is smooth, there is no line);
/// - left and right corners are mirrored (no seam on one side).
#[test]
fn corners_are_round_by_construction_in_every_theme_and_scale() {
    let mut failures = Vec::new();
    for theme in ThemeName::EVERY {
        for scale in [1.0_f32, 1.5, 2.0] {
            look::update(|now| {
                *now = Choice {
                    theme,
                    scale,
                    ..Choice::default()
                }
            });
            for (name, skin, round) in kinds() {
                let skin = skin();
                let flat = skin.panel.is_plain();
                let d = skin.inset();
                let bare = shot(
                    Skin {
                        drops: Vec::new(),
                        glow_in: None,
                        ..skin.clone()
                    },
                    false,
                    scale,
                );
                let empty = shot(skin.clone(), false, scale);
                let full = shot(skin, true, scale);
                let width = (SIZE.width * scale).round() as usize;
                let height = (SIZE.height * scale).round() as usize;
                let device = |v: f32| (v * scale).round() as usize;
                let (left, top) = (device(MARGIN), device(MARGIN));
                let (right, bottom) = (device(SIZE.width - MARGIN), device(SIZE.height - MARGIN));
                // Pixels the content touches even by an edge: at 150 % the content
                // edge may fall on half a pixel.
                let floor = |v: f32| (v * scale).floor() as usize;
                let ceil = |v: f32| (v * scale).ceil() as usize;
                let safe = (
                    floor(MARGIN + d.x),
                    floor(MARGIN + d.y),
                    ceil(SIZE.width - MARGIN - d.x),
                    ceil(SIZE.height - MARGIN - d.y),
                );
                let case = format!("{name} {} @{scale}", theme.name());
                // 1. Outside the content: bit for bit.
                let mut leaks = 0;
                for y in 0..height {
                    for x in 0..width {
                        let inside = x >= safe.0 && x < safe.2 && y >= safe.1 && y < safe.3;
                        if !inside && pixel(&empty, width, x, y) != pixel(&full, width, x, y) {
                            leaks += 1;
                        }
                    }
                }
                if leaks > 0 {
                    failures.push(format!(
                        "{case}: content seen outside the shape in {leaks} px"
                    ));
                }
                // 2. Corners are rounded: the first pixel past the border at the
                // corner is no longer fill, while at the middle of the edge it is.
                // The probe is near the border but past the corner arc: the pixel
                // center is farther from the arc center than radius + 0.5. With
                // small corners (menu 6 at 150 %) the pixel right under the border
                // still lies on it and does not measure rounding.
                let ring = device(ring_of(&name_skin(name))).max(1);
                let arc = name_skin(name).largest() * scale;
                let beyond = (arc - (arc + 0.5) / std::f32::consts::SQRT_2 - 0.5).floor();
                let probe = ring.min(beyond.max(0.0) as usize);
                let mid_y = (top + bottom) / 2;
                let (l, r) = (left + probe, right - 1 - probe);
                let (t, b) = (top + probe, bottom - 1 - probe);
                let corners = [
                    ("top left", (l, t), (l, mid_y)),
                    ("top right", (r, t), (r, mid_y)),
                    ("bottom left", (l, b), (l, mid_y)),
                    ("bottom right", (r, b), (r, mid_y)),
                ];
                // The shape is measured without its drops: a dark CSS shadow next to a
                // dark panel can be nearly the panel colour, which says nothing about the corner.
                let ground = pixel(&bare, width, 1, 1);
                for (at, (cx, cy), (ex, ey)) in corners {
                    if !round && at == "top left" {
                        continue;
                    }
                    let corner = pixel(&bare, width, cx, cy);
                    let fill = pixel(&bare, width, ex, ey);
                    // The fill is almost the backdrop color (an island in a theme of one colour):
                    // the rounding is not visible and there is nothing to check.
                    if far(fill, ground, 6) && !far(corner, fill, 4) {
                        failures.push(format!(
                            "{case}: {at} corner is square ({corner:?} = fill {fill:?})"
                        ));
                    }
                }
                // 3. No line at the edge: outside a straight edge the color changes
                // smoothly (shadow), with no jump right at the shape.
                for (x0, x1, x2) in [
                    (left - 1, left - 2, left - 3),
                    (right, right + 1, right + 2),
                ] {
                    let (p0, p1, p2) = (
                        pixel(&empty, width, x0, mid_y),
                        pixel(&empty, width, x1, mid_y),
                        pixel(&empty, width, x2, mid_y),
                    );
                    let step = |a: [u8; 4], b: [u8; 4]| {
                        a.iter()
                            .zip(b)
                            .map(|(a, b)| a.abs_diff(b))
                            .max()
                            .unwrap_or(0)
                    };
                    if u16::from(step(p0, p1)) > 2 * u16::from(step(p1, p2)) + u16::from(LINE) {
                        failures.push(format!(
                            "{case}: line at edge x={x0}: {p0:?}, further {p1:?}, {p2:?}"
                        ));
                    }
                }
                // 4. Left and right corners are mirrored, without shadow and neon:
                // their blur and rings are not strictly symmetric in tiny-skia. A
                // theme material (slanted light and grain) makes corners differ on
                // purpose: it gets the shape check, not the mirror one.
                if round && flat {
                    let reach = device(crate::standard::DIALOG.live_r() + 2.0);
                    let mut seams = 0;
                    let mut worst = 0;
                    for y in (top..top + reach).chain(bottom - reach..bottom) {
                        for x in left..left + reach {
                            let mirror = width - 1 - x;
                            let (a, b) =
                                (pixel(&bare, width, x, y), pixel(&bare, width, mirror, y));
                            let diff = a
                                .iter()
                                .zip(b)
                                .map(|(a, b)| a.abs_diff(b))
                                .max()
                                .unwrap_or(0);
                            worst = worst.max(diff);
                            if diff > MIRROR {
                                seams += 1;
                            }
                        }
                    }
                    if seams > MIRROR_PIXELS || worst > SEAM {
                        failures.push(format!(
                            "{case}: corners not mirrored in {seams} px (up to {worst})"
                        ));
                    }
                }
            }
        }
    }
    look::update(|now| *now = Choice::default());
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

fn name_skin(name: &str) -> Skin {
    kinds()
        .into_iter()
        .find(|(n, _, _)| *n == name)
        .map(|(_, skin, _)| skin())
        .expect("the kind exists")
}

fn ring_of(skin: &Skin) -> f32 {
    skin.ring
}

/// A misbehaving child: fills everything within 1000 points around itself with a
/// bright color, past its own bounds and the area given to it. Only the clipping
/// of the surface decides what it can draw.
struct Spill;

impl Widget<(), iced::Theme, iced::Renderer> for Spill {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        renderer.fill_quad(
            Quad {
                bounds: layout.bounds().expand(1000.0),
                ..Quad::default()
            },
            Color {
                r: 1.0,
                g: 0.0,
                b: 1.0,
                a: 1.0,
            },
        );
    }
}

/// A window within (w, h) is that big outside, frame included, when its content would be bigger,
/// and as big as its content when it is smaller.
#[test]
fn a_window_within_a_size_is_no_bigger_outside() {
    use iced::advanced::layout::Limits;
    use iced::advanced::widget::Tree;
    use iced::widget::space;
    let renderer = iced::futures::executor::block_on(
        <iced::Renderer as iced_test::core::renderer::Headless>::new(
            iced::Font::DEFAULT,
            iced::Pixels(12.0),
            Some("tiny-skia"),
        ),
    )
    .expect("tiny-skia");
    let outer = |content: Size| {
        let mut element: Element<'static, ()> = super::window_within(
            space().width(content.width).height(content.height),
            Size::new(400.0, 300.0),
        );
        let mut tree = Tree::new(&element);
        let room = Limits::new(Size::ZERO, Size::new(1600.0, 900.0));
        element
            .as_widget_mut()
            .layout(&mut tree, &renderer, &room)
            .size()
    };
    assert_eq!(outer(Size::new(2000.0, 2000.0)), Size::new(400.0, 300.0));
    let d = super::dialog_inset();
    let small = outer(Size::new(100.0, 50.0));
    assert_eq!(small, Size::new(100.0 + 2.0 * d.x, 50.0 + 2.0 * d.y));
}

/// In a panel a screen stands [`plate_pad`] from the plate at the sides and at the bottom, whatever
/// the panel keeps for its corners, and right under the header.
#[test]
fn a_screen_stands_evenly_from_the_edge_of_its_plate() {
    use crate::meaning::{Meaning, Role, meant};
    const ROOM: Size = Size::new(300.0, 200.0);
    let held = meant(
        container(Space::new())
            .width(Length::Fill)
            .height(Length::Fill),
        Meaning::new(Role::Group, "screen"),
    );
    let content = iced::widget::column![
        Space::new().height(strip_h()),
        container(screen(held)).padding(screen_inset()),
    ];
    let view: Element<'_, ()> = panel(content, 1.0, PanelOptions::default(), false, None);
    let parts = crate::testing::parts(view, ROOM);
    let place = parts
        .iter()
        .find(|part| part.meaning.name == "screen")
        .expect("the screen")
        .bounds;
    assert_eq!(
        (
            place.x,
            ROOM.width - place.x - place.width,
            ROOM.height - place.y - place.height,
            place.y,
        ),
        (plate_pad(), plate_pad(), plate_pad(), TABS_H),
    );
}

/// A window that does not dim what is under it still keeps the mouse from it, and stands where the
/// dimming one does.
#[test]
fn a_clear_window_leaves_the_picture_and_takes_the_mouse() {
    use iced::advanced::clipboard;
    use iced_test::runtime::user_interface::{Cache, UserInterface};
    const ROOM: Size = Size::new(200.0, 160.0);
    type Window = fn(Element<'static, u8>) -> Element<'static, u8>;
    let view = |window: Option<Window>| -> Element<'static, u8> {
        let under = iced::widget::mouse_area(
            container(Space::new())
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .on_press(1)
        .on_enter(2)
        .on_scroll(|_| 3);
        let over = window.map(|window| window(Space::new().width(40).height(40).into()));
        iced::widget::stack![under].push(over).into()
    };
    let clear: Window = |framed| modal_clear(framed, 10.0);
    let dim: Window = |framed| modal_inset(framed, 10.0);
    let bare = crate::testing::pixels(view(None), ROOM, 1.0);
    assert!(bare == crate::testing::pixels(view(Some(clear)), ROOM, 1.0));
    assert!(bare != crate::testing::pixels(view(Some(dim)), ROOM, 1.0));

    let said = |window: Option<Window>| {
        let mut renderer = crate::testing::renderer("tiny-skia").expect("tiny-skia");
        let mut ui = UserInterface::build(view(window), ROOM, Cache::default(), &mut renderer);
        let mut messages = Vec::new();
        let at = iced::Point::new(20.0, 20.0);
        let events = [
            iced::mouse::Event::CursorMoved { position: at },
            iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left),
            iced::mouse::Event::WheelScrolled {
                delta: iced::mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
            },
        ];
        let _ = ui.update(
            &events.map(iced::Event::Mouse),
            iced::mouse::Cursor::Available(at),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        messages.sort_unstable();
        messages
    };
    assert_eq!(said(None), [1, 2, 3]);
    assert_eq!(said(Some(clear)), [0; 0]);
}

/// What lies in a plate turns its corner with it: the band between them is one width all round.
#[test]
fn a_corner_inside_a_plate_is_nested_in_it() {
    let plate = crate::standard::Radius::Panel.live();
    assert_eq!(screen_radius() + plate_pad(), plate);
}

/// Over panels of glass a panel that lies over the others is of their smoked glass, and nothing is seen through it; in
/// any other look it is a dialog.
#[test]
fn a_panel_over_panels_of_glass_is_their_smoked_glass() {
    assert_eq!(panel_over_skin().fill, dialog_skin().fill);
    let before = look::with(Clone::clone);
    let mut glassy = before;
    glassy.colors.glass = 1.0;
    crate::scheme::set(glassy);
    let (skin, smoke) = (
        panel_over_skin(),
        crate::light::world::smoke_of(theme::panel()),
    );
    crate::scheme::set(before);
    assert_eq!((skin.fill, skin.fill.a), (smoke, 1.0));
    assert!(skin.plate.is_none(), "it is not cut from the sheet");
}

/// A risen panel and the last line under it are one ground in every theme: no edge, no gap and no other tone
/// where they meet, side to side, wherever the line falls between two pixels. Its head is round, its foot is not.
#[test]
fn a_risen_panel_is_one_ground_with_the_last_line() {
    use crate::parts::status;
    use iced::widget::{Space, column};
    let cases = [
        (1.0_f32, 80.0),
        (1.0, 80.4),
        (1.0, 79.6),
        (1.5, 80.0),
        (2.0, 80.3),
    ];
    for theme in ThemeName::EVERY {
        for (scale, high) in cases {
            let size = Size::new(200.0, high + status::HEIGHT);
            look::update(|now| {
                *now = Choice {
                    theme,
                    scale,
                    ..Choice::default()
                }
            });
            let shot = |ground: bool| {
                let risen: Element<'static, ()> = if ground {
                    risen(Space::new().width(Length::Fill).height(high), None)
                } else {
                    Space::new().height(high).into()
                };
                let window = column![risen, status::strip(Space::new())];
                frame::pixels(window.into(), size, scale)
            };
            let (seen, bare) = (shot(true), shot(false));
            let device = |v: f32| (v * scale).round() as usize;
            let (width, height) = (device(size.width), device(size.height));
            let line = pixel(&seen, width, width / 2, height - 3);
            let case = format!("{} {high} @{scale}", theme.name());
            let foot = device(high);
            for y in foot / 2..height - 1 {
                for x in [0, width / 2, width - 1] {
                    let here = pixel(&seen, width, x, y);
                    assert!(!far(here, line, 1), "{case}: {x} {y}: {here:?} {line:?}");
                }
            }
            for x in [0, width - 1] {
                let (corner, under) = (pixel(&seen, width, x, 0), pixel(&bare, width, x, 0));
                assert_eq!(corner, under, "{case}: the head is round at {x}");
            }
        }
    }
    // The samples of the kit give the line, the title and the window one tone: here the line has its own.
    look::rebuild();
    let mut own = crate::scheme::with(Clone::clone);
    own.colors.activity = theme::mix(theme::activity(), theme::text(), 0.3);
    crate::scheme::set(own);
    let window = column![
        risen(Space::new().width(Length::Fill).height(80.0), None::<()>),
        status::strip(Space::new())
    ];
    let seen = frame::pixels(window.into(), Size::new(200.0, 100.0), 1.0);
    let [over, under] = [70, 95].map(|y| pixel(&seen, 200, 100, y));
    assert_eq!(over, under);
    assert!(far(over, [5, 5, 6, 255], 20), "{over:?}");
    look::rebuild();
}
