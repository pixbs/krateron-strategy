//! The planet of the tether. The storm gives one form to all that can bend: the wave, a long back that rises with the
//! wind and a front that breaks away from it. The sea rolls in it, the wood is combed into it. It lays the grass over
//! on the same lines. Only the tether stands straight.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use super::chance::{hash, noise3};
use super::flow::{bends, skin};
use super::homes::{LIE, compass, mix, shaken};
use super::land::{at, open, under, wet};
use super::materials::Stuff;
use super::mesh::{Maker, Stroke, Top};
use super::sphere::{
    Ground, Point2, Point3, SEA, Tile, acos, add, atan2, cells, cross, dot, lerp, mul, sub, tile_at, unit,
};
use super::wind::{STEP, beside, room, stripe, trails};
use super::world::{Kind, World};
use crate::maths::{cos, sin};
use crate::{Colour, Face, Mesh, Point, Vec3};

/// The wind itself and all that it moves. It stops with `still` and goes on from there.
#[derive(Default)]
pub struct Storm {
    rollers: Rollers,
    meadow: Meadow,
    /// So many seconds it has blown; none before the first picture that moves. And when that was drawn.
    blown: Option<f64>,
    last: Option<f32>,
}

/// More seconds than this between two pictures count as a rest.
const PAUSE: f64 = 0.25;

impl Storm {
    pub fn new(world: &World) -> Self {
        Self { rollers: Rollers::new(world), ..Self::default() }
    }

    /// The land after something was built.
    pub fn lay(&mut self, world: &World, maker: &mut Maker) {
        self.meadow = Meadow::new(world, maker);
    }

    /// The wind blows on until `time`; none: it holds its breath. How long it has blown.
    pub fn go(&mut self, time: Option<f32>) -> f64 {
        let last = std::mem::replace(&mut self.last, time);
        if let Some(time) = time {
            let gone = last.map_or(0., |last| f64::from(time - last).clamp(0., PAUSE));
            self.blown = Some(self.blown.map_or(time.into(), |blown| blown + gone));
        }
        self.blown.unwrap_or(0.)
    }

    /// What it moves after so many seconds, on the side of the planet that is `seen`.
    pub fn draw(&self, world: &World, maker: &mut Maker, time: f64, seen: Point3) {
        self.meadow.draw(world, maker, time, seen);
        self.rollers.draw(world, maker, time, seen);
    }
}

/// From wave to wave, in units.
const APART: f64 = 9.4;
/// How steeply the waves wind around the eye of the storm.
const WINDS: f64 = 0.36;

/// How many waves lie between the eye of the storm, in the north, and a place. All of them run away from it. Where one
/// has gone once around the planet it is another wave, so only the part behind the point is the same everywhere.
fn waves(u: Point3, radius: f64) -> f64 {
    let arms = (TAU * radius * WINDS / APART).round();
    let uneven = 0.7 * noise3(mul(u, radius / 30.), 191) + 0.25 * noise3(mul(u, radius / 11.), 193);
    acos(u[1]) * radius / APART - arms * atan2(u[0], u[2]) / TAU + uneven
}

/// Along the waves, as an angle from the east to the north; the wind blows a quarter turn further to the left.
fn way(world: &World) -> impl Fn(Point3) -> f64 {
    let radius = world.radius;
    move |u| {
        let rise = |angle: f64| {
            let [a, b] = [1., -1.].map(|far| waves(beside(world, u, angle, far), radius));
            a - b - (a - b).round()
        };
        atan2(rise(FRAC_PI_2), rise(0.)) - FRAC_PI_2
    }
}

/// The largest wave: how long its back is, how high it is, how far its foam falls. And the seconds until it has come to
/// where the one before it was.
const BACK: f64 = 6.4;
const HIGH: f64 = 2.5;
const FOAM: f64 = 2.2;
const BEAT: f64 = 3.6;
/// From column to column and from row to row of the places that the rollers know, in units.
const NET: f64 = 1.8;

/// The big waves of the sea. They run with the wind around the whole planet: a back that gets lighter up to the crest,
/// foam where one breaks, and below it a black hollow.
#[derive(Default)]
struct Rollers {
    /// From the eye of the storm to the other end of the planet: how many waves there are up to a place, its tile, and
    /// whether a wave shows there.
    columns: Vec<Vec<(f64, u16, bool)>>,
}

