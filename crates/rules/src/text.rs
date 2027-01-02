//! A state as text, for saved matches and for the levels: a word at the start of each line, then values.
//! Tiles are ids and spans, `0-12 15`. `@3` is the turn of birth, `~` a unit that glows on without energy, `!` one
//! that has acted.

use std::fmt;
use std::ops::RangeInclusive;
use std::str::FromStr;

use crate::board::SIZES;
use crate::fog::{Fog, Sight};
use crate::midway::{read_wave, read_when};
use crate::random::Random;
use crate::skill::{Skill, learnable};
use crate::state::{Cover, Goal, Purchase, Rank, Side, State, Store, Tile, TileId, Unit};

/// What is wrong in a text, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mistake {
    pub line: usize,
    pub what: String,
}

impl fmt::Display for Mistake {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.what)
    }
}

impl std::error::Error for Mistake {}

const SIDES: [(&str, Side); 4] =
    [("red", Side::Red), ("yellow", Side::Yellow), ("green", Side::Green), ("blue", Side::Blue)];
pub(crate) const RANKS: [(&str, Rank); 3] =
    [("rank1", Rank::One), ("rank2", Rank::Two), ("rank3", Rank::Three)];
pub(crate) const COVERS: [(&str, Cover); 6] = [
    ("base", Cover::Base),
    ("panels", Cover::Panels),
    ("drill", Cover::Drill),
    ("spires", Cover::Spires),
    ("tower", Cover::Tower),
    ("high", Cover::High),
];
const PURCHASES: [(&str, Purchase); 7] = [
    ("unit", Purchase::Unit),
    ("rank2", Purchase::Rank2),
    ("rank3", Purchase::Rank3),
    ("panels", Purchase::Panels),
    ("drill", Purchase::Drill),
    ("tower", Purchase::Tower),
    ("high", Purchase::High),
];
const SKILLS: [(&str, Skill); 20] = [
    ("rank2", Skill::Rank2),
    ("rank3", Skill::Rank3),
    ("panels", Skill::Panels),
    ("crossing", Skill::Crossing),
    ("again", Skill::Again),
    ("drill", Skill::Drill),
    ("harvest", Skill::Harvest),
    ("deep", Skill::Deep),
    ("tower", Skill::Tower),
    ("high", Skill::High),
    ("gate", Skill::Gate),
    ("walk", Skill::Walk),
    ("ram", Skill::Ram),
    ("landing", Skill::Landing),
    ("bright", Skill::Bright),
    ("ember", Skill::Ember),
    ("gardener", Skill::Gardener),
    ("salvage", Skill::Salvage),
    ("barter", Skill::Barter),
    ("callup", Skill::Callup),
];

const WATER: Tile = Tile { land: false, side: None, cover: Cover::Empty, base_born: None, unit: None };

pub(crate) fn name<T: PartialEq>(names: &[(&'static str, T)], value: T) -> &'static str {
    names.iter().find(|(_, v)| *v == value).expect("every value has a name").0
}

/// The value a word stands for, or a mistake that lists the words there are.
pub(crate) fn named<T: Copy>(names: &[(&str, T)], word: &str) -> Result<T, String> {
    names.iter().find(|(name, _)| *name == word).map(|(_, value)| *value).ok_or_else(|| {
        let names: Vec<&str> = names.iter().map(|(name, _)| *name).collect();
        format!("`{word}` is none of: {}", names.join(", "))
    })
}

pub(crate) fn side(word: &str) -> Result<Side, String> {
    named(&SIDES, word)
}

pub(crate) fn name_of_side(side: Side) -> &'static str {
    name(&SIDES, side)
}

pub(crate) fn name_of_rank(rank: Rank) -> &'static str {
    name(&RANKS, rank)
}

pub(crate) fn number<T: FromStr>(word: &str) -> Result<T, String> {
    word.parse().map_err(|_| format!("`{word}` is not a number that fits here"))
}

impl Skill {
    /// Its word in a level, a save and the game.
    pub fn word(self) -> &'static str {
        name(&SKILLS, self)
    }
}

