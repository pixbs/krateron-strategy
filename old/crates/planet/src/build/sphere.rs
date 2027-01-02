//! The tiles of a planet of any size: middle, corners, frame, neighbours. And the shapes that lie flat on them.

use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI};

/// A point or a direction in space. North is +y.
pub type Point3 = [f64; 3];
/// A point on the flat ground of a tile.
pub type Point2 = [f64; 2];

/// Where the water lies, from the ground of the land.
pub const SEA: f64 = -3.;

pub fn add<const N: usize>(a: [f64; N], b: [f64; N]) -> [f64; N] {
    std::array::from_fn(|k| a[k] + b[k])
}

pub fn sub<const N: usize>(a: [f64; N], b: [f64; N]) -> [f64; N] {
    std::array::from_fn(|k| a[k] - b[k])
}

pub fn mul<const N: usize>(a: [f64; N], s: f64) -> [f64; N] {
    a.map(|v| v * s)
}

pub fn lerp<const N: usize>(a: [f64; N], b: [f64; N], t: f64) -> [f64; N] {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}

pub fn dot(a: Point3, b: Point3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Point3, b: Point3) -> Point3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// Step by step as `Math.hypot` does it: where two tiles are equally near, the last bit decides as in the original.
pub fn length<const N: usize>(a: [f64; N]) -> f64 {
    let most = a.iter().fold(0_f64, |most, v| most.max(v.abs()));
    if most == 0. {
        return 0.;
    }
    let (mut sum, mut lost) = (0., 0.);
    for v in a {
        let part = v.abs() / most;
        let part = part * part - lost;
        let next = sum + part;
        lost = (next - sum) - part;
        sum = next;
    }
    sum.sqrt() * most
}

/// Nothing stays nothing.
pub fn unit(a: Point3) -> Point3 {
    let l = length(a);
    if l == 0. { a } else { a.map(|v| v / l) }
}

/// From roots and a series: that of the standard library differs from system to system.
pub fn atan2(y: f64, x: f64) -> f64 {
    let (high, low) = (y.abs().max(x.abs()), y.abs().min(x.abs()));
    let half = |t: f64| t / (1. + (1. + t * t).sqrt());
    let t = if high == 0. { 0. } else { half(half(low / high)) };
    let series = (0..14).rev().fold(0., |sum, k| 1. / f64::from(2 * k + 1) - t * t * sum);
    let mut angle = 4. * t * series;
    if y.abs() > x.abs() {
        angle = FRAC_PI_2 - angle;
    }
    if x.is_sign_negative() {
        angle = PI - angle;
    }
    angle.copysign(y)
}

/// What lies a little outside of -1 to 1 counts as the end.
pub fn acos(v: f64) -> f64 {
    atan2(((1. - v) * (1. + v)).max(0.).sqrt(), v)
}

pub fn radius(n: usize) -> f64 {
    130. * ((10 * n * n + 2) as f64 / 642.).sqrt()
}

/// One place of a sphere of hexagons, all in directions from the middle of the planet.
#[derive(Clone, Debug)]
pub struct Cell {
    pub up: Point3,
    /// Counter-clockwise from outside. Each is equally far from the three cells that meet there, so flat faces join.
    pub corners: Vec<Point3>,
    /// The cell behind the side from corner k to the next.
    pub beside: Vec<usize>,
}

/// The order of faces and corners fixes the ids; the rules have the same one.
const FACES: [[usize; 3]; 20] = [
    [0, 11, 5],
    [0, 5, 1],
    [0, 1, 7],
    [0, 7, 10],
    [0, 10, 11],
    [1, 5, 9],
    [5, 11, 4],
    [11, 10, 2],
    [10, 7, 6],
    [7, 1, 8],
    [3, 9, 4],
    [3, 4, 2],
    [3, 2, 6],
    [3, 6, 8],
    [3, 8, 9],
    [4, 9, 5],
    [2, 4, 11],
    [6, 2, 10],
    [8, 6, 7],
    [9, 8, 1],
];

