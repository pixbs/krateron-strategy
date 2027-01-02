//! The map: the galaxies of the campaign in one space, seen from three distances, and what each planet gives.

use kit::plate::{self, FREE, Told};
use kit::sprite::{Paint, Sheet, Sprite};
use kit::{Picture, Tone, column, key, motion, shape, text};
use planet::build::world::Look;
use rules::{
    Cover, EACH, Galaxy, Level, SYSTEMS, Skill, State, Tile, TileId, galaxies, neighbours, planets, weekly,
};

use crate::ball::{self, Ball, Spot};
use crate::free::{Finger, FreePlay, NEARER, eased, inside, nearer, scenery};
use crate::match_::{Match, PLAYER, Scenery, played};
use crate::near::{self, Near, PUSH};
use crate::place::{Frame, Go, Joined, Main, News, Place, Row, Shared, make_room, places};
use crate::play::ending::{Gift, gift};
use crate::play::hud::Zones;
use crate::play::pause::{Pause, Paused};
use crate::play::stage::Stage;
use crate::save::Save;
use crate::scenes::Scene;
use crate::score::WARES;
use crate::settings;
use crate::space::{self, At, Camera, Flight, SKY, Space, Sun, cluster, of, within};
use crate::story;
use crate::week;
use crate::words::{self, word};
use crate::{Control, Input, Key, Player, Service, Sound};

/// From one row of words to the next.
const ROW: i32 = 14;
/// So wide a galaxy may say how it opens, in one row: the next one stands beside it.
const SAYS: i32 = 74;
/// A name that would leave the screen has two rows from this width on.
const NARROW: i32 = 60;
/// And then a row for each word.
const LEAST: i32 = 40;
/// Milliseconds until the light of the place before is gone.
const DUSK: f64 = 400.;
/// Pictures a second of planets that turn by themselves: beside their sun, and near.
const BEATS: [f64; 2] = [12., 24.];
/// The place of the star in [`seats`].
const STAR: usize = 2;
/// Between the name of a sun and what it says below.
const NIGHT: [Tone; 2] = [Tone::Snow, Tone::Glacier];

/// What a galaxy is called.
fn called(one: usize) -> &'static str {
    galaxies()[one * EACH].home
}

/// What can be tapped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    /// To the galaxy before or the next one.
    Page(usize),
    /// A solar system.
    Galaxy(usize),
    Planet(usize),
    /// One distance out.
    Out,
    /// One distance in, to what comes next.
    In,
    /// The sun of free play.
    Free,
    /// That of the weekly planet.
    Week,
    /// Its leaderboard.
    Board,
    /// The try that is open is given up.
    GiveUp,
    Hard,
    Play,
    /// The plate of what a planet gives: to its page in the guide.
    Thing,
    /// To the store.
    Coins,
    Pause,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
enum Stands {
    Closed,
    Open,
    Won,
    /// Won hard too.
    Hard,
}

struct World {
    level: &'static Level,
    stands: Stands,
    /// As its ball shows it.
    state: State,
    /// As it looks from near.
    scenery: Scenery,
    /// Of the best win.
    score: Option<u32>,
    /// What waits there, or how it can be opened.
    words: String,
}

struct Leaves {
    go: Go,
    /// The planet that comes near.
    stage: Stage,
    ms: f64,
}

/// The ball of a planet, and for which radius and beat it was drawn.
type Shown = Option<((i32, u64), Vec<Spot>)>;

pub(crate) struct Map {
    worlds: Vec<World>,
    /// Those that can be spent.
    coins: u32,
    look: Look,
    /// How each closed galaxy can be opened, and free play.
    gates: Vec<Option<String>>,
    free_gate: Option<String>,
    /// How the weekly planet stands, as it opens with free play, and the try that is open.
    week: week::Stands,
    trial: Option<(State, Scenery)>,
    /// What `Shared::joined` says.
    joined: Option<(Service, Joined)>,
    /// `Shared::came` when it was last looked at.
    came: u32,
    /// The screen of free play as it opens: the flight ends on its planet.
    free: FreePlay,
    /// Where one stands, or will stand after the flights.
    at: At,
    flight: Option<Flight>,
    /// The galaxy that was seen last, the planet that was near last, and the one that comes next.
    galaxy: usize,
    hand: usize,
    next: usize,
    /// Seconds on the map. The planets go by it.
    time: f64,
    /// Seconds until what moves by itself is drawn again.
    rest: f64,
    dusk: Option<f64>,
    grounds: Vec<(usize, Ball)>,
    balls: Vec<Shown>,
    near: Near,
    /// So many pixels the finger has pulled the galaxies along their way.
    pull: f64,
    /// Seconds a galaxy has been at rest while nobody has swiped yet: then it nudges.
    rests: f64,
    swiped: bool,
    /// The finger, what it holds, and where it was last.
    finger: Option<(Finger, Option<Item>, (i32, i32))>,
    /// Under the pointer or with the focus of the keys.
    over: Option<Item>,
    shaken: Option<(Item, f64)>,
    /// A closed galaxy or planet that was tapped or has the focus: its name, and how it is opened.
    told: Option<[String; 2]>,
    flaps: motion::Flaps<(Item, usize)>,
    pause: Pause,
    leaves: Option<Leaves>,
    go: Option<Go>,
}

/// How a closed planet can be opened.
fn how(save: &Save, level: &Level) -> String {
    if !level.after.is_empty() {
        let won = |id: &&u32| planets().iter().any(|planet| planet.id == **id && save.has_won(planet));
        let missing: Vec<&str> =
            level.after.iter().filter(|id| !won(id)).map(|id| story::planet(*id)).collect();
        return word!("map.win-first", planets = words::list(&missing));
    }
    let galaxy = galaxies().iter().find(|galaxy| galaxy.planets.contains(&level.id));
    galaxy.map_or(String::new(), |galaxy| gate(save, galaxy))
}

/// How a closed galaxy can be opened.
fn gate(save: &Save, galaxy: &Galaxy) -> String {
    let before: Vec<&Galaxy> = galaxies().iter().filter(|one| galaxy.after.contains(&one.id)).collect();
    match before[..] {
        [one] => first(one.last()),
        _ => {
            let names: Vec<&str> = before.iter().map(|one| story::galaxy(one)).collect();
            let (needs, won) = (galaxy.needs, save.galaxies_won(galaxy));
            word!("map.win-some", needs = needs, names = words::commas(&names), won = won)
        }
    }
}

/// What has to be won, by the number of the planet.
fn first(id: u32) -> String {
    word!("map.win-first", planets = story::planet(id))
}

/// The first planet that can be won next: what the last win opened, else the nearest to the one played last.
fn next(shared: &Shared) -> usize {
    let save = &shared.save;
    let place = |id: u32| planets().iter().position(|planet| planet.id == id);
    if let Some(left) = save.left().and_then(|game| place(game.level())) {
        return left;
    }
    let opened: Vec<usize> = save.opened.iter().filter_map(|id| place(*id)).collect();
    let begins = |i: &&usize| planets()[**i].after.is_empty();
    if let Some(new) = opened.iter().find(begins).or(opened.first()) {
        return *new;
    }
    let last = shared.last.and_then(place);
    let ready = |i: &usize| save.is_open(&planets()[*i]) && !save.has_played(&planets()[*i]);
    let near = (0..planets().len()).filter(ready).min_by_key(|i| i.abs_diff(last.unwrap_or(0)));
    near.or(last).unwrap_or(planets().len() - 1)
}

/// The planet that gives free play.
fn gives_free() -> usize {
    let gives = |level: &Level| level.gives.as_deref() == Some("free");
    planets().iter().position(gives).expect("a planet gives free play")
}

/// Where all stands around a planet that is near. It is the same for every planet, so nothing jumps.
struct Plan {
    middle: [i32; 2],
    radius: f64,
    /// The middle of the words on the night, how wide they may be, the top of the name and of the first row.
    column: i32,
    room: i32,
    name: i32,
    text: i32,
    /// Left and width of the plate of what it gives, and where it ends. Lying it stands in the middle.
    card: [i32; 3],
}

/// From the left edge of the plate of a thing to its words, upright.
const ASIDE: i32 = 76;
/// With less room above the keys of the pause there is no map behind them.
const LOW: i32 = 96;
/// The hexagon a thing looks out of.
const LOOKS: i32 = 30;

impl Plan {
    fn of(zones: &Zones) -> Self {
        let Zones { width, height, top, upright, .. } = *zones;
        let [beside, _, star] = seats(zones);
        if !upright {
            let left = beside[0] - 12 - 156;
            let y = height * 2 / 5;
            let radius = f64::from(((height - 100) * 9 / 20).min(92).min(left / 2 - 12));
            let name = y + (radius * 1.1) as i32 + 10;
            let card = [left, 156, height / 2 - 8];
            let column = left / 2;
            return Self { middle: [column, y], radius, column, room: left - 8, name, text: name + 42, card };
        }
        let (left, wide, low) = (12, width - 24, star[1] - 8);
        // Two rows on the night and two on the plate. A narrow phone breaks them once more.
        let rows = |room: i32| if room < 222 { 3 } else { 2 };
        let card = if width < 280 { 47 + 3 * ROW } else { ASIDE };
        let (above, below, room) = (top + 34, low - card - 10, width - 30);
        let text = below - rows(room) * ROW;
        let name = text - 52;
        let radius = (f64::from(width) * 0.37).min(f64::from(name - 16 - above) / 2.2);
        let card = [left, wide, low];
        if radius > 56. {
            let middle = [width / 2, i32::midpoint(above, name - 16)];
            return Self { middle, radius, column: width / 2, room, name, text, card };
        }
        // Too low for one below the other: the words stand beside the planet.
        let (above, far) = (top + 24, width * 19 / 100);
        let radius = f64::from(far).min(f64::from(below - above) / 2.3);
        let (from, y) = (2 * far + 24, i32::midpoint(above, below));
        let (column, room) = (i32::midpoint(from, width - 6), width - 6 - from);
        let name = y - (46 + rows(room) * ROW) / 2;
        Self { middle: [far + 12, y], radius, column, room, name, text: name + 46, card }
    }

    /// The plate of a thing.
    fn card(&self, zones: &Zones, gift: &Gift, above: i32) -> [i32; 4] {
        let [x, wide, low] = self.card;
        let high = high(gift.line, wide, zones.upright);
        let star = seats(zones)[STAR][1];
        [
            x,
            if zones.upright { low - high } else { (low - high / 2).min(star - 4 - high).max(above) },
            wide,
            high,
        ]
    }
}

/// The middle and the radius of a planet that is near.
pub(crate) fn stands(zones: &Zones) -> ([i32; 2], f64) {
    let Plan { middle, radius, .. } = Plan::of(zones);
    (middle, radius)
}

/// The middle and the top of the words below it.
pub(crate) fn below(zones: &Zones) -> (i32, i32) {
    let Plan { column, name, .. } = Plan::of(zones);
    (column, name)
}

/// How high the plate of a thing is with this line.
fn high(line: &str, wide: i32, upright: bool) -> i32 {
    let rows = text::rows(line, wide - if upright { ASIDE } else { FREE } - FREE);
    if upright { ASIDE.max(47 + rows * ROW) } else { 82 + rows * ROW }
}

/// The places of the main keys: the hexagon at the left or the lower one, the other one, the star.
fn seats(zones: &Zones) -> [[i32; 4]; 3] {
    let main = places(zones, Main::Outside(3), Row::None, &Told::default()).main;
    [main[0], main[1], main[2]]
}

/// Whether two places lie on each other.
fn meets([a, b, c, d]: [i32; 4], [x, y, w, h]: [i32; 4]) -> bool {
    a < x + w && x < a + c && b < y + h && y < b + d
}

/// What a planet or a galaxy says beside it: rows of words, where the first begins, and how wide the widest is.
struct Label {
    rows: Vec<(String, Tone)>,
    place: [i32; 4],
    /// From one row to the next.
    step: i32,
}

impl Label {
    /// Below `at`, or above it.
    fn new(rows: Vec<(String, Tone)>, [x, y]: [i32; 2], far: i32, above: bool, window: [i32; 4]) -> Self {
        Self::close(ROW, rows, [x, y], far, above, window)
    }