impl fmt::Display for Skill {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl FromStr for Skill {
    type Err = String;

    fn from_str(word: &str) -> Result<Skill, String> {
        named(&SKILLS, word)
    }
}

/// Skills in the order of the tree, each with the one before it in its chain: R-SKL-01.
fn skills(words: &[&str]) -> Result<Vec<Skill>, String> {
    let mut skills = words.iter().map(|word| word.parse()).collect::<Result<Vec<Skill>, _>>()?;
    skills.sort_unstable();
    skills.dedup();
    for skill in &skills {
        if let Some(before) = skill.before().filter(|before| !skills.contains(before)) {
            return Err(format!("`{skill}` comes only with `{before}`"));
        }
    }
    Ok(skills)
}

fn numbers<T: FromStr + fmt::Debug, const N: usize>(words: &[&str]) -> Result<[T; N], String> {
    let list = words.iter().map(|word| number(word)).collect::<Result<Vec<T>, _>>()?;
    list.try_into().map_err(|_| format!("{N} numbers belong here"))
}

pub(crate) fn store(words: &[&str]) -> Result<Store, String> {
    let [ore, energy] = numbers(words)?;
    Ok(Store { ore, energy })
}

/// Before the first line: what `docs/rules.md` calls the default.
pub(crate) fn blank() -> State {
    State {
        n: 0,
        tiles: Vec::new(),
        stores: Default::default(),
        turn: 0,
        side: Side::Red,
        sides: vec![Side::Red],
        people: vec![Side::Red],
        // Towers exist only where a level lists them.
        allow: PURCHASES[..5].iter().map(|(_, purchase)| *purchase).collect(),
        skills: Vec::new(),
        own_skills: Default::default(),
        learnt: Default::default(),
        again: Default::default(),
        spires: 10,
        goal: Goal::Land { percent: 60, turns: 3 },
        midway: Default::default(),
        happened: Vec::new(),
        taken: [0; 4],
        lost: [0; 4],
        earned: [0; 4],
        streak: [0; 4],
        since: 0,
        shut: false,
        winner: None,
        random: Random(0),
        fog: None,
    }
}

/// One word of a list of tiles.
pub(crate) struct Entry {
    pub tiles: RangeInclusive<TileId>,
    born: u32,
    ember: bool,
    acted: bool,
}

pub(crate) fn entry(state: &State, word: &str) -> Result<Entry, String> {
    let (rest, acted) = word.strip_suffix('!').map_or((word, false), |rest| (rest, true));
    let (rest, ember) = rest.strip_suffix('~').map_or((rest, false), |rest| (rest, true));
    let (ids, born) = rest.split_once('@').unwrap_or((rest, "0"));
    let (first, last) = ids.split_once('-').unwrap_or((ids, ids));
    let (first, last): (TileId, TileId) = (number(first)?, number(last)?);
    if state.tiles.is_empty() {
        return Err("the line `planet` comes before all tiles".into());
    }
    if first > last || last >= state.tiles.len() {
        return Err(format!("`{ids}`: the tiles of this planet are 0 to {}", state.tiles.len() - 1));
    }
    Ok(Entry { tiles: first..=last, born: number(born)?, ember, acted })
}

/// Changes every tile of a list. `put` says what is wrong with a tile.
fn each(
    state: &mut State,
    words: &[&str],
    put: impl Fn(&mut Tile, &Entry) -> Result<(), &'static str>,
) -> Result<(), String> {
    for word in words {
        let entry = entry(state, word)?;
        for at in entry.tiles.clone() {
            put(&mut state.tiles[at], &entry).map_err(|what| format!("tile {at} {what}"))?;
        }
    }
    Ok(())
}

/// What a side knows of a tile: first `land` or `water`, then whose it was and what stood there.
fn remember(known: &mut Option<Tile>, key: &str) -> Result<(), String> {
    match (key, known) {
        ("water", known) => *known = Some(WATER),
        ("land", known) => *known = Some(Tile { land: true, ..WATER }),
        (_, None) => return Err("`land` comes before what stands there".into()),
        (_, Some(tile)) => match named(&COVERS, key) {
            Ok(cover) => tile.cover = cover,
            Err(_) => tile.side = Some(side(key)?),
        },
    }
    Ok(())
}

/// Reads one line that levels and states share.
pub(crate) fn read_line(state: &mut State, words: &[&str]) -> Result<(), String> {
    let (key, rest) = (words[0], &words[1..]);
    match key {
        "planet" => {
            let [n] = numbers(rest)?;
            if !SIZES.contains(&n) || !state.tiles.is_empty() {
                return Err("one planet, of size 2 to 12".into());
            }
            state.n = n;
            state.tiles = vec![WATER; 10 * n * n + 2];
        }
        "sides" => state.sides = rest.iter().map(|word| side(word)).collect::<Result<_, _>>()?,
        "people" => state.people = rest.iter().map(|word| side(word)).collect::<Result<_, _>>()?,
        "allow" if rest == ["nothing"] => state.allow.clear(),
        "allow" => {
            state.allow = rest.iter().map(|word| named(&PURCHASES, word)).collect::<Result<_, _>>()?;
        }
        "skills" => match rest.split_first().and_then(|(word, rest)| Some((side(word).ok()?, rest))) {
            Some((side, rest)) => state.own_skills[side as usize] = Some(skills(rest)?),
            None => state.skills = skills(rest)?,
        },
        "learnt" => {
            let [word, rest @ ..] = rest else { return Err("a side, then its skills".into()) };
            let (side, learnt) = (side(word)?, skills(rest)?);
            if let Some(skill) = learnt.iter().find(|skill| !learnable(state, side).contains(skill)) {
                return Err(format!("no line `skills` before this one lists `{skill}`"));
            }
            state.learnt[side as usize] = learnt;
        }
        "spread" => [state.spires] = numbers(rest)?,
        "goal" => {
            state.goal = match rest {
                ["land", percent, "turns", turns] => {
                    Goal::Land { percent: number(percent)?, turns: number(turns)? }
                }
                ["energy", more] => Goal::Energy(number(more)?),
                ["ore", more] => Goal::Ore(number(more)?),
                ["hold", rounds] => Goal::Hold(number(rounds)?),
                _ => return Err("a goal is `land 60 turns 3`, `energy 2`, `ore 5` or `hold 12`".into()),
            };
        }
        "when" => read_when(state, rest)?,
        "wave" => read_wave(state, rest)?,
        "happened" => {
            state.happened = rest.iter().map(|word| number(word)).collect::<Result<_, _>>()?;
        }
        "turn" => match rest {
            [turn, word] => (state.turn, state.side) = (number(turn)?, side(word)?),
            _ => return Err("a turn is a number and a side".into()),
        },
        "random" => [state.random.0] = numbers(rest)?,
        "winner" => state.winner = Some(side(&rest.join(" "))?),
        "taken" => state.taken = numbers(rest)?,
        "lost" => state.lost = numbers(rest)?,
        "earned" => state.earned = numbers(rest)?,
        "streak" => state.streak = numbers(rest)?,
        "since" => [state.since] = numbers(rest)?,
        "shut" => state.shut = true,
        "fog" if !rest.is_empty() => return Err("`fog` stands alone".into()),
        "fog" => state.fog = Some(Fog::blank(state.tiles.len())),
        "known" => {
            let [word, key, rest @ ..] = rest else { return Err("a side, what it knows and where".into()) };
            let side = side(word)?;
            let Some(Fog::Lies(mut all)) = state.fog.take() else {
                return Err("the line `fog` comes before what is known".into());
            };
            let sight = &mut all[side as usize];
            for word in rest {
                for at in entry(state, word)?.tiles {
                    if *key == "now" { sight.now[at] = true } else { remember(&mut sight.last[at], key)? }
                }
            }
            state.fog = Some(Fog::Lies(all));
        }
        "again" => {
            let [at, given] = numbers::<u32, 2>(rest)?;
            state.again.insert(at as TileId, given);
        }
        "store" => {
            let at = numbers::<TileId, 1>(&rest[..rest.len().min(1)])?[0];
            if state.tiles.get(at).is_none_or(|t| t.cover != Cover::Base) {
                return Err(format!("tile {at} has no base, so it has no store"));
            }
            state.stores.insert(at, store(&rest[1..])?);
        }
        "land" => each(state, rest, |tile, _| {
            tile.land = true;
            Ok(())
        })?,
        _ => {
            if let Ok(cover) = named(&COVERS, key) {
                return each(state, rest, |tile, entry| match tile {
                    Tile { land: false, .. } => Err("is not land"),
                    Tile { side: None, .. } if cover == Cover::Base => Err("is nobody's"),
                    Tile { cover: Cover::Empty, .. } => {
                        tile.cover = cover;
                        tile.base_born = (cover == Cover::Base).then_some(entry.born);
                        Ok(())
                    }
                    _ => Err("holds something already"),
                });
            }
            let side = side(key).map_err(|_| format!("no line starts with `{key}`"))?;
            if let Some(rank) = rest.first().and_then(|word| named(&RANKS, word).ok()) {
                return each(state, &rest[1..], |tile, &Entry { born, ember, acted, .. }| match tile {
                    Tile { land: false, .. } => Err("is not land"),
                    Tile { unit: Some(_), .. } => Err("holds a unit already"),
                    _ => {
                        tile.unit = Some(Unit { side, rank, born, acted, ember });
                        Ok(())
                    }
                });
            }
            each(state, rest, |tile, _| match tile {
                Tile { land: false, .. } => Err("is not land"),
                Tile { side: Some(_), .. } => Err("has a side already"),
                _ => {
                    tile.side = Some(side);
                    Ok(())
                }
            })?;
        }
    }
    Ok(())
}

/// The lines of a text that say something, as number and words.
pub(crate) fn lines(text: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    text.lines()
        .enumerate()
        .map(|(i, line)| (i + 1, line.split_whitespace().collect::<Vec<_>>()))
        .filter(|(_, words)| words.first().is_some_and(|word| !word.starts_with('#')))
}

impl FromStr for State {
    type Err = Mistake;

