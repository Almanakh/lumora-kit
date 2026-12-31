#![allow(clippy::disallowed_methods, reason = "a test names its own colours")]

use iced::widget::{column, container, space};

use super::*;
use crate::testing::Film;

pub(super) const PLACE: Size = Size::new(300.0, 420.0);
/// What is in the panels of [`two_panels`].
pub(super) const INK: Color = iced::Color::from_rgb8(90, 40, 60);

/// Two panels one under the other with a gap between them; the lower one has an empty foot. What is in
/// them is `ink`.
pub(super) fn two_panels(ink: iced::Color) -> Element<'static, ()> {
    use crate::parts::surface::{PanelOptions, panel};
    let thing =
        |height: Length| crate::parts::surface::fill(space().width(240).height(height), ink);
    let glass = |inside: Element<'static, ()>| {
        // Nobody works in them, and what is in them has its own colour all the same.
        let options = PanelOptions {
            recede: 0,
            ..PanelOptions::default()
        };
        let glass = panel(inside, 0.0, options, false, None::<()>);
        container(glass).width(280).height(200)
    };
    let foot = column![Element::from(thing(Length::Fixed(40.0)))].height(Length::Fill);
    let panels = column![
        glass(Element::from(thing(Length::Fill))),
        space().height(4),
        glass(under(foot)),
    ];
    let well = container(panels)
        .padding(8.0)
        .width(Length::Fill)
        .height(Length::Fill);
    behind(well)
}

/// Where the empty foot of `view` begins.
fn begins(view: Element<'static, ()>) -> Option<f32> {
    let mut view: Element<'static, ()> = under(view);
    let mut tree = Tree::new(&view);
    let renderer = crate::testing::renderer("tiny-skia").unwrap();
    let limits = layout::Limits::new(Size::ZERO, PLACE);
    let node = view.as_widget_mut().layout(&mut tree, &renderer, &limits);
    foot(Layout::new(&node)).map(|foot| foot.y)
}

#[test]
fn the_place_begins_under_the_lowest_thing() {
    let thing = |height: f32| space().width(50).height(height);
    let scrolled = |height: f32| {
        let list = iced::widget::scrollable(column![thing(height)]);
        crate::parts::scrollbar::vertical(list.height(Length::Fill))
    };
    let full = |inside: Element<'static, ()>| container(inside).height(Length::Fill);
    assert_eq!(begins(full(thing(100.0).into()).into()), Some(128.0));
    let two = column![thing(50.0), full(column![thing(20.0), thing(30.0)].into())];
    assert_eq!(begins(two.height(Length::Fill).into()), Some(128.0));
    let list = column![thing(50.0), scrolled(100.0)].height(Length::Fill);
    assert_eq!(begins(list.into()), Some(178.0));
    // The last place that is high enough, one that is not, a panel that scrolls, a thing to the end.
    let most = PLACE.height - AWAY - LOW;
    assert_eq!(begins(scrolled(most).into()), Some(PLACE.height - LOW));
    assert_eq!(begins(scrolled(most + 1.0).into()), None);
    assert_eq!(begins(scrolled(2000.0).into()), None);
    assert_eq!(
        begins(full(space().width(50).height(Length::Fill).into()).into()),
        None
    );
}

/// A plate under words is a little wider than they are, stays in the window, and takes no notice of the
/// steps to what is not there now.
#[test]
fn a_low_plate_is_round_what_is_there() {
    let all = Rectangle::new(Point::ORIGIN, Size::new(400.0, 300.0));
    let words = Rectangle::new(Point::new(6.0, 280.0), Size::new(30.0, 14.0));
    let plate = low_plate(words, all, LOW_ASIDE).expect("a plate");
    assert_eq!((plate.b.x, plate.b.width), (LOW_AWAY, 42.0));
    assert_eq!(plate.b.height, LOW_PLATE);
    let none = Rectangle::new(Point::new(6.0, 280.0), Size::new(0.0, 14.0));
    assert!(low_plate(none, all, LOW_ASIDE).is_none());
    let mut row: Element<'static, ()> = iced::widget::row![
        space().width(8).height(8),
        container(space().width(0)),
        container(space().width(0).height(10)),
    ]
    .spacing(12)
    .into();
    let mut tree = Tree::new(&row);
    let renderer = crate::testing::renderer("tiny-skia").unwrap();
    let limits = layout::Limits::new(Size::ZERO, PLACE);
    let node = row.as_widget_mut().layout(&mut tree, &renderer, &limits);
    assert_eq!(node.bounds().width, 32.0);
    assert_eq!(filled(Layout::new(&node)).width, 8.0);
}

