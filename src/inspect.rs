//! An inspector in the manner of a browser's DevTools: point at a part and see its box, its
//! padding and the room its shadow takes drawn over the window, with a plate that says its role
//! and name, its variant and size, and the table tokens behind its numbers and colours.
//!
//! **Feature `inspect`** (off by default): the module is there only with it, and the same in debug
//! and release builds. The parts wrap themselves for the inspector only after the application has
//! asked for it — [`inspector`] or [`set`] was called on the window thread — so an application that
//! never calls them pays nothing, and one that wants it in debug builds only calls it under its own
//! `cfg`:
//!
//! ```text
//! // Before the first view: tells the parts to describe themselves, even with the inspector off.
//! #[cfg(debug_assertions)]
//! lumora_kit::inspect::set(false);
//! let view = column![/* … */];
//! #[cfg(debug_assertions)]
//! let view = lumora_kit::inspect::inspector(view);
//! ```
//!
//! Ctrl+Shift+I (Cmd+Shift+I on macOS) turns it on and off; [`set`] does it from the program, for
//! a flag such as an environment variable. It draws in a layer above the content and changes
//! neither the layout nor the widget tree. What it does not see: the content of overlays (menus,
//! tooltips), which is not part of the window's walk.
//!
//! With a table of numbers from the application ([`edit_with`]) the plate changes them: a click pins
//! the plate of a part, a click on a number there types over it, Enter writes, Esc does not.

mod edit;

use std::cell::{Cell, RefCell};

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::text::{self as core_text, Renderer as _};
use iced::advanced::widget::operation::Scrollable;
use iced::advanced::widget::{Id, Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, mouse, overlay};
use iced::keyboard::{self, key};
use iced::{
    Border, Color, Element, Event, Length, Padding, Pixels, Point, Rectangle, Size, Vector,
};

pub use edit::{Number, Numbers, Row, edit_with};

use crate::finish::Overflow as Outsets;
use crate::meaning::Meaning;
use crate::scheme as look;
use crate::standard;

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    // The application of this window thread uses the inspector: the parts describe themselves.
    static ASKED: Cell<bool> = const { Cell::new(false) };
    static SHOWN: RefCell<Option<Report>> = const { RefCell::new(None) };
}

/// Turns the inspector of this window thread on or off.
pub fn set(on: bool) {
    ASKED.set(true);
    ON.set(on);
    if !on {
        edit::clear();
        SHOWN.with(|shown| *shown.borrow_mut() = None);
    }
}

/// Whether the inspector is on.
pub fn on() -> bool {
    ON.get()
}

/// What a part knows about itself beyond its [`Meaning`]: given by the parts of the kit, and by
/// a part of an application through [`described`].
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct Spec {
    /// What the part is, when it has no role of its own: «surface», «tray».
    pub part: &'static str,
    /// Its `variant`, in the words of the web.
    pub variant: Option<&'static str>,
    /// Its `size`.
    pub size: Option<&'static str>,
    /// The row of the size table its box comes from ([`standard::Kind`]): `BUTTON`.
    pub measure: Option<&'static str>,
    /// Padding inside the box.
    pub padding: Padding,
    /// Corner radius.
    pub radius: Option<f32>,
    /// What is painted and with which token of the palette: `("fill", "raise")`.
    pub colours: &'static [(&'static str, &'static str)],
    /// How far its shadow reaches past the box.
    pub shadow: Outsets,
    /// Numbers of the table it is drawn with, beside its height and radius, with the word for each:
    /// `("text", "text.sm.size")`. They can be changed in the plate, so only the ones that move it.
    pub tokens: &'static [(&'static str, &'static str)],
}

/// What the plate and the frames show about the part under the mouse.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Report {
    /// The box of the part, in window points.
    pub bounds: Rectangle,
    /// The role and the name, as the plate's first line says them.
    pub title: String,
    /// The other lines of the plate.
    pub lines: Vec<String>,
    /// Padding inside the box.
    pub padding: Padding,
    /// How far the shadow reaches past the box.
    pub shadow: Outsets,
    /// The plate stays on this part until another one is chosen.
    pub pinned: bool,
    /// The numbers of a pinned part that can be typed over ([`edit_with`]).
    pub rows: Vec<Row>,
    /// The row being typed.
    pub typing: Option<usize>,
    /// Why the number typed was not written.
    pub wrong: Option<String>,
}

/// The part under the mouse as the inspector shows it; `None` while it is off or over nothing.
pub fn shown() -> Option<Report> {
    SHOWN.with(|shown| shown.borrow().clone())
}

