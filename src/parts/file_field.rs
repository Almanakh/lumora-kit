//! A field of a file (`<input type="file">`): a key that asks for one, the names of what is chosen
//! beside it, and a place for files dragged from another program.
//!
//! ```ignore
//! file_field("Choose a file", &self.files)
//!     .placeholder("No file chosen")
//!     .accept(&["png", "jpg"])
//!     .on_browse(Message::Browse)
//!     .on_drop(Message::File)
//!     .clear(Message::NoFile)
//! ```
//!
//! | Web | Kit |
//! |---|---|
//! | `<input type="file">` | [`file_field`] |
//! | the window of the system it opens | the application's, on [`FileField::on_browse`] |
//! | `accept` | [`FileField::accept`], for what is dropped |
//! | `multiple` | [`FileField::multiple`], for what is dropped |
//! | `::file-selector-button` | the key, a [`word`] |
//! | `dragenter`, `dragleave`, `drop` of files on any element | [`file_drop`] |
//!
//! The system tells a window that files are over it, but not where: a place lights up while they are
//! anywhere over the window, and takes them wherever they are let go. One place in a window at a
//! time asks for files; of two the first takes them.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::widget::{Row, container, space};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse, window};

use super::drop_place::drop_place;
use super::field::{CLEAR_HIT, inner_key, with_hint};
use super::word::word;
use crate::icon::Icon;
use crate::meaning::{Meaning, Role, meant};
use crate::standard::{self, Radius, scale};
use crate::{text, theme};

/// Between the key and the names.
const GAP: f32 = scale::SPACE_2;

/// A field of a file; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct FileField<'a, M> {
    label: Cow<'a, str>,
    names: Vec<String>,
    placeholder: Cow<'a, str>,
    name: Cow<'a, str>,
    hint: Option<Cow<'a, str>>,
    invalid: bool,
    accept: &'a [&'a str],
    multiple: bool,
    on_browse: Option<M>,
    on_drop: Option<Box<dyn Fn(PathBuf) -> M + 'a>>,
    clear: Option<M>,
    width: Length,
    disabled: bool,
}

/// A field with `label` on its key and the names of `files`.
#[doc(alias("input type=file", "upload", "dropzone"))]
pub fn file_field<'a, M>(
    label: impl Into<Cow<'a, str>>,
    files: impl IntoIterator<Item = impl AsRef<Path>>,
) -> FileField<'a, M> {
    let name = |file: &Path| {
        let name = file.file_name().unwrap_or(file.as_os_str());
        name.to_string_lossy().into_owned()
    };
    FileField {
        label: label.into(),
        names: files.into_iter().map(|file| name(file.as_ref())).collect(),
        placeholder: Cow::Borrowed(""),
        name: Cow::Borrowed(""),
        hint: None,
        invalid: false,
        accept: &[],
        multiple: false,
        on_browse: None,
        on_drop: None,
        clear: None,
        width: Length::Fill,
        disabled: false,
    }
}

impl<'a, M> FileField<'a, M> {
    /// The key was pressed: the application opens the window of the system to choose a file.
    pub fn on_browse(mut self, message: M) -> Self {
        self.on_browse = Some(message);
        self
    }

    /// A file was dropped on the window, once for each: the field takes it. Without it files are not
    /// taken.
    pub fn on_drop(mut self, message: impl Fn(PathBuf) -> M + 'a) -> Self {
        self.on_drop = Some(Box::new(message));
        self
    }

