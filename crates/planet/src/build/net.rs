//! The light on the ground: one net for each realm, from the base to every drill and into all panels. It crosses a
//! border only at its middle.

use std::collections::{HashMap, HashSet};
use std::f64::consts::FRAC_PI_3;

use super::chance::hash;
use super::city::{Yard, layouts, seen, view, yard};
use super::mesh::Maker;
use super::panels::{Queue, gate, join, wire};
use super::sphere::{Point2, Point3, Tile, add, atan2, dot, length, lerp, mul, sides, sub};
use super::world::{Kind, Site, World, Zone};
use crate::Only;
use crate::maths::{cos, sin};

/// So high above the ground the light lies.
const LIE: f64 = 0.06;
/// Empty land costs more than its length, so the light rather runs through panels.
const BARE: f64 = 1.25;
/// From a border into the pans of a field.
const FIELD: f64 = 3.;
/// The light of a house starts in its yard, so far south of its middle.
const YARD: f64 = 4.5;
/// A border of the base with a house on its middle.
const COVERED: f64 = 40.;
/// What a border costs that the light crosses already: next to nothing, so that a move changes the net only where it must.
const KEPT: f64 = 0.01;

/// What stays of the net from move to move. A new planet needs a new one.
#[derive(Clone, Default)]
pub struct Net {
    /// The layout of each drill, as long as it stands.
    layouts: HashMap<usize, Layout>,
    /// The borders the light crosses, the lower tile first.
    crossed: HashSet<(usize, usize)>,
}

#[derive(Clone)]
struct Layout {
    number: usize,
    /// The borders it was last tried against.
    gates: Vec<usize>,
}

/// Where the light can branch: a house, an empty tile or a field; or the border between two tiles.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Place {
    Tile(usize),
    Field(usize),
    Border(usize, usize),
}

impl Net {
    /// Decides which borders the light crosses, and the layout of new drills. Comes before all builders.
    pub fn plan(&mut self, world: &mut World) {
        let mut crossed = HashSet::new();
        for base in (0..world.tiles.len()).filter(|id| world.sites[*id].kind == Kind::Base) {
            self.realm(world, base, &mut crossed);
        }
        for tile in &world.tiles {
            let lit = |other: &usize| crossed.contains(&(tile.id.min(*other), tile.id.max(*other)));
            let gates = (0..tile.beside.len()).filter(|k| lit(&tile.beside[*k])).collect();
            world.sites[tile.id].gates = gates;
        }
        self.crossed = crossed;
        self.layouts.retain(|id, _| world.sites[*id].kind == Kind::Drill);
        for id in 0..world.tiles.len() {
            if world.sites[id].kind != Kind::Drill {
                continue;
            }
            let gates = world.sites[id].gates.clone();
            let number = match self.layouts.get(&id) {
                // Whoever takes a drill gives it a layout of his race.
                Some(old)
                    if old.number < layouts(world.sites[id].race)
                        && (old.gates == gates || !self.ways(world, id, old.number).lost) =>
                {
                    old.number
                }
                _ => self.layout(world, id),
            };
            self.layouts.insert(id, Layout { number, gates });
            world.sites[id].variant = number;
        }
    }