/// Where the crest of a wave crosses a column: as an angle from the eye, and on which tile.
type Crest = (f64, u16);
/// The outline of a wave from the wind to the lee, as directions and heights, and how large it is.
type Cut = ([(Point3, f64); 5], f64);

impl Rollers {
    fn new(world: &World) -> Self {
        let round = TAU * world.radius / NET;
        let columns = (round / 4.).round() as usize * 4;
        let rows = (round / 2.) as usize;
        let mut near = &world.tiles[0];
        let column = |j: usize| {
            let place = |i: usize| {
                let u = place(i as f64 / rows as f64 * PI, j as f64 / columns as f64 * TAU);
                near = under(&world.tiles, u, near);
                // it runs on below the land for as long as its back is, so that none ends in sight
                let shows = wet(world, near.id) || room(world, u, near, |id| wet(world, id)) < BACK;
                (waves(u, world.radius), near.id as u16, shows)
            };
            (0..=rows).map(place).collect()
        };
        Self { columns: (0..columns).map(column).collect() }
    }

    /// The waves after so many seconds, on the side of the planet that is `seen`.
    fn draw(&self, world: &World, maker: &mut Maker, time: f64, seen: Point3) {
        let all: Vec<Vec<(Crest, Option<Cut>)>> = {
            let crests: Vec<Vec<Crest>> =
                (0..self.columns.len()).map(|j| self.crests(j, time / BEAT)).collect();
            let cuts = |j: usize| {
                let cut = |crest: &Crest| (*crest, self.cut(world, &crests, j, *crest, time, seen));
                crests[j].iter().map(cut).collect()
            };
            (0..crests.len()).map(cuts).collect()
        };
        let skins = [Stuff::WaveShade, Stuff::WaveSteel, Stuff::WaveSnow, Stuff::WaveNight];
        for j in 0..all.len() {
            for (crest, cut) in &all[j] {
                let step = step(crest.0);
                let Some((one, size)) = cut.as_ref().filter(|_| j % step == 0) else { continue };
                let Some(next) = nearest(&all[(j + step) % all.len()], crest.0, |(crest, _)| crest.0) else {
                    continue;
                };
                let Some((other, more)) = &next.1 else { continue };
                let tile = &world.tiles[usize::from(crest.1)];
                maker.on(tile);
                let on = |(u, z): (Point3, f64)| at(tile, tile.ground.flatten(u), z);
                for (k, stuff) in skins.into_iter().enumerate() {
                    maker.face(&[one[k + 1], other[k + 1], other[k], one[k]].map(on), stuff, Top::default());
                }
                // a line shows through what lies close above it
                if size.min(*more) > 0.2 && wet(world, tile.id) {
                    let look = Stroke { colour: Colour::Frost, hide: 0.5, ..Stroke::default() };
                    maker.line(&[one[2], other[2]].map(|(u, z)| on((u, z + 0.05))), look);
                }
            }
        }
    }

    /// The crests on a column once so many waves have passed.
    fn crests(&self, j: usize, gone: f64) -> Vec<Crest> {
        let column = &self.columns[j];
        let rows = (column.len() - 1) as f64;
        let mut out = Vec::new();
        for (i, pair) in (0..).zip(column.windows(2)) {
            let [a, b] = [pair[0].0, pair[1].0].map(|waves| waves - gone);
            if a.floor() < b.floor() && pair[0].2 {
                let t = (b.floor() - a) / (b - a);
                out.push(((f64::from(i) + t) / rows * PI, pair[usize::from(t > 0.5)].1));
            }
        }
        out
    }

