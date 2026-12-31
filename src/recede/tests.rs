use iced::widget::{Space, column, container, scrollable};
use iced::{Element, Length, Padding, Size};

use super::*;
use crate::parts::{scrollbar, surface};
use crate::scheme::{self, Dress, Palette, Places};

fn shape(area: [i32; 4], radius: f32) -> Shape {
    Shape {
        area,
        seen: area,
        radius,
    }
}

/// The pieces cover every pixel of the panel once, each by the topmost shape there; in the pixels
/// a round corner cuts, the neighbours share the whole.
#[test]
fn the_pieces_are_the_panel_without_a_seam() {
    let shapes = [
        shape([0, 0, 60, 48], 9.0),
        shape([3, 3, 30, 45], 6.5),
        // Inside the second one, square.
        shape([8, 10, 24, 20], 0.0),
        // Half scrolled away.
        Shape {
            seen: [34, 12, 57, 30],
            ..shape([34, 4, 57, 30], 5.0)
        },
    ];
    let mut shares = vec![[0.0_f32; 4]; 60 * 48];
    pieces(&shapes, |[x0, y0, x1, y1], number, share| {
        for y in y0..y1 {
            for x in x0..x1 {
                shares[(y * 60 + x) as usize][number] += share;
            }
        }
    });
    for y in 0..48 {
        for x in 0..60 {
            let got = shares[(y * 60 + x) as usize];
            let mut rest = 1.0;
            for (number, shape) in shapes.iter().enumerate().rev() {
                let want = rest * shape.covers(x, y);
                rest -= want;
                assert!(
                    (got[number] - want).abs() < 1e-5,
                    "pixel {x}, {y}, shape {number}: {} for {want}",
                    got[number]
                );
            }
            let whole: f32 = got.iter().sum();
            assert!(
                (whole - shapes[0].covers(x, y)).abs() < 1e-5,
                "pixel {x}, {y} is veiled {whole}"
            );
        }
    }
}

/// A panel that lies as it did is not cut again; one whose place moved by a pixel is.
#[test]
fn a_cut_is_kept_for_the_very_same_places() {
    let panel = |left| vec![shape([0, 0, 60, 48], 9.0), shape([left, 3, 30, 45], 6.5)];
    let first = cut(panel(3));
    assert!(Rc::ptr_eq(&first, &cut(panel(3))));
    let moved = cut(panel(4));
    assert!(!Rc::ptr_eq(&first, &moved));
    let mut anew = Vec::new();
    pieces(&panel(4), |area, number, share| {
        anew.push((area, number, share));
    });
    assert_eq!(*moved, anew[..]);
}

const ROOM: Size = Size::new(120.0, 100.0);

/// A light panel with near black displays and cards; its lists have no ground of their own.
fn in_a_material<'a>(content: Element<'a, ()>, focus: f32) -> Element<'a, ()> {
    with_lists_on(Palette::light().tokens.panel, content, focus)
}

/// The same with the lists on `ground`.
fn with_lists_on<'a>(ground: Color, content: Element<'a, ()>, focus: f32) -> Element<'a, ()> {
    let dress = |palette: Palette, ground: Color| {
        let mut tokens = palette.tokens;
        (tokens.panel, tokens.workspace) = (ground, ground);
        Dress {
            tokens,
            materials: palette.materials,
            app: palette.app,
            empty: palette.empty,
        }
    };
    let light = dress(Palette::light(), Palette::light().tokens.panel);
    let dark = dress(Palette::dark(), crate::cast::tone([20.0, 22.0, 25.0]));
    let places: &'static Places = Box::leak(Box::new(Places {
        panel: light,
        desk: light,
        list: dress(Palette::light(), ground),
        well: dark,
        card: dark,
    }));
    scheme::scope_with(move || {
        surface::panel(
            content,
            focus,
            surface::PanelOptions::default(),
            false,
            None,
        )
    })
    .vars(move |vars| {
        vars.palette = Palette {
            places: Some(places),
            ..Palette::light()
        };
    })
    .into()
}

fn pixel(frame: &[u8], scale: f32, x: f32, y: f32) -> [u8; 3] {
    let width = (ROOM.width * scale).round() as usize;
    let at = ((y * scale) as usize * width + (x * scale) as usize) * 4;
    [frame[at], frame[at + 1], frame[at + 2]]
}

/// Whether two colours differ by no more than the rounding of one blend.
fn same(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 1)
}

/// A black display on a light plate stays as black as it was; the plate goes toward the window.
#[test]
fn a_display_keeps_its_ground_in_a_panel_that_is_not_active() {
    let view = |focus| {
        in_a_material(
            container(surface::screen(
                Space::new().width(Length::Fill).height(Length::Fill),
            ))
            .padding(20)
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
            focus,
        )
    };
    for scale in [1.0, 1.25, 1.5] {
        let [active, away] =
            [1.0, 0.0].map(|focus| crate::testing::pixels(view(focus), ROOM, scale));
        let at = |frame: &[u8], x, y| pixel(frame, scale, x, y);
        assert_eq!(at(&active, 60.0, 50.0), [20, 22, 25], "{scale}");
        assert!(same(at(&away, 60.0, 50.0), [20, 22, 25]), "{scale}");
        let plate = [&active, &away].map(|frame| at(frame, 10.0, 50.0));
        assert!(!same(plate[0], plate[1]), "{scale}: {plate:?}");
    }
}

