//! Frames against reference pictures: [`References`] is a folder of PNG files that a test
//! compares its frames with.
//!
//! The comparison is not byte for byte, or every update of iced would break every reference: a
//! pixel is the same while no channel is off by more than [`CHANNEL_TOLERANCE`], and a frame
//! passes while no more than [`PIXEL_SHARE`] of its pixels differ and no more than [`CELL_PIXELS`] of
//! them stand together: in the picture of a whole window another word is less than the share. A frame
//! that does not pass fails the check and leaves three pictures: what was expected, what came, and
//! where they differ.
//!
//! A reference is written only while the variable that the folder was given (say `MY_BLESS=1`) is
//! on, and only if the frame does not pass against it, so a run that changes nothing leaves no
//! changed files. Without the variable a missing reference is a failure.

use std::path::{Path, PathBuf};

use super::Frame;

/// A channel of a pixel may differ by this much (of 255) and the pixel is still the same.
pub const CHANNEL_TOLERANCE: u8 = 2;
/// This share of the pixels of a frame may differ by more.
pub const PIXEL_SHARE: f64 = 0.0005;
/// The side of a cell, in pixels: a frame is cut into them to see whether what differs stands together.
pub const CELL: usize = 64;
/// So many pixels of one cell may differ by more: a hundredth of it. Another icon of a row is about
/// fifty, another word from sixty on.
pub const CELL_PIXELS: usize = 40;

/// Bytes compared at once before the pixels in them are looked at.
const BLOCK: usize = 4096;

/// How far apart two frames of one size are.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Report {
    /// Pixels in a frame.
    pub total: usize,
    /// Pixels with a channel outside [`CHANNEL_TOLERANCE`].
    pub differing: usize,
    /// The largest difference of a channel.
    pub max_channel: u8,
    /// The most of the differing pixels that one cell of [`CELL`] × [`CELL`] holds.
    pub in_cell: usize,
    /// The left top corner of that cell.
    pub cell: (usize, usize),
}

impl Report {
    /// Whether the frames count as the same picture: no more than [`PIXEL_SHARE`] differ, and no more
    /// than [`CELL_PIXELS`] of them in one place.
    pub fn passes(&self) -> bool {
        self.differing as f64 <= self.total as f64 * PIXEL_SHARE && self.in_cell <= CELL_PIXELS
    }
}

/// Compares two frames; `None` when their sizes differ.
pub fn compare(expected: &Frame, actual: &Frame) -> Option<Report> {
    if (expected.width, expected.height) != (actual.width, actual.height) {
        return None;
    }
    let mut differing = 0;
    let mut max_channel = 0;
    let wide = expected.width as usize;
    let across = wide.div_ceil(CELL).max(1);
    let mut cells = vec![0; across * (expected.height as usize).div_ceil(CELL)];
    // Almost every frame equals its reference byte for byte, and one that does not differs in a
    // few places. A test build does not optimise the loop over pixels (76 ms for a sheet against
    // 0.2 ms), so whole blocks that are equal are passed by the slice comparison, a memcmp.
    let blocks = expected.rgba.chunks(BLOCK).zip(actual.rgba.chunks(BLOCK));
    for (block, (a, b)) in blocks.enumerate() {
        if a == b {
            continue;
        }
        let pixels = a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0);
        for (at, (a, b)) in pixels.enumerate() {
            let worst = worst_channel(a, b);
            max_channel = max_channel.max(worst);
            if worst > CHANNEL_TOLERANCE {
                differing += 1;
                let at = block * (BLOCK / 4) + at;
                cells[at / wide / CELL * across + at % wide / CELL] += 1;
            }
        }
    }
    let fullest = cells.iter().enumerate().max_by_key(|(_, count)| **count);
    let (cell, in_cell) = fullest.map_or((0, 0), |(at, count)| (at, *count));
    Some(Report {
        total: expected.rgba.len() / 4,
        differing,
        max_channel,
        in_cell,
        cell: (cell % across * CELL, cell / across * CELL),
    })
}

fn worst_channel(a: &[u8; 4], b: &[u8; 4]) -> u8 {
    a.iter()
        .zip(b)
        .map(|(a, b)| a.abs_diff(*b))
        .max()
        .unwrap_or(0)
}

