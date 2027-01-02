//! Free play: a planet from size, rivals, how sharp they are, and the number that holds all of it. What it shares
//! with the map stands here too.

use kit::key::{ALONE, Form, Key as Cap, State, Touch};
use kit::plate::Told;
use kit::{Picture, Tone, motion, text};
use planet::build::world::{Dress, Look, Looks, Race};
use planet::{Frame as Space, Home};
use rules::{FREE, Free, Level, Random, State as Board, planets};

use crate::match_::{PLAYER, Scenery};
use crate::near;
use crate::place::{AIR, Frame, Go, Main, Place, Shared, comb, room};
use crate::play::hud::Zones;
use crate::play::stage::{Room, Stage};
use crate::save::Save;
use crate::scenes::Scene;
use crate::space::{Camera, disc, draw_stars};
use crate::story;
use crate::words::{self, word};
use crate::{Control, Input, Key, Sound};

/// Digits of a number, and how many of them come before the gap.
const LONG: usize = 7;
const FIRST: usize = 3;
/// The parts of free play, by the words of the planets that give them: `Level::gives`.
const PARTS: [&str; 4] = ["free", "size6", "rivals3", "sharp3"];
/// The figures as signs of keys.
const FIGURES: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
/// Milliseconds a key shakes.
const SHAKEN: f64 = 240.;
/// Degrees a second: once around in a minute.
const TURN: f64 = 6.;
/// Radius of a planet that is seen whole, as a part of the square it lies in.
pub(crate) const RADIUS: f64 = 0.46;
/// Milliseconds until the chosen planet lies as the match opens.
pub(crate) const NEARER: f64 = 600.;
/// Points a finger may move and it is still a tap.
const SLACK: f32 = 8.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Size,
    Rivals,
    Sharp,
    Play,
    /// A number is typed in.
    Number,
    /// Another planet, by its key or by a tap on this one.
    Planet,
    Digit(u32),
    /// The last digit goes.
    Undo,
    /// No number is typed in any more, or to the map.
    Back,
}

/// What a tap did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Did {
    Nothing,
    /// There is no planet with this digit here.
    Closed,
    Chose,
    /// There is another planet now.
    Other,
    Play,
    Map,
}

/// How a planet and its sides look: as its file says. In free play and on the weekly planet every rival has a race of his
/// own, by the number of the planet, and stands on ice as long as no other planet is chosen: `Save::home`. Red is basalt here:
/// `Scenery::with` gives him what he has chosen.
pub(crate) fn scenery(level: &Level) -> Scenery {
    let mut looks = Looks::default();
    for (side, [buildings, units]) in &level.races {
        let look = || Some(Look { buildings: Race::named(buildings)?, units: Dress::named(units)? });
        looks[*side as usize] = look().expect("a test reads the races of all planets");
    }
    if level.id >= FREE {
        let mut left: Vec<Race> = Race::ALL[1..].iter().map(|(_, race)| *race).collect();
        let mut random = Random(level.id as i32);
        for rival in &level.rivals {
            let race = random.pick(&left);
            left.retain(|other| *other != race);
            looks[rival.side as usize] = race.into();
        }
        return Scenery { looks, ..Scenery::default() };
    }
    let home = Home::of(&looks[PLAYER as usize + 1..]);
    let home = home.told(level.ground.as_deref(), level.colours.as_deref());
    let home = home.unwrap_or_else(|why| panic!("planet {}: {why}", level.id));
    Scenery { looks, home, north: level.north }
}

pub(crate) struct Setup {
    free: Free,
    /// The digits typed so far, while a number is typed in.
    typed: Option<Vec<u32>>,
    /// What the keyboard has, and what lies under the pointer.
    focus: Option<Item>,
    over: Option<Item>,
    /// Milliseconds since this screen is there, and what its keys mean since when.
    ms: f64,
    flaps: motion::Flaps<(Item, &'static str)>,
    /// A key that did nothing, and since when.
    shaken: Option<(Item, f64)>,
    /// What the won planets gave: `Save::given`.
    given: Vec<&'static str>,
    /// What the last tap asked for and is not there yet, by its word.
    missing: Option<&'static str>,
}

impl Setup {
    /// With all parts.
    pub fn new(free: Free) -> Self {
        let given = PARTS.to_vec();
        let flaps = motion::Flaps::default();
        Self { free, typed: None, focus: None, over: None, ms: 0., flaps, shaken: None, given, missing: None }
    }

    /// As a scene has it: with these digits typed.
    fn typing(free: Free, typed: &[u32]) -> Self {
        Self { typed: Some(typed.to_vec()), ..Self::new(free) }
    }

    /// Another planet of the same kind. From each number the way goes on the same.
    fn next(free: Free) -> Free {
        let all: Vec<u32> = (0..10_000).filter(|planet| *planet != free.planet).collect();
        Free { planet: Random(free.number() as i32).pick(&all), ..free }
    }

    /// True while a key moves.
    fn step(&mut self, seconds: f64, still: bool) -> bool {
        self.ms += seconds * 1000.;
        let moved = self.flaps.moves(self.ms) || self.shaken.is_some();
        self.shaken = self.shaken.filter(|(_, since)| !still && self.ms - since < SHAKEN);
        let [main, row] = self.keys();
        let keys = row.iter().chain(&main).map(|(item, key)| (*item, key.sign));
        self.flaps.turn(self.ms, still, keys);
        moved || self.flaps.moves(self.ms)
    }

    fn change(&mut self, typed: Option<Vec<u32>>) -> Did {
        (self.typed, self.focus, self.over) = (typed, None, None);
        Did::Chose
    }

