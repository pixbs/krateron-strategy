//! The text the game keeps: the match, the planets won, what was heard, the settings.
//! A word at the start of each line, then values. `won` and `match` go on to a line with a dot:
//! without the dot they were cut off and do not count. What this version does not know is kept as it is: [`Later`].

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};

use planet::build::world::{Dress, Look, Race};
use planet::{Colours, Home};
use rules::{Command, FREE, Free, GIFTS, Galaxy, Goal, Level, Skill, State, galaxies, planets, sky, weekly};

use crate::achievements::Feats;
use crate::favours::Stand;
use crate::free::scenery;
use crate::languages;
use crate::match_::{Match, PLAYER, Scenery, Seat, Table, Terms, find, played};
use crate::play::lesson;
use crate::score::{Offer, Score, Skin, WARES, Ware};
use crate::test::Tested;
use crate::week;

pub struct Save {
    pub settings: Settings,
    /// What the ring has said already, by its word, and the lessons that were done.
    pub heard: BTreeSet<String>,
    /// The same for the match that runs, from its start. None: it began before 1.4.0, `heard` alone counts.
    pub told: Option<BTreeSet<String>>,
    /// All talks were wanted anew: since then a win does not say that its planet was heard. In it the starts that were
    /// heard before, the guide still knows them.
    pub unheard: Option<BTreeSet<String>>,
    /// The words of the last talk, and its language, until a command is given: in another one it is said once more.
    pub said: Option<(String, Vec<String>)>,
    /// By `Level::id`: the best score, and the best one played hard.
    pub best: BTreeMap<u32, u32>,
    pub hard: BTreeMap<u32, u32>,
    /// By `Level::id`: the state of the best win. The levels of 1.1 stay in it, `has_won` knows their planets.
    pub won: BTreeMap<u32, State>,
    /// The planets that were won in good time, and those won with no unit lost, hard or not, be it by different wins.
    pub swift: BTreeSet<u32>,
    pub intact: BTreeSet<u32>,
    /// Skills that were found where another planet gives them now: nobody loses one when a gift moves.
    pub kept: BTreeSet<Skill>,
    /// The same for parts of free play and the end of the story.
    pub parts: BTreeSet<&'static str>,
    /// So many galaxies of the open sky are complete. Of their planets nothing else is kept, and of those of the galaxy
    /// that is open only numbers.
    pub sky: u32,
    /// The planets that were open on the map before the galaxies and stay so.
    pub open: BTreeSet<u32>,
    /// The planets that wins have opened, until the map has shown them. Not in the text.
    pub opened: Vec<u32>,
    pub playing: Option<Match>,
    /// A try on the weekly planet and another match do not cost each other: the one that has not the screen waits here.
    pub aside: Option<Match>,
    /// The days on which a try began, and the best score of each week, 0 if all its tries were lost: `week`.
    pub days: BTreeSet<u32>,
    pub weeks: BTreeMap<u32, u32>,
    /// The planet that comes next in free play, and who sits around it.
    pub free: Free,
    pub table: Table,
    /// By `Ware::name`: what was paid for it, whatever it costs now. A thing of a later version too.
    pub bought: BTreeMap<String, u32>,
    /// What was achieved in a match, by its id, and what is counted over all of them.
    pub done: BTreeSet<String>,
    pub counts: BTreeMap<String, u32>,
    /// How far each favour is, by its id, one of a later version too.
    pub favours: BTreeMap<String, Stand>,
    /// What the player has chosen for his side, and the planet for free play.
    pub look: Look,
    pub home: Home,
    /// How often the game was started anew since other devices have this save, and how often all talks were wanted
    /// anew: the higher one wins, [`Save::join`].
    pub round: u32,
    pub forgot: u32,
    /// It lies outside too, or was joined with what lay there: other devices follow a new start.
    pub outside: bool,
    /// Seconds played.
    pub played: f64,
    pub later: Later,
    /// Not in the text: the save of the test menu is never kept.
    pub tested: Tested,
}

/// What a later version wrote and this one does not know. A device that is behind takes nothing away from the others.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Later {
    pub lines: BTreeSet<String>,
    /// Words of the line `found`.
    pub found: BTreeSet<String>,
    /// Won planets whose state cannot be read, by what stands behind `won`.
    pub won: BTreeMap<String, String>,
}

/// What a win brought.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Win {
    pub score: Score,
    /// Only what was not there before.
    pub coins: u32,
    /// The word of what was found, if it is new: `Level::gives`.
    pub gives: Option<&'static str>,
    /// The skills before it in its chain that came with it: their own galaxy was left out.
    pub with: Vec<Skill>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub sound: bool,
    pub music: bool,
    /// None: as the system wants it.
    pub motion: Option<bool>,
    /// Speed of the rival, 1 to 3.
    pub rival: u8,
    /// The camera goes to each of his moves.
    pub follow: bool,
    /// North comes up again after the planet was turned.
    pub north: bool,
    /// None: that of the system.
    pub language: Option<&'static str>,
    /// Each match tells all of its planet again.
    pub retold: bool,
    /// Game Center or Play Games, on or off. None: never tapped.
    pub service: Option<bool>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sound: true,
            music: true,
            motion: None,
            rival: 1,
            follow: true,
            north: false,
            language: None,
            retold: false,
            service: None,
        }
    }
}

impl Default for Save {
    fn default() -> Self {
        let free = Free { size: 4, rivals: 1, sharp: 1, planet: 1 };
        Self {
            settings: Settings::default(),
            heard: BTreeSet::new(),
            told: None,
            unheard: None,
            said: None,
            best: BTreeMap::new(),
            hard: BTreeMap::new(),
            won: BTreeMap::new(),
            swift: BTreeSet::new(),
            intact: BTreeSet::new(),
            sky: 0,
            kept: BTreeSet::new(),
            parts: BTreeSet::new(),
            open: BTreeSet::new(),
            opened: Vec::new(),
            playing: None,
            aside: None,
            days: BTreeSet::new(),
            weeks: BTreeMap::new(),
            free,
            table: Table::default(),
            bought: BTreeMap::new(),
            done: BTreeSet::new(),
            counts: BTreeMap::new(),
            favours: BTreeMap::new(),
            look: Look::default(),
            home: Home::default(),
            round: 0,
            forgot: 0,
            outside: false,
            played: 0.,
            later: Later::default(),
            tested: Tested::default(),
        }
    }
}

