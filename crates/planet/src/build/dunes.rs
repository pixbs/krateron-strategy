//! The planet of the desert fortress: rock in level layers, and the sand that one wind has laid over it in ridges,
//! bright on one side and dark on the other. The coast shows the layers, and so does what is left of the land where
//! the wind wore it down.

use std::f64::consts::{PI, TAU};

use super::chance::{hash, noise3};
use super::contour::{Line, Net, contours, depth, even, steps};
use super::flow::{band, bends, skin};
use super::homes::{LIE, bed, mix};
use super::land::{at, open, under, wet};
use super::materials::Stuff;
use super::mesh::{Maker, Top};
use super::sphere::{
    Ground, Point2, Point3, SEA, Tile, acos, add, atan2, cross, dot, mul, sub, tile_at, unit,
};
use super::wind::{STEP, room, stripe, trails};
use super::world::World;
use crate::maths::sin;

/// From ridge to ridge of the sand.
const APART: f64 = 9.6;

/// Where the ridges run at a place: across the light from the upper right, in long bends.
fn way(world: &World) -> impl Fn(Point3) -> f64 {
    let radius = world.radius;
    move |u| {
        2.35 + 1.5 * (noise3(mul(u, radius / 24.), 161) - 0.5)
            + 0.7 * (noise3(mul(u, radius / 9.), 163) - 0.5)
    }
}

/// How far a large ridge throws its dark side, and how far the light goes on the other one.
const DARK: f64 = 3.3;
const LIGHT: f64 = 0.95;

/// A ridge seen from above: the dark side below its edge, widest in the middle of it, and the light along the edge.
/// `share`: how large it may be at a place.
fn ridge(
    world: &World,
    maker: &mut Maker,
    line: &[Point3],
    ([dark, light], z): ([Stuff; 2], f64),
    share: impl Fn(Point3) -> f64,
    may: &impl Fn(usize) -> bool,
) {
    let last = (line.len() - 1) as f64;
    // a short one is a low one
    let long = (last * STEP / 40.).min(1.);
    let size = |(i, u): (usize, &Point3)| sin(PI * i as f64 / last).max(0.).sqrt() * long * share(*u);
    let sizes: Vec<f64> = line.iter().enumerate().map(size).collect();
    let swell = |i: usize| 0.62 + 0.38 * sin(9. * i as f64 / last + 3. * noise3(mul(line[i], 7.), 165));
    let way = way(world);
    stripe(world, maker, line, &way, (dark, z), |i| [0., DARK * sizes[i] * swell(i)], may);
    stripe(world, maker, line, &way, (light, z), |i| [-LIGHT * sizes[i], 0.], may);
}

/// Sand in long ridges on all open land; they run out before anything that is built.
pub fn land(world: &World, maker: &mut Maker) {
    let open = |id: usize| open(world, id);
    let closed = |id: usize| !open(id) && !wet(world, id);
    for line in trails(world, APART, [26., 78.], way(world)) {
        let share = |u: Point3| {
            let near = tile_at(&world.tiles, u, None);
            ((room(world, u, near, closed) - 0.4) / 3.6).clamp(0., 1.)
        };
        ridge(world, maker, &line, ([Stuff::OfSteel, Stuff::OfSnow], LIE), share, &open);
    }
}

/// From dune to dune of the sand sea, in units.
const FROM: f64 = 11.5;

/// How many dunes lie between the east and a place, going away from the light in the upper right. Once around the
/// planet it is a whole number of them.
fn dunes(u: Point3, radius: f64) -> f64 {
    let around = (0.8 * TAU * radius / FROM).round();
    let bent = 0.9 * noise3(mul(u, radius / 26.), 191) + 0.4 * noise3(mul(u, radius / 10.), 193);
    0.6 * acos(u[1]) * radius / FROM - around * atan2(u[0], u[2]) / TAU + bent
}

/// The dry sea: a sea of sand. Each dune rises gently towards the light, up to an edge that winds, and falls off steep
/// and dark behind it. At both ends of the planet all of them would meet: there the sand is level.
pub fn water(world: &World, maker: &mut Maker) {
    let is = |id: usize| wet(world, id);
    bed(world, maker);
    let ids: Vec<usize> = world.tiles.iter().map(|t| t.id).filter(|id| is(*id)).collect();
    let radius = world.radius;
    // here and there they are low
    let size = |u: Point3| {
        let end = ((1. - u[1] * u[1]).max(0.).sqrt() - 0.42) / 0.25;
        let rough = (noise3(mul(u, radius / 15.), 197) - 0.24) / 0.26;
        end.min(rough.max(0.45)).clamp(0., 1.)
    };
    let height = |u: Point3| {
        let all = dunes(u, radius);
        let much = size(u).max(0.05);
        let edge = 1. - (0.34 + 0.75 * (noise3(mul(u, radius / 7.), 195) - 0.5)).clamp(0.1, 0.62) * much;
        let light = edge - 0.15 * much;
        let t = all - all.floor();
        let part = if t < light {
            t / light
        } else if t < edge {
            1. + (t - light) / (edge - light)
        } else {
            2. + (t - edge) / (1. - edge)
        };
        3. * all.floor() + part
    };
    let round = 3. * (0.8 * TAU * radius / FROM).round();
    steps(world, &ids, Net { fine: 6, moved: 0. }, height, round, |tile, level, piece| {
        let stuff = match level.rem_euclid(3) {
            0 => return,
            1 => Stuff::OfSteel,
            _ => Stuff::OfDusk,
        };
        if size(piece[0]) > 0.15 {
            let points: Vec<Point3> =
                piece.iter().map(|u| at(tile, tile.ground.flatten(*u), SEA + 0.03)).collect();
            maker.on(tile).face(&points, stuff, Top::default());
        }
    });
    for bend in &bends(world, 0.3, |id| !is(id)) {
        band(world, maker, bend, [-0.05, 0.9], SEA + 0.07, Stuff::OfNight, is);
    }
}