/// Two low plates that would touch are one, two that stand apart are two; a plate of another line is by itself.
#[test]
fn low_plates_that_would_touch_are_one() {
    let all = Rectangle::new(Point::ORIGIN, Size::new(960.0, 700.0));
    let laid = |places: &[Rectangle]| -> Vec<Rectangle> {
        LAIN.set(Some(Lain::on(all, None)));
        for place in places {
            let plate = low_plate(*place, all, LOW_ASIDE).expect("a plate");
            assert!(on_ground(true, || lies(plate)));
        }
        let lain = LAIN.take().expect("a ground");
        lain.plates.iter().flatten().map(|plate| plate.b).collect()
    };
    let at = |x: f32, y: f32| Rectangle::new(Point::new(x, y), Size::new(100.0, 14.0));
    let near = laid(&[at(20.0, 20.0), at(146.0, 20.0)]);
    assert_eq!(near.len(), 1);
    assert_eq!((near[0].x, near[0].width), (10.0, 246.0));
    assert_eq!(laid(&[at(20.0, 20.0), at(149.0, 20.0)]).len(), 2);
    assert_eq!(laid(&[at(20.0, 20.0), at(20.0, 60.0)]).len(), 2);
}

/// A dot by the edge of the window is in the middle of its plate.
#[test]
fn a_dot_is_in_the_middle_of_its_low_plate() {
    let all = Rectangle::new(Point::ORIGIN, Size::new(400.0, 300.0));
    let dot = Rectangle::new(Point::new(12.0, 284.0), Size::new(8.0, 8.0));
    let plate = low_plate(dot, all, LOW_ASIDE).expect("a plate").b;
    assert_eq!((plate.x, plate.center_x()), (LOW_AWAY, dot.center_x()));
}

/// What a scene was asked for, in turn.
#[derive(Debug, Clone, PartialEq)]
enum Call {
    Step,
    Rest,
    /// The place, whether it is a foot, and whether its glass is the scene's.
    Below(Rectangle, bool, bool),
    /// The plates and the holes of the place.
    Above(usize, Vec<bool>),
}

/// A scene that writes down what it is asked for. Under a place it lays [`UNDER`], over it a line of [`OVER`].
#[derive(Default)]
struct Probe {
    moves: bool,
    is_ground: bool,
    draws_glass: bool,
    calls: RefCell<Vec<Call>>,
    lying: RefCell<Option<Lying>>,
}

const UNDER: Color = iced::Color::from_rgb8(20, 90, 40);
const OVER: Color = iced::Color::from_rgb8(200, 220, 30);

fn lay(renderer: &mut iced::Renderer, bounds: Rectangle, ink: Color) {
    use iced::advanced::Renderer as _;
    let quad = renderer::Quad {
        bounds,
        ..renderer::Quad::default()
    };
    // In no layer of its own, as an application would: where it lies is the kit's word.
    renderer.fill_quad(quad, ink);
}

impl Scene for Probe {
    fn step(&mut self, _dt: f32) -> bool {
        self.calls.get_mut().push(Call::Step);
        self.moves
    }

    fn rest(&mut self) {
        self.calls.get_mut().push(Call::Rest);
        self.moves = false;
    }

    fn below(&self, renderer: &mut iced::Renderer, place: &Place) {
        assert_eq!(place.window.size(), PLACE);
        let glass = place.glass.is_some();
        let call = Call::Below(place.bounds, place.is_foot, glass);
        self.calls.borrow_mut().push(call);
        assert_eq!(place.lying.plates().count(), 0, "it is not drawn yet");
        self.lying.replace(Some(place.lying.clone()));
        lay(renderer, place.bounds, UNDER);
    }

    fn above(&self, renderer: &mut iced::Renderer, bare: &Bare) {
        let holes = bare.holes().map(|(_, is_foot)| is_foot).collect();
        let call = Call::Above(bare.plates().count(), holes);
        self.calls.borrow_mut().push(call);
        let line = Size::new(bare.bounds().width, 20.0);
        lay(
            renderer,
            Rectangle::new(bare.bounds().position(), line),
            OVER,
        );
    }

    fn is_ground(&self) -> bool {
        self.is_ground
    }

    fn draws_glass(&self) -> bool {
        self.draws_glass
    }
}

type Shared = Rc<RefCell<Probe>>;

fn probe(probe: Probe) -> Shared {
    Rc::new(RefCell::new(probe))
}

