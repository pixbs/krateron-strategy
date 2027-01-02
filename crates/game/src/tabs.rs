//! Free play: a planet, and around it three places that never move. Each has a tab, and below the tabs lies all that
//! belongs to the open one: nothing has to be guessed, and nothing stands behind a further key.

use kit::character::{Character, MIDDLE, Mood, Now, SMALL, Speech, Who};
use kit::column::Place as Area;
use kit::key::{ALONE, BELOW, Form, Key as Cap, State, Touch};
use kit::plate::Told;
use kit::{Picture, Tone, motion, shape, text};
use planet::build::world::{Dress, Look, Race};
use planet::{Frame as Space, Home};
use rules::{Free, Goal, Level, Random, Side, State as Board, planets};

use crate::free::{
    Finger, HERE, LONG, NEARER, PARTS, RADIUS, digits, eased, fits, inside, nearer, part, title,
};
use crate::match_::{LAND, Match, Scenery, Seat, Table, Terms};
use crate::near::Near;
use crate::place::{Frame, Go, Main, Place, Row, Shared, Still, places};
use crate::play::hud::Zones;
use crate::play::line;
use crate::play::stage::{Room, Stage};
use crate::save::Save;
use crate::scenes::Scene;
use crate::space::{disc, draw_stars};
use crate::store::{Close, close, looks_out};
use crate::words::{self, word};
use crate::{Control, Input, Key, Sound, ball, story};

/// The three places, in the order of the turns. Each keeps its colour.
const SIDES: [Side; 3] = [Side::Yellow, Side::Green, Side::Blue];
/// What wins, one after the other. The last one only where it was won, and where nobody else holds the device: only one
/// side can hold out.
const GOALS: [Goal; 4] =
    [LAND, Goal::Land { percent: 80, turns: 3 }, Goal::Land { percent: 40, turns: 3 }, Goal::Hold(ROUNDS)];
/// Who does nothing loses by then to all but Sharp 1, and the good bot wins 72 % or more.
const ROUNDS: u32 = 20;
/// Milliseconds from one planet to the next.
const COMES: f64 = 650.;
/// Milliseconds a figure is stirred by a tap, and a key shakes that does nothing.
const STIRRED: f64 = 1100.;
const SHAKEN: f64 = 240.;
/// Pictures a second while only figures move.
const BEAT: f64 = 15.;
/// How large the planet on its tab is, by size.
const BALLS: [i32; 3] = [11, 15, 19];

/// Who can sit at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sits {
    Nobody,
    Person,
    Rival,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Back,
    /// A number is typed in.
    Find,
    Play,
    /// That of the planet is 0, then the places.
    Tab(usize),
    Size(u32),
    New,
    Goal,
    Fog,
    Ground,
    Colours,
    Sits(usize, Sits),
    Sharp(usize, u32),
    Units(usize),
    Buildings(usize),
    Digit(u32),
    Undo,
}

/// The match that was left.
struct Left {
    number: u32,
    table: Table,
    home: Home,
    state: Board,
    scenery: Scenery,
}

pub(crate) struct Tabs {
    free: Free,
    table: Table,
    /// How sharp the rival of each place is, also while none sits there.
    sharp: [u32; 3],
    own: Look,
    home: Home,
    /// What can be chosen: [`Save::homes`].
    homes: Vec<Home>,
    /// What the won planets gave: `Save::given`.
    given: Vec<&'static str>,
    /// What the last tap asked for and is not there yet, by its word.
    missing: Option<&'static str>,
    left: Option<Left>,
    tab: usize,
    /// The digits typed so far, while a number is typed in.
    typed: Option<Vec<u32>>,
    near: Near,
    /// The planet in `near` by its number there, and what it shows.
    shown: Option<(usize, u32, Terms)>,
    /// The planet that goes out while the next one comes in, and since how many milliseconds.
    slides: Option<(usize, f64)>,
    figures: [Option<Character>; 3],
    /// Since when each place is as it is.
    since: [f64; 3],
    close: Vec<(Close, u8, Picture)>,
    finger: Option<(Finger, Option<Item>)>,
    /// What the keyboard has, and what lies under the pointer.
    focus: Option<Item>,
    over: Option<Item>,
    shaken: Option<(Item, f64)>,
    /// Milliseconds since this screen is there.
    ms: f64,
    /// The planet of the match that begins, and since how many milliseconds it is on its way.
    leaves: Option<(Stage, f64)>,
    go: Option<Go>,
}

/// Where all stands.
struct Plan {
    /// The middle of the planet, its radius, and how much of the picture it has when it comes nearer.
    planet: ([i32; 2], f64, [i32; 2]),
    /// The middle and the top of its name, and how wide words may be there.
    name: [i32; 3],
    /// How large a figure is, and the middle of the floor of each place.
    figure: [i32; 2],
    seats: [[i32; 2]; 3],
    tabs: [Area; 4],
    /// The box below the tabs.
    sheet: Area,
    grid: Vec<(Item, Area)>,
}

/// The name of a planet, made of its number. Who sits around it does not change it.
pub(crate) fn name(free: Free) -> String {
    const PARTS: [[&str; 10]; 4] = [
        ["K", "T", "B", "V", "N", "M", "S", "D", "R", "L"],
        ["ar", "el", "or", "ul", "is", "am", "ok", "eth", "ol", "ir"],
        ["d", "t", "v", "m", "n", "g", "b", "k", "z", "l"],
        ["os", "ix", "a", "en", "um", "is", "on", "ea", "us", "ar"],
    ];
    // Another name for each number of a size: 7 and 10000 have no common part.
    let mixed = (free.planet * 7 + free.size * 1371) % 10_000;
    let digit = |i: usize| (mixed / 10_u32.pow(i as u32) % 10) as usize;
    (0..4).map(|i| PARTS[i][digit(i)]).collect()
}

/// Who stands for the people that build so.
fn figure(race: Race) -> Who {
    match race {
        Race::Basalt | Race::Every => Who::Ring,
        Race::Shell => Who::Harp,
        Race::Saucer => Who::Lid,
        Race::Keep => Who::Hood,
        Race::Fortress => Who::Hat,
        Race::Tether => Who::Cap,
    }
}

/// Another planet of the same kind. From each number the way goes on the same.
fn next(free: Free) -> Free {
    let all: Vec<u32> = (0..10_000).filter(|planet| *planet != free.planet).collect();
    Free { planet: Random(free.number() as i32).pick(&all), ..free }
}

/// The value after this one, and after the last the first.
fn after<T: Copy + PartialEq>(all: &[T], now: T) -> T {
    let at = all.iter().position(|one| *one == now).map_or(0, |at| (at + 1) % all.len());
    all.get(at).copied().unwrap_or(now)
}

impl Left {
    /// How it was set up, for one from the time before the tabs too.
    fn of(game: &Match) -> Option<Self> {
        let (number, state, scenery) = (game.level(), game.state().clone(), game.scenery());
        let free = Free::of(number)?;
        let seats = game.terms().seats.unwrap_or_else(|| {
            SIDES.map(|side| if state.sides.contains(&side) { Seat::Rival(free.sharp) } else { Seat::Nobody })
        });
        let [_, looks @ ..] = scenery.looks;
        let Terms { goal, fog, .. } = *game.terms();
        let table = Table { seats, looks, goal: goal.unwrap_or(LAND), fog };
        Some(Self { number, table, home: scenery.home, state, scenery })
    }
}

