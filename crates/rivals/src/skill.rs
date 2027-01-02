//! What a skill is worth to a rival: `docs/more.md`, The rival. A state just after learning looks no better,
//! so a skill is scored by what it opens, less its price.

use rules::{
    BARTER, CALLUP, Command, Cover, Event, Purchase, Rank, Rival, SALVAGE, Skill, State, TileId, apply,
    beside, forecast, learnable, neighbours, price, reach, realm, skill_price,
};

use crate::value::{self, ENERGY, EVEN, ORE, TILE, closes, threats, value};

/// A rival's unit of rank 2 or 3 so near to own land asks for an answer. At 3 tiles the answer came too late:
/// 4 ore are four turns, and it walks a tile a turn.
const SIGHT: usize = 6;
/// How much more the first skill counts in the chain a rival likes.
const LIKED: i64 = 2;
/// More than anything else is worth.
const NEED: i64 = 1000 * ORE * EVEN;
/// Ore to try with what a skill opens: up to here ore has its full worth.
const TRY: i32 = 10;
/// So many turns what a skill brings each turn is counted: a purchase may take as long to pay back.
const TURNS: i64 = 8;
const RANKS: [Skill; 2] = [Skill::Rank2, Skill::Rank3];

/// None where the next upkeep would lack.
pub(crate) fn learn(state: &State, rival: Rival, base: TileId, skill: Skill) -> Option<i64> {
    let (next, _) = apply(state, Command::Learn(base, skill)).expect("the command is legal");
    if lacks(&next) {
        return None;
    }
    let need = if needed(state) == Some(skill) { NEED } else { 0 };
    let worth = worth(state, rival, base, skill);
    // The first tower waits until nothing else is worth its price: who saved for it lost.
    Some(if skill == Skill::Tower { worth.min(EVEN) } else { need + worth })
}

/// Whether a unit goes dark at the end of this turn.
pub(crate) fn lacks(state: &State) -> bool {
    forecast(state).events.iter().any(|event| matches!(event, Event::Dark { .. }))
}

/// The chain a rival likes makes its first skill, so that not every match begins the same.
pub(crate) fn liked(state: &State, chain: Skill, skill: Skill, score: i64) -> i64 {
    let first = state.learnt[state.side as usize].is_empty();
    if first && skill.place().0 == chain.place().0 { LIKED * score } else { score }
}

/// The score of the best skill that the next turn can pay and this one cannot.
pub(crate) fn wish(state: &State, rival: Rival, chain: Skill) -> Option<i64> {
    let side = state.side;
    let learnt = &state.learnt[side as usize];
    let next = |skill: &Skill| !learnt.contains(skill) && skill.before().is_none_or(|b| learnt.contains(&b));
    if !learnable(state, side).iter().any(next) {
        return None;
    }
    let after = forecast(state).state;
    let need = needed(state).filter(|&skill| skill == Skill::Rank2);
    let mut best = None;
    for (&base, store) in state.stores.iter().filter(|(at, _)| state.tiles[**at].side == Some(side)) {
        let gain = after.stores.get(&base).map_or(0, |after| after.ore) - store.ore;
        for &skill in learnable(state, side).iter().filter(|skill| next(skill) && **skill != Skill::Tower) {
            let lacks = skill_price(state, side, skill) - store.ore;
            if lacks > 0 && lacks <= gain {
                let need = if need == Some(skill) { NEED } else { 0 };
                let score = need + worth(state, rival, base, skill);
                best = best.max(Some(liked(state, chain, skill, score)));
            }
        }
    }
    best
}

/// What a skill opens less its price. The price counts in full: a rich side would learn all there is,
/// and lose to one that buys units.
fn worth(state: &State, rival: Rival, base: TileId, skill: Skill) -> i64 {
    let side = state.side;
    let price = skill_price(state, side, skill);
    let mut next = state.clone();
    next.learnt[side as usize].push(skill);
    let value = |state| value(state, side, rival.hostility);
    let own = opens(state, rival, base, skill) + value(&next) - value(state) - i64::from(price) * ORE * EVEN;
    // Salvage is mostly the way to Barter.
    if skill == Skill::Salvage && learnable(state, side).contains(&Skill::Barter) {
        return own + worth(&next, rival, base, Skill::Barter).max(0);
    }
    own
}

