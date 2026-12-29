//! Bare needles in bundles on blue rock.

use std::collections::HashMap;
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_3};

use super::chance::hash;
use super::materials::Stuff;
use super::mesh::{Maker, Stroke, Top};
use super::sphere::{
    Point2, Point3, Tile, add, area, atan2, cells, clip, cross, dot, length, lerp, mul, sub, within,
};
use super::world::{Kind, World};
use crate::{Colour, Home, Only};

/// Cells of the floor from the middle of one tile to the next: they are 3.3 units wide.
const STEPS: usize = 6;
/// So much snow stays between the floor and a cliff; towards other land a cell may stick out by a hair.
const SHORE: f64 = 0.7;
const SLACK: f64 = -0.1;
/// The same from far away, where a rim of cells would tremble while the planet turns.
const RIM: f64 = 1.8;
const FLOOR: f64 = 0.02;

const COS30: f64 = 0.866_025_403_784_438_6;
/// From the middle of a tile of the kit to a corner.
const TILE: f64 = 11.28;
/// One pixel of the kit's main picture: sideways, and as a height.
const PX: f64 = 0.375;
const PZ: f64 = PX / 0.8165;
/// What that picture shows of a length on the ground towards the viewer, and of a height.
const FLAT: f64 = 0.57735;
const STEEP: f64 = PX / PZ;

/// A needle of a bundle in pixels: right, down, height, and how far its foot stands to the left of its point. The leader
/// is measured from the middle of the tile, the others from the leader, always the right one before the left one, or
/// the blue side of the left one would cover the black side of the right one.
type Spot = (f64, f64, f64, f64);
const BUNDLES: [&[Spot]; 9] = [
    &[(9., -7., 19., 0.), (-3., -1., 15., 0.), (-6., 0., 11., 0.), (3., 3., 8., 0.)],
    &[(-15., -7., 15., 0.), (3., 1., 11., 2.), (-3., -1., 8., 0.)],
    &[(18., 4., 14., 2.), (-3., -1., 11., 0.), (3., 1., 7., 0.)],
    &[(-3., 1., 13., 0.), (-6., 0., 9., 0.)],
    &[(3., 9., 12., 0.), (-3., -1., 9., 0.), (3., 1., 7., 0.)],
    &[(-12., 8., 12., 0.), (3., 1., 8., 0.)],
    &[(0., -14., 9., 0.)],
    &[(21., -7., 9., 0.)],
    &[(-21., -1., 9., 0.)],
];
/// Where a bundle may go if its own place is no good, in the same pixels, the nearest first.
const ASIDE: [Point2; 19] = [
    [0., 0.],
    [3., 0.],
    [-3., 0.],
    [0., 2.],
    [0., -2.],
    [5., 1.],
    [-5., 1.],
    [5., -1.],
    [-5., -1.],
    [7., 0.],
    [-7., 0.],
    [2., 4.],
    [-2., 4.],
    [2., -4.],
    [-2., -4.],
    [4., 5.],
    [-4., 5.],
    [4., -5.],
    [-4., -5.],
];
/// Needles of two bundles that are closer than so many pixels touch each other.
const TOUCH: f64 = 6.5;
/// So many pixels a point gets wider with every pixel down.
const BLUNT: f64 = 0.6;
/// A shadow falls so many pixels to the left and up for each pixel of height.
const SHADE: Point2 = [0.69, 0.44];

/// All spires of a planet, one wood after the other.
pub fn spires(world: &World, maker: &mut Maker) {
    for ids in woods(world) {
        maker.keep(&key(world, &ids), |maker| build(world, &ids, maker));
    }
}

fn is_wood(world: &World, id: usize) -> bool {
    world.sites[id].kind == Kind::Spires
}

