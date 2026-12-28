//! Free play: a planet from size, rivals, how sharp they are, and the number that holds all of it. What it shares
//! with the map stands here too.

use kit::column::{self, Column, Piece, Slim, Tag};
use kit::sprite::{Sheet, Sprite};
use kit::{Picture, Tone, motion, text};
use planet::Frame as Space;
use planet::build::world::{Race, Races};
use rules::{Free, Level, Random, planets};

use crate::place::{Frame, Go, Place, Shared, room, square};
use crate::play::hud::Zones;
use crate::play::stage::{Room, Stage};
use crate::scenes::Scene;
use crate::{Control, Input, Key, Sound};

/// Digits of a number, and how many of them come before the gap.
const LONG: usize = 7;
const FIRST: usize = 3;
/// The parts of free play, by the words of the planets that give them: `Level::gives`.
const PARTS: [&str; 4] = ["free", "size6", "rivals3", "sharp3"];
/// Milliseconds until the old columns are gone.
pub(crate) const SUNK: f64 = 120.;
/// So far below the edge a column has nothing left to see.
const GONE: i32 = 50;
/// Between two values of a setting.
const STEP: i32 = 7;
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
    Map,
    Size,
    Rivals,
    Sharp,
    Play,
    /// The number below the planet.
    Number,
    Planet,
    Digit(u32),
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

#[derive(Clone)]
enum Look {
    Wide(Column),
    /// A slim column with this digit.
    Slim(Slim, u32),
}

/// How the sides of a planet look: as its file says. In free play every rival has a race of his own, by the number of
/// the planet, and red stays basalt.
pub(crate) fn races(level: &Level) -> Races {
    let mut races = Races::default();
    for (side, word) in &level.races {
        races[*side as usize] = Race::named(word).expect("a test reads the races of all planets");
    }
    if Free::of(level.id).is_some() {
        let mut left: Vec<Race> = Race::ALL[1..].iter().map(|(_, race)| *race).collect();
        let mut random = Random(level.id as i32);
        for rival in &level.rivals {
            let race = random.pick(&left);
            left.retain(|other| *other != race);
            races[rival.side as usize] = race;
        }
    }
    races
}

#[derive(Clone)]
struct Stand {
    item: Item,
    x: i32,
    high: i32,
    look: Look,
}

pub(crate) struct Setup {
    free: Free,
    /// The digits typed so far, while a number is typed in.
    typed: Option<Vec<u32>>,
    /// Milliseconds since these columns were asked for: they rise once the others have sunk,, and those that stood there before.
    ms: f64,
    before: Vec<Stand>,
    focus: Option<Item>,
    /// What the won planets gave: `Save::given`.
    given: Vec<&'static str>,
    /// What the last tap asked for and is not there yet, by its word.
    missing: Option<&'static str>,
}

