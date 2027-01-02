//! What a position is worth to one side, in points. Ten points are one ore.

use std::collections::VecDeque;

use rules::{
    Cover, DRILL_EATS, Goal, Purchase, Rank, Realm, Side, Skill, State, Store, Tile, TileId, drill_gives,
    guard, needs, neighbours, price_in, realm, steps, yields,
};

pub(crate) const ORE: i64 = 10;
/// Ore up to here is worth its full points, more only a fifth: a rich realm spends.
const RESERVE: i64 = 10;
/// One ore more a turn: a purchase may take eight turns to pay back.
const ORE_A_TURN: i64 = 8 * ORE;
pub(crate) const ENERGY: i64 = 1;
const ENERGY_A_TURN: i64 = ORE_A_TURN / 4;
/// One energy less a turn: the store runs dry later.
const DRAIN: i64 = ORE_A_TURN;
pub(crate) const TILE: i64 = ENERGY_A_TURN;
/// What the next upkeep would lack: more than any unit is worth in a turn.
const LACK: i64 = 10 * ORE;
/// An own base that a rival can enter.
const OPEN_BASE: i64 = 15 * ORE;
/// An own base that a rival can come beside, and nobody can cut him off then.
const ALONE: i64 = OPEN_BASE / 2;
const RIVAL_BASE: i64 = 30 * ORE;
/// How many times as much a base of the player is where he only has to hold out, and what each step of an own unit to the
/// nearest one takes: 4 steps are as good as a tile.
const HUNTED: i64 = 3;
const HUNT: i64 = TILE / 4;
/// Each step too far from any land to claim.
const IDLE_STEP: i64 = ORE;
/// So many steps more than a walk for a unit that finds no land to claim, because all of it is guarded.
const SHUT: u32 = 5;
/// What a rival can enter next turn, beside a base: a drill, panels, a neck that holds the land together.
const OPEN_DRILL: i64 = 8 * ORE;
const OPEN_PANELS: i64 = 4 * ORE;
const OPEN_NECK: i64 = 4 * ORE;
/// At this hostility a rival's loss weighs as much as an own gain.
pub(crate) const EVEN: i64 = 50;

pub(crate) fn unit(rank: Rank) -> i64 {
    match rank {
        Rank::One => 2 * (TILE + ENERGY_A_TURN),
        Rank::Two => 16 * ORE,
        Rank::Three => 28 * ORE,
    }
}

fn ore(ore: i32) -> i64 {
    let ore = i64::from(ore);
    ORE * ore.min(RESERVE) + ORE / 5 * (ore - RESERVE).max(0)
}

pub(crate) fn value(state: &State, side: Side, hostility: u32) -> i64 {
    own(state, side) * EVEN - rivals(state, side) * i64::from(hostility)
}

fn own(state: &State, side: Side) -> i64 {
    let threats = threats(state, side);
    let tiles = state.tiles.iter().filter(|tile| tile.side == Some(side));
    let mut points = TILE * tiles.count() as i64 - idle(state, side) - hunt(state, side);
    for (&base, &store) in state.stores.iter().filter(|(at, _)| state.tiles[**at].side == Some(side)) {
        let realm = realm(state, base).expect("a base has a realm");
        points += next_turn(state, &realm, store);
        if threats[base].is_some() {
            points -= OPEN_BASE + ORE * i64::from(store.ore.max(0) / 4);
        } else if !answers(state, &realm, base, store, &threats) {
            points -= ALONE;
        }
    }
    for (at, tile) in state.tiles.iter().enumerate() {
        let Some(own) = tile.unit.filter(|u| u.side == side) else { continue };
        points += unit(own.rank);
        if threats[at].is_some_and(|rank| rank.takes(own.rank)) {
            points -= unit(own.rank) / 2;
        } else if cut_off(state, side, at, &threats) {
            // Less than a step to new land brings, or nobody would go on.
            points -= unit(own.rank) * 2 / 5;
        }
    }
    points
}

