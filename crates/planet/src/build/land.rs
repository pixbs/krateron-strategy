//! Snow with ice and cracks, and the shore of basalt pipes.

use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_3, PI};

use super::chance::{Random, hash, noise3};
use super::materials::Stuff;
use super::mesh::{Maker, Stroke, Top};
use super::sphere::{
    Ground, Point2, Point3, SEA, Tile, atan2, dot, inset, length, lerp, mul, sides, split, sub, tile_at, unit,
};
use super::world::{Kind, World};
use crate::maths::{cos, sin};
use crate::{Colour, Joints, Only};

/// The pipes end under water.
pub(super) const FOOT: f64 = SEA - 0.4;
/// No groove cuts further into the land.
const DEEP: f64 = 1.2;
/// So much black water lies between a cliff and the ice.
const GAP: f64 = 0.8;

/// From the middle of a plate to the next one: as wide as those of the sea.
const PLATE: f64 = 3.9;
/// No plate shows closer to a drill, spires, a wire or the shore.
const ROOM: f64 = 2.6;
/// Parts of the bare tiles: with clear ice, with a crevasse. Most of the land stays empty.
const FIELDS: f64 = 1. / 4.;
const CRACKS: f64 = 1. / 25.;
/// Two crevasses are never closer.
const APART: f64 = 52.;
/// Plates in a field of clear ice. The sky has the same colour: a larger field would look like a hole in the planet.
const SMALL: usize = 6;
const LARGE: usize = 14;

const NEAR: Top =
    Top { number: 0, joints: Joints::None, paving: false, only: Only::Near, shut: false, mid: None };

/// All ground above the water. Plates and crevasses keep away from the tiles that a wire crosses.
pub fn land(world: &World, maker: &mut Maker) {
    for tile in world.tiles.iter().filter(|t| !wet(world, t.id)) {
        // A hair wider than the tile, so that no gap can open above the cliffs.
        let ground: Vec<Point3> = inset(&tile.outline, -0.02).iter().map(|p| at(tile, *p, 0.)).collect();
        maker.on(tile).face(&ground, Stuff::Ice, Top { mid: Some([0.; 3]), ..Top::default() });
        for (k, &other) in tile.beside.iter().enumerate() {
            if wet(world, other) {
                cliff(maker, tile, k);
            }
        }
    }
    coasts(world, maker);
    let mut bare = Bare { world, used: Vec::new() };
    bare.fields(maker);
    bare.crevasses(maker);
}

fn wet(world: &World, id: usize) -> bool {
    world.sites[id].kind == Kind::Sea
}

/// A point of the ground at another height, straight towards the middle of the planet or away from it: there the walls
/// of two tiles meet at every height.
pub(super) fn at(tile: &Tile, [x, y]: Point2, z: f64) -> Point3 {
    let k = 1. + z / tile.ground.radius;
    [x * k, y * k, z]
}

fn one_of(chance: &mut Random, list: &[f64]) -> f64 {
    list[(chance.draw() * list.len() as f64) as usize]
}

/// The side from corner k to the next.
fn side(tile: &Tile, k: usize) -> (Point2, Point2) {
    (tile.outline[k], tile.outline[(k + 1) % tile.outline.len()])
}

/// How far a side with this direction, land to its left, looks to the right of the viewer, who always looks north.
fn right([x, y]: Point2) -> f64 {
    y * 3_f64.sqrt() / 2. - x * 0.5
}

