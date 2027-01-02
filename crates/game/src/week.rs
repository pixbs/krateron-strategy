//! The weekly planet: one for everybody, one try a day, the best one counts.

use rules::{WEEK, weekly};

use crate::match_::{Match, Terms};
use crate::save::Save;
use crate::score::Score;
use crate::words::word;

const DAY: f64 = 86_400.;
/// Days and weeks begin at 07:00 UTC, the weeks on Sunday: then the leaderboards of Google begin anew.
const HOUR: f64 = 7. * 3_600.;
/// The first Sunday since 1970 was the day with this number.
const SUNDAY: u32 = 3;

/// The moment of the scenes: the week goes on for 5 days, the day for 9 hours.
pub(crate) const SHOWN: f64 = 1_804_402_800. + 2.625 * DAY;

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

/// So many of these are left, the one that has begun too.
fn left(seconds: f64, long: f64) -> u32 {
    (seconds / long).ceil().max(1.) as u32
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

/// How the weekly planet stands now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Stands {
    /// The week of its planet: that of the open try.
    pub week: u32,
    /// So many days it can be played, this one too.
    pub days: u32,
    /// The best score, if a try was won.
    pub best: Option<u32>,
    /// That of the week before, until a try begins in this one.
    pub last: Option<u32>,
    /// So many days ago the open try began.
    pub open: Option<u32>,
    /// Hours until the next try. None: one can begin now, or goes on.
    pub next: Option<u32>,
}

impl Stands {
    /// Whether something can be played now.
    pub fn is_ready(&self) -> bool {
        self.next.is_none()
    }

    /// What stands below its name on the map.
    pub fn short(&self) -> String {
        match (self.open, self.next) {
            (Some(_), _) => word!("week.is-open").into(),
            (_, None) => word!("week.ready").into(),
            _ => word!("week.left", days = self.days),
        }
    }

    /// What its screen says: first what is brighter.
    pub fn words(&self) -> (String, [String; 2]) {
        let first = match (self.best, self.last) {
            (Some(best), _) => word!("week.best", score = best),
            (_, Some(last)) => word!("week.last", score = last),
            _ => word!("week.new").into(),
        };
        let ends = word!("week.ends", days = self.days);
        let more = match (self.open, self.next) {
            (Some(0), _) => [word!("week.open", ago = 0), ends],
            (Some(ago), _) => [word!("week.open", ago = ago), word!("week.waits").into()],
            (_, Some(hours)) => [word!("week.next", hours = hours), ends],
            _ => [word!("week.a-day").into(), ends],
        };
        (first, more)
    }
}

impl Save {
    /// How the weekly planet stands. Nobody asks as long as it is closed.
    pub(crate) fn week(&self, now: f64) -> Stands {
        let (today, trial) = (day(now), self.trial());
        let at = trial.and_then(|game| of(game.level())).unwrap_or(week(now));
        let score = |week: u32| self.weeks.get(&week).copied().filter(|best| *best > 0);
        let is_new = trial.is_none() && !self.weeks.contains_key(&at);
        Stands {
            week: at,
            days: left(ends(at) as f64 - now, DAY),
            best: score(at),
            last: at.checked_sub(1).filter(|_| is_new).and_then(score),
            open: trial.map(|_| self.days.range(..=today).next_back().map_or(0, |day| today - day)),
            next: Some(self.hours(now)).filter(|hours| trial.is_none() && *hours > 0),
        }
    }

    /// Hours until a try can begin, if none is open. 0: at once.
    pub(crate) fn hours(&self, now: f64) -> u32 {
        let tomorrow = f64::from(day(now) + 1) * DAY + HOUR;
        if self.has_tried(now) { left(tomorrow - now, 3_600.) } else { 0 }
    }

    /// The try that has not ended, whether it has the screen or not.
    pub fn trial(&self) -> Option<&Match> {
        [&self.playing, &self.aside].into_iter().flatten().find(|game| game.is_try())
    }

    /// Whether the try of today has begun.
    pub fn has_tried(&self, now: f64) -> bool {
        self.days.contains(&day(now))
    }

