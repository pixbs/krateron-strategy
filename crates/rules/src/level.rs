//! The planets of the galaxies, from `levels/map.txt` and a file for each galaxy, and the levels of 1.1,
//! from `levels/campaign.txt`.

use std::cell::Cell;
use std::fmt;
use std::ops::Range;
use std::str::FromStr;
use std::sync::OnceLock;

use crate::ask::needs;
use crate::fog::Fog;
use crate::midway::{When, check, comes};
use crate::random::Random;
use crate::skill::Skill;
use crate::state::{Cover, Goal, Side, State, Store, TileId};
use crate::text::{COVERS, Mistake, blank, lines, named, number, read_line, side, store};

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

pub(crate) const LOGICS: [(&str, Logic); 4] =
    [("still", Logic::Still), ("random", Logic::Random), ("short", Logic::Short), ("greedy", Logic::Greedy)];

/// What a planet gives that is no skill: parts of free play, and the end of the story.
pub const GIFTS: [&str; 7] = ["free", "size6", "rivals3", "sharp3", "hold", "fog", "end"];
/// When somebody speaks.
const MOMENTS: [&str; 24] = [
    "begin",
    "start",
    "claim",
    "ore",
    "skill",
    "energy",
    "dark",
    "rival",
    "base",
    "falls",
    "warn",
    "holds",
    "count",
    "hold",
    "founds",
    "poor",
    "win",
    "loss",
    "midway",
    "midway2",
    "midway3",
    "again",
    "hardstart",
    "visit",
];

/// What is said when the first, the second and the third thing happens midway.
pub const MIDWAY: [&str; 3] = ["midway", "midway2", "midway3"];

/// Who speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Figure {
    Ring,
    /// The ring of the other half of basalt. It calls itself Ring too.
    Other,
    Hood,
    Machine,
    Officer,
    /// The officer behind a counter.
    Ticket,
    Lady,
    Commander,
    Siren,
    Knight,
    Pilot,
    Kettle,
    /// The keeper of a lighthouse.
    Lamp,
    /// The smith.
    Bellows,
    Level,
    Needle,
    Cage,
    Plug,
}

const FIGURES: &[(&str, Figure)] = &[
    ("ring", Figure::Ring),
    ("other", Figure::Other),
    ("hood", Figure::Hood),
    ("machine", Figure::Machine),
    ("officer", Figure::Officer),
    ("ticket", Figure::Ticket),
    ("lady", Figure::Lady),
    ("commander", Figure::Commander),
    ("siren", Figure::Siren),
    ("knight", Figure::Knight),
    ("pilot", Figure::Pilot),
    ("kettle", Figure::Kettle),
    ("lamp", Figure::Lamp),
    ("bellows", Figure::Bellows),
    ("level", Figure::Level),
    ("needle", Figure::Needle),
    ("cage", Figure::Cage),
    ("plug", Figure::Plug),
];

impl FromStr for Figure {
    type Err = String;

    fn from_str(word: &str) -> Result<Self, String> {
        named(FIGURES, word)
    }
}

impl fmt::Display for Figure {
    fn fmt(&self, form: &mut fmt::Formatter) -> fmt::Result {
        let (name, _) = FIGURES.iter().find(|(_, who)| who == self).expect("each has a name");
        form.write_str(name)
    }
}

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

/// Somebody says one plate of words. The words themselves are the business of the game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Say {
    pub moment: String,
    pub who: Figure,
    pub mood: Mood,
    /// What of a rival he speaks of, if it is that.
    pub about: Option<Cover>,
}

/// By name: the map, then the planets of each galaxy it names. `build.rs` looks for them.
const FILES: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/files.rs"));

/// What burns in the middle of a galaxy. The rules never ask for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Star {
    Sun,
    /// Two suns that circle each other.
    Two,
    /// A black hole.
    Hole,
}

pub(crate) const STARS: [(&str, Star); 3] = [("sun", Star::Sun), ("two", Star::Two), ("hole", Star::Hole)];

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

/// What the player calls a galaxy. What is called so here is a solar system to him.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cloud {
    pub id: String,
    /// Its solar systems, by their places among the galaxies.
    pub galaxies: Range<usize>,
}