/// How high each layer of the rock lies, the ground first, and what its top is made of.
const LAYERS: [(f64, Stuff); 5] = [
    (0., Stuff::OfShade),
    (2.6, Stuff::OfSteel),
    (4.8, Stuff::OfSteel),
    (6.7, Stuff::OfPale),
    (8.4, Stuff::OfPale),
];
/// The corners of its cliffs lie on this net.
const BLOCKS: Net = Net { fine: 2, moved: 2.4 };
/// From layer to layer, in units inwards, and how much each corner is higher or lower than that, in layers.
const INWARDS: f64 = 2.03;
const UNEVEN: f64 = 2.3;
/// A wall from its top to its foot: how far outside, and how far below as a part of its height.
const WALL: [Point2; 3] = [[0., 0.], [0.4, 0.6], [1.2, 1.]];
/// The two parts of a wall, the cliff and the rubble below it, by how much it looks into the light.
const FACES: [(f64, [Stuff; 2]); 4] = [
    (0.5, [Stuff::OfSnow, Stuff::OfPale]),
    (0., [Stuff::OfPale, Stuff::OfGlacier]),
    (-0.5, [Stuff::OfShade, Stuff::OfDusk]),
    (-9., [Stuff::OfNight, Stuff::OfDusk]),
];

/// A place on the rock in the frame of a tile. A corner that lies over the next tile is as high as that one has it, so no
/// crack opens between the pieces of two tiles.
fn on(world: &World, tile: &Tile, u: Point3, z: f64) -> Point3 {
    let owner = under(&world.tiles, u, tile);
    let lean = dot(u, tile.ground.up) / dot(u, owner.ground.up);
    let [x, y, _] = at(tile, tile.ground.flatten(u), z);
    [x * lean, y * lean, (world.radius + z) * lean - world.radius]
}

/// The rock on some tiles: one body over all of them, broken in straight lines as rock breaks. It rises in level layers,
/// and here and there a block of it stands higher than what is around it.
pub fn wood(world: &World, ids: &[usize], maker: &mut Maker) {
    let inside = |id: usize| ids.contains(&id);
    let rim = bends(world, 0.35, inside);
    skin(world, maker, &rim, inside, 0.02, Stuff::Bare);
    let (edge, radius) = (even(&rim, world.radius), world.radius);
    let height = |u: Point3| {
        let far = depth(&edge, u, radius);
        if far < 2.6 {
            return 0.;
        }
        // a large one is no higher in its middle than a small one
        let far = far.min(4.6 + 0.12 * far);
        // more of them stand up than sink in: a hole in a rock looks like a crater
        let own = (hash(u.map(|v| (v * 4000.).round() as i32)) - 0.5).max(-0.12);
        let all = (far / INWARDS + UNEVEN * own).clamp(1.2, 4.8);
        // no corner lies just on a line, or slivers would be left of it
        let (whole, part) = (all.floor(), all - all.floor());
        whole + part.clamp(0.3, 0.7)
    };
    steps(world, ids, BLOCKS, height, 1e9, |tile, level, piece| {
        if level > 0 {
            let (z, stuff) = LAYERS[level as usize];
            let points: Vec<Point3> = piece.iter().map(|u| on(world, tile, *u, z)).collect();
            maker.on(tile).face(&points, stuff, Top::default());
        }
    });
    for Line { level, points: line } in contours(world, ids, BLOCKS, |u| (height(u), 0.)) {
        let last = line.len() - 1;
        // each piece looks its own way, and at a corner two of them meet
        let ways: Vec<Point3> = line.windows(2).map(|p| unit(cross(sub(p[1], p[0]), p[0]))).collect();
        let corner = |i: usize| {
            let [a, b] = [ways[(i + last - 1) % last], ways[i % last]];
            let mid = unit(add(a, b));
            let out = mul(mid, 1. / dot(mid, a).max(0.6));
            WALL.map(|[far, _]| unit(add(line[i], mul(out, far / radius))))
        };
        let corners: Vec<[Point3; 3]> = (0..=last).map(corner).collect();
        for (i, way) in ways.iter().enumerate() {
            let ground = Ground::new(line[i], radius);
            let light = 0.8 * dot(*way, ground.east) + 0.6 * dot(*way, ground.north);
            let faces = FACES.iter().find(|(from, _)| light > *from).unwrap_or(&FACES[3]).1;
            let tile = tile_at(&world.tiles, unit(add(line[i], line[i + 1])), None);
            let [top, foot] = [level, level - 1].map(|k| LAYERS[k as usize].0);
            for (k, stuff) in faces.into_iter().enumerate() {
                let place = |i: usize, k: usize| on(world, tile, corners[i][k], mix(top, foot, WALL[k][1]));
                let four = [place(i, k + 1), place(i + 1, k + 1), place(i + 1, k), place(i, k)];
                maker.on(tile).face(&four, stuff, Top::default());
            }
        }
    }
}