impl Setup {
    /// With all parts.
    pub fn new(free: Free) -> Self {
        let given = PARTS.to_vec();
        Self { free, typed: None, ms: SUNK, before: Vec::new(), focus: None, given, missing: None }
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

    /// Whether the columns of before still go.
    fn sinks(&self) -> Option<f64> {
        (self.ms < SUNK).then_some(self.ms)
    }

    /// True while something moves.
    fn step(&mut self, seconds: f64, still: bool) -> bool {
        let long = SUNK + 160. + 10. * motion::RISE_NEXT;
        let moves = self.ms < long;
        self.ms = if still { long } else { self.ms + seconds * 1000. };
        moves
    }

    fn change(&mut self, zones: &Zones, typed: Option<Vec<u32>>) -> Did {
        self.before = self.stands(zones);
        (self.typed, self.ms, self.focus) = (typed, 0., None);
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

    fn tap(&mut self, item: Item, zones: &Zones) -> Did {
        let Free { size, rivals, sharp, .. } = self.free;
        self.missing = None;
        // The next value that is there, and after the last one the first again.
        let turn = |value: u32, before: &[u32]| {
            let there = || Free::digits(before).filter(|digit| self.takes(before, *digit));
            there().find(|digit| *digit > value).or(there().next()).unwrap_or(value)
        };
        match item {
            Item::Map => return Did::Map,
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
            Item::Planet if self.typed.is_some() => return self.change(zones, None),
            Item::Planet => self.free = Self::next(self.free),
            Item::Number => match &mut self.typed {
                None => return self.change(zones, Some(Vec::new())),
                Some(typed) if typed.is_empty() => return self.change(zones, None),
                Some(typed) => {
                    typed.pop();
                    return Did::Chose;
                }
            },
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
                self.change(zones, None);
                self.free = Free::of(number).unwrap_or(self.free);
            }
        }
        Did::Other
    }

    fn key(&mut self, key: Key, zones: &Zones) -> Did {
        self.missing = None;
        let items: Vec<Item> = self.items(zones).into_iter().map(|(item, _)| item).collect();
        let now = items.iter().position(|item| Some(*item) == self.focus);
        let go = |way: usize| Some(items[now.map_or(0, |now| (now + way) % items.len())]);
        match key {
            Key::Next | Key::Right | Key::Up => self.focus = go(1),
            Key::Left | Key::Down => self.focus = go(items.len() - 1),
            Key::Accept => {
                let first = if self.typed.is_some() { Item::Number } else { Item::Play };
                let item = self.focus.unwrap_or(first);
                let did = self.tap(item, zones);
                if did == Did::Other && !matches!(item, Item::Digit(_)) {
                    self.focus = Some(item);
                }
                return did;
            }
            Key::Undo if self.typed.is_some() => return self.tap(Item::Number, zones),
            Key::Back if self.typed.is_some() => return self.tap(Item::Planet, zones),
            Key::Back => return Did::Map,
            _ => return Did::Nothing,
        }
        Did::Chose
    }

    /// The columns, once they stand.
    fn stands(&self, zones: &Zones) -> Vec<Stand> {
        let up = column::up(zones.big, zones.bottom);
        let low = up - 2 * STEP;
        if let Some(typed) = &self.typed {
            let width = (zones.width / 10).min(40);
            let up = up.max(zones.bottom + top(width) + 30);
            let low = up - 2 * STEP;
            let left = (zones.width - 10 * width) / 2;
            let stand = |digit: u32| {
                let closed = !self.takes(typed, digit);
                Stand {
                    item: Item::Digit(digit),
                    x: left + digit as i32 * width,
                    high: if closed { low } else { up },
                    look: Look::Slim(Slim { width, closed, ..Slim::default() }, digit),
                }
            };
            return (0..10).map(stand).collect();
        }
        let plain = || Column::new(sprite(Sheet::Tiles, "plain"), zones.big);
        let tag = |word: &str| Some(Tag { price: vec![Piece::small(word)], change: Vec::new() });
        let digit = |value: u32| Some(sprite(Sheet::LettersBig, &value.to_string()));
        let Free { size, rivals, sharp, .. } = self.free;
        // The first rival is blue where there is one, else yellow.
        let side = if rivals == 1 { 3 } else { 1 };
        let unit = sprite(Sheet::Units, &format!("unit-{sharp}"));
        let middle = zones.width / 2;
        let last = zones.width - column::WIDTH;
        let steps = |value: u32| low + STEP * value as i32;
        [
            (Item::Map, 0, low, Column { sign: Some(sprite(Sheet::SignsBig, "planets")), ..plain() }),
            (
                Item::Size,
                middle - 78,
                steps(size - 4),
                Column { sign: digit(size), tag: tag("Size"), ..plain() },
            ),
            (
                Item::Rivals,
                middle - 26,
                steps(rivals - 1),
                Column { sign: digit(rivals), tag: tag("Rivals"), ..plain() },
            ),
            (
                Item::Sharp,
                middle + 26,
                steps(sharp - 1),
                Column { side, tag: tag("Sharp"), ..Column::new(unit, zones.big) },
            ),
            (
                Item::Play,
                last,
                up,
                Column { sign: Some(sprite(Sheet::SignsBig, "play")), ring: true, ..plain() },
            ),
        ]
        .map(|(item, x, high, column)| Stand { item, x, high, look: Look::Wide(column) })
        .into()
    }

    /// What can be pressed and where, as Tab goes through it.
    fn items(&self, zones: &Zones) -> Vec<(Item, [i32; 4])> {
        let empty = Picture::new(0, zones.height as usize, Tone::Glacier);
        let place = |stand: Stand| {
            let place = match stand.look {
                Look::Wide(_) => column::place(&empty, stand.x, stand.high),
                Look::Slim(slim, _) => [stand.x, zones.height - stand.high - 8, slim.width, stand.high + 8],
            };
            (stand.item, place)
        };
        let mut items: Vec<_> = self.stands(zones).into_iter().map(place).collect();
        items.push((Item::Number, self.plate(zones)));
        let [x, y, size] = square(zones);
        items.push((Item::Planet, [x, y, size, size]));
        items
    }

    /// Below the planet, where a level has its name.
    fn plate(&self, zones: &Zones) -> [i32; 4] {
        let [_, y, size] = square(zones);
        let below = if zones.upright { 22 } else { 4 };
        let (width, height) = match self.words() {
            Some(words) => (120.max(text::width(&words, false) + 14), 40),
            None => (120, 28),
        };
        [(zones.width - width) / 2, y + size + below, width, height]
    }

    /// Which planet gives what is missing.
    fn words(&self) -> Option<String> {
        let part = self.missing?;
        let planet = planets().iter().find(|planet| planet.gives.as_deref() == Some(part))?;
        Some(format!("Win {} first.", planet.title))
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

    /// The plate with the number.
    pub fn draw_number(&self, picture: &mut Picture, zones: &Zones) {
        let [x, y, width, height] = self.plate(zones);
        picture.fill(x, y, width, height, Tone::Night);
        let inner = if self.focus == Some(Item::Number) { 2 } else { 1 };
        picture.fill(x + inner, y + inner, width - 2 * inner, height - 2 * inner, Tone::Snow);
        text::centred(picture, &self.number(), zones.width / 2, y + 6, true, Tone::Night);
        if let Some(words) = self.words() {
            text::centred(picture, &words, zones.width / 2, y + 28, false, Tone::Night);
        }
    }

    /// `leaves`: milliseconds since the columns go for the match.
    fn draw(&self, picture: &mut Picture, zones: &Zones, pressed: Option<Item>, leaves: Option<f64>) {
        let sinks = leaves.or(self.sinks());
        if leaves.is_none() {
            self.draw_number(picture, zones);
        }
        let now = self.stands(zones);
        let stands = if leaves.is_some() || sinks.is_none() { &now } else { &self.before };
        for (i, stand) in stands.iter().enumerate() {
            let way = stand.high + GONE;
            let mut high = match sinks {
                Some(ms) => motion::sink(ms, way) - GONE,
                None => motion::rise(self.ms - SUNK - i as f64 * motion::RISE_NEXT, way) - GONE,
            };
            if sinks.is_none() && pressed == Some(stand.item) {
                high += column::PRESSED;
            }
            let focus = self.focus == Some(stand.item);
            match &stand.look {
                Look::Wide(column) => {
                    Column {
                        chosen: focus && !column.ring,
                        light: if focus && column.ring { high } else { 0 },
                        ..column.clone()
                    }
                    .draw(picture, stand.x, high);
                }
                Look::Slim(slim, digit) => {
                    let high = if focus { high + 2 * STEP } else { high };
                    slim.draw(picture, stand.x, high);
                    let tone = if slim.closed { Tone::Shade } else { Tone::Snow };
                    let (middle, y) = (stand.x + slim.width / 2, zones.height - high + top(slim.width));
                    text::centred(picture, &digit.to_string(), middle, y, true, tone);
                }
            }
        }
    }

    fn controls(&self, zones: &Zones) -> Vec<Control> {
        let name = |item| match item {
            Item::Map => "Map".into(),
            Item::Size => format!("Size {}", self.free.size),
            Item::Rivals => format!("Rivals {}", self.free.rivals),
            Item::Sharp => format!("Sharp {}", self.free.sharp),
            Item::Play => "Play".into(),
            Item::Number => format!("Number {}", self.number()),
            Item::Planet if self.typed.is_some() => "Back".into(),
            Item::Planet => "Another planet".into(),
            Item::Digit(digit) => digit.to_string(),
        };
        let on = |item| match (item, &self.typed) {
            // One that is not there yet can be pressed: it says what gives it.
            (Item::Digit(digit), Some(typed)) => fits(typed, digit),
            _ => true,
        };
        self.items(zones)
            .into_iter()
            .map(|(item, place)| Control { name: name(item), place, on: on(item) })
            .collect()
    }

    fn said(&self) -> Vec<String> {
        [format!("Free play, {}", self.number())].into_iter().chain(self.words()).collect()
    }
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

/// Free play as a place: the planet of the number, and its columns.
pub(crate) struct FreePlay {
    setup: Setup,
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
        let playing = shared.save.playing.as_ref().map(|game| game.level());
        let left = shared.free().filter(|free| playing == Some(free.number()));
        let given = shared.save.given();
        Self::of(Setup { given, ..Setup::new(left.unwrap_or(shared.save.free)) })
    }

    fn of(setup: Setup) -> Self {
        Self { setup, stage: None, shot: None, turned: None, time: 0., finger: None, leaves: None, go: None }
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
                shared.output.sounds.push(Sound::Tap);
                // From here on the way out of a match leads to the map again.
                shared.set_free(None);
                shared.save.free = free;
                self.go = Some(Go::Far);
            }
        }
    }

