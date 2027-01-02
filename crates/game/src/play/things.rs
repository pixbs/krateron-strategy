//! The scenes of things that skills bring, and what is seen of them.

use kit::Picture;
use rules::{Command, Level, TileId, campaign};

use super::Play;
use super::hand::{self, RED};
use super::hud::Chosen;
use crate::match_::Match;
use crate::place::{Frame, Place, Shared};
use crate::scenes::Scene;
use crate::{Control, Input};

const SKILLS: &str = "skills rank2 rank3 panels crossing again drill harvest deep";

/// Red at the shore of a bay, one tile of water before more land.
const BAY: &str = "land 45-47\nred 6 40-42 88\nred rank1 88";

/// A match, and what is done in it with the first picture.
struct Done {
    play: Play,
    command: Option<Command>,
}

impl Place for Done {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        self.play.input(shared, input);
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        if let Some(command) = self.command.take() {
            self.play.frame(shared, 0.0, picture);
            self.play.act(shared, Some(command));
        }
        self.play.frame(shared, seconds, picture)
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        self.play.controls(shared)
    }
}

/// The land of the pictures with the first eight skills in it. `more`: the lines of what stands there, the store the last.
fn scene(more: &str, chosen: Option<TileId>) -> Play {
    let first = hand::land(&format!("{SKILLS}\n{more}"));
    let mut play = Play::scene(Match::start(&Level { first, ..campaign().swap_remove(10) }));
    play.hand.chosen = chosen.map(Chosen::Unit);
    play
}

/// A unit that is done, after panels were bought.
fn again(more: &str) -> Play {
    let first = hand::land(&format!("{SKILLS}\n{RED}\nlearnt red rank2 panels crossing again drill\n{more}"));
    let mut game = Match::start(&Level { first, ..campaign().swap_remove(10) });
    game.send(Command::Panels(41)).expect("a scene buys what it can pay");
    let mut play = Play::scene(game);
    play.hand.chosen = Some(Chosen::Unit(39));
    play
}

/// The base in hand, where energy can become ore. `store`: its ore and its energy.
fn barter(store: &str) -> Play {
    let skills = "skills salvage barter\nlearnt red salvage barter";
    let first = hand::land(&format!("{RED}\n{skills}\nstore 40 {store}"));
    let mut play = Play::scene(Match::start(&Level { first, ..campaign().swap_remove(10) }));
    play.hand.chosen = Some(Chosen::Tile(40));
    play
}

pub(crate) const SCENES: &[Scene] = &[
    ("barter", || Box::new(barter("3 9"))),
    ("barter-dear", || Box::new(barter("3 2"))),
    ("crossing", || Box::new(scene(&format!("{BAY}\nlearnt red panels crossing\nstore 40 5 7"), Some(88)))),
    ("again", || Box::new(again("store 40 5 7"))),
    ("again-dear", || Box::new(again("again 40 1\nstore 40 5 4"))),
    ("harvest", || {
        let play = scene(&format!("{RED}\nlearnt red drill harvest\nstore 40 3 7"), None);
        Box::new(Done { play, command: Some(Command::Move { from: 63, to: 66 }) })
    }),
];
#[cfg(test)]
mod tests {
    use planet::build::moving::Move;
    use rules::{Purchase, Store, apply};

    use super::*;
    use crate::match_::PLAYER;
    use crate::play::hud::Press;
    use crate::play::line::{self, Words};
    use crate::play::motion::Motion;
    use crate::play::signs;
    use crate::play::signs::Sign;
    use crate::play::table::Table;

    fn table(play: Play) -> Table {
        let mut table = Table::new(1);
        table.play = play;
        table.wait();
        table
    }

    fn game(more: &str) -> Match {
        let first = hand::land(&format!("{SKILLS}\n{more}"));
        Match::start(&Level { first, ..campaign().swap_remove(10) })
    }

    fn unit(at: TileId) -> hand::Hand {
        hand::Hand { chosen: Some(Chosen::Unit(at)), ..hand::Hand::default() }
    }

    fn at(signs: &[Sign], name: &str) -> Vec<TileId> {
        let mut at: Vec<TileId> = signs.iter().filter(|sign| sign.name == name).map(|sign| sign.at).collect();
        at.sort_unstable();
        at
    }

