//! The sizes the engine leaves to the boxes, or finds in another way than a browser: a width by the content,
//! a side by the shape, a column as high as what is in it, columns of a grid by the widest of its boxes.

use taffy::style as css;
use taffy::{
    AvailableSpace, LayoutInput, LayoutOutput, MaybeResolve, NodeId, RequestedAxis, ResolveOrZero,
    RunMode, SizingMode,
};

use super::Engine;
use crate::parts::flex::values;

/// The shape of a box (`aspect-ratio`).
#[derive(Clone, Copy)]
pub(in crate::parts::flex) struct Shape {
    /// Its width to its height.
    pub ratio: f32,
    /// The sides on which it is no smaller than what is in it.
    pub whole: taffy::Size<bool>,
    /// It stands in one of several lines: it is as large across it as the line, but takes nothing from
    /// that for the other side.
    pub free: taffy::Size<bool>,
}

/// What a column was not told: its gap, and of its boxes the height and how they grow.
pub(super) struct Unsaid {
    gap: css::LengthPercentage,
    boxes: Vec<(NodeId, css::Dimension, f32)>,
}

impl<F: FnMut(usize, LayoutInput, &css::Style) -> LayoutOutput> Engine<F> {
    /// The width of a box that takes that of its content (`fit-content`): all of it in one line where
    /// there is room, else the room, but never less than the longest word. The engine asks for the size
    /// in a room and leaves this to the box; of itself it would be as wide as its content in any room.
    pub(super) fn fit(&mut self, node: NodeId, input: &LayoutInput) -> Option<f32> {
        if input.known_dimensions.width.is_some() {
            return None;
        }
        let own = self.of(node);
        let style = &own.style;
        let inherent = input.sizing_mode == SizingMode::InherentSize;
        let whole = input.parent_size.width;
        let said = style.size.width;
        if inherent && said.maybe_resolve(whole, values::sum).is_some() {
            return None;
        }
        let limit = |size: css::LengthPercentageAuto| size.maybe_resolve(whole, values::sum);
        let (least, most) = (limit(style.min_size.width), limit(style.max_size.width));
        let room = input.available_space.width;
        let tag = said.tag();
        let open = matches!(room, AvailableSpace::Definite(_));
        let word = match () {
            () if !inherent && !open => None,
            () if tag == taffy::CompactLength::MIN_CONTENT_TAG => Some(AvailableSpace::MinContent),
            () if tag == taffy::CompactLength::MAX_CONTENT_TAG => Some(AvailableSpace::MaxContent),
            () => None,
        };
        let row = style.display == css::Display::Flex
            && matches!(
                style.flex_direction,
                css::FlexDirection::Row | css::FlexDirection::RowReverse
            );
        let width = match (word, room) {
            (Some(word), _) if word != room => self.ask(node, input, word),
            (_, AvailableSpace::Definite(room))
                if !own.leaf || most.is_some() || own.shape.is_some() =>
            {
                let natural = self.ask(node, input, AvailableSpace::MaxContent);
                if natural <= room {
                    natural
                } else {
                    room.max(self.ask(node, input, AvailableSpace::MinContent))
                }
            }
            (_, AvailableSpace::Definite(_)) => return None,
            _ if inherent && most.is_some() => self.ask(node, input, room),
            _ if row && !own.leaf => self.line(node, input),
            _ => return None,
        };
        if !inherent && !open {
            return Some(width);
        }
        let width = most.map_or(width, |most| width.min(most));
        Some(least.map_or(width, |least| width.max(least)))
    }