/// Zones that touch are one wood, whoever owns them.
fn woods(world: &World) -> Vec<Vec<usize>> {
    let mut seen = vec![false; world.zones.len()];
    let mut out = Vec::new();
    for first in 0..world.zones.len() {
        if world.zones[first].kind != Kind::Spires || seen[first] {
            continue;
        }
        seen[first] = true;
        let mut ids = world.zones[first].tiles.clone();
        let mut next = 0;
        while next < ids.len() {
            for &k in world.tiles[ids[next]].beside.iter().filter(|k| is_wood(world, **k)) {
                let zone = world.sites[k].zone.filter(|zone| !seen[*zone]);
                if let Some(zone) = zone {
                    seen[zone] = true;
                    ids.extend(&world.zones[zone].tiles);
                }
            }
            next += 1;
        }
        out.push(ids);
    }
    out
}

/// Names all that [`build`] looks at: the tiles, and which of those around are a base or water.
fn key(world: &World, ids: &[usize]) -> String {
    let beside = ids.iter().flat_map(|id| &world.tiles[*id].beside);
    let around: Vec<_> = beside
        .filter(|k| matches!(world.sites[**k].kind, Kind::Sea | Kind::Base))
        .map(|k| (k, world.sites[*k].kind))
        .collect();
    format!("spires {} {ids:?} {around:?}", world.n)
}

fn build(world: &World, ids: &[usize], maker: &mut Maker) {
    if world.home != Home::Ice {
        return super::homes::wood(world, ids, maker);
    }
    let place: HashMap<usize, usize> = ids.iter().enumerate().map(|(i, id)| (*id, i)).collect();
    let mut plots: Vec<Plot> = ids.iter().map(|id| Plot::new(world, *id, &place)).collect();
    let number = maker.number();
    for plot in &plots {
        plot.far_floor(number, maker);
    }
    for dot in Paving::new(world, ids).dots.iter().filter(|dot| dot.corners.len() > 4) {
        for id in &dot.on {
            plots[place[id]].near_floor(dot, number, maker);
        }
    }
    plant(&mut plots);
    for (i, plot) in plots.iter().enumerate() {
        let mut crowd: Vec<Shown> = plot.needles.iter().map(|needle| needle.shown).collect();
        crowd.extend(around(&plots, i));
        maker.on(plot.tile);
        for (needle, tip) in plot.needles.iter().zip(judge(&crowd, plot.needles.len())) {
            if tip != Tip::Hidden && !pole(&plots, plot, needle) {
                let number = u16::from(to_snow(&plots, plot, needle.at)) | needle.seat << 8;
                draw(needle, tip == Tip::White, number, maker);
            }
        }
    }
}

/// x and y in the frame of a tile.
fn compass(east: f64, north: f64) -> Point2 {
    [east * COS30 - north * 0.5, east * 0.5 + north * COS30]
}

/// Pixels of the main picture as a place on the ground.
fn plan([right, down]: Point2) -> Point2 {
    compass(right * PX, -down * PX / FLAT)
}

/// The way back.
fn chart([x, y]: Point2) -> Point2 {
    [(x * COS30 + y * 0.5) / PX, (x * 0.5 - y * COS30) * FLAT / PX]
}

/// Where a viewer south of a tile sees a point in space, in pixels from the middle of the tile: right and down.
fn seen(tile: &Tile, p: Point3) -> Point2 {
    let ground = &tile.ground;
    let q = sub(p, mul(ground.up, ground.radius));
    let up = dot(q, ground.north) * FLAT + dot(q, ground.up) * STEEP;
    [dot(q, ground.east) / PX, -up / PX]
}

/// Upwards from half, as the original rounds.
fn round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// A border of a tile of spires.
struct Side {
    kind: Kind,
    /// The tile behind it, if that belongs to the wood: its place in the list.
    next: Option<usize>,
    /// The way in, and how far the middle of the tile lies inside.
    inward: Point2,
    depth: f64,
}

impl Side {
    fn inside(&self, p: Point2) -> f64 {
        self.inward[0] * p[0] + self.inward[1] * p[1] + self.depth
    }
}

/// A needle as a viewer in the south of a tile sees it, in pixels from the middle of that tile.
#[derive(Clone, Copy)]
struct Shown {
    right: f64,
    down: f64,
    /// Its own height, and what is seen of it.
    tall: f64,
    high: f64,
}

