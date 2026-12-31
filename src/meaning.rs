//! What a part means: its role, its name, its state and its value, told to the
//! iced walk (`widget::Operation::custom`). Tests without a window find a part the way a person
//! names it — «the button Play» — instead of by a code id or a point; MCP reads the same records
//! (`get_parts`). Nothing is drawn and nothing changes on screen.
//!
//! Roles are words of the shared ARIA and AccessKit vocabulary, only those the parts have: the day
//! iced carries AccessKit, a `Meaning` turns into its node one to one, in one place, and the parts
//! stay as they are. The kit has no words of the interface: the name comes from the
//! program — the words on the part, the tip of an icon (its name before « · keys»), or `.name`.

use std::any::Any;

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::{Element, Event, Length, Rectangle, Size, Vector};

use crate::focus::{Hears, Walk};

/// What a part is, in the ARIA / AccessKit vocabulary.
#[allow(
    dead_code,
    reason = "the whole shared vocabulary is listed; the application uses the rest"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Role {
    /// A button that is pressed to do something.
    Button,
    /// A button that stays on or off (switch, lamp key with a state).
    Toggle,
    /// A box that is ticked or not.
    CheckBox,
    /// A set of radio options, one of which is chosen.
    RadioGroup,
    /// One option of a radio group.
    Radio,
    /// A tab that switches what is shown.
    Tab,
    /// The row that holds tabs.
    TabList,
    /// Slider, knob, number: a value in a range.
    Slider,
    /// A field for typing text.
    TextInput,
    /// A list of options to choose from.
    ListBox,
    /// One option of a list.
    Option,
    /// A menu of commands.
    Menu,
    /// One command of a menu.
    MenuItem,
    /// A dialog on top of the window.
    Dialog,
    /// Parts that belong together.
    Group,
    /// Text that reports what is going on.
    Status,
    /// A read-only level indicator.
    Meter,
    /// The heading of a section or a group (`<h3>`).
    Heading,
    /// A field for a number that also goes up and down by steps.
    SpinButton,
    /// Words that need attention at once (`role="alert"`).
    Alert,
    /// A link to another place (`<a href>`).
    Link,
    /// The way through the places of a program: crumbs, pages (`<nav>`).
    Navigation,
    /// How far something has come (`<progress>`); without a value nobody knows.
    ProgressBar,
    /// A picture that says something (`<img alt>`).
    Image,
    /// Rows that open into more rows.
    Tree,
    /// One row of a tree.
    TreeItem,
}

impl Role {
    /// A part that holds others (dialog, menu, group, list): it tells its role even without a name,
    /// so a test or MCP can ask «what is in the dialog».
    pub const fn holds(self) -> bool {
        matches!(
            self,
            Self::Dialog
                | Self::Menu
                | Self::Group
                | Self::TabList
                | Self::RadioGroup
                | Self::ListBox
                | Self::Navigation
                | Self::Tree
        )
    }

    /// The cursor of the role (`cursor` by meaning, as the web's
    /// `cursor-pointer` / `cursor-grab` / `cursor-text`): a hand over what is pressed, a grab over
    /// a value that is dragged, the text bar over a field; the holders and the read-only parts
    /// have none of their own. A disabled part keeps the arrow.
    pub const fn cursor(self, disabled: bool) -> mouse::Interaction {
        if disabled {
            return mouse::Interaction::None;
        }
        match self {
            Self::Button
            | Self::Toggle
            | Self::CheckBox
            | Self::Radio
            | Self::Tab
            | Self::Option
            | Self::MenuItem
            | Self::Link
            | Self::TreeItem => mouse::Interaction::Pointer,
            Self::Slider => mouse::Interaction::Grab,
            Self::TextInput | Self::SpinButton => mouse::Interaction::Text,
            Self::RadioGroup
            | Self::TabList
            | Self::ListBox
            | Self::Menu
            | Self::Dialog
            | Self::Group
            | Self::Status
            | Self::Meter
            | Self::Heading
            | Self::Alert
            | Self::Navigation
            | Self::ProgressBar
            | Self::Image
            | Self::Tree => mouse::Interaction::None,
        }
    }

