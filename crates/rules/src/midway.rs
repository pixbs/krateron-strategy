//! What a level lets happen between its start and its end, and how it is written.

use std::cmp::Reverse;
use std::fmt;
use std::sync::Arc;

use crate::act::{Event, arrive};
use crate::ask::needs;
use crate::base::settle;
use crate::state::{Cover, Purchase, Rank, Side, State, Store, Tile, TileId, Unit, realms};
use crate::text::{RANKS, entry, name_of_rank, name_of_side, named, number, side};

/// Something that happens once in a match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Midway {
    pub when: When,
    /// Or this, if it comes first.
    pub or: Option<When>,
    /// Nothing: somebody only speaks.
    pub then: Vec<Then>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// This round begins. The first one is 1.
    Round(u32),
    /// The same, for units that come against the player. Nobody speaks of it.
    Wave(u32),
    /// The player has so many percent of the land.
    Land(u32),
    /// The base that stands here from the start is taken, by whomever.
    Falls(TileId),
    /// The player takes this tile.
    Taken(TileId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Then {
    Spires(Vec<TileId>),
    /// What stands there is gone.
    Clear(Vec<TileId>),
    Tower(Vec<TileId>),
    Give(Side, Vec<TileId>),
    Units(Side, Rank, Vec<TileId>),
    Ore(Side, u32),
    Energy(Side, u32),
    FogOff,
    /// The planet has these colours from now on. The rules never ask for them.
    Colours(String),
}

impl Then {
    pub fn tiles(&self) -> &[TileId] {
        match self {
            Then::Spires(tiles)
            | Then::Clear(tiles)
            | Then::Tower(tiles)
            | Then::Give(_, tiles)
            | Then::Units(_, _, tiles) => tiles,
            Then::Ore(..) | Then::Energy(..) | Then::FogOff | Then::Colours(_) => &[],
        }
    }

    fn side(&self) -> Option<Side> {
        match self {
            Then::Give(side, _) | Then::Units(side, ..) | Then::Ore(side, _) | Then::Energy(side, _) => {
                Some(*side)
            }
            _ => None,
        }
    }
}

/// `round 5 spires 12 14`, behind `when`. Lines with the same moment are one.
pub(crate) fn read_when(state: &mut State, words: &[&str]) -> Result<(), String> {
    if words == ["never"] {
        return Ok(());
    }
    let (when, then) = moment(words)?;
    let (or, then) = match then {
        ["or", rest @ ..] => moment(rest).map(|(or, then)| (Some(or), then))?,
        _ => (None, then),
    };
    let then = if then.is_empty() { None } else { Some(read_then(state, then)?) };
    add(state, (when, or), then);
    Ok(())
}

/// When something happens, and the words behind that.
fn moment<'a, 'b>(words: &'a [&'b str]) -> Result<(When, &'a [&'b str]), String> {
    Ok(match words {
        ["round", round, rest @ ..] => (When::Round(number(round)?), rest),
        ["land", percent, rest @ ..] => (When::Land(number(percent)?), rest),
        ["base", at, "falls", rest @ ..] => (When::Falls(number(at)?), rest),
        ["tile", at, "taken", rest @ ..] => (When::Taken(number(at)?), rest),
        _ => return Err("it happens when `round 5`, `land 40`, `base 31 falls` or `tile 12 taken`".into()),
    })
}

/// `4 blue rank1 12 14`, behind `wave`.
pub(crate) fn read_wave(state: &mut State, words: &[&str]) -> Result<(), String> {
    let wrong = || String::from("a wave is `wave 4 blue rank1 12 14`");
    let [round, then @ ..] = words else { return Err(wrong()) };
    let (round, then) = (number(round)?, read_then(state, then)?);
    if !matches!(then, Then::Units(..)) {
        return Err(wrong());
    }
    add(state, (When::Wave(round), None), Some(then));
    Ok(())
}

