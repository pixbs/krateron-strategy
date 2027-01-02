//! Letters in two sizes.

use std::cell::RefCell;
use std::sync::LazyLock;

use crate::script::own;
pub use crate::script::{bring, letters, speak};
use crate::sprite::{Paint, Sheet, Sprite};
use crate::{Picture, Tone};

/// A blank where no row breaks: French has it before `:` and `?`.
const FIXED: char = '\u{a0}';

/// A letter the file does not have is a blank.
fn letter(character: char, big: bool) -> &'static Sprite {
    let sheet = if big { Sheet::LettersBig } else { Sheet::Letters };
    let mut room = [0; 4];
    let name = if character == FIXED { " " } else { character.encode_utf8(&mut room) };
    own(name, big)
        .or_else(|| sheet.sprite(name))
        .or_else(|| sheet.sprite("space"))
        .expect("the file has a blank")
}

/// Whether somebody drew this letter, small and big, for the language that is spoken now.
pub fn has(character: char) -> bool {
    let mut room = [0; 4];
    let name = if [' ', FIXED].contains(&character) { "space" } else { character.encode_utf8(&mut room) };
    own(name, false).is_some()
        || [Sheet::Letters, Sheet::LettersBig].iter().all(|sheet| sheet.sprite(name).is_some())
}

/// Rows of a large letter over its capitals, and from one row of them to the next.
const ABOVE: i32 = 4;
const STEP: i32 = 23;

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

/// Where a long word may break. Unseen in a row, a hyphen at its end, but not in Chinese, Japanese and Korean.
pub const BREAK: char = '~';

/// Each letter and how far from the start of the line it stands.
fn places(text: &str, big: bool) -> impl Iterator<Item = (i32, &'static Sprite)> {
    let (mut x, mut before) = (0, None);
    let has_hyphen = |word: &str| !word.ends_with(|last| has_no_blanks(last) || is_korean(last));
    let hyphen = text.strip_suffix(BREAK).filter(|word| has_hyphen(word)).map(|_| '-');
    text.chars().filter(|character| *character != BREAK).chain(hyphen).map(move |character| {
        let sprite = letter(character, big);
        let at = x - before.map_or(0, |before| closer(before, character, big));
        (x, before) = (at + sprite.width + gap(big), Some(character));
        (at, sprite)
    })
}

/// Where the ink of a line of large letters ends in each column below its capitals, and where its marks begin above
/// them.
fn edges(text: &str, marks: bool) -> Vec<Option<i32>> {
    let mut edges = vec![None; width(text, true).max(0) as usize];
    for (at, sprite) in places(text, true) {
        for x in 0..sprite.width {
            let ink = |y: &i32| sprite.tone(x, *y, Paint::default()).is_some();
            let edge = if marks { (0..ABOVE).find(ink) } else { (0..sprite.height).rev().find(ink) };
            if let Some(column) = usize::try_from(at + x).ok().and_then(|x| edges.get_mut(x)) {
                *column = edge.map(|y| y - ABOVE).or(*column);
            }
        }
    }
    edges
}

/// From one row of these large letters to the next: farther where a mark would touch a tail above it.
pub fn step(rows: &[impl AsRef<str>]) -> i32 {
    let needs = |two: &[_]| {
        let [above, below] = two else { return STEP };
        let (tails, marks) = (edges(AsRef::as_ref(above), false), edges(AsRef::as_ref(below), true));
        let near = |x: usize| tails.iter().take(x + 3).skip(x.saturating_sub(2)).flatten().max();
        let free = marks.iter().enumerate().filter_map(|(x, mark)| Some(near(x)? + 3 - (*mark)?));
        free.max().unwrap_or(STEP).max(STEP)
    };
    rows.windows(2).map(needs).max().unwrap_or(STEP)
}

/// From the capitals of one line to those of the next.
pub fn line_height(big: bool) -> i32 {
    if big { 26 } else { 14 }
}

pub fn width(text: &str, big: bool) -> i32 {
    places(text, big).last().map_or(0, |(x, sprite)| x + sprite.width)
}

/// A line of letters: its text, and its left, top, width and height.
pub type Written = (String, [i32; 4]);