/// The picture of a difference: pixels outside the tolerance are red, the rest a dim grey of
/// `actual`, so it shows where on the frame the red is. As large as both frames have in common.
pub fn difference(expected: &Frame, actual: &Frame) -> Frame {
    let width = expected.width.min(actual.width);
    let height = expected.height.min(actual.height);
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let at = |frame: &Frame| {
                let from = ((y * frame.width + x) * 4) as usize;
                [
                    frame.rgba[from],
                    frame.rgba[from + 1],
                    frame.rgba[from + 2],
                    frame.rgba[from + 3],
                ]
            };
            let (a, b) = (at(expected), at(actual));
            if worst_channel(&a, &b) > CHANNEL_TOLERANCE {
                rgba.extend([0xff, 0x00, 0x00, 0xff]);
            } else {
                let grey = (u16::from(b[0]) + u16::from(b[1]) + u16::from(b[2])) / 6;
                rgba.extend([grey as u8, grey as u8, grey as u8, 0xff]);
            }
        }
    }
    Frame {
        width,
        height,
        rgba,
    }
}

/// How an application reads and writes its pictures. The kit has no codec of its own: the
/// application gives the functions, with the PNG crate it already uses in its tests.
#[derive(Debug, Clone, Copy)]
pub struct Files {
    /// Reads a PNG file as RGBA pixels.
    pub read: fn(&Path) -> Result<Frame, String>,
    /// Writes a reference, making its folder. The file is for keeping: compress it well.
    pub write: fn(&Path, &Frame) -> Result<(), String>,
    /// Writes a picture of a difference, making its folder. Nobody keeps it: compress it fast.
    pub picture: fn(&Path, &Frame) -> Result<(), String>,
}

/// A folder of reference pictures, `<name>.png` each.
///
/// ```no_run
/// # use lumora_kit::testing::Frame;
/// # fn read_png(_: &std::path::Path) -> Result<Frame, String> { todo!() }
/// # fn write_png(_: &std::path::Path, _: &Frame) -> Result<(), String> { todo!() }
/// # let frame = Frame { width: 0, height: 0, rgba: Vec::new() };
/// use lumora_kit::testing::golden::{Files, References};
///
/// let files = Files { read: read_png, write: write_png, picture: write_png };
/// let references = References::new("golden", "target/golden-diff", "MY_BLESS", files);
/// if let Err(difference) = references.check("player-dark", &frame) {
///     panic!("{difference}");
/// }
/// ```
#[derive(Debug, Clone)]
pub struct References {
    dir: PathBuf,
    over: Option<PathBuf>,
    diff: PathBuf,
    variable: String,
    bless: bool,
    only: Vec<String>,
    files: Files,
}

impl References {
    /// The references of `dir`. A frame that does not pass leaves its pictures in `diff`;
    /// references are written while the environment variable `variable` is set to anything but
    /// an empty string or `0`. Pictures are read and written by `files`.
    ///
    /// With `<variable>_ONLY=knob,fader` only the sheets of those names are written (`fader-dark`,
    /// not `faders-dark`); the others are compared as ever, so a new part does not take a changed
    /// look of an old one along.
    pub fn new(
        dir: impl Into<PathBuf>,
        diff: impl Into<PathBuf>,
        variable: &str,
        files: Files,
    ) -> Self {
        Self {
            dir: dir.into(),
            over: None,
            diff: diff.into(),
            variable: variable.to_owned(),
            bless: std::env::var(variable).is_ok_and(|value| !value.is_empty() && value != "0"),
            only: std::env::var(format!("{variable}_ONLY"))
                .map(|names| {
                    names
                        .split(',')
                        .map(|name| name.trim().to_owned())
                        .collect()
                })
                .unwrap_or_default(),
            files,
        }
    }

    /// A second folder laid over the first, for a build that draws some frames differently (a
    /// patched renderer, say). A frame is compared with the file of `dir` there if there is one.
    /// Writing goes there too, and only for the frames that differ from the first folder: one
    /// that passes against it again loses its file here.
    pub fn over(mut self, dir: impl Into<PathBuf>) -> Self {
        self.over = Some(dir.into());
        self
    }

    /// Writes references or not, whatever the environment variable says.
    pub fn bless(mut self, bless: bool) -> Self {
        self.bless = bless;
        self
    }

    /// Writes only the references of these names; none given — of all.
    pub fn only(mut self, names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.only = names.into_iter().map(Into::into).collect();
        self
    }