impl Save {
    /// What cannot be read is left out, the rest is kept.
    pub fn read(text: &str, levels: &[Level]) -> Save {
        let mut save = Save::default();
        let mut open: Option<(&str, &str, Vec<&str>)> = None;
        let mut found = None;
        let mut music = None;
        let (mut chosen, mut table) = ("", "");
        // The rules the match was played by. Before the line there were none but the first.
        let (mut rules, mut before) = (1, true);
        for line in text.lines() {
            let (key, value) = line.split_once(' ').unwrap_or((line, ""));
            match (key, &mut open) {
                ("" | ".", None) => {}
                ("won" | "match" | "left", _) => open = Some((key, value, Vec::new())),
                (".", _) => {
                    if let Some((key, id, lines)) = open.take() {
                        save.close(key, id, &lines, levels, rules);
                    }
                }
                (_, Some((_, _, lines))) => lines.push(line),
                ("rules", _) => rules = value.parse().unwrap_or(rules),
                ("map", _) => before = false,
                ("open", _) => {
                    save.open = value.split(' ').filter_map(|id| id.parse().ok()).collect();
                }
                ("round", _) => save.round = value.parse().unwrap_or(0),
                ("forgot", _) => save.forgot = value.parse().unwrap_or(0),
                ("outside", _) => save.outside = true,
                ("played", _) => {
                    save.played = f64::from(value.parse::<u32>().unwrap_or(0));
                }
                ("sound", _) => save.settings.sound = value != "off",
                ("music", _) => music = on(value),
                ("motion", _) => save.settings.motion = on(value),
                ("rival", _) => {
                    let speed = value.parse().ok().filter(|speed| (1..=3).contains(speed));
                    save.settings.rival = speed.unwrap_or(Settings::default().rival);
                }
                ("follow", _) => save.settings.follow = value != "off",
                ("north", _) => save.settings.north = value == "on",
                ("language", _) => {
                    save.settings.language = languages().find(|language| *language == value);
                }
                ("talks", _) => save.settings.retold = value == "every",
                ("service", _) => save.settings.service = on(value),
                ("free", _) => {
                    let known = value.parse().ok().and_then(Free::of);
                    save.free = known.unwrap_or(save.free);
                }
                // A device that is behind hands on each of these lines it was sent.
                ("swift", _) => save.swift.extend(value.split(' ').filter_map(|id| id.parse::<u32>().ok())),
                ("intact", _) => save.intact.extend(value.split(' ').filter_map(|id| id.parse::<u32>().ok())),
                ("sky", _) => {
                    let done = value.parse().ok().filter(|done| *done < 1_000);
                    save.sky = done.unwrap_or(0).max(save.sky);
                }
                ("table", _) => table = value,
                ("found", _) => found = Some(value),
                ("heard", _) => save.heard = value.split_whitespace().map(String::from).collect(),
                ("told", _) => save.told = Some(value.split_whitespace().map(String::from).collect()),
                ("unheard", _) => save.unheard = Some(value.split_whitespace().map(String::from).collect()),
                ("said", _) => {
                    let mut words = value.split_whitespace().map(String::from);
                    save.said = words.next().map(|language| (language, words.collect()));
                }
                ("bought", _) if let Some(paid) = named_number(value) => save.bought.extend([paid]),
                ("done", _) => save.done = value.split_whitespace().map(String::from).collect(),
                ("count", _) if let Some(count) = named_number(value) => save.counts.extend([count]),
                ("favour", _) if let Some((id, stand)) = favour(value) => {
                    let known = save.favours.entry(id).or_insert(stand);
                    *known = stand.max(*known);
                }
                ("chosen", _) => chosen = value,
                ("days", _) => save.days = value.split(' ').filter_map(|day| day.parse().ok()).collect(),
                ("week", _) if let Some(week) = pair(value) => save.weeks.extend([week]),
                ("best", _) if let Some(best) = points(value) => save.best.extend([best]),
                ("hard", _) if let Some(hard) = points(value) => save.hard.extend([hard]),
                _ => drop(save.later.lines.insert(line.into())),
            }
        }
        // Before it had its own word the sound was off for the music too.
        save.settings.music = music.unwrap_or(save.settings.sound);
        for ware in chosen.split(' ').filter_map(named) {
            if save.bought.contains_key(ware.name) {
                save.choose(ware.skin);
            }
        }
        save.table = read_table(table).unwrap_or(save.table);
        let mixed =
            chosen.split(' ').filter_map(|word| Colours::named(word.strip_prefix("colours-")?)).next_back();
        save.home.colours = mixed.filter(|one| save.has_colours(*one)).unwrap_or(save.home.colours);
        let words = || found.iter().flat_map(|words| words.split_whitespace());
        save.parts = GIFTS.into_iter().filter(|part| words().any(|word| word == *part)).collect();
        // Before 2.0 that was the last planet of the first galaxy. Who has won the last one has it by that.
        save.parts.remove("end");
        let is_known =
            |word: &&str| GIFTS.contains(word) || word.parse::<Skill>().is_ok() || *word == "guard";
        save.later.found = words().filter(|word| !is_known(word)).map(String::from).collect();
        // 1.4.0 did not count.
        save.forgot = save.forgot.max(u32::from(save.unheard.is_some()));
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
        if before {
            save.take_over();
        }
        save.light();
        save.go_on();
        // Before `rules 6` there were no lessons.
        if rules < 6 {
            save.heard.extend(lesson::known(&save));
        }
        save
    }

    /// Back to the first start. Only the settings stay. Where others have this save too they follow.
    pub fn anew(&mut self) {
        let Self { settings, outside, .. } = *self;
        let round = self.round + u32::from(outside);
        *self = Self { settings, outside, round, ..Self::read("", &[]) };
    }

    /// What the best wins prove. Before 2.0 nothing else told of it.
    fn light(&mut self) {
        for planet in planets() {
            let Some(state) = self.won.get(&planet.id).filter(|_| self.has_played(planet)) else { continue };
            // Nothing tells whether it was the hard one: the lower number holds for both.
            let par = [Some(planet), planet.hard.as_deref()].into_iter().flatten().filter_map(|one| one.par);
            let proven = [par.min().is_some_and(|par| state.turn < par), state.lost[PLAYER as usize] == 0];
            for (list, _) in [&mut self.swift, &mut self.intact].into_iter().zip(proven).filter(|one| one.1) {
                list.insert(planet.id);
            }
        }
    }

    /// From the map of eight systems: what its planets gave and which of them were open.
    fn take_over(&mut self) {
        let won: Vec<u32> = EIGHT
            .iter()
            .flat_map(|(_, planets)| planets.iter().map(|(id, _)| *id))
            .filter(|id| match find(planets(), *id) {
                Some(planet) => self.has_won(planet),
                None => self.best.contains_key(id) || self.hard.contains_key(id),
            })
            .collect();
        for (needs, planets) in EIGHT {
            let mut open = needs <= won.len();
            for (id, gift) in planets {
                if won.contains(id) {
                    match gift.parse() {
                        Ok(skill) => drop(self.kept.insert(skill)),
                        Err(_) => self.parts.extend(GIFTS.into_iter().find(|part| part == gift)),
                    }
                } else if open && find(rules::planets(), *id).is_some() {
                    self.open.insert(*id);
                }
                open &= won.contains(id);
            }
        }
    }

    /// The game speaks this language now. What was said last, in another one, counts as not heard: true if there was
    /// something.
    pub fn speaks(&mut self, language: &str) -> bool {
        let said = self.said.take_if(|(said, _)| said != language);
        if let Some((_, words)) = &said {
            for list in [&mut self.heard].into_iter().chain(&mut self.told) {
                list.retain(|word| !words.contains(word));
            }
        }
        said.is_some()
    }

    /// Everything counts as not heard: talks, what the ring explains, lessons, the ends.
    pub fn unhear(&mut self) {
        let heard = std::mem::take(&mut self.heard).into_iter();
        self.unheard.get_or_insert_default().extend(heard.filter(|word| word.starts_with("start")));
        self.forgot += 1;
        self.told = self.told.take().map(|_| BTreeSet::new());
        self.said = None;
    }

    /// Whether there is nothing that could come anew.
    pub fn is_unheard(&self) -> bool {
        self.heard.is_empty() && (self.unheard.is_some() || self.best.is_empty() && self.hard.is_empty())
    }

    /// What the match that runs has told, if it tells all of its planet again.
    pub fn retold(&self) -> Option<&BTreeSet<String>> {
        self.told.as_ref().filter(|_| self.settings.retold)
    }

    fn close(&mut self, key: &str, head: &str, lines: &[&str], levels: &[Level], rules: u32) {
        if key == "won" {
            return self.keep(head, &lines.iter().map(|line| format!("{line}\n")).collect::<String>());
        }
        let Some((id, mut terms)) = terms(head) else { return };
        let level = find(levels, id).cloned();
        let of_sky = || sky::Place::of(id).map(sky::Place::level);
        let made = || Free::of(id).map(Free::level).or_else(|| week::of(id).map(weekly)).or_else(of_sky);
        let Some(level) = level.or_else(made) else { return };
        // With `rules 4` all planets have other maps: the moves on the old ones do not fit.
        if rules < 4 && find(&[], id).is_some() {
            terms.scenery = scenery(&level);
        }
        // With `rules 10` no unit stands on its own base, and land that is cut off needs room for one. Rivals play by
        // it, and what they do is not in the text. With `rules 11` a new unit goes onto land of a rival. Some planets
        // have had another map since.
        let is_redrawn = REDRAWN.iter().any(|(planet, since)| *planet == id && rules < *since);
        let lines = if rules < 11 || is_redrawn { &[] } else { lines };
        let game = replay(Match::with(&level, terms), lines);
        *(if key == "match" { &mut self.playing } else { &mut self.aside }) = game;
    }