/// One frame of `view` over the scene, and what it was asked for.
fn frame(film: &mut Film, view: Element<'static, ()>, scene: &Shared) -> (Vec<u8>, Vec<Call>) {
    scene.borrow_mut().calls.get_mut().clear();
    let view = around(view, Some(Rc::clone(scene) as Handle));
    let pixels = film.frame(view, &[], mouse::Cursor::Unavailable, true).1;
    let calls = scene.borrow().calls.borrow().clone();
    (pixels, calls)
}

fn dot(pixels: &[u8], x: usize, y: usize) -> [u8; 3] {
    let i = 4 * (y * PLACE.width as usize + x);
    [pixels[i], pixels[i + 1], pixels[i + 2]]
}

fn is(dot: [u8; 3], ink: Color) -> bool {
    let [r, g, b, _] = ink.into_rgba8();
    (dot.iter().zip([r, g, b])).all(|(a, b)| a.abs_diff(b) <= 1)
}

/// Every place asks for what is under it before its content is drawn; what is over an outermost place comes right
/// after its content, and what the window draws later lies over that.
#[test]
fn a_scene_is_under_each_place_and_over_the_outermost_one() {
    let scene = probe(Probe::default());
    let later = || crate::parts::surface::fill(space().width(30).height(30), INK);
    let view = iced::widget::stack![two_panels(INK), later()].into();
    let (pixels, calls) = frame(&mut Film::new(PLACE, 1.0), view, &scene);
    let whole = Rectangle::with_size(PLACE);
    let [
        Call::Step,
        Call::Below(first, false, false),
        Call::Below(foot, true, false),
        Call::Above(2, holes),
    ] = &calls[..]
    else {
        panic!("{calls:?}");
    };
    assert_eq!((*first, &holes[..]), (whole, &[true][..]));
    assert!(foot.y > 212.0 && foot.y + foot.height <= 412.5, "{foot:?}");
    assert!(is(dot(&pixels, 295, 300), UNDER), "beside the panels");
    let in_foot = dot(&pixels, 150, foot.y as usize + 30);
    assert!(is(in_foot, UNDER), "a foot: {in_foot:?}");
    assert!(is(dot(&pixels, 100, 60), INK), "the content is over it");
    assert!(is(dot(&pixels, 150, 15), OVER), "over the panel too");
    assert!(is(dot(&pixels, 15, 15), INK), "what is drawn later");
}

/// It asks for frames only while it moves, is seen and motion is on; otherwise it is laid to rest. Without motion it is
/// drawn all the same.
#[test]
fn a_scene_moves_only_where_it_is_seen() {
    let moving = || {
        probe(Probe {
            moves: true,
            ..Probe::default()
        })
    };
    let count = |calls: &[Call], call: &Call| calls.iter().filter(|one| *one == call).count();
    let open = || behind(space().width(300).height(420));
    let shut = || Element::from(space().width(300).height(420));

    let (mut film, scene) = (Film::new(PLACE, 1.0), moving());
    for _ in 0..3 {
        let (_, calls) = frame(&mut film, open(), &scene);
        assert!(film.moves && count(&calls, &Call::Rest) == 0, "{calls:?}");
    }
    scene.borrow_mut().moves = false;
    let _ = frame(&mut film, open(), &scene);
    assert!(!film.moves, "it has come to rest");

    let (mut film, scene) = (Film::new(PLACE, 1.0), moving());
    let _ = frame(&mut film, shut(), &scene);
    let (_, calls) = frame(&mut film, shut(), &scene);
    assert_eq!(calls, [Call::Step, Call::Rest], "nobody sees it");
    assert!(!film.moves);

    crate::testing::set_motion(false);
    let (mut film, scene) = (Film::new(PLACE, 1.0), moving());
    let (pixels, calls) = frame(&mut film, open(), &scene);
    crate::testing::set_motion(true);
    assert!(calls[0] == Call::Rest && count(&calls, &Call::Step) == 0);
    assert!(!film.moves && is(dot(&pixels, 100, 100), UNDER));
}

/// With no scene the window is as it is without [`around`].
#[test]
fn no_scene_changes_nothing() {
    let shot = |view: Element<'static, ()>| {
        let mut film = Film::new(PLACE, 1.0);
        film.frame(view, &[], mouse::Cursor::Unavailable, true).1
    };
    let view = || ground(two_panels(INK));
    assert!(shot(around(view(), None)) == shot(view()));
}

