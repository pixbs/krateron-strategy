//! The planet of the stealth keep. One form makes all of it: a plate of cold lava, broken. A tile of land is one such
//! plate, and what glows between two of them is their border. On the sea the crust has come apart and drifts on the
//! glow. What grows is glass: splinters that stand on end and point away from the middle of their tile.

use std::f64::consts::FRAC_PI_2;

use super::chance::{hash, noise3};
use super::contour::{Line, Net, contours};
use super::flow::{STEPS, band, bends, skin};
use super::homes::{LIE, bed, compass, flat, lay, mix, shaken, turned, turns};
use super::land::{at, side, under, wet};
use super::materials::Stuff;
use super::mesh::{Maker, Stroke, Top};
use super::sphere::{Ground, Point2, Point3, SEA, add, area, atan2, cells, clip, dot, length, mul, sub};
use super::wind::stripe;
use super::world::{Kind, World};
use crate::{Colour, Only};

/// From the middle of a tile to that of the next lie so many plates where the crust is broken into the smallest.
const FINE: usize = 5;
/// So far, in units, each is moved out of its even place.
const MOVED: f64 = 3.4;
/// Where it is cold only so many of them are left, and those are larger.
const COLD: f64 = 0.17;
/// Half a seam, in units: in the cold crust, where it is black, and in a river of heat, where some plates are smaller
/// still.
const SEAMS: [f64; 3] = [0.24, 1.05, 1.1];
/// From this heat on what lies below a plate glows.
const GLOWS: f64 = 0.12;
/// The open glow along the land: where it is narrow, and where it is wide.
const OPEN: [f64; 2] = [0.7, 2.4];
/// Of cold rock around the glass; within it the ground still glows.
const RIM: f64 = 1.1;

/// The glow between the plates of the land: the borders of the tiles, bright only where three plates meet. Along the
/// lava one light edge, for black lies on black there.
pub fn land(world: &World, maker: &mut Maker) {
    let white = |id: usize| !matches!(world.sites[id].kind, Kind::Sea | Kind::Spires);
    for tile in world.tiles.iter().filter(|t| !wet(world, t.id)) {
        for k in (0..tile.beside.len()).filter(|k| wet(world, tile.beside[*k])) {
            let ends = [k, (k + 1) % tile.outline.len()].map(|k| at(tile, tile.outline[k], LIE));
            maker.on(tile).line(&ends, Stroke { only: Only::Both, ..flat(Colour::Steel) });
        }
    }
    for tile in world.tiles.iter().filter(|t| white(t.id)) {
        for (k, &other) in tile.beside.iter().enumerate().filter(|(_, other)| **other > tile.id) {
            if white(other) && world.sites[other].side == world.sites[tile.id].side {
                let (a, b) = side(tile, k);
                maker.on(tile).line(&[a, b].map(|p| at(tile, p, LIE)), flat(Colour::Dusk));
            }
        }
    }
}

/// So far a place lies from the middle of a river of heat, below 0 on one side of it. The rivers wind through the
/// crust.
fn river(u: Point3, radius: f64) -> f64 {
    noise3(mul(u, radius / 21.), 59) * 0.8 + noise3(mul(u, radius / 8.), 61) * 0.2 - 0.5
}

/// How hot it is below a place of the sea, 0 to 1.
fn heat(u: Point3, radius: f64) -> f64 {
    (1.25 - river(u, radius).abs() / 0.042).clamp(0., 1.)
}