    /// The endings of the files that may be dropped, without a dot and in small letters; all by
    /// default. The others are left to the window.
    pub fn accept(mut self, endings: &'a [&'a str]) -> Self {
        self.accept = endings;
        self
    }

    /// Several files may be dropped at once; otherwise the first of them is taken.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// A key after the names that takes the files away; it is there while there are any.
    pub fn clear(mut self, message: M) -> Self {
        self.clear = Some(message);
        self
    }

    /// The quiet words in place of the names while there is no file.
    pub fn placeholder(mut self, words: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = words.into();
        self
    }

    /// What the file is ("Picture"), for a reader of the window.
    pub fn name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// Words under the field; with [`invalid`](Self::invalid) they say what is wrong.
    pub fn hint(mut self, words: impl Into<Cow<'a, str>>) -> Self {
        self.hint = Some(words.into());
        self
    }

    /// The file cannot be accepted (`:user-invalid`).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// The width of the field with its key; it fills its room by default.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Switched off (`disabled`): it shows the names and takes nothing.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<'a, M: Clone + 'a> From<FileField<'a, M>> for Element<'a, M> {
    fn from(part: FileField<'a, M>) -> Self {
        let live = !part.disabled;
        let names = part.names.join(", ");
        let words = if names.is_empty() {
            part.placeholder.into_owned()
        } else {
            names.clone()
        };
        let ink = match (names.is_empty() || !live, part.invalid) {
            (_, true) => theme::danger_words(),
            (true, _) => theme::text_dim(),
            _ => theme::text(),
        };
        let key = meant(
            word(part.label).on_press_maybe(part.on_browse.filter(|_| live)),
            Meaning::new(Role::Button, part.name.as_ref())
                .value(names.clone())
                .disabled(!live)
                .invalid(part.invalid),
        );
        // The end of a name tells files apart, and its ending says what it is: it is cut in the middle.
        let words = text::label(words, standard::text(scale::TEXT_SM))
            .middle()
            .color(ink);
        // With a width to fill the cross stands at its end, as in any field.
        let room = match part.width {
            Length::Shrink => Length::Shrink,
            _ => Length::Fill,
        };
        let mut line = Row::new()
            .push(key)
            .push(container(words).width(room))
            .spacing(GAP)
            .align_y(iced::Alignment::Center)
            .width(part.width);
        if let Some(message) = part.clear.filter(|_| live && !names.is_empty()) {
            line = line.push(inner_key(Icon::CLOSE, message, false));
        } else {
            // The room of the key is there without it: the names do not jump when it comes.
            line = line.push(space().width(CLEAR_HIT));
        }
        let line: Element<'a, M> = match part.on_drop.filter(|_| live) {
            Some(on_drop) => FileDrop {
                content: line.into(),
                on_drop,
                accept: part.accept,
                multiple: part.multiple,
                radius: Radius::Control.live(),
            }
            .into(),
            None => line.into(),
        };
        with_hint(line, part.hint, part.invalid, part.width)
    }
}

/// `content` as a place for files dragged from another program. Becomes an element with `into()`.
#[must_use]
pub struct FileDrop<'a, M> {
    content: Element<'a, M>,
    on_drop: Box<dyn Fn(PathBuf) -> M + 'a>,
    accept: &'a [&'a str],
    multiple: bool,
    radius: f32,
}

/// `content` that takes files dragged from another program: it is lit while they are over the window,
/// and `on_drop` is said once for each that is let go.
pub fn file_drop<'a, M>(
    content: impl Into<Element<'a, M>>,
    on_drop: impl Fn(PathBuf) -> M + 'a,
) -> FileDrop<'a, M> {
    FileDrop {
        content: content.into(),
        on_drop: Box::new(on_drop),
        accept: &[],
        multiple: false,
        radius: 0.0,
    }
}

impl<'a, M> FileDrop<'a, M> {
    /// The endings of the files it takes, without a dot and in small letters; all by default.
    pub fn accept(mut self, endings: &'a [&'a str]) -> Self {
        self.accept = endings;
        self
    }

    /// Several files may be dropped at once; otherwise the first of them is taken.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// The corners of the outline: those of the content.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

impl<'a, M: 'a> From<FileDrop<'a, M>> for Element<'a, M> {
    fn from(part: FileDrop<'a, M>) -> Self {
        let room = space().width(Length::Fill).height(Length::Fill);
        let mark = drop_place(room).hot(true).radius(part.radius).into();
        Element::new(Placed { part, mark })
    }
}

struct Placed<'a, M> {
    part: FileDrop<'a, M>,
    /// The outline over the content while files are over the window.
    mark: Element<'a, M>,
}

/// What is dragged over the window.
#[derive(Default)]
struct State {
    /// Files the place takes are over the window.
    over: bool,
    /// One of them was let go and taken.
    took: bool,
}

impl<M> Placed<'_, M> {
    fn takes(&self, file: &Path) -> bool {
        let ending = file.extension().map(|ending| ending.to_string_lossy());
        self.part.accept.is_empty()
            || ending.is_some_and(|ending| {
                (self.part.accept.iter()).any(|accepted| accepted.eq_ignore_ascii_case(&ending))
            })
    }

    /// The place's own part in `event`; `true` for one that is taken.
    fn hear(&self, state: &mut State, event: &window::Event, shell: &mut Shell<'_, M>) -> bool {
        let was = state.over;
        let taken = match event {
            window::Event::FileHovered(file) => {
                state.over |= self.takes(file);
                state.took = false;
                false
            }
            window::Event::FileDropped(file) => {
                state.over = false;
                let takes = self.takes(file) && (self.part.multiple || !state.took);
                if takes {
                    state.took = true;
                    shell.publish((self.part.on_drop)(file.clone()));
                }
                takes
            }
            window::Event::FilesHoveredLeft => {
                state.over = false;
                false
            }
            _ => return false,
        };
        if state.over != was {
            shell.request_redraw();
        }
        taken
    }
}

