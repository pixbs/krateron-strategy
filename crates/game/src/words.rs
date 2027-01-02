//! All words a player sees or hears: `docs/words.md`. They stand in `words/en.txt`, one file for each language,
//! and those of the stories in `words/en`, one for each galaxy.

mod long;
pub mod proof;
mod read;

use std::cell::Cell;
use std::sync::{LazyLock, OnceLock};

use kit::text;

/// The words with this name, in the language of the game. What the text needs is given with its place:
/// `word!("key.end")`, `word!("lost.units", units = 3)`. A name that no file has, or a place that is not given,
/// does not build.
macro_rules! word {
    ($name:literal) => {
        $crate::words::plain(const { $crate::words::find($name, &[]) })
    };
    ($name:literal, $($place:ident = $value:expr),+) => {
        $crate::words::filled(
            const { $crate::words::find($name, &[$(stringify!($place)),+]) },
            &[$((stringify!($place), $value.into())),+],
        )
    };
}

/// A word that is put into the place of another text: `named!("side.blue")`. A language can have a line of its own
/// for each, `side=blue`.
macro_rules! named {
    ($name:literal) => {
        $crate::words::Named::new($name, word!($name))
    };
}

pub(crate) use {named, word};

/// All names in order, each with the places that a language asks for.
const NAMES: &[(&str, &[&str])] = include!(concat!(env!("OUT_DIR"), "/names.rs"));

const fn same(one: &str, other: &str) -> bool {
    let (one, other) = (one.as_bytes(), other.as_bytes());
    let mut at = 0;
    while at < one.len() && at < other.len() && one[at] == other[at] {
        at += 1;
    }
    at == one.len() && at == other.len()
}

/// Where a name stands in [`NAMES`]. For [`word!`], while the game is built.
pub(crate) const fn find(name: &str, given: &[&str]) -> usize {
    let mut at = 0;
    while at < NAMES.len() && !same(NAMES[at].0, name) {
        at += 1;
    }
    assert!(at < NAMES.len(), "words/en.txt has no line with this name");
    let (mut place, places) = (0, NAMES[at].1);
    while place < places.len() {
        let mut one = 0;
        while one < given.len() && !same(given[one], places[place]) {
            one += 1;
        }
        assert!(one < given.len(), "this text has a place that is not given here");
        place += 1;
    }
    at
}

/// Where a name stands that only the running game knows.
fn place(name: &str) -> Option<usize> {
    NAMES.binary_search_by_key(&name, |(name, _)| name).ok()
}

/// A word with the end of its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Named {
    case: &'static str,
    pub text: &'static str,
}

impl Named {
    pub fn new(name: &'static str, text: &'static str) -> Self {
        Self { case: name.rsplit('.').next().unwrap_or(name), text }
    }
}

/// What comes into a place.
pub(crate) enum Value {
    Number(i64),
    Text(String),
    Named(Named),
}

impl Value {
    fn is(&self, case: &str, language: &str) -> bool {
        match self {
            Self::Number(number) => {
                case.parse() == Ok(*number) || read::form(language, number.unsigned_abs()) == case
            }
            Self::Text(_) => false,
            Self::Named(named) => named.case == case,
        }
    }
}

macro_rules! numbers {
    ($($kind:ty),+) => {
        $(impl From<$kind> for Value {
            fn from(number: $kind) -> Self {
                Self::Number(number as i64)
            }
        })+
    };
}

numbers!(u8, u32, i32, usize);

impl From<String> for Value {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::Text(text.into())
    }
}

impl From<Named> for Value {
    fn from(named: Named) -> Self {
        Self::Named(named)
    }
}

/// One language.
pub(crate) struct Words {
    language: &'static str,
    /// For each of [`NAMES`] its lines. None: the language has no words for it yet.
    lines: Vec<Vec<read::Line<'static>>>,
}

/// Each language and its files. In a page only English has some, the others come by [`bring`]. Whoever adds one names it
/// on both phones too, a test asks for it.
const LANGUAGES: &[(&str, &[(&str, &str)])] = include!(concat!(env!("OUT_DIR"), "/languages.rs"));

/// What each of [`LANGUAGES`] calls itself: `language.name` of its file.
const OWN: &[&str] = include!(concat!(env!("OUT_DIR"), "/own.rs"));

