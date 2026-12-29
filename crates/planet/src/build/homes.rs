//! The planets of the five races: their ground, shores, water and what grows there. That of ice is in `land`, `sea`
//! and `spires`. Basalt is one form all over, the hexagon column. So is each of these, and each has its own file:
//! `pearl` the skin that winds. Nothing on them is strewn by chance, and what stands up is a body, seen from everywhere.
//! A race whose planet is not drawn yet has the ground of ice.

use super::chance::hash;
use super::land::{at, under, wet};
use super::materials::Stuff;
use super::mesh::{Maker, Stroke, Top};
use super::sphere::{Point2, Point3, SEA, Tile, add, area, inset, length, lerp, mul, sub, unit, within};
use super::world::World;
use super::{land, pearl, sea};
use crate::{Colour, Home, Only};

/// So high flat things lie on the ground.
pub(super) const LIE: f64 = 0.03;

/// Ground, shores and what lies on empty land.
pub fn land(world: &World, maker: &mut Maker) {
    match world.home {
        Home::Pearl => pearl::land(world, maker),
        _ => land::land(world, maker),
    }
}

/// The water and what floats on it. Which tiles of it are frozen.
pub fn water(world: &World, maker: &mut Maker) -> Vec<bool> {
    match world.home {
        Home::Pearl => pearl::water(world, maker),
        _ => return sea::sea(world, maker),
    }
    vec![false; world.tiles.len()]
}

/// What grows on some tiles that touch. False where that are the needles of ice.
pub fn wood(world: &World, ids: &[usize], maker: &mut Maker) -> bool {
    match world.home {
        Home::Pearl => pearl::wood(world, ids, maker),
        _ => return false,
    }
    true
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