/// The glow, and on it the crust: plates that fit into each other, large, cold and close where it is calm, small and
/// far apart in the rivers of heat. Now and then a small one melts.
pub fn water(world: &World, maker: &mut Maker) {
    let is = |id: usize| wet(world, id);
    let radius = world.radius;
    bed(world, maker);
    // the middles of the plates, by tile
    let mut middles: Vec<Vec<(Point3, usize)>> = vec![Vec::new(); world.tiles.len()];
    let mut near = &world.tiles[0];
    for (i, cell) in cells(world.n * FINE).iter().enumerate() {
        let u = shaken(cell.up, MOVED / radius);
        near = under(&world.tiles, u, near);
        let left = mix(COLD, 1., heat(u, radius));
        if hash([i as i32, 57]) < left && (is(near.id) || near.beside.iter().any(|k| is(*k))) {
            middles[near.id].push((u, i));
        }
    }
    for tile in world.tiles.iter().filter(|t| !middles[t.id].is_empty()) {
        let around: Vec<(Point3, usize)> =
            tile.beside.iter().chain([&tile.id]).flat_map(|k| middles[*k].iter().copied()).collect();
        for &(u, i) in &middles[tile.id] {
            let ground = Ground::new(u, radius);
            let mut others: Vec<(f64, Point2)> = around
                .iter()
                .filter(|(_, j)| *j != i)
                .map(|(v, _)| ground.flatten(*v))
                .map(|p| (length(p), p))
                .filter(|(far, _)| *far < 22.)
                .collect();
            others.sort_by(|a, b| a.0.total_cmp(&b.0));
            let hot = heat(u, radius);
            let seam = mix(SEAMS[0], SEAMS[1], hot) + SEAMS[2] * hot * hash([i as i32, 63]);
            // all that is nearer to its middle than to any other, less so much on each side
            let plate = |less: f64| {
                let mut shape = vec![[-11., -11.], [11., -11.], [11., 11.], [-11., 11.]];
                for (far, p) in &others {
                    let way = mul(*p, 1. / far);
                    let mid = mul(way, far / 2. - less);
                    shape = clip(&shape, mid, add(mid, [-way[1], way[0]]));
                }
                shape
            };
            let mut set = |shape: Vec<Point2>, stuff: Stuff, z: f64, by: Point2| {
                if shape.len() > 2 && area(&shape) > 0.6 {
                    let ways: Vec<Point3> = shape.iter().map(|p| ground.lift(add(*p, by))).collect();
                    lay(world, tile, maker, &ways, (stuff, SEA + z), Only::Both, is);
                }
            };
            if hot < GLOWS {
                set(plate(-0.06), Stuff::OfNight, 0.01, [0., 0.]);
                set(plate(seam), Stuff::OfDusk, 0.03, [0., 0.]);
            } else {
                // its thick dark side, to the lower left
                set(plate(seam), Stuff::OfNight, 0.02, compass([-0.3, -0.42]));
                set(plate(seam), if hot > 0.6 { Stuff::Melting } else { Stuff::OfDusk }, 0.03, [0., 0.]);
            }
        }
    }
    // the hottest runs down the middle of a river, wide and narrow in turns
    let all: Vec<usize> = world.tiles.iter().map(|t| t.id).filter(|id| is(*id)).collect();
    for Line { points: line, .. } in
        contours(world, &all, Net { fine: 9, moved: 0. }, |u| (8. * river(u, radius), 0.))
    {
        let half = |i: usize| (1.7 * noise3(mul(line[i], radius / 4.5), 69) - 0.4).clamp(0., 1.1);
        let ahead = |u: Point3| {
            let i = line.iter().position(|v| *v == u).unwrap_or(0);
            let way = sub(line[(i + 1).min(line.len() - 1)], line[i.saturating_sub(1)]);
            let ground = Ground::new(u, radius);
            atan2(dot(way, ground.north), dot(way, ground.east))
        };
        let hot = (Stuff::Molten, SEA + 0.015);
        stripe(world, maker, &line, &ahead, hot, |i| [-half(i), half(i)], &is);
    }
    for bend in &bends(world, 0., |id| !is(id)) {
        let wide = |i: usize| {
            let u = bend.beside(i, 0.);
            mix(OPEN[0], OPEN[1], (2. * noise3(mul(u, radius / 6.), 67) - 0.5).clamp(0., 1.))
        };
        for i in 0..STEPS {
            let four = [(i, -0.05), (i, wide(i)), (i + 1, wide(i + 1)), (i + 1, -0.05)];
            let four = four.map(|(i, far)| bend.lapped(i, far));
            lay(world, &world.tiles[bend.lone], maker, &four, (Stuff::OfGlacier, SEA + 0.05), Only::Both, is);
        }
    }
}

/// A splinter: east and north of the middle of its tile, how high, how wide.
type Splinter = (f64, f64, f64, f64);
/// The splinters of a tile, set by hand: one giant, four around it, small ones along the rim.
const GLASS: [Splinter; 13] = [
    (0.4, 0.6, 13.5, 3.9),
    (-4.9, 2.7, 8.6, 3.1),
    (4.3, 4.6, 8., 2.9),
    (4.2, -3.6, 9.4, 3.2),
    (-2.9, -4.7, 7.2, 2.8),
    (-8.1, -1.7, 4.8, 2.1),
    (8.3, 0.4, 4.6, 2.),
    (-0.6, 8.2, 5.4, 2.2),
    (1.6, -8.4, 4.8, 2.1),
    (-5.6, 7.2, 3.8, 1.7),
    (7., -7., 3.4, 1.6),
    (-7.3, -6.1, 3.6, 1.7),
    (7.4, 6.6, 3., 1.5),
];

/// How large they are in the middle of a large wood, as a part of those that stand alone.
const DEEP: f64 = 0.7;

/// The glass on some tiles.
pub fn wood(world: &World, ids: &[usize], maker: &mut Maker) {
    let inside = |id: usize| ids.contains(&id);
    let rim = bends(world, 0., inside);
    skin(world, maker, &rim, inside, 0.02, Stuff::Bare);
    for bend in &rim {
        band(world, maker, bend, [0., -RIM], 0.04, Stuff::OfNight, inside);
    }
    let turns = turns(world, ids);
    for (&id, turn) in ids.iter().zip(turns) {
        let size = world.sites[id].size;
        // Splinters on every side add up: within a large wood they stay smaller.
        let beside = &world.tiles[id].beside;
        let full = beside.iter().filter(|at| ids.contains(at)).count() as f64 / beside.len() as f64;
        let low = mix(1., DEEP, full);
        maker.on(&world.tiles[id]);
        for (k, (e, n, tall, r)) in GLASS.into_iter().enumerate() {
            let q = |s: i32| hash([id as i32, k as i32, s]);
            let foot = mul(turned([e, n], turn), size);
            let tall = tall * mix(0.8, 1.15, q(61)) * low;
            splinter(
                maker,
                foot,
                mul(foot, 0.045 * tall),
                tall,
                r * size * low,
                mix(-0.3, 0.3, q(63)),
                if k == 0 { Stuff::Gleam } else { Stuff::Glass },
            );
        }
    }
}

/// Four faces that meet in a point.
fn splinter(maker: &mut Maker, foot: Point2, lean: Point2, tall: f64, r: f64, roll: f64, stuff: Stuff) {
    let on = |[e, n]: Point2, z: f64| {
        let [x, y] = compass([e, n]);
        [x, y, z]
    };
    let corner = |k: usize| {
        let wide = if k.is_multiple_of(2) { r } else { 0.72 * r };
        add(foot, turned([wide, 0.], roll + k as f64 * FRAC_PI_2))
    };
    let tip = on(add(foot, lean), tall);
    for k in 0..4 {
        maker.face(&[on(corner(k), -0.2), on(corner((k + 1) % 4), -0.2), tip], stuff, Top::default());
    }
}