    /// The role as ARIA writes it (`button`, `checkbox`, `menuitem`): the word MCP answers with.
    #[allow(dead_code, reason = "MCP get_parts answers with it; tests use it now")]
    pub const fn aria(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Toggle => "switch",
            Self::CheckBox => "checkbox",
            Self::RadioGroup => "radiogroup",
            Self::Radio => "radio",
            Self::Tab => "tab",
            Self::TabList => "tablist",
            Self::Slider => "slider",
            Self::TextInput => "textbox",
            Self::SpinButton => "spinbutton",
            Self::ListBox => "listbox",
            Self::Option => "option",
            Self::Menu => "menu",
            Self::MenuItem => "menuitem",
            Self::Dialog => "dialog",
            Self::Group => "group",
            Self::Status => "status",
            Self::Meter => "meter",
            Self::Heading => "heading",
            Self::Alert => "alert",
            Self::Link => "link",
            Self::Navigation => "navigation",
            Self::ProgressBar => "progressbar",
            Self::Image => "img",
            Self::Tree => "tree",
            Self::TreeItem => "treeitem",
        }
    }
}

/// The state a person sees on a part. `None` — the part has no such state (a plain button is
/// neither pressed nor not).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Flags {
    /// The part does not respond to the person.
    pub disabled: bool,
    /// On or off: a toggle, a lamp key, a check box.
    pub pressed: Option<bool>,
    /// On in part: a check box that stands for several (`aria-checked="mixed"`).
    pub mixed: bool,
    /// The value will not do (`aria-invalid`): a field the application found an error in.
    pub invalid: bool,
    /// The chosen one of a group: tab, radio, option.
    pub selected: Option<bool>,
    /// Open or closed: a list, a menu.
    pub expanded: Option<bool>,
}

impl Flags {
    /// The state in words, as MCP answers it: `disabled`, `invalid`, `pressed` / `not pressed` / `mixed`,
    /// `selected`, `expanded` / `collapsed` — only what applies.
    pub fn words(&self) -> Vec<&'static str> {
        let mut words = Vec::new();
        if self.disabled {
            words.push("disabled");
        }
        if self.invalid {
            words.push("invalid");
        }
        match self.pressed {
            _ if self.mixed => words.push("mixed"),
            Some(true) => words.push("pressed"),
            Some(false) => words.push("not pressed"),
            None => {}
        }
        if self.selected == Some(true) {
            words.push("selected");
        }
        match self.expanded {
            Some(true) => words.push("expanded"),
            Some(false) => words.push("collapsed"),
            None => {}
        }
        words
    }
}

/// The record a part gives the walk.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Meaning {
    /// What kind of part it is.
    pub role: Role,
    /// In English, as the person reads it: «Play», «Remove», «Volume».
    pub name: String,
    /// Disabled, pressed, selected and expanded, as far as the part has them.
    pub state: Flags,
    /// The value as the part writes it (`-6.0 dB`, `120`), for sliders and fields.
    pub value: Option<String>,
}

impl Meaning {
    /// A part of role `role` named `name`.
    pub fn new(role: Role, name: impl Into<String>) -> Self {
        Self {
            role,
            name: name.into(),
            state: Flags::default(),
            value: None,
        }
    }

    /// A part named by its tip: the name is the tip before « · keys» (`kit::tip::split`).
    pub fn from_tip(role: Role, tip: &str) -> Self {
        Self::new(role, name_of_tip(tip))
    }

    /// Sets whether the part is disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }

    /// Marks the part as pressed (on) or not.
    #[must_use]
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.state.pressed = Some(pressed);
        self
    }

    /// Marks the part as on in part: it stands for several, and only some of them are on.
    #[must_use]
    pub fn mixed(mut self, mixed: bool) -> Self {
        self.state.mixed = mixed;
        self
    }

    /// Marks the value of the part as one that will not do.
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.state.invalid = invalid;
        self
    }

    /// Marks the part as the chosen one of its group or not.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.state.selected = Some(selected);
        self
    }

    /// Marks the part as open (expanded) or closed.
    #[must_use]
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.state.expanded = Some(expanded);
        self
    }

    /// Sets the value as the part writes it.
    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Tells the walk about this part at `bounds`.
    pub fn tell(&mut self, bounds: Rectangle, operation: &mut dyn Operation) {
        operation.custom(None, bounds, self as &mut dyn Any);
    }
}