/// The look of this thread with panels of glass, or not.
fn glassy(glass: f32) {
    crate::testing::rebuild();
    let mut look = look::with(Clone::clone);
    look.colors.glass = glass;
    look::set(look);
}

/// A ground is asked for once, for the window, and hears what lies on it when that is drawn. Its panels are of glass only
/// if the theme asks for it and the scene draws it; otherwise they keep plates of their own.
#[test]
fn a_ground_is_laid_once_under_everything_on_wgpu() {
    let _turn = crate::testing::gpu_turn("wgpu");
    let Some(mut film) = Film::new(PLACE, 1.0).on("wgpu") else {
        return;
    };
    let whole = Rectangle::with_size(PLACE);
    for (theme, draws_glass) in [(0.0, true), (1.0, false), (1.0, true)] {
        glassy(theme);
        let scene = probe(Probe {
            is_ground: true,
            draws_glass,
            ..Probe::default()
        });
        let glass = theme > 0.0 && draws_glass;
        let (pixels, calls) = frame(&mut film, ground(two_panels(INK)), &scene);
        assert_eq!(calls, [Call::Step, Call::Below(whole, false, glass)]);
        let lying = scene.borrow_mut().lying.take().expect("a ground");
        let plates: Vec<Plate> = lying.plates().collect();
        assert_eq!(plates.len(), 2, "{plates:?}");
        let [upper, lower] = [plates[0], plates[1]];
        assert!(upper.bounds.y < lower.bounds.y && !upper.is_low);
        let end = |b: Rectangle| b.y + b.height;
        let clear = end(lower.bounds) - end(lower.smoked);
        assert_eq!(clear > 60.0, glass, "the clear foot of glass: {clear}");
        assert!(end(upper.smoked) > end(upper.bounds) - 10.0);
        assert!(is(dot(&pixels, 295, 300), UNDER));
        assert!(is(dot(&pixels, 100, 60), INK));
        // The empty foot of the lower panel.
        let foot = dot(&pixels, 150, 390);
        assert_eq!(is(foot, UNDER), glass, "{theme} {draws_glass}: {foot:?}");
    }
    glassy(0.0);
}

/// A panel that has risen from the last line is one glass with the plates of the line: what is smoked in it ends
/// where it does in theirs, and the clear edge under it is past the window.
#[test]
fn a_risen_panel_is_one_glass_with_the_line_on_wgpu() {
    use crate::parts::{status, status_line::status_line, surface};
    let _turn = crate::testing::gpu_turn("wgpu");
    let Some(mut film) = Film::new(PLACE, 1.0).on("wgpu") else {
        return;
    };
    glassy(1.0);
    let scene = probe(Probe {
        is_ground: true,
        draws_glass: true,
        ..Probe::default()
    });
    let line = status_line(space(), space(), space());
    let line = line.tabs(space().width(60).height(16), |_| 100.0);
    let risen = surface::risen(space().width(280).height(200), None::<()>);
    let above = PLACE.height - 200.0 - status::HEIGHT;
    let panels = behind(column![space().height(above), risen]);
    let view = column![panels, status::strip(line)];
    frame(&mut film, ground(view), &scene);
    let lying = scene.borrow_mut().lying.take().expect("a ground");
    let plates: Vec<Plate> = lying.plates().collect();
    let [panel, tabs] = plates[..] else {
        panic!("a panel and a low plate: {plates:?}");
    };
    assert!(!panel.is_low && tabs.is_low);
    let end = |b: Rectangle| b.y + b.height;
    assert!((panel.bounds.y - above).abs() < 0.01, "{panel:?}");
    let smoked = (end(panel.smoked), end(tabs.smoked));
    assert!((smoked.0 - smoked.1).abs() < 0.01, "{smoked:?}");
    assert!(end(panel.bounds) > PLACE.height);
    glassy(0.0);
}

/// Without a graphics card a ground is not laid, and the panels have plates of their own: the window is the same as with no
/// scene.
#[test]
fn without_a_card_there_is_no_ground() {
    glassy(1.0);
    let scene = probe(Probe {
        is_ground: true,
        draws_glass: true,
        ..Probe::default()
    });
    let mut film = Film::new(PLACE, 1.0);
    let (pixels, calls) = frame(&mut film, ground(two_panels(INK)), &scene);
    assert_eq!(calls, [Call::Step]);
    let bare = around(ground(two_panels(INK)), None);
    let mut film = Film::new(PLACE, 1.0);
    assert!(pixels == film.frame(bare, &[], mouse::Cursor::Unavailable, true).1);
    glassy(0.0);
}

