//! How large an element is by what is in it. The rules ask it of every box: how wide it is in one
//! line, how narrow it can be, how high it is at a width. An element of iced answers one question only,
//! how large it is in a given room; the rest is found by asking it that in several rooms.

use iced::advanced::graphics::text::Paragraph;
use iced::advanced::layout::{self, Layout, Node};
use iced::advanced::text::Paragraph as _;
use iced::advanced::widget::{Id, Operation, Tree, text, tree};
use iced::widget::text::{LineHeight, Shaping, Wrapping};
use iced::{Element, Font, Length, Pixels, Rectangle, Renderer, Size};
use taffy::{AvailableSpace, LayoutInput};

use super::page::Kept;
use crate::standard;

/// What was found out about a text. It holds as long as the text says the same in the same letters, so
/// a page laid out again asks only about what is new on it.
#[derive(Default)]
pub(super) struct Known {
    said: String,
    letters: Option<Letters>,
    /// The room it was laid out in last.
    room: Option<layout::Limits>,
    natural: Size,
    least: Option<f32>,
    /// How high it is at some widths.
    heights: Vec<(f32, f32)>,
    /// How far under its upper edge the first letters stand.
    line: Option<f32>,
}

type Letters = (Pixels, Font, LineHeight, Wrapping, Shaping);

/// A text of iced: the most of what stands in boxes.
type Text = text::State<Paragraph>;

fn letters(text: &Paragraph) -> Letters {
    (
        text.size(),
        text.font(),
        text.line_height(),
        text.wrapping(),
        text.shaping(),
    )
}

/// An element in the middle of a layout, and what it has said of itself.
pub(super) struct Leaf<'x, 'a, M> {
    element: &'x mut Element<'a, M>,
    tree: &'x mut Tree,
    known: &'x mut Known,
    /// The size its own words ask for.
    pub hint: Size<Length>,
    /// It is a text, and what is known of it is that of now.
    text: bool,
    sure: bool,
    natural: Option<Node>,
    least: Option<f32>,
    /// How it lies now, where that was its whole width or one it was given.
    now: Option<Now>,
}

/// The last layout of an element, as long as it was not laid out in another way since.
enum Now {
    /// In one line with all the room there is ([`Leaf::natural`]).
    Natural,
    /// In a room of this width.
    In(f32, Node),
}

/// A browser counts in sixty-fourths of a point, and a line of words takes the next whole one: what
/// was measured never comes back a hair too narrow for its own words.
fn whole(size: f32) -> f32 {
    if size.is_finite() {
        (size * 64.0 - 0.01).ceil() / 64.0
    } else {
        0.0
    }
}

impl<'x, 'a, M> Leaf<'x, 'a, M> {
    pub fn new(element: &'x mut Element<'a, M>, tree: &'x mut Tree, known: &'x mut Known) -> Self {
        let hint = element.as_widget().size();
        let text = tree.tag == tree::Tag::of::<Text>();
        Self {
            element,
            tree,
            known,
            hint,
            text,
            sure: false,
            natural: None,
            least: None,
            now: None,
        }
    }

    /// Lays it out in `width` with as much height as it takes. With `free` it is as wide as it needs,
    /// also where it would fill the room.
    fn lay(&mut self, renderer: &Renderer, width: f32, free: bool) -> Node {
        let limits = layout::Limits::with_compression(
            Size::ZERO,
            Size::new(width, f32::INFINITY),
            Size::new(free, true),
        );
        self.lay_in(renderer, &limits)
    }

    fn lay_in(&mut self, renderer: &Renderer, limits: &layout::Limits) -> Node {
        self.now = None;
        let content = self.element.as_widget_mut();
        content.layout(self.tree, renderer, limits)
    }

    /// Makes sure that what is known is about this text.
    fn know(&mut self, renderer: &Renderer) {
        if std::mem::replace(&mut self.sure, true) {
            return;
        }
        // In the room it had it is not laid out anew, if it is the same text.
        if let Some(room) = self.known.room.take() {
            self.lay_in(renderer, &room);
            let text = self.tree.state.downcast_ref::<Text>();
            if self.known.said == text.content() && self.known.letters == Some(letters(text.raw()))
            {
                return;
            }
        }
        let natural = self.lay(renderer, f32::INFINITY, true).size();
        let text = self.tree.state.downcast_ref::<Text>();
        let first = text.raw().buffer().layout_runs().next();
        *self.known = Known {
            said: text.content().to_owned(),
            letters: Some(letters(text.raw())),
            room: None,
            natural: Size::new(whole(natural.width), whole(natural.height)),
            least: None,
            heights: Vec::new(),
            line: first.map(|run| standard::snap(run.line_y)),
        };
    }