/// The name in a tip: the words before « · keys» («Play · Space» → «Play»). A note after
/// [`crate::tip::NOTE`] is not part of the name (`Pin · P<note>Alt-click…` → `Pin`).
pub fn name_of_tip(tip: &str) -> &str {
    let first = tip.split(crate::tip::NOTE).next().unwrap_or(tip);
    super::keys::split(first).0.trim()
}

/// `content` that tells the walk it means `meaning`; drawn, laid out and handled as `content`.
/// A part without a name tells nothing — it is not findable, and the name guard asks for
/// one — except a part that holds others ([`Role::holds`]).
pub fn meant<'a, M: 'a>(content: impl Into<Element<'a, M>>, meaning: Meaning) -> Element<'a, M> {
    Element::new(Meant {
        content: content.into(),
        told: Told::Part(meaning),
    })
}

/// `content` that tells the walk where a scope of the keyboard begins and ends
/// ([`crate::focus::scope`]).
pub(crate) fn scoped<'a, M: 'a>(content: Element<'a, M>) -> Element<'a, M> {
    Element::new(Meant {
        content,
        told: Told::Scope,
    })
}

/// `content` with no stops of Tab in it ([`crate::focus::unstopped`]).
pub(crate) fn unstopped<'a, M: 'a>(content: Element<'a, M>) -> Element<'a, M> {
    Element::new(Meant {
        content,
        told: Told::NoStops,
    })
}

/// An edge of a scope of the keyboard, on the walk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Edge {
    Begin,
    End,
}

impl Edge {
    pub(crate) fn tell(mut self, bounds: Rectangle, operation: &mut dyn Operation) {
        operation.custom(None, bounds, &mut self as &mut dyn Any);
    }
}

/// What a wrapper says of its content.
enum Told {
    Part(Meaning),
    Scope,
    NoStops,
}

struct Meant<'a, M> {
    content: Element<'a, M>,
    told: Told,
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Meant<'_, M> {
    // The wrapper is transparent in the tree: it has the very tree of its content, so code that
    // walks a part's tree by position (the menu marks its rows so) sees no extra level.
    fn tag(&self) -> iced::advanced::widget::tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> iced::advanced::widget::tree::State {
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
        match &mut self.told {
            Told::Part(meaning) if !meaning.name.is_empty() || meaning.role.holds() => {
                meaning.tell(layout.bounds(), operation);
            }
            Told::Part(_) => {}
            Told::NoStops => {
                return self.content.as_widget_mut().operate(
                    tree,
                    layout,
                    renderer,
                    &mut Walk(operation, Hears::None),
                );
            }
            Told::Scope => Edge::Begin.tell(layout.bounds(), operation),
        }
        self.content
            .as_widget_mut()
            .operate(tree, layout, renderer, operation);
        if matches!(self.told, Told::Scope) {
            Edge::End.tell(layout.bounds(), operation);
        }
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
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        // The part's own cursor wins (a drag in progress, an edge to resize); without one, the
        // cursor of its role: one rule for the whole kit instead of one per part.
        let own = self
            .content
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer);
        match &self.told {
            Told::Part(meaning)
                if own == mouse::Interaction::None && cursor.is_over(layout.bounds()) =>
            {
                meaning.role.cursor(meaning.state.disabled)
            }
            _ => own,
        }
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

/// A part of the live window: what it says of itself and where it is on the screen now — after the
/// scroll of every list it lies in.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Seen {
    /// The part's role, name, state and value.
    pub meaning: Meaning,
    /// Where the part is in the window, whole; past the edge of its list when it is scrolled out.
    pub bounds: Rectangle,
    /// What of `bounds` is not cut by a list it lies in: a press in it is a press of the part.
    /// `None` — nothing of it is on the screen.
    pub visible: Option<Rectangle>,
}

impl Seen {
    /// The word a part with nothing on the screen has among its state words.
    pub const OFF_SCREEN: &'static str = "off screen";

    /// The state in words ([`Flags::words`]); a part that is scrolled out says so last.
    pub fn words(&self) -> Vec<&'static str> {
        let mut words = self.meaning.state.words();
        if self.visible.is_none() {
            words.push(Self::OFF_SCREEN);
        }
        words
    }
}

