//! A colour to choose (`<input type="color">`): a key with the colour and its code, and a panel under
//! it with a square of its saturation and brightness, its hue, how opaque it is, the code to type
//! and the colours at hand.
//!
//! ```ignore
//! color_picker(&WORDS, self.ink)
//!     .name("Ink")
//!     .swatches(self.recent.clone())
//!     .on_change(Message::Ink)
//! ```
//!
//! | Web | Kit |
//! |---|---|
//! | `<input type="color">` | [`color_picker`] |
//! | the same with `alpha` | [`ColorPicker::alpha`] |
//! | `<datalist>` of colours at hand | [`ColorPicker::swatches`] |
//! | `input` event | [`ColorPicker::on_change`] |
//! | `change` event | [`ColorPicker::on_release`] |
//! | `disabled` | [`ColorPicker::disabled`] |
//!
//! [`panel`] is what opens, to stand in a page by itself or in a [`popover`] at
//! anything else. Ready colours alone are a row of [`swatch_pick`](super::swatch_pick).

use std::borrow::Cow;

use iced::advanced::Shell;
use iced::widget::{Column, Row};
use iced::{Color, Element, Length, Size};

use super::popover::popover;
use super::slider::slider;
use super::swatch_pick::{Form, swatch_pick};
use super::word::word;
use crate::light::alpha;
use crate::meaning::{Meaning, Role, meant};
use crate::standard::scale;
use crate::state::Status;
use crate::stateful::{Stateful, stateful};
use crate::theme::accent::{from_hsv, to_hsv};
use crate::typed::{Dress, Rule, Stride, Typing};

mod area;

/// As wide as a page of a calendar.
const WIDTH: f32 = 7.0 * scale::SPACE_7;
const AREA_H: f32 = 4.0 * scale::SPACE_7;
const GAP: f32 = scale::SPACE_2;
const SWATCH: f32 = scale::SPACE_5;
/// The colours of the track of a hue, one for each sixth of the circle and the first again.
const HUES: u8 = 6;

/// What the parts of the panel are, in the language of the application: they are for a reader of the
/// window and not drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Words {
    /// The square of saturation and brightness.
    pub shade: &'static str,
    /// The slider of the hue.
    pub hue: &'static str,
    /// The slider of how opaque it is.
    pub opacity: &'static str,
    /// The field of the code.
    pub code: &'static str,
}

impl Words {
    /// In English.
    pub const ENGLISH: Self = Self {
        shade: "Saturation and brightness",
        hue: "Hue",
        opacity: "Opacity",
        code: "Code",
    };
}

/// What a picker and its panel are told alike.
struct Told<'a, M> {
    words: &'static Words,
    value: Color,
    alpha: bool,
    swatches: Vec<Color>,
    on_change: Option<Box<dyn Fn(Color) -> M + 'a>>,
    on_release: Option<M>,
}

impl<M> Told<'_, M> {
    fn new(words: &'static Words, value: Color) -> Self {
        Self {
            words,
            value,
            alpha: false,
            swatches: Vec::new(),
            on_change: None,
            on_release: None,
        }
    }
}

/// A key that opens a panel of colours; see the [module](self). Becomes an element with `into()`.
#[must_use]
pub struct ColorPicker<'a, M> {
    told: Told<'a, M>,
    name: Cow<'a, str>,
    status: Option<Status>,
}

/// A key with the colour `value` that opens a [`panel`] to change it.
#[doc(alias("input type=color", "colour picker", "color well"))]
pub fn color_picker<'a, M>(words: &'static Words, value: Color) -> ColorPicker<'a, M> {
    ColorPicker {
        told: Told::new(words, value),
        name: Cow::Borrowed(""),
        status: None,
    }
}

/// The panel of a [`color_picker`], open in its place. Becomes an element with `into()`.
#[must_use]
pub struct Panel<'a, M>(Told<'a, M>);

/// The panel of the colour `value`.
pub fn panel<'a, M>(words: &'static Words, value: Color) -> Panel<'a, M> {
    Panel(Told::new(words, value))
}

impl<'a, M> Panel<'a, M> {
    /// The colour changed (`input`), at every move of the hand. Without it the panel only shows.
    pub fn on_change(mut self, message: impl Fn(Color) -> M + 'a) -> Self {
        self.0.on_change = Some(Box::new(message));
        self
    }

