//! What a box shows besides its content: a ground, a line, a shadow. The one place that draws them
//! for a box of an application; the ready parts of a window are drawn by [`crate::finish`].

use std::f32::consts::FRAC_PI_2;

use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::border::Radius;
use iced::widget::canvas::{Frame, LineCap, LineDash, Path, Stroke};
use iced::{Background, Border, Color, Point, Rectangle, Renderer};

use super::effects::{self, Effects};
use super::{At, Line};
use crate::finish::Drawn;
use crate::scheme as look;
use crate::standard::{self, ShadowLayer};

/// A line beside or around a box.
#[derive(Debug, Clone, Copy)]
struct Edge {
    line: Line,
    width: f32,
    color: Color,
}

/// The look of a box: nothing, until it is told what.
#[derive(Debug, Clone, Copy)]
pub(in crate::parts) struct Skin {
    /// The colour of the words inside.
    pub ink: Option<Color>,
    pub ground: Option<Background>,
    pub radius: Radius,
    border: Option<Edge>,
    sides: [Option<(f32, Color)>; 4],
    /// The line beyond the box and how far from it.
    ring: Option<(f32, Color, f32)>,
    shadow: Drawn,
    /// What is done to the finished box.
    pub effects: Effects,
}

impl Default for Skin {
    fn default() -> Self {
        Self {
            ink: None,
            ground: None,
            radius: Radius::default(),
            border: None,
            sides: [None; 4],
            ring: None,
            shadow: Drawn::NOTHING,
            effects: Effects::NONE,
        }
    }
}

impl Skin {
    pub fn border(&mut self, line: Line, width: f32, color: Color) {
        let width = whole(width);
        self.border = (width > 0.0).then_some(Edge { line, width, color });
    }

    pub fn side(&mut self, at: At, width: f32, color: Color) {
        let width = whole(width);
        self.sides[at as usize] = (width > 0.0).then_some((width, color));
    }

    pub fn ring(&mut self, width: f32, color: Color, offset: f32) {
        let width = whole(width);
        self.ring = (width > 0.0).then_some((width, color, standard::snap(offset)));
    }

    pub fn shadow(&mut self, layers: &[ShadowLayer]) {
        look::with(|look| {
            for layer in layers {
                let ink = crate::finish::shadow_ink(look, layer.color);
                self.shadow.shadow(look, layer, ink);
            }
        });
    }

    /// The width of the line that takes room from the content.
    pub fn line(&self) -> f32 {
        self.border.map_or(0.0, |edge| edge.width)
    }

    /// The colour of the words inside, where they name none.
    pub fn style(&self, outside: &renderer::Style) -> renderer::Style {
        self.ink
            .map_or(*outside, |text_color| renderer::Style { text_color })
    }

    /// Draws a box in `bounds` with `content` on it. The content is told how much of the window it may
    /// draw on; with `clip` that is no more than the box.
    pub fn draw(
        &self,
        renderer: &mut Renderer,
        bounds: Rectangle,
        viewport: &Rectangle,
        clip: bool,
        content: impl FnOnce(&mut Renderer, &Rectangle),
    ) {
        (self.effects).draw(
            renderer,
            bounds,
            self.radius,
            viewport,
            |renderer, viewport| self.plain(renderer, bounds, viewport, clip, content),
        );
    }

    /// The box with its content, before anything is done to it.
    fn plain(
        &self,
        renderer: &mut Renderer,
        bounds: Rectangle,
        viewport: &Rectangle,
        clip: bool,
        content: impl FnOnce(&mut Renderer, &Rectangle),
    ) {
        let over = |renderer: &mut Renderer| {
            if clip {
                // Inside its line, as a browser cuts it.
                let line = self.line();
                let (inside, corners) = (shrunk(bounds, line), tightened(self.radius, line));
                effects::cut(renderer, inside, corners, viewport, content);
            } else {
                content(renderer, viewport);
            }
            self.beyond(renderer, bounds);
        };
        let falls = self.shadow.falls();
        if falls.is_empty() && self.shadow.sinks().is_empty() {
            self.under(renderer, bounds);
            over(renderer);
            return;
        }
        // A renderer draws the pictures of a layer, which shadows are, over its flat fills: the box
        // has a layer of its own, and so has what stands on it.
        let room = crate::finish::spread(falls);
        let view = crate::finish::frame(*viewport, bounds, room);
        crate::finish::lifted(renderer, &view, |renderer| {
            self.under(renderer, bounds);
            crate::finish::lifted(renderer, &view, over);
        });
    }

    /// The line beyond the box, over everything.
    fn beyond(&self, renderer: &mut Renderer, bounds: Rectangle) {
        let Some((width, color, offset)) = self.ring else {
            return;
        };
        let by = offset + width;
        let line = Edge {
            line: Line::Solid,
            width,
            color,
        };
        quad(
            renderer,
            shrunk(bounds, -by),
            tightened(self.radius, -by),
            Some(line),
            Color::TRANSPARENT.into(),
        );
    }