/// A list that is the plate itself fades with it, so it is no lighter spot on a panel that is not
/// active; a list with a ground of its own keeps it.
#[test]
fn a_list_fades_with_the_plate_unless_it_has_a_ground() {
    let room = || Space::new().width(Length::Fill).height(Length::Fill);
    let middle = |ground: Color, content: Element<'static, ()>| {
        let frame = crate::testing::pixels(with_lists_on(ground, content, 0.0), ROOM, 1.0);
        pixel(&frame, 1.0, 60.0, 50.0)
    };
    let bare = Palette::light().tokens.panel;
    let plate = middle(bare, room().into());
    let list = middle(bare, scheme::lying(scheme::Place::List, 6.0, room()));
    assert_eq!(list, plate);
    let own = crate::cast::tone([200.0, 190.0, 170.0]);
    let list = container(room()).style(move |_| container::background(own));
    let list = middle(own, scheme::lying(scheme::Place::List, 6.0, list));
    assert!(same(list, [200, 190, 170]), "{list:?}");
}

/// A display is found where the scroll has brought it, not where the layout has it.
#[test]
fn a_scrolled_display_takes_its_ground_along() {
    let view = |focus| {
        let block = |height: f32| Space::new().width(Length::Fill).height(height);
        let list = column![block(200.0), surface::screen(block(30.0)), block(30.0),];
        in_a_material(
            container(
                scrollbar::vertical(scrollable(list).anchor_bottom().height(Length::Fill)).beside(),
            )
            .padding(Padding::from(10))
            .into(),
            focus,
        )
    };
    let [active, away] = [1.0, 0.0].map(|focus| crate::testing::pixels(view(focus), ROOM, 1.0));
    let mut rows = 0;
    for y in 0..100 {
        let y = y as f32;
        let (was, now) = (pixel(&active, 1.0, 40.0, y), pixel(&away, 1.0, 40.0, y));
        if was == [20, 22, 25] {
            rows += 1;
            assert!(same(now, was), "row {y}: {now:?}");
        }
    }
    assert_eq!(rows, 30, "the display shows whole");
}

/// The middle of a panel with a picture on it, and the plate beside the picture.
fn picture_and_plate(view: Element<'_, ()>, scale: f32) -> [[u8; 3]; 2] {
    let frame = crate::testing::pixels(view, ROOM, scale);
    [
        pixel(&frame, scale, 60.0, 50.0),
        pixel(&frame, scale, 10.0, 50.0),
    ]
}

/// A film stays as bright as it is while its panel dims: on a palette with places and on one with
/// a single veil, straight on the plate and inside a display.
#[test]
fn what_is_lit_keeps_its_light_in_a_panel_that_is_not_active() {
    const FILM: [u8; 3] = [90, 40, 160];
    let film = |lit: bool| -> Element<'static, ()> {
        let film = container(Space::new().width(Length::Fill).height(Length::Fill))
            .style(|_| container::background(crate::cast::tone(FILM.map(f32::from))));
        let film = scheme::scope(film);
        if lit { film.lit(6.0) } else { film }.into()
    };
    let around = |content: Element<'static, ()>| -> Element<'static, ()> {
        container(content)
            .padding(20)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    };
    let plain =
        |palette: Palette, content: Element<'static, ()>, focus: f32| -> Element<'static, ()> {
            scheme::scope_with(move || {
                surface::panel(
                    content,
                    focus,
                    surface::PanelOptions::default(),
                    false,
                    None,
                )
            })
            .vars(move |vars| vars.palette = palette)
            .into()
        };
    for scale in [1.0, 1.25, 1.5] {
        for (name, view) in [
            (
                "light",
                &(|lit, focus| plain(Palette::light(), around(film(lit)), focus))
                    as &dyn Fn(bool, f32) -> Element<'static, ()>,
            ),
            ("dark", &|lit, focus| {
                plain(Palette::dark(), around(film(lit)), focus)
            }),
            ("material", &|lit, focus| {
                in_a_material(around(film(lit)), focus)
            }),
            ("display", &|lit, focus| {
                in_a_material(around(surface::screen(film(lit))), focus)
            }),
        ] {
            let [picture, plate] = picture_and_plate(view(true, 0.0), scale);
            assert_eq!(picture, FILM, "{name} {scale}");
            let [paler, same_plate] = picture_and_plate(view(false, 0.0), scale);
            assert_ne!(paler, FILM, "{name} {scale}: nothing dims here");
            // The plate round it dims as it did.
            assert!(
                same(plate, same_plate),
                "{name} {scale}: {plate:?} for {same_plate:?}"
            );
        }
    }
}
