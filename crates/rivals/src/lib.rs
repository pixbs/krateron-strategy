//! The rivals. A choice depends only on the state, the rival and the seed, never on the match's own random.

mod skill;
mod value;

use rules::{Command, Cover, Logic, Random, Rival, Skill, State, apply, legal};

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
    /// The first skill of the chain it likes, for the whole match.
    chain: Skill,
}

impl Mind {
    /// Made when the turn of the rival starts.
    pub fn new(state: &State, rival: Rival, seed: u32) -> Mind {
        let turn = state.turn.wrapping_mul(0x9e37_79b9);
        let side = (rival.side as u32).wrapping_mul(0x85eb_ca6b);
        // One that begins with rank makes its neighbours answer with rank, so fewer than half do.
        let warlike = Random((seed ^ side) as i32).chance(rival.hostility * 3 / 4);
        let chain = if warlike { Skill::Rank2 } else { Skill::Drill };
        Mind { rival, random: Random((seed ^ turn ^ side) as i32), given: 0, chain }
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
        let mut scores = scores(state, self.rival);
        for (command, score) in &mut scores {
            if let Command::Learn(_, skill) = *command {
                *score = skill::liked(state, self.chain, skill, *score);
            }
        }
        let moves = |command| matches!(command, Command::Move { .. } | Command::Again(_));
        let Some(mut best) = scores.iter().max_by_key(|s| s.1).copied() else { return Command::End };
        // Nothing worth less than a skill that is saved for is bought. Moves go on.
        if !moves(best.0)
            && let Some(wish) = skill::wish(state, self.rival, self.chain)
        {
            scores.retain(|&(command, score)| moves(command) || score > wish);
            let Some(left) = scores.iter().max_by_key(|s| s.1).copied() else { return Command::End };
            best = left;
        }
        let best = best.1;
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
        .filter_map(|command| {
            let score = match command {
                Command::Learn(base, skill) => skill::learn(state, rival, base, skill)?,
                Command::Again(at) => skill::again(state, rival, at, now),
                _ => {
                    let (next, _) = apply(state, command).expect("the command is legal");
                    value(&next, state.side, rival.hostility) - now
                }
            };
            Some((command, score))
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

#[cfg(test)]
mod tests {
    use super::*;
    use rules::{Event, Side, Store, TileId, forecast, neighbours, reach, read_levels};

    /// Blue is the rival. Both have a base, the tiles around it and a unit on it.
    fn level(n: usize, red: TileId, blue: TileId, more: &str) -> State {
        let home = |base| {
            let around: Vec<String> = neighbours(n, base).iter().map(TileId::to_string).collect();
            format!("{base} {}", around.join(" "))
        };
        let text = format!(
            "level 1 Rush\nplanet {n}\nland 0-{}\nallow unit\nskills rank2 guard rank3 drill harvest deep
            rival blue greedy hostility 50\nred {}\nblue {}\nbase {red} {blue}
            red rank1 {red}\nblue rank1 {blue}\n{more}",
            10 * n * n + 1,
            home(red),
            home(blue),
        );
        read_levels(&text).unwrap().remove(0).first
    }

    fn rival(hostility: u32, logic: Logic) -> Rival {
        Rival { side: Side::Blue, hostility, logic }
    }

    /// How many steps each tile is away.
    fn steps(n: usize, from: TileId) -> Vec<usize> {
        let mut steps = vec![usize::MAX; 10 * n * n + 2];
        steps[from] = 0;
        let mut met = vec![from];
        let mut next = 0;
        while let Some(&at) = met.get(next) {
            next += 1;
            for &near in neighbours(n, at) {
                if steps[near] == usize::MAX {
                    steps[near] = steps[at] + 1;
                    met.push(near);
                }
            }
        }
        steps
    }

    /// Red learns rank 2 in the first turn and walks straight at the blue base. Whether it gets in.
    fn rush(n: usize, red: TileId, blue: TileId) -> bool {
        let far = steps(n, blue);
        let mut state = level(n, red, blue, "");
        let mut at = red;
        for command in [Command::Learn(red, Skill::Rank2), Command::Rank(red), Command::End] {
            state = apply(&state, command).unwrap().0;
        }
        for _ in 0..12 {
            let mut mind = Mind::new(&state, rival(50, Logic::Greedy), blue as u32);
            while state.side == Side::Blue && state.winner.is_none() {
                state = apply(&state, mind.choose(&state)).unwrap().0;
            }
            let Some(to) = reach(&state, at).into_iter().min_by_key(|&to| far[to]) else { return false };
            if to == blue {
                return true;
            }
            if far[to] <= far[at] {
                state = apply(&state, Command::Move { from: at, to }).unwrap().0;
                at = to;
            }
            state = apply(&state, Command::End).unwrap().0;
        }
        false
    }

    #[test]
    fn a_base_is_ready_for_a_rush() {
        let (mut all, mut fell) = (0, 0);
        for n in [4, 5] {
            let far = steps(n, 40);
            for blue in (0..far.len()).filter(|&at| far[at] == n + 2) {
                all += 1;
                fell += usize::from(rush(n, 40, blue));
            }
        }
        assert!(fell * 20 <= all, "{fell} of {all} bases fell");
    }

    #[test]
    fn every_rival_learns_but_the_still_one() {
        let state = apply(&level(4, 40, 0, ""), Command::End).unwrap().0;
        let learns = |logic| {
            (0..40).any(|seed| {
                let mut state = state.clone();
                let mut mind = Mind::new(&state, rival(50, logic), seed);
                while state.side == Side::Blue {
                    state = apply(&state, mind.choose(&state)).unwrap().0;
                }
                !state.learnt[Side::Blue as usize].is_empty()
            })
        };
        assert!(learns(Logic::Random) && !learns(Logic::Still));
        let rich = State {
            stores: [(40, Store { ore: 5, energy: 5 }), (0, Store { ore: 30, energy: 30 })].into(),
            ..state
        };
        for logic in [Logic::Short, Logic::Greedy] {
            let mut state = rich.clone();
            for _ in 0..3 {
                let mut mind = Mind::new(&state, rival(50, logic), 1);
                while state.side == Side::Blue {
                    state = apply(&state, mind.choose(&state)).unwrap().0;
                }
                state = apply(&state, Command::End).unwrap().0;
            }
            assert!(!state.learnt[Side::Blue as usize].is_empty(), "{logic:?}");
        }
    }

    #[test]
    fn nothing_is_learnt_when_a_unit_would_go_dark() {
        let around: Vec<String> = neighbours(4, 0).iter().map(TileId::to_string).collect();
        let hungry = format!("blue rank3 {}\nstock blue 6 0", around.join(" "));
        let state = apply(&level(4, 40, 0, &hungry), Command::End).unwrap().0;
        assert!(forecast(&state).events.iter().any(|event| matches!(event, Event::Dark { .. })));
        assert!(legal(&state).iter().any(|command| matches!(command, Command::Learn(..))));
        let scores = scores(&state, rival(50, Logic::Greedy));
        assert!(!scores.iter().any(|(command, _)| matches!(command, Command::Learn(..))));
    }

    #[test]
    fn hostility_says_which_skill_comes_first() {
        let state = apply(&level(4, 40, 0, "stock blue 30 30"), Command::End).unwrap().0;
        let warlike = |hostility| {
            let first = |seed| Mind::new(&state, rival(hostility, Logic::Greedy), seed).chain;
            (0..100).filter(|&seed| first(seed) == Skill::Rank2).count()
        };
        assert_eq!(warlike(0), 0);
        assert!(warlike(50) > 20 && warlike(100) > warlike(50));
        assert_eq!(skill::liked(&state, Skill::Drill, Skill::Deep, 7), 14);
        assert_eq!(skill::liked(&state, Skill::Drill, Skill::Rank2, 7), 7);
    }

    #[test]
    fn a_base_behind_one_tile_of_water_is_open_to_who_crosses() {
        let text = "level 1 Bay\nplanet 3\nland 1-2 4 8-9 40 42\nskills panels crossing
            rival blue greedy hostility 50\nred 1-2 4\nblue 8-9 40 42\nbase 1 8\nred rank2 2";
        let state = read_levels(text).unwrap().remove(0).first;
        let mut over = state.clone();
        over.learnt[Side::Red as usize] = vec![Skill::Panels, Skill::Crossing];
        let worth = |state: &State| value(state, Side::Blue, 0);
        assert!(reach(&over, 2).contains(&8) && !reach(&state, 2).contains(&8));
        assert!(worth(&over) < worth(&state));
    }
}
