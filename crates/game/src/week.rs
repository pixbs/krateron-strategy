//! The weekly planet: one for everybody, one try a day, the best one counts.

use rules::{WEEK, weekly};

use crate::match_::{Match, Terms};
use crate::save::Save;
use crate::score::Score;

const DAY: f64 = 86_400.;
/// Days and weeks begin at 07:00 UTC, the weeks on Sunday: then the leaderboards of Google begin anew.
const HOUR: f64 = 7. * 3_600.;
/// The first Sunday since 1970 was the day with this number.
const SUNDAY: u32 = 3;

/// The number of the day, by the seconds since 1970.
pub fn day(now: f64) -> u32 {
    ((now - HOUR) / DAY) as u32
}

pub fn week(now: f64) -> u32 {
    day(now).saturating_sub(SUNDAY) / 7
}

/// The second in which a week ends and the next one begins.
pub fn ends(week: u32) -> u64 {
    (f64::from((week + 1) * 7 + SUNDAY) * DAY + HOUR) as u64
}

/// The week whose planet this is, by `Level::id`. None: another level.
pub(crate) fn of(level: u32) -> Option<u32> {
    level.checked_sub(WEEK)
}

/// A try that has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tried {
    pub week: u32,
    /// None: it was lost.
    pub score: Option<Score>,
    /// The best of its week. None: the week was over before, so it does not count.
    pub best: Option<u32>,
}

impl Tried {
    pub fn points(&self) -> u32 {
        self.score.map_or(0, |score| score.points())
    }

    /// For the leaderboard: the score, and the second in which it stops counting.
    pub fn told(&self) -> Option<String> {
        self.best.map(|_| format!("week {} {}", self.points(), ends(self.week)))
    }
}

impl Save {
    /// The try that has not ended, whether it has the screen or not.
    pub fn trial(&self) -> Option<&Match> {
        [&self.playing, &self.aside].into_iter().flatten().find(|game| game.is_try())
    }

    /// Whether a try can begin now: none is open, and none began today.
    pub fn can_try(&self, now: f64) -> bool {
        self.given().contains(&"free") && self.trial().is_none() && !self.days.contains(&day(now))
    }

    /// Begins the try of the day. The other match waits. False if there is none now.
    pub fn begin_try(&mut self, now: f64) -> bool {
        let can = self.can_try(now);
        if can {
            self.days.insert(day(now));
            let level = weekly(week(now));
            let scenery = self.free_scenery(&level);
            self.put(Match::with(&level, Terms { scenery, ..Terms::default() }));
        }
        can
    }

    /// Ends the try that has the screen, won or not. After it there is no match on the screen.
    pub fn end_try(&mut self, now: f64) -> Option<Tried> {
        self.note();
        let game = self.playing.take_if(|game| game.is_try())?;
        let at = of(game.level())?;
        let score = game.is_won().then(|| {
            self.note_win(&game);
            Score::of(&game, weekly(at).par)
        });
        let mut tried = Tried { week: at, score, best: None };
        if week(now) == at {
            let best = self.weeks.entry(at).or_default();
            *best = tried.points().max(*best);
            tried.best = Some(*best);
        }
        Some(tried)
    }
}

#[cfg(test)]
mod tests {
    use rules::{Command, FREE, Side, start, weeks};

    use super::*;
    use crate::match_::PLAYER;

    /// Sunday, 2027-03-07, 07:00 UTC.
    const SUN: f64 = 1_804_402_800.;

    fn read(text: &str) -> Save {
        Save::read(&format!("map 2\nfound free\n{text}"), &[])
    }

    fn again(save: &Save) -> Save {
        let new = Save::read(&save.to_string(), &[]);
        assert_eq!(new.to_string(), save.to_string());
        new
    }

    /// Plays the open try to its end: in so many turns if it is won.
    fn end(save: &mut Save, turns: Option<u32>, now: f64) -> Tried {
        let mut level = weekly(of(save.trial().unwrap().level()).unwrap());
        level.first.winner = Some(if turns.is_some() { PLAYER } else { Side::Blue });
        let mut game = Match::with(&level, Terms::default());
        game.set_turns(turns.unwrap_or(1));
        save.playing = Some(game);
        save.end_try(now).unwrap()
    }

    #[test]
    fn one_planet_for_a_week_and_another_one_a_second_later() {
        let planet = |now: f64| weekly(week(now));
        let (first, last) = (planet(SUN), planet(SUN + 7. * DAY - 1.));
        assert_eq!((first.id, first.first.to_string()), (last.id, last.first.to_string()));
        for other in [planet(SUN - 1.), planet(SUN + 7. * DAY)] {
            assert_ne!(first.first.to_string(), other.first.to_string());
        }
        assert_eq!((ends(week(SUN)), ends(week(SUN - 1.))), ((SUN + 7. * DAY) as u64, SUN as u64));
        assert_eq!((week(0.), weeks().count()), (0, 156));
    }