impl Tabs {
    /// The planet whose match was left, or the one that comes next.
    pub fn new(shared: &Shared) -> Self {
        let save = &shared.save;
        let left = save.left().filter(|game| game.winner().is_none()).and_then(Left::of);
        let mut new = Self::of(save.free, save.table);
        (new.own, new.home, new.homes) = (save.look, save.home, save.homes().collect());
        new.given = save.given();
        if let Some(Left { number, table, home, .. }) = &left {
            new.free = Free::of(*number).unwrap_or(save.free);
            (new.table, new.home) = (*table, *home);
        }
        new.left = left;
        new.settle();
        new
    }

    /// With all parts.
    fn of(free: Free, table: Table) -> Self {
        let mut new = Self {
            free,
            table,
            sharp: [1; 3],
            own: Look::default(),
            home: Home::default(),
            homes: vec![Home::default()],
            given: PARTS.to_vec(),
            missing: None,
            left: None,
            tab: 1,
            typed: None,
            near: Near::default(),
            shown: None,
            slides: None,
            figures: [None, None, None],
            since: [-STIRRED; 3],
            close: Vec::new(),
            finger: None,
            focus: None,
            over: None,
            shaken: None,
            ms: 0.,
            leaves: None,
            go: None,
        };
        new.settle();
        new
    }

    /// The number of the planet says how many sit there.
    fn settle(&mut self) {
        self.free.rivals = self.table.count();
        for (sharp, seat) in self.sharp.iter_mut().zip(self.table.seats) {
            if let Seat::Rival(now) = seat {
                *sharp = now;
            }
        }
    }

    /// The store has changed what its planet looks like.
    pub fn is_old(&self, save: &Save) -> bool {
        (self.own, self.home) != (save.look, save.home)
    }

    /// How a planet without a name looks to this player.
    pub fn scenery(&self, level: &Level) -> Scenery {
        Scenery { home: self.home, ..crate::free::scenery(level).with(self.own) }
    }

    /// The middle and the radius of its planet, for the flight to it.
    pub fn lands(&self, zones: &Zones) -> ([i32; 2], f64) {
        let (middle, radius, _) = self.plan(zones).planet;
        (middle, radius)
    }

    fn terms(&self) -> Terms {
        self.table.terms(self.own, self.home)
    }

    /// The match that was left, if nothing of it was changed.
    fn is_left(&self) -> Option<&Left> {
        let same = |left: &&Left| {
            (left.number, left.table, left.home) == (self.free.number(), self.table, self.home)
        };
        self.left.as_ref().filter(same)
    }

    /// Its planet: as the match stands there, or as it begins.
    pub fn planet(&self) -> Stage {
        if let Some(left) = self.is_left() {
            return Stage::of(&left.state, left.scenery);
        }
        let game = Match::with(&self.free.level(), self.terms());
        Stage::of(game.state(), game.scenery())
    }

    /// Shows the planet that is chosen. Another land comes in from the side, the same one changes only its clothes.
    fn show(&mut self, zones: &Zones) {
        let wanted = (self.free.number(), self.terms());
        let id = match &self.shown {
            _ if self.slides.is_some() => return,
            Some((_, number, terms)) if (*number, terms) == (wanted.0, &wanted.1) => return,
            Some((id, number, before)) if *number == wanted.0 => {
                let (id, is_same) = (*id, before.fog == wanted.1.fog);
                self.near.dress(self.planet());
                // In fog it lies as the own base wants it, and without as all bases do.
                if !is_same {
                    self.near.comes(Some(id), 0.);
                }
                id
            }
            before => {
                let (before, radius) = (before.as_ref().map(|(id, ..)| *id), self.plan(zones).planet.1);
                let id = before.map_or(0, |id| id + 1);
                self.near.let_go();
                self.near.prepare(id, self.planet(), radius, zones);
                self.slides = before.map(|before| (before, 0.));
                id
            }
        };
        self.shown = Some((id, wanted.0, wanted.1));
    }

    /// Whether this prize was won and is for this table: it is for one person alone.
    fn is_for(&self, prize: &str) -> bool {
        self.given.contains(&prize) && !self.table.seats.contains(&Seat::Person)
    }

