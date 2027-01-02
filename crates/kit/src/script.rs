//! The characters of Japanese, Korean and Chinese. One character can have another form in each language, so each has a
//! list of its own, `build.rs`. What is not in it is one of our letters.

use std::cell::Cell;
use std::fmt::Write;
use std::sync::{LazyLock, OnceLock};

use crate::packed;
use crate::sprite::{Paint, Sprite, parse};

include!("names.rs");

/// The characters of [`NAMES`] alone: the list of languages needs no others.
static NAMED: [LazyLock<Vec<Sprite>>; 4] = [
    LazyLock::new(|| read(include_str!(concat!(env!("OUT_DIR"), "/name-ja.txt")))),
    LazyLock::new(|| read(include_str!(concat!(env!("OUT_DIR"), "/name-ko.txt")))),
    LazyLock::new(|| read(include_str!(concat!(env!("OUT_DIR"), "/name-zh-Hans.txt")))),
    LazyLock::new(|| read(include_str!(concat!(env!("OUT_DIR"), "/name-zh-Hant.txt")))),
];

/// All characters of a language, packed. In a page these are empty, and [`bring`] brings them.
const FILES: [&[u8]; 4] = [
    include_bytes!(concat!(env!("OUT_DIR"), "/ja.letters")),
    include_bytes!(concat!(env!("OUT_DIR"), "/ko.letters")),
    include_bytes!(concat!(env!("OUT_DIR"), "/zh-Hans.letters")),
    include_bytes!(concat!(env!("OUT_DIR"), "/zh-Hant.letters")),
];

/// The small size, sorted by name. Unpacked and read when the first of them is drawn, or brought.
static SMALL: [OnceLock<Vec<Sprite>>; 4] = [const { OnceLock::new() }; 4];

/// The big size, by itself: many places have the small one alone, and making this takes a moment.
static BIG: [LazyLock<Vec<Sprite>>; 4] = [
    LazyLock::new(|| twice(0)),
    LazyLock::new(|| twice(1)),
    LazyLock::new(|| twice(2)),
    LazyLock::new(|| twice(3)),
];

thread_local! {
    static NOW: Cell<Option<usize>> = const { Cell::new(None) };
}

fn place(language: &str) -> Option<usize> {
    NAMES.iter().position(|(name, _)| *name == language)
}

fn small(at: usize) -> &'static [Sprite] {
    if FILES[at].is_empty() {
        return SMALL[at].get().map_or(&[], Vec::as_slice);
    }
    SMALL[at].get_or_init(|| read(packed::text(FILES[at])))
}

/// The file with the characters of a language, empty if it has none of its own.
pub fn letters(language: &str) -> &'static str {
    place(language).map_or("", |at| packed::text(FILES[at]))
}

/// A page has no characters inside: these are those of a language that came with its words, before it speaks it.
pub fn bring(language: &str, file: &'static str) {
    if let (Some(at), Ok(letters)) = (place(language), parse(file)) {
        // Brought twice it is the same.
        let _ = SMALL[at].set(letters);
    }
}

/// From now on characters have the form of this language. Gives the one before, empty if that had none of its own.
pub fn speak(language: &str) -> &'static str {
    let before = NOW.replace(place(language));
    before.map_or("", |at| NAMES[at].0)
}

/// A character as the language of the game writes it. None: it has none of its own.
pub(crate) fn own(name: &str, big: bool) -> Option<&'static Sprite> {
    let at = NOW.get()?;
    let find = |sprites: &'static [Sprite]| {
        sprites.binary_search_by(|sprite| sprite.name.cmp(name)).ok().map(|at| &sprites[at])
    };
    if big { find(&BIG[at]) } else { find(&NAMED[at]).or_else(|| find(small(at))) }
}

fn read(file: &'static str) -> Vec<Sprite> {
    parse(file).expect("the tests read every file")
}

/// The big size of this language. Each pixel is four, and the step inside a stair is filled, so that a slant holds
/// together.
fn twice(language: usize) -> Vec<Sprite> {
    let mut file = String::new();
    for sprite in small(language) {
        let ink = |x, y| sprite.tone(x, y, Paint::default()).is_some();
        let (width, height) = (2 * sprite.width, 2 * sprite.height);
        writeln!(file, "{} {width} {height}", sprite.name).expect("a text takes all");
        for y in 0..height {
            for x in 0..width {
                let ([at, row], [aside, along]) = ([x / 2, y / 2], [x % 2 * 2 - 1, y % 2 * 2 - 1]);
                let is_stair = ink(at + aside, row) && ink(at, row + along) && !ink(at + aside, row + along);
                let is_inside = is_stair && !ink(at - aside, row) && !ink(at, row - along);
                file.push(if ink(at, row) || is_inside { 'n' } else { '.' });
            }
            file.push('\n');
        }
        file.push('\n');
    }
    parse(file.leak()).expect("made here")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn characters_can_be_found_and_leave_a_pixel_between_two() {
        for (at, (language, _)) in NAMES.iter().enumerate() {
            for (sprites, scale) in [small(at), &BIG[at]].into_iter().zip(1..) {
                assert!(sprites.is_sorted_by_key(|sprite| sprite.name), "{language}");
                let fits = |sprite: &Sprite| [sprite.width, sprite.height] == [11 * scale, 13 * scale];
                assert!(!sprites.is_empty() && sprites.iter().all(fits), "{language}");
            }
        }
    }

    #[test]
    fn each_name_is_there_before_the_language_has_come() {
        for (at, (language, name)) in NAMES.iter().enumerate() {
            let has = |letter: char| NAMED[at].iter().any(|sprite| sprite.name == letter.to_string());
            assert!(name.chars().all(has), "{language}");
        }
    }

    /// Hiragana and katakana that every font draws alike, and the mouth that looks like a ro.
    const ALIKE: &str = "へヘべベぺペロ口";

    #[test]
    fn no_two_characters_of_a_language_are_the_same_drawing() {
        for (at, (language, _)) in NAMES.iter().enumerate() {
            let drawn = |sprite: &Sprite| -> Vec<_> {
                let row = |y| (0..sprite.width).map(move |x| sprite.tone(x, y, Paint::default()).is_some());
                (0..sprite.height).flat_map(row).collect()
            };
            let mut drawn: Vec<_> = small(at).iter().map(|sprite| (drawn(sprite), sprite.name)).collect();
            drawn.sort_unstable();
            for two in drawn.windows(2).filter(|two| two[0].0 == two[1].0) {
                assert!(ALIKE.contains(two[0].1) && ALIKE.contains(two[1].1), "{language}: {two:?}");
            }
        }
    }

    #[test]
    fn each_language_has_its_own_form_of_a_character() {
        let form = |language| {
            speak(language);
            own("直", false).map(std::ptr::from_ref)
        };
        let [japanese, chinese] = ["ja", "zh-Hans"].map(form);
        assert!(japanese.is_some() && chinese.is_some() && japanese != chinese);
        assert_eq!([form("ko"), form("en")], [None, None]);
    }
}
