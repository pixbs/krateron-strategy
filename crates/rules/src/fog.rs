//! What each side sees and knows of a planet in fog: R-FOG-01 to R-FOG-07.

use std::borrow::Cow;
use std::collections::BTreeMap;

use crate::ask::lit;
use crate::board::neighbours;
use crate::random::Random;
use crate::state::{Cover, Side, State, Tile, TileId, realm};

/// So many tiles around it see own land, a unit and a tower: R-FOG-01.
const SIGHT: usize = 2;
/// Nobody knows what it is. Who thinks about it takes it for free land.
const NEVER: Tile = Tile { land: true, side: None, cover: Cover::Empty, base_born: None, unit: None };

/// What one side has of the planet, by tile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sight {
    /// What is in sight since its last turn ended.
    pub(crate) now: Vec<bool>,
    /// As it was known last, without its unit. None where it was never seen.
    pub(crate) last: Vec<Option<Tile>>,
}

/// A state without it is all to be seen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fog {
    /// By side.
    Lies(Box<[Sight; 4]>),
    /// The state is only what this side knows, and what it has of each tile. The base of a rival's land may stand where
    /// it never looked.
    Known { side: Side, seen: Vec<Seen> },
}

impl Fog {
    pub(crate) fn blank(tiles: usize) -> Fog {
        let blank = || Sight { now: vec![false; tiles], last: vec![None; tiles] };
        Fog::Lies(Box::new(std::array::from_fn(|_| blank())))
    }

    /// From now on this state lies in fog, and each side has in sight what its turn would have ended with.
    pub fn lay(state: &mut State) {
        state.fog = Some(Fog::blank(state.tiles.len()));
        state.sides.clone().into_iter().for_each(|side| look(state, Some(side)));
    }

    /// As [`State::swap`].
    pub(crate) fn swap(&mut self, one: Side, other: Side) {
        match self {
            Fog::Lies(all) => {
                all.swap(one as usize, other as usize);
                let tiles = all.iter_mut().flat_map(|sight| sight.last.iter_mut().flatten());
                tiles.for_each(|tile| tile.swap(one, other));
            }
            Fog::Known { side, .. } => *side = side.swapped(one, other),
        }
    }
}

impl Sight {
    /// R-FOG-01.
    fn open(&mut self, state: &State, side: Side) {
        let sees = |tile: &Tile| tile.side == Some(side) || tile.unit.is_some_and(|unit| unit.side == side);
        let mut left: Vec<usize> =
            state.tiles.iter().map(|tile| if sees(tile) { SIGHT + 1 } else { 0 }).collect();
        for now in (2..=SIGHT + 1).rev() {
            for at in 0..left.len() {
                if left[at] == now {
                    for &near in neighbours(state.n, at) {
                        left[near] = left[near].max(now - 1);
                    }
                }
            }
        }
        self.now = left.into_iter().map(|left| left > 0).collect();
        self.remember(state, side);
    }

    /// R-FOG-02, and R-FOG-04: what guards a tile in sight, or did. Own land is in sight, however a side came to it.
    fn remember(&mut self, state: &State, side: Side) {
        self.now.iter_mut().zip(&state.tiles).for_each(|(now, tile)| *now |= tile.side == Some(side));
        let guards = |tile: Tile, at: TileId| {
            tile.side.is_some()
                && matches!(tile.cover, Cover::Tower | Cover::High)
                && neighbours(state.n, at)
                    .iter()
                    .any(|&near| self.now[near] && state.tiles[near].side == tile.side)
        };
        let knows = |at: TileId, last: Option<Tile>| {
            self.now[at] || guards(state.tiles[at], at) || last.is_some_and(|last| guards(last, at))
        };
        let last = self.last.iter().enumerate().map(|(at, &last)| match knows(at, last) {
            true => Some(Tile { unit: None, base_born: None, ..state.tiles[at] }),
            false => last,
        });
        self.last = last.collect();
    }
}

/// What a side has of a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    Never,
    Before,
    /// It is in sight.
    Now,
}