/// A shader gets to the card with what lies on the ground; with no card nothing is drawn, and the scene is told so.
#[cfg(feature = "wgpu")]
mod shader {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use iced::wgpu;
    use iced::widget::shader::{Pipeline, Primitive, Program, Viewport};

    use super::*;

    /// A shader that draws nothing and counts the plates when the card is asked.
    struct Count {
        found: Arc<AtomicUsize>,
        drawn: Cell<Option<bool>>,
    }

    #[derive(Debug)]
    struct Print {
        lying: Lying,
        found: Arc<AtomicUsize>,
    }

    struct Nothing;

    impl Pipeline for Nothing {
        fn new(_: &wgpu::Device, _: &wgpu::Queue, _: wgpu::TextureFormat) -> Self {
            Self
        }
    }

    impl Primitive for Print {
        type Pipeline = Nothing;

        fn prepare(
            &self,
            _: &mut Nothing,
            _: &wgpu::Device,
            _: &wgpu::Queue,
            _: &Rectangle,
            _: &Viewport,
        ) {
            let count = self.lying.plates().count();
            self.found.store(count, Ordering::Relaxed);
        }

        fn draw(&self, _: &Nothing, _: &mut wgpu::RenderPass<'_>) -> bool {
            true
        }
    }

    struct Picture(Lying, Arc<AtomicUsize>);

    impl Program<()> for Picture {
        type State = ();
        type Primitive = Print;

        fn draw(&self, (): &(), _: mouse::Cursor, _: Rectangle) -> Print {
            Print {
                lying: self.0.clone(),
                found: Arc::clone(&self.1),
            }
        }
    }

    impl Scene for Count {
        fn step(&mut self, _: f32) -> bool {
            false
        }

        fn rest(&mut self) {}

        fn below(&self, renderer: &mut iced::Renderer, place: &Place) {
            let picture = Picture(place.lying.clone(), Arc::clone(&self.found));
            self.drawn.set(Some(shade(renderer, place.bounds, picture)));
        }

        fn is_ground(&self) -> bool {
            self.found.load(Ordering::Relaxed) == usize::MAX
        }
    }

    #[test]
    fn a_shader_knows_what_lies_on_the_ground_on_wgpu() {
        let _turn = crate::testing::gpu_turn("wgpu");
        let Some(mut film) = Film::new(PLACE, 1.0).on("wgpu") else {
            return;
        };
        let found = Arc::new(AtomicUsize::new(usize::MAX));
        let scene = Rc::new(RefCell::new(Count {
            found: Arc::clone(&found),
            drawn: Cell::new(None),
        }));
        let view = around(ground(two_panels(INK)), Some(Rc::clone(&scene) as Handle));
        film.frame(view, &[], mouse::Cursor::Unavailable, true);
        assert_eq!(scene.borrow().drawn.get(), Some(true));
        assert_eq!(found.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn without_a_card_no_shader_is_drawn() {
        let found = Arc::new(AtomicUsize::new(0));
        let scene = Rc::new(RefCell::new(Count {
            found: Arc::clone(&found),
            drawn: Cell::new(None),
        }));
        let view = around(two_panels(INK), Some(Rc::clone(&scene) as Handle));
        Film::new(PLACE, 1.0).frame(view, &[], mouse::Cursor::Unavailable, true);
        assert_eq!(scene.borrow().drawn.get(), Some(false));
    }
}

/// In the last line of a window everything on a ground stands in one line, whatever its height and wherever the
/// line would have put it; with no ground nothing moves.
#[test]
fn the_last_line_stands_in_one_line_on_a_ground() {
    let height = |is_ground: bool, high: f32| {
        let scene = probe(Probe {
            is_ground,
            ..Probe::default()
        });
        let line = low_last::<()>(space().width(40).height(high));
        let mut line = around(line, Some(scene as Handle));
        let mut tree = Tree::new(&line);
        let renderer = crate::testing::renderer("tiny-skia").unwrap();
        let limits = layout::Limits::new(Size::ZERO, PLACE);
        let node = line.as_widget_mut().layout(&mut tree, &renderer, &limits);
        let inner = node.children()[0].bounds();
        (node.size().height, inner.center_y())
    };
    assert_eq!(height(false, 14.0), (14.0, 7.0));
    let on_ground = [14.0, 8.0, 28.0].map(|high| height(true, high));
    assert_eq!(on_ground, [(LAST_LINE, LAST_LINE / 2.0 - LAST_UP); 3]);
}
