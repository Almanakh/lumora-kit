//! The selection line: one rule for every selectable card, block and strip.
//! In a dark theme it is the selection color itself,
//! 2 px. In the Light theme it is the selection color mixed with black 60 / 40,
//! 2 px, plus a 3 px halo of the selection color at opacity .28 outside: the
//! pure light selection color does not read on white, while a nearly black
//! line would give 16 : 1 and look heavy.

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{Operation, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::{Border, Color, Element, Event, Length, Rectangle, Size, Vector};

use super::scheme::{self as look, Look};

/// Width of the selection line (`ring-2`): the chosen item differs from a hovered one by thickness
/// too.
pub const LINE_W: f32 = 2.0;
/// Width of the halo outside the line in the Light theme.
pub const HALO_W: f32 = 3.0;

/// Selection line and halo (dark themes have no halo).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Chosen {
    /// Color of the selection line.
    pub line: Color,
    /// Color of the halo around the line, if the theme has one.
    pub halo: Option<Color>,
}

/// The selection line of the current look.
pub fn chosen() -> Chosen {
    look::with(of)
}

/// The selection line of look `look`: the selection color is `materials.sel` , the
/// theme's own: the person's accent is for the main button only.
pub fn of(look: &Look) -> Chosen {
    let m = &look.materials;
    Chosen {
        line: crate::theme::mix(m.sel, Color::BLACK, m.sel_ink),
        halo: (m.sel_halo > 0.0).then_some(Color {
            a: m.sel_halo,
            ..m.sel
        }),
    }
}

/// Outline of the panel that is in use: a theme share of the selection color (`Materials::focus_ring`)
/// over the panel, made opaque and fitted (3 : 1 for graphics) to both of its backgrounds: the panel
/// inside and the window outside. A color that passes is kept bit for bit.
pub fn island_edge(look: &Look) -> Color {
    let m = &look.materials;
    let want = crate::theme::mix(m.raise, m.sel, m.focus_ring);
    super::ink::fit(want, &[m.raise, m.base], super::ink::GRAPHIC_MIN)
}

/// Dashed line of a target waiting for a sample: a theme share of the selection color
/// (`Materials::waiting`) over the panel, opaque and fitted to the panel it sits on. A passing color
/// is kept bit for bit.
pub fn waiting_dash(look: &Look) -> Color {
    let m = &look.materials;
    let want = crate::theme::mix(m.raise, m.sel, m.waiting);
    super::ink::fit(want, &[m.raise], super::ink::GRAPHIC_MIN)
}

/// Selection halo around `content` with corner radius `radius` (that of `content`): a [`HALO_W`]
/// ring outside its bounds. `on` means selected; dark themes have no halo and the wrapper draws
/// nothing.
pub fn halo<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    radius: f32,
    on: bool,
) -> Element<'a, M> {
    Element::new(Halo {
        content: content.into(),
        radius,
        on,
    })
}

/// Offset and width of the focus ring.
const RING_GAP: f32 = 1.0;
const RING_W: f32 = 2.0;

/// The kit's focus mark around `bounds` with corner radius `radius` (`outline: 2px solid var(--sel);
/// outline-offset: 1px`): a 2 px selection-color ring 1 px away, leaving the resting look under it
/// unchanged. It is not the same as hover or selection. Used by parts with their own focus and by
/// `focus::press`.
pub fn paint_focus_ring(renderer: &mut iced::Renderer, bounds: Rectangle, radius: f32) {
    let sel = crate::scheme::with(|look| look.materials.sel);
    renderer.fill_quad(
        renderer::Quad {
            bounds: bounds.expand(RING_GAP + RING_W),
            border: Border {
                color: sel,
                width: RING_W,
                radius: (radius + RING_GAP + RING_W).into(),
            },
            ..renderer::Quad::default()
        },
        Color::TRANSPARENT,
    );
}

/// How far the ring reaches beyond the button.
pub(crate) const RING_OUT: f32 = RING_GAP + RING_W;

/// The focus ring as a layer over the window: a button in a tight row is fully visible, but a ring
/// reaching `RING_OUT` beyond it would be clipped by the row. A parent does not clip a layer. The
/// layer takes no mouse input: hover and press stay with the button.
///
/// `button` is the button's place on screen; returns `None` if the button is not fully visible
/// (`viewport` clips it): then the button draws the ring itself, and the ring is clipped together
/// with it instead of hanging over its neighbors.
pub fn focus_ring_layer<'b, M: 'b>(
    button: Rectangle,
    viewport: &Rectangle,
    radius: f32,
) -> Option<overlay::Element<'b, M, iced::Theme, iced::Renderer>> {
    fully_inside(button, viewport)
        .then(|| overlay::Element::new(Box::new(RingLayer { button, radius })))
}

