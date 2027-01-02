//! Free play, alone or together: who sits at the table, and the planet between them. Three ways to choose it.

use std::f64::consts::TAU;

use kit::character::{Character, MIDDLE, Mood, Now, SMALL, Speech};
use kit::column::Place as Area;
use kit::key::{ALONE, BELOW, Form, Key as Cap, State, Touch};
use kit::plate::Told;
use kit::{Picture, Tone, plate, shape, text};
use planet::Home;
use planet::build::world::{Dress, Look, Looks, Race};
use rules::{Free, Random, Side};

use crate::free::{Finger, HERE, NEARER, RADIUS, Shot, digits, eased, fits, inside, nearer, title};
use crate::match_::{Chair, Chairs, Scenery};
use crate::place::{Frame, Go, Main, Place, Row, Shared, places, room};
use crate::play::cover::stands;
use crate::play::hud::Zones;
use crate::play::stage::Stage;
use crate::scenes::Scene;
use crate::space::{circle, disc, draw_stars, draw_sun};
use crate::store::{house, looks_out, troop};
use crate::words::word;
use crate::{Control, Input, Key, Sound, ball};

/// Which of the three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Version {
    Table,
    Orbit,
    Machine,
}

/// Degrees a second a planet turns by itself, until the first touch.
const TURN: f64 = 6.;
/// Planets in the ring.
const RING: usize = 5;
/// Milliseconds the old planet flies away, and the next one comes.
const AWAY: f64 = 420.;
const COMES: f64 = 900.;
/// Milliseconds a figure is stirred by a tap.
const STIRRED: f64 = 1100.;
/// Percent of the land that wins.
const LANDS: [u32; 3] = [60, 80, 40];
/// Milliseconds until each reel stands: planet, people, mood. Each seat a little later than the one before.
const STOPS: [f64; 3] = [1000., 1300., 2000.];
const LATER: f64 = 160.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Back,
    More,
    Play,
    Size(u32),
    New,
    Chair(usize),
    /// One more rival.
    Add,
    Units(usize),
    Buildings(usize),
    Out(usize),
    Find,
    Goal,
    Ground,
    Fog,
    Digit(u32),
    Undo,
    /// A planet of the ring.
    Take(usize),
    Hold(usize),
    Pull,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Page {
    Main,
    Chair(usize),
    More,
    Find(Vec<u32>),
}

#[derive(Clone)]
struct Seat {
    sharp: Option<u32>,
    look: Look,
    figure: Option<Character>,
    /// Since when it is as it is.
    since: f64,
}

/// A planet and who sits at it. The own seat is the first.
#[derive(Clone)]
struct Party {
    free: Free,
    home: Home,
    seats: [Seat; 4],
    /// Degrees to the east and north, and how fast.
    turned: [f64; 2],
    speed: [f64; 2],
    touched: bool,
}

/// A planet that is painted, by what it shows and how it is turned.
#[derive(Default)]
struct Globe {
    shows: Option<(u32, Home, Looks)>,
    stage: Option<Stage>,
    shots: Vec<(i32, [i32; 2], Shot)>,
}

struct Pull {
    ms: f64,
    old: Party,
    shot: Option<Shot>,
    /// Which of planet, people and mood roll.
    rolls: [bool; 3],
    rang: usize,
}

/// What a finger drags.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Drags {
    Nothing,
    Planet,
    Ring,
    Lever,
}

pub(crate) struct Setup {
    version: Version,
    parties: Vec<Party>,
    globes: Vec<Globe>,
    /// The one that is chosen.
    at: usize,
    /// How far the ring is turned, in planets, and where it goes.
    ring: [f64; 2],
    page: Page,
    land: u32,
    fog: bool,
    ground: Option<Home>,
    held: [bool; 3],
    pull: Option<Pull>,
    /// Pixels the lever is down.
    lever: f64,
    /// The planet that was thrown away, and since when.
    thrown: Option<(Option<Shot>, f64)>,
    houses: Vec<(Race, Picture)>,
    troops: Vec<(Dress, Picture)>,
    faces: Vec<Character>,
    random: Random,
    finger: Option<(Finger, Option<Item>, Drags, (i32, i32))>,
    over: Option<Item>,
    /// Where the arrows and Tab are.
    focus: Option<usize>,
    ms: f64,
    leaves: Option<f64>,
    go: Option<Go>,
}

/// The sides at a table with so many rivals.
fn sides(rivals: u32) -> &'static [Side] {
    match rivals {
        1 => &[Side::Red, Side::Blue],
        2 => &[Side::Red, Side::Yellow, Side::Green],
        _ => &Side::ALL,
    }
}

/// The name of a planet, made of the four last digits: each number has its own.
fn name(free: Free) -> String {
    const PARTS: [[&str; 10]; 4] = [
        ["K", "T", "B", "V", "N", "M", "S", "D", "R", "L"],
        ["ar", "el", "or", "ul", "is", "am", "ok", "eth", "ol", "ir"],
        ["d", "t", "v", "m", "n", "g", "b", "k", "z", "l"],
        ["os", "ix", "a", "en", "um", "is", "on", "ea", "us", "ar"],
    ];
    let mixed = (free.planet * 7 + free.size * 1371 + free.rivals * 3557) % 10_000;
    let digit = |i: usize| (mixed / 10_u32.pow(i as u32) % 10) as usize;
    (0..4).map(|i| PARTS[i][digit(i)]).collect()
}

impl Party {
    fn new(random: &mut Random, free: Free, ground: Option<Home>) -> Self {
        let mut left: Vec<Race> = Race::ALL[1..].iter().map(|(_, race)| *race).collect();
        let mut seat = |own: bool| {
            let race = if own { Race::Basalt } else { random.pick(&left) };
            left.retain(|other| *other != race);
            let sharp = (!own).then(|| random.pick(&[1, 2, 3]));
            Seat { sharp, look: race.into(), figure: None, since: -STIRRED }
        };
        let seats = [seat(true), seat(false), seat(false), seat(false)];
        let home = ground.unwrap_or_else(|| random.pick(&Home::ALL).1);
        Self { free, home, seats, turned: [0.; 2], speed: [0.; 2], touched: false }
    }

    fn rivals(&self) -> usize {
        self.free.rivals as usize
    }

    fn looks(&self) -> Looks {
        let mut looks = Looks::default();
        for (seat, side) in self.seats.iter().zip(sides(self.free.rivals)) {
            looks[*side as usize] = seat.look;
        }
        looks
    }

    fn turn(&mut self, seconds: f64, held: bool, still: bool) {
        if held || still {
            return;
        }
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

    fn is_fast(&self) -> bool {
        self.speed.iter().any(|speed| speed.abs() > 2.)
    }

    /// Half degrees, so that not each picture is another one.
    fn way(&self) -> [i32; 2] {
        self.turned.map(|far| (far * 2.).round() as i32)
    }
}

impl Globe {
    fn stage(&mut self, party: &Party) -> &mut Stage {
        let shows = (party.free.number(), party.home, party.looks());
        if self.shows != Some(shows) {
            let scenery = Scenery { looks: shows.2, home: party.home };
            self.stage = Some(Stage::of(&party.free.level().first, scenery));
            self.shows = Some(shows);
            self.shots.clear();
        }
        self.stage.as_mut().expect("it was made")
    }