struct Needle {
    at: Point2,
    shown: Shown,
    lean: f64,
    /// Its place beside the leader of the bundle, in steps of 3 pixels, as one number.
    seat: u16,
    foot: Point3,
    end: Point3,
}

/// A tile of a wood.
struct Plot<'a> {
    tile: &'a Tile,
    sides: Vec<Side>,
    /// The middles of the floor's cells, and whether the floor is there. Only for a tile at the edge of the wood.
    cells: Vec<(Point2, bool)>,
    needles: Vec<Needle>,
}

impl<'a> Plot<'a> {
    fn new(world: &'a World, id: usize, place: &HashMap<usize, usize>) -> Self {
        let tile = &world.tiles[id];
        let side = |(i, k): (usize, &usize)| {
            let (a, b) = (tile.outline[i], tile.outline[(i + 1) % tile.outline.len()]);
            let [u, v] = sub(b, a);
            let l = (u * u + v * v).sqrt();
            let inward = [-v / l, u / l];
            let depth = -inward[0] * a[0] - inward[1] * a[1];
            Side { kind: world.sites[*k].kind, next: place.get(k).copied(), inward, depth }
        };
        let sides = tile.beside.iter().enumerate().map(side).collect();
        Self { tile, sides, cells: Vec::new(), needles: Vec::new() }
    }

    fn ends(&self) -> impl Iterator<Item = &Side> {
        self.sides.iter().filter(|side| side.next.is_none())
    }

    fn at_edge(&self) -> bool {
        self.ends().next().is_some()
    }

    /// From far away the floor fills the tile but for a straight rim above the cliffs. A line on the rim keeps it closed
    /// where it is seen flat, close up as well, or the snow there would be a row of white crumbs.
    fn far_floor(&self, number: u16, maker: &mut Maker) {
        maker.on(self.tile);
        let mut floor = self.tile.wide.clone();
        for (i, side) in self.sides.iter().enumerate().filter(|(_, side)| side.kind == Kind::Sea) {
            let ends = [i, (i + 1) % self.sides.len()].map(|k| self.tile.outline[k]);
            let [a, b] = ends.map(|p| add(p, mul(side.inward, RIM)));
            floor = clip(&floor, a, b);
            let edge = ends.map(|p| {
                let [x, y] = add(p, mul(side.inward, 0.25));
                [x, y, 0.05]
            });
            let line = Stroke { colour: Colour::Snow, whole: true, ..Stroke::default() };
            maker.line(&edge, Stroke { only: Only::Far, wall: Some([0., 0., 1.]), hide: 0.6, ..line });
            maker.line(&edge, Stroke { only: Only::Near, hide: 1.2, ..line });
        }
        let only = if self.at_edge() { Only::Far } else { Only::Both };
        lay(&floor, only, number, maker);
    }

    /// One cell of the floor close up, where the wood ends.
    fn near_floor(&mut self, dot: &Dot, number: u16, maker: &mut Maker) {
        if !self.at_edge() {
            return;
        }
        let mid = self.tile.ground.flatten(dot.up);
        self.cells.push((mid, dot.floor));
        if !dot.floor {
            return;
        }
        let corner = |u: &Point3| {
            let p = self.tile.ground.flatten(*u);
            (atan2(p[1] - mid[1], p[0] - mid[0]), p)
        };
        let mut corners: Vec<(f64, Point2)> = dot.corners.iter().map(corner).collect();
        corners.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut cell: Vec<Point2> = corners.into_iter().map(|corner| corner.1).collect();
        if dot.on.len() > 1 {
            cell = within(&cell, &self.tile.wide);
        }
        if cell.len() > 2 && area(&cell) > 0.01 {
            lay(&cell, Only::Near, number, maker.on(self.tile));
        }
    }

