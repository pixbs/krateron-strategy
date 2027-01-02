//! What the player knows of a planet in fog: only that is shown, counted and told. The rules keep it: R-FOG-01.

use std::borrow::Cow;

use kit::Picture;
use planet::{Home, Known};
use rivals::Mind;
use rules::{Command, Event, Fog, Free, Logic, Rank, Rival, Seen, Side, State, Tile, TileId, seen};

use super::hand::Hand;
use super::hud::Chosen;
use super::{Play, motion};
use crate::free::scenery;
use crate::match_::{Match, PLAYER, Scenery, Terms};
use crate::place::{Frame, Place, Shared};
use crate::scenes::Scene;
use crate::{Control, Input};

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

/// The units of the next wave, where the player sees: R-MID-09.
pub(crate) fn coming(state: &State) -> Vec<(TileId, Side, Rank)> {
    rules::coming(state).into_iter().filter(|(at, ..)| has(state, *at) == Seen::Now).collect()
}

/// The units that sleep, where the player sees: R-MID-10.
pub(crate) fn sleepers(state: &State) -> Vec<(TileId, Side, Rank)> {
    rules::sleepers(state).into_iter().filter(|(at, ..)| has(state, *at) == Seen::Now).collect()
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
        Event::Turn { .. } | Event::Won { .. } | Event::Midway { .. } => Some(event),
    };
    events.into_iter().filter_map(shown).collect()
}

/// Land that the first view of a planet lies around where there is one base: in fog only what is the player's, or the view
/// would tell where the rest lies.
pub(crate) fn is_home(state: &State, tile: &Tile) -> bool {
    tile.land && (state.fog.is_none() || tile.side == Some(PLAYER))
}

/// Whether a planet of the map without fog has the same land: then the land is no secret.
pub(crate) fn is_told(state: &State) -> bool {
    let land = |state: &State| state.tiles.iter().map(|tile| tile.land).collect::<Vec<_>>();
    rules::planets().iter().any(|level| level.first.fog.is_none() && land(&level.first) == land(state))
}

/// What a scene shows of a planet in fog.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shows {
    Whole,
    Near,
    /// A unit is chosen: what it can reach is bright, as far as one sees.
    Unit,
    /// A finger was on the clouds.
    Tap,
}

/// A free planet in fog, after a bot has played so many turns for red and red has then done nothing for some more, so that
/// it lost land it has seen.
fn scene(number: u32, [plays, rests]: [u32; 2], home: Home, shows: Shows) -> Box<dyn Place> {
    let mut level = Free::of(number).expect("a scene has a planet").level();
    Fog::lay(&mut level.first);
    let scenery = Scenery { home, ..scenery(&level) };
    let mut game = Match::with(&level, Terms { scenery, ..Terms::default() });
    let red = Rival { side: PLAYER, hostility: 40, logic: Logic::Short };
    while game.state().turn < plays + rests && game.winner().is_none() {
        let mut mind = Mind::new(game.state(), red, number);
        while game.state().side == PLAYER && game.winner().is_none() {
            let rests = game.state().turn >= plays;
            let command = if rests { Command::End } else { mind.choose(game.state()) };
            game.send(command).expect("a bot gives legal commands");
        }
        while game.rival().is_some() {}
    }
    let unit = game.answers().useful.units.first().filter(|_| shows == Shows::Unit);
    let hand = Hand { chosen: unit.map(|at| Chosen::Unit(*at)), ..Hand::default() };
    Box::new(Clouds { play: Play::holding(game, hand), shows })
}

struct Clouds {
    play: Play,
    shows: Shows,
}

impl Place for Clouds {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        self.play.input(shared, input);
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        self.play.ready(shared);
        match std::mem::replace(&mut self.shows, Shows::Whole) {
            Shows::Near => self.play.stage.iter_mut().for_each(|stage| stage.aside(0.0, 1.0)),
            Shows::Tap => {
                let state = shared.save.playing.as_ref().expect("it is played").state();
                let never = (0..state.tiles.len()).find(|at| has(state, *at) == Seen::Never);
                self.play.hand(shared, never);
            }
            _ => {}
        }
        self.play.frame(shared, seconds, picture)
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        self.play.controls(shared)
    }
}

