//! Towers. Near each race has its own, a strange thing and the frame that holds it: `shapes/towers.txt`. From far away all
//! have a shaft with the light of its side, for a high one two of them.

use std::sync::LazyLock;

use super::city::{Model, near, read, seen, size, without_snow};
use super::materials::Stuff;
use super::mesh::{Maker, Top};
use super::sphere::{Point2, Point3, mul};
use super::world::{Kind, Race, World};
use crate::{Blanket, Colour, Only};

/// Where the shaft stands, behind the place of a unit.
const SHAFT: Point2 = [-1.2, 1.6];
/// A tower and a high one for each race, basalt first.
static TOWERS: LazyLock<Vec<Model>> = LazyLock::new(|| read(include_str!("../../shapes/towers.txt")));

pub(super) fn model(race: Race, high: bool) -> &'static Model {
    &TOWERS[race as usize * 2 + usize::from(high)]
}

/// What turns no higher over the ground than this is in the way of a wire.
const PASSES: f64 = 1.5;

/// How far from the middle that reaches which turns right over the ground. No wire runs there.
pub(super) fn swept(model: &Model) -> Option<f64> {
    let points = |group: usize| model.faces.iter().filter(move |f| f.group == group).flat_map(|f| &f.points);
    let groups = model.groups.iter().map(|(group, _)| *group);
    let low = groups.filter(|group| points(*group).any(|p| p[2] < PASSES));
    low.flat_map(points).map(|[x, y, _]| x.hypot(*y)).reduce(f64::max)
}

/// Every tower on its tile. It rises and falls like all that is built. What hides a tile behind it is found among the
/// faces with `Only::Far`: `Globe::clear_view`.
pub fn towers(world: &World, maker: &mut Maker) {
    for (tile, site) in world.tiles.iter().zip(&world.sites) {
        if let Kind::Tower { high } = site.kind {
            // The pale blue of a light that is out would look like a fifth side.
            let light = if site.side == 0 { Stuff::LandLit } else { Stuff::Glow };
            let size = size(world, tile, 0);
            let key = format!("tower {} {} {:?} {high} {}", world.n, tile.id, site.race, site.side == 0);
            maker.keep(&key, |maker| {
                near(maker.on(tile), tile, model(site.race, high), size, Stuff::Seal);
                if world.blanket == Blanket::Nothing {
                    without_snow(maker, site.race);
                }
                if site.side == 0 {
                    unlit(maker);
                }
                far(maker, high, site.size, light);
            });
        }
    }
}

/// Nobody's tower has no light.
fn unlit(maker: &mut Maker) {
    let lit = maker.mesh.faces.iter_mut().filter(|face| face.material == Stuff::Glow.place());
    lit.for_each(|face| face.material = Stuff::LandLit.place());
    let lit = maker.mesh.lines.iter_mut().filter(|line| line.colour == Colour::Owner);
    lit.for_each(|line| line.colour = Colour::Shade);
}

/// The roof tells from above what the shaft tells from the side: light around the snow, for a high tower also in it.
fn cover(maker: &mut Maker, rings: &[f64], z: f64, size: f64, light: Stuff) {
    for (k, r) in rings.iter().enumerate() {
        let top = Top { number: maker.number(), only: Only::Far, ..Top::default() };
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
    cover(maker, roof, from, size, light);
}

fn hexagon([x, y]: Point2, r: f64, z: f64) -> Vec<Point3> {
    let corner = |k: i32| f64::from(30 + 60 * k).to_radians();
    (0..6).map(corner).map(|a| seen([x + r * a.cos(), y + r * a.sin()], z)).collect()
}
