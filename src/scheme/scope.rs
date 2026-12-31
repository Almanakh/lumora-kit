//! A scope: variables overridden down the tree, as a CSS custom property set on a container
//! (`--accent: …`) holds for everything inside it.
//!
//! ```ignore
//! // A panel with its own accent: its main button takes it, and that of its menus and dialogs.
//! scheme::scope(panel).accent([0xE5, 0x48, 0x4D]);
//! // Any variable of the palette or of the person's choice.
//! scheme::scope(panel).vars(|v| v.palette.tokens.panel = DEEP);
//! // A window with its own scale (a second monitor at 150 %) is a scope with the window's look.
//! scheme::scope(window_view).scale(1.5);
//! ```
//!
//! While the content is laid out, drawn, handed events and operations, and while its pop-up
//! layers (menus, tips) are laid out and drawn — iced draws those after the tree, apart from it —
//! the scope's look is the look in force ([`super::with`]); it gives the look before it back when
//! each call returns. Scopes nest: the inner one starts from the look of the outer one.
//!
//! The scope's look is built ([`Look::build`]) once, when its values change, not on every frame: it
//! is kept in the scope's state in the widget tree, and in a small table of the thread, so that the
//! look of a scope built with [`scope_with`] and the look it draws with are one and the same. Each
//! such look has its own number ([`super::epoch`]): a cache keyed on it in one panel is not rebuilt
//! by the other panel.
//!
//! **What a scope does not reach.** Parts read the look while they lay out and draw, so wrapping a
//! built tree is enough for them. Code that reads the look while it *builds* the tree — a skin
//! made in `view`, a colour taken into a message — reads the look in force then, outside the scope.
//! Build such content inside the scope: [`scope_with`]. A canvas of the application inside a scope
//! draws with the look of the nearest scope it is drawn in.

use std::cell::RefCell;
use std::rc::Rc;

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::{Color, Element, Event, Length, Rectangle, Size, Vector};

use super::place::Place;
use super::worn::Worn;
use super::{Look, Options, Palette};
use crate::theme::accent::Rgb;

/// What a scope may override: the palette and the person's choice its look is built from. A scope
/// starts from those of the look it is in.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Vars {
    /// Colours, materials and fonts.
    pub palette: Palette,
    /// Selection colour, glow, scale and the rest of the person's choice.
    pub choice: Options,
}

impl Vars {
    fn of(look: &Look) -> Self {
        Self {
            palette: look.palette,
            choice: look.choice,
        }
    }
}

/// Content with its own look; turn it into an [`Element`] with `.into()`.
pub struct Scope<'a, M> {
    content: Content<'a, M>,
    over: Over<'a>,
    ground: Option<f32>,
    lit: Option<f32>,
}

enum Content<'a, M> {
    Built(Element<'a, M>),
    Later(Box<dyn FnOnce() -> Element<'a, M> + 'a>),
}

/// The overrides of a scope.
struct Over<'a> {
    /// A whole look to start from; `None` — the look the scope is in.
    base: Option<Box<Look>>,
    /// Changes of the variables, in order.
    changes: Vec<Change<'a>>,
    /// The scope is this place and nothing more: its look is kept with the look it is in.
    place: Option<Place>,
    /// What pops up over the window from the content keeps the look around the scope.
    pops_out: bool,
}

/// One change of the variables of a scope.
type Change<'a> = Box<dyn Fn(&mut Vars) + 'a>;

/// `content` with its own look: give the variables with [`Scope::vars`] (or [`Scope::accent`],
/// [`Scope::scale`], [`Scope::look`]). Content built beforehand keeps what it read while it was
/// built — see [`scope_with`].
pub fn scope<'a, M>(content: impl Into<Element<'a, M>>) -> Scope<'a, M> {
    Scope {
        content: Content::Built(content.into()),
        over: Over {
            base: None,
            changes: Vec::new(),
            place: None,
            pops_out: false,
        },
        ground: None,
        lit: None,
    }
}

