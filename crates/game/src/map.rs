//! The map: the systems of the campaign on a trunk of light, their planets, and what each of them gives.

use std::f64::consts::TAU;

use kit::column::{self, Column, Piece, State as Look, Tag};
use kit::sprite::{Look as Tones, Paint, Sheet, Sprite};
use kit::{Picture, Tone, plate, text};
use rules::{Cover, Level, Skill, State, System, Tile, TileId, neighbours, planets, systems};

use crate::ball::{self, Ball, Spot};
use crate::match_::PLAYER;
use crate::place::{Frame, Place, Shared};
use crate::play::ending::gift;
use crate::play::hud::Zones;
use crate::play::skills::drawing;
use crate::save::Save;
use crate::scenes::Scene;
use crate::{Control, Input};

/// Where each system stands: left of the trunk or above it, on it, right or below, and how far along it. Upright in
/// pixels above the plate, lying in pixels of a picture that is 480 wide.
const UPRIGHT: [[i32; 2]; 8] =
    [[0, 66], [-1, 164], [1, 164], [-1, 271], [1, 271], [-1, 405], [1, 405], [0, 537]];
const LYING: [[i32; 2]; 8] =
    [[0, 54], [-1, 152], [1, 152], [-1, 250], [1, 250], [-1, 354], [1, 354], [0, 446]];
/// The gates, and where the trunk begins and ends.
const GATES: [[i32; 3]; 2] = [[125, 309, 475], [121, 303, 392]];
const TRUNK: [[i32; 2]; 2] = [[95, 490], [90, 420]];
/// So long is the map from its first pixel to its last.
const LONG: [i32; 2] = [588, 480];
/// From one coin to the next.
const COIN: i32 = 9;
/// The columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Free,
    Hard,
    Play,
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
    system: usize,
    stands: Stands,
    /// As its ball shows it.
    state: State,
    /// Of the best win.
    score: Option<u32>,
    /// What waits there, or how it can be opened.
    words: String,
}

pub(crate) struct Map {
    worlds: Vec<World>,
    coins: u32,
    free: bool,
    /// The planet in hand.
    hand: usize,
    /// Drawn once for each shape of the screen.
    balls: Option<(bool, Vec<Vec<Spot>>)>,
}

/// Where everything stands on a screen while the map is not pulled.
struct Plan {
    upright: bool,
    /// What is seen of the map, and the plate of the planet in hand.
    window: [i32; 4],
    plate: [i32; 4],
    /// The trunk: where it lies, and a place along it.
    middle: i32,
    systems: Vec<[i32; 2]>,
    /// The middle of each planet and its radius.
    planets: Vec<[i32; 3]>,
    /// How far the map can be pulled.
    most: i32,
}

/// The two radii of the orbit of a system.
fn orbit(upright: bool, system: usize) -> [f64; 2] {
    match (upright, system) {
        (true, 0) => [46., 28.],
        (true, _) => [40., 22.],
        (false, 0) => [34., 26.],
        (false, _) => [30., 20.],
    }
}

/// Where a planet stands on the orbit of its system, in degrees, clockwise from the right.
fn turn(upright: bool, system: usize, place: usize) -> f64 {
    let all = match (upright, system) {
        (true, 0) => [200., 90., -20.],
        (true, 1 | 3 | 5) => [205., 62., 0.],
        (true, _) => [118., -25., 0.],
        (false, 0) => [195., 95., -35.],
        (false, _) => [188., -8., 0.],
    };
    all[place]
}

fn on_orbit(upright: bool, system: usize, [x, y]: [i32; 2], degrees: f64) -> [i32; 2] {
    let ([wide, high], (sin, cos)) = (orbit(upright, system), degrees.to_radians().sin_cos());
    [x + (wide * cos).round() as i32, y + (high * sin).round() as i32]
}

/// The planets of the map with their systems and their places in them.
fn worlds() -> impl Iterator<Item = (&'static Level, usize, usize)> {
    let places = systems()
        .iter()
        .enumerate()
        .flat_map(|(system, one)| (0..one.planets.len()).map(move |place| (system, place)));
    planets().iter().zip(places).map(|(level, (system, place))| (level, system, place))
}