    /// What can win at this table.
    fn goals(&self) -> &'static [Goal] {
        &GOALS[..GOALS.len() - usize::from(!self.is_for("hold"))]
    }

    /// What the won planets have to give before this can be chosen.
    fn lacks(&self, item: Item) -> Option<&'static str> {
        let full = self.table.count() == 2;
        let wanted = match item {
            Item::Size(6) => "size6",
            Item::Sharp(_, 3) => "sharp3",
            Item::Sits(place, Sits::Person | Sits::Rival)
                if full && self.table.seats[place] == Seat::Nobody =>
            {
                "rivals3"
            }
            Item::Digit(digit) => part(self.typed.as_ref().map_or(0, Vec::len), digit),
            Item::Play => "free",
            _ => return None,
        };
        (!self.given.contains(&wanted)).then_some(wanted)
    }

    /// Whether it does something now. What does not stays in its place.
    fn is_on(&self, item: Item) -> bool {
        let sits = |place: usize| self.table.seats[place] != Seat::Nobody;
        match item {
            Item::Sharp(place, _) => matches!(self.table.seats[place], Seat::Rival(_)),
            Item::Units(place) | Item::Buildings(place) => sits(place),
            // At least one is somebody.
            Item::Sits(place, Sits::Nobody) => !sits(place) || self.table.count() > 1,
            Item::Digit(digit) => fits(self.typed.as_deref().unwrap_or_default(), digit),
            _ => true,
        }
    }

    /// Whether it is the one that is chosen among others.
    fn is_chosen(&self, item: Item) -> bool {
        match item {
            Item::Size(size) => self.free.size == size,
            Item::Sits(place, sits) => sits == sitting(self.table.seats[place]),
            Item::Sharp(place, sharp) => self.table.seats[place] == Seat::Rival(sharp),
            Item::Tab(tab) => self.tab == tab,
            Item::Fog => self.table.fog,
            _ => false,
        }
    }

    /// The grounds, or the colours, that can be had beside what stands there now.
    fn grounds(&self) -> Vec<Home> {
        // Where the colours do not go with a ground, it comes in its own.
        self.mixed(|one, now| {
            Some(Home { ground: one.ground, ..now })
                .filter(|home| !home.is_refused())
                .unwrap_or(one.ground.home())
        })
    }

    fn colours(&self) -> Vec<Home> {
        self.mixed(|one, now| Home { colours: one.colours, ..now })
    }

    fn mixed(&self, mix: impl Fn(Home, Home) -> Home) -> Vec<Home> {
        let mut all: Vec<Home> = Vec::new();
        for home in self.homes.iter().map(|one| mix(*one, self.home)) {
            if !home.is_refused() && !all.contains(&home) {
                all.push(home);
            }
        }
        all
    }

    fn tap(&mut self, item: Item, shared: &mut Shared) {
        self.missing = self.lacks(item);
        if self.missing.is_some() || !self.is_on(item) {
            self.shaken = Some((item, self.ms));
            return shared.output.sounds.push(Sound::No);
        }
        let mut sound = Sound::Choose;
        match item {
            Item::Back if self.typed.is_some() => self.typed = None,
            Item::Back => {
                sound = Sound::Step;
                // From here on the way out of a match leads to the map again.
                shared.set_free(None);
                shared.save.free = self.free;
                shared.output.save = Some(shared.save.to_string());
                let east = self.near.stage().map_or(0., |stage| stage.away()[0]);
                self.go = Some(Go::Far(((east + 180.).rem_euclid(360.) - 180.).round() as i32));
            }
            Item::Find => self.typed = Some(Vec::new()),
            Item::Play => {
                sound = Sound::Tap;
                shared.set_free(Some(self.free));
                // What comes next is kept with the match that begins.
                shared.save.free = next(self.free);
                self.near.let_go();
                self.leaves = Some((self.planet(), 0.));
            }
            Item::Tab(tab) => self.tab = tab,
            Item::Size(size) => self.free.size = size,
            Item::New => self.free = next(self.free),
            Item::Goal => self.table.goal = after(self.goals(), self.table.goal),
            Item::Fog => self.table.fog = !self.table.fog,
            Item::Ground => self.home = after(&self.grounds(), self.home),
            Item::Colours => self.home = after(&self.colours(), self.home),
            Item::Sits(place, sits) => {
                self.table.seats[place] = match sits {
                    Sits::Nobody => Seat::Nobody,
                    Sits::Person => Seat::Person,
                    Sits::Rival => Seat::Rival(self.sharp[place]),
                };
                self.since[place] = self.ms;
                if !self.goals().contains(&self.table.goal) {
                    self.table.goal = LAND;
                }
                self.table.fog &= self.is_for("fog");
            }
            Item::Sharp(place, sharp) => {
                self.table.seats[place] = Seat::Rival(sharp);
                self.since[place] = self.ms;
            }
            Item::Units(place) => {
                let units = &mut self.table.looks[place].units;
                *units = after(&Dress::ALL.map(|(_, dress)| dress), *units);
            }
            Item::Buildings(place) => {
                let buildings = &mut self.table.looks[place].buildings;
                *buildings = after(&Race::ALL.map(|(_, race)| race), *buildings);
                self.since[place] = self.ms;
            }
            Item::Undo => drop(self.typed.as_mut().and_then(Vec::pop)),
            Item::Digit(digit) => {
                let typed = self.typed.get_or_insert_default();
                typed.push(digit);
                if typed.len() == LONG {
                    let number = typed.iter().fold(0, |number, digit| number * 10 + digit);
                    self.typed = None;
                    self.found(Free::of(number).unwrap_or(self.free));
                }
            }
        }
        self.settle();
        if matches!(item, Item::Back | Item::Find | Item::Digit(_)) {
            (self.focus, self.over) = (None, None);
        }
        if self.is_left().is_none() {
            (shared.save.table, shared.save.home) = (self.table, self.home);
        }
        shared.output.sounds.push(sound);
    }

    /// A number was typed: as many sit there as it says, and as sharp.
    fn found(&mut self, free: Free) {
        self.free = free;
        let seats = &mut self.table.seats;
        for seat in seats.iter_mut().filter(|seat| matches!(seat, Seat::Rival(_))) {
            *seat = Seat::Rival(free.sharp);
        }
        let taken = seats.iter().filter(|seat| **seat != Seat::Nobody).count();
        let wanted = free.rivals as usize;
        // The first free places are taken, or the last ones left.
        for seat in seats.iter_mut().filter(|seat| **seat == Seat::Nobody).take(wanted.saturating_sub(taken))
        {
            *seat = Seat::Rival(free.sharp);
        }
        let leave = taken.saturating_sub(wanted);
        for seat in seats.iter_mut().rev().filter(|seat| **seat != Seat::Nobody).take(leave) {
            *seat = Seat::Nobody;
        }
    }

    fn plan(&self, zones: &Zones) -> Plan {
        let Zones { width, height, upright, .. } = *zones;
        let low = height - (zones.bottom - 20).max(0);
        // Beside the keys at the right, the planet has a third of what is left where the screen lies.
        let sky = if upright { 0 } else { ((width - 78) * 2 / 5).min(width - 78 - 268) };
        let room = if upright { width } else { width - 78 - sky };
        let (top, cell) = (if upright { zones.top + 8 } else { 8 }, (room - 8) / 4);
        let figure = if upright && !zones.low() && cell >= MIDDLE[0] + 4 { MIDDLE } else { SMALL };
        let (radius, step) = match () {
            () if !upright => (19, 62),
            () if zones.low() => (19, 55),
            () => (23, 66),
        };
        let tall = figure[1] + 24;
        let above = if upright { low - 104 - tall - 2 * step } else { top };
        let left = sky + (room - 4 * cell) / 2;
        let tabs = std::array::from_fn(|i| [left + i as i32 * cell, above, cell, tall]);
        let seats = std::array::from_fn(|i| [left + (i as i32 + 1) * cell + cell / 2, above + figure[1] - 1]);
        let sheet = [left, above + tall, 4 * cell, 2 * step + 6];
        let across = cell.min(74);
        let first = left + 2 * cell - 2 * across;
        let place = |(i, item): (i32, Item)| {
            let (x, y) = (first + i % 4 * across, above + tall + 8 + i / 4 * step);
            (item, [x + 1, y, across - 2, 2 * radius + BELOW])
        };
        let grid = (0..).zip(self.items()).map(place).collect();
        // Left and right edge, upper and lower edge, and the largest it may be.
        let planet = |[from, to]: [i32; 2], [top, low]: [i32; 2], most: i32, window: [i32; 2]| {
            let size = (low - top).min(most).max(24);
            ([(from + to) / 2, (top + low) / 2], f64::from(size) * RADIUS, window)
        };
        let (planet, name) = if self.typed.is_some() {
            let digits = digits(zones);
            let end = digits[0][1] - 14;
            let ends = digits
                .iter()
                .map(|[x, ..]| *x)
                .min()
                .zip(digits.iter().map(|[x, _, wide, _]| x + wide).max());
            let [from, to] = ends.map_or([0, width], |(from, to)| [from, to]);
            let most = if zones.low() { 130 } else { 200 };
            (planet([from, to], [top + 46, end], most, [width, end + 6]), [(from + to) / 2, top, to - from])
        } else if !upright {
            (planet([0, sky], [top + 24, low - 10], sky - 8, [sky, height]), [sky / 2, top, sky - 8])
        } else if zones.low() {
            let middle = (140 + width) / 2;
            (planet([0, 140], [top, above - 6], 130, [width, above + tall]), [middle, top + 10, width - 150])
        } else {
            (
                planet([0, width], [top + 22, above - 8], width - 16, [width, above + tall]),
                [width / 2, top, width - 20],
            )
        };
        Plan { planet, name, figure, seats, tabs, sheet, grid }
    }

    /// What belongs to the open tab, in two rows of four.
    fn items(&self) -> Vec<Item> {
        if self.typed.is_some() {
            return Vec::new();
        }
        let Some(place) = self.tab.checked_sub(1) else {
            let mut all = vec![Item::Size(4), Item::Size(5), Item::Size(6), Item::New, Item::Goal];
            all.extend(self.is_for("fog").then_some(Item::Fog));
            // Only what there is a choice of.
            all.extend((self.grounds().len() > 1).then_some(Item::Ground));
            all.extend((self.colours().len() > 1).then_some(Item::Colours));
            return all;
        };
        vec![
            Item::Sits(place, Sits::Nobody),
            Item::Sits(place, Sits::Person),
            Item::Sits(place, Sits::Rival),
            Item::Units(place),
            Item::Sharp(place, 1),
            Item::Sharp(place, 2),
            Item::Sharp(place, 3),
            Item::Buildings(place),
        ]
    }

    /// The keys beside the star, and the star.
    fn main(&self, zones: &Zones) -> Vec<(Item, Area)> {
        let places = places(zones, Main::Outside(3), Row::None, &Told::default()).main;
        let items = match &self.typed {
            None => [Some(Item::Back), Some(Item::Find), Some(Item::Play)],
            Some(typed) => [Some(Item::Back), (!typed.is_empty()).then_some(Item::Undo), None],
        };
        let keys = items.into_iter().zip(places);
        keys.filter_map(|(item, place)| Some((item?, place))).collect()
    }

    /// All that can be tapped and its place.
    fn stops(&self, zones: &Zones) -> Vec<(Item, Area)> {
        let Plan { tabs, grid, .. } = self.plan(zones);
        let more: Vec<_> = if self.typed.is_some() {
            (1..10).chain([0]).map(Item::Digit).zip(digits(zones)).collect()
        } else {
            tabs.into_iter().enumerate().map(|(tab, place)| (Item::Tab(tab), place)).chain(grid).collect()
        };
        more.into_iter().chain(self.main(zones)).collect()
    }

    /// The sign and the word of a key. A picture or a ball has no sign.
    fn key(&self, item: Item) -> (&'static str, String) {
        const FIGURES: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
        let (sign, word) = match item {
            Item::Back => ("back", word!("key.back")),
            Item::Find => ("next", word!("key.find")),
            Item::Play => ("", word!("key.play")),
            Item::Undo => ("undo", word!("key.undo")),
            Item::Tab(0) => ("", word!("store.planet")),
            Item::Tab(tab) => match self.table.seats[tab - 1] {
                Seat::Nobody => ("", word!("seat.none")),
                Seat::Person => ("", word!("seat.person")),
                Seat::Rival(sharp) => return ("", word!("seat.sharp", sharp = sharp)),
            },
            Item::Size(4) => ("", word!("key.small")),
            Item::Size(5) => ("", word!("key.middle")),
            Item::Size(_) => ("", word!("key.large")),
            Item::New => ("again", word!("key.new")),
            Item::Goal => match self.table.goal {
                Goal::Land { percent, .. } => return ("win", word!("key.land", percent = percent)),
                _ => ("win", word!("key.hold-out")),
            },
            Item::Fog => ("fog", word!("gift.fog")),
            Item::Ground => ("free", word!("key.ground")),
            Item::Colours => ("colours", word!("key.colours")),
            Item::Sits(_, Sits::Nobody) => ("close", word!("seat.none")),
            Item::Sits(_, Sits::Person) => ("person", word!("seat.person")),
            Item::Sits(_, Sits::Rival) => ("robot", word!("seat.ai")),
            Item::Sharp(_, sharp) => {
                let sign = ["fast-1", "fast-2", "fast-3"][sharp as usize - 1];
                return (sign, word!("seat.sharp", sharp = sharp));
            }
            Item::Units(_) => ("", word!("store.units")),
            Item::Buildings(_) => ("", word!("store.buildings")),
            Item::Digit(digit) => (FIGURES[digit as usize], ""),
        };
        (sign, word.into())
    }

    /// What it is called by who cannot see it.
    fn says(&self, item: Item) -> String {
        let (sign, word) = self.key(item);
        let word = match item {
            Item::Digit(_) => sign.to_owned(),
            Item::Find => word!("said.number", number = title(self.free)),
            Item::New => word!("said.another-planet").into(),
            Item::Fog if self.table.fog => return word!("said.on", what = word),
            Item::Fog => return word!("said.off", what = word),
            Item::Tab(tab @ 1..) => words::commas(&[line::colour(SIDES[tab - 1]).text, &word]),
            _ => word,
        };
        if self.is_chosen(item) { words::commas(&[&word, word!("said.chosen")]) } else { word }
    }

    fn under(&self, zones: &Zones, spot: (i32, i32)) -> Option<Item> {
        self.stops(zones).into_iter().find(|(_, place)| inside(*place, spot)).map(|(item, _)| item)
    }

    /// Goes on by some seconds. True while more moves than the figures.
    fn step(&mut self, seconds: f64, still: bool) -> bool {
        self.ms += seconds * 1000.;
        self.shaken = self.shaken.filter(|(_, since)| !still && self.ms - since < SHAKEN);
        let mut moves = self.near.step(seconds, still) || self.shaken.is_some();
        if let Some((before, ms)) = self.slides {
            moves = true;
            let ms = ms + seconds * 1000.;
            self.slides = (ms < COMES && !still).then_some((before, ms));
            if let (None, Some((id, ..))) = (self.slides, &self.shown) {
                self.near.comes(Some(*id), 0.);
                self.near.tidy();
            }
        }
        moves
    }

    /// Paints what the next picture needs, only one new thing at a time. True if there may be more.
    fn prepare(&mut self) -> bool {
        let Some(place) = self.tab.checked_sub(1) else { return false };
        let Look { buildings, units } = self.table.looks[place];
        let side = SIDES[place] as u8 + 1;
        let is_new = |thing: &Close| !self.close.iter().any(|(one, of, _)| (one, *of) == (thing, side));
        let new = [Close::Units(units), Close::Buildings(buildings)].into_iter().find(is_new);
        self.close.extend(new.map(|thing| (thing, side, close(thing, side))));
        new.is_some()
    }

    /// The part of the picture the planet has: it can come nearer there, up to the sheet below the tabs.
    fn window(&self, zones: &Zones) -> Room {
        let ([x, y], radius, [width, height]) = self.plan(zones).planet;
        // As much on both sides of it.
        let wide = 2 * x.max(width - x);
        let radius = (radius / (2. * RADIUS)).round() as i32;
        let frame = Space {
            width: wide as usize,
            height: height as usize,
            above: (y - radius).into(),
            below: (height - y - radius).into(),
            point: zones.points.into(),
        };
        Room { x: x - wide / 2, y: 0, frame }
    }

    fn draw(&mut self, picture: &mut Picture, zones: &Zones, still: bool) {
        draw_stars(picture, &HERE, self.ms / 1000.);
        let (plan, Some(id)) = (self.plan(zones), self.shown.as_ref().map(|(id, ..)| *id)) else { return };
        let ([x, y], radius, _) = plan.planet;
        if let Some((before, ms)) = self.slides {
            // As if one went on to it: out at the right while the next one comes from the left, soft at both ends.
            let (part, wide) = ((ms / COMES).min(1.), f64::from(zones.width));
            let way = part * part * part * (part * (part * 6. - 15.) + 10.) * wide;
            let mut both = [(before, way), (id, way - wide)];
            // The sky has the colours of the one that has more of it.
            both.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
            for (planet, way) in both {
                self.near.draw(picture, planet, [x + way.round() as i32, y], radius, zones);
            }
        } else {
            self.near.draw_here(picture, id, self.window(zones), still);
        }
        if self.typed.is_none() {
            self.draw_tabs(picture, &plan, still);
        }
        self.draw_name(picture, &plan);
        self.draw_keys(picture, zones);
    }

    /// The name, or the number while one is typed, and below it what is missing or comes next.
    fn draw_name(&self, picture: &mut Picture, plan: &Plan) {
        let [x, y, wide] = plan.name;
        let (head, mut below) = match &self.typed {
            None => (name(self.free), String::new()),
            Some(typed) => {
                let digits = typed.iter().map(u32::to_string).chain(std::iter::repeat_n("-".into(), LONG));
                let digits: Vec<String> = digits.take(LONG).collect();
                let next =
                    [word!("free.size"), word!("free.rivals"), word!("free.sharp"), word!("free.digits")];
                // Before the first digit it is the number of this planet, to tell it to somebody.
                let number = format!("{} {}", digits[..3].concat(), digits[3..].concat());
                let number = if typed.is_empty() { title(self.free) } else { number };
                (number, next[typed.len().min(3)].into())
            }
        };
        if let Some(first) = self.first() {
            below = first;
        }
        edged(picture, &head, [x, y], true, Tone::Snow);
        for (i, row) in (0..).zip(text::split(&below, wide, false)) {
            edged(picture, row, [x, y + 24 + i * text::line_height(false)], false, Tone::Snow);
        }
    }

    /// Which planet gives what is missing.
    fn first(&self) -> Option<String> {
        let part = self.missing?;
        let planet = planets().iter().find(|planet| planet.gives.as_deref() == Some(part))?;
        Some(word!("map.win-first", planets = story::planet(planet.id)))
    }

    fn touch(&self, item: Item) -> Touch {
        let held = self.finger.as_ref().filter(|(finger, _)| !finger.drags).and_then(|(_, item)| *item);
        match Some(item) {
            item if item == held => Touch::Pressed,
            item if item == self.focus => Touch::Focus,
            item if item == self.over => Touch::Over,
            _ => Touch::None,
        }
    }

    /// A line below the tabs and around the open one, down to the end of what belongs to it.
    fn draw_tabs(&mut self, picture: &mut Picture, plan: &Plan, still: bool) {
        let ([left, line, wide, high], [x, above, cell, tall]) = (plan.sheet, plan.tabs[self.tab]);
        // The planet can be near and large: no word stands on it here.
        picture.fill(left, line, wide, high, Tone::Night);
        picture.fill(x, above - 4, cell, tall + 4, Tone::Night);
        let (right, low, ink) = (left + wide, line + high, Tone::Snow);
        picture.fill(left, line, x - left, 1, ink);
        picture.fill(x + cell, line, right - x - cell, 1, ink);
        picture.fill(x, above - 4, cell, 1, ink);
        for (x, from) in [(x, above - 4), (x + cell - 1, above - 4)] {
            picture.fill(x, from, 1, line - from + 1, ink);
        }
        for x in [left, right - 1] {
            picture.fill(x, line, 1, high, ink);
        }
        picture.fill(left, low, wide, 1, ink);
        let size = BALLS[self.free.size as usize - 4];
        ball::draw(picture, &ball::closed(size), [left + cell / 2, above + plan.figure[1] / 2 + 6]);
        for (tab, [x, ..]) in plan.tabs.into_iter().enumerate() {
            let (item, (_, word)) = (Item::Tab(tab), self.key(Item::Tab(tab)));
            let is_lit = self.tab == tab || self.touch(item) != Touch::None;
            let ink = if is_lit { Tone::Snow } else { picture.quiet(Tone::Night) };
            edged(picture, &word, [x + cell / 2, line - 13], false, ink);
        }
        (0..3).for_each(|place| self.draw_seat(picture, plan, place, still));
    }

    /// Who sits at a place: a rival is its figure and talks, behind a person stands the colour of that side, nobody is an
    /// empty seat.
    fn draw_seat(&mut self, picture: &mut Picture, plan: &Plan, place: usize, still: bool) {
        let ([x, floor], [wide, high]) = (plan.seats[place], plan.figure);
        let (side, seat) = (Tone::side(SIDES[place] as u8), self.table.seats[place]);
        let half = wide * 2 / 5;
        if seat == Seat::Nobody {
            return stool(picture, [x, floor], half, [Tone::Night, Tone::Shade]);
        }
        if seat == Seat::Person {
            shape::hexagon(picture, [x, floor - high / 2 - 2], wide * 3 / 5 - 2, [side; 2]);
        }
        stool(picture, [x, floor], half, [side; 2]);
        let who = figure(self.table.looks[place].buildings);
        if !self.figures[place].as_ref().is_some_and(|one| one.is(who, plan.figure)) {
            self.figures[place] = Some(Character::seated(who, plan.figure));
        }
        let is_stirred = self.ms - self.since[place] < STIRRED;
        let now = now(self.ms, seat, is_stirred, still);
        let sky = if seat == Seat::Person { side } else { Tone::Night };
        if let Some(figure) = &mut self.figures[place] {
            figure.draw(picture, [x - wide / 2, floor - high + 2], place == 2, sky, &now);
        }
    }

    fn draw_keys(&self, picture: &mut Picture, zones: &Zones) {
        for (item, [x, y, wide, high]) in self.stops(zones) {
            if matches!(item, Item::Tab(_)) {
                continue;
            }
            let shaken = self.shaken.filter(|(shaken, _)| *shaken == item);
            let x = x + shaken.map_or(0, |(_, since)| motion::shake(self.ms - since));
            let (touch, chosen) = (self.touch(item), self.is_chosen(item));
            let on = self.is_on(item) && self.lacks(item).is_none();
            let (sign, word) = self.key(item);
            let state = match () {
                () if item == Item::Play => State::Next,
                () if !on => State::Dear,
                () if chosen => State::Next,
                () => State::Ready,
            };
            let form = match item {
                Item::Play => Form::Star,
                Item::Digit(_) => Form::Thing,
                _ => Form::Beside,
            };
            let (place, ms) = ([x, y, wide, high], self.ms);
            let cap = Cap { sign, word: &word, room: ALONE, form, state, touch, ms, ..Cap::default() };
            cap.draw(picture, place);
            let middle = [x + wide / 2, y + (high - BELOW) / 2];
            match item {
                Item::Size(size) => {
                    let face = if chosen { Tone::Snow } else { Tone::Shade };
                    let ball = if chosen || !on { Tone::Shade } else { picture.quiet(face) };
                    disc(picture, middle, f64::from([5, 8, 11][size as usize - 4]), ball);
                }
                Item::Units(place) | Item::Buildings(place) if on => {
                    let Look { buildings, units } = self.table.looks[place];
                    let units = matches!(item, Item::Units(_)).then_some(Close::Units(units));
                    let (thing, side) =
                        (units.unwrap_or(Close::Buildings(buildings)), SIDES[place] as u8 + 1);
                    let found = self.close.iter().find(|(one, of, _)| (*one, *of) == (thing, side));
                    let border = if touch == Touch::None { picture.quiet(Tone::Night) } else { Tone::Snow };
                    let radius = (high - BELOW) / 2 - if touch == Touch::Pressed { 2 } else { 0 };
                    looks_out(picture, middle, radius, found.map(|(.., picture)| picture), border);
                }
                _ => {}
            }
        }
    }
}