    /// The end of a change (`change`): the hand let go, the code was entered, a swatch was taken.
    pub fn on_release(mut self, message: M) -> Self {
        self.0.on_release = Some(message);
        self
    }

    /// How opaque the colour is may be chosen too. Without it that stays as given.
    pub fn alpha(mut self, alpha: bool) -> Self {
        self.0.alpha = alpha;
        self
    }

    /// Colours at hand, to be taken with a press.
    pub fn swatches(mut self, colours: impl IntoIterator<Item = Color>) -> Self {
        self.0.swatches = colours.into_iter().collect();
        self
    }
}

impl<'a, M> ColorPicker<'a, M> {
    /// The colour changed (`input`), at every move of the hand. Without it the key is disabled.
    pub fn on_change(mut self, message: impl Fn(Color) -> M + 'a) -> Self {
        self.told.on_change = Some(Box::new(message));
        self
    }

    /// The end of a change (`change`): the hand let go, the code was entered, a swatch was taken.
    pub fn on_release(mut self, message: M) -> Self {
        self.told.on_release = Some(message);
        self
    }

    /// How opaque the colour is may be chosen too. Without it that stays as given.
    pub fn alpha(mut self, alpha: bool) -> Self {
        self.told.alpha = alpha;
        self
    }

    /// Colours at hand, to be taken with a press.
    pub fn swatches(mut self, colours: impl IntoIterator<Item = Color>) -> Self {
        self.told.swatches = colours.into_iter().collect();
        self
    }

    /// What has the colour ("Ink"), for a reader of the window.
    pub fn name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// The key drawn in `status` whatever the mouse does (reference sheets).
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }

    /// Switched off (`disabled`): it shows its colour and does not open.
    pub fn disabled(self, disabled: bool) -> Self {
        if disabled {
            self.status(Status::Disabled)
        } else {
            self
        }
    }
}

impl<'a, M: Clone + 'a> From<ColorPicker<'a, M>> for Element<'a, M> {
    fn from(part: ColorPicker<'a, M>) -> Self {
        let ColorPicker { told, name, status } = part;
        let live = told.on_change.is_some() && status != Some(Status::Disabled);
        let code = Code { alpha: told.alpha }.written(told.value);
        let mut key = word(code.clone()).dot(told.value);
        if live {
            key = key.opens();
        }
        if let Some(status) = status {
            key = key.status(status);
        }
        let key = meant(
            key,
            Meaning::new(Role::Button, name.as_ref())
                .value(code)
                .disabled(!live),
        );
        if live {
            popover(key, move || Panel(told).into()).name(name).into()
        } else {
            key
        }
    }
}

/// The code of a colour, as a field reads it.
#[derive(Clone, Copy)]
struct Code {
    alpha: bool,
}

impl Code {
    /// The colour of `words` with one of these numbers of digits.
    fn of(words: &str, long: &[usize]) -> Option<Color> {
        let words = words.trim();
        let digits = words.strip_prefix('#').unwrap_or(words);
        (long.contains(&digits.len()))
            .then(|| digits.parse().ok())
            .flatten()
    }
}

impl Rule for Code {
    type Value = Color;

    /// While it is typed only a whole code is a colour: the short `#f80` is also the start of
    /// `#f80000`.
    fn read(&self, words: &str) -> Option<Color> {
        Self::of(words, if self.alpha { &[6, 8] } else { &[6] })
    }

    fn finished(&self, words: &str) -> Option<Color> {
        Self::of(words, if self.alpha { &[3, 4, 6, 8] } else { &[3, 6] })
    }

    fn written(&self, value: Color) -> String {
        if self.alpha {
            value.to_string()
        } else {
            alpha(value, 1.0).to_string()
        }
    }

    fn holds(&self, _value: Color) -> bool {
        true
    }

    fn within(&self, value: Color) -> Color {
        value
    }

    fn stepped(&self, _value: Option<Color>, _up: bool, _stride: Stride) -> Option<Color> {
        None
    }

    fn wrong(&self, words: &str) -> bool {
        let words = words.trim();
        let digits = words.strip_prefix('#').unwrap_or(words);
        let most = if self.alpha { 8 } else { 6 };
        digits.len() > most || !digits.chars().all(|one| one.is_ascii_hexdigit())
    }
}

