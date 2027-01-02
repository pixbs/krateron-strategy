//! Whether a language is whole and fits: `cargo x words`.

use kit::text;

use super::NAMES;
use super::read::{self, Line};

/// Each language and its files as they are, with comments. Only who proves them asks, so no app and no page has them.
pub(super) const SOURCES: &[(&str, &[(&str, &str)])] = include!(concat!(env!("OUT_DIR"), "/sources.rs"));

/// The most letters of something that is said. More does not fit on the sheet of a small phone.
const SAID: usize = 136;
/// The rows of a card, and the room of one on a phone.
const ROWS: usize = 2;
const CARD: i32 = 222;

/// What was found, each with its file and line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Proof {
    /// English lines that the language lacks, each with the file it belongs in.
    pub missing: Vec<String>,
    pub wrong: Vec<String>,
}

/// Looks through a language of the game. One that the game does not have misses all.
pub fn prove(language: &str) -> Proof {
    let files = SOURCES.iter().find(|(name, _)| *name == language).map_or(&[][..], |(_, files)| files);
    look(language, files)
}

/// All lines of these files, each with the name of its file.
fn all<'a>(files: &'a [(&str, &'a str)]) -> impl Iterator<Item = (&'a str, usize, Line<'a>)> {
    files.iter().flat_map(|(file, text)| {
        let lines = read::read(text).unwrap_or_default().into_iter();
        lines.map(|(number, line)| (*file, number, line))
    })
}

fn look(language: &str, files: &[(&str, &str)]) -> Proof {
    let (_, english) = SOURCES.iter().find(|(name, _)| *name == "en").expect("the build has read it");
    let (english, lines): (Vec<_>, Vec<_>) = (all(english).collect(), all(files).collect());
    // Its characters, and how wide they are.
    let before = text::speak(language);
    let mut proof = Proof::default();
    let mut known: Vec<&str> = lines.iter().map(|(.., line)| line.name).collect();
    for (file, number, line) in &english {
        if !known.contains(&line.name) {
            known.push(line.name);
            let lacks = file.replacen("en", language, 1);
            proof
                .missing
                .push(format!("{lacks}.txt: `{}` is missing. {file}.txt:{number}: {}", line.name, line.text));
        }
    }
    // Else she would speak of columns there: the line without this case holds too, so nothing else tells it.
    let bought = |line: &Line| line.cases.contains(&("bought", "1"));
    for (file, number, line) in english.iter().filter(|(.., line)| bought(line)) {
        if !lines.iter().any(|(.., other)| other.name == line.name && bought(other)) {
            let lacks = file.replacen("en", language, 1);
            proof.missing.push(format!(
                "{lacks}.txt: `{} bought=1` is missing. {file}.txt:{number}: {}",
                line.name, line.text
            ));
        }
    }
    let of = |name| english.iter().map(|(.., line)| line).filter(move |line| line.name == name);
    let offered = NAMES.iter().map(|(name, _)| (*name, of(*name).flat_map(Line::offers).collect()));
    let offered: Vec<(&str, Vec<&str>)> = offered.collect();
    let offered: Vec<_> = offered.iter().map(|(name, places)| (*name, places.as_slice())).collect();
    for (file, words) in files {
        let wrong = match read::read(words) {
            Ok(lines) => read::check(language, &lines, &offered),
            Err(why) => vec![why],
        };
        let lines = lines.iter().filter(|(of, ..)| of == file);
        let faults = lines.flat_map(|(_, number, line)| {
            let faults = faults(line, &of(line.name).collect::<Vec<_>>()).into_iter();
            faults.map(move |why| (*number, format!("`{}` {why}", line.name)))
        });
        let mut wrong: Vec<_> = wrong.into_iter().chain(faults).collect();
        wrong.sort_by_key(|(number, _)| *number);
        proof.wrong.extend(wrong.into_iter().map(|(number, why)| format!("{file}.txt:{number}: {why}")));
    }
    text::speak(before);
    proof
}

/// What is wrong with a line beside the English ones of its name.
fn faults(line: &Line, english: &[&Line]) -> Vec<String> {
    let mut wrong = Vec::new();
    let Some(first) = english.first() else { return wrong };
    let has = |line: &Line, place: &str| line.places().any(|one| one == place);
    let mut needed: Vec<&str> =
        first.places().filter(|place| english.iter().all(|line| has(line, place))).collect();
    needed.sort_unstable();
    needed.dedup();
    for place in needed.into_iter().filter(|place| !has(line, place)) {
        wrong.push(format!("does not say `{{{place}}}`, and no case does"));
    }
    let text = Line::filled(line.text);
    let mut strange: Vec<char> =
        text.chars().filter(|letter| !['|', text::BREAK].contains(letter) && !text::has(*letter)).collect();
    strange.sort_unstable();
    strange.dedup();
    if !strange.is_empty() {
        wrong.push(format!("has letters that nobody drew: {}", strange.iter().collect::<String>()));
    }
    let on_key = Line::is_on_key(line.name);
    if on_key && text.contains(text::BREAK) {
        wrong.push(format!("is on a key and never breaks inside a word: {text}"));
    }
    let rows: Vec<&str> = text.split('|').collect();
    let is_card = line.name.ends_with(".card");
    let (room, most) = if is_card { (CARD, 1) } else { first.room().unwrap_or((i32::MAX, 1)) };
    for row in &rows {
        // Where there is a second row it breaks.
        let broken = match text::whole(row, room) {
            _ if most == 1 => vec![*row],
            (first, second) if on_key => [first].into_iter().chain(second).collect(),
            _ => text::split(row, room, false),
        };
        for row in broken.iter().filter(|row| text::width(row, false) > room) {
            let wide = text::width(row, false);
            wrong.push(format!("is {wide} pixels wide, there is room for {room}: {row}"));
        }
        if broken.len() > most {
            wrong.push(format!("needs {} rows of {room} pixels, there are {most}: {row}", broken.len()));
        }
    }
    if is_card && rows.len() > ROWS {
        wrong.push(format!("has {} rows, there is room for {ROWS}", rows.len()));
    }
    let letters = text.chars().count();
    if line.is_said() && letters > SAID {
        wrong.push(format!("has {letters} letters, there is room for {SAID}"));
    }
    wrong
}

#[cfg(test)]
mod tests {
    use rules::Free;

    use super::*;
    use crate::store::INVENTED;
    use crate::words::word;
    use crate::{Game, Input, Screen, languages, scenes, speak, tabs};

    /// A Japanese word has no Latin letters, so all that has some was not translated, but for the name of the game,
    /// of Game Center and Play Games and whose they are, the races that a scene of the store makes up, the planets
    /// without a name, and the letters for a side that the game plays.
    #[test]
    fn no_scene_says_anything_in_english() {
        speak("ja");
        let mut faults = Vec::new();
        let free = |size, planet| tabs::name(Free { size, rivals: 1, sharp: 1, planet });
        let free: Vec<_> = (4..=6).flat_map(|size| [1, 2, 471].map(|planet| free(size, planet))).collect();
        // The test menu speaks English only.
        for scene in scenes().into_iter().filter(|scene| !scene.starts_with("test")) {
            let mut game = Game::scene(scene).unwrap();
            game.input(Input::Still(true));
            game.frame(0.0);
            let named = game.controls().into_iter().filter(|control| control.language() == "ja");
            for said in named.map(|control| control.name).chain([game.said()]) {
                let is_word = |word: &str| {
                    word != word!("key.title")
                        && word != word!("seat.ai")
                        && !free.iter().any(|name| name == word)
                        && !["Apple", "Google", word!("key.game-center"), word!("key.play-games")]
                            .iter()
                            .any(|name| name.contains(word))
                        && !INVENTED.contains(&word)
                        && word.chars().filter(char::is_ascii_alphabetic).count() > 1
                };
                if said.split(|letter: char| !letter.is_ascii_alphanumeric()).any(is_word) {
                    faults.push(format!("{scene}: {said}"));
                }
            }
        }
        assert!(faults.is_empty(), "{faults:#?}");
    }

    #[test]
    fn a_word_breaks_only_where_there_is_a_second_row() {
        let told = |line: &str| look("de", &[("de", line)]).wrong.concat();
        assert_eq!(told("key.high-tower: Hoher Turm"), "");
        assert!(told("key.high-tower: Hoch~turm").contains("never breaks inside a word"));
        assert!(told("key.high-tower: Verteidigungsturm").contains("room for 53"));
        assert_eq!(told("name.high-tower: Verteidigungs~turm"), "");
        assert!(
            told("name.high-tower: Der sehr hohe alte Turm auf dem Berg am See").contains("needs 3 rows")
        );
        assert!(told("key.end: Diesen Zug nun beenden").contains("room for 92"));
    }

    #[test]
    fn a_language_is_told_each_kind_of_fault_with_its_line() {
        let long = "Ja ".repeat(46);
        let story = format!(
            "planet.31.card: Eins|Zwei|Drei\nplanet.32.card: {}\nplanet.31.start.1.ring: {}\n",
            "W".repeat(40),
            long.trim()
        );
        let words = "# Wer?\nkey.end: Zug\u{4e00}\nkey.start: Los\nlost.units: Einheiten\nlost.tiles tiles=one: {tiles} {rank}\nlost.tiles: {tiles}\nlost.took side=grau: {side} {rank}\nlost.took: {side} {rank}\n";
        let proof = look("de", &[("de", words), ("de/tuff", &story)]);
        let told = [
            "de.txt:2: `key.end` has letters that nobody drew: \u{4e00}",
            "de.txt:3: `key.start` is left over",
            "de.txt:4: `lost.units` does not say `{units}`",
            "de.txt:5: `lost.tiles` has no place `{rank}`",
            "de.txt:7: `side=grau`: a number, one, or the end of a name",
            "de/tuff.txt:1: `planet.31.card` has 3 rows",
            "de/tuff.txt:2: `planet.32.card` is ",
            "de/tuff.txt:3: `planet.31.start.1.ring` has 137 letters",
        ];
        for one in told {
            assert_eq!(
                proof.wrong.iter().filter(|wrong| wrong.starts_with(one)).count(),
                1,
                "{one}: {:#?}",
                proof.wrong
            );
        }
        assert_eq!(proof.wrong.len(), told.len(), "{:#?}", proof.wrong);
        let lacks = |line: &String| {
            line.starts_with("de/tuff.txt: `planet.31` is missing. en/tuff.txt:")
                && line.ends_with(": First steps")
        };
        assert!(proof.missing.iter().any(lacks));
        assert!(!proof.missing.iter().any(|line| line.contains("`key.end`")));
        // The forms of a counted word, by the rules of the language.
        let forms = look("uk", &[("uk", "lost.units units=one: {units} a\nlost.units: {units} b")]).wrong;
        assert_eq!(forms, ["uk.txt:1: `lost.units` has no line for `units=few`"]);
    }

    #[test]
    fn a_comment_says_how_much_room_the_lines_below_have() {
        let english = "# Keys. Room: 40 pixels.\nkey.end: End\n\nkey.go: Go\n# On a plate.\nkey.far: Far\n";
        let english = read::read(english).unwrap();
        let german = read::read("key.end: Zug beenden\nkey.go: Los\nkey.far: Weit weg von hier").unwrap();
        let wrong = |at: usize| faults(&german[at].1, &[&english[at].1]);
        assert!(wrong(0).len() == 1 && wrong(0)[0].ends_with("there is room for 40: Zug beenden"));
        assert!(wrong(1).is_empty() && wrong(2).is_empty());
    }

    #[test]
    fn every_language_is_whole_and_nothing_is_wrong() {
        let proofs = languages().map(prove);
        let faults: Vec<_> = proofs.flat_map(|proof| [proof.missing, proof.wrong].concat()).collect();
        assert!(
            faults.is_empty(),
            "\nin crates/game/words:\n{}\nWrite a missing line in every language now, in the same pull request: docs/words.md, \"A new line\"",
            faults.join("\n")
        );
    }

    #[test]
    #[ignore = "the end of a milestone"]
    fn every_language_opens_every_scene() {
        let screen = |width, height, density| Screen { width, height, density, covered: [0.0; 4] };
        let screens = [screen(780, 1688, 2.0), screen(1640, 2360, 2.0), screen(1440, 900, 1.0)];
        let all: Vec<_> = languages().collect();
        for some in all.chunks(3) {
            std::thread::scope(|scope| {
                for language in some {
                    scope.spawn(move || {
                        speak(language);
                        for (scene, screen) in
                            scenes().into_iter().flat_map(|scene| screens.map(|screen| (scene, screen)))
                        {
                            let mut game = Game::scene(scene).unwrap();
                            game.input(Input::Still(true));
                            game.input(Input::Screen(screen));
                            assert!(game.frame(0.0).fresh, "{language}, {scene}");
                            assert!(
                                game.controls().iter().all(|control| !control.name.is_empty()),
                                "{language}, {scene}"
                            );
                        }
                    });
                }
            });
        }
    }
}
