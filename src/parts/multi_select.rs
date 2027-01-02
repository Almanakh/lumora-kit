//! A dropdown list of several choices (`<select multiple>`): a closed plate with the words of what
//! is chosen, and a list under it with a tick at each. The list stays open while they are ticked.
//!
//! ```ignore
//! multi_select(Day::ALL, &self.days)
//!     .placeholder("Any day")
//!     .name("Days")
//!     .on_change(Message::Days)
//! ```
//!
//! | Web | Kit |
//! |---|---|
//! | `<select multiple>` | [`multi_select`] |
//! | `<option>` | an item of `options`; its words are `to_string()` |
//! | `<option selected>` | an item of `chosen` |
//! | `<optgroup label>` | [`MultiSelect::group`] |
//! | `<option disabled>` | [`MultiSelect::allowed`] |
//! | `change` event | [`MultiSelect::on_change`], with all that is chosen now |
//! | `disabled` | [`MultiSelect::disabled`] |
//!
//! While the list is open, ↑ ↓ go over the options and Enter or Space ticks one; with a search Enter
//! takes the first that is found.
//!
//! The list of a browser without a plate, `<select multiple size="6">`, is a
//! [`menu::list`] of ticked items put in the page.
//!
//! One choice of a list is a [`select`](super::select).

use std::borrow::Cow;
use std::rc::Rc;

use iced::advanced::Shell;
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Length, mouse};

use crate::form::{Size, Variant};
use crate::meaning::{Meaning, Role, meant};
use crate::measure::{self, FontKind};
use crate::parts::menu::{self, Entry, SearchWords};
use crate::parts::popover::popover_list;
use crate::parts::word::{self, word};
use crate::standard::{self, scale};
use crate::state::Status;
use crate::stateful::{Heard, Stateful, stateful};

/// The words of what is chosen.
type Words<'a, T> = Box<dyn Fn(&[T]) -> String + 'a>;
/// Which options may be ticked.
type Allowed<'a, T> = Box<dyn Fn(&T) -> bool + 'a>;

/// A list of several choices; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct MultiSelect<'a, T, M> {
    options: Vec<T>,
    /// Whether each option is chosen.
    on: Vec<bool>,
    on_change: Option<Box<dyn Fn(Vec<T>) -> M + 'a>>,
    face: Option<Words<'a, T>>,
    allowed: Option<Allowed<'a, T>>,
    groups: Vec<(usize, Cow<'static, str>)>,
    search: Option<SearchWords>,
    clear: Option<Cow<'static, str>>,
    placeholder: Cow<'a, str>,
    name: Cow<'a, str>,
    variant: Variant,
    size: Size,
    width: Length,
    status: Option<Status>,
    opened: bool,
}

/// A list of `options` where those of `chosen` are ticked.
#[doc(alias("multiselect", "select_multiple"))]
pub fn multi_select<'a, T: PartialEq, M>(
    options: impl IntoIterator<Item = T>,
    chosen: &[T],
) -> MultiSelect<'a, T, M> {
    let options: Vec<T> = options.into_iter().collect();
    MultiSelect {
        on: (options.iter())
            .map(|option| chosen.contains(option))
            .collect(),
        options,
        on_change: None,
        face: None,
        allowed: None,
        groups: Vec::new(),
        search: None,
        clear: None,
        placeholder: Cow::Borrowed(""),
        name: Cow::Borrowed(""),
        variant: Variant::Secondary,
        size: Size::Md,
        width: Length::Shrink,
        status: None,
        opened: false,
    }
}

impl<'a, T, M> MultiSelect<'a, T, M> {
    /// An option was ticked or its tick was taken off (`change`): all that is chosen now, in the
    /// order of the options. Without it the list is disabled.
    pub fn on_change(mut self, message: impl Fn(Vec<T>) -> M + 'a) -> Self {
        self.on_change = Some(Box::new(message));
        self
    }

    /// The quiet words of the plate while nothing is chosen.
    pub fn placeholder(mut self, words: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = words.into();
        self
    }

    /// What is chosen here ("Days"), for a reader of the window. The choice is told next to it.
    pub fn name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// Other words for the choice on the closed plate ("3 days"). By default it names each, with
    /// commas between, and ends in "…" where they do not fit.
    pub fn face(mut self, words: impl Fn(&[T]) -> String + 'a) -> Self {
        self.face = Some(Box::new(words));
        self
    }

    /// Which options may be ticked (`<option disabled>` for the others); all by default.
    pub fn allowed(mut self, allowed: impl Fn(&T) -> bool + 'a) -> Self {
        self.allowed = Some(Box::new(allowed));
        self
    }

