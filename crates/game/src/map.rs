//! The map: the galaxies of the campaign on a trunk of light, their planets, and what each of them gives.

use std::f64::consts::TAU;

use kit::column::{self, Column, Piece, State as Look, Tag};
use kit::sprite::{Look as Tones, Paint, Sheet, Sprite};
use kit::{Picture, Tone, motion, plate, text};
use rules::{Cover, Galaxy, Level, Skill, State, Tile, TileId, galaxies, neighbours, planets};

use crate::ball::{self, Ball, Spot};
use crate::free::{Finger, NEARER, RADIUS, SUNK, eased, inside, nearer, races};
use crate::match_::{PLAYER, played};
use crate::place::{Frame, Go, Place, Shared};
use crate::play::ending::gift;
use crate::play::hud::Zones;
use crate::play::pause::{Pause, Paused};
use crate::play::skills::drawing;
use crate::play::stage::Stage;
use crate::save::Save;
use crate::scenes::Scene;
use crate::{Control, Input, Key, Sound};

/// Pixels from the end of the map to the middle of the first galaxy, and from one to the next. Upright, lying.
const FIRST: [i32; 2] = [90, 78];
const NEXT: [i32; 2] = [192, 166];
/// The two radii of an orbit.
const ORBIT: [[f64; 2]; 2] = [[52., 50.], [48., 48.]];
/// From one coin to the next.
const COIN: i32 = 9;
/// Pixels from the tip to the foot of the point that says there is more.
const POINT: i32 = 6;
/// Milliseconds the light takes to a planet. To a galaxy it takes twice as long.
const LIGHT: f64 = 400.;
/// So far below the edge a column has nothing left to see.
const GONE: i32 = 50;
/// Pixels for a notch of a wheel.
const NOTCH: f32 = 32.;

/// What can be tapped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Planet(usize),
    Free,
    Hard,
    Play,
    Pause,
}

/// As Tab goes through them.
const COLUMNS: [Item; 4] = [Item::Play, Item::Hard, Item::Free, Item::Pause];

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
    galaxy: usize,
    stands: Stands,
    /// As its ball shows it.
    state: State,
    /// Of the best win.
    score: Option<u32>,
    /// What waits there, or how it can be opened.
    words: String,
}

/// What the last win opened, and for how many milliseconds it has been shown.
struct News {
    planets: Vec<usize>,
    ms: f64,
}

struct Leaves {
    go: Go,
    /// The planet that comes near.
    stage: Option<Stage>,
    ms: f64,
}

pub(crate) struct Map {
    worlds: Vec<World>,
    coins: u32,
    all_coins: u32,
    free: bool,
    /// The planet in hand, and the one the map comes from.
    hand: usize,
    from: usize,
    /// How far the map is pulled, where it goes by itself, and parts of a picture that are left over.
    at: Option<f64>,
    to: Option<f64>,
    rest: f64,
    /// Drawn once for each shape of the screen.
    balls: Option<(bool, Vec<Vec<Spot>>)>,
    news: Option<News>,
    /// Milliseconds since the columns began to rise.
    ms: f64,
    /// The finger, what it holds, and how far the map was pulled then.
    finger: Option<(Finger, Option<Item>, f64)>,
    /// Under the pointer or with the focus of the keys.
    over: Option<Item>,
    shaken: Option<(Item, f64)>,
    /// How to open what was tapped.
    missing: Option<String>,
    pause: Pause,
    leaves: Option<Leaves>,
    go: Option<Go>,
}

/// Where everything stands on a screen while the map is not pulled.
struct Plan {
    upright: bool,
    /// What is seen of the map, and the plate of the planet in hand.
    window: [i32; 4],
    plate: [i32; 4],
    /// Where the trunk lies, and the suns on it.
    middle: i32,
    suns: Vec<[i32; 2]>,
    /// The middle of each planet and its radius.
    planets: Vec<[i32; 3]>,
    /// How far the map can be pulled.
    most: i32,
}

/// Where a planet stands on the orbit of its galaxy, in degrees, clockwise from the right: the entrance where the light
/// comes in, the final planet where it goes on, the others at the sides.
fn turn(upright: bool, level: &Level) -> f64 {
    let (first, sides, last) = if upright { (90., [180., 0.], -90.) } else { (180., [-90., 90.], 0.) };
    let galaxy = &galaxies()[of(level)];
    let begins = |level: &&Level| level.after.is_empty() && galaxy.planets.contains(&level.id);
    let entrance = planets().iter().find(begins).filter(|_| planets().iter().filter(begins).count() == 1);
    let is_entrance = |id: &u32| entrance.is_some_and(|entrance| entrance.id == *id);
    let mut between = galaxy.planets.iter().filter(|id| **id != galaxy.last() && !is_entrance(id));
    match between.position(|id| *id == level.id) {
        Some(at) => sides[at % 2],
        None if level.id == galaxy.last() => last,
        None => first,
    }
}

fn on_orbit(upright: bool, [x, y]: [i32; 2], degrees: f64) -> [i32; 2] {
    let ([wide, high], (sin, cos)) = (ORBIT[usize::from(!upright)], degrees.to_radians().sin_cos());
    [x + (wide * cos).round() as i32, y + (high * sin).round() as i32]
}

/// The galaxy of a planet of the map.
fn of(level: &Level) -> usize {
    let holds = |galaxy: &Galaxy| galaxy.planets.contains(&level.id);
    galaxies().iter().position(holds).expect("every planet of the map has a galaxy")
}

