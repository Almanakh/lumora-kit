use std::cell::Cell;
use std::rc::Rc;

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Tree, Widget};
use iced::widget::{button, container, row, space, text};
use iced::{Color, Element, Length, Point, Rectangle, Size};

use super::Track::{Fr, Px};
use super::*;
use crate::query;
use crate::testing::touch::{moved, press, release, run};

const ROOM: Size = Size::new(400.0, 200.0);

/// Where the boxes of `div` are in a window of `room`, in the order of the program.
fn laid_in(div: Div<'static, ()>, room: Size) -> Vec<Rectangle> {
    places(div.into(), &layout::Limits::new(Size::ZERO, room))
}

fn laid(div: Div<'static, ()>) -> Vec<Rectangle> {
    laid_in(div, ROOM)
}

/// Where the things in `view` are, as its layout has them.
fn places(mut view: Element<'static, ()>, limits: &layout::Limits) -> Vec<Rectangle> {
    let renderer = crate::testing::renderer("tiny-skia").expect("tiny-skia");
    let mut tree = Tree::new(&view);
    let node = view.as_widget_mut().layout(&mut tree, &renderer, limits);
    Layout::new(&node)
        .children()
        .map(|part| part.bounds())
        .collect()
}

fn at(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    Rectangle::new(Point::new(x, y), Size::new(width, height))
}

fn stone(width: f32, height: f32) -> Div<'static, ()> {
    item(space().width(width).height(height))
}

