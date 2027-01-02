//! The boxes as the crate Taffy wants to see them: it knows the rules and asks for the style of a box,
//! for those in it and for what it once found out.

use taffy::style as css;
use taffy::{
    AvailableSpace, BlockContext, Cache, CacheTree, CalcHandle, DetailedGridInfo, Layout,
    LayoutBlockContainer, LayoutContainingBlock, LayoutFlexboxContainer, LayoutGridContainer,
    LayoutInput, LayoutOutput, LayoutPartialTree, NodeId, RunMode, TraversePartialTree,
};

use super::values;

mod sizes;

pub(super) use sizes::Shape;

/// One box.
struct Box_ {
    style: css::Style,
    inside: Vec<NodeId>,
    /// It has an element and no boxes.
    leaf: bool,
    shape: Option<Shape>,
    found: Cache,
    layout: Layout,
    /// How many columns stand in it, if it is a grid.
    columns: usize,
}

/// All the boxes, and what tells the size of an element: `measure` is asked with the number the box
/// was added under.
pub(super) struct Engine<F> {
    boxes: Vec<Box_>,
    measure: F,
}

impl<F: FnMut(usize, LayoutInput, &css::Style) -> LayoutOutput> Engine<F> {
    pub fn new(room: usize, measure: F) -> Self {
        Self {
            boxes: Vec::with_capacity(room),
            measure,
        }
    }

    /// One box more: its number is how many there were before it.
    pub fn add(&mut self, style: css::Style, inside: Vec<usize>, leaf: bool, shape: Option<Shape>) {
        self.boxes.push(Box_ {
            shape,
            style,
            inside: inside.into_iter().map(NodeId::from).collect(),
            leaf,
            found: Cache::new(),
            layout: Layout::with_order(0),
            columns: 0,
        });
    }

    /// The size of the box `at` is another one; what is in it was laid out for the old one.
    pub fn resize(&mut self, at: usize, size: taffy::Size<css::Dimension>) {
        self.boxes[at].style.size = size;
        self.boxes[at].found.clear();
    }

    /// Lays out the box `root` and everything in it.
    pub fn run(&mut self, root: usize, space: taffy::Size<AvailableSpace>) {
        taffy::compute_root_layout(self, NodeId::from(root), space);
    }

    /// Where the box `at` is in the one it is measured from.
    pub fn layout(&self, at: usize) -> &Layout {
        &self.boxes[at].layout
    }

    /// How many columns stand in the box `at`; none if it is no grid.
    pub fn columns(&self, at: usize) -> usize {
        self.boxes[at].columns
    }

    fn of(&self, node: NodeId) -> &Box_ {
        &self.boxes[usize::from(node)]
    }

    fn child(
        &mut self,
        node: NodeId,
        input: LayoutInput,
        around: Option<&mut BlockContext<'_>>,
    ) -> LayoutOutput {
        if input.run_mode == RunMode::PerformHiddenLayout {
            return taffy::compute_hidden_layout(self, node);
        }
        let mut input = input;
        if input.known_dimensions.height.is_none() {
            // How much room there is below never makes a box higher or lower.
            input.available_space.height = AvailableSpace::MaxContent;
        }
        taffy::compute_cached_layout(self, node, input, |engine, node, mut input| {
            engine.shape(node, &mut input);
            if let Some(width) = engine.fit(node, &input) {
                input.known_dimensions.width = Some(width);
                input.known_dimensions_are_definite.width = true;
                engine.shape(node, &mut input);
            }
            let mut output = engine.plain(node, input, around);
            if input.run_mode == RunMode::PerformLayout {
                taffy::compute_oof_layout(engine, node, &mut output);
            }
            output
        })
    }

    /// The box laid out as the engine does it.
    fn plain(
        &mut self,
        node: NodeId,
        mut input: LayoutInput,
        around: Option<&mut BlockContext<'_>>,
    ) -> LayoutOutput {
        let unsaid = self.unsay(node, &mut input);
        let own = self.of(node);
        let output = if own.leaf {
            let at = usize::from(node);
            (self.measure)(at, input, &self.boxes[at].style)
        } else {
            match own.style.display {
                css::Display::None => taffy::compute_hidden_layout(self, node),
                css::Display::Flex => taffy::compute_flexbox_layout(self, node, input),
                css::Display::Grid => taffy::compute_grid_layout(self, node, input),
                css::Display::FlowRoot => taffy::compute_block_layout(self, node, input, None),
                css::Display::Block => taffy::compute_block_layout(self, node, input, around),
            }
        };
        if let Some(unsaid) = unsaid {
            self.say(node, unsaid);
        }
        output
    }
}

impl<F> TraversePartialTree for Engine<F> {
    type ChildIter<'a>
        = std::iter::Copied<std::slice::Iter<'a, NodeId>>
    where
        Self: 'a;

