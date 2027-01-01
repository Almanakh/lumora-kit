//! A window in small: a corner of a panel at real size, in a look that is not the window's own —
//! for a list of looks to choose from.
//!
//! What tells one look from another is all there is on it: the desk, the edge of a plate, a band
//! of its bare material, one sound and its clip. It is cut from the sheet the material gives a
//! window, not a window made small: at this size a small window is one coloured spot.
//!
//! The look is computed and painted in a thread of its own, one picture at a time; until then the
//! place is the flat tone of the material. Pictures are kept, so a list opened again shows them at
//! once. While the palette of a sample changes, the picture before stays until the new one is
//! ready. Without a window ([`super::inline`]) a picture is painted on the spot.
//!
//! Samples that lie side by side come together ([`Samples`]): one after another they read as a page
//! that is still loading. Painted ahead of the list ([`Samples::prepare`]) they are there in its
//! first frame.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc::{Receiver, TryRecvError, sync_channel};
use std::time::Instant;

use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::image::{FilterMethod, Handle, Image, Renderer as _};
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::widget::canvas::Frame;
use iced::{Border, Color, Element, Event, Length, Point, Rectangle, Size, Vector, mouse, window};
use lumora_fx::gauss::phi;
use lumora_fx::sheet::{Area, Recipe};

use super::{DESK, POLL, is_inline, mix, tone};
use crate::icon::{self, Icon};
use crate::ink;
use crate::light::world;
use crate::motion;
use crate::parts::surface::screen_radius;
use crate::scheme::{self as look, Look, Options, Palette, Place};
use crate::standard::{Radius, scale};
use crate::style::{Case, Part, State as Pseudo};

/// The size of a sample.
pub const SIZE: Size = Size::new(86.0, 64.0);

/// The window a sample is cut from, points. Not the real one: a sample does not change when the
/// window does.
const WINDOW: Size = Size::new(1536.0, 864.0);
/// How much smaller than the window the picture behind it is on a sample: a piece of it as large as life is one
/// colour, and nobody knows mountains by it.
const SMALL: f32 = 0.14;

/// Where the corner of the plate lies on the sample.
const PLATE: Rectangle = at(8.0, 8.0, 200.0, 140.0);
/// The list on the plate and the display beside it: both go on past the sample.
const LIST: Rectangle = at(16.0, 36.0, 30.0, 104.0);
const WELL: Rectangle = at(50.0, 36.0, 150.0, 104.0);
/// The tile of the sound and its clip.
const TILE: Rectangle = at(21.0, 40.0, 20.0, 20.0);
/// Without an icon ([`plain`]): the strip of the sound's colour at the edge of the list, as high as its
/// clip, and the bar of its volume.
const STRIP: Rectangle = at(16.0, 40.0, 3.0, 20.0);
const VOLUME: Rectangle = at(23.0, 52.0, 18.0, 3.0);
const CLIP: Rectangle = at(55.0, 40.0, 96.0, 20.0);
/// The smoked glass of a plate on a ground of its own ([`Small::ground`]), for a look that has both: over it
/// the plate is clear, so that the ground is seen, as it is at the foot of a panel.
const SMOKED: Rectangle = at(12.0, 32.0, 190.0, 110.0);
/// The notes of the clip.
const NOTES: [Rectangle; 7] = [
    at(58.0, 50.0, 6.0, 2.0),
    at(65.0, 50.0, 4.0, 2.0),
    at(70.0, 46.0, 4.0, 2.0),
    at(75.0, 50.0, 6.0, 2.0),
    at(82.0, 48.0, 4.0, 2.0),
    at(87.0, 44.0, 4.0, 2.0),
    at(92.0, 48.0, 9.0, 2.0),
];

/// Pictures kept: a list of looks and a few more.
const KEPT: usize = 48;

const fn at(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    Rectangle {
        x,
        y,
        width,
        height,
    }
}

/// A sample of the look of `palette`; `sound` is the icon of the sound on it. The person's other
/// choices — scale, textures — are those of the window it lies in.
pub fn sample(palette: Palette, sound: impl Into<Icon>) -> Sample {
    Sample {
        sound: Some(sound.into()),
        ..plain(palette)
    }
}

