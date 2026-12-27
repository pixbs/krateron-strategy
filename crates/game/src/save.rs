//! The text the game keeps: the match, the levels won, the settings.
//! A word at the start of each line, then values. `won` and `match` go on to a line with a dot:
//! without the dot they were cut off and do not count. A line nobody knows is passed over.

use std::collections::BTreeMap;
use std::fmt;

use rules::{Command, Free, Level, State};

use crate::match_::{Match, find};

pub struct Save {
    pub settings: Settings,
    /// By `Level::id`: the state it was won with.
    pub won: BTreeMap<u32, State>,
    pub playing: Option<Match>,
    /// The planet that comes next in free play.
    pub free: Free,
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
        Self { settings: Settings::default(), won: BTreeMap::new(), playing: None, free }
    }
}

impl Save {
    /// What cannot be read is left out, the rest is kept.
    pub fn read(text: &str, levels: &[Level]) -> Save {
        let mut save = Save::default();
        let mut open: Option<(&str, &str, Vec<&str>)> = None;
        for line in text.lines() {
            let (key, value) = line.split_once(' ').unwrap_or((line, ""));
            match (key, &mut open) {
                ("won" | "match", _) => open = Some((key, value, Vec::new())),
                (".", _) => {
                    if let Some((key, id, lines)) = open.take() {
                        save.close(key, id, &lines, levels);
                    }
                }
                (_, Some((_, _, lines))) => lines.push(line),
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
                _ => {}
            }
        }
        save
    }

    fn close(&mut self, key: &str, id: &str, lines: &[&str], levels: &[Level]) {
        let (id, easier) = id.strip_suffix(" easier").map_or((id, false), |id| (id, true));
        let Ok(id) = id.parse() else { return };
        let level = find(levels, id).cloned();
        let Some(level) = level.or_else(|| Free::of(id).map(Free::level)) else { return };
        if key == "match" {
            let game = if easier { Match::easier(&level) } else { Match::start(&level) };
            self.playing = replay(game, lines);
        } else if let Ok(state) = lines.join("\n").parse() {
            self.won.insert(level.id, state);
        }
    }
}

fn on(word: &str) -> Option<bool> {
    match word {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

fn replay(mut game: Match, lines: &[&str]) -> Option<Match> {
    for line in lines {
        game.send(command(line)?).ok()?;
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
        for (level, state) in &self.won {
            writeln!(f, "won {level}\n{state}.")?;
        }
        let Some(game) = &self.playing else { return Ok(()) };
        writeln!(f, "match {}{}", game.level(), if game.is_easier() { " easier" } else { "" })?;
        for command in game.kept() {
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
                Command::End => writeln!(f, "end")?,
            }
        }
        writeln!(f, ".")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rules::{Skill, read_levels};

    const LEVEL: &str = "level 18 Tree
        planet 2
        allow unit
        skills rank2 guard panels crossing again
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
}