    /// The same with its rows so far apart.
    fn close(
        step: i32,
        rows: Vec<(String, Tone)>,
        [x, y]: [i32; 2],
        far: i32,
        above: bool,
        window: [i32; 4],
    ) -> Self {
        let wide = rows.iter().map(|(words, _)| text::width(words, false)).max().unwrap_or(0) + 4;
        let high = step * rows.len() as i32 - 2;
        let most = (window[0] + window[2] - wide - 2).max(2);
        let top = if above { y - far - high } else { y + far };
        Self { rows, place: [(x - wide / 2).clamp(2, most), top, wide, high], step }
    }

    fn draw(&self, picture: &mut Picture) {
        let [x, y, wide, high] = self.place;
        picture.fill(x, y - 1, wide, high + 1, Tone::Night);
        for (i, (words, tone)) in self.rows.iter().enumerate() {
            let tone = if *tone == NIGHT[1] { picture.quiet(Tone::Night) } else { *tone };
            text::centred(picture, words, x + wide / 2, y + i as i32 * self.step, false, tone);
        }
    }
}

impl Map {
    /// At the sun of the planet that comes next. After a match one stands at its planet still, and flies there.
    pub fn new(shared: &Shared) -> Self {
        let save = &shared.save;
        let world = |level: &'static Level| {
            let stands = match () {
                () if save.hard.contains_key(&level.id) => Stands::Hard,
                () if save.has_won(level) => Stands::Won,
                () if save.is_open(level) => Stands::Open,
                () => Stands::Closed,
            };
            let words = match stands {
                Stands::Closed => how(save, level),
                _ => story::card(level, save.look.buildings),
            };
            let score = save.best.get(&level.id).max(save.hard.get(&level.id)).copied();
            let scenery = scenery(level).with(save.look);
            World { level, stands, state: save.stands(level).clone(), scenery, score, words }
        };
        let worlds: Vec<World> = planets().iter().map(world).collect();
        let gate = |galaxy: usize| {
            let open = within(galaxy).any(|planet| worlds[planet].stands > Stands::Closed);
            (!open).then(|| gate(save, &galaxies()[galaxy]))
        };
        let next = next(shared);
        let place = |id: u32| planets().iter().position(|planet| planet.id == id);
        let mut new = Self {
            gates: (0..galaxies().len()).map(gate).collect(),
            coins: save.purse(),
            look: save.look,
            free_gate: (!save.given().contains(&"free")).then(|| first(planets()[gives_free()].id)),
            week: save.week(shared.now),
            trial: save.trial().map(|game| (game.state().clone(), game.scenery())),
            joined: shared.joined(),
            came: shared.came,
            free: FreePlay::new(shared),
            at: At::Sun(of(next)),
            flight: None,
            galaxy: of(next),
            hand: next,
            next,
            time: 0.,
            rest: 0.,
            dusk: None,
            grounds: Vec::new(),
            balls: worlds.iter().map(|_| None).collect(),
            near: Near::default(),
            pull: 0.,
            rests: 0.,
            swiped: shared.swiped,
            finger: None,
            over: None,
            shaken: None,
            told: None,
            flaps: motion::Flaps::default(),
            pause: Pause::default(),
            leaves: None,
            go: None,
            worlds,
        };
        if let Some(last) = shared.last.and_then(place) {
            // A win that opened a galaxy leads on to it, by a second flight.
            let (from, to) = (At::Planet(last), At::Sun(of(last)));
            let from = new.space(&Zones::new(&shared.screen)).stand(from, 0.);
            (new.hand, new.flight) = (last, Some(Flight { from, to, ms: 0., over: false }));
            // The match is left as it is: it was day there.
            new.dusk = save.left().is_some().then_some(0.);
        }
        if shared.news.is_some() {
            // The plate of the galaxy says it.
            (new.at, new.flight, new.dusk) = (At::Galaxy(cluster(new.galaxy)), None, None);
        }
        new
    }

    /// After the match one flies out to the galaxy, and on to the next one if that has come.
    pub fn all(shared: &Shared) -> Self {
        let new = Self::new(shared);
        let (at, from) = (At::Galaxy(cluster(new.galaxy)), At::Galaxy(cluster(of(new.hand))));
        let flight = new.flight.map(|flight| Flight { to: from, ..flight });
        Self { at, flight, ..new }
    }

    /// The galaxy of the sketch that has just come: out until both are seen, and over to it.
    fn comes(mut self, zones: &Zones) -> Self {
        let to = cluster(self.galaxy);
        let from = self.space(zones).stand(At::Galaxy(to.max(1) - 1), 0.);
        (self.at, self.dusk) = (At::Galaxy(to), None);
        self.flight = Some(Flight { from, to: self.at, ms: 0., over: true });
        self
    }

    /// Where free play and the weekly planet were opened.
    fn back_to(mut self, shared: &Shared) -> Self {
        if let Some(one) = shared.page.filter(|one| self.is_there(*one)) {
            self.galaxy = self.meant_in(one);
        }
        self
    }

    /// The weekly planet is near. As long as it is closed all galaxies, and how it opens.
    pub fn week(shared: &Shared) -> Self {
        let new = Self { flight: None, dusk: None, ..Self::new(shared) };
        if let Some(gate) = &new.free_gate {
            let told = Some([word!("week.name").into(), gate.clone()]);
            return Self { at: At::Galaxy(0), galaxy: 0, over: Some(Item::Week), told, ..new };
        }
        // The try is left as it is: it was day there.
        let is_left = shared.save.playing.as_ref().is_some_and(Match::is_try);
        Self { at: At::Week, dusk: is_left.then_some(0.), ..new.back_to(shared) }
    }

    /// The planet that comes next is near.
    pub fn near(shared: &Shared) -> Self {
        let new = Self::new(shared);
        let at = At::Planet(new.next);
        Self { at, galaxy: of(new.next), hand: new.next, flight: None, dusk: None, ..new }
    }

    /// From the planet of free play, turned so many degrees, out to its galaxy.
    pub fn far(shared: &Shared, east: i32) -> Self {
        let mut new = Self { dusk: None, ..Self::new(shared).back_to(shared) };
        new.at = At::Galaxy(cluster(new.galaxy));
        let from = new.space(&Zones::new(&shared.screen)).stand(At::Free, 0.);
        new.flight = Some(Flight { from, to: new.at, ms: 0., over: false });
        new.near.comes(east.into());
        new
    }

    /// The planet that comes next as it stands on the map.
    pub fn stage(&self) -> Stage {
        stage(&self.worlds[self.next])
    }

    /// The square it lies in when it is near.
    pub fn rests(&self, zones: &Zones) -> [i32; 3] {
        let space = self.space(zones);
        let size = near::size(space.grand);
        let [x, y] = space.stands;
        [x - size / 2, y - size / 2, size]
    }

    fn is_open(&self, planet: usize) -> bool {
        self.worlds[planet].stands > Stands::Closed
    }

    /// What the main key leads to beside a sun, with four corners around it: what the keys chose, else what comes next.
    fn mark(&self) -> Option<usize> {
        let At::Sun(galaxy) = self.at else { return None };
        if let Some(Item::Planet(planet)) = self.over {
            return Some(planet);
        }
        let new = |planet: &usize| self.is_open(*planet) && self.worlds[*planet].score.is_none();
        Some(self.next).filter(|next| of(*next) == galaxy).or(within(galaxy).find(new))
    }

    /// The keys that stand there, by their place in [`seats`]. The star is the last one, if anything leads on.
    fn keys(&self) -> Vec<(Item, &'static str, &str, usize)> {
        let mut keys = Vec::new();
        match self.at {
            At::Free => {}
            At::Week => {
                keys.push((Item::Out, "back", word!("key.back"), 0));
                if self.week.open.is_some() {
                    keys.push((Item::GiveUp, "close", word!("key.give-up"), 1));
                } else if let Some((service, _)) = self.joined {
                    keys.push((Item::Board, service.board(), word!("key.leaderboards"), 1));
                }
                if self.week.next.is_none() {
                    keys.push((Item::Play, "", word!("key.play"), STAR));
                }
            }
            At::Galaxy(one) => {
                // From a complete galaxy the way goes on.
                if self.is_there(one + 1) {
                    keys.push((Item::Page(one + 1), "", called(one + 1), STAR));
                } else if self.gates[self.galaxy].is_none() {
                    keys.push((Item::In, "", story::galaxy(&galaxies()[self.galaxy]), STAR));
                }
            }
            At::Sun(_) => {
                keys.push((Item::Out, "galaxy", "Galaxy", 0));
                if let Some(planet) = self.mark() {
                    keys.push((Item::In, "", story::planet(self.worlds[planet].level.id), STAR));
                }
            }
            At::Planet(planet) => {
                keys.push((Item::Out, "back", word!("key.back"), 0));
                if self.worlds[planet].stands >= Stands::Won {
                    keys.push((Item::Hard, "hard", word!("key.hard"), 1));
                }
                if self.is_open(planet) {
                    keys.push((Item::Play, "", word!("key.play"), STAR));
                }
            }
        }
        keys
    }

    /// Whether there is this galaxy: the first one, and each when the one before is complete.
    fn is_there(&self, one: usize) -> bool {
        one < space::count() && self.gates[one * EACH].is_none()
    }

    /// The solar systems of a galaxy.
    fn systems(cluster: usize) -> std::ops::Range<usize> {
        cluster * EACH..((cluster + 1) * EACH).min(galaxies().len())
    }

    /// How many of its planets are won, and of how many.
    fn count(&self, cluster: usize) -> (usize, usize) {
        let all: Vec<usize> = Self::systems(cluster).flat_map(within).collect();
        (all.iter().filter(|planet| self.worlds[**planet].stands >= Stands::Won).count(), all.len())
    }

    /// The system of a galaxy that is meant when one comes to it: that of the planet that comes next, else the first open
    /// one that is not won, else its first.
    fn meant_in(&self, one: usize) -> usize {
        let ready = |galaxy: &usize| {
            self.gates[*galaxy].is_none()
                && within(*galaxy).any(|planet| self.worlds[planet].stands == Stands::Open)
        };
        let next = Some(of(self.next)).filter(|next| cluster(*next) == one);
        next.or_else(|| Self::systems(one).find(ready)).unwrap_or(one * EACH)
    }

    /// With somebody else signed in the leaderboard is not opened.
    fn is_on(&self, item: Item) -> bool {
        item != Item::Board || self.joined.is_none_or(|(_, joined)| joined != Joined::Other)
    }

    /// The plate with the name of the place. A planet has one as long as it is closed.
    fn plate(&self, zones: &Zones) -> Option<[i32; 4]> {
        let near = self.is_near();
        if self.at == At::Week || near && self.is_open(self.hand) {
            return None;
        }
        let [name, words] = self.about();
        let told = Told { name: &name, words: &words, ..Told::default() };
        if near && zones.upright {
            let plan = Plan::of(zones);
            let [wide, high] = told.size((plan.room + 4).min(zones.width - 28));
            let y = plan.name + 21 - self.risen(zones, high);
            return Some([plan.column - wide / 2, y, wide, high]);
        }
        Some(places(zones, Main::Outside(3), Row::None, &told).plate)
    }

    /// How far the name of a closed planet and its plate, so high, stand higher: below them is what the planet gives.
    fn risen(&self, zones: &Zones, high: i32) -> i32 {
        let gift = self.worlds[self.hand].level.gives.as_deref().and_then(gift);
        let plan = Plan::of(zones);
        gift.map_or(0, |gift| (plan.name + 21 + high + 2 - plan.card(zones, &gift, 0)[1]).max(0))
    }

    /// What the planet that is near gives, and its plate.
    fn thing(&self, zones: &Zones) -> Option<(Gift, [i32; 4])> {
        let At::Planet(planet) = self.at else { return None };
        let gift = self.worlds[planet].level.gives.as_deref().and_then(gift)?;
        let above = self.plate(zones).map_or(0, |[_, y, _, high]| y + high + 8);
        let place = Plan::of(zones).card(zones, &gift, above);
        Some((gift, place))
    }

    /// The skill the planet that is near gives: it has a page in the guide.
    fn page(&self) -> Option<Skill> {
        let At::Planet(planet) = self.at else { return None };
        self.worlds[planet].level.gives.as_deref()?.parse().ok()
    }

    fn space(&self, zones: &Zones) -> Space {
        // As the plate of a sun: that of a closed galaxy may be higher, where only the first sun is.
        let told = word!("map.tap-planet", won = planets().len(), all = planets().len());
        let low =
            seats(zones)[STAR][1] - 18 - Told { words: &told, ..Told::default() }.size(zones.width - 28)[1];
        let Plan { middle, radius, .. } = Plan::of(zones);
        // What the keys leave free, with a little air.
        let width =
            self.pause.left(zones).map_or(zones.width - 126, |left| (left - 8).min(zones.width - 126));
        let mut space = match self.pause.roof(zones) {
            None => Space::new(zones, [width, low], middle, radius),
            Some(roof) => {
                // The pause has more keys: what is seen of the map stands above them.
                let top = zones.top + 4;
                let low = if matches!(self.at, At::Sun(_)) { low } else { low.min(roof) };
                let radius = radius.min(f64::from(roof - top) / 2.4);
                let middle = [middle[0], middle[1].min(roof - (radius * 1.2) as i32)];
                Space::new(zones, [width, low], middle, radius).above(top, roof)
            }
        };
        (space.lands, space.here) = (self.free.lands(zones), cluster(self.galaxy));
        space
    }

    /// After the store there are other coins and another look.
    fn renew(&mut self, shared: &Shared) {
        let save = &shared.save;
        if std::mem::replace(&mut self.came, shared.came) != shared.came {
            let Map { worlds, gates, free_gate, free, balls, next, .. } = Map::new(shared);
            (self.worlds, self.gates, self.free_gate, self.free) = (worlds, gates, free_gate, free);
            (self.balls, self.next, self.told) = (balls, next, None);
            self.near.forget();
            if self.free_gate.is_some() && matches!(self.at, At::Free | At::Week) {
                (self.at, self.flight) = (At::Galaxy(cluster(self.galaxy)), None);
            }
        }
        self.coins = save.purse();
        if self.free.is_old(save) {
            self.free = FreePlay::new(shared);
            self.near.forget();
        }
        if self.look != save.look {
            self.look = save.look;
            self.worlds.iter_mut().for_each(|world| world.scenery = world.scenery.with(save.look));
            self.near.forget();
        }
        let week = save.week(shared.now);
        if (week.week, week.open.is_some()) != (self.week.week, self.week.open.is_some()) {
            // Another planet, or the open try has ended.
            self.trial = None;
            self.near.forget();
        }
        self.week = week;
        self.joined = shared.joined();
    }

    /// Whether a planet is near, one of the map or that of the week.
    fn is_near(&self) -> bool {
        matches!(self.at, At::Planet(_) | At::Week)
    }

    /// The weekly planet as the open try has it, else as it begins.
    fn stage_week(&self) -> Stage {
        if let Some((state, scenery)) = &self.trial {
            return Stage::of(state, *scenery);
        }
        let level = weekly(self.week.week);
        Stage::of(&level.first, self.free.scenery(&level))
    }

    /// The places of its own keys. Those beside the weekly planet make room for longer words.
    fn seats(&self, zones: &Zones) -> [[i32; 4]; 3] {
        let mut seats = seats(zones);
        if self.at != At::Week {
            return seats;
        }
        let keys = self.keys();
        let word = |seat: usize| keys.iter().find(|key| key.3 == seat).map_or("", |key| key.2);
        if zones.upright {
            let [left, right, star] = &mut seats;
            make_room((star, word(STAR)), &mut [(left, word(0)), (right, word(1))], zones.width);
        } else {
            // Lying the second one stands above the first: a second row of its word needs room between them.
            let rows = 1 + text::whole(word(1), key::ALONE).1.map_or(0, |_| 1);
            seats[1][1] -= (rows - 1) * (ROW - 4);
        }
        seats
    }

    /// The plate of a galaxy says once what came from another device, until the next tap.
    fn tell(&mut self, shared: &mut Shared) {
        let is_free = matches!(self.at, At::Galaxy(_)) && self.flight.is_none() && self.leaves.is_none();
        if is_free && !self.pause.is_open() && shared.news.take().is_some() {
            let (won, all) = News::count(&shared.save);
            self.told = Some([word!("map.galaxies").into(), word!("progress.map", won = won, all = all)]);
            shared.stale = true;
        }
    }

    /// So many pixels a galaxy goes aside by itself and back, towards the next one or the one before: it can be swiped.
    fn nudge(&self, space: &Space) -> f64 {
        let At::Galaxy(one) = self.at else { return 0. };
        let part = (self.rests - 1.).rem_euclid(3.5) / 0.9;
        if self.rests < 1. || part > 1. {
            return 0.;
        }
        let far = (part * std::f64::consts::PI).sin() * 22.;
        // Upright the next one lies above, lying to the right.
        if self.is_there(one + 1) == space.is_upright() { far } else { -far }
    }

    fn camera(&self, space: &Space) -> Camera {
        match &self.flight {
            Some(flight) => space.flies(flight, self.time),
            None => space.pulled(space.stand(self.at, self.time), self.pull + self.nudge(space)),
        }
    }

    /// Where a finger hits it.
    fn place(&self, item: Item, zones: &Zones) -> [i32; 4] {
        match item {
            Item::Galaxy(_) | Item::Planet(_) | Item::Free | Item::Week => {
                let space = self.space(zones);
                self.around(item, &space, &space.stand(self.at, self.time))
            }
            Item::Thing => self.thing(zones).map_or([0; 4], |(_, place)| place),
            Item::Page(one) if At::Galaxy(one + 1) == self.at => seats(zones)[0],
            Item::Coins => corners(zones, self.coins)[0],
            Item::Pause => corners(zones, self.coins)[1],
            _ => {
                let keys = self.keys();
                let key = keys.iter().find(|(key, ..)| *key == item);
                key.map_or([0; 4], |(.., seat)| self.seats(zones)[*seat])
            }
        }
    }

    /// Where a finger hits a galaxy or a planet.
    fn around(&self, item: Item, space: &Space, camera: &Camera) -> [i32; 4] {
        let (at, far) = match item {
            Item::Planet(planet) => (space.planet(planet, self.time), space.size(planet) as i32 + 2),
            Item::Galaxy(galaxy) => (space.sun(galaxy), 14),
            Item::Free => (space.frees[space.here], 14),
            Item::Week => (space.weeks[space.here], 14),
            _ => return [0; 4],
        };
        let [x, y] = space.seen(camera, at);
        [x - far, y - far, 2 * far + 1, 2 * far + 1]
    }

    fn under(&self, zones: &Zones, spot: (i32, i32)) -> Option<Item> {
        let thing = self.page().map(|_| Item::Thing);
        let mut keys =
            self.keys().into_iter().map(|(item, ..)| item).chain(thing).chain([Item::Coins, Item::Pause]);
        let key = keys.find(|item| inside(self.place(*item, zones), spot));
        if key.is_some() {
            return key;
        }
        let space = self.space(zones);
        // Its name belongs to it too.
        let labels = self.labels(&space, &space.stand(self.at, self.time), self.plate(zones));
        if let Some((item, _)) = labels.iter().find(|(_, label)| inside(label.place, spot)) {
            return Some(*item);
        }
        let away = |item: &Item| {
            let [x, y, wide, high] = self.place(*item, zones);
            let middle = wide.min(high) / 2;
            f64::from(spot.0 - x - wide / 2).hypot((spot.1 - y - high / 2).into()) - f64::from(middle)
        };
        let near = |item: &Item| away(item) < f64::from(22. / zones.points - 8.);
        self.things().filter(near).min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// The suns or planets that can be tapped.
    fn things(&self) -> Box<dyn Iterator<Item = Item>> {
        match self.at {
            At::Galaxy(one) => Box::new(Self::things_of(one)),
            At::Sun(galaxy) => Box::new(within(galaxy).map(Item::Planet)),
            At::Planet(_) | At::Free | At::Week => Box::new(std::iter::empty()),
        }
    }

    /// Its suns, and that of free play and of the weekly planet: they stand in every galaxy.
    fn things_of(one: usize) -> impl Iterator<Item = Item> {
        Self::systems(one).map(Item::Galaxy).chain([Item::Free, Item::Week])
    }

    /// The same, and the way back to the galaxy before: it has no key, one swipes. Who listens needs it all the same.
    fn spoken(&self) -> Vec<Item> {
        let before = if let At::Galaxy(one) = self.at { one.checked_sub(1).map(Item::Page) } else { None };
        self.items().into_iter().chain(before).collect()
    }

    fn items(&self) -> Vec<Item> {
        let keys = self.keys().into_iter().rev().map(|(item, ..)| item);
        self.things()
            .chain(keys)
            .chain(self.page().map(|_| Item::Thing))
            .chain([Item::Coins, Item::Pause])
            .collect()
    }

    /// What a key does there: another planet or galaxy makes it another key.
    fn meant(&self, item: Item) -> usize {
        if item == Item::In { self.mark().unwrap_or(planets().len() + self.galaxy) } else { self.hand }
    }

    fn fly(&mut self, to: At, zones: &Zones) {
        let space = self.space(zones);
        let from = self.camera(&space);
        if let At::Planet(planet) = to {
            self.hand = planet;
            self.near.comes(self.spin(planet).to_degrees());
        }
        if matches!(to, At::Free | At::Week) {
            self.near.comes(0.);
        }
        self.galaxy = match to {
            At::Galaxy(one) if cluster(self.galaxy) != one => self.meant_in(one),
            At::Galaxy(_) | At::Free | At::Week => self.galaxy,
            At::Sun(galaxy) => galaxy,
            At::Planet(planet) => of(planet),
        };
        self.flight = Some(Flight { from, to, ms: 0., over: false });
        (self.at, self.over, self.told, self.pull) = (to, None, None, 0.);
    }

    fn tap(&mut self, item: Item, zones: &Zones, shared: &mut Shared) {
        self.told = None;
        let sound = match item {
            Item::Page(one) => {
                self.fly(At::Galaxy(one), zones);
                Sound::Step
            }
            Item::Galaxy(galaxy) => {
                self.galaxy = galaxy;
                if let Some(gate) = &self.gates[galaxy] {
                    self.told = Some([story::galaxy(&galaxies()[galaxy]).into(), gate.clone()]);
                    self.shaken = Some((item, 0.));
                    Sound::No
                } else {
                    self.fly(At::Sun(galaxy), zones);
                    Sound::Choose
                }
            }
            Item::Planet(planet) => {
                self.fly(At::Planet(planet), zones);
                Sound::Choose
            }
            Item::In => {
                return match self.mark() {
                    Some(planet) => self.tap(Item::Planet(planet), zones, shared),
                    None => self.tap(Item::Galaxy(self.galaxy), zones, shared),
                };
            }
            Item::Out => {
                let to = match self.at {
                    At::Planet(_) => At::Sun(self.galaxy),
                    _ => At::Galaxy(cluster(self.galaxy)),
                };
                self.fly(to, zones);
                Sound::Step
            }
            Item::Pause => {
                self.pause.open_on_map();
                self.pause.know(shared);
                Sound::Tap
            }
            Item::Coins => {
                self.go = Some(Go::Store);
                Sound::Tap
            }
            Item::Thing => {
                self.go = Some(Go::Guide(self.page()));
                Sound::Tap
            }
            Item::Free | Item::Week => {
                if let Some(gate) = &self.free_gate {
                    self.told = Some([own(item).into(), gate.clone()]);
                    self.shaken = Some((item, 0.));
                    Sound::No
                } else {
                    shared.page = Some(cluster(self.galaxy));
                    self.fly(if item == Item::Free { At::Free } else { At::Week }, zones);
                    Sound::Choose
                }
            }
            Item::Board if !self.is_on(item) => Sound::No,
            Item::Board => {
                self.go = shared.open_week();
                Sound::Tap
            }
            Item::GiveUp => {
                self.go = Some(Go::GiveUp);
                Sound::Tap
            }
            Item::Hard | Item::Play => {
                self.flight = None;
                self.play(item == Item::Hard, shared);
                Sound::Tap
            }
        };
        shared.output.sounds.push(sound);
        self.finger = None;
    }

    /// Into a match on the planet that is near.
    fn play(&mut self, hard: bool, shared: &Shared) {
        if self.at == At::Week {
            self.leaves = Some(Leaves { go: Go::Try, stage: self.stage_week(), ms: 0. });
            return;
        }
        let level = self.worlds[self.hand].level;
        let left = shared
            .save
            .left()
            .filter(|game| game.level() == level.id && game.winner().is_none() && (!hard || game.is_hard()));
        let (go, state, scenery) = match left {
            Some(game) => (Go::Left, game.state(), game.scenery()),
            None => {
                let first = played(level, hard);
                (Go::Play { level: level.id, hard }, &first.first, scenery(first).with(shared.save.look))
            }
        };
        self.leaves = Some(Leaves { go, stage: Stage::of(state, scenery), ms: 0. });
    }

    fn key(&mut self, key: Key, zones: &Zones, shared: &mut Shared) {
        let step = match key {
            Key::Right | Key::Down => 1,
            Key::Left | Key::Up => -1,
            _ => 0,
        };
        match key {
            _ if step != 0 && self.is_near() => {
                self.near.push(match key {
                    Key::Left => [-PUSH, 0.],
                    Key::Right => [PUSH, 0.],
                    Key::Up => [0., PUSH],
                    _ => [0., -PUSH],
                });
            }
            _ if step != 0 && self.at == At::Free => {}
            _ if step != 0 => {
                let things: Vec<Item> = self.things().collect();
                let now = self.mark().map_or(Item::Galaxy(self.galaxy), Item::Planet);
                let now = self.over.filter(|over| matches!(over, Item::Free | Item::Week)).unwrap_or(now);
                let now = things.iter().position(|item| *item == now);
                let count = things.len() as i32;
                // By the keys one goes on from the last sun to the next galaxy, and back from the first one.
                if let (At::Galaxy(one), Some(now)) = (self.at, now) {
                    let to = match step {
                        1 if now as i32 + 1 == count && self.is_there(one + 1) => Some(one + 1),
                        -1 if now == 0 => one.checked_sub(1),
                        _ => None,
                    };
                    if let Some(to) = to {
                        return self.tap(Item::Page(to), zones, shared);
                    }
                }
                let to = now.map_or(if step > 0 { 0 } else { count - 1 }, |now| now as i32 + step);
                let to = things[to.rem_euclid(count) as usize];
                self.flight = None;
                (self.told, self.over) = (None, Some(to));
                if let Item::Galaxy(galaxy) = to {
                    self.galaxy = galaxy;
                    let name = story::galaxy(&galaxies()[galaxy]);
                    self.told = self.gates[galaxy].as_ref().map(|gate| [name.into(), gate.clone()]);
                }
                if matches!(to, Item::Free | Item::Week) {
                    self.told = self.free_gate.as_ref().map(|gate| [own(to).into(), gate.clone()]);
                }
                shared.output.sounds.push(Sound::Choose);
            }
            Key::Next => {
                let mut items = self.items();
                items.retain(|item| !is_thing(item));
                let now = items.iter().position(|item| self.over == Some(*item));
                self.over = Some(items[now.map_or(0, |now| (now + 1) % items.len())]);
            }
            Key::Accept => {
                let focus = self.over.filter(|item| self.items().contains(item));
                let main = self.keys().last().map(|(item, ..)| *item);
                if let Some(item) = focus.or(main) {
                    self.tap(item, zones, shared);
                }
            }
            Key::Hard if self.items().contains(&Item::Hard) => self.tap(Item::Hard, zones, shared),
            Key::Back if matches!(self.at, At::Galaxy(_)) => self.go = Some(Go::Title),
            Key::Back | Key::Undo if !matches!(self.at, At::Galaxy(_)) => self.tap(Item::Out, zones, shared),
            _ => {}
        }
    }

    /// Goes on by some milliseconds. True if everything is drawn again at once.
    fn step(&mut self, ms: f64, still: bool, space: &Space) -> bool {
        let radius = space.grand;
        if still {
            let moved =
                self.flight.is_some() || self.dusk.is_some() || self.shaken.is_some() || self.near.moves();
            (self.flight, self.dusk, self.shaken) = (None, None, None);
            self.near.step(ms / 1000., radius, true);
            return moved;
        }
        self.time += ms / 1000.;
        let before = self.nudge(space);
        let can_swipe = matches!(self.at, At::Galaxy(one) if one > 0 || self.is_there(one + 1));
        let nudges = can_swipe && !self.swiped && self.flight.is_none() && self.finger.is_none();
        self.rests = if nudges { self.rests + ms / 1000. } else { 0. };
        let mut moves = self.shaken.is_some() || self.dusk.is_some() || self.near.moves();
        moves |= before != 0. || self.nudge(space) != 0.;
        self.shaken = self.shaken.map(|(item, before)| (item, before + ms)).filter(|(_, ms)| *ms < 240.);
        self.dusk = self.dusk.map(|before| before + ms).filter(|ms| *ms < DUSK);
        if let Some(flight) = &mut self.flight {
            moves = true;
            flight.ms += ms;
            if flight.ms >= flight.long() {
                let (from, to) = (space.stand(flight.to, self.time), self.at);
                self.flight = (flight.to != to).then_some(Flight { from, to, ms: 0., over: true });
            }
        }
        if self.is_near() {
            self.near.step(ms / 1000., radius, false);
        }
        self.rest -= ms / 1000.;
        moves
    }

    /// How far a planet has turned beside its sun. It lingers where its land is seen.
    fn spin(&self, planet: usize) -> f64 {
        let part = (self.time / (13 + planet % 4 * 2) as f64 + planet as f64 * 0.37).fract();
        if part < 0.75 {
            return 1.6 * part - 0.6;
        }
        let part = (part - 0.75) * 4.;
        0.6 + (std::f64::consts::TAU - 1.2) * part * part * (3. - 2. * part)
    }

    fn ball(&mut self, planet: usize, radius: i32) -> &[Spot] {
        let world = &self.worlds[planet];
        let closed = world.stands == Stands::Closed;
        let beat = if closed { 0 } else { (self.time * BEATS[0]) as u64 };
        let key = (radius, beat);
        if self.balls[planet].as_ref().is_none_or(|(known, _)| *known != key) {
            let spots = if closed {
                ball::closed(radius)
            } else {
                let n = world.state.n;
                if !self.grounds.iter().any(|(size, _)| *size == n) {
                    self.grounds.push((n, Ball::new(n)));
                }
                let (_, ground) = self.grounds.iter().find(|(size, _)| *size == n).expect("it was made");
                let [right, up, middle] = ball::opens(&world.state, ground);
                let (sin, cos) = self.spin(planet).sin_cos();
                let (sin, cos) = (sin as f32, cos as f32);
                let view = [right * cos - middle * sin, up, middle * cos + right * sin];
                ground.spots(&world.state, view, radius)
            };
            self.balls[planet] = Some((key, spots));
        }
        self.balls[planet].as_ref().map_or(&[], |(_, spots)| spots)
    }

    /// The name of a planet beside its sun. `room`: a wider one has two rows. `turned`: on the other side of it.
    fn planet_label(
        &self,
        (space, camera, plate): (&Space, &Camera, Option<[i32; 4]>),
        planet: usize,
        room: i32,
        turned: bool,
    ) -> Label {
        let [bright, quiet] = NIGHT;
        let world = &self.worlds[planet];
        let at = space.seen(camera, space.planet(planet, self.time));
        let sun = space.seen(camera, space.sun(of(planet)));
        let tone = if self.is_open(planet) { bright } else { quiet };
        let name = story::planet(world.level.id);
        let (first, second) = text::broken(name, room, false);
        let rows = if room == LEAST {
            text::split(name, room, false)
        } else {
            [first].into_iter().chain(second).collect()
        };
        let names = rows.into_iter().map(|name| (name.to_owned(), tone));
        let score = world.score.map(|score| (score.to_string(), quiet));
        let far = space.size(planet) as i32 + if is_final(world.level) { 10 } else { 7 };
        let above = (at[1] < sun[1]) != turned;
        let mut label = Label::new(names.chain(score).collect(), at, far, above, space.window);
        // Beside the sun it makes room for it.
        let [x, y, wide, high] = &mut label.place;
        let glow = space.glow(of(planet), camera.zoom) as i32 + 1;
        if *y < sun[1] + glow && *y + *high > sun[1] - glow {
            *x = if at[0] > sun[0] { (*x).max(sun[0] + glow) } else { (*x).min(sun[0] - glow - *wide) };
        }
        // And for the plate, which lying stands at the upper right.
        if let Some([left, top, _, tall]) = plate.filter(|_| !space.is_upright())
            && *y < top + tall + 2
        {
            *x = (*x).min(left - 3 - *wide);
        }
        label
    }

    /// The names of the planets of a sun.
    fn planet_labels(&self, all: (&Space, &Camera, Option<[i32; 4]>), galaxy: usize) -> Vec<(Item, Label)> {
        let (space, camera, plate) = all;
        let stands = |planet: usize| self.around(Item::Planet(planet), space, camera);
        let ([x, y], far) = (space.seen(camera, space.sun(galaxy)), space.glow(galaxy, 1.) as i32);
        let sun = [x - far, y - far * 4 / 5, 2 * far, 2 * far * 4 / 5];
        let mut labels: Vec<(Item, Label)> = Vec::new();
        for one in within(galaxy) {
            let mut label = self.planet_label(all, one, space.name, false);
            // Two that meet on a low screen: the later one goes aside.
            for (_, other) in &labels {
                let ([x, _, wide, _], [u, _, w, _]) = (label.place, other.place);
                if meets(label.place, other.place) {
                    label.place[0] = if 2 * x + wide > 2 * u + w { u + w } else { u - wide };
                }
            }
            let is_free = |label: &Label| {
                let ([x, y, wide, high], [left, top, width, _]) = (label.place, space.window);
                let is_seen = x >= left + 2 && x + wide <= left + width - 2 && y >= top - 4;
                let taken = within(galaxy).map(stands).chain(plate).chain([sun]);
                let mut taken = taken.chain(labels.iter().map(|(_, one)| one.place));
                let low = plate.filter(|_| space.is_upright()).map_or(i32::MAX, |[_, y, ..]| y);
                is_seen && y + high <= low && !taken.any(|other| meets(label.place, other))
            };
            // Where that is no good place either it has other rows, stands on the other side of its planet, goes back
            // over the light of its sun at the edge of the screen, or goes aside.
            if !is_free(&label) {
                let rooms = [NARROW, space.name, LEAST, i32::MAX].into_iter();
                let others = rooms.flat_map(|room| [(room, false), (room, true)]);
                let others: Vec<Label> =
                    others.map(|(room, turned)| self.planet_label(all, one, room, turned)).collect();
                let [left, _, width, _] = space.window;
                let aside = |by: i32| {
                    let moved = move |label: &Label| {
                        let [x, y, wide, high] = label.place;
                        let x = (x + by).min(left + width - 2 - wide).max(left + 2);
                        Label { rows: label.rows.clone(), place: [x, y, wide, high], ..*label }
                    };
                    others.iter().map(moved)
                };
                let all = others.iter().map(|label| Label { rows: label.rows.clone(), ..*label });
                let mut all = all.chain([0, -8, 8, -16, 16].into_iter().flat_map(aside));
                label = all.find(is_free).unwrap_or(label);
            }
            labels.push((Item::Planet(one), label));
        }
        labels
    }

    /// The names below all suns, and how each one opens.
    fn galaxy_labels(&self, space: &Space, camera: &Camera, one: usize) -> Vec<(Item, Label)> {
        let [bright, quiet] = NIGHT;
        let things: Vec<Item> = Self::things_of(one).collect();
        let count = things.len();
        let item = |i: usize| things[i];
        let is_own = |i: usize| matches!(things[i], Item::Free | Item::Week);
        let sun = |i: usize| {
            let at = match things[i] {
                Item::Free => space.frees[one],
                Item::Week => space.weeks[one],
                Item::Galaxy(galaxy) => space.sun(galaxy),
                _ => [0.; 2],
            };
            space.seen(camera, at)
        };
        let is_own_chosen = matches!(self.over, Some(Item::Free | Item::Week));
        let own_label = |i: usize, room: i32, above: bool| {
            let galaxy = story::galaxy(&galaxies()[of(gives_free())]);
            let says = match &self.free_gate {
                Some(_) => Some(word!("map.win", galaxy = galaxy)),
                None => (things[i] == Item::Week).then(|| self.week.short()),
            };
            let rows = |words: &str, room: i32, tone: Tone| {
                let (first, second) = text::broken(words, room, false);
                [Some(first), second].into_iter().flatten().map(|row| (row.to_owned(), tone)).collect()
            };
            // What it says needs two rows: its name has two only where nothing else is left.
            let (whole, room) = match room {
                NARROW => (NARROW, LEAST),
                _ if says.is_some() => (i32::MAX, room),
                _ => (room, room),
            };
            let calls = things[i] == Item::Week && self.free_gate.is_none() && self.week.is_ready();
            let tone = if calls || self.over == Some(item(i)) { bright } else { quiet };
            let name: Vec<_> = rows(own(item(i)), whole, tone);
            let says = says.map_or(Vec::new(), |says| rows(&says, room, quiet));
            let rows = [name, says].concat();
            let step = if rows.len() > 2 { ROW - 2 } else { ROW };
            let far = (space.orbit(gives_free())[1] * camera.zoom) as i32 + 8;
            Label::close(step, rows, sun(i), far.max(12), above, space.window)
        };
        let label = |i: usize, room: i32, above: bool| {
            let Item::Galaxy(galaxy) = things[i] else { return own_label(i, room, above) };
            let one = &galaxies()[galaxy];
            let won = within(galaxy).filter(|planet| self.worlds[*planet].stands >= Stands::Won).count();
            let says = match (&self.gates[galaxy], &one.after[..]) {
                (None, _) => word!("map.of-all", now = won, all = one.planets.len()),
                (_, [before]) => {
                    let title = galaxies().iter().find(|one| one.id == *before).map_or("", story::galaxy);
                    word!("map.win", galaxy = title)
                }
                (_, before) => word!("map.win-of", needs = one.needs, all = before.len()),
            };
            let tone = if galaxy == self.galaxy && !is_own_chosen { bright } else { quiet };
            let (first, second) = text::broken(&says, room, false);
            let says = [Some(first), second].into_iter().flatten().map(|says| (says.to_owned(), quiet));
            let rows = [(story::galaxy(one).to_owned(), tone)].into_iter().chain(says).collect();
            // Those of the other galaxies burn larger than their orbits are.
            let far = (space.orbit(within(galaxy).last().unwrap_or(0))[1] * camera.zoom) as i32 + 8;
            // Three rows stand closer: there is little room above the next galaxy.
            let step = if second.is_some() { ROW - 2 } else { ROW };
            Label::close(step, rows, sun(i), far.max(12), above, space.window)
        };
        let all = 0..count;
        // In a low window free play and Tuff stand close beside each other.
        let low = one == 0 && space.is_upright() && space.name > NARROW;
        let room = |i: usize| if things[i] == Item::Free && low { LEAST } else { SAYS };
        let mut labels: Vec<Label> = all.clone().map(|i| label(i, room(i), false)).collect();
        let lowest = space.window[1] + space.window[3];
        // Long words can lie on what stands beside or below: then they go aside, stand above their sun or have more rows.
        // Twice: one that has moved can be in the way of an earlier one.
        for galaxy in all.clone().chain(all.clone()) {
            let is_free = |labels: &[Label], one: &Label| {
                let suns = all.clone().filter(|other| *other != galaxy).map(sun);
                let suns = suns.map(|[x, y]| [x - 9, y - 10, 19, 21]);
                let names = labels.iter().enumerate().filter(|(other, _)| *other != galaxy);
                let mut taken = suns.chain(names.map(|(_, other)| other.place));
                let ([x, y, wide, high], [left, top, width, _]) = (one.place, space.window);
                let is_seen = y >= top - 4 && y + high <= lowest && x + wide <= left + width - 2;
                is_seen && !taken.any(|other| meets(one.place, other))
            };
            if !is_free(&labels, &labels[galaxy]) {
                let aside = |(room, above, by): (i32, bool, i32)| {
                    let mut one = label(galaxy, room, above);
                    one.place[0] = (one.place[0] + by).max(2);
                    one
                };
                let rooms = if is_own(galaxy) { &[LEAST, NARROW, SAYS][..] } else { &[SAYS, NARROW] };
                let others = rooms.iter().flat_map(|&room| {
                    [0, -6, 6, -12, 12, -18, 18]
                        .map(|by| (room, false, by))
                        .into_iter()
                        .chain([(room, true, 0)])
                });
                let others = others.chain([(SAYS, false, -24), (SAYS, false, 24)]);
                if let Some(other) = others.map(aside).find(|one| is_free(&labels, one)) {
                    labels[galaxy] = other;
                }
            }
        }
        labels.into_iter().enumerate().map(|(i, label)| (item(i), label)).collect()
    }

    /// The names beside a sun, or below all suns.
    fn labels(&self, space: &Space, camera: &Camera, plate: Option<[i32; 4]>) -> Vec<(Item, Label)> {
        match self.at {
            At::Planet(_) | At::Free | At::Week => Vec::new(),
            At::Sun(galaxy) if self.flight.is_none_or(|flight| !flight.over) => {
                self.planet_labels((space, camera, plate), galaxy)
            }
            At::Galaxy(one) => self.galaxy_labels(space, camera, one),
            _ => Vec::new(),
        }
    }

    /// The names of all galaxies that are seen on the way from one to the next: each goes with its own.
    fn labels_of_pages(&self, space: &Space, camera: &Camera) -> Vec<Label> {
        let mut all = Vec::new();
        for one in (0..space::count()).filter(|one| self.is_there(*one) && space.sees(camera, *one)) {
            let rest = space.stand(At::Galaxy(one), self.time);
            let [right, down] = [0, 1].map(|k| ((rest.at[k] - camera.at[k]) * camera.zoom).round() as i32);
            for (_, mut label) in self.galaxy_labels(space, &rest, one) {
                label.place[0] += right;
                label.place[1] += down;
                if !space.is_covered(camera, [label.place[0], label.place[1] + 8]) {
                    all.push(label);
                }
            }
        }
        all
    }

    /// Whether one is among galaxies, at rest or on the way from one to the next.
    fn is_on_page(&self, space: &Space, camera: &Camera) -> bool {
        let rest = space.stand(self.at, self.time).zoom;
        matches!(self.at, At::Galaxy(_)) && (camera.zoom / rest - 1.).abs() < 1e-6
    }

    /// A pull so far or longer leads on to the next galaxy, a shorter one back.
    fn let_go(&mut self, zones: &Zones, shared: &mut Shared) {
        let At::Galaxy(one) = self.at else { return };
        let on = if zones.upright { self.pull } else { -self.pull };
        let to = match () {
            () if on > 24. && self.is_there(one + 1) => one + 1,
            () if on < -24. && one > 0 => one - 1,
            () => one,
        };
        if to != one {
            shared.output.sounds.push(Sound::Step);
            (self.swiped, shared.swiped) = (true, true);
        }
        self.fly(At::Galaxy(to), zones);
    }

    /// The light of day around the planet that is near, `day` pixels far. `planet`: whether it is drawn itself.
    fn draw_space(&mut self, picture: &mut Picture, zones: &Zones, space: &Space, day: f64, planet: bool) {
        let camera = self.camera(space);
        let zoom = camera.zoom;
        let won = |planet: usize| self.worlds[planet].stands >= Stands::Won;
        let aside = |item: Item| {
            let shaken = self.shaken.filter(|(shaken, _)| *shaken == item);
            shaken.map_or(0, |(_, ms)| motion::shake(ms))
        };
        let sun = |galaxy: usize| Sun {
            open: self.gates[galaxy].is_none(),
            won: within(galaxy).last().is_some_and(won),
            calls: false,
            aside: aside(Item::Galaxy(galaxy)),
        };
        let own = [(Item::Free, false), (Item::Week, self.week.is_ready())].map(|(item, calls)| Sun {
            open: self.free_gate.is_none(),
            won: false,
            calls,
            aside: aside(item),
        });
        space.draw(picture, &camera, self.time, sun, own);
        self.tint(picture, space);
        let (width, height) = (zones.width, zones.height);
        let is_seen = |[x, y]: [i32; 2], far: i32| {
            (-far..width + far).contains(&x) && (-far..height + far).contains(&y)
        };
        let seen: Vec<bool> =
            (0..space::count()).map(|one| self.is_there(one) && space.sees(&camera, one)).collect();
        for planet in (0..planets().len()).filter(|planet| seen[cluster(of(*planet))]) {
            let at = space.seen(&camera, space.planet(planet, self.time));
            if space.is_covered(&camera, space.seen(&camera, space.sun(of(planet)))) {
                continue;
            }
            let radius = space.size(planet) * zoom;
            let is_near = planet == self.hand && radius > space.size(planet) + 3.;
            if is_seen(at, radius as i32 + 9) && !is_near {
                self.draw_planet(picture, planet, at, radius);
            }
        }
        let radius = space.size_free() * zoom;
        let at = space.seen(&camera, space.belt(0, self.time));
        if self.free_gate.is_none() && radius > space::SMALL && is_seen(at, radius as i32) {
            self.near.draw(picture, planets().len(), at, radius, zones);
        }
        let week = space.seen(&camera, space.weekly(self.time));
        let is_week = self.at == At::Week;
        let radius = space.size(self.hand) * zoom;
        let at = space.seen(&camera, space.planet(self.hand, self.time));
        if day > 0. {
            let (at, planet) = if is_week { (week, WEEK) } else { (at, self.hand) };
            space::disc(picture, at, day, self.near.sky(planet));
        }
        let wide = space.size_free() * zoom;
        if self.free_gate.is_none()
            && (planet || !is_week)
            && wide > space::SMALL
            && is_seen(week, 2 * wide as i32)
        {
            self.near.draw(picture, WEEK, week, wide, zones);
        }
        // Out of sight it would still give the picture its colours.
        if planet && radius > space.size(self.hand) + 3. && is_seen(at, 2 * radius as i32) {
            if self.is_open(self.hand) {
                self.near.draw(picture, self.hand, at, radius, zones);
            } else {
                self.draw_planet(picture, self.hand, at, radius);
            }
        }
    }

    /// An open galaxy has the colours of its planets.
    fn tint(&self, picture: &mut Picture, space: &Space) {
        let camera = self.camera(space);
        let galaxy = space.opened(&camera);
        // Near it has its own: in some systems each planet is another one.
        let near = space.size(self.hand) * camera.zoom > space.size(self.hand) + 3.;
        let own = Some(self.hand).filter(|hand| near && galaxy == Some(of(*hand)) && self.at != At::Week);
        let planet = own.or_else(|| galaxy.and_then(|galaxy| within(galaxy).next()));
        if let Some(planet) = planet {
            picture.palette = self.worlds[planet].scenery.home.style().palette;
        }
    }

    fn draw_planet(&mut self, picture: &mut Picture, planet: usize, at: [i32; 2], radius: f64) {
        let tone = if self.is_open(planet) { picture.quiet(Tone::Night) } else { Tone::Shade };
        if radius < 2.5 {
            let won = self.worlds[planet].stands >= Stands::Won;
            return picture.fill(at[0], at[1], 2, 2, if won { Tone::Snow } else { Tone::Glacier });
        }
        space::disc(picture, at, radius + 2., Tone::Night);
        let last = is_final(self.worlds[planet].level);
        ball::draw(picture, self.ball(planet, radius.round() as i32), at);
        space::circle(picture, at, [radius.round() + 1.; 2], tone, false);
        if last {
            // The final one has a ring of its own.
            space::circle(picture, at, [radius.round() + 6.; 2], tone, false);
        }
    }

    /// Four corners around what the main key leads to.
    fn draw_corners(&self, picture: &mut Picture, space: &Space, camera: &Camera) {
        let Some(planet) = self.mark() else { return };
        let [x, y] = space.seen(camera, space.planet(planet, self.time));
        let far = space.size(planet) as i32 + if is_final(self.worlds[planet].level) { 8 } else { 5 };
        for (right, down) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            let (x, y) = (x + right * far, y + down * far);
            picture.fill(x.min(x - right * 4), y, 5, 1, Tone::Snow);
            picture.fill(x, y.min(y - down * 4), 1, 5, Tone::Snow);
        }
    }

    /// On the night around the planet that is near: its name, its coins, its best score and what waits there.
    fn draw_name(&self, picture: &mut Picture, zones: &Zones) {
        let world = &self.worlds[self.hand];
        let Plan { column, room, name: y, text, .. } = Plan::of(zones);
        let quiet = picture.quiet(Tone::Night);
        let mut row = |words: &str, y: i32, big: bool, tone: Tone| {
            let wide = text::width(words, big);
            picture.fill(column - wide / 2 - 2, y - 2, wide + 4, if big { 24 } else { 14 }, Tone::Night);
            text::centred(picture, words, column, y, big, tone);
        };
        if self.at == At::Week {
            let name = word!("week.name");
            let big = text::width(name, true) <= room;
            let (first, more) = self.week.words();
            // Lying there is room beside, not below.
            let more =
                if zones.upright { more.to_vec() } else { vec![words::sentences([&more[0], &more[1]])] };
            let split = |words: &str| -> Vec<String> {
                text::split(words, room, false).into_iter().map(String::from).collect()
            };
            let first = split(&first).into_iter().map(|words| (words, Tone::Snow));
            let more = more
                .iter()
                .filter(|words| !words.is_empty())
                .flat_map(|words| split(words))
                .map(|words| (words, quiet));
            let rows: Vec<_> = first.chain(more).collect();
            // Lying long words need more rows than there are: then all of it stands higher.
            let from = text - ROW - 1;
            let up = (from + rows.len() as i32 * ROW - (zones.height - 4)).max(0);
            row(name, y - up + if big { 0 } else { 5 }, big, Tone::Snow);
            for (i, (words, tone)) in rows.into_iter().enumerate() {
                row(&words, from - up + i as i32 * ROW, false, tone);
            }
            return;
        }
        let name = story::planet(world.level.id);
        let big = text::width(name, true) <= room;
        let closed = world.stands == Stands::Closed;
        // The plate that says how it opens lies right below.
        let up = match self.plate(zones).filter(|_| closed && zones.upright) {
            Some([.., high]) => 4 + self.risen(zones, high),
            None => 0,
        };
        row(name, y - up + if big { 0 } else { 5 }, big, Tone::Snow);
        if closed {
            return;
        }
        for (i, words) in text::split(&world.words, room, false).into_iter().enumerate() {
            row(words, text + i as i32 * ROW, false, quiet);
        }
        let score = world.score.map(|score| score.to_string());
        let (coin, coins) = (zones.sign("coin"), world.level.coins as i32 + 1);
        let step = coin.width + 2;
        let wide = coins * step - 2 + score.as_ref().map_or(0, |score| 5 + text::width(score, false));
        let (left, y) = (column - wide / 2, y + 24);
        picture.fill(left - 2, y - 1, wide + 4, coin.height + 2, Tone::Night);
        for i in 0..coins {
            // The last one is that of hard.
            let given = world.stands >= if i + 1 == coins { Stands::Hard } else { Stands::Won };
            let sign = zones.sign(if given { "coin" } else { "coin-none" });
            let ink = (!given).then_some(quiet);
            sign.draw(picture, left + i * step, y, Paint { ink, ..Paint::default() });
        }
        if let Some(score) = score {
            text::line(picture, &score, left + coins * step + 3, y + coin.height / 2 - 4, false, Tone::Snow);
        }
    }

    /// A name, and what there is to say of it.
    fn about(&self) -> [String; 2] {
        if let Some(told) = &self.told {
            return told.clone();
        }
        let won = |planets: &mut dyn Iterator<Item = usize>| {
            planets.filter(|planet| self.worlds[*planet].stands >= Stands::Won).count()
        };
        match self.at {
            At::Galaxy(_) | At::Free => {
                let one = cluster(self.galaxy);
                let (won, all) = self.count(one);
                let yours = format!("{won} of {all} planets are yours.");
                let words = match one {
                    SKY.. => format!("Open sky {}. {yours}", one - SKY + 1),
                    _ if one > 0 || self.is_there(1) => format!("{yours} Swipe to other galaxies."),
                    _ => format!("{yours} Tap a solar system."),
                };
                [called(one).into(), words]
            }
            At::Week => {
                let (first, more) = self.week.words();
                [first, words::sentences([&more[0], &more[1]])]
            }
            At::Sun(galaxy) => {
                let one = &galaxies()[galaxy];
                let (won, all) = (won(&mut within(galaxy)), one.planets.len());
                [story::galaxy(one).into(), word!("map.tap-planet", won = won, all = all)]
            }
            At::Planet(planet) => {
                let world = &self.worlds[planet];
                [if self.is_open(planet) { "" } else { word!("map.closed") }.into(), world.words.clone()]
            }
        }
    }

    /// One dot for each galaxy there is, as on the home screen of a phone, and an arrow where the way leads off the screen.
    fn draw_pages(&self, picture: &mut Picture, zones: &Zones, space: &Space) {
        /// So many dots at most: the others lie farther on.
        const MOST: usize = 9;
        let At::Galaxy(here) = self.at else { return };
        let count = (0..space::count()).take_while(|one| self.is_there(*one)).count();
        let Some([x, y, wide, high]) = self.plate(zones).filter(|_| count > 1) else { return };
        let first = here.saturating_sub(MOST / 2).min(count.saturating_sub(MOST));
        let dots = first..count.min(first + MOST);
        let long = (dots.len() as i32 - 1) * 12;
        for (i, one) in dots.enumerate() {
            let far = i as i32 * 12;
            // Upright they stand at the right edge, the first one lowest: as the galaxies lie.
            let spot = if zones.upright {
                [zones.width - 7, space.window[1] + (space.window[3] + long) / 2 - far]
            } else {
                [x + wide / 2 - long / 2 + far, y + high + 11]
            };
            if one == here {
                space::disc(picture, spot, 3., Tone::Snow);
            } else {
                space::disc(picture, spot, 2., Tone::Glacier);
            }
        }
        if self.pull != 0. || self.flight.is_some() {
            // On the way the line runs on without them.
            return;
        }
        let goes = (self.time * 2.5) as i32 % 4;
        let end = {
            let k = usize::from(zones.upright);
            space.window[k] + space.window[k + 2]
        };
        let mut doors = Vec::new();
        if here > 0 {
            let along = if zones.upright { end - 8 } else { 8 };
            let mut spot = space.way_at(here, here, along);
            spot[usize::from(zones.upright)] = if zones.upright { end } else { 0 };
            doors.push((spot, 1));
        }
        if here + 1 < count {
            let mut spot = space.way_at(here, here + 1, if zones.upright { zones.top + 12 } else { end - 8 });
            if zones.upright {
                // Between the coins and the pause, or below them where the way runs there.
                let [coins, pause] = corners(zones, self.coins);
                let is_free = spot[0] > coins[0] + coins[2] + 8 && spot[0] < pause[0] - 8;
                if !is_free {
                    spot = space.way_at(here, here + 1, zones.top + 38);
                }
                spot[1] = zones.top + if is_free { 4 } else { 30 };
            } else {
                spot[0] = end;
            }
            doors.push((spot, -1));
        }
        for (spot, inwards) in doors {
            // Its tip lies near the edge, and it steps towards it.
            let step = if zones.upright { -inwards } else { inwards };
            let (k, mut tip) = (usize::from(zones.upright), spot);
            tip[k] += step * (6 - goes);
            let turned = |along: i32, aside: i32| {
                let mut at = tip;
                at[k] += step * along;
                at[1 - k] += aside;
                at
            };
            for (along, aside) in (-1..9).flat_map(|along| (-7..8).map(move |aside| (along, aside))) {
                let [x, y] = turned(along, aside);
                let is_arrow = (0..6).contains(&aside.abs()) && (0..2).contains(&(along - aside.abs()));
                picture.set(x, y, if is_arrow { Tone::Snow } else { Tone::Night });
            }
        }
    }

    fn draw_about(&self, picture: &mut Picture, zones: &Zones) {
        if let Some(place) = self.plate(zones) {
            let [name, words] = self.about();
            Told { name: &name, words: &words, ..Told::default() }.draw(picture, place);
        }
        if let Some((gift, place)) = self.thing(zones) {
            self.draw_thing(picture, zones, &gift, place);
        }
    }

    /// The thing itself looks out of a hexagon, beside it its name and what it does.
    fn draw_thing(&self, picture: &mut Picture, zones: &Zones, gift: &Gift, place: [i32; 4]) {
        let [x, y, wide, _] = place;
        let has = self.worlds[self.hand].stands >= Stands::Won;
        plate::bare(picture, place);
        looks_out(picture, [x + 38, y + 38], gift.stands, if has { Tone::Glacier } else { Tone::Shade });
        let left = x + if zones.upright { ASIDE } else { ASIDE - 4 };
        let whose = if has { word!("map.you-have") } else { word!("map.you-get") };
        // Lying the page sign stands beside the first row.
        let room = x + wide - 28 - left;
        let below = text::words(picture, whose, left, y + FREE, room, Tone::Shade);
        let room = x + wide - FREE - left;
        text::words(picture, gift.name, left, y + FREE + below * ROW, room, Tone::Night);
        let (from, row) = if zones.upright { (left, y + FREE + 2 * ROW) } else { (x + FREE, y + ASIDE) };
        text::words(picture, gift.line, from, row, x + wide - FREE - from, Tone::Shade);
        if self.page().is_some() {
            let held = self.finger.as_ref().is_some_and(|(_, held, _)| *held == Some(Item::Thing));
            let lit = held || self.over == Some(Item::Thing);
            let [face, ink] =
                if lit { [picture.quiet(Tone::Night), Tone::Night] } else { [Tone::Shade, Tone::Snow] };
            let (x, y, sign) = (x + wide - 16, y + 16, sprite(Sheet::Signs, "guide"));
            shape::hexagon(picture, [x, y], 10, [face, Tone::Night]);
            let paint = Paint { ink: Some(ink), ..Paint::default() };
            sign.draw(picture, x - sign.width / 2, y - sign.height / 2, paint);
        }
    }

    fn draw_keys(&self, picture: &mut Picture, zones: &Zones) {
        let (keys, seats) = (self.keys(), self.seats(zones));
        let count = keys.len();
        let now = self.time * 1000.;
        for (i, (item, sign, word, seat)) in keys.into_iter().enumerate() {
            let pressed =
                self.finger.as_ref().is_some_and(|(finger, held, _)| !finger.drags && *held == Some(item));
            let touch = match () {
                () if pressed => key::Touch::Pressed,
                () if self.over == Some(item) => key::Touch::Over,
                () => key::Touch::None,
            };
            let is_main = seat == STAR;
            let state = match () {
                () if is_main => key::State::Next,
                () if !self.is_on(item) => key::State::Dear,
                () => key::State::Ready,
            };
            let form = if is_main { key::Form::Star } else { key::Form::Beside };
            // The names of galaxies have two rows there.
            let room = if matches!(item, Item::Page(_)) && zones.upright { 50 } else { key::ALONE };
            let key = key::Key { sign, word, room, form, state, touch, ms: now, ..Default::default() };
            let ms = self.flaps.ms(count - 1 - i, now);
            key.appear(picture, seats[seat], ms);
        }
    }

    fn draw(&mut self, picture: &mut Picture, shared: &Shared, zones: &Zones, space: &Space) {
        if self.pause.is_open() {
            let is_low = self.pause.roof(zones).is_some_and(|roof| roof - zones.top < LOW);
            if is_low || self.pause.covers(zones) {
                space::draw_stars(picture, &Camera { at: [0.; 2], zoom: 1. }, self.time);
                self.tint(picture, space);
            } else {
                self.draw_space(picture, zones, space, 0., true);
            }
            return self.pause.draw(picture, shared, zones);
        }
        let dusk = self.dusk.map_or(0., |ms| 1. - (ms / DUSK).min(1.));
        self.draw_space(picture, zones, space, dusk * dusk * edge(zones), true);
        // On a flight names stand only where all suns are seen: nearer they would lie over each other.
        let camera = self.camera(space);
        let on_page = self.is_on_page(space, &camera);
        if on_page {
            self.labels_of_pages(space, &camera).iter().for_each(|label| label.draw(picture));
        } else if self.flight.is_none() {
            self.draw_corners(picture, space, &camera);
            for (_, label) in self.labels(space, &camera, self.plate(zones)) {
                label.draw(picture);
            }
        }
        if (self.flight.is_none() || on_page) && self.dusk.is_none() && self.at != At::Free {
            if self.is_near() {
                self.draw_name(picture, zones);
            }
            self.draw_about(picture, zones);
        }
        if on_page && self.dusk.is_none() {
            self.draw_pages(picture, zones, space);
        }
        if self.dusk.is_none() {
            draw_head(picture, zones, self.coins);
        }
        self.draw_keys(picture, zones);
    }

    /// Day comes from the planet that is near, and it goes to where the match has it. Gives where it leads in the end.
    fn leave(&mut self, ms: f64, picture: &mut Picture, zones: &Zones, space: &Space) -> Option<Go> {
        let mut leaves = self.leaves.take()?;
        leaves.ms += ms;
        let (ms, go) = (leaves.ms, leaves.go);
        self.draw_space(picture, zones, space, eased(ms) * edge(zones), false);
        let [east, north] = self.near.turned.map(|far| far * (1. - eased(ms)));
        leaves.stage.aside(east, 0.);
        leaves.stage.tilt(north);
        nearer(&mut leaves.stage, picture, zones, self.rests(zones), ms);
        self.leaves = Some(leaves);
        (ms >= NEARER).then_some(go)
    }

    /// One planet more is painted for the first time: the one that is needed now, else one of this galaxy.
    fn prepare(&mut self, zones: &Zones, space: &Space) -> bool {
        let free = planets().len();
        if matches!(self.at, At::Galaxy(_) | At::Free) && self.free_gate.is_none() && !self.near.knows(free) {
            self.near.prepare(free, self.free.planet(), space.lands.1, zones);
            return true;
        }
        if matches!(self.at, At::Galaxy(_) | At::Week) && self.free_gate.is_none() && !self.near.knows(WEEK) {
            self.near.prepare(WEEK, self.stage_week(), space.grand, zones);
            return true;
        }
        let now = (self.flight.is_some() || matches!(self.at, At::Planet(_))).then_some(self.hand);
        let new = |planet: &usize| self.is_open(*planet) && !self.near.knows(*planet);
        let Some(planet) = now.into_iter().chain(self.mark()).chain(within(self.galaxy)).find(new) else {
            return false;
        };
        self.near.prepare(planet, stage(&self.worlds[planet]), space.grand, zones);
        true
    }

    fn name(&self, item: Item) -> String {
        let named = |item: Item| {
            self.keys().iter().find(|(key, ..)| *key == item).map(|(_, _, word, _)| word.to_string())
        };
        match item {
            Item::Planet(planet) => {
                let world = &self.worlds[planet];
                let stands = match world.stands {
                    Stands::Closed => word!("said.closed"),
                    Stands::Open => word!("said.open"),
                    Stands::Won => word!("said.won"),
                    Stands::Hard => word!("said.won-hard"),
                };
                let gives = world.level.gives.as_deref().and_then(gift);
                let gives = gives.map_or(String::new(), |gift| word!("said.gives", gift = gift.name));
                let last = if is_final(world.level) { word!("said.final") } else { "" };
                words::commas(&[story::planet(world.level.id), last, stands, &gives])
            }
            Item::Galaxy(galaxy) => {
                let stands =
                    if self.gates[galaxy].is_none() { word!("said.open") } else { word!("said.closed") };
                words::commas(&[story::galaxy(&galaxies()[galaxy]), stands])
            }
            Item::Free | Item::Week => {
                let is_open = self.free_gate.is_none();
                let stands = if is_open { word!("said.open") } else { word!("said.closed") };
                let short = (is_open && item == Item::Week).then(|| self.week.short());
                words::commas(&[own(item), stands, short.as_deref().unwrap_or_default()])
            }
            Item::Thing => word!("key.guide").into(),
            Item::Coins => {
                words::commas(&[word!("said.coins", now = self.coins).as_str(), word!("key.store")])
            }
            Item::Pause => word!("said.pause").into(),
            Item::Page(one) => called(one).into(),
            _ => named(item).unwrap_or_default(),
        }
    }
}