/// Energy that nobody needs for ore. None while more of it goes than comes, or where a unit would go dark for it.
pub(crate) fn barter(state: &State, rival: Rival, base: TileId, now: i64) -> Option<i64> {
    let (next, _) = apply(state, Command::Barter(base)).expect("the command is legal");
    let energy = |state: &State| state.stores.get(&base).map_or(0, |store| store.energy);
    if energy(&forecast(state).state) < energy(state) || lacks(&next) {
        return None;
    }
    let spent = i64::from(energy(state) - energy(&next)) * ENERGY;
    Some(value(&next, state.side, rival.hostility) - now + spent * EVEN)
}

/// Who knows Call-up buys as many units as before, only for less: what the last one would have cost more is taken
/// from the store here.
pub(crate) fn spare(state: &State, command: Command, next: &mut State) {
    let (Command::Unit(at) | Command::Beyond { base: at, .. }) = command else { return };
    if !state.learnt[state.side as usize].contains(&Skill::Callup) {
        return;
    }
    let Some(realm) = realm(state, at) else { return };
    let units = realm.tiles.iter().filter(|at| state.tiles[**at].unit.is_some()).count() as i32;
    let store = realm.base.and_then(|base| next.stores.get_mut(&base));
    store.into_iter().for_each(|store| store.ore -= (1 + units - CALLUP).max(0));
}

/// The best move of a unit that gets its move back, less the energy for it. A walk inside own land is not
/// worth any.
pub(crate) fn again(state: &State, rival: Rival, at: TileId, now: i64) -> i64 {
    let (next, _) = apply(state, Command::Again(at)).expect("the command is legal");
    let mut tiles = reach(&next, at);
    tiles.retain(|&to| state.tiles[to].side != Some(state.side));
    best(&next, rival, tiles.into_iter().map(|to| Command::Move { from: at, to }), now)
}

/// The most a command makes the position better, 0 where none does.
fn best(state: &State, rival: Rival, commands: impl Iterator<Item = Command>, now: i64) -> i64 {
    let better = commands.map(|command| {
        let (next, _) = apply(state, command).expect("the command is legal");
        value(&next, state.side, rival.hostility) - now
    });
    better.max().unwrap_or(0).max(0)
}

/// All things of a kind that are worth their price, bought one after the other.
fn bought(state: &State, rival: Rival, base: TileId, kind: fn(TileId) -> Command) -> i64 {
    let mut state = state.clone();
    state.stores.entry(base).or_default().ore = TRY;
    let tiles = realm(&state, base).map_or(Vec::new(), |realm| realm.tiles);
    let start = value(&state, state.side, rival.hostility);
    let mut now = start;
    loop {
        let tries = tiles.iter().filter_map(|&at| apply(&state, kind(at)).ok());
        // Where a thing is built does not change its worth, which unit rises does.
        let most = if kind(base) == Command::Rank(base) { tiles.len() } else { 1 };
        let rated = tries.take(most).map(|(next, _)| (value(&next, state.side, rival.hostility), next));
        match rated.max_by_key(|(value, _)| *value) {
            Some((value, next)) if value > now => (now, state) = (value, next),
            _ => return now - start,
        }
    }
}

