//! The text the game keeps: the match, the planets won, what was heard, the settings.
//! A word at the start of each line, then values. `won` and `match` go on to a line with a dot:
//! without the dot they were cut off and do not count. A line nobody knows is passed over.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use planet::build::world::{Race, Races};
use rules::{Command, FREE, Free, Level, Skill, State, planets, systems};

use crate::match_::{Match, PLAYER, Terms, find, played};
use crate::score::Score;

pub struct Save {
    pub settings: Settings,
    /// What the ring has said already, by its word.
    pub heard: BTreeSet<String>,
    /// By `Level::id`: the best score, and the best one played hard.
    pub best: BTreeMap<u32, u32>,
    pub hard: BTreeMap<u32, u32>,
    /// By `Level::id`: the state of the best win. The levels of 1.1 stay in it, `has_won` knows their planets.
    pub won: BTreeMap<u32, State>,
    /// Skills that were found where another planet gives them now: nobody loses one when a gift moves.
    pub kept: BTreeSet<Skill>,
    /// The planets that wins have opened, until the map has shown them. Not in the text.
    pub opened: Vec<u32>,
    pub playing: Option<Match>,
    /// The planet that comes next in free play.
    pub free: Free,
}

/// What a win brought.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Win {
    pub score: Score,
    /// Only what was not there before.
    pub coins: u32,
    /// The word of what was found, if it is new: `Level::gives`.
    pub gives: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub sound: bool,
    /// None: as the system wants it.
    pub motion: Option<bool>,
    /// Speed of the rival, 1 to 3.
    pub rival: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self { sound: true, motion: None, rival: 1 }
    }
}

impl Default for Save {
    fn default() -> Self {
        let free = Free { size: 4, rivals: 1, sharp: 1, planet: 1 };
        Self {
            settings: Settings::default(),
            heard: BTreeSet::new(),
            best: BTreeMap::new(),
            hard: BTreeMap::new(),
            won: BTreeMap::new(),
            kept: BTreeSet::new(),
            opened: Vec::new(),
            playing: None,
            free,
        }
    }
}

impl Save {
    /// What cannot be read is left out, the rest is kept.
    pub fn read(text: &str, levels: &[Level]) -> Save {
        let mut save = Save::default();
        let mut open: Option<(&str, &str, Vec<&str>)> = None;
        let mut found = None;
        let mut old = true;
        for line in text.lines() {
            let (key, value) = line.split_once(' ').unwrap_or((line, ""));
            match (key, &mut open) {
                ("won" | "match", _) => open = Some((key, value, Vec::new())),
                (".", _) => {
                    if let Some((key, id, lines)) = open.take() {
                        save.close(key, id, &lines, levels, old);
                    }
                }
                (_, Some((_, _, lines))) => lines.push(line),
                ("rules", _) => old = false,
                ("sound", _) => save.settings.sound = value != "off",
                ("motion", _) => save.settings.motion = on(value),
                ("rival", _) => {
                    let speed = value.parse().ok().filter(|speed| (1..=3).contains(speed));
                    save.settings.rival = speed.unwrap_or(Settings::default().rival);
                }
                ("free", _) => {
                    let known = value.parse().ok().and_then(Free::of);
                    save.free = known.unwrap_or(save.free);
                }
                ("found", _) => found = Some(value),
                ("heard", _) => save.heard = value.split_whitespace().map(String::from).collect(),
                ("best", _) => save.best.extend(points(value)),
                ("hard", _) => save.hard.extend(points(value)),
                _ => {}
            }
        }
        save.kept = match found {
            Some(words) => words.split_whitespace().filter_map(|word| word.parse().ok()).collect(),
            // Without that line it is from the time when these two gave the other's skill.
            None => {
                let gave = [(31, Skill::Panels), (32, Skill::Rank2)];
                let won =
                    gave.iter().filter(|(id, _)| find(&[], *id).is_some_and(|planet| save.has_won(planet)));
                won.map(|(_, skill)| *skill).collect()
            }
        };
        save
    }