    /// How a planet was won: its number, and its state as text.
    pub(crate) fn keep(&mut self, planet: &str, state: &str) {
        match (planet.parse(), state.replace(GUARD, "").parse()) {
            (Ok(id), Ok(state)) => drop(self.won.insert(id, state)),
            _ => drop(self.later.won.insert(planet.into(), state.into())),
        }
    }

    /// This match gets the screen. One that is no try leaves a try as it is, and the other way round.
    pub(crate) fn put(&mut self, game: Match) {
        let left = [self.playing.take(), self.aside.take()].into_iter().flatten();
        self.aside = left.into_iter().find(|left| left.is_try() != game.is_try());
        self.playing = Some(game);
    }

    /// Gives the screen to the try, or to the other match. False, and nothing changes: there is none.
    pub(crate) fn bring(&mut self, is_try: bool) -> bool {
        if let Some(game) = self.aside.take_if(|game| game.is_try() == is_try) {
            self.put(game);
        }
        self.playing.as_ref().is_some_and(|game| game.is_try() == is_try)
    }

    /// The match that was left and is no try, whether it has the screen or not.
    pub(crate) fn left(&self) -> Option<&Match> {
        [&self.playing, &self.aside].into_iter().flatten().find(|game| !game.is_try())
    }

    /// How a level looks that is no planet of the map, to this player.
    pub(crate) fn free_scenery(&self, level: &Level) -> Scenery {
        Scenery { home: self.home, ..scenery(level).with(self.look) }
    }

    /// Whether this planet is won, by itself or as the level of 1.1 that had its place.
    pub fn has_won(&self, planet: &Level) -> bool {
        let has = |id: &u32| self.won.contains_key(id);
        self.has_played(planet) || has(&planet.id) || planet.was.as_ref().is_some_and(has)
    }

    /// Whether it was won in this game: who comes from 1.1 has not met what it teaches now.
    pub fn has_played(&self, planet: &Level) -> bool {
        let is_done = |place: sky::Place| place.galaxy < self.sky;
        self.has_points(planet.id) || sky::Place::of(planet.id).is_some_and(is_done)
    }

    pub(crate) fn has_points(&self, id: u32) -> bool {
        [&self.best, &self.hard].iter().any(|list| list.contains_key(&id))
    }

    /// The solar systems of the open sky that are won.
    pub fn systems_of_sky(&self) -> u32 {
        let last = |place: &sky::Place| place.planet + 1 == sky::PLANETS && self.has_points(place.id());
        self.sky * sky::SYSTEMS + sky::Place::all(self.sky).filter(last).count() as u32
    }

    /// Once all planets of a galaxy of the open sky are won it only counts, and the next one is the open one.
    pub(crate) fn go_on(&mut self) {
        while sky::Place::all(self.sky).all(|place| self.has_points(place.id())) {
            self.sky += 1;
        }
        let now = self.sky;
        let stays = |id: u32| sky::Place::of(id).is_none_or(|place| place.galaxy == now);
        self.best.retain(|id, _| stays(*id));
        self.hard.retain(|id, _| stays(*id));
        self.swift.retain(|id| stays(*id));
        self.intact.retain(|id| stays(*id));
        let number = |word: &String| word.trim_start_matches(char::is_alphabetic).parse().ok();
        self.heard.retain(|word| number(word).is_none_or(stays));
    }

    /// The map of this player: the open sky begins once all planets made by hand are won, and goes as far as he has come.
    pub(crate) fn reach(&self) {
        let is_open = self.sky > 0 || planets().iter().all(|planet| self.has_won(planet));
        sky::reach(if is_open { self.sky + 1 } else { 0 });
    }

    /// The planet as the map shows it: as the best match left it, else as it begins.
    pub fn stands<'a>(&'a self, planet: &'a Level) -> &'a State {
        self.won.get(&planet.id).unwrap_or(&planet.first)
    }

    /// Whether this planet of the map can be played: those before it are won, or its galaxy is open.
    pub fn is_open(&self, planet: &Level) -> bool {
        let galaxy = || sky::galaxies().iter().find(|galaxy| galaxy.planets.contains(&planet.id));
        let open = match &planet.after[..] {
            [] => galaxy().is_some_and(|galaxy| self.galaxies_won(galaxy) >= galaxy.needs),
            after => after.iter().all(|id| self.has_won_number(*id)),
        };
        open || self.open.contains(&planet.id) || self.has_won(planet)
    }

    /// How many of the galaxies that open this one are won.
    pub fn galaxies_won(&self, galaxy: &Galaxy) -> usize {
        let won = |one: &&Galaxy| galaxy.after.contains(&one.id) && self.has_won_number(one.last());
        sky::galaxies().iter().filter(won).count()
    }

    /// Whether the galaxy is won that puts this up for sale.
    pub fn sells(&self, ware: &Ware) -> bool {
        galaxies().iter().any(|galaxy| galaxy.id == ware.after && self.has_won_number(galaxy.last()))
    }

    /// How this stands for the player.
    pub fn offer(&self, ware: &Ware) -> Offer {
        match ware.price.checked_sub(self.purse()) {
            _ if self.owns(ware) => Offer::Bought,
            _ if !self.sells(ware) => Offer::Closed,
            Some(short) if short > 0 => Offer::Short(short),
            _ => Offer::Open,
        }
    }

    /// Bought, or come with a win.
    pub fn owns(&self, ware: &Ware) -> bool {
        self.bought.contains_key(ware.name) || ware.price == 0 && self.sells(ware)
    }

    /// Pays for it. False, and nothing changes, if it cannot be bought: this is the only way to buy.
    pub fn buy(&mut self, ware: &'static Ware) -> bool {
        let is_open = self.offer(ware) == Offer::Open;
        if is_open {
            self.bought.insert(ware.name.into(), ware.price);
        }
        is_open
    }

    /// Matches that begin from now on show it. One that runs keeps its look.
    pub fn choose(&mut self, skin: Skin) {
        match skin {
            Skin::Units(units) => self.look.units = units,
            Skin::Buildings(buildings) => self.look.buildings = buildings,
            Skin::Planet(home) => self.home = home,
            Skin::Colours(colours) => self.home.colours = colours,
        }
    }

    /// The planets that free play can stand on: that of ice, and what was bought. Colours bought alone come on ice.
    pub(crate) fn homes(&self) -> impl Iterator<Item = Home> {
        let home = |ware: &Ware| match ware.skin {
            _ if !self.bought.contains_key(ware.name) => None,
            Skin::Planet(home) => Some(home),
            Skin::Colours(colours) => Some(Home { colours, ..Home::default() }),
            _ => None,
        };
        [Home::default()].into_iter().chain(WARES.iter().filter_map(home))
    }

    /// Those of ice are there for nothing, those of a race come with its planet.
    pub fn has_colours(&self, colours: Colours) -> bool {
        let gives = |ware: &&Ware| match ware.skin {
            Skin::Planet(home) => home.colours == colours,
            Skin::Colours(one) => one == colours,
            _ => false,
        };
        colours == Colours::default()
            || WARES.iter().filter(gives).any(|ware| self.bought.contains_key(ware.name))
    }

    /// Whether it is the one that is chosen.
    pub fn uses(&self, skin: Skin) -> bool {
        match skin {
            Skin::Units(units) => self.look.units == units,
            Skin::Buildings(buildings) => self.look.buildings == buildings,
            Skin::Planet(home) => self.home.ground == home.ground,
            Skin::Colours(colours) => self.home.colours == colours,
        }
    }

    pub(crate) fn has_won_number(&self, id: u32) -> bool {
        find(&[], id).is_some_and(|planet| self.has_won(planet))
    }