    /// The caption of a group, before the option number `before` (from 0), in the order of the
    /// options.
    pub fn group(mut self, before: usize, label: impl Into<Cow<'static, str>>) -> Self {
        self.groups.push((before, label.into()));
        self
    }

    /// A search over a list longer than [`menu::MAX_ROWS`]; the list keeps what is typed and
    /// forgets it when it closes. `name` is what a reader calls the field, `nothing` the line for
    /// nothing found.
    pub fn search(mut self, name: &'static str, nothing: &'static str) -> Self {
        self.search = Some(SearchWords::new(name, nothing));
        self
    }

    /// A row under the options that takes every tick off ("Clear").
    pub fn clear(mut self, words: impl Into<Cow<'static, str>>) -> Self {
        self.clear = Some(words.into());
        self
    }

    /// The look of the plate, as of a button; [`Variant::Secondary`] by default.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// The size of the plate, as of a button.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// The width of the plate; by default it is that of its longest option.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// The same list drawn in `status` whatever the mouse does (reference sheets).
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }

    /// Switched off (`disabled`): it shows its words and does not open.
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(Status::Disabled)
        } else {
            self
        }
    }

    /// Show open without a press (reference sheets).
    pub fn opened(mut self) -> Self {
        self.opened = true;
        self
    }
}

/// What the parts of the list say.
#[derive(Clone)]
enum Act {
    /// The option with this number was pressed.
    Pick(usize),
    Clear,
    Typed(String),
    /// The list opened or closed.
    Turned(bool),
}

/// What the list keeps while it is open.
#[derive(Default)]
struct Kept {
    /// What is typed in the search.
    typed: String,
    open: bool,
    /// The option the keys stand at; the number after the last one is the row that clears.
    lit: Option<usize>,
    /// The last press was of a key, and the list it opens has a row lit.
    keys: bool,
}

/// A row of the list that the keys stand at.
#[derive(Debug, Clone, Copy)]
struct Stand {
    /// Its number among all the rows after the search.
    row: usize,
    /// Its option, as in [`Kept::lit`].
    at: usize,
    live: bool,
}