fn words(said: &'static str) -> Div<'static, ()> {
    item(text(said).size(14).line_height(iced::Pixels(20.0)))
}

/// What an element says of its own size is heard where the rules say nothing.
#[test]
fn an_element_that_fills_takes_a_share_and_one_of_a_size_has_it() {
    let filling = |portion| item(space().width(Length::FillPortion(portion)).height(10));
    let all = laid(flex([filling(1), filling(3), stone(80.0, 30.0)]));
    assert_eq!(all[1], at(0.0, 0.0, 80.0, 10.0));
    assert_eq!(all[2], at(80.0, 0.0, 240.0, 10.0));
    assert_eq!(all[3], at(320.0, 0.0, 80.0, 30.0));
    // Across the line it is as high as the line, whatever the others do.
    let high = || item(space().width(10).height(Length::Fill));
    let all = laid(flex([high(), stone(10.0, 40.0)]).align_items(Items::Center));
    assert_eq!(all[1].height, 40.0);
    // A word of the box is stronger.
    let all = laid(flex([filling(1).grow(0.0).basis(50.0), filling(1)]));
    assert_eq!(all[1].width, 50.0);
    assert_eq!(all[2].width, 350.0);
}

#[test]
fn the_rules_change_at_a_width_of_the_whole() {
    let page = || {
        flex([
            stone(20.0, 10.0),
            stone(20.0, 10.0).hide().at(300.0, Div::show),
        ])
        .column()
        .at(300.0, Div::row)
        .at(350.0, |it| it.gap(7.0))
        .under(200.0, |it| it.padding(5.0))
    };
    let of = |width| laid_in(page(), Size::new(width, 200.0));
    assert_eq!(of(400.0)[2], at(27.0, 0.0, 20.0, 10.0));
    assert_eq!(of(300.0)[2], at(20.0, 0.0, 20.0, 10.0));
    assert_eq!(of(299.0)[2], at(0.0, 0.0, 0.0, 0.0), "it is not there");
    assert_eq!(of(299.0)[0].height, 10.0, "and takes no room");
    assert_eq!(of(199.0)[1].x, 5.0);
}

/// The outermost box among elements of iced: as wide as the room, as high as it needs.
#[test]
fn it_stands_in_a_row_of_iced_as_any_element() {
    let limits = layout::Limits::new(Size::ZERO, ROOM);
    let line =
        |div: Div<'static, ()>| places(row![space().width(100).height(10), div].into(), &limits)[1];
    assert_eq!(line(flex([stone(20.0, 30.0)])), at(100.0, 0.0, 300.0, 30.0));
    let own = flex([stone(20.0, 30.0), stone(20.0, 30.0)]).gap(4.0);
    assert_eq!(line(own.width(Len::FitContent)).width, 44.0);
    assert_eq!(line(flex([stone(20.0, 30.0)]).width(60.0)).width, 60.0);
    // Where an element around it is only as wide as what is in it.
    let around = container(flex([stone(20.0, 30.0)]).padding(3.0)).width(Length::Shrink);
    assert_eq!(
        places(around.into(), &limits)[0].size(),
        Size::new(26.0, 36.0)
    );
    // A share of the height is one where a height is given.
    let full = flex([stone(20.0, 30.0)]).height(Len::Percent(50.0));
    assert_eq!(laid(full)[0].height, 100.0);
}

/// A layout inside an element inside a layout takes the box it was given.
#[test]
fn a_layout_in_a_card_of_another_is_as_high_as_the_card() {
    let inner = flex([stone(10.0, 10.0), stone(10.0, 10.0).margin_top(Len::Auto)]).column();
    let card = container(inner).height(Length::Fill);
    let limits = layout::Limits::new(Size::ZERO, ROOM);
    let mut view: Element<'static, ()> = flex([item(card).flex(1.0), stone(10.0, 90.0)]).into();
    let renderer = crate::testing::renderer("tiny-skia").expect("tiny-skia");
    let mut tree = Tree::new(&view);
    let node = view.as_widget_mut().layout(&mut tree, &renderer, &limits);
    let card = Layout::new(&node).child(1).child(0);
    assert_eq!(card.bounds().size(), Size::new(390.0, 90.0));
    let inner = card.child(0);
    assert_eq!(
        inner.child(2).bounds().y,
        0.0 + inner.bounds().height - 10.0
    );
}

#[test]
fn a_sum_of_a_share_and_points_is_kept_with_its_sign() {
    use super::values::sum;
    let of = |len: Len, whole| {
        let points = len.or_auto().resolve_to_option(whole, sum);
        points.expect("a number")
    };
    for (percent, points) in [(100.0, -20.0), (33.0, 0.25), (0.0, 8.0), (-50.0, -4096.5)] {
        let sum = Len::Percent(percent) + points;
        let right = percent / 100.0 * 640.0 + points;
        assert!((of(sum, 640.0) - right).abs() < 0.02, "{sum:?}");
    }
    assert_eq!(of(Len::Percent(50.0) + 8.0 - 8.0, 200.0), 100.0);
    assert_eq!(of(Len::Percent(0.0) + 0.0, 200.0), 0.0);
    assert_eq!(Len::Px(5.0) - 2.0, Len::Px(3.0));
    assert_eq!(Len::Auto + 2.0, Len::Auto);
}

#[test]
fn a_box_without_words_stands_on_the_line_and_a_button_has_the_words_in_it() {
    let line = |second: Div<'static, ()>| {
        laid(flex([words("Name").padding(6.0), second]).align_items(Items::Baseline))
    };
    let key = |padding| {
        let label = text("Open").size(14).line_height(iced::Pixels(20.0));
        item(button(label).padding(padding).on_press(()))
    };
    let all = line(key(6.0));
    assert_eq!(all[1].y, all[2].y);
    let all = line(key(16.0));
    assert_eq!(all[1].y, all[2].y + 10.0);
    // The letters of the first stand on 6 + 15.
    assert_eq!(line(stone(10.0, 12.0))[2].y, 9.0);
    assert_eq!(line(stone(10.0, 12.0).baseline(4.0))[2].y, 17.0);
}

/// Words that have exactly their own width go on in one line, on whichever pixels the box ends.
#[test]
fn words_do_not_break_where_the_box_goes_to_whole_pixels() {
    for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
        crate::testing::update(|choice| choice.scale = scale);
        for start in 0..20_u8 {
            let start = f32::from(start) * 0.3;
            let all = laid(flex([
                stone(start, 5.0),
                words("Several words in one line"),
                words("and some more"),
            ]));
            assert_eq!(all[2].height, 20.0, "at {scale}, from {start}");
            assert_eq!(all[3].height, 20.0, "at {scale}, from {start}");
        }
    }
    crate::testing::update(|choice| choice.scale = 1.0);
}

/// Which of the buttons a press at `x` reaches.
fn pressed(view: Element<'static, u8>, x: f32) -> Vec<u8> {
    let at = Point::new(x, 5.0);
    run(view, ROOM, &[press(at), release(at)])
}