    /// What the won planets gave, each by its word: skills, parts of free play. The end comes with the last galaxy.
    pub fn given(&self) -> Vec<&'static str> {
        let won = planets().iter().filter(|planet| self.has_won(planet));
        let mut given: Vec<_> = won.filter_map(|planet| planet.gives.as_deref()).collect();
        let end = galaxies().iter().all(|galaxy| self.has_won_number(galaxy.last()));
        let more = self.parts.iter().copied().chain(end.then_some("end"));
        for word in more {
            if !given.contains(&word) {
                given.push(word);
            }
        }
        given
    }

    /// The skills among it, in the order of the tree. Each brings those before it in its chain: the galaxy that gives
    /// them may have been left out.
    pub fn found(&self) -> Vec<Skill> {
        if let Some(skills) = &self.tested.skills {
            return skills.clone();
        }
        let given = self.given().into_iter().filter_map(|word| word.parse().ok());
        let whole = |skill| std::iter::successors(Some(skill), |skill: &Skill| skill.before());
        let found: BTreeSet<Skill> = given.chain(self.kept.iter().copied()).flat_map(whole).collect();
        found.into_iter().collect()
    }

    /// Ends the match on this level, if the player has won it, and keeps all it brought.
    pub fn win(&mut self, level: &Level) -> Option<Win> {
        self.note();
        // Before the win brings others.
        self.ask_favours();
        let game = self.playing.take_if(|game| game.winner() == Some(PLAYER))?;
        self.note_win(&game, level);
        let (id, par) = (level.id, played(level, game.is_hard()).par);
        let score = Score::of(&game, par);
        if id >= FREE {
            return Some(Win { score, coins: 0, gives: None, with: Vec::new() });
        }
        let open = |save: &Save| -> Vec<u32> {
            sky::planets().iter().filter(|planet| save.is_open(planet)).map(|planet| planet.id).collect()
        };
        let (coins, given, before) = (self.coins(), self.given(), open(self));
        let found = self.found();
        let best = self.best.get(&id).max(self.hard.get(&id));
        let better = match par {
            Some(_) => best.is_none_or(|best| score.points() > *best),
            // A level of 1.1: the quickest win.
            None => self.won.get(&id).is_none_or(|before| game.state().turn < before.turn),
        };
        if better && id < sky::SKY {
            self.won.insert(id, game.state().clone());
            self.later.won.remove(&id.to_string());
        }
        if par.is_some() {
            if par.is_some_and(|par| score.turns.count <= par) {
                self.swift.insert(id);
            }
            if score.units.count == 0 {
                self.intact.insert(id);
            }
            let list = if game.is_hard() { &mut self.hard } else { &mut self.best };
            let kept = list.entry(id).or_default();
            *kept = score.points().max(*kept);
        }
        self.go_on();
        self.reach();
        self.opened.extend(open(self).iter().filter(|id| !before.contains(id)));
        let gives = self.given().into_iter().find(|word| {
            !given.contains(word) && word.parse().ok().is_none_or(|skill: Skill| !found.contains(&skill))
        });
        let mut with = self.found();
        with.retain(|skill| !found.contains(skill) && gives != Some(skill.to_string().as_str()));
        Some(Win { score, coins: self.coins() - coins, gives, with })
    }
}

/// A planet and its score.
fn points(value: &str) -> Option<(u32, u32)> {
    pair(value).filter(|(_, points)| (10..=100).contains(points))
}

fn pair(value: &str) -> Option<(u32, u32)> {
    let (one, other) = value.split_once(' ')?;
    Some((one.parse().ok()?, other.parse().ok()?))
}

fn named(ware: &str) -> Option<&'static Ware> {
    WARES.iter().find(|known| known.name == ware)
}

/// A thing and what was paid for it, or what is counted and how often it was there.
fn named_number(value: &str) -> Option<(String, u32)> {
    let (name, number) = value.split_once(' ')?;
    Some((name.into(), number.parse().ok()?))
}

/// A favour and how far it is.
fn favour(value: &str) -> Option<(String, Stand)> {
    let (id, stand) = value.split_once(' ')?;
    Some((id.into(), stand.parse().ok()?))
}

/// The map before the line `map`: how many planets had to be won for a system, its planets in the order they
/// opened, and what each gave.
const EIGHT: [(usize, &[(u32, &str)]); 8] = [
    (0, &[(31, "rank2"), (32, "panels"), (33, "drill")]),
    (3, &[(34, ""), (35, "rank3")]),
    (3, &[(36, "crossing"), (37, "again")]),
    (3, &[(38, "harvest"), (39, "deep")]),
    (3, &[(40, "tower"), (41, "high")]),
    (7, &[(42, "free"), (43, "size6")]),
    (7, &[(44, "rivals3"), (45, "sharp3")]),
    (13, &[(46, "end")]),
];

/// The planets whose map is another one, and since which `rules`: no unit begins on spires or outside its land, and all
/// panels of The heart lie near Red.
const REDRAWN: [(u32, u32); 5] = [(32, 12), (33, 12), (35, 12), (43, 12), (41, 13)];

/// A skill of the time before the line `rules`. No level has it any more.
const GUARD: &str = " guard";

/// What stands behind `match`: the number of the level, then how the match began. A look nobody knows is basalt on ice:
/// it is no reason to lose the match.
fn terms(head: &str) -> Option<(u32, Terms)> {
    let head = head.replace(GUARD, "");
    let mut words = head.split(' ');
    let id = words.next()?.parse().ok()?;
    let mut terms = Terms::default();
    let Scenery { looks, home, north } = &mut terms.scenery;
    while let Some(word) = words.next() {
        match word {
            "hard" => terms.hard = true,
            "easier" => terms.easier = true,
            "seats" => {
                let seats = read_seats(words.next()?)?;
                let taken = seats.iter().filter(|seat| **seat != Seat::Nobody).count();
                if taken != Free::of(id)?.rivals as usize {
                    return None;
                }
                terms.seats = Some(seats);
            }
            "land" => terms.goal = Some(read_goal(words.next()?)?),
            "fog" => terms.fog = true,
            // before buildings and units could differ: the planet was that of the first rival
            "races" => {
                for look in &mut *looks {
                    *look = Race::named(words.next()?).unwrap_or_default().into();
                }
                *home = Home::of(&looks[PLAYER as usize + 1..]);
            }
            "looks" => {
                for look in &mut *looks {
                    *look = read_look(words.next()?)?;
                }
            }
            "planet" => *home = Home::named(words.next()?).unwrap_or_default(),
            "north" => *north = true,
            "found" => terms.found = Some(words.by_ref().map(str::parse).collect::<Result<_, _>>().ok()?),
            _ => return None,
        }
    }
    Some((id, terms))
}

/// Those of the three places, `2/person/nobody`.
fn read_seats(word: &str) -> Option<[Seat; 3]> {
    let seat = |word: &str| match word {
        "nobody" => Some(Seat::Nobody),
        "person" => Some(Seat::Person),
        _ => word.parse().ok().filter(|sharp| (1..=3).contains(sharp)).map(Seat::Rival),
    };
    word.split('/').map(seat).collect::<Option<Vec<_>>>()?.try_into().ok()
}

fn seats(seats: [Seat; 3]) -> String {
    let word = |seat| match seat {
        Seat::Nobody => "nobody".into(),
        Seat::Person => "person".into(),
        Seat::Rival(sharp) => sharp.to_string(),
    };
    seats.map(word).join("/")
}

/// Buildings and units. What nobody knows is basalt.
fn read_look(word: &str) -> Option<Look> {
    let (buildings, units) = word.split_once('/')?;
    Some(Look {
        buildings: Race::named(buildings).unwrap_or_default(),
        units: Dress::named(units).unwrap_or_default(),
    })
}

fn look(Look { buildings, units }: Look) -> String {
    format!(" {}/{}", buildings.name(), units.name())
}

/// A share of the land, `80`, or so many rounds to hold out, `hold-12`.
fn read_goal(word: &str) -> Option<Goal> {
    if let Some(rounds) = word.strip_prefix("hold-") {
        return rounds.parse().ok().filter(|rounds| *rounds > 0).map(Goal::Hold);
    }
    let percent = word.parse().ok().filter(|percent| (1..=100).contains(percent))?;
    Some(Goal::Land { percent, turns: 3 })
}

fn goal(goal: Goal) -> String {
    match goal {
        Goal::Land { percent, .. } => percent.to_string(),
        Goal::Hold(rounds) => format!("hold-{rounds}"),
        Goal::Energy(_) | Goal::Ore(_) => unreachable!("no table asks for it"),
    }
}

