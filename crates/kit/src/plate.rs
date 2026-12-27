//! Plates: they carry words, never a button.

use crate::column::Place;
use crate::sprite::{Paint, Sheet};
use crate::{Picture, Tone, text};

/// From the edge of the plate of somebody who speaks to his words, each way.
const MARGIN: i32 = 7;

/// Snow with a line of night around it.
pub fn plate(picture: &mut Picture, place: Place) {
    framed(picture, place, Tone::Snow, Tone::Night);
}

/// A plate in other tones: what is off, the names of the skills.
pub fn framed(picture: &mut Picture, [x, y, width, height]: Place, ground: Tone, line: Tone) {
    picture.fill(x, y, width, height, line);
    picture.fill(x + 1, y + 1, width - 2, height - 2, ground);
}

/// How many rows a text takes on a [`beak`] of this width.
pub fn beak_rows(text: &str, width: i32) -> i32 {
    text::rows(text, width - 2 * MARGIN)
}

/// The plate of somebody who speaks: its beak points at him, 5 to the left of `x`. It is as high as
/// its words need and ends above the row `low`. `play`: the sign that a tap goes on.
pub fn beak(picture: &mut Picture, [x, low, width]: [i32; 3], text: &str, play: bool) {
    let height = beak_rows(text, width) * text::line_height(false) + 11;
    let y = low - height;
    plate(picture, [x, y, width, height]);
    for (left, long, tone) in [(x - 5, 5, Tone::Night), (x - 3, 4, Tone::Snow)] {
        for i in 0..long {
            picture.fill(left + i, y + 16 - i, 1, 2 * i + 1, tone);
        }
    }
    text::words(picture, text, x + MARGIN, y + MARGIN, width - 2 * MARGIN, Tone::Night);
    if play && let Some(sign) = Sheet::Signs.sprite("play") {
        sign.draw(picture, x + width - 12, low - 12, Paint { ink: Some(Tone::Red), ..Paint::default() });
    }
}
