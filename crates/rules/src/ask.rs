//! Questions about a state. None of them changes it.

use crate::act::{Command, Event, Refusal, apply};
use crate::board::neighbours;
use crate::skill::{Skill, energy, exists, knows, lessons};
use crate::state::{Cover, Purchase, Rank, Realm, STEPS, Side, State, TileId, Unit, realm, realms};

/// Every command the side to move may give, in the order the golden logs use.
pub fn legal(state: &State) -> Vec<Command> {
    if state.winner.is_some() {
        return Vec::new();
    }
    let own: Vec<Realm> = realms(state).into_iter().filter(|r| r.side == state.side).collect();
    let mut list = Vec::new();
    for at in 0..state.tiles.len() {
        if state.tiles[at].unit.is_some_and(|u| u.side == state.side) {
            list.extend(reach(state, at).into_iter().map(|to| Command::Move { from: at, to }));
            list.extend(energy(state, at).is_ok().then_some(Command::Again(at)));
        }
        if let Some(realm) = own.iter().find(|r| r.tiles.binary_search(&at).is_ok()) {
            let wishes = [
                Command::Rank,
                Command::Unit,
                Command::Panels,
                Command::Drill,
                Command::Tower,
                Command::High,
            ];
            let wishes = wishes.into_iter().map(|wish| wish(at));
            list.extend(wishes.filter(|&wish| order(state, realm, wish, at).is_ok()));
            list.extend(lessons(state, at).map(|skill| Command::Learn(at, skill)));
        }
    }
    list.push(Command::End);
    list
}

/// Tiles the unit on this tile may move to, lowest id first. For a rival's unit: on its next turn.
pub fn reach(state: &State, from: TileId) -> Vec<TileId> {
    let Some(unit) = state.tiles.get(from).and_then(|t| t.unit) else { return Vec::new() };
    if unit.acted && unit.side == state.side {
        return Vec::new();
    }
    let mut tiles = range(state, from, unit.side);
    tiles.retain(|&to| state.tiles[to].land && enter(state, unit, to).is_ok());
    tiles.sort_unstable();
    tiles
}

/// R-UNIT-04 and R-SKL-07, whatever stands there. Water at the shore is in it.
pub fn range(state: &State, from: TileId, side: Side) -> Vec<TileId> {
    let mut seen = vec![false; state.tiles.len()];
    seen[from] = true;
    let mut found = vec![(from, 0)];
    let mut next = 0;
    while let Some(&(at, walked)) = found.get(next) {
        next += 1;
        if at != from && state.tiles[at].side != Some(side) {
            continue;
        }
        for &near in neighbours(state.n, at) {
            let own = state.tiles[near].side == Some(side);
            if !seen[near] && (!own || walked < STEPS) {
                seen[near] = true;
                found.push((near, walked + 1));
            }
        }
    }
    if knows(state, side, Skill::Crossing) {
        for shore in 1..found.len() {
            let water = found[shore].0;
            if state.tiles[water].land {
                continue;
            }
            for &far in neighbours(state.n, water) {
                if !seen[far] && state.tiles[far].land {
                    seen[far] = true;
                    found.push((far, STEPS + 1));
                }
            }
        }
    }
    found.into_iter().skip(1).map(|(at, _)| at).collect()
}

/// Whether what stands on the tile lets the unit in.
pub(crate) fn enter(state: &State, unit: Unit, to: TileId) -> Result<(), Refusal> {
    if state.tiles[to].unit.is_some_and(|other| other.side == unit.side) {
        return Err(Refusal::Occupied);
    }
    match needs(state, to, unit.side) {
        Some(rank) if unit.rank < rank => Err(Refusal::Forbidden),
        _ => Ok(()),
    }
}