    /// What lies under a place.
    fn item(&self, zones: &Zones, spot: (i32, i32)) -> Option<Item> {
        let items = self.setup.items(zones);
        items.into_iter().find(|(_, place)| inside(*place, spot)).map(|(item, _)| item)
    }

    fn stage(&mut self) -> &mut Stage {
        let free = self.setup.free;
        self.stage.get_or_insert_with(|| {
            let level = free.level();
            Stage::of(&level.first, races(&level))
        })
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
        picture.tones.fill(Tone::Glacier);
        if let Some(shot) = self.turned.as_ref().map(|(_, shot)| shot).or(self.shot.as_ref()) {
            let [x, y, _] = square(zones);
            shot.draw(picture, x, y);
        }
        let held = self.finger.as_ref().filter(|finger| !finger.drags);
        self.setup.draw(picture, zones, held.and_then(|finger| self.item(zones, finger.from)), None);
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
                    && let Some(item) = self.item(&zones, finger.from)
                {
                    let did = self.setup.tap(item, &zones);
                    self.did(did, shared);
                }
            }
            Input::Key(key) => {
                let did = self.setup.key(key, &zones);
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
            let stage = self.stage();
            stage.aside(east * (1. - eased(ms)), 0.);
            picture.tones.fill(Tone::Glacier);
            nearer(stage, picture, &zones, square(&zones), ms);
            self.setup.draw(picture, &zones, None, Some(ms));
            let level = self.setup.free.number();
            let go = (ms >= NEARER).then_some(Go::Play { level, hard: false });
            return Frame { fresh: true, next: Some(0.), go };
        }
        let [.., size] = square(&zones);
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
        let sky = sky(&picture);
        Shot { size: picture.width as i32, above: room.frame.above as i32, picture, sky }
    }

    /// `x`, `y`: of the square.
    pub fn draw(&self, picture: &mut Picture, x: i32, y: i32) {
        for (i, tone) in self.picture.tones.iter().enumerate().filter(|(i, _)| !self.sky[*i]) {
            let (across, down) = ((i % self.picture.width) as i32, (i / self.picture.width) as i32);
            picture.set(x + across, y - self.above + down, *tone);
        }
    }
}