    /// Whether the reference `name` is written if it does not pass.
    fn writes(&self, name: &str) -> bool {
        let of = |only: &String| {
            name.strip_prefix(only.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
        };
        self.bless && (self.only.is_empty() || self.only.iter().any(of))
    }

    /// Compares `actual` with the reference `name`. The error says what differs and where the
    /// pictures are.
    pub fn check(&self, name: &str, actual: &Frame) -> Result<(), String> {
        let file = format!("{name}.png");
        let main = self.dir.join(&file);
        let over = self.over.as_ref().map(|dir| dir.join(&file));
        let path = match &over {
            Some(over) if over.exists() => over,
            _ => &main,
        };
        let expected = if path.exists() {
            Some((self.files.read)(path)?)
        } else {
            None
        };
        let report = expected
            .as_ref()
            .and_then(|expected| compare(expected, actual));
        if report.as_ref().is_some_and(Report::passes) {
            return Ok(());
        }
        if self.writes(name) {
            let Some(over) = over else {
                return (self.files.write)(&main, actual);
            };
            let as_main = main.exists()
                && compare(&(self.files.read)(&main)?, actual)
                    .is_some_and(|report| report.passes());
            if !as_main {
                return (self.files.write)(&over, actual);
            }
            if over.exists() {
                std::fs::remove_file(&over)
                    .map_err(|error| format!("{}: {error}", over.display()))?;
            }
            return Ok(());
        }
        let Some(expected) = expected else {
            return Err(format!(
                "{name}: no reference — {}=1 writes it",
                self.variable
            ));
        };
        let picture = |kind: &str, frame: &Frame| {
            let path = self.diff.join(format!("{name}-{kind}.png"));
            (self.files.picture)(&path, frame)
        };
        picture("expected", &expected)?;
        picture("actual", actual)?;
        picture("diff", &difference(&expected, actual))?;
        let pictures = self.diff.display();
        Err(match report {
            Some(report) => format!(
                "{name}: {} of {} pixels outside the tolerance (a channel by up to {}), {} of them \
                 in one place, at {:?}; pictures — {pictures}",
                report.differing, report.total, report.max_channel, report.in_cell, report.cell
            ),
            None => format!(
                "{name}: the frame is {}×{} and the reference {}×{}; pictures — {pictures}",
                actual.width, actual.height, expected.width, expected.height
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{read_png, write_png};

    const FILES: Files = Files {
        read: read_png,
        write: write_png,
        picture: write_png,
    };

    fn flat(rgba: [u8; 4], count: u32) -> Frame {
        Frame {
            width: count,
            height: 1,
            rgba: rgba.repeat(count as usize),
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("lumora-golden-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    const GREY: [u8; 4] = [100, 100, 100, 255];

    #[test]
    fn a_channel_off_by_two_is_the_same_pixel_and_by_three_is_not() {
        let base = flat(GREY, 4000);
        let near = flat([102, 98, 100, 255], 4000);
        let far = flat([103, 100, 100, 255], 4000);
        assert_eq!(compare(&base, &near).map(|r| r.differing), Some(0));
        let report = compare(&base, &far).expect("one size");
        assert_eq!((report.differing, report.max_channel), (4000, 3));
        assert!(!report.passes());
        assert!(compare(&base, &flat([0; 4], 10)).is_none());
    }

    #[test]
    fn a_few_stray_pixels_pass() {
        // 0.05 % of 4000 is two pixels.
        let base = flat(GREY, 4000);
        let mut one = flat(GREY, 4000);
        one.rgba[0] = 200;
        let mut three = flat(GREY, 4000);
        for pixel in 0..3 {
            three.rgba[pixel * 4] = 200;
        }
        assert!(compare(&base, &one).expect("one size").passes());
        assert!(!compare(&base, &three).expect("one size").passes());
    }

    /// A window with one word on it, wherever the word stands.
    fn window(word: &'static str, at: iced::Point) -> Frame {
        let words = iced::widget::text(word).size(13);
        let pinned = iced::widget::pin(words).x(at.x).y(at.y);
        let frame = crate::testing::Film::new(iced::Size::new(1280.0, 720.0), 1.0).frame(
            iced::Element::<()>::from(pinned),
            &[],
            iced::mouse::Cursor::Unavailable,
            true,
        );
        Frame {
            width: 1280,
            height: 720,
            rgba: frame.1,
        }
    }

    /// Another word on the picture of a whole window is far less than the share of its pixels, and
    /// the check is red all the same.
    #[test]
    fn another_word_of_a_window_does_not_pass() {
        for (was, now) in [("Commands", "Search"), ("Level", "Pan"), ("Open", "Save")] {
            // In the middle of a cell, over a border and over a corner of cells.
            for at in [(70.0, 80.0), (50.0, 80.0), (50.0, 55.0)] {
                let at = iced::Point::new(at.0, at.1);
                let report = compare(&window(was, at), &window(now, at)).expect("one size");
                let share = report.differing as f64 / report.total as f64;
                assert!(share <= PIXEL_SHARE, "{was}, {at:?}: {report:?}");
                assert!(!report.passes(), "{was}, {at:?}: {report:?}");
            }
        }
    }

    /// Strays all over a frame pass, and as many together do not.
    #[test]
    fn pixels_that_differ_together_do_not_pass() {
        let grey = || Frame {
            width: 1000,
            height: 1000,
            rgba: GREY.repeat(1000 * 1000),
        };
        let off = |places: &dyn Fn(usize) -> (usize, usize)| {
            let mut frame = grey();
            for pixel in 0..CELL_PIXELS + 1 {
                let (x, y) = places(pixel);
                frame.rgba[(y * 1000 + x) * 4] = 200;
            }
            compare(&grey(), &frame).expect("one size")
        };
        let strays = off(&|at| (at * 24, 999 - at * 24));
        assert!(strays.passes(), "{strays:?}");
        let together = off(&|at| (130 + at, 200));
        assert_eq!(
            (together.in_cell, together.cell),
            (CELL_PIXELS + 1, (128, 192))
        );
        assert!(!together.passes(), "{together:?}");
    }

    #[test]
    fn pixels_are_counted_on_both_sides_of_a_block() {
        let base = flat(GREY, 4000);
        let mut off = flat(GREY, 4000);
        for pixel in [0, BLOCK / 4 - 1, BLOCK / 4, 3999] {
            off.rgba[pixel * 4] = 200;
        }
        let report = compare(&base, &off).expect("one size");
        assert_eq!(
            (report.total, report.differing, report.max_channel),
            (4000, 4, 100)
        );
    }

    #[test]
    fn only_blessing_writes_references() {
        let dir = scratch("bless");
        let references =
            References::new(dir.join("golden"), dir.join("diff"), "UNSET_BLESS", FILES);
        let frame = flat([10, 20, 30, 255], 64);
        let error = references
            .check("a", &frame)
            .expect_err("there is no reference");
        assert!(error.contains("UNSET_BLESS"), "{error}");
        assert!(!dir.join("golden").exists());

        let writing = references.clone().bless(true);
        writing.check("a", &frame).expect("written");
        references.check("a", &frame).expect("the same");

        // A frame inside the tolerance does not touch the file.
        let written = std::fs::read(dir.join("golden/a.png")).expect("the file");
        let close = flat([11, 21, 31, 255], 64);
        writing.check("a", &close).expect("inside the tolerance");
        assert_eq!(
            std::fs::read(dir.join("golden/a.png")).expect("the file"),
            written
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A new part is written without taking the changed look of another along: that one stays red.
    #[test]
    fn only_the_named_references_are_written() {
        let dir = scratch("only");
        let writing =
            References::new(dir.join("golden"), dir.join("diff"), "UNSET_BLESS", FILES).bless(true);
        let (was, now) = (flat(GREY, 64), flat([200, 100, 100, 255], 64));
        writing.check("knob-dark", &was).expect("written");
        let named = writing.only(["fader", "dials"]);
        named.check("fader-dark", &was).expect("written");
        named.check("dials", &was).expect("written");
        for other in ["knob-dark", "faders-dark"] {
            named.check(other, &now).expect_err("not of the named");
        }
        named.check("fader-dark", &now).expect("written anew");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_frame_that_differs_leaves_three_pictures() {
        let dir = scratch("pictures");
        let references =
            References::new(dir.join("golden"), dir.join("diff"), "UNSET_BLESS", FILES);
        let frame = flat(GREY, 64);
        write_png(&dir.join("golden/a.png"), &frame).expect("a reference");
        references.check("a", &frame).expect("the same");
        assert!(!dir.join("diff").exists(), "pictures only on a difference");

        let error = references
            .check("a", &flat([200, 100, 100, 255], 64))
            .expect_err("another colour");
        assert!(error.contains("outside the tolerance"), "{error}");
        for kind in ["expected", "actual", "diff"] {
            read_png(&dir.join(format!("diff/a-{kind}.png"))).expect("the picture");
        }
        let error = references
            .check("a", &flat(GREY, 32))
            .expect_err("another size");
        assert!(error.contains("32×1"), "{error}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_folder_laid_over_has_only_what_differs() {
        let dir = scratch("over");
        let (main, over) = (dir.join("golden"), dir.join("golden/patched"));
        let references = References::new(&main, dir.join("diff"), "UNSET_BLESS", FILES).over(&over);
        let writing = references.clone().bless(true);
        let (ours, theirs) = (flat([200, 100, 100, 255], 64), flat(GREY, 64));
        write_png(&main.join("a.png"), &theirs).expect("a reference");
        references
            .check("a", &theirs)
            .expect("no file over it: the first folder");

        writing.check("a", &ours).expect("written over");
        assert!(over.join("a.png").exists());
        references.check("a", &ours).expect("the file laid over");
        references
            .check("a", &theirs)
            .expect_err("the file laid over wins");
        let kept = read_png(&main.join("a.png")).expect("the first folder");
        assert_eq!(kept.rgba, theirs.rgba);

        writing.check("a", &theirs).expect("the same again");
        assert!(!over.join("a.png").exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}