static ALL: [OnceLock<Words>; LANGUAGES.len()] = [const { OnceLock::new() }; LANGUAGES.len()];

fn number(language: &str) -> Option<usize> {
    LANGUAGES.iter().position(|(name, _)| *name == language)
}

/// A language is read when somebody first wants it. None: its words are not here.
fn read(language: &str) -> Option<&'static Words> {
    let at = number(language)?;
    let (language, files) = LANGUAGES[at];
    if files.is_empty() {
        return ALL[at].get();
    }
    Some(ALL[at].get_or_init(|| Words::new(language, files.iter().map(|(_, text)| *text))))
}

/// Ends the words in what [`pack`] makes, behind it come the characters.
const END: char = '\u{c}';

/// A language in one text, for a page: its two letters, all its words, its characters.
pub fn pack(language: &str) -> String {
    let files = number(language).map_or(&[][..], |at| LANGUAGES[at].1);
    let words: String = files.iter().map(|(_, text)| read::bare(text)).collect();
    format!("{language}\n{words}{END}{}", text::letters(language))
}

/// Takes what [`pack`] made. None: nothing more than the name of a language came, or nobody waits for it. Else whether
/// the game speaks it now.
pub(crate) fn bring(pack: String) -> Option<bool> {
    let pack: &'static str = Box::leak(pack.into_boxed_str());
    let (language, rest) = pack.split_once('\n').unwrap_or((pack, ""));
    if let Some((words, letters)) = rest.split_once(END).filter(|(words, _)| read::read(words).is_ok()) {
        let at = number(language)?;
        text::bring(language, letters);
        ALL[at].get_or_init(|| Words::new(LANGUAGES[at].0, [words]));
    }
    let waits = LACKS.get().filter(|lacks| *lacks == language)?;
    choose(waits);
    Some(LACKS.take().is_none())
}

/// The language that the game would speak, if its words were here: the page has to bring them.
pub fn lacks() -> Option<&'static str> {
    LACKS.get()
}

fn english() -> &'static Words {
    read("en").expect("the build has read it")
}

impl Words {
    fn new(language: &'static str, files: impl IntoIterator<Item = &'static str>) -> Self {
        let mut lines: Vec<Vec<_>> = NAMES.iter().map(|_| Vec::new()).collect();
        for file in files {
            let read = read::read(file).unwrap_or_else(|(line, why)| panic!("{language}, {line}: {why}"));
            for (_, line) in read {
                // A line that is left over is told by the proof.
                if let Some(at) = place(line.name) {
                    lines[at].push(line);
                }
            }
        }
        Self { language, lines }
    }

    /// The line with the most cases that hold, the first of them. Else the English one.
    fn text(&self, at: usize, given: &[(&str, Value)]) -> &'static str {
        let holds = |line: &&read::Line| {
            let is = |(place, case): &(&str, &str)| {
                given.iter().any(|(name, value)| name == place && value.is(case, self.language))
            };
            line.cases.iter().all(is)
        };
        let lines = self.lines[at].iter().rev().filter(holds);
        lines.max_by_key(|line| line.cases.len()).map_or_else(|| english().text(at, given), |line| line.text)
    }

    fn filled(&self, at: usize, given: &[(&str, Value)]) -> String {
        let mut parts = self.text(at, given).split(['{', '}']);
        let mut text = parts.next().unwrap_or_default().to_owned();
        while let (Some(place), Some(after)) = (parts.next(), parts.next()) {
            match given.iter().find(|(name, _)| *name == place) {
                Some((_, Value::Number(number))) => text += &number.to_string(),
                Some((_, Value::Text(value))) => text += value,
                Some((_, Value::Named(named))) => text += named.text,
                None => {}
            }
            text += after;
        }
        text
    }
}

thread_local! {
    /// The language of the game. None: English, as nobody has chosen one.
    static NOW: Cell<Option<&'static Words>> = const { Cell::new(None) };
    /// The one that the system asks for: [`speak`].
    static SYSTEM: Cell<&'static str> = const { Cell::new("en") };
    /// [`lacks`].
    static LACKS: Cell<Option<&'static str>> = const { Cell::new(None) };
    /// It wins over what the player has chosen: [`speak_only`].
    static ONLY: Cell<bool> = const { Cell::new(false) };
}

