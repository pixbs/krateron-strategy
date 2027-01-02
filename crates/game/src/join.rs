//! Two saves of one player become one that has the best of both: `docs/play.md`, "One progress on all devices".

use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet};
use std::mem::take;

use planet::Home;
use planet::build::world::{Dress, Race};

use crate::save::Save;
use crate::score::{Skin, WARES};

/// How good a win was: its score, then fewer turns. The text decides between two that are as good.
type Win = (u32, Reverse<u32>, String);

impl Save {
    /// What lies outside comes in. A save that never was there has nothing to do with the rounds the others count:
    /// nobody loses what he won on a device before it was connected.
    pub fn meet(&mut self, other: Save) {
        if !self.outside {
            self.round = other.round;
        }
        self.outside = true;
        self.join(other);
    }

    /// Takes in another one. In any order and any number of times the same comes out as [`Save::progress`]. All else
    /// stays as this device has it.
    pub fn join(&mut self, other: Save) {
        match self.round.cmp(&other.round) {
            Ordering::Greater => return,
            Ordering::Less => self.follow(other),
            Ordering::Equal => self.add(other),
        }
        // What this device wears may not be bought any more.
        for ware in &WARES {
            if self.uses(ware.skin) && !self.owns(ware) {
                self.choose(match ware.skin {
                    Skin::Units(_) => Skin::Units(Dress::default()),
                    Skin::Buildings(_) => Skin::Buildings(Race::default()),
                    Skin::Planet(_) => Skin::Planet(Home::default()),
                    Skin::Colours(_) => Skin::Colours(self.home.ground.home().colours),
                });
            }
        }
        if !self.has_colours(self.home.colours) {
            self.home = self.home.ground.home();
        }
    }

    /// The game was started anew on another device.
    fn follow(&mut self, other: Save) {
        let Save { settings, told, said, playing, aside, free, look, home, outside, .. } = take(self);
        *self = Save { settings, told, said, playing, aside, free, look, home, outside, ..other };
    }

    fn add(&mut self, mut other: Save) {
        // Where all talks were wanted anew more often it is known what was heard since. The guide knows the rest.
        let forgot = self.forgot.max(other.forgot);
        let (mut heard, mut before) = (BTreeSet::new(), BTreeSet::new());
        for save in [&mut *self, &mut other] {
            before.extend(save.unheard.take().into_iter().flatten());
            let words = take(&mut save.heard);
            if save.forgot == forgot {
                heard.extend(words);
            } else {
                before.extend(words.into_iter().filter(|word| word.starts_with("start")));
            }
        }
        (self.heard, self.forgot) = (heard, forgot);
        self.unheard = (forgot > 0).then_some(before);

        let mut wins = self.wins();
        for (planet, win) in other.wins() {
            let best = wins.entry(planet).or_insert_with(|| win.clone());
            *best = win.max(take(best));
        }
        (self.won, self.later.won) = Default::default();
        wins.iter().for_each(|(planet, (.., state))| self.keep(planet, state));

        raise(&mut self.best, other.best);
        raise(&mut self.hard, other.hard);
        raise(&mut self.weeks, other.weeks);
        raise(&mut self.counts, other.counts);
        for (ware, price) in other.bought {
            let paid = self.bought.entry(ware).or_insert(price);
            *paid = price.min(*paid);
        }
        for (id, stand) in other.favours {
            let mine = self.favours.entry(id).or_insert(stand);
            *mine = stand.max(*mine);
        }
        self.kept.append(&mut other.kept);
        self.parts.append(&mut other.parts);
        self.open.append(&mut other.open);
        self.done.append(&mut other.done);
        self.days.append(&mut other.days);
        self.swift.append(&mut other.swift);
        self.intact.append(&mut other.intact);
        self.later.lines.append(&mut other.later.lines);
        self.later.found.append(&mut other.later.found);
        self.played = self.played.max(other.played);
        self.sky = self.sky.max(other.sky);
        self.go_on();
    }

