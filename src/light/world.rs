//! A living picture behind the window: rain, stars, a light that follows the sound. It is seen where the window
//! is bare, in the gaps between the panels, and they cover the rest.
//!
//! What it is, is a [`Scene`] of the application: it moves on in [`Scene::step`] and draws itself in
//! [`Scene::below`]. The application keeps it in a [`Handle`] and tells it what happens; the kit says where it
//! is seen and asks for the frames.
//!
//! In the view [`around`] goes round the whole window and takes the scene, and inside it a view names the
//! *places* where it is seen:
//!
//! - [`behind`]`(content)` — the whole place of `content`, under it: most often the row or column of the panels;
//! - [`under`]`(content)` — what the content of a panel leaves empty at the bottom.
//!
//! All the places show one scene, as openings in one wall. While it moves the window draws frames, and when it has
//! come to rest, none. With motion off it stands. `examples/scene.rs` is a whole window with one.
//!
//! The scene can also be the ground the whole window lies on ([`Scene::is_ground`]): [`ground`] goes round the
//! content instead, and words that lie on it with no panel take a plate of their own, [`low`].

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::{Color, Element, Event, Length, Point, Rectangle, Size, Vector, mouse, window};

use crate::motion;
use crate::scheme as look;

mod bare;
mod lying;

pub use bare::{Bare, Edges};
pub(crate) use lying::smoke as smoke_of;
use lying::{Laid, Lain};
pub use lying::{Lying, PLATES, Plate};

/// What lives behind the window. The application keeps it and tells it what happens.
pub trait Scene {
    /// Moves `dt` seconds on. It is called in every frame of the window, whoever asked for the frame. `true` — it
    /// is not at rest yet, draw another frame; `false` — it asks for none.
    fn step(&mut self, dt: f32) -> bool;

    /// Comes to rest at once, as it looks when nothing moves: motion is off, or no place shows it.
    fn rest(&mut self);

    /// Draws it under the content of a place: the panels that stand there cover it. Called for every place, before
    /// the content; draw no further than [`Place::bounds`], and count from [`Place::window`], so that all the places show
    /// one picture.
    fn below(&self, _renderer: &mut iced::Renderer, _place: &Place) {}

    /// Draws over the content of a place, once it is known where the panels in it stand ([`Bare::plates`]; other
    /// parts, a card or an island, are not told of): a light on
    /// their edges, say. Called after the content, once for a place with all the places inside it. Most scenes do
    /// without.
    fn above(&self, _renderer: &mut iced::Renderer, _bare: &Bare) {}

    /// The whole window lies on it: [`below`](Self::below) is called once, for the window, and
    /// [`above`](Self::above) never. It takes a graphics card: without one the window is as with no scene.
    fn is_ground(&self) -> bool {
        false
    }

    /// It draws the glass of the panels on it, in a theme that asks for glass; otherwise the kit lays its own plates.
    fn draws_glass(&self) -> bool {
        false
    }
}

/// A scene the application and the window have in common.
pub type Handle = Rc<RefCell<dyn Scene>>;

/// A place of the window where the scene is seen.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Place {
    /// Where it is.
    pub bounds: Rectangle,
    /// The window it is in.
    pub window: Rectangle,
    /// It is the empty foot of a panel ([`under`]).
    pub is_foot: bool,
    /// The colour of smoked glass, if the scene is the ground of the window and the panels on it are of glass.
    pub glass: Option<Color>,
    /// What lies on the ground; on no other scene.
    pub lying: Lying,
}