    /// The shortest net between the base, the drills and the panels of a realm, over its own land and never through spires.
    fn realm(&self, world: &World, base: usize, crossed: &mut HashSet<(usize, usize)>) {
        let mut own = world.realm(base);
        own.sort_unstable();
        let place = |id: usize| match world.sites[id] {
            Site { kind: Kind::Panels, zone: Some(zone), .. } => Place::Field(zone),
            _ => Place::Tile(id),
        };
        let open = |id: &usize| own.binary_search(id).is_ok() && world.sites[*id].kind != Kind::Spires;
        let chart = Chart::new(&yard(world, base, 0, Only::Near), KEEP_BASE[0]);
        let mut ways: HashMap<Place, Vec<(Place, f64)>> = HashMap::new();
        for tile in own.iter().filter(|id| open(id)).map(|id| &world.tiles[*id]) {
            for (k, other) in tile.beside.iter().enumerate() {
                if !open(other) || place(*other) == place(tile.id) {
                    continue;
                }
                let [x, y] = view(middle(tile, k));
                let cost = match world.sites[tile.id].kind {
                    Kind::Empty | Kind::Tower { .. } => BARE * length([x, y]),
                    Kind::Panels => FIELD,
                    Kind::Base if chart.built([x, y]) => COVERED,
                    _ => length([x, y + YARD]),
                };
                let border = (tile.id.min(*other), tile.id.max(*other));
                let cost = if self.crossed.contains(&border) { cost * KEPT } else { cost };
                let (here, there) = (place(tile.id), Place::Border(border.0, border.1));
                ways.entry(here).or_default().push((there, cost));
                ways.entry(there).or_default().push((here, cost));
            }
        }
        let drills = own.iter().filter(|id| world.sites[**id].kind == Kind::Drill).map(|id| Place::Tile(*id));
        let ours = |zone: &Zone| zone.kind == Kind::Panels && own.binary_search(&zone.tiles[0]).is_ok();
        let fields = (0..world.zones.len()).filter(|k| ours(&world.zones[*k])).map(Place::Field);
        let groups: Vec<_> =
            [Place::Tile(base)].into_iter().chain(drills).chain(fields).map(|place| vec![place]).collect();
        for step in join(&groups, |place| ways.get(&place).cloned().unwrap_or_default()) {
            if let (Place::Border(a, b), _) | (_, Place::Border(a, b)) = step {
                crossed.insert((a, b));
            }
        }
    }

    fn ways(&self, world: &World, id: usize, layout: usize) -> Roads {
        roads(world, &world.tiles[id], &yard(world, id, layout, Only::Near), &KEEP_DRILL)
    }

    /// Tries all layouts of a drill. The best has short ways to its borders and does not stand beside its like.
    fn layout(&self, world: &World, id: usize) -> usize {
        let (beside, all) = (&world.tiles[id].beside, layouts(world.sites[id].race));
        let bad = |layout: usize| {
            let like = |k: &&usize| self.layouts.get(k).is_some_and(|other| other.number == layout);
            let near = beside.iter().filter(like).count();
            let next = beside.iter().flat_map(|k| &world.tiles[*k].beside).filter(like).count();
            self.ways(world, id, layout).cost
                + 6. * near as f64
                + next as f64
                + hash([id as i32, layout as i32, all as i32])
        };
        let bads: Vec<f64> = (0..all).map(bad).collect();
        (0..all).min_by(|a, b| bads[*a].total_cmp(&bads[*b])).unwrap_or(0)
    }
}

/// Lays the light on empty land and around the houses. In the panels it lies already.
pub fn build(world: &World, maker: &mut Maker) {
    for tile in &world.tiles {
        let site = &world.sites[tile.id];
        let lay: fn(&World, &Tile, &mut Maker) = match site.kind {
            _ if site.gates.is_empty() => continue,
            Kind::Empty => cross,
            Kind::Base | Kind::Drill | Kind::Tower { .. } => around,
            _ => continue,
        };
        let look = (site.kind, site.variant, site.side, site.race, &site.gates);
        let key = format!("net {} {} {look:?}", world.n, tile.id);
        maker.keep(&key, |maker| lay(world, tile, maker));
    }
}

/// From border to border over the middle of an empty tile.
fn cross(world: &World, tile: &Tile, maker: &mut Maker) {
    through(world, tile, maker, Only::Both);
}

fn through(world: &World, tile: &Tile, maker: &mut Maker, only: Only) {
    let (site, mid) = (&world.sites[tile.id], tile.ground.at([0., 0., LIE]));
    for k in &site.gates {
        wire(maker, world, site.side, tile, [gate(world, tile, *k).1, mid], only);
    }
}

