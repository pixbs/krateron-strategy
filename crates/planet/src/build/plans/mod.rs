//! Fields that are laid from a plan, and the light in them. A plan says which piece stands in which row and place; it is
//! built if it lies wholly in the zone, so a field ends in whole pieces.
//!
//! Places are counted as in `art/source/races/joined.py`, in pixels of its pictures: to the east, and down to the south.
//! A row of light runs along every `SPAN`.

use std::collections::HashMap;

use super::chance::hash;
use super::materials::Stuff;
use super::mesh::{Maker, Stroke, Top};
use super::panels::{FLAT, Field, PX, depth, gate, gates, join, long, lying, wire};
use super::sphere::{Point2, Point3, Tile, add, cross, dot, lerp, mul, split, sub, unit};
use crate::{Colour, Only};

pub(super) mod fortress;
pub(super) mod keep;
pub(super) mod saucer;
pub(super) mod shell;
pub(super) mod tether;

/// From one row of light to the next.
const SPAN: f64 = 26.;
/// Units for one pixel to the south, and for one of height.
const DOWN: f64 = PX * 1.732;
/// The planet is seen from higher up than the pictures, so all is taller here.
const HIGH: f64 = 1.6 * PX / 0.8165;
/// So far from the end of the field the rows of light end, in units.
const END: f64 = 2.2;
/// So far from there the pieces of most plans stay, and so far from the light.
const EDGE: f64 = 1.;
const CLEAR: f64 = 0.3;

/// A plan near or far, and what the light has to know of it.
#[derive(Clone, Copy)]
pub(super) struct Plan {
    only: Only,
    /// Between two places at which the light can go north or south.
    step: f64,
    /// Where it can go east or west, the first on the row of light itself, and what a way there costs.
    lanes: &'static [f64],
    along: f64,
    /// So far from the end of the field every piece stays.
    edge: f64,
    /// So far east of its place all lies here.
    swing: fn(f64) -> f64,
    /// Whether the pieces leave a gap at a place, on the way from a lane to the next.
    gap: fn(i32, usize) -> bool,
    /// The large thing on tiles of the first and of the second variant.
    things: [Option<Thing>; 2],
    /// Everything between the rows of light but the large things.
    rows: fn(&Lay, &mut Maker),
}

/// Something large that stands on one tile.
#[derive(Clone, Copy)]
struct Thing {
    /// Its place on the ground, clockwise, counted from a row of light.
    outline: fn() -> Vec<Point2>,
    build: fn(&Lay, &mut Maker, Point2),
}

/// Lays the near and the far plan over a zone. The rows of light lie where most of them find room.
pub(super) fn lay(field: &Field, [near, far]: &[Plan; 2], maker: &mut Maker) {
    let bare = Plan { lanes: &near.lanes[..1], ..*near };
    let long = |shift: f64| Lay::new(field, &bare, shift).rows().iter().map(Vec::len).sum::<usize>();
    let tries = [0., 1., -1., 2., -2., 3., -3., 4.].map(|k| k * SPAN / 8.);
    // The patches of a large zone take the same circles around the planet, so rows run on from one into the next.
    let north = field.zone.ground.up[1].asin() * field.world.radius / DOWN;
    let tries = if field.parted() { vec![north.rem_euclid(SPAN)] } else { tries.to_vec() };
    let (shift, _) = tries
        .into_iter()
        .map(|shift| (shift, long(shift)))
        .fold((0., 0), |best, next| if next.1 > best.1 { next } else { best });
    for plan in [near, far] {
        let mut lay = Lay::new(field, plan, shift);
        lay.shine(maker);
        (plan.rows)(&lay, maker);
    }
}

/// A place at which the light can turn: its number to the east, and that of its lane.
type Spot = (i32, i32);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Node {
    Door(usize),
    Spot(Spot),
}

