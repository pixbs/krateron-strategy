//! Towers. Near each race has its own, a strange thing and the frame that holds it: `shapes/towers.txt`. From far away
//! each is a few simple bodies at the same places.

use std::sync::LazyLock;

use super::city::{Model, Sketch, near, read, round, size, without_snow, yard};
use super::materials::Stuff;
use super::mesh::{Maker, Stroke, Top};
use super::sphere::{Point2, Point3, add, cross, lerp, mul, unit};
use super::world::{Kind, Race, World};
use crate::maths::{cos, sin};
use crate::{Blanket, Colour, Only};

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
            let size = size(world, tile, 0);
            let wired = !site.gates.is_empty();
            let key =
                format!("tower {} {} {:?} {high} {} {wired}", world.n, tile.id, site.race, site.side == 0);
            maker.keep(&key, |maker| {
                near(maker.on(tile), tile, model(site.race, high), size, Stuff::Seal);
                let foot = yard(world, tile.id, 0, Only::Far).foot;
                far(&mut Sketch { maker, size, foot }, site.race, high, wired);
                if world.blanket == Blanket::Nothing {
                    without_snow(maker, site.race);
                }
                if site.side == 0 {
                    unlit(maker);
                }
            });
        }
    }
}

/// Nobody's tower has no light: the pale blue of one that is out would look like a fifth side.
fn unlit(maker: &mut Maker) {
    let lit = maker.mesh.faces.iter_mut().filter(|face| face.material == Stuff::Glow.place());
    lit.for_each(|face| face.material = Stuff::LandLit.place());
    let lit = maker.mesh.lines.iter_mut().filter(|line| line.colour == Colour::Owner);
    lit.for_each(|line| line.colour = Colour::Shade);
}

/// The far drawing of a tower: what a race holds, and little of the frame it holds it in. The light is a line of one pixel
/// or a flat spot, so that it stays in one piece at any size.
fn far(draw: &mut Sketch, race: Race, high: bool, wired: bool) {
    match race {
        Race::Basalt => far_eye(draw, high),
        Race::Shell => far_swirl(draw, high),
        Race::Saucer => far_block(draw, high),
        Race::Keep => far_blade(draw, high),
        Race::Fortress => far_mirror(draw, high),
        Race::Tether => far_moon(draw, high),
    }
    // The light of these begins behind the end of the wire. Without a wire it would lie alone there.
    let near = match race {
        Race::Shell => ([0., if high { -7.2 } else { -5.9 }], 0.3),
        Race::Saucer => ([0., -3.6], 0.9),
        Race::Keep => ([0., -4.6], 1.4),
        _ => return,
    };
    if wired {
        draw.climb(&[near]);
    }
}

/// A place on the tile and its height.
type Spot = (Point2, f64);

impl Sketch<'_> {
    fn plate(&mut self, stuff: Stuff, spots: &[Spot]) {
        let points: Vec<Point3> = spots.iter().map(|(p, z)| self.at(*p, *z)).collect();
        self.maker.face(&points, stuff, Top { only: Only::Far, ..Top::default() });
    }

    fn stroke(&mut self, colour: Colour, spots: &[Spot]) {
        let points: Vec<Point3> = spots.iter().map(|(p, z)| self.at(*p, *z)).collect();
        self.maker.line(&points, Stroke { colour, only: Only::Far, hide: 1.6, ..Stroke::default() });
    }

    /// Light wide enough for two pixels.
    fn cut(&mut self, spots: &[Spot], aside: Point2) {
        for k in [-1., 1.] {
            let beside: Vec<Spot> = spots.iter().map(|(p, z)| (add(*p, mul(aside, k)), *z)).collect();
            self.stroke(Colour::Owner, &beside);
        }
    }

    /// Light all around at one height.
    fn halo(&mut self, z: f64, ring: &[Point2]) {
        self.light(z, &[ring, &ring[..1]].concat());
    }

    /// A black ring of radius `r` that looks along `way`, light along its inner edge.
    fn hoop(&mut self, [x, y, z]: Point3, way: Point3, r: f64) {
        let way = unit(way);
        let across = unit(cross(way, [0., 1., 0.]));
        let along = cross(way, across);
        let ring = |r: f64, up: f64| {
            hexagon([0., 0.], r).map(|[a, b]| {
                let p = |i: usize| across[i] * a + along[i] * b + way[i] * up;
                ([x + p(0), y + p(1)], z + p(2))
            })
        };
        let (low, high, inner) = (ring(r, -0.7), ring(r, 0.7), ring(r * 0.62, 0.));
        for i in 0..6 {
            let j = (i + 1) % 6;
            for [a, b] in [[&low, &high], [&low, &inner], [&high, &inner]] {
                self.plate(Stuff::Ink, &[a[i], a[j], b[j], b[i]]);
            }
        }
        let lit = ring(r * 0.56, 0.);
        self.stroke(Colour::Owner, &[&lit[..], &lit[..1]].concat());
    }

    /// A wall that begins flat at `from` degrees and rises on its way round, `hand` 1 or -1, light on its edge.
    fn wall(&mut self, r: f64, high: f64, from: f64, hand: f64) {
        const PARTS: usize = 12;
        let spot = |k: usize, r: f64| {
            let share = k as f64 / PARTS as f64;
            let a = (from + hand * 325. * share).to_radians();
            ([r * cos(a), r * sin(a)], 0.3 + high * share)
        };
        for k in 0..PARTS {
            let [low, next] = [k, k + 1].map(|k| spot(k, r));
            let [top, after] = [k, k + 1].map(|k| spot(k, r - 1.4));
            let ground = |(p, _): Spot| (mul(p, 1.12), 0.);
            self.plate(Stuff::Sail, &[ground(low), ground(next), next, low]);
            self.plate(Stuff::Inner, &[(top.0, 0.), (after.0, 0.), after, top]);
            self.plate(Stuff::Inner, &[low, next, after, top]);
        }
        let edge: Vec<Spot> = (0..=PARTS).map(|k| spot(k, r - 0.6)).collect();
        self.stroke(Colour::Owner, &edge);
    }
}

