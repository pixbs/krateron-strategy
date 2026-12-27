//! What a claimed tile does to the bases and realms around it: R-CAP-01 to R-CAP-05.

use std::cmp::Reverse;
use std::collections::VecDeque;

use crate::act::Event;
use crate::board::neighbours;
use crate::state::{Cover, Realm, Side, State, Store, TileId, flood, realm};

/// A side has just claimed `at`: first the loser's land, then the mover's.
pub(crate) fn settle(state: &mut State, at: TileId, before: Option<Side>, events: &mut Vec<Event>) {
    if let Some(loser) = before {
        let rest = (state.tiles[at].cover == Cover::Base).then(|| take(state, at, loser, events));
        split(state, at, loser, rest, events);
    }
    join(state, at, events);
}

/// R-CAP-01. Gives what is left in the store.
fn take(state: &mut State, at: TileId, loser: Side, events: &mut Vec<Event>) -> Store {
    let mut rest = state.stores.remove(&at).unwrap_or_default();
    let realm = realm(state, at).expect("the tile was just claimed");
    let is_base = |t: &TileId| *t != at && state.tiles[*t].cover == Cover::Base;
    let mut ore = 0;
    if let Some(base) = realm.tiles.iter().copied().find(is_base) {
        ore = rest.ore.max(0) / 4;
        rest.ore -= ore;
        state.stores.entry(base).or_default().ore += ore;
    }
    clear(state, at);
    events.push(Event::BaseTaken { at, side: loser, by: realm.side, ore });
    rest
}

/// R-CAP-02, R-CAP-03. `taken` is the store of a base that stood on `at`.
fn split(state: &mut State, at: TileId, side: Side, taken: Option<Store>, events: &mut Vec<Event>) {
    let mut seen = vec![false; state.tiles.len()];
    let mut parts: Vec<Realm> = neighbours(state.n, at)
        .iter()
        .filter(|&&near| state.tiles[near].side == Some(side))
        .filter_map(|&near| flood(state, near, &mut seen))
        .collect();
    parts.sort_by_key(|part| (Reverse(part.tiles.len()), part.tiles[0]));

    let hosts = |part: &&Realm| part.tiles.iter().any(|&t| state.tiles[t].cover != Cover::Spires);
    let total: usize = parts.iter().filter(hosts).map(|part| part.tiles.len()).sum();
    let mut heir = parts.iter().find_map(|part| part.base);
    // Every share is cut from the store as it was before the first one is paid.
    let whole = taken.or(heir.and_then(|base| state.stores.get(&base).copied())).unwrap_or_default();

    for part in parts.iter().filter(|part| part.base.is_none()) {
        let Some(site) = found(state, part, events) else { continue };
        if let Some(base) = heir {
            events.push(Event::BaseFounded { at: site, side });
            let share = |amount: i32| amount * part.tiles.len() as i32 / total as i32;
            let share = Store { ore: share(whole.ore), energy: share(whole.energy) };
            *state.stores.entry(base).or_default() -= share;
            state.stores.insert(site, share);
        } else if let Some(rest) = taken {
            events.push(Event::BaseMoved { from: at, to: site, side });
            state.stores.insert(site, rest);
            heir = Some(site);
        } else {
            events.push(Event::BaseFounded { at: site, side });
        }
    }
}

/// R-CAP-02, R-CAP-04, R-CAP-05.
fn join(state: &mut State, at: TileId, events: &mut Vec<Event>) {
    let realm = realm(state, at).expect("the tile was just claimed");
    let side = realm.side;
    let bases: Vec<TileId> =
        realm.tiles.iter().copied().filter(|&t| state.tiles[t].cover == Cover::Base).collect();
    if bases.is_empty() {
        if let Some(site) = found(state, &realm, events) {
            events.push(Event::BaseFounded { at: site, side });
        }
        return;
    }
    if bases.len() == 1 {
        return;
    }
    let own = |t: TileId| state.tiles[t].side == Some(side);
    let far = steps(state.n, at, own);
    let size = |base| steps(state.n, base, |t| t != at && own(t)).iter().flatten().count();
    let stays = bases
        .iter()
        .copied()
        .min_by_key(|&base| (far[base], state.tiles[base].base_born, Reverse(size(base)), base))
        .expect("several bases");
    for gone in bases.into_iter().filter(|&base| base != stays) {
        let store = state.stores.remove(&gone).unwrap_or_default();
        *state.stores.entry(stays).or_default() += store;
        if let Some(given) = state.again.remove(&gone) {
            *state.again.entry(stays).or_default() += given;
        }
        clear(state, gone);
        events.push(Event::Joined { at: stays, gone, side });
    }
}

fn clear(state: &mut State, at: TileId) {
    state.tiles[at].cover = Cover::Empty;
    state.tiles[at].base_born = None;
}

/// A base with an empty store for a realm without one: R-CAP-02. None if the realm fell.
fn found(state: &mut State, realm: &Realm, events: &mut Vec<Event>) -> Option<TileId> {
    let sites = sites(state, realm);
    let site = match sites[..] {
        [] => {
            realm.tiles.iter().for_each(|&t| state.tiles[t].side = None);
            events.push(Event::Fell { tiles: realm.tiles.clone(), side: realm.side });
            return None;
        }
        [only] => only,
        _ => state.random.pick(&sites),
    };
    state.tiles[site].cover = Cover::Base;
    state.tiles[site].base_born = Some(state.turn);
    state.stores.insert(site, Store::default());
    Some(site)
}

/// The tiles in the middle of the realm, all equally good.
fn sites(state: &State, realm: &Realm) -> Vec<TileId> {
    let on = |covers: &[Cover]| -> Vec<TileId> {
        realm.tiles.iter().copied().filter(|&t| covers.contains(&state.tiles[t].cover)).collect()
    };
    let covers: [&[Cover]; 4] =
        [&[Cover::Empty], &[Cover::Drill], &[Cover::Panels], &[Cover::Tower, Cover::High]];
    let places = covers.into_iter().map(on).find(|tiles| !tiles.is_empty()).unwrap_or_default();
    let farthest =
        |from| steps(state.n, from, |t| state.tiles[t].side == Some(realm.side)).into_iter().flatten().max();
    let rated: Vec<_> = places.into_iter().map(|t| (farthest(t), t)).collect();
    let best = rated.iter().map(|r| r.0).min();
    rated.into_iter().filter(|r| Some(r.0) == best).map(|r| r.1).collect()
}

/// Steps from a tile to each tile that a walk through `inside` meets.
fn steps(n: usize, from: TileId, inside: impl Fn(TileId) -> bool) -> Vec<Option<u32>> {
    let mut steps = vec![None; 10 * n * n + 2];
    steps[from] = Some(0);
    let mut queue = VecDeque::from([(from, 0)]);
    while let Some((at, walked)) = queue.pop_front() {
        for &near in neighbours(n, at) {
            if steps[near].is_none() && inside(near) {
                steps[near] = Some(walked + 1);
                queue.push_back((near, walked + 1));
            }
        }
    }
    steps
}
