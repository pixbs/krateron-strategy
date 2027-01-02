//! What the player knows of a planet in fog: only that is shown, counted and told. The rules keep it: R-FOG-01.

use std::borrow::Cow;

use planet::Known;
use rules::{Event, Seen, State, TileId, seen};

use super::motion;
use crate::match_::PLAYER;

/// Seconds that the turn of a rival takes at least, or night would only flash where all of it lies in the fog.
pub(crate) const HOLDS: f64 = 1.0;

/// The state as the player knows it. What was never seen is bare, but water is water: the ground of a planet is built
/// once, and the clouds lie on one level over both.
pub(crate) fn known(state: &State) -> Cow<'_, State> {
    let mut known = rules::known(state, PLAYER);
    if let Cow::Owned(known) = &mut known {
        for (tile, truth) in known.tiles.iter_mut().zip(&state.tiles) {
            tile.land = truth.land;
        }
    }
    known
}

/// For the painter, by tile. Empty: no fog.
pub(crate) fn veil(state: &State) -> Vec<Known> {
    if state.fog.is_none() {
        return Vec::new();
    }
    let known = |seen| match seen {
        Seen::Now => Known::Now,
        Seen::Before => Known::Before,
        Seen::Never => Known::Never,
    };
    seen(state, PLAYER).into_iter().map(known).collect()
}

/// What the player has of a tile.
pub(crate) fn has(state: &State, at: TileId) -> Seen {
    if state.fog.is_none() { Seen::Now } else { seen(state, PLAYER)[at] }
}

/// What the player sees of all that happens from this state on.
pub(crate) fn shown(before: &State, events: Vec<Event>) -> Vec<Event> {
    if before.fog.is_none() {
        return events;
    }
    let seen = seen(before, PLAYER);
    let sees = |at: &TileId| seen[*at] == Seen::Now;
    let shown = |event: Event| match event {
        // A unit comes out of the clouds on the last tile of its way that they cover.
        Event::Moved { from, to, unit } if !sees(&from) => {
            let way = motion::way(before, from, to, unit.side);
            let covered = way.iter().rposition(|at| !sees(at)).filter(|_| sees(&to))?;
            Some(Event::Moved { from: way[covered], to, unit })
        }
        Event::Fell { tiles, units, side } => {
            let tiles: Vec<TileId> = tiles.into_iter().filter(sees).collect();
            let units = units.into_iter().filter(|(at, _)| sees(at)).collect();
            (!tiles.is_empty()).then_some(Event::Fell { tiles, units, side })
        }
        Event::Moved { to: at, .. }
        | Event::Taken { at, .. }
        | Event::Claimed { at, .. }
        | Event::Cleared { at, .. }
        | Event::BaseTaken { at, .. }
        | Event::BaseMoved { to: at, .. }
        | Event::BaseFounded { at, .. }
        | Event::Joined { gone: at, .. }
        | Event::Made { at, .. }
        | Event::Ranked { at, .. }
        | Event::Dark { at, .. }
        | Event::Idle { at, .. }
        | Event::Income { at, .. }
        | Event::Spread { to: at, .. } => sees(&at).then_some(event),
        Event::Turn { .. } | Event::Won { .. } => Some(event),
    };
    events.into_iter().filter_map(shown).collect()
}

/// Land that the first view of a planet lies around where there is one base: in fog only what is the player's, or the view
/// would tell where the rest lies.
pub(crate) fn is_home(state: &State, tile: &Tile) -> bool {
    tile.land && (state.fog.is_none() || tile.side == Some(PLAYER))
}

/// A free planet in fog, after a bot has played so many turns for red, and what is in hand. `near`: so much nearer than
/// the whole planet.
fn scene(number: u32, turns: u32, home: Home, near: f64, tap: bool) -> Box<dyn Place> {
    let mut level = Free::of(number).expect("a scene has a planet").level();
    Fog::lay(&mut level.first);
    let scenery = Scenery { home, ..scenery(&level) };
    let mut game = Match::with(&level, Terms { scenery, ..Terms::default() });
    for turn in 0..turns {
        let red = Rival { side: PLAYER, hostility: 40, logic: Logic::Short };
        let mut mind = Mind::new(game.state(), red, number);
        while game.state().turn == turn && game.winner().is_none() {
            let command = if game.state().side == PLAYER { Some(mind.choose(game.state())) } else { None };
            match command {
                Some(command) => drop(game.send(command).expect("a bot gives legal commands")),
                None => drop(game.rival()),
            }
        }
    }
    Box::new(Clouds { play: Play::scene(game), near, tap })
}

/// Such a match, from nearby or with a finger on what was never seen.
struct Clouds {
    play: Play,
    near: f64,
    tap: bool,
}

impl Place for Clouds {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        self.play.input(shared, input);
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        if self.near > 0.0 {
            self.play.frame(shared, 0.0, picture);
            self.play.stands().expect("a match has a planet").aside(0.0, std::mem::take(&mut self.near));
        }
        if std::mem::take(&mut self.tap) {
            self.play.frame(shared, 0.0, picture);
            let state = shared.save.playing.as_ref().expect("it is played").state();
            let stage = self.play.stands().expect("a match has a planet");
            let never = (0..state.tiles.len()).filter(|at| has(state, *at) == Seen::Never);
            let spot = never.filter_map(|at| stage.at(at, 0.0)).next().expect("some of it is seen");
            self.play.tap(shared, spot);
        }
        self.play.frame(shared, seconds, picture)
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        self.play.controls(shared)
    }
}

pub(crate) const SCENES: &[Scene] = &[
    ("fog", || scene(4_120_007, 2, Home::ICE, 0.0, false)),
    ("fog-near", || scene(4_120_007, 2, Home::ICE, 1.0, false)),
    ("fog-lava", || scene(5_220_007, 4, Home::LAVA, 0.0, false)),
    ("fog-lava-near", || scene(5_220_007, 4, Home::LAVA, 1.0, false)),
    ("fog-moor", || scene(5_220_007, 4, Home::MOOR, 0.0, false)),
    ("fog-moor-near", || scene(5_220_007, 4, Home::MOOR, 1.0, false)),
    ("fog-tap", || scene(4_120_007, 1, Home::ICE, 0.0, true)),
];
