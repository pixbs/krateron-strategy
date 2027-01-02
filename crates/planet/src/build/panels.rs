//! Fields of panels. A zone has one flat ground around its middle, and one plan whose rows run from west to east over all
//! of its tiles: here that of basalt, rows of hexagonal pans along a line of light, in `plans` those of other races.

use std::collections::HashMap;
use std::hash::Hash;

use super::materials::Stuff;
use super::mesh::{Maker, Top};
use super::plans;
use super::sphere::{Point2, Point3, Tile, add, dot, length, lerp, mul, split, sub, tile_at, unit};
use super::world::{Kind, Race, World, Zone, small};
use crate::{Colour, Line, Only};

const ROOT3: f64 = 1.732_050_807_568_877_2;
/// One pixel of the main picture.
pub(super) const PX: f64 = 0.375;
/// What a terrace rises above the one before it: two pixels.
const STEP: f64 = 2. * PX / 0.8165;
const WIDE: f64 = 10. * PX;
const ROW: f64 = 5. * PX * ROOT3;
/// From the middle of a pan to its corners.
const REACH: f64 = WIDE / ROOT3;
/// The ground is flat enough so far from the middle of a zone.
pub(super) const FLAT: f64 = 42.;
/// So high above the ground the light lies.
const LIE: f64 = 0.06;
/// So high a pan lies that does not stand on a terrace.
const FLUSH: f64 = 0.03;
/// So far into its last pan a line of light goes.
const DIP: f64 = 0.65;

/// Six rows that repeat, counted away from the viewer: what is in the pans, and how many steps they stand high. The row
/// behind the highest terrace stays snow, because its pans would be hidden up to their tips.
const ROWS: [Option<(Stuff, u8)>; 6] = [
    Some((Stuff::Melt, 0)),
    Some((Stuff::Melt, 1)),
    Some((Stuff::Algae, 1)),
    Some((Stuff::Algae, 2)),
    None,
    Some((Stuff::Algae, 0)),
];
/// Far away three rows of larger pans stand for the six. Smaller ones would be crumbs, no hexagons.
const FAR: [Stuff; 3] = [Stuff::Melt, Stuff::Melt, Stuff::Algae];
const LARGE: f64 = 2.;

/// A place in a honeycomb: so many pans to the east, so many rows to the north.
type Place = (i32, i32);

/// From the middle of a pan to its corners. Side k runs from corner k to the next: west, front left, front right, east.
/// The two at the back are never seen.
const CORNERS: [Point2; 6] = [
    [-WIDE / 2., REACH / 2.],
    [-WIDE / 2., -REACH / 2.],
    [0., -REACH],
    [WIDE / 2., -REACH / 2.],
    [WIDE / 2., REACH / 2.],
    [0., REACH],
];
/// The pan behind each side that can be seen.
const BESIDE: [Place; 4] = [(-1, 0), (0, -1), (1, -1), (1, 0)];
const AROUND: [Place; 7] = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, -1), (-1, 1)];

/// The pans of all zones, near and far, and the light between them.
pub fn panels(world: &World, maker: &mut Maker) {
    for zone in world.zones.iter().filter(|zone| zone.kind == Kind::Panels) {
        let gates: Vec<_> = zone.tiles.iter().map(|id| (id, gates(world, *id))).collect();
        let race = world.sites[zone.tiles[0]].race;
        let allies = allies(world, zone);
        let key = format!("panels {} {} {race:?} {gates:?} {allies:?}", world.n, zone.side);
        maker.keep(&key, |maker| {
            let field = Field::new(world, zone, allies.clone());
            match race {
                Race::Shell => plans::lay(&field, &plans::shell::PLANS, maker),
                Race::Saucer => plans::lay(&field, &plans::saucer::PLANS, maker),
                Race::Keep => plans::lay(&field, &plans::keep::PLANS, maker),
                Race::Fortress => plans::lay(&field, &plans::fortress::PLANS, maker),
                Race::Tether => plans::lay(&field, &plans::tether::PLANS, maker),
                Race::Basalt | Race::Every => pans(&field, maker),
            }
        });
    }
}

/// The tiles around a patch of a large zone that belong to its other patches.
fn allies(world: &World, zone: &Zone) -> Vec<usize> {
    let beside = zone.tiles.iter().flat_map(|id| &world.tiles[*id].beside).copied();
    let joined = |id: &usize| {
        let site = &world.sites[*id];
        site.kind == Kind::Panels && site.side == zone.side && !zone.tiles.contains(id)
    };
    let mut allies: Vec<usize> = beside.filter(joined).collect();
    allies.sort_unstable();
    allies.dedup();
    allies
}

/// The borders of a tile that a wire crosses, and whether the base lies behind.
pub(super) fn gates(world: &World, id: usize) -> Vec<(usize, bool)> {
    let home = |k: usize| world.sites[world.tiles[id].beside[k]].kind == Kind::Base;
    world.sites[id].gates.iter().map(|k| (*k, home(*k))).collect()
}