    /// A box of a shape (`aspect-ratio`) that has one side has the other by its shape, but it is no
    /// smaller than what is in it, if it neither cuts that away nor says how small it may be.
    pub(super) fn shape(&mut self, node: NodeId, input: &mut LayoutInput) {
        let own = self.of(node);
        let Some(Shape { ratio, whole, free }) = own.shape else {
            return;
        };
        let style = &own.style;
        let inherent = input.sizing_mode == SizingMode::InherentSize;
        let parent = input.parent_size;
        let limit = |size: css::LengthPercentageAuto, whole| -> Option<f32> {
            inherent.then(|| size.maybe_resolve(whole, values::sum))?
        };
        let least = (
            limit(style.min_size.width, parent.width),
            limit(style.min_size.height, parent.height),
        );
        let most = (
            limit(style.max_size.width, parent.width),
            limit(style.max_size.height, parent.height),
        );
        let clamp = |size: f32, least: Option<f32>, most: Option<f32>| {
            let size = most.map_or(size, |most| size.min(most));
            least.map_or(size, |least| size.max(least))
        };
        let said = |size: css::Dimension, whole, least, most| -> Option<f32> {
            let size: Option<f32> = inherent.then(|| size.maybe_resolve(whole, values::sum))?;
            size.map(|size| clamp(size, least, most))
        };
        let known = input.known_dimensions;
        let width = (known.width).or(said(style.size.width, parent.width, least.0, most.0));
        let height = (known.height).or(said(style.size.height, parent.height, least.1, most.1));
        match (width, height) {
            (None, Some(height)) if !free.height => {
                let mut width = height * ratio;
                if whole.width {
                    width = width.max(self.width(node, input, AvailableSpace::MinContent));
                }
                input.known_dimensions.width = Some(clamp(width, least.0, most.0));
                input.known_dimensions_are_definite.width = true;
            }
            (Some(width), None) => {
                if input.run_mode == RunMode::ComputeSize && input.axis == RequestedAxis::Horizontal
                {
                    return;
                }
                let mut own = width;
                if free.width {
                    own = own.min(self.width(node, input, AvailableSpace::MaxContent));
                }
                let mut height = own / ratio;
                if whole.height {
                    let input = LayoutInput {
                        known_dimensions: taffy::Size {
                            width: Some(width),
                            height: None,
                        },
                        ..*input
                    };
                    height = height.max(self.content(node, input, RequestedAxis::Vertical).height);
                }
                input.known_dimensions.height = Some(clamp(height, least.1, most.1));
                input.known_dimensions_are_definite.height = true;
            }
            _ => {}
        }
    }

    /// The size of what is in a box of a shape, as if it had none.
    fn content(
        &mut self,
        node: NodeId,
        input: LayoutInput,
        axis: RequestedAxis,
    ) -> taffy::Size<f32> {
        let at = usize::from(node);
        let ratio = self.boxes[at].style.aspect_ratio.take();
        let input = LayoutInput {
            run_mode: RunMode::ComputeSize,
            sizing_mode: SizingMode::ContentSize,
            axis,
            ..input
        };
        let size = self.plain(node, input, None).size;
        self.boxes[at].style.aspect_ratio = ratio;
        size
    }

    /// The width of what is in a box of a shape: of all of it or of the longest word.
    fn width(&mut self, node: NodeId, input: &LayoutInput, room: AvailableSpace) -> f32 {
        let input = LayoutInput {
            known_dimensions: taffy::Size::NONE,
            available_space: taffy::Size {
                width: room,
                height: AvailableSpace::MaxContent,
            },
            ..*input
        };
        self.content(node, input, RequestedAxis::Horizontal).width
    }

    /// A box of a given height and a shape has its width by them also where others are as wide as their
    /// room.
    pub(in crate::parts::flex) fn wide(&mut self, at: usize) {
        let style = &self.boxes[at].style;
        let height = style.size.height.maybe_resolve(None, values::sum);
        if height.is_none() || !style.size.width.is_auto() || self.boxes[at].shape.is_none() {
            return;
        }
        let mut input = LayoutInput {
            run_mode: RunMode::ComputeSize,
            parent_size: taffy::Size::NONE,
            sizing_mode: SizingMode::InherentSize,
            ..LayoutInput::HIDDEN
        };
        self.shape(NodeId::from(at), &mut input);
        if let Some(width) = input.known_dimensions.width {
            self.boxes[at].style.size.width = css::Dimension::length(width);
            self.boxes[at].found.clear();
        }
    }