    /// Whether the floor lies a step to the left and a step to the right of a place.
    fn has_floor(&self, p: Point2) -> bool {
        let step = compass(0.8, 0.);
        let under = |p: Point2| {
            let far = |cell: &(Point2, bool)| {
                let [u, v] = sub(p, cell.0);
                u * u + v * v
            };
            self.cells.iter().min_by(|a, b| far(a).total_cmp(&far(b))).is_some_and(|cell| cell.1)
        };
        under(sub(p, step)) && under(add(p, step))
    }

    /// Whether a needle may stand at a place, d from everything that is no wood.
    fn good(&self, p: Point2, d: f64) -> bool {
        let shore = |side: &Side| side.inside(p) - if side.kind == Kind::Sea { 0.4 } else { 0. };
        let room = self.ends().map(shore).fold(99., f64::min);
        room > 4.5 || room > d && self.has_floor(p)
    }

    /// The place for one in the kit's tile, turned by some sixths: it keeps its share of the way to the next two corners.
    /// None where a pentagon lacks the side.
    fn place(&self, [right, down]: Point2, turn: usize) -> Option<Point2> {
        let outline = &self.tile.outline;
        let [x, y] = plan([right, down]);
        let angle = (atan2(y, x) / FRAC_PI_3 + 6.) % 6.;
        let rest = (angle - angle.floor()) * FRAC_PI_3;
        let side = Some((angle as usize + turn) % 6).filter(|side| *side < outline.len())?;
        let east = (0..outline.len()).reduce(|a, b| if outline[b][0] > outline[a][0] { b } else { a })?;
        let [p, q] = [0, 1].map(|k| outline[(east + side + k) % outline.len()]);
        let r = length([x, y]) / TILE / COS30;
        Some(add(mul(p, r * sine(FRAC_PI_3 - rest)), mul(q, r * sine(rest))))
    }

    /// Sets the giant, or all the other bundles around those that stand already.
    fn grow(&mut self, giant: bool, turn: usize, others: &[Shown]) {
        let bundles = BUNDLES.iter().enumerate().filter(|(b, _)| (*b == 0) == giant);
        for (b, bundle) in bundles {
            if let Some(at) = self.place([bundle[0].0, bundle[0].1], turn) {
                let left = hash([self.tile.id as i32, b as i32, 3]) >= 0.5;
                let best = self.bundle(bundle, at, if left { -1. } else { 1. }, others);
                self.needles.extend(best);
            }
        }
    }

    /// The best of the places around `at`; nothing if a bundle would do more harm than good.
    fn bundle(&self, spots: &[Spot], at: Point2, turned: f64, others: &[Shown]) -> Vec<Needle> {
        let [right, down] = chart(at);
        let own = self.needles.iter().map(|needle| needle.shown);
        let near: Vec<Shown> = own
            .chain(others.iter().copied())
            .filter(|o| (o.right - right).abs() < 20. && (o.down - down).abs() < 30.)
            .collect();
        let (mut least, mut best) = (spots[0].2 * 1.6 + 8., Vec::new());
        for aside in ASIDE {
            let mut bad = (aside[0] * aside[0] + aside[1] * aside[1] / FLAT / FLAT).sqrt() * 0.6;
            if bad >= least {
                break;
            }
            let from = add(at, plan(aside));
            if !self.good(from, 1.4) {
                continue;
            }
            let mut some = Vec::new();
            for (e, &(right, down, height, lean)) in spots.iter().enumerate() {
                if bad >= least {
                    break;
                }
                let (first, step) = (e == 0, [right * turned, down * turned]);
                let p = if first { from } else { add(from, plan(step)) };
                // Beside a base the wood is low, and it ends before its foot.
                let bases = self.ends().filter(|side| side.kind == Kind::Base);
                let base = bases.map(|side| side.inside(p)).fold(99., f64::min);
                let tall = round(height * (0.4 + 0.05 * base).min(1.));
                if base < 3.5 || tall < 5. || !first && !self.good(p, 1.) {
                    bad += if first { 99. } else { 2. };
                    continue;
                }
                let [right, down] = chart(p);
                let shown = Shown { right, down, tall, high: tall };
                bad += clash(shown, &near);
                let seat = if first { 17. } else { step[0] / 3. + 2. + 5. * (step[1] + 3.) };
                some.push(Needle {
                    at: p,
                    shown,
                    lean: if base > 9. { lean } else { 0. },
                    seat: seat as u16,
                    foot: self.tile.ground.at([p[0], p[1], 0.]),
                    end: self.tile.ground.at([p[0], p[1], tall * PZ]),
                });
            }
            if bad < least {
                (least, best) = (bad, some);
            }
        }
        best
    }
}