fn pans(field: &Field, maker: &mut Maker) {
    let mut near = Comb::new(field, 1., [0., 0.], 2.7, 3);
    // The six rows begin where the line of light gets long and the snow takes little.
    let gain = |first: i32| -> i32 {
        let worth = |pan: &Pan| {
            let (i, j) = pan.place;
            match (j - first).rem_euclid(6) {
                1 => [(i, j - 1), (i + 1, j - 1)].iter().filter(|k| near.by.contains_key(k)).count() as i32,
                4 => -1,
                _ => 0,
            }
        };
        near.pans.iter().map(worth).sum()
    };
    let first = (0..6).reduce(|a, b| if gain(b) > gain(a) { b } else { a }).unwrap_or(0);
    let row = |(_, j): Place| ROWS[(j - first).rem_euclid(6) as usize];
    near.pans.retain(|pan| row(pan.place).is_some());
    near.index();
    for pan in &mut near.pans {
        pan.step = row(pan.place).map_or(0, |(_, step)| step);
    }
    // The light comes first of all, because it lowers pans.
    Heat::new(field, &mut near, Only::Near).lay(maker, |j| (j - first).rem_euclid(6) == 1);
    for pan in &near.pans {
        let Some((stuff, _)) = row(pan.place) else { continue };
        let high = pan.high();
        field.top(maker, pan, if pan.step > 0 { high } else { FLUSH }, stuff, Only::Near);
        for (k, (i, j)) in BESIDE.into_iter().enumerate() {
            let next = near.pan((pan.place.0 + i, pan.place.1 + j));
            let foot = next.map_or(0., Pan::high);
            if foot >= high {
                continue;
            }
            // Beside the way of the light a wall is seen edge-on: a dark one would only be a tick between two pans.
            let aside = k % 3 == 0 && next.is_some_and(|next| next.step == 0);
            let stuff = if aside { Stuff::Frost } else { Stuff::Rock };
            for (tile, u, v) in field.cut(pan.tile, pan.corners[k], pan.corners[k + 1]) {
                let wall = [(u, foot), (v, foot), (v, high), (u, high)].map(|(u, z)| field.lift(tile, u, z));
                maker.on(tile).face(&wall, stuff, Top { only: Only::Near, ..Top::default() });
            }
        }
    }

    // Moved sideways to where most of the large pans find room. Their line lies where the near one does.
    let low = (f64::from(first) + 0.5 - LARGE / 2.) * ROW;
    let shifted = |k: i32, least: usize| {
        Comb::new(field, LARGE, [f64::from(k) * WIDE * LARGE / 8., low], 2.05 * LARGE, least)
    };
    let most = |least: usize| {
        let all = (0..8).map(|k| shifted(k, least));
        all.reduce(|a, b| if b.pans.len() > a.pans.len() { b } else { a }).filter(|far| !far.pans.is_empty())
    };
    let Some(mut far) = most(2).or_else(|| most(1)) else { return };
    let row = |j: i32| j.rem_euclid(3) as usize;
    for pan in &far.pans {
        field.top(maker, pan, FLUSH, FAR[row(pan.place.1)], Only::Far);
    }
    Heat::new(field, &mut far, Only::Far).lay(maker, |j| row(j) == 1);
}

/// The ground of a zone. Its points are counted in units to the east and the north of its middle.
pub(super) struct Field<'a> {
    pub world: &'a World,
    pub zone: &'a Zone,
    /// Its own tiles and those around them.
    around: Vec<usize>,
    /// Its outline, each side with the tile it belongs to and its place there.
    outline: Vec<(&'a Tile, usize)>,
    /// The same on the ground of the zone.
    rim: Vec<[Point2; 2]>,
    allies: Vec<usize>,
    /// The sides of its own tiles and of its allies behind which other land lies.
    coast: Vec<[Point2; 2]>,
}

impl<'a> Field<'a> {
    fn new(world: &'a World, zone: &'a Zone, allies: Vec<usize>) -> Self {
        let mut around = zone.tiles.clone();
        let mut outline = Vec::new();
        for tile in zone.tiles.iter().map(|id| &world.tiles[*id]) {
            for (k, id) in tile.beside.iter().enumerate() {
                if !around.contains(id) {
                    around.push(*id);
                }
                if !zone.tiles.contains(id) {
                    outline.push((tile, k));
                }
            }
        }
        let mut field = Self { world, zone, around, outline, rim: Vec::new(), allies, coast: Vec::new() };
        let corner = |tile: &Tile, k: usize| field.flat(tile.corners[k % tile.corners.len()]);
        let rim = field.outline.iter().map(|(tile, k)| [corner(tile, *k), corner(tile, k + 1)]).collect();
        let joined = |id: &usize| zone.tiles.contains(id) || field.allies.contains(id);
        let tiles = zone.tiles.iter().chain(&field.allies).map(|id| &world.tiles[*id]);
        let sides = tiles.flat_map(|tile| tile.beside.iter().enumerate().map(move |(k, id)| (tile, k, id)));
        let coast = sides
            .filter(|(_, _, id)| !joined(id))
            .map(|(tile, k, _)| [corner(tile, k), corner(tile, k + 1)])
            .collect();
        (field.rim, field.coast) = (rim, coast);
        field
    }

    pub fn flat(&self, u: Point3) -> Point2 {
        let ground = &self.zone.ground;
        let k = self.world.radius / dot(u, ground.up);
        [dot(u, ground.east) * k, dot(u, ground.north) * k]
    }