/// The plan of a shore, along it and inwards: pipes of uneven width with grooves between them, and a pipe at each end,
/// which closes the corners. A front in the light gets narrow dark grooves, one in the shade wide ones with a side
/// towards the light, and one that faces the viewer shows both: so black and blue alternate on every shore.
fn organ(length: f64, right: f64, chance: &mut Random) -> Vec<Point2> {
    let (lit, facing, steep) = (right > 0.3, right.abs() <= 0.3, right.abs() > 0.75);
    let tip = match (facing, lit, steep) {
        (true, ..) => 0.6,
        (_, true, true) => 0.85,
        (_, true, false) => 0.5,
        (_, false, true) => 0.15,
        (_, false, false) => 0.35,
    };
    let n = ((length - 1.) / if steep { 3.6 } else { 2.7 }).round().max(2.) as usize;
    let widths = if lit { [1.3, 1.7, 1.7, 2.1] } else { [0.9, 1.3, 1.3, 1.7] };
    let gaps = match (facing, lit) {
        (true, _) => [1.5, 1.7, 2.1],
        (_, true) => [0.9, 1.1, 1.3],
        _ => [1.3, 1.3, 1.7],
    };
    let pipes: Vec<f64> =
        (0..=n).map(|i| one_of(chance, &widths) * if i % n == 0 { 0.8 } else { 1. }).collect();
    let grooves: Vec<f64> = (0..n).map(|_| one_of(chance, &gaps)).collect();
    let fit = length / pipes.iter().chain(&grooves).sum::<f64>();
    let (mut out, mut u) = (vec![[0., 0.]], 0.);
    for (i, pipe) in pipes.iter().enumerate() {
        u += pipe * fit;
        out.push([u, 0.]);
        if let Some(groove) = grooves.get(i).map(|g| g * fit) {
            out.push([u + groove * tip, (groove * 0.85).min(1.1)]);
            u += groove;
            out.push([u, 0.]);
        }
    }
    out
}

/// The cliff below side k of a tile, with water in its grooves and before its foot. The pipes end at different heights;
/// what is below them lies in the dark.
fn cliff(maker: &mut Maker, tile: &Tile, k: usize) {
    let l = (k + 1) % tile.outline.len();
    let (a, b) = side(tile, k);
    let long = length(sub(b, a));
    let d = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
    let before = |p: Point2, far: f64| [p[0] + d[1] * far, p[1] - d[0] * far];
    let mut chance = Random((tile.id * 16 + k * 2 + 1) as u32);
    let way: Vec<Point2> = organ(long, right(d), &mut chance)
        .iter()
        .map(|[u, v]| [a[0] + d[0] * u - d[1] * v, a[1] + d[1] * u + d[0] * v])
        .collect();
    let mut wall = |p, q, high, stuff| {
        maker.face(
            &[at(tile, p, FOOT), at(tile, q, FOOT), at(tile, q, high), at(tile, p, high)],
            stuff,
            NEAR,
        );
    };
    for pair in way.windows(2) {
        // Every wall goes all the way down, or cracks would open between pipes of different length.
        wall(pair[0], pair[1], -0.003, Stuff::Cliff);
        let end = one_of(&mut chance, &[0., 0., 0.45, 0.9]);
        if end > 0. {
            wall(before(pair[0], 0.03), before(pair[1], 0.03), SEA + end, Stuff::LandDark);
        }
    }
    let (inner, outer) = (inset(&tile.outline, DEEP), inset(&tile.outline, -GAP));
    let rim = inset(&tile.outline, -0.1);
    // Not higher than the sea: what floats is drawn over the foot of a wall.
    let grooves = [rim[k], rim[l], inner[l], inner[k]].map(|p| at(tile, p, SEA));
    maker.face(&grooves, Stuff::Deep, NEAR);
    let water = [outer[k], outer[l], b, a].map(|p| at(tile, p, SEA + 0.05));
    maker.face(&water, Stuff::Deep, Top::default());
    // A pale water line, or black walls would run on into black water.
    let edge = [a, b].map(|p| {
        let [x, y] = before(p, 0.15);
        [x, y, SEA + 0.1]
    });
    let wall = Some([d[1], -d[0], 0.]);
    let look = Stroke { colour: Colour::Glacier, only: Only::Near, wall, hide: 1.4, ..Stroke::default() };
    maker.line(&edge.map(|[x, y, z]| at(tile, [x, y], z)), look);
}

