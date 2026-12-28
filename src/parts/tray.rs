//! Tray: a sunken place under a group of buttons. Floor, outline,
//! light lip below and shade inside along the top are the `tray` row of the style
//! table (`kit::style`): `inset-shadow-sm` in the tray shade and `shadow-2xs` in the tray lip.

use iced::widget::container;
use iced::{Element, Length};

use crate::finish;
use crate::scheme as look;
use crate::style::{Case, Part, State};

/// A tray around `content`, sized by the content or as given. It paints in a frame that reaches
/// past its box by the ink overflow of its own lip and of the chosen plate's shadow past the
/// tray's padding (`KEYS_PAD`), computed from the shadows: a scroll area or panel the tray
/// lies flush against does not cut them.
pub fn tray<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    width: Length,
    height: Length,
) -> Element<'a, M> {
    told(content, width, height, &[])
}

/// A [`tray`] with the numbers of the table its content is laid out by, for the inspector.
#[cfg_attr(not(feature = "inspect"), allow(unused_variables))]
fn told<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    width: Length,
    height: Length,
    tokens: &'static [(&'static str, &'static str)],
) -> Element<'a, M> {
    let (radius, room) = look::with(|look| (look.shape.tray, room(look)));
    let raw = finish::around_in(
        container(content).width(width).height(height),
        radius,
        (Part::Tray, State::Rest),
        room,
    );
    #[cfg(feature = "inspect")]
    let raw = {
        use crate::inspect::{Spec, described};
        let spec = Spec {
            part: "tray",
            tokens,
            radius: Some(radius),
            colours: &[("fill", "tray")],
            shadow: room,
            ..Spec::default()
        };
        described(raw, spec)
    };
    raw
}

/// A tray's ink overflow: its own and the chosen plate's past the padding.
pub fn room(look: &look::Look) -> finish::Overflow {
    let chosen = Case::from(Part::Segment).room(look);
    Case::from(Part::Tray)
        .room(look)
        .max(chosen.less(crate::standard::live::tray_pad()))
}

/// Gap between buttons in a tray and the tray's padding; a panel header works out its width
/// from them. The numbers are the standard tray.
pub const KEYS_GAP: f32 = crate::standard::TRAY.gap;
/// Padding of a tray around its keys.
pub(crate) const KEYS_PAD: f32 = crate::standard::TRAY_PAD;

/// A tray under a group of key buttons: padding 2 and 2 between buttons. The tray is the
/// button height plus 4.
#[doc(alias("toolbar", "button_group"))]
pub fn keys<'a, M: 'a>(keys: impl IntoIterator<Item = Element<'a, M>>) -> Element<'a, M> {
    told(
        iced::widget::Row::with_children(keys)
            .spacing(crate::standard::TRAY.live().gap)
            .padding(crate::standard::live::tray_pad()),
        Length::Shrink,
        Length::Shrink,
        &[("gap", "kinds.tray.gap"), ("padding", "values.tray-pad")],
    )
}

/// A floating plate with buttons (for example a gesture strip above a ruler): the same padding 2
/// and gap 2 as a tray, but the surface is raised (`surface::float_skin`), not recessed: the
/// plate lies on top of a canvas, not inside a panel.
pub fn float_keys<'a, M: 'a>(keys: impl IntoIterator<Item = Element<'a, M>>) -> Element<'a, M> {
    super::surface::padded(
        iced::widget::Row::with_children(keys).spacing(crate::standard::TRAY.live().gap),
        super::surface::Skin {
            nested: true,
            ..super::surface::float_skin()
        },
        crate::standard::live::tray_pad(),
    )
}
