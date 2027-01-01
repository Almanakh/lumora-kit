//! The sheet of a window: a material painted once, as one picture the size of the window, and cut
//! into panels ([`lumora_fx::sheet`], [`lumora_fx::slab`]).
//!
//! A [`Cast`] in the palette ([`Palette::cast`](crate::scheme::Palette::cast)) is all an
//! application gives. The window body ([`crate::body`]) orders the picture, lays the small picture
//! of the window's own light under everything and keeps both; every panel then shows the piece it
//! lies over. A palette without a cast has no picture at all.
//!
//! **When it is painted.** In a thread of its own, on two cores, one order at a time: a newer order
//! stops the older one. Until the first picture is ready a panel is the flat tone of the material.
//! While a window is being resized its picture is stretched with it, and a new one is ordered when
//! the size has rested for [`REST`].
//!
//! **Changing the look.** Colours must not change before the picture does: dark letters on the old
//! dark plate are one bad frame. So the application keeps the old look, names the coming one with
//! [`crate::body::preparing`], and changes the look when the message comes: colours and picture
//! change in the same frame.
//!
//! **Without a window** ([`inline`]) the same code paints on the spot.
//!
//! **Where a panel may lie.** The picture lies on the window, so a panel with a sheet does not go
//! inside a scrolled area: the picture would scroll with it. A panel that a movement carries takes
//! its piece along, and it fits its place again when the movement ends.

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use iced::advanced::image::{Allocation, Handle, Renderer as _};
use iced::{Border, Color, Element, Rectangle};
use lumora_fx::ground::Span;
use lumora_fx::sheet::{Area, Recipe, Rgb};
use lumora_fx::slab::Slab;

use crate::scheme as look;
use crate::theme::mix;

mod sample;
pub use sample::{SIZE as SAMPLE, Sample, Samples, Small, plain, sample};

/// A material as one sheet: what is painted, and how a panel cut from it looks.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Cast {
    /// The material of the panels: tone, texture, the light of the window.
    pub slab: &'static Recipe,
    /// The window under the panels: a tone and soft light. It is painted small and stretched, so a
    /// texture does not show; with a [`view`](Recipe::view) it is painted as large as the window.
    pub desk: &'static Recipe,
    /// The light and the edge of a single panel.
    pub plate: Slab,
    /// The veil between the material and a list on it ([`veiled`]).
    pub veil: Color,
}

impl Cast {
    /// The panels, the window under them, the light of a panel and the veil under its lists.
    pub const fn new(
        slab: &'static Recipe,
        desk: &'static Recipe,
        plate: Slab,
        veil: Color,
    ) -> Self {
        Self {
            slab,
            desk,
            plate,
            veil,
        }
    }
}

impl Cast {
    /// The darkest and the lightest spot of a panel, its own light in full: what a text colour has
    /// to stand on. Counted once for a cast.
    pub fn ends(&self) -> Span {
        /// Casts remembered; a program has a couple of dozen.
        const KEPT: usize = 32;
        static KNOWN: Mutex<Vec<(Cast, Span)>> = Mutex::new(Vec::new());
        let known = |list: &Vec<(Self, Span)>| {
            list.iter()
                .find_map(|(cast, span)| (cast == self).then_some(*span))
        };
        if let Some(span) = known(&KNOWN.lock().unwrap_or_else(PoisonError::into_inner)) {
            return span;
        }
        let span = self.slab.ends(THREADS);
        let [lit, shade] = self.plate.body;
        let span = Span {
            dark: mix(span.dark, Color::BLACK, shade),
            light: mix(span.light, Color::WHITE, lit),
        };
        let mut list = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
        if list.len() >= KEPT {
            list.remove(0);
        }
        list.push((*self, span));
        span
    }
}

/// The colour of a recipe's flat tone.
pub(crate) fn tone([r, g, b]: Rgb) -> Color {
    let [r, g, b] = [r, g, b].map(|v| v / 255.0);
    Color { r, g, b, a: 1.0 }
}

