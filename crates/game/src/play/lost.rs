//! What the rival took, until the first own action.

use rules::{Command, Level, Logic, Rival, Side, State, TileId, campaign};

use super::{Play, hand, line, rival};
use crate::match_::{Lost, Match, PLAYER};
use crate::scenes::Scene;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Loss {
    Units,
    Land,
    Bases,
}

impl Loss {
    pub const ALL: [Loss; 3] = [Loss::Units, Loss::Land, Loss::Bases];

    /// Where to look. A base that moved is found on its new tile.
    pub fn tiles(self, lost: &Lost) -> Vec<TileId> {
        match self {
            Loss::Units => lost.units.clone(),
            Loss::Land => lost.land.clone(),
            Loss::Bases => lost.bases.iter().map(|(_, to)| *to).collect(),
        }
    }
}

/// What is still to be shown: nothing after the first own action, nothing in a rival's turn.
pub(crate) fn open(game: &Match) -> Option<&Lost> {
    let state = game.state();
    (state.side == PLAYER && state.winner.is_none() && !game.can_undo()).then(|| game.lost())
}

pub(crate) const SCENES: &[Scene] = &[
    ("lost", || {
        let mut game = rival::attack(STATE);
        while game.rival().is_some() {}
        Box::new(told(game))
    }),
    // The first turn, once the ring has spoken.
    ("aim", || Box::new(told(Match::start(&campaign().swap_remove(10))))),
    ("starved", || Box::new(told(starved("store 40 3 0")))),
    ("cut-off", || Box::new(told(cut_off(WALK)))),
    ("stuck", || {
        let level = Level { first: stuck(), ..campaign().swap_remove(10) };
        let mut game = Match::start(&level);
        for _ in 0..2 {
            game.send(Command::End).expect("the turn can always end");
        }
        Box::new(told(game))
    }),
    ("grown", || Box::new(Play::scene(grown()))),
    ("idle", || {
        let red = "red 6 38-42 63\nred rank1 38 39!\nred rank2 63\ndrill 41\nstore 40 3 3";
        let level = Level { first: hand::land(red), ..campaign().swap_remove(10) };
        Box::new(Play::scene(Match::start(&level)))
    }),
];

/// First steps where nobody gets any farther, though the player has more tiles.
pub(super) fn stuck() -> State {
    let text = "planet 2\nsides red blue\nallow unit\nspread 0\ngoal land 60 turns 1\nturn 9 red
        land 0 2-4 6 8-9 11-12 15-16 18-19 21\nred 0 3 6 8-9 11-12 15\nblue 2 4 16 18-19 21
        red rank1 3 8\nblue rank1 4 16 18\nbase 0 2\nstore 0 3 9\nstore 2 2 9";
    text.parse().expect("a scene has a state that can be read")
}

/// With the line that begins the turn.
fn told(game: Match) -> Play {
    let words = line::news(&game).map(|words| (words, true));
    let mut play = Play::scene(game);
    play.line.answer(words);
    play.tapped = false;
    play
}

/// A unit had no energy at the end of the last turn, or with another store no ore.
fn starved(store: &str) -> Match {
    let first = hand::land(&format!("red 6 38-42\nred rank3 38 39 41 42\n{store}"));
    let mut game = Match::start(&Level { first, ..campaign().swap_remove(10) });
    game.send(Command::End).expect("the turn can always end");
    while game.rival().is_some() {}
    game
}

const WALK: Command = Command::Move { from: 87, to: 63 };

/// Blue comes between the land of red and a tile of his with a unit on it.
fn cut_off(comes: Command) -> Match {
    let first = hand::land("red 6 38-42 63 65\nblue 66\nred rank1 38 65\nstore 35 9 9\nstore 40 5 7");
    let blue = Rival { side: Side::Blue, hostility: 0, logic: Logic::Still };
    let mut game = Match::start(&Level { first, rivals: vec![blue], ..campaign().swap_remove(10) });
    for command in [Command::End, comes] {
        game.send(command).expect("63 is open to rank 1");
    }
    while game.rival().is_some() {}
    game
}