/// Every part of the live window that tells its meaning, with where it is on the screen (logical
/// points), and the size of the window: what MCP `get_parts` reads. Run it as an iced task
/// (`iced::advanced::widget::operate`).
#[derive(Debug)]
pub struct Collect {
    parts: Vec<Seen>,
    window: Size,
    /// What the lists around the walk leave of the window, and how far they are scrolled.
    viewport: Rectangle,
    translation: Vector,
    /// The same at every level above. A scrollable sets its pair before its own `traverse`, so the
    /// level it stands in is kept here: a part after a list is not moved by the list.
    levels: Vec<(Rectangle, Vector)>,
}

impl Default for Collect {
    fn default() -> Self {
        Self {
            parts: Vec::new(),
            window: Size::ZERO,
            viewport: Rectangle::INFINITE,
            translation: Vector::ZERO,
            levels: vec![(Rectangle::INFINITE, Vector::ZERO)],
        }
    }
}

/// What [`Collect`] gives back: the parts in the order of the walk and the window size.
pub type Collected = (Vec<Seen>, Size);

impl Collect {
    fn visible(&self, bounds: Rectangle) -> Option<Rectangle> {
        self.viewport.intersection(&(bounds + self.translation))
    }
}

impl Operation<Collected> for Collect {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Collected>)) {
        self.levels.push((self.viewport, self.translation));
        operate(self);
        let _ = self.levels.pop();
        if let Some(&(viewport, translation)) = self.levels.last() {
            self.viewport = viewport;
            self.translation = translation;
        }
    }

    fn container(&mut self, _id: Option<&iced::widget::Id>, bounds: Rectangle) {
        // The content of a list is taller than the window: only what shows of it counts.
        if let Some(seen) = self.visible(bounds) {
            self.window.width = self.window.width.max(seen.x + seen.width);
            self.window.height = self.window.height.max(seen.y + seen.height);
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&iced::widget::Id>,
        bounds: Rectangle,
        _content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        self.viewport = self.visible(bounds).unwrap_or_default();
        self.translation -= translation;
    }

    fn custom(&mut self, _id: Option<&iced::widget::Id>, bounds: Rectangle, state: &mut dyn Any) {
        if let Some(meaning) = state.downcast_ref::<Meaning>() {
            self.parts.push(Seen {
                meaning: meaning.clone(),
                bounds: bounds + self.translation,
                visible: self.visible(bounds),
            });
        }
    }

    fn finish(&self) -> iced::advanced::widget::operation::Outcome<Collected> {
        iced::advanced::widget::operation::Outcome::Some((self.parts.clone(), self.window))
    }
}

/// Finding parts by meaning in tests without a window (`iced_test`).
#[cfg(any(test, feature = "headless"))]
#[allow(
    dead_code,
    reason = "the headless build of an application has it for its tests"
)]
pub mod find {
    use iced::Rectangle;
    use iced_test::selector::{Bounded, Candidate, Selector};

    use super::{Meaning, Role};

