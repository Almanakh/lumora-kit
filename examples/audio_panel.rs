//! Knobs, sliders, a meter and run keys: the parts of an audio window.
//!
//! ```text
//! cargo run --example audio_panel
//! ```

use iced::widget::{column, container, row, space, text};
use iced::{Element, Length, Subscription};
use lumora_kit::icon::{Drawing, Icon};
use lumora_kit::parts::island::island_padded;
use lumora_kit::parts::key::key;
use lumora_kit::parts::knob::knob;
use lumora_kit::parts::knobs::{dial, knob_row};
use lumora_kit::parts::meter::{fill, pair};
use lumora_kit::parts::slider::slider;
use lumora_kit::parts::tray;
use lumora_kit::scheme::{self, Look, Options, Palette};
use lumora_kit::standard::scale;
use lumora_kit::state::Tone;
use lumora_kit::theme;

/// An icon of your own: a name and SVG paths on a grid of 16, filled here.
const PLAY: Icon = Icon::new("play", Drawing::new(16.0, "", "M5.5 3.5v9l7-4.5z"));
const PANEL_W: f32 = 280.0;
const PANEL_H: f32 = 212.0;
/// As tall as what stands beside it.
const METER_H: f32 = 180.0;

#[derive(Debug, Clone, Copy)]
pub enum Message {
    Volume(f32),
    Pan(f32),
    Cutoff(f32),
    Play,
    /// A frame of the window: the meter moves while it plays.
    Frame,
}

pub struct Panel {
    volume: f32,
    /// 0 is left, 0.5 the middle, 1 right.
    pan: f32,
    cutoff: f32,
    playing: bool,
    frames: u32,
}

#[allow(
    clippy::new_without_default,
    reason = "it also sets the look of the window"
)]
impl Panel {
    pub fn new() -> Self {
        scheme::set(Look::build(Palette::dark(), Options::default()));
        Self {
            volume: 0.7,
            pan: 0.5,
            cutoff: 0.6,
            playing: false,
            frames: 0,
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Volume(value) => self.volume = value,
            Message::Pan(value) => self.pan = value,
            Message::Cutoff(value) => self.cutoff = value,
            Message::Play => self.playing = !self.playing,
            Message::Frame => self.frames = self.frames.wrapping_add(1),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.playing {
            iced::window::frames().map(|_| Message::Frame)
        } else {
            Subscription::none()
        }
    }

    /// Peak levels of the two channels, as a fraction of the scale: a stand-in for an engine.
    fn levels(&self) -> (f32, f32) {
        if !self.playing {
            return (0.0, 0.0);
        }
        let swell = (self.frames as f32 * 0.21).sin().abs();
        let peak = self.volume * (0.55 + 0.45 * swell);
        (
            fill(peak * (1.0 - self.pan).min(0.5) * 2.0),
            fill(peak * self.pan.min(0.5) * 2.0),
        )
    }

    pub fn view(&self) -> Element<'_, Message> {
        let accent = theme::accent();
        // A knob with its name and value under it; the row shares the width among them.
        let knobs = knob_row([
            dial(
                knob(self.cutoff, theme::series(2))
                    .default_value(0.6)
                    .on_change(Message::Cutoff),
                "Cutoff",
                format!("{:.1} kHz", cutoff_khz(self.cutoff)),
            ),
            dial(
                knob(self.pan, accent)
                    .bipolar()
                    .default_value(0.5)
                    .on_change(Message::Pan),
                "Pan",
                pan_words(self.pan),
            ),
        ]);

        let (left, right) = self.levels();
        let volume = column![
            row![
                text("Volume").size(scale::TEXT_SM),
                space().width(Length::Fill),
                text(format!("{:.0} %", self.volume * 100.0))
                    .size(scale::TEXT_SM)
                    .color(theme::text_dim()),
            ],
            slider(self.volume, theme::series(0))
                .name("Volume")
                .default_value(0.7)
                .on_change(Message::Volume),
        ]
        .spacing(scale::SPACE_2);
        let run = tray::keys([key(PLAY)
            .name("Play")
            .checked(self.playing)
            .tone(Tone::Live)
            .on_press(Message::Play)
            .into()]);

        let content = row![
            column![knobs, volume, run].spacing(scale::SPACE_4),
            pair(left, right, METER_H),
        ]
        .spacing(scale::SPACE_4);
        // An island fills the room it is given; the container around it says how much that is.
        let panel = container(island_padded(content, false, scale::SPACE_4))
            .width(PANEL_W)
            .height(PANEL_H);
        container(panel).center(Length::Fill).into()
    }
}

/// The cutoff in kHz: each tenth of the turn doubles it, from 20 Hz.
fn cutoff_khz(share: f32) -> f32 {
    0.02 * 2.0_f32.powf(share * 10.0)
}

/// `0.25` → `50 L`.
fn pan_words(pan: f32) -> String {
    let side = ((pan - 0.5) * 200.0).round();
    match side {
        s if s < 0.0 => format!("{:.0} L", -s),
        s if s > 0.0 => format!("{s:.0} R"),
        _ => "Centre".to_owned(),
    }
}

fn main() -> iced::Result {
    iced::application(Panel::new, Panel::update, Panel::view)
        .title("Audio panel")
        .subscription(Panel::subscription)
        .theme(|_: &Panel| iced::Theme::Dark)
        .style(theme::window)
        .window_size((420.0, 300.0))
        .antialiasing(true)
        .run()
}
