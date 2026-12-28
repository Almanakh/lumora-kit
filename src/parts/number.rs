//! The number shown while a value moves: while the value is being moved a plate with
//! the number sits above the knob; after release it stays for [`HOLD`] and fades over
//! [`FADE`] (ease-out). The knob, the slider and volume-style bars share it: a clock
//! ([`Clock`]), a place ([`at`]) and a plate ([`plate`]). The plate looks like a tooltip
//! (`kit::tip`): `on` background, `hair_strong` rim, shadow 0 6 18; mono numbers, `t1`.

use std::time::{Duration, Instant};

use iced::advanced::Shell;
use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::{Border, Color, Point, Rectangle, Renderer, Size, Theme, mouse};

use crate::ink::TEXT_MIN;
use crate::scheme as look;
use crate::state::{Shows, Spot};

/// How long the number stays after the value stopped moving (a hold, not an animation).
pub const HOLD: Duration = Duration::from_millis(800);
/// How long the number fades and how: tokens of the table, `duration-200 ease-out`.
pub const FADE: Duration = crate::standard::scale::DURATION_200;
const EASE_OUT: [f32; 4] = crate::standard::scale::EASE_OUT;
/// The plate sits 6 pixels above the knob; padding as in a tooltip (4 × 8), line 16, body text size.
const GAP: f32 = crate::standard::scale::SPACE_1_5;
const PAD: [f32; 2] = [4.0, 8.0];
const LINE: f32 = 16.0;
const SIZE: f32 = crate::standard::scale::TEXT_SM;

/// How visible the number of a value that last moved at `at` is: what a window shows beside it for the
/// same time goes with it.
pub fn alpha_after(at: Instant) -> f32 {
    if crate::motion::since(at) < HOLD {
        return 1.0;
    }
    let gone = crate::motion::progress(at + HOLD, FADE, EASE_OUT);
    (1.0 - gone).clamp(0.0, 1.0)
}

/// The number's clock: when the value last moved by one whole step.
#[derive(Debug, Clone, Copy, Default)]
pub struct Clock {
    moved_at: Option<Instant>,
}

impl Clock {
    /// The value moved by a whole step: release, wheel, double click, key released.
    pub fn moved(&mut self) {
        self.moved_at = Some(crate::motion::now());
    }

    /// How visible the number is: 1 while `moving` (being dragged, a key held) and for `HOLD` after,
    /// then it fades over `FADE`; 0 means invisible.
    pub fn alpha(&self, moving: bool) -> f32 {
        if moving {
            return 1.0;
        }
        let Some(at) = self.moved_at else {
            return 0.0;
        };
        alpha_after(at)
    }

    /// A window frame (`RedrawRequested`): the number fades by itself, asking for a frame at the end
    /// of the hold and every frame while fading; once gone the clock forgets.
    pub fn redraw<M>(&mut self, moving: bool, shell: &mut Shell<'_, M>) {
        let Some(at) = self.moved_at.filter(|_| !moving) else {
            return;
        };
        let hold = at + HOLD;
        if crate::motion::now() < hold {
            shell.request_redraw_at(hold);
        } else if self.alpha(false) > 0.0 {
            shell.request_redraw();
        } else {
            self.moved_at = None;
        }
    }
}

/// Top left corner of a plate of size `size` above the anchor `anchor` in the window `window`:
/// centred on the anchor, `GAP` above it; `within` is a band the plate does not leave sideways
/// (it shifts inward); near the top of the window it goes below the anchor (`kit::layer::place`).
pub fn at(anchor: Rectangle, within: Option<Rectangle>, size: Size, window: Size) -> Point {
    use crate::layer::{self, Align, Place, Side};
    let place = Place::new(Side::Above, Align::Centre, GAP);
    let place = match within {
        Some(bounds) => place.within(bounds),
        None => place,
    };
    let at = layer::place(anchor, size, window, place);
    Point::new(at.x.round(), at.y.round())
}

/// Above the knob of a bar: the anchor is the point `thumb` across and the band `bar` in height;
/// the plate does not leave the bar sideways.
#[cfg(any(test, feature = "testing"))]
#[doc(hidden)] // Lumora's tests; no semver promise.
pub fn over_thumb(thumb: f32, bar: Rectangle, size: Size, window: Size) -> Point {
    let anchor = Rectangle::new(Point::new(thumb, bar.y), Size::new(0.0, bar.height));
    at(anchor, Some(bar), size, window)
}

/// The number plate with `words` as a layer above the window; `anchor` and `within` are in window
/// coordinates, `alpha` comes from [`Clock::alpha`].
pub fn plate<'b, M>(
    words: String,
    anchor: Rectangle,
    within: Option<Rectangle>,
    alpha: f32,
) -> overlay::Element<'b, M, Theme, Renderer> {
    overlay::Element::new(Box::new(Plate {
        words,
        anchor,
        within,
        alpha,
    }))
}