impl Plan {
    fn new(zones: &Zones) -> Self {
        let Zones { width, height, upright, .. } = *zones;
        let up = column::up(zones.big, zones.bottom);
        let (window, plate) = if upright {
            let (wide, y) = ((width - 8).min(320), height - up - 108);
            let top = zones.top + 26;
            ([0, top, width, y - top], [(width - wide) / 2, y, wide, 66])
        } else {
            let y = height - zones.bottom - 63;
            ([0, 20, width, y - 20], [60, y, width - 174, 60])
        };
        let middle = if upright { width / 2 } else { window[1] + (window[3] - 9) / 2 };
        let mut plan = Self { upright, window, plate, middle, suns: vec![], planets: vec![], most: 0 };
        let which = usize::from(!upright);
        let along = |i: usize| FIRST[which] + i as i32 * NEXT[which];
        let end = window[1] + window[3];
        let sun = |i| if upright { [middle, end - along(i)] } else { [along(i), middle] };
        plan.suns = (0..galaxies().len()).map(sun).collect();
        let planet = |level: &Level| {
            let [x, y] = on_orbit(upright, plan.suns[of(level)], turn(upright, level));
            [x, y, 2 * level.first.n as i32 + if upright { 7 } else { 5 }]
        };
        plan.planets = planets().iter().map(planet).collect();
        let long = along(galaxies().len() - 1) + FIRST[which] - if upright { window[3] } else { width };
        plan.most = long.max(0);
        plan
    }

    /// Whether the plate has room for words beside what the planet gives.
    fn broad(&self) -> bool {
        !self.upright && self.plate[2] >= 290
    }

    /// How wide the words on the plate can be.
    fn words(&self, level: &Level) -> i32 {
        let gives = level.gives.as_deref().and_then(gift).map_or(0, |_| if self.broad() { 109 } else { 65 });
        self.plate[2] - gives - 12
    }

    /// Pixels to the right and down when the map is pulled so far.
    fn pulled(&self, at: f64) -> [i32; 2] {
        let at = at.round() as i32;
        if self.upright { [0, at] } else { [-at, 0] }
    }

    /// Pulled by the least that shows this planet and, where there is room, its whole galaxy.
    fn bring(&self, at: f64, planet: usize) -> f64 {
        let [_, top, width, height] = self.window;
        let sun = self.suns[of(&planets()[planet])];
        let [x, y, radius] = self.planets[planet];
        let pull = |at: f64, [x, y]: [i32; 2], before: i32, behind: i32| {
            let (least, most) = if self.upright {
                (top + before - y, top + height - behind - y)
            } else {
                (x + behind - width, x - before)
            };
            at.max(least.into()).min(most.into())
        };
        let at = pull(at, sun, FIRST[usize::from(!self.upright)] - 14, FIRST[usize::from(!self.upright)]);
        pull(at, [x, y], radius + 10, radius + 24).clamp(0., self.most.into())
    }
}

impl News {
    /// Whether this galaxy has just opened.
    fn opens(&self, galaxy: usize) -> bool {
        let begins = |level: &Level| level.after.is_empty() && of(level) == galaxy;
        self.planets.iter().any(|planet| begins(&planets()[*planet]))
    }

    /// Whether this planet still waits for its colours.
    fn hides(&self, planet: usize) -> bool {
        let long = if planets()[planet].after.is_empty() { 2. * LIGHT } else { LIGHT };
        self.planets.contains(&planet) && self.ms < long
    }

    fn done(&self) -> bool {
        self.ms >= 2. * LIGHT
    }
}

