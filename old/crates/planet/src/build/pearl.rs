//! The planet of the white shell: one skin that flows. Nothing on it is broken or strewn. Every shore is one smooth
//! line, and all that lies beside it follows that line at even distances, as the growth lines of a shell do.

use std::f64::consts::TAU;

use super::chance::noise3;
use super::contour::{Net, contours, depth, even};
use super::flow::{STEPS, band, bends, fan, skin};
use super::homes::{LIE, bed, flat, line};
use super::land::{FOOT, at, wet};
use super::materials::Stuff;
use super::mesh::{Maker, Stroke, Top};
use super::sphere::{
    Ground, Point2, Point3, SEA, Tile, add, atan2, cross, dot, inset, length, lerp, mul, sub, tile_at, unit,
};
use super::world::{Kind, World};
use crate::{Colour, Only};

/// So much of half a side of a tile is round.
const SOFT: f64 = 0.58;
/// So far from the shore the first line runs, on both sides of it.
const BESIDE: f64 = 2.6;

/// The land with its smooth shore. Inside of it one fine line follows the shore, nothing else lies on the skin.
pub fn land(world: &World, maker: &mut Maker) {
    let dry = |id: usize| !wet(world, id);
    let shore = bends(world, SOFT, dry);
    skin(world, maker, &shore, dry, 0., Stuff::Ice);
    // the shallow water goes on below it: it shows where a corner of the land is gone, and no gap can open
    for tile in world.tiles.iter().filter(|t| dry(t.id) && t.beside.iter().any(|k| !dry(*k))) {
        let bed: Vec<Point3> = inset(&tile.outline, -0.08).iter().map(|p| at(tile, *p, SEA - 0.01)).collect();
        maker.on(tile).face(&bed, Stuff::OfNight, Top::default());
    }
    for bend in &shore {
        let tile = &world.tiles[bend.lone];
        for i in 0..STEPS {
            let [a, b] = [i, i + 1].map(|i| tile.ground.flatten(bend.lapped(i, 0.)));
            wall(maker, tile, a, b);
            let free = |id: usize| matches!(world.sites[id].kind, Kind::Empty | Kind::Base | Kind::Drill);
            let ends = [i, i + 1].map(|i| bend.beside(i, -BESIDE));
            line(world, tile, maker, ends, (flat(Colour::Pale), LIE), &free);
        }
        if bend.inside {
            // water shows where the corner of the land is gone
            fan(world, maker, bend, SEA + 0.03, Stuff::OfNight);
        }
    }
}

/// The skin comes down to the water in even layers.
fn wall(maker: &mut Maker, tile: &Tile, a: Point2, b: Point2) {
    let layers = [(0., Stuff::OfPale), (1.3, Stuff::OfSteel)];
    for (i, (from, stuff)) in layers.into_iter().enumerate() {
        let to = layers.get(i + 1).map_or(FOOT, |next| -next.0);
        let four = [at(tile, a, to), at(tile, b, to), at(tile, b, -from - 0.003), at(tile, a, -from - 0.003)];
        maker.on(tile).face(&four, stuff, Top::default());
    }
}

/// Still, black water. The line on the land has two answers on it, as far from the shore and as smooth.
pub fn water(world: &World, maker: &mut Maker) {
    let is = |id: usize| wet(world, id);
    bed(world, maker);
    let shore = bends(world, SOFT, |id| !is(id));
    for (far, colour) in [(BESIDE, Colour::Glacier), (2. * BESIDE, Colour::Shade)] {
        for bend in &shore {
            for i in 0..STEPS {
                let [a, b] = [i, i + 1].map(|i| bend.beside(i, far));
                line(world, &world.tiles[bend.lone], maker, [a, b], (flat(colour), SEA + 0.06), &is);
            }
        }
    }
}

/// So much of half a side is round at the rim of a grove.
const ROUND: f64 = 0.8;
/// From the rim to the first turn of the skin, from there to the next one, and how much closer they get on each unit
/// further inside.
const FIRST: f64 = 2.;
const APART: f64 = 2.3;
const CLOSER: f64 = 0.05;
/// In a grove deeper than this they would get closer than a pixel and glitter: there they stay nearly even.
const LARGE: f64 = 15.;
const EVEN: f64 = 0.006;
/// Units from point to point along the skin.
const STEP: f64 = 1.4;
const NET: Net = Net { fine: 9, moved: 0. };
/// Shorter pieces are left out.
const LEAST: f64 = 16.;