fn sitting(seat: Seat) -> Sits {
    match seat {
        Seat::Nobody => Sits::Nobody,
        Seat::Person => Sits::Person,
        Seat::Rival(_) => Sits::Rival,
    }
}

/// Calm, then it thinks, then it is angry, and it talks louder the sharper it is. A person is quiet. `stirred`: it has
/// something to say.
fn now(ms: f64, seat: Seat, is_stirred: bool, still: bool) -> Now {
    let (mood, loud) = match seat {
        Seat::Rival(sharp) => {
            let hum = (0.35 + 0.3 * (ms / 700.).sin()) * f64::from(sharp) / 3.;
            let mood = [Mood::Calm, Mood::Thinking, Mood::Angry][sharp as usize - 1];
            (mood, Some(if is_stirred { 0.95 } else { hum }))
        }
        _ => (Mood::Calm, None),
    };
    Now { seconds: ms / 1000., mood, speech: Speech { loud, ..Speech::default() }, still }
}

/// A seat: a hexagon that lies flat, with its edge below.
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

/// Letters with a line of night around them, for the planet can lie behind.
fn edged(picture: &mut Picture, words: &str, [x, y]: [i32; 2], big: bool, ink: Tone) {
    for (u, v) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        text::centred(picture, words, x + u, y + v, big, Tone::Night);
    }
    text::centred(picture, words, x, y, big, ink);
}