    fn close(&mut self, key: &str, head: &str, lines: &[&str], levels: &[Level], old: bool) {
        let Some((id, terms)) = terms(head) else { return };
        let level = find(levels, id).cloned();
        let Some(level) = level.or_else(|| Free::of(id).map(Free::level)) else { return };
        if key == "match" {
            let lines = if old && had_guard(id, lines) { &[] } else { lines };
            self.playing = replay(Match::with(&level, terms), lines);
        } else if let Ok(state) = lines.join("\n").replace(GUARD, "").parse() {
            self.won.insert(level.id, state);
        }
    }

    /// Whether this planet is won, by itself or as the level of 1.1 that had its place.
    pub fn has_won(&self, planet: &Level) -> bool {
        let has = |id: &u32| self.won.contains_key(id);
        self.has_played(planet) || has(&planet.id) || planet.was.as_ref().is_some_and(has)
    }

    /// Whether it was won in this game: who comes from 1.1 has not met what it teaches now.
    pub fn has_played(&self, planet: &Level) -> bool {
        [&self.best, &self.hard].iter().any(|list| list.contains_key(&planet.id))
    }

    /// The planet as the map shows it: as the best match left it, else as it begins.
    pub fn stands<'a>(&'a self, planet: &'a Level) -> &'a State {
        self.won.get(&planet.id).unwrap_or(&planet.first)
    }

    /// Whether this planet of the map can be played: its system is open, and the planet before it is won.
    pub fn is_open(&self, planet: &Level) -> bool {
        let won = |id: &u32| find(planets(), *id).is_some_and(|planet| self.has_won(planet));
        let wins = planets().iter().filter(|planet| self.has_won(planet)).count();
        let open = systems().iter().any(|system| {
            let place = system.planets.iter().position(|id| *id == planet.id);
            place.is_some_and(|at| system.needs <= wins && (at == 0 || won(&system.planets[at - 1])))
        });
        open || self.has_won(planet)
    }

    /// What the won planets gave, each by its word: skills, parts of free play, the end.
    pub fn given(&self) -> Vec<&'static str> {
        let won = planets().iter().filter(|planet| self.has_won(planet));
        won.filter_map(|planet| planet.gives.as_deref()).collect()
    }

    /// The skills among it, in the order of the tree.
    pub fn found(&self) -> Vec<Skill> {
        let given = self.given().into_iter().filter_map(|word| word.parse().ok());
        given.chain(self.kept.iter().copied()).collect::<BTreeSet<Skill>>().into_iter().collect()
    }

    /// Ends the match on this level, if the player has won it, and keeps all it brought.
    pub fn win(&mut self, level: &Level) -> Option<Win> {
        let game = self.playing.take_if(|game| game.winner() == Some(PLAYER))?;
        let (id, par) = (level.id, played(level, game.is_hard()).par);
        let score = Score::of(&game, par);
        if id >= FREE {
            return Some(Win { score, coins: 0, gives: None });
        }
        let open = |save: &Save| -> Vec<u32> {
            planets().iter().filter(|planet| save.is_open(planet)).map(|planet| planet.id).collect()
        };
        let (coins, given, before) = (self.coins(), self.given(), open(self));
        let best = self.best.get(&id).max(self.hard.get(&id));
        let better = match par {
            Some(_) => best.is_none_or(|best| score.points() > *best),
            // A level of 1.1: the quickest win.
            None => self.won.get(&id).is_none_or(|before| game.state().turn < before.turn),
        };
        if better {
            self.won.insert(id, game.state().clone());
        }
        if par.is_some() {
            let list = if game.is_hard() { &mut self.hard } else { &mut self.best };
            let kept = list.entry(id).or_default();
            *kept = score.points().max(*kept);
        }
        self.opened.extend(open(self).iter().filter(|id| !before.contains(id)));
        let gives = self.given().into_iter().find(|word| !given.contains(word));
        Some(Win { score, coins: self.coins() - coins, gives })
    }
}

/// A planet of the map and its score.
fn points(value: &str) -> Option<(u32, u32)> {
    let (id, points) = value.split_once(' ')?;
    let (id, points) = (id.parse().ok()?, points.parse().ok()?);
    (find(planets(), id).is_some() && (10..=100).contains(&points)).then_some((id, points))
}

/// A skill of the time before the line `rules`. No level has it any more.
const GUARD: &str = " guard";

