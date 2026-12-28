//! The white shell: ribs that run from one row of light to the next in one curve, like the growth lines of a shell, and
//! on some tiles a white pod across them.

use std::f64::consts::PI;

use super::super::materials::Stuff;
use super::super::mesh::Maker;
use super::super::sphere::{Point2, add};
use super::{EDGE, Lay, Plan, SPAN, Thing, whole};
use crate::{Colour, Only};

pub(in super::super) const PLANS: [Plan; 2] = [
    Plan {
        only: Only::Near,
        step: EVERY / 3.,
        lanes: &[0., 3.25, 6.5, 9.75, 13., 16.25, 19.5, 22.75],
        along: 4.,
        edge: EDGE,
        swing,
        gap: |i, _| i.rem_euclid(3) == 0,
        things: [Some(POD), None],
        rows: |lay, maker| ribs(lay, maker, 1., 10),
    },
    Plan {
        only: Only::Far,
        step: EVERY / 3.,
        lanes: &[0., 6.5, 13., 19.5],
        along: 4.,
        edge: EDGE,
        swing,
        gap: |i, _| i.rem_euclid(6) == 0,
        things: [Some(POD), None],
        rows: |lay, maker| ribs(lay, maker, 2., 6),
    },
];

/// From rib to rib.
const EVERY: f64 = SPAN / 3.;
/// Half of a rib across: its foot and its back, which lies so high.
const FOOT: f64 = 2.7;
const BACK: f64 = 1.8;
const TALL: f64 = 1.5;
/// So much beside the light stays free.
const FREE: f64 = 2.4;
/// The tips of the pod from the light before it, half its width, its height, and into how many pieces it is cut.
const TIPS: [Point2; 2] = [[-15., -5.2], [13., -8.4]];
const WIDE: f64 = 2.3;
const HEIGHT: f64 = 5.;
const CUTS: usize = 16;

const POD: Thing = Thing { outline, build: pod };

fn swing(y: f64) -> f64 {
    9. * (PI * (y / SPAN).rem_euclid(1.)).sin()
}

/// `size`: how many times as large as near. `cuts`: the pieces of a rib between two rows of light.
fn ribs(lay: &Lay, maker: &mut Maker, size: f64, cuts: usize) {
    for band in lay.bands() {
        let at = |i: i32| [(f64::from(i) + 0.5) * EVERY * size, f64::from(band) * SPAN];
        let ribs: Vec<Rib> = lay.places(EVERY * size).map(|i| Rib::new(lay, at(i), size, cuts)).collect();
        // One alone is no field.
        let beside = |k: usize| ribs.get(k).is_some_and(|rib| rib.there.contains(&true));
        for (k, rib) in ribs.iter().enumerate() {
            if beside(k.wrapping_sub(1)) || beside(k + 1) {
                rib.build(lay, maker);
            }
        }
    }
}

/// A rib as its cuts from north to south, each from the western foot over the back to the eastern one.
struct Rib {
    cuts: Vec<[[f64; 3]; 4]>,
    /// The pieces between them that find room.
    there: Vec<bool>,
}

impl Rib {
    /// `[x, y]`: where it would begin on the row of light.
    fn new(lay: &Lay, [x, y]: Point2, size: f64, count: usize) -> Self {
        let cut = |k: usize| {
            let y = y + FREE + (SPAN - 2. * FREE) * k as f64 / count as f64;
            [(-FOOT, 0.), (-BACK, TALL), (BACK, TALL), (FOOT, 0.)]
                .map(|(aside, high)| [x + swing(y) + aside * size, y, high * size])
        };
        let cuts: Vec<_> = (0..=count).map(cut).collect();
        let free = |pair: &[[[f64; 3]; 4]]| {
            lay.clear(&[pair[0][0], pair[0][3], pair[1][3], pair[1][0]].map(|[x, y, _]| [x, y]))
        };
        let mut there: Vec<bool> = cuts.windows(2).map(free).collect();
        whole(&mut there, count.div_ceil(4));
        Self { cuts, there }
    }

    fn build(&self, lay: &Lay, maker: &mut Maker) {
        for (k, pair) in self.cuts.windows(2).enumerate().filter(|(k, _)| self.there[*k]) {
            let (north, south) = (pair[0], pair[1]);
            for (i, stuff) in [Stuff::LandLit, Stuff::Pale, Stuff::LandLit].into_iter().enumerate() {
                lay.face(maker, &[north[i], north[i + 1], south[i + 1], south[i]], stuff);
            }
            if k == 0 || !self.there[k - 1] {
                lay.face(maker, &[north[3], north[2], north[1], north[0]], Stuff::LandLit);
            }
            if !self.there.get(k + 1).is_some_and(|there| *there) {
                lay.face(maker, &south, Stuff::LandLit);
            }
        }
    }
}

/// The pod `more` wider, from its southern foot over its back to the northern one, at a part of its length.
fn cut(s: f64, more: f64) -> [[f64; 3]; 5] {
    let [[a, b], [c, d]] = TIPS;
    let round = if s > 0. && s < 1. { (PI * s.powf(0.9)).sin() } else { 0. };
    let (x, y, wide) = (a + (c - a) * s, b + (d - b) * s, WIDE * round + more);
    [(1., 0.3), (0.7, 0.75), (0., 1.), (-0.7, 0.75), (-1., 0.3)]
        .map(|(aside, high)| [x, y + aside * wide, high * HEIGHT * round])
}

/// Its dark bed on the ground, clockwise.
fn outline() -> Vec<Point2> {
    let side = |k: usize| (0..=CUTS / 2).map(move |n| cut(n as f64 * 2. / CUTS as f64, 0.9)[k]);
    side(4).chain(side(0).rev()).map(|[x, y, _]| [x, y]).collect()
}

fn pod(lay: &Lay, maker: &mut Maker, at: Point2) {
    let bed: Vec<Point2> = outline().into_iter().map(|p| add(p, at)).collect();
    lay.walls(maker, &bed, &bed, [0., 1.7], Stuff::Steel);
    lay.lid(maker, &bed, 1.7, Stuff::Steel);
    let moved = |[x, y, z]: [f64; 3]| [x + at[0], y + at[1], z.max(1.7)];
    let cut = |n: usize| cut(n as f64 / CUTS as f64, 0.).map(moved);
    let each = if lay.plan.only == Only::Far { 4 } else { 1 };
    for n in (0..CUTS).step_by(each) {
        let (west, east) = (cut(n), cut(n + each));
        for (i, stuff) in [Stuff::Milk, Stuff::White, Stuff::Milk, Stuff::Pale].into_iter().enumerate() {
            lay.face(maker, &[west[i + 1], east[i + 1], east[i], west[i]], stuff);
        }
    }
    if lay.plan.only == Only::Near {
        for n in [7, 9, 11] {
            let [low, high, ..] = cut(n);
            let window = [0, 1, 2].map(|k| low[k] + (high[k] - low[k]) * 0.8);
            lay.line(maker, [window, window], Colour::Shade);
        }
    }
}
