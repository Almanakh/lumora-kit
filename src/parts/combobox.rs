//! A field with suggestions (`<input list>` and its `<datalist>`): any words may be typed, and a
//! list under the field offers those that are ready. It opens at the first letter with what has
//! the typed words in it, and with everything by the arrow at the right.
//!
//! ```ignore
//! combobox(&self.city, CITIES)
//!     .placeholder("City")
//!     .on_input(Message::City)
//! ```
//!
//! | Web | Kit |
//! |---|---|
//! | `<input list="cities">` | [`combobox`] |
//! | `<datalist>`, `<option value>` | `options`; the words of one are `to_string()` |
//! | `input` event | [`Combobox::on_input`], for a taken suggestion too |
//! | which option was taken | [`Combobox::on_select`] |
//! | `keydown` of Enter | [`Combobox::on_submit`] |
//! | `placeholder`, `disabled`, `:user-invalid` | the methods of the same names |
//!
//! While it is typed in, Down and Up walk the suggestions, Enter takes the lit one, Esc closes the
//! list.
//!
//! Where only an option may be the value, it is a [`select`](super::select) with a
//! [`search`](super::select::Select::search).

use std::borrow::Cow;
use std::rc::Rc;

use iced::advanced::Shell;
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Length};

use crate::icon::Icon;
use crate::meaning::{Meaning, Role, meant};
use crate::parts::field::{CLEAR_HIT, field, inner_key, inner_still, with_hint};
use crate::parts::menu::{self, Entry};
use crate::parts::popover::popover_list;
use crate::state::Status;
use crate::stateful::{Heard, Stateful, stateful};

/// A field with suggestions; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct Combobox<'a, T, M> {
    value: String,
    options: Vec<T>,
    on_input: Option<Box<dyn Fn(String) -> M + 'a>>,
    on_select: Option<Box<dyn Fn(T) -> M + 'a>>,
    on_submit: Option<M>,
    placeholder: Cow<'a, str>,
    name: Cow<'a, str>,
    hint: Option<Cow<'a, str>>,
    invalid: bool,
    width: Length,
    status: Option<Status>,
    focused: bool,
    opened: bool,
}

/// A field of `value` that offers `options`.
#[doc(alias("autocomplete", "datalist", "suggest"))]
pub fn combobox<'a, T, M>(value: &str, options: impl IntoIterator<Item = T>) -> Combobox<'a, T, M> {
    Combobox {
        value: value.to_string(),
        options: options.into_iter().collect(),
        on_input: None,
        on_select: None,
        on_submit: None,
        placeholder: Cow::Borrowed(""),
        name: Cow::Borrowed(""),
        hint: None,
        invalid: false,
        width: Length::Fill,
        status: None,
        focused: false,
        opened: false,
    }
}

impl<'a, T, M> Combobox<'a, T, M> {
    /// The words changed (`input`): typed, or those of a suggestion that was taken. Without it the
    /// field is disabled.
    pub fn on_input(mut self, message: impl Fn(String) -> M + 'a) -> Self {
        self.on_input = Some(Box::new(message));
        self
    }

    /// A suggestion was taken: this one, in place of its words in [`on_input`](Self::on_input).
    pub fn on_select(mut self, message: impl Fn(T) -> M + 'a) -> Self {
        self.on_select = Some(Box::new(message));
        self
    }

    /// Enter in the field while no suggestion is lit.
    pub fn on_submit(mut self, message: M) -> Self {
        self.on_submit = Some(message);
        self
    }

    /// The quiet words of the empty field.
    pub fn placeholder(mut self, words: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = words.into();
        self
    }

    /// What the field is ("City"), for a reader of the window.
    pub fn name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// Words under the field; with [`invalid`](Self::invalid) they say what is wrong.
    pub fn hint(mut self, words: impl Into<Cow<'a, str>>) -> Self {
        self.hint = Some(words.into());
        self
    }

