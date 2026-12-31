//! The settings of an event, with the parts that choose: a place with suggestions, several days of a
//! list, hours from and to, a colour, a picture.
//!
//! ```text
//! cargo run --example event
//! ```
//!
//! `cargo run --example forms` has the rest of a form: text, numbers, dates, boxes to tick.

use std::path::PathBuf;

use iced::widget::{column, container, row, space};
use iced::{Color, Element, Length};
use lumora_kit::form::Variant;
use lumora_kit::parts::color_picker::{self, color_picker};
use lumora_kit::parts::combobox::combobox;
use lumora_kit::parts::field::field;
use lumora_kit::parts::file_field::file_field;
use lumora_kit::parts::form_row::form_row;
use lumora_kit::parts::island::island_padded;
use lumora_kit::parts::multi_select::multi_select;
use lumora_kit::parts::range_slider::range_slider;
use lumora_kit::parts::word::word;
use lumora_kit::scheme::{self, Look, Options, Palette};
use lumora_kit::standard::scale;
use lumora_kit::theme::{self, accent};

const WORDS: color_picker::Words = color_picker::Words::ENGLISH;
const PLACES: [&str; 6] = [
    "Town hall",
    "Old harbour",
    "Library",
    "Rose garden",
    "Railway museum",
    "Harbour school",
];
const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
/// Colours at hand.
const INKS: [[u8; 3]; 6] = [
    [0x1e, 0x90, 0xff],
    [0x2e, 0xb8, 0x72],
    [0xf2, 0xb1, 0x34],
    [0xf2, 0x6d, 0x5b],
    [0xb0, 0x7c, 0xf0],
    [0x8a, 0x94, 0xa6],
];
const WIDTH: f32 = 384.0;
const HEIGHT: f32 = 360.0;
/// What the label of a row leaves for the part.
const PART_W: f32 = 224.0;

#[derive(Debug, Clone)]
pub enum Message {
    Name(String),
    Place(String),
    Days(Vec<&'static str>),
    Hours(f32, f32),
    Ink(Color),
    /// The application opens the window of the system here; an example has none.
    Browse,
    Poster(PathBuf),
    NoPoster,
    Clear,
}

pub struct Event {
    name: String,
    place: String,
    days: Vec<&'static str>,
    hours: (f32, f32),
    ink: Color,
    poster: Option<PathBuf>,
}

#[allow(
    clippy::new_without_default,
    reason = "it also sets the look of the window"
)]
impl Event {
    pub fn new() -> Self {
        scheme::set(Look::build(Palette::dark(), Options::default()));
        Self {
            name: "Boats at dusk".to_owned(),
            place: "Old harbour".to_owned(),
            days: vec!["Friday", "Saturday"],
            hours: (0.75, 0.9375),
            ink: accent::color(INKS[0]),
            poster: Some(PathBuf::from("boats at dusk, the big one.png")),
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Name(name) => self.name = name,
            Message::Place(place) => self.place = place,
            Message::Days(days) => self.days = days,
            Message::Hours(from, to) => self.hours = (from, to),
            Message::Ink(ink) => self.ink = ink,
            Message::Browse => {}
            Message::Poster(file) => self.poster = Some(file),
            Message::NoPoster => self.poster = None,
            Message::Clear => *self = Self::new(),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        // A quarter of an hour is the step; the whole track is a day.
        let quarters = |share: f32| (share * 96.0).round() as u32;
        let hour = |share: f32| format!("{}:{:02}", quarters(share) / 4, quarters(share) % 4 * 15);
        let (from, to) = self.hours;
        let hours = column![
            range_slider(from, to, self.ink)
                .step(1.0 / 96.0)
                .least(1.0 / 24.0)
                .names("From", "To")
                .on_change(Message::Hours),
            iced::widget::text(format!("{} to {}", hour(from), hour(to)))
                .size(scale::TEXT_SM)
                .color(theme::text_dim()),
        ];
        let line =
            |name, part: Element<'static, Message>| form_row(name, container(part).width(PART_W));
        let rows = column![
            line("Name", field("", &self.name).on_input(Message::Name).into()),
            line(
                "Place",
                combobox(&self.place, PLACES)
                    .placeholder("Where?")
                    .name("Place")
                    .on_input(Message::Place)
                    .into()
            ),
            line(
                "Days",
                multi_select(DAYS, &self.days)
                    .placeholder("Every day")
                    .name("Days")
                    .clear("Every day")
                    .on_change(Message::Days)
                    .width(Length::Fill)
                    .into()
            ),
            line("Hours", hours.into()),
            line(
                "Colour",
                color_picker(&WORDS, self.ink)
                    .name("Colour")
                    .swatches(INKS.map(accent::color))
                    .on_change(Message::Ink)
                    .into()
            ),
            line(
                "Poster",
                file_field("Choose", &self.poster)
                    .placeholder("or drop a picture here")
                    .name("Poster")
                    .accept(&["png", "jpg", "jpeg"])
                    .on_browse(Message::Browse)
                    .on_drop(Message::Poster)
                    .clear(Message::NoPoster)
                    .into()
            ),
            space().height(Length::Fill),
            row![
                space().width(Length::Fill),
                word("Clear").on_press(Message::Clear),
                word("Save")
                    .variant(Variant::Primary)
                    .on_press(Message::Browse),
            ]
            .spacing(scale::SPACE_2),
        ]
        .spacing(scale::SPACE_3);
        let panel = container(island_padded(rows, false, scale::SPACE_6))
            .width(WIDTH + 2.0 * scale::SPACE_6)
            .height(HEIGHT);
        container(panel).center(Length::Fill).into()
    }
}

fn main() -> iced::Result {
    iced::application(Event::new, Event::update, Event::view)
        .title("An event")
        .theme(|_: &Event| iced::Theme::Dark)
        .style(theme::window)
        .window_size((WIDTH + 120.0, HEIGHT + 40.0))
        .antialiasing(true)
        .run()
}
