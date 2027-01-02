//! The saucer monument: long low planting beds in even rows with a path across in turns, and on each tile where it finds
//! room one flat thing of concrete, a roof on columns or a round basin.

use std::f64::consts::PI;

use super::super::materials::Stuff;
use super::super::mesh::Maker;
use super::super::sphere::{Point2, add};
use super::{EDGE, Lay, Plan, SPAN, Thing, square, whole};
use crate::{Colour, Only};

pub(in super::super) const PLANS: [Plan; 2] = [
    Plan {
        only: Only::Near,
        step: LONG,
        lanes: &[0., 7.3, 12.5, 17.7],
        along: 1.,
        edge: EDGE,
        swing: |_| 0.,
        gap: |i, lane| (i + 4 * (lane as i32 % 2)).rem_euclid(8) == 0,
        things: THINGS,
        rows: |lay, maker| beds(lay, maker, [4, 8], 1.5, 1.),
    },
    Plan {
        only: Only::Far,
        step: LONG,
        lanes: &[0., 12.2],
        along: 1.,
        edge: EDGE,
        swing: |_| 0.,
        gap: |i, lane| (i + 8 * (lane as i32 % 2)).rem_euclid(16) == 0,
        things: THINGS,
        rows: |lay, maker| beds(lay, maker, [2, 16], 2.8, 2.),
    },
];

/// A piece of a bed.
const LONG: f64 = SPAN / 8.;
/// Half of a path.
const PATH: f64 = 0.9;
/// The roof from the light before it: west and east, north and south, height.
const ROOF: ([f64; 2], [f64; 2], f64) = ([-15., 5.], [-8., -2.8], 4.);
/// The basin: its middle from the light behind it, half its width.
const BASIN: (Point2, f64) = ([8., 7.8], 7.2);

const THINGS: [Option<Thing>; 2] = [
    Some(Thing { outline: || square(ROOF.0, ROOF.1), build: roof }),
    Some(Thing { outline: || ring([0.; 2], 1.), build: basin }),
];

/// `count`: beds between two rows of light, and pieces between two paths. `deep`: half of a bed from north to south.
/// `size`: how many times as high as near.
fn beds(lay: &Lay, maker: &mut Maker, [count, pieces]: [i32; 2], deep: f64, size: f64) {
    for (band, n) in lay.bands().flat_map(|band| (1..=count).map(move |n| (band, n))) {
        let y = (f64::from(band) + f64::from(n) / f64::from(count + 1)) * SPAN;
        for k in lay.places(LONG * f64::from(pieces)) {
            bed(lay, maker, [k * pieces - (n - 1) % 2 * pieces / 2, pieces], [y - deep, y + deep], size);
        }
    }
}

/// A bed from one path to the next: its first piece, and how many there are.
fn bed(lay: &Lay, maker: &mut Maker, [first, count]: [i32; 2], across: [f64; 2], size: f64) {
    let end = |k: i32| {
        let path = f64::from(i32::from(k == 0) - i32::from(k == count)) * PATH * size;
        f64::from(first + k) * LONG + path
    };
    let piece = |k: i32| square([end(k), end(k + 1)], across);
    let mut there: Vec<bool> = (0..count).map(|k| lay.clear(&piece(k))).collect();
    whole(&mut there, 2 + size as usize);
    let all: Vec<i32> = (0..count).collect();
    let free = |k: &i32| there[*k as usize];
    // A bed bends with the ground from tile to tile. Its front leans back, so it is seen from right above too.
    for run in all.chunk_by(|a, b| free(a) == free(b)).filter(|run| free(&run[0])) {
        for part in lay.level(run, piece) {
            let long = [end(part[0]), end(part[part.len() - 1] + 1)];
            let top = square(long, [across[0], across[1] - 0.8 * size]);
            lay.walls(maker, &square(long, across), &top, [0., 1.2 * size], Stuff::LandLit);
            lay.lid(maker, &top, 1.2 * size, Stuff::Pale);
        }
    }
}

/// A thin slab on a dark hall that stands back below it, with even columns along both sides, and an arm on a post.
fn roof(lay: &Lay, maker: &mut Maker, at: Point2) {
    let ([west, east], [north, south], high) = ROOF;
    let moved = |points: Vec<Point2>| points.into_iter().map(|p| add(p, at)).collect::<Vec<_>>();
    let hall = moved(square([west + 1., east - 1.], [north + 0.8, south - 0.8]));
    let slab = moved(square([west, east], [north, south]));
    let far = lay.plan.only == Only::Far;
    let foot = if far { moved(square([west, east], [north, south + 1.6])) } else { hall.clone() };
    lay.walls(maker, &foot, &hall, [0., high - 1.], Stuff::LandDark);
    lay.walls(maker, &slab, &slab, [high - 1., high], Stuff::LandLit);
    lay.lid(maker, &slab, high, Stuff::Milk);
    if far {
        return;
    }
    let to = |x: f64, y: f64, z: f64| [x + at[0], y + at[1], z];
    for k in 0..7 {
        let x = west + 1.3 + 3. * f64::from(k);
        lay.line(maker, [to(x, south, 0.7), to(x, south, high - 1.)], Colour::Frost);
    }
    let mid = (north + south) / 2.;
    lay.line(maker, [to(west + 3., mid, high + 0.1), to(east - 3., mid, high + 0.1)], Colour::Shade);
    let arm = [to(9., -4.6, high), to(17., -9.6, high)];
    if arm.iter().all(|[x, y, _]| lay.holds([*x, *y])) {
        lay.line(maker, [to(11., -5.8, 0.), to(11., -5.8, high)], Colour::Night);
        lay.line(maker, arm, Colour::Dusk);
    }
}

/// A part of the basin's width, clockwise.
fn ring([x, y]: Point2, part: f64) -> Vec<Point2> {
    let ([a, b], half) = BASIN;
    let point = |k| {
        let (sin, cos) = (f64::from(k) * PI / 8.).sin_cos();
        [x + a + part * half * cos, y + b + part * half * sin * 0.577]
    };
    (0..16).map(point).collect()
}

/// A low round bowl: a sloping wall, a broad rim and still water in it.
fn basin(lay: &Lay, maker: &mut Maker, at: Point2) {
    let (rim, inner) = (ring(at, 1.), ring(at, 0.62));
    lay.walls(maker, &ring(at, 0.72), &rim, [0., 2.4], Stuff::LandLit);
    lay.walls(maker, &rim, &inner, [2.4, 2.4], Stuff::Milk);
    lay.lid(maker, &inner, 2.4, Stuff::Steel);
}
