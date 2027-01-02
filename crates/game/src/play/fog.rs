//! What the player knows of a planet in fog. The rules and the rivals know nothing of it: only the picture and the words.

use std::cell::Cell;

use planet::build::moving::Move;
use planet::{Cloth, Home, Known, Veil};
use rivals::Mind;
use rules::{Cover, Free, Logic, Rival, State, Tile, TileId, neighbours};

use super::Play;
use crate::match_::{Match, PLAYER};
use crate::place::Place;
use crate::scenes::Scene;

/// The switches beside the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Switches {
    pub cloth: Cloth,
    /// So many tiles one sees from the own land.
    pub range: usize,
    pub home: Home,
}

thread_local! {
    static SWITCHES: Cell<Option<Switches>> = const { Cell::new(None) };
}

/// None: there is no fog in this game at all.
pub(crate) fn switches() -> Option<Switches> {
    SWITCHES.get()
}

pub(crate) fn switch(to: Switches) {
    SWITCHES.set(Some(to));
}

/// Seconds that the turn of a rival takes at least: all of it may lie in the fog.
pub(crate) const HOLDS: f64 = 1.0;

#[derive(Clone)]
pub(crate) struct Fog {
    pub cloth: Cloth,
    pub range: usize,
    seen: Vec<bool>,
    /// Each tile as it was seen last, without its unit.
    known: Vec<Option<Tile>>,
    /// The own turn for which this was found. It stays until that is over: who takes a move back has seen nothing new.
    turn: Option<u32>,
    /// Something is shown that is not there: nothing is learnt from it.
    pub holds: bool,
}

impl Fog {
    pub fn new(tiles: usize, Switches { cloth, range, .. }: Switches) -> Self {
        Self { cloth, range, seen: vec![false; tiles], known: vec![None; tiles], turn: None, holds: false }
    }

    /// The own light reaches so far now.
    pub fn look(&mut self, state: &State) {
        if self.holds {
            return;
        }
        let own = state.side == PLAYER;
        let stays = own && self.turn == Some(state.turn);
        self.turn = own.then_some(state.turn);
        let light = |tile: &Tile| if tile.side == Some(PLAYER) { self.range + 1 } else { 0 };
        let mut left: Vec<usize> = state.tiles.iter().map(light).collect();
        for now in (2..=self.range + 1).rev() {
            for at in 0..left.len() {
                if left[at] == now {
                    for near in neighbours(state.n, at) {
                        left[*near] = left[*near].max(now - 1);
                    }
                }
            }
        }
        for (at, tile) in state.tiles.iter().enumerate() {
            if !stays {
                self.seen[at] = left[at] > 0;
            }
            // Who loses land knows it, however dark it is there now.
            let lost = self.known[at].is_some_and(|known| known.side == Some(PLAYER)) && tile.side != Some(PLAYER);
            if self.seen[at] || lost {
                self.known[at] = Some(Tile { unit: None, ..*tile });
            }
        }
    }

    pub fn sees(&self, at: TileId) -> bool {
        self.cloth == Cloth::Off || self.seen[at]
    }

    /// The tiles where the player cannot go: nobody steps into the fog.
    pub fn shut(&self) -> Vec<bool> {
        (0..self.seen.len()).map(|at| !self.sees(at)).collect()
    }

    pub fn knows(&self, at: TileId) -> bool {
        self.cloth == Cloth::Off || self.known[at].is_some()
    }

    /// The state as the player knows it. What was never seen is bare, and whether it is land stands there for the painter.
    pub fn veiled(&self, state: &State) -> State {
        let mut state = state.clone();
        for (at, tile) in state.tiles.iter_mut().enumerate().filter(|(at, _)| !self.sees(*at)) {
            let bare = Tile { side: None, cover: Cover::Empty, base_born: None, unit: None, ..*tile };
            *tile = self.known[at].unwrap_or(bare);
        }
        state
    }

    /// For the painter, whose tiles have these numbers.
    pub fn veil(&self, ids: &[TileId]) -> Veil {
        let known = |at: &TileId| match () {
            () if self.sees(*at) => Known::Seen,
            () if self.knows(*at) => Known::Before,
            () => Known::Never,
        };
        Veil { cloth: self.cloth, tiles: ids.iter().map(known).collect(), near: 0. }
    }

    /// Whether a movement is seen.
    pub fn shows(&self, step: &Move) -> bool {
        match step {
            Move::Rise { at, .. }
            | Move::Fall { at, .. }
            | Move::Dark { at }
            | Move::Claim { at, .. }
            | Move::Stand { at, .. } => self.sees(*at),
            Move::Fly { to, .. } => self.sees(*to),
            Move::Walk { way, .. } => [way.first(), way.last()].into_iter().flatten().any(|at| self.sees(*at)),
        }
    }
}

/// By number, as the page gives them.
pub(crate) fn read([cloth, range, home]: [u32; 3]) -> Switches {
    Switches {
        cloth: [Cloth::Both, Cloth::Cloud, Cloth::Off][cloth as usize % 3],
        range: range.clamp(1, 4) as usize,
        home: [Home::Lava, Home::Ice, Home::Moor][home as usize % 3],
    }
}

