//! Plates: they carry words, never a button.

use crate::column::{Place, signed};
use crate::sprite::{Paint, Sheet, Sprite};
use crate::{Picture, Tone, text};

/// From the edge of the plate of somebody who speaks to his words, each way.
const MARGIN: i32 = 7;
/// Free on all four sides of the words of a plate.
pub const FREE: i32 = 12;
/// Capitals and figures.
const LETTERS: i32 = 9;
/// From a name to the numbers behind it.
const AFTER: i32 = 10;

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
    cut(picture, place, Tone::Snow, 3);
}

/// How high a plate of this width is with a name and these words.
pub fn height(words: &str, width: i32) -> i32 {
    let rows = if words.is_empty() { 0 } else { text::rows(words, width - 2 * FREE) };
    2 * FREE + LETTERS + rows * text::line_height(false)
}

/// A name and the words under it. `changes`: at the right of the name what a purchase changes a turn, each number
/// with the name of its sign, as `(-1, "energy")`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Told<'a> {
    pub name: &'a str,
    pub words: &'a str,
    pub changes: &'a [(i32, &'a str)],
}

impl Told<'_> {
    /// The numbers that change something, each with its sign and how wide both are.
    fn changes(&self) -> impl Iterator<Item = (String, &'static Sprite, i32)> {
        self.changes.iter().filter(|(number, _)| *number != 0).map(|(number, sign)| {
            let (number, sign) =
                (signed(*number), Sheet::Signs.sprite(sign).expect("the file has this sign"));
            let wide = text::width(&number, false) + 2 + sign.width;
            (number, sign, wide)
        })
    }

    /// Width and height of its plate: as wide as its words, and no wider than `most`.
    pub fn size(&self, most: i32) -> [i32; 2] {
        let mut wide = text::width(self.name, false);
        let changes: i32 = self.changes().map(|(.., wide)| wide + 4).sum();
        wide += if changes > 0 { AFTER + changes - 4 } else { 0 };
        if !self.words.is_empty() {
            wide = wide.max(text::widest(self.words, most - 2 * FREE));
        }
        let width = (wide + 2 * FREE).min(most);
        [width, height(self.words, width)]
    }

    pub fn draw(&self, picture: &mut Picture, place: Place) {
        let [x, y, width, _] = place;
        bare(picture, place);
        let (x, y) = (x + FREE, y + FREE);
        text::line(picture, self.name, x, y, false, Tone::Night);
        let mut left = x + text::width(self.name, false) + AFTER;
        for (number, sign, wide) in self.changes() {
            text::line(picture, &number, left, y, false, Tone::Night);
            sign.draw(picture, left + wide - sign.width, y + 4 - sign.height / 2, Paint::default());
            left += wide + 4;
        }
        text::words(picture, self.words, x, y + text::line_height(false), width - 2 * FREE, Tone::Shade);
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plate_is_as_wide_as_its_words() {
        let told = |words| Told { name: "Drill", words, ..Told::default() };
        assert_eq!(told("").size(230), [text::width("Drill", false) + 24, 33]);
        let [short, one] = told("Gives 2 ore a turn.").size(230);
        assert_eq!([short, one], [text::width("Gives 2 ore a turn.", false) + 24, 47]);
        let [wide, three] =
            told("Gives 2 ore a turn, and costs 3 energy as long as it stands there.").size(128);
        assert!(wide <= 128 && three > one);
    }
}
