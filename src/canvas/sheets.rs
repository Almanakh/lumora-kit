//! A canvas in sheets. A shape filled in a `Frame` becomes a mesh: triangles counted on the processor,
//! again each time the canvas is scrolled or changes its size. A canvas of a few hundred notes pays
//! milliseconds for that. A [`Stamp`] is a rectangle the graphics card rounds, borders and shades by
//! itself: thousands of them cost what a few dozen meshes do.
//!
//! A plain `Canvas` can only show meshes, and in one layer they lie over every stamp. [`sheets`] shows
//! a program that says its drawing in [`Sheet`]s, from the bottom up: a mesh, or a stack of stamps in
//! a layer of its own.

use std::rc::Rc;

use iced::advanced::renderer::{Quad, Renderer as _};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, renderer};
use iced::widget::canvas::{self, Canvas, Geometry};
use iced::{
    Background, Border, Color, Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector,
    mouse,
};

/// One rectangle of a stack: its place on the canvas, its border, its fill.
pub type Stamp = (Quad, Background);

/// One sheet of a canvas.
#[derive(Debug)]
pub enum Sheet {
    /// What a frame has drawn.
    Mesh(Geometry),
    /// Stamps, the last one on top, cut by the rectangle.
    Stamps(Rectangle, Rc<[Stamp]>),
}

/// A canvas program whose drawing is a stack of sheets.
pub trait Program<M>: canvas::Program<M> {
    /// The sheets of one frame, the lowest first.
    fn sheets(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<Sheet>;
}

/// The canvas of `program`, as large as its place.
pub fn sheets<'a, M: 'a, P: Program<M>>(program: &'a P) -> Element<'a, M> {
    Element::new(Sheets {
        canvas: Canvas::new(program)
            .width(Length::Fill)
            .height(Length::Fill),
        program,
    })
}

/// A flat rectangle of `color`.
pub fn flat(shape: Rectangle, color: Color) -> Stamp {
    (
        Quad {
            bounds: shape,
            ..Quad::default()
        },
        color.into(),
    )
}

/// A rectangle with corners of `radius` and an edge `hair` wide inside it.
pub fn plate(
    shape: Rectangle,
    radius: f32,
    (edge, hair): (Color, f32),
    fill: impl Into<Background>,
) -> Stamp {
    (
        Quad {
            bounds: shape,
            border: Border {
                color: edge,
                width: hair,
                radius: radius.into(),
            },
            ..Quad::default()
        },
        fill.into(),
    )
}

struct Sheets<'a, M, P: Program<M>> {
    /// Hears the mouse and keeps the state, as any canvas.
    canvas: Canvas<&'a P, M>,
    program: &'a P,
}

impl<M, P: Program<M>> Widget<M, Theme, Renderer> for Sheets<'_, M, P> {
    fn tag(&self) -> tree::Tag {
        self.canvas.tag()
    }

    fn state(&self) -> tree::State {
        self.canvas.state()
    }

    fn size(&self) -> Size<Length> {
        Widget::size(&self.canvas)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.canvas.layout(tree, renderer, limits)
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
        Widget::update(
            &mut self.canvas,
            tree,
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
        renderer: &Renderer,
    ) -> mouse::Interaction {
        Widget::mouse_interaction(&self.canvas, tree, layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let Some(seen) = bounds.intersection(viewport) else {
            return;
        };
        if bounds.width < 1.0 || bounds.height < 1.0 {
            return;
        }
        let state = tree.state.downcast_ref::<P::State>();
        let shift = Vector::new(bounds.x, bounds.y);
        let seen = seen - shift;
        renderer.with_translation(shift, |renderer| {
            let sheets = self.program.sheets(state, renderer, bounds, cursor);
            paint(renderer, sheets, seen);
        });
    }
}

/// Draws `sheets` from the bottom up. Meshes lie over the stamps of their own layer, so stamps open a
/// layer, and so do the meshes that come after them; stamps cut the same way share one.
fn paint(renderer: &mut Renderer, sheets: Vec<Sheet>, seen: Rectangle) {
    use iced::advanced::graphics::geometry::Renderer as _;
    let mut sheets = sheets.into_iter().peekable();
    while let Some(Sheet::Mesh(mesh)) = sheets.next_if(|sheet| matches!(sheet, Sheet::Mesh(_))) {
        renderer.draw_geometry(mesh);
    }
    while let Some(sheet) = sheets.next() {
        match sheet {
            Sheet::Stamps(cut, stamps) => {
                let same =
                    |sheet: &Sheet| matches!(sheet, Sheet::Stamps(other, _) if *other == cut);
                let mut stack = vec![stamps];
                while let Some(Sheet::Stamps(_, more)) = sheets.next_if(same) {
                    stack.push(more);
                }
                let Some(cut) = cut.intersection(&seen) else {
                    continue;
                };
                renderer.with_layer(cut, |renderer| {
                    for (quad, fill) in stack.iter().flat_map(|stamps| stamps.iter()) {
                        renderer.fill_quad(*quad, *fill);
                    }
                });
            }
            Sheet::Mesh(first) => renderer.with_layer(seen, |renderer| {
                renderer.draw_geometry(first);
                while let Some(Sheet::Mesh(mesh)) =
                    sheets.next_if(|sheet| matches!(sheet, Sheet::Mesh(_)))
                {
                    renderer.draw_geometry(mesh);
                }
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::Point;

    /// A mesh, stamps to the right of its middle, a mesh over both in the lower half.
    struct Stack;

    impl canvas::Program<()> for Stack {
        type State = ();

        fn draw(
            &self,
            _: &(),
            _: &Renderer,
            _: &Theme,
            _: Rectangle,
            _: mouse::Cursor,
        ) -> Vec<Geometry> {
            Vec::new()
        }
    }

    impl Program<()> for Stack {
        fn sheets(
            &self,
            _: &(),
            renderer: &Renderer,
            bounds: Rectangle,
            _: mouse::Cursor,
        ) -> Vec<Sheet> {
            let mesh = |top: f32, color: Color| {
                let mut frame = canvas::Frame::new(renderer, bounds.size());
                frame.fill_rectangle(Point::new(0.0, top), bounds.size(), color);
                Sheet::Mesh(frame.into_geometry())
            };
            let whole = Rectangle::with_size(bounds.size());
            let right = Rectangle {
                x: 20.0,
                width: 10.0,
                ..whole
            };
            // The stamp is as large as the canvas: its cut keeps it from ten points at the right.
            let stamps = Sheet::Stamps(right, vec![flat(whole, Color::WHITE)].into());
            vec![mesh(0.0, Color::BLACK), stamps, mesh(20.0, Color::BLACK)]
        }
    }

    #[test]
    fn a_sheet_lies_over_the_ones_before_it() {
        let size = Size::new(40.0, 40.0);
        let shot = crate::testing::pixels(sheets(&Stack), size, 1.0);
        let at = |x: usize, y: usize| {
            let first = (y * 40 + x) * 4;
            [shot[first], shot[first + 1], shot[first + 2]]
        };
        assert_eq!(at(10, 10), [0; 3], "the first mesh");
        assert_eq!(at(25, 10), [255; 3], "the stamp over it");
        assert_eq!(at(35, 10), [0; 3], "the stamp is cut");
        assert_eq!(at(25, 30), [0; 3], "the last mesh over the stamp");
    }
}