fn lay(outline: &[Point2], only: Only, number: u16, maker: &mut Maker) {
    let points: Vec<Point3> = outline.iter().map(|[x, y]| [*x, *y, FLOOR]).collect();
    maker.face(&points, Stuff::Bare, Top { number, only, ..Top::default() });
}

/// Of 0 to a sixth of a turn, as a series: that of the standard library differs from system to system.
fn sine(a: f64) -> f64 {
    (1..10).rev().fold(1., |sum, k| 1. - a * a / f64::from(2 * k * (2 * k + 1)) * sum) * a
}

/// A cell of the floor.
struct Dot {
    /// On the flat triangle between three tiles, and as a direction.
    flat: Point3,
    up: Point3,
    corners: Vec<Point3>,
    /// The tiles of the wood under it.
    on: Vec<usize>,
    /// Whether it lies wholly on the wood.
    floor: bool,
}

/// The cells of a sphere eight tiles finer, only around a wood: that takes a fifth of the time of a whole one.
struct Paving<'a> {
    world: &'a World,
    dots: Vec<Dot>,
    middles: HashMap<usize, usize>,
    rows: HashMap<(usize, usize), [usize; STEPS + 1]>,
    /// The middles of the twenty faces from which the sphere was blown up.
    solid: Vec<Point3>,
}

impl<'a> Paving<'a> {
    fn new(world: &'a World, ids: &[usize]) -> Self {
        let solid = cells(1).into_iter().flat_map(|cell| cell.corners).collect();
        let (dots, middles, rows) = (Vec::new(), HashMap::new(), HashMap::new());
        let mut paving = Self { world, dots, middles, rows, solid };
        let mut done = std::collections::HashSet::new();
        for &a in ids {
            let beside = &world.tiles[a].beside;
            for (k, &b) in beside.iter().enumerate() {
                let c = beside[(k + 1) % beside.len()];
                let mut three = [a, b, c];
                three.sort_unstable();
                if done.insert(three) {
                    paving.triangle([a, b, c]);
                }
            }
        }
        paving
    }

    fn dot(&mut self, flat: Point3) -> usize {
        self.dots.push(Dot { flat, up: way(flat), corners: Vec::new(), on: Vec::new(), floor: true });
        self.dots.len() - 1
    }

    fn middle(&mut self, id: usize) -> usize {
        if let Some(dot) = self.middles.get(&id) {
            return *dot;
        }
        let up = self.world.tiles[id].ground.up;
        let most = self.solid.iter().map(|n| dot(*n, up)).fold(-1., f64::max);
        let dot = self.dot(mul(up, 1. / most));
        self.middles.insert(id, dot);
        dot
    }

    /// The cells from the middle of one tile to that of the next.
    fn row(&mut self, a: usize, b: usize) -> [usize; STEPS + 1] {
        if a > b {
            let mut row = self.row(b, a);
            row.reverse();
            return row;
        }
        if let Some(row) = self.rows.get(&(a, b)) {
            return *row;
        }
        let (from, to) = (self.middle(a), self.middle(b));
        let row = std::array::from_fn(|i| match i {
            0 => from,
            STEPS => to,
            _ => self.dot(lerp(self.dots[from].flat, self.dots[to].flat, i as f64 / STEPS as f64)),
        });
        self.rows.insert((a, b), row);
        row
    }