impl<T: ToString + Clone, M> MultiSelect<'_, T, M> {
    fn live(&self) -> bool {
        self.on_change.is_some() && self.status != Some(Status::Disabled)
    }

    /// Whether the option `at` may be ticked.
    fn may(&self, at: usize) -> bool {
        (self.allowed.as_ref()).is_none_or(|allowed| allowed(&self.options[at]))
    }

    /// The options that `on` says are chosen.
    fn of(&self, on: impl Fn(usize) -> bool) -> Vec<T> {
        (self.options.iter().enumerate())
            .filter(|(at, _)| on(*at))
            .map(|(_, option)| option.clone())
            .collect()
    }

    /// The words of the choice; none for no choice.
    fn shown(&self) -> Option<String> {
        let chosen = self.of(|at| self.on[at]);
        (!chosen.is_empty()).then(|| match &self.face {
            Some(face) => face(&chosen),
            None => {
                let words: Vec<String> = chosen.iter().map(ToString::to_string).collect();
                words.join(", ")
            }
        })
    }

    fn searched(&self) -> Option<SearchWords> {
        self.search.filter(|_| self.options.len() > menu::MAX_ROWS)
    }

    /// The rows of the list that `typed` finds, and those of them that are pressed.
    fn entries(&self, typed: &str) -> (Vec<Entry<Act>>, Vec<Stand>) {
        let mut entries = Vec::with_capacity(self.options.len() + self.groups.len() + 3);
        let mut stands = Vec::with_capacity(self.options.len() + 1);
        let head = usize::from(self.searched().is_some());
        if let Some(words) = self.searched() {
            entries.push(Entry::search(typed.to_string(), words, Act::Typed));
        }
        let mut groups = self.groups.iter().peekable();
        // The caption of a group that still has no row under it.
        let mut caption = None;
        for (at, option) in self.options.iter().enumerate() {
            while let Some((_, label)) = groups.next_if(|(before, _)| *before <= at) {
                caption = Some(label);
            }
            let words = option.to_string();
            if !menu::finds(typed, &[&words]) {
                continue;
            }
            if let Some(label) = caption.take() {
                entries.push(Entry::group(label.clone()));
            }
            let live = self.may(at);
            let row = entries.len() - head;
            stands.push(Stand { row, at, live });
            entries.push(Entry::check(words, "", self.on[at], Act::Pick(at)).disabled(!live));
        }
        if let Some(words) = &self.clear
            && typed.trim().is_empty()
        {
            entries.push(Entry::Rule);
            let live = (0..self.on.len()).any(|at| self.on[at] && self.may(at));
            let (row, at) = (entries.len() - head, self.options.len());
            stands.push(Stand { row, at, live });
            entries.push(Entry::item(words.clone(), "", Act::Clear).disabled(!live));
        }
        (entries, stands)
    }

    /// Where the key `named` leads in the open list.
    fn walked(&self, kept: &Kept, named: Named) -> Option<usize> {
        let mut live: Vec<usize> = (self.entries(&kept.typed).1.iter())
            .filter(|stand| stand.live)
            .map(|stand| stand.at)
            .collect();
        if matches!(named, Named::ArrowUp | Named::End) {
            live.reverse();
        }
        let now = (kept.lit).and_then(|lit| live.iter().position(|at| *at == lit));
        let next = match named {
            Named::Home | Named::End => 0,
            _ => now.map_or(0, |now| (now + 1).min(live.len() - 1)),
        };
        live.get(next).copied()
    }

    /// The row that Enter takes.
    fn taken(&self, kept: &Kept) -> Option<Act> {
        let stands = self.entries(&kept.typed).1;
        let stand = match kept.lit {
            Some(lit) => stands.iter().find(|stand| stand.at == lit),
            None if kept.typed.trim().is_empty() => None,
            None => stands.iter().find(|stand| stand.live),
        }?;
        stand.live.then_some(if stand.at == self.options.len() {
            Act::Clear
        } else {
            Act::Pick(stand.at)
        })
    }

    /// The closed plate.
    fn plate<'a>(&self) -> Element<'a, Act> {
        let shown = self.shown();
        let size = standard::text(scale::TEXT_SM);
        let kind = FontKind::Regular;
        let measured = |words: &str| {
            (measure::measured(words, measure::Face::new(size, kind)) + measure::MEASURE_SLACK)
                .ceil()
        };
        let content = if self.width == Length::Shrink {
            (self.options.iter())
                .map(|option| measured(&option.to_string()))
                .fold(measured(&self.placeholder), f32::max)
        } else {
            0.0
        };
        let live = self.live();
        let mut plate = word(
            shown
                .clone()
                .unwrap_or_else(|| self.placeholder.to_string()),
        )
        .variant(self.variant)
        .size(self.size)
        .text_size(size)
        .face(word::Face {
            enabled: live,
            width: self.width,
            content,
            quiet: shown.is_none(),
        });
        if let Some(status) = self.status {
            plate = plate.status(status);
        }
        let meaning = Meaning::new(Role::ListBox, self.name.as_ref())
            .value(shown.unwrap_or_default())
            .disabled(!live);
        meant(plate, meaning)
    }
}

/// The part in the window: its list is built only when it opens, from the same options.
struct Living<'a, T, M>(Rc<MultiSelect<'a, T, M>>);

impl<'a, T, M> Stateful<'a, M> for Living<'a, T, M>
where
    T: ToString + Clone + 'a,
    M: 'a,
{
    type State = Kept;
    type Event = Act;

    fn begin(&self) -> Kept {
        Kept::default()
    }

    fn view(&self, kept: &Kept) -> Element<'a, Act> {
        let part = Rc::clone(&self.0);
        let plate = part.plate();
        if !part.live() {
            return plate;
        }
        let (typed, lit) = (kept.typed.clone(), kept.lit);
        let opened = part.opened;
        let list = popover_list(plate, move |least| {
            // As wide as the whole list: it does not narrow while a search is typed.
            let width = menu::width_for(&part.entries("").0, least);
            let (entries, stands) = part.entries(&typed);
            let lit = lit.and_then(|lit| stands.iter().find(|stand| stand.at == lit));
            menu::list(entries, width)
                .typing(true)
                .lit(lit.map(|stand| stand.row))
                .into()
        })
        .on_toggle(Act::Turned);
        if opened { list.open(true) } else { list }.into()
    }

    fn hear(&self, kept: &mut Kept, heard: &Heard<'_>, shell: &mut Shell<'_, M>) -> bool {
        let part = &self.0;
        let (named, modifiers) = match heard.event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(named),
                modifiers,
                ..
            }) => (*named, *modifiers),
            Event::Mouse(mouse::Event::ButtonPressed(_)) => {
                kept.keys = false;
                return false;
            }
            _ => return false,
        };
        kept.keys = true;
        if !kept.open || !modifiers.is_empty() {
            return false;
        }
        match named {
            Named::ArrowUp | Named::ArrowDown | Named::Home | Named::End => {
                kept.lit = part.walked(kept, named);
            }
            Named::Enter | Named::Space => {
                let Some(act) = part.taken(kept) else {
                    return false;
                };
                self.update(kept, act, shell);
            }
            _ => return false,
        }
        shell.capture_event();
        true
    }

    fn update(&self, kept: &mut Kept, act: Act, shell: &mut Shell<'_, M>) {
        let part = &self.0;
        let chosen = match act {
            Act::Pick(pressed) => {
                kept.lit = Some(pressed);
                part.of(|at| part.on[at] != (at == pressed))
            }
            Act::Clear => part.of(|at| part.on[at] && !part.may(at)),
            Act::Typed(words) => {
                (kept.typed, kept.lit) = (words, None);
                return;
            }
            Act::Turned(open) => {
                kept.typed.clear();
                (kept.open, kept.lit) = (open, None);
                // By a key it opens at the first ticked option, or at the first one.
                if open && std::mem::take(&mut kept.keys) {
                    let ticked = (0..part.on.len()).find(|at| part.on[*at] && part.may(*at));
                    kept.lit = ticked.or_else(|| part.walked(kept, Named::Home));
                }
                return;
            }
        };
        if let Some(on_change) = &part.on_change {
            shell.publish(on_change(chosen));
        }
    }
}