/// The rank with which this side guards its tiles beside this one, by what it has here:
/// R-GRD-02 to R-GRD-05, R-SKL-06.
pub fn guard(state: &State, from: TileId, side: Side) -> Option<Rank> {
    let tile = state.tiles[from];
    let tower = match tile.cover {
        Cover::Tower => Some(Rank::One),
        Cover::High => Some(Rank::Two),
        _ => None,
    };
    let unit = tile.unit.filter(|unit| unit.side == side && knows(state, side, Skill::Guard));
    tower.filter(|_| tile.side == Some(side)).max(unit.map(|unit| unit.rank))
}

/// The rank a unit of this side needs to enter this tile, None if it is open to all.
/// R-UNIT-05 to R-UNIT-07, R-GRD-01.
pub fn needs(state: &State, at: TileId, side: Side) -> Option<Rank> {
    let tile = state.tiles[at];
    let taker = |rank| match rank {
        Rank::One => Rank::Two,
        Rank::Two | Rank::Three => Rank::Three,
    };
    let rival = tile.unit.filter(|u| u.side != side).map(|u| taker(u.rank));
    let guarded = tile
        .side
        .filter(|&owner| owner != side)
        .and_then(|owner| neighbours(state.n, at).iter().filter_map(|&near| guard(state, near, owner)).max());
    let built = match tile.cover {
        _ if tile.side == Some(side) => None,
        Cover::Drill | Cover::Base | Cover::Tower => Some(Rank::Two),
        Cover::High => Some(Rank::Three),
        Cover::Empty | Cover::Panels | Cover::Spires => None,
    };
    rival.max(guarded.map(taker)).max(built)
}

/// Ore for a purchase in the realm of this tile, None where nobody owns it.
pub fn price(state: &State, what: Purchase, at: TileId) -> Option<i32> {
    realm(state, at).map(|realm| price_in(state, &realm, what))
}

/// R-BLD-01, R-BLD-02, R-BLD-04, R-BLD-05, R-UNIT-01, R-UNIT-08, R-UNIT-09.
fn price_in(state: &State, realm: &Realm, what: Purchase) -> i32 {
    let tiles = || realm.tiles.iter().map(|&t| state.tiles[t]);
    let covers = |cover| tiles().filter(|t| t.cover == cover).count() as i32;
    let units = |rank| tiles().filter_map(|t| t.unit).filter(|u| u.rank >= rank).count() as i32;
    match what {
        Purchase::Unit => 1 + units(Rank::One),
        Purchase::Rank2 => 1 + units(Rank::Two),
        Purchase::Rank3 => 2 + 2 * units(Rank::Three),
        Purchase::Panels => 1 + covers(Cover::Panels),
        Purchase::Drill => 2 + covers(Cover::Drill),
        // The first is free: the way to towers is dear enough.
        Purchase::Tower => match covers(Cover::Tower) + covers(Cover::High) {
            0 => 0,
            towers => 2 + towers,
        },
        Purchase::High => 3 + covers(Cover::High),
    }
}

pub(crate) struct Order {
    pub what: Purchase,
    pub base: TileId,
    pub price: i32,
}

/// Whether the realm, which holds the tile, can buy this there.
pub(crate) fn order(state: &State, realm: &Realm, command: Command, at: TileId) -> Result<Order, Refusal> {
    let base = realm.base.ok_or(Refusal::NoBase)?;
    let tile = state.tiles[at];
    let what = match command {
        Command::Panels(_) | Command::Drill(_) | Command::Tower(_) if tile.cover != Cover::Empty => {
            return Err(Refusal::NotEmpty);
        }
        Command::Panels(_) => Purchase::Panels,
        Command::Drill(_) => Purchase::Drill,
        Command::Tower(_) => Purchase::Tower,
        Command::High(_) if tile.cover != Cover::Tower => return Err(Refusal::NoTower),
        Command::High(_) => Purchase::High,
        Command::Unit(_) if tile.unit.is_some() => return Err(Refusal::Occupied),
        Command::Unit(_) => Purchase::Unit,
        Command::Rank(_) | Command::Move { .. } | Command::Learn(..) | Command::Again(_) | Command::End => {
            let unit = tile.unit.filter(|u| u.side == state.side).ok_or(Refusal::NoUnit)?;
            match unit.rank {
                _ if unit.acted => return Err(Refusal::AlreadyActed),
                Rank::One => Purchase::Rank2,
                Rank::Two => Purchase::Rank3,
                Rank::Three => return Err(Refusal::MaxRank),
            }
        }
    };
    exists(state, what)?;
    let price = price_in(state, realm, what);
    let ore = state.stores.get(&base).map_or(0, |store| store.ore);
    if ore < price {
        return Err(Refusal::CannotAfford { price, ore });
    }
    Ok(Order { what, base, price })
}

