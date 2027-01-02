//! What each side sees and knows of a planet in fog: R-FOG-01 to R-FOG-07.

use std::borrow::Cow;
use std::collections::BTreeMap;

use crate::act::{Command, Event, act};
use crate::ask::{lit, range, shut};
use crate::board::neighbours;
use crate::random::Random;
use crate::state::{Cover, Side, State, Tile, TileId, Unit, realm};

/// So many tiles around it see own land and a unit. A tower sees one more: R-FOG-01.
const SIGHT: usize = 2;
/// Nobody knows what it is. Who thinks about it takes it for free land.
const NEVER: Tile = Tile { land: true, side: None, cover: Cover::Empty, base_born: None, unit: None };

/// By tile, as it was seen last, without its unit. None where it never was.
type Memory = Vec<Option<Tile>>;

/// A state without it is all to be seen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fog {
    /// What each side has seen, by side.
    Lies(Box<[Memory; 4]>),
    /// The state is only what one side knows, and what it has of each tile. The base of a rival's land may stand where
    /// that side never looked.
    Known(Vec<Seen>),
}

impl Fog {
    pub(crate) fn blank(tiles: usize) -> Fog {
        Fog::Lies(Box::new(std::array::from_fn(|_| vec![None; tiles])))
    }

    /// From now on this state lies in fog, and each side knows what it has in sight.
    pub fn lay(state: &mut State) {
        state.fog = Some(Fog::blank(state.tiles.len()));
        look(state);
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
    let memory = match &state.fog {
        None => return vec![Seen::Now; state.tiles.len()],
        Some(Fog::Known(seen)) => return seen.clone(),
        Some(Fog::Lies(memory)) => memory,
    };
    let before = memory[side as usize].iter().map(|known| known.map_or(Seen::Never, |_| Seen::Before));
    sight(state, side)
        .into_iter()
        .zip(before)
        .map(|(now, before)| if now { Seen::Now } else { before })
        .collect()
}

/// The state as this side knows it. All questions of a player or a rival go here: R-FOG-03.
pub fn known(state: &State, side: Side) -> Cow<'_, State> {
    let Some(Fog::Lies(memory)) = &state.fog else { return Cow::Borrowed(state) };
    let seen = seen(state, side);
    let now: Vec<bool> = seen.iter().map(|seen| *seen == Seen::Now).collect();
    let tile =
        |at: TileId| if now[at] { state.tiles[at] } else { memory[side as usize][at].unwrap_or(NEVER) };
    let mut known = State {
        tiles: (0..state.tiles.len()).map(tile).collect(),
        stores: BTreeMap::new(),
        random: Random(0),
        fog: Some(Fog::Known(seen)),
        ..state.clone()
    };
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

/// Which tiles this side has in sight: R-FOG-01.
fn sight(state: &State, side: Side) -> Vec<bool> {
    let far = |tile: &Tile| match tile.cover {
        Cover::Tower | Cover::High if tile.side == Some(side) => SIGHT + 2,
        _ if tile.side == Some(side) || tile.unit.is_some_and(|unit| unit.side == side) => SIGHT + 1,
        _ => 0,
    };
    let mut left: Vec<usize> = state.tiles.iter().map(far).collect();
    for now in (2..=SIGHT + 2).rev() {
        for at in 0..left.len() {
            if left[at] == now {
                for &near in neighbours(state.n, at) {
                    left[near] = left[near].max(now - 1);
                }
            }
        }
    }
    left.into_iter().map(|left| left > 0).collect()
}

/// Each side remembers what it has in sight: R-FOG-02. A match that is over has no fog: R-FOG-07.
pub(crate) fn look(state: &mut State) {
    let Some(Fog::Lies(mut memory)) = state.fog.take_if(|fog| matches!(fog, Fog::Lies(_))) else { return };
    if state.winner.is_some() {
        return;
    }
    for &side in &state.sides {
        let now = sight(state, side);
        for (at, known) in memory[side as usize].iter_mut().enumerate() {
            let own = |tile: &Tile| tile.side == Some(side);
            let lost = known.as_ref().is_some_and(own) && !own(&state.tiles[at]);
            if now[at] || lost {
                *known = Some(remembered(state, at));
            }
        }
    }
    state.fog = Some(Fog::Lies(memory));
}

fn remembered(state: &State, at: TileId) -> Tile {
    Tile { unit: None, base_born: None, ..state.tiles[at] }
}

/// A command that is legal as far as its side knows, where something unseen stands in the way: R-FOG-04.
pub(crate) fn stop(state: &State, command: Command) -> Option<(State, Vec<Event>)> {
    if !matches!(state.fog, Some(Fog::Lies(_))) || act(&known(state, state.side), command).is_err() {
        return None;
    }
    let (mut next, mut events) = (state.clone(), Vec::new());
    let at = match command {
        Command::Move { from, to } => {
            let unit = Unit { acted: true, ..next.tiles[from].unit.take()? };
            let stop = before(state, from, to);
            next.tiles[stop].unit = Some(unit);
            events.extend((stop != from).then_some(Event::Moved { from, to: stop, unit }));
            to
        }
        // Nobody pays for a unit that does not get there.
        Command::Beyond { at, .. } => at,
        _ => return None,
    };
    events.push(Event::Stopped { at });
    if let Some(Fog::Lies(memory)) = &mut next.fog {
        for &near in neighbours(state.n, at).iter().chain([&at]) {
            memory[state.side as usize][near] = Some(remembered(state, near));
        }
    }
    Some((next, events))
}

/// The own tile from which a unit would have taken its last step, or where it stands if no such tile has room.
fn before(state: &State, from: TileId, to: TileId) -> TileId {
    let near = |at: TileId| neighbours(state.n, at);
    let beside = |at: &TileId| {
        let over = |&water: &TileId| !state.tiles[water].land && near(water).contains(&to);
        near(*at).contains(&to) || near(*at).iter().any(over)
    };
    let free = |at: &TileId| {
        let tile = state.tiles[*at];
        *at == from || (tile.unit.is_none() && tile.cover != Cover::Spires && !shut(tile, state.side))
    };
    let own =
        range(state, from, state.side).into_iter().filter(|at| state.tiles[*at].side == Some(state.side));
    [from].into_iter().chain(own).filter(free).find(beside).unwrap_or(from)
}