    fn from_str(text: &str) -> Result<State, Mistake> {
        let mut state = blank();
        for (line, words) in lines(text) {
            read_line(&mut state, &words).map_err(|what| Mistake { line, what })?;
        }
        if state.tiles.is_empty() {
            return Err(Mistake { line: 1, what: "no line `planet`".into() });
        }
        Ok(state)
    }
}

/// A line of the tiles that fit, neighbours by number as one span. No tiles, no line.
fn write_spans<T>(f: &mut fmt::Formatter, key: &str, tiles: &[T], fits: impl Fn(&T) -> bool) -> fmt::Result {
    let mut spans: Vec<(TileId, TileId)> = Vec::new();
    for at in (0..tiles.len()).filter(|&at| fits(&tiles[at])) {
        match spans.last_mut() {
            Some((_, last)) if *last + 1 == at => *last = at,
            _ => spans.push((at, at)),
        }
    }
    let word = |(first, last)| match first == last {
        true => format!("{first}"),
        false => format!("{first}-{last}"),
    };
    write_list(f, key, spans.into_iter().map(word))
}

fn write_list(f: &mut fmt::Formatter, key: &str, words: impl Iterator<Item = String>) -> fmt::Result {
    let words: Vec<String> = words.collect();
    if words.is_empty() { Ok(()) } else { writeln!(f, "{key} {}", words.join(" ")) }
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "planet {}", self.n)?;
        write_list(f, "sides", self.sides.iter().map(|&s| name(&SIDES, s).into()))?;
        if self.people != [Side::Red] {
            write_list(f, "people", self.people.iter().map(|&s| name(&SIDES, s).into()))?;
        }
        match self.allow[..] {
            [] => writeln!(f, "allow nothing")?,
            _ => write_list(f, "allow", self.allow.iter().map(|&p| name(&PURCHASES, p).into()))?,
        }
        write_list(f, "skills", self.skills.iter().map(Skill::to_string))?;
        for (word, side) in SIDES {
            if let Some(own) = &self.own_skills[side as usize] {
                write!(f, "skills {word}")?;
                own.iter().try_for_each(|skill| write!(f, " {skill}"))?;
                writeln!(f)?;
            }
        }
        for (word, side) in SIDES {
            let learnt = &self.learnt[side as usize];
            write_list(f, &format!("learnt {word}"), learnt.iter().map(Skill::to_string))?;
        }
        writeln!(f, "spread {}", self.spires)?;
        match self.goal {
            Goal::Land { percent, turns } => writeln!(f, "goal land {percent} turns {turns}")?,
            Goal::Energy(more) => writeln!(f, "goal energy {more}")?,
            Goal::Ore(more) => writeln!(f, "goal ore {more}")?,
            Goal::Hold(rounds) => writeln!(f, "goal hold {rounds}")?,
        }
        self.midway.iter().try_for_each(|midway| write!(f, "{midway}"))?;
        write_list(f, "happened", self.happened.iter().map(usize::to_string))?;
        writeln!(f, "turn {} {}", self.turn, name(&SIDES, self.side))?;
        writeln!(f, "random {}", self.random.0)?;
        write_list(f, "winner", self.winner.iter().map(|&s| name(&SIDES, s).into()))?;
        write_list(f, "taken", self.taken.iter().map(u32::to_string))?;
        write_list(f, "lost", self.lost.iter().map(u32::to_string))?;
        write_list(f, "earned", self.earned.iter().map(i32::to_string))?;
        write_list(f, "streak", self.streak.iter().map(u32::to_string))?;
        if self.since > 0 {
            writeln!(f, "since {}", self.since)?;
        }
        if self.shut {
            writeln!(f, "shut")?;
        }