    /// The part that is not there yet and that this digit needs next.
    fn lacks(&self, typed: &[u32], digit: u32) -> Option<&'static str> {
        let part = part(typed.len(), digit);
        (!self.given.contains(&part)).then_some(part)
    }

    /// Whether the number can go on with this digit now.
    fn takes(&self, typed: &[u32], digit: u32) -> bool {
        fits(typed, digit) && self.lacks(typed, digit).is_none()
    }

    fn tap(&mut self, item: Item) -> Did {
        let did = self.does(item);
        self.shaken = (did == Did::Closed).then_some((item, self.ms));
        did
    }

    fn does(&mut self, item: Item) -> Did {
        let Free { size, rivals, sharp, .. } = self.free;
        self.missing = None;
        // The next value that is there, and after the last one the first again.
        let turn = |value: u32, before: &[u32]| {
            let there = || Free::digits(before).filter(|digit| self.takes(before, *digit));
            there().find(|digit| *digit > value).or(there().next()).unwrap_or(value)
        };
        match item {
            Item::Back if self.typed.is_none() => return Did::Map,
            Item::Play => {
                let digits = [size, rivals, sharp];
                self.missing = (0..FIRST).find_map(|at| self.lacks(&digits[..at], digits[at]));
                return if self.missing.is_some() { Did::Closed } else { Did::Play };
            }
            Item::Size => {
                self.free.size = turn(size, &[]);
                self.free.rivals = rivals.min(*Free::digits(&[self.free.size]).end());
            }
            Item::Rivals => self.free.rivals = turn(rivals, &[size]),
            Item::Sharp => self.free.sharp = turn(sharp, &[size, rivals]),
            Item::Planet => self.free = Self::next(self.free),
            Item::Number => return self.change(Some(Vec::new())),
            Item::Back => return self.change(None),
            Item::Undo => {
                let last = self.typed.as_mut().and_then(Vec::pop);
                return if last.is_some() { Did::Chose } else { Did::Closed };
            }
            Item::Digit(digit) => {
                let typed = self.typed.as_deref().unwrap_or_default();
                if !self.takes(typed, digit) {
                    self.missing = self.lacks(typed, digit).filter(|_| fits(typed, digit));
                    return Did::Closed;
                }
                let typed = self.typed.get_or_insert_default();
                typed.push(digit);
                if typed.len() < LONG {
                    return Did::Chose;
                }
                let number = typed.iter().fold(0, |number, digit| number * 10 + digit);
                self.change(None);
                self.free = Free::of(number).unwrap_or(self.free);
            }
        }
        Did::Other
    }

    fn key(&mut self, key: Key) -> Did {
        self.missing = None;
        let [main, row] = self.keys();
        let items: Vec<Item> = row.into_iter().chain(main).map(|(item, _)| item).collect();
        let now = items.iter().position(|item| Some(*item) == self.focus);
        let go = |way: usize| Some(items[now.map_or(0, |now| (now + way) % items.len())]);
        match key {
            Key::Next | Key::Right | Key::Down => self.focus = go(1),
            Key::Left | Key::Up => self.focus = go(items.len() - 1),
            Key::Accept => {
                if self.typed.is_some() && self.focus.is_none() {
                    self.focus = go(0);
                    return Did::Chose;
                }
                let item = self.focus.unwrap_or(Item::Play);
                return self.tap(item);
            }
            Key::Undo if self.typed.is_some() => return self.tap(Item::Undo),
            Key::Back if self.typed.is_some() => return self.tap(Item::Back),
            Key::Back => return Did::Map,
            _ => return Did::Nothing,
        }
        Did::Chose
    }