/// A leaning black ring with light in it over a few columns. High: two that cross.
fn far_eye(draw: &mut Sketch, high: bool) {
    for (x, y, z) in [(-2.2, -2., 2.6), (2.2, -2., 1.6), (0., 2.2, 3.6)] {
        draw.block(Stuff::Shaft, Stuff::Chill, hexagon([x, y], 2.1), z);
    }
    if high {
        draw.hoop([-2.2, 1.1, 10.8], [0.3, -0.3, 0.9], 4.4);
        draw.hoop([2.2, -1.1, 9.8], [-0.3, -0.3, 0.9], 4.4);
        draw.climb(&[([-0.4, -1.4], 1.), ([0., 0.], 9.8)]);
    } else {
        draw.hoop([0., 0., 9.], [0.25, -0.4, 0.88], 5.);
        draw.climb(&[([0., 0.], 1.), ([0., 0.], 8.)]);
    }
}

/// A wall that runs round once and rises to a point, light on its edge. High: another in it, higher still.
fn far_swirl(draw: &mut Sketch, high: bool) {
    if high {
        draw.wall(6.6, 13.3, 60., 1.);
        draw.wall(3., 18.5, 250., -1.);
    } else {
        draw.wall(5.4, 13.9, 60., 1.);
    }
}

/// A pale cube on one corner over a round court, a cut of light through it. High: two cuts that cross.
fn far_block(draw: &mut Sketch, high: bool) {
    draw.block(Stuff::Footing, Stuff::Pale, round([0., 0.], 4.2), 0.8);
    let (k, z) = if high { (1.2, 7.4) } else { (1., 6.2) };
    let at = |[x, y]: Point2, up: f64| ([x * k, y * k], z + up * k);
    let low = [[4.6, -1.4], [-1.1, 4.7], [-3.5, -3.3]].map(|p| at(p, -1.6));
    let up = [[3.5, 3.3], [-4.6, 1.4], [1.1, -4.7]].map(|p| at(p, 1.6));
    let (tip, foot) = (at([0., 0.], 4.8), at([0., 0.], -4.8));
    for i in 0..3 {
        let j = (i + 1) % 3;
        let (above, below) =
            ([Stuff::Pale, Stuff::Steel, Stuff::Pale][i], [Stuff::Steel, Stuff::Gloom, Stuff::Steel][i]);
        draw.plate(above, &[tip, up[(i + 2) % 3], low[i], up[i]]);
        draw.plate(below, &[foot, low[i], up[i], low[j]]);
    }
    // It begins under the cube, so that from above no dot of it lies alone.
    draw.stroke(Colour::Owner, &[([0., -3.6], 0.9), foot]);
    draw.cut(&[low[0], tip, up[1]], [0.1, 0.35]);
    if high {
        let half = |a: (Point2, f64), b: (Point2, f64)| (lerp(a.0, b.0, 0.5), (a.1 + b.1) / 2.);
        let (front, back) = (half(low[2], up[2]), half(low[1], up[0]));
        draw.cut(&[foot, front, tip, back], [0.35, -0.1]);
    }
}

