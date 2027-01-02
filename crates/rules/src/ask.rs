//! Questions about a state. None of them changes it.

use crate::act::{Command, Event, Refusal, apply};
use crate::board::neighbours;
use crate::fog::sees;
use crate::skill::{CALLUP, Skill, barters, energy, exists, knows, lessons, steps};
use crate::state::{Cover, Purchase, Rank, Realm, Side, State, Tile, TileId, Unit, realm, realms};
use crate::turn::end;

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
            list.extend(barters(state, at).is_ok().then_some(Command::Barter(at)));
        }
        let mut pay: Vec<TileId> = own
            .iter()
            .filter(|realm| touches(state, realm, at))
            .filter_map(|realm| {
                let base = realm.base?;
                order(state, realm, Command::Beyond { base, at }, at).is_ok().then_some(base)
            })
            .collect();
        pay.sort_unstable();
        list.extend(pay.into_iter().map(|base| Command::Beyond { base, at }));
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

/// R-UNIT-04, R-SKL-07, R-SKL-11 and R-SKL-12, whatever stands there. Water at the shore is in it.
pub fn range(state: &State, from: TileId, side: Side) -> Vec<TileId> {
    let mut found = walk(state, from, side);
    if knows(state, side, Skill::Gate) {
        for at in gates(state, from, side) {
            if !found.contains(&at) {
                found.push(at);
            }
        }
    }
    found.retain(|&at| at != from);
    found
}

/// The two towers through which a unit of this side gets from one tile to another, None where it can walk: R-SKL-11.
pub fn gate(state: &State, from: TileId, to: TileId, side: Side) -> Option<[TileId; 2]> {
    let through = knows(state, side, Skill::Gate)
        && !walk(state, from, side).contains(&to)
        && gates(state, from, side).contains(&to);
    let tower = |at: TileId| {
        let own = |near: &TileId| state.tiles[*near].side == Some(side);
        neighbours(state.n, at).iter().copied().find(|near| own(near) && is_tower(state, *near))
    };
    through.then(|| Some([tower(from)?, tower(to)?]))?
}

/// The same as `range` without a gate, and the tile itself.
fn walk(state: &State, from: TileId, side: Side) -> Vec<TileId> {
    let steps = steps(state, side);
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
            if !seen[near] && (!own || walked < steps) {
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
                    found.push((far, steps + 1));
                }
            }
        }
    }
    found.into_iter().map(|(at, _)| at).collect()
}

fn is_tower(state: &State, at: TileId) -> bool {
    matches!(state.tiles[at].cover, Cover::Tower | Cover::High)
}

/// For a unit beside a tower of its realm: the tiles of the realm beside any of its towers.
fn gates(state: &State, from: TileId, side: Side) -> Vec<TileId> {
    let realm = realm(state, from).filter(|realm| realm.side == side);
    let tiles = realm.map_or(Vec::new(), |realm| realm.tiles);
    let gate = |at: TileId| {
        neighbours(state.n, at).iter().any(|near| is_tower(state, *near) && tiles.contains(near))
    };
    if !gate(from) {
        return Vec::new();
    }
    tiles.iter().copied().filter(|&at| gate(at)).collect()
}

/// Land beside the realm that is not its side's, over one tile of water too for who knows Crossing: R-UNIT-01, R-SKL-07.
/// Whatever stands there. Lowest id first.
pub fn beside(state: &State, realm: &Realm) -> Vec<TileId> {
    (0..state.tiles.len()).filter(|&at| touches(state, realm, at)).collect()
}

/// Whether this tile is in it.
pub(crate) fn touches(state: &State, realm: &Realm, at: TileId) -> bool {
    let near = |at: TileId| neighbours(state.n, at).iter();
    let beside = |at: TileId| near(at).any(|next| realm.tiles.binary_search(next).is_ok());
    let water = |next: &TileId| !state.tiles[*next].land && beside(*next);
    let over = || knows(state, realm.side, Skill::Crossing) && near(at).any(water);
    state.tiles[at].land && state.tiles[at].side != Some(realm.side) && (beside(at) || over())
}

/// Whether what stands on the tile lets the unit in.
pub(crate) fn enter(state: &State, unit: Unit, to: TileId) -> Result<(), Refusal> {
    if !sees(state, unit.side, to) {
        return Err(Refusal::Unseen);
    }
    if state.tiles[to].unit.is_some_and(|other| other.side == unit.side) {
        return Err(Refusal::Occupied);
    }
    if shut(state.tiles[to], unit.side) {
        return Err(Refusal::NoRoom);
    }
    match needs(state, to, unit.side) {
        Some(rank) if unit.rank >= rank => Ok(()),
        _ => Err(Refusal::Forbidden),
    }
}

/// Whether the side's own base or tower leaves no room for a unit here: R-UNIT-11.
fn shut(tile: Tile, side: Side) -> bool {
    tile.side == Some(side) && matches!(tile.cover, Cover::Base | Cover::Tower | Cover::High)
}

/// The highest rank that a tower of this side here stops, on its tile and beside it: R-GRD-02, R-GRD-03, R-GRD-05.
pub fn guard(state: &State, from: TileId, side: Side) -> Option<Rank> {
    let tile = state.tiles[from];
    match tile.cover {
        Cover::Tower if tile.side == Some(side) => Some(Rank::Two),
        Cover::High if tile.side == Some(side) && lit(state, from) => Some(Rank::Three),
        _ => None,
    }
}

/// Whether the realm of this high tower has energy: R-GRD-06.
pub fn lit(state: &State, at: TileId) -> bool {
    let base = realm(state, at).and_then(|realm| realm.base);
    // In what a side knows, a high tower whose base is out of sight has a store of its own: `known`.
    state.stores.get(&base.unwrap_or(at)).is_some_and(|store| store.energy > 0)
}

