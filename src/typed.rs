//! A field whose words are a value of another kind: a number, a date, a time. What is typed is a
//! value only when it is finished — «-», «12.», «31.1» are on the way to one — so the field keeps the
//! letters while it is edited and says every value it allows as soon as there is one. A value it does
//! not allow has the red edge of one that will not do, and Enter or leaving the field brings it to
//! the nearest it does.
//!
//! How a kind of value is read, written and stepped is its [`Rule`]; the rest is here once.

use std::borrow::Cow;
use std::time::{Duration, Instant};

use iced::advanced::Shell;
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{column, container, mouse_area};
use iced::{Element, Event, Length, mouse};

use crate::icon::Icon;
use crate::meaning::{Meaning, Role, meant};
use crate::motion;
use crate::parts::field::field;
use crate::standard::{FIELD, scale};
use crate::state::Status;
use crate::stateful::{Heard, Stateful, stateful};
use crate::theme;

/// Width of the arrows; each is half the height of the field.
const ARROW_W: f32 = scale::SPACE_5;
/// A held arrow waits so long before it goes on by itself, and then goes so often, as a held key of
/// the keyboard does.
const HOLD: Duration = Duration::from_millis(400);
const REPEAT: Duration = Duration::from_millis(60);

/// How far one step goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stride {
    /// An arrow, a notch of the wheel.
    One,
    /// Page Up and Page Down.
    Page,
}

/// A kind of value.
pub(crate) trait Rule {
    type Value: Copy + PartialEq + 'static;

    /// The value in `words`; `None` — they are not one, or not yet.
    fn read(&self, words: &str) -> Option<Self::Value>;

    /// The value in `words` of a person who is done with them: a short one is as good as a whole one.
    fn finished(&self, words: &str) -> Option<Self::Value> {
        self.read(words)
    }

    /// `value` as the field writes it.
    fn written(&self, value: Self::Value) -> String;

    /// Whether the field allows `value`.
    fn holds(&self, value: Self::Value) -> bool;

    /// The nearest value the field allows.
    fn within(&self, value: Self::Value) -> Self::Value;

    /// The value one `stride` from `value` up or down, one the field allows; `None` — there are no
    /// steps.
    fn stepped(&self, value: Option<Self::Value>, up: bool, stride: Stride) -> Option<Self::Value>;

    /// Whether `words` that are not a value are wrong already, and not on the way to one.
    fn wrong(&self, _words: &str) -> bool {
        false
    }
}

/// What a field of any kind is told besides its value.
#[derive(Clone)]
pub(crate) struct Dress<'a> {
    pub placeholder: Cow<'a, str>,
    pub prefix: Option<Cow<'a, str>>,
    pub suffix: Option<Cow<'a, str>>,
    pub hint: Option<Cow<'a, str>>,
    pub name: Option<String>,
    /// What it is for a reader of the window.
    pub role: Role,
    pub invalid: bool,
    pub width: Length,
    pub status: Option<Status>,
    pub focused: bool,
    /// The two arrows at its right.
    pub arrows: bool,
}

impl Default for Dress<'_> {
    fn default() -> Self {
        Self {
            placeholder: Cow::Borrowed(""),
            prefix: None,
            suffix: None,
            hint: None,
            name: None,
            role: Role::SpinButton,
            invalid: false,
            width: Length::Fill,
            status: None,
            focused: false,
            arrows: true,
        }
    }
}

/// Keys of the part itself at the right end of the field, made anew for each view, and their width.
type End<'a, M> = (Box<dyn Fn() -> Element<'a, M> + 'a>, f32);

/// A field for a value of the kind `R`.
pub(crate) struct Typing<'a, M, R: Rule> {
    pub rule: R,
    pub value: Option<R::Value>,
    pub on_change: Box<dyn Fn(R::Value) -> M + 'a>,
    pub on_release: Option<M>,
    pub on_empty: Option<M>,
    pub dress: Dress<'a>,
    pub end: Option<End<'a, M>>,
}

/// What the field keeps between two values.
pub(crate) struct Kept<V> {
    letters: Option<Letters<V>>,
    /// An arrow is held: up or down, and when it goes on by itself.
    held: Option<(bool, Instant)>,
    /// The application heard of a value since the last end of a change.
    changed: bool,
    /// What it was told last, before its view shows it.
    said: Option<V>,
}

/// The letters of a field that is edited.
struct Letters<V> {
    words: String,
    /// The value of the application they were typed over.
    over: Option<V>,
}

#[derive(Debug, Clone)]
pub(crate) enum Act<M> {
    Typed(String),
    Enter,
    Arrow(bool),
    /// A key of the part itself.
    Said(M),
}

