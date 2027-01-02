//! A line that runs along the sides of the tiles and is round at their corners, with lines, bands and skins beside it.

use std::collections::HashMap;

use super::homes::lay;
use super::land::at;
use super::materials::Stuff;
use super::mesh::{Maker, Top};
use super::sphere::{Ground, Point2, Point3, Tile, add, area, inset, length, mul, sub, unit};
use super::world::World;
use crate::Only;

/// Pieces of a bend: straight, round, straight.
const STRAIGHT: usize = 3;
const ROUND: usize = 6;
pub const STEPS: usize = 2 * STRAIGHT + ROUND;
/// A hair more at both ends, in units, so that no gap opens to the next bend.
const LAP: f64 = 0.1;

/// Where a line turns around a corner of the tiles: from the middle of one side to that of the next, with what it
/// encloses to its left. The sides stay straight, only the corner is round.
pub struct Bend {
    /// Flat around the corner, which is its origin.
    pub ground: Ground,
    /// Along the first side and the second one, away from the corner, and how long each half of a side is.
    along: [Point2; 2],
    half: [f64; 2],
    /// From each side into the hollow of the corner.
    within: [Point2; 2],
    /// Tangent and sine of half the angle between the sides.
    tan: f64,
    sin: f64,
    /// Two of the three tiles at the corner lie on one side of the line, this one alone on the other.
    pub lone: usize,
    pub inside: bool,
    /// So much of half a side of a tile is round.
    soft: f64,
}

impl Bend {
    fn new(world: &World, tile: &Tile, k: usize, inside: bool, soft: f64) -> Self {
        let n = tile.corners.len();
        let [before, corner, after] = [k + n - 1, k, k + 1].map(|k| tile.corners[k % n]);
        let ground = Ground::new(corner, world.radius);
        let middle = |u: Point3| ground.flatten(unit(add(u, corner)));
        // the line runs around what it encloses counter-clockwise, and so the other way around a tile outside
        let ends = if inside { [middle(before), middle(after)] } else { [middle(after), middle(before)] };
        let half = ends.map(length);
        let along: [Point2; 2] = std::array::from_fn(|k| mul(ends[k], 1. / half[k]));
        let [a, b] = along;
        let cos = a[0] * b[0] + a[1] * b[1];
        let (sin, cos) = (((1. - cos) / 2.).sqrt(), ((1. + cos) / 2.).sqrt());
        // the part of the other side that stands upright on this one
        let within = [(a, b), (b, a)].map(|(u, v)| {
            let on = u[0] * v[0] + u[1] * v[1];
            let up = sub(v, mul(u, on));
            mul(up, 1. / length(up))
        });
        Self { ground, along, half, within, tan: sin / cos, sin, lone: tile.id, inside, soft }
    }

    /// A point of the line that runs beside it, so far outside, as a direction. In the hollow of a corner such a line
    /// is round only as long as there is room, then its sides just meet.
    pub fn beside(&self, i: usize, far: f64) -> Point3 {
        self.point(i, far, 0.)
    }

    pub fn lapped(&self, i: usize, far: f64) -> Point3 {
        self.point(i, far, LAP)
    }

    fn point(&self, i: usize, far: f64, lap: f64) -> Point3 {
        let deep = if self.inside { -far } else { far };
        let start = self.half.map(|half| half * self.soft);
        let radius = start[0].min(start[1]) * self.tan;
        let round = radius / self.tan;
        // so far from the corner a side ends
        let ends = if deep > radius { deep / self.tan } else { round };
        let straight = |k: usize, t: f64| {
            let foot =
                (self.half[k] + if t == 0. { lap } else { 0. }) * (1. - t) + ends.min(self.half[k]) * t;
            add(mul(self.along[k], foot), mul(self.within[k], deep))
        };
        let at = match i {
            0..=STRAIGHT => straight(0, i as f64 / STRAIGHT as f64),
            _ if i >= STEPS - STRAIGHT => straight(1, (STEPS - i) as f64 / STRAIGHT as f64),
            _ if deep > radius => straight(0, 1.),
            _ => {
                // around the middle of the round, from one side to the other
                let t = (i - STRAIGHT) as f64 / ROUND as f64;
                let middle = mul(add(self.along[0], self.along[1]), radius / self.sin / (2. * self.cosine()));
                let [a, b] = self.within.map(|w| mul(w, -1.));
                let turn = add(mul(a, 1. - t), mul(b, t));
                add(middle, mul(turn, (radius - deep) / length(turn)))
            }
        };
        self.ground.lift(at)
    }