/// [`sample`] for an application whose sounds have no icon: the colour of the sound is a strip at the edge
/// of the list, beside the bar of its volume.
pub fn plain(palette: Palette) -> Sample {
    Sample {
        palette,
        sound: None,
        series: 0,
        clip: None,
        from: None,
        scene: None,
    }
}

/// What lives behind the window of a look, on a sample of it: the picture is the kit's, what it shows of the
/// scene is the application's.
///
/// ```
/// use iced::widget::canvas::{Frame, Path};
/// use iced::{Color, Point};
/// use lumora_kit::cast::Small;
///
/// fn moon(frame: &mut Frame, out: f32) {
///     let moon = Path::circle(Point::new(70.0, 20.0), 6.0);
///     frame.fill(&moon, Color::from_rgba(1.0, 1.0, 0.9, 0.8 * out));
/// }
///
/// const NIGHT: Small = Small::new("night").over(moon);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Small {
    /// Tells one from another: a ready picture is kept by it.
    name: &'static str,
    ground: Option<Dot>,
    over: Option<Over>,
}

/// The colour of a dot of the ground: `x` and `y` are its pixels, the number is how many of them go to a point.
type Dot = fn(usize, usize, f32) -> Color;
/// Draws over the picture; the number is how far the picture has come out, 0 to 1.
type Over = fn(&mut Frame, f32);

impl Small {
    /// Nothing yet. Two scenes that look different have different names: a painted picture is kept by it.
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            ground: None,
            over: None,
        }
    }

    /// What the plate lies on instead of the desk: the colour of the pixel `x`, `y` of the sample at so many pixels
    /// to a point. In a look with glass it is seen through the plate. It is asked in another thread, once for
    /// a picture.
    pub const fn ground(mut self, dot: fn(usize, usize, f32) -> Color) -> Self {
        self.ground = Some(dot);
        self
    }

    /// What is drawn over the picture in every frame, in points of the sample ([`SIZE`]). The number is how far the
    /// picture has come out, 0 to 1.
    pub const fn over(mut self, draw: fn(&mut Frame, f32)) -> Self {
        self.over = Some(draw);
        self
    }
}

/// By the name alone: two addresses of one function need not be equal.
impl PartialEq for Small {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

/// The sample made by [`sample`] or [`plain`].
#[derive(Debug, Clone, Copy)]
pub struct Sample {
    palette: Palette,
    sound: Option<Icon>,
    series: usize,
    clip: Option<[Color; 2]>,
    from: Option<Point>,
    scene: Option<Small>,
}

impl Sample {
    /// Where on the sheet the plate is cut, in shares of the window: for a material whose
    /// character is not there, as the vein of a marble. By default it is where the first plate
    /// of a window lies, near the upper left corner.
    pub fn from(mut self, x: f32, y: f32) -> Self {
        self.from = Some(Point::new(x, y));
        self
    }

    /// Which of the palette's series colours the sound has.
    pub fn series(mut self, series: usize) -> Self {
        self.series = series;
        self
    }

    /// The colours of the clip — its fill, over the display, and its notes — for a program that
    /// draws its clips in its own way. By default it is a veil of the sound's colour
    /// (`series_fill`) with notes of that colour.
    pub fn clip(mut self, fill: Color, notes: Color) -> Self {
        self.clip = Some([fill, notes]);
        self
    }

    /// What lives behind the window in this look.
    pub fn scene(mut self, scene: Small) -> Self {
        self.scene = Some(scene);
        self
    }
}

impl<'a, M: 'a> From<Sample> for Element<'a, M> {
    fn from(sample: Sample) -> Self {
        Element::new(Face { sample, set: None })
    }
}

/// Samples that come together: until the last of them is painted each place is the flat tone of its
/// look, then all the pictures come out at once. A sample that has a picture already changes it
/// alone.
#[derive(Debug, Clone)]
pub struct Samples(Rc<Set>);

#[derive(Debug)]
struct Set {
    samples: Vec<Sample>,
    /// Whether all of them were there, by the frame it was asked in.
    seen: Cell<Option<(Instant, bool)>>,
}