/// The box of the number in row `row` of the pinned plate, in a window `window`: where a test
/// clicks to type over it.
#[doc(hidden)]
pub fn value_box(row: usize, window: Rectangle) -> Option<Rectangle> {
    let report = shown().filter(|report| report.pinned)?;
    plate(&report, window).values.get(row).copied()
}

/// `content` with the inspector over it. Laid out and handled as `content`.
pub fn inspector<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    ASKED.set(true);
    Element::new(Tap {
        content: content.into(),
        kind: Kind::Inspector,
    })
}

/// `content` that tells the inspector `spec`. Drawn, laid out and handled as `content`; until the
/// application has asked for the inspector ([`set`] or [`inspector`]) it is `content` itself.
pub fn described<'a, M: 'a>(content: impl Into<Element<'a, M>>, spec: Spec) -> Element<'a, M> {
    if !ASKED.get() {
        return content.into();
    }
    Element::new(Tap {
        content: content.into(),
        kind: Kind::Described(spec),
    })
}

/// The name of a step of the spacing scale.
fn space(px: f32) -> Option<&'static str> {
    use standard::scale as s;
    [
        (s::SPACE_PX, "SPACE_PX"),
        (s::SPACE_0_5, "SPACE_0_5"),
        (s::SPACE_1, "SPACE_1"),
        (s::SPACE_1_5, "SPACE_1_5"),
        (s::SPACE_2, "SPACE_2"),
        (s::SPACE_2_5, "SPACE_2_5"),
        (s::SPACE_3, "SPACE_3"),
        (s::SPACE_3_5, "SPACE_3_5"),
        (s::SPACE_4, "SPACE_4"),
        (s::SPACE_5, "SPACE_5"),
        (s::SPACE_6, "SPACE_6"),
        (s::SPACE_7, "SPACE_7"),
        (s::SPACE_8, "SPACE_8"),
        (s::SPACE_10, "SPACE_10"),
    ]
    .into_iter()
    .find_map(|(step, name)| (step == px).then_some(name))
}

/// The name of a radius of the scale.
fn rounded(px: f32) -> Option<&'static str> {
    use standard::scale as s;
    [
        (s::ROUNDED_XS, "ROUNDED_XS"),
        (s::ROUNDED_SM, "ROUNDED_SM"),
        (s::ROUNDED_MD, "ROUNDED_MD"),
        (s::ROUNDED_LG, "ROUNDED_LG"),
        (s::ROUNDED_XL, "ROUNDED_XL"),
    ]
    .into_iter()
    .find_map(|(step, name)| (step == px).then_some(name))
}

/// The colour of a palette token a [`Spec`] names.
fn colour(token: &str) -> Option<Color> {
    look::with(|look| {
        let m = &look.materials;
        Some(match token {
            "base" => m.base,
            "raise" => m.raise,
            "tray" => m.tray,
            "hair" => m.hair,
            "hair_strong" => m.hair_strong,
            "hover" => m.hover,
            "on" => m.on,
            "t1" => m.t1,
            // The primary button's fill: the accent, moved until its word reads on it.
            "accent_fill" => crate::state::main_fill(look),
            "danger" => crate::theme::danger(),
            own => return look.app.by_name(own),
        })
    })
}

fn hex(c: Color) -> String {
    let [r, g, b, a] = c.into_rgba8();
    if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    }
}

/// A part of the walk: what it means, what it tells about itself, or both.
struct Found {
    bounds: Rectangle,
    visible: Option<Rectangle>,
    meaning: Option<Meaning>,
    spec: Option<Spec>,
}

/// The walk that collects the parts of a window where they are on screen.
#[derive(Default)]
struct Walk {
    parts: Vec<Found>,
    offset: Vector,
    clip: Option<Rectangle>,
    /// The scroll of the area whose content is walked next.
    scrolled: Option<(Vector, Rectangle)>,
}

impl Walk {
    fn found(&mut self, bounds: Rectangle) -> &mut Found {
        let bounds = bounds - self.offset;
        // A part told by both its meaning and its description, one inside the other.
        let same = self.parts.last().is_some_and(|last| last.bounds == bounds);
        if !same {
            let visible = match self.clip {
                Some(clip) => clip.intersection(&bounds),
                None => Some(bounds),
            };
            self.parts.push(Found {
                bounds,
                visible,
                meaning: None,
                spec: None,
            });
        }
        let last = self.parts.len() - 1;
        &mut self.parts[last]
    }

