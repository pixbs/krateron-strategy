//! The test menu: any planet, any talk, any end at once. Only a game that runs for a tester has it, `Game::tester`. What
//! it changes is a save of its own, and nothing of that is kept, achieved, ranked, sent or joined. Its words stand here,
//! in English only: `docs/words.md`.

use kit::column::Place as Area;
use kit::key::{Form, Key as Cap, State as Look, Touch};
use kit::plate::Told;
use kit::{Picture, Tone, plate, text};
use rules::{Galaxy, Level, Side, Skill, State, galaxies, planets};

use crate::match_::{Match, PLAYER};
use crate::place::{Frame, Go, Main, Place, Row as Keys, Shared, places};
use crate::play::hud::Zones;
use crate::save::Save;
use crate::scenes::Scene;
use crate::space::{Camera, draw_stars};
use crate::words::{self, word};
use crate::{Control, Input, Key, Player, Service, Sound, settings, story, title};

/// Ore or energy at a tap.
const MORE: i32 = 50;
/// The points of a planet that the menu has won.
const POINTS: u32 = 90;

/// Free at both ends of a row.
const FREE: i32 = 8;
/// From the screen to the rows, and from them to the keys.
const EDGE: i32 = 12;
/// How high a row is at most. A finger needs 44 points.
const ROW: i32 = 34;
/// Large letters above the rows, and what is free below them.
const HEAD: i32 = 34;
/// More rows than this stand in two columns.
const COLUMN: usize = 7;
/// Where a row would be lower than this there are three.
const LEAST: i32 = 20;
/// Pictures a second of the star and the night.
const BEAT: f64 = 12.;

/// What the menu gives or takes, whatever is won. None: nothing.
#[derive(Default)]
pub struct Tested {
    pub skills: Option<Vec<Skill>>,
    pub coins: Option<u32>,
}

/// What is the player's own, put aside while the save of the menu is open.
pub(crate) struct Own {
    save: String,
    /// One that the shell has not got yet.
    pub unsaved: Option<String>,
    pub asks: Vec<String>,
    pub service: Option<(Service, Player)>,
    pub stranger: bool,
    /// The last save that came from outside meanwhile.
    pub there: Option<String>,
}

impl Shared {
    /// From here on all happens in a save of its own, which begins as a copy. The device has nothing for it.
    fn put_aside(&mut self) {
        if self.own.is_none() {
            self.own = Some(Own {
                save: self.save.to_string(),
                unsaved: self.output.save.take(),
                asks: std::mem::take(&mut self.asks),
                service: self.service.take(),
                stranger: std::mem::take(&mut self.stranger),
                there: None,
            });
        }
    }

    /// The player's save is back as it was, and what came from outside is for it.
    fn bring_back(&mut self) {
        let Some(own) = self.own.take() else { return };
        let Shared { save, levels, last, .. } = Shared::new(Some(&own.save));
        (self.save, self.levels, self.last, self.news) = (save, levels, last, None);
        (self.asks, self.service, self.stranger) = (own.asks, own.service, own.stranger);
        (self.output.save, self.comes) = (Some(own.save), own.there);
        words::kept(self.save.settings.language);
        self.settle();
    }
}

/// The word of its key in both pauses. None: nobody tests.
pub(crate) fn word(shared: &Shared) -> Option<&'static str> {
    shared.tester.then(|| if shared.own.is_some() { "Test save" } else { "Test" })
}

/// Wins all planets up to this one, or closes it and all behind it.
fn reach(save: &mut Save, id: u32) {
    let Some(at) = planets().iter().position(|planet| planet.id == id) else { return };
    if !save.has_won(&planets()[at]) {
        for planet in planets()[..=at].iter().filter(|planet| !save.has_won(planet)).collect::<Vec<_>>() {
            save.best.insert(planet.id, POINTS);
        }
        return;
    }
    for planet in &planets()[at..] {
        for id in [Some(planet.id), planet.was].into_iter().flatten() {
            save.won.remove(&id);
            save.later.won.remove(&id.to_string());
        }
        save.best.remove(&planet.id);
        save.hard.remove(&planet.id);
        save.open.remove(&planet.id);
    }
}

/// The match that runs.
fn running(shared: &Shared) -> Option<&Match> {
    shared.save.playing.as_ref().filter(|game| game.winner().is_none())
}