/// Without its words the language before stays.
fn choose(language: &'static str) {
    let words = read(language);
    LACKS.set(words.is_none().then_some(language));
    if words.is_some() {
        take_words(words);
    }
}

/// The letters have the form of the same language.
fn take_words(words: Option<&'static Words>) {
    NOW.set(words);
    text::speak(now().language);
}

fn now() -> &'static Words {
    NOW.get().unwrap_or_else(english)
}

/// The name of its file for a language of the system: `uk-UA` is `uk`. Chinese has two scripts, Taiwan, Hong Kong and
/// Macau write the traditional one.
fn known(wanted: &str) -> String {
    let wanted = wanted.trim().to_ascii_lowercase();
    let parts: Vec<&str> = wanted.split(['-', '_']).collect();
    let has = |names: &[&str]| parts.iter().any(|part| names.contains(part));
    match parts[0] {
        "zh" if has(&["hant"]) || !has(&["hans"]) && has(&["tw", "hk", "mo"]) => "zh-Hant".into(),
        "zh" => "zh-Hans".into(),
        other => other.into(),
    }
}

/// The languages of the system. Takes the first that the game has, else English: `uk-UA,de`. What the player has chosen
/// wins over it, as soon as his save is read. A game that runs already is told by [`crate::Game::speak`].
pub fn speak(wanted: &str) {
    let at = wanted.split(',').find_map(|one| number(&known(one)));
    let language = at.map_or("en", |at| LANGUAGES[at].0);
    SYSTEM.set(language);
    ONLY.set(false);
    choose(language);
}

/// The same, to look at one, whatever the save says: `?lang=`. Until the player chooses another one.
pub fn speak_only(wanted: &str) {
    speak(wanted);
    ONLY.set(true);
}

/// What the save says. None: that of the system.
pub(crate) fn kept(language: Option<&'static str>) {
    if !ONLY.get() {
        choose(language.unwrap_or(SYSTEM.get()));
    }
}

/// The player has chosen it. None: that of the system.
pub(crate) fn take(language: Option<&'static str>) {
    ONLY.set(false);
    kept(language);
}

/// The language that is spoken now, and that of the system.
pub(crate) fn spoken() -> &'static str {
    now().language
}

pub(crate) fn system() -> &'static str {
    SYSTEM.get()
}

/// All languages of the game, each with its two letters.
pub fn languages() -> impl Iterator<Item = &'static str> {
    LANGUAGES.iter().map(|(name, _)| *name)
}

/// All languages, each with what it calls itself, in its own letters, and in the order of these names: Latin letters,
/// Cyrillic, then `ja ko zh-Hans zh-Hant`.
pub(crate) fn own() -> impl Iterator<Item = (&'static str, &'static str)> {
    static SORTED: LazyLock<Vec<(&str, &str)>> = LazyLock::new(|| {
        let mut own: Vec<_> = languages().zip(OWN.iter().copied()).collect();
        let is_wide = |own: &str| own.chars().any(|character| character >= '\u{2e80}');
        own.sort_by_key(|(language, own)| if is_wide(own) { (true, *language) } else { (false, *own) });
        own
    });
    SORTED.iter().copied()
}

/// What a page or a screen reader says of the game itself: its language, its name, and what it is.
pub fn about() -> [&'static str; 3] {
    [now().language, word!("page.name"), word!("page.text")]
}

/// The made-up language that is a third wider than English, for looks and tests. No player ever sees it.
pub fn speak_long() {
    static LONG: LazyLock<Words> = LazyLock::new(|| {
        let file = long::long(include_str!("../words/en.txt"));
        let file: &str = Box::leak(file.into_boxed_str());
        Words::new("long", [file])
    });
    take_words(Some(&LONG));
}

/// A test of the layout: in English, and in the language that is a third wider.
#[cfg(test)]
pub(crate) fn in_widest(test: impl Fn()) {
    test();
    speak_long();
    test();
    speak("");
}