/// From the foot of the light of a house to its borders. A base has other houses far away than near.
fn around(world: &World, tile: &Tile, maker: &mut Maker) {
    let site = &world.sites[tile.id];
    let looks: &[(Only, &[Keep])] = match site.kind {
        Kind::Base => &[(Only::Near, &KEEP_BASE), (Only::Far, &KEEP_BASE)],
        // From far away all of them stand behind the middle of the tile.
        Kind::Tower { .. } => {
            through(world, tile, maker, Only::Far);
            &[(Only::Near, &KEEP_BASE)]
        }
        _ => &[(Only::Both, &KEEP_DRILL)],
    };
    for (only, keep) in looks {
        let yard = yard(world, tile.id, site.variant, *only);
        let ways = roads(world, tile, &yard, keep).ways;
        let doors: Vec<(Point2, Point3)> =
            site.gates.iter().map(|k| (view(middle(tile, *k)), gate(world, tile, *k).1)).collect();
        // Both tiles of a border share one point in space.
        let at = |p: Point2| {
            let door = doors.iter().find(|(door, _)| *door == p);
            door.map_or_else(|| tile.ground.at(seen(p, LIE)), |(_, at)| *at)
        };
        for [a, b] in pieces(&ways) {
            wire(maker, world, site.side, tile, [at(a), at(b)], *only);
        }
    }
}

/// The straight pieces of some ways. One on which another way starts is cut there, so that both share that point.
fn pieces(ways: &[Vec<Point2>]) -> Vec<[Point2; 2]> {
    let mut all: Vec<[Point2; 2]> =
        ways.iter().flat_map(|way| way.windows(2).map(|pair| [pair[0], pair[1]])).collect();
    for start in ways.iter().map(|way| way[0]) {
        let on = all.iter().position(|[a, b]| {
            let (way, to) = (sub(*b, *a), sub(start, *a));
            let l = length(way);
            let along = (way[0] * to[0] + way[1] * to[1]) / l;
            along > 0.01 && along < l - 0.01 && turn(way, to).abs() / l < 0.01
        });
        if let Some(k) = on {
            let [a, b] = all[k];
            all.splice(k..=k, [[a, start], [start, b]]);
        }
    }
    all
}

/// The middle of a border on the ground of a tile.
fn middle(tile: &Tile, k: usize) -> Point3 {
    let [x, y] = mul(add(tile.outline[k], tile.outline[(k + 1) % tile.outline.len()]), 0.5);
    [x, y, 0.]
}