/// What stands behind `table`: who sits there, what wins, three looks, and `fog` if it is on.
fn read_table(line: &str) -> Option<Table> {
    let mut words = line.split(' ');
    let seats = read_seats(words.next()?).filter(|seats| seats.iter().any(|seat| *seat != Seat::Nobody))?;
    let goal = read_goal(words.next()?)?;
    let looks: Vec<Look> = words.by_ref().take(3).filter_map(read_look).collect();
    Some(Table { seats, looks: looks.try_into().ok()?, goal, fog: words.next() == Some("fog") })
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
    // The save has noted it already.
    game.feats = Feats::default();
    Some(game)
}

fn command(line: &str) -> Option<Command> {
    let words: Vec<&str> = line.split(' ').collect();
    let at = |i: usize| words[i].parse().ok();
    Some(match words[..] {
        ["move", _, _] => Command::Move { from: at(1)?, to: at(2)? },
        ["unit", _] => Command::Unit(at(1)?),
        ["unit", _, _] => Command::Beyond { at: at(1)?, base: at(2)? },
        ["rank", _] => Command::Rank(at(1)?),
        ["panels", _] => Command::Panels(at(1)?),
        ["drill", _] => Command::Drill(at(1)?),
        ["tower", _] => Command::Tower(at(1)?),
        ["high", _] => Command::High(at(1)?),
        ["learn", _, skill] => Command::Learn(at(1)?, skill.parse().ok()?),
        ["again", _] => Command::Again(at(1)?),
        ["barter", _] => Command::Barter(at(1)?),
        ["end"] => Command::End,
        _ => return None,
    })
}

impl Save {
    /// What travels to the other devices of the player, but for the seconds: they alone are no reason to write.
    pub fn progress(&self) -> String {
        let mut text = String::new();
        self.write_progress(&mut text).expect("a text takes all");
        text
    }

    /// The same with them.
    pub fn sent(&self) -> String {
        format!("played {}\n{}", self.seconds(), self.progress())
    }

    pub fn seconds(&self) -> u32 {
        self.played as u32
    }

    fn write_progress(&self, f: &mut String) -> fmt::Result {
        writeln!(f, "rules 13\nmap 2")?;
        for (key, times) in [("round", self.round), ("forgot", self.forgot)] {
            if times > 0 {
                writeln!(f, "{key} {times}")?;
            }
        }
        write_list(f, "open", &self.open)?;
        write_list(f, "heard", &self.heard)?;
        if let Some(before) = &self.unheard {
            writeln!(f, "unheard{}", listed(before))?;
        }
        let skills = self.found().into_iter().map(|skill| skill.to_string());
        let given = self.given();
        let parts = GIFTS.iter().filter(|part| given.contains(part)).map(|part| part.to_string());
        write_list(f, "found", skills.chain(parts).chain(self.later.found.iter().cloned()))?;
        self.bought.iter().try_for_each(|(ware, price)| writeln!(f, "bought {ware} {price}"))?;
        write_list(f, "done", &self.done)?;
        self.counts.iter().try_for_each(|(what, times)| writeln!(f, "count {what} {times}"))?;
        self.favours.iter().try_for_each(|(id, stand)| writeln!(f, "favour {id} {stand}"))?;
        write_list(f, "days", &self.days)?;
        for (key, list) in [("week", &self.weeks), ("best", &self.best), ("hard", &self.hard)] {
            list.iter().try_for_each(|(planet, points)| writeln!(f, "{key} {planet} {points}"))?;
        }
        write_list(f, "swift", &self.swift)?;
        write_list(f, "intact", &self.intact)?;
        if self.sky > 0 {
            writeln!(f, "sky {}", self.sky)?;
        }
        self.later.lines.iter().try_for_each(|line| writeln!(f, "{line}"))?;
        self.won.iter().try_for_each(|(planet, state)| writeln!(f, "won {planet}\n{state}."))?;
        self.later.won.iter().try_for_each(|(planet, state)| writeln!(f, "won {planet}\n{state}."))
    }
}

impl fmt::Display for Save {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let word = |on| if on { "on" } else { "off" };
        writeln!(f, "sound {}", word(self.settings.sound))?;
        writeln!(f, "music {}", word(self.settings.music))?;
        writeln!(f, "motion {}", self.settings.motion.map_or("system", word))?;
        writeln!(f, "rival {}", self.settings.rival)?;
        writeln!(f, "follow {}", word(self.settings.follow))?;
        writeln!(f, "north {}", word(self.settings.north))?;
        writeln!(f, "language {}", self.settings.language.unwrap_or("system"))?;
        writeln!(f, "talks {}", if self.settings.retold { "every" } else { "once" })?;
        writeln!(f, "service {}", self.settings.service.map_or("never", word))?;
        writeln!(f, "free {}", self.free.number())?;
        let Table { seats, looks, goal, fog } = self.table;
        let (looks, fog) = (looks.map(look).concat(), if fog { " fog" } else { "" });
        writeln!(f, "table {} {}{looks}{fog}", self::seats(seats), self::goal(goal))?;
        if self.outside {
            writeln!(f, "outside")?;
        }
        if self.played >= 1. {
            writeln!(f, "played {}", self.seconds())?;
        }
        if let Some(told) = &self.told {
            writeln!(f, "told{}", listed(told))?;
        }
        if let Some((language, words)) = &self.said {
            writeln!(f, "said {language} {}", words.join(" "))?;
        }
        let is_colours = |ware: &&Ware| matches!(ware.skin, Skin::Colours(_));
        let chosen = WARES.iter().filter(|ware| !is_colours(ware) && self.uses(ware.skin));
        let mixed =
            (self.home != self.home.ground.home()).then(|| format!("colours-{}", self.home.colours.name()));
        write_list(f, "chosen", chosen.map(|ware| ware.name.to_owned()).chain(mixed))?;
        f.write_str(&self.progress())?;
        for (key, game) in [("left", &self.aside), ("match", &self.playing)] {
            game.iter().try_for_each(|game| write_match(f, key, game))?;
        }
        Ok(())
    }
}

/// Each with a blank before it.
fn listed(words: impl IntoIterator<Item = impl fmt::Display>) -> String {
    words.into_iter().map(|word| format!(" {word}")).collect()
}

/// Nothing in it, no line.
fn write_list(
    f: &mut impl fmt::Write,
    key: &str,
    words: impl IntoIterator<Item = impl fmt::Display>,
) -> fmt::Result {
    let words = listed(words);
    if words.is_empty() { Ok(()) } else { writeln!(f, "{key}{words}") }
}

