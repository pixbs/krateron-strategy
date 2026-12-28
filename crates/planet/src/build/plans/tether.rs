//! The tether: low rows that swing in even waves, and a path with posts behind every row of light. A cable hangs from
//! post to post and is tied to a block where the field ends.

use std::f64::consts::PI;

use super::super::chance::hash;
use super::super::materials::Stuff;
use super::super::mesh::Maker;
use super::super::sphere::{Point2, lerp};
use super::{EDGE, Lay, Plan, SPAN, square, whole};
use crate::{Colour, Only};

pub(in super::super) const PLANS: [Plan; 2] = [
    Plan {
        only: Only::Near,
        step: SPAN / 12.,
        lanes: &[0., 7.8, 13., 18.2],
        along: 5.,
        edge: EDGE,
        swing: |_| 0.,
        gap: |_, lane| lane == 3,
        things: [None; 2],
        rows: |lay, maker| waves(lay, maker, &NEAR),
    },
    Plan {
        only: Only::Far,
        step: SPAN / 8.,
        lanes: &[0., 10.6, 18.7],
        along: 5.,
        edge: EDGE,
        swing: |_| 0.,
        gap: |_, lane| lane == 2,
        things: [None; 2],
        rows: |lay, maker| waves(lay, maker, &FAR),
    },
];

/// The rows between two rows of light: where they lie, into how many pieces a wave is cut, how far they swing, half of
/// their foot, how far their back leans, and how many times as high as near.
struct Waves {
    rows: &'static [f64],
    cuts: i32,
    swing: f64,
    foot: f64,
    back: f64,
    size: f64,
}

const NEAR: Waves = Waves { rows: &[5.2, 10.4, 15.6], cuts: 12, swing: 1.1, foot: 1.75, back: 0.4, size: 1. };
const FAR: Waves = Waves { rows: &[6.8, 14.4], cuts: 8, swing: 1.5, foot: 2.8, back: 0., size: 1.5 };

/// Where the path lies: behind the next row of light.
const PATH: f64 = SPAN - 4.6;

fn waves(lay: &Lay, maker: &mut Maker, plan: &Waves) {
    for (band, row) in lay.bands().flat_map(|band| plan.rows.iter().map(move |row| (band, row))) {
        wave(lay, maker, f64::from(band) * SPAN + row, plan);
    }
    for band in lay.bands() {
        path(lay, maker, band, plan.size);
    }
}

/// A row with a pale back between two dark flanks.
fn wave(lay: &Lay, maker: &mut Maker, y: f64, plan: &Waves) {
    let Waves { cuts, swing, foot, back, size, .. } = *plan;
    let long = SPAN / f64::from(cuts);
    // From the southern foot over the back to the northern one. The front leans back, so it is seen from above too.
    let cut = |k: i32| {
        let y = y + swing * (f64::from(k) / f64::from(cuts) * 2. * PI).sin();
        [(foot, 0.), (foot - 0.9 * size, 2. * size), (back - foot, 2. * size), (-foot, 0.)]
            .map(|(aside, high)| [f64::from(k) * long, y + aside, high])
    };
    let free = |k: i32| {
        let (west, east) = (cut(k), cut(k + 1));
        lay.clear(&[west[3], east[3], east[0], west[0]].map(|[x, y, _]| [x, y]))
    };
    let places: Vec<i32> = lay.places(long).collect();
    let mut there: Vec<bool> = places.iter().map(|k| free(*k)).collect();
    whole(&mut there, 4);
    for (n, k) in places.iter().enumerate().filter(|(n, _)| there[*n]) {
        let (west, east) = (cut(*k), cut(k + 1));
        for (i, stuff) in [Stuff::Gloom, Stuff::Pale, Stuff::Gloom].into_iter().enumerate() {
            lay.face(maker, &[west[i], west[i + 1], east[i + 1], east[i]], stuff);
        }
        if n == 0 || !there[n - 1] {
            lay.face(maker, &[west[3], west[2], west[1], west[0]], Stuff::Gloom);
        }
        if !there.get(n + 1).is_some_and(|there| *there) {
            lay.face(maker, &east, Stuff::Gloom);
        }
    }
}

