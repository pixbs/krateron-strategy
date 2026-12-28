//! The desert fortress: a paved bed with low blocks in diagonals, and along every row of light a channel of pale water with
//! a gate house in the east and a low wall in the west. On some tiles a long tank. It is one dark mass, so it stays further
//! from the border than others.

use super::super::materials::Stuff;
use super::super::mesh::Maker;
use super::super::sphere::{Point2, add};
use super::{Lay, Plan, SPAN, Thing, square};
use crate::{Colour, Only};

pub(in super::super) const PLANS: [Plan; 2] = [
    Plan {
        only: Only::Near,
        step: SPAN / 15.,
        lanes: &[0., 7.8, 13., 18.2],
        along: 1.,
        edge: 1.9,
        swing: |_| 0.,
        gap: |i, lane| (i + 3 * (lane as i32 + 1)).rem_euclid(5) == 0,
        things: [None, Some(TANK)],
        rows: |lay, maker| pave(lay, maker, 5, 1.),
    },
    Plan {
        only: Only::Far,
        step: SPAN / 6.,
        lanes: &[0., 13.],
        along: 1.,
        edge: 1.3,
        swing: |_| 0.,
        gap: |i, lane| (i + 2 * (lane as i32 + 1)).rem_euclid(3) == 0,
        things: [None, Some(TANK)],
        rows: |lay, maker| pave(lay, maker, 3, 1.5),
    },
];

/// The tank from the light behind it: west and east, north and south.
const BASIN: ([f64; 2], [f64; 2]) = ([-9., 8.], [3.7, 7.3]);
const TANK: Thing = Thing { outline: || square(BASIN.0, BASIN.1), build: tank };
/// So high the bed lies, and the water: under the light.
const BED: f64 = 0.02;
const WATER: f64 = 0.04;

/// `count`: rows from light to light, the first is the channel. `size`: how many times as large as near.
fn pave(lay: &Lay, maker: &mut Maker, count: i32, size: f64) {
    let (row, every) = (SPAN / f64::from(count), SPAN / 3. * size);
    for band in lay.bands() {
        let first = f64::from(band) * SPAN;
        channel(lay, maker, first, row / 2., size);
        for y in (1..count).map(|n| first + f64::from(n) * row) {
            // Each row starts one row further west than the one behind it, and it is the same again after a band.
            let aside = (y - first) % every;
            for x in lay.places(every).map(|k| (f64::from(k) + 0.5) * every - aside) {
                let slab = square([x - every / 2., x + every / 2.], [y - row / 2., y + row / 2.]);
                // At the seam to another patch both lay theirs, so that no snow shows between them.
                if !lay.lies(&slab) || !slab.iter().any(|p| lay.own(*p)) {
                    continue;
                }
                lay.flat(maker, &slab, BED, Stuff::Steel);
                let (wide, deep) = (2.1 * size, 1.35 * size);
                if !lay.own([x, y]) {
                    continue;
                }
                let block = square([x - wide, x + wide], [y - deep, y + deep]);
                if lay.clear(&block) {
                    let top = square([x - wide, x + wide], [y - deep, y + 0.5 * size]);
                    lay.walls(maker, &block, &top, [0., 2. * size], Stuff::Gloom);
                    lay.lid(maker, &top, 2. * size, Stuff::Pale);
                }
            }
        }
    }
}

/// The channel of a row of light, `half` as wide as a row. Its rims leave room where the light turns off.
fn channel(lay: &Lay, maker: &mut Maker, y: f64, half: f64, size: f64) {
    let step = SPAN / 12.;
    let piece = |k: i32| [f64::from(k) * step, f64::from(k + 1) * step];
    let outline = |k: i32| square(piece(k), [y - half, y + half]);
    let wet = |k: &i32| lay.fits(&outline(*k));
    let all: Vec<i32> = lay.places(step).collect();
    for run in all.chunk_by(|a, b| wet(a) == wet(b)).filter(|run| run.len() > 3 && wet(&run[0])) {
        let ([west, _], [_, east]) = (piece(run[0]), piece(run[run.len() - 1]));
        // One piece for each tile, where the ground is flat.
        let long = |part: &[i32]| [piece(part[0])[0], piece(part[part.len() - 1])[1]];
        for part in lay.level(run, outline) {
            lay.flat(maker, &square(long(part), [y - half, y + half]), WATER, Stuff::Pale);
        }
        for y in [y - half, y + half] {
            let rim = |across| square(across, [y - 0.5 * size, y + 0.5 * size]);
            let free = |k: &i32| lay.free(&rim(piece(*k)));
            for part in run.chunk_by(|a, b| free(a) == free(b)).filter(|part| free(&part[0])) {
                for part in lay.level(part, |k| rim(piece(k))) {
                    curb(lay, maker, &rim(long(part)), size);
                }
            }
        }
        // At the seam to another patch the channel runs on.
        let ends = |k: i32| !lay.lies(&outline(k));
        if ends(run[0] - 1) {
            curb(lay, maker, &square([west, west + 1.4 * size], [y - half, y + half]), size);
        }
        if ends(run[run.len() - 1] + 1) {
            house(
                lay,
                maker,
                [east - 5.5 * size, east - 0.5 * size],
                [y - half - 0.5 * size, y + half + size],
                size,
            );
        }
    }
}

fn curb(lay: &Lay, maker: &mut Maker, outline: &[Point2], size: f64) {
    lay.walls(maker, outline, outline, [0., size], Stuff::LandLit);
    lay.lid(maker, outline, size, Stuff::Milk);
}

/// The gate at the eastern end of a channel: the light runs into it.
fn house(lay: &Lay, maker: &mut Maker, across: [f64; 2], [north, south]: [f64; 2], size: f64) {
    let (foot, top) = (square(across, [north, south]), square(across, [north, south - 0.8 * size]));
    lay.walls(maker, &foot, &top, [0., 4. * size], Stuff::Gloom);
    lay.walls(maker, &top, &top, [4. * size, 5. * size], Stuff::LandDark);
    let [west, east] = across;
    let deck = square([west + 0.9 * size, east - 0.9 * size], [north + 0.9 * size, south - 1.7 * size]);
    lay.lid(maker, &top, 5. * size, Stuff::LandLit);
    lay.lid(maker, &deck, 5.1 * size, Stuff::Pale);
}

fn tank(lay: &Lay, maker: &mut Maker, at: Point2) {
    let ([west, east], [north, south]) = BASIN;
    let moved = |points: Vec<Point2>| points.into_iter().map(|p| add(p, at)).collect::<Vec<_>>();
    curb(lay, maker, &moved(square([west, east], [north, south])), 1.);
    let water = moved(square([west + 1.3, east - 1.3], [north + 1., south - 1.]));
    lay.lid(maker, &water, 1.1, Stuff::Pale);
    if lay.plan.only == Only::Near {
        let [x, y] = add(at, [0., (north + south) / 2.]);
        lay.line(maker, [[x - 5., y, 1.2], [x + 4., y, 1.2]], Colour::Glacier);
    }
}