    /// The wave at one of the crests; none where the sea is calm, or where nobody sees it.
    fn cut(
        &self,
        world: &World,
        crests: &[Vec<Crest>],
        j: usize,
        crest: Crest,
        time: f64,
        seen: Point3,
    ) -> Option<Cut> {
        let (radius, count, step) = (world.radius, crests.len(), step(crest.0));
        let turn = |j: usize| j as f64 / count as f64 * TAU;
        let u = place(crest.0, turn(j));
        if dot(u, seen) < -0.06 {
            return None;
        }
        // around the eye of the storm it is calm, and only further out the waves grow; at the other end all of them
        // would meet, and it is calm again
        let end = if u[1] < 0. { (sin(crest.0) - 0.3) / 0.3 } else { (crest.0 - 0.4) / 0.65 }.clamp(0., 1.);
        let end = end * end * (3. - 2. * end);
        if end <= 0. {
            return None;
        }
        // the sea is rougher in some places than in others, and that changes slowly
        let [x, y, z] = mul(u, radius / 17.);
        let rough = (noise3([x, y, z + 0.07 * time], 195) - 0.3) / 0.3;
        let size = rough.clamp(0., 1.) * end;
        if size <= 0. {
            return None;
        }
        let size = size * (2. - size);
        let beside_it = |j: usize| Some(place(nearest(&crests[j], crest.0, |c| c.0)?.0, turn(j)));
        let [a, b] = [beside_it((j + count - step) % count)?, beside_it((j + step) % count)?];
        let lee = unit(cross(sub(b, a), u));
        let [x, y, z] = mul(u, radius / 8.);
        let breaks = ((noise3([x + 0.2 * time, y, z], 197) - 0.44) / 0.2).clamp(0., 1.) * size;
        // its edge hangs down in tongues, which stay where they are while it runs over them
        let foam = breaks * if (j / step).is_multiple_of(2) { 1. } else { 0.6 };
        let far =
            |far: f64, share: f64| (unit(add(u, mul(lee, far / radius))), SEA + 0.02 + share * HIGH * size);
        let falls = FOAM * foam * size;
        let outline = [
            far(-0.62 * BACK * size, 0.),
            far(-0.26 * BACK * size, 0.72),
            far(0., 1.),
            far(0.02 + falls, 1. - 0.5 * foam),
            far(0.04 + falls, 0.),
        ];
        Some((outline, size))
    }
}

/// A place at an angle from the eye of the storm, and around it.
fn place(from: f64, turn: f64) -> Point3 {
    [sin(from) * sin(turn), cos(from), sin(from) * cos(turn)]
}

/// Near both ends the columns lie close to each other: there only every other one counts, then every fourth.
fn step(from: f64) -> usize {
    match sin(from) {
        s if s > 0.5 => 1,
        s if s > 0.25 => 2,
        _ => 4,
    }
}

/// What lies nearest to an angle, but not further away than half a wave.
fn nearest<T>(list: &[T], from: f64, at: impl Fn(&T) -> f64) -> Option<&T> {
    let best = list.iter().min_by(|a, b| (at(a) - from).abs().total_cmp(&(at(b) - from).abs()))?;
    ((at(best) - from).abs() < 0.07).then_some(best)
}

/// A blade as grass and trees have it: from its root to its tip in the frame of a tile, half as wide as it is at its
/// broadest.
struct Blade {
    root: Point3,
    tip: Point3,
    half: f64,
    /// So much higher than on a straight line it lies in the middle.
    bend: f64,
    stuff: Stuff,
}

impl Blade {
    fn draw(&self, maker: &mut Maker) {
        let Self { root, tip, half, bend, stuff } = *self;
        let [x, y, _] = sub(tip, root);
        let long = (x * x + y * y).sqrt();
        let aside = [-y / long * half, x / long * half];
        let edge = |t: f64, side: f64| {
            let high = bend * 4. * t * (1. - t) - 0.25 * half;
            add(lerp(root, tip, t), [aside[0] * side, aside[1] * side, high])
        };
        let points = [root, edge(0.3, -1.), edge(0.55, -0.86), tip, edge(0.55, 0.86), edge(0.3, 1.)];
        maker.face(&points, stuff, Top::default());
    }
}

/// From blade to blade at the edge of the long grass, in units; how long the longest are, and how broad the grass is.
const CLOSE: f64 = 0.8;
const LONG: f64 = 3.4;
const BROAD: f64 = 2.3;

/// Long grass in broad streaks, on the same lines as the waves of the sea. The wind lays it over: its edge hangs out in
/// blades, and on its back a few of them shine. It runs out before anything that is built.
#[derive(Default)]
struct Meadow {
    reeds: Vec<Reed>,
    trees: Vec<Tree>,
}

/// A blade of the long grass: where it stands, on which tile, which way it lies, from where to where along that, half
/// as wide as it is, how many waves lie between the eye of the storm and it, and whether it shines.
struct Reed {
    at: Point3,
    /// The same place on the ground of its tile, and one unit to the east and to the north of it.
    root: Point2,
    ways: [Point2; 2],
    tile: u16,
    wind: f64,
    from: f64,
    far: f64,
    half: f64,
    waves: f64,
    shines: bool,
}

