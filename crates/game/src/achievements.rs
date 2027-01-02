//! What was achieved. Most of it is counted from the save, the rest is noted there when a turn or a match ends. The
//! shell gets it as text for the stores, in the game nothing of it is seen.

use std::fmt::Write;

use rules::{Command, Cover, Event, FREE, Free, Goal, Level, State, apply, galaxies, is_whole, planets, sky};

use crate::match_::{Match, PLAYER, Seat, played};
use crate::save::Save;

/// For the stores too. A line for each: its id, its points, and its steps if it takes more than one.
const LIST: &str = include_str!("../achievements.txt");

/// What the turns that are over have brought, until the save notes it.
#[derive(Debug, Default)]
pub(crate) struct Feats {
    pub done: Vec<&'static str>,
    pub spires: u32,
    /// Favours that the match has done by the end of this turn, by their ids.
    pub favours: Vec<&'static str>,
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
        let Feats { done, spires, favours } = std::mem::take(&mut game.feats);
        self.do_favours(&favours);
        self.done.extend(done.into_iter().map(String::from));
        if spires > 0 {
            *self.counts.entry("spires".into()).or_default() += spires;
        }
    }

    /// The same for a match that the player has won.
    pub(crate) fn note_win(&mut self, game: &Match, level: &Level) {
        let free = Free::of(game.level());
        let first = &played(level, game.is_hard()).first;
        // Where each has a level of its own, all of them.
        let sharpest =
            |seats: [Seat; 3]| seats.iter().all(|seat| matches!(seat, Seat::Nobody | Seat::Rival(3)));
        let is_sharp = game.terms().seats.map_or(free.is_some_and(|free| free.sharp == 3), sharpest);
        let done = [
            ("whole", game.state().lost[PLAYER as usize] == 0),
            ("land", is_whole(game.state())),
            ("late", game.was_late()),
            ("moved", game.tally().bases > 0),
            ("hold", matches!(game.terms().goal.unwrap_or(first.goal), Goal::Hold(_))),
            ("fog", game.terms().fog || first.fog.is_some()),
            ("rivals3", free.is_some_and(|free| free.rivals == 3)),
            ("sharp3", free.is_some() && is_sharp),
        ];
        self.done.extend(done.iter().filter(|(_, is_done)| *is_done).map(|(id, _)| String::from(*id)));
        if game.level() >= FREE {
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
            "first" | "planets21" | "planets50" | "planets100" => {
                // Of a galaxy of the open sky that is complete only its number is kept.
                let of_sky = sky::Place::all(self.sky).filter(|place| self.has_points(place.id())).count();
                let complete = self.sky * sky::SYSTEMS * sky::PLANETS;
                won(&|planet| self.has_won_number(planet)) + complete + of_sky as u32
            }
            "hard1" | "hard10" | "hard21" => won(&|planet| self.hard.contains_key(&planet)),
            "full1" | "full10" => {
                won(&|planet| self.best.get(&planet).max(self.hard.get(&planet)) == Some(&100))
            }
            "coins30" => self.coins(),
            "skills8" => self.found().len() as u32,
            "look" => self.bought.len() as u32,
            "favour" => self.favour_coins(),
            "spires50" => counted("spires"),
            "free1" | "free10" => counted("free"),
            "week1" | "week5" => self.weeks.values().filter(|best| **best > 0).count() as u32,
            _ => match galaxies().iter().find(|galaxy| galaxy.id == id) {
                Some(galaxy) => u32::from(self.has_won_number(galaxy.last())),
                None => u32::from(self.done.contains(id)),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use rules::{Galaxy, Level, Skill, read_levels};

    use super::*;
    use crate::match_::{LAND, Terms};
    use crate::place::Shared;
    use crate::{Game, Input, words::word};

    /// Red takes the tile between the base of blue and two of his units, one of which can stand where it may found a
    /// base. Beside it one more unit of blue, and spires.
    const LEVEL: &str = "level 900
        planet 2
        sides red blue
        spread 0
        skills rank2 rank3 panels crossing again drill
        goal land 100 turns 3
        stock red 99 99
        stock blue 99 99
        land 0 2-6 8 12-15 20-24
        red 0 3 5 12 15
        blue 2 4 8 20-21
        base 12 20
        red rank3 3 5 15
        blue rank1 2 8 21
        spires 6 22 24";
    const CUT: Command = Command::Move { from: 3, to: 4 };
    const TAKE: Command = Command::Move { from: 5, to: 21 };
    const CLEAR: Command = Command::Move { from: 15, to: 22 };
    const LEARN: Command = Command::Learn(12, Skill::Rank2);

    fn level(text: &str) -> Level {
        read_levels(text).unwrap().remove(0)
    }

    fn read(text: &str) -> Save {
        Save::read(&format!("map 2\n{text}"), &[level(LEVEL)])
    }

    /// How far it is.
    fn far(save: &Save, id: &str) -> u32 {
        let text = save.achieved();
        let line = text.lines().find_map(|line| line.strip_prefix(&format!("{id} ")));
        line.map_or(0, |far| far.parse().unwrap())
    }

    fn game(save: &mut Save) -> &mut Match {
        save.playing.as_mut().unwrap()
    }

    fn send(save: &mut Save, commands: &[Command]) {
        for command in commands {
            game(save).send(*command).unwrap();
        }
        save.note();
    }

    fn begin(level: &Level) -> Save {
        Save { playing: Some(Match::start(level)), ..Save::default() }
    }

    /// The turns of both, the first with these commands.
    fn round(level: &Level, commands: &[Command]) -> Save {
        let mut save = begin(level);
        send(&mut save, commands);
        send(&mut save, &[Command::End]);
        send(&mut save, &[Command::End]);
        save
    }

    /// The player has won it, with so many units lost.
    fn won(mut save: Save, level: &Level, lost: u32) -> Save {
        let mut level = level.clone();
        level.first.winner = Some(PLAYER);
        level.first.lost[PLAYER as usize] = lost;
        save.playing = Some(Match::with(&level, Terms::default()));
        save.win(&level).unwrap();
        save
    }

    /// So many planets of the map, each with this line.
    fn all(key: &str, count: usize, points: u32) -> String {
        planets().iter().take(count).map(|planet| format!("{key} {} {points}\n", planet.id)).collect()
    }

    #[test]
    fn the_save_tells_what_it_has_earned() {
        let found = "found rank2 rank3 panels crossing again drill harvest";
        for (id, just_not, just) in [
            ("first", String::new(), all("best", 1, 10)),
            ("planets21", all("best", 20, 90), all("best", 21, 90)),
            ("hard1", all("best", 1, 90), all("hard", 1, 90)),
            ("hard10", all("hard", 9, 90), all("hard", 10, 90)),
            ("hard21", all("hard", 20, 90), all("hard", 21, 90)),
            ("full1", all("best", 1, 99), all("hard", 1, 100)),
            ("full10", all("best", 9, 100) + &all("hard", 9, 100), all("best", 10, 100)),
            ("coins30", all("best", 21, 90) + &all("hard", 4, 90), all("best", 21, 90) + &all("hard", 5, 90)),
            ("skills8", format!("{found}\n"), format!("{found} deep\n")),
            ("look", all("best", 21, 90), "bought keep-units 6\n".into()),
            ("favour", "favour whole 0\n".into(), "favour whole done\n".into()),
        ] {
            let steps = LIST.lines().find_map(|line| line.strip_prefix(&format!("{id} "))).unwrap();
            let steps = steps.split_once("steps ").map_or(1, |(_, steps)| steps.parse().unwrap());
            assert_eq!([far(&read(&just_not), id), far(&read(&just), id)], [steps - 1, steps], "{id}");
        }
        let rich = all("best", 21, 90) + &all("hard", 5, 90);
        assert_eq!(far(&read(&(rich + "bought keep-units 6\n")), "coins30"), 30, "what was spent counts too");
        let has_one = |galaxy: &&Galaxy| LIST.contains(&format!("\n{} ", galaxy.id));
        for galaxy in galaxies().iter().filter(has_one) {
            let last = galaxy.last();
            let others: String = planets()
                .iter()
                .filter(|planet| planet.id != last)
                .map(|p| format!("best {} 90\n", p.id))
                .collect();
            let save = |text: &str| far(&read(text), &galaxy.id);
            assert_eq!([save(&others), save(&format!("best {last} 10\n"))], [0, 1], "{}", galaxy.id);
        }
        assert_eq!(far(&read("best 31 90\nhard 31 80\nbest 32 70\n"), "score"), 240);
    }

    #[test]
    fn the_hundredth_planet_is_one_of_the_open_sky() {
        let by_hand = planets().len() as u32;
        let mut save = read(&all("best", planets().len(), 90));
        save.reach();
        for (before, place) in (by_hand..).zip(sky::Place::all(0)) {
            assert_eq!(far(&save, "planets100"), before.min(100), "{place:?}");
            save = Save::read(&won(save, &place.level(), 0).to_string(), &[]);
            save.reach();
        }
        assert_eq!(far(&save, "planets100"), 100);
        assert_eq!(
            (save.sky, save.far("planets100")),
            (1, by_hand + 12),
            "of a complete one only its number is kept"
        );
    }

    #[test]
    fn an_old_save_tells_all_it_has_and_a_first_start_nothing() {
        let old = Some(include_str!("../tests/saves/1.1-free.txt"));
        let mut game = Game::new(old);
        let told = game.frame(0.1).achieved.unwrap();
        assert_eq!(
            told,
            "first 1\ntuff 1\namber 1\nflint 1\ngranite 1\nplanets21 15\nplanets50 15\nplanets100 15\ncoins30 19\nskills8 8\n"
        );
        assert_eq!(game.frame(0.1).achieved, None, "once");
        assert_eq!(Game::new(None).frame(0.1).achieved, None);
    }

    #[test]
    fn a_turn_brings_what_was_done_in_it() {
        let level = level(LEVEL);
        let done = |commands: &[Command]| round(&level, commands).done.into_iter().collect::<Vec<_>>();
        assert_eq!(done(&[]), [""; 0]);
        assert_eq!(done(&[LEARN]), ["skill"]);
        assert_eq!(done(&[TAKE]), [""; 0], "one unit");
        assert_eq!(done(&[CUT]), ["cut"], "two units");
        assert_eq!(done(&[CUT, TAKE]), ["cut", "three"]);
        let one = LEVEL.replace("rank1 2 8 21", "rank1 2 21").replace("blue 2 4 8", "blue 2 4");
        let one = read_levels(&one).unwrap().remove(0);
        let save = round(&one, &[CUT]);
        assert!(save.done.is_empty(), "one unit was cut off: {:?}", save.done);

        let near = LEVEL.replace("rank1 2 8 21", "rank1 2 8").replace("base 12 20", "base 12 21");
        let near = read_levels(&near).unwrap().remove(0);
        assert!(round(&near, &[TAKE]).done.contains("base"));
        assert!(!round(&near, &[CUT]).done.contains("base"));
    }

    #[test]
    fn five_skills_are_learnt_in_one_match() {
        use Skill::{Again, Crossing, Drill, Panels, Rank2, Rank3};
        let learn =
            |skills: &[Skill]| skills.iter().map(|skill| Command::Learn(12, *skill)).collect::<Vec<_>>();
        let five = learn(&[Rank2, Rank3, Panels, Crossing, Again]);
        assert_eq!(far(&round(&level(LEVEL), &five[..4]), "learn5"), 0);
        assert_eq!(far(&round(&level(LEVEL), &five), "learn5"), 1);
        let knew = level(&format!("{LEVEL}\nlearnt red rank2"));
        assert_eq!(far(&round(&knew, &five[1..]), "learn5"), 0, "one was there from the start");
        assert_eq!(far(&round(&knew, &[&five[1..], &learn(&[Drill])].concat()), "learn5"), 1);
    }

    #[test]
    fn spires_are_counted_over_all_matches() {
        for (before, after) in [(48, 49), (49, 50), (70, 50)] {
            let mut save = round(&level(LEVEL), &[]);
            save.counts.insert("spires".into(), before);
            send(&mut save, &[CLEAR, Command::End]);
            assert_eq!(far(&save, "spires50"), after);
        }
    }

    #[test]
    fn a_win_brings_how_it_was_won() {
        let level = level(LEVEL);
        assert_eq!(far(&won(Save::default(), &level, 0), "whole"), 1);
        assert_eq!(far(&won(Save::default(), &level, 1), "whole"), 0);

        // The last tile of blue, or one before it.
        let text = "level 1
            planet 2
            sides red blue
            spread 0
            goal land 50 turns 1
            stock red 99 99
            land 0-4
            red 0 1 3
            blue 4
            base 0 4
            red rank3 1 3";
        for (land, whole) in [("land 0-4", 0), ("land 0 1 3 4", 1)] {
            let level = read_levels(&text.replace("land 0-4", land)).unwrap().remove(0);
            let mut save = begin(&level);
            send(&mut save, &[Command::Move { from: 3, to: 4 }]);
            if whole == 0 {
                game(&mut save).win().unwrap();
            }
            save.win(&level).unwrap();
            assert_eq!(
                [far(&save, "land"), far(&save, "base")],
                [whole, 1],
                "without the end of the turn too"
            );
        }
    }

    #[test]
    fn a_win_tells_what_the_planet_asked_for() {
        let of = |text: &str| {
            let save = won(Save::default(), &level(text), 0);
            ["hold", "fog"].map(|id| far(&save, id))
        };
        assert_eq!(of(LEVEL), [0, 0]);
        assert_eq!(of(&LEVEL.replace("land 100 turns 3", "hold 4")), [1, 0]);
        assert_eq!(of(&format!("{LEVEL}\nfog")), [0, 1]);
        // In free play the table asks for it.
        let free = Free { size: 4, rivals: 1, sharp: 1, planet: 1 }.level();
        for (goal, fog, done) in
            [(LAND, false, [0, 0]), (LAND, true, [0, 1]), (Goal::Hold(20), false, [1, 0])]
        {
            let (goal, mut save) = (Some(goal), Save::default());
            save.note_win(&Match::with(&free, Terms { goal, fog, ..Terms::default() }), &free);
            assert_eq!(["hold", "fog"].map(|id| far(&save, id)), done);
        }
    }

    #[test]
    fn a_win_counts_more_after_it_was_nearly_lost() {
        let win = |text: &str, theirs: Option<Command>, own: Option<Command>| {
            let level = level(text);
            let mut save = begin(&level);
            send(&mut save, &[Command::End]);
            send(&mut save, &[theirs, Some(Command::End), own].into_iter().flatten().collect::<Vec<_>>());
            if game(&mut save).answers().forecast.wins {
                game(&mut save).win().unwrap();
            } else {
                send(&mut save, &[Command::End, Command::End]);
                game(&mut save).win().unwrap();
            }
            assert_eq!([far(&save, "late"), far(&save, "moved")], [0, 0], "not before it is won");
            save.win(&level).unwrap();
            [far(&save, "late"), far(&save, "moved")]
        };
        // Blue has three of five tiles, or two.
        let late = "level 1
            planet 2
            sides red blue
            spread 0
            goal land 60 turns 2
            stock red 99 99
            land 0 1 3-5
            red 0 3
            blue 1 4 5
            base 0 4
            red rank3 3";
        let take = Some(Command::Move { from: 3, to: 5 });
        assert_eq!(win(late, None, take), [1, 0]);
        assert_eq!(
            win(&late.replace("red 0 3", "red 0 1 3").replace("blue 1 4", "blue 4"), None, take),
            [0, 0]
        );

        // Blue takes the base, or a tile beside it.
        let moved = "level 1
            planet 2
            sides red blue
            spread 0
            goal land 50 turns 1
            stock blue 99 99
            land 0-6 15 22 24
            red 0-6
            blue 15 22 24
            base 3 22
            blue rank3 15";
        for (to, was_moved) in [(3, 1), (5, 0)] {
            assert_eq!(win(moved, Some(Command::Move { from: 15, to }), None), [0, was_moved]);
        }
    }

    #[test]
    fn free_play_counts_its_wins() {
        let free = |rivals, sharp| Free { size: 5, rivals, sharp, planet: 7 }.level();
        let ids = ["free1", "free10", "rivals3", "sharp3"];
        let of = |save: &Save| ids.map(|id| far(save, id));
        let mut save = won(Save::default(), &planets()[0], 0);
        assert_eq!(of(&save), [0; 4], "a planet of the map");
        save = won(save, &free(2, 2), 0);
        assert_eq!(of(&save), [1, 1, 0, 0]);
        assert_eq!(of(&won(Save::default(), &free(3, 1), 0)), [1, 1, 1, 0]);
        assert_eq!(of(&won(Save::default(), &free(1, 3), 0)), [1, 1, 0, 1]);
        save.counts.insert("free".into(), 8);
        save = won(save, &free(1, 1), 0);
        assert_eq!(far(&save, "free10"), 9);
        assert_eq!(far(&won(save, &free(1, 1), 0), "free10"), 10);
    }

    #[test]
    fn what_was_taken_back_was_not_achieved() {
        let mut save = begin(&level(LEVEL));
        let turn = [LEARN, CUT, TAKE, CLEAR];
        send(&mut save, &turn);
        assert!(save.done.is_empty() && save.counts.is_empty(), "not before the turn ends");
        turn.iter().for_each(|_| assert!(game(&mut save).undo()));
        send(&mut save, &[Command::End]);
        assert_eq!(save.achieved(), "");
        // Three, and only what was done again.
        let mut save = begin(&level(LEVEL));
        send(&mut save, &turn);
        turn.iter().for_each(|_| assert!(game(&mut save).undo()));
        send(&mut save, &[CLEAR, Command::End]);
        assert_eq!(save.achieved(), "spires50 1\n");
    }

    #[test]
    fn a_match_that_is_opened_again_counts_nothing_twice() {
        let again = |save: &Save| {
            let new = read(&save.to_string());
            assert_eq!(new.to_string(), save.to_string());
            new
        };
        let mut save = begin(&level(LEVEL));
        send(&mut save, &[CLEAR]);
        // In the open turn, after it, and after that of blue.
        for turn in 0..3 {
            save = again(&save);
            save.note();
            assert_eq!(far(&save, "spires50"), turn.min(1));
            send(&mut save, &[Command::End]);
        }
        // Won, and closed before the receipt.
        let free = Free { size: 4, rivals: 1, sharp: 1, planet: 7 }.level();
        let mut save = won(Save::default(), &free, 0);
        for _ in 0..2 {
            save = again(&save);
            assert_eq!(far(&save, "free10"), 1);
        }
    }

    #[test]
    fn after_a_new_start_it_counts_from_nothing() {
        let text = format!("{}done skill\ncount spires 60\nbought keep-units 6\n", all("best", 21, 90));
        let mut shared = Shared::new(Some(&text));
        assert_eq!([far(&shared.save, "spires50"), far(&shared.save, "skill")], [50, 1]);
        shared.anew();
        assert_eq!(shared.save.achieved(), "");
        assert_eq!(Game::new(Some(&shared.save.to_string())).frame(0.1).achieved, None);
        let save = won(shared.save, &planets()[0], 3);
        assert_eq!(
            save.achieved(),
            "first 1\nplanets21 1\nplanets50 1\nplanets100 1\ncoins30 1\nskills8 1\nscore 91\n"
        );
    }

    #[test]
    fn the_shell_hears_of_it_when_the_turn_ends() {
        let mut game = Game::level(&level(LEVEL), false);
        let told = |game: &mut Game| (0..40).filter_map(|_| game.frame(0.1).achieved).collect::<Vec<_>>();
        assert_eq!(told(&mut game), [""; 0]);
        self::game(&mut game.shared.save).send(LEARN).unwrap();
        assert_eq!(told(&mut game), [""; 0]);
        let end = game.controls().iter().position(|key| key.name == word!("key.end")).unwrap();
        game.input(Input::Control(end));
        assert_eq!(told(&mut game), ["skill 1\n"]);
        assert!(game.shared.save.to_string().contains("\ndone skill\n"));
    }
}
