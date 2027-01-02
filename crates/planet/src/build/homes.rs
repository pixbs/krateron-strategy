//! The planets of the five races: their ground, shores, water and what grows there. That of ice is in `land`, `sea`
//! and `spires`. Basalt is one form all over, the hexagon column. So is each of these, and each has its own file:
//! `pearl` the skin that winds, `caps` the lid on a foot, `crust` the broken plate, `dunes` the layer and the ridge,
//! `storm` the bent blade and the wave. Nothing on them is strewn by chance, and what stands up is a body, seen from
//! everywhere.

use std::f64::consts::FRAC_PI_3;

use super::chance::hash;
use super::land::{FOOT, at, right, side, under, wet};
use super::materials::Stuff;
use super::mesh::{Maker, Stroke, Top};
use super::sphere::{Point2, Point3, SEA, Tile, add, area, inset, length, lerp, mul, sub, unit, within};
use super::world::World;
use super::{caps, crust, dunes, land, pearl, sea, storm};
use crate::maths::{cos, sin};
use crate::{Colour, Ground, Only};

const COS30: f64 = 0.866_025_403_784_438_6;
/// So high flat things lie on the ground.
pub(super) const LIE: f64 = 0.03;

/// Ground, shores and what lies on empty land.
pub fn land(world: &World, maker: &mut Maker) {
    match world.home.ground {
        Ground::Pearl => pearl::land(world, maker),
        Ground::Moss => plain(world, maker),
        Ground::Lava => {
            plain(world, maker);
            crust::land(world, maker);
        }
        Ground::Sand => {
            plain(world, maker);
            dunes::land(world, maker);
        }
        // its grass moves: `Storm` keeps it
        Ground::Moor => plain(world, maker),
        Ground::Ice => land::land(world, maker),
    }
}

/// The water and what floats on it. Which tiles of it are frozen.
pub fn water(world: &World, maker: &mut Maker) -> Vec<bool> {
    match world.home.ground {
        Ground::Pearl => pearl::water(world, maker),
        Ground::Moss => caps::water(world, maker),
        Ground::Lava => crust::water(world, maker),
        Ground::Sand => dunes::water(world, maker),
        // its waves move: `Storm` draws them
        Ground::Moor => bed(world, maker),
        Ground::Ice => return sea::sea(world, maker),
    }
    vec![false; world.tiles.len()]
}

/// What grows on some tiles that touch. False where that are the needles of ice.
pub fn wood(world: &World, ids: &[usize], maker: &mut Maker) -> bool {
    match world.home.ground {
        Ground::Pearl => pearl::wood(world, ids, maker),
        Ground::Moss => caps::wood(world, ids, maker),
        Ground::Lava => crust::wood(world, ids, maker),
        Ground::Sand => dunes::wood(world, ids, maker),
        Ground::Moor => storm::wood(world, ids, maker),
        Ground::Ice => return false,
    }
    true
}

/// Empty ground, and a cliff wherever it meets the water.
fn plain(world: &World, maker: &mut Maker) {
    for tile in world.tiles.iter().filter(|t| !wet(world, t.id)) {
        let ground: Vec<Point3> = inset(&tile.outline, -0.02).iter().map(|p| at(tile, *p, 0.)).collect();
        maker.on(tile).face(&ground, Stuff::Ice, Top { mid: Some([0.; 3]), ..Top::default() });
        for k in (0..tile.beside.len()).filter(|k| wet(world, tile.beside[*k])) {
            cliff(world.home.ground, maker, tile, k);
        }
    }
}

/// The wall below side k of a tile: layers that run on at one height around the whole land. First those of a wall that
/// looks right, then those of one that looks left. How deep each begins.
fn cliff(ground: Ground, maker: &mut Maker, tile: &Tile, k: usize) {
    use Stuff::{OfDusk, OfGlacier, OfNight, OfPale, OfShade, OfSteel};
    let [lit, dark]: [&[(f64, Stuff)]; 2] = match ground {
        Ground::Moss => [&[(0., OfPale), (1.1, OfDusk)], &[(0., OfSteel), (1.1, OfDusk)]],
        Ground::Lava => [&[(0., OfShade), (0.8, OfNight)], &[(0., OfNight)]],
        Ground::Sand => [
            &[(0., OfGlacier), (0.8, OfShade), (1.3, OfSteel), (2.1, OfShade)],
            &[(0., OfShade), (0.8, OfNight)],
        ],
        Ground::Moor => [&[(0., OfGlacier), (0.8, OfShade)], &[(0., OfShade), (0.8, OfNight)]],
        _ => [&[], &[]],
    };
    let (a, b) = side(tile, k);
    let d = mul(sub(b, a), 1. / length(sub(b, a)));
    let layers = if right(d) > -0.1 { lit } else { dark };
    for (i, (from, stuff)) in layers.iter().enumerate() {
        let to = layers.get(i + 1).map_or(FOOT, |next| -next.0);
        let wall = [at(tile, a, to), at(tile, b, to), at(tile, b, -from - 0.003), at(tile, a, -from - 0.003)];
        maker.on(tile).face(&wall, *stuff, Top::default());
    }
}

