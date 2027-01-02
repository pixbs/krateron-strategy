//! Bots play the planets: check A in `docs/play.md`.

use std::cmp::Reverse;
use std::ops::RangeInclusive;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use game::{Score, first_view};
use rivals::Mind;
use rules::sky::{self, Aim, Place};
use rules::{
    Command, Cover, Event, Fog, Free, Goal, Level, Logic, Purchase, Random, Rank, Rival, Seen, Side, Skill,
    State, Tile, TileId, Useful, apply, clouds, forecast, galaxies, known, learnable, legal, needs,
    neighbours, planets, reach, realm, recruits, seen, start, useful, weeks,
};

use crate::{Outcome, planet, screen};

/// A match that is not over in so many turns stays open: on the map, and among greedy sides and in free play.
const OPEN: u32 = 60;
const MOST: u32 = 100;
/// Turns that somebody new loses to learning.
const LEARNING: u32 = 2;
/// Who does nothing loses in so many turns.
const IDLE: u32 = 40;
/// The good bot needs so many turns at most.
const LONG: u32 = 45;
/// Matches for each row, as far as the time goes.
const GAMES: u32 = 200;
/// Threads, if `THREADS` does not say more: others measure on the same machine.
const THREADS: usize = 3;
/// Seconds for what is asked for, and for each planet where nothing is.
const SECONDS: [u64; 2] = [50, 20];
/// Matches of each kind of free play.
const FREE: u32 = 100;
/// Matches on the planet of each week.
const WEEK: u32 = 40;
/// Size, rivals and how sharp they are on the planets of the open sky, from the first ones to those where it stays. Where
/// a planet stands on it: [`kind`].
const LADDER: [(u32, u32, u32); 10] = [
    (4, 1, 2),
    (5, 1, 2),
    (4, 2, 2),
    (5, 2, 2),
    (4, 1, 3),
    (5, 1, 3),
    (6, 2, 2),
    (6, 1, 3),
    (5, 3, 2),
    (6, 3, 2),
];
/// Galaxies of the open sky with maps of their own, the maps that are tried for a planet at most, and the matches of a
/// first look at each and of the one that is taken.
const GALAXIES: u32 = 13;
const TRIED: u32 = 60;
const LOOKS: [u32; 2] = [4, 24];
/// So many of a hundred the good bot has to win on a planet of the open sky, and at the look at the map that is taken: of
/// many that are tried the one that is taken had luck too.
const WINS: [u32; 2] = [50, 70];
/// A map that the good bot wins sooner is no match.
const SOON: u32 = 12;
/// A rival that weighs its own gain and the loss of others alike.
const GOOD: Rival = Rival { side: Side::Red, hostility: 50, logic: Logic::Greedy };
/// How much better a tower makes the position before the good bot builds it: 2 ore. With less it won less often.
const CLEAR: i64 = 1000;
/// Under this share of wins a rush is no way to win, however quick.
const RARE: u32 = 10;
/// Units it keeps where it saves for ore or energy.
const UNITS: usize = 3;
/// Who looks for a base finds it in so many turns, or not at all.
const SEARCH: u32 = 20;
/// What the planets of Tuff, the first galaxy, give.
const HOME: [Skill; 3] = [Skill::Rank2, Skill::Panels, Skill::Drill];
/// What all planets give: the other two skills are met in free play.
const CAMPAIGN: [Skill; 8] = [
    Skill::Rank2,
    Skill::Rank3,
    Skill::Panels,
    Skill::Drill,
    Skill::Harvest,
    Skill::Deep,
    Skill::Tower,
    Skill::High,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bot {
    /// Only ends its turns.
    Nobody,
    /// Does what is ready, in random order, until nothing is.
    Lights,
    /// The same, after so many turns lost to learning.
    Late,
    /// The greedy rival, but it knows a goal of ore or energy, and builds towers last.
    Good,
    /// The greedy rival, as all others are.
    Greedy,
    /// Runs at the nearest base with units of rank 2, and does nothing else.
    Rush,
}

/// One row of the table in `docs/play.md`.
struct Row {
    who: &'static str,
    bot: Bot,
    hard: bool,
    /// What red can learn. None: what the file says.
    skills: Option<&'static [Skill]>,
    /// The share of matches it has to win.
    wins: RangeInclusive<u32>,
}

/// Who plays a planet of this galaxy. `opens`: nothing has to be won there before it.
fn rows(galaxy: &str, opens: bool) -> Vec<Row> {
    let row = |who, bot, hard, skills, wins| Row { who, bot, hard, skills, wins };
    let mut rows = vec![row("nobody", Bot::Nobody, false, None, 0..=0)];
    if galaxy == "tuff" {
        // A newcomer wins here, on the first planet also after a slow start.
        rows.push(row("lights", Bot::Lights, false, None, 95..=100));
        if opens {
            rows.push(row("lights, late", Bot::Late, false, None, 90..=100));
        }
        rows.push(row("good", Bot::Good, false, None, 0..=100));
        rows.push(row("rush", Bot::Rush, false, None, 0..=100));
    } else {
        // All other gifts lie in galaxies of which one may be left out.
        rows.push(row(
            "good, 3 skills",
            Bot::Good,
            false,
            Some(&HOME),
            if opens { 60..=100 } else { 60..=95 },
        ));
        rows.push(row("rush", Bot::Rush, false, Some(&HOME), 0..=100));
        if opens {
            // Who only follows the lights gets into a galaxy too.
            let wins = if galaxy == "obsidian" { 80..=100 } else { 30..=95 };
            rows.push(row("lights", Bot::Lights, false, Some(&HOME), wins));
        }
    }
    rows.push(row("nobody", Bot::Nobody, true, None, 0..=0));
    rows.push(row("good, 8 skills", Bot::Good, true, Some(&CAMPAIGN), 35..=75));
    rows.push(row("rush", Bot::Rush, true, Some(&CAMPAIGN), 0..=100));
    rows
}

/// Every row plays its first match, then each its second, until all are played or the time is over. So what stops
/// early is no worse chosen, only less sure.
fn measure(level: &Level, rows: &[Row], games: u32, until: Option<Instant>) -> Vec<Played> {
    let levels: Vec<Level> = rows.iter().map(|row| row.level(level)).collect();
    // Who does nothing meets the same end nearly every time: a quarter of the matches will do.
    let plays = |row: usize, game: u32| rows[row].bot != Bot::Nobody || game.is_multiple_of(4);
    let jobs: Vec<(usize, u32)> = (0..games)
        .flat_map(|game| (0..rows.len()).map(move |row| (row, game)))
        .filter(|&(row, game)| plays(row, game))
        .collect();
    let ends = shared(jobs.len() as u32, until, |job| {
        let (row, game) = jobs[job as usize];
        let most = if rows[row].bot == Bot::Nobody { IDLE } else { OPEN };
        one_game(&levels[row], rows[row].bot, seed(level.id, game), most)
    });
    let mut parts: Vec<Vec<Played>> = rows.iter().map(|_| Vec::new()).collect();
    for ((row, _), end) in jobs.into_iter().zip(ends) {
        parts[row].push(end);
    }
    parts.into_iter().map(Played::of).collect()
}

impl Row {
    /// The planet as this row plays it.
    fn level(&self, level: &Level) -> Level {
        let mut level = if self.hard { level.hard.as_deref().unwrap_or(level) } else { level }.clone();
        // Where nothing can be bought nothing is learnt either.
        let closed = level.first.allow.is_empty() && learnable(&level.first, Side::Red).is_empty();
        if let Some(skills) = self.skills.filter(|_| !closed) {
            level.first.own_skills[Side::Red as usize] = Some(skills.to_vec());
        }
        level
    }

    /// What is beyond the limits, and by how much. `slack`: so many of a hundred more are let through where a
    /// share is asked for.
    fn faults(&self, played: &Played, slack: u32) -> Vec<String> {
        let mut faults = Vec::new();
        if self.bot == Bot::Nobody {
            let late = 100 - played.percent(&played.lost);
            if late > 0 {
                faults.push(format!("{late} % not lost by turn {IDLE}"));
            }
            return faults;
        }
        let (won, least, most) = (played.percent(&played.won), *self.wins.start(), *self.wins.end());
        if won + slack < least {
            faults.push(format!("wins {} % too few", least - won));
        }
        if won > most + slack {
            faults.push(format!("wins {} % too many", won - most));
        }
        // Of few matches, fewer still on a slow machine, one long win proves nothing: three do, and no quick one.
        let usual = if slack == 0 {
            middle(&played.won)
        } else {
            played.won.first().copied().filter(|_| played.won.len() > 2)
        };
        if let Some(turns) = usual.filter(|&turns| self.bot == Bot::Good && turns > LONG) {
            faults.push(format!("{turns} turns, {LONG} at most"));
        }
        faults
    }

    /// A limit is so near that chance alone could cross it.
    fn is_close(&self, played: &Played) -> bool {
        let near = |limit: u32| {
            (1..100).contains(&limit) && { played.percent(&played.won).abs_diff(limit) <= played.chance(2.) }
        };
        near(*self.wins.start()) || near(*self.wins.end())
    }
}

/// Where to run at the base is the quickest way to win, though the planet is about something else. `level`: as both
/// played it. The planets of the first galaxy stay as they are.
fn rushed(level: &Level, good: &Played, rush: &Played) -> Vec<String> {
    let old = clouds()[0].galaxies.clone().any(|galaxy| galaxies()[galaxy].planets.contains(&level.id));
    if old || level.raid {
        return Vec::new();
    }
    let mut faults = Vec::new();
    // Who wins without a base has met what the planet is about.
    let (often, usual) = (rush.percent(&rush.raids), good.percent(&good.won));
    if often > usual {
        faults.push(format!("wins {} % more often than the good bot", often - usual));
    }
    let par = level.par.unwrap_or(0);
    let least = if matches!(level.first.goal, Goal::Land { .. }) { (par * 2).div_ceil(3) } else { par };
    if let Some(turns) = middle(&rush.raids).filter(|&turns| turns < least && often >= RARE) {
        faults.push(format!("{turns} turns, {least} at least"));
    }
    faults
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Played {
    games: u32,
    /// Turns of the red side, of each match that was won and of each that was lost, the shortest first.
    won: Vec<u32>,
    lost: Vec<u32>,
    /// Those of the wins in which red took a base.
    raids: Vec<u32>,
    turns: u32,
    /// Turns with nothing ready at their start.
    empty: u32,
    /// What each win is worth, the least first.
    points: Vec<u32>,
    /// The skill red learnt first, of each match where it learnt.
    first: Vec<Skill>,
    /// Towers red built, of each match where it learnt to.
    towers: Vec<u32>,
    /// Matches where a high tower stood.
    high: u32,
    /// Matches that were lost because nobody could take a tile any more.
    tied: u32,
}

impl Played {
    fn of(ends: Vec<Played>) -> Played {
        let mut all = Played { games: ends.len() as u32, ..Played::default() };
        for one in ends {
            all.won.extend(one.won);
            all.lost.extend(one.lost);
            all.raids.extend(one.raids);
            all.turns += one.turns;
            all.empty += one.empty;
            all.points.extend(one.points);
            all.first.extend(one.first);
            all.towers.extend(one.towers);
            all.high += one.high;
            all.tied += one.tied;
        }
        all.won.sort_unstable();
        all.lost.sort_unstable();
        all.raids.sort_unstable();
        all.points.sort_unstable();
        all
    }

    /// How far a share of so many matches can be off by chance, at the limits: `times` the usual error.
    fn chance(&self, times: f64) -> u32 {
        (times * 50. / f64::from(self.games.max(1)).sqrt()).ceil() as u32
    }

    fn percent<T>(&self, of: &[T]) -> u32 {
        of.len() as u32 * 100 / self.games.max(1)
    }

    /// The skill most matches began with, and in how many.
    fn usual_first(&self) -> Option<(Skill, u32)> {
        let count = |skill: Skill| self.first.iter().filter(|&&first| first == skill).count();
        let usual =
            Skill::ALL.into_iter().max_by_key(|&skill| count(skill)).filter(|&skill| count(skill) > 0);
        usual.map(|skill| (skill, count(skill) as u32 * 100 / self.games.max(1)))
    }
}

/// The last of the first quarter of a sorted list.
fn quarter(turns: &[u32]) -> Option<u32> {
    turns.get(turns.len() / 4).copied()
}

/// The one in the middle of a sorted list.
fn middle(turns: &[u32]) -> Option<u32> {
    turns.get(turns.len() / 2).copied()
}

/// A galaxy, a planet by name or number, or nothing: all galaxies that are finished. `free` in place of it:
/// planets of free play. `fog`: the same planets in fog and without. `weeks`: the planet of each week. `skills`: all of them, on a planet of its own for each match. `towers`: what they bring red.
/// `each`: what each of the new skills brings, or the one that is named behind the number.
pub fn run(words: &[&str]) -> Outcome {
    let number = |word: Option<&&str>| {
        word.map(|word| word.parse::<u32>().ok().filter(|&n| n > 0).ok_or(format!("`{word}` is no number")))
            .transpose()
    };
    let Some((&word, rest)) = words.split_first() else { return play_planets(&finished(), None, SECONDS[1]) };
    let games = number(rest.first().filter(|word| **word != "find"))?;
    match word {
        "skills" => {
            for size in Free::digits(&[]) {
                println!("size {size}, free planets, three greedy sides");
                let level = |planet| Free { size, rivals: 2, sharp: 3, planet }.level();
                let first = level(0).first;
                print_skills(&first.skills, &first.sides, games.unwrap_or(FREE), level);
            }
            Ok(())
        }
        "free" => play_free(games.unwrap_or(2 * FREE)),
        "fog" => {
            play_fog(games.unwrap_or(FREE));
            Ok(())
        }
        "weeks" => play_weeks(games.unwrap_or(WEEK)),
        // `sky find 7 12-35`, `sky 24 7 12-35`: these planets alone, by their lines in the file, from 0.
        "sky" => {
            let number = |word: &str| word.parse::<u32>().map_err(|_| format!("`{word}` is no planet"));
            let mut wanted = Vec::new();
            for word in rest.iter().skip(1) {
                let (first, last) = word.split_once('-').unwrap_or((word, word));
                wanted.extend(number(first)?..=number(last)?);
            }
            if wanted.is_empty() {
                wanted.extend(0..GALAXIES * sky::SYSTEMS * sky::PLANETS);
            }
            let places: Vec<Place> = wanted.iter().filter_map(|at| Place::of(sky::SKY + at)).collect();
            if rest.first() == Some(&"find") {
                find_sky(&places);
                return Ok(());
            }
            play_sky(&places, games.unwrap_or(LOOKS[1]))
        }
        "towers" => {
            play_towers(games.unwrap_or(FREE));
            Ok(())
        }
        "each" => {
            let named = rest.get(1).map(|word| word.parse::<Skill>()).transpose()?;
            play_each(games.unwrap_or(FREE), named);
            Ok(())
        }
        _ => {
            let galaxy = galaxies().iter().find(|galaxy| galaxy.id == word.to_lowercase());
            let ids = match galaxy {
                Some(galaxy) => galaxy.planets.clone(),
                None => vec![planet(word).ok_or(format!("no such galaxy or planet: {word}"))?.id],
            };
            let wanted: Vec<&Level> = planets().iter().filter(|level| ids.contains(&level.id)).collect();
            play_planets(&wanted, games, SECONDS[0] / wanted.len() as u64)
        }
    }
}

/// The planets of the galaxies whose file says `checked`.
fn finished() -> Vec<&'static Level> {
    planets().iter().filter(|level| level.checked).collect()
}

fn galaxy_of(level: &Level) -> &'static str {
    let galaxy = galaxies().iter().find(|galaxy| galaxy.planets.contains(&level.id));
    galaxy.map_or("", |galaxy| &galaxy.id)
}

