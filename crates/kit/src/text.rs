//! Letters in two sizes.

use crate::sprite::{Paint, Sheet, Sprite};
use crate::{Picture, Tone};

/// A letter the file does not have is a blank.
fn letter(character: char, big: bool) -> &'static Sprite {
    let sheet = if big { Sheet::LettersBig } else { Sheet::Letters };
    sheet
        .sprite(character.encode_utf8(&mut [0; 4]))
        .or_else(|| sheet.sprite("space"))
        .expect("the file has a blank")
}

/// Pixels between two letters.
fn gap(big: bool) -> i32 {
    if big { 2 } else { 1 }
}

/// From the capitals of one line to those of the next.
pub fn line_height(big: bool) -> i32 {
    if big { 26 } else { 14 }
}

pub fn width(text: &str, big: bool) -> i32 {
    let all: i32 = text.chars().map(|character| letter(character, big).width + gap(big)).sum();
    (all - gap(big)).max(0)
}

/// One line from `x`. `y` is the top of the capitals: dots and tails reach beyond the line.
pub fn line(picture: &mut Picture, text: &str, x: i32, y: i32, big: bool, tone: Tone) {
    let paint = Paint { ink: Some(tone), ..Paint::default() };
    let above = if big { 4 } else { 2 };
    let mut x = x;
    for character in text.chars() {
        let sprite = letter(character, big);
        sprite.draw(picture, x, y - above, paint);
        x += sprite.width + gap(big);
    }
}

/// One line with its middle at `x`.
pub fn centred(picture: &mut Picture, text: &str, x: i32, y: i32, big: bool, tone: Tone) {
    line(picture, text, x - (width(text, big) + 1) / 2, y, big, tone);
}

/// The text as it is, or where it is wider than `room` as two lines, as even as its words allow.
pub fn broken(text: &str, room: i32, big: bool) -> (&str, Option<&str>) {
    if width(text, big) <= room {
        return (text, None);
    }
    text.match_indices(' ')
        .map(|(at, _)| (&text[..at], &text[at + 1..]))
        .min_by_key(|(first, second)| width(first, big).max(width(second, big)))
        .map_or((text, None), |(first, second)| (first, Some(second)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_that_does_not_exist_is_a_blank() {
        for big in [false, true] {
            assert_eq!(width("a€b", big), width("a b", big));
            let draw = |text| {
                let mut picture = Picture::new(80, 40, Tone::Glacier);
                line(&mut picture, text, 0, 8, big, Tone::Night);
                picture
            };
            assert_eq!(draw("a€b"), draw("a b"));
        }
    }

    #[test]
    fn two_lines_break_between_words() {
        let text = "Hold 60% of the land. Three turns.";
        assert_eq!(broken(text, width(text, false), false), (text, None));
        assert_eq!(broken(text, 150, false), ("Hold 60% of the", Some("land. Three turns.")));
        assert_eq!(broken("Huasca", 10, true), ("Huasca", None));
    }
}
