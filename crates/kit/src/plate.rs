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

/// The ground of a plate, for words and for a small scene.
pub fn bare(picture: &mut Picture, place: Place) {
    let [x, y, width, height] = place;
    cut(picture, [x - 1, y - 1, width + 2, height + 2], Tone::Night, 3);
    cut(picture, place, Tone::Snow, 2);
}

/// How high a plate of this width is that [`tell`]s these words.
pub fn height(words: &str, width: i32) -> i32 {
    let rows = if words.is_empty() { 0 } else { text::rows(words, width - 20) };
    29 + rows * text::line_height(false)
}

/// A name and the words under it. `changes`: at the right of the name what a purchase changes a turn, each number
/// with the name of its sign, as `(-1, "energy")`. The plate is as high as [`height`] says.
pub fn tell(picture: &mut Picture, place: Place, name: &str, words: &str, changes: &[(i32, &str)]) {
    let [x, y, width, _] = place;
    bare(picture, place);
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

/// How many rows a text takes on the plate of [`speech`].
pub fn beak_rows(text: &str, width: i32) -> i32 {
    text::rows(text, width - 2 * MARGIN)
}

/// The plate of somebody who speaks. It is as high as all its words need and ends above the row `low`.
/// `letters`: so many of them stand there. `play`: the sign that a tap goes on.
pub fn speech(picture: &mut Picture, [x, low, width]: [i32; 3], text: &str, letters: usize, play: bool) {
    let height = beak_rows(text, width) * text::line_height(false) + 11;
    let y = low - height;
    plate(picture, [x, y, width, height]);
    text::first(picture, text, letters, [x + MARGIN, y + MARGIN, width - 2 * MARGIN], Tone::Night);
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

/// How far the tip of a [`beak`] is from the plate.
pub const BEAK: i32 = 5;

/// The beak of a plate that is there already, with its tip at `x`, `y`: to the left of the plate, or `down` below it.
pub fn beak(picture: &mut Picture, [x, y]: [i32; 2], down: bool) {
    for (from, long, tone) in [(0, BEAK, Tone::Night), (2, BEAK - 1, Tone::Snow)] {
        for i in 0..long {
            if down {
                picture.fill(x - i, y - from - i, 2 * i + 1, 1, tone);
            } else {
                picture.fill(x + from + i, y - i, 1, 2 * i + 1, tone);
            }
        }
    }
}
