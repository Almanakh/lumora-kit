//! A page to be read: a story in columns with its words broken at the ends of the lines, a row of places that
//! stops at each of them, and a note whose box lights up while it is written.
//!
//! ```text
//! cargo run --example reading
//! cargo run --example gallery -- --shot r.png reading     # two widths, no window
//! ```

use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{Column, Row, column, container, row, scrollable, space};
use iced::{Color, Element, Length, Size, color};
use lumora_kit::focus::keyboard;
use lumora_kit::form::Variant;
use lumora_kit::gradient::{Toward, linear};
use lumora_kit::parts::columns::columns;
use lumora_kit::parts::field::field;
use lumora_kit::parts::frame::{Line, frame};
use lumora_kit::parts::prose::{Level, article, caption, heading, list, paragraph};
use lumora_kit::parts::scrollbar::{self, Snap};
use lumora_kit::parts::word::word;
use lumora_kit::scheme::{self, Look, Options};
use lumora_kit::standard::scale;
use lumora_kit::theme;
use lumora_kit::themes::Theme;

/// The window.
pub const WINDOW: Size = Size::new(720.0, 600.0);

/// The sky over a place and the water under it.
#[allow(
    clippy::disallowed_methods,
    reason = "they are pictures, not colours of the window"
)]
const PLACES: [(&str, [Color; 2]); 6] = [
    ("The pier at six", [color!(0x3b4a63), color!(0xc98f6b)]),
    ("Gull rock", [color!(0x6f8ea6), color!(0xd9e0e2)]),
    ("The lighthouse", [color!(0x1f2c40), color!(0x56708c)]),
    ("Low tide", [color!(0x8fa3a8), color!(0xcdbfa5)]),
    ("The north bay", [color!(0x2b4450), color!(0x7fa6a4)]),
    ("Last boat home", [color!(0x2a2a3f), color!(0x94707b)]),
];

const MORNING: &str = "Before sunrise the harbour belongs to the fishermen. They untangle yesterday's \
    nets under a single lantern, speaking quietly, while the water underneath them slowly changes from \
    black to silver. Somewhere beyond the breakwater an engine hesitates, coughs and finally settles into \
    its comfortable morning rhythm.";
const WINTER: &str = "Visitors usually come in summer, when the restaurants have tables outside. \
    Winter is different. Half of the windows are shuttered, the timetable shrinks to three departures, \
    and everybody remembers everybody else's name. The bakery opens nevertheless, and whoever arrives \
    first receives yesterday's newspaper together with something warm.";

#[derive(Debug, Clone)]
pub enum Message {
    Note(String),
    Send,
}

#[derive(Default)]
pub struct Page {
    note: String,
    sent: usize,
}

impl Page {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Note(note) => self.note = note,
            Message::Send => {
                self.note.clear();
                self.sent += 1;
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let page = column![places(), story(), self.letter()].spacing(scale::SPACE_6);
        let page = container(page).padding(scale::SPACE_6).width(Length::Fill);
        keyboard(scrollbar::vertical(scrollable(page).height(Length::Fill)))
    }

    /// The box is lit, not the field alone: the key belongs to the same note.
    fn letter(&self) -> Element<'_, Message> {
        let written = !self.note.trim().is_empty();
        let send = word("Send").variant(Variant::Primary);
        let said = match self.sent {
            0 => "It goes to the keeper of the lighthouse.".to_owned(),
            1 => "One note is on its way.".to_owned(),
            many => format!("{many} notes are on their way."),
        };
        let line = row![
            field("Leave a note", &self.note)
                .on_input(Message::Note)
                .on_submit_maybe(written.then_some(Message::Send)),
            send.on_press_maybe(written.then_some(Message::Send)),
        ];
        let note = column![line.spacing(scale::SPACE_2), caption(said)];
        frame(note.spacing(scale::SPACE_2))
            .padding(scale::SPACE_3)
            .radius(scale::ROUNDED_LG)
            .background(theme::panel())
            .border(Line::Solid, 1.0, theme::edge_color())
            .focus_within(|it| it.border(Line::Solid, 1.0, theme::accent()))
            .into()
    }
}

fn places<'a>() -> Element<'a, Message> {
    let card = |(name, [sky, water]): (&'static str, [Color; 2])| {
        let view = linear(Toward::Bottom, [sky, water]);
        let view = view.behind(space().width(200.0).height(112.0));
        column![view.radius(scale::ROUNDED_LG), caption(name)]
            .spacing(scale::SPACE_1)
            .padding(iced::Padding::ZERO.right(scale::SPACE_3))
            .into()
    };
    // The room belongs to the card before it: the next one begins where the view does.
    let cards = Row::with_children(PLACES.map(card));
    let along = Direction::Horizontal(Scrollbar::new());
    scrollbar::both(scrollable(cards).direction(along).width(Length::Fill))
        .snap(Snap::Start)
        .into()
}

fn story<'a>() -> Element<'a, Message> {
    let text = |words: &'static str| paragraph(words).hyphens(places_of);
    let blocks = [
        text(MORNING).into(),
        heading(Level::Three, "In winter").into(),
        text(WINTER).into(),
        list([
            "Boats at 9, 13 and 17",
            "Bread from seven",
            "Tea until it is gone",
        ])
        .into(),
    ];
    let head = article([heading(Level::One, "The harbour").into()]);
    let story = columns(blocks).width(190.0).gap(scale::SPACE_6);
    Column::new()
        .push(head)
        .push(story.rule(1.0, theme::edge_color()))
        .spacing(scale::SPACE_3)
        .into()
}

/// Where a word may be broken, by one rule that is good for most English words: between two consonants with a
/// vowel on each side, `win-ter`. A program takes a crate with the rules of its language here.
fn places_of(word: &str) -> Vec<usize> {
    let vowel = |at: usize| {
        word.as_bytes()
            .get(at)
            .is_some_and(|sign| b"aeiouy".contains(sign))
    };
    let plain = |at: usize| word.as_bytes().get(at).is_some_and(u8::is_ascii_lowercase);
    // Two letters that are one sound stay together.
    let one =
        |at: usize| ["th", "sh", "ch", "ck", "ng", "gh", "ph", "wh"].contains(&&word[at - 1..=at]);
    if !word.is_ascii() {
        return Vec::new();
    }
    (2..word.len())
        .filter(|at| vowel(at - 2) && plain(at - 1) && !vowel(at - 1))
        .filter(|at| plain(*at) && !vowel(*at) && vowel(at + 1) && !one(*at))
        .collect()
}

fn main() -> iced::Result {
    scheme::set(Look::build(Theme::Harbor.palette(), Options::default()));
    lumora_kit::glide::allow(true);
    iced::application(Page::default, Page::update, Page::view)
        .title("The harbour")
        .style(theme::window)
        .window_size(WINDOW)
        .antialiasing(true)
        .run()
}