/// An icosahedron, each face cut into n² triangles, a cell around every point. Also for patterns finer than the tiles.
pub fn cells(n: usize) -> Vec<Cell> {
    let t = (1. + 5_f64.sqrt()) / 2.;
    let ends = [
        [-1., t, 0.],
        [1., t, 0.],
        [-1., -t, 0.],
        [1., -t, 0.],
        [0., -1., t],
        [0., 1., t],
        [0., -1., -t],
        [0., 1., -t],
        [t, 0., -1.],
        [t, 0., 1.],
        [-t, 0., -1.],
        [-t, 0., 1.],
    ]
    .map(unit);
    let (mut ids, mut ups) = (HashMap::new(), Vec::new());
    // Around each point the triangles: the direction of its middle, the point before, the point after.
    let mut fans: Vec<Vec<(Point3, usize, usize)>> = vec![Vec::new(); 10 * n * n + 2];
    for [a, b, c] in FACES {
        // A point is known by its weights, so faces that share an edge share its points.
        let mut id = |i: usize, j: usize| {
            let w = n - i - j;
            let mut key = [(a, w), (b, i), (c, j)];
            key.iter_mut().filter(|part| part.1 == 0).for_each(|part| part.0 = 0);
            key.sort_unstable();
            *ids.entry(key).or_insert_with(|| {
                let sum = |k: usize| ends[a][k] * w as f64 + ends[b][k] * i as f64 + ends[c][k] * j as f64;
                ups.push(unit([0, 1, 2].map(|k| sum(k) / n as f64)));
                ups.len() - 1
            })
        };
        let grid: Vec<Vec<usize>> = (0..=n).map(|i| (0..=n - i).map(|j| id(i, j)).collect()).collect();
        let mut triangle = |[a, b, c]: [usize; 3]| {
            let mid = unit(cross(sub(ups[b], ups[a]), sub(ups[c], ups[a])));
            fans[a].push((mid, b, c));
            fans[b].push((mid, c, a));
            fans[c].push((mid, a, b));
        };
        for i in 0..n {
            for j in 0..n - i {
                triangle([grid[i][j], grid[i + 1][j], grid[i][j + 1]]);
                if j + 1 < n - i {
                    triangle([grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]]);
                }
            }
        }
    }
    ups.into_iter().zip(fans).map(|(up, fan)| cell(up, &fan)).collect()
}

fn cell(up: Point3, fan: &[(Point3, usize, usize)]) -> Cell {
    let (mut corners, mut beside) = (Vec::new(), Vec::new());
    let mut at = fan[0];
    for _ in fan {
        corners.push(at.0);
        beside.push(at.2);
        at = *fan.iter().find(|next| next.1 == at.2).expect("the triangles around a point close");
    }
    // The list starts half a turn before the first triangle.
    let ahead = unit(sub(corners[0], mul(up, dot(corners[0], up))));
    let left = cross(up, ahead);
    let before = |c: &&Point3| atan2(dot(**c, left), dot(**c, ahead)) < 0.;
    let turn = corners[1..].iter().rev().take_while(before).count();
    corners.rotate_right(turn);
    beside.rotate_right(turn);
    Cell { up, corners, beside }
}

/// The flat ground of a tile or of several, in the frame of the tile kit: x and y as the kit has them in its main picture.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ground {
    pub radius: f64,
    pub up: Point3,
    pub east: Point3,
    pub north: Point3,
    pub x: Point3,
    pub y: Point3,
}

impl Ground {
    pub fn new(up: Point3, radius: f64) -> Self {
        let flat = length([up[0], up[2]]);
        let east = if flat < 1e-6 { [1., 0., 0.] } else { [up[2] / flat, 0., -up[0] / flat] };
        let north = cross(up, east);
        let (cos30, sin30) = (3_f64.sqrt() / 2., 0.5);
        let x = sub(mul(east, cos30), mul(north, sin30));
        let y = add(mul(east, sin30), mul(north, cos30));
        Self { radius, up, east, north, x, y }
    }

    /// Where a direction meets the ground. Straight lines stay straight.
    pub fn flatten(&self, u: Point3) -> Point2 {
        let k = self.radius / dot(u, self.up);
        [dot(u, self.x) * k, dot(u, self.y) * k]
    }

    /// The direction of a point on the ground.
    pub fn lift(&self, [x, y]: Point2) -> Point3 {
        unit(add(mul(self.up, self.radius), add(mul(self.x, x), mul(self.y, y))))
    }

    /// A point in this frame, its height counted from the ground, as a point in space.
    pub fn at(&self, [x, y, z]: Point3) -> Point3 {
        std::array::from_fn(|k| self.up[k] * (self.radius + z) + self.x[k] * x + self.y[k] * y)
    }
}

#[derive(Clone, Debug)]
pub struct Tile {
    pub id: usize,
    pub ground: Ground,
    /// As in [`Cell`].
    pub corners: Vec<Point3>,
    pub beside: Vec<usize>,
    /// The corners on its ground.
    pub outline: Vec<Point2>,
    /// A hair larger, so that no line of sky shows between two pieces of a cut shape.
    pub wide: Vec<Point2>,
    /// From the middle to the nearest side.
    pub room: f64,
}