/// How many planets must be won for each gate.
fn gates() -> [usize; 3] {
    let mut needs: Vec<usize> =
        systems().iter().map(|system| system.needs).filter(|needs| *needs > 0).collect();
    needs.dedup();
    needs.try_into().expect("the map has three gates")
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
        let mut plan = Self { upright, window, plate, middle, systems: vec![], planets: vec![], most: 0 };
        let beside = if upright { 68 } else { (49 + (window[3] - 217) / 2).clamp(35, 60) };
        plan.systems = (if upright { UPRIGHT } else { LYING })
            .map(|[side, along]| {
                let [x, y] = plan.along(along);
                if upright { [x + side * beside, y] } else { [x, y + side * beside] }
            })
            .into();
        let planet = |(level, system, place): (&Level, usize, usize)| {
            let [x, y] = plan.systems[system];
            if systems()[system].planets.len() == 1 {
                return [x, y, if upright { 26 } else { 22 }];
            }
            let [x, y] = on_orbit(upright, system, [x, y], turn(upright, system, place));
            [x, y, 2 * level.first.n as i32 + if upright { 7 } else { 5 }]
        };
        plan.planets = worlds().map(planet).collect();
        let long = LONG[usize::from(!upright)] - if upright { window[3] } else { width };
        plan.most = long.max(0);
        plan
    }

    /// A place on the trunk.
    fn along(&self, along: i32) -> [i32; 2] {
        let [_, top, width, height] = self.window;
        if self.upright {
            [self.middle, top + height - along]
        } else {
            [along * width.max(480) / 480, self.middle]
        }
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

    /// Pulled by the least that shows all of a system.
    fn bring(&self, at: f64, system: usize) -> f64 {
        let ([x, y], [_, top, width, height]) = (self.systems[system], self.window);
        let (least, most) =
            if self.upright { (top + 46 - y, top + height - 60 - y) } else { (x + 54 - width, x - 54) };
        at.max(least.into()).min(most.into()).clamp(0., self.most.into())
    }
}

/// Where the light ends that so many wins bring: at the first gate that is closed.
fn lit(upright: bool, wins: usize) -> i32 {
    let which = usize::from(!upright);
    let closed = gates().iter().position(|needs| *needs > wins);
    closed.map_or(TRUNK[which][1], |gate| GATES[which][gate])
}

/// How a closed planet of this system can be opened.
fn how(save: &Save, system: &System, place: usize) -> String {
    let wins = planets().iter().filter(|planet| save.has_won(planet)).count();
    if wins < system.needs {
        return format!("Win {} planets.|You have {wins}.", system.needs);
    }
    first(system.planets[place - 1])
}

/// What has to be won, by the number of the planet.
fn first(id: u32) -> String {
    let title = planets().iter().find(|planet| planet.id == id).map_or("", |planet| &planet.title);
    format!("Win {title} first.")
}

impl Map {
    fn new(save: &Save) -> Self {
        let world = |(level, system, place): (&'static Level, usize, usize)| {
            let stands = match () {
                () if save.hard.contains_key(&level.id) => Stands::Hard,
                () if save.has_won(level) => Stands::Won,
                () if save.is_open(level) => Stands::Open,
                () => Stands::Closed,
            };
            let words = match stands {
                Stands::Closed => how(save, &systems()[system], place),
                _ => level.card.clone().unwrap_or_default(),
            };
            let score = save.best.get(&level.id).max(save.hard.get(&level.id)).copied();
            World { level, system, stands, state: save.stands(level).clone(), score, words }
        };
        Self {
            worlds: worlds().map(world).collect(),
            coins: save.coins(),
            free: save.given().contains(&"free"),
            hand: 0,
            balls: None,
        }
    }

    fn wins(&self) -> usize {
        self.worlds.iter().filter(|world| world.stands >= Stands::Won).count()
    }