    /// A part found by its meaning, where it is.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Found {
        /// The part's role, name, state and value.
        pub meaning: Meaning,
        /// Where the part is in the window.
        pub bounds: Rectangle,
        /// The part of `bounds` that is on screen; `None` when it is scrolled or clipped out.
        pub visible_bounds: Option<Rectangle>,
    }

    impl Bounded for Found {
        fn bounds(&self) -> Rectangle {
            self.bounds
        }

        fn visible_bounds(&self) -> Option<Rectangle> {
            self.visible_bounds
        }
    }

    /// The record of a candidate of the walk, if it is one.
    pub fn found(candidate: Candidate<'_>) -> Option<Found> {
        match candidate {
            Candidate::Custom {
                bounds,
                visible_bounds,
                state,
                ..
            } => state.downcast_ref::<Meaning>().map(|meaning| Found {
                meaning: meaning.clone(),
                bounds,
                visible_bounds,
            }),
            _ => None,
        }
    }

    /// Selects the part of role `role` named exactly `name`: `Simulator::click(by(Role::Button,
    /// "Play"))` clicks its centre.
    pub fn by(role: Role, name: &str) -> By {
        By {
            role: Some(role),
            name: name.to_owned(),
        }
    }

    /// A selector by role and name.
    #[derive(Debug, Clone)]
    pub struct By {
        role: Option<Role>,
        name: String,
    }

    impl Selector for By {
        type Output = Found;

        fn select(&mut self, candidate: Candidate<'_>) -> Option<Found> {
            found(candidate).filter(|part| {
                self.role.is_none_or(|role| part.meaning.role == role)
                    && part.meaning.name == self.name
            })
        }

        fn description(&self) -> String {
            match self.role {
                Some(role) => format!("{} named {:?}", role.aria(), self.name),
                None => format!("part named {:?}", self.name),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use iced::widget::{Space, column};

    use super::*;
    use crate::meaning::find::by;

    /// The cursor follows the meaning: a hand over what is pressed, a grab over a value, a text bar
    /// in a field; a disabled part and one that only holds others keep the default arrow.
    #[test]
    fn the_cursor_comes_from_the_role() {
        use iced::advanced::mouse::Interaction;
        for role in [
            Role::Button,
            Role::Toggle,
            Role::Tab,
            Role::MenuItem,
            Role::Option,
        ] {
            assert_eq!(role.cursor(false), Interaction::Pointer, "{role:?}");
            assert_eq!(role.cursor(true), Interaction::None, "{role:?} disabled");
        }
        assert_eq!(Role::Slider.cursor(false), Interaction::Grab);
        assert_eq!(Role::TextInput.cursor(false), Interaction::Text);
        for role in [
            Role::Dialog,
            Role::Menu,
            Role::Group,
            Role::Status,
            Role::Meter,
        ] {
            assert_eq!(role.cursor(false), Interaction::None, "{role:?}");
        }
    }

    #[test]
    fn the_name_of_a_tip_is_before_its_keys() {
        assert_eq!(name_of_tip("Play · Space"), "Play");
        assert_eq!(name_of_tip("Remove"), "Remove");
        assert_eq!(
            name_of_tip("Pin · P\u{2028}Alt-click: only this one"),
            "Pin"
        );
        assert_eq!(name_of_tip("Remove\u{2028}Cannot be undone"), "Remove");
    }

    #[test]
    fn the_roles_are_aria_words() {
        assert_eq!(Role::CheckBox.aria(), "checkbox");
        assert_eq!(Role::MenuItem.aria(), "menuitem");
        assert_eq!(Role::Toggle.aria(), "switch");
    }

    /// A meant part is found by role and name where it lies; a nameless one tells nothing.
    #[test]
    fn a_part_is_found_by_role_and_name_where_it_is() {
        let view: Element<'_, ()> = column![
            meant(
                Space::new().width(40.0).height(20.0),
                Meaning::new(Role::Button, "Play").pressed(true)
            ),
            meant(
                Space::new().width(30.0).height(10.0),
                Meaning::new(Role::Button, "")
            ),
            meant(
                Space::new().width(60.0).height(24.0),
                Meaning::from_tip(Role::Slider, "Volume · Alt+↑").value("-6.0 dB")
            ),
        ]
        .into();
        let mut ui = iced_test::simulator(view);
        let play = ui.find(by(Role::Button, "Play")).expect("Play");
        assert_eq!(
            play.bounds,
            Rectangle::new(iced::Point::ORIGIN, Size::new(40.0, 20.0))
        );
        assert_eq!(play.meaning.state.pressed, Some(true));
        let volume = ui.find(by(Role::Slider, "Volume")).expect("Volume");
        assert_eq!(volume.meaning.value.as_deref(), Some("-6.0 dB"));
        assert!(ui.find(by(Role::Slider, "Play")).is_err(), "role counts");
        assert!(
            ui.find(by(Role::Button, "")).is_err(),
            "the nameless part tells nothing"
        );
    }

    /// A list in a list, both scrolled, and a part after them. The place `Collect` gives is where
    /// the part is on the screen: a press in its middle presses this very part. A part scrolled out
    /// says so; the content of a list does not make the window taller; a list moves nothing after it.
    #[test]
    fn a_part_of_a_scrolled_list_is_where_it_is_on_the_screen() {
        use iced::advanced::clipboard;
        use iced::advanced::widget::operation::{self, Outcome, scrollable::AbsoluteOffset};
        use iced::widget::{Id, button, scrollable};
        use iced::{Event, Point};
        use iced_test::runtime::user_interface::{Cache, UserInterface};

        const ROOM: Size = Size::new(200.0, 300.0);
        let row = |name: String| {
            meant(
                button(Space::new())
                    .width(100.0)
                    .height(20.0)
                    .on_press(name.clone()),
                Meaning::new(Role::Button, name),
            )
        };
        let rows = |of: &str| column((0..10).map(|n| row(format!("{of} {n}"))));
        let view: Element<'_, String> = column![
            row("Before".to_owned()),
            scrollable(column![
                rows("Outer"),
                scrollable(rows("Inner")).id(Id::new("inner")).height(60.0),
                rows("Last"),
            ])
            .id(Id::new("outer"))
            .height(100.0),
            row("After".to_owned()),
        ]
        .into();
        let mut renderer = crate::testing::renderer("tiny-skia").expect("a renderer");
        let mut ui = UserInterface::build(view, ROOM, Cache::default(), &mut renderer);
        // The outer list shows its content from 170 to 270: a half of the row "Outer 8", then
        // "Outer 9", the window of the inner list and a row and a half after it.
        for (id, y) in [("outer", 170.0), ("inner", 50.0)] {
            let to = AbsoluteOffset {
                x: None,
                y: Some(y),
            };
            ui.operate(
                &renderer,
                &mut operation::scrollable::scroll_to::<()>(Id::new(id), to),
            );
        }
        let mut collect = Collect::default();
        ui.operate(&renderer, &mut operation::black_box(&mut collect));
        let Outcome::Some((parts, window)) = collect.finish() else {
            panic!("the walk has an answer");
        };
        assert!(window.height <= ROOM.height, "{window:?}");
        assert_eq!(parts.len(), 32, "a part scrolled out is named too");

        let mut shown = Vec::new();
        for part in &parts {
            let name = &part.meaning.name;
            let Some(place) = part.visible else {
                assert_eq!(part.words(), [Seen::OFF_SCREEN], "{name}");
                continue;
            };
            assert_eq!(part.words(), [""; 0], "{name}");
            let mut pressed = Vec::new();
            let _ = ui.update(
                &[
                    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                    Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                ],
                mouse::Cursor::Available(place.center()),
                &mut renderer,
                &mut clipboard::Null,
                &mut pressed,
            );
            assert_eq!(pressed, std::slice::from_ref(name), "at {place:?}");
            shown.push((name.as_str(), place.y, place.height));
        }
        assert_eq!(
            shown,
            [
                ("Before", 0.0, 20.0),
                ("Outer 8", 20.0, 10.0),
                ("Outer 9", 30.0, 20.0),
                ("Inner 2", 50.0, 10.0),
                ("Inner 3", 60.0, 20.0),
                ("Inner 4", 80.0, 20.0),
                ("Inner 5", 100.0, 10.0),
                ("Last 0", 110.0, 10.0),
                ("After", 120.0, 20.0),
            ]
        );
        let half = parts.iter().find(|part| part.meaning.name == "Outer 8");
        assert_eq!(
            half.map(|part| part.bounds),
            Some(Rectangle::new(
                Point::new(0.0, 10.0),
                Size::new(100.0, 20.0)
            )),
            "`bounds` is the part whole"
        );
    }

    /// A guard: every part of the kit core tells the walk its role, and its name comes
    /// from its words, its tip or `.name` — never from a code id.
    #[test]
    fn the_core_parts_tell_their_role_and_name() {
        use crate::parts::{
            check, chips, key, knob, segment, slider, surface, tab, tool_group, word,
        };
        type Make = Box<dyn Fn() -> Element<'static, ()>>;
        let cases: Vec<(&str, Make, Role, &str)> = vec![
            (
                "key",
                Box::new(|| {
                    key::key(crate::icon::Icon::CHECK)
                        .on_press(())
                        .tip("Play · Space")
                        .into()
                }),
                Role::Button,
                "Play",
            ),
            (
                "word",
                Box::new(|| word::word("Save").on_press(()).into()),
                Role::Button,
                "Save",
            ),
            (
                "glyph word",
                Box::new(|| word::word("").on_press(()).tip("Remove · Delete").into()),
                Role::Button,
                "Remove",
            ),
            (
                "tab",
                Box::new(|| tab::group("Editor", true).on_press(()).into()),
                Role::Tab,
                "Editor",
            ),
            (
                "chip",
                Box::new(|| chips::chip("Drums", false).on_press(()).into()),
                Role::Toggle,
                "Drums",
            ),
            (
                "check",
                Box::new(|| check::check(true, "Loop", |_| ()).into()),
                Role::CheckBox,
                "Loop",
            ),
            (
                "segment",
                Box::new(|| segment::segment([segment::Choice::new("1/4", true, Some(()))], 11.0)),
                Role::Radio,
                "1/4",
            ),
            (
                "slider",
                Box::new(|| {
                    slider::slider(0.5, iced::Color::WHITE)
                        .on_change(|_| ())
                        .name("Volume")
                        .into()
                }),
                Role::Slider,
                "Volume",
            ),
            (
                "knob",
                Box::new(|| {
                    knob::knob(0.5, iced::Color::WHITE)
                        .on_change(|_| ())
                        .name("Cutoff")
                        .into()
                }),
                Role::Slider,
                "Cutoff",
            ),
            (
                "tool group",
                Box::new(|| {
                    tool_group::group(Some("VIEW"), vec![word::word("Grid").on_press(()).into()])
                        .expect("keys")
                }),
                Role::Group,
                "VIEW",
            ),
            (
                "dialog",
                Box::new(|| surface::window(Space::new().width(40.0).height(40.0))),
                Role::Dialog,
                "",
            ),
            (
                "menu",
                Box::new(|| surface::menu(Space::new().width(40.0).height(40.0), false)),
                Role::Menu,
                "",
            ),
        ];
        for (part, make, role, name) in cases {
            let parts = crate::testing::parts(make(), Size::new(300.0, 120.0));
            assert!(
                parts
                    .iter()
                    .any(|found| found.meaning.role == role && found.meaning.name == name),
                "{part}: {role:?} {name:?} in {parts:?}"
            );
        }
        // State: the chosen tab is selected, the check box is on, the slider tells its value.
        let tab = crate::testing::parts(
            tab::group("Editor", true).on_press(()).into(),
            Size::new(200.0, 40.0),
        );
        assert_eq!(tab[0].meaning.state.selected, Some(true));
        let volume = crate::testing::parts(
            slider::slider(0.5, iced::Color::WHITE)
                .on_change(|_| ())
                .name("Volume")
                .into(),
            Size::new(200.0, 40.0),
        );
        assert_eq!(volume[0].meaning.value.as_deref(), Some("50 %"));
        let off: Element<'static, ()> = word::word("Save").into();
        assert!(
            crate::testing::parts(off, Size::new(200.0, 40.0))[0]
                .meaning
                .state
                .disabled
        );
    }

    /// Every meant part of a view, in the order of the walk (`frame::parts`).
    #[test]
    fn all_parts_come_in_the_order_of_the_walk() {
        let view: Element<'_, ()> = column![
            meant(
                Space::new().width(10.0).height(10.0),
                Meaning::new(Role::Tab, "Editor")
            ),
            meant(
                Space::new().width(10.0).height(10.0),
                Meaning::new(Role::Tab, "Roll")
            ),
        ]
        .into();
        let names: Vec<String> = crate::testing::parts(view, Size::new(100.0, 100.0))
            .into_iter()
            .map(|part| part.meaning.name)
            .collect();
        assert_eq!(names, ["Editor", "Roll"]);
    }
}