impl<'a, T, M> From<MultiSelect<'a, T, M>> for Element<'a, M>
where
    T: ToString + Clone + 'a,
    M: 'a,
{
    fn from(part: MultiSelect<'a, T, M>) -> Self {
        stateful(Living(Rc::new(part)))
    }
}

#[cfg(test)]
mod tests {
    use iced::Point;

    use super::*;
    use crate::testing::touch::{Step, escape, key, live, moved, press, release, typed};

    const ROOM: iced::Size = iced::Size::new(300.0, 420.0);
    const PLATE: Point = Point::new(20.0, 12.0);
    const AWAY: Point = Point::new(290.0, 410.0);
    const DAYS: [&str; 4] = ["Mon", "Tue", "Wed", "Thu"];

    /// The middle of the row `at` of the open list.
    fn row(at: usize) -> Point {
        let tall = menu::height_for(1, 0) - menu::height_for(0, 0);
        let top = Size::Md.button().height + 2.0 * scale::SPACE_1;
        Point::new(20.0, tall.mul_add(at as f32 + 0.5, top))
    }

    fn clicks(places: &[Point]) -> Vec<Step> {
        (places.iter())
            .flat_map(|at| [moved(*at), press(*at), release(*at)])
            .collect()
    }

    type Days = MultiSelect<'static, &'static str, Vec<&'static str>>;

