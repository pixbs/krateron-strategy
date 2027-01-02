//! Free play, alone or together: a planet, and three places around it that never move. In each sits an AI, a person or
//! nobody. Three ways to choose it, none of which hides what can be chosen.

use std::f64::consts::TAU;

use kit::character::{Character, MIDDLE, Mood, Now, SMALL, Speech, Who as Figure};
use kit::column::Place as Area;
use kit::key::{ALONE, BELOW, Form, Key as Cap, State, Touch};
use kit::plate::Told;
use kit::{Picture, Tone, shape, text};
use planet::Home;
use planet::build::world::{Dress, Look, Looks, Race};
use rules::{Cover, Free, Random, Side};

use crate::free::{Finger, HERE, NEARER, RADIUS, Shot, digits, eased, fits, inside, nearer, title};
use crate::match_::{Chair, Chairs, Scenery};
use crate::place::{Frame, Go, Main, Place, Row, Shared, places, room};
use crate::play::hud::Zones;
use crate::play::stage::Stage;
use crate::scenes::Scene;
use crate::space::{disc, draw_stars};
use crate::store::{house, looks_out, people, troop};
use crate::words::word;
use crate::{Control, Input, Key, Sound};

/// Which of the three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Version {
    /// Each thing that can be chosen stands between two arrows.
    Arrows,
    /// Planet and places are tabs, and what belongs to the open one lies below it.
    Tabs,
    /// Each place is a ladder with all there is on its rungs.
    Ladder,
}

/// Degrees a second a planet turns by itself, until the first touch.
const TURN: f64 = 6.;
/// Milliseconds the old planet flies away, and the next one comes.
const AWAY: f64 = 420.;
const COMES: f64 = 900.;
/// Milliseconds a figure is stirred by a tap, and a key shakes that does nothing.
const STIRRED: f64 = 1100.;
const SHAKEN: f64 = 240.;
/// Percent of the land that wins.
const LANDS: [u32; 3] = [60, 80, 40];
/// The places, in the order of the turns. Each keeps its colour.
const SIDES: [Side; 3] = [Side::Yellow, Side::Green, Side::Blue];
/// What stands on the rungs of a ladder, from the top.
const RUNGS: [(&str, Who, u32); 5] = [
    ("AI, sharp 3", Who::Ai, 3),
    ("AI, sharp 2", Who::Ai, 2),
    ("AI, sharp 1", Who::Ai, 1),
    ("Person", Who::Person, 0),
    ("None", Who::None, 0),
];
const SHARPS: [&str; 3] = ["Sharp 1", "Sharp 2", "Sharp 3"];
const SIZES: [&str; 3] = ["Small", "Middle", "Large"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Who {
    None,
    Person,
    Ai,
}

impl Who {
    const ALL: [(Who, &str); 3] = [(Who::None, "None"), (Who::Person, "Person"), (Who::Ai, "AI")];

    fn word(self) -> &'static str {
        Self::ALL[self as usize].1
    }
}

/// A line between two arrows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bar {
    Size,
    People(usize),
    Who(usize),
    Sharp(usize),
    Units(usize),
    Buildings(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Back,
    More,
    Play,
    New,
    Size(u32),
    /// One further, or one back.
    Step(Bar, bool),
    /// The planet, then the places.
    Tab(usize),
    Who(usize, Who),
    Sharp(usize, u32),
    Rung(usize, usize),
    Units(usize),
    Buildings(usize),
    Find,
    Goal,
    Ground,
    Fog,
    Digit(u32),
    Undo,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Page {
    Main,
    More,
    Find(Vec<u32>),
}

#[derive(Clone)]
struct Seat {
    who: Who,
    /// Kept while no AI sits there.
    sharp: u32,
    look: Look,
    figure: Option<Character>,
    /// Since when it is as it is.
    since: f64,
}

/// A planet that is painted, by what it shows and how it is turned.
#[derive(Default)]
struct Globe {
    shows: Option<(u32, Home, Looks, Vec<Side>)>,
    stage: Option<Stage>,
    shot: Option<(i32, [i32; 2], Shot)>,
}

pub(crate) struct Setup {
    version: Version,
    free: Free,
    home: Home,
    seats: [Seat; 3],
    /// Degrees to the east and north, and how fast.
    turned: [f64; 2],
    speed: [f64; 2],
    touched: bool,
    globe: Globe,
    page: Page,
    /// The tab that is open.
    tab: usize,
    land: u32,
    fog: bool,
    ground: Option<Home>,
    /// The planet that was thrown away, and since when.
    thrown: Option<(Option<Shot>, f64)>,
    houses: Vec<(Race, Picture)>,
    troops: Vec<(Dress, Picture)>,
    /// What was painted last for the window.
    people: Option<((Look, Home, bool, [i32; 2]), Picture)>,
    /// The window shows the base: it goes to what was changed last.
    sees_base: bool,
    random: Random,
    finger: Option<(Finger, Option<Item>, bool, (i32, i32))>,
    over: Option<Item>,
    focus: Option<Item>,
    shaken: Option<(Item, f64)>,
    ms: f64,
    leaves: Option<f64>,
    go: Option<Go>,
}

/// The name of a planet, made of its number. Who sits around it does not change it.
fn name(free: Free) -> String {
    const PARTS: [[&str; 10]; 4] = [
        ["K", "T", "B", "V", "N", "M", "S", "D", "R", "L"],
        ["ar", "el", "or", "ul", "is", "am", "ok", "eth", "ol", "ir"],
        ["d", "t", "v", "m", "n", "g", "b", "k", "z", "l"],
        ["os", "ix", "a", "en", "um", "is", "on", "ea", "us", "ar"],
    ];
    let mixed = (free.planet * 7 + free.size * 1371) % 10_000;
    let digit = |i: usize| (mixed / 10_u32.pow(i as u32) % 10) as usize;
    (0..4).map(|i| PARTS[i][digit(i)]).collect()
}

/// Who stands for these people, and the name.
fn figure(race: Race) -> (Figure, &'static str) {
    match race {
        Race::Basalt => (Figure::Ring, "Ring"),
        Race::Shell => (Figure::Harp, "Lady"),
        Race::Saucer => (Figure::Lid, "Machine"),
        Race::Keep => (Figure::Hood, "Hood"),
        Race::Fortress => (Figure::Hat, "General"),
        Race::Tether => (Figure::Cap, "Officer"),
    }
}

fn ground(home: Home) -> &'static str {
    ["Ice", "Pearl", "Moss", "Lava", "Sand", "Moor"][home as usize]
}