/// What the skill would open if it were free and every unit had its move.
/// What Deep drill does is in the value of the position already.
fn opens(state: &State, rival: Rival, base: TileId, skill: Skill) -> i64 {
    let side = state.side;
    let now = value(state, side, rival.hostility);
    let mut before = state.clone();
    let own = before.tiles.iter_mut().filter_map(|tile| tile.unit.as_mut());
    own.filter(|unit| unit.side == state.side).for_each(|unit| unit.acted = false);
    let mut free = before.clone();
    free.learnt[state.side as usize].push(skill);
    let units = |own: bool| {
        let fits = move |at: &TileId| state.tiles[*at].unit.is_some_and(|u| (u.side == state.side) == own);
        (0..state.tiles.len()).filter(fits)
    };
    let buy = |kind: fn(TileId) -> Command| bought(&free, rival, base, kind);
    match skill {
        Skill::Rank2 | Skill::Rank3
            // On a larger planet the bases lie farther apart.
            if !near(state, state.n.saturating_sub(3), |at| state.tiles[at].side.is_some_and(|s| s != state.side)) =>
        {
            0
        }
        Skill::Rank2 | Skill::Rank3 => buy(Command::Rank),
        Skill::Panels => buy(Command::Panels),
        Skill::Drill => buy(Command::Drill),
        Skill::Crossing | Skill::Ram | Skill::Walk | Skill::Gate => {
            let new = |from: TileId| {
                let walks = reach(&before, from);
                // How much nearer the front is through own land, the value of the position says already.
                let inside = move |to: TileId| skill == Skill::Walk && state.tiles[to].side == Some(side);
                let over =
                    reach(&free, from).into_iter().filter(move |&to| !walks.contains(&to) && !inside(to));
                over.map(move |to| Command::Move { from, to })
            };
            best(&free, rival, units(true).flat_map(new), now)
        }
        Skill::Again => {
            free = state.clone();
            free.learnt[state.side as usize].push(skill);
            let mut moves: Vec<i64> = units(true)
                .filter(|&at| apply(&free, Command::Again(at)).is_ok())
                .map(|at| again(&free, rival, at, now))
                .collect();
            moves.sort_unstable_by(|a, b| b.cmp(a));
            // The first takes 3 energy, the second 6 more, the third 9.
            let energy = state.stores.get(&base).map_or(0, |store| store.energy) as usize;
            let paid = |given: &usize| 3 * given * (given + 1) / 2 <= energy;
            moves.iter().take((1..=moves.len()).take_while(paid).count()).sum()
        }
        Skill::Harvest | Skill::Salvage => {
            let mut near = vec![false; state.tiles.len()];
            for to in units(true).flat_map(|from| reach(&before, from)) {
                near[to] = true;
                neighbours(state.n, to).iter().for_each(|&next| near[next] = true);
            }
            let pays = |&at: &TileId| {
                let tile = state.tiles[at];
                near[at]
                    && match tile.cover {
                        Cover::Spires => skill == Skill::Harvest,
                        Cover::Panels | Cover::Drill | Cover::Tower | Cover::High => {
                            skill == Skill::Salvage && tile.side != Some(side)
                        }
                        Cover::Empty | Cover::Base => false,
                    }
            };
            (0..near.len()).filter(pays).count() as i64 * i64::from(SALVAGE) * ORE * EVEN
        }
        Skill::Tower => {
            // Mostly it is the way to the high ones, so their skill is paid for too.
            let next = i64::from(skill_price(state, side, Skill::High) + 1) * ORE * EVEN;
            let high = guarded(state, base, Rank::Three) - next;
            high.max(guarded(state, base, Rank::Two))
        }
        Skill::High => guarded(state, base, Rank::Three),
        Skill::Deep => 0,
        Skill::Landing => lands(&free, rival, base),
        // What more panels bring. What those that stand there do is in the value of the position already.
        Skill::Bright => buy(Command::Panels) - bought(&before, rival, base, Command::Panels),
        // Who has no energy left next turn, or the one after.
        Skill::Ember => {
            let next = forecast(state);
            let later = forecast(&State { side, ..next.state }).events;
            let dark = next.events.iter().chain(&later).filter_map(|event| match event {
                Event::Dark { unit, .. } if unit.side == side => Some(value::unit(unit.rank)),
                _ => None,
            });
            dark.sum::<i64>() * EVEN
        }
        Skill::Gardener => {
            let seeds = |from: TileId| {
                let free = |at: &&TileId| {
                    let tile = state.tiles[**at];
                    tile.land && tile.cover == Cover::Empty && tile.unit.is_none()
                };
                let free = neighbours(state.n, from).iter().filter(free);
                let own = free.clone().filter(|at| state.tiles[**at].side == Some(side)).count();
                100 * own as i64 / free.count().max(1) as i64
            };
            let spires = (0..state.tiles.len()).filter(|&at| state.tiles[at].cover == Cover::Spires);
            let lost = spires.map(seeds).sum::<i64>() * i64::from(state.spires) / 100;
            lost * TURNS * 2 * TILE * EVEN / 100
        }
        Skill::Barter => {
            let store = state.stores.get(&base).map_or(0, |store| store.energy);
            let next = forecast(state).state.stores.get(&base).map_or(0, |store| store.energy);
            let energy = i64::from(next.max(0)) + TURNS * i64::from((next - store).max(0));
            // A third of it: who counted more saved for it too early, and lost.
            energy / i64::from(3 * BARTER) * ORE * EVEN
        }
        Skill::Callup => {
            let now = price(state, Purchase::Unit, base).unwrap_or(0);
            // A unit more each second turn.
            let less = (0..TURNS as i32 / 2).map(|more| (now + more - CALLUP).max(0));
            i64::from(less.sum::<i32>()) * ORE * EVEN
        }
    }
}

