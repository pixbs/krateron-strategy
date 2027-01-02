//! The rivals. A choice depends only on what the side knows of the state, the rival and the seed, never on the match's
//! own random.

mod skill;
mod value;

use rules::{
    Command, Cover, Logic, Random, Rank, Rival, Skill, State, TileId, apply, gate, guard, known, legal, steps,
};

use crate::value::{EVEN, closes, value};

/// Keeps a turn short on the largest planets.
const MOST: usize = 64;
/// The step between random and greedy: a good player with little to say.
const MOST_SHORT: usize = 3;

/// One turn of a rival. The generator starts anew each turn, so a saved match goes on the same.
pub struct Mind {
    rival: Rival,
    random: Random,
    given: usize,
    /// A unit had something worth its move this turn.
    moved: bool,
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
        Mind { rival, random: Random((seed ^ turn ^ side) as i32), given: 0, moved: false, chain }
    }

    /// The next command, `End` when the turn is over. Each is applied before the next is asked for.
    pub fn choose(&mut self, state: &State) -> Command {
        // In fog it thinks about no more than it has seen: R-FOG-03.
        let state = &*known(state, state.side);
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
        // Once a turn one of his units goes through a gate: who sees it knows what the towers are for.
        let through = |command: &Command| match *command {
            Command::Move { from, to } => gate(state, from, to, state.side).is_some(),
            _ => false,
        };
        let gates: Vec<Command> = rest.iter().copied().filter(through).collect();
        if !gates.is_empty() && !std::mem::replace(&mut self.moved, true) {
            return self.random.pick(&gates);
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
        self.given += 1;
        if best <= 0 && !must {
            return around(state, self.rival, &scores, self.moved).unwrap_or(Command::End);
        }
        let tied: Vec<Command> = scores.iter().filter(|s| s.1 == best).map(|s| s.0).collect();
        let command = match tied[..] {
            [only] => only,
            _ => self.random.pick(&tied),
        };
        self.moved |= matches!(command, Command::Move { .. });
        command
    }
}

/// How much better each command makes the position, in the order of `legal`. `End` is worth 0 and left out.
pub fn scores(state: &State, rival: Rival) -> Vec<(Command, i64)> {
    let legal = legal(state);
    let must = rival.hostility >= 100 && legal.iter().any(|&command| attacks(state, command));
    let now = value(state, state.side, rival.hostility);
    let builds = legal.iter().any(|command| matches!(command, Command::Tower(_) | Command::High(_)));
    let threats = if builds { value::threats(state, state.side) } else { Vec::new() };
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
                Command::Tower(at) | Command::High(at) => tower(state, rival, command, at, &threats, now)?,
                Command::Barter(base) => skill::barter(state, rival, base, now)?,
                _ => {
                    let (mut next, _) = apply(state, command).expect("the command is legal");
                    skill::spare(state, command, &mut next);
                    value(&next, state.side, rival.hostility) - now
                }
            };
            Some((command, score))
        })
        .collect()
}

/// What a unit does before a tower it cannot pass: it goes to where the front is open. Where the whole army
/// would stand still it also takes what is worth as much as it risks.
fn around(state: &State, rival: Rival, scores: &[(Command, i64)], moved: bool) -> Option<Command> {
    let fronts = [Rank::One, Rank::Two, Rank::Three].map(|rank| value::front(state, rival.side, rank));
    let cut = |state: &State| value::cut(state, rival.side, rival.hostility);
    let walk = steps(state, rival.side);
    let steps = |&(command, score): &(Command, i64)| {
        let Command::Move { from, to } = command else { return None };
        let front = &fronts[state.tiles[from].unit?.rank as usize - 1];
        front.shut[from].filter(|&steps| steps <= walk)?;
        if state.tiles[to].side != Some(rival.side) {
            if moved {
                return None;
            }
            let (next, _) = apply(state, command).expect("the command is legal");
            return (score + (cut(&next) - cut(state)).max(0) >= 0).then_some((0, command));
        }
        let (now, then) = (front.open[from]?, front.open[to]?);
        (score >= 0 && now > walk && then < now).then_some((then + 1, command))
    };
    scores.iter().filter_map(steps).min_by_key(|&(steps, _)| steps).map(|(_, command)| command)
}