    #[test]
    fn there_is_one_try_a_day_and_an_open_one_goes_first() {
        assert!(!Save::default().begin_try(SUN), "The stolen base is not won");
        let mut save = read("");
        assert!(save.begin_try(SUN) && !save.begin_try(SUN) && !save.begin_try(SUN + DAY));
        end(&mut save, None, SUN + DAY);
        assert!(save.can_try(SUN + DAY), "the one of yesterday was open, today's is there");
        let mut save = again(&save);
        assert!(!save.begin_try(SUN + DAY - 1.) && !save.begin_try(SUN), "the clock was set back");
        assert!(save.begin_try(SUN + 400. * DAY));
        end(&mut save, None, SUN + 400. * DAY);
        for day in [-1., 1., 2., 399.] {
            assert!(save.can_try(SUN + day * DAY), "the clock stood a year ahead: {day}");
        }
    }

    #[test]
    fn each_try_is_handed_out_once_and_the_best_is_kept() {
        let mut save = read("");
        assert!(save.begin_try(SUN));
        let lost = end(&mut save, None, SUN + 9.);
        assert_eq!((lost.told().as_deref(), lost.best), (Some("week 0 1805007600"), Some(0)));
        let mut save = again(&save);
        assert!(save.playing.is_none() && save.trial().is_none(), "nothing is there at the next start");
        assert_eq!((save.weeks[&week(SUN)], save.achieved().contains("week")), (0, false));

        let par = weekly(week(SUN)).par.unwrap();
        let mut most = 0;
        for (day, turns) in [(1., par / 2), (2., par), (3., par * 2)] {
            assert!(save.begin_try(SUN + day * DAY));
            let won = end(&mut save, Some(turns), SUN + day * DAY);
            most = won.points().max(most);
            assert_eq!(won.told(), Some(format!("week {} 1805007600", won.points())));
            assert_eq!(won.best, Some(most));
        }
        assert!(most > 114);
        assert_eq!(again(&save).weeks[&week(SUN)], most);
        let achieved = save.achieved();
        assert!(achieved.contains("week1 1\nweek5 1\n") && achieved.contains("free10 3\n"), "{achieved}");
        assert_eq!(read("week 7 114\nweek 8 0\n").weeks, [(7, 114), (8, 0)].into());
    }

    #[test]
    fn a_turn_less_than_good_adds_as_much_as_one_more_takes() {
        let points = |turns| {
            let mut save = read("");
            save.begin_try(SUN);
            end(&mut save, Some(turns), SUN).points()
        };
        let par = weekly(week(SUN)).par.unwrap();
        assert_eq!([points(par), points(par - 1) - 100, 100 - points(par + 1)], [100, 50 / par, 50 / par]);
    }

    #[test]
    fn after_its_week_a_try_does_not_count() {
        for turns in [None, Some(3)] {
            let mut save = read("");
            assert!(save.begin_try(SUN + DAY));
            // The app stayed open, or was opened again.
            let mut save = if turns.is_none() { again(&save) } else { save };
            let late = end(&mut save, turns, SUN + 7. * DAY);
            assert_eq!((late.told(), late.best, late.score.is_some()), (None, None, turns.is_some()));
            assert!(save.weeks.is_empty() && !save.achieved().contains("week"));
        }
    }

    #[test]
    fn the_same_commands_bring_another_match_in_free_play() {
        let mut save = read("");
        save.begin_try(SUN);
        let mut game = save.playing.unwrap();
        let (free, _) = weeks().nth(week(SUN) as usize % 156).unwrap();
        let mut other = Match::start(&free.level());
        assert_eq!(start(&free.level(), game.state().random.0), *game.state(), "the same land");
        for _ in 0..6 {
            for game in [&mut game, &mut other] {
                game.send(Command::End).unwrap();
                while game.rival().is_some() {}
            }
        }
        assert_ne!(game.kept(), other.kept());
    }

    #[test]
    fn a_try_and_the_other_match_do_not_cost_each_other() {
        for other in ["match 34 hard found rank2\nend\n.\n", "match 5210471\nend\n.\n"] {
            let mut save = read(other);
            let (number, kept) =
                (save.playing.as_ref().unwrap().level(), save.playing.as_ref().unwrap().state().clone());
            assert!(save.begin_try(SUN));
            save.playing.as_mut().unwrap().send(Command::End).unwrap();
            let mut save = again(&save);
            let game = save.trial().unwrap();
            assert_eq!((of(game.level()), game.kept().len()), (Some(week(SUN)), 1));
            let aside = save.aside.as_ref().unwrap();
            assert_eq!((aside.level(), aside.state()), (number, &kept));
            assert!(number < FREE || !aside.is_try());
            end(&mut save, None, SUN);
            assert_eq!(again(&save).aside.unwrap().state(), &kept);
        }
    }
}