/// A match that a bot has played for red for so many turns, and each state red has seen.
pub(crate) fn midway(number: u32, turns: u32) -> (Match, Vec<State>) {
    let level = Free::of(number).expect("a scene has a planet").level();
    let (mut game, mut seen) = (Match::start(&level), vec![level.first.clone()]);
    let red = Rival { side: PLAYER, hostility: 40, logic: Logic::Short };
    for _ in 0..turns {
        let mut mind = Mind::new(game.state(), red, number);
        while game.state().side == PLAYER && game.winner().is_none() {
            let command = mind.choose(game.state());
            game.send(command).expect("a bot gives legal commands");
            seen.push(game.state().clone());
        }
        while game.state().side != PLAYER && game.winner().is_none() && game.rival().is_some() {
            seen.push(game.state().clone());
        }
    }
    (game, seen)
}

fn scene(number: u32, turns: u32, switches: [u32; 3], whole: bool) -> Box<dyn Place> {
    switch(read(switches));
    let (game, seen) = midway(number, turns);
    Box::new(Play { whole, ..Play::fog(game, seen) })
}

macro_rules! scenes {
    ($($name:literal $number:literal $turns:literal [$($switch:literal)*] $whole:literal;)*) => {
        &[$(($name, || scene($number, $turns, [$($switch),*], $whole))),*]
    };
}

pub(crate) const SCENES: &[Scene] = scenes! {
    "fog-both-lava" 4120007 2 [0 2 0] false;
    "fog-both-lava-whole" 5220007 3 [0 2 0] true;
    "fog-both-ice" 4120007 2 [0 2 1] false;
    "fog-both-ice-whole" 5220007 3 [0 2 1] true;
    "fog-both-moor" 4120007 2 [0 2 2] false;
    "fog-both-moor-whole" 5220007 3 [0 2 2] true;
    "fog-cloud-lava" 4120007 2 [1 2 0] false;
    "fog-cloud-lava-whole" 5220007 3 [1 2 0] true;
    "fog-cloud-ice" 4120007 2 [1 2 1] false;
    "fog-cloud-ice-whole" 5220007 3 [1 2 1] true;
    "fog-cloud-moor" 4120007 2 [1 2 2] false;
    "fog-cloud-moor-whole" 5220007 3 [1 2 2] true;
    "fog-start" 4120007 0 [0 2 0] false;
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_move_shows_nothing_new_until_the_turn_ends_and_none_goes_into_the_fog() {
        for planet in 1..=12 {
            let (mut game, seen) = midway(Free { size: 4, rivals: 1, sharp: 2, planet }.number(), 2);
            let mut fog = Fog::new(seen[0].tiles.len(), read([0, 2, 0]));
            seen.iter().for_each(|state| fog.look(state));
            fog.look(game.state());
            let before = fog.seen.clone();
            loop {
                game.shut(fog.shut());
                let units = game.answers().useful.units.clone();
                let ways = |at: &usize| game.answers().ways(*at).unwrap().claim.clone();
                assert!(units.iter().flat_map(ways).all(|to| fog.sees(to)));
                let step = units.iter().find_map(|at| Some((*at, *ways(at).first()?)));
                let Some((from, to)) = step else { break };
                game.send(rules::Command::Move { from, to }).unwrap();
                fog.look(game.state());
                assert_eq!(fog.seen, before, "planet {planet}: a move lifts the fog");
            }
            assert!(game.can_undo());
            game.send(rules::Command::End).unwrap();
            fog.look(game.state());
            assert_ne!(fog.seen, before, "planet {planet}: the end of the turn lifts it");
        }
    }

    /// Not a test but a count: in which turn a base of a rival comes into sight, while a bot plays for red.
    #[test]
    #[ignore = "a count, run by hand"]
    fn when_is_a_base_found() {
        for (size, rivals) in [(4, 1), (5, 2)] {
            for range in [2] {
                let mut turns: Vec<Option<u32>> = (1..=40)
                    .map(|planet| {
                        let number = Free { size, rivals, sharp: 2, planet }.number();
                        let (_, seen) = midway(number, 12);
                        let mut fog = Fog::new(seen[0].tiles.len(), Switches { range, ..read([0, 2, 0]) });
                        let found = seen.iter().position(|state| {
                            fog.look(state);
                            let base = |at: &usize| {
                                let tile = state.tiles[*at];
                                tile.cover == Cover::Base && tile.side != Some(PLAYER) && fog.sees(*at)
                            };
                            (0..state.tiles.len()).any(|at| base(&at))
                        });
                        found.map(|at| seen[at].turn)
                    })
                    .collect();
                turns.sort_by_key(|turn| turn.unwrap_or(99));
                let late = turns.iter().filter(|turn| turn.is_none()).count();
                println!(
                    "size {size}, {rivals} rivals, sight {range}: half by turn {:?}, nine of ten by {:?}, first {:?}, never in 12 turns {late} of 40",
                    turns[20], turns[36], turns[0]
                );
            }
        }
    }
}
