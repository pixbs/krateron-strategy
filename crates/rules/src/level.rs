//! The planets of the eight systems, from `levels/map.txt` and a file for each system, and the levels of 1.1,
//! from `levels/campaign.txt`.

use std::sync::OnceLock;

use crate::random::Random;
use crate::skill::Skill;
use crate::state::{Cover, Side, State, Store};
use crate::text::{Mistake, blank, lines, named, number, read_line, side, store};

/// How a rival thinks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Logic {
    /// Ends its turn at once.
    Still,
    /// Does anything legal.
    Random,
    /// Looks for the best command, three times a turn at most.
    Short,
    /// Looks for the best command until none is worth it.
    Greedy,
}

const LOGICS: [(&str, Logic); 4] =
    [("still", Logic::Still), ("random", Logic::Random), ("short", Logic::Short), ("greedy", Logic::Greedy)];

/// What a planet gives that is no skill: parts of free play, and the end of the story.
const GIFTS: [&str; 5] = ["free", "size6", "rivals3", "sharp3", "end"];
/// When somebody speaks.
const MOMENTS: [&str; 16] = [
    "begin", "start", "claim", "ore", "skill", "energy", "dark", "rival", "base", "falls", "warn", "holds",
    "count", "hold", "win", "loss",
];

/// Who speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Figure {
    Ring,
    Hood,
    Machine,
    Officer,
    Lady,
    Commander,
}

const FIGURES: [(&str, Figure); 6] = [
    ("ring", Figure::Ring),
    ("hood", Figure::Hood),
    ("machine", Figure::Machine),
    ("officer", Figure::Officer),
    ("lady", Figure::Lady),
    ("commander", Figure::Commander),
];

impl Figure {
    /// Who says a line without a name, and all that is the same on every planet.
    pub const GUIDE: Figure = Figure::Ring;

    /// Whether he teaches. The others only tell their story.
    pub fn is_guide(self) -> bool {
        self == Figure::GUIDE
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Calm,
    Glad,
    Low,
    Thinking,
    Surprised,
    Worried,
    Angry,
    Alarm,
}

const MOODS: [(&str, Mood); 8] = [
    ("calm", Mood::Calm),
    ("glad", Mood::Glad),
    ("low", Mood::Low),
    ("thinking", Mood::Thinking),
    ("surprised", Mood::Surprised),
    ("worried", Mood::Worried),
    ("angry", Mood::Angry),
    ("alarm", Mood::Alarm),
];

/// One plate of words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Say {
    pub moment: String,
    pub who: Figure,
    pub mood: Mood,
    pub words: String,
}

/// By name: the map, then the planets of each system.
const FILES: [(&str, &str); 9] = [
    ("map", include_str!("../levels/map.txt")),
    ("tuff", include_str!("../levels/tuff.txt")),
    ("flint", include_str!("../levels/flint.txt")),
    ("amber", include_str!("../levels/amber.txt")),
    ("galena", include_str!("../levels/galena.txt")),
    ("granite", include_str!("../levels/granite.txt")),
    ("obsidian", include_str!("../levels/obsidian.txt")),
    ("gabbro", include_str!("../levels/gabbro.txt")),
    ("krateron", include_str!("../levels/krateron.txt")),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rival {
    pub side: Side,
    /// 0 never attacks, 100 always does.
    pub hostility: u32,
    pub logic: Logic,
}

impl Rival {
    /// One step sharper, for a planet played hard.
    fn sharpen(&mut self) {
        self.logic = match self.logic {
            Logic::Still => Logic::Random,
            Logic::Random => Logic::Short,
            Logic::Short => Logic::Greedy,
            Logic::Greedy => {
                self.hostility = (self.hostility + 20).min(100);
                Logic::Greedy
            }
        };
    }
}

/// Planets that open one after the other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct System {
    /// The name of its file.
    pub id: String,
    pub title: String,
    /// So many planets must be won before it opens.
    pub needs: usize,
    /// Their numbers, in the order they open.
    pub planets: Vec<u32>,
}

#[derive(Clone, Debug)]
pub struct Level {
    pub id: u32,
    pub title: String,
    /// The one new thing it teaches.
    pub idea: Option<String>,
    pub rivals: Vec<Rival>,
    /// What sides look like, by the words of the planet that draws them. The rules never ask for it.
    pub races: Vec<(Side, String)>,
    /// The first moment, all but the random generator.
    pub first: State,
    /// What the win gives, by its word: a skill or a part of free play.
    pub gives: Option<String>,
    /// What the map says. `|` breaks the line.
    pub card: Option<String>,
    /// Several of one moment follow each other. What the whole system says stands before them.
    pub says: Vec<Say>,
    /// The good number of turns.
    pub par: Option<u32>,
    /// For the first win.
    pub coins: u32,
    /// The level of 1.1 whose win counts as a win here.
    pub was: Option<u32>,
    /// The same planet as it is played hard, its rivals one step sharper.
    pub hard: Option<Box<Level>>,
    /// It is finished: the bots test it.
    pub checked: bool,
}