    fn triangle(&mut self, three: [usize; 3]) {
        let [a, b, c] = three;
        let (ab, ac, bc) = (self.row(a, b), self.row(a, c), self.row(b, c));
        let mut at = [[0; STEPS + 1]; STEPS + 1];
        for i in 0..=STEPS {
            for j in 0..=STEPS - i {
                at[i][j] = match (i, j) {
                    (_, 0) => ab[i],
                    (0, _) => ac[j],
                    _ if i + j == STEPS => bc[j],
                    _ => {
                        let step = sub(self.dots[ac[j]].flat, self.dots[ac[0]].flat);
                        self.dot(add(self.dots[ab[i]].flat, step))
                    }
                };
            }
        }
        for i in 0..STEPS {
            for j in 0..STEPS - i {
                self.corner(three, [at[i][j], at[i + 1][j], at[i][j + 1]]);
                if i + j < STEPS - 1 {
                    self.corner(three, [at[i + 1][j], at[i + 1][j + 1], at[i][j + 1]]);
                }
            }
        }
    }

    /// The corner where three cells meet.
    fn corner(&mut self, tiles: [usize; 3], dots: [usize; 3]) {
        let [p, q, r] = dots.map(|dot| self.dots[dot].up);
        let u = way(cross(sub(q, p), sub(r, p)));
        let (mut own, mut other, mut on) = (-2., -2_f64, tiles[0]);
        for id in tiles {
            let d = dot(u, self.world.tiles[id].ground.up);
            if !is_wood(self.world, id) {
                let snow = if self.world.sites[id].kind == Kind::Sea { SHORE } else { SLACK };
                other = other.max(d + snow * 0.15 / self.world.radius);
            } else if d > own {
                (own, on) = (d, id);
            }
        }
        for dot in dots {
            let dot = &mut self.dots[dot];
            dot.corners.push(u);
            dot.floor &= own >= other;
            if !dot.on.contains(&on) {
                dot.on.push(on);
            }
        }
    }
}

fn way(a: Point3) -> Point3 {
    mul(a, 1. / dot(a, a).sqrt())
}

/// First all giants, then the other bundles around them. No two neighbours are turned the same way.
fn plant(plots: &mut [Plot]) {
    let mut turns: Vec<Option<usize>> = vec![None; plots.len()];
    for giant in [true, false] {
        for i in 0..plots.len() {
            let start = (hash([plots[i].tile.id as i32, 9]) * 6.) as usize;
            let taken = |turn: &usize| {
                plots[i].sides.iter().filter_map(|side| side.next).any(|next| turns[next] == Some(*turn))
            };
            let free = (0..6).map(|k| (start + k) % 6).find(|turn| !taken(turn));
            let turn = turns[i].or(free).unwrap_or(start);
            turns[i] = Some(turn);
            let others = around(plots, i);
            plots[i].grow(giant, turn, &others);
        }
    }
}

/// The needles of the tiles around one, as they are seen from there.
fn around(plots: &[Plot], i: usize) -> Vec<Shown> {
    let tile = plots[i].tile;
    let shown = |needle: &Needle| {
        let [right, down] = seen(tile, needle.foot);
        Shown { right, down, tall: needle.shown.tall, high: down - seen(tile, needle.end)[1] }
    };
    let near = plots[i].sides.iter().filter_map(|side| side.next).flat_map(|next| &plots[next].needles);
    near.map(shown).filter(|q| q.right.abs() < 40. && q.down.abs() < 40.).collect()
}

/// How badly a needle goes with those of other bundles: they touch, or one behind the other they look like one long pole,
/// or the front one covers the black side of the other.
fn clash(needle: Shown, near: &[Shown]) -> f64 {
    let mut bad = 0.;
    for other in near {
        let (x, y) = (needle.right - other.right, needle.down - other.down);
        let (beside, before) = (x.abs(), y > 0.);
        if beside > TOUCH {
            continue;
        }
        let far = (x * x + y * y / FLAT / FLAT).sqrt();
        let (front, back) = if before { (needle.high, other.high) } else { (other.high, needle.high) };
        // Between the tip of the front one and the foot of the other.
        let gap = y.abs() - front;
        if far < TOUCH {
            bad += 30. + 10. * (TOUCH - far);
        }
        if beside < 4.6 && gap < 3.5 {
            let much = match before == (x < 0.) {
                _ if beside < 2.6 => 1.6,
                true => 1.,
                false => 0.1,
            };
            bad += much * (4. + back.min(gap + back).max(0.));
        }
    }
    bad
}

