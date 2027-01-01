//! A window over the window with the page under it out of focus ([`modal_blurred`]), as
//! `::backdrop { backdrop-filter: blur(4px) }` does it.

use iced::advanced::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Group};
use iced::advanced::widget::{Tree, Widget};
use iced::widget::{center, stack};
use iced::{Element, Filter, Length, Rectangle, Renderer, Size, Theme, mouse};

use super::{Dim, over};

/// [`modal`](super::modal) over a page that goes out of focus by `blur` points as it dims: 4 is enough
/// to take the eye off it, from 12 on it is not read at all. It needs `lumora-iced`.
#[doc(alias("backdrop-filter", "backdrop-blur"))]
pub fn modal_blurred<'a, M: 'a>(framed: impl Into<Element<'a, M>>, blur: f32) -> Element<'a, M> {
    over(stack![
        Element::new(Page { blur }),
        center(framed).style(Dim::Full.style())
    ])
}

/// The page under the window: it has nothing of its own, and puts what is under it out of focus.
struct Page {
    blur: f32,
}

impl<M> Widget<M, Theme, Renderer> for Page {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        // It comes with the window, as the dimming does.
        let blur = self.blur * crate::unfold::dimmed(1.0);
        let group = Group {
            backdrop: Filter::NONE.blur(blur),
            ..Group::new(layout.bounds())
        };
        renderer.with_group(group, |_| {});
    }
}

#[cfg(test)]
mod tests {
    use iced::Color;
    use iced::widget::{container, row, space};

    use super::*;
    use crate::testing::pixels;

    /// The edge of a white half of the page is sharp under an ordinary window over it and soft under
    /// this one, and both are dimmed alike far from it.
    #[test]
    fn the_page_under_it_is_dim_and_out_of_focus() {
        const ROOM: Size = Size::new(80.0, 40.0);
        let shown = |blur: Option<f32>| {
            let white =
                container(space().width(40).height(ROOM.height)).style(|_| Color::WHITE.into());
            let page = container(row![white])
                .width(Length::Fill)
                .height(Length::Fill)
                .style(|_| Color::BLACK.into());
            let window: Element<'static, ()> = match blur {
                Some(blur) => modal_blurred(space(), blur),
                None => super::super::modal(space()),
            };
            let all: Element<'static, ()> = stack![page, window].into();
            let shown = pixels(all, ROOM, 1.0);
            move |x: usize| shown[(20 * ROOM.width as usize + x) * 4]
        };
        let (sharp, soft) = (shown(None), shown(Some(4.0)));
        assert_eq!(
            sharp(4),
            soft(4),
            "far from the edge only the dimming is seen"
        );
        assert!(sharp(38).abs_diff(sharp(4)) <= 1 && sharp(41) == 0);
        assert!(
            soft(38) < sharp(38) && soft(41) > 20,
            "{} {}",
            soft(38),
            soft(41)
        );
    }
}
