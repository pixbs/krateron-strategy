//! Lines that one wind has drawn: all of them run its way, evenly apart, over the whole planet.

use std::collections::VecDeque;
use std::f64::consts::PI;

use super::chance::hash;
use super::homes::{lay, mix};
use super::land::{at, under};
use super::materials::Stuff;
use super::mesh::{Maker, Top};
use super::sphere::{Ground, Point2, Point3, Tile, add, dot, length, lerp, mul, sides, sub, tile_at, unit};
use super::world::World;
use crate::Only;
use crate::maths::{cos, sin};

/// Units from point to point of a line.
pub const STEP: f64 = 1.5;
/// Two lines end where they come nearer to each other than this part of their even distance.
const CLOSE: f64 = 0.62;

/// So far, in units, from a place at an angle, counted from the east to the north.
pub fn beside(world: &World, u: Point3, angle: f64, far: f64) -> Point3 {
    let Ground { east, north, .. } = Ground::new(u, world.radius);
    unit(add(u, mul(add(mul(east, cos(angle)), mul(north, sin(angle))), far / world.radius)))
}

/// The lines. `way`: where the wind goes at a place, as an angle from the east to the north. `long`: the shortest and
/// the longest. They ask only for the planet itself, so nothing that is built there ever moves them.
pub fn trails(world: &World, apart: f64, long: [f64; 2], way: impl Fn(Point3) -> f64) -> Vec<Vec<Point3>> {
    let tiles = &world.tiles;
    let mut near: Vec<Vec<Point3>> = vec![Vec::new(); tiles.len()];
    let free = |near: &[Vec<Point3>], u: Point3, tile: &Tile, far: f64| {
        let limit = cos(far / world.radius);
        tile.beside.iter().chain([&tile.id]).all(|k| near[*k].iter().all(|v| dot(u, *v) < limit))
    };
    let mut all: Vec<Vec<Point3>> = Vec::new();
    for tile in tiles {
        let mut seeds = VecDeque::from([(tile.ground.up, tile)]);
        while let Some((seed, close)) = seeds.pop_front() {
            let start = under(tiles, seed, close);
            if !free(&near, seed, start, apart * 0.92) {
                continue;
            }
            let steps = mix(long[0], long[1], hash([all.len() as i32, 151])) / STEP / 2.;
            let mut line = VecDeque::from([(seed, start)]);
            for turn in [0., PI] {
                let (mut u, mut on) = (seed, start);
                for _ in 0..steps as usize {
                    u = beside(world, u, way(u) + turn, STEP);
                    on = under(tiles, u, on);
                    if !free(&near, u, on, apart * CLOSE) {
                        break;
                    }
                    if turn == 0. { line.push_back((u, on)) } else { line.push_front((u, on)) }
                }
            }
            for (i, (u, on)) in line.iter().enumerate() {
                near[on.id].push(*u);
                if i % 2 == 0 {
                    seeds.extend(
                        [PI / 2., -PI / 2.].map(|turn| (beside(world, *u, way(*u) + turn, apart), *on)),
                    );
                }
            }
            all.push(line.into_iter().map(|(u, _)| u).collect());
        }
    }
    all.retain(|line| line.len() > 5);
    all
}

/// The distance of a place from the tiles that are `closed`, 0 to 9.
pub fn room(world: &World, u: Point3, near: &Tile, closed: impl Fn(usize) -> bool) -> f64 {
    let tile = under(&world.tiles, u, near);
    if closed(tile.id) {
        return 0.;
    }
    let p = tile.ground.flatten(u);
    let far = |(a, b): (Point2, Point2)| {
        let (d, e, long) = (sub(b, a), sub(p, a), length(sub(b, a)));
        let s = ((e[0] * d[0] + e[1] * d[1]) / (long * long)).clamp(0., 1.);
        length(sub(lerp(a, b, s), p))
    };
    let shut = sides(&tile.outline).zip(&tile.beside).filter(|(_, k)| closed(**k));
    shut.map(|(ends, _)| far(ends)).fold(9., f64::min)
}

/// A flat stripe along a line, from one distance to its left to another, on all tiles that `may` carry it. Its faces are
/// numbered one after the other.
pub fn stripe(
    world: &World,
    maker: &mut Maker,
    line: &[Point3],
    way: &impl Fn(Point3) -> f64,
    (stuff, z): (Stuff, f64),
    reach: impl Fn(usize) -> [f64; 2],
    may: &impl Fn(usize) -> bool,
) {
    let tiles = &world.tiles;
    let edges: Vec<[Point3; 2]> = line
        .iter()
        .enumerate()
        .map(|(i, u)| reach(i).map(|far| beside(world, *u, way(*u) + PI / 2., far)))
        .collect();
    let mut near = tile_at(tiles, line[0], None);
    for (i, pair) in edges.windows(2).enumerate() {
        let four = [pair[0][0], pair[1][0], pair[1][1], pair[0][1]];
        near = under(tiles, pair[0][0], near);
        // most pieces lie on one tile as a whole
        if four.iter().all(|u| tile_at(tiles, *u, Some(near)).id == near.id) {
            if may(near.id) {
                let points = four.map(|u| at(near, near.ground.flatten(u), z));
                let top = Top { number: i as u16, only: Only::Near, ..Top::default() };
                maker.on(near).face(&points, stuff, top);
            }
        } else {
            lay(world, near, maker, &four, (stuff, z), Only::Near, may);
        }
    }
}