/// The first state of a match. Every `random` is another match.
pub fn start(level: &Level, random: i32) -> State {
    State { random: Random(random), ..level.first.clone() }
}

pub fn campaign() -> Vec<Level> {
    read_levels(include_str!("../levels/campaign.txt")).expect("a test reads the campaign")
}

/// The eight systems, in the order of the map.
pub fn systems() -> &'static [System] {
    &map().0
}

/// The planets of all systems, in the order of the map.
pub fn planets() -> &'static [Level] {
    &map().1
}

fn map() -> &'static (Vec<System>, Vec<Level>) {
    static MAP: OnceLock<(Vec<System>, Vec<Level>)> = OnceLock::new();
    MAP.get_or_init(|| read_map(&FILES).unwrap_or_else(|mistake| panic!("{mistake}")))
}

/// The systems and planets of these files, each a name and a text. A mistake names its file and line.
pub fn read_map(files: &[(&str, &str)]) -> Result<(Vec<System>, Vec<Level>), String> {
    let text = |name: &str| {
        let file = files.iter().find(|(file, _)| *file == name);
        file.map(|(_, text)| *text).ok_or_else(|| format!("there is no file `{name}.txt`"))
    };
    let (mut systems, mut planets) = (Vec::<System>::new(), Vec::new());
    for (line, words) in lines(text("map")?) {
        let mistake = |what| format!("map.txt, {}", Mistake { line, what });
        match (&words[..], systems.last_mut()) {
            (["system", id, title @ .., "needs", needs], _) => systems.push(System {
                id: id.to_string(),
                title: title.join(" "),
                needs: number(needs).map_err(mistake)?,
                planets: Vec::new(),
            }),
            (["planets", ids @ ..], Some(system)) => {
                let ids = ids.iter().map(|id| number(id)).collect::<Result<_, _>>();
                system.planets = ids.map_err(mistake)?;
                let levels = read_levels(text(&system.id).map_err(mistake)?)
                    .map_err(|what| format!("{}.txt, {what}", system.id))?;
                if !levels.iter().map(|level| level.id).eq(system.planets.iter().copied()) {
                    return Err(mistake(format!("`{}.txt` holds other planets", system.id)));
                }
                planets.extend(levels);
            }
            _ => {
                return Err(mistake("a system is `system flint Flint needs 3`, then `planets 34 35`".into()));
            }
        }
    }
    Ok((systems, planets))
}

/// A line that says something: its number and its words.
type Line<'a> = (usize, Vec<&'a str>);

/// The levels of a text. Its form is told at the top of `levels/campaign.txt` and `levels/map.txt`.
pub fn read_levels(text: &str) -> Result<Vec<Level>, Mistake> {
    let mut levels = Vec::new();
    let mut lines = lines(text).peekable();
    let (mut checked, mut shared) = (false, Vec::new());
    while let Some(line) =
        lines.next_if(|(_, words)| matches!(words[..], ["checked"] | ["say", "begin" | "loss", ..]))
    {
        if line.1[0] == "checked" { checked = true } else { shared.push(line) }
    }
    while let Some(head) = lines.next() {
        let (mut plain, mut hard) = (shared.clone(), Vec::new());
        while let Some((line, mut words)) = lines.next_if(|(_, words)| words[0] != "level") {
            if words[0] != "hard" {
                plain.push((line, words));
            } else if words.len() > 1 {
                hard.push((line, words.split_off(1)));
            } else {
                return Err(Mistake { line, what: "after `hard` comes a whole line".into() });
            }
        }
        let mut level = read_level(&head, &plain, checked)?;
        if !hard.is_empty() {
            let mut harder = read_level(&head, &replace(plain, &hard), checked)?;
            let told = |rival: &Rival| {
                hard.iter().any(|(_, words)| words[0] == "rival" && side(words[1]) == Ok(rival.side))
            };
            harder.rivals.iter_mut().filter(|rival| !told(rival)).for_each(Rival::sharpen);
            level.hard = Some(Box::new(harder));
        }
        levels.push(level);
    }
    Ok(levels)
}

/// The lines of a level played hard, in an order that can be read.
fn replace<'a>(mut lines: Vec<Line<'a>>, hard: &[Line<'a>]) -> Vec<Line<'a>> {
    lines.retain(|(_, words)| hard.iter().all(|(_, other)| subject(other) != subject(words)));
    lines.extend_from_slice(hard);
    lines.sort_by_key(|(_, words)| match words[..] {
        ["planet", ..] => 0,
        ["land" | "skills", ..] => 1,
        [word, ..] if side(word).is_ok() && subject(words).1.is_none() => 2,
        _ => 3,
    });
    lines
}

/// What a line is about: its first word, and the side, rank or moment behind it.
fn subject<'a>(words: &[&'a str]) -> (&'a str, Option<&'a str>) {
    let first = words[0];
    let is_part =
        |word: &&str| first == "say" || side(word).is_ok() || side(first).is_ok() && word.starts_with("rank");
    (first, words.get(1).copied().filter(is_part))
}