impl Meadow {
    /// The streaks lie on the ground, only their blades move.
    fn new(world: &World, maker: &mut Maker) -> Self {
        let may = |id: usize| open(world, id);
        let closed = |id: usize| !may(id) && !wet(world, id);
        let way = way(world);
        let mut reeds = Vec::new();
        for (n, line) in (0..).zip(trails(world, APART, [24., 60.], &way)) {
            let last = (line.len() - 1) as f64;
            let long = (last * STEP / 24.).min(1.);
            let size = |at_line: f64, u: Point3, tile: &Tile| {
                let free = ((room(world, u, tile, closed) - 0.8) / 3.).clamp(0., 1.);
                let wave = 0.55 + 0.9 * noise3(mul(u, world.radius / 8.), 219);
                sin(PI * at_line / last).max(0.).sqrt() * long * free * wave.min(1.2)
            };
            let sizes: Vec<f64> = (0..)
                .zip(&line)
                .map(|(i, u)| size(f64::from(i), *u, tile_at(&world.tiles, *u, None)))
                .collect();
            let band = |i: usize| [-0.72 * BROAD * sizes[i], 0.28 * BROAD * sizes[i]];
            stripe(world, maker, &line, &way, (Stuff::OfGlacier, LIE), band, &may);
            let count = (last * STEP / CLOSE) as i32;
            for k in 0..count {
                let q = |s: i32| hash([n, k, s]);
                let at_line = last * (f64::from(k) + 0.5) / f64::from(count);
                let i = at_line as usize;
                let u = unit(lerp(line[i], line[(i + 1).min(line.len() - 1)], at_line.fract()));
                let tile = tile_at(&world.tiles, u, None);
                let size = size(at_line, u, tile);
                if !may(tile.id) || size < 0.3 {
                    continue;
                }
                // in turns a long one and a short one
                let far = LONG * size * [1., 0.5, 0.8, 0.4, 0.65][k as usize % 5];
                let root = tile.ground.flatten(u);
                let unit_away = |angle: f64| sub(tile.ground.flatten(beside(world, u, angle, 1.)), root);
                let reed = Reed {
                    at: u,
                    root,
                    ways: [0., FRAC_PI_2].map(unit_away),
                    tile: tile.id as u16,
                    wind: way(u) + FRAC_PI_2 + mix(-0.2, 0.2, q(225)) + 0.35,
                    from: 0.,
                    far: 0.25 * BROAD * size + 0.55 * far,
                    half: 0.62,
                    waves: waves(u, world.radius),
                    shines: false,
                };
                if k % 7 == 1 {
                    let (from, far) = (-0.6 * BROAD * size, 0.3 * far);
                    reeds.push(Reed { from, far, half: 0.3, shines: true, ..reed });
                }
                reeds.push(reed);
            }
        }
        let mut trees = trees(world, |id| world.sites[id].kind == Kind::Spires);
        trees.iter_mut().for_each(|(seed, tree)| tree.grow(&world.tiles[tree.tile], *seed));
        let trees = trees.into_iter().map(|(_, tree)| tree).collect();
        Self { reeds, trees }
    }

    /// The blades after so many seconds, on the side of the planet that is `seen`. The gusts that raise the waves run
    /// on over the land: where one passes, the grass lies down flat and long, and behind it it gets up again, and the
    /// crowns bend and come back.
    fn draw(&self, world: &World, maker: &mut Maker, time: f64, seen: Point3) {
        for reed in self.reeds.iter().filter(|reed| dot(reed.at, seen) > -0.06) {
            let gust = 0.5 + 0.5 * cos(TAU * (reed.waves - time / BEAT));
            let tile = &world.tiles[usize::from(reed.tile)];
            let wind = reed.wind + 0.25 - 0.5 * gust;
            let way = add(mul(reed.ways[0], cos(wind)), mul(reed.ways[1], sin(wind)));
            let on = |far: f64, z: f64| {
                let [x, y] = add(reed.root, mul(way, far));
                [x, y, z]
            };
            let (long, stuff) = if reed.shines {
                (0.35 + 0.9 * gust, Stuff::WaveFrost)
            } else {
                (0.72 + 0.5 * gust, Stuff::WaveGlacier)
            };
            let tip = reed.from + (reed.far - reed.from) * long;
            let (root, tip) = (on(reed.from, 0.05), on(tip, 0.08));
            Blade { root, tip, half: reed.half, bend: 0.05, stuff }.draw(maker.on(tile));
        }
        for tree in self.trees.iter().filter(|tree| dot(tree.at, seen) > -0.12) {
            tree.sway(&mut maker.mesh, &world.tiles[tree.tile].ground, time);
        }
    }
}