    /// The direction of a point.
    pub fn at(&self, [e, n]: Point2) -> Point3 {
        let ground = &self.zone.ground;
        unit(add(mul(ground.up, self.world.radius), add(mul(ground.east, e), mul(ground.north, n))))
    }

    /// Which of some tiles lies under a direction.
    pub fn nearest(&self, ids: &[usize], u: Point3) -> &'a Tile {
        let world = self.world;
        let high = |id: usize| dot(u, world.tiles[id].ground.up);
        let best = ids.iter().copied().reduce(|a, b| if high(b) > high(a) { b } else { a });
        &world.tiles[best.unwrap_or(0)]
    }

    /// The tile of the zone under a direction, and how far it is from there to all that is no panel.
    fn room(&self, u: Point3) -> Option<(&'a Tile, f64)> {
        let tile = self.nearest(&self.around, u);
        let away = |(tile, k): &(&Tile, usize)| {
            let (a, b) = (tile.outline[*k], tile.outline[(k + 1) % tile.outline.len()]);
            length(beyond(tile.ground.flatten(u), a, b))
        };
        self.zone
            .tiles
            .contains(&tile.id)
            .then(|| (tile, self.outline.iter().map(away).fold(f64::INFINITY, f64::min)))
    }

    /// How far a point lies from the outline; below 0 outside.
    pub fn inside(&self, p: Point2) -> f64 {
        depth(p, self.rim.iter().copied())
    }

    /// Whether it is a patch of a larger zone.
    pub fn parted(&self) -> bool {
        !self.allies.is_empty()
    }

    /// How far a point lies from other land. Over its own outline it may go a little way to an ally.
    pub fn spare(&self, p: Point2) -> f64 {
        let inside = self.inside(p);
        if !self.parted() || inside < -3.6 {
            return inside;
        }
        if inside < 0. && !self.allies.contains(&self.nearest(&self.around, self.at(p)).id) {
            return inside;
        }
        self.coast.iter().map(|[a, b]| long(beyond(p, *a, *b))).fold(f64::INFINITY, f64::min)
    }

    /// A point above the ground under it, in the frame of a tile that may be another one close by.
    pub fn over(&self, tile: &Tile, p: Point2, z: f64) -> Point3 {
        let (u, ground) = (self.at(p), &tile.ground);
        let under = self.nearest(&self.around, u);
        let at = mul(u, (self.world.radius + z) / dot(u, under.ground.up));
        [dot(at, ground.x), dot(at, ground.y), dot(at, ground.up) - self.world.radius]
    }

    /// Raised straight away from the middle of the planet, so that pans meet at the crease between two tiles.
    fn lift(&self, tile: &Tile, u: Point3, z: f64) -> Point3 {
        let ([x, y], k) = (tile.ground.flatten(u), 1. + z / self.world.radius);
        [x * k, y * k, z]
    }

    /// A straight line cut where it crosses from one tile to the next.
    pub fn cut(&self, by: &'a Tile, u: Point3, v: Point3) -> Vec<(&'a Tile, Point3, Point3)> {
        let under = |u, v| tile_at(&self.world.tiles, lerp(u, v, 0.02), Some(by));
        let (s, t) = (under(u, v), under(v, u));
        if s.id == t.id {
            return vec![(s, u, v)];
        }
        let across = sub(s.ground.up, t.ground.up);
        let f = dot(u, across);
        let mid = unit(lerp(u, v, f / (f - dot(v, across))));
        vec![(s, u, mid), (t, mid, v)]
    }

    /// The top of a pan. Its pieces on two tiles share one number and one light.
    fn top(&self, maker: &mut Maker, pan: &Pan, z: f64, stuff: Stuff, only: Only) {
        let (number, k) = (maker.number(), 1. + z / self.world.radius);
        for (tile, piece) in split(&self.world.tiles, &pan.corners, Some(pan.tile)) {
            let points: Vec<Point3> = piece.iter().map(|[x, y]| [x * k, y * k, z]).collect();
            let mid = Some(self.lift(tile, pan.mid, z));
            maker.on(tile).face(&points, stuff, Top { number, only, mid, ..Top::default() });
        }
    }
}

/// How far a point lies inside of some sides that close; below 0 it lies outside.
pub(super) fn depth(p: Point2, sides: impl Iterator<Item = [Point2; 2]>) -> f64 {
    let (mut far, mut inside) = (f64::INFINITY, false);
    for [a, b] in sides {
        far = far.min(long(beyond(p, a, b)));
        let [x, y] = sub(b, a);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + x * (p[1] - a[1]) / y {
            inside = !inside;
        }
    }
    if inside { far } else { -far }
}

/// The way to a point from the nearest one between a and b.
fn beyond(p: Point2, a: Point2, b: Point2) -> Point2 {
    let ([x, y], [u, v]) = (sub(b, a), sub(p, a));
    let s = ((u * x + v * y) / (x * x + y * y)).clamp(0., 1.);
    [u - x * s, v - y * s]
}

pub(super) fn long([x, y]: Point2) -> f64 {
    (x * x + y * y).sqrt()
}