impl Samples {
    /// The set of `samples`; more of them than are kept (48) never come together.
    pub fn new(samples: impl IntoIterator<Item = Sample>) -> Self {
        Self(Rc::new(Set {
            samples: samples.into_iter().take(KEPT).collect(),
            seen: Cell::new(None),
        }))
    }

    /// `sample` as one of the set.
    pub fn show<'a, M: 'a>(&self, sample: Sample) -> Element<'a, M> {
        Element::new(Face {
            sample,
            set: Some(self.clone()),
        })
    }

    /// One step ahead of the list that will show the set: takes the picture that is ready and orders
    /// the next one, in a thread of its own. `true` — all of them are there. An application calls it
    /// now and then while it has nothing else to do; how often it calls is how gently it goes.
    pub fn prepare(&self) -> bool {
        is_inline() || self.turn(false)
    }

    /// Takes what is ready and orders what is missing; whether nothing is missing any more. What
    /// could not be painted is not waited for.
    fn turn(&self, inline: bool) -> bool {
        SHELF.with(|shelf| {
            let mut shelf = shelf.borrow_mut();
            // Every one is asked for, so that the shelf keeps the whole set.
            self.0.samples.iter().fold(true, |all, sample| {
                let order = sample.order();
                let there = shelf.ask(&order, inline).is_some() || !shelf.waits(&order);
                all && there
            })
        })
    }

    /// Whether all of them are there in the frame of `now`.
    fn ready(&self, now: Instant) -> bool {
        if let Some((at, ready)) = self.0.seen.get()
            && at == now
        {
            return ready;
        }
        let ready = self.turn(is_inline());
        self.0.seen.set(Some((now, ready)));
        ready
    }
}

/// What is painted.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Order {
    palette: Palette,
    choice: Options,
    /// The sound has a tile with an icon.
    tile: bool,
    series: usize,
    clip: Option<[Color; 2]>,
    /// The corner of the plate on the window, points.
    from: Point,
    scene: Option<Small>,
}

/// A painted sample.
#[derive(Debug)]
struct Picture {
    order: Order,
    handle: Handle,
    /// The ink of the icon on the tile of the sound.
    ink: Color,
}

/// Pictures of this thread and the one being painted.
#[derive(Debug, Default)]
struct Shelf {
    /// The one asked for last is at the end.
    done: Vec<Rc<Picture>>,
    job: Option<(Order, Receiver<Picture>)>,
    /// Orders whose thread died: they are not tried again.
    failed: Vec<Order>,
}

thread_local! {
    static SHELF: RefCell<Shelf> = RefCell::new(Shelf::default());
}

impl Shelf {
    fn put(&mut self, picture: Picture) -> Rc<Picture> {
        if self.done.len() >= KEPT {
            self.done.remove(0);
        }
        let picture = Rc::new(picture);
        self.done.push(Rc::clone(&picture));
        picture
    }

    fn take(&mut self) {
        let Some((order, answer)) = &self.job else {
            return;
        };
        match answer.try_recv() {
            Ok(picture) => {
                self.job = None;
                self.put(picture);
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                self.failed.push(*order);
                self.job = None;
            }
        }
    }

    /// The picture of `order`, or `None` while it is not ready; then it is ordered as soon as no
    /// other is being painted.
    fn ask(&mut self, order: &Order, inline: bool) -> Option<Rc<Picture>> {
        self.take();
        if let Some(found) = self.done.iter().position(|picture| picture.order == *order) {
            let picture = self.done.remove(found);
            self.done.push(Rc::clone(&picture));
            return Some(picture);
        }
        if inline {
            return Some(self.put(paint(*order)));
        }
        if self.job.is_none() && !self.failed.contains(order) {
            let (send, answer) = sync_channel(1);
            let order = *order;
            let started = std::thread::Builder::new()
                .name("sample".to_owned())
                .spawn(move || {
                    // Nobody waits any more: the picture is dropped.
                    let _ = send.send(paint(order));
                });
            match started {
                Ok(_) => self.job = Some((order, answer)),
                Err(_) => self.failed.push(order),
            }
        }
        None
    }