/// Draws a shader in `area`; `false` — there is no graphics card, and nothing is drawn.
#[cfg(feature = "wgpu")]
pub fn shade<P: iced::widget::shader::Program<()>>(
    renderer: &mut iced::Renderer,
    area: Rectangle,
    program: P,
) -> bool {
    use iced::advanced::Renderer as _;
    // The other renderer says so in the log at every frame.
    if !has_card(renderer) {
        return false;
    }
    // The renderer takes a shader only from the widget of one.
    let node = layout::Node::new(area.size()).move_to(area.position());
    let tree = Tree {
        tag: tree::Tag::stateless(),
        state: tree::State::new(P::State::default()),
        children: Vec::new(),
    };
    let shader = iced::widget::shader::Shader::<(), P>::new(program);
    renderer.with_layer(area, |renderer| {
        Widget::<(), iced::Theme, iced::Renderer>::draw(
            &shader,
            &tree,
            renderer,
            &iced::Theme::Dark,
            &Default::default(),
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &area,
        );
    });
    true
}

/// The renderer draws with a graphics card.
fn has_card(renderer: &iced::Renderer) -> bool {
    #[cfg(all(feature = "wgpu", feature = "tiny-skia"))]
    return matches!(renderer, iced::Renderer::Primary(_));
    #[cfg(not(all(feature = "wgpu", feature = "tiny-skia")))]
    {
        let _ = renderer;
        cfg!(feature = "wgpu")
    }
}

/// How far the empty foot of a panel begins below the content.
const AWAY: f32 = 28.0;
/// A lower foot has none.
const LOW: f32 = 60.0;
/// A long frame moves them no further than this.
const STEP: Duration = Duration::from_millis(50);

/// How wide the line of light round a panel over the floor is, logical points.
pub(crate) const RIM: f32 = 1.6;

/// The scene of the window that is drawn now.
#[derive(Clone)]
struct Shown {
    scene: Handle,
    window: Rectangle,
    is_ground: bool,
    glass: Option<Color>,
}

/// An outermost bare place while its content is drawn.
struct Gathered {
    bare: Bare,
    /// A plate is being drawn: those on it are not over the scene.
    on_plate: bool,
}

thread_local! {
    /// What is behind the window that is drawn now: its [`around`] sets it for the time it draws.
    static SHOWN: RefCell<Option<Shown>> = const { RefCell::new(None) };
    /// Some place of that window is open to it.
    static OPEN: Cell<bool> = const { Cell::new(false) };
    /// The window that is laid out now lies on its scene.
    static LAID_ON: Cell<bool> = const { Cell::new(false) };
    /// The outermost place gathers those in it: the scene draws over all of them at once.
    static GATHERED: RefCell<Option<Gathered>> = const { RefCell::new(None) };
    /// What lies on the ground of the window that is drawn now: its [`ground`] gathers it.
    static LAIN: RefCell<Option<Lain>> = const { RefCell::new(None) };
    /// The next plate that is drawn lies on the ground itself, not on another one.
    static ON_GROUND: Cell<bool> = const { Cell::new(false) };
    /// What is drawn is in a panel of glass.
    static ON_GLASS: Cell<bool> = const { Cell::new(false) };
}

/// Draws with what comes on the ground (`true`) or on something that lies on it.
fn on_ground<R>(is: bool, draw: impl FnOnce() -> R) -> R {
    let before = ON_GROUND.replace(is);
    let out = draw();
    ON_GROUND.set(before);
    out
}

/// Notes a plate that lies on the ground; whether there is any under it, and room for the plate. Two low ones so
/// near that their edges would touch are one.
fn lies(plate: Laid) -> bool {
    let note = |lain: &mut Option<Lain>| {
        let Some(lain) = lain.as_mut() else {
            return false;
        };
        let near = |other: &&mut Laid| {
            let (one, two) = (plate.b, other.b);
            let apart = (two.x - one.x - one.width).max(one.x - two.x - two.width);
            let in_line =
                (one.center_y() - two.center_y()).abs() < one.height.min(two.height) / 2.0;
            plate.low && other.low && in_line && apart < LOW_APART
        };
        if let Some(other) = lain.plates.iter_mut().flatten().find(near) {
            other.b = other.b.union(&plate.b);
            other.radius = other.radius.max(plate.radius);
            return true;
        }
        put(&mut lain.plates, plate)
    };
    ON_GROUND.get() && LAIN.with_borrow_mut(note)
}