/// Whether button `bounds` is fully visible in `viewport` (half a pixel allowed for rounding).
pub(crate) fn fully_inside(bounds: Rectangle, viewport: &Rectangle) -> bool {
    bounds.x >= viewport.x - 0.5
        && bounds.y >= viewport.y - 0.5
        && bounds.x + bounds.width <= viewport.x + viewport.width + 0.5
        && bounds.y + bounds.height <= viewport.y + viewport.height + 0.5
}

struct RingLayer {
    button: Rectangle,
    radius: f32,
}

impl<M> overlay::Overlay<M, iced::Theme, iced::Renderer> for RingLayer {
    fn layout(&mut self, _renderer: &iced::Renderer, _bounds: Size) -> layout::Node {
        // The layer draws within its own bounds, which include the ring.
        let ring = self.button.expand(RING_OUT);
        layout::Node::new(ring.size()).move_to(ring.position())
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
    ) {
        let ring = layout.bounds();
        let button = Rectangle::new(
            ring.position() + Vector::new(RING_OUT, RING_OUT),
            self.button.size(),
        );
        paint_focus_ring(renderer, button, self.radius);
    }
}

/// The same focus ring on a canvas, for a keyboard target that is drawn by a frame rather than
/// being a widget.
pub fn frame_focus_ring(frame: &mut iced::widget::canvas::Frame, bounds: Rectangle, radius: f32) {
    use iced::widget::canvas::{Path, Stroke};
    let sel = crate::scheme::with(|look| look.materials.sel);
    // The middle of the line is half the ring width outside the offset.
    let ring = bounds.expand(RING_GAP + RING_W / 2.0);
    let path = Path::rounded_rectangle(
        ring.position(),
        ring.size(),
        (radius + RING_GAP + RING_W / 2.0).into(),
    );
    frame.stroke(&path, Stroke::default().with_color(sel).with_width(RING_W));
}

struct Halo<'a, M> {
    content: Element<'a, M>,
    radius: f32,
    on: bool,
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Halo<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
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
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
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
        if self.on
            && let Some(color) = chosen().halo
        {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds().expand(HALO_W),
                    border: Border {
                        color,
                        width: HALO_W,
                        radius: (self.radius + HALO_W).into(),
                    },
                    ..renderer::Quad::default()
                },
                Color::TRANSPARENT,
            );
        }
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Choice;
    use crate::testing::Theme as ThemeName;
    use crate::theme::accent::contrast;

    /// Six ready accents, as an application's settings may offer them.
    const QUICK: [(&str, [u8; 3]); 6] = [
        ("Blue", [0x7a, 0xa7, 0xff]),
        ("Green", [0x5f, 0xd3, 0x8d]),
        ("Violet", [0xb9, 0x96, 0xf0]),
        ("Cyan", [0x5f, 0xc9, 0xe0]),
        ("Pink", [0xf0, 0x8f, 0xb4]),
        ("White", [0xe6, 0xe8, 0xec]),
    ];

    fn look(theme: ThemeName, accent: Option<[u8; 3]>) -> Look {
        crate::testing::build(Choice {
            theme,
            accent,
            ..Choice::default()
        })
    }

    /// The selection is the theme's own tone whatever accent the person has chosen: the line and the
    /// halo do not change with it. In Light the line is at least 3 : 1 against the panel (`raise`)
    /// that cards and blocks lie on, and the halo is the selection color at .28.
    #[test]
    fn the_selection_is_the_themes_own_with_every_accent() {
        for theme in [ThemeName::Dark, ThemeName::Light] {
            let own = of(&look(theme, None));
            for (name, rgb) in QUICK {
                let chosen = of(&look(theme, Some(rgb)));
                assert_eq!(chosen.line, own.line, "{theme:?}, {name}: line");
                assert_eq!(chosen.halo, own.halo, "{theme:?}, {name}: halo");
            }
        }
        let light = look(ThemeName::Light, None);
        let chosen = of(&light);
        let ratio = contrast(chosen.line, light.materials.raise);
        assert!(ratio >= 3.0, "{ratio:.2} : 1");
        let halo = chosen.halo.expect("a halo in Light");
        assert!((halo.a - light.materials.sel_halo).abs() < 1e-6);
        let sel = light.materials.sel;
        assert_eq!((halo.r, halo.g, halo.b), (sel.r, sel.g, sel.b));
    }
}