    /// The words cannot be accepted (`:user-invalid`).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// The width of the field. The list is not narrower.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// The same field drawn in `status` whatever the mouse does (reference sheets).
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }

    /// Switched off (`disabled`).
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(Status::Disabled)
        } else {
            self
        }
    }

    /// Show with the keyboard focus (reference sheets).
    pub fn focused(mut self) -> Self {
        self.focused = true;
        self
    }

    /// Show open without a letter, at the first suggestion (reference sheets).
    pub fn opened(mut self) -> Self {
        self.opened = true;
        self
    }
}

/// What the field keeps between two values.
struct Kept {
    open: bool,
    /// The list was opened by typing: it shows what the words find.
    finds: bool,
    /// The lit row of the list.
    lit: Option<usize>,
    /// The words the application was told last, before its view shows them.
    said: Option<String>,
}

/// What the parts of the field say.
#[derive(Clone)]
enum Act {
    Typed(String),
    Enter,
    /// The option with this number was taken.
    Take(usize),
    Open(bool),
}

/// The part in the window: its list is built only when it is open, from the same options.
struct Living<'a, T, M>(Rc<Combobox<'a, T, M>>);

impl<T: ToString + Clone, M: Clone> Living<'_, T, M> {
    fn live(&self) -> bool {
        self.0.on_input.is_some() && self.0.status != Some(Status::Disabled)
    }

    fn words<'k>(&'k self, kept: &'k Kept) -> &'k str {
        kept.said.as_deref().unwrap_or(&self.0.value)
    }

    /// The numbers of the options the list shows.
    fn found(&self, kept: &Kept) -> Vec<usize> {
        let typed = if kept.finds { self.words(kept) } else { "" };
        (self.0.options.iter().enumerate())
            .filter(|(_, option)| menu::finds(typed, &[&option.to_string()]))
            .map(|(at, _)| at)
            .collect()
    }

    /// Whether the list is on the screen: with nothing to offer there is none.
    fn offers(&self, kept: &Kept) -> bool {
        kept.open && self.live() && !self.found(kept).is_empty()
    }

    fn say(&self, kept: &mut Kept, words: String, shell: &mut Shell<'_, M>) {
        if let Some(on_input) = self
            .0
            .on_input
            .as_ref()
            .filter(|_| words != self.words(kept))
        {
            kept.said = Some(words.clone());
            shell.publish(on_input(words));
        }
    }

    fn take(&self, kept: &mut Kept, at: usize, shell: &mut Shell<'_, M>) {
        let option = &self.0.options[at];
        match &self.0.on_select {
            Some(on_select) => shell.publish(on_select(option.clone())),
            None => self.say(kept, option.to_string(), shell),
        }
        (kept.open, kept.lit) = (false, None);
    }

    /// Opens the list with everything in it, lit at the value.
    fn open_whole(&self, kept: &mut Kept) {
        (kept.open, kept.finds) = (true, false);
        let words = self.words(kept);
        kept.lit = (self.0.options.iter()).position(|option| option.to_string() == words);
    }
}

