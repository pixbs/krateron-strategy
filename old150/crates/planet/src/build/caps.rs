//! The planet of the saucer monument. One form makes all of it: a wide lid on a foot. What grows are mushrooms, in
//! colonies and one by one; a few leaves float on black water. Whoever built the monument had only to look around.

use std::f64::consts::{PI, TAU};

use super::chance::hash;
use super::flow::{bends, skin};
use super::homes::{bed, compass, flat, line, mix, turned, turns, uncompass};
use super::land::{side, wet};
use super::materials::Stuff;
use super::mesh::{Maker, Top};
use super::sphere::{Point2, Point3, SEA, add, atan2, cross, dot, inset, lerp, mul, sub, unit};
use super::world::World;
use crate::maths::{cos, sin};
use crate::{Colour, Only};

/// How a kind of mushroom looks: its cap from the rim to the flat middle, so far out and so high as parts of its width;
/// how far its rim is from round; how many sides it has; its tones from the light to the dark, and that of its
/// foot.
struct Kind {
    shape: [Point2; 3],
    uneven: f64,
    around: usize,
    tones: [Stuff; 4],
    foot: Stuff,
}

/// Tufts, which grow close together over old wood, one round cap beside and above the other.
const TUFT: Kind = Kind {
    shape: [[0.94, -0.2], [1., 0.12], [0.62, 0.56]],
    uneven: 0.05,
    around: 10,
    tones: [Stuff::OfSnow, Stuff::OfFrost, Stuff::OfSteel, Stuff::OfShade],
    foot: Stuff::OfSteel,
};
/// Large dark ones, by themselves: a broad cap in slow waves on a pale foot.
const LARGE: Kind = Kind {
    shape: [[0.95, -0.14], [1., 0.08], [0.5, 0.44]],
    uneven: 0.03,
    around: 16,
    tones: [Stuff::OfFrost, Stuff::OfSteel, Stuff::OfShade, Stuff::OfDusk],
    foot: Stuff::OfFrost,
};
/// Slim pale bells on high feet, a few together.
const BELL: Kind = Kind {
    shape: [[1., 0.], [0.86, 1.1], [0.42, 1.8]],
    uneven: 0.,
    around: 7,
    tones: [Stuff::OfSnow, Stuff::OfFrost, Stuff::OfSteel, Stuff::OfShade],
    foot: Stuff::OfFrost,
};
/// How much a side must look into the light for each tone.
const BRIGHT: [f64; 3] = [0.98, 0.54, 0.16];

/// Of a tile, set by hand: its colonies, how wide each is and of how many caps, the second one only on every other tile.
/// Then the others between them, each with its kind, where it stands, how high its rim is and how wide it is.
const COLONIES: [(Point2, f64, usize); 2] = [([-3.2, 2.2], 5.1, 13), ([4.8, 2.6], 3.9, 9)];
const OTHERS: [(&Kind, f64, f64, f64, f64); 8] = [
    (&LARGE, 4.2, -3.2, 4.6, 3.2),
    (&LARGE, 6.6, -5.6, 2.6, 1.7),
    (&LARGE, 1.4, 7.8, 3.2, 2.1),
    (&BELL, 0.9, -1.8, 4.4, 0.95),
    (&BELL, -0.4, -2.8, 3.4, 0.8),
    (&BELL, -6., -4., 4.2, 0.95),
    (&BELL, -7.2, -3., 3.2, 0.8),
    (&BELL, -5.4, -5.4, 2.6, 0.7),
];

/// A place on a tile, east and north of its middle.
fn on([e, n]: Point2, z: f64) -> Point3 {
    let [x, y] = compass([e, n]);
    [x, y, z]
}