/// Where all stands.
#[derive(Default)]
struct Plan {
    /// Left, top and size of the square of the planet.
    planet: [i32; 3],
    /// The middle and the top of its name.
    name: [i32; 2],
    /// How large a figure is, and the middle of the floor of each place.
    figure: [i32; 2],
    seats: [[i32; 2]; 3],
    /// Lines between arrows, with what stands on them.
    bars: Vec<(Bar, Area)>,
    /// Hexagons with a word below, in a grid.
    grid: Vec<(Item, Area)>,
    /// Small hexagons without a word, and the words beside them: left edge and middle.
    rungs: Vec<(Item, [i32; 2])>,
    labels: Vec<(&'static str, [i32; 2])>,
    rung: i32,
    /// The cells of the tabs and the edge below all that belongs to them.
    tabs: Vec<Area>,
    low: i32,
    /// Where the people of the open place are seen.
    window: Option<Area>,
}

/// What a key looks like.
enum Face {
    Cap(Cap<'static>),
    /// A planet so large.
    Ball(i32, bool, &'static str),
    Troop(Dress, Tone, &'static str),
    House(Race, Tone, &'static str),
}

impl Globe {
    fn stage(&mut self, free: Free, home: Home, chairs: &Chairs) -> &mut Stage {
        let looks = chairs.looks();
        let shows = (free.number(), home, looks, chairs.all.iter().map(|chair| chair.side).collect());
        if self.shows.as_ref() != Some(&shows) {
            let mut first = free.level().first;
            chairs.seat(&mut first);
            // Where nobody plays nobody has a base.
            for tile in &mut first.tiles {
                if tile.side.is_some_and(|side| chairs.all.iter().all(|chair| chair.side != side)) {
                    (tile.side, tile.unit, tile.cover) = (None, None, Cover::Empty);
                }
            }
            self.stage = Some(Stage::of(&first, Scenery { looks, home }));
            self.shows = Some(shows);
            self.shot = None;
        }
        self.stage.as_mut().expect("it was made")
    }
}

impl Setup {
    fn of(version: Version, number: i32) -> Self {
        let mut random = Random(number);
        let mut left: Vec<Race> = Race::ALL[1..].iter().map(|(_, race)| *race).collect();
        let mut seat = |who, sharp| {
            let race = random.pick(&left);
            left.retain(|other| *other != race);
            Seat { who, sharp, look: race.into(), figure: None, since: -STIRRED }
        };
        // One AI, and two places free: each of them says so.
        let seats = [seat(Who::Ai, 2), seat(Who::None, 1), seat(Who::None, 3)];
        let free = Free { size: 5, rivals: 1, sharp: 2, planet: random.pick(&Vec::from_iter(0..10_000)) };
        Self {
            version,
            free,
            home: random.pick(&Home::ALL).1,
            seats,
            turned: [0.; 2],
            speed: [0.; 2],
            touched: false,
            globe: Globe::default(),
            page: Page::Main,
            tab: 1,
            land: LANDS[0],
            fog: false,
            ground: None,
            thrown: None,
            houses: Vec::new(),
            troops: Vec::new(),
            people: None,
            sees_base: false,
            random,
            finger: None,
            over: None,
            focus: None,
            shaken: None,
            ms: 0.,
            leaves: None,
            go: None,
        }
    }

    /// As it was left for a match, or a new one.
    pub fn new(shared: &Shared) -> Self {
        let mut new = Self::of(shared.version, 1 + (shared.now as i64 % 100_000) as i32);
        if let (Some(chairs), Some(free)) = (&shared.chairs, shared.free()) {
            (new.free, new.home, new.land) = (free, chairs.home, chairs.land);
            new.seats.iter_mut().for_each(|seat| seat.who = Who::None);
            for chair in &chairs.all {
                let Some(at) = SIDES.iter().position(|side| *side == chair.side) else { continue };
                let seat = &mut new.seats[at];
                seat.look = chair.look;
                seat.who = if chair.sharp.is_some() { Who::Ai } else { Who::Person };
                seat.sharp = chair.sharp.unwrap_or(seat.sharp);
            }
        }
        new
    }

    /// An AI, a person and a free place.
    fn with_friend(mut self) -> Self {
        (self.seats[0].who, self.seats[1].who) = (Who::Person, Who::Ai);
        self.free.rivals = 2;
        self
    }

    fn count(&self) -> u32 {
        self.seats.iter().filter(|seat| seat.who != Who::None).count() as u32
    }

    fn chairs(&self, own: Look) -> Chairs {
        let own = Chair { side: Side::Red, sharp: None, look: own };
        let sits = self.seats.iter().zip(SIDES).filter(|(seat, _)| seat.who != Who::None);
        let chair = |(seat, side): (&Seat, Side)| Chair {
            side,
            sharp: (seat.who == Who::Ai).then_some(seat.sharp),
            look: seat.look,
        };
        Chairs { all: [own].into_iter().chain(sits.map(chair)).collect(), home: self.home, land: self.land }
    }

    /// The planet knows how many play. Three rivals have no room on a small one: then it is the next larger.
    fn seated(&mut self) {
        let count = self.count().max(1);
        if count > *Free::digits(&[self.free.size]).end() {
            self.resize(5);
        }
        self.free.rivals = count;
    }

    fn resize(&mut self, size: u32) {
        if size != self.free.size {
            self.throw();
            self.free.size = size;
        }
    }

    fn can_be(&self, size: u32) -> bool {
        self.count() <= *Free::digits(&[size]).end()
    }

    fn plan(&self, zones: &Zones) -> Plan {
        let Zones { width, height, upright, .. } = *zones;
        let low = height - (zones.bottom - 20).max(0);
        let (top, down) = if upright { (zones.top + 8, low - 100) } else { (8, low - 76) };
        let mut plan = Plan { figure: SMALL, rung: 10, low: down, ..Plan::default() };
        let square = |middle: i32, above: i32, below: i32, most: i32| {
            let size = (below - above).min(most).max(24);
            [middle - size / 2, above + (below - above - size) / 2, size]
        };
        // The part for the planet, and the part for the places: below it, or at its right.
        let beside = !upright;
        // Lying, the planet has a third of what the keys at the right leave.
        let sky = if beside { ((width - 78) * 2 / 5).min(width - 78 - 268) } else { width };
        let field = if beside { [sky, width - 78 - sky] } else { [0, width] };
        plan.name = [sky / 2, top];
        if matches!(self.page, Page::Find(_) | Page::More) {
            let below = if upright { low - 180 } else { down - 30 };
            plan.planet = square(sky / 2, top + 40, below, sky - 20);
            if matches!(self.page, Page::Find(_)) && !upright {
                plan.planet = square(width / 2, top + 40, low - 100, 200);
                plan.name[0] = width / 2;
            }
            let items = [Item::Find, Item::Goal, Item::Ground, Item::Fog];
            if self.page == Page::More {
                for (i, item) in (0..).zip(items) {
                    plan.grid.push((
                        item,
                        if upright {
                            let step = ((width - 14) / 4).min(64);
                            [width / 2 + (2 * i - 3) * step / 2 - step / 2 + 1, low - 163, step - 2, 46 + BELOW]
                        } else {
                            [field[0] + 10 + i * 56, 110, 54, 38 + BELOW]
                        },
                    ));
                }
            }
            return plan;
        }
        let middle = |i: i32, left: i32, wide: i32, count: i32| left + (2 * i + 1) * wide / (2 * count);
        match self.version {
            Version::Arrows => {
                let step = (field[1] / 3).min(118);
                let left = field[0] + (field[1] - 3 * step) / 2;
                let (bar, high) = (step - 6, if zones.low() || beside { 27 } else { 30 });
                let room = down - top - if beside { 0 } else { 200 };
                if step >= MIDDLE[0] + 6 && room >= MIDDLE[1] + 3 * high {
                    plan.figure = MIDDLE;
                }
                let all = plan.figure[1] + 14 + 3 * high;
                let above = if beside { top + (down - top - all) / 2 } else { down - all };
                for i in 0..3 {
                    let x = middle(i, left, 3 * step, 3);
                    plan.seats[i as usize] = [x, above + plan.figure[1]];
                    let place = i as usize;
                    for (k, line) in (0..).zip([Bar::People(place), Bar::Who(place), Bar::Sharp(place)]) {
                        plan.bars.push((line, [x - bar / 2, above + plan.figure[1] + 14 + k * high, bar, high - 4]));
                    }
                }
                if zones.low() {
                    // Beside the planet, for below it there is no room.
                    plan.planet = square(74, top + 2, above - 6, 130);
                    plan.name = [width * 3 / 4 - 8, top + 4];
                    plan.bars.push((Bar::Size, [width / 2 + 16, top + 34, 104, 23]));
                    plan.grid.push((Item::New, [width / 2 + 41, top + 62, 54, 38 + BELOW]));
                } else {
                    let under = if beside { (top + 34 + sky).min(low - 40) } else { above - 42 };
                    plan.bars.push((Bar::Size, [sky / 2 - if beside { 72 } else { 84 }, under, if beside { 90 } else { 104 }, 26]));
                    plan.grid.push((Item::New, [sky / 2 + if beside { 24 } else { 36 }, under - 6, 54, 38 + BELOW]));
                    plan.planet = square(sky / 2, top + 22, under - 10, sky - 8);
                }
            }
            Version::Tabs => {
                let cell = (field[1] - 8) / 4;
                let wide = zones.width >= 380 && upright;
                let (radius, step) = match () {
                    () if beside => (19, 70),
                    () if zones.low() => (19, 55),
                    () => (23, 66),
                };
                if wide && cell >= MIDDLE[0] + 4 {
                    plan.figure = MIDDLE;
                }
                let tall = plan.figure[1] + 24;
                let above = if beside { top } else { down + 4 - tall - 2 * step - 8 };
                let left = field[0] + (field[1] - 4 * cell) / 2;
                plan.tabs = (0..4).map(|i| [left + i * cell, above, cell, tall]).collect();
                for i in 0..3 {
                    plan.seats[i as usize] = [left + (i + 1) * cell + cell / 2, above + plan.figure[1] - 1];
                }
                let items = match self.tab {
                    0 => vec![
                        Item::Size(4),
                        Item::Size(5),
                        Item::Size(6),
                        Item::New,
                        Item::Find,
                        Item::Goal,
                        Item::Ground,
                        Item::Fog,
                    ],
                    tab => {
                        let seat = tab - 1;
                        vec![
                            Item::Who(seat, Who::None),
                            Item::Who(seat, Who::Person),
                            Item::Who(seat, Who::Ai),
                            Item::Sharp(seat, 1),
                            Item::Sharp(seat, 2),
                            Item::Sharp(seat, 3),
                        ]
                    }
                };
                let total = 4 * cell;
                // At the right his people, large enough to see what they are.
                let wide = if self.tab == 0 { 0 } else { (total * 37 / 100).clamp(94, 130) };
                let count = if self.tab == 0 { 4 } else { 3 };
                let across = ((total - wide - if wide > 0 { 6 } else { 0 }) / count).min(74);
                let first = left + (total - if wide > 0 { wide + 6 } else { 0 } - count * across) / 2;
                if wide > 0 {
                    let (x, y, seat) = (left + total - wide - 5, above + tall + 7, self.tab - 1);
                    let high = 2 * step - 56;
                    plan.window = Some([x, y, wide, high]);
                    plan.bars.push((Bar::Units(seat), [x, y + high + 3, wide, 22]));
                    plan.bars.push((Bar::Buildings(seat), [x, y + high + 27, wide, 22]));
                }
                for (i, item) in (0..).zip(items) {
                    let x = first + (i % count) * across + across / 2;
                    let y = above + tall + 8 + (i / count) * step;
                    plan.grid.push((item, [x - across / 2 + 1, y, across - 2, 2 * radius + BELOW]));
                }
                plan.low = above + tall + 2 * step + 6;
                plan.planet = if zones.low() {
                    plan.name = [width * 2 / 3, top + 10];
                    square(70, top, above - 6, 130)
                } else if beside {
                    square(sky / 2, top + 24, low - 10, sky - 8)
                } else {
                    square(sky / 2, top + 22, above - 8, sky - 16)
                };
            }
            Version::Ladder => {
                let words = 66;
                let left = field[0] + if beside { 0 } else { ((width - 330) / 2).max(6) };
                let wide = if beside { field[1] + 2 } else { width - 2 * (left - field[0]) };
                let step = (wide - words) / 3;
                let short = zones.low() || beside;
                let (rung, picture) = if short { (18, 0) } else { (24, 38) };
                let room = down - top - 170;
                if step >= MIDDLE[0] + 2 && room >= MIDDLE[1] + 5 * rung + 2 * picture {
                    plan.figure = MIDDLE;
                }
                plan.rung = if short { 9 } else { 11 };
                let pictures = if beside { 2 * 34 } else { 2 * picture };
                let all = plan.figure[1] + 20 + 5 * rung + pictures;
                let above = if beside { top } else { down - all };
                let first = above + plan.figure[1] + 14 + rung / 2;
                for (k, (word, ..)) in RUNGS.iter().enumerate() {
                    plan.labels.push((word, [left, first + k as i32 * rung]));
                }
                for i in 0..3 {
                    let x = left + words + i * step + step / 2;
                    let place = i as usize;
                    plan.seats[place] = [x, above + plan.figure[1]];
                    for k in 0..5 {
                        plan.rungs.push((Item::Rung(place, k), [x, first + k as i32 * rung]));
                    }
                    if pictures > 0 {
                        let (high, radius) = (pictures / 2, pictures / 4 - 1);
                        let y = first + 5 * rung - rung / 2 + 4;
                        for (k, item) in (0..).zip([Item::Units(place), Item::Buildings(place)]) {
                            plan.grid.push((item, [x - step / 2 + 1, y + k * high, step - 2, 2 * radius]));
                            if i == 0 {
                                let word = [word!("store.units"), word!("store.buildings")][k as usize];
                                plan.labels.push((word, [left, y + k * high + radius]));
                            }
                        }
                    }
                }
                // The planet has a ladder of its own.
                let (x, y) = if beside {
                    (sky / 2 - 60, (top + 46 + sky).min(low - 56))
                } else if zones.low() {
                    (width / 2 + 24, top + 34)
                } else {
                    (16, (top + 26 + above) / 2 - rung)
                };
                for k in 0..3 {
                    plan.rungs.push((Item::Size(6 - k as u32), [x, y + k * rung]));
                    plan.labels.push((SIZES[2 - k as usize], [x + 15, y + k * rung]));
                }
                plan.grid.push((
                    Item::New,
                    if beside {
                        [sky / 2 + 14, y - 6, 54, 38 + BELOW]
                    } else {
                        [width - 62, y + rung - 24, 54, 46 + BELOW - if short { 8 } else { 0 }]
                    },
                ));
                plan.planet = if zones.low() {
                    plan.name = [width * 3 / 4 - 10, top + 2];
                    square(70, top, above - 6, 130)
                } else if beside {
                    square(sky / 2, top + 22, y - 14, sky - 8)
                } else {
                    square(width / 2 + 4, top + 22, above - 8, width - 136)
                };
            }
        }
        plan
    }

    /// Whether this is what is chosen now. None: it is no choice among others.
    fn is_chosen(&self, item: Item) -> Option<bool> {
        Some(match item {
            Item::Size(size) => self.free.size == size,
            Item::Who(seat, who) => self.seats[seat].who == who,
            Item::Sharp(seat, sharp) => self.seats[seat].who == Who::Ai && self.seats[seat].sharp == sharp,
            Item::Rung(seat, rung) => {
                let (Seat { who, sharp, .. }, (_, other, at)) = (&self.seats[seat], RUNGS[rung]);
                *who == other && (other != Who::Ai || *sharp == at)
            }
            _ => return None,
        })
    }

    /// Whether a tap does something. What is off keeps its place.
    fn is_on(&self, item: Item) -> bool {
        let sits = |seat: usize| self.seats[seat].who != Who::None;
        match item {
            Item::Size(size) => self.can_be(size),
            Item::Sharp(seat, _) | Item::Step(Bar::Sharp(seat), _) => self.seats[seat].who == Who::Ai,
            Item::Units(seat) | Item::Buildings(seat) | Item::Step(Bar::People(seat) | Bar::Units(seat) | Bar::Buildings(seat), _) => {
                sits(seat)
            }
            Item::Digit(digit) => matches!(&self.page, Page::Find(typed) if fits(typed, digit)),
            _ => true,
        }
    }

    /// The keys as hexagons with a word, and the star.
    fn keys(&self, zones: &Zones, plan: &Plan) -> Vec<(Item, Face, Area)> {
        let cap = |sign, word| Face::Cap(Cap { sign, word, room: ALONE, ..Cap::default() });
        let main = places(zones, Main::Outside(3), Row::None, &Told::default()).main;
        let mut keys = vec![(Item::Back, cap("back", word!("key.back")), main[0])];
        if let Page::Find(typed) = &self.page {
            if !typed.is_empty() {
                keys.push((Item::Undo, cap("undo", word!("key.undo")), main[1]));
            }
            for (digit, place) in (1..10).chain([0]).zip(digits(zones)) {
                const FIGURES: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
                let sign = FIGURES[digit as usize];
                keys.push((Item::Digit(digit), Face::Cap(Cap { sign, form: Form::Thing, ..Cap::default() }), place));
            }
            return keys;
        }
        // The tab of the planet holds all that the others keep behind this key.
        if self.page == Page::Main && self.version != Version::Tabs {
            keys.push((Item::More, cap("settings", "More"), main[1]));
        }
        if self.count() > 0 {
            let star = Cap { form: Form::Star, state: State::Next, word: word!("key.play"), ..Cap::default() };
            keys.push((Item::Play, Face::Cap(star), main[2]));
        }
        for &(item, place) in &plan.grid {
            let words = self.version != Version::Ladder;
            let tone = |seat: usize| Tone::side(SIDES[seat] as u8);
            let face = match item {
                Item::Size(size) => {
                    Face::Ball([5, 8, 11][size as usize - 4], self.free.size == size, SIZES[size as usize - 4])
                }
                Item::New => cap("again", word!("key.new")),
                Item::Who(_, who) => cap(["close", "talk", "settings"][who as usize], who.word()),
                Item::Sharp(_, sharp) => {
                    cap(["fast-1", "fast-2", "fast-3"][sharp as usize - 1], SHARPS[sharp as usize - 1])
                }
                Item::Units(seat) => {
                    let word = if words { word!("store.units") } else { "" };
                    Face::Troop(self.seats[seat].look.units, tone(seat), word)
                }
                Item::Buildings(seat) => {
                    let word = if words { word!("store.buildings") } else { "" };
                    Face::House(self.seats[seat].look.buildings, tone(seat), word)
                }
                Item::Find => cap("next", word!("key.find")),
                Item::Goal => cap("win", ["Land 60", "Land 80", "Land 40"][self.land_at()]),
                Item::Ground => cap("free", ground(self.home)),
                _ => cap("galaxies", if self.fog { "Fog" } else { "No fog" }),
            };
            keys.push((item, face, place));
        }
        keys
    }

    fn land_at(&self) -> usize {
        LANDS.iter().position(|land| *land == self.land).unwrap_or(0)
    }

    /// All that can be tapped, with what it is called.
    fn stops(&self, zones: &Zones, plan: &Plan) -> Vec<(Item, String, Area)> {
        let keys = self.keys(zones, plan).into_iter().map(|(item, face, place)| {
            let word = match (item, face) {
                (Item::Digit(digit), _) => digit.to_string(),
                (Item::Units(_), _) => word!("store.units").into(),
                (Item::Buildings(_), _) => word!("store.buildings").into(),
                (_, Face::Cap(cap)) => cap.word.into(),
                (_, Face::Ball(.., word)) => word.into(),
                _ => String::new(),
            };
            (item, word, place)
        });
        let mut all: Vec<_> = keys.collect();
        for (i, place) in plan.tabs.iter().enumerate() {
            let word = if i == 0 { "Planet".into() } else { self.told(i - 1) };
            all.push((Item::Tab(i), word, *place));
        }
        for &(bar, [x, y, wide, high]) in &plan.bars {
            // Each half of the line, and the line above and below it.
            let half = wide / 2;
            all.push((Item::Step(bar, false), format!("{}, before", self.bar(bar)), [x - 2, y - 2, half + 2, high + 4]));
            all.push((Item::Step(bar, true), format!("{}, next", self.bar(bar)), [x + half, y - 2, half + 2, high + 4]));
        }
        let step = plan.rungs.get(1).map_or(20, |(_, [_, y])| y - plan.rungs[0].1[1]);
        for &(item, [x, y]) in &plan.rungs {
            let (word, place) = match item {
                Item::Rung(seat, rung) => {
                    let side = ["Yellow", "Green", "Blue"][seat];
                    (format!("{side}: {}", RUNGS[rung].0), [x - 27, y - step / 2, 54, step])
                }
                Item::Size(size) => (SIZES[size as usize - 4].into(), [x - 14, y - step / 2, 68, step]),
                _ => continue,
            };
            all.push((item, word, place));
        }
        all
    }

    fn told(&self, seat: usize) -> String {
        let Seat { who, sharp, .. } = self.seats[seat];
        if who == Who::Ai { SHARPS[sharp as usize - 1].into() } else { who.word().into() }
    }

    fn bar(&self, bar: Bar) -> &'static str {
        match bar {
            Bar::Size => SIZES[self.free.size as usize - 4],
            Bar::People(seat) => figure(self.seats[seat].look.buildings).1,
            Bar::Who(seat) => self.seats[seat].who.word(),
            Bar::Sharp(seat) => SHARPS[self.seats[seat].sharp as usize - 1],
            Bar::Units(_) => word!("store.units"),
            Bar::Buildings(_) => word!("store.buildings"),
        }
    }

    fn under(&self, zones: &Zones, spot: (i32, i32)) -> Option<Item> {
        let plan = self.plan(zones);
        self.stops(zones, &plan).into_iter().find(|(.., place)| inside(*place, spot)).map(|(item, ..)| item)
    }

    fn is_on_planet(&self, zones: &Zones, (x, y): (i32, i32)) -> bool {
        let [left, top, size] = self.plan(zones).planet;
        let far = f64::from(x - left - size / 2).hypot(f64::from(y - top - size / 2));
        far < f64::from(size) * RADIUS + 6.
    }

    fn throw(&mut self) {
        self.thrown = Some((self.globe.shot.take().map(|(.., shot)| shot), 0.));
        (self.turned, self.speed, self.touched) = ([0.; 2], [0.; 2], false);
    }

    fn tap(&mut self, item: Item, shared: &mut Shared) {
        let now = self.ms;
        if !self.is_on(item) {
            self.shaken = Some((item, now));
            return shared.output.sounds.push(Sound::No);
        }
        let mut sound = Sound::Choose;
        match item {
            Item::Back => {
                sound = Sound::Tap;
                self.page = match self.page {
                    Page::Find(_) if self.version != Version::Tabs => Page::More,
                    Page::Find(_) | Page::More => Page::Main,
                    Page::Main => {
                        sound = Sound::Step;
                        shared.set_free(None);
                        self.go = Some(Go::Far(0));
                        Page::Main
                    }
                };
            }
            Item::More => self.page = Page::More,
            Item::Play => {
                sound = Sound::Tap;
                shared.set_free(Some(self.free));
                shared.chairs = Some(self.chairs(shared.save.look));
                shared.version = self.version;
                self.leaves = Some(0.);
            }
            Item::New => {
                self.throw();
                let all: Vec<u32> = (0..10_000).filter(|planet| *planet != self.free.planet).collect();
                self.free.planet = self.random.pick(&all);
                self.home = self.ground.unwrap_or_else(|| self.random.pick(&Home::ALL).1);
            }
            Item::Size(size) => self.resize(size),
            Item::Tab(tab) => (self.tab, self.sees_base) = (tab, false),
            Item::Who(seat, who) => {
                (self.seats[seat].who, self.seats[seat].since) = (who, now);
                self.seated();
            }
            Item::Sharp(seat, sharp) => (self.seats[seat].sharp, self.seats[seat].since) = (sharp, now),
            Item::Rung(seat, rung) => {
                let ((_, who, sharp), place) = (RUNGS[rung], &mut self.seats[seat]);
                (place.who, place.since) = (who, now);
                if who == Who::Ai {
                    place.sharp = sharp;
                }
                self.seated();
            }
            Item::Step(bar, on) => {
                let way = |at: usize, count: usize| if on { (at + 1) % count } else { (at + count - 1) % count };
                match bar {
                    Bar::Size => {
                        let mut at = way(self.free.size as usize - 4, 3);
                        if !self.can_be(at as u32 + 4) {
                            at = way(at, 3);
                        }
                        self.resize(at as u32 + 4);
                    }
                    Bar::People(seat) => {
                        let race = Race::ALL[way(self.seats[seat].look.buildings as usize, 6)].1;
                        (self.seats[seat].look, self.seats[seat].since) = (race.into(), now);
                    }
                    Bar::Units(seat) => {
                        self.sees_base = false;
                        let units = &mut self.seats[seat].look.units;
                        let at = Dress::ALL.iter().position(|(_, one)| one == units).unwrap_or(0);
                        *units = Dress::ALL[way(at, 6)].1;
                    }
                    Bar::Buildings(seat) => {
                        self.sees_base = true;
                        let seat = &mut self.seats[seat];
                        seat.look.buildings = Race::ALL[way(seat.look.buildings as usize, 6)].1;
                        seat.since = now;
                    }
                    Bar::Who(seat) => {
                        let who = Who::ALL[way(self.seats[seat].who as usize, 3)].0;
                        (self.seats[seat].who, self.seats[seat].since) = (who, now);
                        self.seated();
                    }
                    Bar::Sharp(seat) => {
                        let sharp = way(self.seats[seat].sharp as usize - 1, 3) as u32 + 1;
                        (self.seats[seat].sharp, self.seats[seat].since) = (sharp, now);
                    }
                }
            }
            Item::Units(seat) => {
                let units = &mut self.seats[seat].look.units;
                let at = Dress::ALL.iter().position(|(_, one)| one == units).unwrap_or(0);
                *units = Dress::ALL[(at + 1) % 6].1;
            }
            Item::Buildings(seat) => {
                let seat = &mut self.seats[seat];
                seat.look.buildings = Race::ALL[(seat.look.buildings as usize + 1) % 6].1;
                seat.since = now;
            }
            Item::Find => self.page = Page::Find(Vec::new()),
            Item::Goal => self.land = LANDS[(self.land_at() + 1) % LANDS.len()],
            Item::Ground => {
                self.home = Home::ALL[(self.home as usize + 1) % 6].1;
                self.ground = Some(self.home);
            }
            Item::Fog => self.fog = !self.fog,
            Item::Undo => {
                if let Page::Find(typed) = &mut self.page {
                    typed.pop();
                }
            }
            Item::Digit(digit) => {
                let Page::Find(typed) = &mut self.page else { return };
                typed.push(digit);
                if typed.len() == 7 {
                    let number = typed.iter().fold(0, |number, digit| number * 10 + digit);
                    self.page = Page::Main;
                    if let Some(free) = Free::of(number) {
                        self.throw();
                        self.free = free;
                        // So many places as the number says: the last ones leave, or an AI comes.
                        for i in 0..3 {
                            let (count, seat) = (self.count(), &mut self.seats[i]);
                            if count < free.rivals && seat.who == Who::None {
                                seat.who = Who::Ai;
                            }
                            seat.sharp = free.sharp;
                        }
                        for i in (0..3).rev() {
                            if self.count() > free.rivals {
                                self.seats[i].who = Who::None;
                            }
                        }
                    }
                }
            }
        }
        shared.output.sounds.push(sound);
    }

    /// True while something moves that is not a figure.
    fn step(&mut self, seconds: f64, still: bool) -> bool {
        self.ms += seconds * 1000.;
        let mut moves = false;
        if let Some((_, since)) = &mut self.thrown {
            *since += seconds * 1000.;
            moves = true;
            if *since >= COMES || still {
                self.thrown = None;
            }
        }
        self.shaken = self.shaken.filter(|(_, since)| !still && self.ms - since < SHAKEN);
        let held = self.finger.as_ref().is_some_and(|(_, _, turns, _)| *turns);
        if !held && !still {
            let fades = (-3. * seconds).exp();
            for i in 0..2 {
                self.turned[i] += self.speed[i] * (1. - fades) / 3.;
                self.speed[i] *= fades;
            }
            if !self.touched {
                self.turned[0] += TURN * seconds;
            }
            self.turned[0] = (self.turned[0] + 180.).rem_euclid(360.) - 180.;
            self.turned[1] = self.turned[1].clamp(-65., 65.);
        }
        moves | held | self.shaken.is_some() | self.speed.iter().any(|speed| speed.abs() > 2.)
    }

    /// Paints what the next picture needs. Only one new house or troop at a time. True if there may be more.
    fn prepare(&mut self, zones: &Zones, plan: &Plan, own: Look) -> bool {
        let size = plan.planet[2];
        // Half degrees, so that not each picture is another one.
        let way = self.turned.map(|far| (far * 2.).round() as i32);
        let chairs = self.chairs(own);
        let stage = self.globe.stage(self.free, self.home, &chairs);
        stage.aside(f64::from(way[0]) / 2., 0.);
        stage.tilt(f64::from(way[1]) / 2.);
        if !self.globe.shot.as_ref().is_some_and(|(of, turned, _)| (*of, *turned) == (size, way)) {
            let stage = self.globe.stage.as_mut().expect("it was made");
            self.globe.shot = Some((size, way, Shot::take(stage, room(size, zones))));
        }
        if let Some([.., wide, high]) = plan.window {
            let shows = (self.seats[self.tab - 1].look, self.home, self.sees_base, [wide - 2, high - 2]);
            if self.people.as_ref().is_none_or(|(shown, _)| *shown != shows) {
                self.people = Some((shows, people(shows.0, shows.1, shows.2, shows.3)));
            }
        }
        for (item, _) in &plan.grid {
            match *item {
                Item::Units(seat) => {
                    let units = self.seats[seat].look.units;
                    if !self.troops.iter().any(|(dress, _)| *dress == units) {
                        self.troops.push((units, troop(units)));
                        return true;
                    }
                }
                Item::Buildings(seat) => {
                    let race = self.seats[seat].look.buildings;
                    if !self.houses.iter().any(|(one, _)| *one == race) {
                        self.houses.push((race, house(race)));
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// A place, and who sits there: an AI is its figure and talks, behind a person stands their colour, nobody is an
    /// empty stool.
    fn draw_seat(&mut self, picture: &mut Picture, plan: &Plan, seat: usize, still: bool) {
        let [x, floor] = plan.seats[seat];
        let [wide, high] = plan.figure;
        let side = Tone::side(SIDES[seat] as u8);
        let place = &mut self.seats[seat];
        if place.who == Who::None {
            return stool(picture, [x, floor], wide * 2 / 5, [Tone::Night, Tone::Shade]);
        }
        if place.who == Who::Person {
            let radius = wide * 3 / 5 - 2;
            shape::hexagon(picture, [x, floor - high / 2 - 2], radius, [side; 2]);
        }
        stool(picture, [x, floor], wide * 2 / 5, [side; 2]);
        let (who, _) = figure(place.look.buildings);
        if !place.figure.as_ref().is_some_and(|one| one.is(who, plan.figure)) {
            place.figure = Some(Character::seated(who, plan.figure));
        }
        let now = now(self.ms, place.who, place.sharp, self.ms - place.since < STIRRED, still);
        let sky = if place.who == Who::Person { side } else { Tone::Night };
        let at = [x - wide / 2, floor - high + 2];
        place.figure.as_mut().expect("it was made").draw(picture, at, seat == 2, sky, &now);
    }

    fn touch(&self, item: Item) -> Touch {
        let held = self.finger.as_ref().filter(|(finger, ..)| !finger.drags).and_then(|(_, item, ..)| *item);
        match Some(item) {
            item if item == held => Touch::Pressed,
            item if item == self.focus => Touch::Focus,
            item if item == self.over => Touch::Over,
            _ => Touch::None,
        }
    }

    fn aside(&self, item: Item) -> i32 {
        let shaken = self.shaken.filter(|(shaken, _)| *shaken == item);
        shaken.map_or(0, |(_, since)| kit::motion::shake(self.ms - since))
    }

    fn draw_keys(&self, picture: &mut Picture, zones: &Zones, plan: &Plan) {
        for (item, face, [x, y, wide, high]) in self.keys(zones, plan) {
            let (touch, on, chosen) = (self.touch(item), self.is_on(item), self.is_chosen(item));
            let x = x + self.aside(item);
            let word = !matches!(face, Face::Troop(.., "") | Face::House(.., ""));
            let (middle, radius) = (x + wide / 2, (high - if word { BELOW } else { 0 }) / 2);
            let quiet = picture.quiet(Tone::Night);
            let border = match () {
                () if !on => Tone::Shade,
                () if touch == Touch::None => quiet,
                () => Tone::Snow,
            };
            let less = i32::from(touch == Touch::Pressed) * 2;
            let under = [middle, y + 2 * radius + 3];
            let ink = if on { Tone::Snow } else { quiet };
            match face {
                Face::Cap(cap) => {
                    let state = match () {
                        () if !on => State::Dear,
                        () if chosen == Some(true) => State::Next,
                        () => cap.state,
                    };
                    Cap { touch, state, ms: self.ms, ..cap }.draw(picture, [x, y, wide, high]);
                }
                Face::Ball(size, is_it, word) => {
                    let (face, ball) = match () {
                        () if is_it => (Tone::Snow, Tone::Shade),
                        () if on => (Tone::Shade, picture.quiet(Tone::Shade)),
                        () => (Tone::Night, Tone::Shade),
                    };
                    shape::hexagon(picture, [middle, y + radius], radius - less, [face, border]);
                    disc(picture, [middle, y + radius], f64::from(size), ball);
                    edged(picture, word, under, false, ink);
                }
                Face::Troop(units, side, word) => {
                    let troop = self.troops.iter().find(|(one, _)| *one == units);
                    let troop = troop.map(|(_, troop)| tinted(troop, side)).filter(|_| on);
                    looks(picture, [middle, y + radius], radius - less, troop.as_ref(), border);
                    edged(picture, word, under, false, ink);
                }
                Face::House(race, side, word) => {
                    let house = self.houses.iter().find(|(one, _)| *one == race);
                    let house = house.map(|(_, house)| tinted(house, side)).filter(|_| on);
                    looks(picture, [middle, y + radius], radius - less, house.as_ref(), border);
                    edged(picture, word, under, false, ink);
                }
            }
        }
    }

    /// A long hexagon with an arrow at both ends.
    fn draw_bars(&self, picture: &mut Picture, plan: &Plan) {
        for &(bar, [x, y, wide, high]) in &plan.bars {
            let [before, next] = [false, true].map(|on| Item::Step(bar, on));
            let (on, x) = (self.is_on(next), x + self.aside(before) + self.aside(next));
            let touched = [before, next].map(|item| self.touch(item) != Touch::None);
            let quiet = picture.quiet(Tone::Night);
            let (face, border) = if on { (Tone::Shade, quiet) } else { (Tone::Night, Tone::Shade) };
            let (half, tall) = (f64::from(wide) / 2., f64::from(high) / 2.);
            let inside = |across: f64, down: f64| down.abs() <= tall && across.abs() + down.abs() * 0.577 <= half;
            shape::trace(picture, [x, y, wide, high], inside, [face, border]);
            let ink = if on { Tone::Snow } else { Tone::Shade };
            for (at, right, touched) in [(x + 10, false, touched[0]), (x + wide - 10, true, touched[1])] {
                shape::triangle(picture, [at, y + high / 2], if touched && on { 7 } else { 5 }, right, ink);
            }
            let ink = if on { Tone::Snow } else { quiet };
            text::centred(picture, self.bar(bar), x + wide / 2, y + high / 2 - 5, false, ink);
        }
    }

    fn draw_ladder(&self, picture: &mut Picture, plan: &Plan) {
        for seat in 0..4 {
            let own = |item: &Item| match item {
                Item::Rung(of, _) => *of == seat,
                _ => seat == 3,
            };
            let rungs: Vec<_> = plan.rungs.iter().filter(|(item, _)| own(item)).collect();
            if let [(_, [x, top]), .., (_, [_, low])] = rungs[..] {
                picture.fill(*x - 1, *top, 2, low - top, Tone::Shade);
            }
        }
        for &(item, [x, y]) in &plan.rungs {
            let (x, chosen) = (x + self.aside(item), self.is_chosen(item) == Some(true));
            let (on, touch) = (self.is_on(item), self.touch(item));
            let border = if touch == Touch::None { picture.quiet(Tone::Night) } else { Tone::Snow };
            let tones = match item {
                Item::Rung(_, 4) if chosen => [Tone::Snow, Tone::Snow],
                Item::Rung(seat, _) if chosen => [Tone::side(SIDES[seat] as u8), Tone::Snow],
                _ if chosen => [Tone::Snow; 2],
                _ if on => [Tone::Shade, border],
                _ => [Tone::Night, Tone::Shade],
            };
            shape::hexagon(picture, [x, y], if chosen { plan.rung } else { plan.rung - 3 }, tones);
        }
        for (word, [x, y]) in &plan.labels {
            let small = self.version == Version::Ladder && *word == SIZES[0] && !self.can_be(4);
            let ink = if small { picture.quiet(Tone::Night) } else { Tone::Snow };
            text::line(picture, word, *x, y - 5, false, ink);
        }
    }

    /// A line that runs below the tabs and around the open one, down to the end of what belongs to it.
    fn draw_tabs(&mut self, picture: &mut Picture, plan: &Plan, still: bool) {
        let [first, .., last] = plan.tabs[..] else { return };
        let [left, above, cell, tall] = first;
        let (right, line) = (last[0] + last[2], above + tall);
        let ink = Tone::Snow;
        let [x, ..] = plan.tabs[self.tab];
        picture.fill(left, line, x - left, 1, ink);
        picture.fill(x + cell, line, right - x - cell, 1, ink);
        picture.fill(x, above - 4, cell, 1, ink);
        picture.fill(x, above - 4, 1, tall + 5, ink);
        picture.fill(x + cell - 1, above - 4, 1, tall + 5, ink);
        picture.fill(left, line, 1, plan.low - line, ink);
        picture.fill(right - 1, line, 1, plan.low - line, ink);
        picture.fill(left, plan.low, right - left, 1, ink);
        if let (Some([x, y, wide, high]), Some((_, people))) = (plan.window, &self.people) {
            let sits = self.seats[self.tab - 1].who != Who::None;
            let border = if sits { picture.quiet(Tone::Night) } else { Tone::Shade };
            kit::plate::framed(picture, [x, y, wide, high], Tone::Night, border);
            let side = Tone::side(SIDES[self.tab - 1] as u8);
            for (at, tone) in people.tones.iter().enumerate().filter(|_| sits) {
                let (across, down) = ((at % people.width) as i32, (at / people.width) as i32);
                picture.set(x + 1 + across, y + 1 + down, if *tone == Tone::Red { side } else { *tone });
            }
        }
        // A planet as its tab, as large as it is chosen.
        let radius = [11, 15, 19][self.free.size as usize - 4];
        let at = [left + cell / 2, above + plan.figure[1] / 2 + 6];
        crate::ball::draw(picture, &crate::ball::closed(radius), at);
        for (i, place) in plan.tabs.iter().enumerate() {
            let word = if i == 0 { "Planet".into() } else { self.told(i - 1) };
            let touch = self.touch(Item::Tab(i)) != Touch::None;
            let ink = if self.tab == i || touch { Tone::Snow } else { picture.quiet(Tone::Night) };
            text::centred(picture, &word, place[0] + cell / 2, line - 13, false, ink);
        }
        (0..3).for_each(|seat| self.draw_seat(picture, plan, seat, still));
    }

    fn draw(&mut self, picture: &mut Picture, zones: &Zones, plan: &Plan, still: bool) {
        draw_stars(picture, &HERE, self.ms / 1000.);
        self.draw_planet(picture, zones, plan);
        match &self.page {
            Page::Find(typed) => {
                let all: Vec<String> = typed.iter().map(u32::to_string).chain(vec!["-".into(); 7]).collect();
                let number = format!("{} {}", all[..3].concat(), all[3..7].concat());
                let words = [word!("free.size"), word!("free.rivals"), word!("free.sharp"), word!("free.digits")];
                edged(picture, &number, plan.name, true, Tone::Snow);
                let below = [plan.name[0], plan.name[1] + 24];
                edged(picture, words[typed.len().min(3)], below, false, Tone::Snow);
            }
            Page::More => {
                edged(picture, &name(self.free), plan.name, true, Tone::Snow);
                edged(picture, &title(self.free), [plan.name[0], plan.name[1] + 22], false, Tone::Snow);
            }
            Page::Main => {
                edged(picture, &name(self.free), plan.name, true, Tone::Snow);
                if self.version == Version::Tabs {
                    self.draw_tabs(picture, plan, still);
                } else {
                    (0..3).for_each(|seat| self.draw_seat(picture, plan, seat, still));
                }
                self.draw_bars(picture, plan);
                self.draw_ladder(picture, plan);
            }
        }
        self.draw_keys(picture, zones, plan);
        if self.count() == 0 && !matches!(self.page, Page::Find(_)) {
            // In the place of the star, as in the store.
            let [x, y, wide, high] = places(zones, Main::Outside(3), Row::None, &Told::default()).main[2];
            let rows = text::split("Nobody plays against you", wide.min(110), false);
            for (i, row) in (0..).zip(&rows) {
                let x = (x + wide / 2).min(zones.width - 6 - text::width(row, false) / 2);
                let y = y + high - 9 - (rows.len() as i32 - 1 - i) * 12;
                edged(picture, row, [x, y], false, Tone::Snow);
            }
        }
    }

    fn draw_planet(&self, picture: &mut Picture, zones: &Zones, plan: &Plan) {
        let [x, y, size] = plan.planet;
        let (wide, new) = (f64::from(zones.width), self.globe.shot.as_ref().map(|(.., shot)| shot));
        let Some((old, ms)) = &self.thrown else {
            return new.into_iter().for_each(|shot| shot.draw(picture, x, y));
        };
        // Up in an arc and out at the right, the next one from the left.
        let part = (ms / AWAY).min(1.);
        if let Some(old) = old.as_ref().filter(|_| part < 1.) {
            let up = (part * 2.6).sin() * f64::from(size) * 0.5;
            old.draw(picture, x + (part * part * wide) as i32, y - up as i32);
        }
        let part = ((ms - AWAY * 0.6) / (COMES - AWAY * 0.6)).clamp(0., 1.);
        let left = (1. - part).powi(3) * wide;
        let bounce = (part * TAU / 2.).sin() * (1. - part) * f64::from(size) * 0.3;
        new.into_iter().for_each(|shot| shot.draw(picture, x - left as i32, y - bounce as i32));
    }
}

/// Calm, then it thinks, then it is angry. A person is quiet. `stirred`: it has something to say.
fn now(ms: f64, who: Who, sharp: u32, stirred: bool, still: bool) -> Now {
    let mood = match who {
        Who::Ai => [Mood::Calm, Mood::Thinking, Mood::Angry][sharp as usize - 1],
        _ => Mood::Calm,
    };
    let hum = (0.35 + 0.3 * (ms / 700.).sin()) * f64::from(sharp) / 3.;
    let loud = if stirred { 0.95 } else { hum };
    let loud = (who == Who::Ai).then_some(loud);
    Now { seconds: ms / 1000., mood, speech: Speech { loud, ..Speech::default() }, still }
}

/// A picture of red in the colour of another side.
fn tinted(picture: &Picture, side: Tone) -> Picture {
    let mut tinted = picture.clone();
    tinted.tones.iter_mut().filter(|tone| **tone == Tone::Red).for_each(|tone| *tone = side);
    tinted
}

/// What looks out of a hexagon. Nothing: it is off.
fn looks(picture: &mut Picture, at: [i32; 2], radius: i32, thing: Option<&Picture>, border: Tone) {
    match thing {
        None => shape::hexagon(picture, at, radius, [Tone::Night, border]),
        thing => looks_out(picture, at, radius, thing, border),
    }
}

/// A hexagon that lies flat, with its edge below.
fn stool(picture: &mut Picture, [x, y]: [i32; 2], half: i32, tones: [Tone; 2]) {
    let high = half / 4 + 1;
    let inside = |across: f64, down: f64| {
        let half = f64::from(half);
        down.abs() <= f64::from(high) && across.abs() <= half - down.abs() * half * 0.4 / f64::from(high)
    };
    for (down, tones) in [(3, [Tone::Shade; 2]), (0, tones)] {
        shape::trace(picture, [x - half, y - high + down, 2 * half, 2 * high], inside, tones);
    }
}

/// Light letters with a line of night around them.
fn edged(picture: &mut Picture, words: &str, [x, y]: [i32; 2], big: bool, ink: Tone) {
    for (u, v) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        text::centred(picture, words, x + u, y + v, big, Tone::Night);
    }
    text::centred(picture, words, x, y, big, ink);
}

impl Place for Setup {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        let zones = Zones::new(&shared.screen);
        if self.leaves.is_some() {
            return;
        }
        match input {
            Input::Press { id, x, y } if self.finger.is_none() => {
                let spot = zones.pixel(x, y);
                let item = self.under(&zones, spot);
                let turns = item.is_none() && self.thrown.is_none() && self.is_on_planet(&zones, spot);
                if turns {
                    (self.touched, self.speed) = (true, [0.; 2]);
                }
                (self.over, self.focus) = (None, None);
                self.finger = Some((Finger { id, from: spot, drags: false }, item, turns, spot));
            }
            Input::Move { id, x, y } => {
                let spot = zones.pixel(x, y);
                let size = self.plan(&zones).planet[2];
                let under = self.under(&zones, spot);
                let Some((finger, item, turns, last)) = self.finger.as_mut().filter(|(one, ..)| one.id == id) else {
                    return;
                };
                finger.go(spot, &zones);
                let gone = [spot.0 - last.0, spot.1 - last.1].map(f64::from);
                *last = spot;
                // Along a ladder the finger takes the choice with it.
                let along = match (*item, under) {
                    (Some(Item::Rung(seat, from)), Some(Item::Rung(other, to))) if seat == other && from != to => {
                        *item = under;
                        under
                    }
                    _ => None,
                };
                if *turns {
                    let degrees = (1. / (f64::from(size) * RADIUS)).to_degrees();
                    let way = [-gone[0] * degrees, gone[1] * degrees];
                    for i in 0..2 {
                        self.turned[i] += way[i];
                        self.speed[i] = self.speed[i] * 0.6 + (way[i] * 60.).clamp(-400., 400.) * 0.4;
                    }
                    self.turned[1] = self.turned[1].clamp(-65., 65.);
                }
                if let Some(rung) = along {
                    self.tap(rung, shared);
                }
            }
            Input::Release { id, .. } | Input::Cancel { id } => {
                let Some((finger, item, ..)) = self.finger.take_if(|(one, ..)| one.id == id) else { return };
                if !finger.drags
                    && matches!(input, Input::Release { .. })
                    && let Some(item) = item
                {
                    self.tap(item, shared);
                }
            }
            Input::Hover { x, y } => self.over = self.under(&zones, zones.pixel(x, y)),
            Input::Key(key) => {
                let stops = self.stops(&zones, &self.plan(&zones));
                let at = stops.iter().position(|(item, ..)| Some(*item) == self.focus);
                let go = |way: usize| Some(stops[at.map_or(0, |at| (at + way) % stops.len())].0);
                match key {
                    Key::Next | Key::Right | Key::Down => self.focus = go(1),
                    Key::Left | Key::Up => self.focus = go(stops.len() - 1),
                    Key::Accept if self.focus.is_some() || self.count() > 0 => {
                        self.tap(self.focus.unwrap_or(Item::Play), shared);
                    }
                    Key::Back => self.tap(Item::Back, shared),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let (zones, still) = (Zones::new(&shared.screen), shared.still);
        if let Some(ms) = self.leaves {
            let square = self.plan(&zones).planet;
            let ms = if still { NEARER } else { ms + seconds * 1000. };
            self.leaves = Some(ms);
            draw_stars(picture, &HERE, self.ms / 1000.);
            let [east, north] = self.turned.map(|far| far * (1. - eased(ms)));
            let chairs = self.chairs(shared.save.look);
            let stage = self.globe.stage(self.free, self.home, &chairs);
            stage.aside(east, 0.);
            stage.tilt(north);
            let corner = f64::from(zones.width).hypot(zones.height.into());
            let [x, y, size] = square;
            disc(picture, [x + size / 2, y + size / 2], eased(ms) * corner, stage.sky());
            nearer(stage, picture, &zones, square, ms);
            let go = (ms >= NEARER).then(|| Go::Play { level: self.free.number(), hard: false });
            return Frame { fresh: true, next: Some(0.), go };
        }
        let moves = self.step(seconds, still);
        let plan = self.plan(&zones);
        let mut painted = self.prepare(&zones, &plan, shared.save.look);
        while painted && still {
            painted = self.prepare(&zones, &plan, shared.save.look);
        }
        self.draw(picture, &zones, &plan, still);
        let next = if moves || painted { Some(0.) } else { (!still).then_some(1. / 15.) };
        Frame { fresh: true, next, go: self.go.take() }
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let zones = Zones::new(&shared.screen);
        let stops = self.stops(&zones, &self.plan(&zones)).into_iter();
        stops.map(|(item, name, place)| Control { name, place, on: self.is_on(item) }).collect()
    }

    fn said(&self, _shared: &Shared) -> Vec<String> {
        vec![name(self.free)]
    }
}

pub(crate) const SCENES: &[Scene] = &[
    ("arrows", || Box::new(Setup::of(Version::Arrows, 5)) as Box<dyn Place>),
    ("tabs", || Box::new(Setup::of(Version::Tabs, 5))),
    ("ladder", || Box::new(Setup::of(Version::Ladder, 5))),
    ("arrows-friend", || Box::new(Setup::of(Version::Arrows, 5).with_friend())),
    ("tabs-friend", || Box::new(Setup::of(Version::Tabs, 5).with_friend())),
    ("ladder-friend", || Box::new(Setup::of(Version::Ladder, 5).with_friend())),
    ("tabs-planet", || Box::new(Setup { tab: 0, ..Setup::of(Version::Tabs, 5) })),
    ("arrows-more", || Box::new(Setup { page: Page::More, ..Setup::of(Version::Arrows, 5) })),
    ("friends", || Box::new(Starts(Setup::of(Version::Arrows, 5).with_friend(), false))),
];

/// Goes into the match at once.
struct Starts(Setup, bool);

impl Place for Starts {
    fn input(&mut self, _shared: &mut Shared, _input: Input) {}

    fn frame(&mut self, shared: &mut Shared, _seconds: f64, _picture: &mut Picture) -> Frame {
        if !std::mem::replace(&mut self.1, true) {
            self.0.tap(Item::Play, shared);
        }
        let level = self.0.free.number();
        Frame { fresh: false, next: Some(0.), go: Some(Go::Play { level, hard: false }) }
    }

    fn controls(&self, _shared: &Shared) -> Vec<Control> {
        Vec::new()
    }
}
