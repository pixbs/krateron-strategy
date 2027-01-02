//! The stealth keep: rows of low dark fins, every second row moved by half, and on some tiles a hut or a flat hatch.

use super::super::materials::Stuff;
use super::super::mesh::Maker;
use super::super::sphere::{Point2, add, lerp};
use super::{EDGE, Lay, Plan, SPAN, Thing, around, square};
use crate::{Colour, Only};

pub(in super::super) const PLANS: [Plan; 2] = [
    Plan {
        only: Only::Near,
        step: SPAN / 6.,
        lanes: &[0., 9.75, 16.25],
        along: 1.,
        edge: EDGE,
        swing: |_| -0.65,
        gap,
        things: [Some(HUT), Some(HATCH)],
        rows: |lay, maker| fins(lay, maker, 3, 1.),
    },
    Plan {
        only: Only::Far,
        step: SPAN / 4.,
        lanes: &[0., 13.],
        along: 1.,
        edge: EDGE,
        swing: |_| -1.,
        gap,
        things: [Some(HUT), Some(HATCH)],
        rows: |lay, maker| fins(lay, maker, 2, 1.5),
    },
];

/// The hut from the light before it: its foot, and its eaves with their height, clockwise from the north-west.
const FOOT: [Point2; 4] = [[-14.7, -9.9], [-2.7, -9.3], [-2.7, -4.6], [-13.7, -3.6]];
const EAVES: [[f64; 3]; 4] = [[-14.1, -9.3, 3.], [-3.3, -8.7, 2.6], [-3.3, -5.2, 2.6], [-13.3, -4.4, 3.]];
const RIDGE: [[f64; 3]; 2] = [[-11.7, -6.9, 6.], [-5.3, -7.1, 5.]];

const HUT: Thing = Thing { outline: || FOOT.to_vec(), build: hut };
const HATCH: Thing = Thing { outline: || lens(1., 1.), build: hatch };

/// A row is moved by half against the one before it, and so are the ways between its fins.
fn gap(i: i32, lane: usize) -> bool {
    (i - lane as i32 - 1).rem_euclid(2) == 0
}

/// `count`: rows between two rows of light. `size`: how many times as large as near.
fn fins(lay: &Lay, maker: &mut Maker, count: i32, size: f64) {
    let every = SPAN / 3. * size;
    for (band, n) in lay.bands().flat_map(|band| (1..=count).map(move |n| (band, n))) {
        let y = (f64::from(band) + f64::from(n) / f64::from(count + 1)) * SPAN;
        for i in lay.places(every) {
            fin(lay, maker, [(f64::from(i) + 0.5 * f64::from(n % 2)) * every, y], size);
        }
    }
}

/// A wedge: a steep edge in the west, a long slope to the east.
fn fin(lay: &Lay, maker: &mut Maker, [x, y]: Point2, size: f64) {
    let (west, east, deep) = (x + 0.6 * size, x + 6.2 * size, 2.1 * size);
    let foot = square([west, east], [y - deep, y + deep]);
    if !lay.clear(&foot) {
        return;
    }
    let [a, b, c, d] = [0, 1, 2, 3].map(|k| [foot[k][0], foot[k][1], 0.]);
    let (tip, end) = ([west + 0.8 * size, y, 5. * size], [east - 0.4 * size, y, 0.5 * size]);
    lay.face(maker, &[b, end, tip, a], Stuff::LandLit);
    lay.face(maker, &[d, tip, end, c], Stuff::Gloom);
    lay.face(maker, &[a, tip, d], Stuff::LandDark);
    lay.face(maker, &[c, end, b], Stuff::LandDark);
    lay.line(maker, [tip, lerp(tip, end, 0.45)], Colour::Glacier);
}

fn hut(lay: &Lay, maker: &mut Maker, at: Point2) {
    let moved = |[x, y, z]: [f64; 3]| [x + at[0], y + at[1], z];
    let ([a, b, c, d], [peak, low]) = (EAVES.map(moved), RIDGE.map(moved));
    for (k, [p, q]) in around(&FOOT.map(|p| add(p, at))).enumerate() {
        let (eave, next) = ([a, b, c, d][k], [a, b, c, d][(k + 1) % 4]);
        lay.face(maker, &[[p[0], p[1], 0.], [q[0], q[1], 0.], next, eave], Stuff::LandDark);
    }
    lay.face(maker, &[a, b, low, peak], Stuff::LandLit);
    lay.face(maker, &[b, c, low], Stuff::LandLit);
    lay.face(maker, &[c, d, peak, low], Stuff::Gloom);
    lay.face(maker, &[d, a, peak], Stuff::LandDark);
    for ends in [[a, b], [c, d], [peak, low]] {
        lay.line(maker, ends, Colour::Glacier);
    }
}

/// The hatch from the light behind it, clockwise, and a part of its length and its depth.
fn lens(long: f64, deep: f64) -> Vec<Point2> {
    [[-7.5, 0.], [-6., -2.4], [5., -2.4], [6.5, 0.], [5., 2.4], [-6., 2.4]]
        .map(|[x, y]| [6.5 + x * long, 6.5 + y * deep])
        .to_vec()
}

fn hatch(lay: &Lay, maker: &mut Maker, at: Point2) {
    let [low, high] = [lens(1., 1.), lens(0.8, 0.6)].map(|ring| ring.into_iter().map(|p| add(p, at)));
    let (low, high): (Vec<_>, Vec<_>) = (low.collect(), high.collect());
    lay.walls(maker, &low, &high, [0., 1.6], Stuff::LandDark);
    lay.lid(maker, &high, 1.6, Stuff::LandLit);
    let [x, y] = add(at, [6.5, 6.5]);
    lay.line(maker, [[x - 3.5, y, 1.7], [x + 3.5, y, 1.7]], Colour::Glacier);
}