fn turn(a: Point2, b: Point2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

// ---- around the houses

/// How a wire keeps away from walls: so far beside one, and so far before or behind it, for the ground is seen aslant.
#[derive(Clone, Copy)]
struct Keep {
    side: f64,
    depth: f64,
    /// So close to the foot of its light it may come nearer.
    near: f64,
    /// The same at the middle of a border.
    door: f64,
    /// So far it stays away from the borders.
    edge: f64,
    /// So many steps it runs straight on from there.
    lead: i32,
    /// How long a step is.
    step: f64,
}

/// Right along the walls.
const TIGHT: Keep = Keep { side: 0., depth: 0., near: 2.2, door: 2.2, edge: 0.2, lead: 2, step: 0.5 };
/// Partly behind a wall: the last choice, where a house stands on the edge of a small tile.
const BEHIND: Keep = Keep { side: -0.5, depth: -0.5, edge: 0.05, ..TIGHT };
/// Below the edge of a dish that hangs over the snow.
const BELOW: Keep = Keep { side: -1.8, depth: -1.8, ..BEHIND };
/// The first is the rule. Where it leaves no way, the next one counts.
const KEEP_DRILL: [Keep; 4] = [
    Keep { side: 0.95, depth: 1.3, near: 2.2, door: 0., edge: 0.9, lead: 2, step: 1. },
    Keep { side: 0.45, depth: 0.45, near: 2.2, door: 0., edge: 0.9, lead: 2, step: 1. },
    TIGHT,
    BEHIND,
];
const KEEP_BASE: [Keep; 4] = [
    Keep { side: 0.45, depth: 0.45, near: 1.3, door: 0., edge: 0.9, lead: 3, step: 1. },
    TIGHT,
    BEHIND,
    BELOW,
];

/// The ground of a tile from above, in cells: how high it is built on, or too close to that.
struct Chart {
    high: Vec<f64>,
    /// Behind a house for a viewer in the south.
    hidden: Vec<bool>,
}

const CELL: f64 = 0.4;
/// How many cells there are to a side.
const CELLS: usize = 66;

fn cell(v: f64) -> usize {
    (v / CELL + CELLS as f64 / 2.).clamp(0., CELLS as f64 - 1.) as usize
}

impl Chart {
    fn new(yard: &Yard, keep: Keep) -> Self {
        let mut chart = Self { high: vec![0.; CELLS * CELLS], hidden: vec![false; CELLS * CELLS] };
        for (shape, high) in &yard.solids {
            let twice: f64 = sides(shape).map(|(a, b)| turn(a, b)).sum();
            if twice.abs() < 0.05 {
                continue; // a wall
            }
            // For each side x, y, c: x u + y v + c is above 0 inside of it, and outside as long as it is too close.
            let line = |(a, b): (Point2, Point2)| {
                let [u, v] = mul(sub(b, a), twice.signum() / length(sub(b, a)).max(1e-9));
                [-v, u, v * a[0] - u * a[1] + length([v * keep.side, u * keep.depth]) * keep.side.signum()]
            };
            let lines: Vec<Point3> = sides(shape).map(line).collect();
            let range = |i: usize, more: f64| {
                let ends =
                    shape.iter().map(|p| p[i]).fold((99_f64, -99_f64), |(a, b), v| (a.min(v), b.max(v)));
                cell(ends.0 - more)..=cell(ends.1 + more)
            };
            for j in range(1, keep.depth) {
                for i in range(0, keep.side) {
                    let at = [i, j].map(|k| (k as f64 + 0.5 - CELLS as f64 / 2.) * CELL);
                    let old = &mut chart.high[j * CELLS + i];
                    if *old < *high && lines.iter().all(|l| dot(*l, [at[0], at[1], 1.]) > 0.) {
                        *old = *high;
                    }
                }
            }
        }
        for i in 0..CELLS {
            let mut cover = 0_f64;
            for k in (0..CELLS).map(|j| j * CELLS + i) {
                cover = chart.high[k].max(cover - CELL * 0.7);
                chart.hidden[k] = chart.high[k] == 0. && cover > 0.3;
            }
        }
        chart
    }

    fn built(&self, [x, y]: Point2) -> bool {
        self.high[cell(y) * CELLS + cell(x)] > 0.
    }

    fn hidden(&self, [x, y]: Point2) -> bool {
        self.hidden[cell(y) * CELLS + cell(x)]
    }
}

/// What a bend of 60 degrees costs, and one of 120, in units of length.
const BEND: f64 = 3.;
const SHARP: f64 = 9.;
/// What it costs to go by a looser rule.
const LOOSE: f64 = 20.;
/// So far from the foot of a light a way goes, in each of the six directions of the tile.
const FAR: f64 = 16.;
const MOVE: [(i32, i32); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];

/// A place on the way, and the direction from there on.
type State = (i32, i32, usize);

struct Roads {
    /// Each from the foot, or from another way, to a border.
    ways: Vec<Vec<Point2>>,
    cost: f64,
    /// Whether houses stand in all ways to a border.
    lost: bool,
}

/// Where a way can start: a state, its cost, and the point before it if there is one.
type Start = (State, f64, Option<Point2>);

/// The ways of the light from the foot of a house to the borders it crosses, in the six directions of the tile. One wire
/// leaves the foot; all others branch off from it.
fn roads(world: &World, tile: &Tile, yard: &Yard, keeps: &[Keep]) -> Roads {
    let outline: Vec<Point2> = tile.outline.iter().map(|[x, y]| view([*x, *y, 0.])).collect();
    let all = |k: usize| view(middle(tile, k));
    let angles: Vec<f64> = (0..outline.len()).map(all).map(|[x, y]| atan2(y, x) * 6.).collect();
    let sum = |of: fn(f64) -> f64| angles.iter().map(|a| of(*a)).sum::<f64>();
    let first = atan2(sum(sin), sum(cos)) / 6.;
    let six = std::array::from_fn(|k| {
        let a = first + k as f64 * FRAC_PI_3;
        [cos(a), sin(a)]
    });
    let doors: Vec<Point2> = world.sites[tile.id].gates.iter().map(|k| all(*k)).collect();
    let mut open = doors.clone();
    let mut roads = Roads { ways: Vec::new(), cost: 0., lost: false };
    let mut branches: Vec<Start> = Vec::new();
    for (looser, keep) in keeps.iter().enumerate() {
        if open.is_empty() {
            break;
        }
        let finer = (keeps[looser.saturating_sub(1)].step / keep.step) as i32;
        branches.iter_mut().for_each(|((i, j, _), ..)| (*i, *j) = (*i * finer, *j * finer));
        let map = Map::new(&outline, &doors, yard, six, *keep);
        while let Some(found) =
            map.search(if branches.is_empty() { map.starts() } else { branches.clone() }, &open)
        {
            open.retain(|door| Some(door) != found.way.last());
            roads.cost += found.cost + looser as f64 * LOOSE;
            branches.extend(map.branches(&found.places));
            roads.ways.push(found.way);
            if open.is_empty() {
                break;
            }
        }
    }
    for door in open {
        // Straight on, and the houses hide it.
        roads.lost = true;
        roads.cost += 1000.;
        roads.ways.push(vec![yard.foot, door]);
    }
    roads
}

struct Map<'a> {
    outline: &'a [Point2],
    foot: Point2,
    doors: &'a [Point2],
    ways: [Point2; 6],
    chart: Chart,
    keep: Keep,
    /// So many places lie to each side of the foot.
    n: i32,
    prices: Vec<Option<f64>>,
}

