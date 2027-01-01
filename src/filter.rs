//! What a style sheet does to a picture before it is shown (`filter`): made softer, greyer, lighter, of
//! another hue, with a shadow of its own shape.
//!
//! ```ignore
//! // filter: blur(6px) brightness(80%)
//! let soft = Filter::new().blur(6.0).brightness(0.8).picture(&cover);
//! iced::widget::image(soft.handle.clone())
//! ```
//!
//! The steps go one after another in the order they are said, each over what the one before it left. A
//! step goes over every point of the picture, so it is made once, when the picture comes, and kept: a view
//! only shows it. Colours of half a million points are changed in some milliseconds, a wide blur of them
//! takes about a tenth of a second. The same steps change one colour with [`Filter::color`].
//!
//! It is for pictures and colours, whose points are known. A part of a living window has a filter of its own,
//! `iced::Filter`: [`frame`](crate::parts::frame::frame) takes one for itself with all that is in it (`.filter`) and one
//! for what lies under it (`.backdrop`).

use iced::{Color, Padding, Vector};

pub use lumora_fx::Picture;

use crate::blend::{Mode, read};

/// One step of a [`Filter`].
#[derive(Debug, Clone, Copy, PartialEq)]
enum Step {
    /// The channels through a table: what each of the three takes of all three, and what is added.
    Channels([[f32; 3]; 3], f32),
    Opacity(f32),
    Blur(f32),
    Cast {
        by: Vector,
        blur: f32,
        color: Color,
    },
}

/// The steps a picture or a colour goes through; see the [module](self).
#[doc(alias("grayscale", "sepia", "saturate", "hue-rotate", "blur"))]
#[derive(Debug, Clone, PartialEq, Default)]
#[must_use]
pub struct Filter {
    steps: Vec<Step>,
}

/// How light a channel is to the eye, for the steps that go to grey.
const LIGHT: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// `from` moved toward `to` by `share`, number by number; the share may go beyond both.
fn toward(from: [[f32; 3]; 3], to: [[f32; 3]; 3], share: f32) -> [[f32; 3]; 3] {
    std::array::from_fn(|row| {
        std::array::from_fn(|at| from[row][at] + (to[row][at] - from[row][at]) * share)
    })
}

/// Every channel is itself.
const SAME: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

impl Filter {
    /// No steps yet: the picture as it is.
    pub fn new() -> Self {
        Self::default()
    }

    fn step(mut self, step: Step) -> Self {
        self.steps.push(step);
        self
    }

    /// Each channel times `by` with the same `more` added to all.
    fn each(self, by: f32, more: f32) -> Self {
        self.step(Step::Channels(
            SAME.map(|row| row.map(|own| own * by)),
            more,
        ))
    }

    /// Softer: every point is spread over those around it, most of it within `radius` points of the
    /// picture.
    pub fn blur(self, radius: f32) -> Self {
        self.step(Step::Blur(radius.max(0.0)))
    }

    /// Lighter or darker: 0 is black, 1 as it is.
    pub fn brightness(self, by: f32) -> Self {
        self.each(by.max(0.0), 0.0)
    }

    /// Further from the middle grey or nearer to it: 0 is all grey, 1 as it is.
    pub fn contrast(self, by: f32) -> Self {
        let by = by.max(0.0);
        self.each(by, 0.5 - 0.5 * by)
    }

    /// Less colour: 1 is none.
    pub fn grayscale(self, share: f32) -> Self {
        self.step(Step::Channels(
            toward(SAME, [LIGHT; 3], share.clamp(0.0, 1.0)),
            0.0,
        ))
    }

    /// The brown of old photographs: 1 is all of it.
    pub fn sepia(self, share: f32) -> Self {
        const BROWN: [[f32; 3]; 3] = [
            [0.393, 0.769, 0.189],
            [0.349, 0.686, 0.168],
            [0.272, 0.534, 0.131],
        ];
        self.step(Step::Channels(
            toward(SAME, BROWN, share.clamp(0.0, 1.0)),
            0.0,
        ))
    }

    /// Stronger or weaker colours: 0 is none, 1 as they are.
    pub fn saturate(self, by: f32) -> Self {
        const GREY: [[f32; 3]; 3] = [[0.213, 0.715, 0.072]; 3];
        self.step(Step::Channels(toward(GREY, SAME, by.max(0.0)), 0.0))
    }

