//! A form with everything a form of HTML has: text, a password, a number, dates, options, boxes to
//! tick and a text of several lines.
//!
//! ```text
//! cargo run --example forms
//! ```

use iced::widget::{column, container, row, space};
use iced::{Element, Length};
use lumora_kit::date::{Date, Order, Time, Words};
use lumora_kit::focus;
use lumora_kit::form::Variant;
use lumora_kit::parts::calendar;
use lumora_kit::parts::check::check;
use lumora_kit::parts::controls::switch;
use lumora_kit::parts::date_field::{date_field, time_field};
use lumora_kit::parts::field::field;
use lumora_kit::parts::form_row::form_row;
use lumora_kit::parts::island::island_padded;
use lumora_kit::parts::number_field::number_field;
use lumora_kit::parts::radio::{self, radio};
use lumora_kit::parts::text_area::{Action, Content, text_area};
use lumora_kit::parts::word::word;
use lumora_kit::scheme::{self, Look, Options, Palette};
use lumora_kit::standard::scale;
use lumora_kit::theme;

/// How dates are said here: the names are English, the day comes first.
const WORDS: Words = Words {
    order: Order::DayMonthYear,
    mark: '.',
    ..Words::ENGLISH
};
const HALF: f32 = 272.0;
const PANEL_W: f32 = 2.0 * HALF + 3.0 * scale::SPACE_6;
const PANEL_H: f32 = 464.0;
/// A date is longer than a number and a time.
const DATE_W: f32 = 112.0;

const EXTRAS: [&str; 3] = ["Breakfast", "Parking", "Late departure"];
const ROOMS: [&str; 3] = ["One bed", "Two beds", "With a kitchen"];

#[derive(Debug, Clone)]
pub enum Message {
    Name(String),
    Mail(String),
    Password(String),
    Reveal(bool),
    Guests(f64),
    From(Date),
    At(Time),
    Nights(Date, Date),
    Room(usize),
    AllExtras(bool),
    Extra(usize, bool),
    Wishes(Action),
    News(bool),
    Clear,
}

pub struct Form {
    today: Date,
    name: String,
    mail: String,
    password: String,
    shown: bool,
    guests: f64,
    nights: Option<(Date, Date)>,
    at: Time,
    room: usize,
    extras: [bool; 3],
    wishes: Content,
    news: bool,
}