/// What is worth a tap now: `docs/play.md`, Four signals.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Useful {
    /// Units that can claim, fight or rank up.
    pub units: Vec<TileId>,
    /// Bases that can sell a unit that makes no unit go dark.
    pub bases: Vec<TileId>,
    /// Where no base calls: an own tile for something that is built there. Panels or a drill that make no unit go dark,
    /// or a tower that shuts a rival's unit out.
    pub land: Vec<TileId>,
}

pub fn useful(state: &State) -> Useful {
    let mut useful = Useful::default();
    if state.winner.is_some() {
        return useful;
    }
    let side = state.side;
    let gains = |to: &TileId| {
        let tile = state.tiles[*to];
        tile.side != Some(side) || tile.unit.is_some()
    };
    for at in 0..state.tiles.len() {
        if state.tiles[at].unit.is_some_and(|u| u.side == side)
            && (reach(state, at).iter().any(gains) || apply(state, Command::Rank(at)).is_ok())
        {
            useful.units.push(at);
        }
    }
    let dark =
        |state: &State| forecast(state).events.iter().filter(|e| matches!(e, Event::Dark { .. })).count();
    let dark_now = dark(state);
    for realm in realms(state).iter().filter(|r| r.side == side) {
        // Where in the realm a thing is bought changes nothing about its energy: one try is enough.
        let good = |wish: fn(TileId) -> Command| {
            let at = realm.tiles.iter().copied().find(|&at| order(state, realm, wish(at), at).is_ok())?;
            let (next, _) = apply(state, wish(at)).ok()?;
            (dark(&next) <= dark_now).then_some(at)
        };
        if good(Command::Unit).is_some() {
            useful.bases.extend(realm.base);
        } else {
            let built = good(Command::Panels).or_else(|| good(Command::Drill));
            useful.land.extend(built.or_else(|| shuts(state, realm)));
        }
    }
    useful
}

/// Where a tower can be built that closes a tile of the realm to a rival's unit. It stops only rank 1.
fn shuts(state: &State, realm: &Realm) -> Option<TileId> {
    let builds = |at: &TileId| order(state, realm, Command::Tower(*at), *at).is_ok();
    let mut places = realm.tiles.iter().copied().filter(builds).peekable();
    places.peek()?;
    let rival = |at: &TileId| {
        state.tiles[*at].unit.is_some_and(|unit| unit.side != realm.side && unit.rank == Rank::One)
    };
    let open: Vec<TileId> =
        (0..state.tiles.len()).filter(rival).flat_map(|from| reach(state, from)).collect();
    let own = |at: &TileId| realm.tiles.contains(at) && open.contains(at);
    places.find(|at| own(at) || neighbours(state.n, *at).iter().any(own))
}

/// The turn ended on a copy: the next stores, who goes dark, which drills stand still.
/// Where spires spread is in it too, and is not for the player's eyes.
pub struct Forecast {
    pub state: State,
    pub events: Vec<Event>,
    /// The side to move wins with this turn.
    pub wins: bool,
}

pub fn forecast(state: &State) -> Forecast {
    let (next, events) = apply(state, Command::End).unwrap_or_else(|_| (state.clone(), Vec::new()));
    Forecast { wins: next.winner == Some(state.side), state: next, events }
}