    /// Of half the angle between the sides.
    fn cosine(&self) -> f64 {
        self.sin / self.tan
    }
}

/// The smooth line around all tiles that are `inside`. `soft`: so much of half a side of a tile is round, 1 makes a
/// circle of a lone tile.
pub fn bends(world: &World, soft: f64, inside: impl Fn(usize) -> bool) -> Vec<Bend> {
    let mut all = Vec::new();
    for tile in &world.tiles {
        let n = tile.beside.len();
        let own = inside(tile.id);
        for k in 0..n {
            let others = [k + n - 1, k].map(|k| inside(tile.beside[k % n]));
            if others == [!own; 2] {
                all.push(Bend::new(world, tile, k, own, soft));
            }
        }
    }
    all
}

/// A flat piece on one tile, whichever way its points run.
pub fn piece(maker: &mut Maker, tile: &Tile, ways: &[Point3], z: f64, stuff: Stuff, only: Only) {
    let mut flat: Vec<Point2> = ways.iter().map(|u| tile.ground.flatten(*u)).collect();
    if area(&flat) < 0. {
        flat.reverse();
    }
    let points: Vec<Point3> = flat.iter().map(|p| at(tile, *p, z)).collect();
    maker.on(tile).face(&points, stuff, Top { mid: Some([0., 0., z]), only, ..Top::default() });
}

/// All tiles that are `inside` as one smooth shape.
pub fn skin(
    world: &World,
    maker: &mut Maker,
    all: &[Bend],
    inside: impl Fn(usize) -> bool,
    z: f64,
    stuff: Stuff,
) {
    let cut: HashMap<(usize, [u64; 3]), &Bend> =
        all.iter().filter(|b| b.inside).map(|b| ((b.lone, b.ground.up.map(f64::to_bits)), b)).collect();
    for tile in world.tiles.iter().filter(|t| inside(t.id)) {
        let wide = inset(&tile.outline, -0.06);
        let mut outline: Vec<Point2> = Vec::new();
        for (corner, p) in tile.corners.iter().zip(&wide) {
            match cut.get(&(tile.id, corner.map(f64::to_bits))) {
                Some(bend) => outline.extend((0..=STEPS).map(|i| tile.ground.flatten(bend.beside(i, 0.)))),
                None => outline.push(*p),
            }
        }
        let points: Vec<Point3> = outline.iter().map(|p| at(tile, *p, z)).collect();
        maker.on(tile).face(&points, stuff, Top { mid: Some([0., 0., z]), ..Top::default() });
    }
    // in the hollow of a corner it reaches over onto the next tile
    for bend in all.iter().filter(|b| !b.inside) {
        fan(world, maker, bend, z, stuff);
    }
}

/// Between a corner and the line that cuts it.
pub fn fan(world: &World, maker: &mut Maker, bend: &Bend, z: f64, stuff: Stuff) {
    let tile = &world.tiles[bend.lone];
    for i in 0..STEPS {
        let three = [bend.ground.up, bend.beside(i, 0.), bend.beside(i + 1, 0.)];
        piece(maker, tile, &three, z, stuff, Only::Both);
    }
}

/// A band beside the line, from one distance to another.
pub fn band(
    world: &World,
    maker: &mut Maker,
    bend: &Bend,
    [from, to]: [f64; 2],
    z: f64,
    stuff: Stuff,
    may: impl Fn(usize) -> bool,
) {
    let near = &world.tiles[bend.lone];
    for i in 0..STEPS {
        let four = [(i, from), (i, to), (i + 1, to), (i + 1, from)].map(|(i, far)| bend.lapped(i, far));
        let four = if to < from { [four[1], four[0], four[3], four[2]] } else { four };
        lay(world, near, maker, &four, (stuff, z), Only::Both, &may);
    }
}