/// None for a tower that closes nothing dear, or that takes energy a unit needs.
fn tower(
    state: &State,
    rival: Rival,
    command: Command,
    at: TileId,
    threats: &[Option<Rank>],
    now: i64,
) -> Option<i64> {
    let rated = |state: &State, next: State| {
        // Without energy a high one stops nothing.
        let closed = closes(state, threats, at, guard(&next, at, state.side)?)?;
        let worth = value(&next, state.side, rival.hostility) - now + closed * EVEN;
        (worth > 0 && !skill::lacks(&next)).then_some(worth)
    };
    let (next, _) = apply(state, command).expect("the command is legal");
    if matches!(command, Command::High(_)) {
        return rated(state, next);
    }
    // A tower alone may do nothing where a high one does.
    let higher = apply(&next, Command::High(at)).ok().and_then(|(next, _)| rated(state, next));
    rated(state, next).max(higher)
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
    use rules::{Event, Side, Store, forecast, neighbours, reach, read_levels};

    /// Blue is the rival. Both have a base, the tiles around it and a unit beside it.
    fn level(n: usize, red: TileId, blue: TileId, more: &str) -> State {
        let home = |base| {
            let around: Vec<String> = neighbours(n, base).iter().map(TileId::to_string).collect();
            format!("{base} {}", around.join(" "))
        };
        let text = format!(
            "level 1\nplanet {n}\nland 0-{}\nallow unit\nskills rank2 rank3 drill harvest deep
            rival blue greedy hostility 50\nred {}\nblue {}\nbase {red} {blue}
            red rank1 {}\nblue rank1 {}\n{more}",
            10 * n * n + 1,
            home(red),
            home(blue),
            neighbours(n, red)[0],
            neighbours(n, blue)[1],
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
        let mut at = neighbours(n, red)[0];
        for command in [Command::Learn(red, Skill::Rank2), Command::Rank(at), Command::End] {
            state = apply(&state, command).unwrap().0;
        }
        for _ in 0..12 {
            let mut mind = Mind::new(&state, rival(50, Logic::Greedy), blue as u32);
            while state.side == Side::Blue && state.winner.is_none() {
                state = apply(&state, mind.choose(&state)).unwrap().0;
            }
            if state.tiles[at].unit.is_none_or(|unit| unit.side != Side::Red) {
                return false;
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
    fn who_plays_at_random_goes_through_a_gate_once_a_turn() {
        let text = "level 1\nplanet 4\nland 0-60 100-101\nallow unit\nskills blue tower high gate\nlearnt blue tower high gate
            rival blue random hostility 40\nred 100-101\nblue 0-60\nbase 0 100\ntower 4 38\nred rank1 101\nblue rank1 3";
        let state = apply(&read_levels(text).unwrap().remove(0).first, Command::End).unwrap().0;
        for seed in 0..20 {
            let (mut state, mut mind) = (state.clone(), Mind::new(&state, rival(40, Logic::Random), seed));
            let mut through = 0;
            while state.side == Side::Blue {
                let command = mind.choose(&state);
                if let Command::Move { from, to } = command {
                    through += u32::from(gate(&state, from, to, Side::Blue).is_some());
                }
                state = apply(&state, command).unwrap().0;
            }
            assert!(through >= 1, "seed {seed}");
        }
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
            while state.turn < 3 && state.winner.is_none() {
                let mut mind = Mind::new(&state, rival(50, logic), 1);
                while state.side == Side::Blue && state.winner.is_none() {
                    state = apply(&state, mind.choose(&state)).unwrap().0;
                }
                state = apply(&state, Command::End).map_or(state, |(next, _)| next);
            }
            assert!(!state.learnt[Side::Blue as usize].is_empty(), "{logic:?}");
        }
    }

    #[test]
    fn nothing_is_learnt_when_a_unit_would_go_dark() {
        let units: Vec<String> = neighbours(4, 0)[2..].iter().map(TileId::to_string).collect();
        let hungry = format!("blue rank3 {}\nstock blue 6 0", units.join(" "));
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

    /// The turn of blue, who knows these skills and has this store.
    fn blue(skills: &str, more: &str) -> State {
        let more = format!("skills blue {skills}\nlearnt blue {skills}\n{more}");
        apply(&level(4, 40, 0, &more), Command::End).unwrap().0
    }

    #[test]
    fn a_rival_barters_energy_that_nobody_needs() {
        let worth = |state: &State| {
            let scores = scores(state, rival(50, Logic::Greedy));
            scores.into_iter().find(|(command, _)| *command == Command::Barter(0)).map(|(_, score)| score)
        };
        assert!(worth(&blue("salvage barter", "stock blue 0 60")).is_some_and(|score| score > 0));
        // More is eaten than comes: what is there is needed.
        let hungry: Vec<String> = neighbours(4, 0)[2..].iter().map(TileId::to_string).collect();
        let hungry = format!("stock blue 0 60\nblue rank3 {}", hungry.join(" "));
        assert_eq!(worth(&blue("salvage barter", &hungry)), None);
    }

    #[test]
    fn call_up_makes_no_rival_buy_more_units() {
        let units: Vec<String> = neighbours(4, 0)[2..].iter().map(TileId::to_string).collect();
        let more = format!("stock blue 9 60\nblue rank1 {}", units.join(" "));
        let worth = |skills| {
            let state = blue(skills, &more);
            let scores = scores(&state, rival(50, Logic::Greedy)).into_iter();
            scores.filter(|(command, _)| matches!(command, Command::Beyond { .. })).collect::<Vec<_>>()
        };
        let (with, without) = (worth("salvage barter callup"), worth("salvage barter"));
        assert!(!with.is_empty());
        assert_eq!(with, without);
    }

    /// What the rival thinks of each tower that is worth it. Beside its drill stands this unit of red.
    fn towers(unit: &str, more: &str) -> Vec<(TileId, i64)> {
        let (drill, stand) = beside_a_drill();
        let more = format!(
            "skills blue tower high\nlearnt blue tower high\ndrill {drill}\nred {stand}\n{unit} {stand}\n{more}"
        );
        let state = apply(&level(4, 40, 0, &more), Command::End).unwrap().0;
        let scores = scores(&state, rival(50, Logic::Greedy)).into_iter();
        scores
            .filter_map(|(c, score)| if let Command::Tower(at) = c { Some((at, score)) } else { None })
            .collect()
    }

    /// A tile of the blue land around tile 0, and one outside it that touches it.
    fn beside_a_drill() -> (TileId, TileId) {
        let drill = neighbours(4, 0)[0];
        let far = steps(4, 0);
        (drill, neighbours(4, drill).iter().copied().find(|&at| far[at] == 2).unwrap())
    }

    #[test]
    fn a_tower_stands_only_where_something_dear_is_open() {
        let near = towers("red rank2", "stock blue 20 20");
        let drill = beside_a_drill().0;
        assert!(!near.is_empty() && near.iter().all(|(_, score)| *score > 0));
        assert!(near.iter().all(|(at, _)| neighbours(4, *at).contains(&drill)));
        // Only a high one stops rank 3: one drill is not worth its energy. Rank 1 does not enter a drill, and a
        // tower without energy costs a unit.
        assert_eq!(towers("red rank3", "stock blue 20 20"), []);
        assert_eq!(towers("red rank1", "stock blue 20 20"), []);
        let away = |at: &&TileId| **at != drill && !neighbours(4, drill).contains(at);
        let units = neighbours(4, 0)[2..].iter().filter(away).map(TileId::to_string);
        let units: Vec<String> = units.collect();
        assert_eq!(towers("red rank2", &format!("stock blue 20 0\nblue rank2 {}", units.join(" "))), []);
    }

    #[test]
    fn a_unit_goes_where_land_is_not_guarded() {
        // A thread of land: red with a tower at one end, blue in the middle, free land at the other end.
        let far = steps(4, 0);
        let mut way = vec![far.iter().position(|&steps| steps == 10).unwrap()];
        while let Some(&next) =
            neighbours(4, way[way.len() - 1]).iter().find(|&&at| far[at] + way.len() == 10)
        {
            way.push(next);
        }
        let list = |tiles: &[TileId]| tiles.iter().map(TileId::to_string).collect::<Vec<_>>().join(" ");
        let worth = |tower: &str, rank: u32, at: usize| {
            let text = format!(
                "level 1\nplanet 4\nland {}\nrival blue greedy hostility 50\nred {}\nblue {}
                base {} {}\n{tower}\nblue rank{rank} {}",
                list(&way),
                list(&way[..2]),
                list(&way[2..10]),
                way[0],
                way[5],
                way[at],
            );
            value(&read_levels(&text).unwrap().remove(0).first, Side::Blue, 50)
        };
        let tower = format!("tower {}", way[1]);
        assert!(worth(&tower, 1, 3) > worth(&tower, 1, 2));
        assert_eq!(worth("", 1, 3), worth("", 1, 2));
        assert!(worth(&tower, 2, 3) > worth(&tower, 2, 2));
        assert_eq!(worth(&tower, 3, 3), worth(&tower, 3, 2));
    }

    #[test]
    fn a_base_behind_one_tile_of_water_is_open_to_who_crosses() {
        let text = "level 1\nplanet 3\nland 1-2 4 8-9 40 42\nskills panels crossing
            rival blue greedy hostility 50\nred 1-2 4\nblue 8-9 40 42\nbase 1 8\nred rank2 2";
        let state = read_levels(text).unwrap().remove(0).first;
        let mut over = state.clone();
        over.learnt[Side::Red as usize] = vec![Skill::Panels, Skill::Crossing];
        let worth = |state: &State| value(state, Side::Blue, 0);
        assert!(reach(&over, 2).contains(&8) && !reach(&state, 2).contains(&8));
        assert!(worth(&over) < worth(&state));
    }
}
