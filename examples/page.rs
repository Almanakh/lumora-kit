//! A page laid out as on the web: a header, filters, cards and a footer that go into another order as
//! the window gets narrower. Every rule of it has the name it has in a style sheet.
//!
//! ```text
//! cargo run --example page --features flex
//! ```

use iced::widget::{scrollable, text};
use iced::{Color, Element, border};
use lumora_kit::form::Variant;
use lumora_kit::parts::check::check;
use lumora_kit::parts::field::field;
use lumora_kit::parts::flex::{
    Content, Div, Items, Len, Track, auto_fill, block, flex, grid, item, minmax,
};
use lumora_kit::parts::frame::{At, Line};
use lumora_kit::parts::link::link_button;
use lumora_kit::parts::scrollbar;
use lumora_kit::parts::sticky::sticky;
use lumora_kit::parts::word::word;
use lumora_kit::scheme::{self, Look, Options, Palette};
use lumora_kit::standard::scale;
use lumora_kit::{query, theme};

const RULES: [&str; 3] = ["Likes shade", "Little water", "Safe for cats"];

/// A plant: its name, its price, what is said of it, and which of [`RULES`] it follows.
const PLANTS: [(&str, &str, &str, [bool; 3]); 6] = [
    (
        "Fern",
        "$12",
        "Soft leaves, happy in a bathroom.",
        [true, false, true],
    ),
    (
        "Snake plant",
        "$18",
        "Forgives a month without a drop.",
        [true, true, false],
    ),
    (
        "Olive tree",
        "$45",
        "Wants the sunniest window of the house and a deep pot.",
        [false, true, true],
    ),
    (
        "Calathea",
        "$22",
        "Folds its leaves for the night.",
        [true, false, true],
    ),
    (
        "Cactus",
        "$9",
        "Asks for nothing at all.",
        [false, true, true],
    ),
    (
        "Monstera",
        "$34",
        "Grows a metre a year and tells every guest about it.",
        [false, false, false],
    ),
];

#[derive(Debug, Clone)]
pub enum Message {
    Search(String),
    Rule(usize, bool),
    Take,
    Open,
}

#[derive(Default)]
pub struct Page {
    search: String,
    rules: [bool; 3],
    taken: usize,
}

impl Page {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Search(search) => self.search = search,
            Message::Rule(at, on) => {
                if let Some(rule) = self.rules.get_mut(at) {
                    *rule = on;
                }
            }
            Message::Take => self.taken += 1,
            Message::Open => {}
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let page = block([
            flex([self.filters(), self.cards()])
                .column()
                .gap(scale::SPACE_4)
                .padding(scale::SPACE_4)
                .at(query::MD, |main| main.row().gap(scale::SPACE_6)),
            footer(),
        ]);
        // The header stays in view.
        scrollbar::vertical(scrollable(sticky(self.header(), page))).into()
    }

    /// The name, the search and the basket. In a narrow window the search has a line of its own.
    fn header(&self) -> Div<'_, Message> {
        let links = ["Plants", "Pots", "Care"]
            .map(|name| item(link_button(name, scale::TEXT_SM, Message::Open)));
        let basket = match self.taken {
            0 => "Basket".to_owned(),
            taken => format!("Basket · {taken}"),
        };
        flex([
            item(text("Fern & Co").size(scale::TEXT_LG)),
            flex(links)
                .gap(scale::SPACE_3)
                .hide()
                .at(query::SM, Div::show),
            item(field("Find a plant", &self.search).on_input(Message::Search))
                .order(1)
                .basis(Len::Percent(100.0))
                .at(query::SM, |search| {
                    search.order(0).flex(1.0).max_width(360.0)
                }),
            item(word(basket).on_press(Message::Open)).margin_left(Len::Auto),
        ])
        .wrap()
        .align_items(Items::Center)
        .gap(scale::SPACE_3)
        .padding([scale::SPACE_3, scale::SPACE_4])
        .background(theme::panel())
        .side(At::Bottom, 1.0, theme::edge_color())
    }

    /// A line of ticks that wraps, or a column at the left.
    fn filters(&self) -> Div<'_, Message> {
        let rules = RULES.iter().zip(self.rules).enumerate();
        flex(rules.map(|(at, (name, on))| item(check(on, *name, move |on| Message::Rule(at, on)))))
            .wrap()
            .gap(scale::SPACE_3)
            .at(query::MD, |filters| {
                filters
                    .column()
                    .no_wrap()
                    .width(160.0)
                    .shrink(0.0)
                    .align_self(Items::Start)
            })
    }

    /// As many columns as there is room for, each of 180 or more.
    fn cards(&self) -> Div<'_, Message> {
        let search = self.search.to_lowercase();
        let shown = PLANTS.iter().enumerate().filter(|(_, plant)| {
            let fits = |(asked, has): (&bool, &bool)| !asked || *has;
            plant.0.to_lowercase().contains(&search) && self.rules.iter().zip(&plant.3).all(fits)
        });
        grid(shown.map(|(at, plant)| card(at, plant)))
            .columns([auto_fill([minmax(180.0, Track::Fr(1.0))])])
            .gap(scale::SPACE_4)
            .flex(1.0)
    }
}

fn card(
    at: usize,
    (name, price, about, _): &'static (&str, &str, &str, [bool; 3]),
) -> Div<'static, Message> {
    flex([
        block([])
            .aspect_ratio(16.0 / 9.0)
            .background(picture(at))
            .radius(border::top(scale::ROUNDED_LG - 1.0)),
        flex([
            item(text(*name).size(scale::TEXT_BASE)),
            item(text(*price)).color(theme::text_dim()),
        ])
        .justify_content(Content::SpaceBetween)
        .align_items(Items::Baseline)
        .margin(scale::SPACE_3)
        .margin_bottom(0.0),
        item(text(*about))
            .color(theme::text_dim())
            .margin_x(scale::SPACE_3)
            .margin_y(scale::SPACE_1),
        // At the foot of the card, however long the words above are.
        item(
            word("Add")
                .variant(Variant::Secondary)
                .on_press(Message::Take),
        )
        .align_self(Items::Start)
        .margin(scale::SPACE_3)
        .margin_top(Len::Auto),
    ])
    .column()
    .background(theme::panel())
    .border(Line::Solid, 1.0, theme::edge_color())
    .radius(scale::ROUNDED_LG)
}

/// A colour in place of a photograph.
fn picture(at: usize) -> Color {
    theme::series(at).scale_alpha(0.55)
}

fn footer() -> Div<'static, Message> {
    let quiet = |words: &'static str| item(text(words).size(scale::TEXT_SM));
    flex([
        quiet("Fern & Co, 12 Garden Street"),
        quiet("Open every day from 9 to 7"),
    ])
    .wrap()
    .justify_content(Content::SpaceBetween)
    .gap(scale::SPACE_2)
    .padding(scale::SPACE_4)
    .color(theme::text_dim())
}

fn main() -> iced::Result {
    scheme::set(Look::build(Palette::dark(), Options::default()));
    iced::application(Page::new, Page::update, Page::view)
        .title("A page")
        .style(theme::window)
        .window_size((960.0, 640.0))
        .antialiasing(true)
        .run()
}
