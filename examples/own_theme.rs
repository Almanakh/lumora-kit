//! Your own theme: a few colours of yours, and every part follows.
//!
//! ```text
//! cargo run --example own_theme
//! ```

use iced::widget::{column, container, row, text};
use iced::{Element, Length};
use lumora_kit::form::Variant;
use lumora_kit::parts::{check::check, controls::switch, field::field, word::word};
use lumora_kit::scheme::{self, Look, Options, Seed};
use lumora_kit::standard::scale;
use lumora_kit::theme;

/// A forest: the panels, the window under them, the words and the accent. The other colours are counted from
/// these, and stay readable whatever the four are.
const FOREST: Seed = Seed::new([0x1f, 0x29, 0x23])
    .base([0x10, 0x16, 0x12])
    .ink([0xe7, 0xf0, 0xe9])
    .accent([0x8e, 0xd6, 0x9f]);

#[derive(Debug, Clone)]
enum Message {
    Name(String),
    Bold(bool),
    Saved(bool),
    Press,
}

#[derive(Default)]
struct App {
    name: String,
    bold: bool,
    autosave: bool,
}

impl App {
    fn new() -> Self {
        scheme::set(Look::build(FOREST.palette(), Options::default()));
        Self::default()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Name(name) => self.name = name,
            Message::Bold(bold) => self.bold = bold,
            Message::Saved(on) => self.autosave = on,
            Message::Press => {}
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let form = column![
            text("Forest theme").size(scale::TEXT_BASE),
            field("Project name", &self.name)
                .on_input(Message::Name)
                .width(240),
            check(self.bold, "Bold titles", Message::Bold),
            row![
                switch(self.autosave).on_toggle(Message::Saved),
                text("Autosave"),
            ]
            .spacing(scale::SPACE_2),
            row![
                word("Save")
                    .variant(Variant::Primary)
                    .on_press(Message::Press),
                word("Cancel").on_press(Message::Press),
                word("Delete")
                    .variant(Variant::Danger)
                    .on_press(Message::Press),
            ]
            .spacing(scale::SPACE_2),
        ]
        .spacing(scale::SPACE_3);
        container(lumora_kit::parts::island::island(
            container(form).padding(scale::SPACE_4),
        ))
        .center(Length::Fill)
        .into()
    }
}

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("Your own theme")
        .theme(|_: &App| iced::Theme::Dark)
        .style(theme::window)
        .window_size((420.0, 320.0))
        .antialiasing(true)
        .run()
}
