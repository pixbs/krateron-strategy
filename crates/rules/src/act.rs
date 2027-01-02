//! What a side can do, what comes of it, and why it may be refused.

use crate::ask::{enter, order, range, touches};
use crate::base::{root, settle};
use crate::fog::look;
use crate::midway::happen;
use crate::skill::{HARVEST, SALVAGE, Skill, again, barter, knows, learn};
use crate::state::{Cover, Purchase, Rank, Realm, Side, State, Store, TileId, Unit, realm};
use crate::turn::end;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Command {
    Move {
        from: TileId,
        to: TileId,
    },
    /// A new unit on own land, paid by its realm.
    Unit(TileId),
    /// A new unit on land of nobody or of a rival beside the realm of `base`, which pays.
    Beyond {
        base: TileId,
        at: TileId,
    },
    /// One rank up for the unit on this tile.
    Rank(TileId),
    Panels(TileId),
    Drill(TileId),
    Tower(TileId),
    /// The tower on this tile becomes a high one.
    High(TileId),
    /// Paid by the base on this tile.
    Learn(TileId, Skill),
    /// The unit on this tile gets its move back.
    Again(TileId),
    /// Energy of the base on this tile becomes ore.
    Barter(TileId),
    End,
}

/// What happened, in order. The planet plays it, the interface reports it, sounds go with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Taken {
        at: TileId,
        unit: Unit,
        by: Side,
    },
    Moved {
        from: TileId,
        to: TileId,
        unit: Unit,
    },
    Claimed {
        at: TileId,
        side: Side,
        before: Option<Side>,
    },
    Cleared {
        at: TileId,
        cover: Cover,
    },
    /// `ore` is what the attacker got.
    BaseTaken {
        at: TileId,
        side: Side,
        by: Side,
        ore: i32,
    },
    /// The realm of a taken base lives on here, with the rest of its store.
    BaseMoved {
        from: TileId,
        to: TileId,
        side: Side,
    },
    BaseFounded {
        at: TileId,
        side: Side,
    },
    /// The base on `gone` gave way to the one on `at`.
    Joined {
        at: TileId,
        gone: TileId,
        side: Side,
    },
    /// No room for a base: the land is nobody's now, and its units are gone.
    Fell {
        tiles: Vec<TileId>,
        units: Vec<(TileId, Unit)>,
        side: Side,
    },
    Made {
        at: TileId,
        what: Purchase,
        side: Side,
    },
    Ranked {
        at: TileId,
        rank: Rank,
        side: Side,
    },
    Dark {
        at: TileId,
        unit: Unit,
    },
    /// A drill without energy.
    Idle {
        at: TileId,
        side: Side,
    },
    /// All a turn changed in the store of the base on `at`: income, upkeep and drills together.
    Income {
        at: TileId,
        side: Side,
        change: Store,
    },
    Spread {
        from: TileId,
        to: TileId,
    },
    Turn {
        side: Side,
        turn: u32,
    },
    Won {
        side: Side,
    },
    /// What the level lets happen, by its place in `State::midway`. All behind it comes of it.
    Midway {
        nth: usize,
    },
}

/// Why a command is not legal. The first that fits, in the order of `tests/golden/README.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    GameOver,
    NoSuchTile,
    NotLand,
    NoUnit,
    AlreadyActed,
    /// The unit has its move still.
    NotActed,
    OutOfRange,
    /// The side does not see this tile: R-FOG-03.
    Unseen,
    Occupied,
    /// No unit stands on a base or a tower of its own side.
    NoRoom,
    /// What stands there or a tower beside it asks for a higher rank: `needs`.
    Forbidden,
    NotOwned,
    NoBase,
    NotEmpty,
    /// Only a tower becomes a high one.
    NoTower,
    MaxRank,
    /// The level does not have this purchase or this skill.
    NotAllowed,
    /// The side has this skill already.
    Learnt,
    /// This skill has to be learnt first.
    NotLearnt(Skill),
    CannotAfford {
        price: i32,
        ore: i32,
    },
    LacksEnergy {
        price: i32,
        energy: i32,
    },
}

/// The new state and what happened.
pub fn apply(state: &State, command: Command) -> Result<(State, Vec<Event>), Refusal> {
    let (mut next, events) = act(state, command)?;
    look(&mut next, (command == Command::End).then_some(state.side));
    Ok((next, events))
}

fn act(state: &State, command: Command) -> Result<(State, Vec<Event>), Refusal> {
    if state.winner.is_some() {
        return Err(Refusal::GameOver);
    }
    let (mut next, mut events) = obey(state, command)?;
    happen(&mut next, &mut events);
    Ok((next, events))
}

