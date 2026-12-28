//! Towers: a shaft on low steps with the light of its side, for a high one two of them.

use super::city::seen;
use super::materials::Stuff;
use super::mesh::{Maker, Top};
use super::sphere::{Point2, Point3, mul};
use super::world::{Kind, World};
use crate::Only;

/// Where the shaft stands, behind the place of a unit.
const SHAFT: Point2 = [-1.2, 1.6];
/// Low columns around its foot: where from the shaft, how wide, how high.
const STEPS: [([f64; 2], f64, f64); 5] = [
    ([-3.6, 0.6], 1.5, 2.6),
    ([-2.2, -3.2], 1.5, 1.6),
    ([1.4, -3.6], 1.5, 2.3),
    ([3.8, -1.2], 1.4, 1.3),
    ([3.2, 2.4], 1.5, 3.4),
];

/// Every tower on its tile. It rises and falls like all that is built. What hides a tile behind it is found among the
/// faces with `Only::Far`: `Globe::clear_view`.
pub fn towers(world: &World, maker: &mut Maker) {
    for (tile, site) in world.tiles.iter().zip(&world.sites) {
        if let Kind::Tower { high } = site.kind {
            // The pale blue of a light that is out would look like a fifth side.
            let light = if site.side == 0 { Stuff::LandLit } else { Stuff::Glow };
            maker.on(tile);
            near(maker, high, site.size, light);
            far(maker, high, site.size, light);
        }
    }
}

fn near(maker: &mut Maker, high: bool, size: f64, light: Stuff) {
    let mut column = |[x, y]: Point2, r: f64, [from, to]: [f64; 2], stuff, lid: bool| {
        let top = Top { number: maker.number(), only: Only::Near, ..Top::default() };
        let ring = |z| hexagon([x * size, y * size], r * size, z * size);
        maker.loft(&[ring(from), ring(to)], stuff, lid.then_some(stuff), top);
    };
    for ([x, y], r, z) in STEPS {
        column([SHAFT[0] + x, SHAFT[1] + y], r, [-0.5, z], Stuff::Rock, true);
    }
    let rings: &[f64] = if high { &[7.4, 13.] } else { &[8.4] };
    let mut from = -0.5;
    for z in rings {
        column(SHAFT, 2.5, [from, *z], Stuff::Rock, false);
        column(SHAFT, 3.3, [*z, z + 0.8], Stuff::Rock, true);
        column(SHAFT, 2.7, [z + 0.8, z + 3.2], light, false);
        column(SHAFT, 3., [z + 3.2, z + 4.2], Stuff::Rock, true);
        from = z + 4.2;
    }
    let roof: &[f64] = if high { &[3., 2.3, 1.2] } else { &[3., 2.3] };
    cover(maker, roof, from + 0.1, size, light, Only::Near);
}

/// The roof tells from above what the shaft tells from the side: light around the snow, for a high tower also in it.
fn cover(maker: &mut Maker, rings: &[f64], z: f64, size: f64, light: Stuff, only: Only) {
    for (k, r) in rings.iter().enumerate() {
        let top = Top { number: maker.number(), only, ..Top::default() };
        let ring = hexagon(mul(SHAFT, size), r * size, (z + 0.1 * k as f64) * size);
        maker.face(&ring, if k % 2 == 0 { light } else { Stuff::Rock }, top);
    }
}

/// From far away there are no steps, and the uppermost light reaches the roof.
fn far(maker: &mut Maker, high: bool, size: f64, light: Stuff) {
    let ring = |r: f64, z: f64| hexagon(mul(SHAFT, size), r * size, z * size);
    let mut part = |from: f64, to: f64, stuff| {
        let top = Top { number: maker.number(), only: Only::Far, ..Top::default() };
        maker.loft(&[ring(3.3, from), ring(3.3, to)], stuff, None, top);
    };
    let rings: &[f64] = if high { &[5.5, 13.] } else { &[7.] };
    let mut from = -0.5;
    for z in rings {
        part(from, *z, Stuff::Rock);
        part(*z, z + 3., light);
        from = z + 3.;
    }
    let roof: &[f64] = if high { &[3.3, 2.4, 1.1] } else { &[3.3, 2.1] };
    cover(maker, roof, from, size, light, Only::Far);
}

fn hexagon([x, y]: Point2, r: f64, z: f64) -> Vec<Point3> {
    let corner = |k: i32| f64::from(30 + 60 * k).to_radians();
    (0..6).map(corner).map(|a| seen([x + r * a.cos(), y + r * a.sin()], z)).collect()
}