    /// The won planets by what stands behind `won`, those of a later version too.
    fn wins(&self) -> BTreeMap<String, Win> {
        let known = self.won.iter().map(|(planet, state)| (planet.to_string(), state.to_string()));
        let later = self.later.won.iter().map(|(planet, state)| (planet.clone(), state.clone()));
        let win = |(planet, state): (String, String)| {
            let id = planet.parse().unwrap_or(0);
            let score = self.best.get(&id).max(self.hard.get(&id)).copied().unwrap_or(0);
            let turn =
                state.lines().find_map(|line| line.strip_prefix("turn ")?.split(' ').next()?.parse().ok());
            (planet, (score, Reverse(turn.unwrap_or(u32::MAX)), state))
        };
        later.chain(known).map(win).collect()
    }
}

/// The higher number of each.
fn raise<K: Ord>(mine: &mut BTreeMap<K, u32>, other: BTreeMap<K, u32>) {
    for (key, number) in other {
        let kept = mine.entry(key).or_default();
        *kept = number.max(*kept);
    }
}

#[cfg(test)]
mod tests {
    use rules::{campaign, planets};

    use super::*;
    use crate::{Game, Input, speak};

    const OLD: &str = include_str!("../tests/saves/1.1-free.txt");

    fn read(text: &str) -> Save {
        Save::read(text, &campaign())
    }

    /// As it lies outside.
    fn sent(save: &Save) -> Save {
        read(&save.sent())
    }

    fn joined(one: &Save, other: &Save) -> Save {
        let mut one = read(&one.to_string());
        one.join(sent(other));
        one
    }

    struct Chance(u32);

    impl Chance {
        fn below(&mut self, most: u32) -> u32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (self.0 >> 8) % most
        }