/// The window that is drawn now lies on its scene: a strip of it has no ground of its own.
pub(crate) fn is_grounded() -> bool {
    LAIN.with_borrow(Option::is_some)
}

/// The colour of smoked glass, if the panels of the window that is drawn now are of glass: for a key that lies
/// where the glass is clear.
pub(crate) fn smoke() -> Option<Color> {
    LAIN.with_borrow(|lain| lain.as_ref()?.glass)
}

/// How wide the clear edge under a low strip of glass is, the lowest thing of a window but its last line.
pub(crate) const CLEAR_FOOT: f32 = 4.8;

/// The colour of smoked glass in a look whose panels are of glass, whatever the window lies on: a view asks while
/// it is built.
pub(crate) fn glass() -> Option<Color> {
    look::with(|look| {
        let panel = || {
            let cast = look.palette.cast;
            cast.map_or(look.colors.panel, |cast| crate::cast::tone(cast.slab.tone))
        };
        (look.colors.glass > 0.0).then(|| smoke_of(panel()))
    })
}

/// What is smoked in the panel of glass at `b`, and how round it is. It is known when the panel has been drawn.
pub(crate) fn smoked(b: Rectangle) -> Option<(Rectangle, f32)> {
    LAIN.with_borrow(|lain| {
        let lain = lain.as_ref()?;
        let plate = lain.plates.iter().flatten().find(|plate| plate.b == b)?;
        Some(lain.smoked(plate))
    })
}

/// Draws a panel at `b`, and says to `draw` whether it is of glass: the scene under it draws it then, and it
/// lays nothing of its own. What is on the panel is not on the ground.
pub(crate) fn panel<R>(b: Rectangle, radius: f32, draw: impl FnOnce(bool) -> R) -> R {
    let low = false;
    let glass = lies(Laid { b, radius, low }) && smoke().is_some();
    let before = ON_GLASS.replace(glass);
    let out = on_ground(false, || draw(glass));
    ON_GLASS.set(before);
    out
}

/// Puts `one` in the first empty place of `list`; whether there is one.
fn put<T>(list: &mut [Option<T>], one: T) -> bool {
    let place = list.iter_mut().find(|place| place.is_none());
    place.map(|place| *place = Some(one)).is_some()
}

/// Draws a plate at `b` that lies over the scene.
pub(crate) fn plate<R>(b: Rectangle, radius: f32, draw: impl FnOnce() -> R) -> R {
    let over = GATHERED.with_borrow_mut(|place| {
        let place = place.as_mut().filter(|place| !place.on_plate)?;
        place.bare.plate(b, radius);
        place.on_plate = true;
        Some(())
    });
    let out = draw();
    if over.is_some() {
        GATHERED.with_borrow_mut(|place| {
            if let Some(place) = place {
                place.on_plate = false;
            }
        });
    }
    out
}

/// The window with `scene` behind it. The widget is always in the view, whatever the scene: another one, or
/// none, then changes nothing inside it.
pub fn around<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    scene: Option<Handle>,
) -> Element<'a, M> {
    Element::new(Around {
        content: content.into(),
        scene,
    })
}

/// The whole window `content` on a scene that is its ground. Any other scene is seen only where the
/// window is bare ([`behind`], [`under`]), and this does nothing. It has to be in [`around`].
pub fn ground<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    Element::new(Opening {
        content: content.into(),
        part: Part::Ground,
    })
}

/// A few words or keys that lie on the [`ground`] by themselves: they have a low plate under them,
/// a little larger than they are; it takes no room. With no ground there is none.
pub fn low<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    Element::new(Opening {
        content: content.into(),
        part: Part::Low {
            aside: LOW_ASIDE,
            last: false,
        },
    })
}

/// [`low`] for what has a ground of its own, as a field has: the plate is only the glass round it.
pub fn low_field<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    Element::new(Opening {
        content: content.into(),
        part: Part::Low {
            aside: LOW_EDGE,
            last: false,
        },
    })
}