/// A plan on the ground of a zone.
struct Lay<'a> {
    field: &'a Field<'a>,
    plan: &'a Plan,
    /// How far south of the middle of the zone a row of light lies.
    shift: f64,
    spots: HashMap<Spot, Point2>,
    /// Where the light lies, in points close to each other.
    light: Vec<Point2>,
    /// The outlines of the large things.
    things: Vec<Vec<Point2>>,
}

impl<'a> Lay<'a> {
    fn new(field: &'a Field<'a>, plan: &'a Plan, shift: f64) -> Self {
        let mut lay =
            Self { field, plan, shift, spots: HashMap::new(), light: Vec::new(), things: Vec::new() };
        for lane in lay.bands().flat_map(|band| (0..plan.lanes.len() as i32).map(move |k| (band, k))) {
            let y = f64::from(lane.0) * SPAN + plan.lanes[lane.1 as usize];
            for i in lay.places(plan.step) {
                let p = lay.ground([f64::from(i) * plan.step + (plan.swing)(y), y]);
                if field.inside(p) > 0. && field.spare(p) > 0.4 {
                    lay.spots.insert((i, lane.0 * plan.lanes.len() as i32 + lane.1), p);
                }
            }
        }
        lay
    }

    /// The rows of light that may lie in the zone. What stands between two of them belongs to the northern one.
    fn bands(&self) -> std::ops::RangeInclusive<i32> {
        let most = (FLAT / DOWN / SPAN).ceil() as i32;
        -most - 1..=most
    }

    /// The numbers of all places so far apart that may lie in the zone.
    fn places(&self, step: f64) -> std::ops::RangeInclusive<i32> {
        let most = (FLAT / PX / step).ceil() as i32 + 1;
        -most..=most
    }

    fn ground(&self, [x, y]: Point2) -> Point2 {
        [x * PX, -(y + self.shift) * DOWN]
    }

    /// The rows of light, the longest first.
    fn rows(&self) -> Vec<Vec<Spot>> {
        let mut rows = Vec::new();
        for band in self.bands() {
            let mut row = Vec::new();
            for spot in self.places(self.plan.step).map(|i| (i, band * self.plan.lanes.len() as i32)) {
                if self.spots.get(&spot).is_some_and(|p| self.field.spare(*p) > END) {
                    row.push(spot);
                } else {
                    rows.push(std::mem::take(&mut row));
                }
            }
        }
        rows.retain(|row| row.len() as f64 * self.plan.step > 10.);
        rows.sort_by_key(|row| std::cmp::Reverse(row.len()));
        rows
    }

    /// Finds a place for the large things: they keep clear of the rows of light.
    fn stands(&self) -> Vec<(Thing, Point2)> {
        let world = self.field.world;
        let tiles = self.field.zone.tiles.iter().map(|id| (&world.tiles[*id], hash([*id as i32, 298]) < 0.5));
        let stand = |(tile, first): (&Tile, bool)| {
            let thing = self.plan.things[usize::from(!first)]?;
            Some((thing, self.stand(tile, &(thing.outline)())?))
        };
        tiles.filter_map(stand).collect()
    }

