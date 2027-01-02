//! The game from its first start once more. Nothing takes that back, so it is asked twice, and the second key has to be
//! held. All talks once more is asked here too, once: that takes nothing away. So is the first connection to a service.

use kit::column::Place as Area;
use kit::key::{ALONE, Form, Key as Cap, State, Touch};
use kit::plate::Told;
use kit::{Picture, motion};
use rules::{Level, campaign, planets};

use crate::map;
use crate::match_::find;
use crate::near::Near;
use crate::place::{Frame, Go, Main, News, Place, Row, Shared, places, touch};
use crate::play::hud::Zones;
use crate::play::stage::Stage;
use crate::scenes::Scene;
use crate::settings::{self, PRIVACY};
use crate::space::{Camera, draw_stars};
use crate::story;
use crate::week;
use crate::words::{self, word};
use crate::{Control, Input, Key, Player, Service, Sound};

/// So many seconds the key is held.
const HOLD: f64 = 3.;
/// No picture counts for more: one that comes late does not fill the key.
const MOST: f64 = 0.1;
/// The plate lying.
const WIDE: i32 = 220;
/// Pictures a second of the star and the night.
const BEAT: f64 = 12.;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Step {
    #[default]
    First,
    Hold,
    /// In place of holding, for a screen reader.
    Sure,
    /// The only one before all talks come anew.
    Talks,
    /// The only one before a try on the weekly planet is given up. So many hours until the next one can begin.
    GiveUp(u32),
    /// The only one before the player is connected, and what opens then.
    Connect(Service, Option<&'static str>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Yes,
    Hold,
    /// Out to the privacy policy.
    Privacy,
    Back,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    Finger(u32),
    Key,
}

/// What this player loses.
#[derive(Default)]
struct Gone {
    planets: usize,
    coins: u32,
    skills: usize,
    /// What coins have bought.
    things: usize,
    /// Where the match runs.
    on: Option<Level>,
    /// It is gone on all other devices too.
    everywhere: bool,
}

impl Gone {
    fn of(shared: &Shared) -> Self {
        let save = &shared.save;
        Self {
            planets: News::count(save).0,
            coins: save.purse(),
            skills: save.found().len(),
            things: save.bought.len(),
            on: save.playing.as_ref().and_then(|game| find(&shared.levels, game.level())).cloned(),
            everywhere: shared.leads(),
        }
    }

    fn words(&self) -> String {
        let Self { planets, coins, skills, things, ref on, everywhere } = *self;
        let all: Vec<String> = [
            (planets > 0).then(|| word!("anew.planets", planets = planets)),
            (coins > 0).then(|| word!("anew.coins", coins = coins)),
            (skills > 0).then(|| word!("anew.skills", skills = skills)),
            (things > 0).then(|| word!("anew.bought", things = things)),
            on.as_ref().map(|level| word!("anew.match", planet = story::name(level))),
        ]
        .into_iter()
        .flatten()
        .collect();
        let gone = match &all[..] {
            [] => word!("anew.then").into(),
            all => word!("anew.gone", all = words::commas(all)),
        };
        words::sentences([&gone, if everywhere { word!("anew.all") } else { word!("anew.only") }])
    }
}

struct Plan {
    /// What is asked, and what is said to it.
    told: [String; 2],
    plate: Area,
    /// As a screen reader finds them. Where the last key was stands Back: who taps twice loses nothing.
    keys: Vec<(Item, Area)>,
}

#[derive(Default)]
pub(crate) struct Page {
    gone: Gone,
    step: Step,
    /// What is down, its key, and whether the finger is still there.
    held: Option<(By, Item, bool)>,
    /// Seconds the key was held. None: no picture has come since.
    filled: Option<f64>,
    over: Option<Item>,
    /// The keyboard has put it there, not the pointer.
    focus: bool,
    /// Milliseconds of this step.
    ms: f64,
    /// Seconds of the star and the night.
    time: f64,
    /// `Shared::came` when it was asked.
    came: u32,
    /// The planet that is meant stands behind the question, where it stands on the map.
    behind: Option<Stage>,
    near: Near,
    go: Option<Go>,
}

impl Page {
    pub fn new(shared: &Shared) -> Self {
        Self { gone: Gone::of(shared), came: shared.came, ..Self::default() }
    }

    /// Something came from outside since it was asked, so another thing would be lost than was said: it is asked anew.
    fn is_old(&mut self, shared: &Shared) -> bool {
        let is_old = self.came != shared.came && matches!(self.step, Step::First | Step::Hold | Step::Sure);
        if is_old {
            *self = Self { time: self.time, ..Self::new(shared) };
        }
        is_old
    }

    pub fn talks() -> Self {
        Self { step: Step::Talks, ..Self::default() }
    }

    pub fn give_up(shared: &Shared) -> Self {
        let behind = shared.save.trial().map(|game| Stage::of(game.state(), game.scenery()));
        Self { step: Step::GiveUp(shared.save.hours(shared.now)), behind, ..Self::default() }
    }

    pub fn connect(shared: &Shared, opens: Option<&'static str>) -> Self {
        let service = shared.service.map_or(Service::GameCenter, |(service, _)| service);
        Self { step: Step::Connect(service, opens), ..Self::default() }
    }

    fn plan(&self, zones: &Zones) -> Plan {
        let asked;
        let (name, words) = match self.step {
            Step::Connect(service, _) => {
                asked = word!("service.ask", service = service.name());
                (&*asked, service.tells())
            }
            Step::First => (word!("anew.name"), self.gone.words()),
            Step::Hold => (word!("anew.hold"), word!("anew.then").into()),
            Step::Sure => (word!("anew.sure"), word!("anew.then").into()),
            Step::Talks => (word!("talks.name"), word!("talks.then").into()),
            Step::GiveUp(hours) => (word!("week.give-up"), word!("week.give-up-text", hours = hours)),
        };
        // Yes stands where the first key beside the star stands, Hold where the second one does.
        let main = places(zones, Main::Outside(3), Row::None, &Told::default()).main;
        let star = main[2];
        let told = Told { name, words: &words, ..Told::default() };
        let plate = if zones.upright {
            let [wide, high] = told.size(zones.width - 28);
            [(zones.width - wide) / 2, star[1] - 8 - high, wide, high]
        } else {
            let width = star[0] + 12;
            let [wide, high] = told.size(WIDE.min(width - 20));
            match self.step {
                // Below the planet, as its name on the map.
                Step::GiveUp(_) => {
                    let (middle, top) = map::below(zones);
                    [(middle - wide / 2).max(8), top.min(zones.height - 8 - high), wide, high]
                }
                _ => [(width - wide) / 2, (zones.height - high) / 2, wide, high],
            }
        };
        let keys = match self.step {
            Step::Hold => vec![(Item::Back, star), (Item::Hold, main[1])],
            Step::Connect(..) => vec![(Item::Yes, main[0]), (Item::Privacy, main[1]), (Item::Back, star)],
            _ => vec![(Item::Yes, main[0]), (Item::Back, star)],
        };
        Plan { told: [name.into(), words], plate, keys }
    }

    fn name(&self, item: Item) -> &'static str {
        match item {
            Item::Yes if matches!(self.step, Step::GiveUp(_)) => word!("key.give-up"),
            Item::Yes if matches!(self.step, Step::Connect(..)) => word!("key.connect"),
            Item::Yes => word!("key.yes"),
            Item::Privacy => word!("pause.privacy"),
            Item::Hold => word!("anew.hold"),
            Item::Back => word!("key.back"),
        }
    }

    fn turn(&mut self, step: Step) {
        let gone = std::mem::take(&mut self.gone);
        *self = Self { gone, step, time: self.time, came: self.came, ..Self::default() };
    }

    fn tap(&mut self, shared: &mut Shared, item: Item) {
        match (item, self.step) {
            (Item::Back, _) => self.go = Some(Go::Back),
            (Item::Yes, Step::First) => self.turn(Step::Hold),
            (Item::Yes, Step::Talks) => {
                shared.save.unhear();
                shared.output.save = Some(shared.save.to_string());
                self.go = Some(Go::Back);
            }
            (Item::Yes, Step::GiveUp(_)) => {
                shared.end_try();
                self.go = Some(Go::Week);
            }
            (Item::Yes, Step::Connect(_, opens)) => {
                shared.connect(true);
                shared.asks.extend(opens.map(String::from));
                shared.output.save = Some(shared.save.to_string());
                self.go = Some(Go::Back);
            }
            (Item::Privacy, _) => shared.link = Some(PRIVACY),
            (Item::Yes, _) => return self.start(shared),
            (Item::Hold, _) => return,
        }
        shared.output.sounds.push(Sound::Tap);
    }

    /// Let go too early, or the hand was taken away.
    fn free(&mut self) {
        (self.held, self.filled) = (None, None);
    }

    fn holds(&self) -> bool {
        matches!(self.held, Some((_, Item::Hold, _)))
    }

    fn start(&mut self, shared: &mut Shared) {
        shared.anew();
        shared.output.sounds.push(Sound::Tap);
        self.go = Some(Go::Title);
    }

    fn draw(&mut self, shared: &Shared, zones: &Zones, picture: &mut Picture) {
        draw_stars(picture, &Camera { at: [0.; 2], zoom: 1. }, self.time);
        let (middle, radius) = map::stands(zones);
        if let Some(stage) = self.behind.take() {
            self.near.prepare(0, stage, radius, zones);
        }
        self.near.draw(picture, 0, middle, radius, zones);
        let Plan { told: [name, words], plate, keys } = self.plan(zones);
        Told { name: &name, words: &words, ..Told::default() }.draw(picture, plate);
        for (item, place) in keys {
            let touch = match () {
                () if self.filled.is_some() && item == Item::Hold => Touch::None,
                () if self.held.is_some_and(|(_, held, on)| on && held == item) => Touch::Pressed,
                () if self.over != Some(item) => Touch::None,
                () if self.focus => Touch::Focus,
                () => Touch::Over,
            };
            let key = |sign, word| Cap { sign, word, touch, room: ALONE, ..Cap::default() };
            match item {
                Item::Yes => {
                    let sign = match self.step {
                        Step::Talks => "anew",
                        Step::GiveUp(_) => "close",
                        Step::Connect(..) => "controller",
                        _ => "again",
                    };
                    key(sign, self.name(item)).appear(picture, place, self.ms);
                }
                Item::Privacy => key("privacy", word!("key.privacy")).appear(picture, place, self.ms),
                Item::Hold => {
                    let key = key("again", word!("key.hold"));
                    key.appear(picture, place, self.ms);
                    let [_, y, _, high] = place;
                    let high = high - kit::key::BELOW;
                    let full = (f64::from(high) * (self.filled.unwrap_or(0.) / HOLD).min(1.)).round() as i32;
                    if full > 0 {
                        let mut white = picture.clone();
                        Cap { state: State::Next, ..key }.draw(&mut white, place);
                        let from = (y + high - full) as usize * picture.width;
                        picture.tones[from..].copy_from_slice(&white.tones[from..]);
                    }
                }
                Item::Back => {
                    // It stays from step to step.
                    let is_next = matches!(self.step, Step::Hold | Step::Sure);
                    let ms = if is_next { f64::INFINITY } else { self.ms };
                    let ground = Cap { form: Form::Star, state: State::Next, ..key("", word!("key.back")) };
                    let beat = if shared.still { 0. } else { self.time * 1000. };
                    Cap { ms: beat, ..ground }.appear(picture, place, ms);
                }
            }
        }
    }
}