/// What lies in space, and is no key.
fn is_thing(item: &Item) -> bool {
    matches!(item, Item::Galaxy(_) | Item::Planet(_) | Item::Free | Item::Week)
}

/// The place of the weekly planet in [`Near`], behind those of the map and that of free play.
const WEEK: usize = usize::MAX;

/// The name of a sun that is no galaxy.
fn own(item: Item) -> &'static str {
    if item == Item::Week { word!("week.name") } else { word!("key.free") }
}

/// The planet as it stands on the map.
fn stage(world: &World) -> Stage {
    Stage::of(&world.state, world.scenery)
}

/// Pixels from corner to corner: so far day reaches at most.
fn edge(zones: &Zones) -> f64 {
    f64::from(zones.width).hypot(zones.height.into())
}

/// Whether this planet ends the story of its galaxy.
fn is_final(level: &Level) -> bool {
    galaxies().iter().any(|galaxy| galaxy.last() == level.id)
}

/// The coins that can be spent, and the pause sign.
pub(crate) fn draw_head(picture: &mut Picture, zones: &Zones, coins: u32) {
    let coin = zones.sign("coin");
    let words = coins.to_string();
    let [x, y, wide, high] = purse(zones, coins);
    picture.fill(x - 2, y - 2, wide + 6, high + 4, Tone::Night);
    coin.draw(picture, x, y, Paint::default());
    text::line(picture, &words, x + coin.width + 6, y + high / 2 - 5, false, Tone::Snow);
    let ([x, y], sign) = (pause(zones), zones.sign("pause"));
    picture.fill(x - 2, y - 2, sign.width + 4, sign.height + 4, Tone::Night);
    sign.draw(picture, x, y, Paint { ink: Some(Tone::Snow), ..Paint::default() });
}