    #[test]
    fn a_unit_goes_over_the_water() {
        let game = game(&format!("{BAY}\nlearnt red panels crossing\nstore 40 5 7"));
        let reach = unit(88).marks(&game).reach;
        assert!([45, 46, 47].iter().all(|far| reach.contains(far)));
        for (from, way) in [(88, vec![88, 47]), (40, vec![40, 42, 88, 47])] {
            let mut before = game.state().clone();
            before.tiles[from].unit = before.tiles[88].unit.take();
            let (after, events) = apply(&before, Command::Move { from, to: 47 }).unwrap();
            let moves = Motion::new(&before, &after, &events, false).moves();
            let walk =
                moves.iter().find_map(|m| if let Move::Walk { way, .. } = m { Some(way) } else { None });
            assert_eq!((walk.unwrap().first(), walk.unwrap().last()), (way.first(), way.last()));
            assert_eq!(walk.unwrap().len(), way.len());
        }
        let mut table = table(scene(&format!("{BAY}\nlearnt red panels crossing\nstore 40 5 7"), Some(88)));
        table.tile(47);
        assert_eq!(table.game().state().tiles[47].side, Some(PLAYER));
    }

    #[test]
    fn a_unit_moves_again() {
        let mut table = table(again("store 40 5 7"));
        table.press("Move again");
        let state = table.game().state();
        assert!(!state.tiles[39].unit.unwrap().acted);
        assert_eq!(state.stores[&40], Store { ore: 3, energy: 4 });
        assert_eq!(table.play.hand.chosen, Some(Chosen::Unit(39)), "it can go at once");
        assert!(table.control("Move again").is_none() && table.control("Rank up").is_some());
        table.press("Close");
        table.press("Undo");
        assert!(table.game().state().tiles[39].unit.unwrap().acted);

        let dear = self::table(again("again 40 1\nstore 40 5 4"));
        assert!(dear.control("Move again").is_none());
        let words = line::refused(dear.game(), &dear.play.hand, Press::Again(39));
        assert_eq!(words, Some(Words::new("Too dear", "Costs 6 energy, you have 4.")));
    }

    #[test]
    fn a_base_barters_as_often_as_it_has_energy() {
        let mut table = table(barter("3 9"));
        for store in [Store { ore: 4, energy: 5 }, Store { ore: 5, energy: 1 }] {
            table.press("Barter");
            assert_eq!(table.game().state().stores[&40], store);
            assert_eq!(table.play.hand.chosen, Some(Chosen::Tile(40)), "once more with one tap");
        }
        assert!(table.control("Barter").is_none());
        let words = line::refused(table.game(), &table.play.hand, Press::Barter(40));
        assert_eq!(words, Some(Words::new("Too dear", "Costs 4 energy, you have 1.")));
        table.press("Close");
        table.press("Undo");
        assert_eq!(table.game().state().stores[&40], Store { ore: 4, energy: 5 });
    }

    #[test]
    fn who_goes_dark_for_a_second_move_is_seen_before() {
        let game = game(
            "red 38-42\nred rank2 39!\nred rank3 38 41\nred rank1 42\nlearnt red rank2 panels crossing again\nstore 40 5 3",
        );
        let dark = |pressed| at(&signs::signs(&game, &unit(39), pressed), "dark").len();
        assert!(dark(Some(Press::Again(39))) > dark(None));
    }

    #[test]
    fn a_harvest_hops_once_while_the_store_counts_up() {
        let command = Command::Move { from: 63, to: 66 };
        for (learnt, wanted) in [("drill harvest", vec![5]), ("drill", vec![])] {
            let game = game(&format!("{RED}\nlearnt red {learnt}\nstore 40 3 7"));
            let (after, events) = apply(game.state(), command).unwrap();
            let mut motion = Motion::new(game.state(), &after, &events, false);
            let (mut ups, mut seen) = (Vec::new(), Vec::new());
            while !motion.over() {
                ups.extend(motion.hops().iter().map(|(at, up)| (*at, *up)));
                seen.push(after.stores[&40].ore - motion.comes().map_or(0, |(_, ore)| ore));
                motion.step(1.0 / 12.0);
            }
            assert_eq!(ups.len(), wanted.iter().sum::<usize>());
            assert!(ups.iter().all(|(at, up)| *at == 66 && (0..=2).contains(up)));
            assert!(seen.is_sorted());
            assert_eq!((seen[0], after.stores[&40].ore), if wanted.is_empty() { (3, 3) } else { (3, 5) });
            assert!(motion.hops().is_empty() && motion.comes().is_none_or(|(_, ore)| ore == 0));
        }
    }

    #[test]
    fn a_drill_says_what_it_gives_now() {
        for (learnt, ore) in [("drill", 2), ("drill harvest deep", 3)] {
            let mut play = scene(&format!("{RED}\nlearnt red {learnt}\nstore 40 9 7"), None);
            play.hand.chosen = Some(Chosen::Tile(41));
            let table = table(play);
            let words = line::pressed(table.game(), &table.play.hand, Some(Press::Buy(Purchase::Drill)));
            let words = format!("{words:?}");
            assert!(words.contains(&format!("({ore}, \"ore\")")), "{words}");
        }
    }
}
