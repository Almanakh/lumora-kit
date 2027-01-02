//! The ready themes on one window: a home with its rooms, a day of warmth, a few switches.
//!
//! ```text
//! cargo run --example themes
//! cargo run --example gallery -- --shot t.png themes           # every theme, no window
//! cargo run --example gallery -- --shot t.png themes pine      # one of them
//! ```
//!
//! The theme is chosen at the foot of the left panel.

use iced::widget::{Column, column, container, row, space, text};
use iced::{Alignment, Element, Length, Point, Size};
use lumora_kit::body;
use lumora_kit::form::Variant;
use lumora_kit::icon::{self, Drawing, Icon};
use lumora_kit::parts::alert::alert;
use lumora_kit::parts::badge::badge;
use lumora_kit::parts::controls::switch;
use lumora_kit::parts::field::field;
use lumora_kit::parts::knob::knob;
use lumora_kit::parts::knobs::{dial, knob_row};
use lumora_kit::parts::list_row::list_row;
use lumora_kit::parts::plot::{Line, plot};
use lumora_kit::parts::progress::progress;
use lumora_kit::parts::section::section;
use lumora_kit::parts::segment::{Choice, segment};
use lumora_kit::parts::select::select;
use lumora_kit::parts::slider::slider;
use lumora_kit::parts::surface::{self, PanelOptions};
use lumora_kit::parts::word::word;
use lumora_kit::scheme::{self, Look, Options};
use lumora_kit::standard::scale;
use lumora_kit::state::Tone;
use lumora_kit::theme;
use lumora_kit::themes::Theme;

const ROOMS: [(&str, &str); 6] = [
    ("Living room", "21.5°"),
    ("Kitchen", "22.0°"),
    ("Bedroom", "18.5°"),
    ("Study", "20.0°"),
    ("Bathroom", "23.5°"),
    ("Garden", "4.0°"),
];
const SPANS: [&str; 3] = ["Day", "Week", "Month"];
/// A device: its name, what it says, how it is.
const DEVICES: [(&str, &str, Tone); 4] = [
    ("Radiator", "Heating", Tone::Accent),
    ("Window", "Open", Tone::Warning),
    ("Smoke alarm", "All is well", Tone::Live),
    ("Air filter", "Offline", Tone::Danger),
];
/// Degrees inside and outside, every two hours of a day.
const INSIDE: [f32; 13] = [
    19.0, 18.6, 18.4, 18.8, 20.6, 21.4, 21.0, 20.8, 21.2, 22.0, 22.3, 21.6, 20.2,
];
const OUTSIDE: [f32; 13] = [
    12.5, 12.0, 11.6, 11.9, 13.2, 15.0, 16.4, 17.2, 17.0, 15.8, 14.4, 13.6, 13.0,
];
/// The window.
pub const WINDOW: Size = Size::new(880.0, 500.0);
const SIDE_W: f32 = 184.0;
const HEAT_W: f32 = 216.0;
const DAY_H: f32 = 204.0;
const PLOT_H: f32 = 140.0;

const LENS: Icon = Icon::line(
    "lens",
    "M7 2.5a4.5 4.5 0 1 1 0 9a4.5 4.5 0 1 1 0-9zM10.5 10.5l3 3",
);
const HOUSE: Icon = Icon::new(
    "house",
    Drawing::new(16.0, "M2.5 7.5L8 2.75l5.5 4.75M4 6.5v6.75h8V6.5", ""),
);

#[derive(Debug, Clone)]
pub enum Message {
    Theme(Theme),
    Room(usize),
    Span(usize),
    Find(String),
    Warmth(f32),
    Damp(f32),
    Light(f32),
    Device(usize, bool),
    Shut,
    Add,
}

pub struct Home {
    theme: Theme,
    room: usize,
    span: usize,
    find: String,
    warmth: f32,
    damp: f32,
    light: f32,
    on: [bool; DEVICES.len()],
    warned: bool,
}

/// A panel of the window with room round its content.
fn plate<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let content = container(content)
        .padding(scale::SPACE_3)
        .width(Length::Fill)
        .height(Length::Fill);
    let mut options = PanelOptions::default();
    // None of the panels is the one the person works in: all of them are as bright.
    (options.recede, options.neon) = (0, false);
    surface::panel(content, 0.0, options, false, None)
}

/// The look of the window: the theme, and whatever else the person chose.
fn wear(theme: Theme) {
    scheme::set(Look::build(theme.palette(), Options::default()));
}

impl Home {
    pub fn new(theme: Theme) -> Self {
        wear(theme);
        Self {
            theme,
            room: 0,
            span: 0,
            find: String::new(),
            warmth: 0.55,
            damp: 0.4,
            light: 0.7,
            on: [true, false, true, false],
            warned: true,
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Theme(theme) => {
                self.theme = theme;
                wear(theme);
            }
            Message::Room(room) => self.room = room,
            Message::Span(span) => self.span = span,
            Message::Find(words) => self.find = words,
            Message::Warmth(share) => self.warmth = share,
            Message::Damp(share) => self.damp = share,
            Message::Light(share) => self.light = share,
            Message::Device(at, on) => self.on[at] = on,
            Message::Shut => self.warned = false,
            Message::Add => self.warned = true,
        }
    }