    /// A column as high as its content is as high as its boxes before any of them grows, and a share of
    /// its height (`flex-basis: 50%`, `gap: 2%`) is none: such a box is as high as what is in it,
    /// whatever height it has besides. The engine takes all of it into the column, so it is not told;
    /// gives what to put back.
    pub(super) fn unsay(&mut self, node: NodeId, input: &mut LayoutInput) -> Option<Unsaid> {
        let own = self.of(node);
        let style = &own.style;
        let column = style.display == css::Display::Flex
            && matches!(
                style.flex_direction,
                css::FlexDirection::Column | css::FlexDirection::ColumnReverse
            );
        let known = input.known_dimensions.height.is_some();
        if !column || (known && input.known_dimensions_are_definite.height) {
            return None;
        }
        let around = input.parent_size.height;
        let height = style.size.height.maybe_resolve(around, values::sum);
        let inherent = input.sizing_mode == SizingMode::InherentSize;
        if inherent && height.is_some() {
            return None;
        }
        let least = style.min_size.height.maybe_resolve(around, values::sum);
        let mut unsaid = Unsaid {
            gap: style.gap.height,
            boxes: Vec::new(),
        };
        if unsaid.gap.maybe_resolve(None, values::sum).is_none() {
            self.boxes[usize::from(node)].style.gap.height = css::LengthPercentage::length(0.0);
        }
        if known {
            return Some(unsaid);
        }
        let mut grows = false;
        for at in 0..self.of(node).inside.len() {
            let kid = self.of(node).inside[at];
            let style = &mut self.boxes[usize::from(kid)].style;
            let basis = style.flex_basis;
            if basis.is_auto() || basis.is_sizing_keyword() {
                grows |= style.flex_grow > 0.0;
                continue;
            }
            unsaid.boxes.push((kid, style.size.height, style.flex_grow));
            grows |= style.flex_grow > 0.0;
            style.flex_grow = 0.0;
            if basis.maybe_resolve(None, values::sum).is_none() && !style.size.height.is_auto() {
                style.size.height = css::Dimension::auto();
                self.boxes[usize::from(kid)].found.clear();
            }
        }
        // A column that is made higher than its boxes has room for them to grow into.
        if let Some(least) = least.filter(|_| inherent && grows && !unsaid.boxes.is_empty()) {
            let ask = LayoutInput {
                run_mode: RunMode::ComputeSize,
                axis: RequestedAxis::Vertical,
                ..*input
            };
            let high = taffy::compute_flexbox_layout(self, node, ask).size.height;
            if high <= least {
                input.known_dimensions.height = Some(high);
                input.known_dimensions_are_definite.height = false;
                for (kid, _, grow) in &unsaid.boxes {
                    self.boxes[usize::from(*kid)].style.flex_grow = *grow;
                }
            }
        }
        Some(unsaid)
    }

    /// Puts back what was not told.
    pub(super) fn say(&mut self, node: NodeId, unsaid: Unsaid) {
        self.boxes[usize::from(node)].style.gap.height = unsaid.gap;
        for (kid, height, grow) in unsaid.boxes {
            let own = &mut self.boxes[usize::from(kid)];
            own.style.flex_grow = grow;
            if own.style.size.height != height {
                own.style.size.height = height;
                own.found.clear();
            }
        }
    }

    /// The width of the content of `node` where the room is of no given size.
    fn ask(&mut self, node: NodeId, input: &LayoutInput, room: AvailableSpace) -> f32 {
        let input = LayoutInput {
            run_mode: RunMode::ComputeSize,
            sizing_mode: SizingMode::ContentSize,
            axis: RequestedAxis::Horizontal,
            available_space: taffy::Size {
                width: room,
                ..input.available_space
            },
            ..*input
        };
        self.child(node, input, None).size.width
    }