struct Pan<'a> {
    place: Place,
    middle: Point2,
    tile: &'a Tile,
    /// As directions.
    mid: Point3,
    corners: [Point3; 6],
    /// How many steps it stands above the ground.
    step: u8,
}

impl Pan<'_> {
    fn high(&self) -> f64 {
        f64::from(self.step) * STEP
    }
}

/// The pans of a honeycomb that lie wholly on the field, row by row.
struct Comb<'a> {
    size: f64,
    /// Where the pan 0, 0 lies.
    start: Point2,
    pans: Vec<Pan<'a>>,
    by: HashMap<Place, usize>,
}

impl<'a> Comb<'a> {
    /// `free`: so far the middle of a pan stays away from all that is no panel. `least`: so many lie side by side.
    fn new(field: &Field<'a>, size: f64, start: Point2, free: f64, least: usize) -> Self {
        let mut comb = Self { size, start, pans: Vec::new(), by: HashMap::new() };
        let (rows, wide) = ((FLAT / ROW / size).ceil() as i32, (FLAT / WIDE / size).ceil() as i32);
        for j in -rows..=rows {
            let mut run = Vec::new();
            for k in -wide..=wide + 1 {
                let place = (k - j.div_euclid(2), j);
                let middle = comb.middle(place);
                let mid = field.at(middle);
                match field.room(mid) {
                    Some((tile, room)) if k <= wide && room > free => {
                        let corners = CORNERS.map(|corner| field.at(add(middle, mul(corner, size))));
                        run.push(Pan { place, middle, tile, mid, corners, step: 0 });
                    }
                    _ if run.len() >= least => comb.pans.append(&mut run),
                    _ => run.clear(),
                }
            }
        }
        comb.index();
        comb
    }

    fn index(&mut self) {
        self.by = self.pans.iter().enumerate().map(|(k, pan)| (pan.place, k)).collect();
    }

    fn pan(&self, place: Place) -> Option<&Pan<'a>> {
        self.by.get(&place).map(|k| &self.pans[*k])
    }

    fn step(&self, place: Place) -> u8 {
        self.pan(place).map_or(0, |pan| pan.step)
    }

    fn middle(&self, (i, j): Place) -> Point2 {
        let east = (f64::from(i) + f64::from(j) / 2.) * WIDE * self.size;
        add(self.start, [east, f64::from(j) * ROW * self.size])
    }

    fn place(&self, p: Point2) -> Place {
        let [e, n] = sub(p, self.start);
        let round = |v: f64| (v + 0.5).floor();
        let j = round(n / (ROW * self.size));
        (round(e / (WIDE * self.size) - j / 2.) as i32, j as i32)
    }
}

/// A corner of the honeycomb: the front or the back one of a pan, or of a place without a pan.
struct Corner<'a> {
    place: Place,
    back: bool,
    at: Point2,
    up: Point3,
    tile: &'a Tile,
    joints: i32,
    /// At which steps a wire touches it.
    levels: [bool; 3],
}

/// Light along the side between two places of the honeycomb.
struct Lit {
    ends: [usize; 2],
    places: [Place; 2],
    /// Along the front of a row, not a way to there.
    row: bool,
}

/// A border that a wire crosses.
struct Door<'a> {
    tile: &'a Tile,
    home: bool,
    up: Point3,
    at: Point3,
    flat: Point2,
    /// The corners to which it leads.
    ends: Vec<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Node {
    Door(usize),
    Corner(usize),
}

/// The light in a zone: a line along the front of some rows, and the net that joins these lines with each other and with
/// the borders that a wire crosses. It runs between the pans, and no terrace may hide it.
struct Heat<'a, 'b> {
    field: &'b Field<'a>,
    comb: &'b mut Comb<'a>,
    only: Only,
    corners: Vec<Corner<'a>>,
    /// Nothing for a corner too close to the end of the field.
    known: HashMap<(Place, bool), Option<usize>>,
    lit: Vec<Lit>,
    doors: Vec<Door<'a>>,
    /// Ways that do not follow the honeycomb, with their cost.
    links: Vec<([Node; 2], f64)>,
    /// Those between two corners that the light takes.
    leaps: Vec<[usize; 2]>,
}

