//! A window with files: a tree of folders, the way to the open one, pages of a long list, and what a
//! program says meanwhile — a warning in the page, toasts in the corner, a job that goes step by step.
//!
//! ```text
//! cargo run --example files
//! ```
//!
//! Delete a file to see a toast; press Undo on it, or rest the mouse on it and it waits.

use std::time::Duration;

use iced::widget::{Column, column, container, row, space};
use iced::{Alignment, Element, Length};
use lumora_kit::form::Size;
use lumora_kit::icon::Icon;
use lumora_kit::parts::alert::alert;
use lumora_kit::parts::avatar::{self, avatar};
use lumora_kit::parts::breadcrumbs::{breadcrumbs, crumb};
use lumora_kit::parts::island::island_padded;
use lumora_kit::parts::key::key;
use lumora_kit::parts::list_row::list_row;
use lumora_kit::parts::pagination::pagination;
use lumora_kit::parts::progress::progress;
use lumora_kit::parts::skeleton::{self, skeleton};
use lumora_kit::parts::stepper::{step, stepper};
use lumora_kit::parts::toast::{Corner, Toast, toast, toasts};
use lumora_kit::parts::tree::{Node, branch, leaf, tree};
use lumora_kit::parts::word::word;
use lumora_kit::scheme::{self, Look, Options, Palette};
use lumora_kit::standard::scale;
use lumora_kit::state::Tone;
use lumora_kit::theme;

/// A folder: its name, the folder it is in, how many files it has.
const FOLDERS: [(&str, Option<usize>, usize); 7] = [
    ("Archive", None, 12),
    ("Letters", Some(0), 148),
    ("Family", Some(1), 31),
    ("Bank", Some(1), 64),
    ("Drawings", Some(0), 9),
    ("Pictures", None, 640),
    ("Reports", None, 27),
];
const PEOPLE: [&str; 5] = [
    "Ada Lovelace",
    "Grace Hopper",
    "Alan Turing",
    "Edith Clarke",
    "Kay",
];
/// Files on one page.
const PAGE: usize = 6;
const TREE_W: f32 = 176.0;

#[derive(Debug, Clone)]
pub enum Message {
    Open(usize),
    Fold(usize),
    Page(usize),
    Delete(usize),
    Undo,
    Gone(u64),
    Hide,
    Step(usize),
}

pub struct Files {
    open: usize,
    unfolded: [bool; FOLDERS.len()],
    page: usize,
    warned: bool,
    /// The step of the copy under way.
    step: usize,
    said: Vec<Toast<Message>>,
    /// The key of the next toast.
    next: u64,
}

#[allow(
    clippy::new_without_default,
    reason = "it also sets the look of the window"
)]
impl Files {
    pub fn new() -> Self {
        scheme::set(Look::build(Palette::dark(), Options::default()));
        let mut unfolded = [false; FOLDERS.len()];
        (unfolded[0], unfolded[1]) = (true, true);
        let mut files = Self {
            open: 2,
            unfolded,
            page: 2,
            warned: true,
            step: 1,
            said: Vec::new(),
            next: 0,
        };
        let sent = |key| {
            toast(key, "The report is sent")
                .tone(Tone::Live)
                .lasts(Duration::from_secs(6))
        };
        files.say(sent);
        files.update(Message::Delete(0));
        files
    }