fn add(state: &mut State, (when, or): (When, Option<When>), then: Option<Then>) {
    let midway = Arc::make_mut(&mut state.midway);
    match midway.iter_mut().find(|one| (one.when, one.or) == (when, or)) {
        Some(one) => one.then.extend(then),
        None => midway.push(Midway { when, or, then: then.into_iter().collect() }),
    }
}

fn read_then(state: &State, words: &[&str]) -> Result<Then, String> {
    let tiles = |words: &[&str]| {
        let mut tiles = Vec::new();
        for word in words {
            tiles.extend(entry(state, word)?.tiles);
        }
        if tiles.is_empty() { Err("here belong tiles".to_owned()) } else { Ok(tiles) }
    };
    Ok(match words {
        ["spires", rest @ ..] => Then::Spires(tiles(rest)?),
        ["clear", rest @ ..] => Then::Clear(tiles(rest)?),
        ["tower", rest @ ..] => Then::Tower(tiles(rest)?),
        ["give", word, rest @ ..] => Then::Give(side(word)?, tiles(rest)?),
        ["ore", word, more] => Then::Ore(side(word)?, number(more)?),
        ["energy", word, more] => Then::Energy(side(word)?, number(more)?),
        ["fog", "off"] => Then::FogOff,
        ["colours", colours] => Then::Colours(colours.to_string()),
        [word, rank, rest @ ..] if side(word).is_ok() => {
            Then::Units(side(word)?, named(&RANKS, rank)?, tiles(rest)?)
        }
        _ => {
            let what = "`spires 12`, `clear 12`, `tower 12`, `give blue 14`, `blue rank1 14`, `ore red 5`, \
                        `energy red 5`, `fog off` or `colours ash`";
            return Err(format!("then comes {what}"));
        }
    })
}

/// What no single line can know: a level is read in any order.
pub(crate) fn check(state: &State) -> Result<(), String> {
    let tile = |at: &TileId| state.tiles.get(*at).filter(|tile| tile.land);
    for Midway { when, or, then } in state.midway.iter() {
        for when in [when].into_iter().chain(or) {
            match when {
                When::Round(round) | When::Wave(round) if *round < 2 => {
                    return Err(
                        "the first round is the start: what happens midway begins with round 2".into()
                    );
                }
                When::Land(percent) if !(1..=100).contains(percent) => {
                    return Err(format!("`when land {percent}`: percent of the land"));
                }
                When::Falls(at) if tile(at).is_none_or(|tile| tile.cover != Cover::Base) => {
                    return Err(format!("`when base {at} falls`: no base stands there at the start"));
                }
                When::Taken(at) if tile(at).is_none_or(|tile| tile.side == Some(Side::Red)) => {
                    return Err(format!("`when tile {at} taken`: red cannot take it"));
                }
                _ => {}
            }
        }
        if let Some(at) = then.iter().flat_map(Then::tiles).find(|at| tile(at).is_none()) {
            return Err(format!("`{when}`: tile {at} is not land"));
        }
        if let Some(side) = then.iter().filter_map(Then::side).find(|side| !state.sides.contains(side)) {
            return Err(format!("`{when}`: {} does not play here", name_of_side(side)));
        }
    }
    Ok(())
}

/// What is due now happens: R-MID-01. `events` are those of the command that was given; what comes of it stands behind
/// them.
pub(crate) fn happen(state: &mut State, events: &mut Vec<Event>) {
    if state.midway.is_empty() {
        return;
    }
    let all = Arc::clone(&state.midway);
    while state.winner.is_none()
        && let Some(nth) = all.iter().enumerate().position(|(nth, one)| is_due(state, nth, one, events))
    {
        state.happened.push(nth);
        events.push(Event::Midway { nth });
        let mut then: Vec<&Then> = all[nth].then.iter().collect();
        // First there is room, then units, so that no base is founded under them.
        then.sort_by_key(|then| match then {
            Then::Clear(_) => 0,
            Then::Units(..) => 1,
            Then::Give(..) => 2,
            Then::Spires(_) => 3,
            _ => 4,
        });
        then.into_iter().for_each(|then| bring(state, then, events));
    }
}