    fn child_ids(&self, around: NodeId) -> Self::ChildIter<'_> {
        self.boxes[usize::from(around)].inside.iter().copied()
    }

    fn child_count(&self, around: NodeId) -> usize {
        self.boxes[usize::from(around)].inside.len()
    }

    fn get_child_id(&self, around: NodeId, at: usize) -> NodeId {
        self.boxes[usize::from(around)].inside[at]
    }
}

impl<F: FnMut(usize, LayoutInput, &css::Style) -> LayoutOutput> LayoutPartialTree for Engine<F> {
    type CustomIdent = String;
    type CoreContainerStyle<'a>
        = &'a css::Style
    where
        Self: 'a;

    fn get_core_container_style(&self, node: NodeId) -> &css::Style {
        &self.of(node).style
    }

    fn resolve_calc_value(&self, sum: CalcHandle, whole: f32) -> f32 {
        values::sum(sum, whole)
    }

    fn set_unrounded_layout(&mut self, node: NodeId, layout: &Layout) {
        let mut layout = *layout;
        // A box in the middle that is wider than its room begins where the room does, and goes on
        // beyond its end; half of what is too much is not cut away before it.
        let margin = &self.of(node).style.margin;
        if margin.left.is_auto() && layout.margin.left < 0.0 {
            layout.location.x -= layout.margin.left;
        }
        if margin.top.is_auto() && layout.margin.top < 0.0 {
            layout.location.y -= layout.margin.top;
        }
        self.boxes[usize::from(node)].layout = layout;
    }

    fn compute_child_layout(&mut self, node: NodeId, input: LayoutInput) -> LayoutOutput {
        self.child(node, input, None)
    }
}

impl<F> CacheTree for Engine<F> {
    fn cache_get(&self, node: NodeId, input: &LayoutInput) -> Option<LayoutOutput> {
        self.boxes[usize::from(node)].found.get(input)
    }

    fn cache_store(&mut self, node: NodeId, input: &LayoutInput, output: LayoutOutput) {
        self.boxes[usize::from(node)].found.store(input, output);
    }

    fn cache_clear(&mut self, node: NodeId) {
        self.boxes[usize::from(node)].found.clear();
    }
}

impl<F: FnMut(usize, LayoutInput, &css::Style) -> LayoutOutput> LayoutContainingBlock
    for Engine<F>
{
    type OofItemStyle<'a>
        = &'a css::Style
    where
        Self: 'a;

    fn get_oof_item_style(&self, node: NodeId) -> &css::Style {
        &self.of(node).style
    }

    // Which boxes a box measures is known from their rules (`Page::origin`), so there is no list.
    fn clear_hoisted_children(&mut self, _node: NodeId) {}
    fn add_hoisted_children(&mut self, _node: NodeId, _boxes: &[NodeId]) {}
}

impl<F: FnMut(usize, LayoutInput, &css::Style) -> LayoutOutput> LayoutBlockContainer for Engine<F> {
    type BlockContainerStyle<'a>
        = &'a css::Style
    where
        Self: 'a;
    type BlockItemStyle<'a>
        = &'a css::Style
    where
        Self: 'a;

    fn get_block_container_style(&self, node: NodeId) -> &css::Style {
        &self.of(node).style
    }

    fn get_block_child_style(&self, node: NodeId) -> &css::Style {
        &self.of(node).style
    }

    fn compute_block_child_layout(
        &mut self,
        node: NodeId,
        input: LayoutInput,
        around: Option<&mut BlockContext<'_>>,
    ) -> LayoutOutput {
        self.child(node, input, around)
    }
}

impl<F: FnMut(usize, LayoutInput, &css::Style) -> LayoutOutput> LayoutFlexboxContainer
    for Engine<F>
{
    type FlexboxContainerStyle<'a>
        = &'a css::Style
    where
        Self: 'a;
    type FlexboxItemStyle<'a>
        = &'a css::Style
    where
        Self: 'a;

    fn get_flexbox_container_style(&self, node: NodeId) -> &css::Style {
        &self.of(node).style
    }

    fn get_flexbox_child_style(&self, node: NodeId) -> &css::Style {
        &self.of(node).style
    }
}

impl<F: FnMut(usize, LayoutInput, &css::Style) -> LayoutOutput> LayoutGridContainer for Engine<F> {
    type GridContainerStyle<'a>
        = &'a css::Style
    where
        Self: 'a;
    type GridItemStyle<'a>
        = &'a css::Style
    where
        Self: 'a;

    fn get_grid_container_style(&self, node: NodeId) -> &css::Style {
        &self.of(node).style
    }

    fn get_grid_child_style(&self, node: NodeId) -> &css::Style {
        &self.of(node).style
    }

    fn set_detailed_grid_info(&mut self, node: NodeId, grid: DetailedGridInfo<String>) {
        // Those of `auto-fit` that stay empty are not there.
        let gone = (grid.columns.collapsed_tracks.iter()).map(ExactSizeIterator::len);
        let columns = grid.columns.positions.len() - gone.sum::<usize>();
        self.boxes[usize::from(node)].columns = columns;
    }
}
