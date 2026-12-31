//! The keys of a tree: it is one stop of Tab, and the arrows go over its rows.
//!
//! | Key | What it does |
//! |---|---|
//! | ↑, ↓ | the row above and the one below |
//! | Home, End | the first row and the last |
//! | → | opens a shut branch; in an open one goes to its first row |
//! | ← | shuts an open branch; from a row goes to the branch it is in |
//! | Enter, Space | presses the row; opens and shuts a branch with no press of its own |
//!
//! A button at the end of a row stays a stop of its own.

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::operation::Focusable;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Length, Rectangle, Size, Vector, touch};

use crate::focus::{self, Hears, Walk};
use crate::parts::list_row::row;

/// A row of the tree, for the keys.
pub(super) struct Line<M> {
    pub checked: bool,
    /// What Enter says, when the row has a press of its own.
    pub press: Option<M>,
    pub branch: Option<Branch<M>>,
}

/// What a row opens into.
pub(super) struct Branch<M> {
    pub open: bool,
    pub toggle: M,
    /// The rows seen under it.
    pub rows: Vec<Line<M>>,
}

/// `content` lays out `rows` as [`super::rows`] does.
pub(super) fn keyed<'a, M: Clone + 'a>(
    content: Element<'a, M>,
    rows: Vec<Line<M>>,
) -> Element<'a, M> {
    Element::new(Keyed { content, rows })
}

struct Keyed<'a, M> {
    content: Element<'a, M>,
    rows: Vec<Line<M>>,
}

/// Where a row is: its number in its branch, after those of the branches around it. It stays the same
/// while a branch above opens and shuts.
type Path = Vec<usize>;

#[derive(Debug, Default)]
struct State {
    stop: focus::State,
    /// The row the keys stand at, once they or the mouse have been in the tree.
    at: Option<Path>,
    /// The chosen row, as it was last seen.
    checked: Option<Path>,
}

/// What a key does in the tree.
enum Does<M> {
    Goes(Path),
    Says(M),
    /// There is nowhere to go: the key is still the tree's.
    Stays,
}

impl<M> Line<M> {
    /// The rows seen under it.
    fn rows(&self) -> &[Self] {
        match &self.branch {
            Some(branch) if branch.open => &branch.rows,
            _ => &[],
        }
    }
}

/// Every row that is seen, from the top.
fn seen<M>(rows: &[Line<M>]) -> Vec<(Path, &Line<M>)> {
    fn add<'l, M>(rows: &'l [Line<M>], around: &[usize], all: &mut Vec<(Path, &'l Line<M>)>) {
        for (at, line) in rows.iter().enumerate() {
            let path = [around, &[at]].concat();
            all.push((path.clone(), line));
            add(line.rows(), &path, all);
        }
    }
    let mut all = Vec::new();
    add(rows, &[], &mut all);
    all
}

/// Where the row at `path` is, in the layout of `rows`.
fn place<M>(layout: Layout<'_>, rows: &[Line<M>], path: &[usize]) -> Option<Rectangle> {
    let (at, inside) = path.split_first()?;
    let (node, line) = (layout.children().nth(*at)?, rows.get(*at)?);
    // A branch is its row and what is under it.
    match &line.branch {
        None => Some(node.bounds()),
        Some(_) if inside.is_empty() => Some(node.children().next()?.bounds()),
        Some(branch) => place(node.children().nth(1)?, &branch.rows, inside),
    }
}

