//! What the rival took, until the first own action.

use rules::{Command, Level, TileId, campaign};

use super::hand;
use super::{Play, rival};
use crate::match_::{Lost, Match, PLAYER};
use crate::scenes::Scene;

/// Each has its key.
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
        Box::new(Play::scene(game))
    }),
    ("grown", || Box::new(Play::scene(grown()))),
    ("idle", || {
        let red = "red 6 38-42 63\nred rank1 38 39!\nred rank2 63\ndrill 41\nstore 40 3 3";
        let level = Level { first: hand::land(red), ..campaign().swap_remove(10) };
        Box::new(Play::scene(Match::start(&level)))
    }),
];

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

    use rules::Event;

    use super::*;
    use crate::play::hand::Hand;
    use crate::play::hud::Chosen;
    use crate::play::line;
    use crate::play::signs::signs;

    #[test]
    fn a_loss_is_shown_until_the_first_own_action() {
        let mut game = rival::attack(STATE);
        assert!(open(&game).is_none(), "the rival still moves");
        while game.rival().is_some() {}
        assert_eq!(Loss::ALL.map(|loss| loss.tiles(open(&game).unwrap()).len()), [1, 1, 0]);
        assert_eq!(line::news(&game), Some(line::lost(Loss::Units, 1)));
        let unit = game.answers().useful.units[0];
        let to = game.answers().ways(unit).unwrap().claim[0];
        game.send(Command::Move { from: unit, to }).unwrap();
        assert!(open(&game).is_none());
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
        // The whole realm says it once its base is chosen, news or not.
        let unit = game.answers().useful.units[0];
        let to = game.answers().ways(unit).unwrap().claim[0];
        game.send(Command::Move { from: unit, to }).unwrap();
        assert!(at(&game, &hand, "cost").is_empty());
        let base = Hand { chosen: Some(Chosen::Tile(40)), ..Hand::default() };
        assert!(at(&game, &base, "cost").contains(&41));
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
