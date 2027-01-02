//! Several people at one device. The turn of the next one begins at once: the planet turns to the new land, and the plate
//! says whose turn it is.

use kit::plate::Told;
use rules::{Command, Free, Level, Side, State};

use super::hud::Zones;
use super::{Play, line};
use crate::free::scenery;
use crate::match_::{Match, Seat, Terms};
use crate::place::Place;
use crate::scenes::Scene;
use crate::settings::once;

/// Seconds in which a tap on End turn is still one of the person before.
const LATE: f64 = 0.6;

impl Play {
    /// The turn of another person has begun: nothing of the one before is left in hand.
    pub(super) fn pass(&mut self, game: &Match) {
        self.stop();
        (self.tapped, self.looks, self.passed) = (false, false, self.time);
        self.fled.clear();
        self.opens(game);
    }

    /// The planet goes to the land of whose turn it is. In the first turn of all it lies so that one sees everybody.
    pub(super) fn opens(&mut self, game: &Match) {
        self.lands = game.is_shared() && !game.kept().is_empty();
    }

    /// The largest part of that land comes into the middle of what the plate leaves of the planet.
    pub(super) fn land(&mut self, game: &Match, zones: &Zones) {
        let words = line::turn(game);
        let told = Told { name: &words.name, words: &words.text, ..Told::default() };
        let [_, plate, ..] = self.view(game).plate(zones, &told);
        let realms = game.answers().realms.iter().map(|holding| &holding.realm);
        let base = realms.max_by_key(|realm| realm.tiles.len()).and_then(|realm| realm.base);
        let Some((stage, base)) = self.stage.as_mut().zip(base) else { return };
        let Some([x, y, radius]) = stage.circle() else { return };
        let low = if zones.upright { (y + radius).min(plate.into()) } else { y + radius };
        stage.land(base, [x, (y - radius + low) / 2.].map(|at| at as i32));
    }

    /// Whether a tap can still be one of the person before. A turn cannot be had back.
    pub(super) fn is_late(&self) -> bool {
        self.time - self.passed < LATE
    }
}

/// The planet of the scenes, and who plays there: two people, and a bot between them.
const PLANET: Free = Free { size: 5, rivals: 2, sharp: 1, planet: 471 };

/// `change`: what has happened there.
fn three(change: impl FnOnce(&mut State)) -> Match {
    let mut level = PLANET.level();
    change(&mut level.first);
    let seats = Some([Seat::Rival(1), Seat::Person, Seat::Nobody]);
    Match::with(&level, Terms { seats, scenery: scenery(&level), ..Terms::default() })
}

/// Green has won, for the receipt.
pub(super) fn won() -> (Level, Match) {
    let game = three(|state| {
        let is_free = |at: &usize| state.tiles[*at].land && state.tiles[*at].side.is_none();
        let free: Vec<_> = (0..state.tiles.len()).filter(is_free).collect();
        for (i, at) in free.into_iter().enumerate() {
            state.tiles[at].side = Some(if i % 5 == 0 { Side::Red } else { Side::Green });
        }
        (state.lost, state.winner) = ([7, 4, 3, 0], Some(Side::Green));
    });
    (PLANET.level(), game)
}

/// On the planet that free play has chosen.
fn scene(rounds: usize) -> Box<dyn Place> {
    once(Box::new(Play::left()), move |shared| {
        let mut game = three(|_| {});
        for _ in 0..rounds {
            game.send(Command::End).expect("the turn can always end");
            while game.rival().is_some() {}
        }
        shared.set_free(Some(PLANET));
        shared.save.playing = Some(game);
    })
}

pub(crate) const SCENES: &[Scene] = &[
    ("people", || scene(0)),
    // Green, for the first time.
    ("people-next", || scene(1)),
];

#[cfg(test)]
mod tests {
    use kit::Tone;

    use super::super::table::{PHONE, Table};
    use super::*;
    use crate::match_::{PLAYER, called};
    use crate::{Input, Key};

    fn table(game: Match) -> Table {
        let save = crate::save::Save { playing: Some(game), ..Default::default() };
        Table::on(PHONE, Some(&save.to_string()), Play::left())
    }

    fn end(table: &mut Table) {
        table.play.input(&mut table.shared, Input::Key(Key::End));
    }

    #[test]
    fn the_turn_of_the_next_person_begins_at_once() {
        let mut table = table(three(|_| {}));
        let says = |table: &Table| table.play.line.said().join(" ");
        assert!(says(&table).contains("Red's turn. Hold "), "{}", says(&table));
        end(&mut table);
        table.wait();
        let state = table.game().state();
        assert_eq!((state.side, called(state, PLAYER), state.turn), (PLAYER, Side::Green, 0));
        assert!(says(&table).contains("Green's turn. "), "{}", says(&table));
        let base = state.stores.keys().copied().find(|at| state.tiles[*at].side == Some(PLAYER)).unwrap();
        assert!(table.play.stage.as_ref().unwrap().well(base) > 0.7, "the planet has turned there");
        for side in [Side::Red, Side::Yellow, Side::Green] {
            assert!(table.picture.tones.contains(&Tone::side(side as u8)), "{side:?} keeps its colour");
        }
    }

    #[test]
    fn a_second_tap_on_end_turn_is_none_of_the_next_person() {
        let level = PLANET.level();
        let seats = Some([Seat::Person, Seat::Rival(1), Seat::Nobody]);
        let mut table =
            table(Match::with(&level, Terms { seats, scenery: scenery(&level), ..Terms::default() }));
        end(&mut table);
        end(&mut table);
        let yellow = |table: &Table| called(table.game().state(), PLAYER) == Side::Yellow;
        assert!(yellow(&table) && table.game().state().side == PLAYER);
        for _ in 0..3 {
            table.play.frame(&mut table.shared, 0.3, &mut table.picture);
        }
        end(&mut table);
        table.wait();
        assert!(!yellow(&table));
    }

    #[test]
    fn whoever_wins_the_end_is_one_for_all_and_begins_again_with_the_same_seats() {
        for winner in [Side::Red, Side::Yellow, Side::Green] {
            let mut table = table(three(|_| {}));
            let game = three(|state| state.winner = Some(winner));
            let terms = game.terms().clone();
            table.shared.save.playing = Some(game);
            table.play = Play::left();
            for _ in 0..4 {
                table.play.frame(&mut table.shared, 1., &mut table.picture);
            }
            let said = table.play.said(&table.shared).join(" ");
            assert!(said.contains(&format!("{winner:?} has won")), "{said}");
            let save = &table.shared.save;
            assert!(save.playing.is_none() && save.done.is_empty() && save.counts.is_empty());
            let again = table.play.controls(&table.shared).len() - 1;
            Place::press(&mut table.play, &mut table.shared, again);
            assert_eq!(table.game().terms(), &terms);
            assert!(table.game().kept().is_empty() && table.game().winner().is_none());
        }
    }
}
