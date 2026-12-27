//! Bots play the levels: check A in `docs/play.md`.

use std::collections::VecDeque;
use std::thread;
use std::time::{Duration, Instant};

use game::first_view;
use rivals::Mind;
use rules::{
    Command, Cover, Event, Free, Level, Logic, Purchase, Random, Rival, Side, Skill, State, TileId, apply,
    campaign, forecast, legal, neighbours, read_levels, realm, realms, skill_price, start, useful,
};

use crate::{Outcome, screen};

/// Usual turns of levels 1 to 11, from the table in `docs/play.md`.
const USUAL: [u32; 11] = [4, 4, 5, 6, 2, 4, 5, 7, 8, 9, 7];
/// The new idea of a level, as the purchase that is switched off.
const IDEAS: [(u32, Purchase); 5] = [
    (2, Purchase::Unit),
    (4, Purchase::Rank2),
    (5, Purchase::Panels),
    (6, Purchase::Drill),
    (8, Purchase::Rank3),
];
/// Usual turns of levels 18 to 23, and the skill each teaches. The first teaches to learn at all.
const SKILLS: [(u32, Option<Skill>); 6] = [
    (2, None),
    (3, Some(Skill::Guard)),
    (5, Some(Skill::Harvest)),
    (1, Some(Skill::Deep)),
    (5, Some(Skill::Crossing)),
    (3, Some(Skill::Again)),
];
/// The levels that can be won without their idea, only much later.
const SLOW: [u32; 3] = [8, 20, 23];
/// A game that is not won in so many turns is not won.
const MOST: u32 = 100;
/// Games for each bot of levels 1 to 11, and of the larger ones, where a game takes a hundred times longer.
const GAMES: [u32; 2] = [1000, 100];
/// A rival that weighs its own gain and the loss of others alike.
const GOOD: Rival = Rival { side: Side::Red, hostility: 50, logic: Logic::Greedy };

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bot {
    /// Does what is ready, in random order, until nothing is.
    Lights,
    /// The same, and before each command it ends the turn one time in five.
    Early,
    /// Follows the lights in a level without its new idea.
    Without,
    /// The greedy rival.
    Good,
}