    fn say(&mut self, make: impl FnOnce(u64) -> Toast<Message>) {
        self.said.push(make(self.next));
        self.next += 1;
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Open(folder) => (self.open, self.page) = (folder, 0),
            Message::Fold(folder) => self.unfolded[folder] = !self.unfolded[folder],
            Message::Page(page) => self.page = page,
            Message::Delete(_) => self.say(|key| {
                toast(key, "A file is deleted")
                    .body("It stays in the bin for a month.")
                    .action("Undo", Message::Undo)
            }),
            Message::Undo => self.say(|key| toast(key, "The file is back").icon(Icon::DONE)),
            // The toasts go by themselves; the list is the program's.
            Message::Gone(key) => self.said.retain(|toast| toast.key() != key),
            Message::Hide => self.warned = false,
            Message::Step(step) => self.step = step,
        }
    }

    /// The folders inside `parent`, the open ones with theirs.
    fn folders(
        unfolded: [bool; FOLDERS.len()],
        open: usize,
        parent: Option<usize>,
    ) -> Vec<Node<'static, Message>> {
        let inside = |of: usize| FOLDERS.iter().any(|folder| folder.1 == Some(of));
        let here = (0..FOLDERS.len()).filter(|at| FOLDERS[*at].1 == parent);
        here.map(|at| {
            let row = list_row(FOLDERS[at].0)
                .note(FOLDERS[at].2.to_string())
                .checked(at == open)
                .on_press(Message::Open(at));
            if inside(at) {
                let rows = move || Self::folders(unfolded, open, Some(at));
                branch(row, unfolded[at], Message::Fold(at), rows)
            } else {
                leaf(row)
            }
        })
        .collect()
    }

    /// The way to the open folder.
    fn way(&self) -> Element<'_, Message> {
        let above = std::iter::successors(Some(self.open), |at| FOLDERS[*at].1);
        let mut way: Vec<_> = above
            .map(|at| crumb(FOLDERS[at].0).on_press(Message::Open(at)))
            .collect();
        way.push(crumb("Files").icon(Icon::STAR).on_press(Message::Open(0)));
        way.reverse();
        breadcrumbs(way).most(3).into()
    }

    fn rows(&self) -> Element<'_, Message> {
        let (name, _, count) = FOLDERS[self.open];
        let first = self.page * PAGE;
        let rows = (first..count.min(first + PAGE)).map(|at| {
            let bin = key(Icon::CLOSE)
                .size(Size::Sm)
                .name("Delete")
                .on_press(Message::Delete(at));
            list_row(format!("{name} {}.pdf", at + 1))
                .note(format!("{} KB", 40 + at * 37 % 900))
                .trailing(bin)
                .on_press(Message::Page(self.page))
                .into()
        });
        Column::with_children(rows).into()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let folders = tree(Self::folders(self.unfolded, self.open, None)).name("Folders");
        // What is still on its way: the picture and the words of a file that is being read.
        let coming = row![
            skeleton(scale::SPACE_8, scale::SPACE_8).radius(scale::ROUNDED_MD),
            skeleton::lines(2)
        ]
        .spacing(scale::SPACE_2);
        let side = column![folders, space().height(Length::Fill), coming];

        let head = row![
            self.way(),
            space().width(Length::Fill),
            avatar::group(PEOPLE.map(avatar), 3),
        ]
        .align_y(Alignment::Center);
        let mut page = column![head].spacing(scale::SPACE_3);
        if self.warned {
            let warning = alert("The disk is almost full")
                .tone(Tone::Warning)
                .body("2 GB of 256 are left. New pictures will not be saved.")
                .action(word("Free some room").on_press(Message::Hide))
                .on_close("Dismiss", Message::Hide);
            page = page.push(warning);
        }
        let pages = FOLDERS[self.open].2.div_ceil(PAGE);
        let pages = container(pagination(self.page, pages, Message::Page)).center_x(Length::Fill);
        let steps = stepper(
            [
                step("Copy").on_press(Message::Step(0)),
                step("Check").on_press(Message::Step(1)),
                step("Report").on_press(Message::Step(2)),
            ],
            self.step,
        );
        let page = page
            .push(steps.name("Copy to the other disk"))
            .push(progress(None).name("Checking"))
            .push(self.rows())
            .push(pages);

        let panels = row![
            container(island_padded(side, false, scale::SPACE_3)).width(TREE_W),
            island_padded(page, false, scale::SPACE_4),
        ]
        .spacing(scale::SPACE_2)
        .padding(scale::SPACE_2);
        toasts(panels, self.said.iter().cloned(), Message::Gone)
            .corner(Corner::BottomRight)
            .into()
    }
}

fn main() -> iced::Result {
    iced::application(Files::new, Files::update, Files::view)
        .title("Files")
        .theme(|_: &Files| iced::Theme::Dark)
        .style(theme::window)
        .window_size((720.0, 560.0))
        .antialiasing(true)
        .run()
}