/// Half the width of a needle at the foot and where its point begins, and how far down from its end it is white.
fn shape(tall: f64) -> [f64; 3] {
    match tall {
        15.5.. => [3.4, 2.2, 6.4],
        12.5.. => [2.95, 2.1, 6.4],
        _ => [2.2, 2.1, 4.6],
    }
}

/// What a viewer gets of the end of a needle.
#[derive(Clone, Copy, PartialEq)]
enum Tip {
    White,
    Blue,
    /// Next to nothing can be seen of the whole needle.
    Hidden,
}

/// A small picture of a tile and what is around it: for each pixel the needle, its half and whether that is its point.
const WIDE: usize = 96;
type Pixel = Option<(usize, bool, bool)>;

/// Goes through the pixels of a needle: `see` gets the place in the picture, the right half or not, the point or not.
fn walk(needle: &Shown, mut see: impl FnMut(usize, bool, bool)) {
    let [foot, tip, snow] = shape(needle.tall);
    let middle = round(needle.right) as i32 + WIDE as i32 / 2;
    let top = round(needle.down - needle.high) as i32 + 60;
    let rows = round(needle.high + foot * 0.67);
    for y in top.max(1)..(top + rows as i32).min(WIDE as i32) {
        let d = f64::from(y - top) + 1.17;
        let half = (d * BLUNT).min(tip + (foot - tip) * d / rows);
        let mut c = 0;
        while f64::from(c) + 0.5 < half {
            for (x, right) in [(middle - 1 - c, false), (middle + c, true)] {
                if x > 0 && x < WIDE as i32 - 1 {
                    see(y as usize * WIDE + x as usize, right, d <= snow);
                }
            }
            c += 1;
        }
    }
}

/// Which of the first `own` needles keep their white tip. No other one may cast its shadow on it, a viewer in the south
/// must see most of it and of the black side beside it, and no other white tip may touch it, or there would be a fleck.
fn judge(needles: &[Shown], own: usize) -> Vec<Tip> {
    let mut view: Vec<Pixel> = vec![None; WIDE * WIDE];
    let mut order: Vec<usize> = (0..needles.len()).collect();
    order.sort_by(|a, b| needles[*a].down.total_cmp(&needles[*b].down));
    for i in order {
        walk(&needles[i], |p, right, point| view[p] = Some((i, right, point)));
    }
    let black = |p: usize| view[p].is_some_and(|(_, right, _)| !right);
    let look = |i: usize| {
        let (mut body, mut dark, mut lit, mut all, mut close) = (0, 0, 0, 0, 0);
        let other = |p: usize| i32::from(view[p].is_some_and(|(k, right, point)| k != i && right && point));
        walk(&needles[i], |p, right, point| {
            let shows = view[p] == Some((i, right, point));
            match (right, point) {
                (true, true) => {
                    all += 1;
                    if shows {
                        lit += 1;
                        close += other(p + 1) + other(p - WIDE);
                    }
                }
                (false, true) => dark += i32::from(shows),
                (false, false) => body += i32::from(shows && (black(p - 1) || black(p + 1))),
                (true, false) => {}
            }
        });
        let [lit_, all, dark_, close] = [lit, all, dark, close].map(f64::from);
        if body + dark < 4 {
            Tip::Hidden
        } else if lit > 2
            && lit_ >= 0.8 * all
            && dark_ >= 0.5 * lit_
            && close < 0.25 * lit_
            && !needles.iter().any(|other| spoils(&needles[i], other))
        {
            Tip::White
        } else {
            Tip::Blue
        }
    };
    (0..own).map(look).collect()
}

