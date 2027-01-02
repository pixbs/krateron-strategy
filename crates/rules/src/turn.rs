//! The end of a turn: R-TURN-02.

use std::cmp::Reverse;

use crate::act::Event;
use crate::board::neighbours;
use crate::fog::look;
use crate::midway::{comes, happen};
use crate::skill::{Skill, knows};
use crate::state::{Cover, Goal, Realm, Side, State, Store, TileId, Unit, living, realms};
use crate::tie::{shut_in, tie};

/// Energy a drill takes a turn: R-ECO-04.
pub const DRILL_EATS: i32 = 3;
/// Energy a high tower takes a turn: R-BLD-06.
pub const HIGH_EATS: i32 = 3;
/// Ore a running drill gives a turn: R-ECO-04.
pub const DRILL_GIVES: i32 = 2;

/// Percent of the land and own turns in a row, for a rival where the goal is no land: R-VIC-03.
pub const RIVAL_WINS: (u32, u32) = (60, 3);

/// Ore a running drill of this side gives a turn: R-SKL-10.
pub fn drill_gives(state: &State, side: Side) -> i32 {
    DRILL_GIVES + i32::from(knows(state, side, Skill::Deep))
}

/// What a tile of this side gives a turn by itself: `income`, and R-SKL-15.
pub fn yields(state: &State, side: Side, cover: Cover) -> Store {
    let mut gives = income(cover);
    gives.energy += i32::from(cover == Cover::Panels && knows(state, side, Skill::Bright));
    gives
}

/// What a tile gives a turn by itself: R-ECO-01 to R-ECO-03, R-ECO-06. A high tower takes: R-BLD-06.
pub fn income(cover: Cover) -> Store {
    match cover {
        Cover::Empty => Store { ore: 0, energy: 1 },
        Cover::Base => Store { ore: 1, energy: 1 },
        Cover::Panels => Store { ore: 0, energy: 2 },
        Cover::High => Store { ore: 0, energy: -HIGH_EATS },
        Cover::Drill | Cover::Spires | Cover::Tower => Store::default(),
    }
}

pub(crate) fn end(state: &State) -> (State, Vec<Event>) {
    finish(state, false)
}

/// The end of a turn of red that does not take the win: R-VIC-05.
pub fn go_on(state: &State) -> (State, Vec<Event>) {
    let (mut next, mut events) = finish(state, true);
    happen(&mut next, &mut events);
    look(&mut next, Some(state.side));
    (next, events)
}

/// All land is red, in a level that started with two sides or more: R-VIC-06.
pub fn is_whole(state: &State) -> bool {
    state.sides.len() > 1 && state.tiles.iter().all(|tile| !tile.land || tile.side == Some(Side::Red))
}

fn finish(state: &State, goes_on: bool) -> (State, Vec<Event>) {
    let mut state = state.clone();
    let mut events = Vec::new();
    let side = state.side;
    state.again.clear();
    for realm in realms(&state).iter().filter(|realm| realm.side == side) {
        if let Some(base) = realm.base {
            settle(&mut state, realm, base, &mut events);
        }
    }

    let order = match living(&state) {
        none if none.is_empty() => state.sides.clone(),
        some => some,
    };
    let after = order.iter().position(|&s| s == side).unwrap_or(0) + 1;
    let round_done = after == order.len();
    if round_done {
        grow(&mut state, &mut events);
    }
    state.winner = winner(&mut state, &events).filter(|&side| !(goes_on && side == Side::Red));
    if round_done {
        state.turn += 1;
        if !shut_in(&state) {
            state.since = state.turn;
        }
        let most = tie(&state);
        // Only the second time, so that everybody has a turn in which he knows.
        if state.shut {
            state.winner = state.winner.or(most);
        }
        state.shut = most.is_some();
    } else if state.winner.is_some() {
        state.shut = false;
    }
    if let Some(side) = state.winner {
        events.push(Event::Won { side });
        return (state, events);
    }
    state.side = order[after % order.len()];
    let next = state.side;
    for unit in state.tiles.iter_mut().filter_map(|t| t.unit.as_mut()).filter(|u| u.side == next) {
        unit.acted = false;
    }
    events.push(Event::Turn { side: next, turn: state.turn });
    (state, events)
}