struct Found {
    way: Vec<Point2>,
    places: Vec<State>,
    cost: f64,
}

impl<'a> Map<'a> {
    fn new(outline: &'a [Point2], doors: &'a [Point2], yard: &Yard, ways: [Point2; 6], keep: Keep) -> Self {
        let chart = Chart::new(yard, keep);
        let n = (FAR / keep.step) as i32;
        let mut map = Self { outline, foot: yard.foot, doors, ways, chart, keep, n, prices: Vec::new() };
        let places = (-n..=n).flat_map(|i| (-n..=n).map(move |j| (i, j)));
        map.prices = places.map(|place| map.reckon(place)).collect();
        map
    }

    fn index(&self, (i, j, d): State) -> usize {
        ((i + self.n) * (2 * self.n + 1) + j + self.n) as usize * 6 + d
    }

    fn point(&self, (i, j): (i32, i32)) -> Point2 {
        let [a, b] = [i, j].map(|v| f64::from(v) * self.keep.step);
        add(self.foot, add(mul(self.ways[0], a), mul(self.ways[1], b)))
    }

    fn blocked(&self, p: Point2) -> bool {
        let close = |door: &Point2| length(sub(p, *door)) < self.keep.door;
        self.chart.built(p) && length(sub(p, self.foot)) > self.keep.near && !self.doors.iter().any(close)
    }

    /// What a step onto a place costs, if one can go there.
    fn price(&self, (i, j): (i32, i32)) -> Option<f64> {
        if i.abs() > self.n || j.abs() > self.n { None } else { self.prices[self.index((i, j, 0)) / 6] }
    }