/// Where a finger hits the coins, and the pause sign.
pub(crate) fn corners(zones: &Zones, coins: u32) -> [[i32; 4]; 2] {
    let ([x, y], sign) = (pause(zones), zones.sign("pause"));
    [purse(zones, coins), [x, y, sign.width, sign.height]].map(|place| column::finger(place, zones.points))
}

/// The coin and its number.
fn purse(zones: &Zones, coins: u32) -> [i32; 4] {
    let coin = zones.sign("coin");
    [8, zones.top + 5, coin.width + 6 + text::width(&coins.to_string(), false), coin.height]
}

/// The upper left corner of the pause sign.
fn pause(zones: &Zones) -> [i32; 2] {
    [zones.width - 10 - zones.sign("pause").width, zones.top + 7]
}

fn sprite(sheet: Sheet, name: &str) -> &'static Sprite {
    sheet.sprite(name).expect("the file has this sprite")
}

/// Draws a thing on a hexagon. Above its middle it may stand out, below it ends with the hexagon.
fn looks_out(picture: &mut Picture, [x, y]: [i32; 2], thing: &Sprite, face: Tone) {
    let size = 2 * LOOKS;
    let mut inside = Picture::new(size as usize, size as usize, Tone::Night);
    shape::hexagon(&mut inside, [LOOKS; 2], LOOKS, [Tone::Snow, Tone::Night]);
    shape::hexagon(picture, [x, y], LOOKS, [face, Tone::Night]);
    let before = picture.clone();
    thing.draw(picture, x - thing.width / 2, y + 20 - thing.height, Paint::default());
    for (right, down) in (LOOKS..size).flat_map(|down| (0..size).map(move |right| (right, down))) {
        if inside.at(right, down) == Some(Tone::Night) {
            let (x, y) = (x - LOOKS + right, y - LOOKS + down);
            if let Some(tone) = before.at(x, y) {
                picture.set(x, y, tone);
            }
        }
    }
}