/// The same in all languages of the game too. For quick ones, and at the end of a milestone.
#[cfg(test)]
pub(crate) fn in_each(test: impl Fn()) {
    // A fault in one language does not hide those of the next.
    let holds = |test: &dyn Fn()| std::panic::catch_unwind(std::panic::AssertUnwindSafe(test)).is_ok();
    let mut faults = if holds(&|| in_widest(&test)) { Vec::new() } else { vec!["en"] };
    for language in languages().filter(|language| *language != "en") {
        println!("in {language}");
        speak(language);
        if !holds(&test) {
            faults.push(language);
        }
    }
    speak("");
    assert!(faults.is_empty(), "not in {faults:?}");
}

/// For [`word!`].
pub(crate) fn plain(at: usize) -> &'static str {
    now().text(at, &[])
}

/// For [`word!`].
pub(crate) fn filled(at: usize, given: &[(&str, Value)]) -> String {
    now().filled(at, given)
}

/// The words with a name that only the running game knows: those of the story. None: there are none.
pub(crate) fn seen(name: &str) -> Option<&'static str> {
    place(name).map(plain)
}

/// The same, with places.
pub(crate) fn told(name: &str, given: &[(&str, Value)]) -> Option<String> {
    place(name).map(|at| filled(at, given))
}

#[cfg(test)]
pub(crate) fn names() -> impl Iterator<Item = &'static str> {
    NAMES.iter().map(|(name, _)| *name)
}

/// Yours, can move, goes dark.
pub(crate) fn commas(parts: &[impl AsRef<str>]) -> String {
    joined(parts.iter().map(AsRef::as_ref), |text, next| word!("list.commas", text = text, next = next))
}

/// 1 unit, 12 tiles and 1 base.
pub(crate) fn list(parts: &[impl AsRef<str>]) -> String {
    match parts {
        [first @ .., last] if !first.is_empty() => {
            word!("list.last", list = commas(first), last = last.as_ref())
        }
        _ => commas(parts),
    }
}

/// Sentences on a plate, one behind the other.
pub(crate) fn sentences<const N: usize>(all: [&str; N]) -> String {
    joined(all, |text, next| word!("list.sentences", text = text, next = next))
}

/// The rows of a card or a name as one: `|` is where they break.
pub(crate) fn whole(text: &str) -> String {
    joined(text.split('|'), |text, next| word!("list.rows", text = text, next = next))
}

/// What only a screen reader says, one after the other: these have no full stop.
pub(crate) fn said<'a>(all: impl IntoIterator<Item = &'a String>) -> String {
    joined(all.into_iter().map(String::as_str), |text, next| word!("list.said", text = text, next = next))
}

