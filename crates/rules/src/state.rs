//! A match at one moment, and the realms in it.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::board::neighbours;
use crate::fog::Fog;
use crate::midway::Midway;
use crate::random::Random;
use crate::skill::Skill;

/// Number of a tile, from 0. The same in the rules and on the planet.
pub type TileId = usize;

/// In turn order. The player is red.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Side {
    Red,
    Yellow,
    Green,
    Blue,
}

impl Side {
    pub const ALL: [Side; 4] = [Side::Red, Side::Yellow, Side::Green, Side::Blue];

    /// This side, once these two have changed places.
    pub fn swapped(self, one: Side, other: Side) -> Side {
        match self {
            _ if self == one => other,
            _ if self == other => one,
            _ => self,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Rank {
    One = 1,
    Two,
    Three,
}

impl Rank {
    /// R-UNIT-06, R-UNIT-07.
    pub fn takes(self, other: Rank) -> bool {
        self == Rank::Three || (self == Rank::Two && other == Rank::One)
    }

    /// What it eats a turn: R-UNIT-02.
    pub fn upkeep(self) -> Store {
        match self {
            Rank::One => Store { ore: 0, energy: 1 },
            Rank::Two => Store { ore: 0, energy: 2 },
            Rank::Three => Store { ore: 1, energy: 2 },
        }
    }
}

/// How far a unit walks through own land before its last step: R-UNIT-04. Ask `steps`: a side may have learnt more.
pub const STEPS: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cover {
    Empty,
    Base,
    Panels,
    Drill,
    Spires,
    Tower,
    /// A high tower.
    High,
}

/// What a side can buy. A level says which of them exist.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Purchase {
    Unit,
    Rank2,
    Rank3,
    Panels,
    Drill,
    Tower,
    /// A tower made high.
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unit {
    pub side: Side,
    pub rank: Rank,
    /// The turn it was made in. Older units go dark first.
    pub born: u32,
    pub acted: bool,
    /// It had no energy the last time, and glows on: R-SKL-16.
    pub ember: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    pub land: bool,
    pub side: Option<Side>,
    pub cover: Cover,
    /// The turn the base was founded in, only where there is a base.
    pub base_born: Option<u32>,
    pub unit: Option<Unit>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Store {
    pub ore: i32,
    pub energy: i32,
}

impl std::ops::AddAssign for Store {
    fn add_assign(&mut self, other: Store) {
        self.ore += other.ore;
        self.energy += other.energy;
    }
}

impl std::ops::SubAssign for Store {
    fn sub_assign(&mut self, other: Store) {
        self.ore -= other.ore;
        self.energy -= other.energy;
    }
}

/// What a level asks for: R-VIC-02, R-VIC-03, R-VIC-09.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// This share of the land, for so many own turns in a row.
    Land { percent: u32, turns: u32 },
    /// So much more energy in one turn of the player, with no unit going dark.
    Energy(i32),
    /// So much more ore in one turn of the player, with no unit going dark.
    Ore(i32),
    /// A base of the player still stands after so many complete rounds.
    Hold(u32),
}

/// Never changed in place: a command makes a new state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    /// Size of the planet: 10n² + 2 tiles.
    pub n: usize,
    pub tiles: Vec<Tile>,
    /// One store per realm, found by the tile of its base.
    pub stores: BTreeMap<TileId, Store>,
    /// Completed rounds.
    pub turn: u32,
    /// Whose turn it is.
    pub side: Side,
    /// The sides of this match in turn order.
    pub sides: Vec<Side>,
    /// Those of them that people play, in turn order: R-TURN-05. Mostly red alone.
    pub people: Vec<Side>,
    pub allow: Vec<Purchase>,
    /// What can be learnt in this level, in the order of the tree. Mostly nothing.
    /// Ask `learnable`: a side may have a list of its own.
    pub skills: Vec<Skill>,
    /// By side: the list that takes the place of `skills`, if there is one.
    pub own_skills: [Option<Vec<Skill>>; 4],
    /// By side: what it has learnt, in the order of the tree.
    pub learnt: [Vec<Skill>; 4],
    /// How many moves each realm gave back in this turn, found by the tile of its base.
    pub again: BTreeMap<TileId, u32>,
    /// Chance in percent that spires spread, per tile and round.
    pub spires: u32,
    pub goal: Goal,
    /// What the level lets happen between its start and its end, in the order of its file.
    pub midway: Arc<Vec<Midway>>,
    /// The places in that list of what has happened, in the order it did.
    pub happened: Vec<usize>,
    /// By side: units taken, units lost, ore ever earned, own turns in a row with the share of land.
    pub taken: [u32; 4],
    pub lost: [u32; 4],
    pub earned: [i32; 4],
    pub streak: [u32; 4],
    /// So many rounds were complete when a tile last changed its side, or red could take one: R-VIC-08.
    pub since: u32,
    /// Red has lost if it is so once more when this round is complete: R-VIC-07, R-VIC-08.
    pub shut: bool,
    pub winner: Option<Side>,
    pub random: Random,
    /// None: all of it is to be seen.
    pub fog: Option<Fog>,
}

impl State {
    /// The same match, with these two sides in each other's place: R-TURN-05.
    pub fn swap(&mut self, one: Side, other: Side) {
        // All fields by name: a new one that holds sides is not to be forgotten.
        let State {
            n: _,
            tiles,
            stores: _,
            turn: _,
            side,
            sides,
            people,
            allow: _,
            skills: _,
            own_skills,
            learnt,
            again: _,
            spires: _,
            goal: _,
            // Only in the campaign, where one plays alone.
            midway: _,
            happened: _,
            taken,
            lost,
            earned,
            streak,
            since: _,
            shut: _,
            winner,
            random: _,
            fog,
        } = self;
        for tile in tiles {
            tile.swap(one, other);
        }
        for side in sides.iter_mut().chain(people).chain([side]).chain(winner) {
            *side = side.swapped(one, other);
        }
        let (one, other) = (one as usize, other as usize);
        own_skills.swap(one, other);
        learnt.swap(one, other);
        taken.swap(one, other);
        lost.swap(one, other);
        earned.swap(one, other);
        streak.swap(one, other);
        if let Some(fog) = fog {
            fog.swap(Side::ALL[one], Side::ALL[other]);
        }
    }
}

impl Tile {
    /// As [`State::swap`].
    pub fn swap(&mut self, one: Side, other: Side) {
        for side in self.side.iter_mut().chain(self.unit.as_mut().map(|unit| &mut unit.side)) {
            *side = side.swapped(one, other);
        }
    }
}

/// Own tiles that touch, lowest id first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Realm {
    pub side: Side,
    pub base: Option<TileId>,
    pub tiles: Vec<TileId>,
}

/// The realm of a tile, None where nobody owns it.
pub fn realm(state: &State, at: TileId) -> Option<Realm> {
    flood(state, at, &mut vec![false; state.tiles.len()])
}

/// Every realm, in the order of its lowest tile.
pub fn realms(state: &State) -> Vec<Realm> {
    let mut seen = vec![false; state.tiles.len()];
    (0..state.tiles.len()).filter_map(|at| flood(state, at, &mut seen)).collect()
}

/// The realm of a tile that no earlier call with the same `seen` found.
pub(crate) fn flood(state: &State, at: TileId, seen: &mut [bool]) -> Option<Realm> {
    let side = state.tiles.get(at)?.side?;
    if seen[at] {
        return None;
    }
    seen[at] = true;
    let mut tiles = vec![at];
    let mut next = 0;
    while next < tiles.len() {
        for &near in neighbours(state.n, tiles[next]) {
            if !seen[near] && state.tiles[near].side == Some(side) {
                seen[near] = true;
                tiles.push(near);
            }
        }
        next += 1;
    }
    tiles.sort_unstable();
    let base = tiles.iter().copied().find(|&t| state.tiles[t].cover == Cover::Base);
    Some(Realm { side, base, tiles })
}

/// The sides that still have a base, in turn order: R-TURN-01.
pub fn living(state: &State) -> Vec<Side> {
    let has_base = |side| state.tiles.iter().any(|t| t.cover == Cover::Base && t.side == Some(side));
    state.sides.iter().copied().filter(|&side| has_base(side)).collect()
}