    /// Whether this column can do something.
    fn can(&self, item: Item) -> bool {
        match item {
            Item::Free => self.free,
            Item::Hard => self.worlds[self.hand].stands >= Stands::Won,
            Item::Play => self.worlds[self.hand].stands > Stands::Closed,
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

    fn draw_map(&self, picture: &mut Picture, plan: &Plan, at: f64) {
        let ([right, down], upright, wins) = (plan.pulled(at), plan.upright, self.wins());
        let which = usize::from(!upright);
        let spot = |[x, y]: [i32; 2]| [x + right, y + down];
        let along = |along: i32| spot(plan.along(along));
        let end = lit(upright, wins);
        line(picture, along(end), along(TRUNK[which][1]), Tone::Shade, true);
        line(picture, along(TRUNK[which][0]), along(end), Tone::side(PLAYER as u8), false);
        for (system, one) in systems().iter().enumerate() {
            let [x, y] = spot(plan.systems[system]);
            let open = wins >= one.needs;
            let ink = if open { Tone::Night } else { Tone::Shade };
            let ([wide, high], middle) = (orbit(upright, system).map(|r| r as i32), spot([plan.middle; 2]));
            if one.planets.len() == 1 {
                let radius = plan.planets[plan.planets.len() - 1][2];
                text::centred(picture, &one.title, x, y - radius - 20, false, ink);
                continue;
            }
            if system > 0 {
                let (from, to) = if upright {
                    ([middle[0], y + 14], [x + (middle[0] - x).signum() * wide, y])
                } else {
                    ([x, middle[1]], [x, y + (middle[1] - y).signum() * high])
                };
                line(picture, from, to, if open { Tone::side(PLAYER as u8) } else { Tone::Shade }, !open);
            }
            circle(
                picture,
                [x, y],
                orbit(upright, system),
                if open { Tone::Snow } else { Tone::Shade },
                !open,
            );
            sun(picture, [x, y], open);
            let row = match (upright, system) {
                (true, _) => y - 44,
                (false, 2 | 4 | 6) => y + 42,
                (false, _) => y - 40,
            };
            let wide = text::width(&one.title, false) + 8;
            picture.fill(x - wide / 2, row - 2, wide, 13, Tone::Glacier);
            text::centred(picture, &one.title, x, row, false, ink);
        }
        for planet in 0..self.worlds.len() {
            self.draw_planet(picture, planet, plan, [right, down]);
        }
        let closed = gates().into_iter().zip(GATES[which]).filter(|(needs, _)| *needs > wins);
        for (i, (needs, at)) in closed.enumerate() {
            let words = if i == 0 { format!("{wins} of {needs}") } else { needs.to_string() };
            let (wide, [x, y]) = (text::width(&words, false) + 10, along(at));
            plate::framed(picture, [x - wide / 2, y - 8, wide, 16], Tone::Glacier, Tone::Night);
            text::centred(picture, &words, x, y - 4, false, Tone::Night);
        }
    }

    /// Its ball, its coins and the sign of what it gives.
    fn draw_planet(&self, picture: &mut Picture, planet: usize, plan: &Plan, [right, down]: [i32; 2]) {
        let world = &self.worlds[planet];
        let [x, y, radius] = plan.planets[planet];
        let (x, y) = (x + right, y + down);
        let around = radius + 4;
        for row in -around..=around {
            let wide = f64::from(around * around - row * row).sqrt() as i32;
            picture.fill(x - wide, y + row, 2 * wide + 1, 1, Tone::Glacier);
        }
        let closed = world.stands == Stands::Closed;
        match &self.balls {
            Some((_, balls)) if !closed => ball::draw(picture, &balls[planet], [x, y]),
            _ => ball::draw(picture, &ball::closed(radius), [x, y]),
        }
        let hand = planet == self.hand;
        for far in [5, 7].into_iter().filter(|_| hand) {
            circle(picture, [x, y], [f64::from(radius + far); 2], Tone::Night, false);
        }
        let sign = sign(world.level);
        let coins = world.level.coins as i32 * COIN + 11;
        let wide = coins + sign.map_or(0, |sign| 3 + sign.width);
        let (left, top) = (x - wide / 2, y + radius + if hand { 10 } else { 6 });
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
        text::line(picture, &world.level.title, x + 8, y + 7, true, Tone::Night);
        self.draw_coins(picture, world, [x + 13 + text::width(&world.level.title, true), y + 12], 12);
        text::words(picture, &world.words, x + 8, y + 31, plan.words(world.level), Tone::Night);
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
        let (all, coins) = (all_coins(), self.coins);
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

    fn draw_columns(&self, picture: &mut Picture, zones: &Zones) {
        for (item, sign, word) in
            [(Item::Free, "planets", "Free"), (Item::Hard, "hard", "Hard"), (Item::Play, "play", "Play")]
        {
            let ((x, high), can) = (self.stand(item, zones), self.can(item));
            let ring = can && item == Item::Play;
            Column {
                sign: Some(sprite(Sheet::SignsBig, sign)),
                state: if can { Look::Ready } else { Look::Dark },
                ring,
                light: if ring { high } else { 0 },
                tag: Some(Tag { price: vec![Piece::small(word)], change: Vec::new() }),
                ..Column::new(sprite(Sheet::Tiles, "plain"), zones.big)
            }
            .draw(picture, x, high);
        }
    }

    fn draw(&self, picture: &mut Picture, zones: &Zones, plan: &Plan) {
        picture.tones.fill(Tone::Glacier);
        self.draw_map(picture, plan, plan.bring(0., self.worlds[self.hand].system));
        let [_, top, width, height] = plan.window;
        picture.fill(0, 0, width, top, Tone::Glacier);
        picture.fill(0, top + height, width, zones.height - top - height, Tone::Glacier);
        self.draw_head(picture, zones);
        self.draw_plate(picture, plan);
        self.draw_columns(picture, zones);
    }
}

/// All coins there are.
fn all_coins() -> u32 {
    planets().iter().map(|planet| planet.coins + 1).sum()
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
    let name = word.parse::<Skill>().map_or("planets", |skill| drawing(skill).0);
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
fn sun(picture: &mut Picture, [x, y]: [i32; 2], open: bool) {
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
    fn input(&mut self, _shared: &mut Shared, _input: Input) {}

    fn frame(&mut self, shared: &mut Shared, _seconds: f64, picture: &mut Picture) -> Frame {
        if shared.stale {
            let zones = Zones::new(&shared.screen);
            let plan = Plan::new(&zones);
            self.balls(&plan);
            self.draw(picture, &zones, &plan);
        }
        Frame { fresh: shared.stale, ..Frame::default() }
    }

    fn controls(&self, _shared: &Shared) -> Vec<Control> {
        Vec::new()
    }
}

/// A game in which so many planets are won, the first of them hard too.
fn shown(won: usize, hard: usize) -> Shared {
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
    Box::new(Map { hand, ..Map::new(&shown(won, hard).save) })
}

/// Tuff is won, and one planet of Flint and of Amber: `docs/interface/map-phone.png`.
fn scene_map() -> Box<dyn Place> {
    let mut shared = shown(6, 2);
    for list in [&mut shared.save.best, &mut shared.save.hard] {
        list.remove(&35);
    }
    shared.save.won.remove(&35);
    Box::new(Map { hand: 9, ..Map::new(&shared.save) })
}

pub(crate) const SCENES: &[Scene] = &[
    ("map", scene_map),
    ("map-first", || scene(0, 0, 0)),
    ("map-closed", || scene(3, 1, 12)),
    ("map-all", || scene(16, 12, 15)),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;

    const SCREENS: [Screen; 4] = [
        Screen { width: 780, height: 1688, density: 2., covered: [47., 0., 34., 0.] },
        Screen { width: 640, height: 1136, density: 2., covered: [0.; 4] },
        Screen { width: 1440, height: 900, density: 1., covered: [0.; 4] },
        Screen { width: 2796, height: 1290, density: 3., covered: [0., 59., 21., 59.] },
    ];

    /// The name with its coins beside what it gives, and no more than two rows.
    #[test]
    fn the_plate_has_room_for_every_planet() {
        for screen in SCREENS {
            let map = Map::new(&shown(16, 0).save);
            let plan = Plan::new(&Zones::new(&screen));
            for (world, (.., place)) in map.worlds.iter().zip(worlds()) {
                let room = plan.words(world.level);
                let head = text::width(&world.level.title, true) + 5 + 12 * (world.level.coins as i32 + 1);
                assert!(head <= room, "{} {head} of {room} at {screen:?}", world.level.title);
                let how = how(&Shared::new(None).save, &systems()[world.system], place.max(1));
                for words in [world.level.card.as_deref().unwrap_or_default(), &how] {
                    assert!(text::rows(words, room) <= 2, "{words}");
                }
            }
        }
    }
}