/// Planets that tell one story: a solar system.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Galaxy {
    /// The name of its file.
    pub id: String,
    /// So many of these galaxies must be won before it opens, by their ids. What opens a cloud opens those that name
    /// none of their own.
    pub needs: usize,
    pub after: Vec<String>,
    /// What burns in its middle, and the radius where there is room for it.
    pub star: (Star, u32),
    /// Their numbers. The last one is the final planet: who has won it has won the galaxy.
    pub planets: Vec<u32>,
}

impl Galaxy {
    pub fn last(&self) -> u32 {
        *self.planets.last().expect("the reader refuses a galaxy without planets")
    }
}

#[derive(Clone, Debug)]
pub struct Level {
    pub id: u32,
    /// The planets of its galaxy that must be won before it opens. None: it opens with the galaxy.
    pub after: Vec<u32>,
    /// The one new thing it teaches.
    pub idea: Option<String>,
    pub rivals: Vec<Rival>,
    /// What the buildings and the units of sides look like, by the words of the planet that draws them. The rules never
    /// ask for it.
    pub races: Vec<(Side, [String; 2])>,
    /// What the planet is made of and which colours it has, by its words too. None: the races of the rivals decide.
    pub ground: Option<String>,
    pub colours: Option<String>,
    /// It opens with north up and its land in the middle. Else the base of the player lies low.
    pub north: bool,
    /// Taking a base is what it is about: who runs straight at one may win.
    pub raid: bool,
    /// Its rivals choose as they do on the planet with this number. None: on its own.
    pub like: Option<u32>,
    /// The first moment, all but the random generator.
    pub first: State,
    /// What the win gives, by its word: a skill or a part of free play.
    pub gives: Option<String>,
    /// Several of one moment follow each other. What the whole galaxy says stands before them.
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

/// All of the map, in its order.
#[derive(Clone, Debug, Default)]
pub struct Map {
    pub clouds: Vec<Cloud>,
    pub galaxies: Vec<Galaxy>,
    /// Those of all galaxies.
    pub planets: Vec<Level>,
}

pub fn clouds() -> &'static [Cloud] {
    &map().clouds
}

pub fn galaxies() -> &'static [Galaxy] {
    &map().galaxies
}

pub fn planets() -> &'static [Level] {
    &map().planets
}

thread_local! {
    static OTHER: Cell<Option<&'static Map>> = const { Cell::new(None) };
}

/// From now on this thread has another map: for tests and pictures, the game never asks for it.
pub fn take_map(other: Map) {
    OTHER.set(Some(Box::leak(Box::new(other))));
}

pub(crate) fn map() -> &'static Map {
    static MAP: OnceLock<Map> = OnceLock::new();
    let own = || MAP.get_or_init(|| read_map(FILES).unwrap_or_else(|mistake| panic!("{mistake}")));
    OTHER.get().unwrap_or_else(own)
}

