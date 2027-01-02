//! The boxes of the kit beside those of a browser: `tests/css/pages.html` is built here with the words
//! of [`super`], laid out at the widths it was measured at in Chromium, and every box has to be where the
//! browser has it (`tests/css/chromium.txt`, written by `measure.cjs` there).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use iced::advanced::layout;
use iced::advanced::widget::Tree;
use iced::widget::{row, space, text};
use iced::{Color, Element, Length, Padding, Size};

use super::*;
use crate::parts::frame::Line;
use crate::standard::scale::{SPACE_5, SPACE_6};

/// How far a side of a box may be from that of the browser, in points: a side goes to the nearest whole
/// pixel here, which is at most half a point away, and the words may be measured a hair apart.
const NEAR: f32 = 0.55;

/// The pages by chance that do not stand as in a browser. What of it is known is told in [`super`],
/// "What is not as in a browser".
const APART: &[&str] = &[
    "usual-3",
    "usual-25",
    "usual-40",
    "usual-43",
    "usual-44",
    "usual-52",
    "usual-59",
    "usual-65",
    "usual-73",
    "usual-101",
    "usual-106",
    "usual-142",
    "usual-163",
    "usual-175",
    "usual-189",
    "usual-192",
    "rare-0",
    "rare-17",
    "rare-24",
    "rare-26",
    "rare-38",
    "rare-44",
    "rare-48",
    "rare-52",
    "rare-56",
    "rare-68",
    "rare-82",
    "rare-83",
    "rare-92",
    "rare-99",
    "rare-100",
    "rare-101",
    "rare-104",
    "rare-130",
    "rare-134",
    "rare-150",
    "rare-156",
    "rare-157",
    "rare-171",
    "rare-173",
    "rare-180",
    "rare-189",
    "rare-192",
    "rare-195",
    "filled-0",
    "filled-3",
    "filled-7",
    "filled-39",
    "filled-43",
    "filled-44",
    "filled-59",
    "filled-71",
    "filled-96",
];

/// An opening tag: its attributes, and what was read of the page up to its end.
fn attributes(tag: &'static str) -> Vec<(&'static str, &'static str)> {
    let mut rest = tag;
    let mut out = Vec::new();
    while let Some((name, after)) = rest.split_once("=\"") {
        let (value, after) = after.split_once('"').expect("a quote that closes");
        out.push((name.trim(), value));
        rest = after;
    }
    out
}

/// The boxes of a piece of a page, up to the tag that closes the one around them.
fn boxes(rest: &mut &'static str) -> (Vec<Div<'static, ()>>, String) {
    let mut out = Vec::new();
    let mut words = String::new();
    while let Some(open) = rest.find('<') {
        words.push_str(&rest[..open]);
        let close = open + rest[open..].find('>').expect("a tag that closes");
        let tag = &rest[open + 1..close];
        *rest = &rest[close + 1..];
        let Some(tag) = tag.strip_prefix("div") else {
            break;
        };
        let (inside, words) = boxes(rest);
        out.push(dressed(tag, inside, words.trim()));
    }
    (out, words)
}

/// The rules of a style, one by one.
fn rules(style: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    (style.split(';').map(str::trim))
        .filter(|rule| !rule.is_empty())
        .map(|rule| rule.split_once(':').expect("a name and a value"))
        .map(|(name, value)| (name.trim(), value.trim()))
}

/// The box of `tag` with its rules.
fn dressed(tag: &'static str, inside: Vec<Div<'static, ()>>, words: &str) -> Div<'static, ()> {
    let attributes = attributes(tag);
    let style = (attributes.iter())
        .find(|(name, _)| *name == "style")
        .map_or("", |(_, style)| *style);
    let of = |wanted: &str| {
        (rules(style).find(|(name, _)| *name == wanted)).map(|(_, value)| points(value))
    };
    let said = || {
        text(words.to_owned())
            .size(of("font-size").unwrap_or(14.0))
            .line_height(iced::Pixels(of("line-height").unwrap_or(20.0)))
            .font(crate::testing::FONT)
    };
    let filled =
        (attributes.iter()).any(|(name, value)| *name == "class" && value.starts_with("row"));
    let mut div = match rules(style).find(|(name, _)| *name == "display") {
        Some((_, "flex")) => flex(inside),
        Some((_, "grid")) => grid(inside),
        _ if !inside.is_empty() => block(inside),
        _ if words.is_empty() => item(space().width(Length::Shrink).height(Length::Shrink)),
        // A row with a stone at its end: an element that fills the width, as `.row` of `measure.cjs`.
        _ if filled => {
            let stone = space().width(SPACE_5).height(SPACE_6);
            item(row![said().width(Length::Fill), stone])
        }
        _ => item(said()),
    };
    for (name, value) in rules(style) {
        div = rule(div, name, value);
    }
    for (name, style) in attributes {
        let Some(width) = name.strip_prefix("data-") else {
            continue;
        };
        let width = width.parse().expect("a width");
        div = div.at(width, move |mut div| {
            for (name, value) in rules(style) {
                div = rule(div, name, value);
            }
            div
        });
    }
    div
}