fn key(message: u8) -> Div<'static, u8> {
    item(
        button(space().width(100).height(20))
            .padding(0)
            .on_press(message),
    )
}

#[test]
fn the_upper_box_gets_the_mouse() {
    let page = |upper: fn(Div<'static, u8>) -> Div<'static, u8>| {
        let over = upper(key(2).absolute().left(50.0));
        flex([over, key(1)]).relative()
    };
    let over = |x| pressed(page(|it| it).into(), x);
    assert_eq!(over(20.0), [1]);
    assert_eq!(
        over(70.0),
        [2],
        "it lies over the other, though it was written first"
    );
    assert_eq!(over(130.0), [2]);
    assert_eq!(pressed(page(|it| it.z(-1)).into(), 70.0), [1]);
    assert_eq!(pressed(page(Div::pass_through).into(), 70.0), [1]);
    assert_eq!(pressed(page(Div::hide).into(), 130.0), Vec::<u8>::new());
}

#[test]
fn what_is_cut_away_is_neither_pressed_nor_seen() {
    let page = |clip: bool| {
        let inner = flex([key(1).shrink(0.0).background(Color::WHITE)]).width(40.0);
        flex([if clip { inner.clip() } else { inner }])
    };
    assert_eq!(pressed(page(false).into(), 60.0), [1]);
    assert_eq!(pressed(page(true).into(), 60.0), Vec::<u8>::new());
    assert_eq!(pressed(page(true).into(), 20.0), [1]);
    let lit = |clip| {
        let size = Size::new(120.0, 20.0);
        let empty = crate::testing::pixels(Element::<u8>::from(space()), size, 1.0);
        let seen = crate::testing::pixels(page(clip).into(), size, 1.0);
        let dots = seen.as_chunks::<4>().0.iter().zip(empty.as_chunks::<4>().0);
        dots.filter(|(dot, ground)| dot != ground).count()
    };
    assert_eq!(lit(false), 100 * 20);
    assert_eq!(lit(true), 40 * 20);
}

/// A menu of an element in a box opens; one of a box that is not there does not.
#[test]
fn an_element_in_a_box_opens_what_it_opens() {
    let mut view: Element<'static, ()> = grid([
        stone(10.0, 10.0),
        item(iced::widget::tooltip(
            space().width(20).height(20),
            text("Tip"),
            iced::widget::tooltip::Position::Bottom,
        )),
    ])
    .columns([Px(50.0), Fr(1.0)])
    .into();
    let renderer = crate::testing::renderer("tiny-skia").expect("tiny-skia");
    let mut tree = Tree::new(&view);
    let limits = layout::Limits::new(Size::ZERO, ROOM);
    let node = view.as_widget_mut().layout(&mut tree, &renderer, &limits);
    let whole = Rectangle::with_size(ROOM);
    let layout = Layout::new(&node);
    let mut messages = Vec::new();
    let mut shell = iced::advanced::Shell::new(&mut messages);
    let moved = iced::mouse::Event::CursorMoved {
        position: Point::new(60.0, 10.0),
    };
    let cursor = iced::mouse::Cursor::Available(Point::new(60.0, 10.0));
    view.as_widget_mut().update(
        &mut tree,
        &iced::Event::Mouse(moved),
        layout,
        cursor,
        &renderer,
        &mut iced::advanced::clipboard::Null,
        &mut shell,
        &whole,
    );
    let content = view.as_widget_mut();
    let nothing = iced::Vector::ZERO;
    let mut open = content
        .overlay(&mut tree, layout, &renderer, &whole, nothing)
        .expect("the tip is open");
    let _ = open.as_overlay_mut().layout(&renderer, ROOM);
}

#[test]
fn an_order_changes_the_picture_and_not_the_reading() {
    let view = || flex([words("a").order(2), words("b"), words("c").order(-1)]).gap(10.0);
    let all = laid(view());
    assert!(all[3].x < all[2].x && all[2].x < all[1].x, "{all:?}");
    let read = crate::testing::texts(view().into(), ROOM);
    let read: Vec<_> = read.iter().map(|(said, _)| said.as_str()).collect();
    assert_eq!(read, ["a", "b", "c"]);
}