impl<'a, 'b> Heat<'a, 'b> {
    fn new(field: &'b Field<'a>, comb: &'b mut Comb<'a>, only: Only) -> Self {
        let (corners, known, lit) = (Vec::new(), HashMap::new(), Vec::new());
        let world = field.world;
        let own = field.zone.tiles.iter().map(|id| &world.tiles[*id]);
        let door = |tile: &'a Tile, (k, home): (usize, bool)| {
            let (up, at) = gate(world, tile, k);
            Door { tile, home, up, at, flat: field.flat(up), ends: Vec::new() }
        };
        let doors = own
            .flat_map(|tile| gates(world, tile.id).into_iter().map(move |gate| door(tile, gate)))
            .collect();
        Self { field, comb, only, corners, known, lit, doors, links: Vec::new(), leaps: Vec::new() }
    }

    /// `heated` tells which rows have a line.
    fn lay(mut self, maker: &mut Maker, heated: impl Fn(i32) -> bool) {
        let mut runs: Vec<Vec<usize>> = Vec::new();
        for (k, pan) in self.comb.pans.iter().enumerate() {
            let (i, j) = pan.place;
            match runs.last_mut() {
                Some(run) if run.last().is_some_and(|k| self.comb.pans[*k].place == (i - 1, j)) => {
                    run.push(k)
                }
                _ => runs.push(vec![k]),
            }
        }
        let row = |run: &Vec<usize>| heated(self.comb.pans[run[0]].place.1);
        let longest = runs.iter().max_by_key(|run| run.len()).cloned();
        runs.retain(row);
        let mut lines = self.lines(&runs);
        self.link();
        let doors: Vec<_> = (0..self.doors.len()).map(|n| vec![Node::Door(n)]).collect();
        if runs.is_empty() && (doors.len() < 2 || self.net(&doors, 0.).is_none()) {
            // A field too small for such a row has its light in the longest one.
            runs.extend(longest);
            lines = self.lines(&runs);
        }
        lines.sort_by_key(|line| std::cmp::Reverse(line.len()));

        let trunk = self.trunk(&runs);
        let rows = lines.iter().map(|line| line.iter().map(|k| Node::Corner(*k)).collect());
        let groups: Vec<Vec<Node>> = rows.chain(doors).collect();
        let steps = self.net(&groups, trunk).or_else(|| {
            self.leap(&lines);
            self.net(&groups, trunk)
        });
        for step in steps.into_iter().flatten() {
            match step {
                (Node::Corner(a), Node::Corner(b)) => {
                    if !self.light(a, b, false) {
                        self.leaps.push([a, b]);
                        self.corners[a].joints += 1;
                        self.corners[b].joints += 1;
                    }
                }
                (Node::Door(n), Node::Corner(k)) | (Node::Corner(k), Node::Door(n)) => {
                    self.doors[n].ends.push(k);
                    self.corners[k].joints += 1;
                }
                (Node::Door(_), Node::Door(_)) => {}
            }
        }
        self.lower();
        self.trim(&lines);
        self.draw(maker, &runs);
    }

    /// Lights the fronts of some rows, and gives the corners along each.
    fn lines(&mut self, runs: &[Vec<usize>]) -> Vec<Vec<usize>> {
        let mut lines = Vec::new();
        for run in runs {
            let mut line = Vec::new();
            for (n, k) in run.iter().enumerate() {
                let (i, j) = self.comb.pans[*k].place;
                if n > 0 {
                    line.extend(self.corner((i, j - 1), true));
                }
                line.extend(self.corner((i, j), false));
            }
            for pair in line.windows(2) {
                self.light(pair[0], pair[1], true);
            }
            lines.push(line);
        }
        lines
    }

    /// The steps that join some groups, or nothing if one stays alone.
    fn net(&mut self, groups: &[Vec<Node>], trunk: f64) -> Option<Vec<(Node, Node)>> {
        let steps = join(groups, |node| self.ways(node, trunk));
        let joined = |group: &Vec<Node>| steps.iter().any(|(_, to)| group.contains(to));
        groups.iter().skip(1).all(joined).then_some(steps)
    }

    /// The front or the back corner of a place.
    fn corner(&mut self, place: Place, back: bool) -> Option<usize> {
        if let Some(known) = self.known.get(&(place, back)) {
            return *known;
        }
        let ((i, j), d) = (place, if back { 1 } else { -1 });
        let at = add(self.comb.middle(place), [0., f64::from(d) * REACH * self.comb.size]);
        let pan = [(i, j), (i, j + d), (i - d, j + d)].iter().any(|k| self.comb.by.contains_key(k));
        let corner = (pan || self.field.inside(at) > 0.4).then(|| {
            let up = self.field.at(at);
            let tile = self.field.nearest(&self.field.zone.tiles, up);
            self.corners.push(Corner { place, back, at, up, tile, joints: 0, levels: [false; 3] });
            self.corners.len() - 1
        });
        self.known.insert((place, back), corner);
        corner
    }

    /// The corners beside one, each with the two places that meet at the side between them. Where a pan is missing there
    /// is also a way straight through.
    fn beside(&mut self, k: usize) -> Vec<(usize, [Place; 2])> {
        let Corner { place, back, .. } = self.corners[k];
        let ((i, j), d) = (place, if back { 1 } else { -1 });
        let (ahead, aside) = ((i, j + d), (i - d, j + d));
        let mut ways = vec![
            (ahead, [ahead, place]),
            (aside, [aside, place]),
            ((i - d, j + 2 * d), [ahead, aside]),
            (place, [place; 2]),
        ];
        if self.comb.by.contains_key(&place) {
            ways.pop();
        }
        ways.into_iter().filter_map(|(to, places)| Some((self.corner(to, !back)?, places))).collect()
    }

    /// Tells whether there is a side between two corners.
    fn light(&mut self, a: usize, b: usize, row: bool) -> bool {
        if self.lit.iter().any(|lit| lit.ends == [a, b] || lit.ends == [b, a]) {
            return true;
        }
        let Some((_, places)) = self.beside(a).into_iter().find(|(k, _)| *k == b) else { return false };
        self.lit.push(Lit { ends: [a, b], places, row });
        self.corners[a].joints += 1;
        self.corners[b].joints += 1;
        true
    }

    /// Lets the light go straight from every door and line to the first line, at a cost that makes it the last choice.
    fn leap(&mut self, lines: &[Vec<usize>]) {
        let Some((first, others)) = lines.split_first() else { return };
        let corners = &self.corners;
        let ends = |from: Vec<(Node, Point2)>| {
            let all = from.into_iter().flat_map(|(node, p)| {
                first.iter().map(move |k| ([node, Node::Corner(*k)], 1000. + long(sub(corners[*k].at, p))))
            });
            all.min_by(|a, b| a.1.total_cmp(&b.1))
        };
        let doors = self.doors.iter().enumerate().map(|(n, door)| vec![(Node::Door(n), door.flat)]);
        let lines =
            others.iter().map(|line| line.iter().map(|k| (Node::Corner(*k), corners[*k].at)).collect());
        let leaps: Vec<_> = doors.chain(lines).filter_map(ends).collect();
        self.links.extend(leaps);
    }

    /// Finds the ways from each door to corners close by: rather straight on, and over snow.
    fn link(&mut self) {
        let reach = REACH * self.comb.size;
        for n in 0..self.doors.len() {
            let from = self.doors[n].flat;
            let ahead = sub(self.field.flat(self.doors[n].tile.ground.up), from);
            let (i0, j0) = self.comb.place(from);
            let mut all = Vec::new();
            for j in j0 - 3..=j0 + 3 {
                for i in i0 - 4..=i0 + 4 {
                    for back in [false, true] {
                        let Some(k) = self.corner((i, j), back) else { continue };
                        let to = sub(self.corners[k].at, from);
                        let way = long(to);
                        let cos = (to[0] * ahead[0] + to[1] * ahead[1]) / way / long(ahead);
                        if way < 2.4 * reach && cos > 0.4 {
                            all.push((k, 1.1 * way + 1.5 * (1. - cos), to));
                        }
                    }
                }
            }
            all.sort_by(|a, b| a.1.total_cmp(&b.1));
            let comb = &*self.comb;
            let free = |to: Point2| {
                [0.25, 0.5, 0.75, 1.].iter().all(|s| {
                    let p = add(from, mul(to, *s));
                    let (i, j) = comb.place(p);
                    let pans = AROUND.iter().filter_map(|(k, l)| comb.pan((i + k, j + l)));
                    pans.map(|pan| long(sub(pan.middle, p))).all(|way| way >= reach * 0.86 - 0.05)
                })
            };
            let ways = all.into_iter().filter(|(_, _, to)| free(*to)).take(4);
            self.links.extend(ways.map(|(k, cost, _)| ([Node::Door(n), Node::Corner(k)], cost)));
        }
    }

    /// How far east the light goes down the field: where most of the lines have a pan, rather close to the base.
    fn trunk(&self, runs: &[Vec<usize>]) -> f64 {
        let east = |k: usize| self.comb.pans[k].middle[0];
        let home = self.doors.iter().find(|door| door.home).or(self.doors.first());
        let home = home.map_or(0., |door| door.flat[0]);
        let worth = |e: f64| {
            let there = |run: &&Vec<usize>| e >= east(run[0]) && e <= east(run[run.len() - 1]);
            runs.iter().filter(there).count() as f64 - (e - home).abs() * 0.01
        };
        let pans = runs.iter().flatten().map(|k| east(*k));
        pans.reduce(|a, b| if worth(b) > worth(a) { b } else { a }).unwrap_or(0.)
    }

    /// Where the light can go on from a node, and at what cost: a step away from the trunk costs more than its length, a
    /// way beside a terrace as well.
    fn ways(&mut self, node: Node, trunk: f64) -> Vec<(Node, f64)> {
        let there = |([a, b], cost): &([Node; 2], f64)| {
            let to = if *a == node { *b } else { *a };
            (*a == node || *b == node).then_some((to, *cost))
        };
        let links: Vec<_> = self.links.iter().filter_map(there).collect();
        let Node::Corner(k) = node else { return links };
        let beside = self.beside(k);
        let cost = |(to, places): (usize, [Place; 2])| {
            let (a, b) = (self.corners[k].at, self.corners[to].at);
            let terraces = places.iter().filter(|place| self.comb.step(**place) > 0).count() as f64;
            let aside = ((a[0] + b[0]) / 2. - trunk).abs();
            (Node::Corner(to), long(sub(a, b)) * (1. + 0.02 * aside) + 0.6 * terraces)
        };
        beside.into_iter().map(cost).chain(links).collect()
    }

    /// Brings down the pans beside a way of the light, and those that would hide it as far as needed.
    fn lower(&mut self) {
        let raised: Vec<usize> = (0..self.comb.pans.len()).filter(|k| self.comb.pans[*k].step > 0).collect();
        let ways = || self.lit.iter().filter(|lit| !lit.row);
        let ends = |lit: &Lit| lit.ends.map(|k| self.corners[k].at);
        let aslant = |lit: &Lit| (ends(lit)[0][0] - ends(lit)[1][0]).abs() > 0.1;
        // A way from west to east is hidden from end to end, so there even a flat look has to reach it.
        let runs_east = |lit: &Lit| {
            let many = |k: &usize| ways().filter(|other| aslant(other) && other.ends.contains(k)).count() > 1;
            aslant(lit) && lit.ends.iter().any(many)
        };
        // Points that must be seen, and how far before a pan and beside it for each unit of its height or distance.
        let mut seen: Vec<(Point2, f64, f64)> = Vec::new();
        for lit in ways() {
            let ([a, b], (far, wide)) = (ends(lit), if runs_east(lit) { (3.4, 0.1) } else { (1.6, 0.4) });
            seen.extend([0., 0.5, 1.].map(|s| (lerp(a, b, s), far, wide)));
        }
        for door in &self.doors {
            for k in &door.ends {
                let to = self.corners[*k].at;
                seen.extend((0..=5).map(|s| (lerp(door.flat, to, f64::from(s) / 5.), 1.6, 0.4)));
            }
        }
        let flat: Vec<Place> = ways().flat_map(|lit| lit.places).collect();
        let (reach, half) = (REACH * self.comb.size, WIDE * self.comb.size / 2.);
        for k in &raised {
            let pan = &mut self.comb.pans[*k];
            if flat.contains(&pan.place) {
                pan.step = 0;
            }
            for ([e, n], far, wide) in &seen {
                let d = n - pan.middle[1];
                let beside = (e - pan.middle[0]).abs() < half + wide * d;
                while pan.step > 0 && d > 0. && d < reach + far * pan.high() + 0.4 && beside {
                    pan.step -= 1;
                }
            }
        }
        // Fewer than three raised pans side by side are no terrace.
        let alone = |k: &usize| {
            let (i, j) = self.comb.pans[*k].place;
            let side = |way: i32| (1..).take_while(|n| self.comb.step((i + way * n, j)) > 0).count();
            1 + side(-1) + side(1) < 3
        };
        let alone: Vec<usize> = raised.into_iter().filter(alone).collect();
        alone.into_iter().for_each(|k| self.comb.pans[k].step = 0);
    }

    /// Where a wire joins close to the end of a line, the line ends there.
    fn trim(&mut self, lines: &[Vec<usize>]) {
        for line in lines {
            for back in [false, true] {
                let end = |n: usize| line.get(if back { line.len().wrapping_sub(n + 1) } else { n }).copied();
                let joined =
                    |n: &usize| end(*n).is_some_and(|k| self.corners[k].joints > if *n > 0 { 2 } else { 1 });
                for n in 0..(0..3).find(joined).unwrap_or(0) {
                    let (Some(a), Some(b)) = (end(n), end(n + 1)) else { break };
                    self.lit.retain(|lit| lit.ends != [a, b] && lit.ends != [b, a]);
                    self.corners[a].joints -= 1;
                    self.corners[b].joints -= 1;
                }
            }
        }
    }

    fn draw(&mut self, maker: &mut Maker, runs: &[Vec<usize>]) {
        for Lit { ends: [a, b], places, .. } in std::mem::take(&mut self.lit) {
            let step = places.map(|place| self.comb.step(place)).into_iter().max().unwrap_or(0);
            let ends = [self.spot(a, step), self.spot(b, step)];
            self.wire(maker, [self.corners[a].up, self.corners[b].up], ends, self.corners[a].tile, step);
        }
        for [a, b] in std::mem::take(&mut self.leaps) {
            let ends = [self.spot(a, 0), self.spot(b, 0)];
            self.wire(maker, [self.corners[a].up, self.corners[b].up], ends, self.corners[a].tile, 0);
        }
        for door in std::mem::take(&mut self.doors) {
            for k in door.ends {
                let to = self.spot(k, 0);
                self.wire(maker, [door.up, self.corners[k].up], [door.at, to], door.tile, 0);
            }
        }
        for run in runs {
            let ends = [run[0], run[run.len() - 1]];
            for k in &ends[..run.len().min(2)] {
                let Pan { place, mid, tile, step, .. } = self.comb.pans[*k];
                let Some(corner) = self.corner(place, false) else { continue };
                let Corner { up, tile: from, joints, .. } = self.corners[corner];
                if joints != 1 {
                    continue;
                }
                let into = unit(lerp(up, mid, DIP));
                let tile = tile_at(&self.field.world.tiles, into, Some(tile));
                let ends = [self.spot(corner, step), self.point(into, tile, step)];
                self.wire(maker, [up, into], ends, from, step);
            }
        }
        // Up the steps of the terraces.
        for corner in &self.corners {
            let levels: Vec<u8> = (0..3).filter(|step| corner.levels[usize::from(*step)]).collect();
            for pair in levels.windows(2) {
                let ends = [pair[0], pair[1]].map(|step| self.point(corner.up, corner.tile, step));
                wire(maker, self.field.world, self.field.zone.side, corner.tile, ends, self.only);
            }
        }
    }

    /// The point in space of a corner at a step.
    fn spot(&mut self, k: usize, step: u8) -> Point3 {
        self.corners[k].levels[usize::from(step)] = true;
        self.point(self.corners[k].up, self.corners[k].tile, step)
    }

    fn point(&self, u: Point3, tile: &Tile, step: u8) -> Point3 {
        lying(self.field.world, u, tile, f64::from(step) * STEP)
    }

    /// A straight piece between two directions, cut where it crosses from one tile to the next.
    fn wire(&self, maker: &mut Maker, [u, v]: [Point3; 2], ends: [Point3; 2], by: &'a Tile, step: u8) {
        let (world, side) = (self.field.world, self.field.zone.side);
        match self.field.cut(by, u, v)[..] {
            [(s, _, mid), (t, _, _)] => {
                let mid = self.point(mid, s, step);
                wire(maker, world, side, s, [ends[0], mid], self.only);
                wire(maker, world, side, t, [mid, ends[1]], self.only);
            }
            [(tile, ..)] => wire(maker, world, side, tile, ends, self.only),
            _ => {}
        }
    }
}