    fn reckon(&self, place: (i32, i32)) -> Option<f64> {
        let p = self.point(place);
        let inside =
            |(a, b): (Point2, Point2)| turn(sub(b, a), sub(p, a)) / length(sub(b, a)) > self.keep.edge;
        if place == (0, 0) || !sides(self.outline).all(inside) || self.blocked(p) {
            return None;
        }
        let wall = |way: &Point2| self.chart.built(add(p, mul(*way, 1.1)));
        let close = length(sub(p, self.foot)) > 3. && self.ways.iter().any(wall);
        let more = if self.chart.hidden(p) { 0.5 } else { 0. } + if close { 0.8 } else { 0. };
        Some(self.keep.step * (1. + more))
    }

    fn free(&self, a: Point2, b: Point2) -> bool {
        let l = length(sub(b, a));
        (1..(l / CELL).ceil() as i32).all(|k| !self.blocked(lerp(a, b, f64::from(k) * CELL / l)))
    }

    /// The ways out of the foot: some steps towards the viewer, or one to the side.
    fn starts(&self) -> Vec<Start> {
        let mut starts = Vec::new();
        for (steps, least, cost) in [(self.keep.lead, 0.4, 0.), (1, -0.2, 5.)] {
            for (d, (x, y)) in MOVE.into_iter().enumerate().filter(|(d, _)| -self.ways[*d][1] >= least) {
                let end = (x * steps, y * steps);
                let prices: Option<f64> = (1..=steps).map(|n| self.price((n * x, n * y))).sum();
                if let Some(price) = prices.filter(|_| self.free(self.foot, self.point(end))) {
                    starts.push(((end.0, end.1, d), cost + price, Some(self.foot)));
                }
            }
        }
        starts
    }

    /// From every place of a way to the sides.
    fn branches(&self, places: &[State]) -> Vec<Start> {
        let mut out = Vec::new();
        for (k, (i, j, d)) in places.iter().enumerate() {
            let (mut x, mut y) = places.get(k.wrapping_sub(1)).map_or((*i, *j), |last| (last.0, last.1));
            loop {
                out.extend([1, 2, 4, 5].map(|side| ((x, y, (d + side) % 6), 1.5, None)));
                if (x, y) == (*i, *j) {
                    break;
                }
                (x, y) = (x + MOVE[*d].0, y + MOVE[*d].1);
            }
        }
        out
    }

    /// From a state to a border: straight, or with one bend and then straight out through its middle.
    fn out(&self, (i, j, d): State, door: Point2) -> Option<(f64, Option<Point2>)> {
        let (p, ahead, across) = (self.point((i, j)), self.ways[d], mul(door, 1. / length(door)));
        let to = sub(door, p);
        let way = length(to);
        if way > 1.5 && turn(ahead, to).abs() < 0.12 * way && ahead[0] * to[0] + ahead[1] * to[1] > 0. {
            return Some((way, None));
        }
        let w = turn(ahead, across);
        let (x, y) = (turn(to, across) / w, turn(ahead, to) / w);
        if w.abs() < 0.5 || x < 0. || y < 1. {
            return None;
        }
        let bend = if ahead[0] * across[0] + ahead[1] * across[1] < 0.2 { SHARP } else { BEND };
        Some((x + y + bend + if y < 2. { 1. } else { 0. }, Some(add(p, mul(ahead, x)))))
    }