/// The table: a row for each who plays, then the first picture and `par`. A planet takes so many seconds at most,
/// or as long as the asked number of matches does.
fn play_planets(levels: &[&Level], games: Option<u32>, seconds: u64) -> Outcome {
    if levels.is_empty() {
        println!("no galaxy says `checked` yet");
        return Ok(());
    }
    println!(
        "turns: until the win, for nobody until the loss. open: not over in {OPEN} turns, for nobody in {IDLE}. \
         tied: so many were lost because nobody could take a tile any more"
    );
    println!("\u{b1}: how far the share may be off. ?: a limit lies within that, more matches would tell\n");
    println!(
        "planet       level  who plays        matches    won     lost open tied turns longest points best first skill"
    );
    let mut failed = Vec::new();
    for level in levels {
        let rows = rows(galaxy_of(level), level.after.is_empty());
        let until = Instant::now() + Duration::from_secs(seconds);
        let all = measure(level, &rows, games.unwrap_or(GAMES), games.is_none().then_some(until));
        let mut lines = Vec::new();
        for (row, played) in rows.iter().zip(&all) {
            let (won, lost) = (played.percent(&played.won), played.percent(&played.lost));
            let open = 100 - played.percent(&[&played.won[..], &played.lost].concat());
            let ends = if row.bot == Bot::Nobody { &played.lost } else { &played.won };
            let turns = |turns: Option<u32>| turns.map_or("-".into(), |turns| turns.to_string());
            let first =
                played.usual_first().map_or("-".into(), |(skill, share)| format!("{skill} {share} %"));
            let sure = match row.bot {
                Bot::Nobody => String::new(),
                _ => format!("\u{b1}{}", played.chance(2.)),
            };
            let line = format!(
                "{:<6} {:<16} {:>7} {won:>4} % {:<3} {lost:>3} % {open:>2} % {:>4} {:>5} {:>7} {:>6} {:>4} {first}",
                if row.hard { "hard" } else { "normal" },
                row.who,
                played.games,
                sure,
                played.tied,
                turns(middle(ends)),
                turns(ends.last().copied()),
                turns(middle(&played.points)),
                turns(played.points.last().copied()),
            );
            let (mut faults, mut close) = (row.faults(played, 0), row.is_close(played));
            if let Some(good) = (0..rows.len())
                .find(|&at| row.bot == Bot::Rush && rows[at].bot == Bot::Good && rows[at].hard == row.hard)
            {
                faults = rushed(&row.level(level), &all[good], played);
                let apart = played.percent(&played.raids).abs_diff(all[good].percent(&all[good].won));
                close = apart <= played.chance(2.);
            }
            lines.push((line, faults, close));
        }
        let (line, faults) = first_picture(level);
        lines.push((line, faults, false));
        if level.first.fog.is_some() {
            let found = shared(FREE, None, |game| finds(level, seed(level.id, game), false));
            lines.push((
                format!("fog: who looks for a base finds one after turn {}", between(found)),
                Vec::new(),
                false,
            ));
        }
        for (at, row) in rows.iter().enumerate().filter(|(_, row)| row.bot == Bot::Good) {
            // Shut in by a drill the good bot never learns rank 2. There it is a turn less than the lights need.
            let lights = || middle(&all[at - 1].won).map(|turns| turns - 1);
            let (line, faults) = par(&row.level(level), quarter(&all[at].won).or_else(lights));
            lines.push((format!("{} {line}", if row.hard { "hard" } else { "normal" }), faults, false));
        }
        for (at, (line, faults, close)) in lines.iter().enumerate() {
            let name = if at == 0 { game::name(level) } else { String::new() };
            let sure = if *close { "?" } else { "" };
            let verdict = match &faults[..] {
                [] => format!("pass{sure}"),
                faults => format!("FAIL{sure} {}", faults.join(", ")),
            };
            println!("{name:<12} {line:<99} {verdict}");
        }
        println!();
        if lines.iter().any(|(_, faults, _)| !faults.is_empty()) {
            failed.push(game::name(level));
        }
    }
    println!("{} of {} planets pass", levels.len() - failed.len(), levels.len());
    if failed.is_empty() { Ok(()) } else { Err(format!("FAIL: {}", failed.join(", "))) }
}