impl Place for Map {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        let zones = Zones::new(&shared.screen);
        if self.pause.is_open() {
            if let Paused::Go(go) = self.pause.input(shared, input) {
                self.go = Some(go);
            }
            return;
        }
        if self.leaves.is_some() {
            return;
        }
        match input {
            Input::Press { id, x, y } if self.finger.is_none() => {
                let from = zones.pixel(x, y);
                let flies = self.flight.take().is_some();
                let held = self.under(&zones, from);
                // A touch ends the flight. Only a key is meant already.
                let held = held.filter(|item| !flies || !is_thing(item));
                self.over = None;
                self.near.held = held.is_none() && self.is_near();
                self.finger = Some((Finger { id, from, drags: false }, held, from));
            }
            Input::Move { id, x, y } => {
                let there = (0..space::count()).take_while(|one| self.is_there(*one)).count();
                if let Some((finger, _, last)) = self.finger.as_mut().filter(|(finger, ..)| finger.id == id) {
                    let (x, y) = zones.pixel(x, y);
                    finger.go((x, y), &zones);
                    if self.near.held {
                        self.near.pull(x - last.0, y - last.1);
                    }
                    if let (At::Galaxy(one), true) = (self.at, finger.drags) {
                        let far = if zones.upright { y - finger.from.1 } else { x - finger.from.0 };
                        let on = if zones.upright { far > 0 } else { far < 0 };
                        let leads = if on { there > one + 1 } else { one > 0 };
                        // Where nothing comes it gives way only a little.
                        self.pull = f64::from(far) * if leads { 1. } else { 0.25 };
                        shared.stale = true;
                    }
                    *last = (x, y);
                }
            }
            Input::Release { id, .. } | Input::Cancel { id } => {
                let Some((finger, held, _)) = self.finger.take_if(|(finger, ..)| finger.id == id) else {
                    return;
                };
                self.near.held = false;
                if self.pull != 0. {
                    self.let_go(&zones, shared);
                }
                if let Some(item) = held.filter(|_| !finger.drags && matches!(input, Input::Release { .. })) {
                    self.tap(item, &zones, shared);
                }
            }
            Input::Hover { x, y } => {
                let item = self.under(&zones, zones.pixel(x, y));
                self.over = item.filter(|item| !is_thing(item));
            }
            Input::Wheel { notches, .. } if self.flight.is_none() => {
                let item = if notches > 0. { Item::In } else { Item::Out };
                if self.items().contains(&item) {
                    self.tap(item, &zones, shared);
                }
            }
            Input::Key(key) => self.key(key, &zones, shared),
            _ => {}
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        shared.save.opened.clear();
        shared.end_week();
        self.renew(shared);
        self.tell(shared);
        let (zones, still) = (Zones::new(&shared.screen), shared.still);
        self.pause.know(shared);
        let (space, ms) = (self.space(&zones), seconds * 1000.);
        if self.leaves.is_some() {
            let ms = if still { NEARER } else { ms };
            let go = self.leave(ms, picture, &zones, &space);
            return Frame { fresh: true, next: Some(0.), go };
        }
        if self.pause.is_open() {
            let moves = self.pause.step(seconds, still);
            if shared.stale || moves {
                self.draw(picture, shared, &zones, &space);
            }
            let fresh = shared.stale || moves;
            return Frame { fresh, next: self.pause.next(still), go: self.go.take() };
        }
        let moves = self.step(ms, still, &space);
        let now = self.time * 1000.;
        let keys: Vec<_> = self.keys().iter().rev().map(|(item, ..)| (*item, self.meant(*item))).collect();
        let flapped = self.flaps.moves(now);
        self.flaps.turn(now, still, keys);
        let moves = moves || flapped || self.flaps.moves(now);
        let busy = self.flight.is_some() || self.dusk.is_some();
        let needed = self.flight.is_some() || self.is_near();
        let painted = (needed || !busy) && self.prepare(&zones, &space);
        let fresh = shared.stale || moves || !still && self.rest <= 0.;
        if fresh {
            self.draw(picture, shared, &zones, &space);
            self.rest = 1. / BEATS[usize::from(self.is_near())];
        }
        let next = match () {
            () if moves || painted => Some(0.),
            () => (!still).then_some(self.rest.max(0.001)),
        };
        let lands = (self.at == At::Free && self.flight.is_none()).then_some(Go::Free);
        Frame { fresh, next, go: self.go.take().or(lands) }
    }