/// One side of a coast that is seen from far away.
struct Shore<'a> {
    tile: &'a Tile,
    k: usize,
    long: f64,
    right: f64,
    pipes: usize,
}

/// The cliffs from far away: upright pipes, black and blue in turn all along a coast. The blue ones are wider, for the
/// black ones melt into the sea, and widest where the coast looks to the right.
fn coasts(world: &World, maker: &mut Maker) {
    // Land lies to the left of a shore, so in the corner where it ends the next one starts.
    let corner = |tile: &Tile, k: usize| tile.corners[k % tile.corners.len()].map(f64::to_bits);
    let mut starts = Vec::new();
    for tile in world.tiles.iter().filter(|t| !wet(world, t.id)) {
        let shores = (0..tile.beside.len()).filter(|k| wet(world, tile.beside[*k]));
        starts.extend(shores.map(|k| (tile, k)));
    }
    let mut next: HashMap<_, _> = starts.iter().map(|(tile, k)| (corner(tile, *k), (*tile, *k))).collect();
    for (tile, k) in starts {
        let mut coast = Vec::new();
        let mut from = corner(tile, k);
        while let Some((tile, k)) = next.remove(&from) {
            from = corner(tile, k + 1);
            coast.push(shore(tile, k));
        }
        // An even number closes the ring.
        if coast.iter().map(|s| s.pipes).sum::<usize>() % 2 == 1 {
            let wide = |s: &Shore| s.long / s.pipes as f64;
            let widest = coast.iter_mut().reduce(|x, s| if wide(s) > wide(x) { s } else { x });
            widest.expect("a coast has a side").pipes += 1;
        }
        let mut dark = true;
        for shore in &coast {
            pipes(maker, shore, &mut dark);
        }
    }
}

fn shore(tile: &Tile, k: usize) -> Shore<'_> {
    let (a, b) = side(tile, k);
    let long = length(sub(b, a));
    let d = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
    let east = d[0] * 3_f64.sqrt() / 2. + d[1] * 0.5;
    let pipes = (long * east.abs().max(0.5) / 2.5).round().max(1.) as usize;
    Shore { tile, k, long, right: right(d), pipes }
}

fn pipes(maker: &mut Maker, shore: &Shore, dark: &mut bool) {
    let Shore { tile, k, right, .. } = *shore;
    let (a, b) = side(tile, k);
    let mut chance = Random((tile.id * 16 + k * 2) as u32);
    let mut pipe = || {
        let more = if *dark { -1. } else { 1. };
        let wide = (1. + more * (0.22 + 0.25 * right)) * (0.85 + chance.draw() * 0.3);
        let stuff = if *dark { Stuff::LandDark } else { Stuff::LandLit };
        *dark = !*dark;
        (wide, stuff)
    };
    let pipes: Vec<(f64, Stuff)> = (0..shore.pipes).map(|_| pipe()).collect();
    let all: f64 = pipes.iter().map(|p| p.0).sum();
    let mut u = 0.;
    maker.on(tile);
    for (wide, stuff) in pipes {
        let p = lerp(a, b, u);
        u += wide / all;
        let q = if u > 0.9999 { b } else { lerp(a, b, u) };
        let wall = [at(tile, p, FOOT), at(tile, q, FOOT), at(tile, q, -0.003), at(tile, p, -0.003)];
        maker.face(&wall, stuff, Top { only: Only::Far, ..Top::default() });
    }
}

/// The tile under a direction, found from one that is not far.
pub(super) fn under<'a>(tiles: &'a [Tile], u: Point3, mut near: &'a Tile) -> &'a Tile {
    loop {
        let tile = tile_at(tiles, u, Some(near));
        if tile.id == near.id {
            return tile;
        }
        near = tile;
    }
}