fn points(value: &str) -> f32 {
    let number = value.strip_suffix("px").unwrap_or(value);
    number.parse().unwrap_or_else(|_| panic!("points: {value}"))
}

fn len(value: &str) -> Len {
    if let Some(sum) = value.strip_prefix("calc(") {
        let [share, sign, more] = parts(sum.strip_suffix(')').expect("a bracket"), ' ')[..] else {
            panic!("a sum: {value}");
        };
        let more = points(more);
        return match sign {
            "+" => len(share) + more,
            _ => len(share) - more,
        };
    }
    match value {
        "auto" => Len::Auto,
        "min-content" => Len::MinContent,
        "max-content" => Len::MaxContent,
        "fit-content" => Len::FitContent,
        _ => match value.strip_suffix('%') {
            Some(share) => Len::Percent(share.parse().expect("a share")),
            None => Len::Px(points(value)),
        },
    }
}

/// The words of `value`, what is in brackets with the word before them.
fn parts(value: &str, between: char) -> Vec<&str> {
    let mut deep = 0;
    value
        .split(|sign: char| {
            deep += i32::from(sign == '(') - i32::from(sign == ')');
            deep == 0 && sign == between
        })
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect()
}

fn track(value: &str) -> Track {
    if let Some((name, inside)) = value.split_once('(') {
        let inside = parts(inside.strip_suffix(')').expect("a bracket"), ',');
        return match name {
            "minmax" => minmax(track(inside[0]), track(inside[1])),
            "fit-content" => Track::FitContent(points(inside[0])),
            "repeat" => match inside[0] {
                "auto-fit" => auto_fit(tracks(inside[1])),
                "auto-fill" => auto_fill(tracks(inside[1])),
                times => repeat(times.parse().expect("a number"), tracks(inside[1])),
            },
            _ => panic!("a track: {value}"),
        };
    }
    if let Some(share) = value.strip_suffix("fr") {
        return Track::Fr(share.parse().expect("a share"));
    }
    match len(value) {
        Len::Auto => Track::Auto,
        Len::MinContent => Track::MinContent,
        Len::MaxContent => Track::MaxContent,
        Len::Percent(share) => Track::Percent(share),
        Len::Px(points) => Track::Px(points),
        Len::FitContent | Len::Calc { .. } => panic!("a track: {value}"),
    }
}

fn tracks(value: &str) -> Vec<Track> {
    parts(value, ' ').into_iter().map(track).collect()
}

fn lines(value: &str) -> Lines {
    let (from, to) = value.split_once('/').unwrap_or((value, ""));
    let number = |end: &str| end.trim().parse::<i16>().ok();
    let over = |end: &str| {
        let tracks = end.trim().strip_prefix("span ")?;
        tracks.parse::<u16>().ok()
    };
    let start = match (number(from), over(from)) {
        (Some(number), _) => line(number),
        (_, Some(tracks)) => span(tracks),
        _ => panic!("lines: {value}"),
    };
    match (number(to), over(to)) {
        (Some(number), _) => start.to(number),
        (_, Some(tracks)) => start.span(tracks),
        _ => start,
    }
}

fn items(value: &str) -> Items {
    match value {
        "start" => Items::Start,
        "end" => Items::End,
        "flex-start" => Items::FlexStart,
        "flex-end" => Items::FlexEnd,
        "center" => Items::Center,
        "baseline" => Items::Baseline,
        "stretch" => Items::Stretch,
        _ => panic!("items: {value}"),
    }
}

fn content(value: &str) -> Content {
    match value {
        "start" => Content::Start,
        "end" => Content::End,
        "flex-start" => Content::FlexStart,
        "flex-end" => Content::FlexEnd,
        "center" => Content::Center,
        "stretch" => Content::Stretch,
        "space-between" => Content::SpaceBetween,
        "space-around" => Content::SpaceAround,
        "space-evenly" => Content::SpaceEvenly,
        _ => panic!("content: {value}"),
    }
}