/// A cap whose rim lies around `mid`, east, north and up, and which tips over by `lean`. `shine`: so much brighter than
/// its place alone makes it.
fn cap(maker: &mut Maker, kind: &Kind, mid: Point3, wide: f64, lean: Point2, shine: f64) {
    let up = unit([lean[0], lean[1], 1.]);
    let east = unit(cross([0., 1., 0.], up));
    let north = cross(up, east);
    let ring = |[out, high]: Point2| -> Vec<Point3> {
        let corner = |k: usize| {
            // no rim is quite round
            let a = TAU * (k as f64 + 0.5) / kind.around as f64;
            let r = out
                * wide
                * (1. + kind.uneven * (sin(3. * a + 9. * mid[0]) + 0.6 * sin(5. * a + 9. * mid[1])));
            add(mid, add(add(mul(east, r * cos(a)), mul(north, r * sin(a))), mul(up, high * wide)))
        };
        (0..kind.around).map(corner).collect()
    };
    let light = unit([0.8, 0.6, 0.9]);
    let mut face = |points: &[Point3]| {
        let looks = unit(cross(sub(points[1], points[0]), sub(points[2], points[0])));
        let bright = dot(looks, light) + shine;
        let tone = BRIGHT.iter().position(|from| bright > *from).unwrap_or(3);
        let points: Vec<Point3> = points.iter().map(|[e, n, z]| on([*e, *n], *z)).collect();
        maker.face(&points, kind.tones[tone], Top::default());
    };
    let rings = kind.shape.map(ring);
    for pair in rings.windows(2) {
        for k in 0..kind.around {
            let l = (k + 1) % kind.around;
            face(&[pair[0][k], pair[0][l], pair[1][l], pair[1][k]]);
        }
    }
    face(&rings[2]);
}

/// The foot of a mushroom, from the ground to its cap.
fn foot(maker: &mut Maker, kind: &Kind, from: Point2, to: Point3, thick: f64) {
    let ring = |[e, n]: Point2, z: f64, r: f64| -> Vec<Point3> {
        [[r, 0.], [0., r], [-r, 0.], [0., -r]].map(|by| on(add([e, n], by), z)).to_vec()
    };
    maker.loft(
        &[ring(from, 0., 1.4 * thick), ring([to[0], to[1]], to[2] + 0.1, thick)],
        kind.foot,
        None,
        Top::default(),
    );
}

/// One that stands by itself, each a little its own way.
fn alone(maker: &mut Maker, kind: &Kind, from: Point2, high: f64, wide: f64, seed: [i32; 2]) {
    let q = |s: i32| hash([seed[0], seed[1], s]);
    let lean = [mix(-0.14, 0.14, q(13)), mix(-0.14, 0.14, q(15))];
    let (high, wide) = (high * mix(0.88, 1.14, q(11)), wide * mix(0.92, 1.08, q(17)));
    let [e, n] = add(from, mul(lean, high));
    foot(maker, kind, from, [e, n, high], 0.2 + 0.1 * wide);
    cap(maker, kind, [e, n, high], wide, lean, 0.);
}

/// A colony: caps shoulder to shoulder over a stump, the largest and highest in the middle, the outer ones tipped
/// outwards, with black between them. The light falls on all of it as on one body.
fn colony(maker: &mut Maker, mid: Point2, wide: f64, count: usize, seed: [i32; 2]) {
    let shade: Vec<Point3> = (0..12)
        .map(|k| TAU * f64::from(k) / 12.)
        .map(|a| on(add(mid, mul([cos(a), sin(a)], wide)), 0.05))
        .collect();
    maker.face(&shade, Stuff::OfNight, Top::default());
    for k in 0..count {
        let q = |s: i32| hash([seed[0], seed[1], k as i32, s]);
        // as the seeds of a sunflower lie: even, and in no rows
        let far = ((k as f64 + 0.35) / count as f64).sqrt();
        let a = 2.4 * k as f64 + TAU * hash([seed[0], seed[1], 21]) + mix(-0.2, 0.2, q(23));
        let way = [cos(a), sin(a)];
        let place = add(mid, mul(way, far * wide));
        let size = (0.15 + 0.32 * wide) * mix(1.08, 0.7, far) * mix(0.85, 1.15, q(25));
        let high = 0.8 + 0.6 * wide * (1. - 0.8 * far * far) * mix(0.9, 1.1, q(27));
        let shine = 0.26 * far * (0.8 * way[0] + 0.6 * way[1]);
        if far > 0.7 {
            foot(maker, &TUFT, add(mid, mul(way, 0.7 * far * wide)), [place[0], place[1], high], 0.3);
        }
        cap(maker, &TUFT, [place[0], place[1], high], size, mul(way, 0.55 * far), shine);
    }
}