/// A ground as it is laid on what is under it. In a window of glass
/// ([`Palette::sheer`](look::Palette::sheer)) that is a film, the thinnest that makes `color` of the colour
/// under it: the panel and what is behind it are seen through a display, a card or a tray. Everywhere else,
/// and while materials are off, it is `color` itself.
///
/// Under a ground lies that of its place ([`Place`](crate::scheme::Place)), and under the ground of the place
/// itself, the panel. Words and lines still count with `color`: that is what the film gives on the plain tone
/// of a panel. [`spots`] tells what it gives on the rest of it.
pub fn laid(color: Color) -> Color {
    look::with(|look| laid_in(look, color))
}

/// [`laid`] in the look `look`.
pub(crate) fn laid_in(look: &look::Look, color: Color) -> Color {
    if look.sheer().is_none() {
        return color;
    }
    let here = look.colors.panel;
    let panel = (look.palette.places).map_or(here, |places| places.panel.tokens.panel);
    film(if color == here { panel } else { here }, color)
}

/// What is seen of the ground `color` when it is laid: itself, and on glass ([`laid`]) also its darkest and its
/// lightest spot. An ink that is fitted to a ground is fitted to all of them.
pub fn spots(color: Color) -> [Color; 3] {
    look::with(|look| {
        let film = laid_in(look, color);
        look.sheer().map_or([color; 3], |Span { dark, light }| {
            [
                color,
                crate::state::over(film, dark),
                crate::state::over(film, light),
            ]
        })
    })
}

/// The thinnest film that makes `color` of `under`: black or white as far as the two agree on it, with the
/// rest of the tint in it.
pub fn film(under: Color, color: Color) -> Color {
    let pairs = [(under.r, color.r), (under.g, color.g), (under.b, color.b)];
    let share = pairs
        .iter()
        .map(|(from, to)| {
            let room = if to < from { *from } else { 1.0 - from };
            (to - from).abs() / room.max(f32::EPSILON)
        })
        .fold(0.0, f32::max)
        .min(1.0);
    if color.a < 1.0 {
        return color;
    }
    if share <= 0.0 {
        return Color::TRANSPARENT;
    }
    let [r, g, b] = pairs.map(|(from, to)| (from + (to - from) / share).clamp(0.0, 1.0));
    Color { r, g, b, a: share }
}

/// Threads a sheet is painted on.
const THREADS: usize = 2;

/// How long the size of a window rests before its sheet is painted again.
pub const REST: Duration = Duration::from_millis(150);

/// How often a window looks whether its sheet is ready.
const POLL: Duration = Duration::from_millis(8);

/// The picture of the window under the panels, pixels, where nothing but light is on it: light is smooth.
const DESK: [u32; 2] = [128, 72];

/// What is painted: the cast for a window of `size` pixels, `scale` pixels to a point.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Order {
    cast: Cast,
    size: [u32; 2],
    scale: f32,
}

impl Order {
    /// The pictures of the order; `None` when `stop` came first.
    fn paint(self, stop: &AtomicBool) -> Option<Sheet> {
        let [w, h] = self.size;
        let slab = self
            .cast
            .slab
            .bake_until(Area::window(w, h, self.scale), THREADS, stop)?;
        let (area, threads) = if self.cast.desk.view.is_some() {
            (Area::window(w, h, self.scale), THREADS)
        } else {
            (Area::window(DESK[0], DESK[1], 1.0), 1)
        };
        let [across, down] = area.size();
        let desk = self.cast.desk.bake_until(area, threads, stop)?;
        Some(Sheet {
            order: self,
            slab: Handle::from_rgba(w, h, slab),
            desk: Handle::from_rgba(across, down, desk),
        })
    }
}

/// A painted sheet.
#[derive(Debug)]
struct Sheet {
    order: Order,
    slab: Handle,
    desk: Handle,
}