/// A box made of words of the program goes in among boxes that borrow from the state of the window.
#[test]
fn a_box_that_borrows_nothing_goes_in_among_those_that_do() {
    fn footer() -> Div<'static, ()> {
        item(text("Foot")).at(query::MD, |it| it.grow(1.0))
    }
    fn page(name: &str) -> Element<'_, ()> {
        block([item(text(name)), footer()]).into()
    }
    let name = String::from("Head");
    let said = crate::testing::texts(page(&name), Size::new(300.0, 100.0));
    assert_eq!(said[1].0, "Foot");
}

/// A button is as wide as its word, and the word is whole in it: also beside others in a line, and in
/// a column that is as narrow as it can be.
#[test]
fn a_button_keeps_its_word() {
    use crate::parts::word::word;
    let button = |name: &'static str| item(word(name).on_press(()));
    let line = flex([button("Add"), button("Basket")]).gap(8.0);
    let narrow = flex([button("Another one"), item(text("a b"))])
        .column()
        .align_items(Items::Start)
        .width(Len::MinContent);
    let view: Element<'static, ()> = block([line, narrow]).into();
    let said = crate::testing::texts(view, Size::new(400.0, 200.0));
    let said: Vec<&str> = said.iter().map(|(words, _)| words.as_str()).collect();
    assert_eq!(said, ["Add", "Basket", "Another one", "a b"]);
}

/// Every box in one that is turned or moved is pressed where it is seen; and what is moved lies over the
/// next box, as with a height of its own.
#[test]
fn a_turned_or_moved_box_is_pressed_where_it_is_seen() {
    let moved = |x| {
        let page = flex([block([key(1)]).translate(50.0, 0.0), key(2)]);
        pressed(page.into(), x)
    };
    assert_eq!(moved(20.0), Vec::<u8>::new(), "where it lay");
    assert_eq!(moved(120.0), [1], "over the next one");
    assert_eq!(moved(160.0), [2]);
    let turned = |x| {
        let two = flex([key(1), key(2)]).rotate(iced::Degrees(180.0));
        pressed(flex([two, key(3)]).into(), x)
    };
    assert_eq!(turned(20.0), [2]);
    assert_eq!(turned(170.0), [1]);
    assert_eq!(turned(250.0), [3]);
}

/// Half of a box of boxes is the mean of it and of nothing at every point, and its corners cut them.
#[test]
fn the_effects_are_of_the_box_with_those_in_it() {
    let size = Size::new(60.0, 40.0);
    let page = || {
        let inner = |ink| stone(40.0, 40.0).background(ink).margin_right(-20.0);
        flex([inner(Color::WHITE), inner(Color::BLACK)])
    };
    let seen = |div: Div<'static, ()>| crate::testing::pixels(div.into(), size, 1.0);
    let (none, whole) = (seen(page().opacity(0.0)), seen(page()));
    for (at, half) in seen(page().opacity(0.5)).into_iter().enumerate() {
        let mean = (u16::from(none[at]) + u16::from(whole[at])) / 2;
        assert!(u16::from(half).abs_diff(mean) <= 2, "{at}: {half}, {mean}");
    }
    let cut = seen(page().width(60.0).radius(20.0).clip());
    assert_eq!(cut[..4], none[..4], "the corner");
    assert_ne!(whole[..4], none[..4]);
}

/// Every box around the part with the focus that has a look for it takes it, the others keep theirs.
#[test]
fn the_boxes_around_the_focus_look_another_way() {
    use iced::widget::text_input;
    let lit = |it: Div<'static, ()>| it.background(Color::WHITE);
    let field = || {
        let field = item(text_input("", "a").on_input(|_| ()).width(90.0));
        field.align_self(Items::Start)
    };
    let (dark, light) = ([0, 0, 0], [255, 255, 255]);
    // The box itself is at the corner, or one between it and the field, or one beside the field.
    let whole = move || {
        let page = flex([field(), stone(90.0, 40.0)]).background(Color::BLACK);
        page.focus_within(lit).into()
    };
    let between = move || {
        let inner = flex([field()]).height(40.0).background(Color::BLACK);
        flex([inner.focus_within(lit), stone(90.0, 40.0)]).into()
    };
    let beside = move || {
        let other = stone(25.0, 40.0).background(Color::BLACK).focus_within(lit);
        flex([other, field()]).into()
    };
    let seen = |view: &dyn Fn() -> Element<'static, ()>| {
        let [rest, written, left, _] = crate::parts::frame::tests::corners(view);
        [rest, written, left]
    };
    assert_eq!(seen(&whole), [dark, light, dark]);
    assert_eq!(seen(&between), [dark, light, dark]);
    assert_eq!(seen(&beside), [dark, dark, dark]);
}