        write_spans(f, "land", &self.tiles, |t| t.land)?;
        for (word, side) in SIDES {
            write_spans(f, word, &self.tiles, |t| t.side == Some(side))?;
        }
        let tiles = || self.tiles.iter().enumerate();
        let bases = tiles().filter_map(|(at, t)| t.base_born.map(|born| format!("{at}@{born}")));
        write_list(f, "base", bases)?;
        for (word, cover) in &COVERS[1..] {
            write_spans(f, word, &self.tiles, |t| t.cover == *cover)?;
        }
        for (side_word, side) in SIDES {
            for (rank_word, rank) in RANKS {
                let units = tiles().filter_map(|(at, t)| {
                    let unit = t.unit.filter(|u| u.side == side && u.rank == rank)?;
                    let (ember, acted) =
                        (if unit.ember { "~" } else { "" }, if unit.acted { "!" } else { "" });
                    Some(format!("{at}@{}{ember}{acted}", unit.born))
                });
                write_list(f, &format!("{side_word} {rank_word}"), units)?;
            }
        }
        for (at, store) in &self.stores {
            writeln!(f, "store {at} {} {}", store.ore, store.energy)?;
        }
        for (at, given) in &self.again {
            writeln!(f, "again {at} {given}")?;
        }
        if let Some(Fog::Lies(all)) = &self.fog {
            writeln!(f, "fog")?;
            for (word, side) in SIDES {
                let Sight { now, last } = &all[side as usize];
                write_spans(f, &format!("known {word} now"), now, |now| *now)?;
                let mut write = |key: &str, fits: &dyn Fn(&Tile) -> bool| {
                    write_spans(f, &format!("known {word} {key}"), last, |last| {
                        last.as_ref().is_some_and(fits)
                    })
                };
                write("water", &|tile| !tile.land)?;
                write("land", &|tile| tile.land)?;
                for (key, side) in SIDES {
                    write(key, &|tile| tile.side == Some(side))?;
                }
                for (key, cover) in COVERS {
                    write(key, &|tile| tile.cover == cover)?;
                }
            }
        }
        Ok(())
    }
}