/// How a closed planet can be opened.
fn how(save: &Save, level: &Level) -> String {
    let galaxy = &galaxies()[of(level)];
    let title = |id: &u32| planets().iter().find(|planet| planet.id == *id).map(|planet| &planet.title[..]);
    if !level.after.is_empty() {
        let won = |id: &&u32| planets().iter().any(|planet| planet.id == **id && save.has_won(planet));
        let missing: Vec<&str> = level.after.iter().filter(|id| !won(id)).filter_map(title).collect();
        return format!("Win {} first.", missing.join(" and "));
    }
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

impl Map {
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
            World { level, galaxy: of(level), stands, state: save.stands(level).clone(), score, words }
        };
        let hand = next(shared);
        let place = |id: &u32| planets().iter().position(|planet| planet.id == *id);
        let news: Vec<usize> = save.opened.iter().filter_map(place).collect();
        let from = shared.last.as_ref().and_then(place).filter(|_| !news.is_empty());
        Self {
            worlds: planets().iter().map(world).collect(),
            coins: save.coins(),
            all_coins: planets().iter().map(|planet| planet.coins + 1).sum::<u32>() + save.coins_kept(),
            free: save.given().contains(&"free"),
            hand,
            from: from.unwrap_or(hand),
            at: None,
            to: None,
            rest: 0.,
            balls: None,
            news: (!news.is_empty()).then_some(News { planets: news, ms: 0. }),
            ms: 0.,
            finger: None,
            over: None,
            shaken: None,
            missing: None,
            pause: Pause::default(),
            leaves: None,
            go: None,
        }
    }

    /// The planet in hand as it stands on the map.
    pub fn stage(&self) -> Stage {
        let World { level, state, .. } = &self.worlds[self.hand];
        Stage::of(state, races(level))
    }

    /// The square it lies in as `place::square` gives one.
    pub fn rests(&self, zones: &Zones) -> [i32; 3] {
        let plan = Plan::new(zones);
        let at = self.at.unwrap_or(plan.bring(0., self.hand));
        let ([x, y, radius], [right, down]) = (plan.planets[self.hand], plan.pulled(at));
        let size = (f64::from(radius) / RADIUS).round() as i32;
        [x + right - size / 2, y + down - size / 2, size]
    }

    /// Whether this column can do something.
    fn can(&self, item: Item) -> bool {
        match item {
            Item::Free => self.free,
            Item::Hard => self.worlds[self.hand].stands >= Stands::Won,
            Item::Play => self.worlds[self.hand].stands > Stands::Closed,
            Item::Planet(_) | Item::Pause => true,
        }
    }

    /// Left edge and height of a column at rest.
    fn stand(&self, item: Item, zones: &Zones) -> (i32, i32) {
        let x = match item {
            Item::Free => 0,
            Item::Hard => zones.width - 2 * column::WIDTH,
            _ => zones.width - column::WIDTH,
        };
        let height = if self.can(item) { column::up } else { column::down };
        (x, height(zones.big, zones.bottom))
    }

    /// Where a finger hits it.
    fn place(&self, item: Item, zones: &Zones, plan: &Plan) -> [i32; 4] {
        match item {
            Item::Planet(planet) => {
                let [x, y, radius] = plan.planets[planet];
                let [right, down] = plan.pulled(self.at.unwrap_or(0.));
                [x + right - radius, y + down - radius, 2 * radius + 1, 2 * radius + 19]
            }
            Item::Pause => {
                let sign = zones.sign("pause");
                let [x, y] = pause(zones);
                column::finger([x, y, sign.width, sign.height], zones.points)
            }
            _ => {
                let (x, height) = self.stand(item, zones);
                column::place(&Picture::new(0, zones.height as usize, Tone::Glacier), x, height)
            }
        }
    }

    fn under(&self, zones: &Zones, plan: &Plan, spot: (i32, i32)) -> Option<Item> {
        if let Some(item) = COLUMNS.into_iter().find(|item| inside(self.place(*item, zones, plan), spot)) {
            return Some(item);
        }
        if inside(plan.plate, spot) || !inside(plan.window, spot) {
            return None;
        }
        // Its coins belong to a planet too.
        let [right, down] = plan.pulled(self.at.unwrap_or(0.));
        let away = |[x, y, radius]: [i32; 3]| {
            let below = spot.1 - y - down;
            let below = if below > 0 { (below - 14).max(0) } else { below };
            f64::from(spot.0 - x - right).hypot(below.into()) - f64::from(radius)
        };
        let reach = |radius: i32| (22. / f64::from(zones.points) - f64::from(radius)).max(8.);
        (0..plan.planets.len())
            .filter(|planet| away(plan.planets[*planet]) <= reach(plan.planets[*planet][2]))
            .min_by(|a, b| away(plan.planets[*a]).total_cmp(&away(plan.planets[*b])))
            .map(Item::Planet)
    }

    fn choose(&mut self, planet: usize, plan: &Plan, shared: &mut Shared) {
        self.hand = planet;
        self.missing = None;
        self.to = self.at.map(|at| plan.bring(at, planet));
        shared.output.sounds.push(Sound::Choose);
    }

    fn tap(&mut self, item: Item, zones: &Zones, shared: &mut Shared) {
        self.missing = None;
        let level = self.worlds[self.hand].level;
        match item {
            Item::Planet(planet) if planet != self.hand => {
                return self.choose(planet, &Plan::new(zones), shared);
            }
            Item::Planet(_) => return self.tap(Item::Play, zones, shared),
            Item::Pause => self.pause.open_on_map(),
            _ if !self.can(item) => {
                self.missing = match item {
                    Item::Free => {
                        planets().iter().find(|p| p.gives.as_deref() == Some("free")).map(|p| first(p.id))
                    }
                    Item::Hard if self.can(Item::Play) => Some(first(level.id)),
                    _ => None,
                };
                self.shaken = Some((item, 0.));
                shared.output.sounds.push(Sound::No);
                return;
            }
            Item::Free => self.leaves = Some(Leaves { go: Go::Free, stage: None, ms: 0. }),
            Item::Hard | Item::Play => {
                let hard = item == Item::Hard;
                let left = shared.save.playing.as_ref().filter(|game| {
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
        }
        shared.output.sounds.push(Sound::Tap);
        self.finger = None;
    }

    /// The nearest planet in a direction, rather straight on than to the side.
    fn beside(&self, plan: &Plan, [right, down]: [i32; 2]) -> Option<usize> {
        let [x, y, _] = plan.planets[self.hand];
        let far = |planet: &usize| {
            let (a, b) = (plan.planets[*planet][0] - x, plan.planets[*planet][1] - y);
            let (along, aside) = (a * right + b * down, (a * down).abs() + (b * right).abs());
            (along > 5).then_some(along + 2 * aside)
        };
        (0..plan.planets.len()).filter(|planet| far(planet).is_some()).min_by_key(far)
    }

    fn key(&mut self, key: Key, zones: &Zones, shared: &mut Shared) {
        let plan = Plan::new(zones);
        let mut go = |way| {
            self.over = None;
            if let Some(planet) = self.beside(&plan, way) {
                self.choose(planet, &plan, shared);
            }
        };
        match key {
            Key::Left => go([-1, 0]),
            Key::Right => go([1, 0]),
            Key::Up => go([0, -1]),
            Key::Down => go([0, 1]),
            Key::Next => {
                let now = COLUMNS.iter().position(|item| self.over == Some(*item));
                self.over = Some(COLUMNS[now.map_or(0, |now| (now + 1) % COLUMNS.len())]);
            }
            Key::Accept => {
                let focus = self.over.filter(|item| COLUMNS.contains(item));
                self.tap(focus.unwrap_or(Item::Play), zones, shared);
            }
            Key::Hard => self.tap(Item::Hard, zones, shared),
            Key::Back => self.go = Some(Go::Title),
            Key::Undo | Key::End | Key::Whole => {}
        }
    }

    /// Goes on by some milliseconds. True if something moved.
    fn step(&mut self, ms: f64, still: bool, plan: &Plan) -> bool {
        let at = *self.at.get_or_insert_with(|| {
            self.to = Some(plan.bring(0., self.hand));
            plan.bring(0., self.from)
        });
        if still {
            let moved =
                self.ms.is_finite() || self.to.is_some() || self.shaken.is_some() || self.news.is_some();
            (self.at, self.ms) = (Some(self.to.take().unwrap_or(at)), f64::INFINITY);
            (self.shaken, self.news) = (None, None);
            return moved;
        }
        let rises = self.ms < 160. + 2. * motion::RISE_NEXT;
        self.ms += ms;
        let shakes = self.shaken.is_some();
        self.shaken = self.shaken.map(|(item, before)| (item, before + ms)).filter(|(_, ms)| *ms < 240.);
        let goes = self.to.is_some();
        if let Some(to) = self.to {
            self.rest += ms * 0.06;
            let steps = (self.rest + 1e-6).floor().min(60.);
            self.rest = (self.rest - steps).clamp(0., 1.);
            let at = (0..steps as u32).fold(at, |at, _| motion::follow(at, to));
            self.at = Some(at);
            self.to = self.to.filter(|to| *to != at);
        } else if let Some(news) = &mut self.news {
            news.ms += ms;
            self.news.take_if(|news| news.done());
            return true;
        }
        rises || shakes || goes
    }

    fn balls(&mut self, plan: &Plan) {
        if self.balls.as_ref().is_some_and(|(upright, _)| *upright == plan.upright) {
            return;
        }
        let grounds: Vec<(usize, Ball)> = (2..=6).map(|n| (n, Ball::new(n))).collect();
        let ball = |(world, [.., radius]): (&World, &[i32; 3])| {
            let (_, ground) = grounds.iter().find(|(n, _)| *n == world.state.n).expect("planets have 2 to 6");
            ground.spots(&world.state, ball::opens(&world.state, ground), *radius)
        };
        self.balls = Some((plan.upright, self.worlds.iter().zip(&plan.planets).map(ball).collect()));
    }

    /// Whether something of this galaxy can be played.
    fn lit(&self, galaxy: usize) -> bool {
        self.worlds.iter().any(|world| world.galaxy == galaxy && world.stands > Stands::Closed)
    }

    fn draw_map(&self, picture: &mut Picture, plan: &Plan, at: f64) {
        let ([right, down], upright) = (plan.pulled(at), plan.upright);
        let moved = |[x, y]: [i32; 2]| [x + right, y + down];
        let light = Tone::side(PLAYER as u8);
        let orbit = ORBIT[usize::from(!upright)];
        for (galaxy, one) in galaxies().iter().enumerate() {
            let sun = moved(plan.suns[galaxy]);
            let news = self.news.as_ref().filter(|news| news.opens(galaxy));
            if let Some(before) = galaxy.checked_sub(1) {
                // The light goes from the end of one galaxy to the next.
                let ways = if upright { [-90., 90.] } else { [0., 180.] };
                let from = on_orbit(upright, moved(plan.suns[before]), ways[0]);
                let to = on_orbit(upright, sun, ways[1]);
                line(picture, from, to, Tone::Shade, true);
                let part = news.map_or(1., |news| (news.ms / LIGHT / 2.).min(1.));
                let way = |i: usize| from[i] + (f64::from(to[i] - from[i]) * part).round() as i32;
                if self.lit(galaxy) {
                    line(picture, from, [way(0), way(1)], light, false);
                }
            }
            let open = self.lit(galaxy) && news.is_none();
            circle(picture, sun, orbit, if open { Tone::Snow } else { Tone::Shade }, !open);
            draw_sun(picture, sun, open);
            let ink = if open { Tone::Night } else { Tone::Shade };
            text::centred(picture, &one.title, sun[0], sun[1] + 18, false, ink);
        }
        self.draw_news(picture, plan, [right, down]);
        for planet in 0..self.worlds.len() {
            self.draw_planet(picture, planet, plan, [right, down]);
        }
    }

    /// Light runs along the orbit from the planets that were won to the one they open.
    fn draw_news(&self, picture: &mut Picture, plan: &Plan, [right, down]: [i32; 2]) {
        let Some(news) = &self.news else { return };
        for level in news.planets.iter().map(|planet| self.worlds[*planet].level) {
            let [x, y] = plan.suns[of(level)];
            for before in planets().iter().filter(|before| level.after.contains(&before.id)) {
                let [from, to] = [before, level].map(|level| turn(plan.upright, level));
                let way = (to - from + 540.) % 360. - 180.;
                for step in 0..=100 {
                    let degrees = from + way * (news.ms / LIGHT).min(1.) * f64::from(step) / 100.;
                    let [x, y] = on_orbit(plan.upright, [x + right, y + down], degrees);
                    picture.set(x, y, Tone::side(PLAYER as u8));
                }
            }
        }
    }

    /// Its ball, its coins and the sign of what it gives.
    fn draw_planet(&self, picture: &mut Picture, planet: usize, plan: &Plan, [right, down]: [i32; 2]) {
        let world = &self.worlds[planet];
        let [x, y, radius] = plan.planets[planet];
        let (x, y) = (x + right, y + down);
        // The final one has a ring of its own, inside those of the hand.
        let ring = if is_final(world.level) { 2 } else { 0 };
        let around = radius + 4 + ring;
        for row in -around..=around {
            let wide = f64::from(around * around - row * row).sqrt() as i32;
            picture.fill(x - wide, y + row, 2 * wide + 1, 1, Tone::Glacier);
        }
        let closed =
            world.stands == Stands::Closed || self.news.as_ref().is_some_and(|news| news.hides(planet));
        match &self.balls {
            Some((_, balls)) if !closed => ball::draw(picture, &balls[planet], [x, y]),
            _ => ball::draw(picture, &ball::closed(radius), [x, y]),
        }
        if is_final(world.level) {
            let tone = if closed { Tone::Shade } else { Tone::Snow };
            circle(picture, [x, y], [f64::from(radius + 5); 2], tone, false);
        }
        let hand = planet == self.hand;
        for far in [5, 7].into_iter().filter(|_| hand) {
            circle(picture, [x, y], [f64::from(radius + far + ring); 2], Tone::Night, false);
        }
        let sign = sign(world.level);
        let coins = world.level.coins as i32 * COIN + 11;
        let wide = coins + sign.map_or(0, |sign| 3 + sign.width);
        let (left, top) = (x - wide / 2, y + radius + ring + if hand { 10 } else { 6 });
        picture.fill(left - 2, top - 1, wide + 4, 14, Tone::Glacier);
        self.draw_coins(picture, world, [left, top], COIN);
        if let Some(sign) = sign {
            let (ink, look) = match world.stands {
                _ if closed => (Tone::Shade, Tones::Off),
                Stands::Open | Stands::Closed => (Tone::Snow, Tones::Plain),
                Stands::Won | Stands::Hard => (Tone::side(PLAYER as u8), Tones::Learnt),
            };
            let own = matches!(sign.name, "rank-2" | "rank-3" | "energy" | "ore");
            let paint = Paint { side: PLAYER as u8, look, ink: (!own).then_some(ink) };
            sign.draw(picture, left + coins + 3, top + (12 - sign.height) / 2, paint);
        }
    }

    /// Those it has given and those it still has. The last one is that of hard.
    fn draw_coins(&self, picture: &mut Picture, world: &World, [x, y]: [i32; 2], step: i32) {
        for coin in 0..=world.level.coins {
            let given = world.stands >= if coin == world.level.coins { Stands::Hard } else { Stands::Won };
            let coin_sign = sprite(Sheet::Signs, if given { "coin" } else { "coin-none" });
            coin_sign.draw(picture, x + coin as i32 * step, y, Paint::default());
        }
    }

    fn draw_plate(&self, picture: &mut Picture, plan: &Plan) {
        let ([x, y, width, height], world) = (plan.plate, &self.worlds[self.hand]);
        plate::plate(picture, plan.plate);
        if let Some(score) = world.score {
            tab(picture, [x, y], None, &format!("Score {score}"));
        }
        let (title, big) = (&world.level.title, fits(world.level, plan.words(world.level), true));
        text::line(picture, title, x + 8, y + if big { 7 } else { 13 }, big, Tone::Night);
        self.draw_coins(picture, world, [x + 13 + text::width(title, big), y + 12], 12);
        let words = self.missing.as_ref().unwrap_or(&world.words);
        text::words(picture, words, x + 8, y + 31, plan.words(world.level), Tone::Night);
        let Some(gift) = world.level.gives.as_deref().and_then(gift) else { return };
        let broad = plan.broad();
        let left = x + width - if broad { 104 } else { 60 };
        picture.fill(left - 5, y, 1, height, Tone::Night);
        let get = if world.stands >= Stands::Won { "You have" } else { "You get" };
        if broad {
            gift.top(picture, left, y + height - 7);
            text::line(picture, get, left + 56, y + 21, false, Tone::Shade);
            text::line(picture, gift.name, left + 56, y + 35, false, Tone::Night);
        } else {
            gift.top(picture, left, y + height - 19);
            tab(picture, [left - 5, y], Some(65), get);
            text::centred(picture, gift.name, left + 26, y + height - 12, false, Tone::Night);
        }
    }

    /// The coins there are, and the pause sign.
    fn draw_head(&self, picture: &mut Picture, zones: &Zones) {
        let (all, coins) = (self.all_coins, self.coins);
        let coin = zones.sign("coin");
        if zones.big {
            coin.draw(picture, 10, zones.top + 4, Paint::default());
            text::line(picture, &coins.to_string(), 37, zones.top + 6, true, Tone::Night);
            let after = 40 + text::width(&coins.to_string(), true);
            text::line(picture, &format!("of {all}"), after, zones.top + 14, false, Tone::Night);
        } else {
            coin.draw(picture, 10, zones.top + 6, Paint::default());
            text::line(picture, &format!("{coins} of {all}"), 25, zones.top + 7, false, Tone::Night);
        }
        let [x, y] = pause(zones);
        zones.sign("pause").draw(picture, x, y, Paint::default());
    }

    /// `sinks`: milliseconds since they began to go.
    fn draw_columns(&self, picture: &mut Picture, zones: &Zones, sinks: Option<f64>) {
        for (i, (item, sign, word)) in
            [(Item::Free, "planets", "Free"), (Item::Hard, "hard", "Hard"), (Item::Play, "play", "Play")]
                .into_iter()
                .enumerate()
        {
            let (x, rests) = self.stand(item, zones);
            let way = rests + GONE;
            let mut high = match sinks {
                Some(ms) => motion::sink(ms, way) - GONE,
                None => motion::rise(self.ms - i as f64 * motion::RISE_NEXT, way) - GONE,
            };
            let can = self.can(item);
            high += match &self.finger {
                Some((finger, held, _)) if can && !finger.drags && *held == Some(item) => column::PRESSED,
                _ if self.over == Some(item) => column::OVER,
                _ => 0,
            };
            let ring = can && item == Item::Play;
            let shake =
                self.shaken.filter(|(shaken, _)| *shaken == item).map_or(0, |(_, ms)| motion::shake(ms));
            Column {
                sign: Some(sprite(Sheet::SignsBig, sign)),
                state: if can { Look::Ready } else { Look::Dark },
                ring,
                light: if ring { high } else { 0 },
                tag: Some(Tag { price: vec![Piece::small(word)], change: Vec::new() }),
                ..Column::new(sprite(Sheet::Tiles, "plain"), zones.big)
            }
            .draw(picture, x + shake, high);
        }
    }

    /// The map from below `top` down to its plate.
    fn draw_ground(&self, picture: &mut Picture, zones: &Zones, plan: &Plan, top: i32) {
        picture.tones.fill(Tone::Glacier);
        self.draw_map(picture, plan, self.at.unwrap_or(0.));
        let [_, from, width, height] = plan.window;
        picture.fill(0, 0, width, top, Tone::Glacier);
        picture.fill(0, from + height, width, zones.height - from - height, Tone::Glacier);
        // More of the map lies on: a point where it can be pulled from.
        if self.at.unwrap_or(0.) < f64::from(plan.most) {
            for i in 0..POINT {
                let [x, y, wide, high] = if plan.upright {
                    [plan.middle - i, top - 2 - POINT + i, 2 * i + 1, 1]
                } else {
                    [width - 2 - i, plan.middle - i, 1, 2 * i + 1]
                };
                picture.fill(x, y, wide, high, Tone::Snow);
            }
        }
    }

    fn draw(&self, picture: &mut Picture, shared: &Shared, zones: &Zones, plan: &Plan) {
        if self.pause.is_open() {
            let head = zones.top + if zones.upright { 40 } else { 32 };
            self.draw_ground(picture, zones, plan, head);
            return self.pause.draw(picture, shared, zones);
        }
        self.draw_ground(picture, zones, plan, plan.window[1]);
        self.draw_head(picture, zones);
        self.draw_plate(picture, plan);
        self.draw_columns(picture, zones, None);
    }

    /// The columns sink, and the planet in hand comes to where the match has it. Gives where it leads once it is there.
    fn leave(&mut self, ms: f64, picture: &mut Picture, zones: &Zones, plan: &Plan) -> Option<Go> {
        let mut leaves = self.leaves.take()?;
        leaves.ms += ms;
        let (ms, go) = (leaves.ms, leaves.go);
        if ms < SUNK || leaves.stage.is_none() {
            self.draw_ground(picture, zones, plan, plan.window[1]);
        } else {
            picture.tones.fill(Tone::Glacier);
        }
        if let Some(stage) = &mut leaves.stage {
            // A match that was left opens near.
            stage.aside(0., if go == Go::Left { eased(ms) } else { 0. });
            nearer(stage, picture, zones, self.rests(zones), ms);
        }
        self.draw_columns(picture, zones, Some(ms));
        let long = if leaves.stage.is_some() { NEARER } else { SUNK };
        self.leaves = Some(leaves);
        (ms >= long).then_some(go)
    }

    fn name(&self, item: Item) -> String {
        let Item::Planet(planet) = item else { return format!("{item:?}") };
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

    fn items(&self) -> impl Iterator<Item = Item> {
        (0..self.worlds.len()).map(Item::Planet).chain(COLUMNS)
    }
}

/// Whether its name in big or small letters and its coins have room beside each other.
fn fits(level: &Level, room: i32, big: bool) -> bool {
    text::width(&level.title, big) + 5 + 12 * (level.coins as i32 + 1) <= room
}

/// Whether this planet ends the story of its galaxy.
fn is_final(level: &Level) -> bool {
    galaxies()[of(level)].last() == level.id
}

/// The upper left corner of the pause sign.
fn pause(zones: &Zones) -> [i32; 2] {
    [zones.width - 10 - zones.sign("pause").width, zones.top + 7]
}

/// Words on the upper edge of a plate, as one with it: where there is no room inside. As wide as its words, or as told.
fn tab(picture: &mut Picture, [x, y]: [i32; 2], wide: Option<i32>, words: &str) {
    let wide = wide.unwrap_or(text::width(words, false) + 14);
    plate::plate(picture, [x, y - 15, wide, 16]);
    picture.fill(x + 1, y, wide - 2, 1, Tone::Snow);
    text::centred(picture, words, x + wide / 2, y - 9, false, Tone::Night);
}

fn sprite(sheet: Sheet, name: &str) -> &'static Sprite {
    sheet.sprite(name).expect("the file has this sprite")
}

/// The small sign of what a planet gives: that of the skill, or of free play. The end has none.
fn sign(level: &Level) -> Option<&'static Sprite> {
    let word = level.gives.as_deref().filter(|word| *word != "end")?;
    let name = word.parse::<Skill>().map_or("planets", drawing);
    Some(sprite(Sheet::Signs, name))
}

fn line(picture: &mut Picture, [x, y]: [i32; 2], to: [i32; 2], tone: Tone, dots: bool) {
    let (across, down) = (to[0] - x, to[1] - y);
    let long = across.abs().max(down.abs());
    for i in (0..=long).filter(|i| !dots || i / 3 % 2 == 0) {
        picture.set(x + across * i / long.max(1), y + down * i / long.max(1), tone);
    }
}

fn circle(picture: &mut Picture, [x, y]: [i32; 2], [wide, high]: [f64; 2], tone: Tone, dots: bool) {
    const STEPS: i32 = 420;
    for i in (0..STEPS).filter(|i| !dots || i % 6 < 3) {
        let (sin, cos) = (f64::from(i) * TAU / f64::from(STEPS)).sin_cos();
        picture.set(x + (wide * cos).round() as i32, y + (high * sin).round() as i32, tone);
    }
}

/// A stone of snow with twelve rays. One that is out is only the stone.
fn draw_sun(picture: &mut Picture, [x, y]: [i32; 2], open: bool) {
    let mut stone = |wide: i32, flat: i32, high: i32, tone| {
        for row in -high..=high {
            let half = wide - 2 * (row.abs() - flat).max(0);
            picture.fill(x - half, y + row, 2 * half + 1, 1, tone);
        }
    };
    if !open {
        return stone(8, 3, 7, Tone::Shade);
    }
    stone(8, 3, 7, Tone::Snow);
    stone(4, 1, 3, Tone::Glacier);
    for ray in 0..12 {
        let (sin, cos) = (f64::from(ray) * TAU / 12.).sin_cos();
        let at = |far: f64| [x + (far * cos).round() as i32, y + (far * sin).round() as i32];
        line(picture, at(11.), at(if ray % 2 == 0 { 15. } else { 12. }), Tone::Snow, false);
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
        let plan = Plan::new(&zones);
        match input {
            Input::Screen(_) => (self.at, self.to) = (None, None),
            Input::Press { id, x, y } if self.finger.is_none() => {
                let from = zones.pixel(x, y);
                let held = self.under(&zones, &plan, from);
                self.over = None;
                // A touch holds the map, and what is new stands there at once.
                (self.to, self.news) = (None, None);
                self.finger = Some((Finger { id, from, drags: false }, held, self.at.unwrap_or(0.)));
            }
            Input::Move { id, x, y } => {
                let Some((finger, _, at)) = self.finger.as_mut().filter(|(finger, ..)| finger.id == id)
                else {
                    return;
                };
                let (x, y) = zones.pixel(x, y);
                finger.go((x, y), &zones);
                if finger.drags && inside(plan.window, finger.from) {
                    let way = if plan.upright { y - finger.from.1 } else { finger.from.0 - x };
                    self.at = Some((*at + f64::from(way)).clamp(0., plan.most.into()));
                }
            }
            Input::Release { id, .. } | Input::Cancel { id } => {
                let Some((finger, held, _)) = self.finger.take_if(|(finger, ..)| finger.id == id) else {
                    return;
                };
                if let Some(item) = held.filter(|_| !finger.drags && matches!(input, Input::Release { .. })) {
                    self.tap(item, &zones, shared);
                }
            }
            Input::Hover { x, y } => self.over = self.under(&zones, &plan, zones.pixel(x, y)),
            Input::Wheel { notches, .. } => {
                let way = f64::from(if plan.upright { notches } else { -notches } * NOTCH);
                self.to = self.at.map(|at| (self.to.unwrap_or(at) + way).clamp(0., plan.most.into()));
            }
            Input::Key(key) => self.key(key, &zones, shared),
            _ => {}
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        shared.save.opened.clear();
        let (zones, still) = (Zones::new(&shared.screen), shared.still);
        let (plan, ms) = (Plan::new(&zones), seconds * 1000.);
        self.balls(&plan);
        if self.leaves.is_some() {
            let ms = if still { NEARER } else { ms };
            let go = self.leave(ms, picture, &zones, &plan);
            return Frame { fresh: true, next: Some(0.), go };
        }
        let paused = self.pause.is_open() && self.pause.step(seconds, still);
        let moves = !self.pause.is_open() && self.step(ms, still, &plan) || paused;
        let fresh = shared.stale || moves;
        if fresh {
            self.draw(picture, shared, &zones, &plan);
        }
        Frame { fresh, next: moves.then_some(0.), go: self.go.take() }
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let zones = Zones::new(&shared.screen);
        if self.pause.is_open() {
            return self.pause.controls(shared, &zones);
        }
        let plan = Plan::new(&zones);
        let control = |item| {
            let on = matches!(item, Item::Planet(_)) || self.can(item);
            Control { name: self.name(item), place: self.place(item, &zones, &plan), on }
        };
        let coins = format!("Coins, {} of {}", self.coins, self.all_coins);
        let coins = Control { name: coins, place: [10, zones.top + 4, 40, 24], on: false };
        self.items().map(control).chain([coins]).collect()
    }

    fn press(&mut self, shared: &mut Shared, control: usize) {
        if self.pause.is_open() {
            return crate::place::touch(self, shared, control);
        }
        // Not by its place: it may lie outside of what is seen.
        let item = self.items().nth(control).filter(|item| self.can(*item));
        if let Some(item) = item.filter(|_| self.leaves.is_none()) {
            self.tap(item, &Zones::new(&shared.screen), shared);
        }
    }

    fn said(&self, shared: &Shared) -> Vec<String> {
        if self.pause.is_open() {
            return self.pause.said(shared, &Zones::new(&shared.screen));
        }
        let world = &self.worlds[self.hand];
        let focus = self.over.filter(|item| COLUMNS.contains(item));
        let words = self.missing.as_ref().unwrap_or(&world.words).replace('|', " ");
        let score = world.score.map(|score| format!("Score {score}"));
        [self.name(focus.unwrap_or(Item::Planet(self.hand))), words].into_iter().chain(score).collect()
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

/// The same with this planet in hand, by its place in the list.
fn scene(won: usize, hard: usize, hand: usize) -> Box<dyn Place> {
    Box::new(Map { hand, from: hand, ..Map::new(&shown(won, hard)) })
}

/// Two galaxies are won, and one planet each of the next two.
fn scene_map() -> Box<dyn Place> {
    let mut shared = shown(11, 2);
    for id in [39, 50] {
        shared.save.best.remove(&id);
        shared.save.won.remove(&id);
    }
    Box::new(Map { hand: 11, from: 11, ..Map::new(&shared) })
}

pub(crate) const SCENES: &[Scene] = &[
    ("map", scene_map),
    ("map-first", || scene(0, 0, 0)),
    ("map-closed", || scene(3, 1, 18)),
    ("map-all", || scene(planets().len(), 12, planets().len() - 1)),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;
    use crate::play::stage::Room;

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2., covered: [47., 0., 34., 0.] };
    const SMALL: Screen = Screen { width: 640, height: 1136, density: 2., covered: [0.; 4] };
    const DESKTOP: Screen = Screen { width: 1440, height: 900, density: 1., covered: [0.; 4] };
    const LOW: Screen = Screen { width: 2796, height: 1290, density: 3., covered: [0., 59., 21., 59.] };
    const SCREENS: [Screen; 4] = [PHONE, SMALL, DESKTOP, LOW];

    fn begin(mut shared: Shared, screen: Screen) -> (Map, Shared, Picture) {
        shared.screen = screen;
        let (mut map, mut picture) = (Map::new(&shared), screen.picture());
        map.frame(&mut shared, 1., &mut picture);
        map.frame(&mut shared, 1., &mut picture);
        (map, shared, picture)
    }

    /// A finger on a pixel of the picture.
    fn tap(map: &mut Map, shared: &mut Shared, [x, y]: [i32; 2]) {
        let place = Control { name: String::new(), place: [x, y, 1, 1], on: true };
        let (x, y) = place.finger(&shared.screen);
        map.input(shared, Input::Press { id: 1, x, y });
        map.input(shared, Input::Release { id: 1, x, y });
    }

    /// Where a planet is seen.
    fn middle(map: &Map, shared: &Shared, planet: usize) -> [i32; 2] {
        let plan = Plan::new(&Zones::new(&shared.screen));
        let ([x, y, _], [right, down]) = (plan.planets[planet], plan.pulled(map.at.unwrap()));
        [x + right, y + down]
    }

    fn go(map: &mut Map, shared: &mut Shared, picture: &mut Picture) -> Option<Go> {
        (0..60).find_map(|_| map.frame(shared, 0.02, picture).go)
    }

    #[test]
    fn a_tap_takes_a_planet_in_hand_and_the_next_one_plays_it() {
        for screen in SCREENS {
            // The first planet of the keep is won.
            let (mut map, mut shared, mut picture) = begin(shown(4, 0), screen);
            assert_eq!(map.hand, 4, "the first open one that is not won");
            for planet in [3, 4] {
                let at = middle(&map, &shared, planet);
                tap(&mut map, &mut shared, at);
                assert_eq!((map.hand, map.leaves.is_none()), (planet, true), "{screen:?}");
                map.frame(&mut shared, 1., &mut picture);
            }
            let at = middle(&map, &shared, 4);
            tap(&mut map, &mut shared, at);
            let level = planets()[4].id;
            assert_eq!(go(&mut map, &mut shared, &mut picture), Some(Go::Play { level, hard: false }));
        }
    }

    #[test]
    fn a_match_that_was_left_goes_on_and_any_other_begins() {
        let mut left = shown(4, 0);
        crate::match_::begin(&mut left, planets()[2].id, false, false);
        let (mut map, mut shared, mut picture) = begin(left, PHONE);
        assert_eq!(map.hand, 2);
        map.input(&mut shared, Input::Key(Key::Accept));
        assert_eq!(go(&mut map, &mut shared, &mut picture), Some(Go::Left));
        let (mut map, mut shared, mut picture) = begin(shared, PHONE);
        map.input(&mut shared, Input::Key(Key::Hard));
        let hard = Go::Play { level: planets()[2].id, hard: true };
        assert_eq!(go(&mut map, &mut shared, &mut picture), Some(hard));
    }

    #[test]
    fn what_is_closed_shakes_and_says_how_to_open_it() {
        let (mut map, mut shared, _) = begin(shown(3, 0), DESKTOP);
        for (planet, item, words) in [
            (18, Item::Play, "Win 2 of Galena, Amber, Flint. You have 0."),
            (7, Item::Play, "Win The stolen base first."),
            (6, Item::Play, "Win The lookout and The quiet planet first."),
            (3, Item::Hard, "Win The meeting first."),
            (3, Item::Free, "Win The stolen base first."),
        ] {
            map.hand = planet;
            map.tap(item, &Zones::new(&DESKTOP), &mut shared);
            assert!(map.leaves.is_none() && map.shaken.is_some_and(|(shaken, _)| shaken == item));
            assert_eq!(map.said(&shared)[1], words);
        }
    }

    #[test]
    fn what_a_win_opened_is_shown_once() {
        for (won, opened, hand) in [(1, vec![32], 1), (3, vec![47], 3), (7, vec![38, 39, 51, 52], 7)] {
            let mut shared = shown(won, 0);
            shared.save.opened = opened;
            shared.last = Some(planets()[won - 1].id);
            shared.screen = PHONE;
            let (mut map, mut picture) = (Map::new(&shared), PHONE.picture());
            assert_eq!(map.hand, hand);
            map.frame(&mut shared, 0., &mut picture);
            assert!(map.news.is_some() && map.news.as_ref().unwrap().hides(hand));
            for _ in 0..120 {
                map.frame(&mut shared, 0.02, &mut picture);
            }
            assert!(map.news.is_none() && shared.save.opened.is_empty());
            assert_eq!(map.frame(&mut shared, 1., &mut picture).next, None, "it sleeps");
        }
    }

    #[test]
    fn a_finger_drags_it_and_it_stops_where_it_is_let_go() {
        let (mut map, mut shared, mut picture) = begin(shown(0, 0), SMALL);
        let mut drag = |map: &mut Map, from: f32, to: f32| {
            map.input(&mut shared, Input::Press { id: 1, x: 320., y: from });
            map.input(&mut shared, Input::Move { id: 1, x: 320., y: to });
            map.input(&mut shared, Input::Release { id: 1, x: 320., y: to });
            let at = map.at;
            map.frame(&mut shared, 1., &mut picture);
            assert_eq!((map.at, map.hand), (at, 0));
            at.unwrap()
        };
        assert_eq!(drag(&mut map, 300., 400.), 50.);
        let most = f64::from(Plan::new(&Zones::new(&SMALL)).most);
        drag(&mut map, 100., 1100.);
        assert_eq!((drag(&mut map, 100., 1100.), drag(&mut map, 700., 500.)), (most, most - 100.));
    }

    #[test]
    fn arrows_lead_to_every_planet_and_the_way_out_is_the_title() {
        for screen in SCREENS {
            let (mut map, mut shared, mut picture) = begin(shown(3, 0), screen);
            let plan = Plan::new(&Zones::new(&screen));
            let mut seen = vec![0];
            for next in 0.. {
                let Some(&planet) = seen.get(next) else { break };
                map.hand = planet;
                for way in [[-1, 0], [1, 0], [0, -1], [0, 1]] {
                    seen.extend(map.beside(&plan, way).filter(|planet| !seen.contains(planet)));
                }
            }
            assert_eq!(seen.len(), planets().len(), "{screen:?}");
            map.input(&mut shared, Input::Key(Key::Back));
            assert_eq!(map.frame(&mut shared, 0., &mut picture).go, Some(Go::Title));
        }
    }

    #[test]
    fn the_match_begins_on_the_planet_in_hand() {
        for left in [false, true] {
            let mut shared = shown(1, 0);
            if left {
                crate::match_::begin(&mut shared, planets()[1].id, false, false);
            }
            let (mut map, mut shared, mut picture) = begin(shared, PHONE);
            map.input(&mut shared, Input::Key(Key::Accept));
            assert!(go(&mut map, &mut shared, &mut picture).is_some());
            let mut stage = Stage::new(&planets()[1].first);
            if !left {
                stage.arrive();
            }
            stage.step(0., Room::of(&Zones::new(&PHONE)), false);
            let mut opens = PHONE.picture();
            stage.draw(&mut opens);
            let other = picture.tones.iter().zip(&opens.tones).filter(|(now, then)| now != then).count();
            // The camera comes to rest within a pixel, so some edges differ.
            assert!(other * 100 < 4 * opens.tones.len(), "{other}");
        }
    }

    /// The name with its coins beside what it gives, and no more than two rows.
    #[test]
    fn the_plate_has_room_for_every_planet() {
        for screen in SCREENS {
            let (map, ..) = begin(shown(planets().len(), 0), screen);
            let plan = Plan::new(&Zones::new(&screen));
            for world in &map.worlds {
                let room = plan.words(world.level);
                assert!(fits(world.level, room, false), "{} {room} at {screen:?}", world.level.title);
                let how = how(&Shared::new(None).save, world.level);
                for words in [world.level.card.as_deref().unwrap_or_default(), &how] {
                    assert!(text::rows(words, room) <= 2, "{words}");
                }
            }
        }
    }
}