/// A point of the light at a height above the ground of a tile.
pub(super) fn lying(world: &World, u: Point3, tile: &Tile, z: f64) -> Point3 {
    mul(u, world.radius / dot(u, tile.ground.up) * (1. + (z + LIE) / world.radius))
}

/// The middle of border k of a tile, where a wire crosses it: its direction, and the point in space. Both tiles get the
/// very same one, so that no line jumps there.
pub(super) fn gate(world: &World, tile: &Tile, k: usize) -> (Point3, Point3) {
    let other = &world.tiles[tile.beside[k]];
    if let Some(back) = other.beside.iter().position(|id| *id == tile.id && other.id < tile.id) {
        return gate(world, other, back);
    }
    let (a, b) = (tile.outline[k], tile.outline[(k + 1) % tile.outline.len()]);
    let up = tile.ground.lift(mul(add(a, b), 0.5));
    (up, lying(world, up, tile, 0.))
}

/// Lays a piece of the net of a side between two points in space.
pub(super) fn wire(maker: &mut Maker, world: &World, side: u8, tile: &Tile, ends: [Point3; 2], only: Only) {
    maker.mesh.lines.push(Line {
        ends: ends.map(small),
        colour: Colour::Owner,
        side,
        below: None,
        only,
        tile: tile.id as u16,
        hide: 0.4,
        least: 0.,
        wall: Some(small(tile.ground.up)),
        along: [0.; 2],
        glows: false,
        mast: false,
        field: world.sites[tile.id].kind == Kind::Panels,
        whole: false,
        net: true,
        turns: false,
        groups: [0; 2],
    });
}