/// The same, but the content is built by `build` with the scope's look in force: for content that
/// reads the look while it is built (skins made in `view`).
pub fn scope_with<'a, M>(build: impl FnOnce() -> Element<'a, M> + 'a) -> Scope<'a, M> {
    Scope {
        content: Content::Later(Box::new(build)),
        over: Over {
            base: None,
            changes: Vec::new(),
            place: None,
            pops_out: false,
        },
        ground: None,
        lit: None,
    }
}

impl<'a, M> Scope<'a, M> {
    /// The scope is a spot of the window: a menu opened from it floats over the window and is drawn
    /// with the look around the scope.
    #[must_use]
    pub(super) fn pops_out(mut self) -> Self {
        self.over.pops_out = true;
        self
    }

    /// The scope is `place`: `change` dresses the variables for it.
    #[must_use]
    pub(super) fn place(self, place: Place, change: impl Fn(&mut Vars) + 'a) -> Self {
        let mut scope = self.vars(change).pops_out();
        scope.over.place = Some(place);
        scope
    }

    /// The content is a ground of its own with corners of this radius ([`super::lying`]).
    #[must_use]
    pub(super) fn ground(mut self, radius: f32) -> Self {
        self.ground = Some(radius);
        self
    }

    /// The content, with corners of this radius, keeps its own light and colours when the panel it is
    /// in goes dimmer because another one is in use: a film is watched while the hands are elsewhere.
    #[must_use]
    pub fn lit(mut self, radius: f32) -> Self {
        self.lit = Some(radius);
        self
    }

    /// Changes variables of the scope; derived colours (the selection shades, the fit of text inks
    /// and of the scrollbar) are worked out again from them.
    #[must_use]
    pub fn vars(mut self, change: impl Fn(&mut Vars) + 'a) -> Self {
        self.over.changes.push(Box::new(change));
        self
    }

    /// The accent of the scope: the fill of its main button. A selection of its own is a variable:
    /// `.vars(|v| v.palette.materials.sel = colour)`.
    #[must_use]
    pub fn accent(self, rgb: Rgb) -> Self {
        self.vars(move |vars| vars.choice.accent = Some(rgb))
    }

    /// The scale of the scope: a window on a monitor of another scale draws its one-point lines
    /// and edges on whole pixels of that monitor.
    #[must_use]
    pub fn scale(self, scale: f32) -> Self {
        self.vars(move |vars| vars.choice.scale = scale)
    }

    /// Starts from `look` instead of the look the scope is in: the look of a whole window. Without
    /// further [`Scope::vars`] it is used as given, not built again.
    #[must_use]
    pub fn look(mut self, look: Look) -> Self {
        self.over.base = Some(Box::new(look));
        self
    }
}

impl<'a, M: 'a> From<Scope<'a, M>> for Element<'a, M> {
    fn from(scope: Scope<'a, M>) -> Self {
        let Scope {
            content,
            over,
            ground,
            lit,
        } = scope;
        let content = match content {
            Content::Built(content) => content,
            Content::Later(build) => {
                let resolved = over.resolve();
                let _in = resolved.as_ref().map(Resolved::enter);
                build()
            }
        };
        Element::new(Scoped {
            content,
            over,
            ground,
            lit,
            memo: RefCell::new(None),
        })
    }
}

/// What a look was made from: equal keys give the same look and number.
#[derive(Debug, Clone, PartialEq)]
#[allow(
    clippy::large_enum_variant,
    reason = "a key is made once per view of a scope and kept in place, not moved around"
)]
enum Key {
    /// A look given whole.
    Given(Box<Look>),
    /// A look built from variables: those of the look numbered `outer` changed, or those of a given
    /// look (`outer` is `None`); `ink` — the reference-sheet ink they were built under.
    Built {
        outer: Option<u64>,
        vars: Vars,
        ink: Option<Color>,
    },
}