impl<'a, T, M> Stateful<'a, M> for Living<'a, T, M>
where
    T: ToString + Clone + 'a,
    M: Clone + 'a,
{
    type State = Kept;
    type Event = Act;

    fn begin(&self) -> Kept {
        Kept {
            open: self.0.opened,
            finds: self.0.opened,
            lit: self.0.opened.then_some(0),
            said: None,
        }
    }

    fn renew(&self, kept: &mut Kept) {
        kept.said = None;
        if kept.lit.is_some_and(|row| row >= self.found(kept).len()) {
            kept.lit = None;
        }
    }

    fn view(&self, kept: &Kept) -> Element<'a, Act> {
        let part = &self.0;
        let (live, open) = (self.live(), self.offers(kept));
        let arrow = if live {
            meant(
                inner_key(Icon::CHEVRON_DOWN, Act::Open(!open), open),
                Meaning::new(Role::Button, part.name.as_ref()).pressed(open),
            )
        } else {
            inner_still(Icon::CHEVRON_DOWN)
        };
        let mut input = field(&part.placeholder, self.words(kept))
            .on_input(Act::Typed)
            .on_submit(Act::Enter)
            .name(part.name.as_ref())
            .invalid(part.invalid)
            .width(part.width)
            .disabled(!live)
            .end(arrow, CLEAR_HIT);
        if let Some(status) = part.status {
            input = input.status(status);
        }
        if part.focused {
            input = input.focused();
        }
        let hint = part.hint.clone();
        let input: Element<'a, Act> = if open {
            let (part, lit) = (Rc::clone(part), kept.lit);
            let found = self.found(kept);
            popover_list(input, move |least| {
                let entries: Vec<Entry<Act>> = (found.iter())
                    .map(|at| Entry::item(part.options[*at].to_string(), "", Act::Take(*at)))
                    .collect();
                let width = menu::width_for(&entries, least);
                menu::list(entries, width).lit(lit).into()
            })
            .open(true)
            .shares_press()
            .on_toggle(Act::Open)
            .into()
        } else {
            // The same widget in the tree, so the field keeps its caret.
            popover_list(input, |_| iced::widget::space().into())
                .open(false)
                .into()
        };
        with_hint(input, hint, part.invalid, part.width)
    }

    fn update(&self, kept: &mut Kept, act: Act, shell: &mut Shell<'_, M>) {
        match act {
            Act::Typed(words) => {
                (kept.open, kept.finds, kept.lit) = (!words.trim().is_empty(), true, None);
                self.say(kept, words, shell);
            }
            Act::Enter => {
                kept.open = false;
                if let Some(message) = self.0.on_submit.clone() {
                    shell.publish(message);
                }
            }
            Act::Take(at) => self.take(kept, at, shell),
            Act::Open(true) => self.open_whole(kept),
            Act::Open(false) => kept.open = false,
        }
    }

    fn hear(&self, kept: &mut Kept, heard: &Heard<'_>, shell: &mut Shell<'_, M>) -> bool {
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(key),
            modifiers,
            ..
        }) = heard.event
        else {
            return false;
        };
        if !heard.focused || !modifiers.is_empty() || !self.live() {
            return false;
        }
        let open = self.offers(kept);
        match key {
            Named::ArrowDown | Named::ArrowUp if !open => {
                self.open_whole(kept);
            }
            Named::ArrowDown | Named::ArrowUp => {
                let last = self.found(kept).len() - 1;
                kept.lit = Some(match (kept.lit, key) {
                    (None, Named::ArrowDown) => 0,
                    (None, _) => last,
                    (Some(row), Named::ArrowDown) => (row + 1).min(last),
                    (Some(row), _) => row.saturating_sub(1),
                });
            }
            Named::Enter if open => {
                let Some(at) = kept.lit.and_then(|row| self.found(kept).get(row).copied()) else {
                    return false;
                };
                self.take(kept, at, shell);
            }
            _ => return false,
        }
        shell.capture_event();
        true
    }

    fn left(&self, kept: &mut Kept, _shell: &mut Shell<'_, M>) -> bool {
        std::mem::take(&mut kept.open)
    }
}

impl<'a, T, M> From<Combobox<'a, T, M>> for Element<'a, M>
where
    T: ToString + Clone + 'a,
    M: Clone + 'a,
{
    fn from(part: Combobox<'a, T, M>) -> Self {
        stateful(Living(Rc::new(part)))
    }
}

#[cfg(test)]
mod tests {
    use iced::Point;

    use super::*;
    use crate::standard::{self, scale};
    use crate::testing::touch::{Step, escape, key, live, moved, press, release, typed};

    const ROOM: iced::Size = iced::Size::new(300.0, 420.0);
    const FIELD: Point = Point::new(20.0, 12.0);
    const ARROW: Point = Point::new(148.0, 12.0);
    const AWAY: Point = Point::new(290.0, 410.0);
    const TREES: [&str; 5] = ["Ash", "Beech", "Birch", "Oak", "Pine"];

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        Is(String),
        Took(&'static str),
        Done,
    }

    fn is(words: &str) -> Msg {
        Msg::Is(words.to_string())
    }

