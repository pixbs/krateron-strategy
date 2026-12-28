//! What a win is worth: the score with its three rows, and the coins.

use rules::{Level, planets};

use crate::match_::{Match, PLAYER};
use crate::save::Save;
use crate::scenes::Scene;

pub(crate) const SCENES: &[Scene] = &[];

/// So many of one thing, and what they take from 100.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub count: u32,
    pub less: u32,
}

/// R-STAT-03.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Score {
    pub turns: Row,
    /// Units lost, those gone dark too.
    pub units: Row,
    /// Bases lost.
    pub bases: Row,
}

impl Score {
    pub(crate) fn of(game: &Match, par: Option<u32>) -> Score {
        let tally = game.tally();
        // Turns that were played on do not count.
        let turns = tally.met.unwrap_or(tally.turns);
        Score::new(par, turns, game.state().lost[PLAYER as usize], tally.bases)
    }

    /// `par`: the good number of turns, twice as many take 50. None: turns take nothing.
    pub fn new(par: Option<u32>, turns: u32, units: u32, bases: u32) -> Score {
        let late = par.map_or(0, |par| turns.saturating_sub(par) * 50 / par);
        Score {
            turns: Row { count: turns, less: late },
            units: Row { count: units, less: units * 3 },
            bases: Row { count: bases, less: bases * 10 },
        }
    }

    /// 10 to 100.
    pub fn points(&self) -> u32 {
        100u32.saturating_sub(self.turns.less + self.units.less + self.bases.less).max(10)
    }
}

impl Save {
    /// R-STAT-04. Counted from the wins, so none is there twice.
    pub fn coins(&self) -> u32 {
        let first = |planet: &&Level| self.has_won(planet);
        let hard = planets().iter().filter(|planet| self.hard.contains_key(&planet.id)).count();
        planets().iter().filter(first).map(|planet| planet.coins).sum::<u32>()
            + hard as u32
            + self.coins_kept()
    }

    /// As many as there can be: one more for each hard win.
    pub fn all_coins(&self) -> u32 {
        planets().iter().map(|planet| planet.coins + 1).sum::<u32>() + self.coins_kept()
    }
}

#[cfg(test)]
mod tests {
    use rules::{Command, read_levels};

    use super::*;
    use crate::match_::Tally;

    /// Blue stands beside the base of red, who cannot feed two units of rank 3.
    const LEVEL: &str = "level 1 Row
        planet 2
        sides red blue
        spread 0
        goal land 60 turns 3
        stock red 4 0
        land 0-20
        red 0-12 14
        blue 13 15-20
        base 14 20
        red rank3 0 1
        blue rank2 13";

    #[test]
    fn turns_units_and_bases_cost() {
        let level = &read_levels(LEVEL).unwrap()[0];
        let mut game = Match::start(level);
        let take = Command::Move { from: 13, to: 14 };
        for command in [Command::Unit(14), Command::End, take, Command::End, Command::End, Command::End] {
            game.send(command).unwrap();
        }
        game.win().unwrap();
        assert_eq!(game.winner(), Some(PLAYER));
        // One unit was taken with the base, one went dark.
        let tally = Tally { turns: 3, met: None, bases: 1, dark: 1, bought: [1, 0, 0, 0], ore: 0 };
        assert_eq!(game.tally(), &tally);
        let score = Score::of(&game, Some(2));
        let rows = [score.turns, score.units, score.bases].map(|row| (row.count, row.less));
        assert_eq!(rows, [(3, 25), (2, 6), (1, 10)]);
        assert_eq!((score.points(), Score::of(&game, None).points()), (59, 84));
        let long = Score { turns: Row { count: 60, less: 200 }, ..score };
        assert_eq!(long.points(), 10);
    }
}
