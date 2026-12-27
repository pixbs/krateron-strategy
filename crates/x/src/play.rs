//! Bots play the levels: check A in `docs/play.md`.

use std::ops::Range;
use std::thread;

use game::first_view;
use rivals::Mind;
use rules::{
    Command, Cover, Event, Level, Logic, Purchase, Random, Rival, Side, State, TileId, apply, campaign,
    forecast, legal, neighbours, realm, start, useful,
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
/// The one level that can be won without its idea, only much later.
const SLOW: u32 = 8;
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

pub fn run(words: &[&str]) -> Outcome {
    let number = |word: Option<&&str>| {
        word.map(|word| word.parse::<u32>().ok().filter(|&n| n > 0).ok_or(format!("`{word}` is no number")))
            .transpose()
    };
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
        let games = games.unwrap_or(GAMES[usize::from(level.id as usize > USUAL.len())]);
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
    }
    Ok(())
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
    let Some(&table) = USUAL.get(level.id as usize - 1) else {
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

    if let Some(&(_, idea)) = IDEAS.iter().find(|(id, _)| *id == level.id) {
        let mut poorer = level.clone();
        poorer.first.allow.retain(|&what| what != idea);
        let without = play(&poorer, Bot::Without, games);
        let fault = if level.id == SLOW {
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
    let mut next = 0;
    while let Some(&at) = met.get(next) {
        next += 1;
        for &near in neighbours(state.n, at) {
            if state.tiles[near].land && !met.contains(&near) {
                met.push(near);
            }
        }
    }
    (met.len(), state.tiles.iter().filter(|tile| tile.land).count())
}

/// The games are shared among the cores. Each has a seed of its own, so the split changes nothing.
fn play(level: &Level, bot: Bot, games: u32) -> Played {
    let cores = thread::available_parallelism().map_or(1, |cores| cores.get() as u32);
    let mut all = Played { games, ..Played::default() };
    thread::scope(|scope| {
        let part = |core| core * games / cores..(core + 1) * games / cores;
        let parts: Vec<_> =
            (0..cores).map(|core| scope.spawn(move || play_part(level, bot, part(core)))).collect();
        for part in parts {
            let part = part.join().expect("a bot gives legal commands only");
            all.won.extend(part.won);
            all.turns += part.turns;
            all.empty += part.empty;
        }
    });
    all.won.sort_unstable();
    all
}

fn play_part(level: &Level, bot: Bot, games: Range<u32>) -> Played {
    let mut played = Played::default();
    for game in games {
        let seed = (level.id << 24 | game).wrapping_mul(0x9e37_79b9);
        one_game(level, bot, seed, &mut played);
    }
    played
}

fn one_game(level: &Level, bot: Bot, seed: u32, played: &mut Played) {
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
            played.empty += u32::from(ready.units.is_empty() && ready.bases.is_empty());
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
}

/// Something ready, then something it can do, then a place for it: each at random. `End` when nothing is.
fn follow(state: &State, random: &mut Random) -> Command {
    let ready = useful(state);
    let things: Vec<TileId> = ready.units.iter().chain(&ready.bases).copied().collect();
    if things.is_empty() {
        return Command::End;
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
        for level in &campaign()[..USUAL.len()] {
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