    fn waits(&self, order: &Order) -> bool {
        !self.failed.contains(order)
    }
}

impl Sample {
    fn order(&self) -> Order {
        // The corner of the first plate of a window: under its bar, beside its list of files.
        const FROM: Point = Point::new(264.0, 44.0);
        let from = self.from.map_or(FROM, |share| {
            let inside =
                |share: f32, whole: f32, part: f32| (share * whole).clamp(0.0, whole - part);
            Point::new(
                inside(share.x, WINDOW.width, PLATE.width),
                inside(share.y, WINDOW.height, PLATE.height),
            )
        });
        // Only what the picture shows of the person's choice: the rest of it — the strength of the
        // light, the depth — would only have the same pictures painted again.
        let choice = look::with(|look| Options {
            scale: look.choice.scale,
            sheets: look.choice.sheets,
            ..Options::default()
        });
        Order {
            palette: self.palette,
            choice,
            tile: self.sound.is_some(),
            series: self.series,
            clip: self.clip,
            from,
            scene: self.scene,
        }
    }

    /// The tone of the place until the picture is ready.
    fn flat(&self) -> Color {
        self.palette
            .cast
            .map_or(self.palette.tokens.panel, |cast| tone(cast.slab.tone))
    }
}

/// A picture under the brush: pixels in fractions, `k` of them to a point.
struct Brush {
    width: usize,
    height: usize,
    k: f32,
    pixels: Vec<[f32; 3]>,
}

fn rgb(color: Color) -> [f32; 3] {
    [color.r, color.g, color.b]
}

impl Brush {
    fn new(size: Size, k: f32, ground: Color) -> Self {
        let side = |points: f32| (points * k).round().max(1.0) as usize;
        let (width, height) = (side(size.width), side(size.height));
        Self {
            width,
            height,
            k,
            pixels: vec![rgb(ground); width * height],
        }
    }

    /// `points` with its edges on whole pixels.
    fn whole(&self, points: Rectangle) -> Rectangle {
        let [left, top, right, foot] = [
            points.x,
            points.y,
            points.x + points.width,
            points.y + points.height,
        ]
        .map(|v| (v * self.k).round());
        at(left, top, right - left, foot - top)
    }

    /// Lays `ink` — a colour at a point of the box, in pixels from its corner — over the box
    /// `points` with corners of `radius` points.
    fn lay(&mut self, points: Rectangle, radius: f32, ink: impl Fn(f32, f32) -> Color) {
        let b = self.whole(points);
        let radius = radius * self.k;
        for y in (b.y as usize)..((b.y + b.height) as usize).min(self.height) {
            for x in (b.x as usize)..((b.x + b.width) as usize).min(self.width) {
                let (px, py) = (x as f32 + 0.5 - b.x, y as f32 + 0.5 - b.y);
                let color = ink(px, py);
                let a = color.a * covered(px, py, b.size(), radius);
                self.over(x, y, color, a);
            }
        }
    }

    fn fill(&mut self, points: Rectangle, radius: f32, color: Color) {
        self.lay(points, radius, |_, _| color);
    }

    /// The shadow of the box `points` with corners of `radius` points over everything: what lies on
    /// it is laid after.
    fn shadow(&mut self, points: Rectangle, radius: f32, [offset, blur]: [f32; 2], color: Color) {
        let b = self.whole(points);
        let sigma = (blur * self.k / 2.0).max(0.5);
        for y in 0..self.height {
            let py = y as f32 + 0.5 - b.y - offset * self.k;
            for x in 0..self.width {
                let deep = depth(x as f32 + 0.5 - b.x, py, b.size(), radius * self.k);
                self.over(x, y, color, color.a * phi(deep / sigma));
            }
        }
    }