/// Which pixels are the sky around a planet: all of its tone that lead to the edge.
fn sky(picture: &Picture) -> Vec<bool> {
    let (wide, high) = (picture.width, picture.height);
    let mut sky = vec![false; wide * high];
    let edge =
        |i: &usize| i.is_multiple_of(wide) || i % wide == wide - 1 || i / wide == 0 || i / wide == high - 1;
    let mut open: Vec<usize> = (0..sky.len()).filter(edge).collect();
    while let Some(i) = open.pop() {
        if sky[i] || picture.tones[i] != Tone::Glacier {
            continue;
        }
        sky[i] = true;
        let (x, y) = (i % wide, i / wide);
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

/// How far below its back the front of a slim column has room for a digit.
fn top(width: i32) -> i32 {
    2 * ((width - 1) / 6) + (3 * width + 5) / 10 + 2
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

fn sprite(sheet: Sheet, name: &str) -> &'static Sprite {
    sheet.sprite(name).expect("the file has this sprite")
}

/// What the scenes and the tests set up.
pub(crate) const SHOWN: Free = Free { size: 5, rivals: 2, sharp: 3, planet: 471 };

pub(crate) const SCENES: &[Scene] = &[
    ("free", || Box::new(FreePlay::of(Setup::new(SHOWN)))),
    ("free-number", || Box::new(FreePlay::of(Setup::typing(SHOWN, &[5, 2])))),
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
        let of = |rivals, planet| races(&Free { size: 5, rivals, sharp: 1, planet }.level());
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
        let text =
            "level 1 A\nplanet 2\nland 0-9\nred 0\nblue 9\nbase 0 9\nrace blue saucer\nhard race blue keep";
        let level = rules::read_levels(text).unwrap().remove(0);
        let blue = |level: &Level| races(level)[rules::Side::Blue as usize];
        assert_eq!((blue(&level), blue(level.hard.as_ref().unwrap())), (Race::Saucer, Race::Keep));
        planets().iter().flat_map(|level| [Some(level), level.hard.as_deref()]).flatten().for_each(|level| {
            races(level);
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

        press(&mut play, &mut shared, "End turn");
        for _ in 0..10 {
            play.frame(&mut shared, 1., &mut picture);
        }
        assert!(shared.save.playing.is_none() && shared.save.won.keys().all(|id| *id < FREE));
        let next = open(Go::Map, &shared).said(&shared);
        assert!(next != back && next[0].starts_with("Free play, 523"), "{next:?}");
    }

    #[test]
    fn the_map_leads_there_and_the_first_column_back() {
        let (mut place, mut shared, mut picture) = begin();
        shared.save.best.insert(49, 80);
        press(&mut place, &mut shared, "Another planet");
        let chosen = place.said(&shared);
        for (name, to) in [("Map", Go::Far), ("Free play", Go::Free), ("Map", Go::Far)] {
            press(&mut place, &mut shared, name);
            let go = place.frame(&mut shared, 0.2, &mut picture).go;
            assert_eq!(go, Some(to));
            place = open(to, &shared);
            place.frame(&mut shared, 1., &mut picture);
            assert_eq!(place.said(&shared) == chosen, to == Go::Free, "{:?}", place.said(&shared));
        }
    }

    #[test]
    fn the_three_columns_go_around() {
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
        let last = planets().iter().position(|planet| planet.title == title).unwrap();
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