    fn under(&self, renderer: &mut Renderer, bounds: Rectangle) {
        let radius = self.radius.top_left;
        crate::finish::cast(renderer, bounds, radius, self.shadow.falls());
        let solid = self.border.filter(|edge| edge.line == Line::Solid);
        let sunk = self.shadow.sinks();
        // A ground and its line are one quad where nothing lies between them: their round corners
        // meet without a second edge.
        let one = solid.filter(|_| sunk.is_empty());
        if self.ground.is_some() || one.is_some() {
            quad(
                renderer,
                bounds,
                self.radius,
                one,
                self.ground.unwrap_or(Color::TRANSPARENT.into()),
            );
        }
        if !sunk.is_empty() {
            let line = solid.map_or(0.0, |edge| edge.width);
            let inside = shrunk(bounds, line);
            crate::finish::cast(renderer, inside, (radius - line).max(0.0), sunk);
            if solid.is_some() {
                quad(
                    renderer,
                    bounds,
                    self.radius,
                    solid,
                    Color::TRANSPARENT.into(),
                );
            }
        }
        match self.border {
            Some(edge) if edge.line == Line::Double => {
                // A third of the width for each line and for the gap, as a browser does it.
                let thin = whole(edge.width / 3.0);
                let line = Some(Edge {
                    width: thin,
                    ..edge
                });
                let none = Background::from(Color::TRANSPARENT);
                quad(renderer, bounds, self.radius, line, none);
                let by = edge.width - thin;
                if by > thin {
                    let inner = tightened(self.radius, by);
                    quad(renderer, shrunk(bounds, by), inner, line, none);
                }
            }
            Some(edge) if matches!(edge.line, Line::Dashed | Line::Dotted) => {
                broken(renderer, bounds, self.radius, edge);
            }
            _ => {}
        }
        for (at, side) in self.sides.iter().enumerate() {
            let Some((width, color)) = *side else {
                continue;
            };
            let mut line = bounds;
            if at % 2 == At::Top as usize {
                line.height = width;
            } else {
                line.width = width;
            }
            if at == At::Bottom as usize {
                line.y = bounds.y + bounds.height - width;
            } else if at == At::Right as usize {
                line.x = bounds.x + bounds.width - width;
            }
            quad(renderer, line, Radius::default(), None, color.into());
        }
    }
}

/// The width of a line in whole pixels of the screen: a line is never a smear, and never vanishes.
fn whole(width: f32) -> f32 {
    if width > 0.0 {
        standard::snap(width).max(standard::hair())
    } else {
        0.0
    }
}

/// A quad with a whole line inside its edge.
fn quad(
    renderer: &mut Renderer,
    bounds: Rectangle,
    radius: Radius,
    line: Option<Edge>,
    ground: Background,
) {
    renderer.fill_quad(
        Quad {
            bounds,
            border: Border {
                radius,
                width: line.map_or(0.0, |edge| edge.width),
                color: line.map_or(Color::TRANSPARENT, |edge| edge.color),
            },
            ..Quad::default()
        },
        ground,
    );
}

/// `bounds` with every edge `by` further in.
fn shrunk(bounds: Rectangle, by: f32) -> Rectangle {
    Rectangle {
        x: bounds.x + by,
        y: bounds.y + by,
        width: (bounds.width - 2.0 * by).max(0.0),
        height: (bounds.height - 2.0 * by).max(0.0),
    }
}

/// The corners of a line `by` further in than one with the corners `radius`; with `by` below zero,
/// further out. A square corner stays square.
fn tightened(radius: Radius, by: f32) -> Radius {
    let of = |corner: f32| {
        if corner > 0.0 {
            (corner - by).max(0.0)
        } else {
            0.0
        }
    };
    Radius {
        top_left: of(radius.top_left),
        top_right: of(radius.top_right),
        bottom_right: of(radius.bottom_right),
        bottom_left: of(radius.bottom_left),
    }
}

/// The line of dashes or dots along the edge of `bounds`. Their number is whole, so the line has no
/// seam where it closes.
fn broken(renderer: &mut Renderer, bounds: Rectangle, radius: Radius, edge: Edge) {
    let width = edge.width;
    let mid = shrunk(Rectangle::with_size(bounds.size()), width / 2.0);
    if mid.width <= 0.0 || mid.height <= 0.0 {
        return;
    }
    let most = mid.width.min(mid.height) / 2.0;
    let mut radius = tightened(radius, width / 2.0);
    for corner in [
        &mut radius.top_left,
        &mut radius.top_right,
        &mut radius.bottom_right,
        &mut radius.bottom_left,
    ] {
        *corner = corner.min(most);
    }
    let corners = radius.top_left + radius.top_right + radius.bottom_right + radius.bottom_left;
    let around = 2.0 * (mid.width + mid.height) - corners * (2.0 - FRAC_PI_2);
    // A dot thinner than two points would be a grey smear as a circle: there it is a square.
    let round = edge.line == Line::Dotted && width >= 2.0;
    let [ink, gap] = match edge.line {
        Line::Dotted if round => [0.01, 2.0 * width],
        Line::Dotted => [width, width],
        _ => crate::canvas::DASH.map(|part| part * width.max(1.0)),
    };
    let period = ink + gap;
    let stretch = around / (around / period).round().max(1.0) / period;
    let segments = [ink * stretch, gap * stretch];
    let mut frame = Frame::new(renderer, bounds.size());
    frame.stroke(
        &Path::rounded_rectangle(mid.position(), mid.size(), radius),
        Stroke {
            line_dash: LineDash {
                segments: &segments,
                offset: 0,
            },
            line_cap: if round { LineCap::Round } else { LineCap::Butt },
            ..Stroke::default().with_color(edge.color).with_width(width)
        },
    );
    renderer.with_translation(bounds.position() - Point::ORIGIN, |renderer| {
        renderer.draw_geometry(frame.into_geometry());
    });
}