/// How bare the wind keeps the ground in a direction, 0 to 1.
fn wind(u: Point3, radius: f64) -> f64 {
    noise3(mul(u, radius / 15.), 5) * 0.8 + noise3(mul(u, radius / 4.), 9) * 0.2
}

/// A plate of a honeycomb, known by its two steps from the middle one.
#[derive(Clone)]
struct Plate {
    step: [i32; 2],
    up: Point3,
    corners: [Point3; 6],
}

const BESIDE: [[i32; 2]; 6] = [[1, 0], [0, 1], [-1, 1], [-1, 0], [0, -1], [1, -1]];

/// Around a point of a tile, its walls parallel to those of the tile.
struct Honeycomb {
    ground: Ground,
    mid: Point2,
    ways: [Point2; 2],
    rim: [Point2; 6],
}

impl Honeycomb {
    fn new(tile: &Tile, mid: Point2) -> Self {
        let (a, b) = side(tile, 0);
        let turn = atan2(a[1] + b[1], a[0] + b[0]);
        let way = |sixths: f64, r: f64| {
            let angle = turn + sixths * FRAC_PI_3;
            [r * cos(angle), r * sin(angle)]
        };
        let rim = std::array::from_fn(|k| way(k as f64 + 0.5, PLATE / 3_f64.sqrt()));
        Self { ground: tile.ground, mid, ways: [way(0., PLATE), way(1., PLATE)], rim }
    }

    fn plate(&self, step: [i32; 2]) -> Plate {
        let [i, j] = step.map(f64::from);
        let [a, b] = self.ways;
        let m = [0, 1].map(|k| self.mid[k] + a[k] * i + b[k] * j);
        let corners = self.rim.map(|c| self.ground.lift([m[0] + c[0], m[1] + c[1]]));
        Plate { step, up: self.ground.lift(m), corners }
    }
}

fn around([i, j]: [i32; 2]) -> [[i32; 2]; 6] {
    BESIDE.map(|[a, b]| [i + a, j + b])
}

/// Bare land, and the directions where something lies already.
struct Bare<'a> {
    world: &'a World,
    used: Vec<Point3>,
}

impl<'a> Bare<'a> {
    /// Land with nothing on it, not even the light of an owner.
    fn open(&self, id: usize) -> bool {
        let site = &self.world.sites[id];
        site.kind == Kind::Empty && site.gates.is_empty()
    }