    /// `ground` on everything; the plate on it is of `glass` of that colour with corners of `radius` points, or stays as it is.
    fn ground(&mut self, ground: Dot, radius: f32, glass: Option<Color>) {
        let plate = self.whole(PLATE);
        let k = self.k;
        for y in 0..self.height {
            for x in 0..self.width {
                let (px, py) = (x as f32 + 0.5 - plate.x, y as f32 + 0.5 - plate.y);
                let deep = depth(px, py, plate.size(), radius * k);
                let on = (deep + 0.5).clamp(0.0, 1.0);
                let mut dot = ground(x, y, k);
                if glass.is_some() {
                    // The edge to the sun shines, and the glass throws a light shadow.
                    let shine = 0.34 * (1.0 - (deep / k - 0.7).abs()).max(0.0) * on;
                    let clear = 1.0 - 0.14 * on;
                    for part in [&mut dot.r, &mut dot.g, &mut dot.b] {
                        *part = *part * clear + shine * (1.0 - *part);
                    }
                }
                let a = if glass.is_some() { 1.0 } else { 1.0 - on };
                self.over(x, y, dot, a);
            }
        }
        if let Some(smoke) = glass {
            let round = radius - 4.0;
            self.shadow(SMOKED, round, [1.0, 4.0], Color::BLACK.scale_alpha(0.5));
            self.fill(SMOKED, round, smoke);
        }
    }

    fn over(&mut self, x: usize, y: usize, color: Color, a: f32) {
        for (was, ink) in self.pixels[y * self.width + x].iter_mut().zip(rgb(color)) {
            *was += (ink - *was) * a;
        }
    }

    /// The picture with corners of `radius` points cut off.
    fn handle(self, radius: f32) -> Handle {
        let size = Size::new(self.width as f32, self.height as f32);
        let bytes: Vec<u8> = self
            .pixels
            .iter()
            .enumerate()
            .flat_map(|(i, &[r, g, b])| {
                let (x, y) = ((i % self.width) as f32 + 0.5, (i / self.width) as f32 + 0.5);
                let a = covered(x, y, size, radius * self.k);
                [r, g, b, a].map(|v| (v * 255.0 + 0.5) as u8)
            })
            .collect();
        Handle::from_rgba(self.width as u32, self.height as u32, bytes)
    }
}

/// How deep under the edge of a box with round corners the point `x`, `y` lies; outside it is
/// below zero.
fn depth(x: f32, y: f32, size: Size, radius: f32) -> f32 {
    let r = radius.min(size.width / 2.0).min(size.height / 2.0);
    let qx = (x - size.width / 2.0).abs() - size.width / 2.0 + r;
    let qy = (y - size.height / 2.0).abs() - size.height / 2.0 + r;
    r - qx.max(0.0).hypot(qy.max(0.0)) - qx.max(qy).min(0.0)
}

/// How much of the pixel in the middle of which `x`, `y` lies is inside such a box.
fn covered(x: f32, y: f32, size: Size, radius: f32) -> f32 {
    (depth(x, y, size, radius) + 0.5).clamp(0.0, 1.0)
}

/// A square of `side` in the middle of `tile`, both on whole pixels. When a pixel is left over it is
/// on the right and at the bottom: the ink of an icon, whose strokes are rounded up to whole pixels,
/// then stands in the middle.
fn middle(tile: Rectangle, side: f32) -> Rectangle {
    let scale = crate::standard::scale();
    // Whole pixels come with an error of a float.
    let half = |length: f32| ((length - side) / 2.0 * scale + 0.01).floor() / scale;
    Rectangle::new(
        Point::new(tile.x + half(tile.width), tile.y + half(tile.height)),
        Size::new(side, side),
    )
}