    /// The cheapest way from some starts to one of the borders.
    fn search(&self, starts: Vec<Start>, doors: &[Point2]) -> Option<Found> {
        let mut costs: Vec<(f64, Option<State>)> = vec![(f64::INFINITY, None); self.prices.len() * 6];
        let mut open = Queue::default();
        // No way is shorter than the straight one, so places on the way to a border come first.
        let rest = |(i, j, _): State| {
            let p = self.point((i, j));
            doors.iter().map(|door| length(sub(*door, p))).fold(f64::INFINITY, f64::min)
        };
        let put = |open: &mut Queue<State>, costs: &mut Vec<(f64, Option<State>)>, to, cost, from| {
            if cost < costs[self.index(to)].0 - 1e-6 {
                costs[self.index(to)] = (cost, from);
                open.push(cost + rest(to), to);
            }
        };
        for (state, cost, _) in &starts {
            put(&mut open, &mut costs, *state, *cost, None);
        }
        let mut best: Option<(f64, State, Option<Point2>, Point2)> = None;
        while let Some((least, state)) = open.pop() {
            let most = best.map_or(f64::INFINITY, |best| best.0);
            if least >= most {
                break;
            }
            let cost = costs[self.index(state)].0;
            if least > cost + rest(state) + 1e-6 {
                continue;
            }
            let (i, j, d) = state;
            let p = self.point((i, j));
            for door in doors {
                let Some((more, mid)) = self.out(state, *door) else { continue };
                let most = best.map_or(f64::INFINITY, |best| best.0);
                let free =
                    || mid.map_or(self.free(p, *door), |mid| self.free(p, mid) && self.free(mid, *door));
                if cost + more < most && free() {
                    best = Some((cost + more, state, mid, *door));
                }
            }
            for side in [0, 1, 5, 2, 4] {
                // On, or a bend with at least two steps after it.
                let e = (d + side) % 6;
                let (x, y) = MOVE[e];
                let one = (i + x, j + y);
                let Some(price) = self.price(one).filter(|_| self.free(p, self.point(one))) else { continue };
                if side == 0 {
                    put(&mut open, &mut costs, (one.0, one.1, d), cost + price, Some(state));
                } else if let Some(next) = self.price((i + 2 * x, j + 2 * y)) {
                    let bend = if side % 4 == 1 { BEND } else { SHARP };
                    put(
                        &mut open,
                        &mut costs,
                        (i + 2 * x, j + 2 * y, e),
                        cost + price + next + bend,
                        Some(state),
                    );
                }
            }
        }
        let (cost, last, mid, door) = best?;
        let mut places = vec![last];
        while let Some(before) = costs[self.index(places[places.len() - 1])].1 {
            places.push(before);
        }
        places.reverse();
        let root = starts.iter().find(|start| start.0 == places[0]).and_then(|start| start.2);
        let mut way: Vec<Point2> = root.into_iter().collect();
        for (k, (i, j, d)) in places.iter().enumerate() {
            // Only the points where it bends.
            if k + 1 == places.len() || places[k + 1].2 != *d || (k == 0 && root.is_none()) {
                way.push(self.point((*i, *j)));
            }
        }
        way.extend(mid);
        way.push(door);
        way.dedup_by(|a, b| length(sub(*a, *b)) < 1e-6);
        Some(Found { way, places, cost })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::world::{Race, Stand};

    #[test]
    fn a_wire_finds_the_light_of_each_race_from_every_border() {
        const N: usize = 6;
        for (name, race) in Race::ALL {
            let towers = [false, true].map(|high| (Kind::Tower { high }, &KEEP_BASE));
            for (kind, keeps) in
                [(Kind::Base, &KEEP_BASE), (Kind::Drill, &KEEP_DRILL)].into_iter().chain(towers)
            {
                let stands = vec![Stand { kind, side: 1, unit: None }; 10 * N * N + 2];
                let mut world = World::of(N, &stands, [race; 4]);
                for id in (0..world.tiles.len()).step_by(19) {
                    world.sites[id].gates = (0..world.tiles[id].beside.len()).collect();
                    let yard = yard(&world, id, 0, Only::Near);
                    let roads = roads(&world, &world.tiles[id], &yard, keeps);
                    // Right before the light the wire goes straight.
                    let close = |k| length(sub(view(middle(&world.tiles[id], k)), yard.foot)) < 1.5;
                    let close = (0..world.tiles[id].beside.len()).any(close);
                    assert!(!roads.lost || close, "{name}, {kind:?} on tile {id}: a wire ends at a wall");
                }
            }
        }
    }
}
