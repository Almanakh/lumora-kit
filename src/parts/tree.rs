//! A tree: rows that open into more rows, such as folders with files.
//!
//! ```ignore
//! tree([
//!     branch(list_row("Papers"), self.open(PAPERS), Message::Toggle(PAPERS), || {
//!         vec![leaf(list_row("Letter.txt").on_press(Message::Open(LETTER)))]
//!     }),
//!     leaf(list_row("Notes.txt").on_press(Message::Open(NOTES))),
//! ])
//! ```
//!
//! A row is a [`list_row`](super::list_row) with everything it takes: an icon, a note, a button at its
//! end, the chosen one. The arrow opens a branch; so does a press on the row, unless the row has a press
//! of its own.
//!
//! **What is open is the application's**, as for a [`fold`]: it is kept where the things
//! themselves are. The rows of a shut branch are not built, so a deep tree costs as much as is seen of
//! it. A branch with thousands of rows is for [`lazy_list`](crate::lazy_list).
//!
//! With the [keyboard](crate::focus::keyboard) on it is one stop of Tab: ↑ and ↓ go over the rows, →
//! opens a branch and ← shuts it, Enter presses the row.

use iced::widget::{Column, row, space};
use iced::{Alignment, Element};

use crate::meaning::{Meaning, Role, meant};
use crate::parts::list_row::ListRow;
use crate::parts::{chevron, fold, link};
use crate::standard::{self, scale};
use crate::theme;

mod keys;

/// How much further right each level begins: the arrow of a row stands under the words of its branch.
const LEVEL: f32 = chevron::CELL;

/// A row of a tree with what is under it: a [`leaf`] or a [`branch`].
#[must_use]
pub struct Node<'a, M> {
    row: ListRow<'a, M>,
    under: Option<Under<'a, M>>,
}

/// What a branch opens into.
struct Under<'a, M> {
    open: bool,
    on_toggle: M,
    rows: Box<dyn FnOnce() -> Vec<Node<'a, M>> + 'a>,
}

/// A row with nothing under it.
pub fn leaf<M>(row: ListRow<'_, M>) -> Node<'_, M> {
    Node { row, under: None }
}

/// A row that opens into `rows`. They are asked for only while it is `open`; `on_toggle` asks the
/// application to open or shut it.
pub fn branch<'a, M>(
    row: ListRow<'a, M>,
    open: bool,
    on_toggle: M,
    rows: impl FnOnce() -> Vec<Node<'a, M>> + 'a,
) -> Node<'a, M> {
    let rows = Box::new(rows);
    let under = Under {
        open,
        on_toggle,
        rows,
    };
    Node {
        row,
        under: Some(under),
    }
}

/// A tree; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct Tree<'a, M> {
    nodes: Vec<Node<'a, M>>,
    name: String,
}

/// The tree of `nodes`.
#[doc(alias("treeview", "outline"))]
pub fn tree<'a, M>(nodes: impl IntoIterator<Item = Node<'a, M>>) -> Tree<'a, M> {
    Tree {
        nodes: nodes.into_iter().collect(),
        name: "Tree".to_owned(),
    }
}

impl<M> Tree<'_, M> {
    /// What it is a tree of, in the language of the application.
    pub fn name(self, name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..self
        }
    }
}

impl<'a, M: Clone + 'a> From<Tree<'a, M>> for Element<'a, M> {
    fn from(part: Tree<'a, M>) -> Self {
        let (content, lines) = rows(part.nodes, 0);
        meant(
            keys::keyed(content, lines),
            Meaning::new(Role::Tree, part.name),
        )
    }
}

/// The rows of one level, `depth` levels in, and what the keys do with them.
fn rows<'a, M: Clone + 'a>(
    nodes: Vec<Node<'a, M>>,
    depth: u16,
) -> (Element<'a, M>, Vec<keys::Line<M>>) {
    let (rows, lines): (Vec<_>, Vec<_>) = nodes.into_iter().map(|node| node.view(depth)).unzip();
    let gap = standard::LIST_ROW.live().gap;
    (Column::with_children(rows).spacing(gap).into(), lines)
}

impl<'a, M: Clone + 'a> Node<'a, M> {
    fn view(self, depth: u16) -> (Element<'a, M>, keys::Line<M>) {
        let Self { row, under } = self;
        let mut line = keys::Line {
            checked: row.is_checked(),
            press: row.press().cloned(),
            branch: None,
        };
        let mut meaning = Meaning::new(Role::TreeItem, row.words()).selected(line.checked);
        // A row without an arrow has its room: the words of one level stand under each other.
        let indent = scale::SPACE_1 + f32::from(depth) * LEVEL;
        let lead = |arrow: Element<'a, M>| {
            row![space().width(indent), arrow, space().width(scale::SPACE_1)]
                .align_y(Alignment::Center)
        };
        let Some(under) = under else {
            let empty = space().width(chevron::CELL).into();
            return (row.lead(lead(empty), meaning).into(), line);
        };
        meaning = meaning.expanded(under.open);
        let arrow = chevron::turning(
            under.open,
            chevron::CELL,
            theme::text_faint(),
            theme::text_dim(),
        );
        let row = if line.press.is_none() {
            row.lead(lead(arrow), meaning)
                .on_press(under.on_toggle.clone())
        } else {
            let plate = || theme::control_hover_on_row(theme::text_dim());
            let key = link::bare_button_on_row(arrow, under.on_toggle.clone(), plate);
            row.lead(lead(key), meaning)
        };
        let (body, inside) = if under.open {
            rows((under.rows)(), depth + 1)
        } else {
            (space().into(), Vec::new())
        };
        line.branch = Some(keys::Branch {
            open: under.open,
            toggle: under.on_toggle,
            rows: inside,
        });
        let gap = standard::LIST_ROW.live().gap;
        (fold::under(row, body, under.open).gap(gap).into(), line)
    }
}

#[cfg(test)]
mod tests;
