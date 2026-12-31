//! The square of a colour picker: the hue at every saturation across and every brightness up, with a
//! ring at the one that is taken.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::keyboard::{self, Key, key::Named};
use iced::{
    Background, Border, Color, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme,
    mouse, touch,
};

use crate::chosen;
use crate::hand::{End, Hand, Words};
use crate::meaning::{Meaning, Role, meant};
use crate::standard::{self, Radius, scale};
use crate::theme::accent::from_hsv;
use crate::value_keys::{Act, Keys};

/// The ring at the colour that is taken.
const RING: f32 = scale::SPACE_3_5;

/// Of the hue `hue`, the colour of the saturation and brightness `at`.
pub(super) fn area<'a, M: Clone + 'a>(
    hue: f32,
    at: (f32, f32),
    name: &str,
    size: Size,
    on_change: Option<impl Fn(f32, f32) -> M + 'a>,
    on_release: M,
) -> Element<'a, M> {
    let live = on_change.is_some();
    let share = |value: f32| format!("{:.0} %", value * 100.0);
    meant(
        Element::new(Area {
            hue,
            at,
            size,
            on_change: on_change.map(|change| Box::new(change) as Change<'a, M>),
            on_release,
        }),
        Meaning::new(Role::Slider, name)
            .value(format!("{}, {}", share(at.0), share(at.1)))
            .disabled(!live),
    )
}

type Change<'a, M> = Box<dyn Fn(f32, f32) -> M + 'a>;

struct Area<'a, M> {
    hue: f32,
    /// The saturation and the brightness.
    at: (f32, f32),
    size: Size,
    on_change: Option<Change<'a, M>>,
    on_release: M,
}

#[derive(Default)]
struct State {
    hand: Hand,
    keys: Keys,
    /// Where the ring was when the hand took it.
    before: (f32, f32),
}

impl<M> Area<'_, M> {
    fn say(&self, state: &mut State, bounds: Rectangle, to: Point, shell: &mut Shell<'_, M>) {
        let share = |to: f32, from: f32, long: f32| ((to - from) / long.max(1.0)).clamp(0.0, 1.0);
        let at = (
            share(to.x, bounds.x, bounds.width),
            1.0 - share(to.y, bounds.y, bounds.height),
        );
        if let Some(change) = self.on_change.as_ref().filter(|_| at != self.at) {
            state.hand.changed();
            shell.publish(change(at.0, at.1));
        }
        shell.request_redraw();
        shell.capture_event();
    }
}

impl<M: Clone> Widget<M, Theme, Renderer> for Area<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.size.width.into(), self.size.height.into())
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, self.size.width, self.size.height)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.on_change.is_some() {
            let state = tree.state.downcast_mut::<State>();
            operation.focusable(None, layout.bounds(), &mut state.keys);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        let before = state.before;
        let end = state.hand.end(event, shell, |_| Words {
            back: (self.on_change.as_ref()).map(|change| change(before.0, before.1)),
            release: Some(self.on_release.clone()),
            cancel: None,
        });
        let Some(change) = &self.on_change else {
            return;
        };
        if matches!(end, End::Done | End::Echo) {
            return;
        }
        // The arrows go over the square as they point: across it is the saturation, up the brightness.
        let up = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::ArrowUp | Named::ArrowDown),
                ..
            })
        );
        let value = if up { self.at.1 } else { self.at.0 };
        match state.keys.key(event, value, value) {
            Act::Set(to) => {
                let at = if up { (self.at.0, to) } else { (to, self.at.1) };
                if at != self.at {
                    shell.publish(change(at.0, at.1));
                }
                shell.capture_event();
                shell.request_redraw();
            }
            Act::Release => shell.publish(self.on_release.clone()),
            Act::Leave => {
                shell.capture_event();
                shell.request_redraw();
            }
            Act::Pass => {}
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                let over = cursor.position_over(bounds);
                if state.keys.click(over.is_some()) {
                    shell.request_redraw();
                }
                if let Some(to) = over {
                    state.before = self.at;
                    state.hand.take(0.0, 0.0);
                    self.say(state, bounds, to, shell);
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { position })
            | Event::Touch(touch::Event::FingerMoved { position, .. })
                if state.hand.holds() =>
            {
                self.say(
                    state,
                    bounds,
                    crate::pointer::here(cursor, *position),
                    shell,
                );
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        let held = tree.state.downcast_ref::<State>().hand.holds();
        if held || (self.on_change.is_some() && cursor.is_over(layout.bounds())) {
            mouse::Interaction::Crosshair
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = standard::snap_rect(layout.bounds());
        let mut quad = |bounds, border, ground: Background| {
            renderer.fill_quad(
                Quad {
                    bounds,
                    border,
                    ..Quad::default()
                },
                ground,
            );
        };
        let round = Border {
            radius: Radius::Mark.live().into(),
            ..Border::default()
        };
        for ground in crate::finish::shades(self.hue) {
            quad(bounds, round, ground);
        }
        let [white, dark] = crate::finish::mark_on_any();
        let centre = Point::new(
            self.at.0.mul_add(bounds.width, bounds.x),
            (1.0 - self.at.1).mul_add(bounds.height, bounds.y),
        );
        let ring = |side: f32, width: f32, color: Color, fill: Color| {
            let corner = side / 2.0;
            (
                Rectangle::new(
                    Point::new(centre.x - corner, centre.y - corner),
                    Size::new(side, side),
                ),
                Border {
                    color,
                    width,
                    radius: corner.into(),
                },
                Background::from(fill),
            )
        };
        let line = standard::hair();
        let taken = from_hsv(self.hue, self.at.0, self.at.1);
        for (bounds, border, fill) in [
            ring(RING + 2.0 * line, line, dark, Color::TRANSPARENT),
            ring(RING, scale::SPACE_0_5, white, taken),
        ] {
            quad(bounds, border, fill);
        }
        if self.on_change.is_none() {
            crate::finish::veil(renderer, bounds, Radius::Mark.live());
        }
        if tree.state.downcast_ref::<State>().keys.ring() {
            chosen::paint_focus_ring(renderer, bounds, Radius::Mark.live());
        }
    }
}