/// A grove: one skin that stands on edge and winds from the rim to the middle, turn beside turn, as the growth lines
/// of a shell do. It wavers and leans outwards like the rim of a coral; its lip swells and thins.
pub fn wood(world: &World, ids: &[usize], maker: &mut Maker) {
    let inside = |id: usize| ids.contains(&id);
    let rim = bends(world, ROUND, inside);
    skin(world, maker, &rim, inside, 0.02, Stuff::Bare);
    // the skin of the land goes on to the first turn
    for bend in &rim {
        band(world, maker, bend, [-FIRST - 0.15, 0.15], 0.05, Stuff::Ice, |id| {
            !wet(world, id) || id == bend.lone
        });
    }
    let edge = even(&rim, world.radius);
    let deep = |u: Point3| depth(&edge, u, world.radius);
    // further inside the turns waver more
    let wavers = |u: Point3| {
        let much = 3. * (deep(u) / 4.).min(1.) / world.radius;
        let way = [211, 213, 215].map(|seed| noise3(mul(u, world.radius / 7.), seed) - 0.5);
        deep(unit(add(u, mul(way, much))))
    };
    let mut draw = |line: &[Point3], first: bool| {
        let closed = line[0] == line[line.len() - 1];
        let long = line.windows(2).map(|pair| length(sub(pair[1], pair[0]))).sum::<f64>() * world.radius;
        if long > LEAST {
            let count = (long / STEP).round().max(30.) as usize;
            Ribbon { world, line: calm(line, closed, count), closed, first }.draw(maker, &deep);
        }
    };
    // the first turn closes and runs beside the rim
    for line in contours(world, ids, NET, |u| ((deep(u) - FIRST) / 99., 0.)) {
        draw(&line.points, true);
    }
    // all others are one line that winds around the deepest place
    let spots = ids.iter().flat_map(|id| {
        let tile = &world.tiles[*id];
        tile.corners.iter().map(|c| unit(lerp(tile.ground.up, *c, 0.5))).chain([tile.ground.up])
    });
    let deepest = spots.map(|u| (deep(u), u)).fold((0., [0.; 3]), |a, b| if b.0 > a.0 { b } else { a }).1;
    let around = Ground::new(deepest, world.radius);
    let closer = if deep(deepest) > LARGE { EVEN } else { CLOSER };
    let height = |u: Point3| {
        let far = wavers(u) - FIRST;
        (far * (1. + closer * far) / APART, atan2(dot(u, around.y), dot(u, around.x)) / TAU)
    };
    for line in contours(world, ids, NET, height) {
        let within = |u: &Point3| wavers(*u) > FIRST + 0.6 * APART;
        for part in line.points.chunk_by(|a, b| within(a) && within(b)).filter(|part| part.len() > 2) {
            draw(part, false);
        }
    }
}

/// The same line without its kinks, with so many points evenly apart.
fn calm(line: &[Point3], closed: bool, count: usize) -> Vec<Point3> {
    let n = line.len();
    let mut line = line.to_vec();
    for _ in 0..28 {
        let before = line.clone();
        for i in 0..n {
            let [a, b] = if closed {
                [before[(i + n - 2) % (n - 1)], before[(i + 1) % (n - 1)]]
            } else {
                [before[i.saturating_sub(1)], before[(i + 1).min(n - 1)]]
            };
            if closed || i > 0 && i + 1 < n {
                line[i] = unit(add(before[i], mul(add(a, b), 0.5)));
            }
        }
    }
    let long: f64 = line.windows(2).map(|pair| length(sub(pair[1], pair[0]))).sum();
    let (mut out, mut gone) = (vec![line[0]], 0.);
    for pair in line.windows(2) {
        let part = length(sub(pair[1], pair[0]));
        while out.len() < count && gone + part >= long * out.len() as f64 / count as f64 {
            let t = (long * out.len() as f64 / count as f64 - gone) / part;
            out.push(unit(lerp(pair[0], pair[1], t)));
        }
        gone += part;
    }
    out.push(line[n - 1]);
    out
}

/// The tones of a skin from its foot to its lip, and how bright each may be: a side that looks into the light is
/// brighter, and all of it is towards the lip.
const TONES: [(Stuff, f64); 5] = [
    (Stuff::OfDusk, 0.04),
    (Stuff::OfShade, 0.28),
    (Stuff::OfSteel, 0.52),
    (Stuff::OfGlacier, 0.76),
    (Stuff::OfPale, 9.),
];

/// A skin that stands along a line, with the middle of the grove to its left.
struct Ribbon<'a> {
    world: &'a World,
    line: Vec<Point3>,
    closed: bool,
    first: bool,
}