impl<M: Clone> Keyed<'_, M> {
    fn checked(&self) -> Option<Path> {
        let mut rows = seen(&self.rows).into_iter();
        rows.find(|(_, line)| line.checked).map(|(path, _)| path)
    }

    /// The row the keys stand at: the one they were at, the chosen one or the first. When the branch
    /// around it has shut that is the branch, and when it is gone the one in its place.
    fn stands(&self, state: &State) -> Path {
        let kept = state.at.as_deref().or(state.checked.as_deref());
        let (mut rows, mut path) = (self.rows.as_slice(), Path::new());
        for at in kept.unwrap_or(&[0]) {
            let Some(last) = rows.len().checked_sub(1) else {
                break;
            };
            let at = (*at).min(last);
            path.push(at);
            rows = rows[at].rows();
        }
        path
    }

    /// What `key` does at the row `path`; `None` when it is not a key of the tree.
    fn does(&self, key: Named, path: &[usize]) -> Option<Does<M>> {
        let all = seen(&self.rows);
        let at = all.iter().position(|(one, _)| one == path)?;
        let line = all[at].1;
        let goes = |to: Option<usize>| match to.and_then(|to| all.get(to)) {
            Some((path, _)) => Does::Goes(path.clone()),
            None => Does::Stays,
        };
        Some(match (key, &line.branch) {
            (Named::ArrowUp, _) => goes(at.checked_sub(1)),
            (Named::ArrowDown, _) => goes(Some(at + 1)),
            (Named::Home, _) => goes(Some(0)),
            (Named::End, _) => goes(all.len().checked_sub(1)),
            (Named::ArrowRight, Some(branch)) if !branch.open => Does::Says(branch.toggle.clone()),
            (Named::ArrowRight, _) if !line.rows().is_empty() => goes(Some(at + 1)),
            (Named::ArrowLeft, Some(branch)) if branch.open => Does::Says(branch.toggle.clone()),
            (Named::ArrowLeft, _) if path.len() > 1 => Does::Goes(path[..path.len() - 1].to_vec()),
            (Named::ArrowRight | Named::ArrowLeft, _) => Does::Stays,
            (Named::Enter, branch) => {
                let own = line.press.as_ref();
                Does::Says(
                    own.or(branch.as_ref().map(|branch| &branch.toggle))?
                        .clone(),
                )
            }
            _ => return None,
        })
    }
}

impl<M: Clone> Widget<M, iced::Theme, iced::Renderer> for Keyed<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            checked: self.checked(),
            ..State::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
        let state = tree.state.downcast_mut::<State>();
        let checked = self.checked();
        if state.checked != checked {
            state.checked = checked;
            // Tab comes to what the application has chosen meanwhile; under the hands nothing jumps.
            if !state.stop.ring() {
                state.at = None;
            }
        }
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        (self.content.as_widget_mut()).layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State>();
        // The stop is where its row is: a list scrolls to it, and not to the whole tree.
        if let Some(place) = place(layout, &self.rows, &self.stands(state)) {
            operation.focusable(None, place, &mut state.stop);
        }
        let mut inside = Walk(operation, Hears::Loud);
        (self.content.as_widget_mut()).operate(
            &mut tree.children[0],
            layout,
            renderer,
            &mut inside,
        );
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(key),
                modifiers,
                repeat,
                ..
            }) if state.stop.ring() && modifiers.is_empty() => {
                if let Some(does) = self.does(*key, &self.stands(state)) {
                    match does {
                        Does::Goes(path) => {
                            state.at = Some(path);
                            shell.request_redraw();
                        }
                        // A branch does not open and shut while its key is held.
                        Does::Says(message) if !repeat => shell.publish(message),
                        Does::Says(_) | Does::Stays => {}
                    }
                    shell.capture_event();
                    return;
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                let rows = seen(&self.rows);
                let under = rows.into_iter().map(|(path, _)| path).find(|path| {
                    place(layout, &self.rows, path).is_some_and(|row| cursor.is_over(row))
                });
                if under.is_some() {
                    state.at = under;
                } else if state.stop.ring() {
                    state.stop.unfocus();
                }
                shell.request_redraw();
            }
            _ => {}
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        let state = tree.state.downcast_ref::<State>();
        if state.stop.ring()
            && let Some(place) = place(layout, &self.rows, &self.stands(state))
        {
            row::ring(renderer, place);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, iced::Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