fn write_match(f: &mut fmt::Formatter, key: &str, game: &Match) -> fmt::Result {
    let Terms { seats, goal, fog, hard, easier, found, scenery } = game.terms();
    write!(f, "{key} {}", game.level())?;
    write!(f, "{}{}", if *hard { " hard" } else { "" }, if *easier { " easier" } else { "" })?;
    if let Some(seats) = seats {
        write!(f, " seats {}", self::seats(*seats))?;
    }
    if let Some(goal) = goal {
        write!(f, " land {}", self::goal(*goal))?;
    }
    write!(f, "{}", if *fog { " fog" } else { "" })?;
    // Without it all are basalt on ice, as in a save from before there were races.
    if *scenery != Scenery::default() {
        write!(f, " looks{} planet {}", scenery.looks.map(look).concat(), scenery.home.name())?;
        write!(f, "{}", if scenery.north { " north" } else { "" })?;
    }
    if let Some(found) = found {
        write!(f, " found{}", found.iter().map(|skill| format!(" {skill}")).collect::<String>())?;
    }
    writeln!(f)?;
    for (i, command) in game.kept().iter().enumerate() {
        match command {
            Command::Move { from, to } => writeln!(f, "move {from} {to}")?,
            Command::Unit(at) => writeln!(f, "unit {at}")?,
            Command::Beyond { base, at } => writeln!(f, "unit {at} {base}")?,
            Command::Rank(at) => writeln!(f, "rank {at}")?,
            Command::Panels(at) => writeln!(f, "panels {at}")?,
            Command::Drill(at) => writeln!(f, "drill {at}")?,
            Command::Tower(at) => writeln!(f, "tower {at}")?,
            Command::High(at) => writeln!(f, "high {at}")?,
            Command::Learn(at, skill) => writeln!(f, "learn {at} {skill}")?,
            Command::Again(at) => writeln!(f, "again {at}")?,
            Command::Barter(at) => writeln!(f, "barter {at}")?,
            Command::End => writeln!(f, "{}", if game.has_passed(i) { "on" } else { "end" })?,
        }
    }
    writeln!(f, ".")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::match_::begin;
    use crate::place::Shared;
    use rules::{Side, campaign, read_levels};

    const LEVEL: &str = "level 18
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

    /// Wins a planet of the open sky: what it brought.
    fn win_far(save: &mut Save, place: sky::Place) -> Win {
        let mut level = place.level();
        assert!(save.is_open(&level) && !save.has_won(&level), "{place:?}");
        level.first.winner = Some(PLAYER);
        save.playing = Some(Match::with(&level, Terms::default()));
        save.win(&level).unwrap()
    }

    /// There it was the last planet of Home, and who has won that one has it in the save.
    #[test]
    fn the_end_of_1_5_does_not_take_the_end_away() {
        let last = planets().iter().find(|planet| planet.gives.as_deref() == Some("end")).unwrap();
        let others = planets().iter().filter(|planet| planet.id != last.id);
        let won: String = others.map(|planet| format!("best {} 90\n", planet.id)).collect();
        let mut save = Save::read(&format!("map 2\nfound rank2 free end\n{won}"), &[]);
        assert!(save.given().contains(&"free") && !save.given().contains(&"end"));
        let mut level = last.clone();
        level.first.winner = Some(PLAYER);
        save.playing = Some(Match::with(&level, Terms::default()));
        assert_eq!(save.win(last).unwrap().gives, Some("end"));
        assert!(Save::read(&save.to_string(), &[]).given().contains(&"end"));
    }

    #[test]
    fn the_open_sky_begins_after_the_last_planet_and_is_kept_in_numbers() {
        let by_hand = planets().len();
        let won = |count: usize| -> String {
            planets()[..count].iter().map(|planet| format!("best {} 90\n", planet.id)).collect()
        };
        let read = |text: &str| {
            let save = Save::read(&format!("map 2\n{text}"), &[]);
            save.reach();
            (save, sky::planets().len())
        };
        assert_eq!(read(&won(by_hand - 1)).1, by_hand);
        let (mut save, count) = read(&won(by_hand));
        assert_eq!((count, sky::galaxies().len()), (by_hand + 12, galaxies().len() + 4));
        // The first system opens, then two in any order, then the last one, each for a coin.
        let (coins, all) = (save.coins(), save.all_coins());
        let [first, last] = [0, 9].map(|at| sky::Place::all(0).nth(at).unwrap());
        assert!(save.is_open(&first.level()) && !save.is_open(&last.level()));
        for (at, place) in sky::Place::all(0).enumerate() {
            let win = win_far(&mut save, place);
            assert_eq!((win.coins, win.gives), (u32::from(at % 3 == 2), None));
            save = read(&save.to_string()).0;
            assert_eq!(save.coins() as usize, coins as usize + (at + 1) / 3);
        }
        // Of a galaxy that is complete only its number stays, and the next one is there.
        assert_eq!((save.sky, save.all_coins(), sky::planets().len()), (1, all, by_hand + 24));
        let text = save.to_string();
        assert!(text.contains("\nsky 1\n") && !text.contains(" 1000"), "{text}");
        assert!(save.has_won(&last.level()));
        let next = sky::Place { galaxy: 1, ..first };
        win_far(&mut save, next);
        // A device that is behind takes nothing away.
        let (behind, _) = read(&format!("{}best {} 90\n", won(by_hand), last.id()));
        let mut joined = read(&behind.to_string()).0;
        joined.join(save);
        assert_eq!((joined.sky, joined.coins()), (1, coins + 4));
        assert!(joined.has_won(&next.level()) && !joined.best.contains_key(&last.id()));
        // A match there goes on.
        joined.playing = Some(Match::start(&sky::Place { planet: 1, ..next }.level()));
        assert_eq!(read(&joined.to_string()).0.playing.unwrap().level(), next.id() + 1);
    }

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
        let kept = text.lines().find(|line| line.starts_with("match 34 hard easier ")).unwrap();
        assert!(kept.ends_with(" found rank2 panels drill"), "{text}");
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
        let of = |text: &str| Save::read(text, &[]).playing.unwrap().scenery();
        let text = save.to_string();
        assert_eq!(of(&text), scenery(&level));
        assert_ne!(of(&text), Scenery::default());
        let kept = |words: &str| of(&format!("match {} hard{words} found rank2\n.\n", level.id));
        assert_eq!(kept(""), Scenery::default(), "from before there were races");
        let [red, yellow, green, blue] =
            [Race::Basalt, Race::Tether, Race::Shell, Race::Keep].map(Look::from);
        let looks = [red, yellow, green, blue];
        let old = Scenery { looks, home: Home::MOOR, north: false };
        assert_eq!(
            kept(" races basalt tether shell keep"),
            old,
            "from before buildings and units could differ"
        );
        let red = Look { buildings: Race::Saucer, units: Dress::Keep };
        let mixed = Scenery { looks: [red, yellow, green, blue], home: Home::SAND, north: false };
        let text = " looks saucer/keep tether/tether shell/shell keep/keep planet sand";
        let moss = Home { colours: Colours::Moss, ..Home::SAND };
        let other = Scenery { home: moss, north: true, ..mixed };
        for (text, scenery) in [(text.into(), mixed), (format!("{text}/moss north"), other)] {
            assert_eq!(kept(&text), scenery);
            let game = Match::with(&level, Terms { scenery, ..Terms::default() });
            let save = Save { playing: Some(game), ..Save::default() }.to_string();
            assert!(save.contains(&format!("{text}\n")), "{save}");
        }
    }

    #[test]
    fn what_was_bought_is_kept_by_name_at_the_price_it_had() {
        let won: String =
            [31, 32, 33, 47, 34, 48, 49].map(|id| format!("best {id} 90\nhard {id} 90\n")).concat();
        let read = |more: &str| Save::read(&format!("map 2\n{won}{more}"), &[]);
        let old = read("");
        assert_eq!((old.purse(), old.bought.len()), (old.coins(), 0));
        assert_eq!((old.look, old.home), (Look::default(), Home::ICE));
        let sold: Vec<&str> = WARES.iter().filter(|ware| old.sells(ware)).map(|ware| ware.name).collect();
        assert_eq!(sold, ["keep-units", "keep-buildings", "keep-planet"], "Obsidian is won");

        let new = read(
            "chosen keep-units moon-planet keep-buildings\nbought keep-units 2\nbought moon-planet 5\nbought keep-planet 1\n",
        );
        let kept = Save::read(&new.to_string(), &[]);
        for save in [new, kept] {
            let paid = [("keep-planet", 1), ("keep-units", 2), ("moon-planet", 5)];
            assert_eq!(save.bought, paid.map(|(ware, price)| (ware.into(), price)).into());
            assert_eq!(save.purse(), save.coins() - 8, "what was paid, not what it costs now");
            let look = Look { units: Dress::Keep, buildings: Race::Basalt };
            assert_eq!((save.look, save.home), (look, Home::ICE), "only what was bought can be chosen");
        }
        for ware in &WARES {
            let mut save = Save { bought: [(ware.name.into(), ware.price)].into(), ..Save::default() };
            save.choose(ware.skin);
            let read = Save::read(&save.to_string(), &[]);
            assert_eq!((read.look, read.home), (save.look, save.home), "{}", ware.name);
            assert!(read.uses(ware.skin), "{}", ware.name);
            let is_later = matches!(ware.skin, Skin::Colours(_)) || ware.price == 0;
            assert!(is_later || galaxies().iter().any(|galaxy| galaxy.id == ware.after), "{}", ware.name);
        }
        let mix =
            |more: &str| read(&format!("chosen saucer-planet colours-lava\nbought saucer-planet 4\n{more}"));
        let mixed = mix("bought keep-planet 4\n");
        assert_eq!(mixed.home, Home { colours: Colours::Lava, ..Home::MOSS });
        assert_eq!(Save::read(&mixed.to_string(), &[]).home, mixed.home);
        assert_eq!(mix("").home, Home::MOSS, "the colours of a planet that was not bought");
    }

    #[test]
    fn nothing_is_bought_twice_without_coins_or_before_its_galaxy_is_won() {
        let ware = |name: &str| WARES.iter().find(|ware| ware.name == name).unwrap();
        let [units, buildings, planet, saucer] =
            ["keep-units", "keep-buildings", "keep-planet", "saucer-units"].map(ware);
        let won = |ids: &[u32]| -> String {
            ids.iter().map(|id| format!("best {id} 90\nhard {id} 90\n")).collect()
        };
        let mut save = Save::read(&format!("map 2\n{}", won(&[31, 32, 33, 47, 34, 48])), &[]);
        assert_eq!((save.purse(), save.offer(units), save.buy(units)), (12, Offer::Closed, false));
        save.best.insert(49, 90);
        for (ware, offer, bought, left) in [
            (saucer, Offer::Closed, false, 13),
            (units, Offer::Open, true, 7),
            (units, Offer::Bought, false, 7),
            (buildings, Offer::Short(3), false, 7),
            (planet, Offer::Open, true, 3),
        ] {
            assert_eq!(
                (save.offer(ware), save.buy(ware), save.purse()),
                (offer, bought, left),
                "{}",
                ware.name
            );
        }
        assert_eq!(save.bought, [("keep-planet".into(), 4), ("keep-units".into(), 6)].into());
        assert_eq!(save.look, Look::default(), "to buy is not to use");
    }

    #[test]
    fn a_new_match_shows_what_is_chosen_and_one_that_runs_keeps_its_look() {
        let own = Look { units: Dress::Tether, buildings: Race::Shell };
        let free = Free { size: 5, rivals: 2, sharp: 3, planet: 7 }.number();
        for (level, hard) in [(34, false), (34, true), (free, false)] {
            let play = |look: Look| {
                let mut shared = Shared::new(None);
                shared.levels.extend(Free::of(level).map(Free::level));
                shared.save.look = look;
                assert!(begin(&mut shared, level, hard, false));
                shared.save.choose(Skin::Units(Dress::Saucer));
                let game = shared.save.playing.as_mut().unwrap();
                for _ in 0..3 {
                    game.send(Command::End).unwrap();
                    while game.rival().is_some() {}
                }
                let read = Save::read(&shared.save.to_string(), &shared.levels).playing.unwrap();
                assert_eq!(read.scenery().looks[0], look);
                assert_eq!(
                    read.scenery().looks[1..],
                    scenery(played(find(&shared.levels, level).unwrap(), hard)).looks[1..]
                );
                read.state().clone()
            };
            assert_eq!(play(own), play(Look::default()), "a rival does the same");
        }
    }

    #[test]
    fn free_play_stands_on_the_planet_that_is_chosen_and_the_campaign_does_not() {
        let free = Free { size: 5, rivals: 2, sharp: 1, planet: 471 };
        let begun = |save: &Save, number: u32| {
            let mut shared = Shared::new(Some(&save.to_string()));
            shared.set_free(Free::of(number));
            assert!(begin(&mut shared, number, false, false));
            shared.save
        };
        let game = |save: &Save| save.playing.as_ref().unwrap().scenery();
        for planet in 0..30 {
            assert_eq!(game(&begun(&Save::default(), Free { planet, ..free }.number())).home, Home::ICE);
        }
        let ice = begun(&Save::default(), free.number());
        let sold = || WARES.iter().filter(|ware| matches!(ware.skin, Skin::Planet(_)));
        assert_eq!(sold().count(), 5);
        for ware in sold() {
            let Skin::Planet(home) = ware.skin else { unreachable!() };
            let mut save = Save { bought: [(ware.name.into(), ware.price)].into(), ..Save::default() };
            save.choose(ware.skin);
            let mut save = begun(&save, free.number());
            assert_eq!(game(&save), Scenery { home, ..game(&ice) }, "the rivals keep their races");
            let [here, there] = [&save, &ice].map(|save| save.playing.as_ref().unwrap().state());
            assert_eq!(here, there, "the same number is the same match");
            save.choose(Skin::Planet(Home::ICE));
            let left = Save::read(&save.to_string(), &[]);
            assert_eq!((left.home, game(&left).home), (Home::ICE, home), "one that was left goes on there");

            save.choose(ware.skin);
            assert_eq!(game(&begun(&save, 34)), scenery(find(planets(), 34).unwrap()));
        }
    }

    #[test]
    fn a_look_nobody_knows_does_not_lose_the_match() {
        let head =
            "match 34 hard looks moon/keep keep/moon basalt/basalt basalt/basalt planet cheese found rank2";
        let game = Save::read(&format!("rules 11\n{head}\nend\n.\n"), &[]).playing.unwrap();
        let Scenery { looks: [red, yellow, ..], home, .. } = game.scenery();
        assert_eq!(red, Look { buildings: Race::Basalt, units: Dress::Keep });
        assert_eq!(yellow, Look { buildings: Race::Keep, units: Dress::Basalt });
        assert_eq!((home, game.kept().len()), (Home::ICE, 1));
    }

    #[test]
    fn a_match_by_other_rules_begins_anew() {
        let kept = |head: &str, lines: &str| {
            let save = Save::read(&format!("best 31 90\n{head}\n{lines}end\n.\n"), &campaign());
            assert_eq!(save.best[&31], 90);
            save.playing.unwrap().kept().len()
        };
        assert_eq!(
            kept("match 16 found rank2 guard panels", "learn 0 guard\n"),
            0,
            "Guard is no skill any more"
        );
        for id in [16, 31, 4110001] {
            assert_eq!(kept(&format!("rules 10\nmatch {id}"), ""), 0, "nobody bought onto a rival's land");
            assert_eq!(kept(&format!("rules 11\nmatch {id}"), ""), 1);
        }
    }

    #[test]
    fn a_match_on_an_old_map_begins_anew_and_nothing_else_is_lost() {
        let read = |rules: u32, id: u32| {
            let text = format!(
                "best 31 90\nhard 31 80\nfound rank2\nrules {rules}\nmatch {id} hard found rank2\nend\n.\n"
            );
            Save::read(&text, &[])
        };
        for planet in planets() {
            let old = read(3, planet.id);
            let game = old.playing.as_ref().unwrap();
            assert_eq!((game.level(), game.kept().len()), (planet.id, 0), "{}", planet.id);
            assert!(game.terms().hard && game.terms().found == Some(vec![Skill::Rank2]), "{}", planet.id);
            assert_eq!(game.scenery(), scenery(planet), "{}", planet.id);
            assert_eq!((old.best[&31], old.hard[&31], old.found()), (90, 80, vec![Skill::Rank2]));
            let since = REDRAWN.iter().find(|(id, _)| *id == planet.id).map_or(11, |(_, since)| *since);
            for rules in 11..=13 {
                let kept = read(rules, planet.id).playing.unwrap().kept().len();
                assert_eq!(kept, usize::from(rules >= since), "{} by rules {rules}", planet.id);
            }
        }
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
            assert!(save.is_open(planet), "{} is open in its turn", planet.id);
            let win = win(&mut save, planet, false, 2);
            assert_eq!((win.score.points(), win.coins), (94, planet.coins));
            // The end of all comes with the last planet, whatever that one gives.
            gifts.extend(win.gives.filter(|gift| *gift != "end"));
        }
        let all = planets()
            .iter()
            .filter_map(|planet| planet.gives.as_deref())
            .filter(|gift| *gift != "end")
            .count();
        assert_eq!(
            (gifts.len(), save.coins()),
            (all, planets().iter().map(|planet| planet.coins).sum::<u32>())
        );
        save.opened.sort_unstable();
        let mut all: Vec<u32> = planets()[1..].iter().map(|planet| planet.id).collect();
        all.sort_unstable();
        let by_hand = save.opened.iter().copied().filter(|id| *id < sky::SKY);
        assert!(by_hand.eq(all), "each opened once: {:?}", save.opened);
        assert!(save.given().contains(&"end"), "every galaxy is won");
        for (hard, lost, coins) in [(true, 3, 1), (true, 0, 0), (false, 1, 0), (false, 9, 0)] {
            for planet in planets() {
                let win = win(&mut save, planet, hard, lost);
                assert_eq!((win.coins, win.gives), (coins, None));
            }
        }
        let read = Save::read(&save.to_string(), &[]);
        assert_eq!(read.coins(), planets().iter().map(|planet| planet.coins + 1).sum::<u32>());
        for planet in planets() {
            assert_eq!((read.best[&planet.id], read.hard[&planet.id]), (97, 100));
            assert_eq!(read.stands(planet).lost[0], 0, "as the best match left it");
        }
    }

    #[test]
    fn a_win_names_the_skills_that_come_along() {
        let mut moon = find(planets(), 78).unwrap().clone();
        moon.first.winner = Some(PLAYER);
        let mut save = Save { playing: Some(Match::start(&moon)), ..Save::default() };
        let win = save.win(&moon).unwrap();
        assert_eq!((win.gives, win.with), (Some("barter"), vec![Skill::Salvage]));
    }

    #[test]
    fn nobody_loses_a_skill_whose_planet_gives_another_now() {
        use Skill::{Landing, Panels, Ram, Rank2, Walk};
        let found = |text: &str| Save::read(text, &campaign()).found();
        let state = &planets()[0].first;
        for won in ["best 31 90\n", "hard 31 90\n", &format!("won 1\n{state}.\n")] {
            assert_eq!(found(won), [Rank2, Panels], "{won}");
            assert_eq!(found(&Save::read(won, &campaign()).to_string()), [Rank2, Panels], "kept: {won}");
        }
        assert_eq!(found("best 31 90\nbest 32 90\n"), [Rank2, Panels]);
        assert_eq!(found(""), []);
        assert_eq!(found("found landing\n"), [Walk, Ram, Landing], "with all before it in its chain");
        let new = Save { best: [(31, 90)].into(), ..Save::default() };
        assert_eq!(found(&new.to_string()), [Rank2], "who begins now finds the panels on Garni");
    }

    /// The planets of the map that can be played.
    fn open(save: &Save) -> Vec<u32> {
        planets().iter().filter(|planet| save.is_open(planet)).map(|planet| planet.id).collect()
    }

    #[test]
    fn a_galaxy_opens_the_next_and_two_of_three_the_last() {
        let open = |won: &[u32]| {
            let won: String = won.iter().map(|id| format!("best {id} 90\n")).collect();
            open(&Save::read(&format!("map 2\n{won}"), &[]))
        };
        assert_eq!(open(&[]), [31]);
        assert_eq!(open(&[31]), [31, 32]);
        let home = [31, 32, 33];
        assert_eq!(open(&home), [31, 32, 33, 47]);
        assert_eq!(open(&[&home[..], &[47]].concat()), [31, 32, 33, 47, 34, 48], "two in any order");
        assert_eq!(open(&[&home[..], &[47, 48]].concat()), [31, 32, 33, 47, 34, 48]);
        let keep = [&home[..], &[47, 48, 34, 49]].concat();
        assert_eq!(open(&keep), [31, 32, 33, 47, 34, 48, 49, 38, 39, 51, 52]);
        let one = [&keep[..], &[38, 39, 50]].concat();
        assert!(!open(&one).contains(&40));
        let two = [&one[..], &[52, 42, 43, 45]].concat();
        assert!([40, 44].iter().all(|id| open(&two).contains(id)) && !open(&two).contains(&36));
        assert_eq!(Save::read("best 31 9\nbest\nbest 31\n", &[]).best.len(), 0, "no such one");
    }

    #[test]
    fn the_last_galaxy_opens_the_next_cloud_and_three_of_four_its_last() {
        crate::unwritten::on_whole_map(opens_in_turn);
    }

    fn opens_in_turn() {
        let open = |won: &[&str]| {
            let won = galaxies().iter().filter(|galaxy| won.contains(&&*galaxy.id));
            let won: String = won.flat_map(|one| &one.planets).map(|id| format!("best {id} 90\n")).collect();
            let save = Save::read(&format!("map 2\n{won}"), &[]);
            let begins = |one: &&Galaxy| save.is_open(find(planets(), one.planets[0]).unwrap());
            galaxies().iter().filter(begins).map(|one| &*one.id).collect::<Vec<_>>()
        };
        let home = ["tuff", "obsidian", "galena", "amber", "flint", "granite"];
        assert_eq!(open(&home[..3]), home[..5]);
        assert_eq!(open(&home[..5]), home);
        let lost = ["jet", "slate", "mica", "pyrite", "pumice", "onyx"];
        let won = |more: usize| open(&[&home[..], &lost[..more]].concat());
        assert_eq!(won(1), [&home[..], &lost[..5]].concat());
        assert_eq!(won(3), won(1));
        assert_eq!(won(4), [&home[..], &lost[..]].concat());
        assert_eq!(won(6), [&home[..], &lost[..], &["salt"]].concat());
    }

    /// The lines as 1.5 wrote them.
    #[test]
    fn a_save_of_1_5_opens_as_it_was() {
        let won = |place: usize, turn: u32, lost: u32| {
            let mut state = planets()[place].first.clone();
            (state.turn, state.lost[PLAYER as usize]) = (turn, lost);
            state.winner = Some(PLAYER);
            format!("won {}\n{state}.\n", planets()[place].id)
        };
        let text = [
            "rules 13\nmap 2\nheard did-drag start31\nfound rank2 panels drill\nbought keep-units 6\n".into(),
            "best 31 100\nbest 32 88\nbest 33 97\nbest 47 75\nhard 31 91\n".into(),
            won(0, 2, 0) + &won(1, 5, 0) + &won(2, 3, 1) + &won(3, 4, 5),
        ]
        .concat();
        let save = Save::read(&text, &[]);
        let same = |save: &Save| {
            assert_eq!((save.coins(), save.purse()), (5, 0));
            assert_eq!(save.best, [(31, 100), (32, 88), (33, 97), (47, 75)].into());
            assert_eq!(save.hard, [(31, 91)].into());
            assert_eq!(open(save), [31, 32, 33, 47, 34, 48]);
            assert_eq!((&save.swift, &save.intact), (&[31, 33].into(), &[31, 32].into()));
        };
        same(&save);
        same(&Save::read(&save.to_string(), &[]));
    }

    /// Saves from the map of eight systems.
    #[test]
    fn nothing_is_lost_when_the_galaxies_come() {
        let old = |won: &[u32]| -> String { won.iter().map(|id| format!("best {id} 90\n")).collect() };
        let twice = |text: &str| Save::read(&Save::read(text, &[]).to_string(), &[]);
        // After Tuff four systems were open.
        let save = twice(&old(&[31, 32, 33]));
        assert_eq!(open(&save), [31, 32, 33, 47, 34, 38, 36, 40]);
        // Seven planets won, one of them hard, and Free play found.
        let won = [31, 32, 33, 36, 37, 38, 39, 42];
        let text = format!("rules 2\nfound rank2 crossing\n{}hard 39 80\n", old(&won));
        let save = twice(&text);
        assert!([34, 40, 43, 44].iter().all(|id| open(&save).contains(id)), "{:?}", open(&save));
        use Skill::{Again, Crossing, Deep, Drill, Harvest, Panels, Rank2};
        let mut skills = save.found();
        skills.sort_unstable();
        let mut all = [Rank2, Panels, Drill, Crossing, Again, Harvest, Deep];
        all.sort_unstable();
        assert_eq!(skills, all);
        assert!(save.given().contains(&"free") && save.given().contains(&"size6"));
        assert_eq!(save.coins(), 10);
        // The last planet of all was on that map too.
        let save = twice(&format!("{}hard 46 70\n", old(&[46])));
        assert_eq!((save.coins(), save.given()), (3, vec!["end"]));
    }
}