/// The colour as the panel moves it. Kept apart from the application's: black has no saturation and
/// grey no hue, and the ring and the thumb must not leave their places there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Shade {
    hue: f32,
    saturation: f32,
    brightness: f32,
    opacity: f32,
}

impl Shade {
    fn of(colour: Color) -> Self {
        let (hue, saturation, brightness) = to_hsv(colour);
        Self {
            hue,
            saturation,
            brightness,
            opacity: colour.a,
        }
    }

    fn colour(self) -> Color {
        alpha(
            from_hsv(self.hue, self.saturation, self.brightness),
            self.opacity,
        )
    }

    /// Whether it is `colour` as a screen shows it.
    fn is(self, colour: Color) -> bool {
        self.colour().into_rgba8() == colour.into_rgba8()
    }
}

/// What the parts of the panel say.
#[derive(Clone)]
pub(crate) enum Act {
    At(Shade),
    /// The code was typed.
    Is(Color),
    /// A swatch was taken.
    Took(Color),
    LetGo,
}

impl<'a, M: Clone + 'a> Stateful<'a, M> for Panel<'a, M> {
    type State = Shade;
    type Event = Act;

    fn begin(&self) -> Shade {
        Shade::of(self.0.value)
    }

    fn renew(&self, shade: &mut Shade) {
        if !shade.is(self.0.value) {
            *shade = Shade::of(self.0.value);
        }
    }

    fn view(&self, shade: &Shade) -> Element<'a, Act> {
        let (told, shade) = (&self.0, *shade);
        let live = told.on_change.is_some();
        let whole = alpha(shade.colour(), 1.0);
        let square = area::area(
            shade.hue,
            (shade.saturation, shade.brightness),
            told.words.shade,
            Size::new(WIDTH, AREA_H),
            live.then_some(move |saturation, brightness| {
                Act::At(Shade {
                    saturation,
                    brightness,
                    ..shade
                })
            }),
            Act::LetGo,
        );
        let scale_of = |value: f32, stops, name, to: fn(Shade, f32) -> Shade| {
            slider(value, whole)
                .track(stops)
                .name(name)
                .on_change(move |value| Act::At(to(shade, value)))
                .on_release(Act::LetGo)
                .disabled(!live)
        };
        let hues = (0..=HUES)
            .map(|at| from_hsv(f32::from(at) / f32::from(HUES), 1.0, 1.0))
            .collect();
        let hue = scale_of(shade.hue, hues, told.words.hue, |shade, hue| Shade {
            hue,
            ..shade
        })
        .default_value(shade.hue);
        let mut page = Column::new().push(square).push(hue);
        if told.alpha {
            let stops = vec![alpha(whole, 0.0), whole];
            let opacity = scale_of(
                shade.opacity,
                stops,
                told.words.opacity,
                |shade, opacity| Shade { opacity, ..shade },
            );
            page = page.push(opacity.default_value(1.0));
        }
        let mut code = Typing::new(Code { alpha: told.alpha }, Some(shade.colour()), Act::Is);
        code.on_release = Some(Act::LetGo);
        code.dress = Dress {
            name: Some(told.words.code.to_string()),
            role: Role::TextInput,
            arrows: false,
            status: (!live).then_some(Status::Disabled),
            ..Dress::default()
        };
        page = page.push(code.view());
        if !told.swatches.is_empty() {
            let picks = told.swatches.iter().map(|colour| {
                let mut pick = swatch_pick(*colour, SWATCH, Form::Square, Act::Took(*colour))
                    .contrast()
                    .checked(shade.is(*colour));
                if !live {
                    pick = pick.status(Status::Disabled);
                }
                pick.into()
            });
            page = page.push(Row::with_children(picks).spacing(scale::SPACE_1).wrap());
        }
        page.spacing(GAP).width(Length::Fixed(WIDTH)).into()
    }

    fn update(&self, shade: &mut Shade, act: Act, shell: &mut Shell<'_, M>) {
        let (next, ends) = match act {
            Act::At(next) => (next, false),
            // Without an opacity of its own the code says nothing of it.
            Act::Is(colour) if !self.0.alpha => (Shade::of(alpha(colour, shade.opacity)), false),
            Act::Is(colour) => (Shade::of(colour), false),
            Act::Took(colour) => (Shade::of(colour), true),
            Act::LetGo => (*shade, true),
        };
        let was = std::mem::replace(shade, next);
        if let Some(on_change) = self.0.on_change.as_ref().filter(|_| !next.is(was.colour())) {
            shell.publish(on_change(next.colour()));
        }
        if let Some(message) = self.0.on_release.clone().filter(|_| ends) {
            shell.publish(message);
        }
    }
}