fn paint(order: Order) -> Picture {
    let look = Look::build(order.palette, order.choice);
    let k = look.choice.scale;
    let dress = |place: Place| match look.palette.places {
        Some(places) => places.of(place).tokens,
        None => look.colors,
    };
    let cast = look.sheet();
    let pixels = |points: f32| (points * k).round().max(0.0) as u32;
    let desk = match (cast, look.palette.cast) {
        (Some(cast), _) => {
            // The light of the desk is smooth: on a piece this small it is one tone.
            let share = |v: f32, whole: f32, n: u32| ((v / whole * n as f32) as u32).min(n - 1);
            let area = Area::window(DESK[0], DESK[1], 1.0).part(
                share(order.from.x, WINDOW.width, DESK[0]),
                share(order.from.y, WINDOW.height, DESK[1]),
                1,
                1,
            );
            let dot = cast.desk.bake(area, 1);
            tone([dot[0], dot[1], dot[2]].map(f32::from))
        }
        (None, Some(cast)) => tone(cast.desk.tone),
        (None, None) => look.materials.base,
    };
    let mut brush = Brush::new(SIZE, k, desk);
    let view = cast.filter(|cast| cast.desk.view.is_some());
    let small = if view.is_some() { SMALL } else { 1.0 };
    let window = WINDOW * small;
    let from = Point::new(
        (order.from.x * small).min(window.width - SIZE.width),
        (order.from.y * small).min(window.height - SIZE.height),
    );
    // The part of a picture `recipe` paints for the window that is seen on the sample, one pixel of it at a
    // place of the sample: only what shows is painted.
    let cut = |recipe: &Recipe, [x, y]: [f32; 2]| {
        let whole = Area::window(pixels(window.width), pixels(window.height), k * small);
        let seen = whole.part(
            pixels(x),
            pixels(y),
            pixels(SIZE.width),
            pixels(SIZE.height),
        );
        let [w, h] = seen.size().map(|v| v as usize);
        let sheet = recipe.bake(seen, 1);
        move |x: f32, y: f32| {
            let at = ((y as usize).min(h - 1) * w + (x as usize).min(w - 1)) * 4;
            tone([sheet[at], sheet[at + 1], sheet[at + 2]].map(f32::from))
        }
    };
    if let Some(cast) = view {
        // A view is a picture, not one tone; it goes on under the plate.
        let corner = [from.x - PLATE.x, from.y - PLATE.y].map(|v| v.max(0.0));
        brush.lay(Rectangle::with_size(SIZE), 0.0, cut(cast.desk, corner));
    }
    let radius = Radius::Panel.live();
    for shadow in Case::from(Part::Panel).drawn(&look, Pseudo::Rest).falls() {
        brush.shadow(PLATE, radius, [shadow.y, shadow.blur], shadow.color);
    }
    if let Some(cast) = cast {
        brush.lay(PLATE, radius, cut(cast.slab, [from.x, from.y]));
        let plate = brush.whole(PLATE).size();
        brush.lay(
            PLATE,
            0.0,
            cast.plate.shine([plate.width, plate.height], radius * k, k),
        );
    } else {
        let ground = look
            .palette
            .cast
            .map_or(look.colors.panel, |cast| tone(cast.slab.tone));
        brush.fill(PLATE, radius, ground);
    }
    // The line of light round a plate, as in the window.
    let rim = look.colors.rim;
    if rim.a > 0.0 {
        let plate = brush.whole(PLATE).size();
        brush.lay(PLATE, radius, |x, y| {
            let inside = depth(x, y, plate, radius * k) - world::RIM * k;
            rim.scale_alpha((0.5 - inside).clamp(0.0, 1.0))
        });
    }
    if let Some(dot) = order.scene.and_then(|scene| scene.ground) {
        let slab = look.palette.cast.map(|cast| tone(cast.slab.tone));
        let smoke = world::smoke_of(slab.unwrap_or(look.colors.panel));
        brush.ground(dot, radius, (look.colors.glass > 0.0).then_some(smoke));
    }
    let well = dress(Place::Well);
    let display = if look.sheer().is_some() {
        super::film(look.colors.panel, well.workspace)
    } else {
        well.workspace
    };
    // On a material whose lists are set off its plates the names of the sounds lie on a display of
    // their own, as in the window; elsewhere they lie on the plate.
    let set_off = look.palette.cast.is_some_and(|cast| cast.veil.a > 0.0);
    let names = if set_off { well } else { dress(Place::List) };
    if set_off {
        brush.fill(LIST, screen_radius(), display);
    }
    let sound = |series: &[Color]| series[order.series % series.len()];
    let (tile, voice) = (sound(&names.series), sound(&well.series));
    let [clip, notes] = order.clip.unwrap_or_else(|| {
        let fill = mix(well.workspace, voice, well.series_fill);
        [fill, ink::fit(voice, &[fill], ink::TEXT_MIN)]
    });
    brush.fill(WELL, screen_radius(), display);
    if order.tile {
        brush.fill(TILE, Radius::Control.live(), tile);
    } else {
        brush.fill(STRIP, 0.0, tile);
        brush.fill(VOLUME, VOLUME.height / 2.0, tile);
    }
    brush.fill(CLIP, Radius::Mark.live(), clip);
    for note in NOTES {
        brush.fill(note, 0.75, notes);
    }
    Picture {
        order,
        handle: brush.handle(Radius::Control.live()),
        ink: ink::fit(well.workspace, &[tile], ink::TEXT_MIN),
    }
}

