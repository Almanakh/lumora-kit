//! Where the mouse is, in the coordinates of the widget being updated.
//!
//! A `scrollable` hands its content a cursor shifted by the scroll offset, while the position inside a
//! `CursorMoved` event stays raw (window coordinates). A press that reads the cursor and a drag that reads
//! the event would then disagree by the offset, and the first move would throw the value to an edge. The
//! built-in slider reads the cursor for both; so does every dragging part here.

use iced::{Point, mouse};

/// The mouse position in the widget's own coordinates: the cursor's (shifted by the scrolled parents,
/// also while it levitates over a layer above), or `raw` from the event when the cursor is unavailable
/// (the window lost the mouse during a drag).
pub(crate) fn here(cursor: mouse::Cursor, raw: Point) -> Point {
    cursor.land().position().unwrap_or(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cursor_wins_over_the_raw_position() {
        let raw = Point::new(10.0, 400.0);
        let shifted = Point::new(10.0, 700.0);
        assert_eq!(here(mouse::Cursor::Available(shifted), raw), shifted);
        assert_eq!(here(mouse::Cursor::Levitating(shifted), raw), shifted);
        assert_eq!(here(mouse::Cursor::Unavailable, raw), raw);
    }
}