    /// The width of the longest word of a text.
    fn word(&mut self, renderer: &Renderer) -> f32 {
        if let Some(least) = self.known.least {
            return least;
        }
        self.lay(renderer, 0.0, false);
        let text = self.tree.state.downcast_ref::<Text>();
        let least = whole(text.raw().min_bounds().width).min(self.known.natural.width);
        self.known.least = Some(least);
        least
    }

    /// The size of a text where the rules ask for it.
    fn text(&mut self, renderer: &Renderer, given: bool, room: AvailableSpace) -> Size {
        /// So many widths are asked for in one layout, and some more.
        const WIDTHS: usize = 8;
        self.know(renderer);
        let natural = self.known.natural;
        let width = match room {
            AvailableSpace::Definite(room) if given => room,
            AvailableSpace::Definite(room) if room < natural.width => room.max(self.word(renderer)),
            AvailableSpace::Definite(_) | AvailableSpace::MaxContent => natural.width,
            AvailableSpace::MinContent => self.word(renderer),
        };
        if width >= natural.width {
            return Size::new(width, natural.height);
        }
        let known = (self.known.heights.iter()).find(|(at, _)| *at == width);
        let height = known.map(|(_, height)| *height).unwrap_or_else(|| {
            let height = whole(self.lay(renderer, width, false).size().height);
            if self.known.heights.len() == WIDTHS {
                self.known.heights.remove(0);
            }
            self.known.heights.push((width, height));
            height
        });
        Size::new(width, height)
    }

    /// Its size with all the room there is.
    fn natural(&mut self, renderer: &Renderer) -> Size {
        if self.natural.is_none() {
            self.natural = Some(self.lay(renderer, f32::INFINITY, true));
            self.now = Some(Now::Natural);
        }
        let size = self.natural.as_ref().map_or(Size::ZERO, Node::size);
        Size::new(whole(size.width), whole(size.height))
    }

    /// Makes sure that it lies in a room of `width`: the rules ask for the same width more than once.
    fn stand(&mut self, renderer: &Renderer, width: f32) {
        if !matches!(&self.now, Some(Now::In(at, _)) if *at == width) {
            let node = self.lay(renderer, width, false);
            self.now = Some(Now::In(width, node));
        }
    }

    /// The least width from `from` on in which nothing of it is cut: where something is, the room grows
    /// by what is missing, until nothing is.
    fn fitting(&mut self, renderer: &Renderer, from: f32) -> f32 {
        // Every step finds at least one more word its room; more words side by side than this do not
        // stand in one box.
        const STEPS: usize = 16;
        let most = self.natural(renderer).width;
        let mut width = from;
        for _ in 0..STEPS {
            if width >= most {
                return most;
            }
            let now = self.lay(renderer, width, false);
            let cut = self
                .natural
                .as_ref()
                .map_or(0.0, |natural| squeezed(natural, &now));
            let missing = cut.max(missing(self.tree));
            if missing <= 0.01 {
                return width;
            }
            width = whole(width + missing);
        }
        most
    }

    /// As narrow as it can be: the longest word, or what does not bend.
    fn least(&mut self, renderer: &Renderer) -> f32 {
        if let Some(least) = self.least {
            return least;
        }
        let least = self.fitting(renderer, 0.0);
        self.least = Some(least);
        least
    }

    /// Its size where the rules ask for it, and how far down its first words stand if `baseline`.
    pub fn measure(
        &mut self,
        renderer: &Renderer,
        input: &LayoutInput,
        room: AvailableSpace,
        baseline: bool,
    ) -> (Size, Option<f32>) {
        let given = input.known_dimensions.width.is_some();
        if self.text {
            return (self.text(renderer, given, room), self.known.line);
        }
        let (width, bends) = match room {
            // It is as wide as it is told: how wide it would be by itself is not asked.
            AvailableSpace::Definite(room) if given && self.hint.width.is_fill() => (room, true),
            _ => {
                let natural = self.natural(renderer).width;
                let width = match room {
                    AvailableSpace::Definite(room) if given => room,
                    AvailableSpace::Definite(room) if room < natural => {
                        self.fitting(renderer, room)
                    }
                    AvailableSpace::Definite(_) | AvailableSpace::MaxContent => natural,
                    AvailableSpace::MinContent => self.least(renderer),
                };
                (width, width < natural)
            }
        };
        if bends {
            self.stand(renderer, width);
        }
        let node = match &self.now {
            Some(Now::In(_, node)) if bends => Some(node),
            _ => self.natural.as_ref(),
        };
        let height = node.map_or(0.0, |node| whole(node.size().height));
        let words = node
            .filter(|_| baseline)
            .and_then(|node| first_line(self.element, self.tree, renderer, node));
        (Size::new(width, height), words)
    }