    fn reword(&mut self, shared: &Shared, _again: bool) {
        let Map { worlds, gates, free_gate, .. } = Map::new(shared);
        (self.worlds, self.gates, self.free_gate, self.told) = (worlds, gates, free_gate, None);
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let zones = Zones::new(&shared.screen);
        if self.pause.is_open() {
            return self.pause.controls(&zones);
        }
        let control =
            |item| Control { name: self.name(item), place: self.place(item, &zones), on: self.is_on(item) };
        self.spoken().into_iter().map(control).collect()
    }

    fn press(&mut self, shared: &mut Shared, control: usize) {
        if self.pause.is_open() {
            return crate::place::touch(self, shared, control);
        }
        // Not by its place: the planets go on.
        let item = self.spoken().get(control).copied();
        if let Some(item) = item.filter(|_| self.leaves.is_none()) {
            self.tap(item, &Zones::new(&shared.screen), shared);
        }
    }

    fn said(&self, _shared: &Shared) -> Vec<String> {
        if self.pause.is_open() {
            return self.pause.said();
        }
        let thing = match self.at {
            At::Galaxy(_) => Item::Galaxy(self.galaxy),
            At::Free => Item::Free,
            At::Week => Item::Week,
            At::Planet(planet) => Item::Planet(planet),
            At::Sun(_) => self.mark().map_or(Item::Out, Item::Planet),
        };
        let [name, words] = self.about();
        let words = match (self.at, self.mark()) {
            (At::Planet(_), _) => vec![words::whole(&words)],
            (_, Some(planet)) => vec![words::whole(&self.worlds[planet].words), name, words],
            _ => vec![name, words],
        };
        let planet = if let Item::Planet(planet) = thing { self.worlds[planet].score } else { None };
        let score = planet.map(|score| word!("said.points", score = score));
        [self.name(self.over.unwrap_or(thing))].into_iter().chain(words).chain(score).collect()
    }
}