/// Ore and energy of all own realms.
fn stock(state: &State) -> [i32; 2] {
    let own = state.stores.iter().filter(|(at, _)| state.tiles[**at].side == Some(PLAYER));
    own.fold([0; 2], |[ore, energy], (_, store)| [ore + store.ore, energy + store.energy])
}

fn give(state: &mut State, [ore, energy]: [i32; 2]) {
    let State { stores, tiles, .. } = state;
    for (_, store) in stores.iter_mut().filter(|(at, _)| tiles[**at].side == Some(PLAYER)) {
        store.ore += ore;
        store.energy += energy;
    }
}

/// What is said on a planet: the moments, each with who speaks first. Those of the hard match behind them, if it has
/// others.
fn talks(planet: &'static Level) -> Vec<(bool, &'static str, String)> {
    let mut all: Vec<(bool, &str, String)> = Vec::new();
    for (hard, level) in [(false, Some(planet)), (true, planet.hard.as_deref())] {
        for say in level.iter().flat_map(|level| &level.says) {
            if !all.iter().any(|(_, moment, _)| *moment == say.moment) {
                all.push((hard, &say.moment, say.who.to_string()));
            }
        }
    }
    all
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Menu,
    /// The solar systems, for their planets or for what is said there.
    Systems {
        talks: bool,
    },
    Planets {
        system: usize,
        talks: bool,
    },
    /// What is said on this planet.
    Talks {
        system: usize,
        planet: usize,
    },
}