        fn some(&mut self, words: &[&str]) -> String {
            words.iter().filter(|_| self.below(2) == 0).map(|word| format!(" {word}")).collect()
        }
    }

    /// Any save this version can write or was handed by a later one. Each score has the state of its win.
    fn any(chance: &mut Chance) -> Save {
        let mut text = String::from("map 2\nrules 12\n");
        let mut line = |line: String| text.extend([line, "\n".to_string()]);
        let forgot = chance.below(3);
        line(format!("round {}\nforgot {forgot}\nplayed {}", chance.below(3), chance.below(900)));
        if forgot > 0 {
            line(format!("unheard{}", chance.some(&["start31", "start32", "start33"])));
        }
        line(format!("heard{}", chance.some(&["start31", "start32", "claim", "did-drag", "ore", "moon"])));
        line(format!("found{}", chance.some(&["rank2", "panels", "deep", "free", "size6", "warp"])));
        line(format!("open{}", chance.some(&["34", "38", "999"])));
        line(format!("done{}", chance.some(&["skill", "cut", "moonwalk"])));
        line(format!("days{}", chance.some(&["20884", "20885", "20886"])));
        line(format!("swift{}", chance.some(&["31", "47"])));
        line(format!("intact{}", chance.some(&["31", "32"])));
        for id in ["cut-off", "no-tower", "moon-walk"] {
            let stands = ["0", "1", "2", "done", "told", "thanked"];
            if let Some(stand) = stands.get(chance.below(9) as usize) {
                line(format!("favour {id} {stand}"));
            }
        }
        for key in [
            "bought keep-units",
            "bought keep-planet",
            "bought moon-units",
            "count free",
            "week 2983",
            "week 2984",
        ] {
            if chance.below(2) == 0 {
                line(format!("{key} {}", chance.below(9)));
            }
        }
        line(chance.some(&["moons-3", "comets-1-2"]).trim().replace(' ', "\n"));
        for planet in planets().iter().map(|planet| planet.id).chain([999]) {
            let keys = chance.below(4);
            for (bit, key) in [(1, "best"), (2, "hard")] {
                if keys & bit > 0 {
                    line(format!("{key} {planet} {}", 97 + chance.below(4)));
                }
            }
            if keys > 0 {
                let state = planets()[0].first.to_string();
                let state = state.replace("turn 0 ", &format!("turn {} ", 1 + chance.below(3)));
                let later = if chance.below(4) == 0 { "moon 7\n" } else { "" };
                line(format!("won {planet}\n{state}{later}."));
            }
        }
        read(&text)
    }

    #[test]
    fn any_order_and_any_number_of_times_give_the_same() {
        let mut chance = Chance(744);
        let mut same_round = 0;
        for _ in 0..150 {
            let [a, b, c] = [(); 3].map(|()| any(&mut chance));
            same_round += u32::from(a.round == b.round);
            let ab = joined(&a, &b);
            assert_eq!(ab.progress(), joined(&b, &a).progress());
            assert_eq!(ab.seconds(), joined(&b, &a).seconds());
            assert_eq!(joined(&ab, &b).progress(), ab.progress(), "twice is as once");
            assert_eq!(joined(&a, &a).progress(), a.progress());
            assert_eq!(joined(&ab, &c).progress(), joined(&a, &joined(&b, &c)).progress());
            assert_eq!(sent(&ab).progress(), ab.progress(), "written and read");
        }
        assert!(same_round > 30);
    }

    #[test]
    fn with_an_empty_one_nothing_changes() {
        let mut chance = Chance(7);
        for _ in 0..50 {
            let save = any(&mut chance);
            // A first start has the first planet open.
            let own = joined(&save, &save);
            for empty in [Save::default(), read("")] {
                let mut open = own.open.clone();
                if save.round == 0 {
                    open.extend(empty.open.iter().copied());
                }
                let expected = Save { open, ..read(&own.to_string()) }.progress();
                assert_eq!(joined(&save, &empty).progress(), expected);
                assert_eq!(joined(&empty, &save).progress(), expected);
            }
        }
    }

    #[test]
    fn nothing_is_ever_less_than_before() {
        let mut chance = Chance(99);
        for _ in 0..150 {
            let [mut a, mut b] = [(); 2].map(|()| any(&mut chance));
            (a.round, b.round) = (0, 0);
            let both = joined(&a, &b);
            for one in [&a, &b] {
                for (all, own) in
                    [(&both.best, &one.best), (&both.hard, &one.hard), (&both.weeks, &one.weeks)]
                {
                    assert!(own.iter().all(|(key, points)| all[key] >= *points));
                }
                assert!(planets().iter().all(|planet| !one.has_won(planet) || both.has_won(planet)));
                assert!(planets().iter().all(|planet| !one.is_open(planet) || both.is_open(planet)));
                assert!(one.wins().iter().all(|(planet, win)| both.wins()[planet] >= *win));
                assert!(both.coins() >= one.coins());
                assert!(one.found().iter().all(|skill| both.found().contains(skill)));
                assert!(one.given().iter().all(|word| both.given().contains(word)));
                assert!(one.bought.iter().all(|(ware, price)| both.bought[ware] <= *price));
                assert!(both.done.is_superset(&one.done) && both.days.is_superset(&one.days));
                assert!(both.swift.is_superset(&one.swift) && both.intact.is_superset(&one.intact));
                assert!(one.counts.iter().all(|(what, times)| both.counts[what] >= *times));
                assert!(one.favours.iter().all(|(id, stand)| both.favours[id] >= *stand));
                assert!(both.later.lines.is_superset(&one.later.lines));
                let far = |save: &Save| -> BTreeMap<String, u32> {
                    let text = save.achieved();
                    let lines = text.lines().filter_map(|line| line.split_once(' '));
                    lines.map(|(id, far)| (id.into(), far.parse().unwrap())).collect()
                };
                assert!(far(one).iter().all(|(id, how)| far(&both)[id] >= *how));
            }
        }
    }

    #[test]
    fn who_spent_the_same_coins_twice_keeps_both_things_and_owes_nothing() {
        let won: String = [31, 32, 33, 47, 34, 48, 49].map(|id| format!("best {id} 90\n")).concat();
        let with = |bought: &str| read(&format!("map 2\n{won}{bought}"));
        let coins = with("").purse();
        let both = joined(&with(&format!("bought keep-units {coins}\n")), &with("bought keep-buildings 5\n"));
        assert_eq!((both.bought.len(), both.purse()), (2, 0));
        let cheaper = joined(&with("bought keep-units 6\n"), &with("bought keep-units 2\n"));
        assert_eq!(cheaper.purse(), coins - 2);
    }

    #[test]
    fn what_this_device_has_does_not_travel() {
        let local = "sound off\nmusic on\nrival 3\nlanguage de\nservice on\nfree 5220472\ntold start31\n\
             said de claim\nchosen keep-units\nmatch 31\n.\n";
        let here = read(&format!("map 2\nrules 12\nbought keep-units 6\n{local}"));
        let there = read(
            "map 2\nrules 12\nsound on\nfree 4110001\nbest 31 90\nbought keep-planet 4\nchosen keep-planet\nmatch 32\n.\n",
        );
        assert!(!there.progress().contains("match") && !there.progress().contains("chosen"));
        let both = joined(&here, &there);
        assert_eq!(
            (both.settings, both.free, both.look, both.home),
            (here.settings, here.free, here.look, here.home)
        );
        assert_eq!((&both.told, &both.said), (&here.told, &here.said));
        assert_eq!(both.playing.unwrap().level(), 31);
        // The other one was started anew: this one follows, but its match goes on.
        let both = joined(&here, &read("map 2\nrules 12\nround 1\n"));
        assert_eq!((both.look, both.bought.len()), (Default::default(), 0), "nobody wears what he has not");
        assert_eq!((both.settings, both.playing.unwrap().level()), (here.settings, 31));
    }

    #[test]
    fn started_anew_where_it_never_was_outside_the_others_keep_all() {
        let others = read("map 2\nbest 31 90\nbest 32 80\ndone skill\n");
        let mut here = read("map 2\nbest 33 90\n");
        here.anew();
        assert_eq!(here.round, 0);
        here.meet(sent(&others));
        assert_eq!((here.best.clone(), here.done.clone()), (others.best.clone(), others.done.clone()));
        assert!(here.outside);
        // The others are in their second round, and this one was never told: what it won is not lost.
        let others = read("map 2\nround 1\nbest 31 90\n");
        let mut here = read("map 2\nbest 33 90\n");
        here.meet(sent(&others));
        assert_eq!((here.round, here.best), (1, [(31, 90), (33, 90)].into()));
    }

    #[test]
    fn started_anew_after_it_was_outside_the_others_follow_and_nothing_comes_back() {
        let old = read("map 2\nbest 31 90\nbought keep-units 6\ndone skill\ncount free 4\nweek 2983 70\n");
        let mut here = read(&old.to_string());
        here.meet(sent(&old));
        here.anew();
        // Closed and opened again.
        let mut here = read(&here.to_string());
        here.meet(sent(&old));
        assert!(here.round == 1 && here.best.is_empty() && here.achieved().is_empty());
        let mut other = read(&old.to_string());
        other.meet(sent(&old));
        other.meet(sent(&here));
        assert_eq!(other.progress(), here.progress());
        here.anew();
        assert_eq!(here.round, 2);
    }

    #[test]
    fn talks_that_were_wanted_anew_stay_new() {
        let old = read("rules 12\nmap 2\nbest 31 90\nheard start31 claim did-drag\n");
        let mut here = read(&old.to_string());
        here.unhear();
        here.heard.insert("ore".into());
        for both in [joined(&here, &old), joined(&old, &here)] {
            assert_eq!(both.heard, ["ore".to_string()].into());
            assert_eq!(both.unheard, Some(["start31".to_string()].into()), "the guide keeps its pages");
            assert_eq!(both.best, old.best);
        }
        let of_1_4 = read("rules 12\nmap 2\nbest 31 90\nunheard start31\nheard ore\n");
        assert_eq!(joined(&of_1_4, &old).heard, ["ore".to_string()].into(), "it did not count yet");
    }

    /// Real ones, but for the lands of most planets. 2.0.0 sent the first one in its eleventh galaxy of the open sky, and
    /// others like it before. 1.5.0 was played by itself, met them one after the other, won three planets hard and sent
    /// the second one.
    #[test]
    fn what_went_through_1_5_comes_back_whole() {
        let [new, old] =
            [include_str!("../tests/saves/2.0-sent.txt"), include_str!("../tests/saves/1.5-sent.txt")];
        assert_eq!(
            old.lines().filter(|line| line.starts_with("sky ")).count(),
            10,
            "it keeps what it was sent"
        );
        let (new, old) = (read(new), read(old));
        // Nobody has anything to add, so nobody writes again.
        assert_eq!(joined(&old, &new).progress(), old.progress());
        assert_eq!(joined(&new, &old).progress(), old.progress());
        assert_eq!((new.sky, old.sky), (10, 10));
        assert_eq!(old.coins(), new.coins() + 3, "nothing counts twice");
        assert!(old.later == Default::default(), "{:?}", old.later);
    }

    #[test]
    fn what_a_later_version_wrote_comes_out_as_it_went_in() {
        let state = planets()[0].first.to_string();
        let lines = [
            "moons 3 of 5".to_string(),
            "best 999 90".into(),
            "best 31 104".into(),
            "bought moon-units 7".into(),
            "count moons 4".into(),
            "done moonwalk".into(),
            format!("won 999\n{state}."),
            format!("won 31\n{state}moon 7\n."),
        ];
        let save = read(&format!("map 2\nfound warp\n{}\n", lines.join("\n")));
        for text in [save.to_string(), joined(&read("map 2\nbest 32 90\nfound warp\n"), &save).to_string()] {
            assert!(text.lines().any(|line| line.starts_with("found ") && line.ends_with(" warp")));
            for line in &lines {
                assert!(text.contains(&format!("{line}\n")), "{line}\n{text}");
            }
        }
    }

    #[test]
    fn saves_of_old_versions_are_joined() {
        let new = "sound on\nrules 10\nmap 2\nheard start31 did-drag\nfound rank2\nbest 31 90\nbest 47 80\n";
        let (old, new) = (read(OLD), read(new));
        for both in [joined(&old, &new), joined(&new, &old)] {
            assert_eq!(both.best, new.best);
            assert!(old.won.keys().all(|level| both.won.contains_key(level)));
            assert!(old.found().iter().chain(&new.found()).all(|skill| both.found().contains(skill)));
            assert!(both.coins() > old.coins());
        }
    }

    /// Won on another device.
    const THERE: &str = "rules 12\nmap 2\nopen 31\nfound rank2 panels\nbest 31 90\nbest 32 80\n";

    fn open(saved: Option<&str>) -> Game {
        speak("en");
        let mut game = Game::new(saved);
        settle(&mut game);
        game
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

    const NEWS: &str = "Your progress from another device is here";

    fn planets_are(won: usize) -> String {
        format!("{won} of {} planets", planets().len())
    }

    #[test]
    fn it_is_handed_out_once_and_only_if_the_other_one_lacks_something() {
        let mut empty = open(None);
        assert_eq!(empty.progress(), None, "a first start has nothing");
        empty.join(THERE);
        assert_eq!(empty.progress(), None, "all of it lies there");
        let mut game = open(Some("map 2\nrules 12\nbest 33 70\n"));
        let first = game.progress().unwrap();
        assert_eq!((first.about.as_str(), game.progress()), (&*planets_are(1), None));
        // It never came there: another one lies there.
        game.join(THERE);
        let both = game.progress().unwrap();
        assert_eq!(both.about, planets_are(3));
        game.written();
        settle(&mut game);
        assert_eq!(game.progress(), None);
        game.join(&both.text);
        assert_eq!(game.progress(), None, "two devices do not write for ever");
        // Seconds alone are no reason.
        game.time(1_000.);
        game.time(1_030.);
        game.time(9_000.);
        settle(&mut game);
        assert_eq!((game.progress(), read(&both.text).best.len()), (None, 3));
        // Handed out, nobody knows whether it lies there, and then started anew: the empty one goes over it.
        let mut game = open(Some(THERE));
        game.progress().unwrap();
        game.shared.anew();
        settle(&mut game);
        assert!(!game.progress().unwrap().text.contains("best"));
        let mut scene = Game::scene("map").unwrap();
        scene.join(THERE);
        assert_eq!(scene.progress(), None);
    }

    #[test]
    fn the_question_says_whether_the_others_follow_and_is_asked_anew_when_that_changes() {
        let ask = |game: &mut Game| {
            for key in ["Pause", "Settings", "Start anew"] {
                tap(game, key);
            }
        };
        let to_map = |game: &mut Game| {
            tap(game, "Play");
            assert!(names(game).contains(&"Pause".into()), "{:?}", names(game));
        };
        let mut game = open(Some(THERE));
        to_map(&mut game);
        ask(&mut game);
        assert!(game.said().ends_with("Only on this device."), "{}", game.said());
        tap(&mut game, "Yes");
        tap(&mut game, "Hold for 3 seconds");
        // Now it lies outside, before the last Yes.
        game.progress().unwrap();
        game.written();
        tap(&mut game, "Yes");
        assert!(game.said().ends_with("On all your devices. Achievements stay."), "{}", game.said());
        for key in ["Yes", "Hold for 3 seconds", "Yes"] {
            tap(&mut game, key);
        }
        let sent = game.progress().unwrap().text;
        assert!(sent.contains("\nround 1\n") && !sent.contains("best"), "{sent}");
        let mut other = open(Some(&format!("{THERE}outside\n")));
        other.join(&sent);
        assert_eq!(other.progress(), None);
        assert!(!other.frame(0.1).save.unwrap().contains("best"));
    }

    #[test]
    fn somebody_else_starts_anew_and_has_all_of_his_and_nothing_of_the_other_one() {
        let mut game = open(Some(&format!("{THERE}outside\nround 2\n")));
        game.stranger(true);
        let his = "rules 12\nmap 2\nround 1\nbest 33 70\n";
        game.join(his);
        assert_eq!(game.progress(), None);
        for key in ["Play", "Pause", "Settings", "Start anew"] {
            tap(&mut game, key);
        }
        assert!(game.said().ends_with("Only on this device."), "{}", game.said());
        for key in ["Yes", "Hold for 3 seconds", "Yes"] {
            tap(&mut game, key);
        }
        assert_eq!(game.progress(), None, "nothing goes over what he has");
        game.join(his);
        let save = read(&game.frame(0.1).save.unwrap());
        assert_eq!((save.best, save.round), ([(33, 70)].into(), 1));
    }

    #[test]
    fn on_a_new_device_ring_says_it_and_the_star_leads_to_the_map() {
        for (key, leads) in [("Map", true), ("Skip", false)] {
            let mut game = open(None);
            while names(&game).contains(&"Skip".into()) {
                tap(&mut game, "Skip");
            }
            let at = names(&game);
            game.join(THERE);
            settle(&mut game);
            assert!(
                game.said().contains(&format!("{NEWS}: {} are yours.", planets_are(2))),
                "{}",
                game.said()
            );
            tap(&mut game, key);
            assert!(!game.said().contains(NEWS));
            assert_eq!(names(&game) != at, leads, "{:?}", names(&game));
        }
        // Another match sees nothing of it.
        let mut game = open(Some("map 2\nrules 12\nbest 31 90\nheard start32\nmatch 32\n.\n"));
        let before = (names(&game), game.said());
        game.join(&format!("{THERE}best 33 80\n"));
        settle(&mut game);
        assert_eq!((names(&game), game.said()), before);
    }

    #[test]
    fn the_title_and_the_map_show_what_came_and_say_it_until_the_next_tap() {
        let mut game = Game::new(None);
        speak("en");
        game.frame(0.1);
        assert!(!names(&game).contains(&"Guide".into()), "it goes on by itself");
        game.join(THERE);
        settle(&mut game);
        assert!(names(&game).contains(&"Guide".into()), "no first start any more: {:?}", names(&game));

        let mut game = open(Some(THERE));
        tap(&mut game, "Play");
        while names(&game).contains(&"Back".into()) {
            tap(&mut game, "Back");
        }
        tap(&mut game, "Galaxy");
        game.join(&format!("{THERE}best 33 80\n"));
        settle(&mut game);
        // The plate names the first galaxy and counts its planets.
        assert!(game.said().contains(&format!("{NEWS}. 3 of 21 planets are yours.")), "{}", game.said());
        tap(&mut game, "Tuff");
        assert!(!game.said().contains(NEWS));
    }

    #[test]
    fn the_largest_save_has_room() {
        let mut save = read(OLD);
        for level in campaign().iter().chain(planets()) {
            // Every tile has a side and a unit.
            let mut state = level.hard.as_ref().map_or(&level.first, |hard| &hard.first).clone();
            for (at, tile) in state.tiles.iter_mut().enumerate().filter(|(_, tile)| tile.land) {
                let side = state.sides[at % state.sides.len()];
                tile.side = Some(side);
                let unit = rules::Unit {
                    side,
                    rank: rules::Rank::Three,
                    born: at as u32,
                    acted: true,
                    ember: false,
                };
                tile.unit = tile.unit.or(Some(unit));
            }
            save.won.insert(level.id, state);
            save.best.insert(level.id, 100);
            save.hard.insert(level.id, 100);
        }
        save.bought = WARES.iter().map(|ware| (ware.name.into(), ware.price)).collect();
        // Ten years, a try each day.
        save.days = (20_000..23_650).collect();
        save.weeks = (2_900..3_420).map(|week| (week, 100)).collect();
        let size = save.progress().len();
        // iCloud has 1 MB for all values, Google 3 MB for a save.
        assert!(size < 400_000, "{size}");
    }
}