    fn is_old(&self, party: &Party, size: i32) -> bool {
        let shows = (party.free.number(), party.home, party.looks());
        self.shows != Some(shows) || !self.shots.iter().any(|(of, way, _)| (*of, *way) == (size, party.way()))
    }

    fn paint(&mut self, party: &Party, size: i32, zones: &Zones) {
        if !self.is_old(party, size) {
            return;
        }
        let way = party.way();
        let stage = self.stage(party);
        stage.aside(f64::from(way[0]) / 2., 0.);
        stage.tilt(f64::from(way[1]) / 2.);
        let shot = Shot::take(stage, room(size, zones));
        self.shots.retain(|(_, turned, _)| *turned == way);
        self.shots.push((size, way, shot));
    }

    /// The picture of this size, or the nearest one there is.
    fn shot(&self, party: &Party, size: i32) -> Option<&Shot> {
        let far = |shot: &&(i32, [i32; 2], Shot)| ((shot.0 - size).abs(), shot.1 != party.way());
        self.shots.iter().min_by_key(far).map(|(.., shot)| shot)
    }

    fn take(&mut self) -> Option<Shot> {
        self.shots.pop().map(|(.., shot)| shot)
    }
}

/// Where all stands.
struct Plan {
    /// Left, top and size of the square of the planet.
    planet: [i32; 3],
    /// The middle and the top of its name.
    name: [i32; 2],
    /// How large a figure is.
    figure: [i32; 2],
    /// The middle of the floor of each seat, the own one first, and then that of one more rival.
    seats: Vec<[i32; 2]>,
    /// The windows of the machine: planet, people, mood. And the way of its lever.
    windows: [Area; 3],
    lever: Area,
    /// The sun, and how far the ring reaches.
    sun: [i32; 2],
    reach: [f64; 2],
}

/// What a key looks like.
enum Face {
    Cap(Cap<'static>),
    /// A planet so large, and whether it is the one.
    Ball(i32, bool, &'static str),
    Troop(Dress),
    House(Race),
}

/// So high is what stands below the floor of a seat: half a stool and its word.
const FLOOR: i32 = 24;

impl Setup {
    fn of(version: Version, number: i32) -> Self {
        let mut random = Random(number);
        let mut new = Self {
            version,
            parties: Vec::new(),
            globes: Vec::new(),
            at: 0,
            ring: [0.; 2],
            page: Page::Main,
            land: LANDS[0],
            fog: false,
            ground: None,
            held: [false; 3],
            pull: None,
            lever: 0.,
            thrown: None,
            houses: Vec::new(),
            troops: Vec::new(),
            faces: Vec::new(),
            random: Random(number ^ 77),
            finger: None,
            over: None,
            focus: None,
            ms: 0.,
            leaves: None,
            go: None,
        };
        for i in 0..if version == Version::Orbit { RING } else { 1 } {
            let size = if version == Version::Orbit { [5, 4, 6, 5, 6][i] } else { 5 };
            let rivals = if version == Version::Orbit { [2, 1, 3, 1, 2][i] } else { 2 };
            let free = Free { size, rivals, sharp: 2, planet: random.pick(&Vec::from_iter(0..10_000)) };
            let mut party = Party::new(&mut random, free, None);
            if i == 0 {
                (party.seats[1].sharp, party.seats[2].sharp) = (Some(1), Some(3));
            }
            new.parties.push(party);
            new.globes.push(Globe::default());
        }
        new
    }

    /// As it was left for a match, or a new one.
    pub fn new(shared: &Shared) -> Self {
        let mut new = Self::of(shared.version, 1 + (shared.now as i64 % 100_000) as i32);
        if let (Some(chairs), Some(free)) = (&shared.chairs, shared.free()) {
            let party = &mut new.parties[0];
            (party.free, party.home, new.land) = (free, chairs.home, chairs.land);
            for (seat, chair) in party.seats.iter_mut().zip(&chairs.all) {
                (seat.sharp, seat.look) = (chair.sharp, chair.look);
            }
            new.spread();
        }
        new
    }

    /// With a person in the second seat.
    fn with_friend(mut self) -> Self {
        self.parties[0].seats[1].sharp = None;
        self.page = Page::Chair(1);
        self
    }

    fn party(&self) -> &Party {
        &self.parties[self.at]
    }

    /// Persons sit where they sit, whatever planet is taken, and everybody keeps the own people.
    fn spread(&mut self) {
        let from = self.party().seats.clone();
        for party in &mut self.parties {
            for (seat, from) in party.seats.iter_mut().zip(&from) {
                if from.sharp.is_none() {
                    (seat.sharp, seat.look) = (None, from.look);
                } else if seat.sharp.is_none() {
                    seat.sharp = from.sharp;
                }
            }
        }
    }

    fn chairs(&self) -> Chairs {
        let party = self.party();
        let chair = |(seat, side): (&Seat, &Side)| Chair { side: *side, sharp: seat.sharp, look: seat.look };
        let all = party.seats.iter().zip(sides(party.free.rivals)).map(chair).collect();
        Chairs { all, home: party.home, land: self.land }
    }

    fn can_add(&self) -> bool {
        let Free { size, rivals, .. } = self.party().free;
        rivals < *Free::digits(&[size]).end()
    }

    fn plan(&self, zones: &Zones) -> Plan {
        let Zones { width, height, upright, .. } = *zones;
        let low = height - (zones.bottom - 20).max(0);
        let count = self.party().rivals() + 1;
        let adds = usize::from(self.can_add() && self.version != Version::Machine);
        // What the keys leave.
        let (top, right, down) = match () {
            () if self.aside(zones) => (zones.top + 8, width - 60, low - 98),
            () if upright => (zones.top + 8, width, low - 170),
            () => (8, width - 130, low - 6),
        };
        let mut plan = Plan {
            planet: [0; 3],
            name: [right / 2, top],
            figure: SMALL,
            seats: Vec::new(),
            windows: [[0; 4]; 3],
            lever: [0; 4],
            sun: [0; 2],
            reach: [0.; 2],
        };
        let square = |middle: i32, above: i32, below: i32, most: i32| {
            let size = (below - above).min(most).max(24);
            [middle - size / 2, above + (below - above - size) / 2, size]
        };
        match self.version {
            Version::Table if upright && !zones.low() => {
                let (shown, room) = ((count - 1 + adds) as i32, down - top);
                // Three large ones side by side need room.
                plan.figure = if width >= 250 && room >= 380 { MIDDLE } else { SMALL };
                let high = plan.figure[1];
                let floor = top + 34 + high;
                let step = (width / shown).min(plan.figure[0] + 34);
                let chair = own_high(plan.figure);
                plan.seats.push([width / 2, down - FLOOR]);
                for i in 0..shown {
                    plan.seats.push([width / 2 + (2 * i - shown + 1) * step / 2, floor]);
                }
                plan.planet = square(width / 2, floor + FLOOR + 6, down - FLOOR - chair - 8, width * 3 / 4);
            }
            Version::Table => {
                // One in each corner.
                let room = (down - top - 20) / 2;
                plan.figure = if room >= MIDDLE[1] + FLOOR && !upright { MIDDLE } else { SMALL };
                let side = plan.figure[0] / 2 + 8;
                let first = down - FLOOR - (plan.figure[1] + FLOOR + 2);
                let (near, far) = (down - FLOOR, first.max(top + plan.figure[1]));
                plan.seats = [[side, near], [right - side, far], [side, far], [right - side, near]].into();
                plan.seats.truncate(count + adds);
                let most = right - 4 * side - 4;
                plan.planet = square(right / 2, top + 28, down, most);
            }
            Version::Orbit => {
                let step = (right - 8) / 4;
                plan.figure = if step >= MIDDLE[0] + 4 && down - top > 260 { MIDDLE } else { SMALL };
                let floor = down - FLOOR;
                let shown = (count + adds) as i32;
                plan.seats =
                    (0..shown).map(|i| [right / 2 + (2 * i - shown + 1) * step / 2, floor]).collect();
                let below = floor - plan.figure[1] - 10;
                let space = below - top - 26;
                // The next planet, and the ring behind it.
                let size = (space * 21 / 50).min(right * 2 / 5);
                let ring = f64::from(space - size / 2 - size / 7) / 2.;
                plan.planet = [right / 2 - size / 2, below - size, size];
                let wide = (f64::from(right) / 2. - f64::from(size) * 0.38).min(ring * 3.2);
                plan.reach = [wide, ring.min(wide * 0.8)];
                plan.sun = [right / 2, below - size / 2 - plan.reach[1] as i32];
            }
            Version::Machine => {
                let side = right - if self.aside(zones) { 50 } else { 56 + if upright { 8 } else { 0 } };
                plan.figure =
                    if side / 4 >= MIDDLE[0] + 2 && down - top > 420 { MIDDLE } else { SMALL };
                let people = plan.figure[1] + 22;
                let all = (down - top - 28).min(side + people + 38);
                let above = top + 28 + (down - top - 28 - all) / 2;
                let sky = all - people - 20 - 12;
                plan.windows = [
                    [8, above, side, sky],
                    [8, above + sky + 6, side, people],
                    [8, above + sky + people + 12, side, 20],
                ];
                plan.lever = [side + if self.aside(zones) { 10 } else { 16 }, above, 44, all];
                plan.name = [8 + side / 2, above - 24];
                plan.planet = square(8 + side / 2, above + 10, above + sky - 6, side);
                let floor = above + sky + 6 + people - 14;
                // The own column is narrower: its word is short.
                let own = side / 6;
                let step = (side - own) / 3;
                plan.seats = vec![[8 + own / 2, floor]];
                plan.seats.extend((0..count as i32 - 1).map(|i| [8 + own + step * i + step / 2, floor]));
            }
        }
        plan
    }

    /// The keys beside the star, and those above it.
    fn keys(&self, zones: &Zones, plan: &Plan) -> Vec<(Item, Face, Area)> {
        let cap = |sign, word| Face::Cap(Cap { sign, word, room: ALONE, ..Cap::default() });
        let mut main = places(zones, Main::Outside(3), Row::None, &Told::default()).main;
        if !zones.upright {
            main[1][1] = main[0][1] - 56;
        }
        let mut keys = vec![(Item::Back, cap("back", word!("key.back")), main[0])];
        let party = self.party();
        if let Page::Find(typed) = &self.page {
            if !typed.is_empty() {
                keys.push((Item::Undo, cap("undo", word!("key.undo")), main[1]));
            }
            for (digit, place) in (1..10).chain([0]).zip(digits(zones)) {
                const FIGURES: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
                let state = if fits(typed, digit) { State::Ready } else { State::Dear };
                let sign = FIGURES[digit as usize];
                keys.push((
                    Item::Digit(digit),
                    Face::Cap(Cap { sign, state, form: Form::Thing, ..Cap::default() }),
                    place,
                ));
            }
            return keys;
        }
        if self.page == Page::Main {
            keys.push((Item::More, cap("settings", "More"), main[1]));
        }
        let star = Cap { form: Form::Star, state: State::Next, word: word!("key.play"), ..Cap::default() };
        keys.push((Item::Play, Face::Cap(star), main[2]));
        let row: Vec<(Item, Face)> = match (&self.page, self.version) {
            (Page::Chair(seat), _) => {
                let look = party.seats[*seat].look;
                let goes = (*seat > 0 && party.rivals() > 1)
                    .then(|| (Item::Out(*seat), cap("close", "Leaves")));
                [
                    (Item::Units(*seat), Face::Troop(look.units)),
                    (Item::Buildings(*seat), Face::House(look.buildings)),
                ]
                .into_iter()
                .chain(goes)
                .collect()
            }
            (Page::More, _) => vec![
                (Item::Find, cap("next", word!("key.find"))),
                (Item::Goal, cap("win", ["Land 60", "Land 80", "Land 40"][self.land_at()])),
                (Item::Ground, cap("free", ground(party.home))),
                (Item::Fog, cap("galaxies", if self.fog { "Fog" } else { "No fog" })),
            ],
            (_, Version::Table) => {
                let size = |size: u32, radius, word| {
                    (Item::Size(size), Face::Ball(radius, party.free.size == size, word))
                };
                vec![
                    size(4, 5, "Small"),
                    size(5, 8, "Middle"),
                    size(6, 11, "Large"),
                    (Item::New, cap("again", word!("key.new"))),
                ]
            }
            (_, Version::Orbit) => vec![(Item::New, cap("again", word!("key.new")))],
            (_, Version::Machine) => {
                let hold = |i: usize, sign, word| {
                    let state = if self.held[i] { State::Next } else { State::Ready };
                    (Item::Hold(i), Face::Cap(Cap { sign, word, state, ..Cap::default() }))
                };
                vec![
                    hold(0, "free", if self.held[0] { "Held" } else { "Planet" }),
                    hold(1, "base", if self.held[1] { "Held" } else { "Rivals" }),
                    hold(2, "hard", if self.held[2] { "Held" } else { "Mood" }),
                ]
            }
        };
        let count = row.len() as i32;
        let low = zones.height - (zones.bottom - 20).max(0);
        for (i, (item, face)) in (0..).zip(row) {
            let place = if self.aside(zones) {
                [zones.width - 60, zones.top + 8 + 60 * i, 54, 46 + BELOW]
            } else if zones.upright {
                let step = ((zones.width - 14) / count).min(64);
                let x = zones.width / 2 + (2 * i - count + 1) * step / 2;
                [x - step / 2 + 1, low - 163, step - 2, 46 + BELOW]
            } else {
                [zones.width - 106 - 27, main[0][1] - 56 * (count - 1 - i), 54, 38 + BELOW]
            };
            keys.push((item, face, place));
        }
        if self.version == Version::Machine && self.page != Page::More {
            let [x, y, wide, _] = plan.lever;
            keys.push((Item::Pull, cap("again", "Pull"), [x, y + self.lever as i32, wide, 38 + BELOW]));
        }
        keys
    }

    /// Low and upright the ring and the machine have the keys of the row at their right.
    fn aside(&self, zones: &Zones) -> bool {
        zones.low() && self.version != Version::Table
    }

    fn land_at(&self) -> usize {
        LANDS.iter().position(|land| *land == self.land).unwrap_or(0)
    }

    /// Where a finger finds a seat.
    fn chair(&self, plan: &Plan, seat: usize) -> Area {
        let [x, floor] = plan.seats[seat];
        let [wide, high] = plan.figure;
        let high = if seat == 0 { own_high(plan.figure) } else { high };
        [x - wide / 2, floor - high, wide, high + FLOOR - 4]
    }

    /// Where each planet of the ring stands and how large its square is, the farthest first.
    fn belt(&self, plan: &Plan) -> Vec<(usize, [i32; 2], i32, f64)> {
        let mut belt: Vec<_> = (0..RING)
            .map(|i| {
                let turn = (i as f64 - self.ring[0]) / RING as f64 * TAU;
                let near = (1. + turn.cos()) / 2.;
                let size = f64::from(plan.planet[2]) * (0.3 + 0.7 * near.powf(1.6));
                let at = [
                    f64::from(plan.sun[0]) + plan.reach[0] * turn.sin(),
                    f64::from(plan.sun[1]) + plan.reach[1] * turn.cos(),
                ];
                (i, at.map(|at| at.round() as i32), (size / 6.).round() as i32 * 6, near)
            })
            .collect();
        belt.sort_by(|a, b| a.3.total_cmp(&b.3));
        belt
    }

    fn under(&self, zones: &Zones, spot: (i32, i32)) -> Option<Item> {
        let plan = self.plan(zones);
        let keys = self.keys(zones, &plan);
        if let Some((item, ..)) = keys.iter().find(|(.., place)| inside(*place, spot)) {
            return Some(*item);
        }
        if matches!(self.page, Page::Find(_) | Page::More) {
            return None;
        }
        let count = self.party().rivals() + 1;
        let seat = (0..plan.seats.len()).find(|seat| inside(self.chair(&plan, *seat), spot));
        if let Some(seat) = seat {
            return Some(if seat < count { Item::Chair(seat) } else { Item::Add });
        }
        if self.version == Version::Orbit {
            let hit = |(i, [x, y], size, _): &(usize, [i32; 2], i32, f64)| {
                let half = (size / 2).max(20);
                (*i != self.at && inside([x - half, y - half, 2 * half, 2 * half], spot)).then_some(*i)
            };
            return self.belt(&plan).iter().rev().find_map(hit).map(Item::Take);
        }
        None
    }

    fn is_on_planet(&self, zones: &Zones, (x, y): (i32, i32)) -> bool {
        let [left, top, size] = self.plan(zones).planet;
        let far = f64::from(x - left - size / 2).hypot(f64::from(y - top - size / 2));
        far < f64::from(size) * RADIUS + 6.
    }

    fn another(&mut self, free: Free) -> Free {
        let planet = self.random.pick(&Vec::from_iter((0..10_000).filter(|planet| *planet != free.planet)));
        Free { planet, ..free }
    }

    fn throw(&mut self) {
        self.thrown = Some((self.globes[self.at].take(), 0.));
        let party = &mut self.parties[self.at];
        (party.turned, party.speed, party.touched) = ([0.; 2], [0.; 2], false);
    }

    fn tap(&mut self, item: Item, shared: &mut Shared) {
        if self.pull.is_some() {
            return;
        }
        let (at, now) = (self.at, self.ms);
        let mut sound = Sound::Choose;
        match item {
            Item::Back => {
                sound = Sound::Tap;
                self.page = match self.page {
                    Page::Main => {
                        sound = Sound::Step;
                        shared.set_free(None);
                        self.go = Some(Go::Far(0));
                        Page::Main
                    }
                    Page::Find(_) => Page::More,
                    _ => Page::Main,
                };
            }
            Item::More => self.page = Page::More,
            Item::Play => {
                sound = Sound::Tap;
                shared.set_free(Some(self.party().free));
                (shared.chairs, shared.version) = (Some(self.chairs()), self.version);
                self.leaves = Some(0.);
            }
            Item::Size(size) => {
                if size != self.party().free.size {
                    self.throw();
                    let free = &mut self.parties[at].free;
                    free.size = size;
                    free.rivals = free.rivals.min(*Free::digits(&[size]).end());
                }
            }
            Item::New if self.version == Version::Orbit => {
                for i in 0..RING {
                    let free = self.parties[i].free;
                    let seats = self.parties[i].seats.clone();
                    let free = self.another(free);
                    self.parties[i] = Party::new(&mut self.random, free, self.ground);
                    for (seat, old) in self.parties[i].seats.iter_mut().zip(seats) {
                        if old.sharp.is_none() {
                            *seat = old;
                        }
                    }
                }
                self.ring[1] += RING as f64;
            }
            Item::New => {
                self.throw();
                let free = self.party().free;
                self.parties[at].free = self.another(free);
                self.parties[at].home = self.ground.unwrap_or_else(|| self.random.pick(&Home::ALL).1);
            }
            Item::Chair(seat) => {
                // The own seat is always a person.
                if seat > 0 {
                    let chair = &mut self.parties[at].seats[seat];
                    chair.sharp = match chair.sharp {
                        None => Some(1),
                        Some(3) => None,
                        Some(sharp) => Some(sharp + 1),
                    };
                    chair.since = now;
                    self.spread();
                }
                self.page = Page::Chair(seat);
            }
            Item::Add => {
                let free = &mut self.parties[at].free;
                free.rivals += 1;
                let seat = free.rivals as usize;
                self.parties[at].seats[seat].since = now;
                self.page = Page::Chair(seat);
            }
            Item::Out(seat) => {
                let party = &mut self.parties[at];
                party.seats[seat..].rotate_left(1);
                party.free.rivals -= 1;
                self.page = Page::Main;
            }
            Item::Units(seat) => {
                let units = &mut self.parties[at].seats[seat].look.units;
                let next = Dress::ALL.iter().position(|(_, one)| one == units).map_or(0, |i| (i + 1) % 6);
                *units = Dress::ALL[next].1;
                self.spread();
            }
            Item::Buildings(seat) => {
                let chair = &mut self.parties[at].seats[seat];
                let next = (chair.look.buildings as usize + 1) % 6;
                chair.look.buildings = Race::ALL[next].1;
                chair.since = now;
                self.spread();
            }
            Item::Find => self.page = Page::Find(Vec::new()),
            Item::Goal => self.land = LANDS[(self.land_at() + 1) % LANDS.len()],
            Item::Ground => {
                let home = Home::ALL[(self.party().home as usize + 1) % 6].1;
                self.ground = Some(home);
                self.parties.iter_mut().for_each(|party| party.home = home);
            }
            Item::Fog => self.fog = !self.fog,
            Item::Undo => {
                if let Page::Find(typed) = &mut self.page {
                    typed.pop();
                }
            }
            Item::Digit(digit) => {
                let Page::Find(typed) = &mut self.page else { return };
                if fits(typed, digit) {
                    typed.push(digit);
                    if typed.len() == 7 {
                        let number = typed.iter().fold(0, |number, digit| number * 10 + digit);
                        self.page = Page::Main;
                        if let Some(free) = Free::of(number) {
                            self.throw();
                            let party = &mut self.parties[at];
                            party.free = free;
                            let bots = party.seats.iter_mut().filter_map(|seat| seat.sharp.as_mut());
                            bots.for_each(|sharp| *sharp = free.sharp);
                        }
                    }
                } else {
                    sound = Sound::No;
                }
            }
            Item::Take(planet) => {
                let way = (planet as f64 - self.ring[1]).rem_euclid(RING as f64);
                self.ring[1] += if way > RING as f64 / 2. { way - RING as f64 } else { way };
                self.comes();
            }
            Item::Hold(reel) => self.held[reel] = !self.held[reel],
            Item::Pull => {
                if self.held == [true; 3] {
                    sound = Sound::No;
                } else {
                    sound = Sound::Step;
                    self.roll();
                }
            }
        }
        shared.output.sounds.push(sound);
    }

    /// The planet that comes to the front of the ring is the one that is chosen.
    fn comes(&mut self) {
        self.at = (self.ring[1].round() as i64).rem_euclid(RING as i64) as usize;
        self.page = Page::Main;
    }

    fn roll(&mut self) {
        let rolls = self.held.map(|held| !held);
        let old = self.party().clone();
        let mut party = old.clone();
        let people = (1..4).rev().find(|seat| old.seats[*seat].sharp.is_none()).unwrap_or(1) as u32;
        if rolls[0] && rolls[1] {
            party.free.rivals = self.random.pick(&Vec::from_iter(people..=3));
        }
        if rolls[0] {
            let sizes = (4..=6).filter(|size| *Free::digits(&[*size]).end() >= party.free.rivals);
            party.free.size = self.random.pick(&Vec::from_iter(sizes));
            party.free = self.another(party.free);
            party.home = self.ground.unwrap_or_else(|| self.random.pick(&Home::ALL).1);
            (party.turned, party.speed, party.touched) = ([0.; 2], [0.; 2], false);
        }
        let new = Party::new(&mut self.random, party.free, None);
        for (seat, new) in party.seats.iter_mut().zip(new.seats).skip(1).filter(|(seat, _)| seat.sharp.is_some()) {
            if rolls[1] {
                seat.look = new.look;
            }
            if rolls[2] {
                seat.sharp = new.sharp;
            }
        }
        let shot = self.globes[self.at].take();
        self.pull = Some(Pull { ms: 0., old, shot, rolls, rang: 0 });
        self.parties[self.at] = party;
        self.page = Page::Main;
    }

    /// True while something moves that is not a figure.
    fn step(&mut self, seconds: f64, still: bool, shared: &mut Shared) -> bool {
        self.ms += seconds * 1000.;
        let ms = seconds * 1000.;
        let mut moves = false;
        if let Some((_, since)) = &mut self.thrown {
            *since += ms;
            moves = true;
            if *since >= COMES || still {
                self.thrown = None;
            }
        }
        if let Some(pull) = &mut self.pull {
            pull.ms += ms;
            moves = true;
            let seats = self.parties[self.at].rivals().max(pull.old.rivals());
            let mut stops = vec![];
            for (reel, stop) in STOPS.iter().enumerate().filter(|(reel, _)| pull.rolls[*reel]) {
                let count = if reel == 0 { 1 } else { seats };
                stops.extend((0..count).map(|i| stop + i as f64 * LATER));
            }
            stops.sort_by(f64::total_cmp);
            let rang = stops.iter().filter(|stop| pull.ms >= **stop).count();
            if rang > pull.rang {
                shared.output.sounds.push(Sound::Claim((rang - 1).min(4) as u8));
                pull.rang = rang;
            }
            if rang == stops.len() || still {
                self.pull = None;
                let now = self.ms;
                self.parties[self.at].seats.iter_mut().for_each(|seat| seat.since = now);
            }
        }
        let drags = self.finger.as_ref().map_or(Drags::Nothing, |(_, _, drags, _)| *drags);
        if drags != Drags::Lever && self.lever > 0. {
            self.lever = (self.lever - seconds * 420.).max(0.);
            moves = true;
        }
        if drags != Drags::Ring {
            let far = self.ring[1] - self.ring[0];
            if far.abs() > 0.004 && !still {
                self.ring[0] += far * (1. - (-7. * seconds).exp());
                moves = true;
            } else {
                self.ring[0] = self.ring[1];
            }
        }
        let held = drags == Drags::Planet;
        let party = &mut self.parties[self.at];
        party.turn(seconds, held, still);
        moves | held | party.is_fast() | (drags != Drags::Nothing)
    }

    /// Paints what the next picture needs. Only one new planet, house or troop at a time.
    fn prepare(&mut self, zones: &Zones, plan: &Plan) -> bool {
        let front = plan.planet[2];
        if self.version == Version::Orbit && self.page != Page::Find(Vec::new()) {
            let belt = self.belt(plan);
            let own = belt.iter().find(|(i, ..)| *i == self.at).map_or(front, |(_, _, size, _)| *size);
            self.globes[self.at].paint(&self.parties[self.at], own, zones);
            let next = belt.iter().rev().find(|(i, _, size, _)| self.globes[*i].is_old(&self.parties[*i], *size));
            if let Some((i, _, size, _)) = next {
                self.globes[*i].paint(&self.parties[*i], *size, zones);
                return true;
            }
        } else {
            self.globes[self.at].paint(&self.parties[self.at], front, zones);
        }
        let looks: Vec<Look> = self.party().seats.iter().map(|seat| seat.look).collect();
        let house_of = |look: &&Look| !self.houses.iter().any(|(race, _)| *race == look.buildings);
        if let Some(look) = looks.iter().find(house_of) {
            self.houses.push((look.buildings, house(look.buildings)));
            return true;
        }
        let Page::Chair(seat) = self.page else { return false };
        let units = looks[seat].units;
        let is_new = !self.troops.iter().any(|(dress, _)| *dress == units);
        if is_new {
            self.troops.push((units, troop(units)));
        }
        is_new
    }

    /// The colour of the seat that is open.
    fn side(&self) -> Tone {
        let Page::Chair(seat) = self.page else { return Tone::Red };
        Tone::side(sides(self.party().free.rivals)[seat] as u8)
    }

    fn house(&self, race: Race) -> Option<&Picture> {
        self.houses.iter().find(|(one, _)| *one == race).map(|(_, house)| house)
    }

    /// A seat, and who sits there. `figure`: whether the one on it is drawn here.
    fn draw_seat(&mut self, picture: &mut Picture, plan: &Plan, seat: usize, [figure, word]: [bool; 2], still: bool) {
        let [x, floor] = plan.seats[seat];
        let [wide, high] = plan.figure;
        let party = &self.parties[self.at];
        let side = Tone::side(sides(party.free.rivals)[seat] as u8);
        let is_open = self.page == Page::Chair(seat);
        let Seat { sharp, look, since, .. } = party.seats[seat];
        if sharp.is_none() {
            // An empty chair: its back, and its seat.
            let radius = own_high(plan.figure) / 2 - 2;
            shape::hexagon(picture, [x, floor - radius - 3], radius, [side; 2]);
            shape::hexagon(picture, [x, floor - radius - 3], radius - 3, [Tone::Shade, Tone::Night]);
        }
        stool(picture, [x, floor], wide * 2 / 5, if is_open { Tone::Snow } else { side }, side);
        if let Some(sharp) = sharp.filter(|_| figure) {
            let who = stands(look.buildings);
            let chair = &mut self.parties[self.at].seats[seat];
            let is = |one: &Character| one.is(who, plan.figure);
            if !chair.figure.as_ref().is_some_and(is) {
                chair.figure = Some(Character::seated(who, plan.figure));
            }
            let now = now(self.ms, sharp, self.ms - since < STIRRED, still);
            // Who sits at the right looks to the left.
            let left = x > plan.planet[0] + plan.planet[2] / 2 + 8;
            let at = [x - wide / 2, floor - high + 2];
            chair.figure.as_mut().expect("it was made").draw(picture, at, left, Tone::Night, &now);
        }
        if word {
            let told = told(seat, sharp);
            let y = floor + 11;
            edged(picture, told, [x, y], false);
        }
    }

    fn draw_keys(&self, picture: &mut Picture, zones: &Zones, plan: &Plan) {
        let held = self.finger.as_ref().filter(|(finger, ..)| !finger.drags).and_then(|(_, item, ..)| *item);
        for (i, (item, face, place)) in self.keys(zones, plan).into_iter().enumerate() {
            let touch = match Some(item) {
                item if item == held => Touch::Pressed,
                _ if self.focus == Some(i) => Touch::Focus,
                item if item == self.over => Touch::Over,
                _ => Touch::None,
            };
            let [x, y, wide, high] = place;
            let (x, radius) = (x + wide / 2, (high - BELOW) / 2);
            let border = if touch == Touch::None { picture.quiet(Tone::Night) } else { Tone::Snow };
            let less = i32::from(touch == Touch::Pressed) * 2;
            match face {
                Face::Cap(cap) => Cap { touch, ms: self.ms, ..cap }.draw(picture, place),
                Face::Ball(size, is_it, word) => {
                    let (face, ball) =
                        if is_it { (Tone::Snow, Tone::Shade) } else { (Tone::Shade, picture.quiet(Tone::Shade)) };
                    shape::hexagon(picture, [x, y + radius], radius - less, [face, border]);
                    disc(picture, [x, y + radius], f64::from(size), ball);
                    edged(picture, word, [x, y + 2 * radius + 3], false);
                }
                Face::Troop(units) => {
                    let troop = self.troops.iter().find(|(one, _)| *one == units).map(|(_, troop)| troop);
                    let troop = troop.map(|troop| tinted(troop, self.side()));
                    looks_out(picture, [x, y + radius], radius - less, troop.as_ref(), border);
                    edged(picture, word!("store.units"), [x, y + 2 * radius + 3], false);
                }
                Face::House(race) => {
                    let house = self.house(race).map(|house| tinted(house, self.side()));
                    looks_out(picture, [x, y + radius], radius - less, house.as_ref(), border);
                    edged(picture, word!("store.buildings"), [x, y + 2 * radius + 3], false);
                }
            }
        }
    }

    fn draw(&mut self, picture: &mut Picture, zones: &Zones, plan: &Plan, still: bool) {
        draw_stars(picture, &HERE, self.ms / 1000.);
        let finds = matches!(self.page, Page::Find(_));
        let count = self.party().rivals() + 1;
        match self.version {
            Version::Machine => self.draw_machine(picture, zones, plan, still),
            _ => {
                if !finds {
                    // Behind the planet, then in front of it.
                    (1..count).for_each(|seat| self.draw_seat(picture, plan, seat, [true; 2], still));
                }
                if self.version == Version::Orbit {
                    self.draw_ring(picture, plan);
                } else {
                    self.draw_planet(picture, zones, plan);
                }
                if !finds {
                    self.draw_seat(picture, plan, 0, [true; 2], still);
                    if let Some([x, floor]) = plan.seats.get(count) {
                        stool(picture, [*x, *floor], plan.figure[0] * 2 / 5, Tone::Shade, Tone::Shade);
                        let high = 38 + BELOW;
                        let place = [x - 27, floor - high - 2, 54, high];
                        Cap { sign: "key-rank-1", word: "Rival", ms: self.ms, ..Cap::default() }
                            .draw(picture, place);
                    }
                }
            }
        }
        let rolls = self.pull.as_ref().is_some_and(|pull| pull.rolls[0] && pull.ms < STOPS[0]);
        let free = self.party().free;
        match &self.page {
            Page::Find(typed) => {
                let all: Vec<String> = typed.iter().map(u32::to_string).chain(vec!["-".into(); 7]).collect();
                let number = format!("{} {}", all[..3].concat(), all[3..7].concat());
                let words = [word!("free.size"), word!("free.rivals"), word!("free.sharp"), word!("free.digits")];
                edged(picture, &number, plan.name, true);
                edged(picture, words[typed.len().min(3)], [plan.name[0], plan.name[1] + 24], false);
            }
            _ if rolls => {}
            page => {
                edged(picture, &name(free), plan.name, true);
                if *page == Page::More {
                    edged(picture, &title(free), [plan.name[0], plan.name[1] + 22], false);
                }
            }
        }
        self.draw_keys(picture, zones, plan);
    }

    fn draw_planet(&self, picture: &mut Picture, zones: &Zones, plan: &Plan) {
        let [x, y, size] = plan.planet;
        let (wide, new) = (f64::from(zones.width), self.globes[self.at].shot(self.party(), size));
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

    fn draw_ring(&self, picture: &mut Picture, plan: &Plan) {
        let belt = self.belt(plan);
        circle(picture, plan.sun, plan.reach, Tone::Shade, false);
        let mut sun = false;
        for (i, [x, y], size, near) in belt {
            if near > 0.5 && !std::mem::replace(&mut sun, true) {
                draw_sun(picture, plan.sun, (plan.reach[1] * 0.22).clamp(6., 17.), self.ms / 1000.);
            }
            match self.globes[i].shot(&self.parties[i], size) {
                Some(shot) => shot.draw(picture, x - shot.size / 2, y - shot.size / 2),
                None => ball::draw(picture, &ball::closed((f64::from(size) * RADIUS) as i32), [x, y]),
            }
        }
    }

    fn draw_machine(&mut self, picture: &mut Picture, zones: &Zones, plan: &Plan, still: bool) {
        let (count, ms) = (self.party().rivals() + 1, self.pull.as_ref().map_or(f64::MAX, |pull| pull.ms));
        let rolls = self.pull.as_ref().map_or([false; 3], |pull| pull.rolls);
        for (reel, window) in plan.windows.iter().enumerate() {
            let border = if self.held[reel] { Tone::Snow } else { Tone::Shade };
            plate::framed(picture, *window, Tone::Night, border);
        }
        // The planet.
        let [x, y, size] = plan.planet;
        let sky = plan.windows[0];
        if rolls[0] && ms < STOPS[0] {
            let (k, part) = reel(ms / STOPS[0], 7);
            let mut cut = Picture::new(sky[2] as usize, sky[3] as usize, Tone::Night);
            cut.sky = Tone::Night;
            for (k, aside) in [(k, part), (k + 1, part - 1.)] {
                let down = (aside * f64::from(sky[3])) as i32;
                let (left, top) = (x - sky[0], y - sky[1] + down);
                let shot = match k {
                    0 => self.pull.as_ref().and_then(|pull| pull.shot.as_ref()),
                    7.. => self.globes[self.at].shot(self.party(), size),
                    _ => None,
                };
                if let Some(shot) = shot {
                    shot.draw(&mut cut, left, top);
                } else {
                    let radius = f64::from(size) * (0.3 + 0.05 * ((k * 2) % 4) as f64);
                    ball::draw(&mut cut, &ball::closed(radius as i32), [left + size / 2, top + size / 2]);
                }
            }
            paste(picture, &cut, sky);
            picture.palette = cut.palette;
        } else if let Some(shot) = self.globes[self.at].shot(self.party(), size) {
            shot.draw(picture, x, y);
        }
        for (reel, window) in plan.windows.iter().enumerate() {
            let border = if self.held[reel] { Tone::Snow } else { Tone::Shade };
            outline(picture, *window, border);
        }
        // The people and their mood.
        for seat in 0..count {
            let [is, later] = [self.party().seats[seat].sharp.is_some(), true];
            let stop = |reel: usize| STOPS[reel] + (seat.max(1) - 1) as f64 * LATER;
            let turns = |reel: usize| is && later && rolls[reel] && ms < stop(reel);
            self.draw_seat(picture, plan, seat, [!turns(1), false], still);
            let ([x, floor], [wide, high]) = (plan.seats[seat], plan.figure);
            if turns(1) {
                let (k, part) = reel(ms / stop(1), 9);
                let mut cut = Picture::new(wide as usize, high as usize, Tone::Night);
                if !self.faces.first().is_some_and(|face| face.is(stands(Race::Basalt), plan.figure)) {
                    let face = |(_, race): &(&str, Race)| Character::seated(stands(*race), plan.figure);
                    self.faces = Race::ALL.iter().map(face).collect();
                }
                for (k, aside) in [(k, part), (k + 1, part - 1.)] {
                    let race = if k >= 9 {
                        self.party().seats[seat].look.buildings as usize
                    } else {
                        (k as usize * 5 + seat * 2) % 6
                    };
                    let at = [0, (aside * f64::from(high)) as i32 + 2];
                    self.faces[race].draw(&mut cut, at, false, Tone::Night, &now(self.ms, 1, false, still));
                }
                paste(picture, &cut, [x - wide / 2, floor - high, wide, high]);
                let side = Tone::side(sides(self.party().free.rivals)[seat] as u8);
                stool(picture, [x, floor + 3], wide * 2 / 5, side, side);
            }
            let [_, top, _, tall] = plan.windows[2];
            let sharp = self.party().seats[seat].sharp;
            if turns(2) {
                let (k, part) = reel(ms / stop(2), 14);
                let mut cut = Picture::new(wide as usize, tall as usize - 2, Tone::Night);
                for (k, aside) in [(k, part), (k + 1, part - 1.)] {
                    let sharp = if k >= 14 { sharp } else { Some(1 + (k as u32 + seat as u32) % 3) };
                    let y = 5 + (aside * f64::from(tall)) as i32;
                    text::centred(&mut cut, told(seat, sharp), wide / 2, y, false, Tone::Snow);
                }
                paste(picture, &cut, [x - wide / 2, top + 1, wide, tall - 2]);
            } else {
                text::centred(picture, told(seat, sharp), x, top + 6, false, Tone::Snow);
            }
        }
        // The slot of the lever.
        if self.page != Page::More {
            let [x, y, wide, high] = plan.lever;
            plate::framed(picture, [x + wide / 2 - 4, y + 19, 8, high - 38], Tone::Night, Tone::Shade);
        }
        let _ = zones;
    }

    /// How far the lever goes.
    fn long(plan: &Plan) -> f64 {
        f64::from(plan.lever[3] - 38 - BELOW).max(20.)
    }
}

/// How high the seat of a person is.
fn own_high([wide, _]: [i32; 2]) -> i32 {
    wide * 3 / 4
}

fn ground(home: Home) -> &'static str {
    ["Ice", "Pearl", "Moss", "Lava", "Sand", "Moor"][home as usize]
}

fn told(seat: usize, sharp: Option<u32>) -> &'static str {
    match sharp {
        None if seat == 0 => "You",
        None => "Person",
        Some(sharp) => ["Sharp 1", "Sharp 2", "Sharp 3"][sharp as usize - 1],
    }
}

/// Calm, then it thinks, then it is angry. `stirred`: it has something to say.
fn now(ms: f64, sharp: u32, stirred: bool, still: bool) -> Now {
    let mood = [Mood::Calm, Mood::Thinking, Mood::Angry][sharp as usize - 1];
    let hum = 0.35 + 0.3 * (ms / 700.).sin();
    let loud = Some(if stirred { 0.95 } else { hum * sharp as f64 / 3. });
    Now { seconds: ms / 1000., mood, speech: Speech { loud, ..Speech::default() }, still }
}

/// Which thing of a reel lies in the window, and how much of it has gone by. It slows down to the last one.
fn reel(part: f64, last: i32) -> (i32, f64) {
    let way = (1. - (1. - part.clamp(0., 1.)).powf(2.2)) * f64::from(last);
    (way.floor() as i32, way.fract())
}

/// A picture of red in the colour of another side.
fn tinted(picture: &Picture, side: Tone) -> Picture {
    let mut tinted = picture.clone();
    tinted.tones.iter_mut().filter(|tone| **tone == Tone::Red).for_each(|tone| *tone = side);
    tinted
}

/// A hexagon that lies flat, with its edge below.
fn stool(picture: &mut Picture, [x, y]: [i32; 2], half: i32, border: Tone, face: Tone) {
    let high = half / 4 + 1;
    let inside = |across: f64, down: f64| {
        down.abs() <= f64::from(high) && across.abs() <= f64::from(half) - down.abs() * f64::from(half) * 0.4 / f64::from(high)
    };
    for (down, tones) in [(3, [Tone::Shade; 2]), (0, [face, border])] {
        shape::trace(picture, [x - half, y - high + down, 2 * half, 2 * high], inside, tones);
    }
}

/// Light letters with a line of night around them.
fn edged(picture: &mut Picture, words: &str, [x, y]: [i32; 2], big: bool) {
    for (u, v) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        text::centred(picture, words, x + u, y + v, big, Tone::Night);
    }
    text::centred(picture, words, x, y, big, Tone::Snow);
}

fn outline(picture: &mut Picture, [x, y, width, height]: Area, tone: Tone) {
    picture.fill(x, y, width, 1, tone);
    picture.fill(x, y + height - 1, width, 1, tone);
    picture.fill(x, y, 1, height, tone);
    picture.fill(x + width - 1, y, 1, height, tone);
}

fn paste(picture: &mut Picture, cut: &Picture, [x, y, ..]: Area) {
    for (i, tone) in cut.tones.iter().enumerate() {
        picture.set(x + (i % cut.width) as i32, y + (i / cut.width) as i32, *tone);
    }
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
                let is_open = self.pull.is_none() && self.thrown.is_none();
                let drags = match item {
                    Some(Item::Pull) => Drags::Lever,
                    None if is_open && self.is_on_planet(&zones, spot) => {
                        let party = &mut self.parties[self.at];
                        (party.touched, party.speed) = (true, [0.; 2]);
                        Drags::Planet
                    }
                    None | Some(Item::Take(_)) if self.version == Version::Orbit => Drags::Ring,
                    _ => Drags::Nothing,
                };
                (self.over, self.focus) = (None, None);
                self.finger = Some((Finger { id, from: spot, drags: false }, item, drags, spot));
            }
            Input::Move { id, x, y } => {
                let spot = zones.pixel(x, y);
                let plan = self.plan(&zones);
                let Some((finger, _, drags, last)) = self.finger.as_mut().filter(|(one, ..)| one.id == id) else {
                    return;
                };
                finger.go(spot, &zones);
                let gone = [spot.0 - last.0, spot.1 - last.1].map(f64::from);
                *last = spot;
                match drags {
                    Drags::Planet => {
                        let degrees = (1. / (f64::from(plan.planet[2]) * RADIUS)).to_degrees();
                        let way = [-gone[0] * degrees, gone[1] * degrees];
                        let party = &mut self.parties[self.at];
                        for i in 0..2 {
                            party.turned[i] += way[i];
                            party.speed[i] = party.speed[i] * 0.6 + (way[i] * 60.).clamp(-400., 400.) * 0.4;
                        }
                        party.turned[1] = party.turned[1].clamp(-65., 65.);
                    }
                    Drags::Ring if finger.drags => {
                        // Above the sun it goes the other way.
                        let way = if spot.1 < plan.sun[1] { 1. } else { -1. };
                        self.ring[0] += way * gone[0] / plan.reach[0].max(1.) / TAU * RING as f64;
                        self.at = (self.ring[0].round() as i64).rem_euclid(RING as i64) as usize;
                    }
                    Drags::Lever => {
                        let far = f64::from(spot.1 - finger.from.1);
                        self.lever = far.clamp(0., Self::long(&plan));
                    }
                    _ => {}
                }
            }
            Input::Release { id, .. } | Input::Cancel { id } => {
                let Some((finger, item, drags, _)) = self.finger.take_if(|(one, ..)| one.id == id) else {
                    return;
                };
                let is_tap = !finger.drags && matches!(input, Input::Release { .. });
                match drags {
                    Drags::Ring if finger.drags => {
                        // A short swipe already brings the next one.
                        let far = self.ring[0] - self.ring[1];
                        if far.abs() > 0.12 {
                            self.ring[1] += far.signum() * far.abs().round().max(1.);
                        }
                        self.comes();
                        shared.output.sounds.push(Sound::Choose);
                    }
                    Drags::Lever if finger.drags => {
                        if self.lever > Self::long(&self.plan(&zones)) * 0.4 {
                            self.tap(Item::Pull, shared);
                        }
                    }
                    _ if is_tap => match item {
                        Some(item) => {
                            if item == Item::Pull {
                                self.lever = Self::long(&self.plan(&zones));
                            }
                            self.tap(item, shared);
                        }
                        // Beside all keys: the seat is left as it is.
                        None if matches!(self.page, Page::Chair(_)) => self.page = Page::Main,
                        None => {}
                    },
                    _ => {}
                }
            }
            Input::Hover { x, y } => self.over = self.under(&zones, zones.pixel(x, y)),
            Input::Key(key) => {
                let keys: Vec<Item> =
                    self.keys(&zones, &self.plan(&zones)).into_iter().map(|(item, ..)| item).collect();
                match key {
                    Key::Next | Key::Right | Key::Down => {
                        self.focus = Some(self.focus.map_or(0, |at| (at + 1) % keys.len()));
                    }
                    Key::Left | Key::Up => {
                        self.focus = Some(self.focus.map_or(0, |at| (at + keys.len() - 1) % keys.len()));
                    }
                    Key::Accept => {
                        let item = self.focus.and_then(|at| keys.get(at)).copied().unwrap_or(Item::Play);
                        self.tap(item, shared);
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
        let plan = self.plan(&zones);
        if let Some(ms) = self.leaves {
            let ms = if still { NEARER } else { ms + seconds * 1000. };
            self.leaves = Some(ms);
            draw_stars(picture, &HERE, self.ms / 1000.);
            let (square, party) = (plan.planet, &self.parties[self.at]);
            let [east, north] = party.turned.map(|far| far * (1. - eased(ms)));
            let stage = self.globes[self.at].stage(party);
            stage.aside(east, 0.);
            stage.tilt(north);
            let corner = f64::from(zones.width).hypot(zones.height.into());
            let [x, y, size] = square;
            disc(picture, [x + size / 2, y + size / 2], eased(ms) * corner, stage.sky());
            nearer(stage, picture, &zones, square, ms);
            let go = (ms >= NEARER).then(|| Go::Play { level: party.free.number(), hard: false });
            return Frame { fresh: true, next: Some(0.), go };
        }
        let moves = self.step(seconds, still, shared);
        let plan = if moves { self.plan(&zones) } else { plan };
        let mut painted = self.prepare(&zones, &plan);
        while painted && still {
            painted = self.prepare(&zones, &plan);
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
        let plan = self.plan(&zones);
        let name = |item: &Item, face: &Face| match face {
            Face::Cap(cap) => match item {
                Item::Digit(digit) => digit.to_string(),
                _ => cap.word.to_string(),
            },
            Face::Ball(.., word) => word.to_string(),
            Face::Troop(_) => word!("store.units").into(),
            Face::House(_) => word!("store.buildings").into(),
        };
        let keys = self.keys(&zones, &plan).into_iter();
        let mut all: Vec<Control> =
            keys.map(|(item, face, place)| Control { name: name(&item, &face), place, on: true }).collect();
        if matches!(self.page, Page::Main | Page::Chair(_)) {
            for (seat, one) in self.party().seats.iter().enumerate().take(self.party().rivals() + 1) {
                let place = self.chair(&plan, seat);
                all.push(Control { name: told(seat, one.sharp).into(), place, on: true });
            }
        }
        all
    }

    fn said(&self, _shared: &Shared) -> Vec<String> {
        vec![name(self.party().free)]
    }
}

pub(crate) const SCENES: &[Scene] = &[
    ("table", || Box::new(Setup::of(Version::Table, 5)) as Box<dyn Place>),
    ("table-person", || Box::new(Setup::of(Version::Table, 5).with_friend())),
    ("table-more", || Box::new(Setup { page: Page::More, ..Setup::of(Version::Table, 5) })),
    ("table-find", || Box::new(Setup { page: Page::Find(vec![5, 2]), ..Setup::of(Version::Table, 5) })),
    ("orbit", || Box::new(Setup::of(Version::Orbit, 8))),
    ("machine", || Box::new(Setup::of(Version::Machine, 3))),
    ("machine-rolls", || {
        let mut rolls = Setup::of(Version::Machine, 3);
        rolls.roll();
        rolls.pull.as_mut().expect("it rolls").ms = 700.;
        Box::new(rolls)
    }),
    ("hand-over", || {
        let mut setup = Setup::of(Version::Table, 5).with_friend();
        setup.leaves = Some(NEARER);
        Box::new(Starts(setup, false))
    }),
];

/// Goes into the match at once.
struct Starts(Setup, bool);

impl Place for Starts {
    fn input(&mut self, _shared: &mut Shared, _input: Input) {}

    fn frame(&mut self, shared: &mut Shared, _seconds: f64, _picture: &mut Picture) -> Frame {
        if !std::mem::replace(&mut self.1, true) {
            self.0.leaves = None;
            self.0.tap(Item::Play, shared);
        }
        let level = self.0.party().free.number();
        Frame { fresh: false, next: Some(0.), go: Some(Go::Play { level, hard: false }) }
    }

    fn controls(&self, _shared: &Shared) -> Vec<Control> {
        Vec::new()
    }
}