/// The posts of a path stand in the middle of every tile's width, and where the path is shorter in its own middle.
fn path(lay: &Lay, maker: &mut Maker, band: i32, size: f64) {
    const STEP: f64 = SPAN / 12.;
    let y = f64::from(band) * SPAN + PATH;
    let (wide, deep) = (2. * size, 1.3 * size);
    let around = |x: f64| square([x - wide, x + wide], [y - deep, y + deep]);
    let on = |k: &i32| lay.fits(&around(f64::from(*k) * STEP));
    let all: Vec<i32> = lay.places(STEP).collect();
    for run in all.chunk_by(|a, b| on(a) == on(b)).filter(|run| run.len() > 5 && on(&run[0])) {
        let [first, last] = [run[0], run[run.len() - 1]];
        let free = |k: &i32| lay.free(&around(f64::from(*k) * STEP));
        // The light may have taken the place: then the next one that is free.
        let near = |mid: i32| {
            run.iter()
                .copied()
                .filter(|k| (k - mid).abs() < 5 && (k - first).min(last - k) > 1 && free(k))
                .min_by_key(|k| (k - mid).abs())
        };
        let mut posts: Vec<i32> = run
            .iter()
            .filter(|k| {
                (**k + 12 * band.rem_euclid(2)).rem_euclid(24) == 12 && (*k - first).min(last - *k) > 5
            })
            .filter_map(|k| near(*k))
            .collect();
        if posts.is_empty() {
            posts.extend(near((first + last) / 2));
        }
        if posts.is_empty() {
            continue;
        }
        let mut ties = Vec::new();
        ties.extend(run.iter().find(|k| free(k)).map(|k| block(lay, maker, [f64::from(*k) * STEP, y], size)));
        ties.extend(posts.iter().map(|k| post(lay, maker, [f64::from(*k) * STEP, y], size)));
        ties.extend(
            run.iter().rfind(|k| free(k)).map(|k| block(lay, maker, [f64::from(*k) * STEP, y], size)),
        );
        for pair in ties.windows(2) {
            cable(lay, maker, [pair[0], pair[1]]);
        }
    }
}

/// A slim pylon or a low post with a foot. Gives its top.
fn post(lay: &Lay, maker: &mut Maker, at: Point2, size: f64) -> [f64; 3] {
    let tall = hash([lay.tile(&[[at[0], at[1], 0.]]).id as i32, 299]) < 0.5;
    let far = lay.plan.only == Only::Far;
    let sides = if far { 4 } else { 6 };
    let ring = |r: f64| -> Vec<Point2> {
        let corner = |k: i32| (f64::from(k) * 2. * PI / f64::from(sides)).sin_cos();
        (0..sides)
            .map(corner)
            .map(|(sin, cos)| [at[0] + r * cos * size, at[1] + r * sin * 0.577 * size])
            .collect()
    };
    let high = if tall { 5. } else { 3. } * size;
    let foot = if tall { 3.2 } else { 2.4 };
    lay.walls(maker, &ring(foot), &ring(foot * 0.8), [0., 1.4 * size], Stuff::Gloom);
    lay.lid(maker, &ring(foot * 0.8), 1.4 * size, Stuff::Steel);
    let neck = if tall { 0.9 } else { 0.6 };
    if !far {
        lay.walls(maker, &ring(neck), &ring(neck), [1.4 * size, high], Stuff::LandDark);
    }
    lay.walls(maker, &ring(1.6), &ring(1.6), [high - size, high], Stuff::LandLit);
    lay.lid(maker, &ring(1.6), high, Stuff::LandDark);
    [at[0], at[1], high]
}

fn block(lay: &Lay, maker: &mut Maker, [x, y]: Point2, size: f64) -> [f64; 3] {
    let foot = square([x - 1.5 * size, x + 1.5 * size], [y - 1.2 * size, y + 1.2 * size]);
    lay.walls(maker, &foot, &foot, [0., 2. * size], Stuff::Gloom);
    lay.lid(maker, &foot, 2. * size, Stuff::Steel);
    [x, y, 2.2 * size]
}

/// It hangs in a low bow, never down to the ground.
fn cable(lay: &Lay, maker: &mut Maker, [a, b]: [[f64; 3]; 2]) {
    let at = |k: i32| {
        let s = f64::from(k) / 6.;
        let [x, y, z] = lerp(a, b, s);
        [x, y, z - 3. * s * (1. - s)]
    };
    for k in 0..6 {
        lay.line(maker, [at(k), at(k + 1)], Colour::Steel);
    }
}