/// A row that fills its width, and counts how often it is laid out.
fn counted(laid: &Rc<Cell<usize>>, view: Element<'static, ()>) -> Div<'static, ()> {
    struct Counted(Element<'static, ()>, Rc<Cell<usize>>);
    impl Widget<(), iced::Theme, iced::Renderer> for Counted {
        fn size(&self) -> Size<Length> {
            self.0.as_widget().size()
        }
        fn children(&self) -> Vec<Tree> {
            vec![Tree::new(&self.0)]
        }
        fn layout(
            &mut self,
            tree: &mut Tree,
            renderer: &iced::Renderer,
            limits: &layout::Limits,
        ) -> layout::Node {
            self.1.set(self.1.get() + 1);
            let content = self.0.as_widget_mut();
            content.layout(&mut tree.children[0], renderer, limits)
        }
        fn draw(
            &self,
            _: &Tree,
            _: &mut iced::Renderer,
            _: &iced::Theme,
            _: &iced::advanced::renderer::Style,
            _: Layout<'_>,
            _: iced::mouse::Cursor,
            _: &Rectangle,
        ) {
        }
    }
    item(Element::new(Counted(view, laid.clone())))
}

/// An element that fills the width of its box is laid out in it once, and once more only where the box went
/// to whole pixels wider than it was asked about.
#[test]
fn an_element_told_its_width_is_laid_out_once() {
    let times = |room: f32, view: fn() -> Element<'static, ()>| {
        let times = Rc::new(Cell::new(0));
        let cells: Vec<_> = (0..12).map(|_| counted(&times, view())).collect();
        let page = grid(cells).columns([auto_fill([minmax(Px(90.0), Fr(1.0))])]);
        let all = laid_in(page, Size::new(room, 400.0));
        assert_eq!(all[1].height, 20.0);
        times.get()
    };
    let line = || {
        let words = text("a b").size(14).line_height(iced::Pixels(20.0));
        row![words, space::horizontal(), space().width(8).height(8)].into()
    };
    assert_eq!(times(400.0, line), 12, "four columns of whole points");
    let of_parts = times(401.0, line);
    assert!((12..=24).contains(&of_parts), "{of_parts} for 12 rows");
    // What is as high as its box, or has boxes of its own, is laid out again in the size they got.
    let high = || row![space().width(Length::Fill).height(20)].into();
    assert_eq!(times(400.0, high), 12);
    let boxes = || flex([stone(5.0, 20.0)]).into();
    assert_eq!(times(400.0, boxes), 24);
}

/// A grid says how many columns stand in it at first and when it is another number, and no more.
#[test]
fn a_grid_tells_how_many_columns_it_has() {
    let page = |boxes: usize, track: Track| -> Element<'static, usize> {
        let cells = (0..boxes).map(|_| item(space().width(10).height(10)));
        let inner = grid(cells).columns([track]).gap(10.0);
        block([inner.on_columns(|columns| columns)]).into()
    };
    let told = |boxes, track, width| {
        let steps = [moved(Point::ORIGIN), moved(Point::new(1.0, 1.0))];
        run(page(boxes, track), Size::new(width, 100.0), &steps)
    };
    let least = || [minmax(Px(90.0), Fr(1.0))];
    assert_eq!(told(7, auto_fill(least()), 400.0), [4]);
    assert_eq!(told(2, auto_fill(least()), 400.0), [4]);
    assert_eq!(
        told(2, auto_fit(least()), 400.0),
        [2],
        "the empty ones are not there"
    );
    assert_eq!(told(7, auto_fill(least()), 50.0), [1]);
    assert_eq!(told(7, repeat(3, [Fr(1.0)]), 50.0), [3]);

    // In a window that gets narrower it says so.
    let renderer = crate::testing::renderer("tiny-skia").expect("tiny-skia");
    let mut view = page(7, auto_fill(least()));
    let mut tree = Tree::new(&view);
    let mut told = Vec::new();
    for width in [400.0, 400.0, 390.0, 389.0, 400.0] {
        let limits = layout::Limits::new(Size::ZERO, Size::new(width, 100.0));
        let node = view.as_widget_mut().layout(&mut tree, &renderer, &limits);
        view.as_widget_mut().update(
            &mut tree,
            &iced::Event::Window(iced::window::Event::Focused),
            Layout::new(&node),
            iced::mouse::Cursor::Unavailable,
            &renderer,
            &mut iced::advanced::clipboard::Null,
            &mut iced::advanced::Shell::new(&mut told),
            &Rectangle::with_size(ROOM),
        );
    }
    assert_eq!(told, [4, 3, 4]);
}