    fn side(&self) -> Element<'_, Message> {
        let rooms = ROOMS.iter().enumerate().map(|(at, (name, degrees))| {
            list_row(*name)
                .note(*degrees)
                .checked(at == self.room)
                .on_press(Message::Room(at))
                .into()
        });
        let themes = select(Theme::ALL, Some(self.theme))
            .name("Theme")
            .width(Length::Fill)
            .on_select(Message::Theme);
        let energy = column![
            row![
                text("Energy today").size(scale::TEXT_SM),
                space().width(Length::Fill),
                text("6 of 9 kWh")
                    .size(scale::TEXT_SM)
                    .color(theme::text_dim()),
            ],
            progress(6.0 / 9.0).name("Energy today"),
        ]
        .spacing(scale::SPACE_2);
        let side = column![
            row![
                icon::view(HOUSE, scale::SPACE_4, theme::accent()),
                text("Home").size(scale::TEXT_BASE).font(theme::font_bold())
            ]
            .spacing(scale::SPACE_2)
            .align_y(Alignment::Center),
            Column::with_children(rooms).spacing(scale::SPACE_PX),
            space().height(Length::Fill),
            energy,
            themes,
        ]
        .spacing(scale::SPACE_3);
        container(plate(side)).width(SIDE_W).into()
    }

    fn head(&self) -> Element<'_, Message> {
        let spans = SPANS
            .iter()
            .enumerate()
            .map(|(at, name)| Choice::new(*name, at == self.span, Some(Message::Span(at))));
        row![
            field("Find a device", &self.find)
                .leading(LENS)
                .on_input(Message::Find)
                .width(200),
            space().width(Length::Fill),
            segment(spans, scale::TEXT_SM),
            word("Add a device")
                .variant(Variant::Primary)
                .on_press(Message::Add),
        ]
        .spacing(scale::SPACE_2)
        .align_y(Alignment::Center)
        .into()
    }

    /// The day of the room, inside and outside.
    fn day(&self) -> Element<'_, Message> {
        let line = |degrees: [f32; 13]| {
            let points = degrees.into_iter().enumerate();
            Line::new(points.map(|(at, warm)| Point::new(at as f32 / 12.0, (warm - 8.0) / 16.0)))
        };
        let chart = plot(theme::accent())
            .height(PLOT_H)
            .line(
                line(OUTSIDE)
                    .ink(theme::text_faint())
                    .dashed()
                    .named("outside"),
            )
            .line(line(INSIDE).fill(0.0).named("inside"))
            .level(0.25, "12°")
            .level(0.5, "16°")
            .level(0.75, "20°")
            .tick(0.25, "6:00")
            .tick(0.5, "12:00")
            .tick(0.75, "18:00");
        section(ROOMS[self.room].0, chart)
            .first()
            .strong(true)
            .aside(badge("21.5° now").tone(Tone::Accent))
            .into()
    }

    fn heat(&self) -> Element<'_, Message> {
        let degrees = 16.0 + self.warmth * 10.0;
        let dials = knob_row([
            dial(
                knob(self.warmth, theme::accent())
                    .default_value(0.5)
                    .on_change(Message::Warmth),
                "Warmth",
                format!("{degrees:.1}°"),
            ),
            dial(
                knob(self.damp, theme::series(1))
                    .default_value(0.5)
                    .on_change(Message::Damp),
                "Humidity",
                format!("{:.0} %", self.damp * 100.0),
            ),
        ]);
        let light = column![
            row![
                text("Light").size(scale::TEXT_SM),
                space().width(Length::Fill),
                text(format!("{:.0} %", self.light * 100.0))
                    .size(scale::TEXT_SM)
                    .color(theme::text_dim()),
            ],
            slider(self.light, theme::accent())
                .name("Light")
                .on_change(Message::Light),
        ]
        .spacing(scale::SPACE_2);
        section("Climate", column![dials, light].spacing(scale::SPACE_4))
            .first()
            .strong(true)
            .into()
    }

    fn devices(&self) -> Element<'_, Message> {
        let rows = DEVICES.iter().enumerate().map(|(at, (name, says, tone))| {
            let signs = row![
                badge(*says).tone(*tone).dot(),
                switch(self.on[at]).on_toggle(move |on| Message::Device(at, on)),
            ]
            .spacing(scale::SPACE_3)
            .align_y(Alignment::Center);
            list_row(*name)
                .trailing(signs)
                .on_press(Message::Device(at, !self.on[at]))
                .into()
        });
        let rows = Column::with_children(rows).spacing(scale::SPACE_1);
        section("Devices", rows).first().strong(true).into()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let mut page = column![self.head()].spacing(scale::SPACE_2);
        if self.warned {
            page = page.push(
                alert("A window is open in the bathroom")
                    .tone(Tone::Warning)
                    .body("The heating there waits until it is shut.")
                    .on_close("Dismiss", Message::Shut),
            );
        }
        let page = page
            .push(
                row![
                    plate(self.day()),
                    container(plate(self.heat())).width(HEAT_W)
                ]
                .height(DAY_H)
                .spacing(scale::SPACE_2),
            )
            .push(plate(self.devices()));
        body::body(
            row![self.side(), page]
                .spacing(scale::SPACE_2)
                .padding(scale::SPACE_2),
        )
    }
}

fn main() -> iced::Result {
    iced::application(|| Home::new(Theme::Pine), Home::update, Home::view)
        .title("Home")
        .style(theme::window)
        .window_size(WINDOW)
        .antialiasing(true)
        .run()
}