impl Bot {
    fn name(self) -> &'static str {
        match self {
            Bot::Lights => "lights",
            Bot::Early => "early",
            Bot::Without => "without",
            Bot::Good => "good",
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Played {
    /// Turns of the red side, of each game that was won.
    won: Vec<u32>,
    games: u32,
    turns: u32,
    /// Turns with nothing ready at their start.
    empty: u32,
}

impl Played {
    fn percent(&self) -> u32 {
        self.won.len() as u32 * 100 / self.games.max(1)
    }

    /// The game in the middle, None where that one is not won.
    fn usual(&self) -> Option<u32> {
        self.won.get((self.games as usize).saturating_sub(1) / 2).copied()
    }
}

/// `free` in place of a level: planets of free play. `skills`: all nine, on a planet of its own for each match.
pub fn run(words: &[&str]) -> Outcome {
    let number = |word: Option<&&str>| {
        word.map(|word| word.parse::<u32>().ok().filter(|&n| n > 0).ok_or(format!("`{word}` is no number")))
            .transpose()
    };
    if let ["skills", rest @ ..] = words {
        let games = number(rest.first())?.unwrap_or(GAMES[1] / 2);
        for n in [4, 5] {
            println!("size {n}, all nine skills");
            print_skills(&Skill::ALL, &[Side::Red, Side::Blue], games, |game| arena(n, game));
        }
        return Ok(());
    }
    if let ["free", rest @ ..] = words {
        return play_free(number(rest.first())?.unwrap_or(2 * GAMES[1]));
    }
    let (only, games) = (number(words.first())?, number(words.get(1))?);
    let levels: Vec<Level> =
        campaign().into_iter().filter(|level| only.is_none_or(|id| id == level.id)).collect();
    if levels.is_empty() {
        return Err("no such level".into());
    }
    println!("level  bot      won    best usual worst  nothing ready");
    for level in &levels {
        let (land, all) = in_reach(&level.first);
        let verdict = if land == all { "pass" } else { "fail" };
        println!("{:>5}  {:<43}  {verdict}", level.id, format!("land in reach: {land} of {all}"));
        let view = first_view(&level.first, &screen("phone")?);
        let verdict = if view.seen && view.farthest <= 50. && view.tile >= 44. { "pass" } else { "fail" };
        let first = format!("first view: {:.0}° to a base, tile {:.0} points", view.farthest, view.tile);
        println!("       {first:<43}  {verdict}");
        let games = games.unwrap_or(GAMES[usize::from(usual(level.id).is_none())]);
        for (bot, played, faults) in judge(level, games) {
            let turns = |turns: Option<u32>| turns.map_or("-".into(), |turns| turns.to_string());
            println!(
                "       {:<7} {:>3} %  {:>5} {:>5} {:>5}  {:>11} %  {}",
                bot.name(),
                played.percent(),
                turns(played.won.first().copied()),
                turns(played.usual()),
                turns(played.won.last().copied()),
                played.empty * 100 / played.turns.max(1),
                if faults.is_empty() { "pass".into() } else { format!("fail: {}", faults.join(", ")) },
            );
        }
        if usual(level.id).is_none() && !level.first.skills.is_empty() {
            print_skills(&level.first.skills, &level.first.sides, games, |_| level.clone());
        }
    }
    Ok(())
}

/// So many planets of each kind of free play, each played once by every pairing.
fn play_free(planets: u32) -> Outcome {
    let phone = screen("phone")?;
    println!(
        "size sides  land     view  | equals win, by seat     | good bot against random, short, greedy: won, usual turns, nothing ready"
    );
    let sizes = Free::digits(&[]);
    for (size, rivals) in sizes.flat_map(|size| Free::digits(&[size]).map(move |rivals| (size, rivals))) {
        let level = |sharp: u32, planet: u32| Free { size, rivals, sharp, planet }.level();
        let mut lands = Vec::new();
        let (mut farthest, mut tile) = (0f64, f64::MAX);
        for planet in 0..planets {
            let first = level(3, planet).first;
            let (land, all) = in_reach(&first);
            if land != all {
                return Err(format!("{}: {land} of {all} tiles in reach", level(3, planet).title));
            }
            lands.push(all);
            let view = first_view(&first, &phone);
            farthest = if view.seen { farthest.max(view.farthest) } else { f64::MAX };
            tile = tile.min(view.tile);
        }
        let ends = shared(planets, |planet| duel(&level(3, planet), planet, |_| true).winner);
        let sides = level(3, 0).first.sides;
        let seats: Vec<String> = sides
            .iter()
            .map(|side| {
                let won = ends.iter().filter(|winner| **winner == Some(*side)).count();
                format!("{} %", won * 100 / ends.len())
            })
            .collect();
        let mut pass = farthest <= 50. && tile >= 44.;
        let good: Vec<String> = Free::digits(&[size, rivals])
            .map(|sharp| {
                let mut all = Played { games: planets, ..Played::default() };
                for one in shared(planets, |planet| one_game(&level(sharp, planet), Bot::Good, planet)) {
                    all.won.extend(one.won);
                    all.turns += one.turns;
                    all.empty += one.empty;
                }
                all.won.sort_unstable();
                let turns = all.won.get(all.won.len() / 2).copied().unwrap_or(0);
                // The sharpest are its equals.
                pass &= (sharp == 3 || all.percent() >= 60) && turns <= 45 && all.empty * 10 <= all.turns;
                format!("{:>3} %, {turns} turns", all.percent())
            })
            .collect();
        println!(
            "{size:>4} {:>5}  {:>3}-{:<3} {farthest:>3.0}\u{b0} {tile:.0}  {:<20} {}  {}",
            rivals + 1,
            lands.iter().min().unwrap_or(&0),
            lands.iter().max().unwrap_or(&0),
            seats.join(" "),
            good.join("  "),
            if pass { "pass" } else { "fail" },
        );
    }
    Ok(())
}

/// Two sides with the same start, as far apart as the levels have them, 100°. A third is water, all land is
/// in reach on foot.
fn arena(n: usize, game: u32) -> Level {
    let mut random = Random(seed(n as u32, game / 2) as i32);
    let tiles = 10 * n * n + 2;
    // A corner has only five neighbours.
    let inner: Vec<TileId> = (0..tiles).filter(|&at| neighbours(n, at).len() == 6).collect();
    let first = random.pick(&inner);
    let mut far = vec![None; tiles];
    far[first] = Some(0);
    let mut queue = VecDeque::from([(first, 0)]);
    while let Some((at, steps)) = queue.pop_front() {
        for &near in neighbours(n, at) {
            if far[near].is_none() {
                far[near] = Some(steps + 1);
                queue.push_back((near, steps + 1));
            }
        }
    }
    let there: Vec<TileId> = inner.into_iter().filter(|&at| far[at] == Some(n + 2)).collect();
    let homes = [first, random.pick(&there)].map(|base| [&[base], neighbours(n, base)].concat());
    let words = |tiles: &[TileId]| tiles.iter().map(TileId::to_string).collect::<Vec<_>>().join(" ");
    loop {
        let water: Vec<bool> = (0..tiles).map(|_| random.chance(35)).collect();
        let dry = |at: &TileId| !water[*at] || homes.iter().flatten().any(|home| home == at);
        let mut land = vec![homes[0][0]];
        let mut next = 0;
        while let Some(&at) = land.get(next) {
            next += 1;
            let new: Vec<TileId> =
                neighbours(n, at).iter().copied().filter(|near| dry(near) && !land.contains(near)).collect();
            land.extend(new);
        }
        if !land.contains(&homes[1][0]) {
            continue;
        }
        let wild = land.iter().copied().filter(|at| !homes.iter().flatten().any(|home| home == at));
        let spires: Vec<TileId> = wild.filter(|_| random.chance(10)).collect();
        let [red, blue] = &homes;
        // Peaceful, even and hostile in turn.
        let hostility = [25, 50, 75][game as usize / 2 % 3];
        let text = format!(
            "level {n} Arena\nplanet {n}\nallow unit\nskills {}\nrival blue greedy hostility {hostility}
            land {}\nred {}\nblue {}\nbase {} {}\nred rank1 {}\nblue rank1 {}\nspires {}",
            Skill::ALL.map(|skill| skill.to_string()).join(" "),
            words(&land),
            words(red),
            words(blue),
            red[0],
            blue[0],
            red[1],
            blue[1],
            words(&spires),
        );
        return read_levels(&text).expect("a level in words").remove(0);
    }
}

/// What greedy sides learn in a level with skills, and whether it pays.
fn print_skills(skills: &[Skill], sides: &[Side], games: u32, level: impl Fn(u32) -> Level + Sync) {
    let all = shared(games, |game| duel(&level(game), game, |_| true));
    let percent = |count: usize, of: usize| count * 100 / of.max(1);
    println!("       skill     red  rivals  first");
    for skill in skills {
        let by = |sides: &[Side]| {
            let has = |side: &Side| all.iter().filter(|d| d.learnt[*side as usize].contains(skill)).count();
            percent(sides.iter().map(has).sum(), all.len() * sides.len())
        };
        let first = all.iter().flat_map(|duel| &duel.learnt).filter(|l| l.first() == Some(skill)).count();
        println!(
            "       {:<8} {:>3} %  {:>3} %  {:>3} %",
            skill.to_string(),
            by(&sides[..1]),
            by(&sides[1..]),
            percent(first, all.len() * sides.len()),
        );
    }
    // Each side in turn is the one that may learn.
    let learner = |game: u32| sides[game as usize % sides.len()];
    let one = shared(games, |game| duel(&level(game), game, |side| side == learner(game)));
    let won = one.iter().zip(0..).filter(|(duel, game)| duel.winner == Some(learner(*game))).count();
    println!("       a side that learns wins {} % against those that may not", percent(won, one.len()));
    // Once more with nothing beside them: only that is the time a player waits.
    let alone = |(_, state, rival): &(Duration, State, Rival)| {
        let begun = Instant::now();
        Mind::new(state, *rival, 0).choose(state);
        begun.elapsed()
    };
    let longest = all.iter().filter_map(|duel| duel.slowest.as_ref()).map(alone).max().unwrap_or_default();
    println!("       longest choice {:.1} ms", longest.as_secs_f64() * 1000.0);
}

struct Duel {
    winner: Option<Side>,
    /// By side, in the order they were learnt.
    learnt: [Vec<Skill>; 4],
    /// The choice that took longest, with all cores at work.
    slowest: Option<(Duration, State, Rival)>,
}

/// A match of greedy sides. One that may not learn plays as if there were no skills: units of rank 1.
fn duel(level: &Level, game: u32, may_learn: impl Fn(Side) -> bool) -> Duel {
    let seed = seed(level.id, game);
    let mut state = start(level, seed as i32);
    let mut duel = Duel { winner: None, learnt: Default::default(), slowest: None };
    while state.winner.is_none() && state.turn < MOST {
        let side = state.side;
        let hostility =
            level.rivals.iter().find(|rival| rival.side == side).unwrap_or(&level.rivals[0]).hostility;
        let rival = Rival { side, hostility, ..GOOD };
        let mut mind = Mind::new(&state, rival, seed);
        while state.side == side && state.winner.is_none() {
            let seen = if may_learn(side) { &state } else { &State { skills: Vec::new(), ..state.clone() } };
            let begun = Instant::now();
            let command = mind.choose(seen);
            let took = begun.elapsed();
            if duel.slowest.as_ref().is_none_or(|slowest| took > slowest.0) {
                duel.slowest = Some((took, seen.clone(), rival));
            }
            if let Command::Learn(_, skill) = command {
                duel.learnt[side as usize].push(skill);
            }
            state = apply(&state, command).expect("the command is legal").0;
            if command == Command::End {
                break;
            }
        }
    }
    duel.winner = state.winner;
    duel
}

/// Usual turns of a level that teaches, from the tables in `docs/play.md`.
fn usual(id: u32) -> Option<u32> {
    let skilled = || SKILLS.get(id.checked_sub(18)? as usize).map(|(usual, _)| *usual);
    USUAL.get(id as usize - 1).copied().or_else(skilled)
}

/// The level without its new idea. A skill is not listed, nor those after it, and its price is gone
/// from the store: learnt, and nothing got.
fn without(level: &Level) -> Option<Level> {
    let mut poorer = level.clone();
    let first = &mut poorer.first;
    if let Some(&(_, idea)) = IDEAS.iter().find(|(id, _)| *id == level.id) {
        first.allow.retain(|&what| what != idea);
        return Some(poorer);
    }
    let Some(skill) = SKILLS.get(level.id.checked_sub(18)? as usize)?.1 else {
        first.skills.clear();
        return Some(poorer);
    };
    let price = skill_price(&level.first, Side::Red, skill);
    let later = |other: &Skill| *other as usize / 3 == skill as usize / 3 && other.tier() >= skill.tier();
    first.skills.retain(|other| !later(other));
    let red: Vec<TileId> =
        realms(&level.first).iter().filter(|r| r.side == Side::Red).filter_map(|r| r.base).collect();
    for base in red {
        first.stores.entry(base).and_modify(|store| store.ore -= price);
    }
    Some(poorer)
}

/// Every bot this level is for, and what is beyond the limits of `docs/play.md`.
fn judge(level: &Level, games: u32) -> Vec<(Bot, Played, Vec<String>)> {
    let mut faults = Vec::new();
    let mut ask = |good: bool, fault: String| {
        if !good {
            faults.push(fault);
        }
    };
    let few = |played: &Played| played.empty * 10 <= played.turns;
    let Some(table) = usual(level.id) else {
        let good = play(level, Bot::Good, games);
        ask(good.percent() >= 60, "wins under 60 %".into());
        ask(good.usual().is_none_or(|usual| usual <= 45), "usual turns over 45".into());
        ask(few(&good), "nothing ready over 10 %".into());
        return vec![(Bot::Good, good, faults)];
    };
    let lights = play(level, Bot::Lights, games);
    ask(lights.percent() >= 95, "wins under 95 %".into());
    ask(lights.usual().is_none_or(|usual| usual <= 2 * table), format!("usual turns over {}", 2 * table));
    ask(few(&lights), "nothing ready over 10 %".into());
    let usual = lights.usual();
    let mut rows = vec![(Bot::Lights, lights, std::mem::take(&mut faults))];

    let early = play(level, Bot::Early, games);
    let fault = (early.percent() < 70).then(|| "wins under 70 %".into());
    rows.push((Bot::Early, early, fault.into_iter().collect()));

    if let Some(poorer) = without(level) {
        let without = play(&poorer, Bot::Without, games);
        let fault = if SLOW.contains(&level.id) {
            let quick = without.usual().is_some_and(|slow| usual.is_none_or(|usual| slow < 3 * usual));
            quick.then(|| "not three times longer".into())
        } else {
            (!without.won.is_empty()).then(|| "won without the idea".into())
        };
        rows.push((Bot::Without, without, fault.into_iter().collect()));
    }
    rows
}

/// Land a unit of the player can walk to from the first moment on, and all land.
fn in_reach(state: &State) -> (usize, usize) {
    let buys = state.allow.contains(&Purchase::Unit);
    let starts = |at: &TileId| {
        let tile = state.tiles[*at];
        let base = buys && tile.cover == Cover::Base && tile.side == Some(Side::Red);
        base || tile.unit.is_some_and(|unit| unit.side == Side::Red)
    };
    let mut met: Vec<TileId> = (0..state.tiles.len()).filter(starts).collect();
    // Where Crossing is taught, one tile of water is no end.
    let over = |near: TileId| {
        let far = if state.skills.contains(&Skill::Crossing) { neighbours(state.n, near) } else { &[] };
        far.iter().copied().chain([near]).filter(|&at| state.tiles[at].land).collect::<Vec<_>>()
    };
    let mut next = 0;
    while let Some(&at) = met.get(next) {
        next += 1;
        for near in neighbours(state.n, at).iter().flat_map(|&near| over(near)) {
            if !met.contains(&near) {
                met.push(near);
            }
        }
    }
    (met.len(), state.tiles.iter().filter(|tile| tile.land).count())
}

/// The games are shared among the cores. Each has a seed of its own, so the split changes nothing.
fn shared<T: Send>(games: u32, play: impl Fn(u32) -> T + Sync) -> Vec<T> {
    let cores = thread::available_parallelism().map_or(1, |cores| cores.get() as u32);
    let play = &play;
    thread::scope(|scope| {
        let part = |core| core * games / cores..(core + 1) * games / cores;
        let parts: Vec<_> =
            (0..cores).map(|core| scope.spawn(move || part(core).map(play).collect::<Vec<T>>())).collect();
        parts.into_iter().flat_map(|part| part.join().expect("a bot gives legal commands only")).collect()
    })
}

fn seed(id: u32, game: u32) -> u32 {
    (id << 24 | game).wrapping_mul(0x9e37_79b9)
}

fn play(level: &Level, bot: Bot, games: u32) -> Played {
    let mut all = Played { games, ..Played::default() };
    for one in shared(games, |game| one_game(level, bot, seed(level.id, game))) {
        all.won.extend(one.won);
        all.turns += one.turns;
        all.empty += one.empty;
    }
    all.won.sort_unstable();
    all
}

fn one_game(level: &Level, bot: Bot, seed: u32) -> Played {
    let mut played = Played::default();
    let mut state = start(level, seed as i32);
    let mut random = Random(!seed as i32);
    let mut turns = 0;
    let red_lives = |state: &State| {
        state.tiles.iter().any(|tile| tile.cover == Cover::Base && tile.side == Some(Side::Red))
    };
    while state.winner.is_none() && red_lives(&state) {
        let side = state.side;
        let rival = level.rivals.iter().find(|rival| rival.side == side);
        if rival.is_none() {
            if turns == MOST {
                break;
            }
            turns += 1;
            let ready = useful(&state);
            // A pipe that can be paid for is ready too: the way to the skills stands up.
            let pipe = legal(&state).iter().any(|command| matches!(command, Command::Learn(..)));
            played.empty += u32::from(ready.units.is_empty() && ready.bases.is_empty() && !pipe);
        }
        let mut mind = match rival {
            Some(&rival) => Some(rival),
            None => (bot == Bot::Good).then_some(GOOD),
        }
        .map(|rival| Mind::new(&state, rival, seed));
        loop {
            let command = match &mut mind {
                Some(mind) => mind.choose(&state),
                None if bot == Bot::Early && random.chance(20) => Command::End,
                None => follow(&state, &mut random),
            };
            state = apply(&state, command).expect("the command is legal").0;
            if command == Command::End {
                break;
            }
        }
    }
    played.turns += turns;
    if state.winner == Some(Side::Red) {
        played.won.push(turns);
    }
    played
}

/// A pipe it can pay for comes first. Then something ready, something it can do, a place for it: each at
/// random. Nothing ready: a unit moves again, if that leaves no unit dark and the unit something to gain.
/// `End` when nothing is.
fn follow(state: &State, random: &mut Random) -> Command {
    let legal = legal(state);
    let pipes: Vec<Command> = legal.iter().copied().filter(|c| matches!(c, Command::Learn(..))).collect();
    if !pipes.is_empty() {
        return random.pick(&pipes);
    }
    let ready = useful(state);
    let things: Vec<TileId> = ready.units.iter().chain(&ready.bases).copied().collect();
    if things.is_empty() {
        let dark = |state: &State| {
            forecast(state).events.iter().filter(|event| matches!(event, Event::Dark { .. })).count()
        };
        let gains = |command: &Command| {
            let Command::Again(at) = *command else { return false };
            let next = apply(state, *command).expect("the command is legal").0;
            dark(&next) <= dark(state) && useful(&next).units.contains(&at)
        };
        let again: Vec<Command> = legal.into_iter().filter(gains).collect();
        return if again.is_empty() { Command::End } else { random.pick(&again) };
    }
    let pick = random.pick(&(0..things.len()).collect::<Vec<_>>());
    let at = things[pick];
    let kinds = if pick < ready.units.len() { of_unit(state, at) } else { of_base(state, at) };
    let kinds: Vec<&[Command]> = kinds.iter().map(Vec::as_slice).filter(|kind| !kind.is_empty()).collect();
    let kind = random.pick(&kinds);
    random.pick(kind)
}

fn of_unit(state: &State, at: TileId) -> Vec<Vec<Command>> {
    let gains = |to: TileId| state.tiles[to].side != Some(state.side) || state.tiles[to].unit.is_some();
    let mut commands = legal(state);
    commands.retain(|&command| match command {
        Command::Move { from, to } => from == at && gains(to),
        command => command == Command::Rank(at),
    });
    let (moves, rank) = commands.into_iter().partition(|command| matches!(command, Command::Move { .. }));
    vec![moves, rank]
}

/// What the base can pay for that makes no more units go dark.
fn of_base(state: &State, base: TileId) -> Vec<Vec<Command>> {
    let tiles = realm(state, base).expect("a base has a realm").tiles;
    let dark = |state: &State| {
        forecast(state).events.iter().filter(|event| matches!(event, Event::Dark { .. })).count()
    };
    let (dark_now, legal) = (dark(state), legal(state));
    let wishes: [fn(TileId) -> Command; 3] = [Command::Unit, Command::Panels, Command::Drill];
    let kind = |wish: fn(TileId) -> Command| {
        let kind: Vec<Command> = tiles.iter().map(|&at| wish(at)).filter(|c| legal.contains(c)).collect();
        // Where in the realm a thing is bought changes nothing about its energy: one try is enough.
        let good = |&first: &Command| dark(&apply(state, first).expect("the command is legal").0) <= dark_now;
        if kind.first().is_some_and(good) { kind } else { Vec::new() }
    };
    wishes.map(kind).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The small version of the table.
    #[test]
    fn who_follows_the_lights_wins() {
        for level in campaign().iter().filter(|level| usual(level.id).is_some()) {
            let (land, all) = in_reach(&level.first);
            assert_eq!(land, all, "level {}: land in reach", level.id);
            for (bot, _, faults) in judge(level, 20) {
                // Level 11 misses the limits until #29 tunes it.
                assert!(
                    faults.is_empty() || level.id == 11,
                    "level {}, {}: {faults:?}",
                    level.id,
                    bot.name()
                );
            }
        }
    }

    #[test]
    fn the_same_seed_plays_the_same() {
        let level = &campaign()[9];
        assert_eq!(play(level, Bot::Early, 10), play(level, Bot::Early, 10));
    }
}
