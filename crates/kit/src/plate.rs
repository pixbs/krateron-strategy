//! Plates: they carry words, never a button.

use crate::column::{Place, signed};
use crate::sprite::{Paint, Sheet, Sprite};
use crate::{Picture, Tone, text};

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

    /// The rows of the name on a plate of this width, how wide they are, and what the numbers behind them take.
    fn names(&self, width: i32) -> (Vec<&str>, i32, i32) {
        let changes: i32 = self.changes().map(|(.., wide)| wide + 4).sum();
        let changes = if changes > 0 { AFTER + changes - 4 } else { 0 };
        let rows = text::split(self.name, width - 2 * FREE - changes, false);
        let wide = rows.iter().map(|row| text::width(row, false)).max().unwrap_or(0);
        (rows, wide, changes)
    }

    /// Width and height of its plate: as wide as its words, and no wider than `most`.
    pub fn size(&self, most: i32) -> [i32; 2] {
        let (names, wide, changes) = self.names(most);
        let mut wide = wide + changes;
        if !self.words.is_empty() {
            wide = wide.max(text::widest(self.words, most - 2 * FREE));
        }
        let width = (wide + 2 * FREE).min(most);
        [width, height(self.words, width) + (names.len() as i32 - 1) * text::line_height(false)]
    }

    pub fn draw(&self, picture: &mut Picture, place: Place) {
        let [x, y, width, _] = place;
        bare(picture, place);
        let (x, y) = (x + FREE, y + FREE);
        let (names, wide, _) = self.names(width);
        text::first(picture, &names, usize::MAX, [x, y, text::line_height(false)], false, Tone::Night);
        let mut left = x + wide + AFTER;
        for (number, sign, wide) in self.changes() {
            text::line(picture, &number, left, y, false, Tone::Night);
            sign.draw(picture, left + wide - sign.width, y + 4 - sign.height / 2, Paint::default());
            left += wide + 4;
        }
        let below = y + names.len() as i32 * text::line_height(false);
        text::words(picture, self.words, x, below, width - 2 * FREE, Tone::Shade);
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
        let long =
            Told { name: "The panels of the other side", changes: &[(-3, "energy")], ..Told::default() };
        let [wide, high] = long.size(128);
        assert!(wide <= 128 && high == 33 + 2 * text::line_height(false), "{wide} {high}");
    }
}