pub(crate) const SCENES: &[Scene] = &[
    ("fog", || scene(4_120_007, [1, 0], Home::ICE, Shows::Whole)),
    ("fog-lava", || scene(5_220_007, [3, 0], Home::LAVA, Shows::Whole)),
    ("fog-lava-near", || scene(5_220_007, [3, 0], Home::LAVA, Shows::Near)),
    ("fog-moor", || scene(5_220_007, [3, 0], Home::MOOR, Shows::Whole)),
    ("fog-before", || scene(5_220_007, [6, 8], Home::ICE, Shows::Whole)),
    ("fog-before-lava", || scene(5_220_007, [6, 8], Home::LAVA, Shows::Whole)),
    ("fog-unit", || scene(5_220_007, [6, 4], Home::MOOR, Shows::Unit)),
    ("fog-tap", || scene(4_120_007, [1, 0], Home::ICE, Shows::Tap)),
];

#[cfg(test)]
mod tests {
    use planet::build::marks::Marks;
    use planet::build::world::Look;
    use rules::Cover;

    use super::*;
    use crate::Screen;
    use crate::match_::{Seat, Table};
    use crate::play::hud::Zones;
    use crate::play::line;
    use crate::play::stage::{Room, Stage};
    use crate::save::Save;

    fn start(planet: u32) -> Match {
        let mut level = Free { size: 4, rivals: 1, sharp: 3, planet }.level();
        Fog::lay(&mut level.first);
        Match::start(&level)
    }

    #[test]
    fn the_clouds_lie_there_before_the_match_begins() {
        let screen = Screen { width: 780, height: 1688, density: 2.0, covered: [0.0; 4] };
        let (game, room) = (start(1), Room::of(&Zones::new(&screen)));
        let [near, played] = [false, true].map(|plays| {
            let mut stage = Stage::of(game.state(), game.scenery());
            if plays {
                stage.show(game.state(), &Marks::default());
            }
            stage.step(0.0, room, true);
            let mut picture = screen.picture();
            stage.draw(&mut picture);
            picture.tones
        });
        assert!(near == played, "what is near on the map and in free play is another picture");
    }

    #[test]
    fn a_match_of_free_play_in_fog_goes_on_from_the_save_and_a_command_can_be_undone() {
        let free = Free { size: 4, rivals: 2, sharp: 2, planet: 7 };
        let seats = [Seat::Rival(2), Seat::Nobody, Seat::Rival(1)];
        let table = Table { seats, fog: true, ..Table::default() };
        let mut game = Match::with(&free.level(), table.terms(Look::default(), Home::ICE));
        assert!(game.state().fog.is_some());
        for _ in 0..4 {
            turn(&mut game);
            while game.rival().is_some() {}
        }
        let red = Rival { side: PLAYER, hostility: 50, logic: Logic::Greedy };
        let command = Mind::new(game.state(), red, 1).choose(game.state());
        let before = game.state().clone();
        game.send(command).unwrap();
        assert!(command != Command::End && game.undo());
        assert_eq!(game.state(), &before);
        let save = Save { playing: Some(game), ..Save::default() };
        let text = save.to_string();
        assert!(text.contains(" seats 2/nobody/1 land 60 fog looks "), "{text}");
        let again = Save::read(&text, &[]).playing.expect("it goes on");
        assert_eq!(again.state(), &before);
        // Without fog the text is as it was before there was any, and is read so.
        let clear = Table { fog: false, ..table };
        let playing = Some(Match::with(&free.level(), clear.terms(Look::default(), Home::ICE)));
        let text = Save { playing, table: clear, ..Save::default() }.to_string();
        assert!(!text.contains("fog"), "{text}");
        let old = Save::read(&text, &[]);
        assert!(old.table == clear && old.playing.is_some_and(|game| game.state().fog.is_none()));
    }

