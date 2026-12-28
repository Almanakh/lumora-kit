//! Your own theme: a palette of your surfaces and your accent colour, and every part follows.
//!
//! ```text
//! cargo run --example own_theme
//! ```

#![allow(
    clippy::disallowed_methods,
    reason = "a theme is where colours are written"
)]

use iced::widget::{column, container, row, text};
use iced::{Color, Element, Length};
use lumora_kit::form::Variant;
use lumora_kit::parts::{check::check, controls::switch, field::field, word::word};
use lumora_kit::scheme::{self, Look, Options, Palette};
use lumora_kit::standard::scale;
use lumora_kit::theme;
use lumora_kit::theme::palette::{Materials, Tokens};

/// A forest palette. Everything not named here comes from the dark sample.
fn forest() -> Palette {
    let base = Color::from_rgb8(0x14, 0x1a, 0x16);
    let raise = Color::from_rgb8(0x1f, 0x29, 0x23);
    let text = Color::from_rgb8(0xe7, 0xf0, 0xe9);
    let dim = Color::from_rgb8(0x9c, 0xae, 0xa0);
    // The kit's tables are `#[non_exhaustive]`: set the fields of a sample, field by field.
    // Surfaces and ink the parts draw with.
    let mut materials = Materials::DARK;
    materials.base = base;
    materials.raise = raise;
    materials.tray = Color::from_rgb8(0x0f, 0x14, 0x11);
    materials.status = base;
    materials.t1 = text;
    materials.t2 = dim;
    // The same colours under the names the style helpers (`theme::…`) read.
    let mut tokens = Tokens::dark();
    tokens.panel = raise;
    tokens.workspace = base;
    tokens.text = text;
    tokens.text_dim = dim;
    let mut palette = Palette::dark();
    palette.materials = materials;
    palette.tokens = tokens;
    palette
}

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
        scheme::set(Look::build(
            forest(),
            // Your accent colour. The kit derives the fill of a primary button, the text colour
            // and the focus ring from it, keeping them readable.
            {
                let mut options = Options::default();
                options.accent = Some([0x6c, 0xc4, 0x8a]);
                options
            },
        ));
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