/// Income, then upkeep, then drills.
pub(crate) fn settle(state: &mut State, realm: &Realm, base: TileId, events: &mut Vec<Event>) {
    let side = realm.side;
    let before = state.stores.get(&base).copied().unwrap_or_default();
    let mut store = before;
    let mut high = 0;
    let mut drills = Vec::new();
    let mut units = Vec::new();
    for &at in &realm.tiles {
        let tile = state.tiles[at];
        let gain = yields(state, side, tile.cover);
        store += gain;
        state.earned[side as usize] += gain.ore;
        match tile.cover {
            Cover::Drill => drills.push(at),
            Cover::High => high -= gain.energy,
            _ => {}
        }
        units.extend(tile.unit.filter(|u| u.side == side).map(|unit| (at, unit)));
    }

    // R-UNIT-03.
    units.sort_by_key(|&(at, unit)| (Reverse(unit.rank), unit.born, at));
    for (_, unit) in &units {
        store -= unit.rank.upkeep();
    }
    let embers = knows(state, side, Skill::Ember);
    for (at, unit) in units {
        let pays = store.ore >= 0 && store.energy >= 0;
        let ember = !pays && embers && !unit.ember;
        state.tiles[at].unit = Some(Unit { ember, ..unit });
        if pays {
            continue;
        }
        store += unit.rank.upkeep();
        if ember {
            continue;
        }
        state.tiles[at].unit = None;
        state.lost[side as usize] += 1;
        events.push(Event::Dark { at, unit });
    }
    // R-BLD-06: what high towers take makes no debt.
    store.energy += (-store.energy).clamp(0, high);

    let gives = drill_gives(state, side);
    for at in drills {
        if store.energy >= DRILL_EATS {
            store += Store { ore: gives, energy: -DRILL_EATS };
            state.earned[side as usize] += gives;
        } else {
            events.push(Event::Idle { at, side });
        }
    }
    state.stores.insert(base, store);
    store -= before;
    events.push(Event::Income { at: base, side, change: store });
}

/// Whether a unit on this tile lacks ore at the end of this turn, and not energy: a rank 3 eats both, R-UNIT-02.
pub fn lacks_ore(state: &State, at: TileId) -> bool {
    let Some(realm) = crate::realm(state, at) else { return false };
    let mut store = realm.base.and_then(|base| state.stores.get(&base).copied()).unwrap_or_default();
    for tile in realm.tiles.iter().map(|at| state.tiles[*at]) {
        store += yields(state, realm.side, tile.cover);
        if let Some(unit) = tile.unit.filter(|unit| unit.side == realm.side) {
            store -= unit.rank.upkeep();
        }
    }
    store.energy >= 0 && store.ore < 0
}

/// Whether spires can grow here: R-FOR-03, R-SKL-17.
pub(crate) fn feeds(state: &State, at: TileId) -> bool {
    let tile = state.tiles[at];
    let tended = tile.side.is_some_and(|side| knows(state, side, Skill::Gardener));
    tile.land && tile.cover == Cover::Empty && tile.unit.is_none() && !tended
}

/// R-FOR-03.
fn grow(state: &mut State, events: &mut Vec<Event>) {
    let spires: Vec<TileId> =
        (0..state.tiles.len()).filter(|&t| state.tiles[t].cover == Cover::Spires).collect();
    for from in spires {
        if !state.random.chance(state.spires) {
            continue;
        }
        let near = neighbours(state.n, from).iter().copied();
        let free: Vec<TileId> = near.filter(|&at| feeds(state, at)).collect();
        if !free.is_empty() {
            let to = state.random.pick(&free);
            state.tiles[to].cover = Cover::Spires;
            events.push(Event::Spread { from, to });
        }
    }
}

/// R-VIC-01 to R-VIC-03 and R-VIC-09, for the side that ends its turn. `events` are those of this turn.
fn winner(state: &mut State, events: &[Event]) -> Option<Side> {
    let side = state.side;
    let living = living(state);
    let share = match state.goal {
        Goal::Land { percent, turns } => Some((percent, turns)),
        _ if side != Side::Red => Some(RIVAL_WINS),
        _ => None,
    };
    let mut held = false;
    if let Some((percent, turns)) = share {
        let land = state.tiles.iter().filter(|t| t.land).count();
        let own = state.tiles.iter().filter(|t| t.side == Some(side)).count();
        let holds = living.contains(&side) && own * 100 >= percent as usize * land;
        let streak = &mut state.streak[side as usize];
        *streak = if holds { *streak + 1 } else { 0 };
        held = *streak >= turns.max(1);
    }
    if state.sides.len() > 1 && living.len() == 1 && !state.sides.iter().any(|&side| comes(state, side)) {
        return Some(living[0]);
    }
    let mut change = Store::default();
    let mut dark = false;
    for event in events {
        match event {
            Event::Income { change: part, .. } => change += *part,
            Event::Dark { .. } => dark = true,
            _ => {}
        }
    }
    let lit = side == Side::Red && !dark;
    let met = match state.goal {
        _ if held => true,
        Goal::Land { .. } => false,
        Goal::Energy(more) => lit && change.energy >= more,
        Goal::Ore(more) => lit && change.ore >= more,
        Goal::Hold(rounds) => side == Side::Red && living.contains(&side) && state.turn >= rounds,
    };
    met.then_some(side)
}