/// Trees from the middle of a tile to that of the next, how far each is moved out of its even place, in units, and how
/// high the lowest and the highest are.
const TREES: usize = 3;
const MOVED: f64 = 3.;
const TALL: [f64; 2] = [5., 9.4];

/// A tree: a place in its crown, its tile and where on that it stands, the way the wind blows there, how high it is,
/// how many waves lie between the eye of the storm and it; its tufts of leaves as calm air would leave them, bough
/// after bough, and how far the wind takes each of them along.
struct Tree {
    at: Point3,
    tile: usize,
    foot: Point2,
    lee: Point2,
    tall: f64,
    waves: f64,
    tufts: Mesh,
    gives: Vec<f64>,
}

/// All trees on the tiles that are `inside`, still without leaves, and the seed of each.
fn trees(world: &World, inside: impl Fn(usize) -> bool) -> Vec<(i32, Tree)> {
    let way = way(world);
    let mut near = &world.tiles[0];
    let mut all = Vec::new();
    for (i, cell) in (0..).zip(cells(world.n * TREES)) {
        let q = |s: i32| hash([i, s]);
        let u = shaken(cell.up, MOVED / world.radius);
        near = under(&world.tiles, u, near);
        if !inside(near.id) {
            continue;
        }
        let deep = room(world, u, near, |id| !inside(id));
        if deep < 1.2 {
            continue;
        }
        let tall = mix(TALL[0], TALL[1], q(231)) * (0.6 + deep / 14.).min(1.);
        let wind = way(u) + FRAC_PI_2 + mix(-0.12, 0.12, q(233));
        // the middle of its crown stands over its place, as far as the wood reaches
        let back = (0.5 * tall).min(deep - 0.8);
        let [foot, ahead] = [-back, 1. - back].map(|far| near.ground.flatten(beside(world, u, wind, far)));
        let (lee, waves) = (sub(ahead, foot), waves(u, world.radius));
        let (tufts, gives) = (Mesh::default(), Vec::new());
        all.push((i, Tree { at: u, tile: near.id, foot, lee, tall, waves, tufts, gives }));
    }
    all
}

/// The wood on some tiles: trees that grew up in this storm. Their trunks bend away from it, and their crowns, which
/// move and so are drawn by [`Storm`], stream out behind them.
pub fn wood(world: &World, ids: &[usize], maker: &mut Maker) {
    let inside = |id: usize| ids.contains(&id);
    skin(world, maker, &bends(world, 1., inside), inside, 0.02, Stuff::Bare);
    for (_, tree) in trees(world, inside) {
        let ring = |at: Point3, r: f64| -> Vec<Point3> {
            [[r, 0.], [0., r], [-r, 0.], [0., -r]].map(|[a, b]| add(tree.on(at), [a, b, 0.])).to_vec()
        };
        let bent = [([0., 0., 0.], 0.6), ([0.07, 0., 0.3], 0.42), ([0.2, 0., 0.54], 0.34)];
        let trunk = bent.map(|(at, r)| ring(at, r));
        maker.on(&world.tiles[tree.tile]).loft(&trunk, Stuff::OfNight, None, Top::default());
    }
}

/// The boughs of a tree: how far behind its foot each begins, how far aside and how high, how long and how wide it is,
/// all as parts of the height of the tree. The storm lets them grow on the lee only.
const BOUGHS: [[f64; 5]; 4] = [
    [0.12, 0.19, 0.54, 0.7, 0.2],
    [0.06, -0.19, 0.55, 0.76, 0.2],
    [0.5, 0.02, 0.62, 0.72, 0.2],
    [-0.02, 0.01, 0.7, 0.86, 0.23],
];
/// So many tufts of leaves a bough has behind each other, and side by side.
const TUFTS: [usize; 2] = [3, 4];
/// Their tones by how much they look into the light.
const LEAVES: [(f64, Stuff); 4] =
    [(0.84, Stuff::WavePale), (0.46, Stuff::WaveGlacier), (0.28, Stuff::WaveShade), (-9., Stuff::WaveDusk)];
/// How far a gust takes the end of a crown along, and how far each bough swings by itself, as parts of the height.
const GUST: f64 = 0.17;
const SWING: f64 = 0.05;

impl Tree {
    /// A place behind the foot, aside and up, as parts of the height.
    fn on(&self, [far, side, z]: Point3) -> Point3 {
        let aside = [-self.lee[1], self.lee[0]];
        let [x, y] = add(self.foot, mul(add(mul(self.lee, far), mul(aside, side)), self.tall));
        [x, y, z * self.tall]
    }