/// The number of columns that is asked before the layout is the one the grid makes.
#[test]
fn the_columns_counted_ahead_are_those_of_the_grid() {
    for least in [30.0, 90.5, 133.3] {
        for room in 20..500_u16 {
            let (room, gap) = (f32::from(room), 7.0);
            let cells = (0..20).map(|_| stone(1.0, 1.0).justify_self(Items::Start));
            let page = grid(cells).columns([auto_fill([minmax(least, Fr(1.0))])]);
            let all = laid_in(page.gap(gap), Size::new(room, 400.0));
            let first = all[1..].iter().filter(|cell| cell.y == all[1].y).count();
            assert_eq!(query::columns(room, least, gap), first, "{least} in {room}");
        }
    }
}

/// As many columns as there is room for with every box whole: each as wide as the widest of them asks, and
/// one that is no wider than the grid where there is not even room for that.
#[test]
fn a_column_is_as_wide_as_the_widest_box() {
    let by_words = || auto_fill([minmax(Track::MaxContent, Fr(1.0))]);
    let of = |track: Track, room: f32| -> Vec<Rectangle> {
        let cells = [
            stone(40.0, 10.0),
            stone(80.0, 10.0).margin_left(10.0),
            stone(20.0, 10.0),
            // Two columns with the gap between them: 85 each, less than the widest.
            stone(180.0, 10.0).grid_column(span(2)),
            stone(300.0, 10.0).grid_column(line(1).to(-1)),
            stone(300.0, 10.0).absolute(),
            stone(300.0, 10.0).hide(),
        ];
        let page = grid(cells.map(|cell| cell.justify_self(Items::Stretch)));
        laid_in(page.columns([track]).gap(10.0), Size::new(room, 200.0))
    };
    for room in [100.0, 189.0, 190.0, 289.0, 290.0, 300.0] {
        let (own, told) = (
            of(by_words(), room),
            of(auto_fill([minmax(90.0, Fr(1.0))]), room),
        );
        assert_eq!(own, told, "in {room}");
    }
    assert_eq!(of(by_words(), 290.0)[3].x, 200.0, "three columns");
    let page = |track| grid([words("Several words in one line")]).columns([track]);
    let two = |room| {
        let cells = [stone(40.0, 10.0), stone(90.0, 10.0)];
        laid_in(
            grid(cells).columns([by_words()]).gap(10.0),
            Size::new(room, 200.0),
        )
    };
    assert_eq!(two(190.0)[2].y, 0.0);
    assert_eq!(two(189.0)[2].y, 20.0, "one below the other");
    assert_eq!(
        laid_in(page(by_words()), Size::new(60.0, 200.0))[1].width,
        60.0
    );
    // By the longest word there is room for more.
    let by_word = auto_fill([minmax(Track::MinContent, Fr(1.0))]);
    let all = laid(grid([words("Several words"), words("in one line")]).columns([by_word]));
    assert_eq!(all[2].y, 0.0);
    // Where the track has a number they are counted by it, as in a browser.
    let fixed = auto_fill([minmax(Track::MaxContent, 50.0)]);
    let all = laid_in(
        grid((0..6).map(|_| stone(60.0, 10.0))).columns([fixed]),
        Size::new(250.0, 200.0),
    );
    assert_eq!((all[5].y, all[6].y), (0.0, 10.0));
}
