//! The map: the galaxies of the campaign in one space, seen from three distances, and what each planet gives.

use kit::plate::Told;
use kit::sprite::{Paint, Sheet, Sprite};
use kit::{Picture, Tone, column, key, motion, text};
use rules::{Cover, Galaxy, Level, State, Tile, TileId, galaxies, neighbours, planets};

use crate::ball::{self, Ball, Spot};
use crate::free::{Finger, NEARER, eased, inside, nearer, races};
use crate::match_::{PLAYER, played};
use crate::near::{self, Near, PUSH};
use crate::place::{Frame, Go, Main, Place, Row, Shared, places};
use crate::play::ending::{flat, gift};
use crate::play::hud::Zones;
use crate::play::pause::{Pause, Paused};
use crate::play::stage::Stage;
use crate::save::Save;
use crate::scenes::Scene;
use crate::space::{self, At, Camera, Flight, Space, Sun, of, within};
use crate::{Control, Input, Key, Sound};

/// From one coin to the next.
const COIN: i32 = 12;
/// From one row of words to the next.
const ROW: i32 = 14;
/// Milliseconds until the light of the place before is gone.
const DUSK: f64 = 400.;
/// Pictures a second of planets that turn by themselves: beside their sun, and near.
const BEATS: [f64; 2] = [12., 24.];
/// Between the name of a sun and what it says below.
const NIGHT: [Tone; 2] = [Tone::Snow, Tone::Glacier];

/// What can be tapped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Galaxy(usize),
    Planet(usize),
    /// One distance out.
    Out,
    /// One distance in, to what comes next.
    In,
    Free,
    Hard,
    Play,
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
    /// Of the best win.
    score: Option<u32>,
    /// What waits there, or how it can be opened.
    words: String,
}

struct Leaves {
    go: Go,
    /// The planet that comes near.
    stage: Option<Stage>,
    ms: f64,
}

/// The ball of a planet, and for which radius and beat it was drawn.
type Shown = Option<((i32, u64), Vec<Spot>)>;

pub(crate) struct Map {
    worlds: Vec<World>,
    coins: u32,
    all_coins: u32,
    free: bool,
    /// How each closed galaxy can be opened.
    gates: Vec<Option<String>>,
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
    let title = |id: &u32| planets().iter().find(|planet| planet.id == *id).map(|planet| &planet.title[..]);
    if !level.after.is_empty() {
        let won = |id: &&u32| planets().iter().any(|planet| planet.id == **id && save.has_won(planet));
        let missing: Vec<&str> = level.after.iter().filter(|id| !won(id)).filter_map(title).collect();
        return format!("Win {} first.", missing.join(" and "));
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
            let names: Vec<&str> = before.iter().map(|one| one.title.as_str()).collect();
            let (needs, won) = (galaxy.needs, save.galaxies_won(galaxy));
            format!("Win {needs} of {}.|You have {won}.", names.join(", "))
        }
    }
}

/// What has to be won, by the number of the planet.
fn first(id: u32) -> String {
    let title = planets().iter().find(|planet| planet.id == id).map_or("", |planet| &planet.title);
    format!("Win {title} first.")
}