    /// Lays it out in the box it got: `size` is the box on whole pixels, `exact` before that.
    pub fn place(&mut self, renderer: &Renderer, size: Size, exact: Size) -> Node {
        // A box on whole pixels may be a hair narrower than its words were measured.
        let mut most = Size::new(size.width.max(exact.width), size.height);
        if words(self.tree).is_some() {
            // Words go on under a box too low for them, as in a browser; a text with a bottom loses
            // its lines instead.
            most.height = f32::INFINITY;
        }
        // In a box as wide as it asked for it stands as it was measured, in all the room it wants: a
        // line cut at its end with "…" goes by a hair more than its words.
        let natural = self
            .natural
            .as_ref()
            .map_or(f32::INFINITY, |it| it.size().width);
        let own = (natural..=natural + 1.0).contains(&most.width);
        if let Some(node) = self.stands(size, most.width, own) {
            return node;
        }
        if own {
            most.width = f32::INFINITY;
        }
        let limits = layout::Limits::with_compression(size, most, Size::new(own, false));
        if self.text {
            // Also of a text nobody asked about: the box had a size of its own.
            self.know(renderer);
            self.known.room = Some(limits);
        }
        self.lay_in(renderer, &limits)
    }
}

impl<M> Leaf<'_, '_, M> {
    /// The layout it has now, if in a box of `size` it would have the same: it was measured in this width
    /// (`own`: in one line) and is as large as the box.
    fn stands(&mut self, size: Size, width: f32, own: bool) -> Option<Node> {
        // A height that fills the box, and a share of it in boxes of its own, mean something only now.
        if self.text || self.hint.height.is_fill() || holds_boxes(self.tree) {
            return None;
        }
        let node = match self.now.take()? {
            Now::Natural if own => self.natural.take()?,
            Now::In(_, node) if !own => node,
            _ => return None,
        };
        let same = |a: f32, b: f32| (a - b).abs() < 0.001;
        let now = node.size();
        (same(now.width, width) && same(now.height, size.height)).then_some(node)
    }
}

/// Whether there are boxes of [`super`] somewhere in `tree`.
fn holds_boxes(tree: &Tree) -> bool {
    tree.tag == tree::Tag::of::<Kept>() || tree.children.iter().any(holds_boxes)
}

/// The words of a text, if `tree` is one.
fn words(tree: &Tree) -> Option<&Paragraph> {
    if tree.tag == tree::Tag::of::<Text>() {
        Some(tree.state.downcast_ref::<Text>().raw())
    } else {
        crate::parts::prose::words(tree)
    }
}

/// How much wider the room of a text in `tree` has to be for its longest word.
fn missing(tree: &Tree) -> f32 {
    let own = words(tree).map_or(0.0, |words| words.min_bounds().width - words.bounds().width);
    (tree.children.iter()).fold(own, |most, child| most.max(missing(child)))
}

/// How much narrower than by itself something in `now` is that did not go on in a new line.
fn squeezed(natural: &Node, now: &Node) -> f32 {
    let (before, after) = (natural.children(), now.children());
    if before.len() != after.len() {
        return 0.0;
    }
    if before.is_empty() {
        let (before, after) = (natural.size(), now.size());
        return if after.height > before.height + 0.01 {
            0.0
        } else {
            before.width - after.width
        };
    }
    (before.iter().zip(after)).fold(0.0, |most, (before, after)| {
        most.max(squeezed(before, after))
    })
}

/// How far under the upper edge of `node` the letters of its first line stand.
fn first_line<M>(
    element: &mut Element<'_, M>,
    tree: &mut Tree,
    renderer: &Renderer,
    node: &Node,
) -> Option<f32> {
    struct First(Option<f32>);
    impl Operation for First {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn text(&mut self, _id: Option<&Id>, bounds: Rectangle, _text: &str) {
            self.0.get_or_insert(bounds.y);
        }
    }
    fn line(tree: &Tree) -> Option<f32> {
        words(tree)
            .and_then(|words| words.buffer().layout_runs().next().map(|run| run.line_y))
            .or_else(|| tree.children.iter().find_map(line))
    }
    let mut first = First(None);
    let content = element.as_widget_mut();
    content.operate(tree, Layout::new(node), renderer, &mut first);
    // Letters stand on whole pixels, wherever the sum of their sizes ends.
    Some(standard::snap(first.0? + line(tree)?))
}