    /// The width of a line of boxes by what is in them: all of them side by side, or the widest one
    /// where the others may go on in a new line. A browser asks each box for its own width there and
    /// not for the share it was given.
    fn line(&mut self, node: NodeId, input: &LayoutInput) -> f32 {
        let whole = input.parent_size.width;
        let own = self.of(node);
        let style = &own.style;
        let room = style.padding.left.resolve_or_zero(whole, values::sum)
            + style.padding.right.resolve_or_zero(whole, values::sum)
            + style.border.left.resolve_or_zero(whole, values::sum)
            + style.border.right.resolve_or_zero(whole, values::sum);
        let gap = style.gap.width.resolve_or_zero(None, values::sum);
        let single = style.flex_wrap == css::FlexWrap::NoWrap;
        let one = !single && input.available_space.width == AvailableSpace::MinContent;
        // The height of the line, where it is given: the boxes in it are as high.
        let inherent = input.sizing_mode == SizingMode::InherentSize;
        let said: Option<f32> = style
            .size
            .height
            .maybe_resolve(input.parent_size.height, values::sum);
        let high = (input.known_dimensions.height.or(said.filter(|_| inherent)))
            .filter(|_| single)
            .map(|high| {
                high - style.padding.top.resolve_or_zero(whole, values::sum)
                    - style.padding.bottom.resolve_or_zero(whole, values::sum)
                    - style.border.top.resolve_or_zero(whole, values::sum)
                    - style.border.bottom.resolve_or_zero(whole, values::sum)
            });
        let across = style.align_items;
        let (mut all, mut most, mut count) = (0.0_f32, 0.0_f32, 0);
        for at in 0..own.inside.len() {
            let kid = self.of(node).inside[at];
            let style = &self.of(kid).style;
            if style.display == css::Display::None || style.position == css::Position::Absolute {
                continue;
            }
            let outside = style.margin.left.resolve_or_zero(None, values::sum)
                + style.margin.right.resolve_or_zero(None, values::sum);
            let stretched = [css::AlignItems::NORMAL, css::AlignItems::STRETCH]
                .contains(&style.align_self.unwrap_or(across))
                && style.size.height.is_auto()
                && !style.margin.top.is_auto()
                && !style.margin.bottom.is_auto();
            let high = high.filter(|_| stretched).map(|high| {
                let high = high
                    - style.margin.top.resolve_or_zero(None, values::sum)
                    - style.margin.bottom.resolve_or_zero(None, values::sum);
                let limit = |size: css::LengthPercentageAuto| -> Option<f32> {
                    size.maybe_resolve(None, values::sum)
                };
                let high = limit(style.max_size.height).map_or(high, |most| high.min(most));
                limit(style.min_size.height)
                    .map_or(high, |least| high.max(least))
                    .max(0.0)
            });
            let input = LayoutInput {
                run_mode: RunMode::ComputeSize,
                sizing_mode: SizingMode::InherentSize,
                axis: RequestedAxis::Horizontal,
                known_dimensions: taffy::Size {
                    width: None,
                    height: high,
                },
                parent_size: taffy::Size::NONE,
                available_space: taffy::Size {
                    width: input.available_space.width,
                    height: AvailableSpace::MaxContent,
                },
                ..*input
            };
            let (grow, shrink, basis) = (style.flex_grow, style.flex_shrink, style.flex_basis);
            let limit = |size: css::LengthPercentageAuto| size.maybe_resolve(None, values::sum);
            let (least, most_of) = (limit(style.min_size.width), limit(style.max_size.width));
            let cut = style.overflow.x != css::Overflow::Visible;
            let given = style.size.width.maybe_resolve(None, values::sum);
            let mut width = self.child(kid, input, None).size.width;
            if let Some(basis) = basis.maybe_resolve(None, values::sum) {
                // A box that takes no more than its share, or gives nothing of it away.
                if grow == 0.0 {
                    width = width.min(basis);
                }
                if shrink == 0.0 {
                    width = width.max(basis);
                }
                width = most_of.map_or(width, |most| width.min(most));
                width = match least {
                    Some(least) => width.max(least),
                    None if cut => width,
                    None => {
                        let word = self.ask(kid, &input, AvailableSpace::MinContent);
                        let word = given.map_or(word, |given| word.min(given));
                        width.max(most_of.map_or(word, |most| word.min(most)))
                    }
                };
            }
            width += outside;
            all += width;
            most = most.max(width);
            count += 1;
        }
        let gaps = gap * (count.max(1) - 1) as f32;
        room + if one { most } else { most.max(all + gaps) }
    }