/// A flat black plate, light in its middle, a pale blade over it. High: a second plate, light around it.
fn far_blade(draw: &mut Sketch, high: bool) {
    let plate = |r: f64| hexagon([0., 0.], r);
    draw.block(Stuff::Plank, Stuff::Ink, plate(if high { 5.8 } else { 5.4 }), 2.4);
    let (mut z, mut lit) = (2.4, 2.9);
    if high {
        (z, lit) = (4.2, 2.4);
        draw.body(Stuff::Plank, Stuff::Ink, &[(2.4, plate(4.)), (z, plate(4.))]);
        draw.halo(2.6, &plate(4.7));
    }
    draw.body(Stuff::Glow, Stuff::Glow, &[(z, plate(lit)), (z + 0.1, plate(lit))]);
    // Under the edge of the plate for the same reason.
    draw.stroke(Colour::Owner, &[([0., -4.6], 0.1), ([0., -4.6], 1.4)]);
    let (from, to) = if high { (5.5, 17.8) } else { (3.6, 12.9) };
    let waist = [[-1.4, -0.3], [0.4, -1.2], [1.4, 0.3], [-0.4, 1.2]];
    let tip = [0.1, 0.1];
    let walls = [Stuff::Steel, Stuff::Milk, Stuff::Pale, Stuff::Steel];
    let at = |share: f64| (from + (to - from) * share, waist);
    draw.blade(walls, &[(from, [tip; 4]), at(0.3), at(0.7)], ([-0.4, 1.2], to));
}

/// A black square with light in its middle over a pale step. High: a line of light around that too.
fn far_mirror(draw: &mut Sketch, high: bool) {
    let step = [[-5.3, 1.8], [-1.8, -5.3], [5.3, -1.8], [1.8, 5.3]];
    draw.body(Stuff::Mesa, Stuff::Milk, &[(0., step), (2.6, step.map(|p| mul(p, 0.86)))]);
    let ring = if high {
        [[-4.4, -3.6], [3.6, -4.4], [4.4, 3.6], [-3.6, 4.4]]
    } else {
        [[-5., -1.7], [1.7, -5.], [5., 1.7], [-1.7, 5.]]
    };
    let (from, to) = if high { (4., 11.8) } else { (3.6, 9.3) };
    let lit = if high { 0.36 } else { 0.42 };
    let less = |k: f64| ring.map(|p| mul(p, k));
    draw.body(Stuff::Mirror, Stuff::Slate, &[(from, less(0.2)), (to, ring)]);
    let rim = less(0.96).map(|p| (p, to + 0.1));
    draw.stroke(Colour::Pale, &[&rim[..], &rim[..1]].concat());
    draw.body(Stuff::Glow, Stuff::Glow, &[(to, less(lit)), (to + 0.1, less(lit))]);
    draw.climb(&[([0.4, -1.], 2.7), ([0.3, -0.6], from)]);
    if high {
        draw.halo(to + 0.1, &less(0.78));
    }
}

/// A pale ball on black lines, a ring of light round it. High: half of it is black, the edges of that half burn.
fn far_moon(draw: &mut Sketch, high: bool) {
    let (mid, r, z) = if high { ([0.4, -0.2], 4.4, 9.6) } else { ([0.5, -0.3], 4.4, 9.) };
    let ring = |k: f64| round(mid, r * k);
    let (belt, neck) = (ring(1.), ring(0.75));
    draw.body(Stuff::Husk, Stuff::Husk, &[(z - r, ring(0.4)), (z - r * 0.6, ring(0.8)), (z, belt)]);
    // The black half looks to the right and a little away.
    let half = |i: usize| if high && matches!(i, 0..=2 | 7) { Stuff::Ink } else { Stuff::Moon };
    let (tip, shoulder) = ((mid, z + r), z + r * 0.66);
    draw.blade(std::array::from_fn::<_, 8, _>(half), &[(z, belt), (shoulder, neck)], tip);
    draw.climb(&[(mid, z - r)]);
    let ropes: &[Point2] = if high {
        &[[7.4, -4.2], [7.4, 4.2], [0., 8.5], [-7.4, 4.2], [-7.4, -4.2]]
    } else {
        &[[7.9, 0.], [-4., 6.8], [-4., -6.8]]
    };
    for foot in ropes {
        draw.block(Stuff::Block, Stuff::Block, hexagon(*foot, 1.2), 1.8);
        draw.stroke(Colour::Night, &[(*foot, 1.8), (lerp(mid, *foot, 0.55), z)]);
    }
    if high {
        let edge = [(belt[7], z), (neck[7], shoulder), tip, (neck[3], shoulder), (belt[3], z)];
        draw.cut(&edge, [0.4, 0.2]);
    } else {
        draw.halo(z, &ring(1.08));
    }
}

fn hexagon([x, y]: Point2, r: f64) -> [Point2; 6] {
    let (a, b) = (r / 2., r * 0.866);
    [[r, 0.], [a, b], [-a, b], [-r, 0.], [-a, -b], [a, -b]].map(|p| add(p, [x, y]))
}