/// A sheet being painted. Dropped, it stops its thread, and what that thread still gives goes
/// nowhere.
#[derive(Debug)]
struct Job {
    order: Order,
    stop: Arc<AtomicBool>,
    answer: Receiver<Sheet>,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// The sheets of a window: the one on the screen, the one of the coming look, the one being
/// painted.
#[derive(Debug, Default)]
struct Press {
    shown: Option<Sheet>,
    next: Option<Sheet>,
    job: Option<Job>,
    /// An order whose thread died: it is not tried again.
    failed: Option<Order>,
    /// The size the window has now and since when, while its sheet is of another size.
    resting: Option<([u32; 2], f32, Instant)>,
    /// Where the window lay when it was drawn last, and the hold on its pictures, the panels' and the desk's:
    /// while it lives, the renderer keeps them.
    window: Rectangle,
    held: Option<[Allocation; 2]>,
    /// The coming look the application has been told about: it is told once.
    told: Option<Cast>,
}

/// Which looks a window has: the one it is drawn with and the one it is about to take.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Need {
    look: Option<Cast>,
    coming: Option<Cast>,
    size: [u32; 2],
    scale: f32,
}

impl Press {
    /// Takes what is ready, orders what is missing. Gives the time to ask again, if there is
    /// something to wait for.
    fn turn(&mut self, now: Instant, need: Need, inline: bool) -> Option<Duration> {
        let coming = need.coming.filter(|cast| Some(*cast) != need.look);
        self.change(need.look);
        if let Some(job) = &self.job {
            match job.answer.try_recv() {
                Ok(sheet) => {
                    self.job = None;
                    self.put(sheet, need.look, coming);
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    self.failed = Some(job.order);
                    self.job = None;
                }
            }
        }
        if self.next.as_ref().map(|sheet| sheet.order.cast) != coming {
            self.next = None;
        }
        let Some(cast) = coming.or(need.look) else {
            self.job = None;
            return None;
        };
        // A minimised window has no size.
        if need.size.contains(&0) {
            return None;
        }
        let want = Order {
            cast,
            size: need.size,
            scale: need.scale,
        };
        let have = if coming.is_some() {
            &self.next
        } else {
            &self.shown
        };
        if have.as_ref().is_some_and(|sheet| sheet.order == want) || self.failed == Some(want) {
            self.job = None;
            self.resting = None;
            return None;
        }
        if let Some(job) = &self.job
            // The first sheet of a look is painted to the end even if the window has another size
            // by now: stretched is better than none.
            && (job.order == want || (job.order.cast == cast && have.is_none()))
        {
            return Some(POLL);
        }
        if have.is_some() && !inline {
            let since = match self.resting {
                Some((size, scale, since)) if (size, scale) == (need.size, need.scale) => since,
                _ => {
                    self.job = None;
                    self.resting = Some((need.size, need.scale, now));
                    now
                }
            };
            let rested = now.saturating_duration_since(since);
            if rested < REST {
                return Some(REST - rested);
            }
        }
        self.resting = None;
        // The older order stops here, before the new one starts.
        self.job = None;
        if inline {
            if let Some(sheet) = want.paint(&AtomicBool::new(false)) {
                self.put(sheet, need.look, coming);
            }
            return None;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let (send, answer) = sync_channel(1);
        let flag = Arc::clone(&stop);
        let started = std::thread::Builder::new()
            .name("sheet".to_owned())
            .spawn(move || {
                if let Some(sheet) = want.paint(&flag) {
                    // Nobody waits any more: the picture is dropped.
                    let _ = send.send(sheet);
                }
            });
        if started.is_err() {
            self.failed = Some(want);
            return None;
        }
        self.job = Some(Job {
            order: want,
            stop,
            answer,
        });
        Some(POLL)
    }

    fn put(&mut self, sheet: Sheet, look: Option<Cast>, coming: Option<Cast>) {
        let cast = Some(sheet.order.cast);
        if cast == look {
            self.shown = Some(sheet);
        } else if cast == coming {
            self.next = Some(sheet);
        }
    }

    /// The window is drawn with `look` from now on: the sheet prepared for it comes on the screen.
    fn change(&mut self, look: Option<Cast>) {
        if self.shown.as_ref().map(|sheet| sheet.order.cast) == look {
            return;
        }
        self.shown = if self.next.as_ref().map(|sheet| sheet.order.cast) == look {
            self.next.take()
        } else {
            None
        };
        if self.shown.is_none() {
            // The hold keeps the whole picture, in memory and on the graphics card.
            self.held = None;
        }
    }

    /// Whether to tell the application now that `coming` may be taken. `waits` is false when there
    /// is no sheet to wait for: sheets are off.
    fn tell(&mut self, coming: Option<Cast>, waits: bool) -> bool {
        if self.told != coming {
            self.told = None;
        }
        let Some(cast) = coming else {
            return false;
        };
        let now = self.told.is_none() && (!waits || self.ready(cast));
        if now {
            self.told = coming;
        }
        now
    }

    /// Whether the window may take the look `cast` now: its sheet is ready or will never be.
    fn ready(&self, cast: Cast) -> bool {
        let of = |order: &Order| order.cast == cast;
        [&self.shown, &self.next]
            .into_iter()
            .flatten()
            .any(|sheet| of(&sheet.order))
            || self.failed.as_ref().is_some_and(of)
    }
}

thread_local! {
    static PRESS: RefCell<Press> = RefCell::new(Press::default());
    static INLINE: Cell<bool> = const { Cell::new(false) };
}

/// Paints sheets of this thread on the spot, in the frame that needs them, instead of in the
/// background: for pictures and tests made without a window.
pub fn inline(on: bool) {
    INLINE.with(|cell| cell.set(on));
}

/// Whether sheets are painted on the spot ([`inline`]): a coming look needs no waiting then.
pub fn is_inline() -> bool {
    INLINE.with(Cell::get)
}

/// What a window that fills `bounds` needs of the look in force and of the one that is `coming`.
fn need(bounds: Rectangle, coming: Option<Cast>) -> Need {
    look::with(|look| {
        let scale = look.choice.scale;
        let pixels = |points: f32| (points * scale).round().max(0.0) as u32;
        Need {
            look: look.sheet(),
            coming: coming.filter(|_| look.choice.sheets),
            size: [pixels(bounds.width), pixels(bounds.height)],
            scale,
        }
    })
}

/// A frame of the window body begins: see [`Press::turn`].
pub(crate) fn turn(bounds: Rectangle, coming: Option<Cast>) -> Option<Duration> {
    let need = need(bounds, coming);
    let inline = is_inline();
    PRESS.with(|press| press.borrow_mut().turn(crate::motion::now(), need, inline))
}

/// Whether to tell the application now, once, that the `coming` look may be taken.
pub(crate) fn tell(coming: Option<Cast>) -> bool {
    let waits = look::with(|look| look.choice.sheets);
    PRESS.with(|press| press.borrow_mut().tell(coming, waits))
}

/// Loads the sheet of the look in force for this very frame and gives the picture of the window
/// under the panels; `None` — there is no sheet, the window is flat.
pub(crate) fn lay(renderer: &mut iced::Renderer, window: Rectangle) -> Option<Handle> {
    PRESS.with(|press| {
        let mut press = press.borrow_mut();
        press.window = window;
        let (slab, desk) = press
            .shown
            .as_ref()
            .map(|sheet| (sheet.slab.clone(), sheet.desk.clone()))?;
        // A large picture that is only drawn is loaded behind the frame, and the first frames are
        // left without it.
        press.held = (renderer.load_image(&slab).ok())
            .zip(renderer.load_image(&desk).ok())
            .map(|(slab, desk)| [slab, desk]);
        press.held.is_some().then_some(desk)
    })
}

/// The picture a panel of the look in force is cut from, and the window it lies on.
pub(crate) fn shown() -> Option<(Handle, Rectangle)> {
    let cast = look::with(|look| look.sheet())?;
    PRESS.with(|press| {
        let press = press.borrow();
        let sheet = press.shown.as_ref()?;
        (sheet.order.cast == cast && press.held.is_some())
            .then(|| (sheet.slab.clone(), press.window))
    })
}

/// A list on a panel: the veil of the material under it, so that small words do not lie on a
/// texture. Without a cast it is `content` as it is.
pub fn veiled<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    let radius = crate::parts::surface::screen_radius();
    iced::widget::container(look::lying(look::Place::List, radius, content))
        .style(move |_| {
            let veil = look::with(|look| look.palette.cast.map(|cast| cast.veil));
            iced::widget::container::Style {
                background: veil.map(Into::into),
                border: Border {
                    radius: radius.into(),
                    ..Border::default()
                },
                ..iced::widget::container::Style::default()
            }
        })
        .into()
}

#[cfg(test)]
mod tests;