    fn tiles(&self) -> Vec<&'a Tile> {
        self.world.tiles.iter().filter(|t| self.open(t.id)).collect()
    }

    fn away(&self, u: Point3, far: f64) -> bool {
        let limit = cos(far / self.world.radius);
        self.used.iter().all(|v| dot(u, *v) < limit)
    }

    /// The distance of a direction from everything that is not bare land, 0 to 9.
    fn room(&self, u: Point3, near: &Tile) -> f64 {
        let tile = under(&self.world.tiles, u, near);
        if !self.open(tile.id) {
            return 0.;
        }
        let p = tile.ground.flatten(u);
        let closed = sides(&tile.outline).zip(&tile.beside).filter(|(_, k)| !self.open(**k));
        let far = |((a, b), _): ((Point2, Point2), _)| {
            let (d, e, long) = (sub(b, a), sub(p, a), length(sub(b, a)));
            let s = ((e[0] * d[0] + e[1] * d[1]) / (long * long)).clamp(0., 1.);
            length(sub(lerp(a, b, s), p))
        };
        closed.map(far).fold(9., f64::min)
    }

    /// How much the wind took away; nothing where a plate has no room.
    fn swept(&self, u: Point3, near: &Tile) -> f64 {
        let room = self.room(u, near);
        if room < ROOM {
            return 0.;
        }
        wind(u, self.world.radius) - 0.6 * (1. - (room - 2.) / 4.).max(0.)
    }

    fn lay(&self, maker: &mut Maker, plate: &Plate, tile: &Tile, stuff: Stuff) {
        let tiles = &self.world.tiles;
        let top = Top { number: maker.number(), joints: Joints::Inner, ..NEAR };
        for (on, piece) in split(tiles, &plate.corners, Some(under(tiles, plate.up, tile))) {
            let points: Vec<Point3> = piece.iter().map(|p| at(on, *p, 0.03)).collect();
            maker.on(on).face(&points, stuff, top);
        }
    }

    /// The wind sweeps fields of clear ice: from the windiest places outwards, plate after plate, until enough tiles
    /// have some. Never a plate or two alone.
    fn fields(&mut self, maker: &mut Maker) {
        let spots = [[0., 0.], [5., 0.], [2.5, 4.3], [-2.5, 4.3], [-5., 0.], [-2.5, -4.3], [2.5, -4.3]];
        let bare = self.tiles();
        let windiest = |tile: &&'a Tile| {
            let all = spots.map(|p| (self.swept(tile.ground.lift(p), tile), p));
            let (v, p) = all.into_iter().reduce(|a, b| if b.0 > a.0 { b } else { a }).expect("seven spots");
            (*tile, p, v)
        };
        let mut places: Vec<(&Tile, Point2, f64)> = bare.iter().map(windiest).collect();
        places.sort_by(|a, b| b.2.total_cmp(&a.2));
        let mut icy = vec![false; self.world.tiles.len()];
        for (tile, mid, _) in places {
            if icy.iter().filter(|icy| **icy).count() as f64 >= bare.len() as f64 * FIELDS {
                break;
            }
            if self.away(tile.ground.lift(mid), 16.) {
                self.field(maker, tile, &Honeycomb::new(tile, mid), &mut icy);
            }
        }
    }

    fn field(&mut self, maker: &mut Maker, tile: &Tile, net: &Honeycomb, icy: &mut [bool]) {
        let size = SMALL + (hash([tile.id as i32, 11]) * (LARGE - SMALL + 1) as f64) as usize;
        let start = net.plate([0, 0]);
        let swept = |step| {
            let plate = net.plate(step);
            (self.swept(plate.up, tile), plate)
        };
        let mut rim: Vec<(f64, Plate)> = around(start.step).map(swept).to_vec();
        let mut field = vec![start];
        let beside =
            |field: &[Plate], q: &Plate| field.iter().filter(|p| around(q.step).contains(&p.step)).count();
        while field.len() < size {
            let (mut next, mut best) = (None, 0.5);
            for (i, (swept, plate)) in rim.iter().enumerate() {
                let n = beside(&field, plate);
                let v = swept + 0.07 * n as f64;
                if *swept > 0.4 && v > best && (n > 1 || field.len() < 2) {
                    (next, best) = (Some(i), v);
                }
            }
            let Some(next) = next else { break };
            let (_, plate) = rim.remove(next);
            for step in around(plate.step) {
                if field.iter().chain(rim.iter().map(|r| &r.1)).all(|p| p.step != step) {
                    rim.push(swept(step));
                }
            }
            field.push(plate);
        }
        if field.len() < SMALL {
            return;
        }
        for plate in &field {
            self.used.push(plate.up);
            icy[under(&self.world.tiles, plate.up, tile).id] = true;
            self.lay(maker, plate, tile, Stuff::Clear);
        }
        // On one side the joints go on for one plate, so that the ice does not stop like a carpet.
        let order = |plate: &Plate| hash([tile.id as i32, plate.step[0], plate.step[1]]);
        let last =
            rim.iter().map(|r| &r.1).filter(|p| self.room(p.up, tile) > ROOM && beside(&field, p) == 2);
        if let Some(plate) = last.min_by(|a, b| order(a).total_cmp(&order(b))) {
            self.lay(maker, plate, tile, Stuff::LandCrust);
        }
    }

    /// Here and there the ice is torn, never at two places close together.
    fn crevasses(&mut self, maker: &mut Maker) {
        let mut order = self.tiles();
        let many = CRACKS * order.len() as f64;
        order.sort_by(|a, b| hash([a.id as i32, 22]).total_cmp(&hash([b.id as i32, 22])));
        let limit = cos(APART / self.world.radius);
        let mut torn: Vec<&Tile> = Vec::new();
        for tile in order {
            let alone = torn.iter().all(|t| dot(t.ground.up, tile.ground.up) < limit);
            if (torn.len() as f64) < many && alone && self.crevasse(maker, tile) {
                torn.push(tile);
            }
        }
    }

    /// A crooked line in the pale tone of the ice, as a dark one would look like a dead wire. It runs along joints, away
    /// from the viewer. Says whether it found room.
    fn crevasse(&mut self, maker: &mut Maker, tile: &Tile) -> bool {
        let mut chance = Random((tile.id * 37) as u32);
        let steps = 6 + (chance.draw() * 2.) as usize;
        // Two thirds of a half turn is north; aslant it shows best.
        let aslant = 0.2 + chance.draw() * 0.18;
        let ahead = PI * (2. / 3. + if chance.draw() < 0.5 { aslant } else { -aslant });
        let near = |angle: &f64| cos(angle - ahead);
        let mut joints: Vec<f64> =
            sides(&tile.outline).map(|(p, q)| atan2(q[1] - p[1], q[0] - p[0])).collect();
        joints.sort_by(|a, b| near(b).total_cmp(&near(a)));
        let mut angle = joints[0];
        let mut turn = if sin(joints[1] - angle) > 0. { 1 } else { -1 };
        let (mut drift, mut p) = (0, [-7. * cos(ahead), -7. * sin(ahead)]);
        let mut way = Vec::new();
        for n in 0..=steps {
            let u = tile.ground.lift(p);
            let long = one_of(&mut chance, &[1.9, 2.4, 3.4]);
            if self.room(u, tile) > 3. && self.quiet(under(&self.world.tiles, u, tile)) && self.away(u, 9.) {
                way.push(u);
            } else if !way.is_empty() {
                break;
            }
            p = [p[0] + long * cos(angle), p[1] + long * sin(angle)];
            // Now and then twice to one side, the next time to the other.
            if chance.draw() < 0.3 && n > 1 && n + 2 < steps && drift != turn {
                drift += turn;
            } else {
                turn = -turn;
            }
            angle += f64::from(turn) * FRAC_PI_3;
        }
        if way.len() < 6 {
            return false;
        }
        // Seen almost edge-on it is left out, and from far away, where the borders of the tiles look the same.
        let wall = Some([0., 0., 1.]);
        let look = Stroke { colour: Colour::Glacier, only: Only::Near, wall, ..Stroke::default() };
        for pair in way.windows(2) {
            for (on, ends) in self.cut(pair[0], pair[1], tile) {
                maker.on(on).line(&ends.map(|u| at(on, on.ground.flatten(u), 0.05)), look);
            }
        }
        self.used.extend(way);
        true
    }

    /// Not beside a base or a drill.
    fn quiet(&self, tile: &Tile) -> bool {
        tile.beside.iter().all(|k| !matches!(self.world.sites[*k].kind, Kind::Base | Kind::Drill))
    }

    /// A line between two directions, cut where it crosses from one tile to the next.
    fn cut(&self, u: Point3, v: Point3, near: &Tile) -> Vec<(&'a Tile, [Point3; 2])> {
        let a = under(&self.world.tiles, lerp(u, v, 0.02), &self.world.tiles[near.id]);
        let b = under(&self.world.tiles, lerp(v, u, 0.02), a);
        if a.id == b.id {
            return vec![(a, [u, v])];
        }
        let d = sub(a.ground.up, b.ground.up);
        let s = dot(u, d);
        let q = unit(lerp(u, v, s / (s - dot(v, d))));
        vec![(a, [u, q]), (b, [q, v])]
    }
}
