//! What was achieved. Most of it is counted from the save, the rest is noted there when a turn or a match ends. The
//! shell gets it as text for the stores, in the game nothing of it is seen.

use std::fmt::Write;

use rules::{Command, Cover, Event, Free, State, apply, galaxies, is_whole, planets};

use crate::match_::{Match, PLAYER};
use crate::save::Save;

/// For the stores too. A line for each: its id, its points, and its steps if it takes more than one.
const LIST: &str = include_str!("../achievements.txt");

/// What the turns that are over have brought, until the save notes it.
#[derive(Debug, Default)]
pub(crate) struct Feats {
    pub done: Vec<&'static str>,
    pub spires: u32,
}

impl Feats {
    /// Each command of a turn, with the state before it: they are carried out once more, so nothing counts that was
    /// taken back.
    pub fn add<'a>(&mut self, turn: impl Iterator<Item = (&'a State, Command)>) {
        let mut taken = 0;
        for (before, command) in turn {
            let Ok((_, events)) = apply(before, command) else { continue };
            let mut cut = 0;
            for event in events {
                match event {
                    Event::Taken { by: PLAYER, .. } => taken += 1,
                    Event::Fell { units, side, .. } if side != PLAYER => cut += units.len(),
                    Event::BaseTaken { by: PLAYER, .. } => self.done.push("base"),
                    Event::Cleared { cover: Cover::Spires, .. } => self.spires += 1,
                    _ => {}
                }
            }
            taken += cut;
            self.done.extend((cut >= 2).then_some("cut"));
            self.done.extend(matches!(command, Command::Learn(..)).then_some("skill"));
        }
        self.done.extend((taken >= 3).then_some("three"));
    }
}

impl Save {
    /// Keeps what the turns of the match have brought since the last time.
    pub(crate) fn note(&mut self) {
        let Some(game) = &mut self.playing else { return };
        let Feats { done, spires } = std::mem::take(&mut game.feats);
        self.done.extend(done.into_iter().map(String::from));
        if spires > 0 {
            *self.counts.entry("spires".into()).or_default() += spires;
        }
    }

    /// The same for a match that the player has won.
    pub(crate) fn note_win(&mut self, game: &Match) {
        let free = Free::of(game.level());
        let done = [
            ("whole", game.state().lost[PLAYER as usize] == 0),
            ("land", is_whole(game.state())),
            ("late", game.was_late()),
            ("moved", game.tally().bases > 0),
            ("rivals3", free.is_some_and(|free| free.rivals == 3)),
            ("sharp3", free.is_some_and(|free| free.sharp == 3)),
        ];
        self.done.extend(done.iter().filter(|(_, is_done)| *is_done).map(|(id, _)| String::from(*id)));
        if free.is_some() {
            *self.counts.entry("free".into()).or_default() += 1;
        }
    }

    /// All that was achieved, one a line with how far it is, then `score`: the best scores of the map, normal and hard,
    /// added. Nothing for what has not begun.
    pub(crate) fn achieved(&self) -> String {
        let mut text = String::new();
        for line in LIST.lines().filter(|line| !line.starts_with('#')) {
            let mut words = line.split(' ');
            let id = words.next().unwrap_or_default();
            let steps = words.nth(2).and_then(|steps| steps.parse().ok()).unwrap_or(1);
            let far = self.far(id).min(steps);
            if far > 0 {
                let _ = writeln!(text, "{id} {far}");
            }
        }
        let best =
            planets().iter().flat_map(|planet| [&self.best, &self.hard].map(|list| list.get(&planet.id)));
        let score: u32 = best.flatten().sum();
        if score > 0 {
            let _ = writeln!(text, "score {score}");
        }
        text
    }

    /// How far one is, over its steps too.
    fn far(&self, id: &str) -> u32 {
        let won = |is: &dyn Fn(u32) -> bool| planets().iter().filter(|planet| is(planet.id)).count() as u32;
        let counted = |what: &str| self.counts.get(what).copied().unwrap_or(0);
        match id {
            "first" | "planets21" => won(&|planet| self.has_won_number(planet)),
            "hard1" | "hard10" | "hard21" => won(&|planet| self.hard.contains_key(&planet)),
            "full1" | "full10" => {
                won(&|planet| self.best.get(&planet).max(self.hard.get(&planet)) == Some(&100))
            }
            "coins30" => self.coins(),
            "skills8" => self.found().len() as u32,
            "look" => self.bought.len() as u32,
            "spires50" => counted("spires"),
            "free1" | "free10" => counted("free"),
            _ => match galaxies().iter().find(|galaxy| galaxy.id == id) {
                Some(galaxy) => u32::from(self.has_won_number(galaxy.last())),
                None => u32::from(self.done.contains(id)),
            },
        }
    }
}