/// The wood on some tiles.
pub fn wood(world: &World, ids: &[usize], maker: &mut Maker) {
    let inside = |id: usize| ids.contains(&id);
    skin(world, maker, &bends(world, 1., inside), inside, 0.02, Stuff::Bare);
    for (&id, turn) in ids.iter().zip(turns(world, ids)) {
        let tile = &world.tiles[id];
        let size = world.sites[id].size;
        maker.on(tile);
        let colonies = 1 + usize::from(hash([id as i32, 29]) < 0.5);
        for (k, (mid, wide, count)) in (0..).zip(COLONIES).take(colonies) {
            colony(maker, mul(turned(mid, turn), size), wide * size, count, [id as i32, k]);
        }
        for (k, (kind, e, n, high, wide)) in (3..).zip(OTHERS) {
            alone(maker, kind, mul(turned([e, n], turn), size), high, wide * size, [id as i32, k]);
        }
        // one more over each border, so that two tiles make one wood
        for (k, &other) in tile.beside.iter().enumerate().filter(|(_, other)| **other > id && inside(**other))
        {
            let (a, b) = side(tile, k);
            let mid = uncompass(lerp(a, b, 0.5));
            let seed = [id as i32, 20 + k as i32];
            let (kind, high, wide) =
                if hash([id as i32, other as i32, 19]) < 0.5 { (&LARGE, 4.5, 3.) } else { (&BELL, 4.6, 1.) };
            alone(maker, kind, mid, high, wide, seed);
        }
    }
}

/// Black, still water. In some bays a few leaves float, each for itself and in one tone, as the ice plates of basalt do.
pub fn water(world: &World, maker: &mut Maker) {
    let is = |id: usize| wet(world, id);
    bed(world, maker);
    for tile in world.tiles.iter().filter(|t| is(t.id)) {
        let shore: Vec<usize> = (0..tile.beside.len()).filter(|k| !is(tile.beside[*k])).collect();
        for &k in &shore {
            let inner = inset(&tile.outline, 0.35);
            let l = (k + 1) % inner.len();
            let ends = [inner[k], inner[l]].map(|p| tile.ground.lift(p));
            line(world, tile, maker, ends, (flat(Colour::Glacier), SEA + 0.06), &is);
        }
        let q = |k: i32| hash([tile.id as i32, 47, k]);
        if shore.is_empty() || q(0) > 0.4 {
            continue;
        }
        let k = shore[(q(1) * shore.len() as f64) as usize];
        let (a, b) = side(tile, k);
        let [x, y] = uncompass(lerp(a, b, 0.5));
        let angle = atan2(y, x);
        for (i, (far, aside, r)) in PADS.into_iter().enumerate() {
            let mid = turned([far, aside], angle);
            maker.on(tile);
            pad(maker, mid, r, angle + PI + 0.9 * f64::from(i as i32 % 4 - 2));
        }
    }
}

/// The leaves in a bay: towards the land, along it, how wide.
const PADS: [(f64, f64, f64); 5] =
    [(5.3, 0.3, 1.9), (4.1, -4.9, 1.5), (4.4, 5., 1.6), (0.3, -2.4, 1.3), (0.2, 2.8, 1.4)];

/// A round leaf with a notch from its middle to its rim, which opens to `notch`.
fn pad(maker: &mut Maker, mid: Point2, r: f64, notch: f64) {
    const OPEN: f64 = 0.17;
    const AROUND: usize = 14;
    let rim = |k: usize| {
        let angle = notch + OPEN + (TAU - 2. * OPEN) * k as f64 / AROUND as f64;
        add(mid, [r * cos(angle), r * sin(angle)])
    };
    let top = Top { number: maker.number(), only: Only::Near, ..Top::default() };
    // with its notch it is not convex, but each half is
    for half in [0..=AROUND / 2, AROUND / 2..=AROUND] {
        let plan = std::iter::once(mid).chain(half.map(rim));
        let points: Vec<Point3> = plan.map(|p| on(p, SEA + 0.08)).collect();
        maker.face(&points, Stuff::OfShade, top);
    }
}