    /// Every hue moved round the circle by so many degrees.
    pub fn hue_rotate(self, degrees: f32) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let one = |light: [f32; 3], own: [f32; 3], side: [f32; 3]| {
            std::array::from_fn(|at| light[at] + cos * own[at] + sin * side[at])
        };
        let light = [0.213, 0.715, 0.072];
        self.step(Step::Channels(
            [
                one(light, [0.787, -0.715, -0.072], [-0.213, -0.715, 0.928]),
                one(light, [-0.213, 0.285, -0.072], [0.143, 0.140, -0.283]),
                one(light, [-0.213, -0.715, 0.928], [-0.787, 0.715, 0.072]),
            ],
            0.0,
        ))
    }

    /// Light for dark: 1 is the negative.
    pub fn invert(self, share: f32) -> Self {
        let share = share.clamp(0.0, 1.0);
        self.each(1.0 - 2.0 * share, share)
    }

    /// Lets more through: 0 is not there, 1 as it is.
    pub fn opacity(self, share: f32) -> Self {
        self.step(Step::Opacity(share.clamp(0.0, 1.0)))
    }

    /// A shadow of the shape of what is in the picture, not of its box: `x` to the right, `y` down, and as
    /// soft as `blur` says.
    pub fn drop_shadow(self, x: f32, y: f32, blur: f32, color: Color) -> Self {
        self.step(Step::Cast {
            by: Vector::new(x, y),
            blur: blur.max(0.0),
            color,
        })
    }

    /// `color` after the steps. A blur and a shadow do nothing to one colour.
    pub fn color(&self, color: Color) -> Color {
        (self.steps.iter()).fold(color, |color, step| step.color(color))
    }

    /// How far the steps go beyond the edges of a picture: a blur and a shadow need more room than it has.
    pub fn beyond(&self) -> Padding {
        let mut room = Padding::ZERO;
        for step in &self.steps {
            let (by, blur) = match step {
                Step::Blur(blur) => (Vector::ZERO, *blur),
                Step::Cast { by, blur, .. } => (*by, *blur),
                Step::Channels(..) | Step::Opacity(_) => continue,
            };
            let far = if blur > 0.0 { (3.0 * blur).ceil() } else { 0.0 };
            let more = |side: f32| (far + side).ceil().max(0.0);
            // The shadow is of what the steps before have made of the picture.
            let (left, right) = (more(-by.x), more(by.x));
            let (top, bottom) = (more(-by.y), more(by.y));
            room = Padding {
                top: room.top + top,
                right: room.right + right,
                bottom: room.bottom + bottom,
                left: room.left + left,
            };
        }
        room
    }

    /// `picture` after the steps, of the same size: what goes beyond its edges is cut away.
    pub fn picture(&self, picture: &Picture) -> Picture {
        self.within(picture, Padding::ZERO)
    }

    /// `picture` after the steps, larger by [`beyond`](Self::beyond) on each side, so nothing is cut: show
    /// it over the place of the plain one with that much around it.
    pub fn whole(&self, picture: &Picture) -> Picture {
        self.within(picture, self.beyond())
    }

    fn within(&self, picture: &Picture, room: Padding) -> Picture {
        let mut points = Points::of(picture, room);
        for step in &self.steps {
            match step {
                Step::Blur(radius) => points.blur(*radius),
                Step::Cast { by, blur, color } => points.shadow(*by, *blur, *color),
                step => points.each(|color| step.color(color)),
            }
        }
        points.picture()
    }
}

impl Step {
    fn color(&self, color: Color) -> Color {
        match self {
            Self::Channels(table, more) => {
                let own = [color.r, color.g, color.b];
                let one = |row: [f32; 3]| {
                    let sum: f32 = row.iter().zip(own).map(|(by, channel)| by * channel).sum();
                    (sum + more).clamp(0.0, 1.0)
                };
                let [r, g, b] = table.map(one);
                Color {
                    r,
                    g,
                    b,
                    a: color.a,
                }
            }
            Self::Opacity(share) => Color {
                a: color.a * share,
                ..color
            },
            Self::Blur(_) | Self::Cast { .. } => color,
        }
    }
}

