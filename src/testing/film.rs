//! A window without a window that lives over many frames, for tests of motion: freeze the clock, move
//! it between frames.

use std::time::Duration;

use iced::{Element, Point, Rectangle, Size, mouse, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::{Headless, Style};
use iced_test::runtime::user_interface::{self, Cache, UserInterface};

use crate::theme;

/// Each frame the view is built over the state the last one left (as a window builds its view again
/// after a message), hears what happened and is drawn.
pub struct Film {
    renderer: iced::Renderer,
    /// The renderer it was made on, and the font and the size of a text that names none.
    backend: String,
    font: (iced::Font, f32),
    cache: Option<Cache>,
    size: Size,
    scale: f32,
    /// How long the last frame took to build, lay out, hear its events and draw — without turning
    /// the drawing into pixels.
    pub took: Duration,
    /// Whether the last frame asked for another one.
    pub wants_frame: bool,
    /// Whether it asked for it at once: something is on its way (a caret asks for its blink later).
    pub moves: bool,
}

impl Film {
    /// A film of a window of the logical `size`, its frames at `size × scale`.
    #[must_use]
    pub fn new(size: Size, scale: f32) -> Self {
        let (backend, font) = ("tiny-skia".to_owned(), super::plain_font());
        Self {
            renderer: super::renderer_in(font, &backend).expect("tiny-skia without a window"),
            backend,
            font,
            cache: Some(Cache::default()),
            size,
            scale,
            took: Duration::ZERO,
            wants_frame: false,
            moves: false,
        }
    }

    /// The same film drawn by the renderer `backend` (`wgpu`), for a measure; `None` — this computer
    /// has none.
    #[must_use]
    pub fn on(self, backend: &str) -> Option<Self> {
        let renderer = super::renderer_in(self.font, backend)?;
        Some(Self {
            renderer,
            backend: backend.to_owned(),
            ..self
        })
    }

    /// The same film of a window whose texts are in `font` of `size` when they name none: the
    /// `default_font` and the `default_text_size` of the program's `iced::Settings`. The files of the
    /// font are loaded by the program, as for its window.
    ///
    /// # Panics
    ///
    /// The renderer the film is drawn by cannot be made a second time.
    #[must_use]
    pub fn in_font(self, font: iced::Font, size: f32) -> Self {
        let font = (font, size);
        let renderer = super::renderer_in(font, &self.backend).expect("the renderer of the film");
        Self {
            renderer,
            font,
            ..self
        }
    }

    /// The size of a frame in pixels.
    #[must_use]
    pub fn pixels(&self) -> (u32, u32) {
        (
            (self.size.width * self.scale).round() as u32,
            (self.size.height * self.scale).round() as u32,
        )
    }

    /// Where the container with the id `id` stands in `view`, laid out over the film's state.
    pub fn bounds_of<Message>(
        &mut self,
        view: Element<'_, Message>,
        id: &iced::widget::Id,
    ) -> Option<Rectangle> {
        use iced_test::core::widget::Operation;

        struct Find<'a>(&'a iced::widget::Id, Option<Rectangle>);
        impl Operation for Find<'_> {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
            fn container(&mut self, id: Option<&iced::widget::Id>, bounds: Rectangle) {
                if id == Some(self.0) {
                    self.1 = Some(bounds);
                }
            }
        }

        let cache = self.cache.take().unwrap_or_default();
        let mut ui = UserInterface::build(view, self.size, cache, &mut self.renderer);
        let mut find = Find(id, None);
        ui.operate(&self.renderer, &mut find);
        self.cache = Some(ui.into_cache());
        find.1
    }

    /// One frame of `view`: it hears `events` with the cursor at `cursor`, then a redraw. Returns
    /// what it said and its pixels (RGBA) — none without `shoot`.
    pub fn frame<Message>(
        &mut self,
        view: Element<'_, Message>,
        events: &[iced::Event],
        cursor: mouse::Cursor,
        shoot: bool,
    ) -> (Vec<Message>, Vec<u8>) {
        #[allow(clippy::disallowed_methods, reason = "the real time a frame takes")]
        let started = std::time::Instant::now();
        let cache = self.cache.take().unwrap_or_default();
        let mut ui = UserInterface::build(view, self.size, cache, &mut self.renderer);
        let mut messages = Vec::new();
        let redraw = iced::Event::Window(window::Event::RedrawRequested(crate::motion::now()));
        let mut heard = events.to_vec();
        heard.push(redraw);
        let (state, taken) = ui.update(
            &heard,
            cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        // A frame is everybody's: kept by one part, it stops the clock of all the others. A menu that
        // closes ends the list of the answers before it.
        assert_ne!(
            taken.get(heard.len() - 1),
            Some(&iced::event::Status::Captured),
            "a part has taken the frame of the window to itself"
        );
        self.wants_frame = matches!(
            state,
            user_interface::State::Updated {
                redraw_request: window::RedrawRequest::NextFrame | window::RedrawRequest::At(_),
                ..
            }
        );
        self.moves = matches!(
            state,
            user_interface::State::Updated {
                redraw_request: window::RedrawRequest::NextFrame,
                ..
            }
        );
        let style = Style {
            text_color: theme::text(),
        };
        ui.draw(&mut self.renderer, &iced::Theme::Dark, &style, cursor);
        self.took = started.elapsed();
        let (width, height) = self.pixels();
        let pixels = if shoot && width > 0 && height > 0 {
            Headless::screenshot(
                &mut self.renderer,
                Size::new(width, height),
                self.scale,
                theme::workspace(),
            )
        } else {
            Vec::new()
        };
        self.cache = Some(ui.into_cache());
        (messages, pixels)
    }

    /// Lets a window go on by itself: nobody moves the mouse, and only the frames it asks for come,
    /// `16 ms` each. Returns how many it took to come to rest and its last picture.
    ///
    /// # Panics
    ///
    /// The window is not at rest after three seconds.
    pub fn by_itself<'a, Message: 'a>(
        &mut self,
        view: impl Fn() -> Element<'a, Message>,
        cursor: mouse::Cursor,
    ) -> (usize, Vec<u8>) {
        crate::motion::by_frames();
        for count in 1..=190 {
            crate::motion::advance(Duration::from_millis(16));
            let pixels = self.frame(view(), &[], cursor, true).1;
            if !self.moves {
                return (count, pixels);
            }
        }
        panic!("the window has asked for frames for three seconds and has not come to rest");
    }

    /// A click of the left button at `at` in `view`: what it said.
    pub fn click<Message>(&mut self, view: Element<'_, Message>, at: Point) -> Vec<Message> {
        let events = [
            iced::Event::Mouse(mouse::Event::CursorMoved { position: at }),
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ];
        self.frame(view, &events, mouse::Cursor::Available(at), false)
            .0
    }

    /// The strongest contrast of a pixel of the frame `rgba` with `ground` inside `area` (logical
    /// points): whether there is a word there to read.
    #[must_use]
    pub fn ink(&self, rgba: &[u8], area: Rectangle, ground: iced::Color) -> f32 {
        let (width, _) = self.pixels();
        let edge = |points: f32| (points * self.scale).round() as usize;
        let mut best = 1.0_f32;
        for y in edge(area.y)..edge(area.y + area.height) {
            for x in edge(area.x)..edge(area.x + area.width) {
                let at = (y * width as usize + x) * 4;
                let pixel = [0, 1, 2].map(|channel| f32::from(rgba[at + channel]));
                best = best.max(theme::accent::contrast(crate::cast::tone(pixel), ground));
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pixels of a word that names no font and no size, or names the size.
    fn word(film: Film, size: Option<f32>) -> Vec<u8> {
        let mut film = film;
        let mut word = iced::widget::text("Word");
        if let Some(size) = size {
            word = word.size(size);
        }
        let view: Element<'_, ()> = word.into();
        film.frame(view, &[], mouse::Cursor::Unavailable, true).1
    }

    #[test]
    fn a_film_in_a_font_draws_the_words_that_name_none_in_it() {
        let film = || Film::new(Size::new(160.0, 60.0), 1.0);
        let named = word(film(), Some(30.0));
        assert_ne!(word(film(), None), named, "the font of the kit is smaller");
        let own = || film().in_font(super::super::FONT, 30.0);
        assert!(word(own(), None) == named, "the size of the film");
        let again = own().on("tiny-skia").expect("tiny-skia");
        assert!(word(again, None) == named, "kept on another renderer");
    }
}