fn is_due(state: &State, nth: usize, one: &Midway, events: &[Event]) -> bool {
    let due = |when: When| match when {
        When::Round(round) | When::Wave(round) => state.turn + 1 >= round,
        When::Land(percent) => {
            let land = state.tiles.iter().filter(|tile| tile.land).count();
            let own = state.tiles.iter().filter(|tile| tile.side == Some(Side::Red)).count();
            own * 100 >= percent as usize * land
        }
        When::Falls(base) => events.iter().any(|e| matches!(e, Event::BaseTaken { at, .. } if *at == base)),
        When::Taken(at) => state.tiles[at].side == Some(Side::Red),
    };
    !state.happened.contains(&nth) && (due(one.when) || one.or.is_some_and(due))
}

/// The colours that the planet has taken on midway, if it has.
pub fn colours(state: &State) -> Option<&str> {
    let then = state.happened.iter().rev().flat_map(|nth| &state.midway[*nth].then);
    then.into_iter().find_map(|then| if let Then::Colours(name) = then { Some(name.as_str()) } else { None })
}

/// Whether a round is still to come in which the planet changes by itself: until then nobody is stuck, R-VIC-07.
pub(crate) fn waits(state: &State) -> bool {
    let to_come = |(nth, one): (usize, &Midway)| {
        let round = |when: When| matches!(when, When::Round(_) | When::Wave(_));
        let by_itself = round(one.when) || one.or.is_some_and(round);
        by_itself && one.then.iter().any(|then| !then.tiles().is_empty()) && !state.happened.contains(&nth)
    };
    state.midway.iter().enumerate().any(to_come)
}

/// Whether this side is still to get its first land: until then it needs no base, R-MID-08. Who had one has earned ore.
pub(crate) fn comes(state: &State, side: Side) -> bool {
    let gets = |then: &Then| matches!(then, Then::Give(to, _) if *to == side);
    let to_come = |(nth, one): (usize, &Midway)| !state.happened.contains(&nth) && one.then.iter().any(gets);
    state.earned[side as usize] == 0 && state.midway.iter().enumerate().any(to_come)
}

fn bring(state: &mut State, then: &Then, events: &mut Vec<Event>) {
    let is_free = |tile: Tile| tile.cover == Cover::Empty && tile.unit.is_none();
    for &at in then.tiles() {
        let tile = state.tiles[at];
        match *then {
            Then::Clear(_) if !matches!(tile.cover, Cover::Empty | Cover::Base) => {
                state.tiles[at].cover = Cover::Empty;
                events.push(Event::Cleared { at, cover: tile.cover });
            }
            Then::Units(side, rank, _) => land(state, at, side, rank, events),
            Then::Give(side, _) if tile.side != Some(side) && tile.unit.is_none() => {
                state.tiles[at].side = Some(side);
                state.since = state.turn + 1;
                events.push(Event::Claimed { at, side, before: tile.side });
                settle(state, at, tile.side, events);
            }
            Then::Spires(_) if is_free(tile) => {
                state.tiles[at].cover = Cover::Spires;
                events.push(Event::Spread { from: at, to: at });
            }
            Then::Tower(_)
                if is_free(tile)
                    && let Some(side) = tile.side =>
            {
                state.tiles[at].cover = Cover::Tower;
                events.push(Event::Made { at, what: Purchase::Tower, side });
            }
            _ => {}
        }
    }
    if *then == Then::FogOff {
        state.fog = None;
    }
    let more = match *then {
        Then::Ore(side, ore) => (side, Store { ore: ore as i32, energy: 0 }),
        Then::Energy(side, energy) => (side, Store { ore: 0, energy: energy as i32 }),
        _ => return,
    };
    if let Some(base) = seat(state, more.0) {
        *state.stores.entry(base).or_default() += more.1;
    }
}