/// A game in which so many planets are won, the first of them hard too.
pub(crate) fn shown(won: usize, hard: usize) -> Shared {
    let mut shared = Shared::new(None);
    let save = &mut shared.save;
    for (i, planet) in planets()[..won].iter().enumerate() {
        save.won.insert(planet.id, end(planet));
        save.best.insert(planet.id, 72 + 7 * i as u32 % 28);
        if i < hard {
            save.hard.insert(planet.id, 90);
        }
    }
    shared
}

/// An end as a player leaves it: two thirds of the land are red, what lies nearest to his base first.
fn end(level: &Level) -> State {
    let mut state = level.first.clone();
    let base = |tile: &Tile| tile.cover == Cover::Base;
    let mut own: Vec<TileId> =
        (0..state.tiles.len()).filter(|at| state.tiles[*at].side == Some(PLAYER)).collect();
    let land = state.tiles.iter().filter(|tile| tile.land).count();
    let mut next = 0;
    while next < own.len() && own.len() * 3 < land * 2 {
        for &at in neighbours(state.n, own[next]) {
            if state.tiles[at].land && !base(&state.tiles[at]) && !own.contains(&at) {
                own.push(at);
            }
        }
        next += 1;
    }
    for at in own {
        state.tiles[at].side = Some(PLAYER);
    }
    for at in 0..state.tiles.len() {
        // The rivals took what is left beside them.
        let beside = neighbours(state.n, at).iter().find_map(|to| state.tiles[*to].side);
        let free = state.tiles[at].land && state.tiles[at].side.is_none();
        state.tiles[at].side = state.tiles[at].side.or(beside.filter(|side| free && *side != PLAYER));
    }
    state
}

