//! A layer in its own place ([`over`]): the layout keeps a base, and the content is drawn over it,
//! from its top left corner, as wide as the content needs — over the neighbours on the right,
//! without moving them. The anchor is the widget's own place, so the window needs no coordinates.
//! As CSS `position: absolute` in a `relative` box that keeps the base's size.
//!
//! [`over_plate`] is the same for a plate that a hand opens and closes: it stays in the view and
//! knows when the plate came, so the rows on it come in turn as those of a menu do.

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::{Element, Event, Length, Point, Rectangle, Size, Theme, Vector, window};

use crate::unfold::{self, Plate};

/// `base` keeps its place in the layout and is drawn there; `content` lies over it as a layer from
/// its top left corner, as wide and tall as it needs, and takes the events (a field being typed
/// over its value at rest, say). With `content` `None` the widget is `base` alone.
pub fn over<'a, M: 'a>(
    base: impl Into<Element<'a, M>>,
    content: Option<Element<'a, M>>,
) -> Element<'a, M> {
    match content {
        None => base.into(),
        Some(content) => Element::new(Over {
            base: base.into(),
            content: Some(solid(content)),
            comes: false,
        }),
    }
}

/// `content` in a look without glass ([`Palette::sheer`](crate::scheme::Palette::sheer)): what covers something
/// does not let it through.
fn solid<'a, M: 'a>(content: Element<'a, M>) -> Element<'a, M> {
    crate::scheme::scope(content)
        .vars(|vars| vars.palette.sheer = None)
        .into()
}

/// [`over`] for a plate that opens over its place: a list under a name, a picker. Keep it in the
/// view with `content` `None` while the plate is shut. Opened by a hand (a press or a key a moment
/// ago) the plate is whole from its first frame and what is on it comes in turn
/// ([`Growth::Plate`](crate::unfold::Growth::Plate)); opened by a command it is there at once, and
/// shut it is gone at once.
pub fn over_plate<'a, M: 'a>(
    base: impl Into<Element<'a, M>>,
    content: Option<Element<'a, M>>,
) -> Element<'a, M> {
    Element::new(Over {
        base: base.into(),
        content,
        comes: true,
    })
}

struct Over<'a, M> {
    base: Element<'a, M>,
    content: Option<Element<'a, M>>,
    /// What is on the content comes in turn.
    comes: bool,
}

impl<'a, M> Over<'a, M> {
    fn elements(&self) -> Vec<&Element<'a, M>> {
        std::iter::once(&self.base).chain(&self.content).collect()
    }
}