    /// The main keys, the star last if there is one, and those above them.
    fn keys(&self) -> [Vec<(Item, Cap<'static>)>; 2] {
        let main = |sign, word| Cap { sign, word, ..Cap::default() };
        let alone = |sign, word| Cap { room: ALONE, ..main(sign, word) };
        let figure = |value: u32| FIGURES[value as usize];
        let Some(typed) = &self.typed else {
            let Free { size, rivals, sharp, .. } = self.free;
            return [
                vec![
                    (Item::Back, alone("back", word!("key.back"))),
                    (Item::Number, alone("next", word!("key.find"))),
                    (Item::Play, Cap { form: Form::Star, state: State::Next, ..main("", word!("key.play")) }),
                ],
                vec![
                    (Item::Size, alone(figure(size), word!("key.size"))),
                    (Item::Rivals, alone(figure(rivals), word!("key.rivals"))),
                    (Item::Sharp, alone(figure(sharp), word!("key.sharp"))),
                    (Item::Planet, alone("again", word!("key.new"))),
                ],
            ];
        };
        let digit = |digit| {
            let state = if self.takes(typed, digit) { State::Ready } else { State::Dear };
            (Item::Digit(digit), Cap { state, form: Form::Thing, ..main(figure(digit), "") })
        };
        let undo = (!typed.is_empty()).then_some((Item::Undo, alone("undo", word!("key.undo"))));
        [
            [(Item::Back, alone("back", word!("key.back")))].into_iter().chain(undo).collect(),
            (1..10).chain([0]).map(digit).collect(),
        ]
    }

    /// The places of these keys and of the plate.
    fn laid(&self, zones: &Zones) -> Laid {
        let ([main, row], name, words) = (self.keys(), self.name(), self.words());
        let told = Told { name: &name, words: &words, ..Told::default() };
        let words: Vec<_> = row.iter().map(|(_, key)| text::width(key.word, false)).take(4).collect();
        let mut all = comb(zones, Main::Outside(3), &words, AIR, &told);
        if self.typed.is_some() {
            all.row = digits(zones);
            let [x, y, wide, high] = all.plate;
            let high_up = if zones.upright { all.row[0][1] - 10 - high } else { y };
            all.plate = [x, high_up, wide, high];
        }
        let put = |keys: Vec<(Item, Cap<'static>)>, places: Vec<[i32; 4]>| {
            keys.into_iter().zip(places).map(|((item, key), place)| (item, key, place)).collect()
        };
        Laid { main: put(main, all.main), row: put(row, all.row), plate: all.plate }
    }

    /// What lies under a place: a key, or the planet.
    fn under(&self, zones: &Zones, spot: (i32, i32)) -> Option<Item> {
        let Laid { main, row, plate } = self.laid(zones);
        let key = main.into_iter().chain(row).find(|(.., place)| inside(*place, spot));
        let [x, y, size] = self.square(zones);
        let is_planet = self.typed.is_none() && !inside(plate, spot) && inside([x, y, size, size], spot);
        key.map(|(item, ..)| item).or(is_planet.then_some(Item::Planet))
    }

    /// Left, top and size of the square the planet lies in: in what keys and plate leave free.
    fn square(&self, zones: &Zones) -> [i32; 3] {
        let typed = self.typed.is_some();
        let [left, top, width, height] = if zones.upright {
            // Where there is room it stays while a number is typed.
            let above = |setup: &Self| setup.laid(zones).plate[1] - 8;
            let low = if zones.low() { above(self) } else { above(&Self::typing(self.free, &[])) };
            [0, zones.top + 16, zones.width, low - zones.top - 16]
        } else {
            let row = self.laid(zones).row;
            let first = row.iter().map(|(.., [x, ..])| *x).min().unwrap_or(zones.width);
            if typed {
                let last = row.iter().map(|(.., [x, _, wide, _])| x + wide).max().unwrap_or(0);
                [first, 8, last - first, row[0].2[1] - 14]
            } else {
                [8, 8, first - 16, zones.height - 16]
            }
        };
        let size = near::size(f64::from(width * 2 / 5).min(f64::from(height) / 2.2));
        [left + (width - size) / 2, top + (height - size) / 2, size]
    }

    /// Which planet gives what is missing.
    fn first(&self) -> Option<String> {
        let part = self.missing?;
        let planet = planets().iter().find(|planet| planet.gives.as_deref() == Some(part))?;
        Some(word!("map.win-first", planets = story::planet(planet.id)))
    }

    /// What stands under the number.
    fn words(&self) -> String {
        let words = match self.typed.as_ref().map(Vec::len) {
            None => word!("free.number"),
            Some(0) => word!("free.size"),
            Some(1) => word!("free.rivals"),
            Some(2) => word!("free.sharp"),
            Some(_) => word!("free.digits"),
        };
        self.first().unwrap_or(words.into())
    }

    fn name(&self) -> String {
        word!("free.planet", number = self.number())
    }

    /// The number, with a line for each digit that is missing.
    fn number(&self) -> String {
        match &self.typed {
            None => title(self.free),
            Some(typed) => {
                let digits = typed.iter().map(u32::to_string).chain(std::iter::repeat("-".into()));
                let digits: Vec<String> = digits.take(LONG).collect();
                format!("{} {}", digits[..FIRST].concat(), digits[FIRST..].concat())
            }
        }
    }

    fn draw(&self, picture: &mut Picture, zones: &Zones, pressed: Option<Item>) {
        let laid = self.laid(zones);
        Told { name: &self.name(), words: &self.words(), ..Told::default() }.draw(picture, laid.plate);
        for (i, (item, key, [x, y, width, high])) in laid.row.iter().chain(&laid.main).enumerate() {
            let touch = match Some(*item) {
                item if item == pressed => Touch::Pressed,
                item if item == self.focus => Touch::Focus,
                item if item == self.over => Touch::Over,
                _ => Touch::None,
            };
            let shaken = self.shaken.filter(|(shaken, _)| shaken == item);
            let aside = shaken.map_or(0, |(_, since)| motion::shake(self.ms - since));
            let key = Cap { touch, ms: self.ms, ..*key };
            // Two rows of figures reach into each other.
            let more = if key.form == Form::Thing && zones.upright { 2 } else { 0 };
            let place = [x + aside, y - more, *width, high + 2 * more];
            key.appear(picture, place, self.flaps.ms(i, self.ms));
        }
    }

    fn controls(&self, zones: &Zones) -> Vec<Control> {
        let name = |item| match item {
            Item::Size => word!("said.size", size = self.free.size),
            Item::Rivals => word!("said.rivals", rivals = self.free.rivals),
            Item::Sharp => word!("said.sharp", sharp = self.free.sharp),
            Item::Play => word!("key.play").into(),
            Item::Number => word!("said.number", number = self.number()),
            Item::Planet => word!("said.another-planet").into(),
            Item::Digit(digit) => digit.to_string(),
            Item::Undo => word!("key.undo").into(),
            Item::Back => word!("key.back").into(),
        };
        let on = |item| match (item, &self.typed) {
            // One that is not there yet can be pressed: it says what gives it.
            (Item::Digit(digit), Some(typed)) => fits(typed, digit),
            _ => true,
        };
        let Laid { main, row, .. } = self.laid(zones);
        row.into_iter()
            .chain(main)
            .map(|(item, _, place)| Control { name: name(item), place, on: on(item) })
            .collect()
    }

    fn said(&self) -> Vec<String> {
        [words::commas(&[word!("key.free"), &self.number()])].into_iter().chain(self.first()).collect()
    }
}

/// The keys in their places.
struct Laid {
    main: Vec<(Item, Cap<'static>, [i32; 4])>,
    row: Vec<(Item, Cap<'static>, [i32; 4])>,
    plate: [i32; 4],
}

/// A planet that is painted once and kept.
pub(crate) struct Shot {
    /// Of the square, and what stands out above it.
    pub size: i32,
    above: i32,
    pub picture: Picture,
    sky: Vec<bool>,
}

pub(crate) struct Finger {
    pub id: u32,
    /// Where it came down.
    pub from: (i32, i32),
    /// It is no tap any more.
    pub drags: bool,
}

impl Finger {
    pub fn go(&mut self, (x, y): (i32, i32), zones: &Zones) {
        let far = (x - self.from.0).abs().max((y - self.from.1).abs());
        self.drags |= far as f32 * zones.points > SLACK;
    }
}

/// Free play as a place: the planet of the number, and its keys.
pub(crate) struct FreePlay {
    setup: Setup,
    /// What the player has chosen.
    own: Look,
    home: Home,
    /// The match that was left: its number, how it stands and how it looks.
    left: Option<(u32, Board, Scenery)>,
    /// None: this planet was not painted yet.
    stage: Option<Stage>,
    shot: Option<Shot>,
    /// Pixels it has turned, and how it looks then.
    turned: Option<(i32, Shot)>,
    /// Seconds since this planet is there.
    time: f64,
    finger: Option<Finger>,
    /// Milliseconds since play was tapped.
    leaves: Option<f64>,
    go: Option<Go>,
}

impl FreePlay {
    /// The planet whose match was left, or the one that comes next.
    pub fn new(shared: &Shared) -> Self {
        let left = shared.save.left().filter(|game| game.winner().is_none());
        let free = left.and_then(|game| Free::of(game.level()));
        let left = left.filter(|_| free.is_some());
        let left = left.map(|game| (game.level(), game.state().clone(), game.scenery()));
        let setup = Setup { given: shared.save.given(), ..Setup::new(free.unwrap_or(shared.save.free)) };
        Self { own: shared.save.look, home: shared.save.home, left, ..Self::of(setup) }
    }

    /// The store has changed what its planet looks like.
    pub fn is_old(&self, save: &Save) -> bool {
        (self.own, self.home) != (save.look, save.home)
    }

    /// How a planet without a name looks to this player.
    pub fn scenery(&self, level: &Level) -> Scenery {
        Scenery { home: self.home, ..scenery(level).with(self.own) }
    }

    /// The middle and the radius of its planet, for the flight to it.
    pub fn lands(&self, zones: &Zones) -> ([i32; 2], f64) {
        let [x, y, size] = self.setup.square(zones);
        ([x + size / 2, y + size / 2], f64::from(size) * RADIUS)
    }

    fn of(setup: Setup) -> Self {
        Self {
            setup,
            own: Look::default(),
            home: Home::default(),
            left: None,
            stage: None,
            shot: None,
            turned: None,
            time: 0.,
            finger: None,
            leaves: None,
            go: None,
        }
    }

    /// What a tap or a key did.
    fn did(&mut self, did: Did, shared: &mut Shared) {
        let free = self.setup.free;
        match did {
            Did::Nothing => {}
            Did::Closed => shared.output.sounds.push(Sound::No),
            Did::Chose => shared.output.sounds.push(Sound::Choose),
            Did::Other => {
                shared.output.sounds.push(Sound::Choose);
                (self.stage, self.shot, self.turned, self.time) = (None, None, None, 0.);
            }
            Did::Play => {
                shared.output.sounds.push(Sound::Tap);
                shared.set_free(Some(free));
                // What comes next is kept with the match that begins.
                shared.save.free = Setup::next(free);
                self.finger = None;
                self.leaves = Some(0.);
            }
            Did::Map => {
                shared.output.sounds.push(Sound::Step);
                // From here on the way out of a match leads to the map again.
                shared.set_free(None);
                shared.save.free = free;
                let east = (self.time * TURN + 180.).rem_euclid(360.) - 180.;
                self.go = Some(Go::Far(east.round() as i32));
            }
        }
    }

    /// The match that was left, if its planet is chosen.
    fn is_left(&self) -> Option<&(u32, Board, Scenery)> {
        self.left.as_ref().filter(|(number, ..)| *number == self.setup.free.number())
    }

    /// Its planet as it stands there.
    pub fn planet(&self) -> Stage {
        if let Some((_, state, scenery)) = self.is_left() {
            return Stage::of(state, *scenery);
        }
        let level = self.setup.free.level();
        Stage::of(&level.first, self.scenery(&level))
    }

    fn stage(&mut self) -> &mut Stage {
        if self.stage.is_none() {
            self.stage = Some(self.planet());
        }
        self.stage.as_mut().expect("it was made")
    }

    fn take(&mut self, size: i32, east: f64, zones: &Zones) -> Shot {
        let stage = self.stage();
        stage.aside(east, 0.);
        Shot::take(stage, room(size, zones))
    }

    /// Paints the planet as it lies at first, if there is no such picture. True if it did.
    fn prepare(&mut self, size: i32, zones: &Zones) -> bool {
        let there = self.shot.as_ref().is_some_and(|shot| shot.size == size);
        if !there {
            self.shot = Some(self.take(size, 0., zones));
            if self.turned.take().is_some() {
                self.turn(size, zones);
            }
        }
        !there
    }

    /// Paints the planet if it has turned by a pixel. True if it has.
    fn turn(&mut self, size: i32, zones: &Zones) -> bool {
        let pixels = (self.time * speed(size)) as i32;
        let turns = pixels != self.turned.as_ref().map_or(0, |(before, _)| *before);
        if turns {
            let east = f64::from(pixels) / speed(size) * TURN;
            self.turned = Some((pixels, self.take(size, east % 360., zones)));
        }
        turns
    }

    fn draw(&self, picture: &mut Picture, zones: &Zones) {
        draw_stars(picture, &HERE, self.time);
        if let Some(shot) = self.turned.as_ref().map(|(_, shot)| shot).or(self.shot.as_ref()) {
            let [x, y, _] = self.setup.square(zones);
            shot.draw(picture, x, y);
        }
        let held = self.finger.as_ref().filter(|finger| !finger.drags);
        self.setup.draw(picture, zones, held.and_then(|finger| self.setup.under(zones, finger.from)));
    }
}

impl Place for FreePlay {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        let zones = Zones::new(&shared.screen);
        if self.leaves.is_some() {
            return;
        }
        match input {
            Input::Screen(_) => self.turned = None,
            Input::Press { id, x, y } if self.finger.is_none() => {
                (self.setup.focus, self.setup.over) = (None, None);
                self.finger = Some(Finger { id, from: zones.pixel(x, y), drags: false });
            }
            Input::Move { id, x, y } => {
                if let Some(finger) = self.finger.as_mut().filter(|finger| finger.id == id) {
                    finger.go(zones.pixel(x, y), &zones);
                }
            }
            Input::Release { id, .. } | Input::Cancel { id } => {
                let Some(finger) = self.finger.take_if(|finger| finger.id == id) else { return };
                if !finger.drags
                    && matches!(input, Input::Release { .. })
                    && let Some(item) = self.setup.under(&zones, finger.from)
                {
                    let did = self.setup.tap(item);
                    self.did(did, shared);
                }
            }
            Input::Hover { x, y } => {
                self.setup.over = self.setup.under(&zones, zones.pixel(x, y));
            }
            Input::Key(key) => {
                let did = self.setup.key(key);
                self.did(did, shared);
            }
            _ => {}
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let (zones, still) = (Zones::new(&shared.screen), shared.still);
        if let Some(ms) = self.leaves {
            let ms = if still { NEARER } else { ms + seconds * 1000. };
            self.leaves = Some(ms);
            let east = (self.time * TURN + 180.).rem_euclid(360.) - 180.;
            draw_stars(picture, &HERE, self.time);
            let [x, y, size] = self.setup.square(&zones);
            let stage = self.stage();
            stage.aside(east * (1. - eased(ms)), 0.);
            // Day comes from the planet, as on the map.
            let corner = f64::from(zones.width).hypot(zones.height.into());
            disc(picture, [x + size / 2, y + size / 2], eased(ms) * corner, stage.sky());
            nearer(stage, picture, &zones, [x, y, size], ms);
            let level = self.setup.free.number();
            let go = if self.is_left().is_some() { Go::Left } else { Go::Play { level, hard: false } };
            let go = (ms >= NEARER).then_some(go);
            return Frame { fresh: true, next: Some(0.), go };
        }
        let [.., size] = self.setup.square(&zones);
        let moved = self.setup.step(seconds, still);
        let painted = self.prepare(size, &zones);
        let mut fresh = shared.stale || moved || painted;
        let mut next = fresh.then_some(0.);
        if !moved && !painted && self.finger.is_none() && !still {
            self.time += seconds;
            fresh |= self.turn(size, &zones);
            let pixel = ((self.time * speed(size)).floor() + 1.) / speed(size);
            next = Some((pixel - self.time).max(0.001));
        }
        if fresh {
            self.draw(picture, &zones);
        }
        Frame { fresh, next, go: self.go.take() }
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        self.setup.controls(&Zones::new(&shared.screen))
    }

    fn said(&self, _shared: &Shared) -> Vec<String> {
        self.setup.said()
    }
}

/// How much of the way to the match is done after so many milliseconds.
pub(crate) fn eased(ms: f64) -> f64 {
    let part = (ms / NEARER).min(1.);
    part * part * (3. - 2. * part)
}

/// The planet on its way from its square to where the match opens, `ms` after play was tapped.
pub(crate) fn nearer(stage: &mut Stage, picture: &mut Picture, zones: &Zones, from: [i32; 3], ms: f64) {
    let part = eased(ms);
    let [x, y, size] = from;
    let (from, to) = (room(size, zones), Room::of(zones));
    let way = |a: f64, b: f64| a + (b - a) * part;
    let pixels = |a: usize, b: usize| way(a as f64, b as f64).round() as usize;
    let shown = Room {
        frame: Space {
            width: pixels(from.frame.width, to.frame.width),
            height: pixels(from.frame.height, to.frame.height),
            above: way(from.frame.above, to.frame.above).round(),
            below: way(from.frame.below, to.frame.below).round(),
            ..to.frame
        },
        ..to
    };
    let left = way(x.into(), to.x.into()).round() as i32;
    let top = way(f64::from(y) - from.frame.above, to.y.into()).round() as i32;
    Shot::take(stage, shown).draw(picture, left, top + shown.frame.above as i32);
}

impl Shot {
    pub fn take(stage: &mut Stage, room: Room) -> Shot {
        stage.step(0., room, true);
        let mut picture = Picture::new(room.frame.width, room.frame.height, Tone::Glacier);
        stage.draw(&mut picture);
        let sky = sky(&picture, stage);
        Shot { size: picture.width as i32, above: room.frame.above as i32, picture, sky }
    }

    /// `x`, `y`: of the square. All of the picture takes the colours of this planet.
    pub fn draw(&self, picture: &mut Picture, x: i32, y: i32) {
        picture.palette = self.picture.palette;
        for (i, tone) in self.picture.tones.iter().enumerate().filter(|(i, _)| !self.sky[*i]) {
            let (across, down) = ((i % self.picture.width) as i32, (i / self.picture.width) as i32);
            picture.set(x + across, y - self.above + down, *tone);
        }
    }
}

/// Which pixels are the sky around a planet: all of its tone, and its clouds, that lead to the edge.
fn sky(picture: &Picture, stage: &Stage) -> Vec<bool> {
    let (wide, high) = (picture.width, picture.height);
    let mut sky = vec![false; wide * high];
    let edge =
        |i: &usize| i.is_multiple_of(wide) || i % wide == wide - 1 || i / wide == 0 || i / wide == high - 1;
    let mut open: Vec<usize> = (0..sky.len()).filter(edge).collect();
    while let Some(i) = open.pop() {
        let (x, y) = (i % wide, i / wide);
        if sky[i] || picture.tones[i] != picture.sky && !stage.is_sky([x as i32, y as i32]) {
            continue;
        }
        sky[i] = true;
        let beside = [
            (x > 0, i.wrapping_sub(1)),
            (x + 1 < wide, i + 1),
            (y > 0, i.wrapping_sub(wide)),
            (y + 1 < high, i + wide),
        ];
        open.extend(beside.into_iter().filter(|(there, _)| *there).map(|(_, i)| i));
    }
    sky
}

/// Pixels a second that the middle of a planet of this size goes.
fn speed(size: i32) -> f64 {
    TURN.to_radians() * RADIUS * f64::from(size)
}

pub(crate) fn inside([left, top, width, height]: [i32; 4], (x, y): (i32, i32)) -> bool {
    (left..left + width).contains(&x) && (top..top + height).contains(&y)
}

/// Among the stars, far from every sun.
const HERE: Camera = Camera { at: [0.; 2], zoom: 1. };

/// Where the ten figures stand: two rows of five, set off by half a one.
fn digits(zones: &Zones) -> Vec<[i32; 4]> {
    let Zones { width, height, upright, .. } = *zones;
    let low = height - (zones.bottom - 20).max(0);
    // From one to the next, and from row to row: what a finger needs.
    let least = (44. / zones.points).ceil() as i32;
    let down = least.max(if upright { 40 } else { 35 });
    let step = (down * 8 / 7).max(if upright { 46 } else { 40 });
    let (middle, last) =
        if upright { (width / 2, low - 132) } else { (((width - 248) / 2).max(step * 11 / 4 + 4), low - 49) };
    let place = |i: i32| {
        let (row, at) = (i / 5, i % 5);
        let x = middle + (at - 2) * step + (2 * row - 1) * step / 4;
        [x - step / 2 + 1, last - (1 - row) * down - down / 2, step - 2, down]
    };
    (0..10).map(place).collect()
}

/// Whether a planet can have this digit next.
fn fits(typed: &[u32], digit: u32) -> bool {
    typed.len() < LONG && Free::digits(typed).contains(&digit)
}

/// The word of the part of free play that a digit at this place of a number belongs to.
fn part(place: usize, digit: u32) -> &'static str {
    let [free, size, rivals, sharp] = PARTS;
    match (place, digit) {
        (0, 6) => size,
        (1, 3) => rivals,
        (2, 3) => sharp,
        _ => free,
    }
}

/// As it is read to somebody else.
pub(crate) fn title(free: Free) -> String {
    let number = free.number();
    format!("{} {:04}", number / 10_000, number % 10_000)
}

/// What the scenes and the tests set up.
pub(crate) const SHOWN: Free = Free { size: 5, rivals: 2, sharp: 3, planet: 471 };

pub(crate) const SCENES: &[Scene] = &[
    ("free", || Box::new(FreePlay::of(Setup::new(SHOWN)))),
    ("free-bought", || {
        let mut shared = crate::map::bought();
        shared.save.choose(crate::score::Skin::Planet(Home::MOSS));
        Box::new(FreePlay { setup: Setup::new(SHOWN), ..FreePlay::new(&shared) })
    }),
    ("free-number", || Box::new(FreePlay::of(Setup::typing(SHOWN, &[5, 2])))),
    ("free-number-first", || Box::new(FreePlay::of(Setup::typing(SHOWN, &[])))),
    ("free-closed", || {
        let missing = Some("sharp3");
        Box::new(FreePlay::of(Setup { given: vec!["free"], missing, ..Setup::typing(SHOWN, &[5, 2]) }))
    }),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;
    use crate::place::open;
    use rules::{FREE, Goal, campaign};

    /// All levels are won, and free play is set up.
    fn begin() -> (Box<dyn Place>, Shared, Picture) {
        let mut shared = Shared::new(None);
        shared.screen = Screen { width: 1170, height: 2532, density: 3., covered: [47., 0., 34., 0.] };
        shared.still = true;
        shared.save.won = campaign().into_iter().map(|level| (level.id, level.first)).collect();
        shared.save.parts = rules::GIFTS.into();
        let picture = shared.screen.picture();
        (open(Go::Free, &shared), shared, picture)
    }

    fn press(place: &mut Box<dyn Place>, shared: &mut Shared, name: &str) {
        let controls = place.controls(shared);
        let found = controls.iter().position(|control| control.name == name);
        let all: Vec<&str> = controls.iter().map(|control| control.name.as_str()).collect();
        place.press(shared, found.unwrap_or_else(|| panic!("no {name} in {all:?}")));
    }

    #[test]
    fn every_rival_has_a_race_of_his_own() {
        let of = |rivals, planet| {
            scenery(&Free { size: 5, rivals, sharp: 1, planet }.level()).looks.map(|look| look.buildings)
        };
        assert_eq!(of(3, 471), of(3, 471));
        let mut seen = Vec::new();
        for planet in 0..30 {
            let all = of(3, planet);
            assert_eq!(all[0], Race::Basalt);
            assert!((0..4).all(|i| !all[..i].contains(&all[i])), "{planet}: {all:?}");
            seen.extend(all);
        }
        assert!(Race::ALL.iter().all(|(_, race)| seen.contains(race)));
        assert_eq!(of(1, 7)[1..3], [Race::Basalt; 2], "nobody plays yellow and green");
    }

    #[test]
    fn a_file_says_how_a_side_looks() {
        let text = "level 1\nplanet 2\nland 0-9\nred 0\nblue 9\nbase 0 9\nrace red shell\nrace blue saucer\nhard race blue keep fortress";
        let level = rules::read_levels(text).unwrap().remove(0);
        let blue = |level: &Level| scenery(level).looks[rules::Side::Blue as usize];
        assert_eq!(
            (blue(&level), blue(level.hard.as_ref().unwrap())),
            (Race::Saucer.into(), Look { buildings: Race::Keep, units: Dress::Fortress })
        );
        assert_eq!(scenery(&level).home, Home::MOSS, "never the planet of red");
        let level = rules::read_levels(&format!("{text}\nground sand\nhard colours ice")).unwrap().remove(0);
        let [home, hard] = [&level, level.hard.as_ref().unwrap()].map(|level| scenery(level).home.name());
        assert_eq!((home.as_str(), hard.as_str()), ("sand/moss", "sand/ice"));
        planets().iter().flat_map(|level| [Some(level), level.hard.as_deref()]).flatten().for_each(|level| {
            scenery(level);
        });
    }

    #[test]
    fn a_number_is_typed_and_its_planet_is_played() {
        let (mut place, mut shared, mut picture) = begin();
        press(&mut place, &mut shared, "Number 411 0001");
        for digit in ["5", "2", "9", "3", "0", "4", "7", "0"] {
            press(&mut place, &mut shared, digit);
        }
        press(&mut place, &mut shared, "Play");
        let go = place.frame(&mut shared, 1., &mut picture).go.unwrap();
        // A match that one turn wins.
        shared.levels.last_mut().unwrap().first.goal = Goal::Land { percent: 1, turns: 1 };
        let mut play = open(go, &shared);
        play.frame(&mut shared, 1., &mut picture);
        let game = shared.save.playing.as_ref().unwrap();
        assert_eq!(game.level(), 5_230_470);

        let left = Shared::new(Some(&shared.save.to_string()));
        assert_eq!(left.levels.last().unwrap().id, 5_230_470);
        assert_eq!(left.save.playing.unwrap().state().tiles, game.state().tiles);
        let back = open(Go::Map, &shared).said(&shared);
        assert_eq!(back, ["Free play, 523 0470"], "the pause leads back to it");

        // The key has to be seen first.
        play.frame(&mut shared, 1., &mut picture);
        press(&mut play, &mut shared, "Win");
        for _ in 0..10 {
            play.frame(&mut shared, 1., &mut picture);
        }
        assert!(shared.save.playing.is_none() && shared.save.won.keys().all(|id| *id < FREE));
        let next = open(Go::Map, &shared).said(&shared);
        assert!(next != back && next[0].starts_with("Free play, 523"), "{next:?}");
    }

    #[test]
    fn the_map_leads_there_and_a_key_back() {
        let (mut place, mut shared, mut picture) = begin();
        shared.save.best.insert(49, 80);
        press(&mut place, &mut shared, "Another planet");
        let chosen = place.said(&shared);
        for (name, to) in [("Back", Go::Far(0)), ("Free play, open", Go::Free), ("Back", Go::Far(0))] {
            press(&mut place, &mut shared, name);
            let go = place.frame(&mut shared, 0.2, &mut picture).go;
            assert_eq!(go, Some(to));
            place = open(to, &shared);
            place.frame(&mut shared, 1., &mut picture);
            assert_eq!(place.said(&shared) == chosen, to == Go::Free, "{:?}", place.said(&shared));
        }
    }

    #[test]
    fn a_match_that_was_left_is_found_from_the_map() {
        let (mut place, mut shared, mut picture) = begin();
        press(&mut place, &mut shared, "Another planet");
        press(&mut place, &mut shared, "Play");
        let Some(Go::Play { level, hard }) = place.frame(&mut shared, 1., &mut picture).go else {
            panic!("no match begins");
        };
        crate::match_::begin(&mut shared, level, hard, false);
        place = open(Go::Map, &shared);
        for (name, to) in [("Back", Go::Far(0)), ("Free play, open", Go::Free), ("Play", Go::Left)] {
            place.frame(&mut shared, 1., &mut picture);
            press(&mut place, &mut shared, name);
            assert_eq!(place.frame(&mut shared, 1., &mut picture).go, Some(to));
            if to != Go::Left {
                place = open(to, &shared);
            }
        }
        assert_eq!(shared.free().map(|free| free.number()), Some(level), "the match finds its planet");
    }

    #[test]
    fn size_rivals_and_sharp_go_around() {
        let (mut place, mut shared, _) = begin();
        for name in ["Rivals 1", "Rivals 2", "Rivals 1", "Size 4", "Rivals 2", "Rivals 3", "Rivals 1"] {
            press(&mut place, &mut shared, name);
        }
        for name in ["Sharp 1", "Sharp 2", "Sharp 3", "Sharp 1", "Size 5", "Rivals 2"] {
            press(&mut place, &mut shared, name);
        }
        // Four sides do not fit on the smallest planet.
        for name in ["Size 6", "Rivals 2"] {
            press(&mut place, &mut shared, name);
        }
        press(&mut place, &mut shared, "Number 412 0001");
    }

    #[test]
    fn a_planet_is_chosen_and_played_by_finger_and_by_keyboard() {
        for (width, height, density) in
            [(780, 1688, 2.), (750, 1334, 2.), (1640, 2360, 2.), (2532, 1170, 3.), (1440, 900, 1.)]
        {
            let (mut place, mut shared, mut picture) = begin();
            shared.screen = Screen { width, height, density, covered: [0.; 4] };
            let zones = Zones::new(&shared.screen);
            for typed in [None, Some(vec![5])] {
                let all = Setup { typed, ..Setup::new(SHOWN) }.controls(&zones);
                for (i, one) in all.iter().enumerate() {
                    let [x, y, wide, high] = one.place;
                    assert!(wide.min(high) as f32 * zones.points >= 43.9, "{width}: {one:?}");
                    assert!(x >= 0 && y >= 0 && x + wide <= zones.width && y + high <= zones.height);
                    let apart = |[left, top, w, h]: [i32; 4]| {
                        x + wide <= left || left + w <= x || y + high <= top || top + h <= y
                    };
                    assert!(all[..i].iter().all(|other| apart(other.place)), "{width}: {one:?}");
                }
            }
            press(&mut place, &mut shared, "Size 4");
            press(&mut place, &mut shared, "Play");
            let go = place.frame(&mut shared, 1., &mut picture).go;
            assert_eq!(go, Some(Go::Play { level: 5_110_001, hard: false }));

            let mut place = begin().0;
            // Rivals, then back over Size to Play.
            for key in [Key::Right, Key::Right, Key::Accept, Key::Left, Key::Left, Key::Accept] {
                place.input(&mut shared, Input::Key(key));
            }
            let go = place.frame(&mut shared, 1., &mut picture).go;
            assert_eq!(go, Some(Go::Play { level: 4_210_001, hard: false }));
        }
    }

    /// The names of the controls after one was pressed again and again, without what comes twice.
    fn around(place: &mut Box<dyn Place>, shared: &mut Shared, what: &str) -> Vec<String> {
        let mut seen = Vec::new();
        loop {
            let names = place.controls(shared).into_iter().map(|control| control.name);
            let now = names.into_iter().find(|name| name.starts_with(what)).unwrap();
            if seen.contains(&now) {
                return seen;
            }
            press(place, shared, &now);
            seen.push(now);
        }
    }

    /// Free play with the wins of the planets up to this one. Without `itself` that one is not won.
    fn after(title: &str, itself: bool) -> (Box<dyn Place>, Shared) {
        let (_, mut shared, _) = begin();
        shared.save.won.clear();
        shared.save.parts.clear();
        let last = planets().iter().position(|planet| story::planet(planet.id) == title).unwrap();
        for planet in &planets()[..last + usize::from(itself)] {
            shared.save.best.insert(planet.id, 60);
        }
        (open(Go::Free, &shared), shared)
    }

    /// Types a number. What is said at the first digit that is refused, else at the end.
    fn typed(title: &str, itself: bool, number: &str) -> Vec<String> {
        let (mut place, mut shared) = after(title, itself);
        press(&mut place, &mut shared, "Number 411 0001");
        for digit in number.split("").filter(|digit| !digit.is_empty()) {
            press(&mut place, &mut shared, digit);
            if place.said(&shared).len() > 1 {
                break;
            }
        }
        place.said(&shared)
    }

    #[test]
    fn the_stolen_base_opens_free_play() {
        let (mut place, mut shared) = after("The stolen base", false);
        press(&mut place, &mut shared, "Play");
        assert_eq!(place.said(&shared), ["Free play, 411 0001", "Win The stolen base first."]);
        assert_eq!(around(&mut place, &mut shared, "Size"), ["Size 4"]);
        assert_eq!(place.said(&shared), ["Free play, 411 0001"], "the words go with the next tap");
        assert_eq!(
            typed("The stolen base", false, "4"),
            ["Free play, --- ----", "Win The stolen base first."]
        );

        let (mut place, mut shared) = after("The stolen base", true);
        assert_eq!(around(&mut place, &mut shared, "Size"), ["Size 4", "Size 5"]);
        press(&mut place, &mut shared, "Size 4");
        assert_eq!(around(&mut place, &mut shared, "Rivals"), ["Rivals 1", "Rivals 2"]);
        assert_eq!(around(&mut place, &mut shared, "Sharp"), ["Sharp 1", "Sharp 2"]);
        assert_eq!(typed("The stolen base", true, "5220471"), ["Free play, 522 0471"]);
    }

    #[test]
    fn the_garden_gives_size_6() {
        assert_eq!(typed("The garden", false, "6"), ["Free play, --- ----", "Win The garden first."]);
        assert_eq!(typed("The garden", true, "6220471"), ["Free play, 622 0471"]);
        let (mut place, mut shared) = after("The garden", true);
        assert_eq!(around(&mut place, &mut shared, "Size"), ["Size 4", "Size 5", "Size 6"]);
    }

    #[test]
    fn the_terrace_gives_a_third_rival() {
        assert_eq!(typed("The terrace", false, "53"), ["Free play, 5-- ----", "Win The terrace first."]);
        assert_eq!(typed("The terrace", true, "5320471"), ["Free play, 532 0471"]);
        for (itself, rivals) in [(false, 2), (true, 3)] {
            let (mut place, mut shared) = after("The terrace", itself);
            press(&mut place, &mut shared, "Size 4");
            assert_eq!(around(&mut place, &mut shared, "Rivals").len(), rivals);
        }
    }

    #[test]
    fn the_best_view_gives_the_sharpest_rivals() {
        let refused = ["Free play, 52- ----", "Win The best view first."];
        assert_eq!(typed("The best view", false, "523"), refused);
        assert_eq!(typed("The best view", true, "5230471"), ["Free play, 523 0471"]);
        for (itself, sharp) in [(false, 2), (true, 3)] {
            let (mut place, mut shared) = after("The best view", itself);
            assert_eq!(around(&mut place, &mut shared, "Sharp").len(), sharp);
        }
    }
}