impl<M> Widget<M, Theme, Renderer> for Placed<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.part.content), Tree::new(&self.mark)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.part.content, &self.mark]);
    }

    fn size(&self) -> Size<Length> {
        self.part.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.part.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content =
            (self.part.content.as_widget_mut()).layout(&mut tree.children[0], renderer, limits);
        let size = content.size();
        let mark = self.mark.as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &layout::Limits::new(size, size),
        );
        layout::Node::with_children(size, vec![content, mark])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(content) = layout.children().next() {
            (self.part.content.as_widget_mut()).operate(
                &mut tree.children[0],
                content,
                renderer,
                operation,
            );
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        if let Event::Window(event) = event
            && !shell.is_event_captured()
            && self.hear(tree.state.downcast_mut(), event, shell)
        {
            shell.capture_event();
            return;
        }
        if let Some(content) = layout.children().next() {
            self.part.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                content,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        (layout.children().next()).map_or(mouse::Interaction::None, |content| {
            self.part.content.as_widget().mouse_interaction(
                &tree.children[0],
                content,
                cursor,
                viewport,
                renderer,
            )
        })
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let lit = tree.state.downcast_ref::<State>().over;
        let views = [&self.part.content, &self.mark];
        for ((view, tree), layout) in (views.into_iter().zip(&tree.children))
            .zip(layout.children())
            .take(if lit { 2 } else { 1 })
        {
            view.as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        self.part.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.children().next()?,
            renderer,
            viewport,
            translation,
        )
    }
}

#[cfg(test)]
mod tests {
    use iced::Point;

    use super::*;
    use crate::testing::touch::{Step, live, moved, press, release};

    const ROOM: Size = Size::new(320.0, 80.0);
    const KEY: Point = Point::new(20.0, 12.0);

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Browse,
        File(PathBuf),
        Nothing,
    }

    type Fielded = FileField<'static, Msg>;

    fn says(files: &[&str], change: fn(Fielded) -> Fielded, steps: &[Step]) -> Vec<Msg> {
        live(
            &mut (),
            |()| {
                change(
                    file_field("Choose", files)
                        .on_browse(Msg::Browse)
                        .on_drop(Msg::File)
                        .clear(Msg::Nothing),
                )
                .into()
            },
            |(), _| {},
            ROOM,
            steps,
        )
    }

    fn click(at: Point) -> [Step; 3] {
        [moved(at), press(at), release(at)]
    }

    fn dragged(files: &[&str], end: fn(PathBuf) -> window::Event) -> Vec<Step> {
        let over = files
            .iter()
            .map(|file| window::Event::FileHovered(file.into()));
        let gone = files.iter().map(|file| end(file.into()));
        (over.chain(gone))
            .map(|event| (Event::Window(event), KEY))
            .collect()
    }

    fn file(name: &str) -> Msg {
        Msg::File(name.into())
    }

    #[test]
    fn the_key_asks_and_the_cross_takes_away() {
        let cross = Point::new(ROOM.width - CLEAR_HIT / 2.0, 12.0);
        let mut steps = click(KEY).to_vec();
        steps.extend(click(cross));
        assert_eq!(
            says(&["/a/b.png"], |part| part, &steps),
            [Msg::Browse, Msg::Nothing]
        );
        // With no file there is nothing to take away.
        assert_eq!(says(&[], |part| part, &steps), [Msg::Browse]);
        assert_eq!(says(&["/a/b.png"], |part| part.disabled(true), &steps), []);
    }

    /// Of several files the first is taken, or all; and only those of the endings that are asked for.
    #[test]
    fn dropped_files_are_taken() {
        let steps = dragged(&["a.txt", "b.PNG", "c.png"], window::Event::FileDropped);
        assert_eq!(says(&[], |part| part, &steps), [file("a.txt")]);
        assert_eq!(
            says(&[], |part| part.accept(&["png"]), &steps),
            [file("b.PNG")]
        );
        assert_eq!(
            says(&[], |part| part.accept(&["png"]).multiple(true), &steps),
            [file("b.PNG"), file("c.png")]
        );
        assert_eq!(says(&[], |part| part.disabled(true), &steps), []);
        // The next drop is a new one.
        let twice = [steps.clone(), steps].concat();
        assert_eq!(
            says(&[], |part| part.accept(&["png"]), &twice),
            [file("b.PNG"), file("b.PNG")]
        );
    }

    /// Files that leave the window are not taken.
    #[test]
    fn files_that_leave_are_not_taken() {
        let steps = dragged(&["a.png"], |_| window::Event::FilesHoveredLeft);
        assert_eq!(says(&[], |part| part, &steps), []);
    }
}