    /// The columns of the grid `at` that come as often as they go into it, and are as wide as what is in them
    /// (`auto_fill([minmax(MaxContent, Fr(1.0))])`). The engine counts such columns by numbers only, as a
    /// browser does; so the widest of its boxes is found before the layout.
    pub(in crate::parts::flex) fn widest(&mut self, at: usize) {
        /// What a track asks of its boxes, where it has no number.
        fn word(track: &css::TrackSizingFunction) -> Option<AvailableSpace> {
            match track.min {
                _ if track.has_fixed_component() => None,
                least if least.is_min_content() => Some(AvailableSpace::MinContent),
                least if least.is_max_content() => Some(AvailableSpace::MaxContent),
                _ => None,
            }
        }
        let asks = |part: &css::GridTemplateComponent<String>| match part {
            css::GridTemplateComponent::Repeat(again) => {
                !matches!(again.count, css::RepetitionCount::Count(_))
                    && again.tracks.iter().any(|track| word(track).is_some())
            }
            css::GridTemplateComponent::Single(_) => false,
        };
        if !(self.boxes[at].style.grid_template_columns.iter()).any(asks) {
            return;
        }
        let mut columns = std::mem::take(&mut self.boxes[at].style.grid_template_columns);
        let (mut least, mut most) = (None, None);
        for part in columns.iter_mut().filter(|part| asks(part)) {
            let css::GridTemplateComponent::Repeat(again) = part else {
                continue;
            };
            for track in &mut again.tracks {
                let found = match word(track) {
                    Some(AvailableSpace::MinContent) => &mut least,
                    Some(_) => &mut most,
                    None => continue,
                };
                let room = word(track).unwrap_or(AvailableSpace::MaxContent);
                let width = *found.get_or_insert_with(|| self.widest_box(at, room));
                track.min = values::no_wider_than_the_whole(width);
            }
        }
        self.boxes[at].style.grid_template_columns = columns;
        self.boxes[at].found.clear();
    }

    /// The width of the widest box in the grid `at`, asked in `room`. One over several columns asks each for its
    /// part; one from an edge to another takes what there is and asks for nothing.
    fn widest_box(&mut self, at: usize, room: AvailableSpace) -> f32 {
        use css::GridPlacement::{Auto, Line, Span};
        let gap = (self.boxes[at].style.gap.width).resolve_or_zero(None, values::sum);
        let input = LayoutInput {
            run_mode: RunMode::ComputeSize,
            sizing_mode: SizingMode::InherentSize,
            axis: RequestedAxis::Horizontal,
            parent_size: taffy::Size::NONE,
            available_space: taffy::Size {
                width: room,
                height: AvailableSpace::MaxContent,
            },
            ..LayoutInput::HIDDEN
        };
        let mut widest = 0.0_f32;
        for n in 0..self.boxes[at].inside.len() {
            let kid = self.boxes[at].inside[n];
            let style = &self.of(kid).style;
            if style.display == css::Display::None || style.position == css::Position::Absolute {
                continue;
            }
            let over = match (&style.grid_column.start, &style.grid_column.end) {
                (Auto | Line(_), Auto) | (Auto, Line(_)) => 1,
                (Span(tracks), _) | (_, Span(tracks)) => (*tracks).max(1),
                (Line(from), Line(to)) if (from.as_i16() > 0) == (to.as_i16() > 0) => {
                    from.as_i16().abs_diff(to.as_i16()).max(1)
                }
                _ => continue,
            };
            let outside = style.margin.left.resolve_or_zero(None, values::sum)
                + style.margin.right.resolve_or_zero(None, values::sum);
            let over = f32::from(over);
            let width = self.child(kid, input, None).size.width + outside;
            widest = widest.max((width - gap * (over - 1.0)) / over);
        }
        widest
    }

    /// The least or the greatest width of the box `at` is one of its content (`min-width:
    /// max-content`). The engine takes a number there, so it is found before the layout, for the boxes
    /// inside before those around them.
    pub(in crate::parts::flex) fn limit(
        &mut self,
        at: usize,
        least: Option<AvailableSpace>,
        most: Option<AvailableSpace>,
    ) {
        let input = LayoutInput {
            run_mode: RunMode::ComputeSize,
            parent_size: taffy::Size::NONE,
            available_space: taffy::Size {
                width: AvailableSpace::MaxContent,
                height: AvailableSpace::MaxContent,
            },
            ..LayoutInput::HIDDEN
        };
        for (word, is_least) in [(least, true), (most, false)] {
            let Some(word) = word else { continue };
            let width = self.ask(NodeId::from(at), &input, word);
            let own = &mut self.boxes[at];
            let limit = css::LengthPercentageAuto::length(width);
            if is_least {
                own.style.min_size.width = limit;
            } else {
                own.style.max_size.width = limit;
            }
            own.found.clear();
        }
    }
}