impl Place for Page {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        if self.is_old(shared) {
            return;
        }
        let zones = Zones::new(&shared.screen);
        let keys = self.plan(&zones).keys;
        let under = |x, y| {
            let (x, y) = zones.pixel(x, y);
            let hit = |[left, top, width, height]: Area| {
                (left..left + width).contains(&x) && (top..top + height).contains(&y)
            };
            keys.iter().find(|(_, place)| hit(*place)).map(|(item, _)| *item)
        };
        let is_down = |id| matches!(self.held, Some((By::Finger(finger), ..)) if finger == id);
        match input {
            Input::Press { id, x, y } if self.held.is_none() => {
                self.free();
                (self.over, self.held) = (None, under(x, y).map(|item| (By::Finger(id), item, true)));
            }
            Input::Move { id, x, y } if is_down(id) => {
                let now = under(x, y);
                if let Some((_, item, on)) = &mut self.held {
                    *on = now == Some(*item);
                    if *item == Item::Hold && !*on {
                        self.free();
                    }
                }
            }
            Input::Release { id, x, y } if is_down(id) => {
                let item = self.held.map(|(_, item, _)| item).filter(|item| under(x, y) == Some(*item));
                self.free();
                if let Some(item) = item {
                    self.tap(shared, item);
                }
            }
            Input::Cancel { id } if is_down(id) => self.free(),
            Input::KeyUp if matches!(self.held, Some((By::Key, ..))) => self.free(),
            Input::Screen(_) | Input::Away(_) if self.held.is_some() => self.free(),
            Input::Hover { x, y } if self.held.is_none() => {
                (self.over, self.focus) = (under(x, y), false);
            }
            Input::Key(Key::Back) => self.tap(shared, Item::Back),
            // Back is the first one.
            Input::Key(Key::Next) if self.held.is_none() => {
                let now = keys.iter().position(|(item, _)| self.over == Some(*item));
                self.over = now.map_or(Some(Item::Back), |now| Some(keys[(now + 1) % keys.len()].0));
                self.focus = true;
            }
            Input::Key(Key::Accept) if self.held.is_none() => match self.over {
                Some(Item::Hold) => {
                    self.free();
                    self.held = Some((By::Key, Item::Hold, true));
                }
                Some(item) => self.tap(shared, item),
                None => {}
            },
            _ => {}
        }
    }

    fn press(&mut self, shared: &mut Shared, control: usize) {
        if self.is_old(shared) {
            return;
        }
        let keys = self.plan(&Zones::new(&shared.screen)).keys;
        if keys.get(control).is_some_and(|(item, _)| *item == Item::Hold) {
            shared.output.sounds.push(Sound::Tap);
            return self.turn(Step::Sure);
        }
        touch(self, shared, control);
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        self.is_old(shared);
        let flaps = |ms: f64| ms < motion::FLAP;
        let (moved, beat) = (flaps(self.ms) || self.holds(), (self.time * BEAT) as u64);
        self.ms += if shared.still { f64::INFINITY } else { seconds * 1000. };
        self.time += if shared.still { 0. } else { seconds };
        if self.holds() && self.go.is_none() {
            let filled = self.filled.map_or(0., |filled| filled + seconds.min(MOST));
            self.filled = Some(filled);
            if filled >= HOLD {
                self.start(shared);
            }
        }
        let fresh = shared.stale || moved || (self.time * BEAT) as u64 != beat;
        if fresh {
            self.draw(shared, &Zones::new(&shared.screen), picture);
        }
        let beats = (!shared.still).then(|| (1. - (self.time * BEAT).fract()) / BEAT + 1e-4);
        let next = if flaps(self.ms) || self.holds() { Some(0.) } else { beats };
        Frame { fresh, next, go: self.go.take() }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let keys = self.plan(&Zones::new(&shared.screen)).keys.into_iter();
        keys.map(|(item, place)| Control { name: self.name(item).into(), place, on: true }).collect()
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn said(&self, shared: &Shared) -> Vec<String> {
        let [asked, words] = self.plan(&Zones::new(&shared.screen)).told;
        vec![self.over.map_or("", |item| self.name(item)).into(), asked, words::whole(&words)]
    }
}