impl<'a, M: Clone + 'a> From<Panel<'a, M>> for Element<'a, M> {
    fn from(part: Panel<'a, M>) -> Self {
        stateful(part)
    }
}

#[cfg(test)]
mod tests {
    use iced::Point;
    use iced::keyboard::key::Named;

    use super::*;
    use crate::parts::slider::HEIGHT;
    use crate::standard;
    use crate::testing::touch::{Step, escape, key, live, moved, press, release, typed};

    const ROOM: Size = Size::new(260.0, 320.0);
    const AWAY: Point = Point::new(250.0, 310.0);
    const RED: Color = Color {
        r: 1.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };

    #[derive(Debug, Clone, PartialEq)]
    enum Msg {
        /// The code of the colour.
        Is(String),
        Done,
    }

    fn is(code: &str) -> Msg {
        Msg::Is(code.to_string())
    }

    fn colour(code: &str) -> Color {
        code.parse().expect("a colour")
    }

    fn says(value: &str, change: fn(Picked) -> Picked, steps: &[Step]) -> Vec<Msg> {
        live(
            &mut colour(value),
            |value| {
                let part = panel(&Words::ENGLISH, *value)
                    .on_change(|colour| Msg::Is(colour.to_string()))
                    .on_release(Msg::Done);
                change(part).into()
            },
            |value, message| {
                if let Msg::Is(code) = message {
                    *value = colour(code);
                }
            },
            ROOM,
            steps,
        )
    }

    type Picked = Panel<'static, Msg>;

    fn same(part: Picked) -> Picked {
        part
    }

    /// The middle of the slider number `at` under the square, across at `x`.
    fn slider_at(at: usize, x: f32) -> Point {
        Point::new(x, AREA_H + GAP + (HEIGHT + GAP) * at as f32 + HEIGHT / 2.0)
    }

    fn click(at: Point) -> [Step; 3] {
        [moved(at), press(at), release(at)]
    }

    #[test]
    fn a_colour_goes_there_and_back() {
        for code in [
            "#ff0000", "#1e90ff", "#808080", "#000000", "#ffffff", "#336699",
        ] {
            let (h, s, v) = to_hsv(colour(code));
            assert_eq!(from_hsv(h, s, v).to_string(), code);
        }
        assert_eq!(to_hsv(RED), (0.0, 1.0, 1.0));
    }

    /// The square goes from white at the top left to the hue at the top right and to black below;
    /// the end of the move is told once.
    #[test]
    fn the_square_gives_saturation_and_brightness() {
        let mut steps = vec![press(Point::new(0.0, 0.0))];
        steps.push(moved(Point::new(WIDTH / 2.0, 0.0)));
        steps.push(moved(Point::new(WIDTH * 2.0, AREA_H / 2.0)));
        steps.push(release(AWAY));
        assert_eq!(
            says("#ff0000", same, &steps),
            [is("#ffffff"), is("#ff8080"), is("#800000"), Msg::Done]
        );
        // Esc puts it back.
        steps.truncate(2);
        steps.push(escape(AWAY, false));
        assert_eq!(
            says("#ff0000", same, &steps),
            [is("#ffffff"), is("#ff8080"), is("#ff0000"), Msg::Done]
        );
    }