fn first_picture(level: &Level) -> (String, Vec<String>) {
    let view = first_view(level, &screen("phone").expect("a phone is known"));
    let mut faults = Vec::new();
    if !view.seen && level.first.fog.is_none() {
        faults.push("a base is out of sight".into());
    }
    if view.tile < 44. {
        faults.push(format!("{:.0} points too small", (44. - view.tile).ceil()));
    }
    (format!("first picture: tiles of {:.0} points", view.tile), faults)
}

/// `par` is the turn in which the fastest quarter of the wins ends, or one near it: another seed gives another one.
fn par(level: &Level, fast: Option<u32>) -> (String, Vec<String>) {
    let says = level.par.unwrap_or(0);
    let faults = match fast {
        Some(fast) if says.abs_diff(fast) <= fast / 10 => Vec::new(),
        Some(fast) => vec![format!("write `par {fast}`")],
        None => vec!["the good bot never won".into()],
    };
    (format!("par {says}, fast turns {}", fast.map_or("-".into(), |fast| fast.to_string())), faults)
}

/// So many planets of each kind of free play, each played once by every pairing.
fn play_free(planets: u32) -> Outcome {
    let phone = screen("phone")?;
    println!("size sides  land     view    equals win, by seat  good bot against random, short, greedy");
    let sizes = Free::digits(&[]);
    for (size, rivals) in sizes.flat_map(|size| Free::digits(&[size]).map(move |rivals| (size, rivals))) {
        let level = |sharp: u32, planet: u32| Free { size, rivals, sharp, planet }.level();
        let mut lands = Vec::new();
        let (mut farthest, mut tile) = (0f64, f64::MAX);
        for planet in 0..planets {
            let level = level(3, planet);
            let (land, all) = in_reach(&level.first);
            if land != all {
                return Err(format!("{}: {land} of {all} tiles in reach", level.id));
            }
            lands.push(all);
            let view = first_view(&level, &phone);
            farthest = if view.seen { farthest.max(view.farthest) } else { f64::MAX };
            tile = tile.min(view.tile);
        }
        let ends = shared(planets, None, |planet| duel(&level(3, planet), planet, |_| true).winner);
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
                let all = Played::of(shared(planets, None, |planet| {
                    one_game(&level(sharp, planet), Bot::Good, planet, MOST)
                }));
                let turns = middle(&all.won).unwrap_or(0);
                // The sharpest are its equals.
                pass &=
                    (sharp == 3 || all.percent(&all.won) >= 60) && turns <= 45 && all.empty * 10 <= all.turns;
                format!("{:>3} %, {turns} turns", all.percent(&all.won))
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

/// So many free planets of each kind, in fog and without: when a base is found, and how often the good bot wins against
/// the sharpest rivals.
fn play_fog(planets: u32) {
    println!(
        "size sides  a base is found after turn, walking  with all ore     good bot wins in fog, without"
    );
    for (size, rivals) in [(4, 1), (4, 2), (5, 1), (5, 2), (6, 1), (6, 2)] {
        let level = |planet| Free { size, rivals, sharp: 3, planet }.level();
        let in_fog = |planet| {
            let mut level = level(planet);
            Fog::lay(&mut level.first);
            level
        };
        let [walks, buys] = [false, true]
            .map(|buys| between(shared(planets, None, |planet| finds(&in_fog(planet), planet, buys))));
        let wins = |level: &(dyn Fn(u32) -> Level + Sync)| {
            let all =
                Played::of(shared(planets, None, |planet| one_game(&level(planet), Bot::Good, planet, MOST)));
            format!("{} % in {} turns", all.percent(&all.won), middle(&all.won).unwrap_or(0))
        };
        println!("{size:>4} {:>5}  {walks:<35}  {buys:<15}  {}, {}", rivals + 1, wins(&in_fog), wins(&level));
    }
}

/// The turn in the middle, and those a tenth from each end.
fn between(mut found: Vec<Option<u32>>) -> String {
    found.sort_unstable_by_key(|turn| turn.unwrap_or(u32::MAX));
    let at = |tenths: usize| match found[(found.len() - 1) * tenths / 10] {
        Some(turn) => turn.to_string(),
        None => format!("over {SEARCH}"),
    };
    format!("{} ({} to {})", at(5), at(1), at(9))
}

/// After which own turn red has the base of a rival in sight, if it does nothing but look for it: its units walk, and if
/// it `buys` all ore goes into a chain of new ones.
fn finds(level: &Level, seed: u32, buys: bool) -> Option<u32> {
    let mut state = start(level, seed as i32);
    for turn in 1..=SEARCH {
        while state.side == Side::Red && state.winner.is_none() {
            let command = look_for(&known(&state, Side::Red), buys);
            state = apply(&state, command).expect("what it knows to be legal is legal").0;
        }
        let sees = seen(&state, Side::Red);
        let rival = |tile: &Tile| tile.cover == Cover::Base && tile.side != Some(Side::Red);
        if state.tiles.iter().zip(sees).any(|(tile, sees)| sees == Seen::Now && rival(tile)) {
            return state.winner.is_none().then_some(turn);
        }
        while state.side != Side::Red && state.winner.is_none() {
            let rival =
                *level.rivals.iter().find(|rival| rival.side == state.side).expect("only red has none");
            let (side, mut mind) = (state.side, Mind::new(&state, rival, seed));
            while state.side == side && state.winner.is_none() {
                state = apply(&state, mind.choose(&state)).expect("a rival gives legal commands").0;
            }
        }
    }
    None
}

/// A step or a new unit towards what was never seen.
fn look_for(state: &State, buys: bool) -> Command {
    let sees = seen(state, state.side);
    let mut steps = vec![usize::MAX; sees.len()];
    let mut met: Vec<TileId> = (0..sees.len()).filter(|&at| sees[at] == Seen::Never).collect();
    met.iter().for_each(|&at| steps[at] = 0);
    let mut next = 0;
    while let Some(&at) = met.get(next) {
        next += 1;
        for &near in neighbours(state.n, at) {
            if steps[near] == usize::MAX {
                steps[near] = steps[at] + 1;
                met.push(near);
            }
        }
    }
    let goes = legal(state).into_iter().filter_map(|command| match command {
        Command::Move { to, .. } => Some((steps[to], 0, command)),
        Command::Beyond { at, .. } if buys => Some((steps[at], 1, command)),
        _ => None,
    });
    goes.min_by_key(|&(steps, last, _)| (last, steps)).map_or(Command::End, |(.., command)| command)
}

/// The planet of each week, so many times each: the limits of free play, and `par` as on the map.
fn play_weeks(games: u32) -> Outcome {
    let phone = screen("phone")?;
    let level = |(free, par): (Free, u32)| {
        let level = free.level();
        Level { par: Some(par), first: State { skills: Skill::FIRST.to_vec(), ..level.first }, ..level }
    };
    let levels: Vec<Level> = weeks().map(level).collect();
    let mut ends = shared(levels.len() as u32 * games, None, |job| {
        let level = &levels[(job / games) as usize];
        one_game(level, Bot::Good, seed(level.id, job % games), MOST)
    });
    println!("planet   good bot         par");
    let mut failed = 0;
    for level in &levels {
        let good = Played::of(ends.drain(..games as usize).collect());
        let (won, turns) = (good.percent(&good.won), middle(&good.won).unwrap_or(0));
        let (land, all) = in_reach(&level.first);
        let view = first_view(level, &phone);
        let (line, mut faults) = par(level, quarter(&good.won));
        for (is_wrong, fault) in [
            (won < 60, "wins too few"),
            (turns > LONG, "takes too long"),
            (good.empty * 10 > good.turns, "too many empty turns"),
            (land != all, "land out of reach"),
            (!view.seen || view.tile < 44., "not seen at once"),
        ] {
            faults.extend(is_wrong.then(|| fault.to_owned()));
        }
        failed += u32::from(!faults.is_empty());
        let verdict = if faults.is_empty() { "pass".into() } else { format!("FAIL {}", faults.join(", ")) };
        println!("{}  {won:>3} %, {turns:>2} turns  {line:<24} {verdict}", level.id);
    }
    if failed == 0 { Ok(()) } else { Err(format!("FAIL: {failed} of {}", levels.len())) }
}

/// Size, rivals and how sharp they are on a planet of the open sky: a step farther on the ladder every second galaxy, and
/// the later ones of a galaxy and of a system are farther. Where all has to be taken they are fewer and not the sharpest,
/// or it takes too long. The smallest planet has no room for the panels where energy wins, and not with four sides. In fog
/// the sharpest win too often. One holds out against two: a sharp one alone never comes, or cannot be stopped.
fn kind(place: Place) -> (u32, u32, u32) {
    let far = place.galaxy.min(8) / 2 + u32::from(place.system > 0) + place.system / 3 + 2 * place.planet;
    let (size, rivals, sharp) = LADDER[(far as usize).min(LADDER.len() - 1)];
    match place.wish().aim {
        Aim::Base => (size.min(5), rivals.min(2), 2),
        Aim::Energy => (size.max(5), rivals.min(2), sharp),
        Aim::Hold if sharp == 3 => (size, 2, 2),
        _ if place.wish().fog => (size, rivals, 2),
        // Of four sides none gets its share of land often enough.
        Aim::Land => (size, rivals.min(2), sharp),
        _ => (size, rivals, sharp),
    }
}

/// The good bot on a planet of the open sky, and what is wrong with it. It has to win so many of a hundred.
fn on_sky(level: &Level, games: u32, least: u32) -> (Played, Vec<String>) {
    let good = Played::of(shared(games, None, |game| one_game(level, Bot::Good, seed(level.id, game), OPEN)));
    let (won, turns) = (good.percent(&good.won), middle(&good.won).unwrap_or(0));
    let mut faults = Vec::new();
    for (is_wrong, fault) in [
        (won < least, "wins too few"),
        (turns < SOON, "won at once"),
        (turns > LONG, "takes too long"),
        (good.empty * 10 > good.turns, "too many empty turns"),
    ] {
        faults.extend(is_wrong.then(|| fault.to_owned()));
    }
    (good, faults)
}

/// The clock: a rival wins if nobody plays. Where all has to be taken none of them can.
fn has_clock(level: &Level, games: u32) -> bool {
    let idle = |game| one_game(level, Bot::Nobody, seed(level.id, game), IDLE + 10).lost.len() == 1;
    matches!(level.first.goal, Goal::Land { percent: 100, .. })
        || shared(games, None, idle).iter().all(|lost| *lost)
}

/// How much is asked for where ore or energy wins, and the ore of the others where one holds out: what is tried first fits
/// most maps.
fn amounts(aim: Aim, size: u32) -> Vec<u32> {
    match aim {
        Aim::Land | Aim::Base => vec![0],
        Aim::Ore => (0..5).map(|more| 8 + 4 * (size - 4) + 3 * more).collect(),
        Aim::Energy => [0, 6, 12, 18, -8].map(|more| (30 + 8 * (size as i32 - 4) + more) as u32).into(),
        Aim::Hold => vec![12, 18, 24, 32, 40],
    }
}

/// Looks for a map for each planet of the open sky and prints `levels/sky-maps.txt`.
fn find_sky(places: &[Place]) {
    let phone = screen("phone").expect("a phone is known");
    for &place in places {
        let (size, rivals, sharp) = kind(place);
        let mut random = Random((place.id().wrapping_mul(0x9e37_79b9)) as i32);
        let all: Vec<u32> = (0..10_000).collect();
        let found = (0..TRIED).find_map(|_| {
            let free = Free { size, rivals, sharp, planet: random.pick(&all) };
            amounts(place.wish().aim, size).into_iter().find_map(|much| {
                let level = place.on(free, 20, much);
                // In fog nobody sees the others at first.
                let mut plain = level.clone();
                plain.first.fog = None;
                let view = first_view(&plain, &phone);
                let is_fine = |games, least| {
                    let (good, faults) = on_sky(&level, games, least);
                    faults.is_empty().then_some(good)
                };
                if !view.seen
                    || view.tile < 44.
                    || is_fine(LOOKS[0], WINS[0]).is_none()
                    || !has_clock(&level, 3)
                {
                    return None;
                }
                let good = is_fine(LOOKS[1], WINS[1])?;
                Some((free, quarter(&good.won).unwrap_or(0), much))
            })
        });
        match found {
            Some((free, par, much)) => println!("{} {par} {much}", free.number()),
            None => println!("# none: {place:?} {:?} {size} {rivals} {sharp}", place.wish().aim),
        }
    }
}

/// Planets of the open sky, so many matches each.
fn play_sky(places: &[Place], games: u32) -> Outcome {
    println!("system  planet  goal    size sides  good bot             par                      ");
    let mut failed = 0;
    let (mut won, mut lost, mut all, mut aims) = (0, 0, 0, std::collections::BTreeMap::new());
    for &place in places {
        let level = place.level();
        let (good, mut faults) = on_sky(&level, games, WINS[0]);
        let (line, wrong) = par(&level, quarter(&good.won));
        faults.extend(wrong);
        if !has_clock(&level, 3) {
            faults.push("nobody else wins".into());
        }
        let aim = place.wish().aim;
        let is_early = place.galaxy * sky::SYSTEMS + place.system < 50;
        if is_early {
            (won, lost, all) = (won + good.won.len(), lost + good.lost.len(), all + good.games);
            *aims.entry(format!("{aim:?}")).or_insert(0) += 1;
        }
        failed += u32::from(!faults.is_empty());
        println!(
            "{:>6}  {:<22} {:<6} {:>2} {:>2}  {:>3} % won, {:>3} % lost, {:>2} turns  {line:<24} {}",
            place.galaxy * sky::SYSTEMS + place.system + 1,
            place.wish().id,
            format!("{aim:?}"),
            level.first.n,
            level.first.sides.len(),
            good.percent(&good.won),
            good.percent(&good.lost),
            middle(&good.won).unwrap_or(0),
            if faults.is_empty() { "pass".into() } else { format!("FAIL {}", faults.join(", ")) },
        );
    }
    println!("the first 50 systems: {all} matches, {won} won, {lost} lost. Planets by goal: {aims:?}");
    if failed == 0 { Ok(()) } else { Err(format!("FAIL: {failed}")) }
}

/// What greedy sides learn in a level with skills, and whether it pays: the limits of `docs/more.md`.
fn print_skills(skills: &[Skill], sides: &[Side], games: u32, level: impl Fn(u32) -> Level + Sync) {
    let all = shared(games, None, |game| duel(&level(game), game, |_| true));
    let percent = |count: usize, of: usize| count * 100 / of.max(1);
    let mut faults = Vec::new();
    println!("       skill     in matches  first");
    for skill in skills {
        let learnt = all.iter().filter(|d| d.learnt.iter().any(|side| side.contains(skill))).count();
        let first = all.iter().flat_map(|duel| &duel.learnt).filter(|l| l.first() == Some(skill)).count();
        let (learnt, first) = (percent(learnt, all.len()), percent(first, all.len() * sides.len()));
        println!("       {:<8} {learnt:>9} %  {first:>3} %", skill.to_string());
        if learnt < 10 {
            faults.push(format!("{skill} in under 10 %"));
        }
        if first > 60 {
            faults.push(format!("{skill} first in over 60 %"));
        }
    }
    let won = || all.iter().filter_map(|duel| duel.winner.map(|side| (duel, side as usize)));
    // The match in the middle, and those a tenth from each end.
    let middle = |mut all: Vec<usize>| {
        all.sort_unstable();
        let at = |tenths: usize| all.get(all.len() * tenths / 10).copied().unwrap_or(0);
        (at(5), format!("{} ({} to {})", at(5), at(1), at(9)))
    };
    let (_, turns) = middle(won().map(|(duel, _)| duel.turns as usize).collect());
    let (_, ore) = middle(won().map(|(duel, side)| duel.earned[side] as usize).collect());
    let (usual, learnt) = middle(won().map(|(duel, side)| duel.learnt[side].len()).collect());
    // On size 6 all can be had, on size 4 a match may end before the third.
    if level(0).first.n == 5 && !(3..=7).contains(&usual) {
        faults.push("the winner learns under 3 or over 7".into());
    }
    println!("       {} of {} won, turns {turns}", won().count(), all.len());
    println!("       the winner: {ore} ore earned, {learnt} skills learnt");
    println!(
        "       {}",
        if faults.is_empty() { "pass".into() } else { format!("fail: {}", faults.join(", ")) }
    );
    // Each side in turn is the one that may learn.
    let learner = |game: u32| sides[game as usize % sides.len()];
    let one = shared(games, None, |game| duel(&level(game), game, |side| side == learner(game)));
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
    /// By side, in the order they were learnt, and the turns.
    learnt: [Vec<Skill>; 4],
    when: [Vec<u32>; 4],
    turns: u32,
    /// Ore by side: all that came into its stores.
    earned: [i32; 4],
    /// The choice that took longest, with all cores at work.
    slowest: Option<(Duration, State, Rival)>,
}

impl Duel {
    /// The turn in which this side learnt the skill.
    fn turn_of(&self, side: Side, skill: Skill) -> Option<u32> {
        let at = self.learnt[side as usize].iter().position(|learnt| *learnt == skill)?;
        Some(self.when[side as usize][at] + 1)
    }
}

/// A match of greedy sides. One that may not learn plays as if there were no skills: units of rank 1.
fn duel(level: &Level, game: u32, may_learn: impl Fn(Side) -> bool) -> Duel {
    let seed = seed(level.id, game);
    let mut state = start(level, seed as i32);
    let mut duel = Duel {
        winner: None,
        learnt: Default::default(),
        when: Default::default(),
        turns: 0,
        earned: [0; 4],
        slowest: None,
    };
    let ore = |state: &State, side: Side| {
        let own = state.stores.iter().filter(|(at, _)| state.tiles[**at].side == Some(side));
        own.map(|(_, store)| store.ore).sum::<i32>()
    };
    while state.winner.is_none() && state.turn < MOST {
        let side = state.side;
        let hostility =
            level.rivals.iter().find(|rival| rival.side == side).unwrap_or(&level.rivals[0]).hostility;
        let rival = Rival { side, hostility, ..GOOD };
        let mut mind = Mind::new(&state, rival, seed);
        while state.side == side && state.winner.is_none() {
            let none = || State { skills: Vec::new(), own_skills: Default::default(), ..state.clone() };
            let seen = if may_learn(side) { &state } else { &none() };
            let begun = Instant::now();
            let command = mind.choose(seen);
            let took = begun.elapsed();
            if duel.slowest.as_ref().is_none_or(|slowest| took > slowest.0) {
                duel.slowest = Some((took, seen.clone(), rival));
            }
            if let Command::Learn(_, skill) = command {
                duel.learnt[side as usize].push(skill);
                duel.when[side as usize].push(state.turn);
            }
            let next = apply(&state, command).expect("the command is legal").0;
            duel.earned[side as usize] += (ore(&next, side) - ore(&state, side)).max(0);
            state = next;
            if command == Command::End {
                break;
            }
        }
    }
    duel.winner = state.winner;
    duel.turns = state.turn;
    duel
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
        let far = if learnable(state, Side::Red).contains(&Skill::Crossing) {
            neighbours(state.n, near)
        } else {
            &[]
        };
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

/// The good bot on so many free planets of each kind, with the skills of towers and without. Where it does not
/// learn to build them both are one match, so the columns up to `without` are what the towers change.
/// Then greedy sides alone. Open: not over in 100 turns.
fn play_towers(planets: u32) {
    println!(
        "size sides  won with, without  learnt  towers  there only with, only without  \
         open with, without  greedy alone: open, with a high tower"
    );
    for (size, rivals) in [(4, 1), (4, 2), (5, 1), (5, 2)] {
        let pairs = shared(planets, None, |planet| {
            let mut level = Free { size, rivals, sharp: 3, planet }.level();
            let with = one_game(&level, Bot::Good, planet, MOST);
            if with.towers.is_empty() {
                return (with, None);
            }
            level.first.own_skills[Side::Red as usize] = Some(no_towers(&level.first));
            (with, Some(one_game(&level, Bot::Good, planet, MOST)))
        });
        let count = |fits: &dyn Fn(bool, bool) -> bool| {
            let won = |played: &Played| !played.won.is_empty();
            let fitting =
                pairs.iter().filter(|(with, other)| fits(won(with), won(other.as_ref().unwrap_or(with))));
            fitting.count()
        };
        let open = |played: &Played| played.won.is_empty() && played.lost.is_empty();
        let opens = |with: bool| {
            pairs
                .iter()
                .filter(|(one, other)| open(if with { one } else { other.as_ref().unwrap_or(one) }))
                .count()
        };
        let greedy = shared(planets, None, |planet| {
            one_game(&Free { size, rivals, sharp: 3, planet }.level(), Bot::Greedy, planet, MOST)
        });
        let mut towers: Vec<u32> = pairs.iter().flat_map(|(with, _)| with.towers.clone()).collect();
        towers.sort_unstable();
        println!(
            "{size:>4} {:>5}  {:>6} %, {:>5} %  {:>4} %  {:>6}  {:>15}, {:>12}  {:>9}, {:>7}  {:>19}, {:>17}",
            rivals + 1,
            count(&|with, _| with) * 100 / pairs.len(),
            count(&|_, without| without) * 100 / pairs.len(),
            towers.len() * 100 / pairs.len(),
            middle(&towers).unwrap_or(0),
            count(&|with, without| with && !without),
            count(&|with, without| without && !with),
            opens(true),
            opens(false),
            greedy.iter().filter(|played| open(played)).count(),
            greedy.iter().filter(|played| played.high > 0).count(),
        );
    }
}

/// A greedy side that can learn a skill more against two that cannot: `docs/more.md`, "The new ten". All have the first
/// ten and the skills before it in its chain. Each planet is played twice, the second time nobody can learn it: where the
/// side did not learn it both are mostly one match.
fn play_each(planets: u32, named: Option<Skill>) {
    println!(
        "skill     size  learnt, in turn  won with, without  only with, only without  open with, without  turns"
    );
    for skill in Skill::ALL
        .into_iter()
        .filter(|skill| named.map_or(!Skill::FIRST.contains(skill), |one| one == *skill))
    {
        let (chain, place) = skill.place();
        let before = [&Skill::FIRST[..], &Skill::CHAINS[chain][..place]].concat();
        let list =
            |all: &[Skill]| Skill::ALL.into_iter().filter(|skill| all.contains(skill)).collect::<Vec<_>>();
        let (without, with) = (list(&before), list(&[&before[..], &[skill]].concat()));
        for size in Free::digits(&[]) {
            let pairs = shared(planets, None, |planet| {
                let mut level = Free { size, rivals: 2, sharp: 3, planet }.level();
                let own = level.first.sides[planet as usize % level.first.sides.len()];
                level.first.skills = without.clone();
                let plain = duel(&level, planet, |_| true);
                level.first.own_skills[own as usize] = Some(with.clone());
                (own, duel(&level, planet, |_| true), plain)
            });
            let count = |fits: &dyn Fn(Side, &Duel, &Duel) -> bool| {
                let fitting = pairs.iter().filter(|(own, with, without)| fits(*own, with, without));
                fitting.count() * 100 / pairs.len()
            };
            let won = |own: Side, duel: &Duel| duel.winner == Some(own);
            let mut turns: Vec<u32> =
                pairs.iter().filter_map(|(_, with, _)| with.winner.map(|_| with.turns)).collect();
            turns.sort_unstable();
            let mut learnt: Vec<u32> =
                pairs.iter().filter_map(|(own, with, _)| with.turn_of(*own, skill)).collect();
            learnt.sort_unstable();
            println!(
                "{:<9} {size:>4}  {:>4} %, {:>7}  {:>6} %, {:>5} %  {:>7} %, {:>10} %  {:>7} %, {:>5} %  {:>5}",
                skill.to_string(),
                learnt.len() * 100 / pairs.len(),
                middle(&learnt).unwrap_or(0),
                count(&|own, with, _| won(own, with)),
                count(&|own, _, without| won(own, without)),
                count(&|own, with, without| won(own, with) && !won(own, without)),
                count(&|own, with, without| won(own, without) && !won(own, with)),
                count(&|_, with, _| with.winner.is_none()),
                count(&|_, _, without| without.winner.is_none()),
                middle(&turns).unwrap_or(0),
            );
        }
    }
}

/// The matches are shared among a few threads. Each has a seed of its own, so the split changes nothing. After
/// `until` none is begun.
fn shared<T: Send>(games: u32, until: Option<Instant>, play: impl Fn(u32) -> T + Sync) -> Vec<T> {
    let threads = std::env::var("THREADS").ok().and_then(|threads| threads.parse().ok()).unwrap_or(THREADS);
    let next = AtomicU32::new(0);
    let work = || {
        let numbers = std::iter::repeat_with(|| next.fetch_add(1, Ordering::Relaxed));
        let more = |game: &u32| *game < games && until.is_none_or(|until| Instant::now() < until);
        numbers.take_while(more).map(|game| (game, play(game))).collect::<Vec<_>>()
    };
    let mut all: Vec<(u32, T)> = thread::scope(|scope| {
        let parts: Vec<_> = (0..threads.max(1)).map(|_| scope.spawn(work)).collect();
        parts.into_iter().flat_map(|part| part.join().expect("a bot gives legal commands only")).collect()
    });
    all.sort_unstable_by_key(|(game, _)| *game);
    all.into_iter().map(|(_, one)| one).collect()
}

fn seed(id: u32, game: u32) -> u32 {
    (id << 24 | game).wrapping_mul(0x9e37_79b9)
}

fn one_game(level: &Level, bot: Bot, seed: u32, most: u32) -> Played {
    let mut played = Played::default();
    let mut state = start(level, seed as i32);
    let mut random = Random(!seed as i32);
    let (mut turns, mut fell, mut took) = (0, 0, false);
    let red_lives = |state: &State| {
        state.tiles.iter().any(|tile| tile.cover == Cover::Base && tile.side == Some(Side::Red))
    };
    while state.winner.is_none() && red_lives(&state) {
        let side = state.side;
        let rival = level.rivals.iter().find(|rival| rival.side == side);
        if rival.is_none() {
            if turns == most {
                break;
            }
            turns += 1;
            let state = &*known(&state, side);
            let ready = useful(state);
            // A pipe that can be paid for is ready too: the way to the skills stands up.
            let pipe = legal(state).iter().any(|command| matches!(command, Command::Learn(..)));
            played.empty += u32::from(ready == Useful::default() && !pipe);
        }
        let mut mind = match rival {
            Some(&rival) => Some(rival),
            None => matches!(bot, Bot::Good | Bot::Greedy).then_some(GOOD),
        }
        .map(|rival| Mind::new(&state, rival, seed));
        loop {
            let knows = known(&state, side);
            let command = match &mut mind {
                Some(mind) => {
                    let good_bot = rival.is_none() && bot == Bot::Good;
                    let planned = good_bot.then(|| for_goal(&knows)).flatten();
                    planned.unwrap_or_else(|| match good_bot {
                        true => good(&knows, mind),
                        false => mind.choose(&knows),
                    })
                }
                None if bot == Bot::Nobody || bot == Bot::Late && turns <= LEARNING => Command::End,
                None if bot == Bot::Rush => rush(&knows),
                None => follow(&knows, &mut random),
            };
            if let (None, Command::Learn(_, skill), true) = (rival, command, played.first.is_empty()) {
                played.first.push(skill);
            }
            match command {
                Command::Learn(_, Skill::Tower) if rival.is_none() => played.towers.push(0),
                Command::Tower(_) if rival.is_none() => {
                    played.towers.iter_mut().for_each(|built| *built += 1)
                }
                Command::High(_) => played.high = 1,
                _ => {}
            }
            drop(knows);
            let (next, events) = apply(&state, command).expect("the command is legal");
            let mine = |event: &&Event| matches!(event, Event::BaseTaken { side: Side::Red, .. });
            fell += events.iter().filter(mine).count() as u32;
            took |= events.iter().any(|event| matches!(event, Event::BaseTaken { by: Side::Red, .. }));
            state = next;
            if command == Command::End {
                break;
            }
        }
    }
    played.turns += turns;
    if state.winner == Some(Side::Red) {
        played.won.push(turns);
        played.raids.extend(took.then_some(turns));
        let score = Score::new(level.par, turns, state.lost[Side::Red as usize], fell);
        played.points.push(score.points());
    } else if state.winner.is_some() || !red_lives(&state) {
        played.lost.push(turns);
    }
    played.tied = (state.winner.is_some() && state.shut).into();
    played
}

/// What this side can learn, but for the chain of towers.
fn no_towers(state: &State) -> Vec<Skill> {
    let towers = Skill::Tower.place().0;
    learnable(state, state.side).iter().copied().filter(|skill| skill.place().0 != towers).collect()
}

/// The greedy rival without a thought of towers. What it leaves goes into a tower that is clearly worth it, or into
/// the skill for one that can be built at once.
fn good(state: &State, mind: &mut Mind) -> Command {
    let mut plain = state.clone();
    plain.own_skills[state.side as usize] = Some(no_towers(state));
    let command = mind.choose(&plain);
    if command != Command::End {
        return command;
    }
    let tower = |state: &State| {
        let scores = rivals::scores(state, GOOD).into_iter().filter(|&(_, score)| score > CLEAR);
        scores
            .filter(|(c, _)| matches!(c, Command::Tower(_) | Command::High(_)))
            .max_by_key(|&(_, score)| score)
    };
    let learnt = || {
        let learn =
            legal(state).into_iter().filter(|c| matches!(c, Command::Learn(_, Skill::Tower | Skill::High)));
        let towers = learn.filter_map(|command| {
            let (next, _) = apply(state, command).expect("the command is legal");
            Some((command, tower(&next)?.1))
        });
        towers.max_by_key(|&(_, score)| score)
    };
    tower(state).or_else(learnt).map_or(Command::End, |(command, _)| command)
}

/// The good bot where ore or energy a turn wins: takes land, keeps few units, saves, and builds all that is missing
/// in one turn. None where land or time wins.
fn for_goal(state: &State) -> Option<Command> {
    let (build, skill): (fn(TileId) -> Command, Skill) = match state.goal {
        Goal::Land { .. } | Goal::Hold(_) => return None,
        Goal::Ore(_) => (Command::Drill, Skill::Drill),
        Goal::Energy(_) => (Command::Panels, Skill::Panels),
    };
    // The place for it that lies farthest from the others.
    let place = |state: &State| {
        let legal = legal(state);
        let places = (0..state.tiles.len()).filter(|&at| legal.contains(&build(at)));
        places.max_by_key(|&at| to_rival(state, at)).map(build)
    };
    let first = place(state);
    let (mut next, mut more) = (state.clone(), first);
    while let Some(command) = more {
        next = apply(&next, command).expect("the command is legal").0;
        if forecast(&next).wins {
            return first;
        }
        more = place(&next);
    }
    let moves = rivals::scores(state, GOOD).into_iter().filter(|(c, _)| matches!(c, Command::Move { .. }));
    if let Some((command, _)) = moves.filter(|&(_, score)| score > 0).max_by_key(|&(_, score)| score) {
        return Some(command);
    }
    // What is bought now has to live on what the land gives.
    let lives = |&command: &Command| {
        let events = forecast(&apply(state, command).expect("the command is legal").0).events;
        let energy = events.iter().map(|event| match event {
            Event::Income { change, .. } => change.energy,
            _ => 0,
        });
        energy.sum::<i32>() >= 0
    };
    let own = state.tiles.iter().filter_map(|tile| tile.unit).filter(|unit| unit.side == state.side).count();
    let legal = legal(state);
    let units = legal.iter().filter_map(|&command| match command {
        Command::Unit(at) | Command::Beyond { at, .. } => Some((to_rival(state, at), command)),
        _ => None,
    });
    let unit = units.min_by_key(|&(steps, _)| steps).map(|(_, command)| command).filter(lives);
    let command = unit
        .filter(|_| own < UNITS)
        .or_else(|| legal.iter().copied().find(|c| matches!(c, Command::Learn(_, what) if *what == skill)))
        .or_else(|| first.filter(lives));
    Some(command.unwrap_or(Command::End))
}

/// What somebody new does who wants nothing but a base: each unit becomes rank 2 as soon as it can be paid, all run
/// straight at the nearest one, and what is left buys more that run. So a newcomer won The field and The workshop in
/// five turns each, and so does this.
fn rush(state: &State) -> Command {
    let legal = legal(state);
    if let Some(learn) = legal.iter().find(|command| matches!(command, Command::Learn(_, Skill::Rank2))) {
        return *learn;
    }
    let theirs = |at: &TileId| {
        let tile = state.tiles[*at];
        tile.cover == Cover::Base && tile.side.is_some_and(|side| side != state.side)
    };
    let bases: Vec<TileId> = (0..state.tiles.len()).filter(theirs).collect();
    if bases.is_empty() {
        return look_for(state, false);
    }
    // Around what keeps rank 2 out. Is there no such way, straight on.
    let open = steps(state, &bases, |at| {
        state.tiles[at].side == Some(state.side)
            || needs(state, at, state.side).is_some_and(|rank| rank <= Rank::Two)
    });
    let straight = steps(state, &bases, |_| true);
    let far = |at: TileId| open[at].map_or((1, straight[at].unwrap_or(usize::MAX)), |steps| (0, steps));
    let own = |at: &TileId| state.tiles[*at].unit.filter(|unit| unit.side == state.side);
    let mut units: Vec<(TileId, Rank)> =
        (0..state.tiles.len()).filter_map(|at| Some((at, own(&at)?.rank))).collect();
    units.sort_by_key(|&(at, rank)| (Reverse(rank), far(at)));
    if let Some(&(at, _)) =
        units.iter().find(|&&(at, rank)| rank == Rank::One && legal.contains(&Command::Rank(at)))
    {
        return Command::Rank(at);
    }
    // The strongest first. Who cannot come nearer stays.
    for (from, _) in units {
        let to = reach(state, from).into_iter().min_by_key(|&to| far(to));
        if let Some(to) = to.filter(|&to| far(to) < far(from)) {
            return Command::Move { from, to };
        }
    }
    let dark = |state: &State| {
        forecast(state).events.iter().filter(|event| matches!(event, Event::Dark { .. })).count()
    };
    let feeds =
        |&command: &Command| dark(&apply(state, command).expect("the command is legal").0) <= dark(state);
    let new = legal.iter().copied().filter_map(|command| match command {
        Command::Unit(at) | Command::Beyond { at, .. } => Some((far(at), command)),
        _ => None,
    });
    new.min_by_key(|&(far, _)| far).map(|(_, command)| command).filter(feeds).unwrap_or(Command::End)
}

/// Steps over land from the nearest of these tiles, through what is open.
fn steps(state: &State, from: &[TileId], open: impl Fn(TileId) -> bool) -> Vec<Option<usize>> {
    let mut steps = vec![None; state.tiles.len()];
    from.iter().for_each(|&at| steps[at] = Some(0));
    let mut met = from.to_vec();
    let mut next = 0;
    while let Some(&at) = met.get(next) {
        next += 1;
        for &near in neighbours(state.n, at) {
            if steps[near].is_none() && state.tiles[near].land && open(near) {
                steps[near] = steps[at].map(|steps| steps + 1);
                met.push(near);
            }
        }
    }
    steps
}

/// Steps to the next tile of another side.
fn to_rival(state: &State, at: TileId) -> usize {
    let mut seen = vec![at];
    let (mut from, mut steps) = (0, 0);
    while from < seen.len() {
        for at in from..std::mem::replace(&mut from, seen.len()) {
            if state.tiles[seen[at]].side.is_some_and(|side| side != state.side) {
                return steps;
            }
            for &next in neighbours(state.n, seen[at]) {
                if !seen.contains(&next) {
                    seen.push(next);
                }
            }
        }
        steps += 1;
    }
    steps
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
    // It builds no towers.
    let land = ready.land.iter().filter(|at| of_base(state, **at).iter().any(|kind| !kind.is_empty()));
    let things: Vec<TileId> = ready.units.iter().chain(&ready.bases).chain(land).copied().collect();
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
    let realm = realm(state, base).expect("a base has a realm");
    let dark = |state: &State| {
        forecast(state).events.iter().filter(|event| matches!(event, Event::Dark { .. })).count()
    };
    let (dark_now, legal) = (dark(state), legal(state));
    let good = |command: &Command| dark(&apply(state, *command).expect("the command is legal").0) <= dark_now;
    let units = recruits(state, &realm, base).filter(|c| legal.contains(c)).filter(good).collect();
    let kind = |wish: fn(TileId) -> Command| {
        let kind: Vec<Command> =
            realm.tiles.iter().map(|&at| wish(at)).filter(|c| legal.contains(c)).collect();
        // Where in the realm a thing is bought changes nothing about its energy: one try is enough.
        if kind.first().is_some_and(good) { kind } else { Vec::new() }
    };
    vec![units, kind(Command::Panels), kind(Command::Drill)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use rules::read_levels;

    /// The small version of the table: who breaks a finished planet hears of it. How fair it is, is measured by
    /// hand. On the larger planets a match takes too long for more than one look at who does nothing.
    #[test]
    fn finished_planets_can_be_won_and_lost() {
        let until = Instant::now() + Duration::from_secs(6);
        let mut all_faults = Vec::new();
        for level in finished() {
            let mut rows = rows(galaxy_of(level), level.after.is_empty());
            rows.retain(|row| row.bot != Bot::Rush && (level.first.n < 5 || row.bot == Bot::Nobody));
            let all = measure(level, &rows, if level.first.n < 5 { 8 } else { 1 }, Some(until));
            for (row, played) in rows.iter().zip(&all).filter(|(_, played)| played.games > 0) {
                let faults = row.faults(played, played.chance(3.));
                all_faults.extend(
                    faults
                        .iter()
                        .map(|fault| format!("{}, {}, hard {}: {fault}", level.id, row.who, row.hard)),
                );
            }
            let (_, faults) = first_picture(level);
            all_faults.extend(faults.iter().map(|fault| format!("{}, first picture: {fault}", level.id)));
        }
        assert!(all_faults.is_empty(), "{all_faults:#?}");
    }

    /// The first two wins on planet 41, hard, took 14 and 47 turns. In the middle of 200 matches it is 15.
    #[test]
    fn one_long_win_of_few_is_no_fault() {
        let faults = |won: &[u32], slack| {
            let played = Played { games: won.len() as u32, won: won.to_vec(), ..Played::default() };
            let row = Row { who: "good", bot: Bot::Good, hard: true, skills: None, wins: 0..=100 };
            row.faults(&played, slack)
        };
        assert!(faults(&[14, 47], 87).is_empty());
        assert_eq!(faults(&[14, 47], 0), ["47 turns, 45 at most"]);
        assert_eq!(faults(&[46, 47, 50], 87), ["46 turns, 45 at most"]);
    }

    /// Two bases on a planet of 42 tiles, all of it land. What fails, for nobody and for the good bot.
    fn faults(more: &str) -> [Vec<String>; 2] {
        let text = format!(
            "level 1\nplanet 2\nland 0-41\nallow unit\nred 0-5\nblue 36-41\nbase 0 41
            red rank1 1\nblue rank1 36\n{more}"
        );
        let level = read_levels(&text).unwrap().remove(0);
        let rows = rows("flint", false);
        let all = measure(&level, &rows[..2], 8, None);
        [0, 1].map(|at| rows[at].faults(&all[at], 0))
    }

    #[test]
    fn a_planet_that_cannot_be_lost_fails() {
        let [nobody, _] = faults("goal land 60 turns 1\nrival blue still hostility 0");
        assert_eq!(nobody, ["100 % not lost by turn 40"]);
    }

    #[test]
    fn a_planet_that_cannot_be_won_fails() {
        let [nobody, good] =
            faults("goal ore 1000\nstock blue 90 90\nblue rank3 37-40\nrival blue greedy hostility 90");
        assert!(nobody.is_empty(), "{nobody:?}");
        assert_eq!(good, ["wins 60 % too few"]);
    }

    /// Blue is stronger: who does nothing does not last, who plays does.
    #[test]
    fn to_hold_out_is_measured_too() {
        let text = "level 1\nplanet 2\nland 0-41\nallow unit rank2\nred 0-9\nblue 36-41\nbase 0 41
            red rank1 1 6\nblue rank2 36 38\nstock red 9 20\nstock blue 12 20\ngoal hold 9
            wave 5 blue rank1 12 22\nrival blue greedy hostility 90";
        let level = read_levels(text).unwrap().remove(0);
        let played = measure(&level, &rows("flint", false)[..2], 8, None);
        assert_eq!(played[0].won.len(), 0, "{:?}", played[0]);
        assert!(played[1].won.len() > 2, "{:?}", played[1]);
        assert!(played[1].won.iter().all(|turns| *turns <= 10), "{:?}", played[1]);
    }

    /// Who does nothing but run wins where nothing stands in the way, and a tower beside the base is enough.
    #[test]
    fn a_rush_is_a_fault_where_it_is_the_quickest_way() {
        let faults = |more: &str| {
            let text = format!(
                "level 1\nplanet 2\nland 0-41\nallow unit\nskills rank2\nred 0-5\nblue 36-41\nbase 0 41
                red rank1 1\npar 15\ngoal land 100 turns 1\nrival blue still hostility 0\n{more}"
            );
            let level = read_levels(&text).unwrap().remove(0);
            let played = |bot| {
                let row = Row { who: "", bot, hard: false, skills: None, wins: 0..=100 };
                measure(&level, &[row], 4, None).remove(0)
            };
            rushed(&level, &played(Bot::Good), &played(Bot::Rush))
        };
        let quick = faults("");
        assert!(quick.iter().any(|fault| fault.ends_with("turns, 10 at least")), "{quick:?}");
        assert_eq!(faults("raid"), Vec::<String>::new());
        assert_eq!(faults("blue 33\ntower 33"), Vec::<String>::new());
    }

    /// Blue cannot be beaten there, only the goal wins.
    #[test]
    fn the_good_bot_plays_for_ore_and_energy() {
        for goal in ["ore 15", "energy 30"] {
            let text = format!(
                "level 1\nplanet 2\nland 0-41\nallow unit\nred 0-20\nblue 36-41\nbase 0 41
                red rank1 1\nblue rank3 37-40\nstock red 9 20\nstock blue 90 90\ngoal {goal}\nrival blue still hostility 0"
            );
            let level = read_levels(&text).unwrap().remove(0);
            let played = measure(&level, &rows("flint", false)[1..2], 8, None).remove(0);
            assert_eq!(played.won.len(), 8, "{goal}: {played:?}");
        }
    }
}
