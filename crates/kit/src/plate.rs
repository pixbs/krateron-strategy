//! Plates: they carry words, never a button.

use crate::column::{Place, signed};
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

/// A plate of one tone whose corners are cut by so many pixels.
pub fn cut(picture: &mut Picture, [x, y, width, height]: Place, tone: Tone, corner: i32) {
    for row in 0..height {
        let aside = (corner - row.min(height - 1 - row)).max(0);
        picture.fill(x + aside, y + row, width - 2 * aside, 1, tone);
    }
}

/// How high a plate of this width is that [`tell`]s these words.
pub fn height(words: &str, width: i32) -> i32 {
    let rows = if words.is_empty() { 0 } else { text::rows(words, width - 20) };
    29 + rows * text::line_height(false)
}

/// A name and the words under it. `changes`: at the right of the name what a purchase changes a turn, each number
/// with the name of its sign, as `(-1, "energy")`. The plate is as high as [`height`] says.
pub fn tell(picture: &mut Picture, place: Place, name: &str, words: &str, changes: &[(i32, &str)]) {
    let [x, y, width, height] = place;
    cut(picture, [x - 1, y - 1, width + 2, height + 2], Tone::Night, 3);
    cut(picture, place, Tone::Snow, 2);
    text::line(picture, name, x + 10, y + 10, false, Tone::Night);
    let mut left = x + 20 + text::width(name, false);
    for (number, sign) in changes.iter().filter(|(number, _)| *number != 0) {
        let (number, sign) = (signed(*number), Sheet::Signs.sprite(sign).expect("the file has this sign"));
        text::line(picture, &number, left, y + 10, false, Tone::Night);
        left += text::width(&number, false) + 2;
        sign.draw(picture, left, y + 14 - sign.height / 2, Paint::default());
        left += sign.width + 4;
    }
    text::words(picture, words, x + 10, y + 24, width - 20, Tone::Shade);
}

/// How many rows a text takes on a [`beak`] of this width.
pub fn beak_rows(text: &str, width: i32) -> i32 {
    text::rows(text, width - 2 * MARGIN)
}

/// The plate of somebody who speaks. It is as high as its words need and ends above the row `low`.
/// `play`: the sign that a tap goes on.
pub fn speech(picture: &mut Picture, [x, low, width]: [i32; 3], text: &str, play: bool) {
    let height = beak_rows(text, width) * text::line_height(false) + 11;
    let y = low - height;
    plate(picture, [x, y, width, height]);
    text::words(picture, text, x + MARGIN, y + MARGIN, width - 2 * MARGIN, Tone::Night);
    if play && let Some(sign) = Sheet::Signs.sprite("play") {
        // In the margin: the last row of the words can be a full one.
        sign.draw(
            picture,
            x + width - 1 - sign.width,
            low - 10,
            Paint { ink: Some(Tone::Red), ..Paint::default() },
        );
    }
}

/// The same with a beak that points at him, 5 to the left of `x`.
pub fn beak(picture: &mut Picture, [x, low, width]: [i32; 3], text: &str, play: bool) {
    speech(picture, [x, low, width], text, play);
    let y = low - beak_rows(text, width) * text::line_height(false) - 11;
    for (left, long, tone) in [(x - 5, 5, Tone::Night), (x - 3, 4, Tone::Snow)] {
        for i in 0..long {
            picture.fill(left + i, y + 16 - i, 1, 2 * i + 1, tone);
        }
    }
}