/// What the next new unit takes with the move it still has.
fn lands(state: &State, rival: Rival, base: TileId) -> i64 {
    let Some(realm) = realm(state, base) else { return 0 };
    let mut state = state.clone();
    state.stores.entry(base).or_default().ore = TRY;
    let bought = beside(&state, &realm).into_iter().filter_map(|at| {
        let (next, _) = apply(&state, Command::Beyond { base, at }).ok()?;
        Some((value(&next, state.side, rival.hostility), at, next))
    });
    let Some((now, at, next)) = bought.max_by_key(|(value, ..)| *value) else { return 0 };
    let moves = reach(&next, at).into_iter().map(|to| Command::Move { from: at, to });
    best(&next, rival, moves, now)
}

/// How many towers a rival thinks of before it learns to build them.
const PLACES: usize = 3;

/// What the best few towers of this rank would close, less their price.
fn guarded(state: &State, base: TileId, rank: Rank) -> i64 {
    let mut threats = threats(state, state.side);
    let realm = realm(state, base).map_or(Vec::new(), |realm| realm.tiles);
    let ore = |what| i64::from(price(state, what, base).unwrap_or(0)) * ORE;
    // Its tile gives no energy any more, and a high one takes some.
    let price = match rank {
        Rank::Two => ore(Purchase::Tower) + TILE,
        _ => ore(Purchase::Tower) + ore(Purchase::High) + 2 * TILE,
    };
    let mut closed = 0;
    for _ in 0..PLACES {
        let places = realm.iter().filter(|&&at| matches!(state.tiles[at].cover, Cover::Empty | Cover::Tower));
        let rated = places.filter_map(|&at| Some((closes(state, &threats, at, rank)?, at)));
        let Some((most, at)) = rated.max().filter(|(most, _)| *most > price) else { break };
        closed += most - price;
        neighbours(state.n, at).iter().chain([&at]).for_each(|&near| threats[near] = None);
    }
    closed * EVEN
}

/// The next skill of the chain of rank, if near own land is a unit that no own one takes, not even a rank higher.
pub(crate) fn needed(state: &State) -> Option<Skill> {
    let learnt = &state.learnt[state.side as usize];
    let next = RANKS
        .into_iter()
        .find(|skill| !learnt.contains(skill) && learnable(state, state.side).contains(skill))?;
    let units = || state.tiles.iter().filter_map(|tile| tile.unit);
    let own = units().filter(|unit| unit.side == state.side).map(|unit| unit.rank);
    let raised = [(Skill::Rank2, Rank::Two), (Skill::Rank3, Rank::Three)];
    let raised = raised.into_iter().filter(|(skill, _)| learnt.contains(skill)).map(|(_, rank)| rank);
    let highest = own.chain(raised).max()?;

    let strong = |at: &TileId| {
        let unit = state.tiles[*at].unit.filter(|unit| unit.side != state.side && unit.rank > Rank::One);
        unit.is_some_and(|unit| !highest.takes(unit.rank))
    };
    near(state, SIGHT, |at| strong(&at)).then_some(next)
}

/// Whether such a tile lies so many steps from own land or nearer.
fn near(state: &State, steps: usize, fits: impl Fn(TileId) -> bool) -> bool {
    let mut near: Vec<TileId> =
        (0..state.tiles.len()).filter(|&at| state.tiles[at].side == Some(state.side)).collect();
    let mut seen = vec![false; state.tiles.len()];
    near.iter().for_each(|&at| seen[at] = true);
    let mut start = 0;
    for _ in 0..steps {
        let end = near.len();
        for i in start..end {
            for &next in neighbours(state.n, near[i]) {
                if !std::mem::replace(&mut seen[next], true) {
                    near.push(next);
                }
            }
        }
        start = end;
    }
    near.into_iter().any(fits)
}