impl Over<'_> {
    /// The scope's look under the look in force, looked up or made.
    fn resolve(&self) -> Option<Resolved> {
        let make = || self.key().map(|key| made(&key));
        match self.place {
            Some(place) => super::worn::placed(place, make),
            None => make(),
        }
    }

    /// The key of the scope's look under the look in force; `None` — the scope changes nothing: it
    /// has no changes, or they leave the variables as they are.
    fn key(&self) -> Option<Key> {
        if self.changes.is_empty() {
            return self.base.clone().map(Key::Given);
        }
        let (outer, mut vars) = match self.base.as_deref() {
            Some(look) => (None, Vars::of(look)),
            None => (Some(super::epoch()), super::with(Vars::of)),
        };
        let before = vars;
        for change in &self.changes {
            change(&mut vars);
        }
        if outer.is_some() && vars == before {
            return None;
        }
        Some(Key::Built {
            outer,
            vars,
            ink: super::sheet_ink(),
        })
    }
}

/// A look of a scope and its number.
#[derive(Debug, Clone)]
pub(super) struct Resolved {
    look: Rc<Worn>,
    epoch: u64,
}

impl Resolved {
    fn enter(&self) -> super::Entered {
        super::enter(&self.look, self.epoch)
    }
}

/// How many scope looks a thread keeps besides those in widget trees.
const KEPT: usize = 8;

thread_local! {
    /// Scope looks made lately, the latest first.
    static MADE: RefCell<Vec<(Key, Resolved)>> = const { RefCell::new(Vec::new()) };
}

#[cfg(test)]
thread_local! {
    /// How many looks scopes have built (tests).
    static BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The look of `key`: from the table, or built and numbered.
fn made(key: &Key) -> Resolved {
    MADE.with(|made| {
        let mut made = made.borrow_mut();
        if let Some(at) = made.iter().position(|(held, _)| held == key) {
            let entry = made.remove(at);
            let resolved = entry.1.clone();
            made.insert(0, entry);
            return resolved;
        }
        let look = match key {
            Key::Given(look) => **look,
            Key::Built { vars, .. } => {
                #[cfg(test)]
                BUILT.with(|built| built.set(built.get() + 1));
                Look::build(vars.palette, vars.choice)
            }
        };
        let resolved = Resolved {
            look: Worn::new(look),
            epoch: super::issue(),
        };
        made.insert(0, (key.clone(), resolved.clone()));
        made.truncate(KEPT);
        resolved
    })
}

/// The scope's state in the widget tree: the key and look it drew with last.
#[derive(Default)]
struct State(RefCell<Option<(Key, Resolved)>>);

struct Scoped<'a, M> {
    content: Element<'a, M>,
    over: Over<'a>,
    /// Corners of the ground the content is, if it is one.
    ground: Option<f32>,
    /// Corners of the content, if the dimming of its panel leaves it out.
    lit: Option<f32>,
    /// The key and look this widget resolved, under the number of the look it is in: the overrides
    /// of one widget do not change, so it looks again only when the outer look does.
    memo: RefCell<Option<(u64, Found)>>,
}

/// The key and look of a scope; `None` — the scope changes nothing.
type Found = Option<(Key, Resolved)>;