/// The four sides of a `margin`: above, right, below, left.
fn sides(value: &str) -> [Len; 4] {
    let all: Vec<Len> = parts(value, ' ').into_iter().map(len).collect();
    match all[..] {
        [all] => [all; 4],
        [y, x] => [y, x, y, x],
        [top, x, bottom] => [top, x, bottom, x],
        [top, right, bottom, left] => [top, right, bottom, left],
        _ => panic!("sides: {value}"),
    }
}

fn padding(value: &str) -> Padding {
    let [top, right, bottom, left] = sides(value).map(|side| match side {
        Len::Px(points) => points,
        _ => panic!("padding: {value}"),
    });
    Padding {
        top,
        right,
        bottom,
        left,
    }
}

/// One rule of a style in the words of the kit.
fn rule(div: Div<'static, ()>, name: &str, value: &str) -> Div<'static, ()> {
    match name {
        // The kind of the box is that of the word it was made with.
        "display" if value == "none" => div.hide(),
        "display" => div.show(),
        "font-size" | "line-height" => div,
        "flex-direction" => match value {
            "row" => div.row(),
            "row-reverse" => div.row_reverse(),
            "column" => div.column(),
            "column-reverse" => div.column_reverse(),
            _ => panic!("{name}: {value}"),
        },
        "flex-wrap" => match value {
            "wrap" => div.wrap(),
            "wrap-reverse" => div.wrap_reverse(),
            "nowrap" => div.no_wrap(),
            _ => panic!("{name}: {value}"),
        },
        "flex" => match parts(value, ' ')[..] {
            [share] => div.flex(share.parse().expect("a share")),
            [grow, shrink, basis] => div
                .grow(grow.parse().expect("a share"))
                .shrink(shrink.parse().expect("a share"))
                .basis(len(basis)),
            _ => panic!("{name}: {value}"),
        },
        "flex-grow" => div.grow(value.parse().expect("a share")),
        "flex-shrink" => div.shrink(value.parse().expect("a share")),
        "flex-basis" => div.basis(len(value)),
        "order" => div.order(value.parse().expect("a number")),
        "gap" => match parts(value, ' ')[..] {
            [gap] => div.gap(len(gap)),
            [rows, columns] => div.row_gap(len(rows)).column_gap(len(columns)),
            _ => panic!("{name}: {value}"),
        },
        "column-gap" => div.column_gap(len(value)),
        "align-items" => div.align_items(items(value)),
        "align-self" => div.align_self(items(value)),
        "justify-self" => div.justify_self(items(value)),
        "place-items" => div.place_items(items(value)),
        "justify-content" => div.justify_content(content(value)),
        "align-content" => div.align_content(content(value)),
        "width" => div.width(len(value)),
        "height" => div.height(len(value)),
        "min-width" => div.min_width(len(value)),
        "min-height" => div.min_height(len(value)),
        "max-width" => div.max_width(len(value)),
        "max-height" => div.max_height(len(value)),
        "aspect-ratio" => {
            let (width, height) = value.split_once('/').unwrap_or((value, "1"));
            div.aspect_ratio(points(width.trim()) / points(height.trim()))
        }
        "margin" => {
            let [top, right, bottom, left] = sides(value);
            div.margin_top(top)
                .margin_right(right)
                .margin_bottom(bottom)
                .margin_left(left)
        }
        "margin-top" => div.margin_top(len(value)),
        "margin-bottom" => div.margin_bottom(len(value)),
        "margin-left" => div.margin_left(len(value)),
        "margin-right" => div.margin_right(len(value)),
        "padding" => div.padding(padding(value)),
        "padding-top" => {
            let padding = div.rules.padding.top(points(value));
            div.padding(padding)
        }
        "border" => div.border(
            Line::Solid,
            points(value.trim_end_matches(" solid")),
            Color::BLACK,
        ),
        "overflow" => div.clip(),
        "position" => match value {
            "relative" => div.relative(),
            "absolute" => div.absolute(),
            _ => panic!("{name}: {value}"),
        },
        "top" => div.top(len(value)),
        "right" => div.right(len(value)),
        "bottom" => div.bottom(len(value)),
        "left" => div.left(len(value)),
        "inset" => div.inset(len(value)),
        "grid-template-columns" => div.columns(tracks(value)),
        "grid-template-rows" => div.rows(tracks(value)),
        "grid-auto-rows" => div.auto_rows(tracks(value)),
        "grid-auto-flow" => match value {
            "row dense" => div.auto_flow(Flow::RowsDense),
            _ => panic!("{name}: {value}"),
        },
        "grid-template-areas" => div.areas(value.split('\'').filter(|row| !row.trim().is_empty())),
        "grid-area" => div.area(value),
        "grid-column" => div.grid_column(lines(value)),
        "grid-row" => div.grid_row(lines(value)),
        _ => panic!("the test does not know {name}: {value}"),
    }
}

/// A file beside the pages.
fn read(name: &str) -> &'static str {
    let path = format!("{}/tests/css/{name}", env!("CARGO_MANIFEST_DIR"));
    (std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))).leak()
}