/// The first planet that can be won next: what the last win opened, else the nearest to the one played last.
fn next(shared: &Shared) -> usize {
    let save = &shared.save;
    let place = |id: u32| planets().iter().position(|planet| planet.id == id);
    if let Some(left) = save.playing.as_ref().and_then(|game| place(game.level())) {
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

/// What a planet or a galaxy says beside it: rows of words, where the first begins, and how wide the widest is.
struct Label {
    rows: Vec<(String, Tone)>,
    place: [i32; 4],
}

impl Label {
    /// Below `at`, or above it.
    fn new(rows: Vec<(String, Tone)>, [x, y]: [i32; 2], far: i32, above: bool, window: [i32; 4]) -> Self {
        let wide = rows.iter().map(|(words, _)| text::width(words, false)).max().unwrap_or(0) + 4;
        let high = ROW * rows.len() as i32 - 2;
        let most = (window[0] + window[2] - wide - 2).max(2);
        let top = if above { y - far - high } else { y + far };
        Self { rows, place: [(x - wide / 2).clamp(2, most), top, wide, high] }
    }

    fn draw(&self, picture: &mut Picture) {
        let [x, y, wide, high] = self.place;
        picture.fill(x, y - 1, wide, high + 1, Tone::Night);
        for (i, (words, tone)) in self.rows.iter().enumerate() {
            text::centred(picture, words, x + wide / 2, y + i as i32 * ROW, false, *tone);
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
                _ => level.card.clone().unwrap_or_default(),
            };
            let score = save.best.get(&level.id).max(save.hard.get(&level.id)).copied();
            World { level, stands, state: save.stands(level).clone(), score, words }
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
            coins: save.coins(),
            all_coins: save.all_coins(),
            free: save.given().contains(&"free"),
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
            new.dusk = save.playing.is_some().then_some(0.);
        }
        new
    }

    /// The planet that comes next is near.
    pub fn near(shared: &Shared) -> Self {
        let new = Self::new(shared);
        let at = At::Planet(new.next);
        Self { at, galaxy: of(new.next), hand: new.next, flight: None, dusk: Some(0.), ..new }
    }

    /// All galaxies are seen.
    pub fn far(shared: &Shared) -> Self {
        Self { at: At::Galaxies, flight: None, dusk: None, ..Self::new(shared) }
    }

    /// The planet that comes next as it stands on the map.
    pub fn stage(&self) -> Stage {
        stage(&self.worlds[self.next])
    }

    /// The square it lies in when it is near.
    pub fn rests(&self, zones: &Zones) -> [i32; 3] {
        let space = self.space(zones);
        let size = near::size(space.grand);
        let [x, y] = space.middle();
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

    /// The keys that stand there, the main one last.
    fn keys(&self) -> Vec<(Item, &'static str, &str)> {
        let mut keys = Vec::new();
        match self.at {
            At::Galaxies => {
                if self.free {
                    keys.push((Item::Free, "free", "Free play"));
                }
                if self.gates[self.galaxy].is_none() {
                    keys.push((Item::In, "map", &galaxies()[self.galaxy].title));
                }
            }
            At::Sun(_) => {
                keys.push((Item::Out, "galaxies", "Galaxies"));
                if let Some(planet) = self.mark() {
                    keys.push((Item::In, "next", &self.worlds[planet].level.title));
                }
            }
            At::Planet(planet) => {
                keys.push((Item::Out, "back", "Back"));
                if self.worlds[planet].stands >= Stands::Won {
                    keys.push((Item::Hard, "hard", "Hard"));
                }
                if self.is_open(planet) {
                    keys.push((Item::Play, "play", "Play"));
                }
            }
        }
        keys
    }

    /// Left, top, width and height of the words about what is seen.
    fn plate(zones: &Zones) -> [i32; 4] {
        let [_, y, ..] = places(zones, Main::Outside(1), Row::None, &Told::default()).main[0];
        if zones.upright {
            // A narrow phone breaks the words of a planet once more.
            let high = if zones.width < 252 { 62 } else { 48 };
            [12, y - 10 - high, zones.width - 24, high]
        } else {
            [zones.width - 120, 34, 110, 90]
        }
    }

    fn space(&self, zones: &Zones) -> Space {
        Space::new(zones, Self::plate(zones)[1])
    }

    fn camera(&self, space: &Space) -> Camera {
        match &self.flight {
            Some(flight) => space.flies(flight, self.time),
            None => space.stand(self.at, self.time),
        }
    }

    /// Where a finger hits it.
    fn place(&self, item: Item, zones: &Zones) -> [i32; 4] {
        let around = |[x, y]: [i32; 2], far: i32| [x - far, y - far, 2 * far + 1, 2 * far + 1];
        let space = self.space(zones);
        let camera = space.stand(self.at, self.time);
        match item {
            Item::Galaxy(galaxy) => around(space.seen(&camera, space.sun(galaxy)), 14),
            Item::Planet(planet) => {
                let at = space.seen(&camera, space.planet(planet, self.time));
                around(at, space.size(planet) as i32 + 2)
            }
            Item::Pause => {
                let sign = zones.sign("pause");
                let [x, y] = pause(zones);
                column::finger([x, y, sign.width, sign.height], zones.points)
            }
            _ => {
                let keys = self.keys();
                let at = keys.iter().position(|(key, ..)| *key == item);
                let all = places(zones, Main::Outside(keys.len() as i32), Row::None, &Told::default()).main;
                at.map_or([0; 4], |at| all[at])
            }
        }
    }

    fn under(&self, zones: &Zones, spot: (i32, i32)) -> Option<Item> {
        let mut keys = self.keys().into_iter().map(|(item, ..)| item).chain([Item::Pause]);
        let key = keys.find(|item| inside(self.place(*item, zones), spot));
        if key.is_some() {
            return key;
        }
        let space = self.space(zones);
        // Its name belongs to it too.
        let labels = self.labels(&space, &space.stand(self.at, self.time));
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

    /// The suns or planets that can be tapped.
    fn things(&self) -> Box<dyn Iterator<Item = Item>> {
        match self.at {
            At::Galaxies => Box::new((0..galaxies().len()).map(Item::Galaxy)),
            At::Sun(galaxy) => Box::new(within(galaxy).map(Item::Planet)),
            At::Planet(_) => Box::new(std::iter::empty()),
        }
    }

    fn items(&self) -> Vec<Item> {
        let keys = self.keys().into_iter().rev().map(|(item, ..)| item);
        self.things().chain(keys).chain([Item::Pause]).collect()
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
        self.galaxy = match to {
            At::Galaxies => self.galaxy,
            At::Sun(galaxy) => galaxy,
            At::Planet(planet) => of(planet),
        };
        self.flight = Some(Flight { from, to, ms: 0., over: false });
        (self.at, self.over, self.told) = (to, None, None);
    }

    fn tap(&mut self, item: Item, zones: &Zones, shared: &mut Shared) {
        self.told = None;
        let sound = match item {
            Item::Galaxy(galaxy) => {
                self.galaxy = galaxy;
                if let Some(gate) = &self.gates[galaxy] {
                    self.told = Some([galaxies()[galaxy].title.clone(), gate.clone()]);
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
                let out = matches!(self.at, At::Planet(_));
                self.fly(if out { At::Sun(self.galaxy) } else { At::Galaxies }, zones);
                Sound::Step
            }
            Item::Pause => {
                self.pause.open_on_map();
                Sound::Tap
            }
            Item::Free => {
                self.leaves = Some(Leaves { go: Go::Free, stage: None, ms: 0. });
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
        let level = self.worlds[self.hand].level;
        let left =
            shared.save.playing.as_ref().filter(|game| {
                game.level() == level.id && game.winner().is_none() && (!hard || game.is_hard())
            });
        let (go, state, races) = match left {
            Some(game) => (Go::Left, game.state(), game.races()),
            None => {
                let first = played(level, hard);
                (Go::Play { level: level.id, hard }, &first.first, races(first))
            }
        };
        self.leaves = Some(Leaves { go, stage: Some(Stage::of(state, races)), ms: 0. });
    }

    fn key(&mut self, key: Key, zones: &Zones, shared: &mut Shared) {
        let step = match key {
            Key::Right | Key::Down => 1,
            Key::Left | Key::Up => -1,
            _ => 0,
        };
        match key {
            _ if step != 0 && matches!(self.at, At::Planet(_)) => {
                self.near.push(match key {
                    Key::Left => [-PUSH, 0.],
                    Key::Right => [PUSH, 0.],
                    Key::Up => [0., PUSH],
                    _ => [0., -PUSH],
                });
            }
            _ if step != 0 => {
                let things: Vec<Item> = self.things().collect();
                let now = self.mark().map_or(Item::Galaxy(self.galaxy), Item::Planet);
                let now = things.iter().position(|item| *item == now);
                let count = things.len() as i32;
                let to = now.map_or(if step > 0 { 0 } else { count - 1 }, |now| now as i32 + step);
                let to = things[to.rem_euclid(count) as usize];
                self.flight = None;
                (self.told, self.over) = (None, Some(to));
                if let Item::Galaxy(galaxy) = to {
                    self.galaxy = galaxy;
                    let name = &galaxies()[galaxy].title;
                    self.told = self.gates[galaxy].as_ref().map(|gate| [name.clone(), gate.clone()]);
                }
                shared.output.sounds.push(Sound::Choose);
            }
            Key::Next => {
                let mut items = self.items();
                items.retain(|item| !matches!(item, Item::Galaxy(_) | Item::Planet(_)));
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
            Key::Back if self.at == At::Galaxies => self.go = Some(Go::Title),
            Key::Back | Key::Undo if self.at != At::Galaxies => self.tap(Item::Out, zones, shared),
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
        let mut moves = self.shaken.is_some() || self.dusk.is_some() || self.near.moves();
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
        if matches!(self.at, At::Planet(_)) {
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

    /// The names beside a sun, or below all suns.
    fn labels(&self, space: &Space, camera: &Camera) -> Vec<(Item, Label)> {
        let [bright, quiet] = NIGHT;
        let planet = |planet: usize| {
            let world = &self.worlds[planet];
            let at = space.seen(camera, space.planet(planet, self.time));
            let sun = space.seen(camera, space.sun(of(planet)));
            let tone = if self.is_open(planet) { bright } else { quiet };
            let name = &world.level.title;
            // Two short rows have more room between the edges of a phone.
            let (first, second) =
                if space.is_upright() { text::broken(name, 60, false) } else { (&name[..], None) };
            let names = [Some(first), second].into_iter().flatten().map(|name| (name.to_string(), tone));
            let score = world.score.map(|score| (score.to_string(), quiet));
            let far = space.size(planet) as i32 + if is_final(world.level) { 10 } else { 7 };
            let mut label = Label::new(names.chain(score).collect(), at, far, at[1] < sun[1], space.window);
            // Beside the sun it makes room for it.
            let [x, y, wide, high] = &mut label.place;
            let glow = space.glow(camera.zoom) as i32 + 1;
            if *y < sun[1] + glow && *y + *high > sun[1] - glow {
                *x = if at[0] > sun[0] { (*x).max(sun[0] + glow) } else { (*x).min(sun[0] - glow - *wide) };
            }
            label
        };
        let galaxy = |galaxy: usize| {
            let one = &galaxies()[galaxy];
            let won = within(galaxy).filter(|planet| self.worlds[*planet].stands >= Stands::Won).count();
            let says = match (&self.gates[galaxy], &one.after[..]) {
                (None, _) => format!("{won} of {}", one.planets.len()),
                (_, [before]) => {
                    let title = galaxies().iter().find(|one| one.id == *before).map_or("", |one| &one.title);
                    format!("Win {title}")
                }
                (_, before) => format!("Win {} of {}", one.needs, before.len()),
            };
            let tone = if galaxy == self.galaxy { bright } else { quiet };
            let rows = vec![(one.title.clone(), tone), (says, quiet)];
            let far = (space.orbit(within(galaxy).last().unwrap_or(0))[1] * camera.zoom) as i32 + 8;
            Label::new(rows, space.seen(camera, space.sun(galaxy)), far.max(12), false, space.window)
        };
        match self.at {
            At::Planet(_) => Vec::new(),
            At::Sun(_) if self.flight.is_none_or(|flight| !flight.over) => self
                .things()
                .filter_map(|item| if let Item::Planet(i) = item { Some((item, planet(i))) } else { None })
                .collect(),
            _ => (0..galaxies().len()).map(|i| (Item::Galaxy(i), galaxy(i))).collect(),
        }
    }

    /// The light of day around the planet that is near, `day` pixels far. `planet`: whether it is drawn itself.
    fn draw_space(&mut self, picture: &mut Picture, zones: &Zones, space: &Space, day: f64, planet: bool) {
        let camera = self.camera(space);
        let zoom = camera.zoom;
        let won = |planet: usize| self.worlds[planet].stands >= Stands::Won;
        space.draw(picture, &camera, self.time, |galaxy| {
            let shaken = self.shaken.filter(|(item, _)| *item == Item::Galaxy(galaxy));
            Sun {
                open: self.gates[galaxy].is_none(),
                won: within(galaxy).last().is_some_and(won),
                aside: shaken.map_or(0, |(_, ms)| motion::shake(ms)),
            }
        });
        let (width, height) = (zones.width, zones.height);
        let is_seen = |[x, y]: [i32; 2], far: i32| {
            (-far..width + far).contains(&x) && (-far..height + far).contains(&y)
        };
        for planet in 0..planets().len() {
            let at = space.seen(&camera, space.planet(planet, self.time));
            let radius = space.size(planet) * zoom;
            let is_near = planet == self.hand && radius > space.size(planet) + 3.;
            if is_seen(at, radius as i32 + 9) && !is_near {
                self.draw_planet(picture, planet, at, radius);
            }
        }
        let radius = space.size(self.hand) * zoom;
        let at = space.seen(&camera, space.planet(self.hand, self.time));
        if day > 0. {
            space::disc(picture, at, day, Tone::Glacier);
        }
        if planet && radius > space.size(self.hand) + 3. {
            if self.is_open(self.hand) {
                self.near.draw(picture, self.hand, at, radius, zones);
            } else {
                self.draw_planet(picture, self.hand, at, radius);
            }
        }
    }

    fn draw_planet(&mut self, picture: &mut Picture, planet: usize, at: [i32; 2], radius: f64) {
        let tone = if self.is_open(planet) { Tone::Glacier } else { Tone::Shade };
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

    /// Below the planet that is near: its name, its coins and its best score.
    fn draw_name(&self, picture: &mut Picture, zones: &Zones, space: &Space) {
        let world = &self.worlds[self.hand];
        let [x, y, size] = self.rests(zones);
        let middle = x + size / 2;
        let low = space.window[1] + space.window[3] - if zones.upright { 44 } else { 40 };
        let below = y + size / 2 + space.grand as i32 + if zones.upright { 22 } else { 12 };
        let y = below.min(low);
        let name = &world.level.title;
        let big = text::width(name, true) <= space.window[2] - 12;
        let score = world.score.map(|score| format!("Score {score}"));
        let coins = (world.level.coins as i32 + 1) * COIN;
        let wide = coins + score.as_ref().map_or(0, |score| 6 + text::width(score, false));
        let ground = text::width(name, big).max(wide) + 8;
        picture.fill(middle - ground / 2, y - 3, ground, 40, Tone::Night);
        text::centred(picture, name, middle, y + if big { 0 } else { 5 }, big, Tone::Snow);
        let left = middle - wide / 2;
        for coin in 0..=world.level.coins {
            // The last one is that of hard.
            let last = coin == world.level.coins;
            let given = world.stands >= if last { Stands::Hard } else { Stands::Won };
            let sign = sprite(Sheet::Signs, if given { "coin" } else { "coin-none" });
            let ink = (!given).then_some(Tone::Glacier);
            sign.draw(picture, left + coin as i32 * COIN, y + 22, Paint { ink, ..Paint::default() });
        }
        if let Some(score) = score {
            text::line(picture, &score, left + coins + 6, y + 24, false, Tone::Glacier);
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
            At::Galaxies => {
                let (won, all) = (won(&mut (0..planets().len())), planets().len());
                ["Galaxies".into(), format!("{won} of {all} planets are yours. Tap a galaxy.")]
            }
            At::Sun(galaxy) => {
                let one = &galaxies()[galaxy];
                let (won, all) = (won(&mut within(galaxy)), one.planets.len());
                [one.title.clone(), format!("{won} of {all} planets are yours. Tap a planet.")]
            }
            At::Planet(planet) => {
                let world = &self.worlds[planet];
                let gives = world.level.gives.as_deref().and_then(gift);
                let get = if world.stands >= Stands::Won { "You have" } else { "You get" };
                let gives = gives.map_or(String::new(), |gift| format!("{get} {}", gift.name));
                [gives, world.words.clone()]
            }
        }
    }

    fn draw_about(&self, picture: &mut Picture, zones: &Zones) {
        let [x, y, width, _] = Self::plate(zones);
        let ([name, mut words], [bright, quiet]) = (self.about(), NIGHT);
        if !zones.upright {
            words = words.replace('|', " ");
        }
        let At::Planet(planet) = self.at else {
            text::line(picture, &name, x, y, false, bright);
            text::words(picture, &words, x, y + ROW, width, quiet);
            return;
        };
        if name.is_empty() {
            text::words(picture, &words, x, y, width, bright);
            return;
        }
        let sign = sign(self.worlds[planet].level, zones.upright);
        let paint = Paint { ink: Some(bright), ..Paint::default() };
        if !zones.upright {
            let rows = text::words(picture, &words, x, y, width, bright);
            let y = y + rows * ROW + 6;
            let wide = sign.map_or(0, |sign| sign.width + 5);
            if let Some(sign) = sign {
                sign.draw(picture, x, y + (10 - sign.height) / 2, paint);
            }
            text::words(picture, &name, x + wide, y, width - wide, quiet);
            return;
        }
        let left = 30;
        if let Some(sign) = sign {
            sign.draw(picture, x + (22 - sign.width) / 2, y + 4 + (28 - sign.height) / 2, paint);
        }
        text::line(picture, &name, x + left, y, false, quiet);
        text::words(picture, &words, x + left, y + ROW, width - left, bright);
    }

    /// The coins there are, and the pause sign.
    fn draw_head(&self, picture: &mut Picture, zones: &Zones) {
        let coin = zones.sign("coin");
        let words = format!("{} of {}", self.coins, self.all_coins);
        let (x, y) = (8, zones.top + 5);
        picture.fill(
            x - 2,
            y - 2,
            coin.width + 12 + text::width(&words, false),
            coin.height + 4,
            Tone::Night,
        );
        coin.draw(picture, x, y, Paint::default());
        text::line(picture, &words, x + coin.width + 6, y + coin.height / 2 - 5, false, Tone::Snow);
        let ([x, y], sign) = (pause(zones), zones.sign("pause"));
        picture.fill(x - 2, y - 2, sign.width + 4, sign.height + 4, Tone::Night);
        sign.draw(picture, x, y, Paint { ink: Some(Tone::Snow), ..Paint::default() });
    }

    fn draw_keys(&self, picture: &mut Picture, zones: &Zones) {
        let keys = self.keys();
        let count = keys.len();
        let now = self.time * 1000.;
        let all = places(zones, Main::Outside(count as i32), Row::None, &Told::default()).main;
        for (i, ((item, sign, word), place)) in keys.into_iter().zip(all).enumerate() {
            let pressed =
                self.finger.as_ref().is_some_and(|(finger, held, _)| !finger.drags && *held == Some(item));
            let touch = match () {
                () if pressed => key::Touch::Pressed,
                () if self.over == Some(item) => key::Touch::Over,
                () => key::Touch::None,
            };
            let is_main = i + 1 == count;
            let state = if is_main { key::State::Next } else { key::State::Ready };
            let form = if is_main { key::Form::Star } else { key::Form::Beside };
            let key = key::Key { sign, word, form, state, touch, dark: true, ms: now, ..key::Key::default() };
            let ms = self.flaps.ms(count - 1 - i, now);
            key.appear(picture, place, ms);
        }
    }

    fn draw(&mut self, picture: &mut Picture, shared: &Shared, zones: &Zones, space: &Space) {
        if self.pause.is_open() {
            self.draw_space(picture, zones, space, 0., true);
            return self.pause.draw(picture, shared, zones);
        }
        let dusk = self.dusk.map_or(0., |ms| 1. - (ms / DUSK).min(1.));
        self.draw_space(picture, zones, space, dusk * dusk * edge(zones), true);
        // On a flight names stand only where all suns are seen: nearer they would lie over each other.
        let camera = self.camera(space);
        let far = space.stand(At::Galaxies, 0.).zoom * 1.1;
        if self.flight.is_none_or(|flight| flight.over && camera.zoom < far) {
            if self.flight.is_none() {
                self.draw_corners(picture, space, &camera);
            }
            for (_, label) in self.labels(space, &camera) {
                label.draw(picture);
            }
        }
        if self.flight.is_none() && self.dusk.is_none() {
            if matches!(self.at, At::Planet(_)) {
                self.draw_name(picture, zones, space);
            }
            self.draw_about(picture, zones);
        }
        if self.dusk.is_none() {
            self.draw_head(picture, zones);
        }
        self.draw_keys(picture, zones);
    }

    /// Day comes from the planet that is near, and it goes to where the match has it. Gives where it leads in the end.
    fn leave(&mut self, ms: f64, picture: &mut Picture, zones: &Zones, space: &Space) -> Option<Go> {
        let mut leaves = self.leaves.take()?;
        leaves.ms += ms;
        let (ms, go) = (leaves.ms, leaves.go);
        self.draw_space(picture, zones, space, eased(ms) * edge(zones), false);
        if let Some(stage) = &mut leaves.stage {
            let [east, north] = self.near.turned.map(|far| far * (1. - eased(ms)));
            stage.aside(east, 0.);
            stage.tilt(north);
            nearer(stage, picture, zones, self.rests(zones), ms);
        }
        self.leaves = Some(leaves);
        (ms >= NEARER).then_some(go)
    }

    /// One planet more is painted for the first time: the one that is needed now, else one of this galaxy.
    fn prepare(&mut self, zones: &Zones, space: &Space) -> bool {
        let now = (self.flight.is_some() || matches!(self.at, At::Planet(_))).then_some(self.hand);
        let new = |planet: &usize| self.is_open(*planet) && !self.near.knows(*planet);
        let Some(planet) = now.into_iter().chain(self.mark()).chain(within(self.galaxy)).find(new) else {
            return false;
        };
        self.near.prepare(planet, stage(&self.worlds[planet]), space.grand, zones);
        true
    }

    fn name(&self, item: Item) -> String {
        let named =
            |item: Item| self.keys().iter().find(|(key, ..)| *key == item).map(|(.., word)| word.to_string());
        match item {
            Item::Planet(planet) => {
                let world = &self.worlds[planet];
                let stands = match world.stands {
                    Stands::Closed => "closed",
                    Stands::Open => "open",
                    Stands::Won => "won",
                    Stands::Hard => "won hard",
                };
                let gives = world.level.gives.as_deref().and_then(gift);
                let gives = gives.map_or(String::new(), |gift| format!(", gives {}", gift.name));
                let last = if is_final(world.level) { ", final" } else { "" };
                format!("{}{last}, {stands}{gives}", world.level.title)
            }
            Item::Galaxy(galaxy) => {
                let stands = if self.gates[galaxy].is_none() { "open" } else { "closed" };
                format!("{}, {stands}", galaxies()[galaxy].title)
            }
            _ => named(item).unwrap_or(format!("{item:?}")),
        }
    }
}

/// The planet as it stands on the map.
fn stage(world: &World) -> Stage {
    Stage::of(&world.state, races(world.level))
}

/// Pixels from corner to corner: so far day reaches at most.
fn edge(zones: &Zones) -> f64 {
    f64::from(zones.width).hypot(zones.height.into())
}

/// Whether this planet ends the story of its galaxy.
fn is_final(level: &Level) -> bool {
    galaxies().iter().any(|galaxy| galaxy.last() == level.id)
}

/// The upper left corner of the pause sign.
fn pause(zones: &Zones) -> [i32; 2] {
    [zones.width - 10 - zones.sign("pause").width, zones.top + 7]
}

fn sprite(sheet: Sheet, name: &str) -> &'static Sprite {
    sheet.sprite(name).expect("the file has this sprite")
}

/// The sign of what a planet gives. The end has none.
fn sign(level: &Level, big: bool) -> Option<&'static Sprite> {
    let word = level.gives.as_deref().filter(|word| *word != "end")?;
    Some(sprite(if big { Sheet::SignsBig } else { Sheet::Signs }, flat(word)))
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
                let held = held.filter(|item| !flies || !matches!(item, Item::Galaxy(_) | Item::Planet(_)));
                self.over = None;
                self.near.held = held.is_none() && matches!(self.at, At::Planet(_));
                self.finger = Some((Finger { id, from, drags: false }, held, from));
            }
            Input::Move { id, x, y } => {
                if let Some((finger, _, last)) = self.finger.as_mut().filter(|(finger, ..)| finger.id == id) {
                    let (x, y) = zones.pixel(x, y);
                    finger.go((x, y), &zones);
                    if self.near.held {
                        self.near.pull(x - last.0, y - last.1);
                    }
                    *last = (x, y);
                }
            }
            Input::Release { id, .. } | Input::Cancel { id } => {
                let Some((finger, held, _)) = self.finger.take_if(|(finger, ..)| finger.id == id) else {
                    return;
                };
                self.near.held = false;
                if let Some(item) = held.filter(|_| !finger.drags && matches!(input, Input::Release { .. })) {
                    self.tap(item, &zones, shared);
                }
            }
            Input::Hover { x, y } => {
                let item = self.under(&zones, zones.pixel(x, y));
                self.over = item.filter(|item| !matches!(item, Item::Galaxy(_) | Item::Planet(_)));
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
        let (zones, still) = (Zones::new(&shared.screen), shared.still);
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
        let needed = self.flight.is_some() || matches!(self.at, At::Planet(_));
        let painted = (needed || !busy) && self.prepare(&zones, &space);
        let fresh = shared.stale || moves || !still && self.rest <= 0.;
        if fresh {
            self.draw(picture, shared, &zones, &space);
            self.rest = 1. / BEATS[usize::from(matches!(self.at, At::Planet(_)))];
        }
        let next = match () {
            () if moves || painted => Some(0.),
            () => (!still).then_some(self.rest.max(0.001)),
        };
        Frame { fresh, next, go: self.go.take() }
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let zones = Zones::new(&shared.screen);
        if self.pause.is_open() {
            return self.pause.controls(shared, &zones);
        }
        let control = |item| Control { name: self.name(item), place: self.place(item, &zones), on: true };
        let coins = format!("Coins, {} of {}", self.coins, self.all_coins);
        let coins = Control { name: coins, place: [10, zones.top + 4, 40, 24], on: false };
        self.items().into_iter().map(control).chain([coins]).collect()
    }

    fn press(&mut self, shared: &mut Shared, control: usize) {
        if self.pause.is_open() {
            return crate::place::touch(self, shared, control);
        }
        // Not by its place: the planets go on.
        let item = self.items().get(control).copied();
        if let Some(item) = item.filter(|_| self.leaves.is_none()) {
            self.tap(item, &Zones::new(&shared.screen), shared);
        }
    }

    fn said(&self, shared: &Shared) -> Vec<String> {
        if self.pause.is_open() {
            return self.pause.said(shared);
        }
        let thing = match self.at {
            At::Galaxies => Item::Galaxy(self.galaxy),
            At::Planet(planet) => Item::Planet(planet),
            At::Sun(_) => self.mark().map_or(Item::Out, Item::Planet),
        };
        let [name, words] = self.about();
        let words = match (self.at, self.mark()) {
            (At::Planet(_), _) => vec![words.replace('|', " ")],
            (_, Some(planet)) => vec![self.worlds[planet].words.replace('|', " "), name, words],
            _ => vec![name, words],
        };
        let planet = if let Item::Planet(planet) = thing { self.worlds[planet].score } else { None };
        let score = planet.map(|score| format!("Score {score}"));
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

/// Nothing comes up any more.
fn rests(at: At, map: Map) -> Box<dyn Place> {
    let (galaxy, hand) = match at {
        At::Galaxies => (map.galaxy, map.hand),
        At::Sun(galaxy) => (galaxy, map.hand),
        At::Planet(planet) => (of(planet), planet),
    };
    Box::new(Map { at, galaxy, hand, flight: None, dusk: None, ..map })
}

pub(crate) const SCENES: &[Scene] = &[
    ("map", || rests(At::Sun(1), Map::new(&some()))),
    ("map-first", || rests(At::Sun(0), Map::new(&shown(0, 0)))),
    ("map-closed", || rests(At::Planet(18), Map::new(&shown(3, 1)))),
    ("map-all", || rests(At::Sun(5), Map::new(&shown(planets().len(), 12)))),
    ("space-sun", || rests(At::Sun(3), Map::new(&some()))),
    ("space-planet", || rests(At::Planet(8), Map::new(&some()))),
    ("pause-map", || rests(At::Sun(1), Map { pause: Pause::rests(true), ..Map::new(&some()) })),
    ("space-galaxies", || rests(At::Galaxies, Map::new(&some()))),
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
    const SCREENS: [Screen; 5] = [PHONE, SMALL, TABLET, DESKTOP, LOW];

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

    /// A finger on the middle of something.
    fn tap(all: &mut (Map, Shared, Picture), item: Item) {
        let (map, shared, _) = all;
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
            let mut all = begin(shown(4, 0), screen, Map::far);
            for (item, at) in [
                (Item::Galaxy(0), At::Sun(0)),
                (Item::Planet(2), At::Planet(2)),
                (Item::Out, At::Sun(0)),
                (Item::Out, At::Galaxies),
                (Item::Galaxy(2), At::Galaxies),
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
        let mut all = begin(shown(3, 0), DESKTOP, Map::far);
        assert!(!all.0.items().contains(&Item::Free));
        tap(&mut all, Item::Galaxy(5));
        assert!(all.0.shaken.is_some());
        assert_eq!(all.0.said(&all.1)[2], "Win 2 of Galena, Amber, Flint.|You have 0.");
        for (planet, words) in
            [(7, "Win The stolen base first."), (6, "Win The lookout and The quiet planet first.")]
        {
            all.0.fly(At::Planet(planet), &Zones::new(&DESKTOP));
            assert_eq!(all.0.said(&all.1)[1], words);
            assert_eq!(all.0.items(), [Item::Out, Item::Pause]);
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
                flew |= map.flight.is_some_and(|flight| flight.over);
            }
            assert_eq!((flew, map.at, map.mark()), (over, At::Sun(of(won)), Some(won)));
        }
    }

    #[test]
    fn arrows_lead_to_everything_and_the_way_out_is_the_title() {
        let mut all = begin(shown(3, 0), PHONE, Map::far);
        let mut seen = Vec::new();
        for _ in galaxies() {
            key(&mut all, Key::Right);
            seen.push(all.0.galaxy);
        }
        seen.sort_unstable();
        assert_eq!(seen, [0, 1, 2, 3, 4, 5]);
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
    fn a_finger_turns_the_planet_that_is_near() {
        let (mut map, mut shared, mut picture) = begin(shown(1, 0), PHONE, Map::near);
        let before = map.near.turned;
        map.input(&mut shared, Input::Press { id: 1, x: 390., y: 600. });
        map.input(&mut shared, Input::Move { id: 1, x: 240., y: 600. });
        map.frame(&mut shared, 0.02, &mut picture);
        map.input(&mut shared, Input::Release { id: 1, x: 240., y: 600. });
        assert!(map.near.turned[0] > before[0] + 15., "{:?}", map.near.turned);
        assert_eq!((map.at, map.near.held), (At::Planet(1), false));
    }

    /// With all scores, all around the sun.
    #[test]
    fn no_name_lies_over_a_name_a_planet_or_a_sun() {
        let over =
            |[a, b, c, d]: [i32; 4], [x, y, w, h]: [i32; 4]| a < x + w && x < a + c && b < y + h && y < b + d;
        let mut faults = std::collections::BTreeMap::new();
        for screen in SCREENS {
            let (mut map, ..) = begin(shown(planets().len(), 0), screen, Map::far);
            let zones = Zones::new(&screen);
            let space = map.space(&zones);
            let all = (0..galaxies().len()).map(At::Sun).chain([At::Galaxies]);
            for (at, turn) in all.flat_map(|at| (0..150).map(move |turn| (at, turn))) {
                (map.at, map.time) = (at, f64::from(turn));
                let camera = space.stand(at, map.time);
                let labels = map.labels(&space, &camera);
                let mut taken: Vec<[i32; 4]> = map.things().map(|item| map.place(item, &zones)).collect();
                if let At::Sun(galaxy) = at {
                    let ([x, y], far) = (space.seen(&camera, space.sun(galaxy)), space.glow(1.) as i32);
                    taken.push([x - far, y - far * 4 / 5, 2 * far, 2 * far * 4 / 5]);
                } else {
                    // A sun of the map is smaller than what a finger hits.
                    taken
                        .iter_mut()
                        .for_each(|[x, y, w, h]| (*x, *y, *w, *h) = (*x + 5, *y + 4, *w - 10, *h - 8));
                }
                taken.push(map.place(Item::Pause, &zones));
                for (i, (item, label)) in labels.iter().enumerate() {
                    let [x, y, wide, high] = label.place;
                    let mut fault = |what: String| {
                        faults.entry(format!("{item:?} {at:?} {}", screen.width)).or_insert((turn, what));
                    };
                    let [_, top, width, _] = space.window;
                    let floor = if zones.upright { Map::plate(&zones)[1] } else { zones.height };
                    if x < 2 || x + wide > width - 2 || y < top - 4 || y + high > floor {
                        fault(format!("{:?} lies over the edge", label.place));
                    }
                    for other in taken.iter().chain(labels[..i].iter().map(|(_, label)| &label.place)) {
                        if over(label.place, *other) {
                            fault(format!("{:?} lies over {other:?}", label.place));
                        }
                    }
                }
            }
        }
        assert!(faults.is_empty(), "{faults:#?}");
    }

    #[test]
    fn the_words_about_every_planet_have_room() {
        for screen in SCREENS {
            let (mut map, ..) = begin(shown(0, 0), screen, Map::far);
            let zones = Zones::new(&screen);
            let [_, y, width, high] = Map::plate(&zones);
            let main = places(&zones, Main::Outside(3), Row::None, &Told::default()).main;
            for (planet, at) in (0..planets().len()).map(|planet| (planet, At::Planet(planet))) {
                map.at = at;
                for words in [planets()[planet].card.clone().unwrap_or_default(), map.about()[1].clone()] {
                    let room = if zones.upright { width - 30 } else { width };
                    let rows = text::rows(&words, room) + if zones.upright { 1 } else { 2 };
                    let floor = if zones.upright { y + high } else { main[0][1] };
                    assert!(y + rows * ROW <= floor + 2, "{words} at {screen:?}");
                }
            }
        }
    }
}
