//! The map: the galaxies of the campaign in one space, seen from three distances, and what each planet gives.

use kit::plate::{self, FREE, Told};
use kit::sprite::{Paint, Sheet, Sprite};
use kit::{Picture, Tone, column, key, motion, shape, text};
use planet::build::world::Look;
use rules::sky::{self, clouds, galaxies, planets};
use rules::{Cover, Galaxy, Level, Skill, State, Tile, TileId, neighbours, weekly};

use crate::ball::{self, Ball, Spot};
use crate::free::{Finger, NEARER, eased, inside, nearer, scenery};
use crate::match_::{Match, PLAYER, Scenery, played};
use crate::near::{self, Near};
use crate::place::{Frame, Go, Joined, Main, News, Place, Row, Shared, make_room, places};
use crate::play::ending::{Gift, gift};
use crate::play::hud::Zones;
use crate::play::pause::{Pause, Paused};
use crate::play::stage::{Room, Stage};
use crate::save::Save;
use crate::scenes::Scene;
use crate::score::WARES;
use crate::settings;
use crate::space::{self, At, Camera, Flight, Space, Sun, cloud_of, of, within};
use crate::story;
use crate::tabs::Tabs;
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
/// Without room for more than its name: in one row, and with none at all in two.
const ALONE: i32 = 1;
/// The weekly planet stands there without a name: a tap shows it.
const BARE: i32 = -1;

/// Where a name stands beside its sun, and so many pixels to the right.
#[derive(Clone, Copy, Debug)]
enum Beside {
    Below(i32),
    Above,
    Right,
    Left,
}
/// Milliseconds until the light of the place before is gone.
const DUSK: f64 = 400.;
/// Pictures a second of planets that turn by themselves: beside their sun, and near.
const BEATS: [f64; 2] = [12., 24.];
/// From so many pixels on a pull leads to the next cloud.
const SWIPE: f64 = 24.;
/// What the save keeps of the first one, among what was heard.
const SWIPED: &str = "swiped";
/// A cloud nobody has swiped yet goes aside so many pixels for so many seconds, each time after so many.
const ASIDE_BY: f64 = 22.;
const ASIDE_FOR: f64 = 0.9;
const ASIDE_EACH: f64 = 3.5;
/// The place of the star in [`seats`].
const STAR: usize = 2;
/// Between the name of a sun and what it says below.
const NIGHT: [Tone; 2] = [Tone::Snow, Tone::Glacier];

/// What can be tapped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Galaxy(usize),
    Planet(usize),
    /// To another cloud.
    Cloud(usize),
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
    /// On the plate of the suns or of one sun: to what the figures have asked.
    Favours,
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
    /// Of the best win. Of a galaxy of the open sky that is complete none is kept.
    score: Option<u32>,
    /// It was won in this game.
    played: bool,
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
    /// So many galaxies of the open sky it has. Who asks it has this map, whatever save came meanwhile.
    sky: u32,
    worlds: Vec<World>,
    /// Those that can be spent.
    coins: u32,
    /// Whether one of the favours that stand open was done. None: nobody asks for anything.
    asks: Option<bool>,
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
    free: Tabs,
    /// Where one stands, or will stand after the flights.
    at: At,
    flight: Option<Flight>,
    /// Where the flight ends a match begins by itself: whether it is the hard one.
    plays: Option<bool>,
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
    /// So many pixels the finger has pulled the clouds along their way.
    pull: f64,
    /// Somebody has swiped: until then a cloud goes aside by itself. Seconds it has been at rest.
    swiped: bool,
    rested: f64,
    /// The finger, and what it holds.
    finger: Option<(Finger, Option<Item>)>,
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