#[allow(
    clippy::new_without_default,
    reason = "it also sets the look of the window"
)]
impl Form {
    pub fn new() -> Self {
        scheme::set(Look::build(Palette::dark(), Options::default()));
        // A program asks its system what day it is; an example is the same every day.
        let today = Date::new(2026, 12, 9).unwrap_or(Date::FIRST);
        Self {
            today,
            name: "Ada Byron".to_owned(),
            mail: "ada.example".to_owned(),
            password: "engine".to_owned(),
            shown: false,
            guests: 2.0,
            nights: Some((today.plus_days(5), today.plus_days(12))),
            at: Time::new(14, 30).unwrap_or(Time::MIDNIGHT),
            room: 1,
            extras: [true, false, false],
            wishes: Content::with_text("A quiet room, please.\nWe come by train."),
            news: true,
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Name(name) => self.name = name,
            Message::Mail(mail) => self.mail = mail,
            Message::Password(password) => self.password = password,
            Message::Reveal(shown) => self.shown = shown,
            Message::Guests(guests) => self.guests = guests,
            Message::From(from) => {
                // The nights stay as many as they were.
                let nights = self.nights.map_or(1, |(from, to)| {
                    to.days_since_1970() - from.days_since_1970()
                });
                self.nights = Some((from, from.plus_days(nights)));
            }
            Message::At(at) => self.at = at,
            Message::Nights(from, to) => self.nights = Some((from, to)),
            Message::Room(room) => self.room = room,
            Message::AllExtras(on) => self.extras = [on; 3],
            Message::Extra(at, on) => {
                if let Some(extra) = self.extras.get_mut(at) {
                    *extra = on;
                }
            }
            Message::Wishes(action) => self.wishes.perform(action),
            Message::News(on) => self.news = on,
            Message::Clear => *self = Self::new(),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let wrong = !self.mail.contains('@');
        let who = column![
            form_row("Name", field("", &self.name).on_input(Message::Name))
                .required(true)
                .stacked(),
            form_row(
                "Mail",
                field("name@example.com", &self.mail)
                    .on_input(Message::Mail)
                    .invalid(wrong)
                    .hint(if wrong { "There is no @ in it." } else { "" }),
            )
            .required(true)
            .stacked(),
            form_row(
                "Password",
                field("", &self.password)
                    .on_input(Message::Password)
                    .password()
                    .reveal(self.shown, Message::Reveal(!self.shown)),
            )
            .stacked(),
            row![
                form_row(
                    "Guests",
                    number_field(self.guests, Message::Guests).range(1.0..=6.0),
                )
                .stacked(),
                form_row(
                    "Arrival",
                    date_field(&WORDS, self.nights.map(|(from, _)| from), Message::From)
                        .today(self.today)
                        .range(self.today..=Date::LAST)
                        .width(DATE_W),
                )
                .stacked(),
                form_row("Time", time_field(&WORDS, self.at, Message::At).step(900)).stacked(),
            ]
            .spacing(scale::SPACE_2),
            form_row(
                "Wishes",
                text_area("What should we know?", &self.wishes)
                    .on_action(Message::Wishes)
                    .rows(4),
            )
            .stacked(),
        ]
        .spacing(scale::SPACE_3)
        .width(HALF);

        let ticked = self.extras.iter().filter(|on| **on).count();
        let all = check(ticked == EXTRAS.len(), "All extras", Message::AllExtras)
            .mixed(ticked > 0 && ticked < EXTRAS.len());
        let extras = EXTRAS.iter().zip(self.extras).enumerate();
        let extras = extras.map(|(at, (name, on))| {
            container(check(on, *name, move |on| Message::Extra(at, on)))
                .padding(iced::Padding::ZERO.left(scale::SPACE_5))
                .into()
        });
        let rooms = ROOMS
            .iter()
            .enumerate()
            .map(|(at, name)| radio(*name, at == self.room, Message::Room(at)));
        let stay = column![
            container(
                calendar::range(&WORDS, self.nights, Message::Nights)
                    .today(self.today)
                    .between(self.today..=Date::LAST),
            )
            .center_x(Length::Fill),
            row![
                column![all]
                    .extend(extras)
                    .spacing(scale::SPACE_2)
                    .width(Length::Fill),
                container(radio::group(rooms).name("Room")).width(Length::Fill),
            ],
            row![
                switch(self.news).on_toggle(Message::News),
                iced::widget::text("Tell me about new places").size(scale::TEXT_SM),
            ]
            .spacing(scale::SPACE_2)
            .align_y(iced::Alignment::Center),
            space().height(Length::Fill),
            row![
                space().width(Length::Fill),
                word("Clear").on_press(Message::Clear),
                word("Book")
                    .variant(Variant::Primary)
                    .on_press_maybe((!wrong).then_some(Message::Clear)),
            ]
            .spacing(scale::SPACE_2),
        ]
        .spacing(scale::SPACE_4)
        .width(HALF);

        let content = row![who, stay].spacing(scale::SPACE_6);
        let panel = container(island_padded(content, false, scale::SPACE_6))
            .width(PANEL_W)
            .height(PANEL_H);
        // Tab goes over the form, Space ticks, the arrows choose: it is off without this line.
        focus::keyboard(container(panel).center(Length::Fill))
    }
}

fn main() -> iced::Result {
    iced::application(Form::new, Form::update, Form::view)
        .title("A form")
        .theme(|_: &Form| iced::Theme::Dark)
        .style(theme::window)
        .window_size((PANEL_W + 40.0, PANEL_H + 40.0))
        .antialiasing(true)
        .run()
}