impl Page {
    fn name(self) -> &'static str {
        match self {
            Page::Menu => "Test",
            Page::Systems { talks: false } => "Planets",
            Page::Systems { talks: true } => "Talks",
            Page::Planets { system, .. } => story::galaxy(&galaxies()[system]),
            Page::Talks { planet, .. } => story::planet(planets()[planet].id),
        }
    }

    /// The page it was opened from.
    fn back(self) -> Option<Page> {
        match self {
            Page::Menu => None,
            Page::Systems { .. } => Some(Page::Menu),
            Page::Planets { talks, .. } => Some(Page::Systems { talks }),
            Page::Talks { system, .. } => Some(Page::Planets { system, talks: true }),
        }
    }

    fn rows(self, shared: &Shared) -> Vec<Row> {
        let save = &shared.save;
        let row = |name: &str, more: String, act| Row { name: name.into(), more, on: false, act };
        let won = |ids: &[u32]| ids.iter().filter(|id| save.has_won_number(**id)).count();
        match self {
            Page::Menu => {
                let all: Vec<u32> = planets().iter().map(|planet| planet.id).collect();
                let none = String::new;
                let mut rows = vec![
                    row(
                        "Planets",
                        format!("{} of {}", won(&all), all.len()),
                        Act::Open(Page::Systems { talks: false }),
                    ),
                    row("Talks", none(), Act::Open(Page::Systems { talks: true })),
                ];
                if let Some(game) = running(shared) {
                    let [ore, energy] = stock(game.state());
                    let rival = game.state().sides.iter().find(|side| **side != PLAYER);
                    rows.push(row("Win", none(), Act::End(PLAYER)));
                    rows.extend(rival.map(|rival| row("Lose", none(), Act::End(*rival))));
                    rows.push(row("50 ore", ore.to_string(), Act::Give([MORE, 0])));
                    rows.push(row("50 energy", energy.to_string(), Act::Give([0, MORE])));
                }
                rows.extend([
                    row("All skills", save.found().len().to_string(), Act::Skills(true)),
                    row("No skills", none(), Act::Skills(false)),
                    row("All coins", save.purse().to_string(), Act::Coins(true)),
                    row("No coins", none(), Act::Coins(false)),
                    row("Speed", none(), Act::Speed),
                ]);
                rows.extend(shared.own.is_some().then(|| row("My own save", none(), Act::Own)));
                rows
            }
            Page::Systems { talks } => {
                let system = |(system, galaxy): (usize, &'static Galaxy)| {
                    // Three columns have no room for how many there are.
                    let more = if talks { String::new() } else { won(&galaxy.planets).to_string() };
                    row(story::galaxy(galaxy), more, Act::Open(Page::Planets { system, talks }))
                };
                galaxies().iter().enumerate().map(system).collect()
            }
            Page::Planets { system, talks } => {
                let here = |(_, planet): &(usize, &Level)| galaxies()[system].planets.contains(&planet.id);
                let planet = |(at, planet): (usize, &Level)| {
                    let act = match talks {
                        true => Act::Open(Page::Talks { system, planet: at }),
                        false => Act::Reach(planet.id),
                    };
                    Row {
                        on: !talks && save.has_won(planet),
                        ..row(story::planet(planet.id), String::new(), act)
                    }
                };
                planets().iter().enumerate().filter(here).map(planet).collect()
            }
            Page::Talks { planet, .. } => {
                let planet = &planets()[planet];
                let all = talks(planet);
                // Two columns on a phone have room for the moment, not for who speaks.
                let who = |who: String| if all.len() > COLUMN { String::new() } else { who };
                let talk = |(hard, moment, name): (bool, &'static str, String)| {
                    row(moment, who(name), Act::Talk { level: planet.id, hard, moment })
                };
                all.iter().cloned().map(talk).collect()
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Open(Page),
    Reach(u32),
    End(Side),
    Give([i32; 2]),
    Skills(bool),
    Coins(bool),
    Talk { level: u32, hard: bool, moment: &'static str },
    Speed,
    Own,
}

struct Row {
    name: String,
    /// At its right end: how much is there, who speaks.
    more: String,
    on: bool,
    act: Act,
}

struct Plan {
    /// The middle of the title and the top of its letters.
    head: [i32; 2],
    /// The last one is the star.
    places: Vec<Area>,
}

impl Plan {
    fn of(zones: &Zones, page: Page, count: usize) -> Self {
        let star = places(zones, Main::Outside(1), Keys::None, &Told::default()).main[0];
        // Lying, the star stands to the right of the rows.
        let (width, low) = if zones.upright {
            (zones.width, star[1] - 8)
        } else {
            (star[0], zones.height - zones.bottom.max(EDGE))
        };
        let top = if zones.upright { zones.top + 9 } else { EDGE } + HEAD;
        let columns = match if count > COLUMN || page == Page::Menu { 2 } else { 1 } {
            2 if (low - top) / (count.div_ceil(2) as i32) < LEAST => 3,
            columns => columns,
        };
        let rows = count.div_ceil(columns) as i32;
        let high = ((low - top) / rows.max(1)).min(ROW.max((44. / zones.points).ceil() as i32));
        let edge = if columns == 3 { EDGE / 3 } else { EDGE };
        let wide = ((width - 2 * edge) / columns as i32).min(if columns == 1 { 200 } else { 150 });
        let [x, y] = [(width - columns as i32 * wide) / 2, top + (low - top - rows * high) / 2];
        let (wides, columns) = (wide, columns);
        let cell = |i: usize| {
            let [column, row] = [i % columns, i / columns].map(|at| at as i32);
            [x + column * wides, y + row * high, wides, high]
        };
        Self { head: [width / 2, y - HEAD], places: (0..count).map(cell).chain([star]).collect() }
    }

    fn at(&self, (x, y): (i32, i32)) -> Option<usize> {
        let hit = |[left, top, width, height]: &Area| {
            (*left..left + width).contains(&x) && (*top..top + height).contains(&y)
        };
        self.places.iter().position(hit)
    }
}

/// Rows and the star by their place, the star last.
#[derive(Default)]
pub(crate) struct Test {
    page: Page,
    /// The finger that is down, and what it came down on.
    held: Option<(u32, Option<usize>)>,
    /// Under the pointer, or with the focus of the keys.
    over: Option<usize>,
    go: Option<Go>,
    /// Seconds since it was opened, for the star and the night.
    time: f64,
}

impl Test {
    fn plan(&self, shared: &Shared) -> Plan {
        Plan::of(&Zones::new(&shared.screen), self.page, self.page.rows(shared).len())
    }

    fn tap(&mut self, shared: &mut Shared, at: usize) {
        shared.output.sounds.push(Sound::Tap);
        let Some(act) = self.page.rows(shared).get(at).map(|row| row.act) else { return self.back() };
        match act {
            Act::Open(page) => (self.page, self.over) = (page, None),
            Act::Speed => self.go = Some(Go::Speed),
            Act::Own => {
                shared.bring_back();
                self.go = Some(title::start(shared));
            }
            _ => {
                shared.put_aside();
                self.change(shared, act);
                // Who waits below looks at the save again.
                shared.came += 1;
            }
        }
    }

    fn change(&mut self, shared: &mut Shared, act: Act) {
        let game = shared.save.playing.as_mut().filter(|game| game.winner().is_none());
        match act {
            Act::Reach(planet) => reach(&mut shared.save, planet),
            Act::End(side) => {
                if let Some(game) = game {
                    game.force(|state| state.winner = Some(side));
                    self.go = Some(if game.is_try() { Go::Try } else { Go::Left });
                }
            }
            Act::Give(more) => {
                if let Some(game) = game {
                    game.force(|state| give(state, more));
                }
            }
            Act::Skills(all) => {
                let skills = if all { Skill::ALL.to_vec() } else { Vec::new() };
                if let Some(game) = game {
                    game.force(|state| state.own_skills[PLAYER as usize] = Some(skills.clone()));
                }
                shared.save.tested.skills = Some(skills);
            }
            Act::Coins(all) => {
                shared.save.tested.coins = Some(if all { shared.save.all_coins() } else { 0 });
            }
            Act::Talk { level, hard, moment } => {
                let planet = planets().iter().find(|planet| planet.id == level);
                let planet = planet.map(|planet| crate::match_::played(planet, hard));
                let pages = planet.map(|planet| story::all(planet, shared.save.look.buildings));
                shared.tale = pages.into_iter().flatten().filter(|page| page.moment == moment).collect();
                self.go = Some(Go::Play { level, hard });
            }
            Act::Open(_) | Act::Speed | Act::Own => {}
        }
    }

    fn back(&mut self) {
        match self.page.back() {
            Some(page) => (self.page, self.over) = (page, None),
            None => self.go = Some(Go::Back),
        }
    }

    fn draw(&self, shared: &Shared, picture: &mut Picture) {
        draw_stars(picture, &Camera { at: [0.; 2], zoom: 1. }, self.time);
        let Plan { head: [x, y], places } = self.plan(shared);
        text::centred(picture, self.page.name(), x, y, true, Tone::Snow);
        let touch = |at: usize| match () {
            () if self.held == self.held.map(|(id, _)| (id, Some(at))) && self.held.is_some() => {
                Touch::Pressed
            }
            () if self.over == Some(at) => Touch::Over,
            () => Touch::None,
        };
        let rows = self.page.rows(shared);
        let star = Cap {
            word: word!("key.back"),
            form: Form::Star,
            state: Look::Next,
            touch: touch(rows.len()),
            ms: self.time * 1000.,
            ..Cap::default()
        };
        star.draw(picture, places[rows.len()]);
        for (at, (row, [x, y, wide, high])) in rows.iter().zip(places).enumerate() {
            let ground = match touch(at) {
                _ if row.on => Some(Tone::Snow),
                Touch::None => None,
                _ => Some(Tone::Shade),
            };
            if let Some(ground) = ground {
                plate::cut(picture, [x + 1, y + 1, wide - 2, high - 2], ground, 3);
            }
            let line = y + (high - 9) / 2;
            text::line(
                picture,
                &row.name,
                x + FREE,
                line,
                false,
                if row.on { Tone::Night } else { Tone::Snow },
            );
            let right = x + wide - FREE - text::width(&row.more, false);
            text::line(picture, &row.more, right, line, false, Tone::Glacier);
        }
    }
}

impl Place for Test {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        let zones = Zones::new(&shared.screen);
        let under = |x, y| self.plan(shared).at(zones.pixel(x, y));
        let count = self.page.rows(shared).len() + 1;
        match input {
            Input::Press { id, x, y } if self.held.is_none() => {
                (self.held, self.over) = (Some((id, under(x, y))), None);
            }
            Input::Release { id, x, y } => {
                let under = under(x, y);
                let held = self.held.take_if(|(held, _)| *held == id).and_then(|(_, at)| at);
                if let Some(at) = held.filter(|at| under == Some(*at)) {
                    self.tap(shared, at);
                }
            }
            Input::Cancel { id } => {
                self.held.take_if(|(held, _)| *held == id);
            }
            Input::Hover { x, y } => self.over = under(x, y),
            Input::Key(Key::Back) => self.back(),
            Input::Key(Key::Next | Key::Down) => self.over = Some(self.over.map_or(0, |at| (at + 1) % count)),
            Input::Key(Key::Up) => self.over = Some(self.over.map_or(0, |at| (at + count - 1) % count)),
            Input::Key(Key::Accept) => {
                if let Some(at) = self.over {
                    self.tap(shared, at);
                }
            }
            _ => {}
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let beat = (self.time * BEAT) as u64;
        self.time += if shared.still { 0. } else { seconds };
        let fresh = shared.stale || (self.time * BEAT) as u64 != beat;
        if fresh {
            self.draw(shared, picture);
        }
        let next = (!shared.still).then(|| (1. - (self.time * BEAT).fract()) / BEAT + 1e-4);
        Frame { fresh, next, go: self.go.take() }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let names = self.page.rows(shared).into_iter().map(|row| row.name);
        let names = names.chain([word!("key.back").into()]);
        let control = |(name, place)| Control { name, place, on: true };
        names.zip(self.plan(shared).places).map(control).collect()
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn said(&self, shared: &Shared) -> Vec<String> {
        let focus = self.over.and_then(|at| self.page.rows(shared).into_iter().nth(at));
        vec![focus.map_or(String::new(), |row| row.name), self.page.name().into()]
    }
}

/// The menu on this page, with a match that runs.
fn shown(page: Page) -> Box<dyn Place> {
    settings::once(Box::new(Test { page, ..Test::default() }), |shared| {
        shared.tester = true;
        reach(&mut shared.save, 38);
        shared.save.playing = planets().iter().find(|planet| planet.id == 34).map(Match::start);
        shared.put_aside();
    })
}

/// To look at with `cargo x look`. No shell has them: nothing leads there but a tester.
pub(crate) const SCENES: &[Scene] = &[
    ("test", || shown(Page::Menu)),
    ("test-systems", || shown(Page::Systems { talks: false })),
    ("test-planets", || shown(Page::Planets { system: 1, talks: false })),
    ("test-talks", || shown(Page::Talks { system: 1, planet: 4 })),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Game, Screen};

    const OWN: &str = "best 31 90\nbest 32 80\nbest 33 70\nservice on\n";

    fn names(game: &Game) -> Vec<String> {
        game.controls().into_iter().map(|control| control.name).collect()
    }

    /// Some seconds, and nothing goes out.
    fn settle(game: &mut Game) {
        for _ in 0..40 {
            let output = game.frame(0.1);
            assert_eq!((output.save, output.achieved), (None, None));
            assert!(game.asks().is_none() && game.progress().is_none());
        }
    }

    fn tap(game: &mut Game, name: &str) {
        let at = names(game).iter().position(|one| one == name);
        game.input(Input::Control(at.unwrap_or_else(|| panic!("no {name} in {:?}", names(game)))));
    }

    /// On the map, its pause open, connected, and all is handed out and written.
    fn paused(tester: bool) -> Game {
        words::speak("en");
        let mut game = Game::new(Some(OWN));
        if tester {
            game.tester();
        }
        game.input(Input::Service(Some((Service::GameCenter, Player::Own))));
        game.lead(Go::Map);
        (0..40).for_each(|_| drop(game.frame(0.1)));
        tap(&mut game, word!("said.pause"));
        (0..40).for_each(|_| drop(game.frame(0.1)));
        drop(game.asks());
        game.progress();
        game.written();
        drop(game.frame(0.1));
        game.progress();
        game
    }

    #[test]
    fn all_planets_are_won_by_the_menu_and_the_own_save_comes_back_to_the_letter() {
        let mut game = paused(true);
        let own = game.shared.save.to_string();
        tap(&mut game, "Test");
        settle(&mut game);
        assert!(!names(&game).contains(&"My own save".into()), "nothing was changed yet");
        tap(&mut game, "Planets");
        let (system, last) = (galaxies().last().unwrap(), planets().last().unwrap());
        tap(&mut game, story::galaxy(system));
        tap(&mut game, story::planet(last.id));
        settle(&mut game);
        assert!(planets().iter().all(|planet| game.shared.save.has_won(planet)));
        // A tap on one that is won closes it and all behind it.
        tap(&mut game, story::planet(last.id));
        assert_eq!(planets().iter().filter(|planet| !game.shared.save.has_won(planet)).count(), 1);
        (0..2).for_each(|_| tap(&mut game, "Back"));
        for name in ["All skills", "All coins"] {
            tap(&mut game, name);
        }
        let save = &game.shared.save;
        assert!(save.found() == Skill::ALL && save.purse() == save.all_coins());
        for name in ["No skills", "No coins"] {
            tap(&mut game, name);
        }
        assert!(game.shared.save.found().is_empty() && game.shared.save.purse() == 0);
        // A talk, and the match it stands in is won.
        for name in ["Talks", story::galaxy(&galaxies()[0]), story::planet(planets()[1].id), "start"] {
            tap(&mut game, name);
        }
        settle(&mut game);
        let first = story::pages(&planets()[1], "start", Default::default(), Vec::new()).swap_remove(0);
        assert!(game.said().contains(&first.words), "{}", game.said());
        for name in [word!("said.pause"), "Test save"] {
            tap(&mut game, name);
            settle(&mut game);
        }
        tap(&mut game, "50 ore");
        let [ore, _] = stock(running(&game.shared).unwrap().state());
        assert_eq!(ore, stock(&planets()[1].first)[0] + 50);
        tap(&mut game, "Win");
        settle(&mut game);
        assert!(game.shared.save.playing.is_none() && game.shared.save.best[&planets()[1].id] >= 90);
        // The end leads to the map.
        game.lead(Go::Map);
        settle(&mut game);
        // Meanwhile somebody signs out.
        game.input(Input::Service(Some((Service::GameCenter, Player::Nobody))));
        for name in [word!("said.pause"), "Test save"] {
            tap(&mut game, name);
            settle(&mut game);
        }
        tap(&mut game, "My own save");
        let output = game.frame(0.1);
        assert_eq!((output.save.as_deref(), output.achieved), (Some(own.as_str()), None));
        assert_eq!((game.asks(), game.progress()), (None, None));
        assert_eq!(game.shared.save.to_string(), own);
        assert_eq!(game.shared.service, Some((Service::GameCenter, Player::Nobody)));
        settle(&mut game);
    }

    #[test]
    fn what_comes_from_outside_meanwhile_is_for_the_own_save() {
        let mut game = paused(true);
        tap(&mut game, "Test");
        settle(&mut game);
        tap(&mut game, "No coins");
        game.join("rules 13\nmap 2\nbest 34 90\n");
        game.stranger(false);
        assert!(!game.shared.save.best.contains_key(&34));
        tap(&mut game, "My own save");
        game.frame(0.1);
        assert!([31, 34].iter().all(|id| game.shared.save.best.contains_key(id)));
    }

    #[test]
    fn a_match_can_be_lost_at_once() {
        let mut game = Game::new(None);
        game.tester();
        (0..40).for_each(|_| drop(game.frame(0.1)));
        for name in [word!("said.pause"), "Test", "Lose"] {
            tap(&mut game, name);
            (0..40).for_each(|_| drop(game.frame(0.1)));
        }
        assert!(game.shared.save.playing.as_ref().unwrap().winner().is_some_and(|side| side != PLAYER));
        assert!(!names(&game).contains(&word!("said.pause").into()) || game.said().contains("lost"));
    }

    #[test]
    fn without_a_tester_nothing_leads_there() {
        let mut game = paused(false);
        assert!(!names(&game).iter().any(|name| name.starts_with("Test")), "{:?}", names(&game));
        // A scene stays as it is, whoever plays.
        for scene in ["pause", "pause-map"] {
            game = Game::scene(scene).unwrap();
            game.tester();
            game.frame(0.);
            assert!(!names(&game).iter().any(|name| name.starts_with("Test")));
        }
    }

    #[test]
    fn every_row_has_room() {
        let pages = (0..galaxies().len())
            .flat_map(|system| [false, true].map(|talks| Page::Planets { system, talks }))
            .chain([Page::Menu, Page::Systems { talks: false }, Page::Systems { talks: true }])
            .chain((0..planets().len()).map(|planet| Page::Talks { system: 0, planet }));
        let pages: Vec<Page> = pages.collect();
        words::in_each(|| {
            let mut shared = Shared::new(Some(OWN));
            shared.save.playing = Some(Match::start(&planets()[0]));
            shared.put_aside();
            for (width, height, density) in [(780, 1688, 2.), (1170, 1490, 2.), (1440, 900, 1.)] {
                shared.screen = Screen { width, height, density, covered: [0.; 4] };
                for page in &pages {
                    let rows = page.rows(&shared);
                    let plan = Plan::of(&Zones::new(&shared.screen), *page, rows.len());
                    for (row, [_, _, wide, high]) in rows.iter().zip(&plan.places) {
                        let words = [&row.name, &row.more].map(|words| text::width(words, false));
                        assert!(words[0] + words[1] + 2 * FREE + 4 <= *wide, "{page:?}: {} {wide}", row.name);
                        assert!(*high >= 20, "{page:?} on {width} x {height}");
                    }
                }
            }
        });
    }
}