/// The lowest rank with which a unit of this side enters this tile, None where nobody does.
/// R-UNIT-05 to R-UNIT-07, R-UNIT-11, R-GRD-01, R-SKL-13.
pub fn needs(state: &State, at: TileId, side: Side) -> Option<Rank> {
    let tile = state.tiles[at];
    if shut(tile, side) {
        return None;
    }
    let rival = match tile.unit.filter(|unit| unit.side != side).map(|unit| unit.rank) {
        None => Rank::One,
        Some(Rank::One) => Rank::Two,
        Some(Rank::Two | Rank::Three) => Rank::Three,
    };
    let Some(owner) = tile.side.filter(|&owner| owner != side) else {
        return Some(if tile.side.is_none() { rival.max(built(tile.cover)) } else { rival });
    };
    let guards = neighbours(state.n, at).iter().chain([&at]).filter_map(|&near| guard(state, near, owner));
    let past = match guards.max() {
        None => Rank::One,
        Some(Rank::Two) if !knows(state, side, Skill::Ram) => Rank::Three,
        Some(Rank::One | Rank::Two) => Rank::Two,
        Some(Rank::Three) => return None,
    };
    Some(rival.max(past).max(built(tile.cover)))
}

/// The rank that enters what is built, whether it guards or not: R-UNIT-06.
fn built(cover: Cover) -> Rank {
    match cover {
        Cover::Empty | Cover::Panels | Cover::Spires => Rank::One,
        Cover::Drill | Cover::Base | Cover::Tower | Cover::High => Rank::Two,
    }
}

/// Ore for a purchase in the realm of this tile, None where nobody owns it.
pub fn price(state: &State, what: Purchase, at: TileId) -> Option<i32> {
    realm(state, at).map(|realm| price_in(state, &realm, what))
}

/// R-BLD-01, R-BLD-02, R-BLD-04, R-BLD-05, R-UNIT-01, R-UNIT-08, R-UNIT-09, R-SKL-20.
pub fn price_in(state: &State, realm: &Realm, what: Purchase) -> i32 {
    let tiles = || realm.tiles.iter().map(|&t| state.tiles[t]);
    let covers = |cover| tiles().filter(|t| t.cover == cover).count() as i32;
    let units = |rank| tiles().filter_map(|t| t.unit).filter(|u| u.rank >= rank).count() as i32;
    match what {
        Purchase::Unit if knows(state, realm.side, Skill::Callup) => CALLUP.min(1 + units(Rank::One)),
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

/// Whether the realm, which holds the tile or lies beside it, can buy this there.
pub(crate) fn order(state: &State, realm: &Realm, command: Command, at: TileId) -> Result<Order, Refusal> {
    let base = realm.base.ok_or(Refusal::NoBase)?;
    let tile = state.tiles[at];
    let what = match command {
        Command::Panels(_) | Command::Drill(_) | Command::Tower(_) if tile.cover != Cover::Empty => {
            return Err(Refusal::NotEmpty);
        }
        Command::Tower(_) if tile.unit.is_some() => return Err(Refusal::Occupied),
        Command::Panels(_) => Purchase::Panels,
        Command::Drill(_) => Purchase::Drill,
        Command::Tower(_) => Purchase::Tower,
        Command::High(_) if tile.cover != Cover::Tower => return Err(Refusal::NoTower),
        Command::High(_) => Purchase::High,
        Command::Unit(_) if tile.unit.is_some() => return Err(Refusal::Occupied),
        Command::Unit(_) if shut(tile, realm.side) => return Err(Refusal::NoRoom),
        Command::Unit(_) => Purchase::Unit,
        Command::Beyond { .. } => {
            let new =
                Unit { side: realm.side, rank: Rank::One, born: state.turn, acted: false, ember: false };
            enter(state, new, at)?;
            Purchase::Unit
        }
        Command::Rank(_)
        | Command::Move { .. }
        | Command::Learn(..)
        | Command::Again(_)
        | Command::Barter(_)
        | Command::End => {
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
        // New land and spires that go give a unit its energy, so there every place counts.
        let sells = |&command: &Command| apply(state, command).is_ok_and(|(next, _)| dark(&next) <= dark_now);
        if realm.base.is_some_and(|base| recruits(state, realm, base).any(|command| sells(&command))) {
            useful.bases.extend(realm.base);
        } else {
            let built = good(Command::Panels).or_else(|| good(Command::Drill));
            useful.land.extend(built.or_else(|| shuts(state, realm)));
        }
    }
    useful
}

/// The commands that buy a unit from this base, wherever it stands then. Not all of them are legal.
pub fn recruits(state: &State, realm: &Realm, base: TileId) -> impl Iterator<Item = Command> {
    let beyond = beside(state, realm).into_iter().map(move |at| Command::Beyond { base, at });
    realm.tiles.clone().into_iter().map(Command::Unit).chain(beyond)
}

/// Where a tower can be built that closes a tile of the realm to a rival's unit. It does not stop rank 3.
fn shuts(state: &State, realm: &Realm) -> Option<TileId> {
    let builds = |at: &TileId| order(state, realm, Command::Tower(*at), *at).is_ok();
    let mut places = realm.tiles.iter().copied().filter(builds).peekable();
    places.peek()?;
    let rival = |at: &TileId| {
        state.tiles[*at].unit.is_some_and(|unit| unit.side != realm.side && unit.rank < Rank::Three)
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
    // What the level lets happen then is not foretold.
    let (next, events) = if state.winner.is_some() { (state.clone(), Vec::new()) } else { end(state) };
    Forecast { wins: next.winner == Some(state.side), state: next, events }
}