/// What this side has of each tile: R-FOG-01, R-FOG-02.
pub fn seen(state: &State, side: Side) -> Vec<Seen> {
    match &state.fog {
        None => vec![Seen::Now; state.tiles.len()],
        Some(Fog::Known { seen, .. }) => seen.clone(),
        Some(Fog::Lies(all)) => {
            let Sight { now, last } = &all[side as usize];
            let has = |(now, last): (&bool, &Option<Tile>)| match (now, last) {
                (true, _) => Seen::Now,
                (false, Some(_)) => Seen::Before,
                (false, None) => Seen::Never,
            };
            now.iter().zip(last).map(has).collect()
        }
    }
}

/// Whether a unit of this side may be sent there: R-FOG-03. What others see nobody knows.
pub(crate) fn sees(state: &State, side: Side, at: TileId) -> bool {
    match &state.fog {
        None => true,
        Some(Fog::Lies(all)) => all[side as usize].now[at],
        Some(Fog::Known { side: knows, seen }) => side != *knows || seen[at] == Seen::Now,
    }
}

/// The state as this side knows it: R-FOG-05. All questions of a player and of a rival go here, and what is legal here is
/// legal.
pub fn known(state: &State, side: Side) -> Cow<'_, State> {
    let Some(Fog::Lies(all)) = &state.fog else { return Cow::Borrowed(state) };
    let Sight { now, last } = &all[side as usize];
    let tile = |at: TileId| if now[at] { state.tiles[at] } else { last[at].unwrap_or(NEVER) };
    let mut known = State {
        tiles: (0..now.len()).map(tile).collect(),
        stores: BTreeMap::new(),
        random: Random(0),
        fog: Some(Fog::Known { side, seen: seen(state, side) }),
        ..state.clone()
    };
    for other in Side::ALL.into_iter().filter(|other| *other != side) {
        let is_his =
            |tile: &Tile| tile.side == Some(other) || tile.unit.is_some_and(|unit| unit.side == other);
        if !known.tiles.iter().any(is_his) {
            known.learnt[other as usize].clear();
        }
    }
    for at in (0..now.len()).filter(|at| known.tiles[*at].cover == Cover::Base) {
        let store = state.stores.get(&at).filter(|_| now[at]).copied();
        known.stores.insert(at, store.unwrap_or_default());
    }
    // A high tower shows its light from outside. One out of sight is taken to have it.
    for at in (0..now.len()).filter(|at| known.tiles[*at].cover == Cover::High) {
        let base = realm(&known, at).and_then(|realm| realm.base);
        if base.is_none_or(|base| !now[base]) && (!now[at] || lit(state, at)) {
            known.stores.entry(base.unwrap_or(at)).or_default().energy = 1;
        }
    }
    Cow::Owned(known)
}

/// What the bar may show to a side: R-FOG-06.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Share {
    /// All the land there is.
    pub land: usize,
    /// By side: so much of it as is known.
    pub sides: [usize; 4],
    /// So much of it was never seen.
    pub open: usize,
}

pub fn share(state: &State, side: Side) -> Share {
    let mut share = Share::default();
    let known = known(state, side);
    for (at, seen) in seen(state, side).into_iter().enumerate().filter(|(at, _)| state.tiles[*at].land) {
        share.land += 1;
        share.open += usize::from(seen == Seen::Never);
        if let Some(owner) = known.tiles[at].side {
            share.sides[owner as usize] += 1;
        }
    }
    share
}

/// After a command: each side knows what became of the tiles in sight. `over`: the turn of this one has ended, and only
/// then it sees farther. A match that is over has no fog: R-FOG-07.
pub(crate) fn look(state: &mut State, over: Option<Side>) {
    let Some(Fog::Lies(mut all)) = state.fog.take_if(|fog| matches!(fog, Fog::Lies(_))) else { return };
    if state.winner.is_some() {
        return;
    }
    for &side in &state.sides {
        all[side as usize].remember(state, side);
        if over == Some(side) {
            all[side as usize].open(state, side);
        }
    }
    state.fog = Some(Fog::Lies(all));
}