    /// The middle of the row `at` of the open list.
    fn row(at: usize) -> Point {
        let tall = menu::height_for(1, 0) - menu::height_for(0, 0);
        let top = standard::FIELD.live().height + 2.0 * scale::SPACE_1;
        Point::new(20.0, tall.mul_add(at as f32 + 0.5, top))
    }

    fn click(at: Point) -> [Step; 3] {
        [moved(at), press(at), release(at)]
    }

    fn says(value: &str, change: fn(Tree) -> Tree, steps: &[Step]) -> Vec<Msg> {
        live(
            &mut value.to_string(),
            |value| {
                change(
                    combobox(value, TREES)
                        .on_input(Msg::Is)
                        .on_submit(Msg::Done)
                        .width(160.0),
                )
                .into()
            },
            |value, message| match message {
                Msg::Is(words) => value.clone_from(words),
                Msg::Took(tree) => *value = (*tree).to_string(),
                Msg::Done => {}
            },
            ROOM,
            steps,
        )
    }

    type Tree = Combobox<'static, &'static str, Msg>;

    fn letters(words: &str) -> Vec<Step> {
        let mut steps = click(FIELD).to_vec();
        steps.extend(words.chars().map(|one| typed(FIELD, &one.to_string())));
        steps
    }

    /// The letters are said as they are typed, and the list offers what has them.
    #[test]
    fn a_letter_opens_what_it_finds() {
        let mut steps = letters("b");
        steps.extend(click(row(1)));
        assert_eq!(says("", |field| field, &steps), [is("b"), is("Birch")]);
        // Any words may stand: Enter with no row lit is the field's own.
        let mut own = letters("elm");
        own.push(key(FIELD, Named::Enter));
        assert_eq!(
            says("", |field| field, &own),
            [is("e"), is("el"), is("elm"), Msg::Done]
        );
    }

    /// The arrow opens everything, whatever is in the field, and closes it again.
    #[test]
    fn the_arrow_shows_all() {
        let mut steps = click(ARROW).to_vec();
        steps.extend(click(row(4)));
        assert_eq!(says("Oak", |field| field, &steps), [is("Pine")]);
        let mut twice = click(ARROW).to_vec();
        twice.extend(click(ARROW));
        twice.extend(click(row(4)));
        assert_eq!(says("Oak", |field| field, &twice), []);
    }

    /// Down and Up walk from the value, Enter takes; Esc closes and leaves the words.
    #[test]
    fn the_keys_walk_the_list() {
        let mut steps = click(FIELD).to_vec();
        steps.extend([Named::ArrowDown, Named::ArrowUp, Named::Enter].map(|one| key(FIELD, one)));
        assert_eq!(says("Birch", |field| field, &steps), [is("Beech")]);
        let mut closed = letters("b");
        closed.push(key(FIELD, Named::ArrowDown));
        closed.push(escape(FIELD, false));
        closed.extend(click(row(0)));
        assert_eq!(says("", |field| field, &closed), [is("b")]);
    }

    /// The field keeps the caret while its list is open: a press in it does not close the list, one
    /// away does.
    #[test]
    fn a_press_in_the_field_leaves_the_list() {
        let mut steps = letters("b");
        steps.extend(click(Point::new(60.0, 12.0)));
        steps.push(typed(FIELD, "e"));
        steps.extend(click(row(0)));
        assert_eq!(
            says("", |field| field, &steps),
            [is("b"), is("be"), is("Beech")]
        );
        let mut away = letters("b");
        away.extend(click(AWAY));
        away.extend(click(row(0)));
        assert_eq!(says("", |field| field, &away), [is("b")]);
    }

    /// The application may hear which option was taken, and a field that is switched off is still.
    #[test]
    fn an_option_is_told_whole() {
        let mut steps = click(ARROW).to_vec();
        steps.extend(click(row(3)));
        assert_eq!(
            says("", |field| field.on_select(Msg::Took), &steps),
            [Msg::Took("Oak")]
        );
        assert_eq!(says("", |field| field.disabled(true), &steps), []);
    }
}