/// Where the foot, the ends of the tones and the lip of one side of the skin lie, as directions, and how high.
type Side = [(Point3, f64); 6];

impl Ribbon<'_> {
    /// The skin at a point of its line: its outside and its inside.
    fn cut(&self, i: usize, deep: &impl Fn(Point3) -> f64) -> [Side; 2] {
        let (line, radius) = (&self.line, self.world.radius);
        let (u, last) = (line[i], line.len() - 1);
        let noise = |size: f64, seed: i32| 2. * noise3(mul(u, radius / size), seed) - 1.;
        let [before, after] = if self.closed {
            [line[(i + last - 1) % last], line[(i + 1) % last]]
        } else {
            [line[i.saturating_sub(1)], line[(i + 1).min(last)]]
        };
        let out = unit(cross(unit(sub(after, before)), u));
        // an open one rises out of the ground and goes back into it
        let end = if self.closed { 1. } else { (i.min(last - i) as f64 * STEP / 6.).min(1.) };
        let end = end * (2. - end);
        let far = deep(u);
        let wave = noise(5., 201);
        // as high as the needles of basalt, however large the grove is
        let high = (0.8 + 4.9 * far / (far + 5.)) * (1. + 0.25 * wave) * end;
        let lean = (0.36 * high * (1. + 0.5 * wave)).min(far - 1.2).max(0.);
        let lip = (0.55 + 0.4 * noise(4.2, 205)) * (0.35 + 0.65 * end);
        let ground = Ground::new(u, radius);
        let light = 0.8 * dot(out, ground.east) + 0.6 * dot(out, ground.north);
        [1., -1.].map(|side| {
            let mut from = 0.;
            std::array::from_fn(|k| {
                let ends = |k: usize| (TONES[k - 1].1 + 0.04 - 0.34 * side * light) / 0.75;
                let t = if k == 0 { 0. } else { ends(k).clamp(from, 1.) };
                from = t;
                let aside = lean * t * t + side * lip * 0.5 * t;
                (unit(add(u, mul(out, aside / radius))), 0.02 + high * t)
            })
        })
    }

    fn draw(&self, maker: &mut Maker, deep: &impl Fn(Point3) -> f64) {
        let cuts: Vec<[Side; 2]> = (0..self.line.len()).map(|i| self.cut(i, deep)).collect();
        let tiles: Vec<&Tile> = self.line.iter().map(|u| tile_at(&self.world.tiles, *u, None)).collect();
        // on the whole planet a piece is hardly two pixels long: there every second cut is enough
        for (only, step) in [(Only::Near, 1), (Only::Far, 2)] {
            for from in (0..cuts.len() - 1).step_by(step) {
                let to = (from + step).min(cuts.len() - 1);
                self.piece(maker, tiles[from], [&cuts[from], &cuts[to]], only);
                // at the border of two tiles it lies on both, or a gap opens there
                let next = if self.closed && to == cuts.len() - 1 { tiles[0] } else { tiles[to] };
                if next.id != tiles[from].id {
                    self.piece(maker, next, [&cuts[from], &cuts[to]], only);
                }
            }
        }
    }

    /// From one cut to the next.
    fn piece(&self, maker: &mut Maker, tile: &Tile, [[a, c], [b, d]]: [&[Side; 2]; 2], only: Only) {
        maker.on(tile);
        let on = |(u, z): (Point3, f64)| at(tile, tile.ground.flatten(u), z);
        let top = Top { only, ..Top::default() };
        // the outside leans over, so it is turned upwards: what looks down is black everywhere
        let mut outside = |k: usize, l: usize, stuff: Stuff| {
            maker.face(&[a[l], b[l], b[k], a[k]].map(on), stuff, top);
        };
        if self.first {
            // the land itself rises into the first turn
            outside(0, 3, Stuff::OfPale);
            outside(3, 5, Stuff::OfPale);
        } else {
            (0..5).for_each(|k| outside(k, k + 1, TONES[k].0));
        }
        for (k, (stuff, _)) in TONES.into_iter().enumerate() {
            maker.face(&[d[k], c[k], c[k + 1], d[k + 1]].map(on), stuff, top);
        }
        maker.face(&[a[5], b[5], d[5], c[5]].map(on), Stuff::OfSnow, top);
        let light =
            Stroke { colour: Colour::Snow, only, hide: 0.5, wall: Some([0., 0., 1.]), ..Stroke::default() };
        maker.line(&[a[5], b[5]].map(|(u, z)| on((u, z + 0.05))), light);
    }
}