/// [`low`] in the last line of a window ([`status`](crate::parts::status)): on a [`ground`] all of them stand in one
/// line, a little over the edge of the window, so that it is seen under them too. With no ground
/// everything stays where the line has it.
pub fn low_last<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    Element::new(Opening {
        content: content.into(),
        part: Part::Low {
            aside: LOW_ASIDE,
            last: true,
        },
    })
}

/// `content` with the scene behind it, in all of its place. It catches no mouse. Nothing without
/// [`around`] the window.
pub fn behind<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    Element::new(Opening {
        content: content.into(),
        part: Part::Place,
    })
}

/// The panel `content` with the scene behind it in its empty foot: from a little below the last thing to
/// the edge. A panel that is full, or scrolls, has none.
pub fn under<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    Element::new(Opening {
        content: content.into(),
        part: Part::Foot,
    })
}

struct Around<'a, M> {
    content: Element<'a, M>,
    scene: Option<Handle>,
}

/// What a window keeps of its scene.
struct Kept {
    /// Some place of the window was open to it when it was last drawn.
    open: Cell<bool>,
    last: Option<Instant>,
}

struct Opening<'a, M> {
    content: Element<'a, M>,
    part: Part,
}

/// What of its content an opening is.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Part {
    /// All of its place.
    Place,
    /// Only the empty foot of it.
    Foot,
    /// The whole window, on its ground.
    Ground,
    /// A few words on a plate of their own, on the ground, that goes so far past them at the sides.
    /// `last`: in the last line of the window.
    Low { aside: f32, last: bool },
}

/// The lowest edge of the things of `layout` in a panel that ends at `end`. What reaches the end is a
/// box stretched over the panel, and the things are in it; a thing itself that reaches it fills the
/// panel.
fn lowest(layout: Layout<'_>, end: f32) -> f32 {
    let b = layout.bounds();
    if b.width < 1.0 || b.height < 1.0 {
        return b.y;
    }
    let bottom = b.y + b.height;
    // Half a point is what rounding takes.
    if bottom < end - 0.5 || bottom > end + 0.5 {
        return bottom;
    }
    layout
        .children()
        .map(|child| lowest(child, end))
        .reduce(f32::max)
        .unwrap_or(bottom)
}