impl<M> Scoped<'_, M> {
    fn resolve(&self, state: Option<&State>) -> Option<Resolved> {
        if self.over.place.is_some() {
            return self.over.resolve();
        }
        let outer = super::epoch();
        let fresh = matches!(self.memo.borrow().as_ref(), Some((at, _)) if *at == outer);
        if !fresh {
            let found = self.over.key().map(|key| {
                let held = state.and_then(|State(held)| {
                    held.borrow()
                        .as_ref()
                        .filter(|(was, _)| *was == key)
                        .map(|(_, resolved)| resolved.clone())
                });
                let resolved = held.unwrap_or_else(|| made(&key));
                (key, resolved)
            });
            *self.memo.borrow_mut() = Some((outer, found));
        }
        let memo = self.memo.borrow();
        let (key, resolved) = memo.as_ref().and_then(|(_, found)| found.as_ref())?;
        // The tree keeps the look from frame to frame; the memo may have been filled by a call
        // without the tree (`size`).
        if let Some(State(held)) = state {
            let stale = held
                .borrow()
                .as_ref()
                .is_none_or(|(_, was)| was.epoch != resolved.epoch);
            if stale {
                *held.borrow_mut() = Some((key.clone(), resolved.clone()));
            }
        }
        Some(resolved.clone())
    }

    fn resolve_in(&self, tree: &Tree) -> Option<Resolved> {
        let state = match &tree.state {
            tree::State::Some(_) => Some(tree.state.downcast_ref::<State>()),
            tree::State::None => None,
        };
        self.resolve(state)
    }
}

/// Puts `resolved` in force for as long as the returned value lives.
fn enter(resolved: &Option<Resolved>) -> Option<super::Entered> {
    resolved.as_ref().map(Resolved::enter)
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Scoped<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        let _in = enter(&self.resolve(None));
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        let _in = enter(&self.resolve_in(tree));
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        let _in = enter(&self.resolve(None));
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        let _in = enter(&self.resolve(None));
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let _in = enter(&self.resolve_in(tree));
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
        let _in = enter(&self.resolve_in(tree));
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
        let _in = enter(&self.resolve_in(tree));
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
        let _in = enter(&self.resolve_in(tree));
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
        let _in = enter(&self.resolve_in(tree));
        if let Some(radius) = self.ground {
            super::with(|look| {
                crate::recede::note(layout.bounds(), radius, viewport, look.veil);
            });
        }
        if let Some(radius) = self.lit {
            crate::recede::note(layout.bounds(), radius, viewport, crate::recede::NO_VEIL);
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
        let resolved = self.resolve_in(tree);
        let _in = enter(&resolved);
        let inner = self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )?;
        Some(wrap(inner, resolved.filter(|_| !self.over.pops_out)))
    }
}

/// A pop-up layer of the content with the scope's look: iced lays out and draws it after the
/// tree, when the scope has returned.
fn wrap<'b, M: 'b>(
    inner: overlay::Element<'b, M, iced::Theme, iced::Renderer>,
    resolved: Option<Resolved>,
) -> overlay::Element<'b, M, iced::Theme, iced::Renderer> {
    match resolved {
        Some(resolved) => overlay::Element::new(Box::new(Layer { inner, resolved })),
        None => inner,
    }
}

struct Layer<'b, M> {
    inner: overlay::Element<'b, M, iced::Theme, iced::Renderer>,
    resolved: Resolved,
}

impl<M> overlay::Overlay<M, iced::Theme, iced::Renderer> for Layer<'_, M> {
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        let _in = self.resolved.enter();
        self.inner.as_overlay_mut().layout(renderer, bounds)
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let _in = self.resolved.enter();
        self.inner
            .as_overlay()
            .draw(renderer, theme, style, layout, cursor);
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let _in = self.resolved.enter();
        self.inner
            .as_overlay_mut()
            .operate(layout, renderer, operation);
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
        let _in = self.resolved.enter();
        self.inner
            .as_overlay_mut()
            .update(event, layout, cursor, renderer, clipboard, shell);
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let _in = self.resolved.enter();
        self.inner
            .as_overlay()
            .mouse_interaction(layout, cursor, renderer)
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &iced::Renderer,
    ) -> Option<overlay::Element<'c, M, iced::Theme, iced::Renderer>> {
        let resolved = self.resolved.clone();
        let _in = resolved.enter();
        let inner = self.inner.as_overlay_mut().overlay(layout, renderer)?;
        Some(wrap(inner, Some(resolved)))
    }

    fn index(&self) -> f32 {
        self.inner.as_overlay().index()
    }
}

#[cfg(test)]
mod tests;