/// Whether somebody had learnt it in this match, or may have: what rivals learn on a free planet is not in the text.
fn had_guard(id: u32, lines: &[&str]) -> bool {
    // There one side began with it.
    [23, 34, 35, 46].contains(&id) || Free::of(id).is_some() || lines.iter().any(|line| line.ends_with(GUARD))
}

/// What stands behind `match`: the number of the level, then how the match began.
fn terms(head: &str) -> Option<(u32, Terms)> {
    let head = head.replace(GUARD, "");
    let mut words = head.split(' ');
    let id = words.next()?.parse().ok()?;
    let mut terms = Terms::default();
    while let Some(word) = words.next() {
        match word {
            "hard" => terms.hard = true,
            "easier" => terms.easier = true,
            "races" => {
                for race in &mut terms.races {
                    *race = Race::named(words.next()?)?;
                }
            }
            "found" => terms.found = Some(words.by_ref().map(str::parse).collect::<Result<_, _>>().ok()?),
            _ => return None,
        }
    }
    Some((id, terms))
}

fn on(word: &str) -> Option<bool> {
    match word {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

fn replay(mut game: Match, lines: &[&str]) -> Option<Match> {
    for &line in lines {
        match line {
            // In 1.1 the last tile did not end the match.
            _ if game.state().winner.is_some() => break,
            // As in every save before `on` came: it wins where the goal is met.
            "end" if game.win().is_some() => {}
            "on" => drop(game.send(Command::End).ok()?),
            _ => drop(game.send(command(line)?).ok()?),
        }
    }
    Some(game)
}

fn command(line: &str) -> Option<Command> {
    let words: Vec<&str> = line.split(' ').collect();
    let at = |i: usize| words[i].parse().ok();
    Some(match words[..] {
        ["move", _, _] => Command::Move { from: at(1)?, to: at(2)? },
        ["unit", _] => Command::Unit(at(1)?),
        ["rank", _] => Command::Rank(at(1)?),
        ["panels", _] => Command::Panels(at(1)?),
        ["drill", _] => Command::Drill(at(1)?),
        ["tower", _] => Command::Tower(at(1)?),
        ["high", _] => Command::High(at(1)?),
        ["learn", _, skill] => Command::Learn(at(1)?, skill.parse().ok()?),
        ["again", _] => Command::Again(at(1)?),
        ["end"] => Command::End,
        _ => return None,
    })
}

impl fmt::Display for Save {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let word = |on| if on { "on" } else { "off" };
        writeln!(f, "sound {}", word(self.settings.sound))?;
        writeln!(f, "motion {}", self.settings.motion.map_or("system", word))?;
        writeln!(f, "rival {}", self.settings.rival)?;
        writeln!(f, "free {}", self.free.number())?;
        writeln!(f, "rules 2")?;
        if !self.heard.is_empty() {
            writeln!(f, "heard{}", self.heard.iter().map(|word| format!(" {word}")).collect::<String>())?;
        }
        let found = self.found();
        if !found.is_empty() {
            writeln!(f, "found{}", found.iter().map(|skill| format!(" {skill}")).collect::<String>())?;
        }
        for (key, list) in [("best", &self.best), ("hard", &self.hard)] {
            list.iter().try_for_each(|(planet, points)| writeln!(f, "{key} {planet} {points}"))?;
        }
        for (level, state) in &self.won {
            writeln!(f, "won {level}\n{state}.")?;
        }
        let Some(game) = &self.playing else { return Ok(()) };
        let Terms { hard, easier, found, races } = game.terms();
        write!(f, "match {}", game.level())?;
        write!(f, "{}{}", if *hard { " hard" } else { "" }, if *easier { " easier" } else { "" })?;
        // Without it all are basalt, as in a save from before there were races.
        if *races != Races::default() {
            write!(f, " races{}", races.map(|race| format!(" {}", race.name())).concat())?;
        }
        if let Some(found) = found {
            write!(f, " found{}", found.iter().map(|skill| format!(" {skill}")).collect::<String>())?;
        }
        writeln!(f)?;
        for (i, command) in game.kept().iter().enumerate() {
            match command {
                Command::Move { from, to } => writeln!(f, "move {from} {to}")?,
                Command::Unit(at) => writeln!(f, "unit {at}")?,
                Command::Rank(at) => writeln!(f, "rank {at}")?,
                Command::Panels(at) => writeln!(f, "panels {at}")?,
                Command::Drill(at) => writeln!(f, "drill {at}")?,
                Command::Tower(at) => writeln!(f, "tower {at}")?,
                Command::High(at) => writeln!(f, "high {at}")?,
                Command::Learn(at, skill) => writeln!(f, "learn {at} {skill}")?,
                Command::Again(at) => writeln!(f, "again {at}")?,
                Command::End => writeln!(f, "{}", if game.has_passed(i) { "on" } else { "end" })?,
            }
        }
        writeln!(f, ".")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::match_::begin;
    use crate::place::Shared;
    use rules::{Side, campaign, read_levels};

    const LEVEL: &str = "level 18 Tree
        planet 2
        allow unit
        skills rank2 rank3 panels crossing again
        learnt red panels crossing again
        goal land 100 turns 3
        stock red 9 9
        rival blue random hostility 0
        land 0-20
        red 0-3
        blue 15-18
        base 2 16
        red rank1 1";

    #[test]
    fn a_skill_is_undone_and_saved() {
        let levels = read_levels(LEVEL).unwrap();
        let mut game = Match::start(&levels[0]);
        let first = game.state().clone();
        game.send(Command::Learn(2, Skill::Rank2)).unwrap();
        assert_eq!(game.state().stores[&2].ore, 2);
        assert!(game.undo());
        assert_eq!(game.state(), &first);

        let go_on = |game: &mut Match| {
            for command in [Command::Rank(0), Command::End, Command::Unit(3), Command::End] {
                game.send(command).unwrap();
                while game.rival().is_some() {}
            }
        };
        for command in [Command::Learn(2, Skill::Rank2), Command::Move { from: 1, to: 0 }, Command::Again(0)]
        {
            game.send(command).unwrap();
        }
        let mut save = Save { playing: Some(game), ..Save::default() };
        let mut again = Save::read(&save.to_string(), &levels).playing.unwrap();
        let game = save.playing.as_mut().unwrap();
        assert_eq!(again.state(), game.state());
        go_on(&mut again);
        go_on(game);
        assert_eq!(again.state(), game.state());
        assert!(game.state().learnt[0].contains(&Skill::Rank2));
    }

    #[test]
    fn a_hard_match_stays_the_same_when_more_is_found() {
        let mut shared =
            Shared::new(Some("best 31 100\nbest 32 90\nbest 33 80\nbest 34 70\nheard claim ore\n"));
        assert!(begin(&mut shared, 34, true, true));
        let planet = find(&[], 34).unwrap();
        let hard = planet.hard.as_ref().unwrap();
        let game = shared.save.playing.as_mut().unwrap();
        let mut first = hard.first.clone();
        first.own_skills[0] = Some(vec![Skill::Rank2, Skill::Panels, Skill::Drill]);
        let base = *first.stores.keys().find(|base| first.tiles[**base].side == Some(Side::Red)).unwrap();
        first.stores.get_mut(&base).unwrap().ore += 5;
        assert_eq!(game.state(), &first);
        for command in [Command::Learn(base, Skill::Panels), Command::End] {
            game.send(command).unwrap();
        }
        while game.rival().is_some() {}

        shared.save.best.insert(35, 60);
        let text = shared.save.to_string();
        assert!(text.contains("\nmatch 34 hard easier found rank2 panels drill\n"), "{text}");
        let mut read = Save::read(&text, &[]);
        assert_eq!(read.to_string(), text);
        assert!(read.found().contains(&Skill::Rank3) && read.heard.contains("ore"));
        let [there, game] = [&mut read, &mut shared.save].map(|save| save.playing.as_mut().unwrap());
        for _ in 0..2 {
            assert_eq!((there.state(), there.tally()), (game.state(), game.tally()));
            for game in [&mut *there, &mut *game] {
                game.send(Command::End).unwrap();
                while game.rival().is_some() {}
            }
        }
        there.again(planet);
        assert_eq!(there.state(), &first);
    }

    #[test]
    fn a_kept_match_keeps_its_races() {
        let level = Free { size: 5, rivals: 3, sharp: 1, planet: 471 }.level();
        let save = Save { playing: Some(Match::start(&level)), ..Save::default() };
        let races = |text: &str| Save::read(text, &[]).playing.unwrap().races();
        let text = save.to_string();
        assert_eq!(races(&text), crate::free::races(&level));
        assert_ne!(races(&text), Races::default());
        assert_eq!(
            races(&format!("match {} hard found rank2\n.\n", level.id)),
            Races::default(),
            "from before"
        );
    }

    #[test]
    fn a_match_with_guard_begins_anew() {
        let kept = |head: &str, lines: &str| {
            let save = Save::read(&format!("best 31 90\n{head}\n{lines}end\n.\n"), &[]);
            assert_eq!(save.best[&31], 90);
            save.playing.unwrap().kept().len()
        };
        let red = "match 36 found rank2 guard panels";
        assert_eq!(kept(red, ""), 1, "nobody has learnt it");
        assert_eq!(kept(red, "learn 0 guard\n"), 0, "learnt by red");
        assert_eq!(kept("match 34 found rank2", ""), 0, "blue began with it");
        assert_eq!(kept("rules 2\nmatch 34 found rank2", ""), 1, "a match of today");
        assert_eq!(kept("match 4110001", ""), 0, "a rival may have learnt it");
    }

    #[test]
    fn nothing_is_won_twice() {
        let mut save = Save::default();
        let win = |save: &mut Save, planet: &Level, hard: bool, lost: u32| {
            let mut planet = planet.clone();
            let level = if hard { planet.hard.as_mut().unwrap() } else { &mut planet };
            level.first.winner = Some(PLAYER);
            level.first.lost[0] = lost;
            save.playing = Some(Match::with(&planet, Terms { hard, ..Terms::default() }));
            save.win(&planet).unwrap()
        };
        let mut gifts = Vec::new();
        for planet in planets() {
            assert!(save.is_open(planet), "{} is open in its turn", planet.title);
            let win = win(&mut save, planet, false, 2);
            assert_eq!((win.score.points(), win.coins), (94, planet.coins));
            gifts.extend(win.gives);
        }
        assert_eq!((gifts.len(), save.coins()), (15, 21));
        save.opened.sort_unstable();
        assert!(save.opened.iter().copied().eq(32..=46), "each opened once: {:?}", save.opened);
        for (hard, lost, coins) in [(true, 3, 1), (true, 0, 0), (false, 1, 0), (false, 9, 0)] {
            for planet in planets() {
                let win = win(&mut save, planet, hard, lost);
                assert_eq!((win.coins, win.gives), (coins, None));
            }
        }
        let read = Save::read(&save.to_string(), &[]);
        assert_eq!(read.coins(), 37);
        for planet in planets() {
            assert_eq!((read.best[&planet.id], read.hard[&planet.id]), (97, 100));
            assert_eq!(read.stands(planet).lost[0], 0, "as the best match left it");
        }
    }

    #[test]
    fn nobody_loses_a_skill_whose_planet_gives_another_now() {
        use Skill::{Panels, Rank2};
        let found = |text: &str| Save::read(text, &campaign()).found();
        let state = &planets()[0].first;
        for won in ["best 31 90\n", "hard 31 90\n", &format!("won 1\n{state}.\n")] {
            assert_eq!(found(won), [Rank2, Panels], "{won}");
            assert_eq!(found(&Save::read(won, &campaign()).to_string()), [Rank2, Panels], "kept: {won}");
        }
        assert_eq!(found("best 31 90\nbest 32 90\n"), [Rank2, Panels]);
        assert_eq!(found(""), []);
        let new = Save { best: [(31, 90)].into(), ..Save::default() };
        assert_eq!(found(&new.to_string()), [Rank2], "who begins now finds the panels on Garni");
    }

    #[test]
    fn four_systems_open_after_the_first() {
        let open = |text: &str| -> Vec<u32> {
            let save = Save::read(text, &[]);
            planets().iter().filter(|planet| save.is_open(planet)).map(|planet| planet.id).collect()
        };
        assert_eq!(open(""), [31]);
        assert_eq!(open("best 31 90\n"), [31, 32]);
        assert_eq!(open("best 31 90\nbest 32 90\nbest 33 90\n"), [31, 32, 33, 34, 36, 38, 40]);
        assert_eq!(open("best 31 9\nbest 99 90\nbest\nbest 31\n"), [31], "no such score, no such planet");
    }
}
