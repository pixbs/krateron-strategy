//! Letters in two sizes.

use std::sync::LazyLock;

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

/// Whether somebody drew this letter, small and big.
pub fn has(character: char) -> bool {
    let mut room = [0; 4];
    let name = if character == ' ' { "space" } else { character.encode_utf8(&mut room) };
    [Sheet::Letters, Sheet::LettersBig].iter().all(|sheet| sheet.sprite(name).is_some())
}

/// Pixels between two letters.
fn gap(big: bool) -> i32 {
    if big { 2 } else { 1 }
}

/// Letters, what may follow them, and by how many pixels that stands closer. The small size, then the big one.
type Pairs = [Vec<(&'static str, &'static str, i32)>; 2];

static PAIRS: LazyLock<Pairs> = LazyLock::new(|| {
    let mut sizes = include_str!("../sprites/pairs.txt").split("big").map(|size| {
        let words = size.lines().map(|line| line.split(' ').collect::<Vec<_>>());
        words
            .filter_map(|line| match line[..] {
                [before, after, by] => Some((before, after, by.parse().expect("a number of pixels"))),
                _ => None,
            })
            .collect()
    });
    [(); 2].map(|()| sizes.next().expect("two sizes"))
});

/// How many pixels closer than others these two stand.
fn closer(before: char, after: char, big: bool) -> i32 {
    let pair = PAIRS[usize::from(big)].iter().find(|pair| pair.0.contains(before) && pair.1.contains(after));
    pair.map_or(0, |pair| pair.2)
}

/// Each letter and how far from the start of the line it stands.
fn places(text: &str, big: bool) -> impl Iterator<Item = (i32, &'static Sprite)> {
    let (mut x, mut before) = (0, None);
    text.chars().map(move |character| {
        let sprite = letter(character, big);
        let at = x - before.map_or(0, |before| closer(before, character, big));
        (x, before) = (at + sprite.width + gap(big), Some(character));
        (at, sprite)
    })
}

/// From the capitals of one line to those of the next.
pub fn line_height(big: bool) -> i32 {
    if big { 26 } else { 14 }
}

pub fn width(text: &str, big: bool) -> i32 {
    places(text, big).last().map_or(0, |(x, sprite)| x + sprite.width)
}