struct Plate {
    words: String,
    anchor: Rectangle,
    within: Option<Rectangle>,
    alpha: f32,
}

impl<M> overlay::Overlay<M, Theme, Renderer> for Plate {
    fn layout(&mut self, _renderer: &Renderer, bounds: Size) -> layout::Node {
        use iced::advanced::text::{self as core_text, Paragraph as _};
        type Paragraph = <Renderer as core_text::Renderer>::Paragraph;
        let font = look::with(|look| look.fonts.numbers_strong);
        let width = Paragraph::with_text(core_text::Text {
            content: self.words.as_str(),
            bounds: Size::INFINITE,
            size: iced::Pixels(crate::standard::text(SIZE)),
            line_height: core_text::LineHeight::Absolute(iced::Pixels(LINE)),
            font,
            align_x: core_text::Alignment::Default,
            align_y: iced::alignment::Vertical::Top,
            shaping: core_text::Shaping::default(),
            wrapping: core_text::Wrapping::None,
        })
        .min_width()
        .ceil();
        let size = Size::new(width + 2.0 * PAD[1], LINE + 2.0 * PAD[0]);
        layout::Node::new(size).move_to(at(self.anchor, self.within, size, bounds))
    }

    /// The number is visible to text searches: tests find "−6.0 dB".
    fn operate(
        &mut self,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn iced::advanced::widget::Operation,
    ) {
        operation.text(None, layout.bounds(), &self.words);
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
    ) {
        use iced::advanced::text::{self as core_text, Renderer as _};
        let (m, font) = look::with(|look| (look.materials, look.fonts.numbers_strong));
        let fade = |c: Color| crate::motion::fade(c, self.alpha);
        let plate = layout.bounds();
        crate::finish::drop(
            renderer,
            plate,
            crate::parts::surface::TIP_RADIUS,
            6.0,
            18.0,
            fade(m.island_shade),
        );
        renderer.fill_quad(
            Quad {
                bounds: plate,
                border: Border {
                    radius: crate::parts::surface::TIP_RADIUS.into(),
                    width: crate::standard::hair(),
                    color: fade(m.hair_strong),
                },
                ..Quad::default()
            },
            fade(m.on),
        );
        renderer.fill_text(
            core_text::Text {
                content: self.words.clone(),
                bounds: Size::new(plate.width, LINE),
                size: iced::Pixels(crate::standard::text(SIZE)),
                line_height: core_text::LineHeight::Absolute(iced::Pixels(LINE)),
                font,
                align_x: core_text::Alignment::Center,
                align_y: iced::alignment::Vertical::Top,
                shaping: core_text::Shaping::default(),
                wrapping: core_text::Wrapping::None,
            },
            Point::new(plate.center_x(), plate.y + PAD[0]),
            fade(look::with(|look| {
                crate::state::ink(look, Spot::On, Shows::Still, m.t1, TEXT_MIN)
            })),
            plate,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Clock: visible while dragged; after release fully visible for `HOLD`, then fades and is gone after `FADE`.
    #[test]
    fn the_number_holds_then_fades() {
        crate::motion::freeze_now();
        let mut clock = Clock::default();
        assert!(clock.alpha(false) <= 0.0, "not touched, not visible");
        assert!((clock.alpha(true) - 1.0).abs() < f32::EPSILON);
        clock.moved();
        crate::motion::advance(HOLD - Duration::from_millis(1));
        assert!((clock.alpha(false) - 1.0).abs() < f32::EPSILON);
        crate::motion::advance(Duration::from_millis(1) + FADE / 2);
        let half = clock.alpha(false);
        assert!(half > 0.0 && half < 1.0, "fading: {half}");
        crate::motion::advance(FADE);
        assert!(clock.alpha(false) <= 0.0);
    }

    /// Above a knob without a band: centred on the knob, `GAP` above; near the window top, below the knob.
    #[test]
    fn the_plate_stands_over_a_knob_and_under_it_at_the_top() {
        let knob = Rectangle::new(Point::new(100.0, 200.0), Size::new(46.0, 46.0));
        let plate = Size::new(60.0, 24.0);
        let window = Size::new(800.0, 600.0);
        let over = at(knob, None, plate, window);
        assert_eq!(over, Point::new(93.0, 200.0 - GAP - 24.0));
        let top = Rectangle::new(Point::new(100.0, 4.0), Size::new(46.0, 46.0));
        assert!(at(top, None, plate, window).y >= top.y + top.height);
    }
}
