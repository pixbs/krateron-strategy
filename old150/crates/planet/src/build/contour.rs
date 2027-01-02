//! Height lines of a hill that lies on some tiles.

use std::collections::HashMap;
use std::f64::consts::PI;

use super::flow::{Bend, STEPS};
use super::homes::shaken;
use super::sphere::{Point3, Tile, add, dot, length, lerp, mul, sub, unit};
use super::world::World;

/// The net over the tiles on which the height is known: so many points from the middle of a tile to its corner, and how
/// far each is moved out of its even place. Between them everything is straight.
#[derive(Clone, Copy)]
pub struct Net {
    pub fine: usize,
    pub moved: f64,
}

/// A place on the hill: how many lines lie below it, and a share of a whole turn that is added to that. So a line does
/// not close around the hill, it goes on as the next one.
pub type Height = (f64, f64);

type Key = [u64; 3];
/// The two ends of an edge of the net, and which of the lines that cross it.
type Crossing = (Key, Key, i64);
/// From one crossing to the next: where it ends, both its ends, on which line.
type Piece = (Crossing, [Point3; 2], i64);

/// Points of a rim about evenly apart, and how much of it each stands for.
pub fn even(rim: &[Bend], radius: f64) -> Vec<(Point3, f64)> {
    let pairs = rim.iter().flat_map(|b| (0..STEPS).map(|i| [b.beside(i, 0.), b.beside(i + 1, 0.)]));
    pairs
        .map(|[a, b]| (unit(add(a, b)), length(sub(a, b)) * radius))
        .filter(|(_, long)| *long > 1e-6)
        .collect()
}

/// How deep in a grove a place lies: beside a straight rim just the distance to it, but in the middle, where many sides
/// are near, a little less. So its height lines are round.
pub fn depth(rim: &[(Point3, f64)], u: Point3, radius: f64) -> f64 {
    let sum: f64 = rim
        .iter()
        .map(|(v, long)| {
            let far = sub(u, *v);
            let far = dot(far, far) * radius * radius + 0.05;
            long / (far * far * far * far)
        })
        .sum();
    // of a straight rim this is one over the seventh power of the distance
    root(5. * PI / 16. / sum)
}

/// The seventh root, found step by step: that of the standard library differs from system to system.
fn root(v: f64) -> f64 {
    let (mut low, mut high) = (0., 40.);
    for _ in 0..40 {
        let mid: f64 = (low + high) / 2.;
        let two = mid * mid;
        if two * two * two * mid < v { low = mid } else { high = mid }
    }
    low
}

/// A line, with what is higher to its left; the ends of a closed one are the same point. `level`: which one it begins
/// as.
pub struct Line {
    pub level: i64,
    pub points: Vec<Point3>,
}

pub fn contours(world: &World, ids: &[usize], net: Net, height: impl Fn(Point3) -> Height) -> Vec<Line> {
    let mut next: HashMap<Crossing, Piece> = HashMap::new();
    each(world, ids, net, height, |_, corners| cut(corners, &mut next));
    chain(next)
}

/// The ground between the lines, in small pieces: on which tile, above how many lines. `round`: so much higher it is
/// once around the planet.
pub fn steps(
    world: &World,
    ids: &[usize],
    net: Net,
    height: impl Fn(Point3) -> f64,
    round: f64,
    mut draw: impl FnMut(&Tile, i64, &[Point3]),
) {
    each(
        world,
        ids,
        net,
        |u| (height(u), 0.),
        |tile, corners| {
            let base = corners[0].1.0;
            let full = corners.map(|(u, (high, _))| (u, high - round * ((high - base) / round).round()));
            let (low, top) =
                full.iter().fold((f64::MAX, f64::MIN), |(low, top), v| (low.min(v.1), top.max(v.1)));
            for level in low.floor() as i64..=(top.ceil() as i64 - 1).max(low.floor() as i64) {
                let above = part(&full, level as f64, 1.);
                let piece = part(&above, (level + 1) as f64, -1.);
                if piece.len() > 2 {
                    draw(tile, level, &piece.iter().map(|(u, _)| *u).collect::<Vec<_>>());
                }
            }
        },
    );
}

/// What of a shape lies above a line, or below it.
fn part(shape: &[(Point3, f64)], line: f64, side: f64) -> Vec<(Point3, f64)> {
    let mut out = Vec::new();
    for (k, &(a, p)) in shape.iter().enumerate() {
        let (b, q) = shape[(k + 1) % shape.len()];
        let [p_in, q_in] = [p, q].map(|v| side * (v - line) >= 0.);
        if p_in {
            out.push((a, p));
        }
        if p_in != q_in {
            out.push((unit(lerp(a, b, (line - p) / (q - p))), line));
        }
    }
    out
}