/// What the hexagon of the favours tells.
fn asks(save: &Save) -> Option<bool> {
    let open = save.favours();
    (!open.is_empty()).then(|| open.iter().any(|favour| save.is_favour_done(favour)))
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
/// The hexagon on the corner of a plate.
const HANGS: i32 = 14;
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

/// The rows of a card: as they are written, or where one of them has no room all as one text, as even as its words allow.
fn rows(words: &str, room: i32) -> Vec<String> {
    let fits = |row: &str| text::width(row, false) <= room;
    if words.split('|').all(fits) {
        return words.split('|').map(String::from).collect();
    }
    let all = words::whole(words);
    let count = text::rows(&all, room);
    if !all.contains(' ') {
        // Without blanks a row ends with a part of a sentence, if that takes no more rows.
        let mut parts = Vec::<String>::new();
        for part in all.split_inclusive(['、', '，', '。', '！', '？']) {
            match parts.last_mut().filter(|row| fits(&format!("{row}{part}"))) {
                Some(row) => row.push_str(part),
                None => parts.push(part.into()),
            }
        }
        if parts.len() as i32 <= count && parts.iter().all(|row| fits(row) && !row.starts_with('」')) {
            return parts;
        }
    }
    let even = text::width(&all, false) / count;
    let narrow = (even..room).step_by(3).find(|room| text::rows(&all, *room) <= count).unwrap_or(room);
    let mut rows = text::split(&all, narrow, false);
    // A word alone in the last row takes others from the row above.
    if let [.., above, last] = rows[..]
        && above.contains(' ')
        && !last.contains(' ')
        && let (first, Some(second)) = text::broken(&all[all.rfind(above).unwrap_or(0)..], narrow, false)
    {
        rows.truncate(rows.len() - 2);
        rows.extend([first, second]);
    }
    rows.into_iter().map(String::from).collect()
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
                Stands::Open => story::card(level, save.look.buildings),
                Stands::Won | Stands::Hard => story::visit(level, save.look.buildings)
                    .unwrap_or_else(|| story::card(level, save.look.buildings)),
            };
            let score = save.best.get(&level.id).max(save.hard.get(&level.id)).copied();
            let scenery = scenery(level).with(save.look);
            // How planets of the open sky were won is not kept.
            let is_far = stands >= Stands::Won && level.id >= sky::SKY;
            let state = if is_far { end(level) } else { save.stands(level).clone() };
            let played = save.has_played(level);
            World { level, stands, scenery: scenery.at(&state), state, score, played, words }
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
            asks: asks(save),
            look: save.look,
            free_gate: (!save.given().contains(&"free")).then(|| first(planets()[gives_free()].id)),
            week: save.week(shared.now),
            trial: save.trial().map(|game| (game.state().clone(), game.scenery())),
            joined: shared.joined(),
            came: shared.came,
            free: Tabs::new(shared),
            at: At::Sun(of(next)),
            flight: None,
            plays: None,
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
            swiped: save.heard.contains(SWIPED),
            rested: 0.,
            finger: None,
            over: None,
            shaken: None,
            told: None,
            flaps: motion::Flaps::default(),
            pause: Pause::default(),
            sky: sky::reached(),
            leaves: None,
            go: None,
            worlds,
        };
        if let Some(last) = shared.last.and_then(place) {
            // A win that opened a galaxy leads on to it, by a second flight. Of a new cloud one sees all of it first.
            let (here, there) = (cloud_of(of(last)), cloud_of(new.galaxy));
            let from = new.space(&Zones::new(&shared.screen)).stand(At::Planet(last), 0.);
            let to = if here == there { At::Sun(of(last)) } else { At::Cloud(here) };
            if here != there {
                new.at = At::Cloud(there);
            }
            (new.hand, new.flight) = (last, Some(Flight { from, to, ms: 0., over: None }));
            // The match is left as it is: it was day there.
            new.dusk = save.left().is_some().then_some(0.);
        }
        if shared.news.is_some() {
            // The plate of the cloud says it, and where nothing is won yet that of the one before.
            let cloud = cloud_of(new.galaxy);
            let cloud = if new.count(cloud).0 > 0 { cloud } else { cloud.saturating_sub(1) };
            new.galaxy = new.meant_in(cloud);
            (new.at, new.flight, new.dusk) = (At::Cloud(cloud), None, None);
        }
        new
    }

    /// After the match one flies out to all suns of the cloud.
    pub fn all(shared: &Shared) -> Self {
        let new = Self::new(shared);
        let at = At::Cloud(cloud_of(new.galaxy));
        let flight = new.flight.map(|flight| Flight { to: at, ..flight });
        Self { at, flight, ..new }
    }

    /// Where free play and the weekly planet were opened.
    fn back_to(mut self, shared: &Shared) -> Self {
        if let Some(cloud) = shared.cloud.filter(|cloud| self.is_there(*cloud)) {
            self.galaxy = self.meant_in(cloud);
        }
        self
    }

    /// The weekly planet is near. As long as it is closed its galaxy, and how it opens.
    pub fn week(shared: &Shared) -> Self {
        let new = Self { flight: None, dusk: None, ..Self::new(shared) };
        if let Some(gate) = &new.free_gate {
            let told = Some([word!("week.name").into(), gate.clone()]);
            return Self { at: At::Cloud(cloud_of(new.galaxy)), over: Some(Item::Week), told, ..new };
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

    /// From the planet that was won to another one, and into its match. Over its sun, or out to where both suns are seen.
    /// Of a new cloud one sees first how it opens.
    pub fn next(shared: &Shared, level: u32, hard: bool) -> Self {
        let new = Self::new(shared);
        let Some(next) = planets().iter().position(|planet| planet.id == level) else { return new };
        let (from, galaxy) = (of(new.hand), of(next));
        let over = if from == galaxy { At::Sun(galaxy) } else { At::Cloud(cloud_of(galaxy)) };
        let flight = new.flight.map(|flight| match flight.to {
            At::Cloud(_) => flight,
            _ => Flight { to: At::Planet(next), over: Some(over), ..flight },
        });
        Self { at: At::Planet(next), galaxy, next, flight, plays: Some(hard), ..new }
    }

    /// From the planet of free play, turned so many degrees, out to the suns of the cloud.
    pub fn far(shared: &Shared, east: i32) -> Self {
        let mut new = Self { dusk: None, ..Self::new(shared).back_to(shared) };
        new.at = At::Cloud(cloud_of(new.galaxy));
        let from = new.space(&Zones::new(&shared.screen)).stand(At::Free, 0.);
        new.flight = Some(Flight { from, to: new.at, ms: 0., over: None });
        new.near.comes(Some(planets().len()), east.into());
        new
    }

    /// The planet that comes next as it stands on the map.
    pub fn stage(&self) -> Stage {
        stage(&self.worlds[self.next])
    }

    /// All of the picture as it lies in it when it is near.
    pub fn rests(&self, zones: &Zones) -> Room {
        let Space { stands, grand, .. } = self.space(zones);
        near::full(stands, grand, zones)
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
        let new = |planet: &usize| self.is_open(*planet) && !self.worlds[*planet].played;
        Some(self.next).filter(|next| of(*next) == galaxy).or(within(galaxy).find(new))
    }

    /// The keys that stand there, by their place in [`seats`]. The star is the last one, if anything leads on.
    fn keys(&self) -> Vec<(Item, &'static str, &str, usize)> {
        let mut keys = Vec::new();
        match self.at {
            _ if self.plays.is_some() => {}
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
            At::Cloud(cloud) => {
                // From a cloud that is won the way goes on. Back one swipes: that has no key.
                if self.is_there(cloud + 1) {
                    keys.push((Item::Cloud(cloud + 1), "", story::cloud(&clouds()[cloud + 1]), STAR));
                } else if self.gates[self.galaxy].is_none() {
                    keys.push((Item::In, "", story::galaxy(&galaxies()[self.galaxy]), STAR));
                }
            }
            At::Sun(_) => {
                keys.push((Item::Out, "galaxy", word!("key.galaxy"), 0));
                if let Some(planet) = self.mark() {
                    keys.push((Item::In, "", story::planet(self.worlds[planet].level.id), STAR));
                }
            }
            At::Planet(planet) => {
                keys.push((Item::Out, "back", word!("key.back"), 0));
                if self.worlds[planet].stands >= Stands::Won {
                    keys.push((Item::Hard, "visit", word!("key.hard"), 1));
                }
                if self.is_open(planet) {
                    keys.push((Item::Play, "", word!("key.play"), STAR));
                }
            }
        }
        keys
    }

    /// Whether there is such a cloud for the player: the one before is won.
    fn is_there(&self, cloud: usize) -> bool {
        clouds().get(cloud).is_some_and(|cloud| self.gates[cloud.galaxies.start].is_none())
    }

    /// Whether one stands at a cloud and there is more than one.
    fn goes_on(&self) -> bool {
        matches!(self.at, At::Cloud(_)) && self.is_there(1)
    }

    /// The galaxy that is meant where one comes to a cloud: that of the planet that comes next, else the first open one
    /// that is not won.
    fn meant_in(&self, cloud: usize) -> usize {
        let all = clouds()[cloud].galaxies.clone();
        let ready = |galaxy: &usize| within(*galaxy).any(|planet| self.worlds[planet].stands == Stands::Open);
        let next = Some(of(self.next)).filter(|next| all.contains(next));
        next.or_else(|| all.clone().find(ready)).unwrap_or(all.start)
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
            let y = plan.name + 21 - self.risen(zones, plan.name + 23 + high);
            return Some([plan.column - wide / 2, y, wide, high]);
        }
        Some(places(zones, Main::Outside(3), Row::None, &told).plate)
    }

    /// The hexagon of the favours hangs on a corner of the plate that is there anyway, where no word of it stands.
    fn favours(&self, zones: &Zones) -> Option<[i32; 2]> {
        self.asks.filter(|_| matches!(self.at, At::Cloud(_) | At::Sun(_)))?;
        let [x, y, wide, high] = self.plate(zones)?;
        // Upright the dots of the galaxies stand at its right.
        Some(if zones.upright { [x + 3, y + 1] } else { [x + wide - 6, y + high + 2] })
    }

    /// How far the name of a planet and what stands below it, down to `low`, stand higher: there is what the planet gives.
    fn risen(&self, zones: &Zones, low: i32) -> i32 {
        let gift = self.worlds[self.hand].level.gives.as_deref().and_then(gift);
        let gift = gift.filter(|_| zones.upright);
        gift.map_or(0, |gift| (low - Plan::of(zones).card(zones, &gift, 0)[1]).max(0))
    }

    /// The top of the name of the planet that is near, and the rows of its card. A closed one has a plate in their place.
    fn card(&self, zones: &Zones) -> (i32, Vec<String>) {
        let Plan { name, text, room, .. } = Plan::of(zones);
        if !self.is_open(self.hand) {
            let plate = self.plate(zones).filter(|_| zones.upright);
            return (plate.map_or(name, |[_, y, ..]| y - 25), Vec::new());
        }
        let rows = rows(&self.worlds[self.hand].words, room);
        (name - self.risen(zones, text + rows.len() as i32 * ROW + 3), rows)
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
        // A planet that came nearer needs the room of its words.
        let At::Planet(planet) = self.at else { return None };
        self.worlds[planet].level.gives.as_deref().filter(|_| !self.near.is_close())?.parse().ok()
    }

    fn space(&self, zones: &Zones) -> Space {
        // As the higher plate of a cloud and of a sun: that of a closed galaxy may be higher, where only the first sun is.
        let all = planets().len();
        let told = [
            word!("map.tap-planet", won = all, all = all),
            word!("map.tap-system", won = all, all = all),
            word!("map.swipe", won = all, all = all),
        ];
        let high = |words: &String| Told { words, ..Told::default() }.size(zones.width - 28)[1];
        let low = seats(zones)[STAR][1] - 18 - told.iter().map(high).max().unwrap_or(0);
        let plates = told.each_ref().map(|words| {
            places(zones, Main::Outside(3), Row::None, &Told { words, ..Told::default() }).plate
        });
        let plate = plates
            .iter()
            .fold([zones.width, 0], |[left, under], [x, y, _, high]| [left.min(*x), under.max(y + high)]);
        let Plan { middle, radius, .. } = Plan::of(zones);
        // What the keys leave free, with a little air.
        let width =
            self.pause.left(zones).map_or(zones.width - 126, |left| (left - 8).min(zones.width - 126));
        let mut space = match self.pause.roof(zones) {
            None => Space::new(zones, [width, low], plate, middle, radius),
            Some(roof) => {
                // The pause has more keys: what is seen of the map stands above them.
                let top = zones.top + 4;
                let low = if matches!(self.at, At::Sun(_)) { low } else { low.min(roof) };
                let radius = radius.min(f64::from(roof - top) / 2.4);
                let middle = [middle[0], middle[1].min(roof - (radius * 1.2) as i32)];
                Space::new(zones, [width, low], plate, middle, radius).above(top, roof)
            }
        };
        (space.lands, space.here) = (self.free.lands(zones), cloud_of(self.galaxy));
        space.days = self.week.days;
        space
    }

    /// After the store there are other coins and another look.
    fn renew(&mut self, shared: &Shared) {
        let save = &shared.save;
        if std::mem::replace(&mut self.came, shared.came) != shared.came {
            save.reach();
            let Map { worlds, gates, free_gate, free, balls, next, sky, .. } = Map::new(shared);
            self.sky = sky;
            (self.worlds, self.gates, self.free_gate, self.free) = (worlds, gates, free_gate, free);
            (self.balls, self.next, self.told) = (balls, next, None);
            self.near.forget();
            if self.free_gate.is_some() && matches!(self.at, At::Free | At::Week) {
                (self.at, self.flight) = (At::Cloud(cloud_of(self.galaxy)), None);
            }
        }
        self.coins = save.purse();
        self.asks = asks(save);
        if self.free.is_old(save) {
            self.free = Tabs::new(shared);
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
        let keys = self.keys();
        let word = |seat: usize| keys.iter().find(|key| key.3 == seat).map_or("", |key| key.2);
        if self.at != At::Week {
            return seats;
        }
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

    /// The plate of a cloud says once what came from another device, until the next tap.
    fn tell(&mut self, shared: &mut Shared) {
        let At::Cloud(cloud) = self.at else { return };
        let is_free = self.flight.is_none() && self.leaves.is_none();
        let (won, all) = self.count(cloud);
        if is_free && won > 0 && !self.pause.is_open() && shared.news.take().is_some() {
            self.told =
                Some([story::cloud(&clouds()[cloud]).into(), word!("progress.map", won = won, all = all)]);
            shared.stale = true;
        }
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
            Item::Favours => self.favours(zones).map_or([0; 4], |[x, y]| {
                column::finger([x - HANGS, y - HANGS, 2 * HANGS, 2 * HANGS], zones.points)
            }),
            // The way back has no key: who listens finds it where keys that lead out stand.
            Item::Cloud(cloud) if self.at == At::Cloud(cloud + 1) => seats(zones)[0],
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
            Item::Free => (space.own(space.here)[0], 14),
            Item::Week => (space.own(space.here)[1], 14),
            _ => return [0; 4],
        };
        let [x, y] = space.seen(camera, at);
        [x - far, y - far, 2 * far + 1, 2 * far + 1]
    }

    fn under(&self, zones: &Zones, spot: (i32, i32)) -> Option<Item> {
        let thing = self.page().map(|_| Item::Thing);
        let asks = self.favours(zones).map(|_| Item::Favours);
        let mut keys = self
            .keys()
            .into_iter()
            .map(|(item, ..)| item)
            .chain(thing)
            .chain(asks)
            .chain([Item::Coins, Item::Pause]);
        let key = keys.find(|item| inside(self.place(*item, zones), spot));
        if key.is_some() {
            return key;
        }
        let space = self.space(zones);
        // Its name belongs to it too.
        let labels = self.labels(zones, &space, &space.stand(self.at, self.time));
        if let Some((item, _)) = labels.iter().find(|(_, label)| inside(label.place, spot)) {
            return Some(*item);
        }
        let away = |item: &Item| {
            let [x, y, size, _] = self.place(*item, zones);
            let middle = size / 2;
            f64::from(spot.0 - x - middle).hypot((spot.1 - y - middle).into()) - f64::from(middle)
        };
        let near = |item: &Item| away(item) < f64::from(22. / zones.points - 8.);
        self.things().filter(near).min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// So many pixels a cloud goes aside by itself and comes back, towards the next one or the one before.
    fn nudge(&self, space: &Space) -> f64 {
        let (At::Cloud(cloud), part) = (self.at, (self.rested - 1.).rem_euclid(ASIDE_EACH) / ASIDE_FOR)
        else {
            return 0.;
        };
        if self.rested < 1. || part > 1. {
            return 0.;
        }
        let far = (part * std::f64::consts::PI).sin() * ASIDE_BY;
        // Upright the next one lies above, lying at the right.
        if self.is_there(cloud + 1) == space.is_upright() { far } else { -far }
    }

    /// Whether a pull of so many pixels along the way leads to another cloud, and to which.
    fn pulls_to(&self, zones: &Zones, pull: f64) -> Option<usize> {
        let At::Cloud(cloud) = self.at else { return None };
        // Upright the next one comes down from above, lying from the right.
        if (pull > 0.) == zones.upright {
            Some(cloud + 1).filter(|next| self.is_there(*next))
        } else {
            cloud.checked_sub(1)
        }
    }

    /// The finger has let go: on to the next cloud, or back if it was not far.
    fn let_go(&mut self, zones: &Zones, shared: &mut Shared) {
        let At::Cloud(cloud) = self.at else { return };
        let to = self.pulls_to(zones, self.pull).filter(|_| self.pull.abs() > SWIPE);
        if to.is_some() {
            shared.output.sounds.push(Sound::Step);
            shared.save.heard.insert(SWIPED.into());
            self.swiped = true;
        }
        self.fly(At::Cloud(to.unwrap_or(cloud)), zones);
    }

    /// The suns or planets that can be tapped.
    fn things(&self) -> Box<dyn Iterator<Item = Item>> {
        match self.at {
            At::Cloud(cloud) => {
                let own = clouds()[cloud].galaxies.clone().map(Item::Galaxy);
                Box::new(own.chain([Item::Free, Item::Week]))
            }
            At::Sun(galaxy) => Box::new(within(galaxy).map(Item::Planet)),
            At::Planet(_) | At::Free | At::Week => Box::new(std::iter::empty()),
        }
    }

    fn items(&self) -> Vec<Item> {
        let keys = self.keys().into_iter().rev().map(|(item, ..)| item);
        self.things()
            .chain(keys)
            .chain(self.page().map(|_| Item::Thing))
            .chain(self.asks.filter(|_| matches!(self.at, At::Cloud(_) | At::Sun(_))).map(|_| Item::Favours))
            .chain([Item::Coins, Item::Pause])
            .collect()
    }

    /// The same for who listens, and the way back to the cloud before: it has no key, one swipes.
    fn spoken(&self) -> Vec<Item> {
        let before = if let At::Cloud(cloud) = self.at { cloud.checked_sub(1) } else { None };
        self.items().into_iter().chain(before.map(Item::Cloud)).collect()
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
        }
        match to {
            At::Planet(planet) => self.near.comes(Some(planet), self.spin(planet).to_degrees()),
            At::Free => self.near.comes(Some(planets().len()), 0.),
            At::Week => self.near.comes(Some(WEEK), 0.),
            At::Sun(_) | At::Cloud(_) => self.near.goes(),
        }
        self.galaxy = match to {
            At::Cloud(cloud) if cloud_of(self.galaxy) != cloud => self.meant_in(cloud),
            At::Cloud(_) | At::Free | At::Week => self.galaxy,
            At::Sun(galaxy) => galaxy,
            At::Planet(planet) => of(planet),
        };
        self.flight = Some(Flight { from, to, ms: 0., over: None });
        (self.at, self.over, self.told, self.pull, self.plays) = (to, None, None, 0., None);
    }

    fn tap(&mut self, item: Item, zones: &Zones, shared: &mut Shared) {
        self.told = None;
        self.near.let_go();
        let sound = match item {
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
            Item::Cloud(cloud) => {
                self.fly(At::Cloud(cloud), zones);
                Sound::Step
            }
            Item::Out => {
                let (out, cloud) = (matches!(self.at, At::Planet(_)), At::Cloud(cloud_of(self.galaxy)));
                self.fly(if out { At::Sun(self.galaxy) } else { cloud }, zones);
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
            Item::Favours => {
                self.go = Some(Go::Favours);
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
                    shared.cloud = Some(cloud_of(self.galaxy));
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
            _ if step != 0 && self.is_near() => {}
            _ if step != 0 && self.at == At::Free => {}
            _ if step != 0 => {
                let things: Vec<Item> = self.things().collect();
                let now = self.mark().map_or(Item::Galaxy(self.galaxy), Item::Planet);
                let now = self.over.filter(|over| matches!(over, Item::Free | Item::Week)).unwrap_or(now);
                let now = things.iter().position(|item| *item == now);
                let count = things.len() as i32;
                let to = now.map_or(if step > 0 { 0 } else { count - 1 }, |now| now as i32 + step);
                // Behind the last one the next cloud follows, before the first one that before.
                if let At::Cloud(cloud) = self.at {
                    let other = if to < 0 { cloud.checked_sub(1) } else { Some(cloud + 1) };
                    let other = other.filter(|other| !(0..count).contains(&to) && self.is_there(*other));
                    if let Some(other) = other {
                        return self.tap(Item::Cloud(other), zones, shared);
                    }
                }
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
            Key::Back if matches!(self.at, At::Cloud(_)) => self.go = Some(Go::Title),
            Key::Back | Key::Undo if !matches!(self.at, At::Cloud(_)) => self.tap(Item::Out, zones, shared),
            _ => {}
        }
    }

    /// The planet a flight leads to is the one that is near.
    fn arrive(&mut self) {
        if let At::Planet(planet) = self.at
            && self.hand != planet
        {
            self.hand = planet;
            self.near.comes(Some(planet), self.spin(planet).to_degrees());
        }
    }

    /// Goes on by some milliseconds. True if everything is drawn again at once.
    fn step(&mut self, ms: f64, still: bool, space: &Space) -> bool {
        // On the way back to its sun it still goes out to the whole planet.
        let turns = (self.is_near() || self.near.is_taken()) && self.near.step(ms / 1000., still);
        if still {
            let moved = self.flight.is_some() || self.dusk.is_some() || self.shaken.is_some() || turns;
            (self.flight, self.dusk, self.shaken) = (None, None, None);
            self.arrive();
            return moved;
        }
        self.time += ms / 1000.;
        let before = self.nudge(space);
        let nudges = self.goes_on() && !self.swiped && self.flight.is_none() && self.finger.is_none();
        self.rested = if nudges { self.rested + ms / 1000. } else { 0. };
        let aside = before != 0. || self.nudge(space) != 0.;
        let mut moves = self.shaken.is_some() || self.dusk.is_some() || turns || aside;
        self.shaken = self.shaken.map(|(item, before)| (item, before + ms)).filter(|(_, ms)| *ms < 240.);
        self.dusk = self.dusk.map(|before| before + ms).filter(|ms| *ms < DUSK);
        if let Some(flight) = &mut self.flight {
            moves = true;
            flight.ms += ms;
            if flight.ms >= flight.long() {
                let (from, to) = (space.stand(flight.to, self.time), self.at);
                let over = Some(At::Cloud(cloud_of(self.galaxy)));
                self.flight = (flight.to != to).then_some(Flight { from, to, ms: 0., over });
            }
        }
        // Until the highest point the planet one comes from is the one that is near.
        if self.flight.is_none_or(|flight| flight.to == self.at && 2. * flight.ms >= flight.long()) {
            self.arrive();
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
    /// Whose name finds no good place is the first to get one, and the others make room.
    fn planet_labels(&self, all: (&Space, &Camera, Option<[i32; 4]>), galaxy: usize) -> Vec<(Item, Label)> {
        let mut order: Vec<usize> = within(galaxy).collect();
        for _ in 1..order.len() {
            let (labels, shut) = self.labels_by(all, galaxy, &order);
            let Some(at) = shut else { return labels };
            order[..=at].rotate_right(1);
        }
        self.labels_by(all, galaxy, &order).0
    }

    /// The names of the planets, each beside those before it, and the place of the first one that has no good one.
    fn labels_by(
        &self,
        all: (&Space, &Camera, Option<[i32; 4]>),
        galaxy: usize,
        order: &[usize],
    ) -> (Vec<(Item, Label)>, Option<usize>) {
        let (space, camera, plate) = all;
        let stands = |planet: usize| self.around(Item::Planet(planet), space, camera);
        let ([x, y], far) = (space.seen(camera, space.sun(galaxy)), space.glow(galaxy, 1.) as i32);
        let sun = [x - far, y - far * 4 / 5, 2 * far, 2 * far * 4 / 5];
        let (mut labels, mut shut) = (Vec::<(Item, Label)>::new(), None);
        for (nth, &one) in order.iter().enumerate() {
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
                let mut all = all.chain([0, -8, 8, -16, 16, -24, 24, -32, 32].into_iter().flat_map(aside));
                match all.find(is_free) {
                    Some(free) => label = free,
                    None => shut = shut.or(Some(nth)),
                }
            }
            labels.push((Item::Planet(one), label));
        }
        (labels, shut)
    }

    /// The names of all clouds that are seen, on the way from one to the next too: each goes with its own.
    fn names_out(&self, zones: &Zones, space: &Space, camera: &Camera) -> Vec<Label> {
        let mut names = Vec::new();
        for cloud in (0..clouds().len()).filter(|cloud| self.is_there(*cloud) && space.sees(camera, *cloud)) {
            let rest = space.stand(At::Cloud(cloud), self.time);
            let [right, down] = [0, 1].map(|i| ((rest.at[i] - camera.at[i]) * camera.zoom).round() as i32);
            for (_, mut label) in self.galaxy_labels((zones, space, &rest), cloud) {
                label.place[0] += right;
                label.place[1] += down;
                let [x, y, ..] = label.place;
                if !space.is_covered(camera, [x, y + 8]) {
                    names.push(label);
                }
            }
        }
        names
    }

    /// The names below the suns of a cloud, as it stands at rest, and how each one opens.
    fn galaxy_labels(
        &self,
        (zones, space, camera): (&Zones, &Space, &Camera),
        cloud: usize,
    ) -> Vec<(Item, Label)> {
        let dots = self.dots(zones, space).into_iter().map(|([x, y], _)| [x - 4, y - 4, 9, 9]);
        let favours = self.favours(zones).map(|[x, y]| [x - HANGS, y - HANGS, 2 * HANGS, 2 * HANGS]);
        let fixed = corners(zones, self.coins).into_iter().chain(self.plate(zones)).chain(favours);
        let fixed: Vec<_> = fixed.chain(dots).collect();
        let [bright, quiet] = NIGHT;
        let suns = clouds()[cloud].galaxies.clone();
        // Behind the galaxies free play and the weekly planet.
        let [free, week] = [suns.len(), suns.len() + 1];
        let sun = |i: usize| {
            space.seen(camera, if i < free { space.sun(suns.start + i) } else { space.own(cloud)[i - free] })
        };
        let item = |i: usize| match i {
            _ if i == free => Item::Free,
            _ if i == week => Item::Week,
            _ => Item::Galaxy(suns.start + i),
        };
        let is_own_chosen = matches!(self.over, Some(Item::Free | Item::Week));
        let own_label = |i: usize, room: i32, above: bool| {
            let galaxy = story::galaxy(&galaxies()[of(gives_free())]);
            let says = match &self.free_gate {
                // Where there is no room at all its name stands alone: that it is bright says enough.
                _ if room <= ALONE => None,
                Some(_) => Some(word!("map.win", galaxy = galaxy)),
                None => (i == week).then(|| self.week.short()),
            };
            let rows = |words: &str, room: i32, tone: Tone| {
                let (first, second) = text::broken(words, room, false);
                [Some(first), second].into_iter().flatten().map(|row| (row.to_owned(), tone)).collect()
            };
            // What it says needs two rows: its name has two only where nothing else is left.
            let (whole, room) = match room {
                0 => (NARROW, 0),
                ALONE => (i32::MAX, 0),
                NARROW => (NARROW, LEAST),
                _ if says.is_some() => (i32::MAX, room),
                _ => (room, room),
            };
            let calls = i == week && self.free_gate.is_none() && self.week.is_ready();
            let tone = if calls || self.over == Some(item(i)) { bright } else { quiet };
            let name = if room == BARE { Vec::new() } else { rows(own(item(i)), whole, tone) };
            let says = says.map_or(Vec::new(), |says| rows(&says, room, quiet));
            let rows = [name, says].concat();
            let step = if rows.len() > 2 { ROW - 2 } else { ROW };
            // The weekly planet has no orbit.
            let orbit = (space.orbit(gives_free())[1] * camera.zoom) as i32 + 8;
            let far = if i == week { 9 } else { orbit.max(12) };
            Label::close(step, rows, sun(i), far, above, space.window)
        };
        let label = |i: usize, room: i32, above: bool| {
            if i >= free {
                return own_label(i, room, above);
            }
            let galaxy = suns.start + i;
            let one = &galaxies()[galaxy];
            let won = self.won(within(galaxy));
            let says = match (&self.gates[galaxy], &one.after[..]) {
                (None, _) => word!("map.of-all", now = won, all = one.planets.len()),
                // All of them: those that are missing.
                (_, before) if one.needs == before.len() => {
                    let won = |planet: usize| self.worlds[planet].stands >= Stands::Won;
                    let is_won = |one: usize| within(one).last().is_some_and(won);
                    let missing = (0..galaxies().len())
                        .filter(|other| before.contains(&galaxies()[*other].id) && !is_won(*other));
                    let missing: Vec<_> = missing.map(|other| story::galaxy(&galaxies()[other])).collect();
                    word!("map.win", galaxy = words::commas(&missing))
                }
                (_, before) => word!("map.win-of", needs = one.needs, all = before.len()),
            };
            let tone = if galaxy == self.galaxy && !is_own_chosen { bright } else { quiet };
            let (first, second) = text::broken(&says, room, false);
            // Where there is no room at all its name stands alone: a tap says the rest.
            let says = [Some(first), second].into_iter().flatten().filter(|_| room > 0);
            let says = says.map(|says| (says.to_owned(), quiet));
            let rows = [(story::galaxy(one).to_owned(), tone)].into_iter().chain(says).collect();
            let far = (space.orbit(within(galaxy).last().unwrap_or(0))[1] * camera.zoom) as i32 + 8;
            // Three rows stand closer: there is little room above the next galaxy.
            let step = if second.is_some() { ROW - 2 } else { ROW };
            Label::close(step, rows, sun(i), far.max(12), above, space.window)
        };
        let all = 0..week + 1;
        // In a low window free play and Tuff stand close beside each other.
        let low = cloud == 0 && space.is_upright() && space.name > NARROW;
        let room = |i: usize| if i == free && low { LEAST } else { SAYS };
        let mut labels: Vec<Label> = all.clone().map(|i| label(i, room(i), false)).collect();
        let lowest = space.window[1] + space.window[3];
        // Long words can lie on what stands beside or below: then they go aside, stand above their sun or have more rows.
        // Three times: one that has moved can be in the way of an earlier one, and only at last a name stands alone.
        // The weekly planet is somewhere else each day, so the others take their places first, and it goes around them.
        for (turn, galaxy) in (0..3).flat_map(|turn| all.clone().map(move |galaxy| (turn, galaxy))) {
            let is_free = |labels: &[Label], one: &Label| {
                let ball = |i: usize| {
                    let ([x, y], [wide, high]) = (sun(i), if i == week { [6, 6] } else { [9, 10] });
                    [x - wide, y - high, 2 * wide + 1, 2 * high + 1]
                };
                let suns = all.clone().filter(|other| *other != galaxy).map(ball);
                let count = if turn == 0 && galaxy != week { week } else { labels.len() };
                let names = labels[..count].iter().enumerate().filter(|(other, _)| *other != galaxy);
                let mut taken = suns.chain(names.map(|(_, other)| other.place)).chain(fixed.iter().copied());
                let ([x, y, wide, high], [left, top, width, _]) = (one.place, space.window);
                let is_seen = x >= 2 && y >= top - 4 && y + high <= lowest && x + wide <= left + width - 2;
                is_seen && !taken.any(|other| meets(one.place, other))
            };
            if !is_free(&labels, &labels[galaxy]) {
                let aside = |(room, beside): (i32, Beside)| {
                    let mut one = label(galaxy, room, matches!(beside, Beside::Above));
                    let ([x, y], [left, top, wide, high]) = (sun(galaxy), one.place);
                    [one.place[0], one.place[1]] = match beside {
                        Beside::Below(by) => [(left + by).max(2), top],
                        Beside::Above => [left, top],
                        Beside::Right => [x + 7, y - high / 2],
                        Beside::Left => [x - 6 - wide, y - high / 2],
                    };
                    one
                };
                let rooms = match galaxy {
                    _ if galaxy == week => &[LEAST, NARROW, SAYS, ALONE, 0, BARE][..],
                    _ if galaxy == free => &[LEAST, NARROW, SAYS, 0],
                    _ => &[SAYS, NARROW, 0],
                };
                // The nearest first.
                let steps = [0, -3, 3, -6, 6, -9, 9, -12, 12, -15, 15, -18, 18, -21, 21, -24, 24];
                let steps = steps.map(Beside::Below).into_iter().chain([Beside::Above]);
                // A planet has no orbit there, so its name can stand on the same line.
                let line = [Beside::Right, Beside::Left].into_iter().filter(|_| galaxy == week);
                let places = steps.chain(line);
                let others = rooms
                    .iter()
                    .filter(|room| **room > ALONE || turn == 2 || galaxy == week && **room > BARE);
                let others = others.flat_map(|&room| places.clone().map(move |beside| (room, beside)));
                if let Some(other) = others.map(aside).find(|one| is_free(&labels, one)) {
                    labels[galaxy] = other;
                }
            }
        }
        let named = labels.into_iter().enumerate().filter(|(_, label)| !label.rows.is_empty());
        named.map(|(i, label)| (item(i), label)).collect()
    }

    /// The names beside a sun, or below all suns.
    fn labels(&self, zones: &Zones, space: &Space, camera: &Camera) -> Vec<(Item, Label)> {
        match self.at {
            At::Planet(_) if self.flight.is_some_and(|flight| flight.over.is_some()) => {
                self.galaxy_labels((zones, space, camera), cloud_of(self.galaxy))
            }
            At::Planet(_) | At::Free | At::Week => Vec::new(),
            At::Sun(galaxy) if self.flight.is_none_or(|flight| flight.over.is_none()) => {
                self.planet_labels((space, camera, self.plate(zones)), galaxy)
            }
            _ => self.galaxy_labels((zones, space, camera), cloud_of(self.galaxy)),
        }
    }

    /// The light of day around the planet that is near, `day` pixels far. `planet`: whether it is drawn itself.
    fn draw_space(
        &mut self,
        picture: &mut Picture,
        (zones, still): (&Zones, bool),
        space: &Space,
        day: f64,
        planet: bool,
    ) {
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
        let there = (0..clouds().len()).filter(|cloud| self.is_there(*cloud) && space.sees(&camera, *cloud));
        let suns = there.flat_map(|cloud| clouds()[cloud].galaxies.clone());
        let suns = suns.filter(|galaxy| !space.is_covered(&camera, space.seen(&camera, space.sun(*galaxy))));
        for planet in suns.flat_map(within).collect::<Vec<_>>() {
            let at = space.seen(&camera, space.planet(planet, self.time));
            let radius = space.size(planet) * zoom;
            let is_near = planet == self.hand && radius > space.size(planet) + 3.;
            // Near one of them the others would lie behind its words, its keys and its star.
            if is_seen(at, radius as i32 + 9) && !is_near && !space.is_gone(planet, zoom) {
                self.draw_planet(picture, planet, at, radius);
            }
        }
        let radius = space.size_free() * zoom;
        let at = space.seen(&camera, space.belt(0, self.time));
        if self.free_gate.is_none() && radius > space::SMALL && is_seen(at, radius as i32) {
            self.near.draw(picture, planets().len(), at, radius, zones);
        }
        let week = space.seen(&camera, space.weekly(space.here));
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
            if is_week || self.flight.is_some() && self.near.is_here(WEEK) {
                self.near.draw_here(picture, WEEK, near::full(week, wide, zones), still);
            } else {
                self.near.draw(picture, WEEK, week, wide, zones);
            }
        }
        // Out of sight it would still give the picture its colours.
        if planet && radius > space.size(self.hand) + 3. && is_seen(at, 2 * radius as i32) {
            if self.is_open(self.hand) {
                self.near.draw_here(picture, self.hand, near::full(at, radius, zones), still);
            } else {
                self.draw_planet(picture, self.hand, at, radius);
            }
        }
    }

    /// An open galaxy has the colours of its first planet, one that is near has its own. A cloud of the open sky has those
    /// of its first galaxy: so one sees which one it is.
    fn tint(&self, picture: &mut Picture, space: &Space) {
        // The weekly planet passes close to suns: on the way there and back none of them is open.
        let week = space.stand(At::Week, self.time);
        if self.at == At::Week || self.flight.is_some_and(|flight| flight.from == week) {
            return;
        }
        let camera = self.camera(space);
        let far = || {
            let cloud = &clouds()[space.below(&camera)];
            let is_own = matches!(self.at, At::Free | At::Week);
            sky::of_cloud(&cloud.id).filter(|_| !is_own).map(|_| cloud.galaxies.start)
        };
        let first = || within(space.opened(&camera, self.time).or_else(far)?).next();
        // From one planet to the next the nearer one counts. Between a sun and a planet the way may lead close by
        // another one: there it is the one in hand.
        let goes_on = self.flight.as_ref().is_some_and(|flight| {
            matches!(flight.to, At::Planet(_)) && space.approached(&flight.from, self.time).is_some()
        });
        let near = space.approached(&camera, self.time).map(|near| if goes_on { near } else { self.hand });
        if let Some(planet) = near.or_else(first) {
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
        let (top, rows) = self.card(zones);
        row(name, top + if big { 0 } else { 5 }, big, Tone::Snow);
        if !self.is_open(self.hand) {
            return;
        }
        for (i, words) in rows.iter().enumerate() {
            row(words, top + text - y + i as i32 * ROW, false, quiet);
        }
        let score = world.score.map(|score| score.to_string());
        // In the open sky a second visit gives none.
        let hard = i32::from(world.level.id < sky::SKY);
        let (coin, coins) = (zones.sign("coin"), world.level.coins as i32 + hard);
        if coins == 0 && score.is_none() {
            return;
        }
        let step = coin.width + 2;
        let wide = coins * step - 2 + score.as_ref().map_or(0, |score| 5 + text::width(score, false));
        let (left, y) = (column - wide / 2, top + 24);
        picture.fill(left - 2, y - 1, wide + 4, coin.height + 2, Tone::Night);
        for i in 0..coins {
            // The last one is that of hard.
            let given = world.stands >= if i + hard == coins { Stands::Hard } else { Stands::Won };
            let sign = zones.sign(if given { "coin" } else { "coin-none" });
            let ink = (!given).then_some(quiet);
            sign.draw(picture, left + i * step, y, Paint { ink, ..Paint::default() });
        }
        if let Some(score) = score {
            text::line(picture, &score, left + coins * step + 3, y + coin.height / 2 - 4, false, Tone::Snow);
        }
    }

    /// So many of these planets are won.
    fn won(&self, planets: impl Iterator<Item = usize>) -> usize {
        planets.filter(|planet| self.worlds[*planet].stands >= Stands::Won).count()
    }

    /// So many planets of a cloud are won, and so many it has.
    fn count(&self, cloud: usize) -> (usize, usize) {
        let own = || clouds()[cloud].galaxies.clone().flat_map(within);
        (self.won(own()), own().count())
    }

    /// A name, and what there is to say of it.
    fn about(&self) -> [String; 2] {
        if let Some(told) = &self.told {
            return told.clone();
        }
        match self.at {
            At::Cloud(_) | At::Free => {
                let here = cloud_of(self.galaxy);
                let (cloud, (won, all)) = (&clouds()[here], self.count(here));
                let says = match self.goes_on() {
                    true => word!("map.swipe", won = won, all = all),
                    false => word!("map.tap-system", won = won, all = all),
                };
                [story::cloud(cloud).into(), says]
            }
            At::Week => {
                let (first, more) = self.week.words();
                [first, words::sentences([&more[0], &more[1]])]
            }
            At::Sun(galaxy) => {
                let one = &galaxies()[galaxy];
                let (won, all) = (self.won(within(galaxy)), one.planets.len());
                [story::galaxy(one).into(), word!("map.tap-planet", won = won, all = all)]
            }
            At::Planet(planet) => {
                let world = &self.worlds[planet];
                [if self.is_open(planet) { "" } else { word!("map.closed") }.into(), world.words.clone()]
            }
        }
    }

    /// The dots for the clouds there are, and the cloud of each, as on the home screen of a phone.
    fn dots(&self, zones: &Zones, space: &Space) -> Vec<([i32; 2], usize)> {
        /// So many at most: the others lie farther on.
        const MOST: usize = 9;
        const APART: i32 = 12;
        let (At::Cloud(here), Some([x, y, wide, high])) = (self.at, self.plate(zones)) else {
            return Vec::new();
        };
        let count = (0..clouds().len()).take_while(|cloud| self.is_there(*cloud)).count();
        if count < 2 {
            return Vec::new();
        }
        let first = here.saturating_sub(MOST / 2).min(count.saturating_sub(MOST));
        let dots = first..count.min(first + MOST);
        let half = (dots.len() as i32 - 1) * APART / 2;
        let [_, top, _, room] = space.window;
        let place = |far: i32| match zones.upright {
            // At the right edge, the first one lowest: as the clouds lie.
            true => [zones.width - 7, top + room / 2 - far],
            false => [x + wide / 2 + far, y + high + 11],
        };
        (0..).zip(dots).map(|(i, cloud)| (place(i * APART - half), cloud)).collect()
    }

    /// The dots, and an arrow where the way leads off the screen.
    fn draw_dots(&self, picture: &mut Picture, zones: &Zones, space: &Space, still: bool) {
        let (At::Cloud(here), dots) = (self.at, self.dots(zones, space)) else { return };
        for &(at, cloud) in &dots {
            let (radius, tone) = if cloud == here { (3., Tone::Snow) } else { (2., Tone::Glacier) };
            space::disc(picture, at, radius, tone);
        }
        // On the way from one to the next the line runs on without arrows.
        if dots.is_empty() || self.pull != 0. || self.flight.is_some() {
            return;
        }
        let steps = if still { 0 } else { (self.time * 2.5) as i32 % 4 };
        if here > 0 {
            draw_arrow(picture, zones, self.door(zones, space, here, false), steps);
        }
        if self.is_there(here + 1) {
            draw_arrow(picture, zones, self.door(zones, space, here, true), steps);
        }
    }

    /// Where the way leaves the screen to the next cloud, or to the one before, and whether that is right or down.
    fn door(&self, zones: &Zones, space: &Space, here: usize, on: bool) -> ([i32; 2], bool) {
        let k = usize::from(zones.upright);
        let end = space.window[k] + space.window[k + 2];
        if !on {
            let mut spot = space.way_at(here, here, if zones.upright { end - 8 } else { 8 });
            spot[k] = if zones.upright { end } else { 0 };
            return (spot, zones.upright);
        }
        if !zones.upright {
            return ([end, space.way_at(here, here + 1, end - 8)[1]], true);
        }
        // Between the coins and the pause, or below them where the way runs there.
        let [coins, pause] = corners(zones, self.coins);
        let [x, _] = space.way_at(here, here + 1, zones.top + 12);
        if (coins[0] + coins[2] + 9..pause[0] - 8).contains(&x) {
            return ([x, zones.top + 4], false);
        }
        ([space.way_at(here, here + 1, zones.top + 38)[0], zones.top + 30], false)
    }

    fn draw_about(&self, picture: &mut Picture, zones: &Zones) {
        if let Some(place) = self.plate(zones) {
            let [name, words] = self.about();
            Told { name: &name, words: &words, ..Told::default() }.draw(picture, place);
        }
        if let Some((gift, place)) = self.thing(zones) {
            self.draw_thing(picture, zones, &gift, place);
        }
        if let Some(at) = self.favours(zones) {
            self.draw_favours(picture, at);
        }
    }

    /// A key without a word. A dot on it: one of them is done.
    fn draw_favours(&self, picture: &mut Picture, [x, y]: [i32; 2]) {
        let held = self.finger.as_ref().is_some_and(|(_, held)| *held == Some(Item::Favours));
        let lit = held || self.over == Some(Item::Favours);
        let (quiet, sign) = (picture.quiet(Tone::Night), sprite(Sheet::Signs, "talk"));
        let [face, ink] = if lit { [quiet, Tone::Night] } else { [Tone::Shade, Tone::Snow] };
        shape::hexagon(picture, [x, y], HANGS + 1, [Tone::Night, Tone::Night]);
        shape::hexagon(picture, [x, y], HANGS, [face, quiet]);
        let paint = Paint { ink: Some(ink), ..Paint::default() };
        sign.draw(picture, x - sign.width / 2, y - sign.height / 2 + 1, paint);
        if self.asks == Some(true) {
            // On the night, away from the words.
            let x = if x < picture.width as i32 / 2 { x - 15 } else { x + 6 };
            plate::cut(picture, [x, y - 14, 9, 9], Tone::Night, 2);
            plate::cut(picture, [x + 2, y - 12, 5, 5], Tone::Snow, 1);
        }
    }

    /// The thing itself looks out of a hexagon, beside it its name and what it does.
    fn draw_thing(&self, picture: &mut Picture, zones: &Zones, gift: &Gift, place: [i32; 4]) {
        let [x, y, wide, _] = place;
        let has = self.worlds[self.hand].stands >= Stands::Won;
        plate::bare(picture, place);
        let (middle, face) = ([x + 38, y + 38], if has { Tone::Glacier } else { Tone::Shade });
        if gift.is_sign {
            let (sign, ink) = (gift.stands, if has { Tone::Night } else { Tone::Snow });
            shape::hexagon(picture, middle, LOOKS, [face, Tone::Night]);
            let corner = [middle[0] - sign.width / 2, middle[1] - sign.height / 2];
            sign.draw(picture, corner[0], corner[1], Paint { ink: Some(ink), ..Paint::default() });
        } else {
            looks_out(picture, middle, gift.stands, face);
        }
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
            let held = self.finger.as_ref().is_some_and(|(_, held)| *held == Some(Item::Thing));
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
                self.finger.as_ref().is_some_and(|(finger, held)| !finger.drags && *held == Some(item));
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
            let key =
                key::Key { sign, word, room: key::ALONE, form, state, touch, ms: now, ..Default::default() };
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
                self.draw_space(picture, (zones, shared.still), space, 0., true);
            }
            return self.pause.draw(picture, shared, zones);
        }
        let dusk = self.dusk.map_or(0., |ms| 1. - (ms / DUSK).min(1.));
        self.draw_space(picture, (zones, shared.still), space, dusk * dusk * edge(zones), true);
        // On a flight names stand only where all suns are seen: nearer they would lie over each other.
        let camera = self.camera(space);
        let far = space.stand(At::Cloud(0), 0.).zoom * 1.1;
        let is_out = matches!(self.at, At::Cloud(_)) && space.is_out(&camera);
        if is_out {
            self.names_out(zones, space, &camera).iter().for_each(|label| label.draw(picture));
        } else if self.flight.is_none_or(|flight| flight.over.is_some() && camera.zoom < far) {
            if self.flight.is_none() {
                self.draw_corners(picture, space, &camera);
            }
            for (_, label) in self.labels(zones, space, &camera) {
                label.draw(picture);
            }
        }
        let rests = self.flight.is_none() || is_out;
        if rests && self.dusk.is_none() && self.at != At::Free && !self.near.is_close() {
            if self.is_near() {
                self.draw_name(picture, zones);
            }
            self.draw_about(picture, zones);
            self.draw_dots(picture, zones, space, shared.still);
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
        self.draw_space(picture, (zones, true), space, eased(ms) * edge(zones), false);
        if let Some(view) = self.near.view() {
            leaves.stage.comes_from(view, eased(ms));
        }
        nearer(&mut leaves.stage, picture, zones, self.rests(zones), ms);
        self.leaves = Some(leaves);
        (ms >= NEARER).then_some(go)
    }

    /// One planet more is painted for the first time: the one that is needed now, else one of this galaxy. That takes
    /// longer than a picture may, so on a flight only the one it leads to is, before it sets off.
    fn prepare(&mut self, zones: &Zones, space: &Space) -> bool {
        let free = planets().len();
        let rests = self.flight.is_none() && self.dusk.is_none();
        let comes = |at: At| self.at == at || rests && matches!(self.at, At::Cloud(_));
        if comes(At::Free) && self.free_gate.is_none() && !self.near.knows(free) {
            self.near.prepare(free, self.free.planet(), space.lands.1, zones);
            return true;
        }
        if comes(At::Week) && self.free_gate.is_none() && !self.near.knows(WEEK) {
            self.near.prepare(WEEK, self.stage_week(), space.grand, zones);
            return true;
        }
        let to = if let At::Planet(planet) = self.at { Some(planet) } else { None };
        let now = to.map(|_| self.hand).into_iter().chain(to);
        let others = self.mark().into_iter().chain(within(self.galaxy)).filter(|_| rests);
        let new = |planet: &usize| self.is_open(*planet) && !self.near.knows(*planet);
        let Some(planet) = now.chain(others).find(new) else {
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
            Item::Favours => {
                let done = if self.asks == Some(true) { word!("said.favour-done") } else { "" };
                words::commas(&[word!("key.favours"), done])
            }
            Item::Coins => {
                words::commas(&[word!("said.coins", now = self.coins).as_str(), word!("key.store")])
            }
            Item::Pause => word!("said.pause").into(),
            Item::Cloud(cloud) => story::cloud(&clouds()[cloud]).into(),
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

/// Its tip lies near that spot and steps towards it. `ahead`: it points right or down.
fn draw_arrow(picture: &mut Picture, zones: &Zones, (spot, ahead): ([i32; 2], bool), steps: i32) {
    let (k, back) = (usize::from(zones.upright), if ahead { -1 } else { 1 });
    for (along, aside) in (-1..9).flat_map(|along| (-7..8).map(move |aside| (along, aside))) {
        let mut at = spot;
        at[k] += back * (6 - steps + along);
        at[1 - k] += aside;
        let is_arrow = aside.abs() < 6 && (0..2).contains(&(along - aside.abs()));
        picture.set(at[0], at[1], if is_arrow { Tone::Snow } else { Tone::Night });
    }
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
        sky::reach(self.sky);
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
        if self.is_near() && self.flight.is_none() && self.near.input(input, &zones) {
            return;
        }
        match input {
            Input::Press { id, x, y } if self.finger.is_none() => {
                let from = zones.pixel(x, y);
                let flies = self.flight.take().is_some();
                self.plays = None;
                self.arrive();
                let held = self.under(&zones, from);
                // A touch ends the flight. Only a key is meant already.
                let held = held.filter(|item| !flies || !is_thing(item));
                self.over = None;
                if held.is_none() && self.is_near() {
                    return self.near.press(input, &zones);
                }
                self.finger = Some((Finger { id, from, drags: false }, held));
            }
            Input::Move { id, x, y } => {
                if let Some((finger, _)) = self.finger.as_mut().filter(|(finger, _)| finger.id == id) {
                    let to = zones.pixel(x, y);
                    finger.go(to, &zones);
                    let (from, drags) = (finger.from, finger.drags);
                    if drags && matches!(self.at, At::Cloud(_)) {
                        let far = f64::from(if zones.upright { to.1 - from.1 } else { to.0 - from.0 });
                        // Where nothing comes it gives way only a little.
                        self.pull = if self.pulls_to(&zones, far).is_some() { far } else { far / 4. };
                        shared.stale = true;
                    }
                }
            }
            Input::Release { id, .. } | Input::Cancel { id } => {
                let Some((finger, held)) = self.finger.take_if(|(finger, _)| finger.id == id) else {
                    return;
                };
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
            // From sun to sun a trackpad leads as a wheel does.
            Input::Wheel { notches: up, .. } | Input::Slide { down: up, .. } if self.flight.is_none() => {
                // Where there are more clouds it pulls them along their way.
                let aside = match input {
                    Input::Slide { right, down } if !zones.upright && right.abs() > down.abs() => right,
                    _ => up,
                };
                let item = match self.at {
                    At::Cloud(_) if self.is_there(1) => self.pulls_to(&zones, aside.into()).map(Item::Cloud),
                    _ => Some(if up > 0. { Item::In } else { Item::Out }),
                };
                if let Some(item) = item.filter(|item| up + aside != 0. && self.spoken().contains(item)) {
                    self.tap(item, &zones, shared);
                }
            }
            Input::Key(key) => self.key(key, &zones, shared),
            _ => {}
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        sky::reach(self.sky);
        shared.save.opened.clear();
        shared.end_week();
        self.renew(shared);
        self.tell(shared);
        let (zones, still) = (Zones::new(&shared.screen), shared.still);
        self.near.north_up = shared.save.settings.north;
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
        if let Some(hard) = self.plays.take_if(|_| self.flight.is_none()) {
            // Without a picture of the map in between: its name and its keys would flash up.
            self.play(hard, shared);
            let go = self.leave(0., picture, &zones, &space);
            return Frame { fresh: true, next: Some(0.), go };
        }
        let now = self.time * 1000.;
        let keys: Vec<_> = self.keys().iter().rev().map(|(item, ..)| (*item, self.meant(*item))).collect();
        let flapped = self.flaps.moves(now);
        self.flaps.turn(now, still, keys);
        let moves = moves || flapped || self.flaps.moves(now);
        let painted = self.prepare(&zones, &space);
        if let Some(flight) = self.flight.as_mut().filter(|_| painted) {
            flight.ms = 0.;
        }
        let fresh = shared.stale || moves || !still && self.rest <= 0.;
        if fresh {
            self.draw(picture, shared, &zones, &space);
            self.rest = 1. / BEATS[usize::from(self.is_near())];
        }
        let next = match () {
            // What is painted ahead has time until the next beat.
            () if moves || still && painted => Some(0.),
            () => (!still).then_some(self.rest.max(0.001)),
        };
        let lands = (self.at == At::Free && self.flight.is_none()).then_some(Go::Free);
        Frame { fresh, next, go: self.go.take().or(lands) }
    }

    fn reword(&mut self, shared: &Shared, _again: bool) {
        sky::reach(self.sky);
        let Map { worlds, gates, free_gate, .. } = Map::new(shared);
        (self.worlds, self.gates, self.free_gate, self.told) = (worlds, gates, free_gate, None);
    }

    fn goes_back(&self) -> bool {
        true
    }

    #[cfg(test)]
    fn stands(&mut self) -> Option<&mut Stage> {
        sky::reach(self.sky);
        self.near.stage()
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        sky::reach(self.sky);
        let zones = Zones::new(&shared.screen);
        if self.pause.is_open() {
            return self.pause.controls(&zones);
        }
        let control =
            |item| Control { name: self.name(item), place: self.place(item, &zones), on: self.is_on(item) };
        self.spoken().into_iter().map(control).collect()
    }

    fn press(&mut self, shared: &mut Shared, control: usize) {
        sky::reach(self.sky);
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
        sky::reach(self.sky);
        if self.pause.is_open() {
            return self.pause.said();
        }
        let thing = match self.at {
            At::Cloud(_) => Item::Galaxy(self.galaxy),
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

/// A cloud, as soon as there is such a one, in a game in which so many galaxies are won.
fn farther(cloud: usize, count: usize) -> Box<dyn Place> {
    let won = (0..count.min(galaxies().len())).flat_map(within).count();
    let place = rests(At::Cloud(cloud.min(clouds().len() - 1)), shown(won, 0));
    settings::once(place, |shared| shared.now = week::SHOWN)
}

/// All is won that is made by hand, so many galaxies of the open sky, and so many planets of the next one.
fn far_out(sky: u32, won: usize) -> Shared {
    let mut shared = shown(rules::planets().len(), 0);
    shared.save.sky = sky;
    shared.save.best.extend(sky::Place::all(sky).take(won).map(|place| (place.id(), 88)));
    shared.save.reach();
    shared
}

/// The same as a scene. `at`: where one stands, by the first planet of that galaxy.
fn open_sky(sky: u32, won: usize, at: impl FnOnce(usize) -> At) -> Box<dyn Place> {
    let shared = far_out(sky, won);
    let first = planets().len() - (sky::SYSTEMS * sky::PLANETS) as usize;
    settings::once(rests(at(first), shared), |shared| shared.now = week::SHOWN)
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
/// The same, and with the first picture a hand turns its planet and brings it nearer.
struct Turned {
    place: Box<dyn Place>,
    begun: bool,
}

impl Place for Turned {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        self.place.input(shared, input);
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        if !std::mem::replace(&mut self.begun, true) {
            self.place.frame(shared, 0., picture);
            let (x, y) = (shared.screen.width as f32 / 2., shared.screen.height as f32 * 0.3);
            for input in [Input::Wheel { x, y, notches: 3. }, Input::Key(Key::Left), Input::Key(Key::Up)] {
                self.place.input(shared, input);
            }
        }
        self.place.frame(shared, seconds, picture)
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        self.place.controls(shared)
    }
}

fn rests(at: At, shared: Shared) -> Box<dyn Place> {
    changed(at, shared, |map| map)
}

fn changed(at: At, shared: Shared, change: impl FnOnce(Map) -> Map) -> Box<dyn Place> {
    let map = change(Map::new(&shared));
    let (galaxy, hand) = match at {
        At::Cloud(cloud) => (map.meant_in(cloud), map.hand),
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

/// A galaxy on a day of the week, the first one is 0.
fn wanders(cloud: usize, day: u32) -> Box<dyn Place> {
    let now = week::SHOWN + f64::from(day) * 86_400. - 2. * 86_400.;
    let won = (0..clouds()[cloud].galaxies.end - 1).flat_map(within).count();
    let place = rests(At::Cloud(cloud), Shared { now, ..shown(won, 2) });
    settings::once(place, move |shared| shared.now = now)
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

pub(crate) const SCENES: &[Scene] = &[
    ("week", || weeks(At::Week, Service::GameCenter, best)),
    ("week-new", || weeks(At::Week, Service::GameCenter, |_| {})),
    ("week-used", || weeks(At::Week, Service::GameCenter, used)),
    ("week-open", || weeks(At::Week, Service::GameCenter, open)),
    ("week-android", || weeks(At::Week, Service::PlayGames, best)),
    ("week-last", || {
        weeks(At::Week, Service::GameCenter, |save| save.weeks.extend([(week::week(week::SHOWN) - 1, 104)]))
    }),
    ("week-map", || weeks(At::Cloud(0), Service::GameCenter, best)),
    ("week-map-first", || wanders(0, 0)),
    ("week-map-last", || wanders(0, 6)),
    ("week-map-used", || weeks(At::Cloud(0), Service::GameCenter, used)),
    ("week-closed", || {
        changed(At::Cloud(0), shown(6, 1), |map| {
            let told = map.free_gate.clone().map(|gate| [word!("week.name").into(), gate]);
            Map { over: Some(Item::Week), told, ..map }
        })
    }),
    ("map", || rests(At::Sun(1), some())),
    ("map-favours", || {
        let mut shared = some();
        let first = shared.save.favours()[0].id;
        shared.save.do_favours(&[first]);
        rests(At::Sun(1), shared)
    }),
    ("galaxy-favours", || rests(At::Cloud(0), shown(14, 0))),
    ("map-first", || rests(At::Sun(0), shown(0, 0))),
    ("map-bought", || rests(At::Planet(4), bought())),
    ("map-closed", || rests(At::Planet(18), shown(3, 1))),
    ("map-all", || rests(At::Sun(5), shown(planets().len(), 12))),
    ("map-galena", || rests(At::Sun(2), some())),
    ("map-tower", || gives("tower", false)),
    ("map-high-tower", || gives("high", true)),
    ("map-ram", || gives("ram", false)),
    ("map-flint", || rests(At::Sun(4), some())),
    ("space-sun", || rests(At::Sun(3), some())),
    ("space-planet", || rests(At::Planet(8), some())),
    ("pause-map", || changed(At::Sun(1), some(), |map| Map { pause: Pause::rests(true), ..map })),
    ("feats", || feats(Service::GameCenter, Player::Own, Some(true))),
    ("feats-first", || feats(Service::GameCenter, Player::Nobody, None)),
    ("feats-other", || feats(Service::GameCenter, Player::Other, Some(true))),
    ("feats-android", || feats(Service::PlayGames, Player::Own, Some(true))),
    ("feats-android-first", || feats(Service::PlayGames, Player::Nobody, None)),
    ("space-galaxies", || rests(At::Cloud(0), some())),
    ("galaxy-new", || farther(0, 0)),
    // `cargo x look <scene> <size> whole` has all four galaxies, the map of today may not have them yet.
    ("galaxy-done", || farther(0, 6)),
    ("galaxy-next", || farther(1, 6)),
    ("galaxy-third", || farther(2, 14)),
    ("galaxy-last", || farther(3, usize::MAX)),
    // The open sky: its first galaxies, a sun and a planet there.
    ("sky", || open_sky(0, 0, |_| At::Cloud(clouds().len() - 1))),
    ("sky-second", || open_sky(1, 7, |_| At::Cloud(clouds().len() - 1))),
    ("sky-third", || open_sky(2, 11, |_| At::Cloud(clouds().len() - 1))),
    ("sky-sun", || open_sky(1, 3, |first| At::Sun(of(first) + 1))),
    ("sky-sun-first", || open_sky(0, 1, |first| At::Sun(of(first)))),
    ("sky-planet", || open_sky(0, 0, At::Planet)),
    ("sky-won", || open_sky(2, 4, |first| At::Planet(first + 3))),
    // A finger pulls.
    ("galaxy-swipe", || {
        let won = (0..14.min(galaxies().len())).flat_map(within).count();
        changed(At::Cloud(1.min(clouds().len() - 1)), shown(won, 0), |map| Map { pull: 90., ..map })
    }),
    ("progress-map", || {
        settings::once(rests(At::Cloud(0), some()), |shared| {
            (shared.news, shared.now) = (Some(News::More), week::SHOWN);
        })
    }),
    ("space-free-closed", || {
        changed(At::Cloud(0), shown(6, 1), |map| {
            let told = map.free_gate.clone().map(|gate| [word!("key.free").into(), gate]);
            Map { over: Some(Item::Free), told, ..map }
        })
    }),
    ("space-won", || rests(At::Planet(4), some())),
    ("space-close", || Box::new(Turned { place: rests(At::Planet(1), some()), begun: false })),
    ("space-hard", || rests(At::Planet(1), some())),
    ("space-gate", || {
        changed(At::Cloud(0), shown(3, 1), |map| {
            let told = map.gates[5].clone().map(|gate| [story::galaxy(&galaxies()[5]).into(), gate]);
            Map { galaxy: 5, told, ..map }
        })
    }),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;
    use crate::play::stage::Room;

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2., covered: [47., 0., 34., 0.] };
    const SMALL: Screen = Screen { width: 640, height: 1136, density: 2., covered: [0.; 4] };
    const TABLET: Screen = Screen { width: 1640, height: 2360, density: 2., covered: [24., 0., 20., 0.] };
    const DESKTOP: Screen = Screen { width: 1440, height: 900, density: 1., covered: [0.; 4] };
    const LOW: Screen = Screen { width: 2796, height: 1290, density: 3., covered: [0., 59., 21., 59.] };
    const WINDOW: Screen = Screen { width: 585, height: 745, density: 1., covered: [0.; 4] };
    const SCREENS: [Screen; 6] = [PHONE, SMALL, TABLET, DESKTOP, LOW, WINDOW];

    #[test]
    fn a_scene_shows_the_coins_of_its_own_save() {
        let mut game = crate::Game::scene("space-sun").unwrap();
        game.input(Input::Screen(PHONE));
        game.frame(0.);
        let coins = word!("said.coins", now = some().save.purse());
        let names: Vec<_> = game.controls().into_iter().map(|control| control.name).collect();
        assert!(some().save.purse() > 0 && names.iter().any(|name| name.starts_with(&coins)), "{names:?}");
    }

    #[test]
    fn an_open_galaxy_has_the_colours_of_its_planets() {
        let ice = kit::PALETTE;
        for screen in SCREENS {
            let shared = Shared { screen, ..home() };
            let zones = Zones::new(&screen);
            let mut map = Map { flight: None, ..Map::far(&shared, 0) };
            let mut flown = |to: At, over: bool, days: u32| {
                map.week.days = days;
                map.fly(to, &zones);
                let over = over.then_some(At::Cloud(cloud_of(map.galaxy)));
                map.flight = map.flight.map(|flight| Flight { over, ..flight });
                let space = map.space(&zones);
                let (mut picture, mut colours) = (Picture::new(1, 1, Tone::Night), Vec::new());
                while map.flight.is_some() {
                    map.step(20., false, &space);
                    picture.clear(Tone::Night);
                    map.tint(&mut picture, &space);
                    colours.push(picture.palette);
                }
                colours.dedup();
                colours
            };
            for day in 1..=7 {
                for to in [At::Free, At::Cloud(0), At::Week, At::Cloud(0)] {
                    assert_eq!(flown(to, false, day), [ice], "{to:?} on {screen:?}, {day} days left");
                }
            }
            let mut flown = |to: At, over: bool| flown(to, over, 7);
            let of_planet = |planet: usize| scenery(&planets()[planet]).home.style().palette;
            let own = |galaxy: usize| of_planet(within(galaxy).next().expect("a galaxy has planets"));
            let turns = |mut colours: Vec<kit::Palette>| {
                colours.dedup();
                colours
            };
            for galaxy in 0..galaxies().len() {
                let (sun, home, cloud) = (At::Sun(galaxy), own(galaxy), cloud_of(galaxy));
                flown(At::Cloud(cloud), false);
                assert_eq!(flown(sun, false), turns(vec![ice, home]), "to {galaxy} on {screen:?}");
                for planet in within(galaxy) {
                    let near = of_planet(planet);
                    let there = flown(At::Planet(planet), false);
                    assert_eq!(there, turns(vec![home, near]), "to {planet} on {screen:?}");
                    assert_eq!(flown(sun, false), turns(vec![near, home]), "from {planet} on {screen:?}");
                }
                let out = flown(At::Cloud(cloud), false);
                assert_eq!(out, turns(vec![home, ice]), "from {galaxy} on {screen:?}");
                for other in clouds()[cloud].galaxies.clone().filter(|other| *other != galaxy) {
                    flown(sun, false);
                    let over = flown(At::Sun(other), true);
                    assert_eq!(over, turns(vec![home, ice, own(other)]), "{galaxy} to {other} on {screen:?}");
                }
                flown(At::Cloud(cloud), false);
            }
        }
    }

    /// All is won, and the last match was on the last planet of the first cloud: there the map opens.
    fn home() -> Shared {
        let last = within(clouds()[0].galaxies.end - 1).last().map(|planet| planets()[planet].id);
        Shared { last, ..shown(planets().len(), 0) }
    }

    fn far(shared: &Shared) -> Map {
        Map::far(shared, 0)
    }

    /// After all flights.
    fn begin(mut shared: Shared, screen: Screen, new: fn(&Shared) -> Map) -> (Map, Shared, Picture) {
        shared.screen = screen;
        let (map, picture) = (new(&shared), screen.picture());
        let mut all = (map, shared, picture);
        wait(&mut all);
        all
    }

    fn wait((map, shared, picture): &mut (Map, Shared, Picture)) {
        for _ in 0..4 {
            map.frame(shared, 1., picture);
        }
        assert!(map.flight.is_none());
    }

    /// A finger on the middle of something. To another cloud there is no key: who listens presses it by its name.
    fn tap(all: &mut (Map, Shared, Picture), item: Item) {
        let (map, shared, _) = all;
        if matches!(item, Item::Cloud(_)) {
            let control = map.spoken().into_iter().position(|one| one == item);
            return map.press(shared, control.expect("there is a way"));
        }
        let place = map.place(item, &Zones::new(&shared.screen));
        let (x, y) = Control { name: String::new(), place, on: true }.finger(&shared.screen);
        map.input(shared, Input::Press { id: 1, x, y });
        map.input(shared, Input::Release { id: 1, x, y });
    }

    fn key(all: &mut (Map, Shared, Picture), key: Key) {
        all.0.input(&mut all.1, Input::Key(key));
    }

    fn go((map, shared, picture): &mut (Map, Shared, Picture)) -> Option<Go> {
        (0..60).find_map(|_| map.frame(shared, 0.02, picture).go)
    }

    #[test]
    fn a_tap_goes_nearer_and_one_key_goes_out() {
        for screen in SCREENS {
            let mut all = begin(shown(4, 0), screen, far);
            for (item, at) in [
                (Item::Galaxy(0), At::Sun(0)),
                (Item::Planet(2), At::Planet(2)),
                (Item::Out, At::Sun(0)),
                (Item::Out, At::Cloud(0)),
                (Item::Galaxy(2), At::Cloud(0)),
                (Item::Galaxy(1), At::Sun(1)),
                (Item::In, At::Planet(4)),
            ] {
                tap(&mut all, item);
                assert_eq!(all.0.at, at, "{item:?} at {screen:?}");
                wait(&mut all);
            }
            tap(&mut all, Item::Play);
            assert_eq!(go(&mut all), Some(Go::Play { level: planets()[4].id, hard: false }));
        }
    }

    /// By finger, by keyboard and by its name. The star leads into a galaxy.
    #[test]
    fn the_sun_of_free_play_leads_there() {
        for screen in SCREENS {
            let mut all = begin(some(), screen, far);
            assert_eq!(all.0.keys().iter().map(|(item, ..)| *item).collect::<Vec<_>>(), [Item::In]);
            let to = |all: &mut (Map, Shared, Picture)| {
                assert_eq!(all.0.at, At::Free);
                assert_eq!(go(all), Some(Go::Free));
                *all = begin(some(), screen, far);
            };
            tap(&mut all, Item::Free);
            to(&mut all);
            while all.0.over != Some(Item::Free) {
                key(&mut all, Key::Left);
            }
            key(&mut all, Key::Accept);
            to(&mut all);
            let names = all.0.controls(&all.1).into_iter().map(|control| control.name);
            let control = names.into_iter().position(|name| name == "Free play, open").unwrap();
            all.0.press(&mut all.1, control);
            to(&mut all);
        }
    }

    #[test]
    fn a_match_that_was_left_goes_on_and_any_other_begins() {
        let mut left = shown(4, 0);
        crate::match_::begin(&mut left, planets()[2].id, false, false);
        for (word, to) in
            [(Key::Accept, Go::Left), (Key::Hard, Go::Play { level: planets()[2].id, hard: true })]
        {
            let saved = Shared::new(Some(&left.save.to_string()));
            let mut all = begin(saved, PHONE, Map::near);
            key(&mut all, word);
            assert_eq!(go(&mut all), Some(to));
        }
    }

    #[test]
    fn what_is_closed_says_how_to_open_it_and_has_no_play() {
        let mut all = begin(shown(3, 0), DESKTOP, far);
        tap(&mut all, Item::Free);
        assert!(all.0.shaken.is_some() && all.0.at == At::Cloud(0));
        assert_eq!(all.0.about(), ["Free play", "Win The stolen base first."]);
        tap(&mut all, Item::Galaxy(5));
        assert!(all.0.shaken.is_some());
        assert_eq!(all.0.said(&all.1)[2], "Win 2 of Galena, Amber, Flint.|You have 0.");
        for (planet, words, page) in [
            (7, "Win The stolen base first.", planets()[7].gives.as_deref()),
            (6, "Win The lookout and The quiet planet first.", None),
        ] {
            all.0.fly(At::Planet(planet), &Zones::new(&DESKTOP));
            assert_eq!(all.0.said(&all.1)[1], words);
            let guide = page.map(|_| Item::Thing);
            assert_eq!(
                all.0.items(),
                [Some(Item::Out), guide, Some(Item::Coins), Some(Item::Pause)]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn a_win_that_opens_a_galaxy_leads_there() {
        for (won, opened, over) in
            [(1, vec![32], false), (3, vec![47], true), (7, vec![38, 39, 51, 52], true)]
        {
            let mut shared = shown(won, 0);
            (shared.save.opened, shared.last) = (opened, Some(planets()[won - 1].id));
            shared.screen = PHONE;
            let (mut map, mut picture) = (Map::new(&shared), PHONE.picture());
            let mut flew = false;
            for _ in 0..150 {
                map.frame(&mut shared, 0.02, &mut picture);
                flew |= map.flight.is_some_and(|flight| flight.over.is_some());
            }
            assert_eq!((flew, map.at, map.mark()), (over, At::Sun(of(won)), Some(won)));
        }
    }

    #[test]
    fn the_flight_to_the_next_planet_ends_in_its_match_unless_a_finger_ends_it() {
        for (won, over) in [(1, At::Sun(0)), (3, At::Cloud(0))] {
            for (still, touched) in [(false, false), (true, false), (false, true)] {
                let mut shared = shown(won, 0);
                let level = planets()[won].id;
                (shared.last, shared.screen, shared.still) = (Some(planets()[won - 1].id), PHONE, still);
                let (mut map, mut picture) = (Map::next(&shared, level, true), PHONE.picture());
                assert_eq!(map.flight.and_then(|flight| flight.over), Some(over));
                let mut go = None;
                for i in 0..150 {
                    if touched && i == 20 {
                        map.input(&mut shared, Input::Press { id: 1, x: 5., y: 700. });
                        map.input(&mut shared, Input::Release { id: 1, x: 5., y: 700. });
                    }
                    go = go.or(map.frame(&mut shared, 0.02, &mut picture).go);
                }
                assert_eq!(go, (!touched).then_some(Go::Play { level, hard: true }), "{still}");
                assert_eq!((map.at, map.hand, map.plays), (At::Planet(won), won, None));
            }
        }
    }

    #[test]
    fn arrows_lead_to_everything_and_the_way_out_is_the_title() {
        let mut all = begin(shown(3, 0), PHONE, far);
        let mut seen = Vec::new();
        let mut own = Vec::new();
        let here = clouds()[0].galaxies.clone();
        for _ in 0..here.len() + 2 {
            key(&mut all, Key::Right);
            match all.0.over {
                Some(Item::Galaxy(galaxy)) => seen.push(galaxy),
                _ => own.push(all.0.said(&all.1).swap_remove(0)),
            }
        }
        seen.sort_unstable();
        assert!(seen.iter().copied().eq(here), "{seen:?}");
        assert_eq!(own, ["Free play, closed", "Weekly planet, closed"]);
        all.0.fly(At::Sun(1), &Zones::new(&PHONE));
        let mut seen: Vec<_> = (0..4)
            .map(|_| {
                key(&mut all, Key::Down);
                all.0.mark().unwrap()
            })
            .collect();
        seen.sort_unstable();
        assert_eq!(seen, [3, 4, 5, 6]);
        key(&mut all, Key::Accept);
        assert!(matches!(all.0.at, At::Planet(_)));
        for _ in 0..3 {
            key(&mut all, Key::Back);
        }
        assert_eq!(all.0.frame(&mut all.1, 0., &mut all.2).go, Some(Go::Title));
    }

    /// From the title it takes two taps, and nothing jumps when the match opens.
    #[test]
    fn the_match_begins_on_the_planet_that_is_near() {
        for left in [false, true] {
            let mut shared = shown(1, 0);
            if left {
                crate::match_::begin(&mut shared, planets()[1].id, false, false);
            }
            let mut all = begin(shared, PHONE, Map::near);
            tap(&mut all, Item::Play);
            assert!(go(&mut all).is_some());
            let mut stage = Stage::new(&planets()[1].first);
            stage.step(0., Room::of(&Zones::new(&PHONE)), false);
            let mut opens = PHONE.picture();
            stage.draw(&mut opens);
            let other = all.2.tones.iter().zip(&opens.tones).filter(|(now, then)| now != then).count();
            // The camera comes to rest within a pixel, so some edges differ.
            assert!(other * 100 < 4 * opens.tones.len(), "{other}");
        }
    }

    #[test]
    fn the_wheel_leads_to_a_planet_and_never_leaves_it() {
        let mut all = begin(shown(1, 0), PHONE, far);
        all.0.fly(At::Sun(0), &Zones::new(&PHONE));
        wait(&mut all);
        let wheel = |(map, shared, _): &mut (Map, Shared, Picture), notches| {
            map.input(shared, Input::Wheel { x: 390., y: 600., notches });
        };
        wheel(&mut all, 1.);
        wait(&mut all);
        for (notches, zoom) in [(0., 0.), (6., 1.), (-20., 0.), (-3., 0.)] {
            wheel(&mut all, notches);
            wait(&mut all);
            assert_eq!(all.0.at, At::Planet(1));
            let now = all.0.near.view().unwrap().zoom;
            assert!((now - zoom).abs() < 0.01, "{now} after {notches}");
        }
    }

    #[test]
    fn on_a_flight_no_planet_is_painted_for_the_first_time() {
        let mut all = begin(home(), PHONE, far);
        let frame =
            |(map, shared, picture): &mut (Map, Shared, Picture)| _ = map.frame(shared, 0.02, picture);
        let known = |map: &Map| (0..planets().len()).filter(|planet| map.near.knows(*planet)).count();
        tap(&mut all, Item::Galaxy(0));
        let before = known(&all.0);
        frame(&mut all);
        while all.0.flight.is_some() {
            assert_eq!(known(&all.0), before, "after {:?}", all.0.flight);
            frame(&mut all);
        }
        wait(&mut all);
        assert!(within(0).all(|planet| all.0.near.knows(planet)));
        // One that was never seen is painted before the flight to it sets off.
        all.0.near.forget();
        tap(&mut all, Item::Planet(0));
        frame(&mut all);
        assert!(all.0.near.knows(0) && all.0.flight.is_some_and(|flight| flight.ms == 0.));
    }

    /// The way to the next cloud is there once this one is won, and it stays open both ways.
    #[test]
    fn a_cloud_does_not_exist_before_the_one_before_is_won() {
        crate::unwritten::on_whole_map(|| {
            let won = |galaxies: usize, last: Option<u32>| {
                let mut shared = shown((0..galaxies).flat_map(within).count(), 0);
                shared.last = last;
                shared
            };
            let sees = |all: &(Map, Shared, Picture)| -> Vec<Item> {
                let is_cloud = |item: &Item| matches!(item, Item::Cloud(_));
                let (At::Cloud(cloud), keys) = (all.0.at, all.0.keys()) else { panic!("at a cloud") };
                assert!(!keys.iter().any(|key| matches!(key.0, Item::Cloud(to) if to < cloud)), "a key back");
                all.0.spoken().into_iter().filter(is_cloud).collect()
            };
            let all = begin(won(5, None), PHONE, far);
            assert_eq!((all.0.at, sees(&all)), (At::Cloud(0), vec![]));
            let names = all.0.controls(&all.1).into_iter().map(|control| control.name);
            assert!(!names.chain(all.0.said(&all.1)).any(|name| name.contains("Lost")));
            for screen in SCREENS {
                let mut all = begin(won(6, None), screen, far);
                for (item, at, to) in [
                    (Item::Out, At::Cloud(1), vec![Item::Cloud(0)]),
                    (Item::Cloud(0), At::Cloud(0), vec![Item::Cloud(1)]),
                    (Item::Cloud(1), At::Cloud(1), vec![Item::Cloud(0)]),
                ] {
                    if item == Item::Out {
                        all.0.fly(At::Sun(6), &Zones::new(&screen));
                        wait(&mut all);
                    }
                    tap(&mut all, item);
                    wait(&mut all);
                    assert_eq!((all.0.at, sees(&all)), (at, to), "{screen:?}");
                }
                // Free play and the weekly planet stand in each of them, and lead back there.
                for cloud in [1, 0] {
                    if all.0.at != At::Cloud(cloud) {
                        tap(&mut all, Item::Cloud(cloud));
                        wait(&mut all);
                    }
                    for item in [Item::Week, Item::Free] {
                        tap(&mut all, item);
                        if item == Item::Week {
                            wait(&mut all);
                            tap(&mut all, Item::Out);
                        } else {
                            all.0 = far(&all.1);
                        }
                        wait(&mut all);
                        assert_eq!(all.0.at, At::Cloud(cloud), "{item:?} on {screen:?}");
                    }
                }
            }
            // The win that ends a cloud leads over to the next one.
            let last = galaxies()[5].last();
            let mut shared = won(6, Some(last));
            (shared.save.opened, shared.screen) = (vec![galaxies()[6].planets[0]], PHONE);
            let (mut map, mut picture) = (Map::new(&shared), PHONE.picture());
            let mut flew = false;
            for _ in 0..150 {
                map.frame(&mut shared, 0.02, &mut picture);
                flew |= map.flight.is_some_and(|flight| flight.over.is_some());
            }
            assert_eq!((flew, map.at, map.galaxy), (true, At::Cloud(1), 6));
            // The star leads the same way, and on to the first planet there.
            let level = galaxies()[6].planets[0];
            let mut map = Map::next(&shared, level, false);
            assert!(map.flight.is_some_and(|flight| flight.to == At::Cloud(0)));
            let go = (0..300).find_map(|_| map.frame(&mut shared, 0.02, &mut picture).go);
            assert_eq!(go, Some(Go::Play { level, hard: false }));
        });
    }

    #[test]
    fn a_cloud_goes_aside_by_itself_until_somebody_swipes() {
        crate::unwritten::on_whole_map(|| {
            let goes = |(map, shared, picture): &mut (Map, Shared, Picture)| {
                let zones = Zones::new(&shared.screen);
                let mut most = 0_f64;
                for _ in 0..200 {
                    map.frame(shared, 0.04, picture);
                    most = most.max(map.nudge(&map.space(&zones)).abs());
                }
                most
            };
            let won = |galaxies: usize| shown((0..galaxies).flat_map(within).count(), 0);
            assert!(goes(&mut begin(won(5), PHONE, far)) == 0., "there is no other one");
            let mut all = begin(won(6), PHONE, far);
            assert!(goes(&mut all) > 20.);
            assert!(all.0.about()[1].ends_with("Swipe to other galaxies."));
            all.0.pull = -60.;
            all.0.let_go(&Zones::new(&PHONE), &mut all.1);
            wait(&mut all);
            assert!(all.0.at == At::Cloud(0) && goes(&mut all) == 0.);
            let kept = Shared::new(Some(&all.1.save.to_string()));
            assert!(goes(&mut begin(kept, PHONE, far)) == 0., "never again");
        });
    }

    #[test]
    fn a_swipe_the_wheel_and_the_arrows_lead_from_cloud_to_cloud() {
        crate::unwritten::on_whole_map(|| {
            for screen in SCREENS {
                let mut all = begin(shown((0..8).flat_map(within).count(), 0), screen, far);
                let (upright, scale) = (screen.height > screen.width, screen.scale() as f32);
                // So many pixels of the picture, on towards the next cloud.
                let swipe = |(map, shared, picture): &mut (Map, Shared, Picture), on: f32| {
                    let (x, y) = (screen.width as f32 / 2., screen.height as f32 / 2.);
                    map.input(shared, Input::Press { id: 1, x, y });
                    for part in [0.3, 0.6, 1.] {
                        let far = on * scale * part;
                        let (x, y) = if upright { (x, y + far) } else { (x - far, y) };
                        map.input(shared, Input::Move { id: 1, x, y });
                        map.frame(shared, 0.02, picture);
                    }
                    map.input(shared, Input::Release { id: 1, x, y });
                };
                assert_eq!(all.0.at, At::Cloud(1));
                for (on, at) in [(-60., 0), (-60., 0), (12., 0), (60., 1), (60., 1), (-60., 0)] {
                    swipe(&mut all, on);
                    wait(&mut all);
                    assert_eq!((all.0.at, all.0.pull), (At::Cloud(at), 0.), "{on} on {screen:?}");
                }
                let (on, back) = if upright { (1., -1.) } else { (-1., 1.) };
                for (notches, at) in [(on, 1), (on, 1), (back, 0), (back, 0)] {
                    all.0.input(&mut all.1, Input::Wheel { x: 9., y: 9., notches });
                    wait(&mut all);
                    assert_eq!(all.0.at, At::Cloud(at), "{notches} on {screen:?}");
                }
                for (to, at) in [(Key::Right, 1), (Key::Left, 0)] {
                    for _ in 0..galaxies().len() {
                        if all.0.at != At::Cloud(at) {
                            key(&mut all, to);
                            wait(&mut all);
                        }
                    }
                    assert_eq!(all.0.at, At::Cloud(at), "{to:?} on {screen:?}");
                }
            }
        });
    }

    /// With all scores, all around the sun, and with all that is closed.
    fn names_apart() {
        names_apart_at((0..galaxies().len()).map(At::Sun).chain([At::Cloud(0)]).collect(), 3);
    }

    /// With so many planets won, and with all.
    fn names_apart_at(places: Vec<At>, won: usize) {
        let all = SCREENS.into_iter().flat_map(|screen| [(screen, planets().len()), (screen, won)]);
        // Then the weekly planet has the most to say.
        let all = all.map(|(screen, won)| (screen, won, Shared { now: week::SHOWN, ..shown(won, 0) }));
        names_apart_in(all.collect(), places);
    }

    fn names_apart_in(all: Vec<(Screen, usize, Shared)>, places: Vec<At>) {
        let mut faults = std::collections::BTreeMap::new();
        for (screen, won, shared) in all {
            let (mut map, ..) = begin(shared, screen, far);
            let zones = Zones::new(&screen);
            let all = places.iter().copied();
            for (at, turn) in all.flat_map(|at| (0..150).step_by(3).map(move |turn| (at, turn))) {
                (map.at, map.time, map.week.days) = (at, f64::from(turn), 1 + turn as u32 / 3 % 7);
                map.galaxy = match at {
                    At::Cloud(cloud) => clouds()[cloud].galaxies.start,
                    At::Sun(galaxy) => galaxy,
                    _ => map.galaxy,
                };
                let space = map.space(&zones);
                let camera = space.stand(at, map.time);
                let plate = map.plate(&zones).unwrap();
                let labels = map.labels(&zones, &space, &camera);
                let around = |item| map.around(item, &space, &camera);
                let mut taken: Vec<[i32; 4]> = map.things().map(around).collect();
                let mut fault = |what: String| {
                    faults.entry(format!("{at:?} {} {won}", screen.width)).or_insert((turn, what));
                };
                if let At::Sun(galaxy) = at {
                    let ([x, y], far) =
                        (space.seen(&camera, space.sun(galaxy)), space.glow(galaxy, 1.) as i32);
                    taken.push([x - far, y - far * 4 / 5, 2 * far, 2 * far * 4 / 5]);
                    for planet in within(galaxy) {
                        let [x, y] = space.seen(&camera, space.planet(planet, map.time));
                        if meets([x, y, 1, 1], plate) {
                            fault("an orbit runs below the plate".into());
                        }
                    }
                } else {
                    // A sun of the map is smaller than what a finger hits, and the weekly planet, the last one, is smaller
                    // still.
                    let last = taken.len() - 1;
                    for (i, [x, y, w, h]) in taken.iter_mut().enumerate() {
                        let [a, b] = if i == last { [8, 8] } else { [5, 4] };
                        (*x, *y, *w, *h) = (*x + a, *y + b, *w - 2 * a, *h - 2 * b);
                    }
                    if meets(taken[last], plate) {
                        fault(format!("the weekly planet {:?} lies below the plate {plate:?}", taken[last]));
                    }
                }
                taken.extend([map.place(Item::Pause, &zones), plate]);
                taken.extend(map.dots(&zones, &space).iter().map(|([x, y], _)| [x - 3, y - 3, 7, 7]));
                for (i, (item, label)) in labels.iter().enumerate() {
                    let [x, y, wide, high] = label.place;
                    let [_, top, width, _] = space.window;
                    if x < 2 || x + wide > width - 2 || y < top - 4 || y + high > zones.height {
                        fault(format!("{item:?} {:?} lies over the edge", label.place));
                    }
                    for other in taken.iter().chain(labels[..i].iter().map(|(_, label)| &label.place)) {
                        if meets(label.place, *other) {
                            fault(format!("{item:?} {:?} lies over {other:?}", label.place));
                        }
                    }
                }
            }
        }
        assert!(faults.is_empty(), "{faults:#?}");
    }

    #[test]
    fn no_name_lies_over_a_name_a_planet_a_sun_or_the_plate() {
        crate::words::in_widest(names_apart);
    }

    /// Each form of the open sky, and the suns of one galaxy.
    fn sky_apart() {
        for sky in 0..3 {
            let all = SCREENS.map(|screen| (screen, sky as usize, far_out(sky, 2)));
            let cloud = clouds().len() - 1;
            let suns = clouds()[cloud].galaxies.clone().map(At::Sun);
            names_apart_in(all.into(), suns.chain([At::Cloud(cloud)]).collect());
        }
        rules::sky::reach(0);
    }

    #[test]
    #[ignore = "the end of a milestone"]
    fn no_name_lies_over_another_in_the_open_sky_in_every_language() {
        crate::words::in_each(sky_apart);
    }

    fn clouds_apart() {
        for (cloud, one) in clouds().iter().enumerate().skip(1) {
            names_apart_at(vec![At::Cloud(cloud)], (0..one.galaxies.start).flat_map(within).count());
        }
    }

    #[test]
    fn no_name_lies_over_another_on_the_whole_map() {
        crate::unwritten::on_whole_map(|| crate::words::in_widest(clouds_apart));
    }

    #[test]
    #[ignore = "the end of a milestone"]
    fn no_name_lies_over_a_name_a_planet_a_sun_or_the_plate_in_every_language() {
        crate::words::in_each(names_apart);
    }

    #[test]
    #[ignore = "the end of a milestone"]
    fn no_name_lies_over_another_on_the_whole_map_in_every_language() {
        crate::unwritten::on_whole_map(|| crate::words::in_each(clouds_apart));
    }

    /// Each planet closed, won, and open with its card.
    fn planets_apart(screens: &[Screen], saves: &[Shared; 2]) {
        let mut faults = Vec::new();
        for &screen in screens {
            let zones = Zones::new(&screen);
            let [mut closed, mut won] = saves.each_ref().map(|shared| Map { flight: None, ..far(shared) });
            let space = won.space(&zones);
            let all = [Stands::Closed, Stands::Won, Stands::Open];
            for (planet, stands) in (0..planets().len()).flat_map(|planet| all.map(|stands| (planet, stands)))
            {
                let map = if stands == Stands::Closed { &mut closed } else { &mut won };
                (map.at, map.hand) = (At::Planet(planet), planet);
                if stands == Stands::Open {
                    let world = &mut map.worlds[planet];
                    let words = story::card(world.level, map.look.buildings);
                    (world.stands, world.score, world.words) = (stands, None, words);
                }
                let Plan { middle: [x, y], radius, column, room, name, text, .. } = Plan::of(&zones);
                let (top, rows) = map.card(&zones);
                let wide = rows.iter().map(|row| text::width(row, false)).max().unwrap_or(0);
                let far = radius as i32;
                // Its corners are empty: what stands beside it may be there.
                let ball = [x - far * 3 / 4, y - far * 3 / 4, far * 3 / 2, far * 3 / 2];
                let lower = [x - far / 4, y, far / 2, far + 2];
                let mut words = vec![[column - room / 2, top + 1, room, 16]];
                if !rows.is_empty() {
                    let from = top + text - name;
                    words.push([column - wide / 2, from, wide, rows.len() as i32 * ROW - 5]);
                }
                words.extend(map.plate(&zones));
                words.extend(map.thing(&zones).map(|(_, place)| place));
                words.extend(map.keys().iter().map(|(item, ..)| map.place(*item, &zones)));
                // What a finger hits reaches over the edge.
                let [u, v, ..] = map.place(Item::Pause, &zones);
                words.push([u, v.max(zones.top), zones.width - u, 30]);
                let mut fault = |what: String| {
                    let (id, size) = (planets()[planet].id, [zones.width, zones.height]);
                    faults.push(format!("{id} {stands:?} {size:?}: {what}"));
                };
                for (i, &[a, b, w, h]) in words.iter().enumerate() {
                    let inside = a >= 0 && b >= zones.top && a + w <= zones.width && b + h <= zones.height;
                    let mut others = [ball, lower].into_iter().chain(words[..i].iter().copied());
                    if !inside || others.any(|other| meets(other, [a, b, w, h])) {
                        fault(format!("{i} of {words:?}, {ball:?}, {lower:?}"));
                    }
                }
                let zoom = space.stand(map.at, 0.).zoom;
                if within(of(planet)).any(|one| !space.is_gone(one, zoom)) {
                    fault("another planet may lie behind the words".into());
                }
            }
        }
        assert!(faults.is_empty(), "{} faults: {faults:#?}", faults.len());
    }

    fn all_apart(screens: &[Screen], languages: fn(&dyn Fn())) {
        let saves = [0, planets().len()].map(|won| shown(won, 0));
        languages(&|| planets_apart(screens, &saves));
    }

    #[test]
    fn all_about_a_planet_stands_apart() {
        all_apart(&SCREENS, |test| crate::words::in_widest(test));
    }

    #[test]
    fn all_about_a_planet_stands_apart_on_phone_and_window_in_every_language() {
        all_apart(&[PHONE, WINDOW], |test| crate::words::in_each(test));
    }

    #[test]
    #[ignore = "the end of a milestone"]
    fn all_about_a_planet_stands_apart_in_every_language() {
        all_apart(&SCREENS, |test| crate::words::in_each(test));
    }

    #[test]
    fn a_card_without_room_for_its_rows_runs_on_as_one_text() {
        let narrow = Plan::of(&Zones::new(&WINDOW)).room;
        let card = "She paints a home that is not|hers, and asks what you think.";
        assert_eq!(rows(card, 222), ["She paints a home that is not", "hers, and asks what you think."]);
        assert_eq!(
            rows(card, narrow),
            ["She paints a home", "that is not hers, and", "asks what you think."]
        );
        let card = "Five walls, all the way round.|He thought of everything.";
        assert_eq!(rows(card, narrow), ["Five walls, all the way", "round. He thought", "of everything."]);
        // In a script without blanks no word is cut.
        words::speak("ja");
        let card = "湿原、湖、そして細道。|霧の中。でも道は知っている。";
        assert_eq!(rows(card, narrow), ["湿原、湖、そして細道。", "霧の中。", "でも道は知っている。"]);
        words::speak("");
    }

    #[test]
    fn what_came_from_another_device_is_counted_in_the_galaxy_that_says_it() {
        let first = clouds()[0].galaxies.clone().flat_map(within).count();
        // All of the first galaxy is won, nothing of the next one.
        for (won, here) in [(9, 9), (first, first), (first + 2, 2)] {
            let mut shared = shown(won, 0);
            shared.news = Some(News::More);
            let (map, shared, _) = begin(shared, PHONE, Map::new);
            let At::Cloud(cloud) = map.at else { panic!("{:?}", map.at) };
            let all = clouds()[cloud].galaxies.clone().flat_map(within).count();
            let words = word!("progress.map", won = here, all = all);
            assert_eq!(map.about(), [story::cloud(&clouds()[cloud]).to_owned(), words]);
            assert!(shared.news.is_none());
        }
    }

    #[test]
    fn the_plate_of_a_thing_opens_its_page_and_what_has_none_has_no_key() {
        for screen in [PHONE, DESKTOP] {
            for (planet, level) in planets().iter().enumerate() {
                let mut all = begin(shown(0, 0), screen, far);
                all.0.fly(At::Planet(planet), &Zones::new(&screen));
                wait(&mut all);
                let skill = level.gives.as_deref().and_then(|word| word.parse::<Skill>().ok());
                assert_eq!(all.0.items().contains(&Item::Thing), skill.is_some());
                if skill.is_some() {
                    tap(&mut all, Item::Thing);
                    assert_eq!(go(&mut all), Some(Go::Guide(skill)));
                    assert_eq!(all.0.at, At::Planet(planet));
                }
            }
        }
    }
}