/// The units of a wave that stand there when the next round begins, as it is now: R-MID-09.
pub fn coming(state: &State) -> Vec<(TileId, Side, Rank)> {
    units(state, |one| one.when == When::Wave(state.turn + 2))
}

/// The units that wake with so much land or a round, whichever is first, as it is now: R-MID-10.
pub fn sleepers(state: &State) -> Vec<(TileId, Side, Rank)> {
    units(state, |one| matches!((one.when, one.or), (When::Land(_), Some(When::Round(_)))))
}

/// The units that are still to come with these, where there is room for them.
fn units(state: &State, which: impl Fn(&Midway) -> bool) -> Vec<(TileId, Side, Rank)> {
    let to_come = |(nth, one): &(usize, &Midway)| which(one) && !state.happened.contains(nth);
    let then = state.midway.iter().enumerate().filter(to_come).flat_map(|(_, one)| &one.then);
    let units = then.filter_map(|then| match then {
        Then::Units(side, rank, tiles) => Some(tiles.iter().map(|at| (*at, *side, *rank))),
        _ => None,
    });
    units.flatten().filter(|(at, side, rank)| is_open(state, *at, *side, *rank)).collect()
}

/// Whether a unit could have walked in, and nothing is in its way.
fn is_open(state: &State, at: TileId, side: Side, rank: Rank) -> bool {
    let tile = state.tiles[at];
    let is_bare = matches!(tile.cover, Cover::Empty | Cover::Spires) && tile.unit.is_none();
    is_bare && needs(state, at, side).is_some_and(|needs| needs <= rank)
}

/// The base of the side's largest realm.
pub fn seat(state: &State, side: Side) -> Option<TileId> {
    let own = realms(state).into_iter().filter(|realm| realm.side == side && realm.base.is_some());
    own.max_by_key(|realm| (realm.tiles.len(), Reverse(realm.tiles[0])))?.base
}

/// A unit stands there, if there is room for it.
fn land(state: &mut State, at: TileId, side: Side, rank: Rank, events: &mut Vec<Event>) {
    if !is_open(state, at, side, rank) {
        return;
    }
    state.tiles[at].unit = Some(Unit { side, rank, born: state.turn, acted: false, ember: false });
    arrive(state, at, side, events);
    events.push(Event::Made { at, what: Purchase::Unit, side });
    for raised in [Rank::Two, Rank::Three].into_iter().filter(|raised| *raised <= rank) {
        events.push(Event::Ranked { at, rank: raised, side });
    }
}

impl fmt::Display for When {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            When::Round(round) => write!(f, "when round {round}"),
            When::Wave(round) => write!(f, "wave {round}"),
            When::Land(percent) => write!(f, "when land {percent}"),
            When::Falls(at) => write!(f, "when base {at} falls"),
            When::Taken(at) => write!(f, "when tile {at} taken"),
        }
    }
}

impl fmt::Display for Then {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Then::Spires(_) => write!(f, "spires")?,
            Then::Clear(_) => write!(f, "clear")?,
            Then::Tower(_) => write!(f, "tower")?,
            Then::Give(side, _) => write!(f, "give {}", name_of_side(*side))?,
            Then::Units(side, rank, _) => write!(f, "{} {}", name_of_side(*side), name_of_rank(*rank))?,
            Then::Ore(side, more) => write!(f, "ore {} {more}", name_of_side(*side))?,
            Then::Energy(side, more) => write!(f, "energy {} {more}", name_of_side(*side))?,
            Then::FogOff => write!(f, "fog off")?,
            Then::Colours(name) => write!(f, "colours {name}")?,
        }
        self.tiles().iter().try_for_each(|at| write!(f, " {at}"))
    }
}

impl fmt::Display for Midway {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let or = self.or.map_or(String::new(), |or| or.to_string().replace("when", " or"));
        if self.then.is_empty() {
            writeln!(f, "{}{or}", self.when)?;
        }
        self.then.iter().try_for_each(|then| writeln!(f, "{}{or} {then}", self.when))
    }
}