fn obey(state: &State, command: Command) -> Result<(State, Vec<Event>), Refusal> {
    match command {
        Command::Move { from, to } => walk(state, from, to),
        Command::Learn(base, skill) => learn(state, base, skill),
        Command::Again(at) => again(state, at),
        Command::Barter(base) => barter(state, base),
        Command::End => Ok(end(state)),
        Command::Unit(at)
        | Command::Rank(at)
        | Command::Panels(at)
        | Command::Drill(at)
        | Command::Tower(at)
        | Command::High(at) => {
            check_land(state, at)?;
            let realm = realm(state, at).filter(|r| r.side == state.side).ok_or(Refusal::NotOwned)?;
            buy(state, &realm, command, at)
        }
        Command::Beyond { base, at } => {
            check_land(state, at)?;
            let realm = realm(state, base).filter(|r| r.side == state.side && r.base == Some(base));
            let realm = realm.ok_or(Refusal::NoBase)?;
            if !touches(state, &realm, at) {
                return Err(Refusal::OutOfRange);
            }
            buy(state, &realm, command, at)
        }
    }
}

pub(crate) fn check_land(state: &State, at: TileId) -> Result<(), Refusal> {
    match state.tiles.get(at) {
        None => Err(Refusal::NoSuchTile),
        Some(tile) if !tile.land => Err(Refusal::NotLand),
        Some(_) => Ok(()),
    }
}

fn buy(state: &State, realm: &Realm, command: Command, at: TileId) -> Result<(State, Vec<Event>), Refusal> {
    let order = order(state, realm, command, at)?;
    let mut state = state.clone();
    let (side, born) = (state.side, state.turn);
    let lands = knows(&state, side, Skill::Landing);
    state.stores.entry(order.base).or_default().ore -= order.price;
    let tile = &mut state.tiles[at];
    let mut rise = |rank| {
        tile.unit = tile.unit.map(|unit| Unit { rank, acted: true, ..unit });
        Event::Ranked { at, rank, side }
    };
    let mut events = Vec::new();
    let event = match order.what {
        Purchase::Rank2 => rise(Rank::Two),
        Purchase::Rank3 => rise(Rank::Three),
        what => {
            match what {
                Purchase::Panels => tile.cover = Cover::Panels,
                Purchase::Drill => tile.cover = Cover::Drill,
                Purchase::Tower => tile.cover = Cover::Tower,
                Purchase::High => tile.cover = Cover::High,
                _ => {
                    let acted = tile.side != Some(side) && !lands;
                    tile.unit = Some(Unit { side, rank: Rank::One, born, acted, ember: false });
                    arrive(&mut state, at, side, &mut events);
                }
            }
            Event::Made { at, what, side }
        }
    };
    events.push(event);
    Ok((state, events))
}

/// The order of the steps is in `docs/rules.md` under Units: it fixes the draws.
fn walk(state: &State, from: TileId, to: TileId) -> Result<(State, Vec<Event>), Refusal> {
    let start = state.tiles.get(from).ok_or(Refusal::NoSuchTile)?;
    let unit = start.unit.filter(|u| u.side == state.side).ok_or(Refusal::NoUnit)?;
    if unit.acted {
        return Err(Refusal::AlreadyActed);
    }
    check_land(state, to)?;
    if !range(state, from, unit.side).contains(&to) {
        return Err(Refusal::OutOfRange);
    }
    enter(state, unit, to)?;

    let mut state = state.clone();
    let mut events = Vec::new();
    let side = unit.side;
    if let Some(taken) = state.tiles[to].unit {
        state.taken[side as usize] += 1;
        state.lost[taken.side as usize] += 1;
        events.push(Event::Taken { at: to, unit: taken, by: side });
    }
    let unit = Unit { acted: true, ..unit };
    state.tiles[from].unit = None;
    state.tiles[to].unit = Some(unit);
    events.push(Event::Moved { from, to, unit });
    arrive(&mut state, to, side, &mut events);
    root(&mut state, from, &mut events);
    Ok((state, events))
}

/// All that happens once a unit is on its tile, whether it came or was bought there.
pub(crate) fn arrive(state: &mut State, to: TileId, side: Side, events: &mut Vec<Event>) {
    let tile = &mut state.tiles[to];
    let (before, cover) = (tile.side, tile.cover);
    let claims = before != Some(side);
    if claims {
        tile.side = Some(side);
        state.since = state.turn + 1;
        events.push(Event::Claimed { at: to, side, before });
    }
    let built = matches!(cover, Cover::Panels | Cover::Drill | Cover::Tower | Cover::High);
    if cover == Cover::Spires || (claims && built) {
        tile.cover = Cover::Empty;
        events.push(Event::Cleared { at: to, cover });
    }
    if claims {
        settle(state, to, before, events);
    }
    // R-SKL-09, R-SKL-18. Only now it is sure which realm the tile belongs to.
    let brings = match cover {
        Cover::Spires if knows(state, side, Skill::Harvest) => HARVEST,
        _ if claims && built && knows(state, side, Skill::Salvage) => SALVAGE,
        _ => return,
    };
    if let Some(base) = realm(state, to).and_then(|realm| realm.base) {
        state.stores.entry(base).or_default().ore += brings;
        state.earned[side as usize] += brings;
    }
}
