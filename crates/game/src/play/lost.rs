//! What the rival took, until the first own action.

use rules::TileId;

use super::hand::Hand;
use super::{Begin, Play, rival};
use crate::match_::{Lost, Match, PLAYER};
use crate::scenes::Scene;

/// Each has its column and its place.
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

pub(crate) const SCENES: &[Scene] = &[("lost", || {
    let mut game = rival::attack(STATE);
    while game.rival().is_some() {}
    Box::new(Play::new(Begin::Scene(Box::new(game)), Hand::default()))
})];

/// Blue stands beside red with a unit of rank 2.
const STATE: &str = "red 6 38-42 63\nred rank1 38 39 63\npanels 41\nstore 40 5 7";

#[cfg(test)]
mod tests {
    use rules::Command;

    use super::*;

    #[test]
    fn a_loss_is_shown_until_the_first_own_action() {
        let mut game = rival::attack(STATE);
        assert!(open(&game).is_none(), "the rival still moves");
        while game.rival().is_some() {}
        assert_eq!(Loss::ALL.map(|loss| loss.tiles(open(&game).unwrap()).len()), [1, 1, 0]);
        let unit = game.answers().useful.units[0];
        let to = game.answers().ways(unit).unwrap().claim[0];
        game.send(Command::Move { from: unit, to }).unwrap();
        assert!(open(&game).is_none());
    }
}