impl<M> Widget<M, Theme, iced::Renderer> for Over<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Plate>()
    }

    fn state(&self) -> tree::State {
        let mut plate = Plate::default();
        plate.snap(self.content.is_some());
        tree::State::new(plate)
    }

    fn children(&self) -> Vec<Tree> {
        self.elements().into_iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.elements());
        let plate = tree.state.downcast_mut::<Plate>();
        let there = self.content.is_some();
        if there != plate.is_there() {
            if there && self.comes && unfold::by_hand() {
                plate.come();
            } else {
                plate.snap(there);
            }
        }
    }

    fn size(&self) -> Size<Length> {
        self.base.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.base.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.base
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        if self.comes {
            unfold::heard(event);
        }
        if let Event::Window(window::Event::RedrawRequested(_)) = event
            && tree.state.downcast_mut::<Plate>().tick()
        {
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.base.as_widget().draw(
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
        _renderer: &iced::Renderer,
        _viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, iced::Renderer>> {
        let at = layout.bounds().position() + translation;
        Some(overlay::Element::new(Box::new(Layer {
            content: self.content.as_mut()?,
            plate: tree.state.downcast_ref::<Plate>(),
            tree: tree.children.get_mut(1)?,
            at,
            height: layout.bounds().height,
        })))
    }
}

/// The content of an [`Over`], laid over the window at `at`.
struct Layer<'a, 'b, M> {
    content: &'b mut Element<'a, M>,
    tree: &'b mut Tree,
    plate: &'b Plate,
    at: Point,
    /// The base's height: the content is as tall at least, so it lines up with it.
    height: f32,
}

impl<M> overlay::Overlay<M, Theme, iced::Renderer> for Layer<'_, '_, M> {
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        let room = Size::new(
            (bounds.width - self.at.x).max(0.0),
            (bounds.height - self.at.y).max(0.0),
        );
        let limits = layout::Limits::new(Size::new(0.0, self.height.min(room.height)), room);
        self.content
            .as_widget_mut()
            .layout(self.tree, renderer, &limits)
            .move_to(self.at)
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let _dims = self.plate.draw(crate::theme::panel(), || {
            self.content.as_widget().draw(
                self.tree,
                renderer,
                theme,
                style,
                layout,
                cursor,
                &layout.bounds(),
            );
        });
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(self.tree, layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
    ) {
        self.content.as_widget_mut().update(
            self.tree,
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            &layout.bounds(),
        );
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            self.tree,
            layout,
            cursor,
            &layout.bounds(),
            renderer,
        )
    }
}

#[cfg(test)]
mod tests {
    use iced::widget::{row, space};
    use iced::{Point, Size};

    use super::over;
    use crate::testing::touch::{moved, press, release, run};

    const ROOM: Size = Size::new(300.0, 60.0);

    /// The base keeps its place: a neighbour on the right stands where it stands without the layer,
    /// the content is drawn from the base's corner as wide as it needs, and a press on the content
    /// over the neighbour reaches the content, not the neighbour.
    #[test]
    fn the_layer_lies_over_the_neighbours_without_moving_them() {
        let view = |layer: bool| -> iced::Element<'static, &'static str> {
            let content = iced::widget::button(space().width(120.0).height(20.0))
                .on_press("content")
                .padding(0);
            row![
                over(
                    space().width(40.0).height(20.0),
                    layer.then(|| content.into())
                ),
                iced::widget::button(iced::widget::text("Neighbour"))
                    .on_press("neighbour")
                    .padding(0),
            ]
            .into()
        };
        let neighbour = |layer: bool| {
            crate::testing::texts(view(layer), ROOM)
                .into_iter()
                .find(|(words, _)| words == "Neighbour")
                .map(|(_, place)| place.x)
        };
        assert_eq!(neighbour(false), Some(40.0), "the base keeps its place");
        assert_eq!(
            neighbour(false),
            neighbour(true),
            "the neighbour does not move"
        );
        let at = Point::new(80.0, 10.0);
        assert_eq!(
            run(view(true), ROOM, &[moved(at), press(at), release(at)]),
            ["content"]
        );
        assert_eq!(
            run(view(false), ROOM, &[moved(at), press(at), release(at)]),
            ["neighbour"]
        );
    }

    /// A plate opened by a hand is whole at once and its rows come in turn, the first of them in the
    /// first frame; opened by a command it has all of them. Shut, nothing of it is left. The base's
    /// neighbours never move.
    #[test]
    fn the_rows_of_a_plate_opened_by_a_hand_come_in_turn() {
        use std::time::Duration;

        use iced::widget::{column, container, text};
        use iced::{Element, Rectangle, mouse::Cursor};

        use crate::parts::{island, list_row, surface};
        use crate::testing::Film;

        let room = Size::new(200.0, 160.0);
        let view = |open: bool, island: bool| -> Element<'static, ()> {
            let rows = (0..6).map(|at| {
                let words = text(format!("Preset {at}"));
                list_row::row_of(words).height(20).on_press(()).into()
            });
            let rows = iced::widget::Column::with_children(rows).width(150);
            let plate = open.then(|| {
                if island {
                    container(island::island(container(rows).padding(6)))
                        .width(162)
                        .height(140)
                        .into()
                } else {
                    surface::menu(rows, false)
                }
            });
            column![super::over_plate(space().width(40).height(20), plate)].into()
        };
        let row = |at: usize| {
            Rectangle::new(
                Point::new(10.0, 6.0 + 20.0 * at as f32),
                Size::new(100.0, 16.0),
            )
        };
        crate::motion::freeze_now();
        for island in [false, true] {
            let view = |open: bool| view(open, island);
            // The contrast of the words of a row with the plate at the end of it.
            let ink = |film: &mut Film, open: bool, at: usize| {
                let (_, frame) = film.frame(view(open), &[], Cursor::Unavailable, true);
                let plate = ((14 + 20 * at) * room.width as usize + 140) * 4;
                let plate = [0, 1, 2].map(|channel| f32::from(frame[plate + channel]));
                film.ink(&frame, row(at), crate::cast::tone(plate))
            };
            let mut film = Film::new(room, 1.0);
            let _ = film.frame(view(false), &[], Cursor::Unavailable, false);
            crate::motion::advance(Duration::from_secs(2));
            let whole = ink(&mut film, true, 5);
            assert!(whole > 4.5 && !film.wants_frame, "by a command: {whole}");
            let _ = film.click(view(false), Point::new(190.0, 150.0));
            assert!(ink(&mut film, true, 0) > 1.2, "no empty plate");
            assert!(
                ink(&mut film, true, 5) < 1.2,
                "the last row has yet to come"
            );
            assert!(film.wants_frame);
            crate::motion::advance(Duration::from_millis(135));
            assert!(ink(&mut film, true, 5) > 4.5);
            crate::motion::advance(Duration::from_millis(400));
            let _ = ink(&mut film, true, 5);
            assert!(!film.wants_frame, "at rest");
            let shut = |film: &mut Film| film.frame(view(false), &[], Cursor::Unavailable, true).1;
            let bare = shut(&mut Film::new(room, 1.0));
            let _ = film.click(view(true), Point::new(190.0, 150.0));
            assert!(shut(&mut film) == bare, "gone at once");
        }
        crate::motion::freeze(None);
    }
}
