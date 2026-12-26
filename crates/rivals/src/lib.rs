//! The rivals. A choice depends only on the state, the rival and the seed, never on the match's own random.

mod value;

use rules::{Command, Cover, Logic, Random, Rival, State, apply, legal};

use crate::value::value;

/// Keeps a turn short on the largest planets.
const MOST: usize = 64;
/// The step between random and greedy: a good player with little to say.
const MOST_SHORT: usize = 3;

/// One turn of a rival. The generator starts anew each turn, so a saved match goes on the same.
pub struct Mind {
    rival: Rival,
    random: Random,
    given: usize,
}

impl Mind {
    /// Made when the turn of the rival starts.
    pub fn new(state: &State, rival: Rival, seed: u32) -> Mind {
        let turn = state.turn.wrapping_mul(0x9e37_79b9);
        let side = (rival.side as u32).wrapping_mul(0x85eb_ca6b);
        Mind { rival, random: Random((seed ^ turn ^ side) as i32), given: 0 }
    }

    /// The next command, `End` when the turn is over. Each is applied before the next is asked for.
    pub fn choose(&mut self, state: &State) -> Command {
        match self.rival.logic {
            Logic::Still => Command::End,
            Logic::Random => self.any(state),
            Logic::Short => self.best(state, MOST_SHORT),
            Logic::Greedy => self.best(state, MOST),
        }
    }

    fn any(&mut self, state: &State) -> Command {
        let (attacks, rest): (Vec<_>, Vec<_>) =
            legal(state).into_iter().partition(|&command| attacks(state, command));
        if rest.is_empty() {
            return Command::End;
        }
        let attack = !attacks.is_empty() && self.random.chance(self.rival.hostility);
        self.random.pick(if attack { &attacks } else { &rest })
    }

    fn best(&mut self, state: &State, most: usize) -> Command {
        if self.given >= most {
            return Command::End;
        }
        let scores = scores(state, self.rival);
        let Some(best) = scores.iter().map(|s| s.1).max() else { return Command::End };
        // At full hostility only attacks are scored if there are any.
        let must = self.rival.hostility >= 100 && attacks(state, scores[0].0);
        if best <= 0 && !must {
            return Command::End;
        }
        self.given += 1;
        let tied: Vec<Command> = scores.iter().filter(|s| s.1 == best).map(|s| s.0).collect();
        match tied[..] {
            [only] => only,
            _ => self.random.pick(&tied),
        }
    }
}

/// How much better each command makes the position, in the order of `legal`. `End` is worth 0 and left out.
pub fn scores(state: &State, rival: Rival) -> Vec<(Command, i64)> {
    let legal = legal(state);
    let must = rival.hostility >= 100 && legal.iter().any(|&command| attacks(state, command));
    let now = value(state, state.side, rival.hostility);
    legal
        .into_iter()
        .filter(|&command| command != Command::End)
        .filter(|&command| match attacks(state, command) {
            true => rival.hostility > 0,
            false => !must,
        })
        .map(|command| {
            let (next, _) = apply(state, command).expect("the command is legal");
            (command, value(&next, state.side, rival.hostility) - now)
        })
        .collect()
}

/// A move onto a unit or a base of another side.
fn attacks(state: &State, command: Command) -> bool {
    let Command::Move { to, .. } = command else { return false };
    let tile = state.tiles[to];
    let other = |side| side != state.side;
    tile.unit.is_some_and(|u| other(u.side)) || (tile.cover == Cover::Base && tile.side.is_some_and(other))
}