/// The pages of a file by their names.
fn pages(file: &str) -> HashMap<&'static str, &'static str> {
    (read(file).split("<page name=\"").skip(1))
        .map(|page| {
            let (name, rest) = page.split_once("\">").expect("a name");
            (name, rest.split_once("</page>").expect("an end").0)
        })
        .collect()
}

/// Where every box of `page` is in a window `width` wide.
fn laid(page: &'static str, width: f32) -> Vec<[f32; 4]> {
    let mut rest = page;
    let (mut all, _) = boxes(&mut rest);
    let mut element = Element::from(all.remove(0));
    let renderer = crate::testing::renderer("tiny-skia").expect("tiny-skia");
    let mut tree = Tree::new(&element);
    let limits = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
    let node = (element.as_widget_mut()).layout(&mut tree, &renderer, &limits);
    (node.children().iter())
        .map(|node| {
            let bounds = node.bounds();
            [bounds.x, bounds.y, bounds.width, bounds.height]
        })
        .collect()
}

/// The boxes of the pages in `file` that stand elsewhere than `measured` says, by the names of the pages,
/// and how many boxes there are.
fn apart(file: &str, measured: &str) -> (BTreeMap<&'static str, Vec<String>>, usize) {
    let pages = pages(file);
    let mut far: BTreeMap<_, Vec<String>> = BTreeMap::new();
    let mut seen = 0;
    for line in (read(measured).lines()).filter(|line| !line.starts_with('#')) {
        let (head, rects) = line.split_once(": ").expect("a page and its boxes");
        let (name, width) = head.split_once(' ').expect("a name and a width");
        let own = laid(pages[name], width.parse().expect("a width"));
        let theirs: Vec<[f32; 4]> = (rects.split(", "))
            .map(|rect| {
                let n: Vec<f32> = (rect.split(' ').map(|n| n.parse().expect("points"))).collect();
                [n[0], n[1], n[2], n[3]]
            })
            .collect();
        assert_eq!(own.len(), theirs.len(), "the boxes of {head}");
        seen += own.len();
        // Sides, not sizes: each of them goes to a whole pixel by itself.
        let sides = |[x, y, width, height]: [f32; 4]| [x, y, x + width, y + height];
        for (at, (own, theirs)) in own.iter().zip(&theirs).enumerate() {
            let near = (sides(*own).iter().zip(sides(*theirs))).all(|(a, b)| (a - b).abs() <= NEAR);
            if !near {
                let text = format!("{head}, box {at}: {own:?}, in the browser {theirs:?}");
                far.entry(name).or_default().push(text);
            }
        }
    }
    (far, seen)
}

#[test]
fn every_box_is_where_a_browser_has_it() {
    for (file, measured) in [("pages.html", "chromium.txt"), ("rules.html", "rules.txt")] {
        let (far, seen) = apart(file, measured);
        assert!(seen > 500, "{seen} boxes in {file}");
        let far: Vec<String> = far.into_values().flatten().collect();
        assert!(
            far.is_empty(),
            "{} of {seen} boxes stand elsewhere:\n{}",
            far.len(),
            far.join("\n"),
        );
    }
}

/// Pages nobody thought out (`random_pages.py`): those that stand apart are known by name, and no other
/// may join them. One that stands as in a browser at last is taken off the list.
#[test]
fn the_pages_by_chance_are_as_in_a_browser_but_for_the_known_ones() {
    let (far, seen) = apart("random.html", "random.txt");
    assert!(seen > 5000, "{seen} boxes");
    let known: BTreeSet<&str> = APART.iter().copied().collect();
    let worse: Vec<&String> = (far.iter())
        .filter(|(name, _)| !known.contains(*name))
        .map(|(_, boxes)| &boxes[0])
        .collect();
    let better: Vec<_> = known
        .iter()
        .filter(|name| !far.contains_key(*name))
        .collect();
    assert!(
        worse.is_empty() && better.is_empty(),
        "{} pages stand elsewhere and did not:\n{}\nand these no longer do: {better:?}",
        worse.len(),
        worse
            .iter()
            .map(|line| line.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
    );
}