thread_local! {
    static WRITTEN: RefCell<Option<Vec<Written>>> = const { RefCell::new(None) };
}

/// All lines that are written while this is drawn: a test asks whether they have room.
pub fn written(draw: impl FnOnce()) -> Vec<Written> {
    WRITTEN.set(Some(Vec::new()));
    draw();
    WRITTEN.take().unwrap_or_default()
}

/// One line from `x`. `y` is the top of the capitals: dots and tails reach beyond the line.
pub fn line(picture: &mut Picture, text: &str, x: i32, y: i32, big: bool, tone: Tone) {
    WRITTEN.with_borrow_mut(|written| {
        if let Some(written) = written.as_mut().filter(|_| !text.is_empty()) {
            written.push((text.to_owned(), [x, y, width(text, big), if big { 18 } else { 9 }]));
        }
    });
    let paint = Paint { ink: Some(tone), ..Paint::default() };
    let above = if big { ABOVE } else { 2 };
    for (at, sprite) in places(text, big) {
        sprite.draw(picture, x + at, y - above, paint);
    }
}

/// One line with its middle at `x`.
pub fn centred(picture: &mut Picture, text: &str, x: i32, y: i32, big: bool, tone: Tone) {
    line(picture, text, x - (width(text, big) + 1) / 2, y, big, tone);
}

/// What no row starts with in Japanese and Chinese, and what none ends with.
const NOT_FIRST: &str = "、。，．・：；！？」』）】〉》ー〜～…‥—–·々ゝゞヽヾぁぃぅぇぉっゃゅょゎゕゖァィゥェォッャュョヮヵヶ,.:;!?)”’%";
const NOT_LAST: &str = "「『（【〈《(“‘";

/// Kana, Chinese characters, and the signs between them: scripts without blanks.
fn has_no_blanks(character: char) -> bool {
    matches!(character, '\u{3001}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{ff01}'..='\u{ff5e}')
}

fn is_korean(character: char) -> bool {
    matches!(character, '가'..='힣')
}

/// One character of a script without blanks, and the signs behind it.
fn is_single(row: &str) -> bool {
    row.chars().all(has_no_blanks)
        && row.chars().filter(|character| !NOT_FIRST.contains(*character)).count() == 1
}

/// Where a row can end, and where the next one then starts. A Korean word breaks only if it is wider than `room`,
/// and so does each part of a text without blanks that says itself where it breaks.
fn breaks(text: &str, room: i32, big: bool) -> impl Iterator<Item = (usize, usize)> {
    let is_long = move |at| {
        let from = text[..at].rfind([' ', BREAK]).map_or(0, |before| before + 1);
        let to = text[at..].find([' ', BREAK]).map_or(text.len(), |after| at + after);
        width(&text[from..to], big) > room
    };
    let mut before = ' ';
    text.char_indices().filter_map(move |(at, character)| {
        let before = std::mem::replace(&mut before, character);
        match character {
            ' ' => Some((at, at + 1)),
            BREAK => Some((at + 1, at + 1)),
            _ if [' ', FIXED, BREAK].contains(&before) || character == FIXED => None,
            // A number stays with what it counts.
            _ if before.is_ascii_digit() && has_no_blanks(character) => None,
            _ if has_no_blanks(before) || has_no_blanks(character) => {
                let fits = !NOT_LAST.contains(before) && !NOT_FIRST.contains(character);
                (fits && (!text.contains(BREAK) || is_long(at))).then_some((at, at))
            }
            _ => (is_korean(before) && is_korean(character) && is_long(at)).then_some((at, at)),
        }
    })
}

/// The text as it is, or where it is wider than `room` as two lines, as even as its words allow.
pub fn broken(text: &str, room: i32, big: bool) -> (&str, Option<&str>) {
    if width(text, big) <= room {
        return (text, None);
    }
    breaks(text, room, big)
        .map(|(end, next)| (&text[..end], &text[next..]))
        .min_by_key(|(first, second)| width(first, big).max(width(second, big)))
        .map_or((text, None), |(first, second)| (first, Some(second)))
}

