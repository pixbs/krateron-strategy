//! What a level lets happen between its start and its end, and how it is written.

use std::fmt;
use std::sync::Arc;

use crate::state::{Cover, Rank, Side, State, TileId};
use crate::text::{RANKS, entry, name_of_rank, name_of_side, named, number, side};

/// Something that happens once in a match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Midway {
    pub when: When,
    /// Nothing: somebody only speaks.
    pub then: Vec<Then>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// This round begins. The first one is 1.
    Round(u32),
    /// The same, for units that come against the player. Nobody speaks of it.
    Wave(u32),
    /// The player has so many percent of the land.
    Land(u32),
    /// The base that stands here from the start is taken, by whomever.
    Falls(TileId),
    /// The player takes this tile.
    Taken(TileId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Then {
    Spires(Vec<TileId>),
    /// What stands there is gone.
    Clear(Vec<TileId>),
    Tower(Vec<TileId>),
    Give(Side, Vec<TileId>),
    Units(Side, Rank, Vec<TileId>),
    Ore(Side, u32),
    Energy(Side, u32),
    FogOff,
    /// The planet has these colours from now on. The rules never ask for them.
    Colours(String),
}

impl Then {
    pub fn tiles(&self) -> &[TileId] {
        match self {
            Then::Spires(tiles)
            | Then::Clear(tiles)
            | Then::Tower(tiles)
            | Then::Give(_, tiles)
            | Then::Units(_, _, tiles) => tiles,
            Then::Ore(..) | Then::Energy(..) | Then::FogOff | Then::Colours(_) => &[],
        }
    }

    fn side(&self) -> Option<Side> {
        match self {
            Then::Give(side, _) | Then::Units(side, ..) | Then::Ore(side, _) | Then::Energy(side, _) => {
                Some(*side)
            }
            _ => None,
        }
    }
}

/// `round 5 spires 12 14`, behind `when`. Lines with the same moment are one.
pub(crate) fn read_when(state: &mut State, words: &[&str]) -> Result<(), String> {
    let (when, then) = match words {
        ["round", round, then @ ..] => (When::Round(number(round)?), then),
        ["land", percent, then @ ..] => (When::Land(number(percent)?), then),
        ["base", at, "falls", then @ ..] => (When::Falls(number(at)?), then),
        ["tile", at, "taken", then @ ..] => (When::Taken(number(at)?), then),
        _ => return Err("it happens when `round 5`, `land 40`, `base 31 falls` or `tile 12 taken`".into()),
    };
    let then = if then.is_empty() { None } else { Some(read_then(state, then)?) };
    add(state, when, then);
    Ok(())
}

/// `4 blue rank1 12 14`, behind `wave`.
pub(crate) fn read_wave(state: &mut State, words: &[&str]) -> Result<(), String> {
    let wrong = || String::from("a wave is `wave 4 blue rank1 12 14`");
    let [round, then @ ..] = words else { return Err(wrong()) };
    let (round, then) = (number(round)?, read_then(state, then)?);
    if !matches!(then, Then::Units(..)) {
        return Err(wrong());
    }
    add(state, When::Wave(round), Some(then));
    Ok(())
}

fn add(state: &mut State, when: When, then: Option<Then>) {
    let midway = Arc::make_mut(&mut state.midway);
    match midway.iter_mut().find(|one| one.when == when) {
        Some(one) => one.then.extend(then),
        None => midway.push(Midway { when, then: then.into_iter().collect() }),
    }
}

fn read_then(state: &State, words: &[&str]) -> Result<Then, String> {
    let tiles = |words: &[&str]| {
        let mut tiles = Vec::new();
        for word in words {
            tiles.extend(entry(state, word)?.tiles);
        }
        if tiles.is_empty() { Err("here belong tiles".to_owned()) } else { Ok(tiles) }
    };
    Ok(match words {
        ["spires", rest @ ..] => Then::Spires(tiles(rest)?),
        ["clear", rest @ ..] => Then::Clear(tiles(rest)?),
        ["tower", rest @ ..] => Then::Tower(tiles(rest)?),
        ["give", word, rest @ ..] => Then::Give(side(word)?, tiles(rest)?),
        ["ore", word, more] => Then::Ore(side(word)?, number(more)?),
        ["energy", word, more] => Then::Energy(side(word)?, number(more)?),
        ["fog", "off"] => Then::FogOff,
        ["colours", colours] => Then::Colours(colours.to_string()),
        [word, rank, rest @ ..] if side(word).is_ok() => {
            Then::Units(side(word)?, named(&RANKS, rank)?, tiles(rest)?)
        }
        _ => {
            let what = "`spires 12`, `clear 12`, `tower 12`, `give blue 14`, `blue rank1 14`, `ore red 5`, \
                        `energy red 5`, `fog off` or `colours ash`";
            return Err(format!("then comes {what}"));
        }
    })
}

/// What no single line can know: a level is read in any order.
pub(crate) fn check(state: &State) -> Result<(), String> {
    for Midway { when, then } in state.midway.iter() {
        let tile = |at: &TileId| state.tiles.get(*at).filter(|tile| tile.land);
        match when {
            When::Round(round) | When::Wave(round) if *round < 2 => {
                return Err("the first round is the start: what happens midway begins with round 2".into());
            }
            When::Land(percent) if !(1..=100).contains(percent) => {
                return Err(format!("`when land {percent}`: percent of the land"));
            }
            When::Falls(at) if tile(at).is_none_or(|tile| tile.cover != Cover::Base) => {
                return Err(format!("`when base {at} falls`: no base stands there at the start"));
            }
            When::Taken(at) if tile(at).is_none_or(|tile| tile.side == Some(Side::Red)) => {
                return Err(format!("`when tile {at} taken`: red cannot take it"));
            }
            _ => {}
        }
        if let Some(at) = then.iter().flat_map(Then::tiles).find(|at| tile(at).is_none()) {
            return Err(format!("`{when}`: tile {at} is not land"));
        }
        if let Some(side) = then.iter().filter_map(Then::side).find(|side| !state.sides.contains(side)) {
            return Err(format!("`{when}`: {} does not play here", name_of_side(side)));
        }
    }
    Ok(())
}

impl fmt::Display for When {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            When::Round(round) => write!(f, "when round {round}"),
            When::Wave(round) => write!(f, "wave {round}"),
            When::Land(percent) => write!(f, "when land {percent}"),
            When::Falls(at) => write!(f, "when base {at} falls"),
            When::Taken(at) => write!(f, "when tile {at} taken"),
        }
    }
}

impl fmt::Display for Then {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Then::Spires(_) => write!(f, "spires")?,
            Then::Clear(_) => write!(f, "clear")?,
            Then::Tower(_) => write!(f, "tower")?,
            Then::Give(side, _) => write!(f, "give {}", name_of_side(*side))?,
            Then::Units(side, rank, _) => write!(f, "{} {}", name_of_side(*side), name_of_rank(*rank))?,
            Then::Ore(side, more) => write!(f, "ore {} {more}", name_of_side(*side))?,
            Then::Energy(side, more) => write!(f, "energy {} {more}", name_of_side(*side))?,
            Then::FogOff => write!(f, "fog off")?,
            Then::Colours(name) => write!(f, "colours {name}")?,
        }
        self.tiles().iter().try_for_each(|at| write!(f, " {at}"))
    }
}

impl fmt::Display for Midway {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.then.is_empty() {
            writeln!(f, "{}", self.when)?;
        }
        self.then.iter().try_for_each(|then| writeln!(f, "{} {then}", self.when))
    }
}