impl<'a, M: Clone + 'a, R: Rule + 'a> Typing<'a, M, R> {
    pub(crate) fn new(
        rule: R,
        value: Option<R::Value>,
        on_change: impl Fn(R::Value) -> M + 'a,
    ) -> Self {
        Self {
            rule,
            value,
            on_change: Box::new(on_change),
            on_release: None,
            on_empty: None,
            dress: Dress::default(),
            end: None,
        }
    }

    pub(crate) fn view(self) -> Element<'a, M> {
        stateful(self)
    }

    fn off(&self) -> bool {
        self.dress.status == Some(Status::Disabled)
    }

    /// The value the field stands at: what the application was told last, or its own.
    fn now(&self, kept: &Kept<R::Value>) -> Option<R::Value> {
        kept.said.or(self.value)
    }

    fn say(&self, kept: &mut Kept<R::Value>, value: R::Value, shell: &mut Shell<'_, M>) {
        if self.now(kept) == Some(value) {
            return;
        }
        kept.said = Some(value);
        kept.changed = true;
        shell.publish((self.on_change)(value));
    }

    /// Goes one step; what was typed gives way to the value.
    fn go(&self, kept: &mut Kept<R::Value>, up: bool, stride: Stride, shell: &mut Shell<'_, M>) {
        let typed = kept
            .letters
            .take()
            .and_then(|letters| self.rule.finished(&letters.words));
        if let Some(next) = self.rule.stepped(typed.or(self.now(kept)), up, stride) {
            self.say(kept, next, shell);
        }
    }

    /// The end of typing: the letters give way to a value the field allows.
    fn settle(&self, kept: &mut Kept<R::Value>, shell: &mut Shell<'_, M>) {
        if let Some(letters) = kept.letters.take() {
            if let Some(value) = self.rule.finished(&letters.words) {
                let value = self.rule.within(value);
                if self.rule.holds(value) {
                    self.say(kept, value, shell);
                }
            } else if letters.words.trim().is_empty()
                && self.value.is_some()
                && let Some(message) = self.on_empty.clone()
            {
                kept.changed = true;
                shell.publish(message);
            }
        }
        self.release(kept, shell);
    }

    fn release(&self, kept: &mut Kept<R::Value>, shell: &mut Shell<'_, M>) {
        if std::mem::take(&mut kept.changed)
            && let Some(message) = self.on_release.clone()
        {
            shell.publish(message);
        }
    }

    /// The two arrows, each faded where it leads nowhere.
    fn arrows(&self, now: Option<R::Value>) -> Element<'a, Act<M>> {
        let arrow = |icon: Icon, up: bool| {
            let next = self.rule.stepped(now, up, Stride::One);
            let more = !self.off() && next.is_some() && next != now;
            let colour = if more {
                theme::text_dim()
            } else {
                crate::light::faded(theme::text_dim())
            };
            let half = (FIELD.live().height - scale::SPACE_1) / 2.0;
            let place = container(crate::icon::view(icon, half, colour))
                .center_x(ARROW_W)
                .center_y(half);
            let mut area = mouse_area(place);
            if more {
                area = area
                    .on_press(Act::Arrow(up))
                    .interaction(mouse::Interaction::Pointer);
            }
            crate::parts::hover::area(area)
                .radius(crate::standard::Radius::Mark.live())
                .disabled(!more)
        };
        column![
            arrow(Icon::CHEVRON_UP, true),
            arrow(Icon::CHEVRON_DOWN, false)
        ]
        .into()
    }
}