/// Two galaxies are won, and one planet each of the next two.
fn some() -> Shared {
    let mut shared = shown(11, 2);
    for id in [39, 50] {
        shared.save.best.remove(&id);
        shared.save.won.remove(&id);
    }
    shared
}

/// Three galaxies are won, and red wears what he bought of two races.
pub(crate) fn bought() -> Shared {
    let mut shared = shown(11, 11);
    for name in ["saucer-units", "keep-buildings"] {
        let ware = WARES.iter().find(|ware| ware.name == name).expect("it is for sale");
        shared.save.bought.insert(ware.name.into(), ware.price);
        shared.save.choose(ware.skin);
    }
    shared
}

/// Nothing comes up any more.
fn rests(at: At, shared: Shared) -> Box<dyn Place> {
    changed(at, shared, |map| map)
}

fn changed(at: At, shared: Shared, change: impl FnOnce(Map) -> Map) -> Box<dyn Place> {
    let map = change(Map::new(&shared));
    let (galaxy, hand) = match at {
        At::Galaxy(one) => (map.meant_in(one), map.hand),
        At::Free | At::Week => (map.galaxy, map.hand),
        At::Sun(galaxy) => (galaxy, map.hand),
        At::Planet(planet) => (of(planet), planet),
    };
    let map = Map { at, galaxy, hand, flight: None, dusk: None, ..map };
    settings::with(Box::new(map), move |save| *save = shared.save)
}

/// The planet that gives this, before it is won or after.
fn gives(word: &str, won: bool) -> Box<dyn Place> {
    let planet = planets().iter().position(|planet| planet.gives.as_deref() == Some(word));
    let planet = planet.expect("a planet gives it");
    rests(At::Planet(planet), shown(planet + usize::from(won), 0))
}

/// The pause on a device that keeps achievements.
fn feats(service: Service, player: Player, switched: Option<bool>) -> Box<dyn Place> {
    let mut shared = some();
    shared.save.settings.service = switched;
    let paused = changed(At::Sun(1), shared, |map| Map { pause: Pause::rests(true), ..map });
    settings::on(service, player, paused)
}

/// The weekly planet, on a device that keeps leaderboards.
fn weeks(at: At, service: Service, change: fn(&mut Save)) -> Box<dyn Place> {
    let mut shared = some();
    shared.now = week::SHOWN;
    shared.save.settings.service = Some(true);
    change(&mut shared.save);
    let place = changed(at, shared, |map| map);
    settings::on(service, Player::Own, settings::once(place, |shared| shared.now = week::SHOWN))
}

/// The best try of the week so far.
fn best(save: &mut Save) {
    save.weeks.insert(week::week(week::SHOWN), 118);
}

fn used(save: &mut Save) {
    best(save);
    save.days.insert(week::day(week::SHOWN));
}

/// A try of yesterday.
fn open(save: &mut Save) {
    best(save);
    save.begin_try(week::SHOWN - 86_400.);
}

/// How far a player of the sketch is: the systems that are won, and planets of the next one.
fn sketch(won: usize, more: usize) -> Shared {
    let mut shared = Shared::new(None);
    shared.now = week::SHOWN;
    while rules::galaxies().len() <= won.max(SYSTEMS) {
        rules::grow();
    }
    let mut ids: Vec<usize> = (0..won).flat_map(within).collect();
    ids.extend(within(won).take(more));
    shared.last = ids.last().map(|last| planets()[*last].id);
    for i in ids {
        let (planet, save) = (&planets()[i], &mut shared.save);
        save.won.insert(planet.id, end(planet));
        save.best.insert(planet.id, 72 + 7 * i as u32 % 28);
        if i % 5 < 2 || won == SYSTEMS && i % 3 == 0 {
            save.hard.insert(planet.id, 90);
        }
    }
    shared.save.reach();
    shared
}

/// `new`, `one`, `three` or `all`.
pub(crate) fn sketched(name: &str) -> Shared {
    match name {
        "new" => sketch(0, 0),
        "one" => sketch(6, 0),
        "three" => sketch(14, 2),
        // Three galaxies of the open sky are won.
        "sky" => sketch(SYSTEMS + 3 * EACH + 1, 2),
        _ => sketch(SYSTEMS, 0),
    }
}

/// A screen of the sketch in one of these states: `title`, `map`, `comes`, `first`, `system`, `planet`.
pub(crate) fn sketched_at(state: &str, place: &str) -> Box<dyn Place> {
    let shared = sketched(state);
    if place == "title" {
        let title = crate::title::Title::new(&shared);
        return settings::once(Box::new(title), move |all| {
            (all.save, all.now, all.last) = (shared.save, shared.now, shared.last);
        });
    }
    let next = next(&shared);
    let at = match place {
        "system" => At::Sun(of(next)),
        "planet" => At::Planet(next),
        "first" => At::Galaxy(0),
        _ => At::Galaxy(cluster(of(next))),
    };
    let map = Map::new(&shared);
    let galaxy = match at {
        At::Galaxy(one) => map.meant_in(one),
        At::Sun(galaxy) => galaxy,
        At::Planet(planet) => of(planet),
        _ => map.galaxy,
    };
    let hand = if let At::Planet(planet) = at { planet } else { map.hand };
    let map = Map { at, galaxy, hand, flight: None, dusk: None, ..map };
    let map = Map { pull: if place == "pull" { -130. } else { 0. }, ..map };
    let map = if place == "comes" { map.comes(&Zones::new(&shared.screen)) } else { map };
    settings::once(Box::new(map), move |all| {
        (all.save, all.now, all.last) = (shared.save, shared.now, shared.last);
    })
}

pub(crate) const SCENES: &[Scene] = &[
    ("week", || weeks(At::Week, Service::GameCenter, best)),
    ("week-new", || weeks(At::Week, Service::GameCenter, |_| {})),
    ("week-used", || weeks(At::Week, Service::GameCenter, used)),
    ("week-open", || weeks(At::Week, Service::GameCenter, open)),
    ("week-android", || weeks(At::Week, Service::PlayGames, best)),
    ("week-last", || {
        weeks(At::Week, Service::GameCenter, |save| save.weeks.extend([(week::week(week::SHOWN) - 1, 104)]))
    }),
    ("week-map", || weeks(At::Galaxy(0), Service::GameCenter, best)),
    ("week-map-used", || weeks(At::Galaxy(0), Service::GameCenter, used)),
    ("week-closed", || {
        changed(At::Galaxy(0), shown(6, 1), |map| {
            let told = map.free_gate.clone().map(|gate| [word!("week.name").into(), gate]);
            Map { over: Some(Item::Week), told, ..map }
        })
    }),
    ("map", || rests(At::Sun(1), some())),
    ("map-first", || rests(At::Sun(0), shown(0, 0))),
    ("map-bought", || rests(At::Planet(4), bought())),
    ("map-closed", || rests(At::Planet(18), shown(3, 1))),
    ("map-all", || rests(At::Sun(5), shown(planets().len(), 12))),
    ("map-galena", || rests(At::Sun(2), some())),
    ("map-tower", || gives("tower", false)),
    ("map-high-tower", || gives("high", true)),
    ("map-flint", || rests(At::Sun(4), some())),
    ("space-sun", || rests(At::Sun(3), some())),
    ("space-planet", || rests(At::Planet(8), some())),
    ("pause-map", || changed(At::Sun(1), some(), |map| Map { pause: Pause::rests(true), ..map })),
    ("feats", || feats(Service::GameCenter, Player::Own, Some(true))),
    ("feats-first", || feats(Service::GameCenter, Player::Nobody, None)),
    ("feats-other", || feats(Service::GameCenter, Player::Other, Some(true))),
    ("feats-android", || feats(Service::PlayGames, Player::Own, Some(true))),
    ("feats-android-first", || feats(Service::PlayGames, Player::Nobody, None)),
    ("space-galaxies", || rests(At::Galaxy(0), some())),
    ("progress-map", || {
        settings::once(rests(At::Galaxy(0), some()), |shared| {
            (shared.news, shared.now) = (Some(News::More), week::SHOWN);
        })
    }),
    ("space-free-closed", || {
        changed(At::Galaxy(0), shown(6, 1), |map| {
            let told = map.free_gate.clone().map(|gate| [word!("key.free").into(), gate]);
            Map { over: Some(Item::Free), told, ..map }
        })
    }),
    ("space-won", || rests(At::Planet(4), some())),
    ("space-hard", || rests(At::Planet(1), some())),
    ("space-gate", || {
        changed(At::Galaxy(0), shown(3, 1), |map| {
            let told = map.gates[5].clone().map(|gate| [story::galaxy(&galaxies()[5]).into(), gate]);
            Map { galaxy: 5, told, ..map }
        })
    }),
];