/// The empty foot of a panel.
fn foot(panel: Layout<'_>) -> Option<Rectangle> {
    let b = panel.bounds();
    let end = b.y + b.height;
    let top = lowest(panel, end) + AWAY;
    (end - top >= LOW).then(|| Rectangle::new(Point::new(b.x, top), Size::new(b.width, end - top)))
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Around<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept {
            // Until it is drawn nobody knows: a scene that moves by itself must get its first frame.
            open: Cell::new(true),
            last: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        // What stands otherwise on a ground does so without a graphics card too.
        let is_ground = (self.scene.as_ref()).is_some_and(|scene| scene.borrow().is_ground());
        let before = LAID_ON.replace(is_ground);
        let content = self.content.as_widget_mut();
        let node = content.layout(&mut tree.children[0], renderer, limits);
        LAID_ON.set(before);
        node
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            let kept = tree.state.downcast_mut::<Kept>();
            let now = motion::now();
            let gone = kept.last.replace(now).map_or(Duration::ZERO, |last| {
                now.saturating_duration_since(last).min(STEP)
            });
            if let Some(scene) = &self.scene {
                let mut scene = scene.borrow_mut();
                if !motion::enabled() {
                    scene.rest();
                } else if scene.step(gone.as_secs_f32()) {
                    if kept.open.get() {
                        shell.request_redraw();
                    } else {
                        scene.rest();
                    }
                }
            }
        }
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
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let kept = tree.state.downcast_ref::<Kept>();
        let shown = self.scene.clone().map(|scene| {
            let (is_ground, draws_glass) = {
                let scene = scene.borrow();
                (scene.is_ground(), scene.draws_glass())
            };
            Shown {
                scene,
                window: layout.bounds(),
                is_ground,
                glass: glass().filter(|_| is_ground && draws_glass),
            }
        });
        let before = (SHOWN.replace(shown), OPEN.replace(false));
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        SHOWN.set(before.0);
        kept.open.set(OPEN.replace(before.1));
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, iced::Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

/// The height of a low plate that is not lower than this, and how far it goes past its words at the sides,
/// logical points.
const LOW_PLATE: f32 = 20.8;
const LOW_ASIDE: f32 = 10.0;
const LOW_EDGE: f32 = 4.0;
/// How far from the edge of the window it stays.
const LOW_AWAY: f32 = 4.0;
/// The corners of a high one: a little less round than those of a panel, which is far bigger.
const LOW_ROUND: f32 = crate::standard::R_PANEL - 2.0;
/// Nearer to each other than this two of them are one.
const LOW_APART: f32 = 8.0;
/// How high the last line of a window is, and how far over its middle the things on a ground stand.
const LAST_LINE: f32 = crate::parts::status::HEIGHT;
const LAST_UP: f32 = 2.0;
/// How far into the last line the plate of a panel that rises from it goes: what is smoked in it ends where it
/// does in the plates of the line, and they are one glass.
pub(crate) const RISEN_FOOT: f32 =
    LAST_LINE / 2.0 - LAST_UP + LOW_PLATE / 2.0 - lying::CLEAR_LOW + lying::CLEAR_PANEL;

/// The place of the things in a row, without the steps to what is not there now.
pub(crate) fn filled(row: Layout<'_>) -> Rectangle {
    let b = row.bounds();
    let is_there = |child: &Layout<'_>| child.bounds().width >= 1.0;
    let all = row.children().count();
    let there = row.children().filter(is_there).count();
    if there == 0 || (there == all && all > 1) {
        return b;
    }
    // One thing in a box of its size.
    let boxed = |child: Layout<'_>| (child.bounds().width - b.width).abs() < 0.5;
    if all == 1 && !row.children().all(boxed) {
        return b;
    }
    row.children()
        .filter(is_there)
        .map(filled)
        .reduce(|one, other| one.union(&other))
        .unwrap_or(b)
}

/// The low plate under words at `b` in a window of the bounds `all`, `aside` past them at the sides.
fn low_plate(b: Rectangle, all: Rectangle, aside: f32) -> Option<Laid> {
    if b.width < 1.0 || b.height < 1.0 {
        return None;
    }
    // A dot at the edge of the window stays in the middle of its plate.
    let aside = if b.width < LOW_PLATE {
        aside.min(b.x - all.x - LOW_AWAY).max(0.0)
    } else {
        aside
    };
    let left = (b.x - aside).max(all.x + LOW_AWAY);
    let right = (b.x + b.width + aside).min(all.x + all.width - LOW_AWAY);
    // One with keys is as high as a strip of a panel.
    let height = if b.height > LOW_PLATE {
        b.height.max(28.0) + 2.4
    } else {
        LOW_PLATE
    };
    let b = Rectangle {
        x: left,
        y: b.center_y() - height / 2.0,
        width: (right - left).max(0.0),
        height,
    };
    Some(Laid {
        b,
        radius: LOW_ROUND.min(height / 2.0),
        low: true,
    })
}

impl<M> Opening<'_, M> {
    fn is_last(&self) -> bool {
        matches!(self.part, Part::Low { last: true, .. })
    }

    /// Where the content is: in the last line it has a box of its own in the place.
    fn inner<'l>(&self, layout: Layout<'l>) -> Layout<'l> {
        let inner = layout.children().next().filter(|_| self.is_last());
        inner.unwrap_or(layout)
    }

    /// Its part in a window that lies on its scene: the whole of it lays the scene, the others say what lies on it.
    fn on_ground(
        &self,
        renderer: &mut iced::Renderer,
        place: Rectangle,
        shown: &Shown,
        content: impl Fn(&mut iced::Renderer),
    ) {
        match self.part {
            Part::Ground if has_card(renderer) => {
                OPEN.set(true);
                // What lies on it is known only when it is drawn, and it is drawn over it.
                let lying = Lying::wait();
                shown.scene.borrow().below(
                    renderer,
                    &Place {
                        bounds: place,
                        window: shown.window,
                        is_foot: false,
                        glass: shown.glass,
                        lying: lying.clone(),
                    },
                );
                let before = LAIN.replace(Some(Lain::on(place, shown.glass)));
                iced::advanced::Renderer::with_layer(renderer, place, |renderer| {
                    on_ground(false, || content(renderer));
                });
                if let Some(lain) = LAIN.replace(before) {
                    lying.is(lain);
                }
            }
            Part::Ground => content(renderer),
            Part::Place => on_ground(is_grounded(), || content(renderer)),
            Part::Foot => {
                LAIN.with_borrow_mut(|lain| {
                    // A panel over the others is not of clear glass, and what is under it stays as it is.
                    if let Some(lain) = lain
                        && ON_GLASS.get()
                    {
                        lain.foot = Some(place);
                    }
                });
                content(renderer);
            }
            Part::Low { aside, last } => {
                let all = LAIN.with_borrow(|lain| lain.as_ref().map(|lain| lain.all));
                let Some(plate) = all.and_then(|all| low_plate(place, all, aside)) else {
                    return content(renderer);
                };
                on_ground(true, || lies(plate));
                // The last line is lower than its keys: what one lays under itself ends where the smoked glass does.
                let dark = LAIN.with_borrow(|lain| lain.as_ref().map(|lain| lain.smoked(&plate).0));
                match dark.filter(|_| last) {
                    Some(dark) => iced::advanced::Renderer::with_layer(renderer, dark, content),
                    None => content(renderer),
                }
            }
        }
    }
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Opening<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self.content.as_widget_mut();
        let node = content.layout(&mut tree.children[0], renderer, limits);
        if !self.is_last() {
            return node;
        }
        let size = node.size();
        if !LAID_ON.get() {
            return layout::Node::with_children(size, vec![node]);
        }
        let middle = LAST_LINE / 2.0 - LAST_UP;
        let node = node.move_to(Point::new(0.0, middle - size.height / 2.0));
        layout::Node::with_children(Size::new(size.width, LAST_LINE), vec![node])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let layout = self.inner(layout);
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        let layout = self.inner(layout);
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
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let layout = self.inner(layout);
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let layout = self.inner(layout);
        let is_foot = self.part == Part::Foot;
        let place = if is_foot {
            foot(layout)
        } else if matches!(self.part, Part::Low { .. }) {
            Some(filled(layout))
        } else {
            Some(layout.bounds())
        };
        let place = place.and_then(|place| place.intersection(viewport));
        let content = |renderer: &mut iced::Renderer| {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
            );
        };
        let (Some(shown), Some(place)) = (SHOWN.with_borrow(Clone::clone), place) else {
            return content(renderer);
        };
        if shown.is_ground {
            return self.on_ground(renderer, place, &shown, content);
        }
        if matches!(self.part, Part::Ground | Part::Low { .. }) {
            return content(renderer);
        }
        OPEN.set(true);
        shown.scene.borrow().below(
            renderer,
            &Place {
                bounds: place,
                window: shown.window,
                is_foot,
                glass: None,
                lying: Lying::NOTHING,
            },
        );
        let is_outermost = GATHERED.with_borrow_mut(|gathered| {
            if let Some(gathered) = gathered {
                gathered.bare.hole(place, is_foot);
                return false;
            }
            *gathered = Some(Gathered {
                bare: Bare::of(place, shown.window),
                on_plate: false,
            });
            true
        });
        content(renderer);
        if is_outermost && let Some(gathered) = GATHERED.take() {
            // The panels have layers of their own, and what is drawn in the layer under them would stay there.
            iced::advanced::Renderer::with_layer(renderer, place, |renderer| {
                shown.scene.borrow().above(renderer, &gathered.bare);
            });
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, iced::Theme, iced::Renderer>> {
        let layout = self.inner(layout);
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

#[cfg(test)]
mod tests;
