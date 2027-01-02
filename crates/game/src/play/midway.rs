//! What happens midway is seen by itself: the planet turns to the place first, then it moves, then somebody speaks.

use rules::{Event, Seen, State, Then, TileId, When, seat};

use super::fog;
use super::motion::{Motion, finish};
use super::rival::places;

/// Pictures until the planet has turned there, and for a look at what has come before it turns back.
const LEAD: u32 = 6;
const LOOK: u32 = 6;

/// What a command let happen, until the planet shows it.
pub(crate) struct Comes {
    before: State,
    after: State,
    events: Vec<Event>,
}

impl Comes {
    /// Cuts it off the events of the command that led from `before` to `after`.
    pub fn cut(before: &State, after: &State, events: &mut Vec<Event>) -> Option<Self> {
        let at = events.iter().position(|event| matches!(event, Event::Midway { .. }))?;
        let rest = events.split_off(at);
        let mut then = before.clone();
        events.iter().for_each(|event| finish(&mut then, event));
        let mut between = after.clone();
        for at in places(&rest) {
            between.tiles[at] = then.tiles[at];
        }
        Some(Self { before: between, after: after.clone(), events: rest })
    }

    /// The planet before it happens.
    pub fn between(&self) -> &State {
        &self.before
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// Where the planet turns to.
    pub fn place(&self) -> Option<TileId> {
        let of =
            |event: &Event| if let Event::Midway { nth } = event { place(&self.after, *nth) } else { None };
        places(&self.events).first().copied().or_else(|| self.events.iter().find_map(of))
    }

    pub fn motion(&self, still: bool) -> Motion {
        let motion = Motion::new(&self.before, &self.after, &self.events, still);
        if still { motion } else { motion.later(LEAD, LOOK) }
    }
}

/// Where this thing of the level happens, or what has let it happen.
pub(crate) fn place(state: &State, nth: usize) -> Option<TileId> {
    let one = &state.midway[nth];
    let tile = one.then.iter().flat_map(Then::tiles).next().copied();
    let store = || {
        one.then.iter().find_map(|then| match then {
            Then::Ore(side, _) | Then::Energy(side, _) => seat(state, *side),
            _ => None,
        })
    };
    let cause = |when: When| match when {
        When::Falls(at) | When::Taken(at) => Some(at),
        _ => None,
    };
    let at = tile.or_else(store).or_else(|| cause(one.when)).or_else(|| one.or.and_then(cause));
    // What comes in the fog is not told.
    at.filter(|at| fog::has(state, *at) != Seen::Never)
}

/// The first, second or third thing of the level that somebody speaks of, once it has happened: its place in the list.
pub(crate) fn told(state: &State, which: usize) -> Option<usize> {
    let mut spoken = state
        .midway
        .iter()
        .enumerate()
        .filter(|(_, one)| !matches!(one.when, When::Wave(_)))
        .map(|(nth, _)| nth);
    spoken.nth(which).filter(|nth| state.happened.contains(nth))
}