/// The points of a picture while the steps go over them, each with its opacity in its channels: only so
/// may points be added to one another.
struct Points {
    width: usize,
    height: usize,
    all: Vec<[f32; 4]>,
}

impl Points {
    fn of(picture: &Picture, room: Padding) -> Self {
        let whole = |side: f32| side as usize;
        let (own_width, own_height) = (picture.width as usize, picture.height as usize);
        let width = own_width + whole(room.left) + whole(room.right);
        let height = own_height + whole(room.top) + whole(room.bottom);
        let mut all = vec![[0.0; 4]; width * height];
        if own_width > 0 && width > 0 {
            let rows = picture.pixels().chunks_exact(4 * own_width);
            for (row, points) in all.chunks_exact_mut(width).skip(whole(room.top)).zip(rows) {
                for (point, bytes) in row[whole(room.left)..]
                    .iter_mut()
                    .zip(points.as_chunks::<4>().0)
                {
                    *point = with_opacity(read(bytes));
                }
            }
        }
        Self { width, height, all }
    }

    fn picture(&self) -> Picture {
        let bytes = (self.all.iter()).flat_map(|point| plain(*point).into_rgba8());
        Picture::from_rgba(self.width as u32, self.height as u32, bytes.collect())
    }

    fn each(&mut self, change: impl Fn(Color) -> Color) {
        for point in &mut self.all {
            *point = with_opacity(change(plain(*point)));
        }
    }

    /// Every point spread by the bell curve, along the rows and then down the columns.
    fn blur(&mut self, radius: f32) {
        if radius <= 0.0 || self.all.is_empty() {
            return;
        }
        let far = (3.0 * radius).ceil() as usize;
        let mut bell: Vec<f32> = (0..=far)
            .map(|off| (-((off * off) as f32) / (2.0 * radius * radius)).exp())
            .collect();
        let sum = bell[0] + 2.0 * bell[1..].iter().sum::<f32>();
        bell.iter_mut().for_each(|share| *share /= sum);
        // Turned over after each pass, so both go along rows.
        for _ in 0..2 {
            let mut turned = vec![[0.0; 4]; self.all.len()];
            for (y, row) in self.all.chunks_exact(self.width).enumerate() {
                for x in 0..self.width {
                    let mut point = [0.0; 4];
                    let from = x.saturating_sub(far);
                    let to = (x + far + 1).min(self.width);
                    for (at, near) in row[from..to].iter().enumerate() {
                        let share = bell[x.abs_diff(from + at)];
                        for (sum, channel) in point.iter_mut().zip(near) {
                            *sum += share * channel;
                        }
                    }
                    turned[x * self.height + y] = point;
                }
            }
            self.all = turned;
            std::mem::swap(&mut self.width, &mut self.height);
        }
    }

    fn shadow(&mut self, by: Vector, blur: f32, color: Color) {
        let ink = with_opacity(color);
        let mut shade = Self {
            width: self.width,
            height: self.height,
            all: vec![[0.0; 4]; self.all.len()],
        };
        let (dx, dy) = (by.x.round() as isize, by.y.round() as isize);
        for (at, point) in shade.all.iter_mut().enumerate() {
            let x = (at % self.width).checked_add_signed(-dx);
            let y = (at / self.width).checked_add_signed(-dy);
            let (Some(x), Some(y)) = (x, y) else { continue };
            if x < self.width && y < self.height {
                let own = self.all[y * self.width + x][3];
                *point = ink.map(|channel| channel * own);
            }
        }
        shade.blur(blur);
        for (point, shade) in self.all.iter_mut().zip(shade.all) {
            *point = with_opacity(Mode::Normal.color(plain(shade), plain(*point)));
        }
    }
}

fn with_opacity(color: Color) -> [f32; 4] {
    [
        color.r * color.a,
        color.g * color.a,
        color.b * color.a,
        color.a,
    ]
}

fn plain([r, g, b, a]: [f32; 4]) -> Color {
    let channel = |sum: f32| {
        if a > 0.0 {
            (sum / a).clamp(0.0, 1.0)
        } else {
            0.0
        }
    };
    Color {
        r: channel(r),
        g: channel(g),
        b: channel(b),
        a: a.clamp(0.0, 1.0),
    }
}

#[cfg(test)]
mod tests;