    /// The topmost part under `at`: the last one of the walk, a child after its parent and a
    /// later layer after an earlier one.
    fn at(&self, at: Point) -> Option<&Found> {
        self.parts
            .iter()
            .rev()
            .find(|part| part.visible.is_some_and(|visible| visible.contains(at)))
    }
}

impl Operation for Walk {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let saved = (self.offset, self.clip);
        if let Some((scroll, view)) = self.scrolled.take() {
            self.offset += scroll;
            self.clip = Some(match self.clip {
                Some(clip) => clip.intersection(&view).unwrap_or_default(),
                None => view,
            });
        }
        operate(self);
        (self.offset, self.clip) = saved;
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        _content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.scrolled = Some((translation, bounds - self.offset));
    }

    fn custom(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn std::any::Any) {
        if let Some(meaning) = state.downcast_ref::<Meaning>() {
            self.found(bounds).meaning = Some(meaning.clone());
        } else if let Some(spec) = state.downcast_ref::<Spec>() {
            self.found(bounds).spec = Some(spec.clone());
        }
    }
}

fn report(part: &Found) -> Report {
    let spec = part.spec.clone().unwrap_or_default();
    let title = match &part.meaning {
        Some(meaning) => {
            let mut title = meaning.role.aria().to_owned();
            if !meaning.name.is_empty() {
                title.push_str(&format!(" \"{}\"", meaning.name));
            }
            for word in meaning.state.words() {
                title.push_str(&format!(", {word}"));
            }
            title
        }
        None => spec.part.to_owned(),
    };
    let mut lines = Vec::new();
    let form: Vec<String> = [("variant", spec.variant), ("size", spec.size)]
        .into_iter()
        .filter_map(|(what, value)| value.map(|value| format!("{what} {value}")))
        .collect();
    if !form.is_empty() {
        lines.push(form.join(", "));
    }
    let size = part.bounds.size();
    let mut measure = format!("{} x {}", size.width.round(), size.height.round());
    if let Some(name) = spec.measure {
        measure.push_str(&format!(", {name}"));
    }
    if let Some(name) = space(size.height.round()) {
        measure.push_str(&format!(", height {name}"));
    }
    lines.push(measure);
    let p = spec.padding;
    if p != Padding::ZERO {
        let side = |px: f32| match space(px) {
            Some(name) => format!("{px} {name}"),
            None => px.to_string(),
        };
        lines.push(if p.top == p.bottom && p.left == p.right {
            format!("padding {} / {}", side(p.top), side(p.left))
        } else {
            format!("padding {} {} {} {}", p.top, p.right, p.bottom, p.left)
        });
    }
    if let Some(radius) = spec.radius {
        lines.push(match rounded(radius) {
            Some(name) => format!("radius {radius} {name}"),
            None => format!("radius {radius}"),
        });
    }
    for (what, token) in spec.colours {
        if let Some(value) = colour(token) {
            lines.push(format!("{what} {token} {}", hex(value)));
        }
    }
    let s = spec.shadow;
    if s != Outsets::ZERO {
        lines.push(format!(
            "shadow room {} {} {} {}",
            s.top.ceil(),
            s.right.ceil(),
            s.bottom.ceil(),
            s.left.ceil()
        ));
    }
    if let Some(value) = part.meaning.as_ref().and_then(|m| m.value.as_ref()) {
        lines.push(format!("value {value}"));
    }
    Report {
        bounds: part.bounds,
        title,
        lines,
        padding: spec.padding,
        shadow: spec.shadow,
        pinned: false,
        rows: Vec::new(),
        typing: None,
        wrong: None,
    }
}

enum Kind {
    Inspector,
    Described(Spec),
}

/// The wrapper of both jobs: it has the very tree of its content, so it adds no level to it.
struct Tap<'a, M> {
    content: Element<'a, M>,
    kind: Kind,
}

