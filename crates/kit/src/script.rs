//! The characters of Japanese, Korean and Chinese. One character can have another form in each language, so each has a
//! list of its own, `build.rs`. What is not in it is one of our letters.

use std::cell::Cell;
use std::fmt::Write;
use std::sync::LazyLock;

use crate::sprite::{Paint, Sprite, parse};

/// The small size, sorted by name. Read when the first of them is drawn.
static OWN: [(&str, LazyLock<Vec<Sprite>>); 4] = [
    ("ja", LazyLock::new(|| read(include_str!(concat!(env!("OUT_DIR"), "/letters-ja.txt"))))),
    ("ko", LazyLock::new(|| read(include_str!(concat!(env!("OUT_DIR"), "/letters-ko.txt"))))),
    ("zh-Hans", LazyLock::new(|| read(include_str!(concat!(env!("OUT_DIR"), "/letters-zh-Hans.txt"))))),
    ("zh-Hant", LazyLock::new(|| read(include_str!(concat!(env!("OUT_DIR"), "/letters-zh-Hant.txt"))))),
];

/// The big size, by itself: the list of languages has the small one of all, and making this takes a moment.
static BIG: [LazyLock<Vec<Sprite>>; 4] = [
    LazyLock::new(|| twice(0)),
    LazyLock::new(|| twice(1)),
    LazyLock::new(|| twice(2)),
    LazyLock::new(|| twice(3)),
];

thread_local! {
    static NOW: Cell<Option<usize>> = const { Cell::new(None) };
}

/// From now on characters have the form of this language. Gives the one before, empty if that had none of its own.
pub fn speak(language: &str) -> &'static str {
    let before = NOW.replace(OWN.iter().position(|(name, _)| *name == language));
    before.map_or("", |at| OWN[at].0)
}

/// A character as the language of the game writes it. None: it has none of its own.
pub(crate) fn own(name: &str, big: bool) -> Option<&'static Sprite> {
    let at = NOW.get()?;
    let sprites = if big { &BIG[at] } else { &OWN[at].1 };
    sprites.binary_search_by(|sprite| sprite.name.cmp(name)).ok().map(|at| &sprites[at])
}

fn read(file: &'static str) -> Vec<Sprite> {
    parse(file).expect("the tests read every file")
}

/// The big size of this language. Each pixel is four, and the step inside a stair is filled, so that a slant holds
/// together.
fn twice(language: usize) -> Vec<Sprite> {
    let mut file = String::new();
    for sprite in OWN[language].1.iter() {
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
        for ((language, small), big) in OWN.iter().zip(&BIG) {
            for (sprites, scale) in [small, big].into_iter().zip(1..) {
                assert!(sprites.is_sorted_by_key(|sprite| sprite.name), "{language}");
                let fits = |sprite: &Sprite| [sprite.width, sprite.height] == [11 * scale, 13 * scale];
                assert!(!sprites.is_empty() && sprites.iter().all(fits), "{language}");
            }
        }
    }

    /// Hiragana and katakana that every font draws alike.
    const ALIKE: &str = "へヘべベぺペ";

    #[test]
    fn no_two_characters_of_a_language_are_the_same_drawing() {
        for (language, small) in &OWN {
            let drawn = |sprite: &Sprite| -> Vec<_> {
                let row = |y| (0..sprite.width).map(move |x| sprite.tone(x, y, Paint::default()).is_some());
                (0..sprite.height).flat_map(row).collect()
            };
            let mut drawn: Vec<_> = small.iter().map(|sprite| (drawn(sprite), sprite.name)).collect();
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
