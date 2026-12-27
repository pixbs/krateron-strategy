//! Setting up free play: size, rivals, how sharp they are, and the number that holds all of it.

use kit::column::{self, Column, Piece, Slim, Tag};
use kit::sprite::{Sheet, Sprite};
use kit::{Picture, Tone, motion, text};
use rules::{Free, Random};

use crate::place::square;
use crate::play::hud::Zones;
use crate::scenes::Scene;
use crate::{Control, Key};

/// Digits of a number, and how many of them come before the gap.
const LONG: usize = 7;
const FIRST: usize = 3;
/// Milliseconds until the old columns are gone.
const SUNK: f64 = 120.;
/// So far below the edge a column has nothing left to see.
const GONE: i32 = 50;
/// Between two values of a setting.
const STEP: i32 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    Levels,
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
pub(crate) enum Did {
    Nothing,
    /// There is no planet with this digit here.
    Closed,
    Chose,
    /// There is another planet now.
    Other,
    Play,
    Levels,
}

#[derive(Clone)]
enum Look {
    Wide(Column),
    /// A slim column with this digit.
    Slim(Slim, u32),
}

#[derive(Clone)]
struct Stand {
    item: Item,
    x: i32,
    high: i32,
    look: Look,
}

pub(crate) struct Setup {
    pub free: Free,
    /// The digits typed so far, while a number is typed in.
    typed: Option<Vec<u32>>,
    /// Milliseconds since these columns were asked for, and those that stood there before.
    ms: f64,
    before: Vec<Stand>,
    focus: Option<Item>,
}

impl Setup {
    pub fn new(free: Free) -> Self {
        Self { free, typed: None, ms: 0., before: Vec::new(), focus: None }
    }

    /// As a scene has it: with these digits typed, if a number is typed in.
    pub fn typing(free: Free, typed: Option<&[u32]>) -> Self {
        Self { typed: typed.map(<[u32]>::to_vec), ..Self::new(free) }
    }

    /// Whether nothing of free play stood there before.
    pub fn begins(&self) -> bool {
        self.before.is_empty()
    }

    /// Another planet of the same kind. From each number the way goes on the same.
    pub fn next(free: Free) -> Free {
        let all: Vec<u32> = (0..10_000).filter(|planet| *planet != free.planet).collect();
        Free { planet: Random(free.number() as i32).pick(&all), ..free }
    }

    /// Whether the columns of before still go.
    pub fn sinks(&self) -> Option<f64> {
        (self.ms < SUNK).then_some(self.ms)
    }

    /// True while something moves.
    pub fn step(&mut self, seconds: f64, still: bool) -> bool {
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

    pub fn tap(&mut self, item: Item, zones: &Zones) -> Did {
        let Free { size, rivals, sharp, .. } = self.free;
        // The next value, and after the last one the first again.
        let turn = |value: u32, before: &[u32]| {
            let digits = Free::digits(before);
            if value < *digits.end() { value + 1 } else { *digits.start() }
        };
        match item {
            Item::Levels => return Did::Levels,
            Item::Play => return Did::Play,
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
                let Some(typed) = self.typed.as_mut().filter(|typed| fits(typed, digit)) else {
                    return Did::Closed;
                };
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

    pub fn key(&mut self, key: Key, zones: &Zones) -> Did {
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
            Key::Back => return Did::Levels,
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
                let closed = !fits(typed, digit);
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
            (Item::Levels, 0, low, Column { sign: Some(sprite(Sheet::SignsBig, "planets")), ..plain() }),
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
    pub fn items(&self, zones: &Zones) -> Vec<(Item, [i32; 4])> {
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
        let [x, y, size] = square(zones, 2);
        items.push((Item::Planet, [x, y, size, size]));
        items
    }

    /// Below the planet, where a level has its name.
    fn plate(&self, zones: &Zones) -> [i32; 4] {
        let [_, y, size] = square(zones, 2);
        let below = if zones.upright { 22 } else { 4 };
        [zones.width / 2 - 60, y + size + below, 120, 28]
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

    /// `leaves`: milliseconds since the columns go for the match.
    pub fn draw(&self, picture: &mut Picture, zones: &Zones, pressed: Option<Item>, leaves: Option<f64>) {
        let sinks = leaves.or(self.sinks());
        if leaves.is_none() {
            let [x, y, width, height] = self.plate(zones);
            picture.fill(x, y, width, height, Tone::Night);
            let inner = if self.focus == Some(Item::Number) { 2 } else { 1 };
            picture.fill(x + inner, y + inner, width - 2 * inner, height - 2 * inner, Tone::Snow);
            text::centred(picture, &self.number(), zones.width / 2, y + 6, true, Tone::Night);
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

    pub fn controls(&self, zones: &Zones) -> Vec<Control> {
        let name = |item| match item {
            Item::Levels => "Levels".into(),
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
            (Item::Digit(digit), Some(typed)) => fits(typed, digit),
            _ => true,
        };
        self.items(zones)
            .into_iter()
            .map(|(item, place)| Control { name: name(item), place, on: on(item) })
            .collect()
    }

    pub fn said(&self) -> String {
        format!("Free play, {}", self.number())
    }
}

/// How far below its back the front of a slim column has room for a digit.
fn top(width: i32) -> i32 {
    2 * ((width - 1) / 6) + (3 * width + 5) / 10 + 2
}

/// Whether a planet can have this digit next.
fn fits(typed: &[u32], digit: u32) -> bool {
    typed.len() < LONG && Free::digits(typed).contains(&digit)
}

/// As it is read to somebody else.
pub(crate) fn title(free: Free) -> String {
    let number = free.number();
    format!("{} {:04}", number / 10_000, number % 10_000)
}

fn sprite(sheet: Sheet, name: &str) -> &'static Sprite {
    sheet.sprite(name).expect("the file has this sprite")
}

pub(crate) const SCENES: &[Scene] = &[];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::place::{Go, Place, Shared, open};
    use crate::{Input, Screen};
    use rules::{FREE, Goal, campaign};

    /// All levels are won, and free play is set up.
    fn begin() -> (Box<dyn Place>, Shared, Picture) {
        let mut shared = Shared::new(None);
        shared.screen = Screen { width: 1170, height: 2532, density: 3., covered: [47., 0., 34., 0.] };
        shared.still = true;
        shared.save.won = campaign().into_iter().map(|level| (level.id, level.first)).collect();
        let picture = shared.screen.picture();
        let mut place = open(Go::Map, &shared);
        place.input(&mut shared, Input::Key(Key::Accept));
        (place, shared, picture)
    }

    fn press(place: &mut Box<dyn Place>, shared: &mut Shared, name: &str) {
        let controls = place.controls(shared);
        let found = controls.iter().position(|control| control.name == name);
        let all: Vec<&str> = controls.iter().map(|control| control.name.as_str()).collect();
        place.press(shared, found.unwrap_or_else(|| panic!("no {name} in {all:?}")));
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
}