    /// What one turn of a bot for red gives, and what it sees of that.
    fn turn(game: &mut Match) -> Vec<Event> {
        let mut mind =
            Mind::new(game.state(), Rival { side: PLAYER, hostility: 50, logic: Logic::Greedy }, 1);
        let mut events = Vec::new();
        while game.state().side == PLAYER && game.winner().is_none() {
            let before = veil(game.state());
            let command = mind.choose(game.state());
            events.extend(game.send(command).expect("what it knows to be legal is legal"));
            // With the last tile of the planet the match is over.
            let lifts = veil(game.state()) != before && game.winner().is_none();
            assert!(command == Command::End || !lifts, "{command:?} lifts the fog");
        }
        events
    }

    #[test]
    fn nothing_out_of_sight_is_shown_or_told() {
        let (mut hidden, mut seen) = (0, 0);
        for planet in 0..3 {
            let mut game = start(planet);
            while game.state().turn < 25 && game.winner().is_none() {
                turn(&mut game);
                let now = veil(game.state());
                let sees = |at: &TileId| now.is_empty() || now[*at] == Known::Now;
                while game.winner().is_none() && game.state().side != PLAYER && game.think() {
                    let ahead = game.ahead().back().unwrap();
                    for (at, tile) in ahead.next.tiles.iter().enumerate() {
                        assert!(tile.unit.is_none() || sees(&at), "a unit in the fog on {at}");
                    }
                    for event in &ahead.events {
                        let at = match event {
                            Event::Moved { to: at, .. }
                            | Event::Claimed { at, .. }
                            | Event::BaseFounded { at, .. }
                            | Event::BaseMoved { to: at, .. }
                            | Event::Made { at, .. }
                            | Event::Spread { to: at, .. } => at,
                            _ => continue,
                        };
                        assert!(sees(at), "{event:?}");
                        seen += 1;
                    }
                    hidden +=
                        usize::from(matches!(ahead.command, Command::Move { .. }) && ahead.events.is_empty());
                    game.rival();
                }
            }
        }
        assert!(hidden > 20 && seen > 20, "{hidden} moves in the fog, {seen} things seen");
    }

    #[test]
    fn a_tile_in_the_fog_says_so_whatever_is_in_hand() {
        let game = start(1);
        let never = (0..162).find(|at| has(game.state(), *at) == Seen::Never).unwrap();
        let unit = game.answers().useful.units[0];
        for from in [None, Some(unit)] {
            let (words, _) = line::tapped(&game, from, never, false).unwrap();
            assert_eq!(words.name, crate::words::word!("fog.name"));
        }
        // The base of blue is not among what is known.
        let bases = game.state().tiles.iter().filter(|tile| tile.cover == Cover::Base);
        assert_eq!(bases.count(), 1);
    }

    #[test]
    fn a_turn_in_the_fog_takes_a_second_and_the_planet_stays() {
        let mut shared = Shared::new(None);
        shared.screen = Screen { width: 780, height: 1688, density: 2.0, covered: [0.0; 4] };
        let mut picture = shared.screen.picture();
        let mut play = Play::scene(start(1));
        for _ in 0..40 {
            play.frame(&mut shared, 0.05, &mut picture);
        }
        play.act(&mut shared, Some(Command::End));
        let view = play.stage.as_ref().unwrap().heads();
        let mut seconds = 0.0;
        while shared.save.playing.as_ref().unwrap().state().side != PLAYER {
            play.frame(&mut shared, 0.05, &mut picture);
            seconds += 0.05;
            assert!(seconds < 3.0, "blue is far away, and his turn does not end");
        }
        assert!(seconds >= HOLDS, "{seconds} seconds");
        assert_eq!(play.stage.as_ref().unwrap().heads(), view);
    }
}