/// One on the right may cast its shadow on the tip; one before it on the left covers its black side with the own blue one
/// as soon as the viewer looks from a little further aside.
fn spoils(needle: &Shown, other: &Shown) -> bool {
    let (x, y) = (other.right - needle.right, other.down - needle.down);
    if x > 1. {
        (y - SHADE[1] / SHADE[0] * x).abs() < 2.4 && needle.high + x / SHADE[0] < other.high + 1.5
    } else {
        x < -0.5 && x > -6. && y > 0. && other.high - y > needle.high - 4.
    }
}

/// The way north through the wood to white ground, in eighths of a unit, as the look of a tip depends on it; 255 is
/// nowhere, or too far away to matter.
fn to_snow(plots: &[Plot], plot: &Plot, mut at: Point2) -> u8 {
    let (north, mut plot, mut way) = (compass(0., 1.), plot, 0.);
    for _ in 0..4 {
        if way >= 26. {
            break;
        }
        let mut nearest: Option<(f64, &Side)> = None;
        for side in &plot.sides {
            let rise = side.inward[0] * north[0] + side.inward[1] * north[1];
            let far = -side.inside(at) / rise;
            if rise < -1e-9 && nearest.is_none_or(|(s, _)| far < s) {
                nearest = Some((far, side));
            }
        }
        let Some((far, side)) = nearest else { break };
        way += far;
        if side.kind == Kind::Sea {
            break;
        }
        let Some(next) = side.next else {
            return round((way - 0.8).max(0.) * 8.) as u8;
        };
        let [x, y] = add(at, mul(north, far + 0.01));
        at = plots[next].tile.ground.flatten(plot.tile.ground.at([x, y, 0.]));
        plot = &plots[next];
    }
    255
}

/// Whether a needle stands right behind the giant of the next tile: together they would be one long pole. Near the poles
/// of the planet north is not the same for two tiles, so [`clash`] does not see it.
fn pole(plots: &[Plot], plot: &Plot, needle: &Needle) -> bool {
    plot.sides.iter().filter_map(|side| side.next).any(|next| {
        let Some(giant) = plots[next].needles.first().map(|giant| giant.shown) else { return false };
        let [right, down] = seen(plots[next].tile, needle.foot);
        let up = giant.down - down;
        giant.tall >= 16.
            && (right - giant.right).abs() < 2.6
            && up > 0.
            && up < giant.tall + 3.5
            && up + needle.shown.tall > 25.
    })
}

/// The two front walls of a slim column with one edge towards the viewer. The painter sets it upright.
fn draw(needle: &Needle, white: bool, number: u16, maker: &mut Maker) {
    let ([x, y], tall) = (needle.at, needle.shown.tall);
    let [foot, tip, snow] = shape(tall);
    let out = foot * PX / COS30;
    // The front edge stands lower on the screen than the middle of the foot, so it is higher.
    let h = (tall + 0.25) * PZ + out * FRAC_1_SQRT_2;
    let (z, s) = (h - tip / BLUNT * PZ, h - snow * PZ);
    let neck = tip + (foot - tip) * (z - s) / z;
    // Pixels from the edge, and the height.
    let body = [[neck, s], [foot, 0.], [0., 0.], [0., s]];
    let point = [[tip, z], [neck, s], [0., s], [0., h]];
    let at = |u: f64, z: f64| {
        let lean = needle.lean * PX * (1. - z / s).max(0.);
        let [i, j] = compass(u * PX * COS30 - lean, u.abs() * PX * 0.5 - out);
        [x + i, y + j, z]
    };
    let top = Top { number, mid: Some(at(0., h - 0.8)), ..Top::default() };
    let mut left = |p: [Point2; 4]| maker.face(&p.map(|[u, z]| at(-u, z)), Stuff::Needle, top);
    if needle.lean > 0. {
        left(body);
        left(point);
    } else {
        left([[tip, z], [foot, 0.], [0., 0.], [0., h]]);
    }
    let mut right = |mut p: [Point2; 4], stuff| {
        p.reverse();
        maker.face(&p.map(|[u, z]| at(u, z)), stuff, top);
    };
    right(body, Stuff::NeedleLit);
    right(point, if white { Stuff::NeedleCap } else { Stuff::NeedleLit });
}