/// The longest list there can be.
fn most() -> Gone {
    let long = planets().iter().max_by_key(|planet| story::name(planet).chars().count());
    Gone { planets: 21, coins: 12, skills: 10, things: 11, on: long.cloned(), everywhere: true }
}

fn shown(step: Step, filled: Option<f64>) -> Box<dyn Place> {
    let on = find(&campaign(), 11).cloned();
    asks(Gone { planets: 7, coins: 12, skills: 3, things: 0, on, everywhere: false }, step, filled)
}

fn asks(gone: Gone, step: Step, filled: Option<f64>) -> Box<dyn Place> {
    Box::new(Page { gone, step, filled, ms: f64::INFINITY, ..Page::default() })
}

fn connects(service: Service) -> Box<dyn Place> {
    let step = Step::Connect(service, None);
    settings::on(service, Player::Nobody, Box::new(Page { step, ms: f64::INFINITY, ..Page::default() }))
}

pub(crate) const SCENES: &[Scene] = &[
    ("anew", || shown(Step::First, None)),
    ("anew-bought", || asks(most(), Step::First, None)),
    ("anew-hold", || shown(Step::Hold, None)),
    ("anew-held", || shown(Step::Hold, Some(HOLD / 2.))),
    ("anew-sure", || shown(Step::Sure, None)),
    ("talks-anew", || shown(Step::Talks, None)),
    ("connect", || connects(Service::GameCenter)),
    ("connect-android", || connects(Service::PlayGames)),
    ("week-give-up", || {
        let mut shared = Shared::new(None);
        shared.now = week::SHOWN;
        shared.save.parts.insert("free");
        shared.save.begin_try(shared.now);
        Box::new(Page { ms: f64::INFINITY, ..Page::give_up(&shared) })
    }),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::Settings;
    use crate::{Game, Screen, map, match_};

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };
    const SCREENS: [Screen; 6] = [
        PHONE,
        Screen { width: 1688, height: 780, density: 2.0, covered: [0.0, 0.0, 21.0, 0.0] },
        Screen { width: 640, height: 1136, density: 2.0, covered: [0.0; 4] },
        Screen { width: 1136, height: 640, density: 2.0, covered: [0.0; 4] },
        Screen { width: 1640, height: 2360, density: 2.0, covered: [0.0; 4] },
        Screen { width: 1440, height: 900, density: 1.0, covered: [0.0; 4] },
    ];

    /// Somebody who has won, bought, heard and set a lot, in a match, at the first question.
    fn asked(screen: Screen) -> Game {
        let mut shared = map::bought();
        shared.save.settings = Settings { sound: false, rival: 3, motion: Some(true), ..Settings::default() };
        shared.save.heard.insert("rank".into());
        match_::begin(&mut shared, 52, false, false);
        let mut game = Game::new(Some(&shared.save.to_string()));
        game.input(Input::Screen(screen));
        run(&mut game, 0.5);
        game.lead(Go::Settings);
        run(&mut game, 0.5);
        tap(&mut game, "Start anew");
        game
    }

    fn kept(game: &Game) -> String {
        game.shared.save.to_string()
    }

    /// The last save that was handed out.
    fn run(game: &mut Game, seconds: f64) -> Option<String> {
        (0..(seconds * 100.0_f64).round() as i32).filter_map(|_| game.frame(0.01).save).last()
    }

    fn names(game: &Game) -> Vec<String> {
        game.controls().into_iter().map(|control| control.name).collect()
    }

    fn spot(game: &Game, name: &str) -> (f32, f32) {
        let control = game.controls().into_iter().find(|control| control.name == name);
        control.unwrap_or_else(|| panic!("no {name} in {:?}", names(game))).finger(&game.shared.screen)
    }

    fn press(game: &mut Game, name: &str) {
        let (x, y) = spot(game, name);
        game.input(Input::Press { id: 1, x, y });
    }

    fn tap(game: &mut Game, name: &str) {
        let (x, y) = spot(game, name);
        press(game, name);
        game.input(Input::Release { id: 1, x, y });
        run(game, 0.3);
    }

    const KEY: &str = "Hold for 3 seconds";

    #[test]
    fn let_go_too_early_or_left_at_any_step_nothing_is_lost() {
        let mut game = asked(PHONE);
        let before = kept(&game);
        assert!(game.said().contains("planets") && game.said().contains("the match on"), "{}", game.said());
        tap(&mut game, "Back");
        assert!(names(&game).contains(&"Start anew".into()));
        tap(&mut game, "Start anew");
        tap(&mut game, "Yes");
        let (x, y) = spot(&game, KEY);
        let empty = game.picture().tones.clone();
        for end in [
            Input::Release { id: 1, x, y },
            Input::Cancel { id: 1 },
            Input::Move { id: 1, x: 5.0, y: 5.0 },
            Input::Away(true),
        ] {
            press(&mut game, KEY);
            assert_eq!(run(&mut game, 2.9), None);
            assert_ne!(game.picture().tones, empty);
            game.input(end);
            game.input(Input::Away(false));
            assert_eq!(run(&mut game, 5.0), None);
            game.input(Input::Release { id: 1, x, y });
            assert_eq!((kept(&game), names(&game).len()), (before.clone(), 2), "{end:?}");
        }
        // A picture that comes late is no time that was held.
        press(&mut game, KEY);
        assert_eq!(game.frame(60.0).save.or(game.frame(60.0).save), None);
        game.input(Input::Release { id: 1, x, y });
        tap(&mut game, "Back");
        assert!(names(&game).contains(&"Start anew".into()));
        assert_eq!(kept(&game), before);
    }

    #[test]
    fn what_was_bought_is_named_only_if_there_is_something() {
        let mut shared = map::bought();
        let words = |shared: &Shared| Gone::of(shared).words();
        assert!(words(&shared).contains(", 2 things from the store"), "{}", words(&shared));
        shared.save.bought.pop_first();
        assert!(words(&shared).contains(", 1 thing from the store"), "{}", words(&shared));
        shared.save.bought.clear();
        assert!(!words(&shared).contains("store"), "{}", words(&shared));
    }

    #[test]
    fn held_it_is_the_first_start_but_for_the_settings() {
        let mut game = asked(PHONE);
        let settings = game.shared.save.settings;
        tap(&mut game, "Yes");
        let (x, y) = spot(&game, KEY);
        press(&mut game, KEY);
        let kept = run(&mut game, 3.05).expect("it is handed out at once");
        let mut first = Game::new(None);
        first.shared.save.settings = settings;
        assert_eq!(kept, first.shared.save.to_string());
        // The finger is still there, and the first talk comes by itself.
        game.input(Input::Release { id: 1, x, y });
        let mut opened = Game::new(Some(&kept));
        for game in [&mut game, &mut first, &mut opened] {
            game.input(Input::Screen(PHONE));
            run(game, 6.0);
        }
        assert!(names(&first).contains(&"Skip".into()), "{:?}", names(&first));
        for game in [&game, &opened] {
            assert_eq!((names(game), game.said()), (names(&first), first.said()));
        }
    }

    #[test]
    fn the_keyboard_holds_it_too() {
        let mut game = asked(PHONE);
        let before = kept(&game);
        let key = |game: &mut Game, key| {
            game.input(Input::Key(key));
            run(game, 0.3);
        };
        key(&mut game, Key::Accept);
        // The first one is Back.
        key(&mut game, Key::Next);
        assert!(game.said().starts_with("Back"));
        key(&mut game, Key::Next);
        key(&mut game, Key::Accept);
        // Whoever goes on with Enter has nothing under it.
        key(&mut game, Key::Accept);
        assert_eq!(run(&mut game, 5.0), None);
        key(&mut game, Key::Next);
        key(&mut game, Key::Next);
        game.input(Input::Key(Key::Accept));
        assert_eq!(run(&mut game, 2.9), None);
        game.input(Input::KeyUp);
        assert_eq!((run(&mut game, 5.0), kept(&game)), (None, before));
        game.input(Input::Key(Key::Accept));
        assert!(run(&mut game, 3.05).is_some());
    }

    #[test]
    fn a_screen_reader_is_asked_once_more_and_loses_nothing_by_a_tap_twice() {
        let mut game = asked(PHONE);
        let before = kept(&game);
        let mut press = |at| {
            game.input(Input::Control(at));
            (run(&mut game, 0.3), names(&game))
        };
        assert_eq!(press(0), (None, vec!["Back".into(), KEY.into()]));
        assert_eq!(press(1), (None, vec!["Yes".into(), "Back".into()]));
        let (_, settings) = press(1);
        let at = settings.iter().position(|name| name == "Start anew").unwrap();
        press(at);
        press(0);
        press(1);
        let (saved, _) = press(0);
        assert!(saved.is_some_and(|saved| saved != before));
    }

    /// Where the finger was before lies nothing that does harm, and all of it is on the screen.
    #[test]
    fn no_key_that_does_harm_lies_where_the_last_one_was() {
        for screen in SCREENS {
            let mut game = asked(screen);
            let place = |game: &Game, name: &str| {
                game.controls().into_iter().find(|control| control.name == name).unwrap().place
            };
            let apart =
                |[x, y, w, h]: Area, [a, b, c, d]: Area| x + w <= a || a + c <= x || y + h <= b || b + d <= y;
            let yes = place(&game, "Yes");
            tap(&mut game, "Back");
            assert!(apart(place(&game, "Start anew"), yes), "{screen:?}");
            tap(&mut game, "Start anew");
            tap(&mut game, "Yes");
            assert!(apart(place(&game, KEY), yes), "{screen:?}");
        }
        words::in_each(|| {
            for screen in SCREENS {
                let zones = Zones::new(&screen);
                let asks =
                    [Service::GameCenter, Service::PlayGames].map(|service| Step::Connect(service, None));
                for step in [Step::First, Step::Hold, Step::Sure].into_iter().chain(asks) {
                    let plan = Page { gone: most(), step, ..Page::default() }.plan(&zones);
                    let [x, y, wide, high] = plan.plate;
                    let name = format!("{screen:?} in {}: {:?}", words::spoken(), plan.told);
                    assert!(x >= 4 && y >= zones.top.max(4) && y + high < zones.height, "{name}");
                    for (_, [a, b, w, h]) in plan.keys {
                        let apart = x + wide <= a || a + w <= x || y + high <= b || b + h <= y;
                        assert!(apart, "{name}");
                    }
                }
            }
        });
    }
}