    /// The arrows go over the square as they point, and the way ends when the key comes up.
    #[test]
    fn the_square_goes_by_the_arrows() {
        use iced::Event;
        use iced::keyboard::{Event as Of, Key, Location, Modifiers, key::Physical};
        let up = |named| {
            let key = Key::Named(named);
            let event = Of::KeyReleased {
                key: key.clone(),
                modified_key: key,
                physical_key: Physical::Unidentified(iced::keyboard::key::NativeCode::Unidentified),
                location: Location::Standard,
                modifiers: Modifiers::empty(),
            };
            (Event::Keyboard(event), AWAY)
        };
        let middle = Point::new(WIDTH / 2.0, AREA_H / 2.0);
        let mut steps = click(middle).to_vec();
        steps.extend([
            key(AWAY, Named::ArrowRight),
            up(Named::ArrowRight),
            key(AWAY, Named::ArrowDown),
            up(Named::ArrowDown),
        ]);
        let said = says("#ff0000", same, &steps);
        let at = |s, v| Msg::Is(from_hsv(0.0, s, v).to_string());
        assert_eq!(
            said,
            [
                at(0.5, 0.5),
                Msg::Done,
                at(0.52, 0.5),
                Msg::Done,
                at(0.52, 0.48),
                Msg::Done
            ]
        );
    }

    /// Black has no hue in it, and the hue chosen before stays for the way back.
    #[test]
    fn the_hue_outlives_black() {
        let steps = [
            press(Point::new(WIDTH - 1.0, AREA_H - 0.01)),
            moved(Point::new(WIDTH, AREA_H)),
            moved(Point::new(WIDTH, 0.0)),
            release(AWAY),
        ];
        let said = says("#0000ff", same, &steps);
        assert_eq!(said[said.len() - 2..], [is("#0000ff"), Msg::Done]);
        let hue = click(slider_at(0, WIDTH / 2.0));
        assert_eq!(says("#000000", same, &hue), [Msg::Done]);
        assert_eq!(says("#ff0000", same, &hue), [is("#00ffff"), Msg::Done]);
    }

    /// How opaque it is may be chosen only where that is asked for, and the code has it then.
    #[test]
    fn opacity_is_asked_for() {
        let steps = click(slider_at(1, WIDTH / 2.0));
        assert_eq!(
            says("#ff0000", |part| part.alpha(true), &steps),
            [is("#ff000080"), Msg::Done]
        );
        assert_eq!(
            Code { alpha: false }.written(colour("#ff000080")),
            "#ff0000"
        );
        assert_eq!(
            Code { alpha: true }.written(colour("#ff000080")),
            "#ff000080"
        );
    }

    /// A code is a colour when it is whole; a short one when the person is done with it.
    #[test]
    fn a_code_is_typed() {
        let field = slider_at(1, 20.0) + iced::Vector::new(0.0, scale::SPACE_1);
        let write = |words: &str| {
            let mut steps = click(field).to_vec();
            steps.push(key(field, Named::End));
            steps.extend((0..9).map(|_| key(field, Named::Backspace)));
            steps.extend(words.chars().map(|one| typed(field, &one.to_string())));
            steps
        };
        assert_eq!(says("#ff0000", same, &write("#1e90ff")), [is("#1e90ff")]);
        let mut short = write("0f0");
        assert_eq!(says("#ff0000", same, &short), []);
        short.push(key(field, Named::Enter));
        assert_eq!(says("#ff0000", same, &short), [is("#00ff00"), Msg::Done]);
        let mut wrong = write("#12345g");
        wrong.push(press(AWAY));
        assert_eq!(says("#ff0000", same, &wrong), []);
    }

    /// A colour at hand is taken with a press.
    #[test]
    fn a_swatch_is_taken() {
        let code = standard::FIELD.live().height;
        let at = slider_at(1, SWATCH / 2.0).y - HEIGHT / 2.0 + code + GAP + SWATCH / 2.0;
        assert_eq!(
            says(
                "#ff0000",
                |part| part.swatches(["#00ff00", "#0000ff"].map(colour)),
                &click(Point::new(SWATCH / 2.0, at))
            ),
            [is("#00ff00"), Msg::Done]
        );
    }

    /// The key opens the panel, and one that is switched off does not.
    #[test]
    fn the_key_opens_the_panel() {
        let run = |off: bool| {
            let square = Point::new(WIDTH / 2.0, 80.0);
            let mut steps = click(Point::new(20.0, 12.0)).to_vec();
            steps.extend(click(square));
            live(
                &mut (),
                |()| {
                    color_picker(&Words::ENGLISH, RED)
                        .on_change(|colour| colour)
                        .disabled(off)
                        .into()
                },
                |(), _| {},
                ROOM,
                &steps,
            )
            .len()
        };
        assert_eq!((run(false), run(true)), (1, 0));
    }
}