    /// Lays the rows of light, and the ways that join them with each other and with every border that a wire crosses:
    /// rather around the large things. These come last, but for one that a way still crosses.
    fn shine(&mut self, maker: &mut Maker) {
        let (field, rows) = (self.field, self.rows());
        let own = field.zone.tiles.iter().map(|id| &field.world.tiles[*id]);
        let doors: Vec<(Point2, Point2)> = own
            .flat_map(|tile| gates(field.world, tile.id).into_iter().map(move |(k, _)| (tile, k)))
            .map(|(tile, k)| (field.flat(gate(field.world, tile, k).0), field.flat(tile.ground.up)))
            .collect();
        for pair in rows.iter().flat_map(|row| row.windows(2)) {
            self.lit(self.spots[&pair[0]], self.spots[&pair[1]]);
        }
        let shape = |(thing, at): &(Thing, Point2)| -> Vec<Point2> {
            (thing.outline)().into_iter().map(|p| self.ground(add(p, *at))).collect()
        };
        let stands = self.stands();
        let shapes: Vec<_> = stands.iter().map(shape).collect();
        let blocked = |a: Point2, b: Point2| {
            let hit = |k: i32| {
                shapes.iter().any(|thing| depth(lerp(a, b, f64::from(k) / 4.), around(thing)) > -CLEAR)
            };
            if (0..=4).any(hit) { 1000. } else { 0. }
        };
        let mut links = Vec::new();
        for (n, (from, mid)) in doors.iter().enumerate() {
            let ahead = sub(*mid, *from);
            let cost = |(spot, p): (&Spot, &Point2)| {
                let to = sub(*p, *from);
                let cos = (to[0] * ahead[0] + to[1] * ahead[1]) / long(to) / long(ahead);
                (Node::Spot(*spot), 1.2 * long(to) + 2. * (1. - cos) + blocked(*from, *p), *spot)
            };
            let mut near: Vec<_> = self.spots.iter().map(cost).collect();
            near.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.2.cmp(&b.2)));
            links.extend(near.into_iter().take(6).map(|(node, cost, _)| ([Node::Door(n), node], cost)));
        }
        let (count, gap) = (self.plan.lanes.len() as i32, self.plan.gap);
        let ways = |node: Node| {
            let there = |([a, b], cost): &([Node; 2], f64)| {
                let to = if *a == node { *b } else { *a };
                (*a == node || *b == node).then_some((to, *cost))
            };
            let mut ways: Vec<_> = links.iter().filter_map(there).collect();
            if let Node::Spot((i, j)) = node {
                let east = if j.rem_euclid(count) == 0 { 1. } else { self.plan.along };
                let north = |j: i32| if gap(i, j.rem_euclid(count) as usize) { 1. } else { 4. };
                let beside = [
                    ((i - 1, j), east),
                    ((i + 1, j), east),
                    ((i, j - 1), north(j - 1)),
                    ((i, j + 1), north(j)),
                ];
                for (to, cost) in beside {
                    if let Some(p) = self.spots.get(&to) {
                        let from = self.spots[&(i, j)];
                        ways.push((Node::Spot(to), cost * long(sub(*p, from)) + blocked(from, *p)));
                    }
                }
            }
            ways
        };
        let nodes = rows.iter().map(|row| row.iter().map(|spot| Node::Spot(*spot)).collect());
        let groups: Vec<Vec<Node>> = nodes.chain((0..doors.len()).map(|n| vec![Node::Door(n)])).collect();
        let pairs = groups.iter().flat_map(|row| row.windows(2).map(|pair| (pair[0], pair[1])));
        let at = |node: Node| match node {
            Node::Door(n) => doors[n].0,
            Node::Spot(spot) => self.spots[&spot],
        };
        let all: Vec<_> = pairs.chain(join(&groups, ways)).map(|(a, b)| [at(a), at(b)]).collect();
        for [a, b] in all {
            let (u, v) = (field.at(a), field.at(b));
            for (tile, u, v) in field.cut(field.nearest(&field.zone.tiles, u), u, v) {
                let ends = [u, v].map(|u| lying(field.world, u, tile, 0.));
                wire(maker, field.world, field.zone.side, tile, ends, self.plan.only);
            }
            self.lit(a, b);
        }
        for (thing, at) in stands {
            let outline: Vec<Point2> = (thing.outline)().into_iter().map(|p| add(p, at)).collect();
            if self.free(&outline) {
                (thing.build)(self, maker, at);
                self.things.push(outline);
            }
        }
    }

    /// Remembers where light lies.
    fn lit(&mut self, a: Point2, b: Point2) {
        let many = (long(sub(b, a)) / CLEAR).ceil();
        self.light.extend((0..=many as i32).map(|k| lerp(a, b, f64::from(k) / many)));
    }

    fn holds(&self, p: Point2) -> bool {
        self.field.spare(self.ground(p)) >= self.plan.edge
    }

    /// Whether a place lies on this patch and not on another one of the same zone.
    fn own(&self, p: Point2) -> bool {
        self.field.inside(self.ground(p)) > 0.
    }

    /// Whether an outline lies wholly on the field. In a large zone other land may reach in between two corners.
    fn lies(&self, outline: &[Point2]) -> bool {
        outline.iter().all(|p| self.holds(*p))
            && (!self.field.parted() || around(outline).all(|[a, b]| self.holds(lerp(a, b, 0.5))))
    }

    /// The same, and at the seam to another patch it belongs to the one that holds its middle.
    fn fits(&self, outline: &[Point2]) -> bool {
        let mid = || mul(outline.iter().copied().fold([0.; 2], add), 1. / outline.len() as f64);
        self.lies(outline) && (!self.field.parted() || self.own(mid()))
    }

    /// Whether a piece with this outline lies wholly on the field and clear of the light.
    fn free(&self, outline: &[Point2]) -> bool {
        let points: Vec<Point2> = outline.iter().map(|p| self.ground(*p)).collect();
        let reach = points.iter().map(|p| long(sub(*p, points[0]))).fold(CLEAR, f64::max) + CLEAR;
        let near = |p: &&Point2| long(sub(**p, points[0])) < reach;
        self.fits(outline) && self.light.iter().filter(near).all(|p| depth(*p, around(&points)) < -CLEAR)
    }

    /// The same, and no large thing on it or right beside it.
    fn clear(&self, outline: &[Point2]) -> bool {
        let ground = |points: &[Point2]| points.iter().map(|p| self.ground(*p)).collect::<Vec<_>>();
        let points = ground(outline);
        let on = |thing: &Vec<Point2>| {
            let thing = ground(thing);
            points.iter().any(|p| depth(*p, around(&thing)) > -0.6)
                || thing.iter().any(|p| depth(*p, around(&points)) > -0.6)
        };
        self.free(outline) && !self.things.iter().any(on)
    }

    /// Where on a tile a large thing finds room, rather in its middle. Its outline is counted from there, and there runs
    /// a row of light.
    fn stand(&self, tile: &Tile, outline: &[Point2]) -> Option<Point2> {
        let [e, n] = self.field.flat(tile.ground.up);
        let (x, y) = (e / PX, -n / DOWN - self.shift);
        let mid = mul(outline.iter().copied().reduce(add)?, 1. / outline.len() as f64);
        let far = |[i, j]: &Point2| long(self.ground([i + mid[0] - x, j + mid[1] - y - self.shift]));
        let tries = (-1..=1).flat_map(|j| (-6..=6).map(move |i| (i, j)));
        let place = |(i, j): (i32, i32)| {
            [((x / 3.25).round() + f64::from(i)) * 3.25, ((y / SPAN).round() + f64::from(j)) * SPAN]
        };
        let room = |at: &Point2| {
            let points: Vec<Point2> = outline.iter().map(|p| add(*p, *at)).collect();
            let on = |p: &Point2| {
                self.field.nearest(&self.field.zone.tiles, self.field.at(self.ground(*p))).id == tile.id
            };
            points.iter().all(on) && self.free(&points)
        };
        tries.map(place).filter(room).min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Parts of a row of pieces, each part on one tile: it can be built as one.
    fn level<'b>(&self, row: &'b [i32], outline: impl Fn(i32) -> Vec<Point2>) -> Vec<&'b [i32]> {
        let on = |k: i32| self.tile(&outline(k).iter().map(|[x, y]| [*x, *y, 0.]).collect::<Vec<_>>()).id;
        row.chunk_by(|a, b| on(*a) == on(*b)).collect()
    }

    /// The tile under the middle of a piece.
    fn tile(&self, points: &[[f64; 3]]) -> &'a Tile {
        let sum = points.iter().fold([0.; 2], |sum, [x, y, _]| add(sum, [*x, *y]));
        let mid = self.ground(mul(sum, 1. / points.len() as f64));
        self.field.nearest(&self.field.zone.tiles, self.field.at(mid))
    }

    fn over(&self, tile: &Tile, [x, y, z]: [f64; 3]) -> Point3 {
        self.field.over(tile, self.ground([x, y]), z * HIGH)
    }

    /// A face of a body without a hole; its points run clockwise from outside. Four that do not lie in one plane are two
    /// faces.
    fn face(&self, maker: &mut Maker, points: &[[f64; 3]], stuff: Stuff) {
        let tile = self.tile(points);
        let points: Vec<Point3> = points.iter().rev().map(|p| self.over(tile, *p)).collect();
        let top = Top { only: self.plan.only, shut: true, ..Top::default() };
        let maker = maker.on(tile);
        match points[..] {
            [a, b, c, d] if bent([a, b, c, d]) => {
                maker.face(&[a, b, c], stuff, top);
                maker.face(&[a, c, d], stuff, top);
            }
            _ => maker.face(&points, stuff, top),
        }
    }

    /// A piece that lies on the ground, cut at the borders of tiles, where the ground bends.
    fn flat(&self, maker: &mut Maker, outline: &[Point2], z: f64, stuff: Stuff) {
        let corners: Vec<Point3> = outline.iter().rev().map(|p| self.field.at(self.ground(*p))).collect();
        for (tile, piece) in split(&self.field.world.tiles, &corners, None) {
            let points: Vec<Point3> = piece.iter().map(|[x, y]| [*x, *y, z * HIGH]).collect();
            maker.on(tile).face(&points, stuff, Top { only: self.plan.only, ..Top::default() });
        }
    }

    /// Walls up from one outline to another, which run clockwise as seen from above.
    fn walls(&self, maker: &mut Maker, low: &[Point2], high: &[Point2], [from, to]: [f64; 2], stuff: Stuff) {
        for k in 0..low.len() {
            let next = (k + 1) % low.len();
            let ([a, b], [c, d]) = ([low[k], low[next]], [high[next], high[k]]);
            let wall = [[a[0], a[1], from], [b[0], b[1], from], [c[0], c[1], to], [d[0], d[1], to]];
            self.face(maker, &wall, stuff);
        }
    }

    fn lid(&self, maker: &mut Maker, outline: &[Point2], z: f64, stuff: Stuff) {
        self.face(maker, &outline.iter().map(|[x, y]| [*x, *y, z]).collect::<Vec<_>>(), stuff);
    }

    /// A line of one pixel that belongs to no side.
    fn line(&self, maker: &mut Maker, ends: [[f64; 3]; 2], colour: Colour) {
        let tile = self.tile(&ends);
        let ends = ends.map(|p| self.over(tile, p));
        maker.on(tile).line(&ends, Stroke { colour, only: self.plan.only, ..Stroke::default() });
    }
}

fn around(points: &[Point2]) -> impl Iterator<Item = [Point2; 2]> {
    points.iter().enumerate().map(|(k, p)| [*p, points[(k + 1) % points.len()]])
}

fn bent([a, b, c, d]: [Point3; 4]) -> bool {
    let across = unit(cross(sub(c, a), sub(d, b)));
    dot(across, sub(b, a)).abs() > 0.01
}

/// A rectangle, clockwise from above.
fn square([west, east]: [f64; 2], [north, south]: [f64; 2]) -> Vec<Point2> {
    vec![[west, north], [east, north], [east, south], [west, south]]
}

/// Takes out what is left of a row if it is too short to be read.
fn whole(there: &mut [bool], least: usize) {
    for run in there.chunk_by_mut(|a, b| a == b).filter(|run| run.len() < least) {
        run.fill(false);
    }
}
