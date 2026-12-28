//! A scene of your own behind the window: rain, seen in the gaps between the panels.
//!
//! ```text
//! cargo run --example scene
//! ```

#![allow(
    clippy::disallowed_methods,
    reason = "the rain has a colour of its own"
)]

use std::cell::RefCell;
use std::rc::Rc;

use iced::advanced::Renderer as _;
use iced::advanced::renderer::Quad;
use iced::widget::{container, row, text};
use iced::{Color, Element, Length, Point, Rectangle, Size};
use lumora_kit::light::world::{self, Bare, Place, Scene};
use lumora_kit::parts::controls::switch;
use lumora_kit::parts::surface::{PanelOptions, panel};
use lumora_kit::scheme::{self, Look, Options, Palette};
use lumora_kit::standard::scale;
use lumora_kit::theme;

const DROPS: usize = 60;
const DROP: Size = Size::new(1.0, 14.0);

/// Rain that begins and ends softly.
#[derive(Default)]
pub struct Rain {
    /// Whether it rains: the application says so.
    falls: bool,
    /// How heavy it is now, 0 to 1.
    heavy: f32,
    time: f32,
}

impl Rain {
    fn ink(&self, strength: f32) -> Color {
        Color::from_rgba8(160, 190, 220, strength * self.heavy)
    }
}

impl Scene for Rain {
    fn step(&mut self, dt: f32) -> bool {
        self.time += dt;
        let change = if self.falls { dt } else { -dt };
        self.heavy = (self.heavy + change).clamp(0.0, 1.0);
        // It is dry again: no more frames.
        self.heavy > 0.0
    }

    fn rest(&mut self) {
        self.heavy = 0.0;
    }

    /// The drops fall through the whole window, and each place shows those that are in it.
    fn below(&self, renderer: &mut iced::Renderer, place: &Place) {
        for drop in 0..DROPS {
            let share = |step: f32| (drop as f32 * step).fract();
            let x = share(0.618) * place.window.width;
            let y = (self.time * 0.7 + share(0.37)).fract() * place.window.height;
            let drop = Rectangle::new(Point::new(x, y), DROP);
            if let Some(bounds) = drop.intersection(&place.bounds) {
                let quad = Quad {
                    bounds,
                    ..Quad::default()
                };
                renderer.fill_quad(quad, self.ink(0.6));
            }
        }
    }

    /// The upper edges of the panels are wet: only now is it known where they stand.
    fn above(&self, renderer: &mut iced::Renderer, bare: &Bare) {
        for (panel, radius) in bare.plates() {
            let bounds = Rectangle {
                x: panel.x + radius,
                width: panel.width - 2.0 * radius,
                height: 1.0,
                ..panel
            };
            let quad = Quad {
                bounds,
                ..Quad::default()
            };
            renderer.fill_quad(quad, self.ink(0.8));
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Message {
    Rain(bool),
}

pub struct App {
    /// The application and the window have it in common.
    rain: Rc<RefCell<Rain>>,
}

#[allow(
    clippy::new_without_default,
    reason = "it also sets the look of the window"
)]
impl App {
    pub fn new() -> Self {
        scheme::set(Look::build(Palette::dark(), Options::default()));
        let rain = Rain {
            falls: true,
            ..Rain::default()
        };
        Self {
            rain: Rc::new(RefCell::new(rain)),
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Rain(falls) => self.rain.borrow_mut().falls = falls,
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let falls = self.rain.borrow().falls;
        let left = row![switch(falls).on_toggle(Message::Rain), text("Rain")];
        let panels = row![
            plate(left.spacing(scale::SPACE_2)),
            plate(text("It is dry in here.")),
        ];
        let room = container(panels.spacing(40.0)).padding(40.0);
        // `behind`: the rain is seen in all of this room, under the panels. `around`: once, round the window.
        let window = world::behind(room.width(Length::Fill).height(Length::Fill));
        world::around(window, Some(self.rain.clone()))
    }
}

/// A panel of the window that takes the room it is given.
fn plate<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let inside = container(content)
        .padding(scale::SPACE_4)
        .width(Length::Fill)
        .height(Length::Fill);
    panel(inside, 0.0, PanelOptions::default(), false, None)
}

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("A scene behind the window")
        .theme(|_: &App| iced::Theme::Dark)
        .style(theme::window)
        .window_size((560.0, 320.0))
        .antialiasing(true)
        .run()
}