    /// Whether a try can begin now: none is open, and none began today.
    pub fn can_try(&self, now: f64) -> bool {
        self.given().contains(&"free") && self.trial().is_none() && !self.has_tried(now)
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
        self.playing.as_ref().filter(|game| game.is_try())?;
        self.note();
        let game = self.playing.take()?;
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
    use crate::place::Go;
    use crate::{Game, Input, Key, Player, Service, speak};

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
        let (free, _) = weeks().nth(week(SUN) as usize % weeks().count()).unwrap();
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

    fn settle(game: &mut Game) {
        (0..40).for_each(|_| drop(game.frame(0.1)));
    }

    fn names(game: &Game) -> Vec<String> {
        game.controls().into_iter().map(|control| control.name).collect()
    }

    fn tap(game: &mut Game, name: &str) {
        let at = names(game).iter().position(|one| one == name);
        game.input(Input::Control(at.unwrap_or_else(|| panic!("no {name} in {:?}", names(game)))));
        settle(game);
    }

    /// The stolen base is won and another match was left. The shell shows the weekly planet.
    fn shown(now: f64) -> Game {
        speak("en");
        let other = "best 49 90\nmap 2\nrules 12\nmatch 34 hard found rank2\nend\n.\n";
        let mut game = Game::new(Some(other));
        game.time(now);
        settle(&mut game);
        game.week();
        settle(&mut game);
        game
    }

    fn start_again(game: &Game, now: f64) -> Game {
        let mut game = Game::new(Some(&game.shared.save.to_string()));
        game.time(now);
        settle(&mut game);
        game
    }

    /// The try on the screen ends with the next picture.
    fn finish(game: &mut Game, winner: Side) {
        let mut level = weekly(of(game.shared.save.trial().unwrap().level()).unwrap());
        level.first.winner = Some(winner);
        game.shared.save.playing = Some(Match::start(&level));
        game.input(Input::Still(true));
        settle(game);
    }

    #[test]
    fn the_shell_leads_to_it_and_no_match_is_lost_and_none_begins() {
        let mut game = shown(SUN);
        assert!(
            game.said()
                .starts_with("Weekly planet, open, Today's try is ready\nA wanderer, the same for everybody"),
            "{}",
            game.said()
        );
        let save = &game.shared.save;
        assert!(save.trial().is_none() && save.days.is_empty());
        let left = save.left().unwrap();
        assert_eq!((left.level(), left.kept().is_empty()), (34, false));
        // Closed, it says how it opens.
        let mut closed = Game::new(Some("best 31 90\n"));
        closed.week();
        settle(&mut closed);
        assert!(closed.said().contains("Win The stolen base first."), "{}", closed.said());
        tap(&mut game, "Back");
        assert!(names(&game).iter().any(|name| name == "Weekly planet, open, Today's try is ready"));
    }

    #[test]
    fn a_try_that_was_left_goes_on_and_so_does_the_other_match() {
        let mut game = shown(SUN);
        tap(&mut game, "Play");
        assert_eq!(game.shared.save.trial().unwrap().kept().len(), 0);
        game.input(Input::Key(Key::End));
        settle(&mut game);
        // Closed in it, it goes on at once.
        let mut game = start_again(&game, SUN + DAY);
        tap(&mut game, "Pause");
        assert_eq!(names(&game), ["Settings", "Guide", "Give up", "Map", "Play"]);
        tap(&mut game, "Map");
        assert!(game.said().contains("Yesterday's try is still open."), "{}", game.said());
        assert_eq!(names(&game)[..3], ["Play", "Give up", "Back"]);
        let mut game = start_again(&game, SUN + DAY);
        assert!(game.shared.save.playing.as_ref().unwrap().is_try());
        assert!(!game.shared.save.trial().unwrap().kept().is_empty());
        // The other one, from the map.
        game.lead(Go::Left);
        settle(&mut game);
        let playing = game.shared.save.playing.as_ref().unwrap();
        assert_eq!((playing.level(), game.shared.save.trial().is_some()), (34, true));
    }

    #[test]
    fn who_gives_up_is_asked_once_and_has_lost() {
        let mut game = shown(SUN);
        tap(&mut game, "Play");
        tap(&mut game, "Pause");
        tap(&mut game, "Give up");
        assert!(game.said().contains("It counts as lost. The next one is in 24 hours."), "{}", game.said());
        tap(&mut game, "Back");
        tap(&mut game, "Give up");
        drop(game.asks());
        tap(&mut game, "Give up");
        assert_eq!((game.asks().as_deref(), game.asks()), (Some("week 0 1805007600"), None));
        assert!(
            game.said().contains(
                "A wanderer, the same for everybody\nNext try in 24 hours. It passes by. Gone in 7 days."
            ),
            "{}",
            game.said()
        );
        assert!(!names(&game).contains(&"Play".into()));
        assert_eq!(game.shared.save.left().unwrap().level(), 34);
        game.time(SUN + DAY);
        settle(&mut game);
        assert_eq!(names(&game)[0], "Play");
    }

    #[test]
    fn its_receipt_hands_it_out_once_and_has_no_way_to_play_it_again() {
        for (winner, score) in [(PLAYER, 150), (Side::Blue, 0)] {
            let mut game = shown(SUN);
            tap(&mut game, "Play");
            drop(game.asks());
            finish(&mut game, winner);
            let told = format!("week {score} 1805007600");
            assert_eq!((game.asks(), game.asks()), (Some(told), None));
            assert_eq!(names(&game), ["Map"]);
            assert!(game.said().contains("The next try is in 24 hours."), "{}", game.said());
            game.input(Input::Service(Some((Service::PlayGames, Player::Own))));
            tap(&mut game, "Map");
            assert!(
                game.said().contains(&format!("Your best score this week: {score}")) == (score > 0),
                "{}",
                game.said()
            );
            tap(&mut game, "Leaderboards");
            assert_eq!(
                (game.asks(), names(&game)),
                (None, vec!["Connect".into(), "Privacy policy".into(), "Back".into()])
            );
            tap(&mut game, "Connect");
            assert_eq!(game.asks().as_deref(), Some("on\nleaderboard-week"));
            tap(&mut game, "Leaderboards");
            assert_eq!(game.asks().as_deref(), Some("leaderboard-week"));
            let mut game = start_again(&game, SUN);
            assert!(!game.asks().unwrap().contains("week"));
        }
    }

    #[test]
    fn with_its_week_an_open_try_ends() {
        let next = SUN + 7. * DAY;
        let mut game = shown(SUN + 6. * DAY);
        tap(&mut game, "Play");
        // Opened again after it.
        let mut late = start_again(&game, next);
        assert!(late.shared.save.trial().is_none() && late.asks().as_deref() == Some("never"));
        assert_eq!(late.shared.save.left().unwrap().level(), 34);
        assert!(names(&late).contains(&"Play".into()), "the new planet is there: {}", late.said());
        // The app stayed open.
        drop(game.asks());
        game.time(next);
        settle(&mut game);
        assert!(game.shared.save.trial().is_some(), "who plays is not stopped");
        finish(&mut game, PLAYER);
        assert_eq!(game.asks(), None);
        assert!(game.said().contains("This try does not count."), "{}", game.said());
        assert!(game.shared.save.weeks.is_empty());
    }

    #[test]
    fn the_first_map_after_the_stolen_base_shows_all_galaxies_and_the_second_does_not() {
        speak("en");
        let won: String = [31, 32, 33, 47, 34, 48].map(|id| format!("best {id} 90\n")).concat();
        let mut game = Game::new(Some(&format!("map 2\nmotion off\n{won}")));
        game.time(SUN);
        let mut level = rules::planets().iter().find(|planet| planet.id == 49).unwrap().clone();
        level.first.winner = Some(PLAYER);
        for all in [true, false] {
            game.lead(Go::Play { level: 49, hard: false });
            settle(&mut game);
            game.shared.save.playing = Some(Match::start(&level));
            settle(&mut game);
            while names(&game).iter().any(|name| name == "Skip") {
                tap(&mut game, "Skip");
            }
            // The first tap may print the receipt to its end.
            game.input(Input::Key(Key::Next));
            tap(&mut game, "Map");
            let sees = |name: &str| names(&game).iter().any(|one| one == name);
            assert_eq!(sees("Weekly planet, open, Today's try is ready"), all, "{:?}", names(&game));
            assert_eq!(sees("Galaxies"), !all);
        }
    }

    #[test]
    fn its_screen_tells_of_last_week_until_a_try_begins_and_never_of_nothing() {
        let first = |text: &str| read(text).week(SUN).words().0;
        let at = week(SUN);
        assert_eq!(first(&format!("week {} 104\n", at - 1)), "Your best score last week: 104");
        assert_eq!(first(&format!("week {} 104\nweek {at} 90\n", at - 1)), "Your best score this week: 90");
        for text in [
            format!("week {} 0\n", at - 1),
            format!("week {} 104\n", at - 2),
            format!("week {} 104\nweek {at} 0\n", at - 1),
        ] {
            assert_eq!(first(&text), "A wanderer, the same for everybody", "{text}");
        }
    }
}