/// How long the pictures come out of the flat tone.
const COME: std::time::Duration = scale::DURATION_150;

/// What a sample remembers.
#[derive(Default)]
struct Shown {
    /// The picture it showed last.
    picture: Option<Rc<Picture>>,
    /// It was a flat tone on the screen.
    waited: bool,
    /// When the picture began to come out of that tone.
    came: Option<Instant>,
}

impl Shown {
    /// How far the picture has come, 0–1.
    fn out(&self) -> f32 {
        self.came
            .map_or(1.0, |came| motion::progress(came, COME, scale::EASE_OUT))
    }
}

/// A sample on the screen, alone or as one of a set.
struct Face {
    sample: Sample,
    set: Option<Samples>,
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Face {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Shown>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Shown::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(SIZE.width), Length::Fixed(SIZE.height))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, SIZE.width, SIZE.height)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let order = self.sample.order();
            let shown = tree.state.downcast_mut::<Shown>();
            let is_shown = |shown: &Shown| {
                let picture = shown.picture.as_ref();
                picture.is_some_and(|picture| picture.order == order)
            };
            if !is_shown(shown) {
                let whole = self.set.as_ref().is_none_or(|set| set.ready(*now));
                let (ready, waits) = SHELF.with(|shelf| {
                    let mut shelf = shelf.borrow_mut();
                    let ready = whole.then(|| shelf.ask(&order, is_inline())).flatten();
                    (ready, !whole || shelf.waits(&order))
                });
                if ready.is_some() {
                    if shown.picture.is_none() && shown.waited {
                        shown.came = Some(motion::now());
                    }
                    shown.picture = ready;
                } else {
                    shown.waited = true;
                    if waits {
                        shell.request_redraw_at(*now + POLL);
                    }
                }
            }
            if shown.came.is_some() {
                if shown.out() < 1.0 {
                    shell.request_redraw();
                } else {
                    shown.came = None;
                }
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let b = crate::standard::snap_rect(layout.bounds());
        let Some(seen) = b.intersection(viewport) else {
            return;
        };
        let shown = tree.state.downcast_ref::<Shown>();
        let out = shown.out();
        if shown.picture.is_none() || out < 1.0 {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: b,
                    border: Border {
                        radius: Radius::Control.live().into(),
                        ..Border::default()
                    },
                    ..renderer::Quad::default()
                },
                self.sample.flat(),
            );
        }
        let Some(picture) = &shown.picture else {
            return;
        };
        renderer.draw_image(
            Image::new(picture.handle.clone())
                .opacity(out)
                .filter_method(FilterMethod::Nearest)
                .snap(true),
            b,
            b,
        );
        // Over the picture: within one layer a renderer draws shapes first.
        renderer.with_layer(seen, |renderer| {
            let mut frame = Frame::new(renderer, SIZE);
            if let Some(icon) = self.sample.sound {
                let side = crate::standard::scale::SPACE_4;
                let place = middle(crate::standard::snap_rect(TILE), side);
                icon::draw(&mut frame, icon, place, motion::fade(picture.ink, out));
            }
            if let Some(over) = picture.order.scene.and_then(|scene| scene.over) {
                over(&mut frame, out);
            }
            renderer.with_translation(Vector::new(b.x, b.y), |renderer| {
                renderer.draw_geometry(frame.into_geometry());
            });
        });
    }
}

#[cfg(test)]
mod tests;