    fn grow(&mut self, tile: &Tile, seed: i32) {
        let mut maker = Maker::default();
        maker.on(tile);
        let (lee, tall) = (self.lee, self.tall);
        let aside = [-lee[1], lee[0]];
        let light = compass([0.8, 0.6]);
        let light = unit([light[0], light[1], 0.9]);
        let [rows, row] = TUFTS;
        for (b, [far, side, high, long, wide]) in BOUGHS.into_iter().enumerate() {
            let p = |s: i32| hash([seed, b as i32, s]);
            let (side, long) = (side + mix(-0.06, 0.06, p(243)), long * mix(0.8, 1.15, p(245)));
            // each goes its own way a little, and upwards
            let (apart, rise) = (mix(-0.16, 0.16, p(247)) + 0.4 * side, mix(0.06, 0.2, p(249)));
            for (i, j) in (0..rows).flat_map(|i| (0..row).map(move |j| (i, j))) {
                let q = |s: i32| hash([seed, b as i32, (i * row + j) as i32, s]);
                let t = (i as f64 + 0.8 * q(235)) / rows as f64;
                // from one side over the top to the other
                let around = PI * (j as f64 + 0.1 + 0.8 * q(237)) / row as f64;
                let (over, up) = (cos(around), sin(around));
                let at = |t: f64, share: f64| {
                    let wide = share * wide * sin(PI * (0.14 + 0.72 * t.min(1.))).sqrt();
                    let place =
                        [far + long * t, side + apart * t + wide * over, high + rise * t + 0.8 * wide * up];
                    self.on(place)
                };
                // the end towards the wind looks back into it
                let back = 0.8 - 1.4 * t;
                // and all boughs of one side share its light
                let over = over + 4. * side;
                let looks = add([aside[0] * over, aside[1] * over, up], [-lee[0] * back, -lee[1] * back, 0.]);
                let bright = dot(unit(looks), light) + mix(-0.05, 0.05, q(239));
                let stuff = LEAVES.iter().find(|(from, _)| bright > *from).unwrap_or(&LEAVES[3]).1;
                let end = t + mix(0.4, 0.62, q(241));
                let blade = Blade {
                    root: at(t, 0.85),
                    tip: at(end, 1.1),
                    half: 0.1 * tall,
                    bend: 0.05 * tall,
                    stuff,
                };
                blade.draw(&mut maker);
                // what is far from the trunk gives way more
                self.gives.push(0.2 + 0.75 * (far + long * (t + end) / 2.));
            }
        }
        self.tufts = maker.mesh;
    }

    /// Its crown after so many seconds: a gust lays it over quickly, and it swings back slowly.
    fn sway(&self, mesh: &mut Mesh, ground: &Ground, time: f64) {
        let gone = self.waves - time / BEAT;
        let gone = TAU * (gone - gone.floor());
        let gust = 0.72 * cos(gone) + 0.28 * sin(2. * gone);
        let aside = [-self.lee[1], self.lee[0]];
        // how far each bough goes, in space and upwards
        let ways: [(Vec3, f32); 4] = std::array::from_fn(|b| {
            let swing = SWING * sin(TAU * time / (0.31 * BEAT) + 9. * self.waves + 1.9 * b as f64);
            let [x, y] = mul(add(mul(self.lee, GUST * gust), mul(aside, swing)), self.tall);
            let z = (0.4 * swing - 0.3 * GUST * gust) * self.tall;
            let way = add(add(mul(ground.x, x), mul(ground.y, y)), mul(ground.up, z)).map(|v| v as f32);
            (Vec3 { x: way[0], y: way[1], z: way[2] }, z as f32)
        });
        let (first, tufts) = (mesh.points.len() as u32, TUFTS[0] * TUFTS[1]);
        for (i, (face, gives)) in self.tufts.faces.iter().zip(&self.gives).enumerate() {
            let ((way, up), gives) = (ways[i / tufts], *gives as f32);
            let points = &self.tufts.points[face.first as usize..][..face.count.into()];
            let moved = |p: &Point| Point { at: p.at + way * gives, height: p.height + up * gives };
            mesh.points.extend(points.iter().map(moved));
            mesh.faces.push(Face { mid: face.mid + way * gives, first: face.first + first, ..*face });
        }
    }
}