/// Small triangles over some tiles, each counter-clockwise, with the heights of their corners.
fn each(
    world: &World,
    ids: &[usize],
    net: Net,
    height: impl Fn(Point3) -> Height,
    mut draw: impl FnMut(&Tile, [(Point3, Height); 3]),
) {
    let mut known: HashMap<Key, Height> = HashMap::new();
    for &id in ids {
        let tile = &world.tiles[id];
        let n = tile.corners.len();
        let Net { fine, moved } = net;
        for side in 0..n {
            let [a, b] = [side, side + 1].map(|k| tile.corners[k % n]);
            let place = |i: usize, j: usize| {
                let mid = mul(tile.ground.up, (fine - i - j) as f64);
                let even = unit(add(mid, add(mul(a, i as f64), mul(b, j as f64))));
                if moved > 0. { shaken(even, moved / world.radius) } else { even }
            };
            for (i, j) in (0..fine).flat_map(|i| (0..fine - i).map(move |j| (i, j))) {
                let first = [place(i, j), place(i + 1, j), place(i, j + 1)];
                draw(tile, first.map(|u| (u, value(&mut known, &height, u))));
                if i + j + 1 < fine {
                    let second = [place(i + 1, j), place(i + 1, j + 1), place(i, j + 1)];
                    draw(tile, second.map(|u| (u, value(&mut known, &height, u))));
                }
            }
        }
    }
}

fn key(u: Point3) -> Key {
    // nothing below zero is a zero of its own
    u.map(|v| (v + 0.).to_bits())
}

fn value(known: &mut HashMap<Key, Height>, height: &impl Fn(Point3) -> Height, u: Point3) -> Height {
    *known.entry(key(u)).or_insert_with(|| height(u))
}

/// The pieces of the lines in a small triangle, which runs counter-clockwise.
fn cut(corners: [(Point3, Height); 3], next: &mut HashMap<Crossing, Piece>) {
    let base = corners[0].1.1;
    // the share of a turn goes back to 0 somewhere, but not within a triangle
    let full = corners.map(|(_, (high, turn))| {
        let way = turn - base;
        high + base + way - way.round()
    });
    let (low, top) = full.iter().fold((f64::MAX, f64::MIN), |(low, top), v| (low.min(*v), top.max(*v)));
    for level in (low.floor() as i64 + 1)..=(top.ceil() as i64 - 1) {
        let line = level as f64;
        let (mut from, mut to) = (None, None);
        for k in 0..3 {
            let l = (k + 1) % 3;
            let (one, other) = (full[k] >= line, full[l] >= line);
            if one == other {
                continue;
            }
            let end = crossing((corners[k].0, full[k]), (corners[l].0, full[l]), level);
            // going around, it goes up where the line leaves the triangle
            if other { to = Some(end) } else { from = Some(end) }
        }
        if let (Some((start, a)), Some((end, b))) = (from, to) {
            next.insert(start, (end, [a, b], level));
        }
    }
}

/// Where a line crosses an edge, the same from both sides of it.
fn crossing(one: (Point3, f64), other: (Point3, f64), level: i64) -> (Crossing, Point3) {
    let ((a, p), (b, q)) = if key(one.0) < key(other.0) { (one, other) } else { (other, one) };
    let count = if q > p { level - p.floor() as i64 - 1 } else { p.ceil() as i64 - 1 - level };
    let t = (level as f64 - p) / (q - p);
    ((key(a), key(b), count), unit(lerp(a, b, t)))
}

fn chain(mut next: HashMap<Crossing, Piece>) -> Vec<Line> {
    let ends: std::collections::HashSet<Crossing> = next.values().map(|(end, ..)| *end).collect();
    let mut starts: Vec<Crossing> = next.keys().copied().collect();
    // open lines first, from their start; the order is the same every time
    starts.sort_unstable_by_key(|start| (ends.contains(start), *start));
    let mut all = Vec::new();
    for start in starts {
        let mut at = start;
        let mut line = Vec::new();
        let level = next.get(&at).map_or(0, |piece| piece.2);
        while let Some((end, [a, b], _)) = next.remove(&at) {
            if line.is_empty() {
                line.push(a);
            }
            line.push(b);
            at = end;
        }
        if line.len() > 1 {
            all.push(Line { level, points: line });
        }
    }
    all
}