/// An empty part is left out.
fn joined<'a>(parts: impl IntoIterator<Item = &'a str>, two: impl Fn(String, &str) -> String) -> String {
    let mut parts = parts.into_iter().filter(|part| !part.is_empty());
    let first = parts.next().unwrap_or_default().to_owned();
    parts.fold(first, two)
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNITS: usize = find("lost.units", &["units"]);

    fn counts(language: &'static str, file: &'static str) -> String {
        let words = Words::new(language, [file]);
        let count = |units: i32| words.filled(UNITS, &[("units", units.into())]);
        [0, 1, 2, 5, 11, 21, 22, 100].map(count).join(" ")
    }

    #[test]
    fn each_language_counts_by_its_rules() {
        const ONE: &str = "lost.units units=one: {units}a\nlost.units: {units}c";
        const FEW: &str =
            "lost.units units=one: {units}a\nlost.units units=few: {units}b\nlost.units: {units}c";
        for (language, file, says) in [
            ("pl", FEW, "0c 1a 2b 5c 11c 21c 22b 100c"),
            ("uk", FEW, "0c 1a 2b 5c 11c 21a 22b 100c"),
            ("ru", FEW, "0c 1a 2b 5c 11c 21a 22b 100c"),
            ("fr", ONE, "0a 1a 2c 5c 11c 21c 22c 100c"),
            ("en", ONE, "0c 1a 2c 5c 11c 21c 22c 100c"),
            ("ja", "lost.units: {units}c", "0c 1c 2c 5c 11c 21c 22c 100c"),
            ("zh-Hant", "lost.units: {units}c", "0c 1c 2c 5c 11c 21c 22c 100c"),
        ] {
            assert_eq!(counts(language, file), says, "{language}");
            let lines = read::read(file).unwrap();
            assert_eq!(read::check(language, &lines, &[("lost.units", &["units"])]), [], "{language}");
        }
    }

    #[test]
    fn the_line_with_the_most_cases_holds_and_a_missing_one_is_english() {
        const TOOK: usize = find("lost.took", &["side", "rank", "count"]);
        let words = Words::new(
            "uk",
            ["lost.took: {rank} / {side}\nlost.took side=blue: B{rank}\nlost.took side=blue rank=2: B2\n\
               lost.took side=blue count=1: B1"],
        );
        let took = |side: Named, rank: u8, count: usize| {
            words.filled(TOOK, &[("side", side.into()), ("rank", rank.into()), ("count", count.into())])
        };
        let (blue, green) = (named!("side.blue"), named!("side.green"));
        assert_eq!(took(green, 2, 1), "2 / Green");
        assert_eq!([took(blue, 3, 4), took(blue, 2, 4), took(blue, 2, 1)], ["B3", "B2", "B2"]);
        // English words count the English way.
        assert_eq!(words.filled(UNITS, &[("units", 21.into())]), "21 units");
    }

    #[test]
    fn a_wrong_line_has_its_number_and_a_reason() {
        let wrong = |language, line: &str| {
            let file = format!("# Seen on a plate.\n\na.one: Eins\n{line}");
            let lines = read::read(&file);
            let names: [(&str, &[&str]); 2] = [("a.one", &["units", "side"]), ("a.two", &["units"])];
            let wrong = lines.map_or_else(|why| vec![why], |lines| read::check(language, &lines, &names));
            wrong.into_iter().next().map(|(line, why)| {
                assert_eq!(line, 4, "{why}");
                why
            })
        };
        for line in [
            "a.two Zwei",
            "a.two: ",
            "a.two:",
            "a.two:  Zwei",
            "A.two: Zwei",
            "a.two one: Zwei",
            "a.two: {units Zwei",
            "a.two: units} Zwei",
            "a.two: {Units} Zwei",
            "a.one: Zwei",
            "a.three: Drei",
            "a.two units=one: Zwei",
            "a.one units=few: Zwei",
            "a.one side=three: Zwei",
            "a.two: {count} Zwei",
        ] {
            assert!(wrong("de", line).is_some(), "{line}");
        }
        assert_eq!(wrong("de", "a.one units=one: {units} Zwei"), None);
        assert!(wrong("uk", "a.one units=one: {units} Zwei").unwrap().contains("few"));
    }

    #[test]
    fn a_list_has_commas_and_one_and() {
        assert_eq!([list(&[""; 0]), list(&["a"]), list(&["a", "b"])], ["", "a", "a and b"]);
        assert_eq!(list(&["a", "b", "c", "d"]), "a, b, c and d");
    }

    /// The code of the game without comments, tests and the scenes, whose people say something for a look.
    fn code() -> Vec<(String, String)> {
        let mut folders = vec![std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))];
        let mut files = Vec::new();
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                if path.is_dir() {
                    folders.push(path);
                } else if ![
                    "words.rs",
                    "read.rs",
                    "proof.rs",
                    "long.rs",
                    "crowd.rs",
                    "scenes.rs",
                    "speed.rs",
                    "table.rs",
                    "test.rs",
                    "whole.rs",
                ]
                .contains(&&*name)
                {
                    let text = std::fs::read_to_string(&path).unwrap();
                    let ends =
                        ["mod tests {", "const SCENES:"].map(|end| text.find(end).unwrap_or(text.len()));
                    let lines = text[..ends.into_iter().min().unwrap_or(0)].lines();
                    let lines = lines.filter(|line| !line.trim_start().starts_with("//"));
                    files.push((name, lines.collect::<Vec<_>>().join("\n")));
                }
            }
        }
        files
    }

    #[test]
    fn no_english_is_left_in_the_code_and_no_word_without_a_place() {
        // What stops the game for whoever builds it, and the lines a state is read from.
        const QUIET: [&str; 5] = ["expect(", "unreachable!(", "panic!(", "assert!(", "reason = "];
        const STATE: [&str; 6] = ["sides ", "goal ", "skills ", "learnt ", "allow ", "race "];
        let code = code();
        for (file, code) in &code {
            let code = code.replace("\\\"", "").replace("'\"'", "");
            let parts: Vec<&str> = code.split('"').collect();
            for (before, text) in parts.iter().step_by(2).zip(parts.iter().skip(1).step_by(2)) {
                let quiet = QUIET.iter().any(|quiet| before.ends_with(quiet));
                let lines = text.split("\\n").filter(|line| !STATE.iter().any(|word| line.starts_with(word)));
                let says = |line: &str| {
                    let words: Vec<&str> =
                        line.split(' ').map(|word| word.trim_matches([',', '.', ':'])).collect();
                    let small = |word: &str| {
                        !word.is_empty() && word.chars().all(|letter| letter.is_ascii_lowercase())
                    };
                    let large = |word: &&str| {
                        let mut letters = word.chars();
                        letters.next().is_some_and(|first| first.is_ascii_uppercase())
                            && small(letters.as_str())
                    };
                    words.iter().any(large) || words.windows(2).any(|two| small(two[0]) && small(two[1]))
                };
                assert!(
                    quiet || !lines.into_iter().any(says),
                    "{file}: \"{text}\" belongs into words/en.txt"
                );
            }
        }
        for (name, _) in NAMES {
            let asked = code.iter().any(|(_, code)| code.contains(&format!("\"{name}\"")));
            // `list` and `page` stand in this file, `language.name` in the build, those of the story, of the open sky, of
            // the colours and of the favours are asked for while the game runs.
            let elsewhere = ["list", "page", "cloud", "galaxy", "planet", "sky", "colours", "favour"]
                .contains(&name.split('.').next().unwrap())
                || *name == "language.name";
            assert!(asked || elsewhere, "nobody asks for `{name}`");
        }
    }

    #[test]
    fn a_pack_holds_all_that_a_language_says_and_nobody_waits_here() {
        for (language, files) in LANGUAGES {
            let pack = pack(language);
            let (name, rest) = pack.split_once('\n').unwrap();
            let (words, letters) = rest.split_once(END).unwrap();
            let said = |file: &str| -> Vec<String> {
                let lines = read::read(file).unwrap_or_default().into_iter();
                lines.map(|(_, line)| format!("{} {:?} {}", line.name, line.cases, line.text)).collect()
            };
            assert_eq!(*name, **language);
            assert!(said(words) == files.iter().flat_map(|(_, file)| said(file)).collect::<Vec<_>>());
            assert_eq!(letters.is_empty(), !["ja", "ko", "zh-Hans", "zh-Hant"].contains(language));
            assert_eq!((bring(pack.clone()), lacks()), (None, None));
        }
    }

    #[test]
    fn the_language_before_stays_if_the_next_one_does_not_come() {
        speak("de");
        LACKS.set(Some("uk"));
        assert_eq!(bring("fr".into()), None, "another one");
        LACKS.set(Some("uk"));
        assert_eq!((bring(pack("uk")), spoken()), (Some(true), "uk"));
        speak("");
    }

    #[test]
    fn the_first_language_that_is_known_is_taken_else_english() {
        for (wanted, language) in
            [("", "en"), ("xx", "en"), ("tlh-Latn,en-GB", "en"), ("EN_us", "en"), ("english", "en")]
        {
            speak(wanted);
            assert_eq!(about()[0], language, "{wanted}");
        }
    }

    #[test]
    fn chinese_has_two_scripts() {
        for (wanted, language) in [
            ("zh", "zh-Hans"),
            ("zh-CN", "zh-Hans"),
            ("zh-Hans-HK", "zh-Hans"),
            ("zh_TW", "zh-Hant"),
            ("zh-MO", "zh-Hant"),
            ("zh-Hant-HK", "zh-Hant"),
            ("pt-BR", "pt"),
        ] {
            assert_eq!(known(wanted), language, "{wanted}");
        }
    }

    #[test]
    fn both_phones_know_all_languages() {
        let iphone = include_str!("../../../shell/ios/project.yml");
        let (_, iphone) = iphone.split_once("CFBundleLocalizations: [").unwrap();
        let iphone = iphone.split_once(']').unwrap().0.split(", ").map(known);
        let android = include_str!("../../../shell/android/src/main/res/xml/languages.xml");
        let android =
            android.split("android:name=\"").skip(1).map(|name| known(name.split('"').next().unwrap()));
        assert!(iphone.eq(languages()), "shell/ios/project.yml, sorted");
        assert!(android.eq(languages()), "shell/android/src/main/res/xml/languages.xml, sorted");
    }
}