/// Whether one step of a rival would cut this unit off without room for a base: all land around it is full or
/// carries spires, but for one tile, and that one he can enter.
fn cut_off(state: &State, side: Side, at: TileId, threats: &[Option<Rank>]) -> bool {
    let mut land = vec![at];
    let mut way = None;
    let mut next = 0;
    while let Some(&from) = land.get(next) {
        next += 1;
        for &near in neighbours(state.n, from) {
            let tile = state.tiles[near];
            if tile.side != Some(side) || way == Some(near) || land.contains(&near) {
                continue;
            }
            if tile.unit.is_some() || tile.cover == Cover::Spires {
                land.push(near);
            } else if way.replace(near).is_some() {
                return false;
            }
        }
    }
    way.is_some_and(|way| threats[way].is_some())
}

/// Whether a rival who comes beside this base can be cut off behind his back: the one tile he comes from has to touch
/// own land beside the way he takes, near enough for a unit, or for a new one that the realm can pay.
fn answers(state: &State, realm: &Realm, base: TileId, store: Store, threats: &[Option<Rank>]) -> bool {
    let own = |at: TileId| state.tiles[at].side == Some(realm.side);
    let unit = |at: TileId| state.tiles[at].unit.is_some_and(|unit| unit.side == realm.side);
    let pays = store.ore >= price_in(state, realm, Purchase::Unit);
    neighbours(state.n, base).iter().filter(|&&at| threats[at] > Some(Rank::One)).all(|&at| {
        let foreign = |near: &&TileId| state.tiles[**near].side.is_some_and(|side| side != realm.side);
        let mut from = neighbours(state.n, at).iter().filter(foreign);
        let (Some(&back), None) = (from.next(), from.next()) else { return false };
        let doors = neighbours(state.n, back).iter().copied();
        let mut near: Vec<TileId> = doors.filter(|&door| door != at && own(door)).collect();
        if near.is_empty() || pays {
            return !near.is_empty();
        }
        let mut start = 0;
        for _ in 0..steps(state, realm.side) {
            let end = near.len();
            for i in start..end {
                for &next in neighbours(state.n, near[i]) {
                    if own(next) && next != at && !near.contains(&next) {
                        near.push(next);
                    }
                }
            }
            start = end;
        }
        near.into_iter().any(unit)
    })
}

/// What a claim may cost where all else is shut: a rival's land cut in two gets a new base, and once the last open
/// land is taken every unit has a far way.
pub(crate) fn cut(state: &State, side: Side, hostility: u32) -> i64 {
    let other = |tile: &&Tile| tile.cover == Cover::Base && tile.side.is_some_and(|s| s != side);
    let bases = state.tiles.iter().filter(other).count() as i64;
    idle(state, side) * EVEN + bases * RIVAL_BASE * i64::from(hostility)
}

/// What the units lose that stand too far from land to claim.
fn idle(state: &State, side: Side) -> i64 {
    let walk = steps(state, side);
    let guards = guards(state, side);
    // Without a tower the way to land is the same for every rank.
    let all = border(state, side, |_| true);
    let past = |rank: Rank| border(state, side, |at| guards[at].is_none_or(|guard| rank > guard));
    let ways = guards.iter().any(Option::is_some).then(|| [Rank::One, Rank::Two, Rank::Three].map(past));
    let far = state.tiles.iter().enumerate().map(|(at, tile)| {
        let Some(own) = tile.unit.filter(|u| u.side == side) else { return 0 };
        let steps = match &ways {
            Some(ways) => ways[own.rank as usize - 1][at].or(all[at].map(|_| walk + SHUT)),
            None => all[at],
        };
        i64::from(steps.unwrap_or(0).saturating_sub(walk))
    });
    IDLE_STEP * far.sum::<i64>()
}

/// Whether this side plays against one who only has to hold out: R-VIC-09.
fn hunts(state: &State, side: Side) -> bool {
    matches!(state.goal, Goal::Hold(_)) && side != Side::Red
}

/// What the units lose that stand far from the bases of who holds out.
fn hunt(state: &State, side: Side) -> i64 {
    if !hunts(state, side) {
        return 0;
    }
    let mut steps = vec![None; state.tiles.len()];
    let is_base =
        |at: &TileId| state.tiles[*at].cover == Cover::Base && state.tiles[*at].side == Some(Side::Red);
    let mut queue: VecDeque<TileId> = (0..steps.len()).filter(is_base).collect();
    queue.iter().for_each(|&at| steps[at] = Some(0));
    while let Some(at) = queue.pop_front() {
        for &near in neighbours(state.n, at) {
            if state.tiles[near].land && steps[near].is_none() {
                steps[near] = steps[at].map(|walked: i64| walked + 1);
                queue.push_back(near);
            }
        }
    }
    let own = (0..steps.len()).filter(|&at| state.tiles[at].unit.is_some_and(|unit| unit.side == side));
    HUNT * own.filter_map(|at| steps[at]).sum::<i64>()
}