impl<M> Tap<'_, M> {
    fn walk(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &iced::Renderer) -> Walk {
        let mut walk = Walk::default();
        self.content
            .as_widget_mut()
            .operate(tree, layout, renderer, &mut walk);
        walk
    }

    /// The clicks and keys of the inspector itself, when it can change numbers: whether `event` was
    /// one, and so is not for the window.
    fn takes(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> bool {
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let Some(at) = cursor.position() else {
                    return false;
                };
                let window = layout.bounds();
                match shown().filter(|report| report.pinned) {
                    Some(report) if plate(&report, window).bounds.contains(at) => {
                        edit::press(&report, window, at);
                    }
                    _ => edit::pin(&self.walk(tree, layout, renderer), at),
                }
                edit::hold(true);
                true
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => edit::hold(false),
            Event::Keyboard(event) => edit::key(event),
            _ => false,
        }
    }

    /// Looks for the part under the mouse again; asks for a frame when it is another one.
    fn look_at(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        shell: &mut Shell<'_, M>,
    ) {
        let walk = self.walk(tree, layout, renderer);
        let report = edit::follow(&walk)
            .or_else(|| cursor.position().and_then(|at| walk.at(at)).map(report));
        SHOWN.with(|shown| {
            if *shown.borrow() != report {
                *shown.borrow_mut() = report;
                shell.request_redraw();
            }
        });
    }
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Tap<'_, M> {
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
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
        self.content.as_widget_mut().layout(tree, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Kind::Described(spec) = &mut self.kind {
            operation.custom(None, layout.bounds(), spec);
        }
        self.content
            .as_widget_mut()
            .operate(tree, layout, renderer, operation);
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
        let inspecting = matches!(self.kind, Kind::Inspector);
        if inspecting
            && let Event::Keyboard(keyboard::Event::KeyPressed {
                physical_key: key::Physical::Code(key::Code::KeyI),
                modifiers,
                repeat: false,
                ..
            }) = event
            && modifiers.command()
            && modifiers.shift()
        {
            set(!on());
            if on() {
                self.look_at(tree, layout, cursor, renderer, shell);
            }
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        if inspecting && on() && edit::ready() && self.takes(tree, event, layout, cursor, renderer)
        {
            self.look_at(tree, layout, cursor, renderer, shell);
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        self.content.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        // The mouse moved, or a new frame: the content may have changed under a still mouse.
        if inspecting
            && on()
            && matches!(
                event,
                Event::Mouse(_) | Event::Window(iced::window::Event::RedrawRequested(_))
            )
        {
            self.look_at(tree, layout, cursor, renderer, shell);
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if matches!(self.kind, Kind::Inspector)
            && on()
            && edit::ready()
            && let Some(at) = cursor.position()
        {
            // A click chooses a part, as the picker of DevTools; over the plate it types or nothing.
            let plate = shown()
                .filter(|report| report.pinned)
                .map(|report| plate(&report, layout.bounds()))
                .filter(|plate| plate.bounds.contains(at));
            return match plate {
                Some(plate) if plate.values.iter().any(|value| value.contains(at)) => {
                    mouse::Interaction::Text
                }
                Some(_) => mouse::Interaction::Idle,
                None => mouse::Interaction::Crosshair,
            };
        }
        self.content
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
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
        self.content
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
        if matches!(self.kind, Kind::Inspector)
            && on()
            && let Some(report) = shown()
        {
            let window = layout.bounds();
            renderer.with_layer(window, |renderer| paint(renderer, &report, window));
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, iced::Theme, iced::Renderer>> {
        self.content
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation)
    }
}

/// The inspector's own colours: the same over any palette, as a tool over a page.
const FRAME: Color = Color {
    r: 0.25,
    g: 0.6,
    b: 1.0,
    a: 1.0,
};
const PADDING: Color = Color {
    r: 0.3,
    g: 0.85,
    b: 0.45,
    a: 0.35,
};
const SHADOW: Color = Color {
    r: 1.0,
    g: 0.6,
    b: 0.15,
    a: 0.9,
};
const PLATE: Color = Color {
    r: 0.07,
    g: 0.08,
    b: 0.1,
    a: 1.0,
};
const WORDS: Color = Color {
    r: 0.92,
    g: 0.94,
    b: 0.97,
    a: 1.0,
};
const QUIET: Color = Color {
    r: 0.62,
    g: 0.66,
    b: 0.72,
    a: 1.0,
};
const TEXT: f32 = standard::scale::TEXT_SM;
const LINE: f32 = standard::scale::SPACE_4;
const PAD: f32 = standard::scale::SPACE_2;

fn paint(renderer: &mut iced::Renderer, report: &Report, window: Rectangle) {
    let b = report.bounds;
    let mut fill = |bounds: Rectangle, background: Color, line: Color| {
        if bounds.width > 0.0 && bounds.height > 0.0 {
            renderer.fill_quad(
                Quad {
                    bounds,
                    border: Border {
                        color: line,
                        width: if line.a > 0.0 { 1.0 } else { 0.0 },
                        radius: 0.0.into(),
                    },
                    ..Quad::default()
                },
                background,
            );
        }
    };
    let s = report.shadow;
    if s != Outsets::ZERO {
        let room = Rectangle {
            x: b.x - s.left,
            y: b.y - s.top,
            width: b.width + s.left + s.right,
            height: b.height + s.top + s.bottom,
        };
        fill(room, Color::TRANSPARENT, SHADOW);
    }
    let p = report.padding;
    let inner = (b.height - p.top - p.bottom).max(0.0);
    for strip in [
        Rectangle::new(b.position(), Size::new(b.width, p.top)),
        Rectangle::new(
            Point::new(b.x, b.y + b.height - p.bottom),
            Size::new(b.width, p.bottom),
        ),
        Rectangle::new(Point::new(b.x, b.y + p.top), Size::new(p.left, inner)),
        Rectangle::new(
            Point::new(b.x + b.width - p.right, b.y + p.top),
            Size::new(p.right, inner),
        ),
    ] {
        fill(strip, PADDING, Color::TRANSPARENT);
    }
    fill(b, Color::TRANSPARENT, FRAME);

    if report.pinned {
        // The frame of a pinned part is twice as thick: the plate stays when the mouse goes.
        fill(
            b.shrink(standard::scale::SPACE_PX),
            Color::TRANSPARENT,
            FRAME,
        );
    }

    let plate = plate(report, window);
    fill(plate.bounds, PLATE, FRAME);
    let typed = report.typing.and_then(|row| plate.values.get(row).copied());
    for value in &plate.values {
        let ground = match typed {
            Some(typed) if typed == *value && edit::whole() => FRAME,
            Some(typed) if typed == *value => Color::BLACK,
            _ => Color::TRANSPARENT,
        };
        fill(*value, ground, FRAME);
    }
    if let (Some(value), Some(row)) = (typed, report.typing)
        && !edit::whole()
    {
        let caret = Rectangle {
            x: value.x + CELL + measured(&report.rows[row].value),
            y: value.y + standard::scale::SPACE_0_5,
            width: standard::scale::SPACE_PX,
            height: value.height - 2.0 * standard::scale::SPACE_0_5,
        };
        fill(caret, WORDS, Color::TRANSPARENT);
    }
    for (words, at, ink) in &plate.words {
        renderer.fill_text(
            core_text::Text {
                content: words.clone(),
                bounds: Size::new(plate.bounds.width, LINE),
                size: Pixels(standard::text(TEXT)),
                line_height: core_text::LineHeight::Absolute(Pixels(LINE)),
                font: crate::theme::font(),
                align_x: core_text::Alignment::Left,
                align_y: iced::alignment::Vertical::Top,
                shaping: core_text::Shaping::default(),
                wrapping: core_text::Wrapping::None,
            },
            *at,
            *ink,
            plate.bounds,
        );
    }
}

/// The plate laid out: what is written where, and the boxes of the numbers in the order of
/// [`Report::rows`].
struct Plate {
    bounds: Rectangle,
    values: Vec<Rectangle>,
    words: Vec<(String, Point, Color)>,
}

/// The room of a number inside its box.
const CELL: f32 = standard::scale::SPACE_1;

fn measured(words: &str) -> f32 {
    let face = crate::measure::Face {
        size: standard::text(TEXT),
        kind: crate::measure::FontKind::Regular,
    };
    crate::measure::measured(words, face).ceil()
}

/// The plate of `report` inside `window`: the lines, then a row a number — its word, its box, its
/// token and how many parts on screen take it.
fn plate(report: &Report, window: Rectangle) -> Plate {
    let widest = |words: &mut dyn Iterator<Item = f32>| words.fold(0.0, f32::max);
    let lines: Vec<&str> = std::iter::once(report.title.as_str())
        .chain(report.lines.iter().map(String::as_str))
        .collect();
    // «16+»: only the parts that describe themselves are counted.
    let sources: Vec<String> = report
        .rows
        .iter()
        .map(|row| format!("{} · {}+ here", row.token, row.parts))
        .collect();
    let label_w = widest(&mut report.rows.iter().map(|row| measured(row.label)));
    let value_w = widest(&mut report.rows.iter().map(|row| measured(&row.value)))
        .max(edit::VALUE.width - 2.0 * CELL)
        + 2.0 * CELL;
    let value_x = label_w + PAD;
    let source_x = value_x + value_w + PAD;
    let wrong = report.wrong.as_deref().into_iter();
    let width = widest(&mut lines.iter().copied().chain(wrong).map(measured)).max(widest(
        &mut sources.iter().map(|source| source_x + measured(source)),
    )) + 2.0 * PAD;
    let count = lines.len() + report.rows.len() + usize::from(report.wrong.is_some());
    let height = LINE * count as f32 + PAD;
    let bounds = plate_at(report.bounds, Size::new(width, height), window);

    let left = bounds.x + PAD;
    let mut y = bounds.y + PAD / 2.0;
    let mut words = Vec::new();
    let mut values = Vec::new();
    for line in lines {
        words.push((line.to_owned(), Point::new(left, y), WORDS));
        y += LINE;
    }
    for (row, source) in report.rows.iter().zip(sources) {
        words.push((row.label.to_owned(), Point::new(left, y), WORDS));
        let value = Rectangle::new(
            Point::new(left + value_x, y + (LINE - edit::VALUE.height) / 2.0),
            Size::new(value_w, edit::VALUE.height),
        );
        words.push((row.value.clone(), Point::new(value.x + CELL, y), WORDS));
        words.push((source, Point::new(left + source_x, y), QUIET));
        values.push(value);
        y += LINE;
    }
    if let Some(wrong) = &report.wrong {
        words.push((wrong.clone(), Point::new(left, y), edit::WRONG));
    }
    Plate {
        bounds,
        values,
        words,
    }
}

/// Where the plate goes: above the part (tooltips open below), else below, inside the window.
fn plate_at(part: Rectangle, plate: Size, window: Rectangle) -> Rectangle {
    let gap = standard::scale::SPACE_1;
    let above = part.y - gap - plate.height;
    let y = if above >= window.y {
        above
    } else {
        (part.y + part.height + gap).min(window.y + window.height - plate.height)
    };
    let x = part
        .x
        .min(window.x + window.width - plate.width)
        .max(window.x);
    Rectangle::new(Point::new(x, y.max(window.y)), plate)
}

#[cfg(test)]
mod tests {
    use iced::widget::{Space, column, container, scrollable};

    use super::*;
    use crate::form::Variant;
    use crate::parts::word;

    const WINDOW: Size = Size::new(320.0, 200.0);

    /// Moves the mouse to `at` over `view` and gives what the inspector shows.
    fn point(view: Element<'_, ()>, at: Point) -> Option<Report> {
        let mut ui = iced_test::Simulator::with_size(iced::Settings::default(), WINDOW, view);
        ui.point_at(at);
        ui.simulate([Event::Mouse(mouse::Event::CursorMoved { position: at })]);
        shown()
    }

    fn play() -> Element<'static, ()> {
        container(word::word("Play").variant(Variant::Primary).on_press(()))
            .padding(40)
            .into()
    }

    #[test]
    fn a_part_under_the_mouse_is_told_by_role_name_and_tokens() {
        set(true);
        let report = point(inspector(play()), Point::new(50.0, 50.0)).expect("Play");
        set(false);
        assert_eq!(report.title, "button \"Play\"");
        assert_eq!(report.bounds.position(), Point::new(40.0, 40.0));
        let text = report.lines.join("\n");
        for said in [
            "variant primary, size md",
            "BUTTON, height SPACE_6",
            &format!("radius {} ROUNDED_SM", standard::BUTTON.live_r()),
            "fill accent_fill #",
        ] {
            assert!(text.contains(said), "{said} in {text}");
        }
        assert_eq!(report.padding.left, standard::BUTTON.live().pad_left);
    }

    #[test]
    fn off_shows_nothing_and_ctrl_shift_i_turns_it_on() {
        set(false);
        assert_eq!(point(inspector(play()), Point::new(50.0, 50.0)), None);
        let mut ui =
            iced_test::Simulator::with_size(iced::Settings::default(), WINDOW, inspector(play()));
        ui.point_at(Point::new(50.0, 50.0));
        let pressed = keyboard::Event::KeyPressed {
            key: keyboard::Key::Character("i".into()),
            modified_key: keyboard::Key::Character("I".into()),
            physical_key: key::Physical::Code(key::Code::KeyI),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::COMMAND | keyboard::Modifiers::SHIFT,
            text: None,
            repeat: false,
        };
        ui.simulate([Event::Keyboard(pressed.clone())]);
        assert!(on());
        assert_eq!(shown().expect("at once").title, "button \"Play\"");
        ui.simulate([Event::Keyboard(pressed)]);
        assert!(!on());
        assert_eq!(shown(), None);
    }

    thread_local! {
        static TABLE: RefCell<Vec<(&'static str, String)>> = const { RefCell::new(Vec::new()) };
        static WRITTEN: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
    }

    /// A table of two numbers; the radius is a reference, as in a real one.
    fn with_table() {
        TABLE.with(|table| {
            *table.borrow_mut() = vec![
                ("kinds.button.h", "24".to_owned()),
                ("radius.sm", "4".to_owned()),
            ];
        });
        WRITTEN.with(|written| written.borrow_mut().clear());
        edit_with(Numbers {
            read: |token| {
                let token = if token == "radius-roles.control" {
                    "radius.sm"
                } else {
                    token
                };
                TABLE.with(|table| {
                    let table = table.borrow();
                    let (_, value) = table.iter().find(|(name, _)| *name == token)?;
                    Some(Number {
                        token: token.to_owned(),
                        value: value.clone(),
                    })
                })
            },
            write: |token, text| {
                text.parse::<f32>().map_err(|_| "not a number".to_owned())?;
                WRITTEN.with(|written| {
                    written
                        .borrow_mut()
                        .push((token.to_owned(), text.to_owned()));
                });
                TABLE.with(|table| {
                    for (name, value) in &mut *table.borrow_mut() {
                        if *name == token {
                            text.clone_into(value);
                        }
                    }
                });
                Ok(())
            },
        });
        set(true);
    }

    fn written() -> Vec<(String, String)> {
        WRITTEN.with(|written| written.borrow().clone())
    }

    /// Two buttons and what the clicks and keys of a person say to the window.
    struct Hand {
        ui: iced_test::Simulator<'static, u8>,
    }

    impl Hand {
        fn new() -> Self {
            let view: Element<'static, u8> = inspector(
                container(
                    column![
                        word::word("Play").on_press(1),
                        word::word("Stop").on_press(2)
                    ]
                    .spacing(60),
                )
                .padding(40)
                .width(Length::Fill)
                .height(Length::Fill),
            );
            Self {
                ui: iced_test::Simulator::with_size(iced::Settings::default(), WINDOW, view),
            }
        }

        fn click(&mut self, at: Point) {
            self.ui.point_at(at);
            self.ui.simulate([
                Event::Mouse(mouse::Event::CursorMoved { position: at }),
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ]);
        }

        fn number(&mut self, row: usize) {
            let report = shown().expect("pinned");
            let at = plate(&report, Rectangle::with_size(WINDOW)).values[row].center();
            self.click(at);
        }

        fn press(&mut self, key: keyboard::Key, text: Option<&str>) {
            self.ui
                .simulate([Event::Keyboard(keyboard::Event::KeyPressed {
                    modified_key: key.clone(),
                    key,
                    physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
                    location: keyboard::Location::Standard,
                    modifiers: keyboard::Modifiers::empty(),
                    text: text.map(Into::into),
                    repeat: false,
                })]);
        }

        fn types(&mut self, words: &str) {
            for letter in words.chars() {
                let letter = letter.to_string();
                self.press(
                    keyboard::Key::Character(letter.as_str().into()),
                    Some(&letter),
                );
            }
        }

        fn named(&mut self, named: key::Named) {
            self.press(keyboard::Key::Named(named), None);
        }
    }

    const PLAY: Point = Point::new(50.0, 50.0);

    /// A click pins the part and is not a press of the button; the plate stays when the mouse goes.
    #[test]
    fn a_click_pins_the_plate_and_does_not_press() {
        with_table();
        let mut hand = Hand::new();
        hand.click(PLAY);
        let report = shown().expect("pinned");
        assert!(report.pinned);
        let rows: Vec<_> = report
            .rows
            .iter()
            .map(|row| (row.label, row.token.as_str(), row.value.as_str(), row.parts))
            .collect();
        assert_eq!(
            rows,
            [
                ("height", "kinds.button.h", "24", 2),
                ("radius", "radius.sm", "4", 2)
            ],
            "a reference is followed, and both buttons take the numbers"
        );
        hand.ui.point_at(Point::new(300.0, 190.0));
        hand.ui.simulate([Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(300.0, 190.0),
        })]);
        assert_eq!(shown().expect("still").title, "button \"Play\"");
        // Esc lets it go; a click on nothing does too.
        hand.named(key::Named::Escape);
        assert_eq!(shown(), None);
        assert_eq!(hand.ui.into_messages().count(), 0);
        set(false);
    }

    #[test]
    fn enter_writes_the_typed_number_once() {
        with_table();
        let mut hand = Hand::new();
        hand.click(PLAY);
        hand.number(0);
        assert_eq!(shown().expect("typing").typing, Some(0));
        // The first digit replaces the old number.
        hand.types("310");
        hand.named(key::Named::Backspace);
        assert_eq!(shown().expect("typing").rows[0].value, "31");
        assert_eq!(written(), []);
        hand.named(key::Named::Enter);
        assert_eq!(written(), [("kinds.button.h".to_owned(), "31".to_owned())]);
        let report = shown().expect("pinned");
        assert_eq!((report.typing, report.rows[0].value.as_str()), (None, "31"));
        // The same number again is no edit.
        hand.number(0);
        hand.named(key::Named::Enter);
        assert_eq!(written().len(), 1);
        assert_eq!(hand.ui.into_messages().count(), 0);
        set(false);
    }

    #[test]
    fn esc_writes_nothing_and_a_wrong_number_says_why() {
        with_table();
        let mut hand = Hand::new();
        hand.click(PLAY);
        hand.number(1);
        hand.types("9");
        hand.named(key::Named::Escape);
        let report = shown().expect("the plate stays");
        assert_eq!((report.typing, report.rows[1].value.as_str()), (None, "4"));
        hand.number(1);
        hand.types("4x");
        hand.named(key::Named::Enter);
        let report = shown().expect("typing on");
        assert_eq!(report.typing, Some(1));
        assert_eq!(report.wrong.as_deref(), Some("not a number"));
        assert_eq!(written(), []);
        set(false);
        assert!(!edit::pinned());
    }

    /// Without a table of numbers the inspector only looks: a click presses the button.
    #[test]
    fn without_a_table_clicks_go_to_the_window() {
        set(true);
        let mut hand = Hand::new();
        hand.click(PLAY);
        assert!(!shown().expect("Play").pinned);
        assert_eq!(hand.ui.into_messages().collect::<Vec<_>>(), [1]);
        set(false);
    }

    /// A part in a scrolled area is found where it is seen, and not where it has scrolled from.
    #[test]
    fn a_scrolled_part_is_found_where_it_is_seen() {
        let view = || -> Element<'static, ()> {
            inspector(
                scrollable(column![
                    Space::new().height(30.0),
                    word::word("Low").on_press(()),
                    Space::new().height(400.0),
                ])
                .height(100.0),
            )
        };
        set(true);
        let report = point(view(), Point::new(10.0, 40.0)).expect("Low");
        assert_eq!(report.title, "button \"Low\"");
        assert_eq!(point(view(), Point::new(10.0, 150.0)), None);
        set(false);
    }

    /// The inspector and the descriptions add nothing to the layout or the tree.
    #[test]
    fn the_wrappers_change_no_layout() {
        let bare = crate::testing::parts(play(), WINDOW);
        set(true);
        let inspected = crate::testing::parts(inspector(play()), WINDOW);
        set(false);
        assert_eq!(bare, inspected);
    }

    /// Without the feature there is no inspector: the module and every place that feeds it are
    /// compiled only with `feature = "inspect"`, and never with `debug_assertions`.
    #[test]
    fn a_build_without_the_feature_has_no_inspector() {
        let lib = include_str!("lib.rs").replace('\r', "");
        assert!(lib.contains("#[cfg(feature = \"inspect\")]\npub mod inspect;"));
        for (file, source) in [
            ("parts/word.rs", include_str!("parts/word.rs")),
            ("parts/key.rs", include_str!("parts/key.rs")),
            ("parts/surface.rs", include_str!("parts/surface.rs")),
            ("parts/tray.rs", include_str!("parts/tray.rs")),
        ] {
            let lines: Vec<&str> = source.lines().map(str::trim).collect();
            let mut fed = 0;
            for (i, line) in lines.iter().enumerate() {
                if line.contains("crate::inspect::") {
                    fed += 1;
                    let gated = lines[..=i]
                        .iter()
                        .rev()
                        .take(3)
                        .any(|before| *before == "#[cfg(feature = \"inspect\")]");
                    assert!(gated, "{file}:{}: the inspector outside cfg", i + 1);
                }
            }
            assert!(fed > 0, "{file} tells the inspector nothing");
        }
    }

    /// An application that never asks for the inspector gets the parts as they are, one widget each.
    #[test]
    fn the_parts_describe_themselves_only_when_asked() {
        let spec = || Spec {
            part: "x",
            ..Spec::default()
        };
        // The wrapper hands its tree to the content, so the size of the widget behind the element
        // tells whether there is a wrapper.
        let size = |element: &Element<'static, ()>| std::mem::size_of_val(element.as_widget());
        let plain: Element<'static, ()> = iced::widget::text("x").into();
        let bare = described(iced::widget::text("x"), spec());
        assert_eq!(size(&bare), size(&plain));
        set(false);
        let wrapped = described(iced::widget::text("x"), spec());
        assert!(size(&wrapped) > size(&plain));
    }
}