/// Joins groups of nodes by short ways: the first group with the nearest other one, both with the next, and so on.
/// `beside` gives the nodes beside one, and what it costs to go there. What cannot be reached stays alone.
pub(super) fn join<T: Copy + Eq + Hash>(
    groups: &[Vec<T>],
    mut beside: impl FnMut(T) -> Vec<(T, f64)>,
) -> Vec<(T, T)> {
    let Some((first, others)) = groups.split_first() else { return Vec::new() };
    let mut goals: HashMap<T, &Vec<T>> =
        others.iter().flat_map(|group| group.iter().map(move |node| (*node, group))).collect();
    let (mut costs, mut from, mut open) = (HashMap::new(), HashMap::<T, T>::new(), Queue::default());
    let (mut steps, mut joined) = (Vec::new(), first.clone());
    loop {
        // From now on these belong to what is joined, and the search goes on from there.
        for node in joined.drain(..) {
            costs.insert(node, 0.);
            from.remove(&node);
            goals.remove(&node);
            open.push(0., node);
        }
        if goals.is_empty() {
            return steps;
        }
        let Some((low, at)) = open.pop() else { return steps };
        if low > costs[&at] {
            continue;
        }
        if let Some(group) = goals.get(&at) {
            joined.extend(*group);
            let mut node = at;
            while let Some(before) = from.get(&node) {
                steps.push((*before, node));
                joined.push(node);
                node = *before;
            }
            continue;
        }
        for (to, cost) in beside(at) {
            let cost = low + cost;
            if cost < costs.get(&to).copied().unwrap_or(f64::INFINITY) - 1e-9 {
                costs.insert(to, cost);
                from.insert(to, at);
                open.push(cost, to);
            }
        }
    }
}

/// Gives the cheapest entry first. Not the heap of the standard library: which of two equal ways wins is seen.
pub(super) struct Queue<T>(Vec<(f64, T)>);

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T: Copy> Queue<T> {
    pub(super) fn push(&mut self, cost: f64, what: T) {
        let mut i = self.0.len();
        self.0.push((cost, what));
        while i > 0 && self.0[(i - 1) / 2].0 > self.0[i].0 {
            self.0.swap(i, (i - 1) / 2);
            i = (i - 1) / 2;
        }
    }

    pub(super) fn pop(&mut self) -> Option<(f64, T)> {
        let all = &mut self.0;
        let top = (!all.is_empty()).then(|| all.swap_remove(0));
        let (mut i, mut k) = (0, 1);
        while k < all.len() {
            if k + 1 < all.len() && all[k + 1].0 < all[k].0 {
                k += 1;
            }
            if all[i].0 <= all[k].0 {
                break;
            }
            all.swap(i, k);
            (i, k) = (k, 2 * k + 1);
        }
        top
    }
}