impl<'a, M: Clone + 'a, R: Rule + 'a> Stateful<'a, M> for Typing<'a, M, R> {
    type State = Kept<R::Value>;
    type Event = Act<M>;

    fn begin(&self) -> Self::State {
        Kept {
            letters: None,
            held: None,
            changed: false,
            said: None,
        }
    }

    fn renew(&self, kept: &mut Self::State) {
        // The value of the application is another than the letters were typed over and than what
        // they said: it changed on its own (undo, another place), and the letters are old.
        let theirs = self.value;
        let own = kept.said.is_some() && kept.said == theirs;
        if kept
            .letters
            .as_ref()
            .is_some_and(|letters| letters.over != theirs && !own)
        {
            kept.letters = None;
        }
        if let Some(letters) = &mut kept.letters {
            letters.over = theirs;
        }
        kept.said = None;
    }

    fn view(&self, kept: &Self::State) -> Element<'a, Act<M>> {
        let now = self.now(kept);
        let (words, wrong) = match &kept.letters {
            Some(letters) => (
                letters.words.clone(),
                match self.rule.read(&letters.words) {
                    Some(value) => !self.rule.holds(value),
                    None => self.rule.wrong(&letters.words),
                },
            ),
            None => (
                now.map(|value| self.rule.written(value))
                    .unwrap_or_default(),
                false,
            ),
        };
        let dress = &self.dress;
        let invalid = dress.invalid || wrong;
        let mut input = field(&dress.placeholder, &words)
            .on_input(Act::Typed)
            .on_submit(Act::Enter)
            .invalid(invalid)
            .width(dress.width);
        if let Some(suffix) = &dress.suffix {
            input = input.suffix(suffix.clone());
        }
        if let Some(prefix) = &dress.prefix {
            input = input.prefix(prefix.clone());
        }
        if let Some(hint) = &dress.hint {
            input = input.hint(hint.clone());
        }
        if let Some(status) = dress.status {
            input = input.status(status);
        }
        if dress.focused {
            input = input.focused();
        }
        input = match &self.end {
            Some((end, width)) => input.end(end().map(Act::Said), *width),
            None if dress.arrows => input.end(self.arrows(now), ARROW_W),
            None => input,
        };
        let input = Element::from(input);
        match &dress.name {
            Some(name) => meant(
                input,
                Meaning::new(dress.role, name.clone())
                    .value(words)
                    .invalid(invalid)
                    .disabled(self.off()),
            ),
            None => input,
        }
    }

    fn update(&self, kept: &mut Self::State, act: Act<M>, shell: &mut Shell<'_, M>) {
        match act {
            Act::Typed(words) => {
                if let Some(value) = self
                    .rule
                    .read(&words)
                    .filter(|value| self.rule.holds(*value))
                {
                    self.say(kept, value, shell);
                }
                kept.letters = Some(Letters {
                    words,
                    over: self.value,
                });
            }
            Act::Enter => self.settle(kept, shell),
            Act::Arrow(up) => {
                self.go(kept, up, Stride::One, shell);
                let next = motion::now() + HOLD;
                kept.held = Some((up, next));
                shell.request_redraw_at(next);
            }
            Act::Said(message) => shell.publish(message),
        }
    }

    fn hear(&self, kept: &mut Self::State, heard: &Heard<'_>, shell: &mut Shell<'_, M>) -> bool {
        if self.off() {
            return false;
        }
        match heard.event {
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if heard.focused && modifiers.is_empty() =>
            {
                let (up, stride) = match key {
                    Key::Named(Named::ArrowUp) => (true, Stride::One),
                    Key::Named(Named::ArrowDown) => (false, Stride::One),
                    Key::Named(Named::PageUp) => (true, Stride::Page),
                    Key::Named(Named::PageDown) => (false, Stride::Page),
                    _ => return false,
                };
                self.go(kept, up, stride, shell);
                shell.capture_event();
                true
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if heard.focused && heard.over => {
                let (mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. }) =
                    *delta;
                if y == 0.0 {
                    return false;
                }
                self.go(kept, y > 0.0, Stride::One, shell);
                shell.capture_event();
                true
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Window(iced::window::Event::Unfocused) => {
                if kept.held.take().is_some() && kept.letters.is_none() {
                    self.release(kept, shell);
                }
                false
            }
            Event::Window(iced::window::Event::RedrawRequested(_)) => {
                let Some((up, at)) = kept.held else {
                    return false;
                };
                let now = motion::now();
                if now < at {
                    shell.request_redraw_at(at);
                    return false;
                }
                self.go(kept, up, Stride::One, shell);
                kept.held = Some((up, now + REPEAT));
                shell.request_redraw_at(now + REPEAT);
                true
            }
            _ => false,
        }
    }

    fn left(&self, kept: &mut Self::State, shell: &mut Shell<'_, M>) -> bool {
        self.settle(kept, shell);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whole numbers up to nine.
    struct Digit;

    impl Rule for Digit {
        type Value = i32;

        fn read(&self, words: &str) -> Option<i32> {
            words.parse().ok()
        }

        fn written(&self, value: i32) -> String {
            value.to_string()
        }

        fn holds(&self, value: i32) -> bool {
            (0..10).contains(&value)
        }

        fn within(&self, value: i32) -> i32 {
            value.clamp(0, 9)
        }

        fn stepped(&self, value: Option<i32>, up: bool, _stride: Stride) -> Option<i32> {
            Some(self.within(value.unwrap_or(0) + if up { 1 } else { -1 }))
        }
    }

    /// The value changes on its own while letters are typed (undo, another place): the letters are
    /// old and give way. A view built for any other reason leaves them.
    #[test]
    fn letters_give_way_to_a_value_that_changed_on_its_own() {
        let field = |value| Typing::new(Digit, Some(value), |_| ());
        let mut kept = Kept {
            letters: Some(Letters {
                words: "1".to_owned(),
                over: Some(5),
            }),
            ..field(5).begin()
        };
        field(5).renew(&mut kept);
        assert!(kept.letters.is_some());
        kept.said = Some(1);
        field(1).renew(&mut kept);
        assert!(kept.letters.is_some(), "it is what the letters said");
        field(9).renew(&mut kept);
        assert!(kept.letters.is_none());
    }
}