/// The map of these files, each a name and a text. A mistake names its file and line.
pub fn read_map(files: &[(&str, &str)]) -> Result<Map, String> {
    let text = |name: &str| {
        let file = files.iter().find(|(file, _)| *file == name);
        file.map(|(_, text)| *text).ok_or_else(|| format!("there is no file `{name}.txt`"))
    };
    let mut map = Map::default();
    // What opens the last cloud: the last galaxy of the one before.
    let mut opens = Vec::new();
    for (line, words) in lines(text("map")?) {
        let mistake = |what| format!("map.txt, {}", Mistake { line, what });
        let (head, after) = match words.iter().position(|word| *word == "after") {
            Some(at) => (&words[..at], &words[at + 1..]),
            None => (&words[..], &[][..]),
        };
        let (needs, after) = match after {
            [needs, "of", after @ ..] => (Some(number(needs).map_err(mistake)?), after),
            _ => (None, after),
        };
        let enough = |after: Vec<String>| {
            let needs = needs.unwrap_or(after.len());
            if needs > after.len() {
                return Err(mistake(format!("{needs} of {} galaxies", after.len())));
            }
            Ok((needs, after))
        };
        match (head, map.clouds.last_mut()) {
            (["cloud", id], _) => {
                opens = match after {
                    [] => Vec::new(),
                    [before] if needs.is_none() => {
                        let cloud = map.clouds.iter().find(|cloud| cloud.id == *before);
                        let none = || mistake(format!("no cloud `{before}` stands before this one"));
                        let last = map.galaxies[cloud.ok_or_else(none)?.galaxies.clone()].last();
                        last.map(|galaxy| galaxy.id.clone()).into_iter().collect()
                    }
                    _ => return Err(mistake("a cloud opens like this: `after home`".into())),
                };
                let begins = map.galaxies.len();
                map.clouds.push(Cloud { id: id.to_string(), galaxies: begins..begins });
            }
            (["galaxy", id], Some(cloud)) => {
                let known = |id: &&&str| map.galaxies.iter().any(|galaxy| galaxy.id == **id);
                if let Some(id) = after.iter().find(|id| !known(id)) {
                    return Err(mistake(format!("no galaxy `{id}` stands before this one")));
                }
                let (needs, after) = match (needs, after) {
                    (None, []) => (opens.len(), opens.clone()),
                    _ => enough(after.iter().map(|id| id.to_string()).collect())?,
                };
                let (star, levels) =
                    read_galaxy(text(id).map_err(mistake)?).map_err(|what| format!("{id}.txt, {what}"))?;
                if levels.is_empty() {
                    return Err(mistake(format!("`{id}.txt` holds no planet")));
                }
                let planets = levels.iter().map(|level| level.id).collect();
                map.galaxies.push(Galaxy { id: id.to_string(), needs, after, star, planets });
                map.planets.extend(levels);
                cloud.galaxies.end = map.galaxies.len();
            }
            _ => {
                let what = "first a cloud, `cloud lost after home`, below it `galaxy flint after obsidian`";
                return Err(mistake(what.into()));
            }
        }
    }
    match map.clouds.iter().find(|cloud| cloud.galaxies.is_empty()) {
        Some(cloud) => Err(format!("map.txt: the cloud `{}` has no galaxy", cloud.id)),
        None => Ok(map),
    }
}

/// A line that says something: its number and its words.
type Line<'a> = (usize, Vec<&'a str>);

/// The levels of a text. Its form is told at the top of `levels/campaign.txt` and `levels/map.txt`.
pub fn read_levels(text: &str) -> Result<Vec<Level>, Mistake> {
    read_galaxy(text).map(|(_, levels)| levels)
}