/// How the wood on each tile is turned: a whole number of sixths, and no two neighbours the same way.
pub(super) fn turns(world: &World, ids: &[usize]) -> Vec<f64> {
    let mut turns: Vec<Option<i32>> = vec![None; world.tiles.len()];
    for &id in ids {
        let start = (hash([id as i32, 9]) * 6.) as i32;
        let other = |t: &i32| world.tiles[id].beside.iter().all(|k| turns[*k] != Some(*t));
        turns[id] = Some((0..6).map(|k| (start + k) % 6).find(other).unwrap_or(start));
    }
    ids.iter().filter_map(|id| turns[*id]).map(|turn| f64::from(turn) * FRAC_PI_3).collect()
}

/// East and north in the frame of a tile.
pub(super) fn compass([east, north]: Point2) -> Point2 {
    [east * COS30 - north * 0.5, east * 0.5 + north * COS30]
}

/// Back from the frame of a tile to east and north.
pub(super) fn uncompass([x, y]: Point2) -> Point2 {
    [x * COS30 + y * 0.5, y * COS30 - x * 0.5]
}

pub(super) fn turned([x, y]: Point2, angle: f64) -> Point2 {
    let (s, c) = (sin(angle), cos(angle));
    [x * c - y * s, x * s + y * c]
}

/// From `low` to `high` by a number from 0 to 1.
pub(super) fn mix(low: f64, high: f64, t: f64) -> f64 {
    low + (high - low) * t
}

/// A flat convex shape, counter-clockwise, on all tiles that `may` carry it: near its middle lies `near`.
pub(super) fn lay(
    world: &World,
    near: &Tile,
    maker: &mut Maker,
    ways: &[Point3],
    (stuff, z): (Stuff, f64),
    only: Only,
    may: impl Fn(usize) -> bool,
) {
    let mid = unit(ways.iter().copied().reduce(add).unwrap_or_default());
    let top = Top { number: maker.number(), only, ..Top::default() };
    let first = under(&world.tiles, mid, near);
    let (mut seen, mut next) = (vec![first.id], 0);
    while next < seen.len() {
        let tile = &world.tiles[seen[next]];
        next += 1;
        let flat: Vec<Point2> = ways.iter().map(|u| tile.ground.flatten(*u)).collect();
        let piece = within(&flat, &tile.wide);
        let empty = piece.len() < 3 || area(&piece) < 1e-4;
        // its middle may lie on a tile that has next to nothing of it
        if empty && next > 1 {
            continue;
        }
        for k in &tile.beside {
            if !seen.contains(k) {
                seen.push(*k);
            }
        }
        if !empty && may(tile.id) {
            let points: Vec<Point3> = piece.iter().map(|p| at(tile, *p, z)).collect();
            maker.on(tile).face(&points, stuff, top);
        }
    }
}

/// A line of one pixel along the ground.
pub(super) fn line(
    world: &World,
    near: &Tile,
    maker: &mut Maker,
    [a, b]: [Point3; 2],
    (look, z): (Stroke, f64),
    may: &impl Fn(usize) -> bool,
) {
    let steps = (length(sub(a, b)) * world.radius / 2.5).ceil().max(1.) as usize;
    let mut near = under(&world.tiles, a, near);
    for i in 0..steps {
        let [u, v] = [i, i + 1].map(|i| unit(lerp(a, b, i as f64 / steps as f64)));
        let mid = unit(add(u, v));
        near = under(&world.tiles, mid, near);
        if may(near.id) {
            let ends = [u, v].map(|u| at(near, near.ground.flatten(u), z));
            maker.on(near).line(&ends, look);
        }
    }
}

/// How a line on the ground looks.
pub(super) fn flat(colour: Colour) -> Stroke {
    Stroke { colour, only: Only::Near, wall: Some([0., 0., 1.]), hide: 0.6, ..Stroke::default() }
}

/// A corner of a pattern moved a little, the same way for all shapes that meet there.
pub(super) fn shaken(u: Point3, much: f64) -> Point3 {
    let key = u.map(|v| (v * 4000.).round() as i32);
    let way = [1, 2, 3].map(|k| hash([key[0], key[1], key[2], k]) - 0.5);
    unit(add(u, mul(way, much)))
}

/// The plain bed of the water.
pub(super) fn bed(world: &World, maker: &mut Maker) {
    for tile in world.tiles.iter().filter(|t| wet(world, t.id)) {
        let ground: Vec<Point3> = inset(&tile.outline, -0.02).iter().map(|p| at(tile, *p, SEA)).collect();
        maker.on(tile).face(&ground, Stuff::Deep, Top { mid: Some([0., 0., SEA]), ..Top::default() });
    }
}