    fn days(chosen: &[&'static str]) -> Days {
        multi_select(DAYS, chosen)
            .on_change(|days| days)
            .width(140.0)
    }

    fn says(
        chosen: &[&'static str],
        view: impl Fn(&[&'static str]) -> Days,
        steps: &[Step],
    ) -> Vec<Vec<&'static str>> {
        let mut chosen = chosen.to_vec();
        live(
            &mut chosen,
            |chosen| view(chosen).into(),
            |chosen, days| chosen.clone_from(days),
            ROOM,
            steps,
        )
    }

    /// The list stays open while options are ticked, and says all that is chosen in the order of
    /// the options, not of the presses.
    #[test]
    fn several_are_ticked_one_after_another() {
        assert_eq!(
            says(&[], days, &clicks(&[PLATE, row(2), row(0), row(2)])),
            [vec!["Wed"], vec!["Mon", "Wed"], vec!["Mon"]]
        );
    }

    /// Esc and a press outside close the list; the choice stays.
    #[test]
    fn it_is_closed_without_a_word() {
        let mut steps = clicks(&[PLATE]);
        steps.push(escape(row(1), false));
        steps.extend(clicks(&[row(1)]));
        assert_eq!(says(&["Mon"], days, &steps), Vec::<Vec<&str>>::new());
        assert_eq!(
            says(&["Mon"], days, &clicks(&[PLATE, AWAY, row(1)])),
            Vec::<Vec<&str>>::new()
        );
    }

    /// The keys walk the open list past what may not be ticked, and tick without closing it.
    #[test]
    fn the_keys_walk_the_open_list() {
        let keys =
            |keys: &[Named]| -> Vec<Step> { keys.iter().map(|named| key(AWAY, *named)).collect() };
        let (up, down, enter) = (Named::ArrowUp, Named::ArrowDown, Named::Enter);
        let view = |chosen: &[&'static str]| days(chosen).allowed(|day| *day != "Mon");
        let mut steps = clicks(&[PLATE]);
        steps.extend(keys(&[down, enter, down, Named::Space, up, enter]));
        assert_eq!(
            says(&[], view, &steps),
            [vec!["Tue"], vec!["Tue", "Wed"], vec!["Wed"]]
        );
        // The window has the keyboard: Tab, Enter opens it at the first tick, Esc leaves the focus.
        let window = |steps: &[Step]| {
            live(
                &mut vec!["Wed"],
                |chosen| crate::focus::keyboard(view(chosen)),
                |chosen, days| chosen.clone_from(days),
                ROOM,
                steps,
            )
        };
        let tab = Named::Tab;
        assert_eq!(
            window(&keys(&[tab, enter, enter, Named::End, enter])),
            [vec![], vec!["Thu"]]
        );
        let esc = Named::Escape;
        assert_eq!(
            window(&keys(&[tab, down, esc, enter, Named::Space])),
            [Vec::<&str>::new()]
        );
        assert_eq!(window(&keys(&[tab, enter, esc])), Vec::<Vec<&str>>::new());
    }

    /// An option that is not allowed keeps its tick, and Clear leaves it too.
    #[test]
    fn what_is_not_allowed_stays() {
        let view =
            |chosen: &[&'static str]| days(chosen).allowed(|day| *day != "Mon").clear("Clear");
        // The rule before the row is shorter than a row: it is pressed below its middle.
        let clear = row(4) + iced::Vector::new(0.0, scale::SPACE_2);
        assert_eq!(
            says(&["Mon", "Tue"], view, &clicks(&[PLATE, row(0), clear])),
            [vec!["Mon"]]
        );
        assert_eq!(
            says(&["Mon"], view, &clicks(&[PLATE, clear])),
            Vec::<Vec<&str>>::new()
        );
    }

    /// The search of a long list takes the letters at once, and is empty when the list opens anew.
    #[test]
    fn a_long_list_is_searched() {
        const LONG: [&str; 14] = [
            "alder", "ash", "beech", "birch", "cedar", "elm", "fir", "larch", "lime", "maple",
            "oak", "pine", "rowan", "yew",
        ];
        let view = |chosen: &[&'static str]| {
            multi_select(LONG, chosen)
                .on_change(|trees| trees)
                .search("Search", "No matches")
                .width(140.0)
        };
        // The search stands over the rows.
        let head = menu::height_for(0, 0) - 2.0 * scale::SPACE_1;
        let first = row(0) + iced::Vector::new(0.0, head);
        let mut steps = clicks(&[PLATE]);
        steps.extend(["o", "a", "k"].map(|letter| typed(first, letter)));
        steps.extend(clicks(&[first, AWAY, PLATE, first]));
        assert_eq!(says(&[], view, &steps), [vec!["oak"], vec!["alder", "oak"]]);
        // Enter takes the first that is found; the focus is in the search, and Tab goes on from the
        // plate.
        let steps = [
            key(AWAY, Named::Tab),
            key(AWAY, Named::Enter),
            typed(AWAY, "y"),
            key(AWAY, Named::Enter),
            key(AWAY, Named::Tab),
            key(AWAY, Named::Enter),
        ];
        let said = live(
            &mut Vec::new(),
            |chosen: &Vec<&'static str>| {
                let next = crate::parts::word::word("Next").on_press(vec!["next"]);
                crate::focus::keyboard(iced::widget::column![view(chosen), next])
            },
            |chosen, trees| chosen.clone_from(trees),
            ROOM,
            &steps,
        );
        assert_eq!(said, [["yew"], ["next"]]);
    }

    /// The plate names what is chosen, or says it in the words it is given.
    #[test]
    fn the_plate_names_the_choice() {
        assert_eq!(days(&["Wed", "Mon"]).shown().as_deref(), Some("Mon, Wed"));
        assert_eq!(days(&[]).shown(), None);
        let counted = days(&["Wed", "Mon"]).face(|days| format!("{} days", days.len()));
        assert_eq!(counted.shown().as_deref(), Some("2 days"));
    }

    /// Switched off, or with nothing to say it to, it does not open.
    #[test]
    fn a_switched_off_list_stays_closed() {
        let steps = clicks(&[PLATE, row(0)]);
        let off = |chosen: &[&'static str]| days(chosen).disabled(true);
        assert_eq!(says(&[], off, &steps), Vec::<Vec<&str>>::new());
    }
}