impl Place for Tabs {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        let zones = Zones::new(&shared.screen);
        if self.leaves.is_some() {
            return;
        }
        let is_planet = self.slides.is_none() && !matches!(input, Input::Key(_));
        if is_planet && self.near.input(input, &zones) {
            return;
        }
        match input {
            Input::Press { id, x, y } if self.finger.is_none() => {
                (self.focus, self.over) = (None, None);
                let from = zones.pixel(x, y);
                let item = self.under(&zones, from);
                let (.., [width, height]) = self.plan(&zones).planet;
                if item.is_none() && is_planet && inside([0, 0, width, height], from) {
                    return self.near.press(input, &zones);
                }
                self.finger = Some((Finger { id, from, drags: false }, item));
            }
            Input::Move { id, x, y } => {
                if let Some((finger, _)) = self.finger.as_mut().filter(|(finger, _)| finger.id == id) {
                    finger.go(zones.pixel(x, y), &zones);
                }
            }
            Input::Release { id, .. } | Input::Cancel { id } => {
                let Some((finger, item)) = self.finger.take_if(|(finger, _)| finger.id == id) else { return };
                if let (false, Input::Release { .. }, Some(item)) = (finger.drags, input, item) {
                    self.tap(item, shared);
                }
            }
            Input::Hover { x, y } => self.over = self.under(&zones, zones.pixel(x, y)),
            Input::Key(key) => {
                let stops = self.stops(&zones);
                let at = stops.iter().position(|(item, _)| Some(*item) == self.focus);
                let go = |way: usize| Some(stops[at.map_or(0, |at| (at + way) % stops.len())].0);
                match key {
                    Key::Next | Key::Right | Key::Down => self.focus = go(1),
                    Key::Left | Key::Up => self.focus = go(stops.len() - 1),
                    Key::Accept => match self.focus {
                        Some(item) => self.tap(item, shared),
                        None if self.typed.is_some() => self.focus = go(0),
                        None => self.tap(Item::Play, shared),
                    },
                    Key::Undo if self.typed.as_ref().is_some_and(|typed| !typed.is_empty()) => {
                        self.tap(Item::Undo, shared);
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
        let (window, (middle, ..)) = (self.window(&zones), self.plan(&zones).planet);
        if let Some((stage, ms)) = &mut self.leaves {
            *ms = if still { NEARER } else { *ms + seconds * 1000. };
            draw_stars(picture, &HERE, self.ms / 1000.);
            // Day comes from the planet, as on the map.
            let corner = f64::from(zones.width).hypot(zones.height.into());
            disc(picture, middle, eased(*ms) * corner, stage.sky());
            if let Some(view) = self.near.view() {
                stage.comes_from(view, eased(*ms));
            }
            nearer(stage, picture, &zones, window, *ms);
            let go = if self.is_left().is_some() {
                Go::Left
            } else {
                Go::Play { level: self.free.number(), hard: false }
            };
            let is_there = self.leaves.as_ref().is_some_and(|(_, ms)| *ms >= NEARER);
            return Frame { fresh: true, next: Some(0.), go: is_there.then_some(go) };
        }
        let beat = |ms: f64| (ms / 1000. * BEAT + 1e-6).floor();
        let before = beat(self.ms);
        let mut moves = self.step(seconds, still);
        self.show(&zones);
        moves |= self.slides.is_some();
        let mut painted = self.prepare();
        while painted && still {
            painted = self.prepare();
        }
        let fresh = shared.stale || moves || painted || !still && beat(self.ms) != before;
        if fresh {
            self.draw(picture, &zones, still);
        }
        let next = if moves || painted { Some(0.) } else { (!still).then_some(1. / BEAT) };
        Frame { fresh, next, go: self.go.take() }
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let stops = self.stops(&Zones::new(&shared.screen)).into_iter();
        // One that is not there yet can be pressed: it says what gives it.
        let on = |item| self.is_on(item) || self.lacks(item).is_some();
        stops.map(|(item, place)| Control { name: self.says(item), place, on: on(item) }).collect()
    }

    fn said(&self, _shared: &Shared) -> Vec<String> {
        let free = words::commas(&[word!("key.free"), &name(self.free)]);
        [free].into_iter().chain(self.first()).collect()
    }
}

/// What the scenes set up: a rival, a person, and a free place.
const SHOWN: Free = Free { size: 5, rivals: 2, sharp: 2, planet: 471 };
const SET: [Seat; 3] = [Seat::Rival(2), Seat::Person, Seat::Nobody];

fn scene(size: u32, seats: [Seat; 3], tab: usize) -> Tabs {
    let table = Table { seats, ..Table::default() };
    Tabs { tab, ..Tabs::of(Free { size, ..SHOWN }, table) }
}

/// Units and buildings of all six from very near, in the colours of three sides.
fn peoples(picture: &mut Picture) {
    for (i, ((_, race), (_, dress))) in (0..).zip(Race::ALL.into_iter().zip(Dress::ALL)) {
        for (row, thing) in (0..).zip([Close::Units(dress), Close::Buildings(race)]) {
            let (x, y) = (40 + i % 3 * 70, 60 + i / 3 * 150 + row * 64);
            let close = close(thing, 2 + (i % 3) as u8);
            looks_out(picture, [x, y], 28, Some(&close), Tone::Glacier);
        }
    }
}

pub(crate) const SCENES: &[Scene] = &[
    ("free", || Box::new(scene(5, [Seat::Rival(1), Seat::Nobody, Seat::Nobody], 1))),
    ("free-two", || Box::new(scene(5, SET, 2))),
    ("free-three", || Box::new(scene(4, [Seat::Rival(3), Seat::Rival(1), Seat::Rival(2)], 3))),
    ("free-planet", || Box::new(scene(6, SET, 0))),
    ("free-bought", || {
        // Ground of one planet, colours of another.
        let homes = vec![Home::ICE, Home::MOSS, Home::SAND];
        let home = Home { ground: Home::SAND.ground, ..Home::MOSS };
        Box::new(Tabs { homes, home, ..scene(5, SET, 0) })
    }),
    ("free-fog", || {
        let table = Table { fog: true, ..Table::default() };
        let given = PARTS.into_iter().chain(["fog"]).collect();
        let homes = vec![Home::ICE, Home::MOSS, Home::SAND];
        Box::new(Tabs { given, homes, tab: 0, ..Tabs::of(SHOWN, table) })
    }),
    ("free-peoples", || Box::new(Still(peoples))),
    ("free-number", || Box::new(Tabs { typed: Some(vec![5, 2]), ..scene(5, SET, 0) })),
    ("free-closed", || {
        let given = vec!["free"];
        Box::new(Tabs { given, missing: Some("rivals3"), ..scene(5, SET, 3) })
    }),
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use rules::Goal;

    use super::*;
    use crate::Screen;
    use crate::place::open;

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2., covered: [47., 0., 34., 0.] };

    /// Free play on a screen, and a hand.
    struct Desk {
        place: Box<dyn Place>,
        shared: Shared,
        picture: Picture,
    }

    impl Desk {
        /// With the wins of the planets up to this one. Without `itself` that one is not won.
        fn after(last: u32, itself: bool) -> Self {
            let mut shared = Shared::new(None);
            (shared.calm, shared.still, shared.screen) = (true, true, PHONE);
            let last = planets().iter().position(|planet| planet.id == last).unwrap();
            for planet in &planets()[..last + usize::from(itself)] {
                shared.save.best.insert(planet.id, 60);
            }
            let picture = shared.screen.picture();
            let mut desk = Self { place: open(Go::Free, &shared), shared, picture };
            desk.wait();
            desk
        }

        /// With all parts.
        fn new() -> Self {
            Self::after(planets().last().unwrap().id, true)
        }

        fn wait(&mut self) -> Option<Go> {
            self.place.frame(&mut self.shared, 1., &mut self.picture).go
        }

        /// By the start of its name.
        fn press(&mut self, name: &str) -> Option<Go> {
            let controls = self.place.controls(&self.shared);
            let found = controls.iter().position(|control| control.name.starts_with(name));
            let all: Vec<&str> = controls.iter().map(|control| control.name.as_str()).collect();
            self.place.press(&mut self.shared, found.unwrap_or_else(|| panic!("no {name} in {all:?}")));
            self.wait()
        }

        fn said(&self) -> String {
            self.place.said(&self.shared).join(". ")
        }

        fn has(&self, name: &str) -> bool {
            self.place.controls(&self.shared).iter().any(|control| control.name == name)
        }
    }

    #[test]
    fn two_rivals_play_at_different_levels_and_the_save_keeps_who_sits_there() {
        let mut desk = Desk::new();
        for name in ["Yellow", "Sharp 3", "Green", "AI", "Sharp 2", "Blue", "Person", "Small", "Land 60%"] {
            if name == "Small" {
                desk.press("Planet");
            }
            desk.press(name);
        }
        let text = desk.shared.save.to_string();
        let table = Save::read(&text, &[]).table;
        let goal = Goal::Land { percent: 80, turns: 3 };
        assert_eq!((table.seats, table.goal), ([Seat::Rival(3), Seat::Rival(2), Seat::Person], goal));
        let Some(Go::Play { level, hard }) = desk.press("Play") else { panic!("no match begins") };
        assert_eq!(level / 100_000, 43, "three rivals on the smallest planet");
        crate::match_::begin(&mut desk.shared, level, hard, false);
        let text = desk.shared.save.to_string();
        assert!(text.contains(&format!("match {level} seats 3/2/person land 80 looks ")), "{text}");
        let game = desk.shared.save.playing.as_ref().unwrap();
        assert!(matches!(game.state().goal, Goal::Land { percent: 80, turns: 3 }));
    }

    #[test]
    fn one_can_hold_out_where_it_was_won_and_nobody_else_plays() {
        let mut desk = Desk::after(41, true);
        desk.press("Planet");
        for name in ["Land 60%", "Land 80%", "Land 40%"] {
            desk.press(name);
        }
        assert!(desk.has("Land 60%"), "nothing was won that gives it");
        desk.shared.save.parts.insert("hold");
        desk.place = open(Go::Free, &desk.shared);
        desk.press("Planet");
        for name in ["Land 60%", "Land 80%", "Land 40%"] {
            desk.press(name);
        }
        assert!(desk.has("Hold out"));
        let text = desk.shared.save.to_string();
        assert_eq!(Save::read(&text, &[]).table.goal, Goal::Hold(ROUNDS));
        let Some(Go::Play { level, hard }) = desk.press("Play") else { panic!("no match begins") };
        crate::match_::begin(&mut desk.shared, level, hard, false);
        let text = desk.shared.save.to_string();
        let save = Save::read(&text, &[]);
        assert_eq!(save.playing.as_ref().unwrap().state().goal, Goal::Hold(ROUNDS), "{text}");
        desk.place = open(Go::Free, &desk.shared);
        desk.press("Yellow");
        desk.press("Person");
        desk.press("Planet");
        assert!(desk.has("Land 60%"), "only one side can hold out");
    }

    #[test]
    fn fog_lies_where_it_was_won_and_nobody_else_plays() {
        let mut desk = Desk::after(41, true);
        desk.press("Planet");
        assert!(!desk.has("Fog off"), "nothing was won that gives it");
        desk.shared.save.parts.insert("fog");
        desk.place = open(Go::Free, &desk.shared);
        desk.press("Planet");
        assert!(desk.has("Fog off"));
        desk.press("Fog");
        desk.press("Another planet");
        assert!(desk.has("Fog on"), "the next planet too");
        // What is shown of it before the match does not tell where yellow is.
        let tabs = Tabs::new(&desk.shared);
        let shown = Match::with(&tabs.free.level(), tabs.terms());
        assert!(shown.state().tiles.iter().all(|tile| tile.side.is_none_or(|side| side == Side::Red)));
        let Some(Go::Play { level, hard }) = desk.press("Play") else { panic!("no match begins") };
        crate::match_::begin(&mut desk.shared, level, hard, false);
        let text = desk.shared.save.to_string();
        let save = Save::read(&text, &[]);
        let game = save.playing.as_ref().unwrap();
        assert!(save.table.fog && game.state().fog.is_some(), "{text}");
        assert_eq!(game.state(), desk.shared.save.playing.as_ref().unwrap().state());
        desk.place = open(Go::Map, &desk.shared);
        desk.wait();
        assert_eq!(desk.press("Play"), Some(Go::Left));
        desk.place = open(Go::Free, &desk.shared);
        desk.press("Yellow");
        desk.press("Person");
        desk.press("Planet");
        assert!(!desk.has("Fog on") && !desk.has("Fog off") && !desk.shared.save.table.fog, "only for one");
    }

    #[test]
    fn at_least_one_plays_against_the_player() {
        let mut desk = Desk::new();
        desk.press("None");
        assert!(desk.has("Yellow, Sharp 1, chosen") && desk.has("AI, chosen"));
        desk.press("Green");
        desk.press("Person");
        desk.press("Yellow");
        desk.press("None");
        assert!(desk.has("Yellow, None, chosen") && desk.has("Green, Person"));
    }

    #[test]
    fn a_number_is_typed_and_its_planet_is_played() {
        let mut desk = Desk::new();
        desk.press("Number 411 0001");
        for digit in "52930471".replacen('9', "", 1).split("").filter(|digit| !digit.is_empty()) {
            desk.press(digit);
        }
        let name = desk.said();
        assert!(desk.has("Green, Sharp 3") && desk.has("Blue, None"), "two rivals, as sharp as it says");
        let go = desk.press("Play").unwrap();
        assert_eq!(go, Go::Play { level: 5_230_471, hard: false });
        desk.place = open(go, &desk.shared);
        desk.wait();
        let game = desk.shared.save.playing.as_ref().unwrap();
        assert_eq!(game.state().tiles, Free::of(5_230_471).unwrap().level().first.tiles, "the land of today");
        desk.place = open(Go::Map, &desk.shared);
        assert_eq!(desk.said(), name, "the pause leads back to it");
        desk.wait();
        assert_eq!(desk.press("Play"), Some(Go::Left));
    }

    #[test]
    fn a_change_makes_another_match_of_one_that_was_left() {
        let mut desk = Desk::new();
        let Some(Go::Play { level, hard }) = desk.press("Play") else { panic!("no match begins") };
        crate::match_::begin(&mut desk.shared, level, hard, false);
        desk.place = open(Go::Map, &desk.shared);
        desk.wait();
        assert_eq!(desk.press("Play"), Some(Go::Left));
        desk.place = open(Go::Free, &desk.shared);
        desk.wait();
        desk.press("Sharp 2");
        assert_eq!(desk.press("Play"), Some(Go::Play { level, hard }));
    }

    #[test]
    fn the_map_leads_there_and_a_key_back() {
        let mut desk = Desk::new();
        desk.press("Planet");
        desk.press("Another planet");
        let chosen = desk.said();
        for (name, to) in [("Back", Go::Far(0)), ("Free play, open", Go::Free), ("Back", Go::Far(0))] {
            let go = desk.press(name);
            assert_eq!(go, Some(to));
            desk.place = open(to, &desk.shared);
            desk.wait();
            assert_eq!(desk.said() == chosen, to == Go::Free, "{}", desk.said());
        }
    }

    #[test]
    fn a_drag_turns_the_planet_and_play_goes_on_from_there() {
        let mut tabs = Tabs::of(SHOWN, Table { seats: SET, ..Table::default() });
        let mut shared = Shared::new(None);
        shared.screen = PHONE;
        let mut picture = PHONE.picture();
        let mut wait =
            |tabs: &mut Tabs, shared: &mut Shared, seconds| tabs.frame(shared, seconds, &mut picture).go;
        wait(&mut tabs, &mut shared, 0.);
        let number = tabs.free;
        let (x, y) = (390., 420.);
        tabs.input(&mut shared, Input::Press { id: 1, x, y });
        for i in 1..=10 {
            tabs.input(&mut shared, Input::Move { id: 1, x: x + 16. * i as f32, y });
            wait(&mut tabs, &mut shared, 0.03);
        }
        let before = tabs.near.view().unwrap();
        tabs.input(&mut shared, Input::Release { id: 1, x: x + 160., y });
        // Only a tap.
        tabs.input(&mut shared, Input::Press { id: 1, x, y });
        tabs.input(&mut shared, Input::Release { id: 1, x, y });
        for _ in 0..90 {
            wait(&mut tabs, &mut shared, 0.03);
        }
        let turned = tabs.near.view().unwrap();
        assert_eq!(tabs.free, number, "it is still the same planet");
        assert!(tabs.near.is_taken() && (turned.lon - before.lon).abs() < 30.);

        // Other clothes, the same land: it lies as it did.
        tabs.tap(Item::Units(0), &mut shared);
        wait(&mut tabs, &mut shared, 0.);
        assert_eq!(tabs.near.view(), Some(turned));
        tabs.tap(Item::Play, &mut shared);
        wait(&mut tabs, &mut shared, 0.001);
        let goes = tabs.leaves.as_ref().unwrap().0.view();
        assert!((goes.lon - turned.lon).abs() < 1. && (goes.lat - turned.lat).abs() < 1., "without a jump");

        // Another one comes by itself and turns by itself.
        tabs.leaves = None;
        tabs.tap(Item::New, &mut shared);
        for _ in 0..40 {
            wait(&mut tabs, &mut shared, 0.03);
        }
        assert!(tabs.free != number && !tabs.near.is_taken());
    }

    #[test]
    fn what_is_not_given_yet_says_which_planet_gives_it() {
        let shut = |last, itself, taps: &[&str]| {
            let mut desk = Desk::after(last, itself);
            taps.iter().for_each(|name| _ = desk.press(name));
            desk.said()
        };
        let says = |words: String, planet: &str| words.ends_with(&format!("Win {planet} first."));
        assert!(says(shut(49, false, &["Play"]), "The stolen base"));
        for (id, planet, taps) in [
            (42, "The garden", &["Planet", "Large"][..]),
            (42, "The garden", &["Number", "6"]),
            (43, "The terrace", &["Green", "AI", "Blue", "Person"]),
            (45, "The best view", &["Yellow", "Sharp 3"]),
        ] {
            assert!(says(shut(id, false, taps), planet), "{planet}: {}", shut(id, false, taps));
            assert!(!says(shut(id, true, taps), planet), "{planet} is won");
        }
    }

    #[test]
    fn nothing_lies_on_another_and_all_can_be_hit() {
        for (width, height, density) in [
            (780, 1688, 2.),
            (750, 1334, 2.),
            (1170, 1490, 2.),
            (1640, 2360, 2.),
            (2532, 1170, 3.),
            (1440, 900, 1.),
        ] {
            let screen = Screen { width, height, density, covered: [0.; 4] };
            let zones = Zones::new(&screen);
            let table = Table { seats: SET, ..Table::default() };
            for (tab, typed) in [(0, None), (2, None), (0, Some(vec![5]))] {
                let tabs = Tabs { tab, typed, ..Tabs::of(SHOWN, table) };
                let all = tabs.stops(&zones);
                for (i, (item, [x, y, wide, high])) in all.iter().enumerate() {
                    assert!(*wide.min(high) as f32 * zones.points >= 43.9, "{width}: {item:?}");
                    assert!(*x >= 0 && *y >= 0, "{width}: {item:?}");
                    assert!(x + wide <= zones.width && y + high <= zones.height, "{width}: {item:?}");
                    let apart = |[left, top, w, h]: [i32; 4]| {
                        x + wide <= left || left + w <= *x || y + high <= top || top + h <= *y
                    };
                    assert!(all[..i].iter().all(|(_, other)| apart(*other)), "{width}: {item:?}");
                }
            }
        }
    }

    #[test]
    fn each_planet_of_a_size_has_its_own_name() {
        for size in 4..=6 {
            let of = |planet| name(Free { size, rivals: 1, sharp: 1, planet });
            assert_eq!((0..10_000).map(of).collect::<BTreeSet<_>>().len(), 10_000);
            assert_eq!(of(471), name(Free { size, rivals: 3, sharp: 2, planet: 471 }));
        }
    }
}