/// One line from `x`. `y` is the top of the capitals: dots and tails reach beyond the line.
pub fn line(picture: &mut Picture, text: &str, x: i32, y: i32, big: bool, tone: Tone) {
    let paint = Paint { ink: Some(tone), ..Paint::default() };
    let above = if big { 4 } else { 2 };
    for (at, sprite) in places(text, big) {
        sprite.draw(picture, x + at, y - above, paint);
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

/// The rows of a text: broken at blanks where it is wider than `room`, and at every `|`.
pub fn split(text: &str, room: i32, big: bool) -> Vec<&str> {
    let mut rows = Vec::new();
    for part in text.split('|') {
        let (mut from, mut to) = (0, 0);
        for end in part.match_indices(' ').map(|(at, _)| at).chain([part.len()]) {
            if to > from && width(&part[from..end], big) > room {
                rows.push(&part[from..to]);
                from = to + 1;
            }
            to = end;
        }
        rows.push(&part[from..]);
    }
    rows
}

/// How wide the widest row of [`words`] is.
pub fn widest(text: &str, room: i32) -> i32 {
    split(text, room, false).into_iter().map(|row| width(row, false)).max().unwrap_or(0)
}

/// How many rows [`words`] takes.
pub fn rows(text: &str, room: i32) -> i32 {
    split(text, room, false).len() as i32
}

/// A text in small letters, as many rows as it needs. `y` is the top of the first capitals. Gives how many rows it took.
pub fn words(picture: &mut Picture, text: &str, x: i32, y: i32, room: i32, tone: Tone) -> i32 {
    let rows = split(text, room, false);
    first(picture, &rows, usize::MAX, [x, y, line_height(false)], false, tone);
    rows.len() as i32
}

/// The first `letters` of these rows, each where it stands in the whole text. `step`: from one row to the next.
pub fn first(
    picture: &mut Picture,
    rows: &[&str],
    letters: usize,
    [x, y, step]: [i32; 3],
    big: bool,
    tone: Tone,
) {
    let mut left = letters;
    for (row, text) in (0..).zip(rows) {
        let end = text.char_indices().nth(left).map_or(text.len(), |(at, _)| at);
        line(picture, &text[..end], x, y + row * step, big, tone);
        // The blank at the end of the row counts too.
        left = left.saturating_sub(text.chars().count() + 1);
    }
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

    /// Letters of Cyrillic that take the drawing of a Latin one, and those.
    const SHARED: [&str; 2] = ["АВЕЁІЇКМНОРСТХаеёіїорсухЈҮһј", "ABEËIÏKMHOPCTXaeëiïopcyxJYhj"];

    #[test]
    fn no_two_letters_are_the_same_drawing_but_the_shared_ones() {
        let shared: Vec<_> = SHARED[0].chars().zip(SHARED[1].chars()).collect();
        for sheet in [Sheet::Letters, Sheet::LettersBig] {
            let drawn = |sprite: &Sprite| {
                (0..sprite.height)
                    .flat_map(|y| (0..sprite.width).map(move |x| (x, y)))
                    .filter(|&(x, y)| sprite.tone(x, y, Paint::default()).is_some())
                    .collect::<Vec<_>>()
            };
            for (at, one) in sheet.sprites().iter().enumerate() {
                for other in &sheet.sprites()[..at] {
                    let is_shared = shared
                        .iter()
                        .any(|(new, old)| one.name == new.to_string() && other.name == old.to_string());
                    assert_eq!(drawn(one) == drawn(other), is_shared, "{} and {}", other.name, one.name);
                }
            }
        }
    }

    /// The letters beside A to Z and the signs beside ASCII that a language is written with.
    const LANGUAGES: [(&str, &str); 18] = [
        ("German", "äöüßÄÖÜ„“‚‘–…"),
        ("French", "àâæçèéêëîïôœùûüÿÀÂÆÇÈÉÊËÎÏÔŒÙÛÜŸ«»“”’–…"),
        ("Spanish", "áéíñóúüÁÉÍÑÓÚÜ¿¡«»“”‘’–…"),
        ("Portuguese", "àáâãçéêíóôõúÀÁÂÃÇÉÊÍÓÔÕÚ“”‘’–…"),
        ("Italian", "àèéìíîòóùúÀÈÉÌÍÎÒÓÙÚ«»“”’–…"),
        ("Polish", "ąćęłńóśźżĄĆĘŁŃÓŚŹŻ„”«»‚’–…"),
        ("Turkish", "âçğıîöşûüÂÇĞİÎÖŞÛÜ“”‘’–…"),
        ("Indonesian", "éÉ“”‘’–…"),
        ("Ukrainian", "абвгґдеєжзиіїйклмнопрстуфхцчшщьюяАБВГҐДЕЄЖЗИІЇЙКЛМНОПРСТУФХЦЧШЩЬЮЯ’«»„“—"),
        ("Russian", "абвгдеёжзийклмнопрстуфхцчшщъыьэюяАБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ«»„“—"),
        ("Belarusian", "абвгдеёжзійклмнопрстуўфхцчшыьэюяАБВГДЕЁЖЗІЙКЛМНОПРСТУЎФХЦЧШЫЬЭЮЯ’"),
        ("Bulgarian", "абвгдежзийклмнопрстуфхцчшщъьюяАБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЬЮЯ"),
        ("Serbian", "абвгдђежзијклљмнњопрстћуфхцчџшАБВГДЂЕЖЗИЈКЛЉМНЊОПРСТЋУФХЦЧЏШ"),
        ("Bosnian", "абвгдђежзијклљмнњопрстћуфхцчџшАБВГДЂЕЖЗИЈКЛЉМНЊОПРСТЋУФХЦЧЏШ"),
        ("Kazakh", "аәбвгғдеёжзийкқлмнңоөпрстуұүфхһцчшщъыіьэюяАӘБВГҒДЕЁЖЗИЙКҚЛМНҢОӨПРСТУҰҮФХҺЦЧШЩЪЫІЬЭЮЯ"),
        ("Tajik", "абвгғдеёжзийӣкқлмнопрстуӯфхҳчҷшъэюяАБВГҒДЕЁЖЗИЙӢКҚЛМНОПРСТУӮФХҲЧҶШЪЭЮЯ"),
        ("Turkmen", "абвгдеёжҗзийклмнңоөпрстуүфхцчшщъыьэәюяАБВГДЕЁЖҖЗИЙКЛМНҢОӨПРСТУҮФХЦЧШЩЪЫЬЭӘЮЯ"),
        ("Uzbek", "абвгғдеёжзийкқлмнопрстуўфхҳчшъэюяАБВГҒДЕЁЖЗИЙКҚЛМНОПРСТУЎФХҲЧШЪЭЮЯ"),
    ];

    #[test]
    fn each_language_has_all_its_letters() {
        for (language, own) in LANGUAGES {
            for letter in (' '..='~').skip(1).chain(own.chars()) {
                for sheet in [Sheet::Letters, Sheet::LettersBig] {
                    let name = letter.to_string();
                    assert!(sheet.sprite(&name).is_some(), "{language} in {sheet:?}: {letter}");
                }
            }
        }
    }

    #[test]
    fn one_free_row_is_between_a_mark_and_its_letter() {
        let marked = "ÀÁÂÃÄÈÉÊËÌÍÎÏÑÒÓÔÕÖÙÚÛÜàáâãäèéêëìíîïñòóôõöùúûüÿĆćĞğİŃńŚśŸŹźŻżЁёЇїЙйЎўӢӣӮӯ";
        for (sheet, scale) in [(Sheet::Letters, 1), (Sheet::LettersBig, 2)] {
            for letter in marked.chars() {
                let sprite = sheet.sprite(&letter.to_string()).expect("the file has it");
                let ink = |y| (0..sprite.width).any(|x| sprite.tone(x, y, Paint::default()).is_some());
                let mark = (0..sprite.height).skip_while(|&y| !ink(y)).take_while(|&y| ink(y));
                let last = mark.last().expect("a mark");
                assert!(
                    (1..=scale).all(|k| !ink(last + k)) && ink(last + scale + 1),
                    "{letter} in {sheet:?}"
                );
            }
        }
    }

    #[test]
    fn a_number_that_counts_stands_still() {
        for big in [false, true] {
            for figure in '0'..='9' {
                assert_eq!(letter(figure, big).width, letter('0', big).width, "{figure}");
            }
        }
    }

    /// The free pixels of [`gap`] stay between the ink of two letters, to the side and from corner to corner.
    #[test]
    fn no_two_letters_touch() {
        for (sheet, big) in [(Sheet::Letters, false), (Sheet::LettersBig, true)] {
            let ink = |sprite: &Sprite, y| {
                let inked = |&x: &i32| sprite.tone(x, y, Paint::default()).is_some();
                Some(((0..sprite.width).find(inked)?, (0..sprite.width).rev().find(inked)?))
            };
            let letters = sheet.sprites().iter().filter(|sprite| sprite.name != "space");
            let letters: Vec<_> = letters
                .map(|sprite| {
                    let rows: Vec<_> = (0..sprite.height).map(|y| ink(sprite, y)).collect();
                    (sprite, sprite.name.chars().next().expect("a name"), rows)
                })
                .collect();
            for (one, before, left) in &letters {
                for (_, after, right) in &letters {
                    let by = closer(*before, *after, big);
                    assert!(by == 0 || !(before.is_ascii_digit() || after.is_ascii_digit()));
                    for (y, ends) in (0..).zip(left) {
                        let near = (y - gap(big)).max(0)..(y + gap(big) + 1).min(one.height);
                        for begins in near.filter_map(|row| right[row as usize]) {
                            let free =
                                one.width + gap(big) - by + begins.0 - ends.map_or(-9, |ends| ends.1) - 1;
                            assert!(free >= gap(big), "{before}{after}, big {big}, row {y}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_line_grows_with_each_letter() {
        for big in [false, true] {
            for text in ["To war. Far off, Pa.", "Tja, L’île naïve major."] {
                let ends = text.char_indices().map(|(at, _)| width(&text[..at], big));
                let ends: Vec<_> = ends.chain([width(text, big)]).collect();
                assert!(ends.is_sorted_by(|one, next| one < next), "{ends:?}");
            }
        }
    }

    #[test]
    fn two_lines_break_between_words() {
        let text = "Hold 60% of the land. Three turns.";
        assert_eq!(broken(text, width(text, false), false), (text, None));
        assert_eq!(broken(text, 150, false), ("Hold 60% of the", Some("land. Three turns.")));
        assert_eq!(broken("Huasca", 10, true), ("Huasca", None));
    }
    #[test]
    fn words_break_at_blanks_and_bars() {
        let text = "Guards its tile and those|beside it.";
        assert_eq!(split(text, 400, false), ["Guards its tile and those", "beside it."]);
        assert_eq!(split(text, 100, false), ["Guards its tile", "and those", "beside it."]);
        assert_eq!(split("Causeway is open", 10, false), ["Causeway", "is", "open"]);
    }

    #[test]
    fn a_letter_that_comes_stands_where_it_will_stay() {
        let text = "To war. Take his far tile.|Pa.";
        let draw = |letters| {
            let mut picture = Picture::new(100, 60, Tone::Glacier);
            first(&mut picture, &split(text, 100, false), letters, [0, 8, 14], false, Tone::Night);
            picture.tones
        };
        let (all, long) = (draw(usize::MAX), text.chars().count());
        for letters in 0..long {
            let some = draw(letters);
            assert!(
                some.iter().zip(&all).all(|(some, all)| some == all || *some == Tone::Glacier),
                "{letters}"
            );
        }
        assert!(
            draw(long) == all && draw(long - 1) != all && draw(0).iter().all(|tone| *tone == Tone::Glacier)
        );
    }
}