/// Every spire has spread, once around: onto own land too.
fn grown() -> Match {
    let first = hand::land(
        "spread 100\nred 6 38-42 63 73 88\nred rank1 38 39\nred rank2 63\nspires 41\nstore 40 5 7",
    );
    let mut game = Match::start(&Level { first, ..campaign().swap_remove(7) });
    game.send(Command::End).expect("the turn can always end");
    while game.rival().is_some() {}
    game
}

/// Blue stands beside red with a unit of rank 2.
const STATE: &str = "red 6 38-42 63\nred rank1 38 39 63\npanels 41\nstore 40 5 7";

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use rules::{Event, Rank, Side, apply, neighbours};

    use super::*;
    use crate::play::hand::Hand;
    use crate::play::hud::Chosen;
    use crate::play::signs::signs;
    use crate::play::table::{PHONE, Table};
    use crate::{Game, Input, Screen};

    #[test]
    fn a_loss_is_shown_until_the_first_own_action() {
        let mut game = rival::attack(STATE);
        assert!(open(&game).is_none(), "the rival still moves");
        while game.rival().is_some() {}
        assert_eq!(Loss::ALL.map(|loss| loss.tiles(open(&game).unwrap()).len()), [1, 1, 0]);
        assert_eq!(
            line::news(&game),
            Some(line::Words::new("You lost", "1 unit and 1 tile. Blue's rank 2 took them."))
        );
        let [(at, stood, taker)] = game.lost().taken[..] else { panic!("one tile was taken") };
        assert_eq!((at, stood.unit.map(|unit| unit.rank)), (game.lost().land[0], Some(Rank::One)));
        assert_eq!((taker.side, taker.rank), (Side::Blue, Rank::Two));
        let unit = game.answers().useful.units[0];
        let to = game.answers().ways(unit).unwrap().claim[0];
        game.send(Command::Move { from: unit, to }).unwrap();
        assert!(open(&game).is_none());
    }

    #[test]
    fn a_marked_tile_says_what_stood_there_and_close_brings_the_losses_back() {
        let mut game = rival::attack(STATE);
        while game.rival().is_some() {}
        let at = game.lost().land[0];
        let mut table = Table::on(PHONE, None, told(game));
        let says = |table: &Table| table.play.says(table.game()).unwrap();
        let losses = line::news(table.game()).unwrap();
        assert_eq!(says(&table), losses);
        table.tile(at);
        assert!(format!("{:?}", says(&table)).contains("It took your rank 1."), "{:?}", says(&table));
        table.press("Close");
        assert_eq!(says(&table), losses);
        let unit = table.game().answers().useful.units[0];
        let to = table.game().answers().ways(unit).unwrap().claim[0];
        table.tile(unit);
        assert_ne!(says(&table), losses);
        table.tile(to);
        assert_ne!(table.play.says(table.game()), Some(losses));
    }

    #[test]
    fn who_can_win_reads_that_before_what_was_lost() {
        let state = STATE.replace("store", "goal hold 1\nstore");
        let mut table = Table::on(PHONE, None, Play::scene(rival::attack(&state)));
        table.wait();
        assert!(open(table.game()).is_some());
        assert!(table.game().answers().forecast.wins);
        assert_eq!(table.play.says(table.game()), Some(line::offer()));
    }

    #[test]
    fn who_can_win_after_his_own_move_reads_that_too() {
        let state = "planet 3\nland 2 3 5 6 8 15 33-42 63 65 66 68 73 87 88\nsides red blue\n\
                     goal land 40 turns 3\nred 2 3 5 6 8 35-42 66 87\nblue 34\nbase 34 40\n\
                     store 34 2 2\nstore 40 6 9\nred rank2 35";
        let game = Match::start(&Level { first: state.parse().unwrap(), ..campaign().swap_remove(10) });
        let mut table = Table::on(PHONE, None, Play::scene(game));
        table.play.act(&mut table.shared, Some(Command::Move { from: 35, to: 34 }));
        table.wait();
        assert!(table.game().answers().forecast.wins, "blue has no base left");
        assert_eq!(table.play.says(table.game()), Some(line::offer()));
    }

    #[test]
    fn a_unit_that_fell_comes_before_that_a_rival_wins_soon() {
        let mut game = rival::attack(&STATE.replace("store", "goal land 10 turns 5\nstore"));
        while game.rival().is_some() {}
        assert!(rival::counts(game.state()).is_some() && !game.lost().units.is_empty());
        assert_eq!(line::news(&game).unwrap().name, "You lost");
    }

    #[test]
    fn a_unit_without_energy_was_not_taken() {
        for (store, why) in [("store 40 3 0", "It had no energy."), ("store 40 2 20", "It had no ore.")] {
            let game = starved(store);
            assert_eq!(line::news(&game), Some(line::Words::new("You lost", format!("1 unit. {why}"))));
        }
    }

    #[test]
    fn a_unit_that_fell_with_its_land_was_cut_off() {
        let game = cut_off(WALK);
        let words = "1 unit and 2 tiles. Blue's rank 1 cut them off, with no free tile for a base.";
        assert_eq!(line::news(&game), Some(line::Words::new("You lost", words)));
        let lost = open(&game).unwrap();
        assert_eq!(
            (&lost.units[..], &lost.cut_off[..], &lost.land[..]),
            (&[65][..], &[65][..], &[63, 65][..])
        );
        let tile = game.state().tiles[65];
        assert_eq!((tile.side, tile.unit), (None, None));
        let said = line::chosen(&game, Chosen::Tile(65)).text;
        assert!(said.starts_with("Your unit was cut off, with no free tile for a base."), "{said}");
    }

    #[test]
    fn a_unit_that_was_bought_there_took_it_as_one_that_came() {
        let [came, bought] = [WALK, Command::Beyond { base: 35, at: 63 }].map(cut_off);
        assert_eq!(line::news(&came), line::news(&bought));
        assert_eq!(open(&bought).unwrap().taken[0].2.rank, Rank::One);
    }

    #[test]
    fn who_cuts_off_a_unit_hears_of_it() {
        let first = "planet 3\nland 38-41 63 66 68\nsides red blue\nred 38-41\nblue 63 66 68\nbase 40 68\n\
                     red rank1 39\nblue rank1 63\nstore 40 5 7";
        let first = first.parse().expect("a state that can be read");
        let mut game = Match::start(&Level { first, ..campaign().swap_remove(10) });
        let cut = Command::Move { from: 39, to: 66 };
        let events = apply(game.state(), cut).unwrap().1;
        game.send(cut).unwrap();
        let words = line::Words::new("Blue lost 1 unit", "Cut off, with no free tile for a base.");
        assert_eq!(line::brought(&game, cut, &events), Some(words));
        assert_eq!(game.state().tiles[63].unit, None);
    }

    #[test]
    fn who_joins_his_land_hears_why_ore_and_energy_change() {
        let near = |id: TileId| neighbours(3, id).to_vec();
        // The base, the free tile beside it, what lies behind that, the unit on the other side, and blue far away.
        let (base, free) = (42, near(42)[0]);
        let there = near(free).into_iter().find(|id| *id != base && !near(base).contains(id)).unwrap();
        let unit = near(base).into_iter().find(|id| *id != free && !near(there).contains(id)).unwrap();
        let far =
            |id: &TileId| [base, free, there, unit].iter().all(|own| own != id && !near(*own).contains(id));
        let blue = (0..92).find(far).unwrap();
        for (what, name) in [
            (format!("drill {there}\nbase {base} {blue}"), "Your drill works again"),
            (format!("base {base} {there} {blue}\nstore {there} 1 1"), "Your land is one again"),
            // Panels change nothing at once: what is said is that it is enough land.
            (format!("panels {there}\nbase {base} {blue}"), "Enough land"),
        ] {
            let first = format!(
                "planet 3\nland {base} {free} {there} {unit} {blue}\nsides red blue\nred {base} {there} {unit}\n\
                 blue {blue}\n{what}\nred rank1 {unit}\nstore {base} 5 7"
            );
            let first = first.parse().expect("a state that can be read");
            let mut game = Match::start(&Level { first, ..campaign().swap_remove(10) });
            let join = Command::Move { from: unit, to: free };
            let events = apply(game.state(), join).unwrap().1;
            game.send(join).unwrap();
            let words = line::brought(&game, join, &events).map(|words| words.name);
            assert_eq!(words.unwrap_or_default(), name);
        }
    }

    fn told_by(game: &Game, words: &str) -> bool {
        game.said().contains(words)
    }

    fn scene(name: &str) -> Game {
        let mut game = Game::scene(name).unwrap();
        game.input(Input::Still(true));
        game.input(Input::Screen(Screen {
            width: 780,
            height: 1688,
            density: 2.0,
            covered: [47.0, 0.0, 34.0, 0.0],
        }));
        game.frame(0.0);
        game
    }

    /// The sky.
    fn tap(game: &mut Game) {
        let (id, x, y) = (1, 30.0, 1100.0);
        game.input(Input::Press { id, x, y });
        game.input(Input::Release { id, x, y });
        game.frame(0.0);
    }

    #[test]
    fn the_first_turn_says_the_goal_until_a_tap() {
        let mut game = scene("aim");
        assert!(told_by(&game, "Goal. Hold 18 of 30 tiles for 3 turns. You hold 9."), "{}", game.said());
        tap(&mut game);
        assert!(!told_by(&game, "Goal. Hold"));
    }

    #[test]
    fn what_was_taken_is_marked_until_a_tap() {
        let mut game = scene("lost");
        let marked = game.picture().tones.clone();
        tap(&mut game);
        assert_ne!(marked, game.picture().tones);
        let mut play = Play::scene(Match::start(&campaign().swap_remove(10)));
        let mut lost = rival::attack(STATE);
        while lost.rival().is_some() {}
        assert!(play.taken(&lost).is_empty());
        play.tapped = false;
        assert_eq!(play.taken(&lost), lost.lost().land);
        assert!(!lost.lost().land.is_empty());
    }

    fn at(game: &Match, hand: &Hand, name: &str) -> Vec<TileId> {
        let signs = signs(game, hand, None);
        let kinds: BTreeSet<&str> = signs.iter().map(|sign| sign.name).collect();
        assert!(kinds.len() <= 3, "{kinds:?}");
        signs.iter().filter(|sign| sign.name == name).map(|sign| sign.at).collect()
    }

    #[test]
    fn spires_on_own_land_say_what_they_take() {
        let mut game = grown();
        let hand = Hand::default();
        let news = game.lost().grown.clone();
        assert!(!news.is_empty() && !news.contains(&41));
        assert_eq!(at(&game, &hand, "cost"), news);
        // The whole realm says it once a tile of it is chosen, news or not. Its base sells what clears them.
        let unit = game.answers().useful.units[0];
        let to = game.answers().ways(unit).unwrap().claim[0];
        game.send(Command::Move { from: unit, to }).unwrap();
        assert!(at(&game, &hand, "cost").is_empty());
        let cost = |tile| at(&game, &Hand { chosen: Some(Chosen::Tile(tile)), ..Hand::default() }, "cost");
        assert!(cost(42).contains(&41) && cost(40).is_empty());
    }

    #[test]
    fn a_drill_without_energy_says_so() {
        for (energy, idle) in [(0, vec![6, 41]), (3, vec![41]), (9, vec![])] {
            let first = hand::land(&format!("red 6 38-42\nred rank2 38 39\ndrill 41\nstore 40 3 {energy}"));
            let mut game = Match::start(&Level { first, ..campaign().swap_remove(10) });
            assert_eq!(game.answers().idle, idle);
            assert_eq!(at(&game, &Hand::default(), "energy-out"), idle);
            // It is no guess: these give nothing.
            let events = game.send(Command::End).unwrap();
            let stood =
                events.iter().filter_map(|e| if let Event::Idle { at, .. } = e { Some(*at) } else { None });
            assert_eq!(stood.collect::<Vec<_>>(), idle);
        }
    }
}