/// The store now and what the end of the turn does to it, without asking who would go dark.
fn next_turn(state: &State, realm: &Realm, store: Store) -> i64 {
    let mut change = Store::default();
    let mut drills = 0;
    for &at in &realm.tiles {
        let tile = state.tiles[at];
        change += yields(state, realm.side, tile.cover);
        drills += i32::from(tile.cover == Cover::Drill);
        if let Some(own) = tile.unit.filter(|u| u.side == realm.side) {
            change -= own.rank.upkeep();
        }
    }
    let (ore_left, energy_left) = (store.ore + change.ore, store.energy + change.energy);
    let lack = (-ore_left).max(0) + (-energy_left).max(0);
    let running = (energy_left.max(0) / DRILL_EATS).min(drills);
    change += Store { ore: drill_gives(state, realm.side) * running, energy: -DRILL_EATS * running };
    let energy = i64::from(change.energy);
    ore(store.ore)
        + ENERGY * i64::from(store.energy)
        + ORE_A_TURN * i64::from(change.ore)
        + ENERGY_A_TURN * energy.max(0)
        + DRAIN * energy.min(0)
        - LACK * i64::from(lack)
}

/// Land, units, ore and bases of all others.
fn rivals(state: &State, side: Side) -> i64 {
    let other = |at: TileId| state.tiles[at].side.is_some_and(|s| s != side);
    let mut points = 0;
    for (at, tile) in state.tiles.iter().enumerate() {
        if other(at) {
            let hunted = hunts(state, side) && tile.side == Some(Side::Red);
            let base = if hunted { HUNTED * RIVAL_BASE } else { RIVAL_BASE };
            points += TILE + if tile.cover == Cover::Base { base } else { 0 };
        }
        points += tile.unit.filter(|u| u.side != side).map_or(0, |u| unit(u.rank));
    }
    let stores = state.stores.iter().filter(|(at, _)| other(**at));
    points + stores.map(|(_, store)| ore(store.ore)).sum::<i64>()
}

/// The points of what a tower with this rank would close on this tile: each own tile beside it that a rival
/// could enter now and not then. None where nothing dear is among them: a base, a drill, panels, a neck.
pub(crate) fn closes(state: &State, threats: &[Option<Rank>], at: TileId, rank: Rank) -> Option<i64> {
    let side = state.tiles[at].side?;
    let (mut dear, mut points) = (false, 0);
    for &near in neighbours(state.n, at).iter().chain([&at]) {
        let tile = state.tiles[near];
        if tile.side != Some(side) || threats[near].is_none_or(|threat| threat > rank) {
            continue;
        }
        let more = match tile.cover {
            Cover::Base => OPEN_BASE,
            Cover::Drill => OPEN_DRILL,
            Cover::Panels => OPEN_PANELS,
            Cover::Empty if neck(state, side, near) => OPEN_NECK,
            _ => 0,
        };
        dear |= more > 0;
        points += TILE + more;
    }
    dear.then_some(points)
}

/// Whether the own land around this tile falls apart without it.
fn neck(state: &State, side: Side, at: TileId) -> bool {
    let own: Vec<TileId> = neighbours(state.n, at)
        .iter()
        .copied()
        .filter(|&near| state.tiles[near].side == Some(side))
        .collect();
    let pairs = own.iter().enumerate().map(|(i, &one)| {
        own[i + 1..].iter().filter(|other| neighbours(state.n, one).contains(other)).count()
    });
    // They lie in a ring, so each two that touch make one part less.
    own.len() > pairs.sum::<usize>() + 1
}

