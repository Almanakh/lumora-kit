//! The window's status bar: a rule on top and a strip at the bottom of the window.
//! The window builds its bar from this part and the catalogue shows the same one, so
//! the reference holds what a person really sees. The program's words are [`said`];
//! a notice has a lifetime ([`Passing`]).

use std::time::{Duration, Instant};

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Tree, Widget};
use iced::widget::{Text, column, container, rule, text};
use iced::{Color, Element, Length, Padding, Rectangle, Size, Theme, mouse};

use crate::scheme as look;
use crate::theme;

/// Height of the strip without the rule: the height of a list row.
pub const HEIGHT: f32 = crate::standard::ROW_LIST;

/// Inset of the words from the edges of the strip, logical pixels.
const SIDE: f32 = 12.0;

/// The status bar: a rule on top (the theme's own, [`frame_line`], otherwise a plain border) and the strip.
pub fn bar<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    column![line(), strip(content)].width(Length::Fill).into()
}

/// The strip without the rule: above a window dimming layer the rule stays under it, as it was.
pub fn strip<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    container(content)
        .padding(Padding::from([0.0, SIDE]))
        .width(Length::Fill)
        .height(Length::Fixed(HEIGHT))
        .center_y(Length::Fixed(HEIGHT))
        .style(theme::status)
        .clip(true)
        .into()
}

/// The rule under a header and above a status bar: the theme's own or a plain one-pixel border.
pub fn line<'a, M: 'a>() -> Element<'a, M> {
    frame_line(1.0).unwrap_or_else(|| rule::horizontal(1).style(theme::edge).into())
}

/// The program's words in the bar: small font, the bar's colour, one line; a long one is
/// clipped by the cell rather than wrapped.
pub fn said<'a>(words: impl text::IntoFragment<'a>) -> Text<'a> {
    text(words)
        .size(crate::standard::text(crate::standard::scale::TEXT_SM))
        .wrapping(text::Wrapping::None)
}

/// The words cut to `room` pixels: when they do not fit they end with "…" instead of being
/// chopped mid-word by the edge of the bar.
pub fn fit_end(words: &str, room: f32) -> String {
    // One fitting for the kit: `kit::text::fitted` keeps what it cut.
    crate::text::fitted(
        words,
        room,
        crate::measure::Face {
            size: crate::standard::text(crate::standard::scale::TEXT_SM),
            kind: crate::measure::FontKind::Regular,
        },
    )
}

/// A status message across the full width, centred; one that does not fit ends with "…".
pub fn said_fit<'a, M: 'a>(words: String) -> Element<'a, M> {
    iced::widget::responsive(move |size| {
        container(crate::light::world::low_last(said(fit_end(
            &words, size.width,
        ))))
        .width(Length::Fill)
        .center_x(Length::Fill)
        .into()
    })
    .into()
}

#[cfg(any(test, feature = "testing"))]
#[test]
fn a_long_message_ends_with_an_ellipsis_not_a_cut_word() {
    let long = "The archive is being unpacked. The window will open when it is ready";
    let cut = fit_end(long, 120.0);
    assert!(cut.ends_with('…'), "{cut}");
    assert!(cut.len() < long.len());
    assert_eq!(fit_end("Saved", 120.0), "Saved");
}

/// [`said_fit`] with a quiet end: `tail` in `t3`; when both do not fit, the whole is
/// cut at the end as one.
pub fn said_tailed<'a, M: 'a>(head: String, tail: String) -> Element<'a, M> {
    iced::widget::responsive(move |size| {
        let whole = format!("{head}{tail}");
        let cut = fit_end(&whole, size.width);
        let line: Element<'_, M> = if cut == whole {
            let quiet = look::with(|look| look.materials.t3);
            iced::widget::row![said(head.clone()), said(tail.clone()).color(quiet)].into()
        } else {
            said(cut).into()
        };
        container(crate::light::world::low_last(line))
            .width(Length::Fill)
            .center_x(Length::Fill)
            .into()
    })
    .into()
}

/// A status bar with one message in the middle: the catalogue sample and still frames.
#[doc(alias("toast", "footer"))]
pub fn status<'a, M: 'a>(message: impl Into<String>) -> Element<'a, M> {
    bar(container(said(message.into()))
        .width(Length::Fill)
        .center_x(Length::Fill))
}

/// How long a notice lives: long enough to read a short phrase, short enough that an old one
/// does not hang until the next action, when it is no longer true.
pub const PASSING: Duration = Duration::from_secs(4);

/// A notice with a lifetime: the words and when they were said. A refusal, "Undo: ..." and state
/// words ("dragging", "loading") have no lifetime: they stay until an action replaces them or the state ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passing {
    words: String,
    said: Instant,
    life: Duration,
}

impl Passing {
    /// A line said at `said` that stays for the usual time; for tests of the application.
    #[cfg(any(test, feature = "testing"))]
    #[doc(hidden)] // Lumora's tests; no semver promise.
    pub fn new(words: String, said: Instant) -> Self {
        Self::lasting(words, said, PASSING)
    }

    /// Words with a term of their own — the line of a knob turn.
    pub fn lasting(words: String, said: Instant, life: Duration) -> Self {
        Self { words, said, life }
    }

    /// How long the words live from the moment they were said.
    pub fn life(&self) -> Duration {
        self.life
    }

    /// When the lifetime ends.
    pub fn deadline(&self) -> Instant {
        self.said + self.life
    }

    /// The bar shows these words, so the lifetime is theirs; once they change it is forgotten.
    pub fn shown_in(&self, notice: &str) -> bool {
        self.words == notice
    }

    /// Whether the lifetime has ended by `now`.
    pub fn over(&self, now: Instant) -> bool {
        now >= self.deadline()
    }
}

/// The rule under a header and above the status bar, from the theme palette (`Materials::frame`):
/// of height `height`, with a glow that grows with Glow. `None` means the theme has no rule of
/// its own and the caller puts a plain border. It is one part rather than a container with text,
/// so the window layout is the same in every theme (`theme_geometry`).
pub fn frame_line<'a, M: 'a>(height: f32) -> Option<Element<'a, M>> {
    let (line, glow) = look::with(|look| {
        look.materials.frame.map(|line| {
            let strength = f32::from(look.choice.glow) / 100.0;
            let glow = look.materials.frame_glow;
            (
                line,
                Color {
                    a: glow.a * strength,
                    ..glow
                },
            )
        })
    })?;
    Some(Element::new(FrameLine { line, glow, height }))
}

/// Blur of the rule's glow, logical pixels.
const FRAME_BLUR: f32 = 8.0;

struct FrameLine {
    line: Color,
    glow: Color,
    height: f32,
}

impl<M> Widget<M, Theme, iced::Renderer> for FrameLine {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(self.height))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(Length::Fill, self.height, Size::ZERO))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        crate::finish::drop(renderer, layout.bounds(), 0.0, 0.0, FRAME_BLUR, self.glow);
        renderer.fill_quad(
            Quad {
                bounds: layout.bounds(),
                ..Quad::default()
            },
            self.line,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A notice's lifetime: alive before 4 s, over from 4 s; other words are not its lifetime.
    #[test]
    fn a_passing_word_lasts_four_seconds() {
        let said = crate::motion::freeze_now();
        let passing = Passing::new("Copied the report.".to_owned(), said);
        assert!(!passing.over(said + Duration::from_millis(3_999)));
        assert!(passing.over(said + PASSING));
        assert!(passing.shown_in("Copied the report."));
        assert!(!passing.shown_in("Nothing to delete: select a clip first."));
    }
}