/// The tiles of a planet, by id.
pub fn sphere(n: usize) -> Vec<Tile> {
    let radius = radius(n);
    let tile = |(id, Cell { up, corners, beside }): (usize, Cell)| {
        let ground = Ground::new(up, radius);
        let outline: Vec<Point2> = corners.iter().map(|u| ground.flatten(*u)).collect();
        let room = sides(&outline).map(|(p, q)| (p[0] * q[1] - p[1] * q[0]) / length(sub(q, p)));
        let room = room.fold(f64::INFINITY, f64::min);
        Tile { id, ground, corners, beside, wide: inset(&outline, -0.01), outline, room }
    };
    cells(n).into_iter().enumerate().map(tile).collect()
}

/// The tile under a direction. `near`, the right one or a neighbour of it, makes it fast.
pub fn tile_at<'a>(tiles: &'a [Tile], u: Point3, near: Option<&'a Tile>) -> &'a Tile {
    let nearer =
        |best: &'a Tile, t: &'a Tile| if dot(u, t.ground.up) > dot(u, best.ground.up) { t } else { best };
    match near {
        Some(near) => near.beside.iter().map(|k| &tiles[*k]).fold(near, nearer),
        None => tiles.iter().fold(&tiles[0], nearer),
    }
}

/// Each point of an outline with the next one.
pub fn sides(outline: &[Point2]) -> impl Iterator<Item = (Point2, Point2)> {
    outline.iter().copied().zip(outline.iter().copied().cycle().skip(1))
}

/// The part of a convex outline to the left of the line from a to b.
pub fn clip(outline: &[Point2], a: Point2, b: Point2) -> Vec<Point2> {
    let left = |p: Point2| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let mut out = Vec::new();
    for (p, q) in sides(outline) {
        let (u, v) = (left(p), left(q));
        if u >= 0. {
            out.push(p);
        }
        if u * v < 0. {
            out.push(lerp(p, q, u / (u - v)));
        }
    }
    out
}

/// The part of a convex outline inside another one, which runs counter-clockwise.
pub fn within(outline: &[Point2], edge: &[Point2]) -> Vec<Point2> {
    sides(edge).fold(outline.to_vec(), |rest, (a, b)| clip(&rest, a, b))
}

pub fn area(outline: &[Point2]) -> f64 {
    sides(outline).fold(0., |sum, (p, q)| sum + (p[0] * q[1] - q[0] * p[1])) / 2.
}

/// Moves every side of a convex counter-clockwise outline inwards by d.
pub fn inset(outline: &[Point2], d: f64) -> Vec<Point2> {
    let n = outline.len();
    // The way out of the side from a to b, and how far out the moved side lies.
    let side = |a: Point2, b: Point2, p: Point2| {
        let l = Some(length(sub(b, a))).filter(|l| *l > 0.).unwrap_or(1.);
        let out = [(b[1] - a[1]) / l, -(b[0] - a[0]) / l];
        (out, out[0] * p[0] + out[1] * p[1] - d)
    };
    let corner = |i: usize| {
        let p = outline[i];
        let (u, c) = side(outline[(i + n - 1) % n], p, p);
        let (v, e) = side(p, outline[(i + 1) % n], p);
        let turn = u[0] * v[1] - u[1] * v[0];
        if turn.abs() < 1e-6 {
            [p[0] - u[0] * d, p[1] - u[1] * d]
        } else {
            [(c * v[1] - u[1] * e) / turn, (u[0] * e - c * v[0]) / turn]
        }
    };
    (0..n).map(corner).collect()
}

/// Cuts a convex shape, given by directions, along the borders of the tiles: the tiles it lies on, and its outline on
/// the ground of each. For everything flat that runs on over borders.
pub fn split<'a>(
    tiles: &'a [Tile],
    corners: &[Point3],
    near: Option<&'a Tile>,
) -> Vec<(&'a Tile, Vec<Point2>)> {
    let mid = unit(corners.iter().copied().reduce(add).unwrap_or_default());
    let first = tile_at(tiles, mid, near);
    let mut on = vec![first];
    for u in corners {
        let tile = tile_at(tiles, lerp(*u, mid, 0.02), Some(first));
        if on.iter().all(|t| t.id != tile.id) {
            on.push(tile);
        }
    }
    let cut = |t: &'a Tile| {
        let flat: Vec<Point2> = corners.iter().map(|u| t.ground.flatten(*u)).collect();
        (t, within(&flat, &t.wide))
    };
    on.into_iter().map(cut).filter(|(_, piece)| piece.len() > 2 && area(piece) > 0.01).collect()
}