/// How strongly each tile of the others is guarded, for units of this side.
fn guards(state: &State, side: Side) -> Vec<Option<Rank>> {
    let ram = state.learnt[side as usize].contains(&Skill::Ram);
    let mut guards = vec![None; state.tiles.len()];
    for (at, tile) in state.tiles.iter().enumerate() {
        let Some(owner) = tile.side.filter(|&owner| owner != side) else { continue };
        let Some(rank) = guard(state, at, owner) else { continue };
        let rank = if ram && rank == Rank::Two { Rank::One } else { rank };
        for &near in neighbours(state.n, at).iter().chain([&at]) {
            if state.tiles[near].side == Some(owner) {
                guards[near] = guards[near].max(Some(rank));
            }
        }
    }
    guards
}

/// The steps from each own tile, for units of one rank.
pub(crate) struct Front {
    /// To where they can take something.
    pub open: Vec<Option<u32>>,
    /// To where a tower holds them back.
    pub shut: Vec<Option<u32>>,
}

pub(crate) fn front(state: &State, side: Side, rank: Rank) -> Front {
    let guards = guards(state, side);
    Front {
        open: border(state, side, |at| needs(state, at, side).is_some_and(|need| need <= rank)),
        shut: border(state, side, |at| guards[at].is_some_and(|guard| rank <= guard)),
    }
}

/// Steps through own land to the nearest own tile beside land to claim, where it is open.
fn border(state: &State, side: Side, open: impl Fn(TileId) -> bool) -> Vec<Option<u32>> {
    let own = |at: TileId| state.tiles[at].side == Some(side);
    let mut steps = vec![None; state.tiles.len()];
    let mut queue = VecDeque::new();
    for at in (0..steps.len()).filter(|&at| own(at)) {
        if neighbours(state.n, at).iter().any(|&near| !own(near) && state.tiles[near].land && open(near)) {
            steps[at] = Some(0);
            queue.push_back((at, 0));
        }
    }
    while let Some((at, walked)) = queue.pop_front() {
        for &near in neighbours(state.n, at) {
            if own(near) && steps[near].is_none() {
                steps[near] = Some(walked + 1);
                queue.push_back((near, walked + 1));
            }
        }
    }
    steps
}

/// For each own tile, and each with an own unit, the strongest rival that could end its next move there or be bought
/// there: R-UNIT-01.
pub(crate) fn threats(state: &State, side: Side) -> Vec<Option<Rank>> {
    let mut strongest = vec![None; state.tiles.len()];
    for (start, tile) in state.tiles.iter().enumerate() {
        let Some(rival) = tile.unit.filter(|u| u.side != side) else { continue };
        let crosses = state.learnt[rival.side as usize].contains(&Skill::Crossing);
        let walk = steps(state, rival.side);
        let mut seen = vec![false; state.tiles.len()];
        seen[start] = true;
        let mut queue = VecDeque::from([(start, 0)]);
        while let Some((at, walked)) = queue.pop_front() {
            for &near in neighbours(state.n, at) {
                if state.tiles[near].side == Some(rival.side) {
                    if !seen[near] && walked < walk {
                        seen[near] = true;
                        queue.push_back((near, walked + 1));
                    }
                } else {
                    let over = crosses && !state.tiles[near].land;
                    let shores = if over { neighbours(state.n, near) } else { &[] };
                    let ours = |to: TileId| {
                        let tile = state.tiles[to];
                        tile.side == Some(side) || tile.unit.is_some_and(|u| u.side == side)
                    };
                    let weaker = |to: &TileId| strongest[*to] < Some(rival.rank);
                    let new: Vec<TileId> =
                        shores.iter().chain([&near]).copied().filter(|to| ours(*to) && weaker(to)).collect();
                    for to in new {
                        if needs(state, to, rival.side).is_some_and(|rank| rank <= rival.rank) {
                            strongest[to] = Some(rival.rank);
                        }
                    }
                }
            }
        }
    }
    for (&base, store) in &state.stores {
        let Some(rival) = realm(state, base).filter(|realm| realm.side != side) else { continue };
        if store.ore < price_in(state, &rival, Purchase::Unit) {
            continue;
        }
        for &to in rival.tiles.iter().flat_map(|&at| neighbours(state.n, at)) {
            if state.tiles[to].side == Some(side)
                && strongest[to].is_none()
                && needs(state, to, rival.side) == Some(Rank::One)
            {
                strongest[to] = Some(Rank::One);
            }
        }
    }
    strongest
}