fn read_level((head, words): &Line, lines: &[Line], checked: bool) -> Result<Level, Mistake> {
    let mistake = |line: usize| move |what| Mistake { line, what };
    let ["level", id, title @ ..] = &words[..] else {
        return Err(mistake(*head)("the first line is `level`, a number and a title".into()));
    };
    let mut level = Level {
        id: number(id).map_err(mistake(*head))?,
        title: title.join(" "),
        idea: None,
        rivals: Vec::new(),
        races: Vec::new(),
        first: blank(),
        gives: None,
        card: None,
        says: Vec::new(),
        par: None,
        coins: 0,
        was: None,
        hard: None,
        checked,
    };
    // The store of each side: R-ECO-07.
    let mut stock = [Store { ore: 5, energy: 5 }; 4];
    for (line, words) in lines {
        read_level_line(&mut level, &mut stock, words).map_err(mistake(*line))?;
    }
    fill(&mut level.first, stock).map_err(mistake(*head))?;
    Ok(level)
}

fn read_level_line(level: &mut Level, stock: &mut [Store; 4], words: &[&str]) -> Result<(), String> {
    match words {
        ["idea", rest @ ..] => level.idea = Some(rest.join(" ")),
        ["gives", word] if GIFTS.contains(word) || word.parse::<Skill>().is_ok() => {
            level.gives = Some(word.to_string());
        }
        ["gives", ..] => return Err(format!("a planet gives a skill or one of: {}", GIFTS.join(", "))),
        ["card", rest @ ..] => level.card = Some(rest.join(" ")),
        ["say", moment, rest @ ..] if MOMENTS.contains(moment) => level.says.push(say(moment, rest)?),
        ["say", ..] => return Err(format!("somebody speaks at one of: {}", MOMENTS.join(", "))),
        ["par", turns] => level.par = Some(number(turns)?),
        ["coins", coins] => level.coins = number(coins)?,
        ["was", id] => level.was = Some(number(id)?),
        ["stock", word, rest @ ..] => stock[side(word)? as usize] = store(rest)?,
        ["rival", word, logic, "hostility", hostility] => {
            let side = side(word)?;
            if level.first.sides.contains(&side) {
                return Err(format!("{word} plays already"));
            }
            level.first.sides.push(side);
            let (logic, hostility) = (named(&LOGICS, logic)?, number(hostility)?);
            level.rivals.push(Rival { side, hostility, logic });
        }
        ["race", word, race] => level.races.push((side(word)?, race.to_string())),
        ["race", ..] => return Err("a race is `race yellow saucer`".into()),
        ["rival", ..] => return Err("a rival is `rival yellow greedy hostility 40`".into()),
        _ => read_line(&mut level.first, words)?,
    }
    Ok(())
}

/// `hood calm: Psst.`, or only words.
fn say(moment: &str, words: &[&str]) -> Result<Say, String> {
    let (who, mood, words) = match words {
        [who, mood, words @ ..] if mood.ends_with(':') => {
            (named(&FIGURES, who)?, named(&MOODS, mood.trim_end_matches(':'))?, words)
        }
        _ => {
            let mood = match moment {
                "win" => Mood::Glad,
                "loss" => Mood::Low,
                "skill" => Mood::Thinking,
                "base" => Mood::Surprised,
                "energy" => Mood::Worried,
                "dark" => Mood::Angry,
                "warn" | "count" => Mood::Alarm,
                _ => Mood::Calm,
            };
            (Figure::GUIDE, mood, words)
        }
    };
    if matches!(moment, "warn" | "count" | "hold") && !who.is_guide() {
        return Err(format!("only ring speaks at `{moment}`"));
    }
    Ok(Say { moment: moment.into(), who, mood, words: words.join(" ") })
}

/// Gives every base its store.
fn fill(state: &mut State, stock: [Store; 4]) -> Result<(), String> {
    if state.tiles.is_empty() {
        return Err("this level has no line `planet`".into());
    }
    for (at, tile) in state.tiles.iter().enumerate().filter(|(_, t)| t.cover == Cover::Base) {
        let side = tile.side.expect("the reader refuses a base of nobody");
        state.stores.insert(at, stock[side as usize]);
    }
    let has_base = |side| state.stores.keys().any(|&at| state.tiles[at].side == Some(side));
    match state.sides.iter().find(|&&side| !has_base(side)) {
        Some(side) => Err(format!("this level has no base for {side:?}")),
        None => Ok(()),
    }
}