/// The same, with the star of the galaxy.
fn read_galaxy(text: &str) -> Result<((Star, u32), Vec<Level>), Mistake> {
    let mut levels = Vec::<Level>::new();
    let mut lines = lines(text).peekable();
    let (mut star, mut checked, mut shared) = ((Star::Sun, 17), false, Vec::new());
    while let Some((line, words)) = lines
        .next_if(|(_, words)| matches!(words[..], ["checked"] | ["star", ..] | ["say", "begin" | "loss", ..]))
    {
        let mistake = |what| Mistake { line, what };
        match words[..] {
            ["checked"] => checked = true,
            ["star", kind, radius] => {
                star = (named(&STARS, kind).map_err(mistake)?, number(radius).map_err(mistake)?);
            }
            ["star", ..] => return Err(mistake("a star is `star hole 16`".into())),
            _ => shared.push((line, words)),
        }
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
        if let Some(id) = level.after.iter().find(|id| levels.iter().all(|level| level.id != **id)) {
            let after = plain.iter().find(|(_, words)| words[0] == "after");
            let what = format!("no planet {id} of this galaxy stands before this one");
            return Err(Mistake { line: after.map_or(head.0, |(line, _)| *line), what });
        }
        // Played hard less may happen: what is said of it is not said then.
        speaks(&level).map_err(|what| Mistake { line: head.0, what })?;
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
    Ok((star, levels))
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
    let ["level", id] = &words[..] else {
        return Err(mistake(*head)("the first line is `level` and a number".into()));
    };
    let mut level = Level {
        id: number(id).map_err(mistake(*head))?,
        after: Vec::new(),
        idea: None,
        rivals: Vec::new(),
        races: Vec::new(),
        ground: None,
        colours: None,
        north: false,
        raid: false,
        like: None,
        first: blank(),
        gives: None,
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
    check(&level.first).map_err(mistake(*head))?;
    if let Goal::Hold(rounds) = level.first.goal
        && level.par.replace(rounds + 1).is_some()
    {
        // Who holds out wins with the turn after the last round, no sooner.
        return Err(mistake(*head)("`goal hold` has its own `par`: a turn more than its rounds".into()));
    }
    Ok(level)
}

/// What is said midway belongs to something that happens.
fn speaks(level: &Level) -> Result<(), String> {
    let count = level.first.midway.iter().filter(|midway| !matches!(midway.when, When::Wave(_))).count();
    let told = |moment: &&&str| level.says.iter().any(|say| say.moment == ***moment);
    match MIDWAY.iter().skip(count).find(told) {
        Some(moment) => Err(format!("`say {moment}` has no line `when` of its own")),
        None => Ok(()),
    }
}

fn read_level_line(level: &mut Level, stock: &mut [Store; 4], words: &[&str]) -> Result<(), String> {
    match words {
        ["after", ids @ ..] => level.after = ids.iter().map(|id| number(id)).collect::<Result<_, _>>()?,
        ["idea", rest @ ..] => level.idea = Some(rest.join(" ")),
        ["gives", word] if GIFTS.contains(word) || word.parse::<Skill>().is_ok() => {
            level.gives = Some(word.to_string());
        }
        ["gives", ..] => return Err(format!("a planet gives a skill or one of: {}", GIFTS.join(", "))),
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
        ["race", word, race] => level.races.push((side(word)?, [race; 2].map(|race| race.to_string()))),
        ["race", word, buildings, units] => {
            level.races.push((side(word)?, [buildings, units].map(|race| race.to_string())));
        }
        ["race", ..] => return Err("a race is `race yellow saucer` or `race yellow saucer keep`".into()),
        ["ground", ground] => level.ground = Some(ground.to_string()),
        ["ground", ..] => return Err("a ground is `ground moss`".into()),
        ["colours", colours] => level.colours = Some(colours.to_string()),
        ["colours", ..] => return Err("colours are `colours sand`".into()),
        ["north"] => level.north = true,
        ["raid"] => level.raid = true,
        ["like", id] => level.like = Some(number(id)?),
        ["rival", ..] => return Err("a rival is `rival yellow greedy hostility 40`".into()),
        _ => read_line(&mut level.first, words)?,
    }
    Ok(())
}

/// `hood calm`, `ring calm drill`, or nothing.
fn say(moment: &str, words: &[&str]) -> Result<Say, String> {
    let (who, mood, about) = match words {
        [who, mood] => (named(FIGURES, who)?, named(&MOODS, mood)?, None),
        [who, mood, about] => (named(FIGURES, who)?, named(&MOODS, mood)?, Some(named(&COVERS, about)?)),
        [] => {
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
            (Figure::GUIDE, mood, None)
        }
        _ => return Err("somebody speaks like this: `say start hood calm`".into()),
    };
    if matches!(moment, "warn" | "count" | "hold") && !who.is_guide() {
        return Err(format!("only ring speaks at `{moment}`"));
    }
    Ok(Say { moment: moment.into(), who, mood, about })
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
    let shut = |at: &TileId| {
        let tile = state.tiles[*at];
        tile.unit.is_some_and(|unit| tile.side == Some(unit.side) && needs(state, *at, unit.side).is_none())
    };
    if let Some(at) = (0..state.tiles.len()).find(shut) {
        return Err(format!("tile {at} holds a unit on a base or a tower of its own side"));
    }
    // In play a unit clears the spires it ends on, and the tile becomes its side's: R-FOR-02, R-UNIT-10.
    for (at, tile) in state.tiles.iter().enumerate() {
        let Some(unit) = tile.unit else { continue };
        if tile.cover == Cover::Spires {
            return Err(format!("tile {at} holds a unit on spires"));
        }
        if tile.side != Some(unit.side) {
            return Err(format!("tile {at} holds a unit outside the land of its side"));
        }
    }
    let has_base = |side| state.stores.keys().any(|&at| state.tiles[at].side == Some(side));
    match state.sides.iter().find(|&&side| !has_base(side) && !comes(state, side)) {
        Some(side) => return Err(format!("this level has no base for {side:?}")),
        None if state.fog.is_some() => Fog::lay(state),
        None => {}
    }
    Ok(())
}