/// The word of a key: as it is, or where it is wider than `room` in two rows. A row ends only between two words, never
/// inside one, so a word without a blank stays whole, however wide it is.
pub fn whole(text: &str, room: i32) -> (&str, Option<&str>) {
    if width(text, false) <= room {
        return (text, None);
    }
    let halves = text.match_indices(' ').map(|(at, _)| (&text[..at], &text[at + 1..]));
    halves
        .min_by_key(|(first, second)| width(first, false).max(width(second, false)))
        .map_or((text, None), |(first, second)| (first, Some(second)))
}

/// The rows of a text: broken where [`breaks`] allows it and it is wider than `room`, and at every `|`.
pub fn split(text: &str, room: i32, big: bool) -> Vec<&str> {
    let mut rows = Vec::new();
    for part in text.split('|') {
        let (mut from, mut last, mut above) = (0, None, None);
        for (end, next) in breaks(part, room, big).chain([(part.len(), part.len())]) {
            if let Some((end_before, next_before)) = last
                && width(&part[from..end], big) > room
            {
                rows.push(&part[from..end_before]);
                above = Some(from);
                from = next_before;
            }
            last = Some((end, next));
        }
        // A single character in the last row takes one more from the row above.
        if let Some(above) = above.filter(|_| is_single(&part[from..])) {
            let earlier = breaks(part, room, big).filter(|(_, next)| (above + 1..from).contains(next));
            if let Some((end, next)) = earlier.last() {
                *rows.last_mut().expect("the row above") = &part[above..end];
                from = next;
            }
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

/// The first `letters` of these rows of [`split`], each where it stands in the whole text. `step`: from one row to the next.
pub fn first(
    picture: &mut Picture,
    rows: &[&str],
    letters: usize,
    [x, y, step]: [i32; 3],
    big: bool,
    tone: Tone,
) {
    let mut left = letters;
    for (row, text) in rows.iter().enumerate() {
        let end = text.char_indices().nth(left).map_or(text.len(), |(at, _)| at);
        // A hyphen comes only with the end of its row.
        let there = if end < text.len() { text[..end].trim_end_matches(BREAK) } else { text };
        line(picture, there, x, y + row as i32 * step, big, tone);
        // The blank between two rows counts too, where there is one.
        let start = |row: &str| row.as_ptr() as usize;
        let blank = rows.get(row + 1).map_or(0, |next| start(next) - start(text) - text.len());
        left = left.saturating_sub(text.chars().count() + blank);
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
    fn a_long_word_breaks_where_its_language_says() {
        let text = "Die Vertei~digungs~türme halten";
        assert_eq!(width("Vertei~digung", false), width("Verteidigung", false));
        assert_eq!(width("Vertei~", false), width("Vertei-", false));
        assert_eq!(split(text, 400, false), [text]);
        assert_eq!(split(text, 110, false), ["Die Vertei~digungs~", "türme halten"]);
        assert_eq!(split(text, 60, false), ["Die", "Vertei~", "digungs~", "türme", "halten"]);
        assert_eq!(broken("Solar~felder", 50, false), ("Solar~", Some("felder")));
        // On a key a row ends only between two words.
        assert_eq!(whole("Einstellungen", 50), ("Einstellungen", None));
        assert_eq!(whole("Hoher Turm", 50), ("Hoher", Some("Turm")));
        assert_eq!(whole("もう一度最初から", 50), ("もう一度最初から", None));
    }

    /// The rows of a text, with room for `first`.
    fn after<'a>(first: &str, text: &'a str) -> Vec<&'a str> {
        split(text, width(first, false), false)
    }

    #[test]
    fn japanese_breaks_between_any_two_characters() {
        assert_eq!(after("敵の基地", "敵の基地を取れ"), ["敵の基地", "を取れ"]);
        assert_eq!(broken("静かな惑星", width("静かな惑", false), false), ("静か", Some("な惑星")));
    }

    #[test]
    fn no_single_character_is_left_for_the_last_row() {
        assert_eq!(after("敌人的基地", "敌人的基地了。"), ["敌人的基", "地了。"]);
        assert_eq!(after("敵の基地を", "敵の基地をと"), ["敵の基地", "をと"]);
        assert_eq!(after("土地の60マ", "土地の60マス"), ["土地の", "60マス"]);
        assert_eq!(after("敵の", "敵の地"), ["敵", "の地"]);
        assert_eq!(after("적의 기지", "적의 기지 땅"), ["적의 기지", "땅"]);
    }

    #[test]
    fn no_japanese_row_starts_with_what_belongs_to_the_one_before() {
        for sign in "、。」！？ー…ゃっョ".chars() {
            let text = format!("敵の基地{sign}取れ");
            assert_eq!(after("敵の基地", &text)[0], "敵の基", "{sign}");
        }
        assert_eq!(after("敵の基地", "敵の基地！？」取れ"), ["敵の基", "地！？」", "取れ"]);
    }

    #[test]
    fn no_japanese_row_ends_with_an_opening_bracket() {
        assert_eq!(after("敵の基「", "敵の基「地」"), ["敵の基", "「地」"]);
        assert_eq!(after("敵の「『", "敵の「『地』」"), ["敵の", "「『地』」"]);
    }

    #[test]
    fn chinese_breaks_as_japanese_does() {
        assert_eq!(after("敌人的基", "敌人的基地在这"), ["敌人的基", "地在这"]);
        for sign in "，。！？、：；」》）”…·".chars() {
            let text = format!("敌人的基{sign}在这");
            assert_eq!(after("敌人的基", &text)[0], "敌人的", "{sign}");
        }
        for sign in "「《（“".chars() {
            let text = format!("敌人的{sign}基地");
            assert_eq!(after(&format!("敌人的{sign}"), &text), ["敌人的", &format!("{sign}基地")]);
        }
    }

    #[test]
    fn a_text_without_blanks_breaks_first_where_it_says_and_without_a_hyphen() {
        for (text, rows) in [("ハイ~タワー", ["ハイ~", "タワー"]), ("태양~광발전", ["태양~", "광발전"])]
        {
            let room = width(rows[1], false) + 6;
            assert_eq!(split(text, room, false), rows);
            assert_eq!(broken(text, room, false), (rows[0], Some(rows[1])));
            assert_eq!(width(rows[0], false), width(rows[0].trim_end_matches(BREAK), false));
        }
        assert_eq!(after("タワ", "ハイ~タワー"), ["ハイ~", "タ", "ワー"]);
    }

    #[test]
    fn a_latin_word_or_a_number_in_japanese_stays_whole() {
        assert_eq!(after("土地の6", "土地の60%"), ["土地の", "60%"]);
        assert_eq!(after("土地の60", "土地の60マス"), ["土地の", "60マス"]);
        assert_eq!(after("私はHoo", "私はHood"), ["私は", "Hood"]);
        assert_eq!(after("敵の基地", "敵の Hood だ"), ["敵の", "Hood", "だ"]);
        assert_eq!(after("星は3\u{a0}", "星は3\u{a0}つ"), ["星は", "3\u{a0}つ"]);
    }

    #[test]
    fn korean_breaks_at_blanks_and_in_a_word_only_if_it_has_to() {
        assert_eq!(after("적의 기지", "적의 기지를 점령하라"), ["적의", "기지를", "점령하라"]);
        assert_eq!(after("점령하", "적 점령하라"), ["적 점", "령하라"]);
        assert_eq!(broken("고요한 행성", width("고요한 행", false), false), ("고요한", Some("행성")));
        assert_eq!(broken("태양광발전", width("태양광", false), false), ("태양", Some("광발전")));
    }

    #[test]
    fn a_mark_stays_away_from_the_tail_above_it() {
        assert_eq!(step(&["Again", "The yard"]), STEP);
        assert_eq!(step(&["gggg", "ÉÉÉÉ"]), 28);
        assert_eq!(step(&["oooo", "ÉÉÉÉ"]), 24);
        assert_eq!(step(&["gggg", "Again"]), STEP);
    }

    #[test]
    fn a_letter_that_comes_stands_where_it_will_stay() {
        for text in
            ["To war. Take his far tile.|Pa.", "Die far~tile~warTake far~tile", "敵To敵は敵war敵のTake敵Pa"]
        {
            comes(text);
        }
    }

    fn comes(text: &str) {
        let draw = |letters| {
            let mut picture = Picture::new(100, 60, Tone::Glacier);
            first(&mut picture, &split(text, 60, false), letters, [0, 8, 14], false, Tone::Night);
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
