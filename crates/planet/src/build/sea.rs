//! Black water, plates of ice, icebergs. Built once for each map.
//!
//! Close up the ice is a honeycomb finer than the tiles: pale at the shore, blue where it sinks, crowded to a shelf in
//! some bays. From far away it follows the tiles: some of them are frozen, all others open water.

use std::collections::HashSet;

use super::chance::{hash, noise3};
use super::land::under;
use super::materials::Stuff;
use super::mesh::{Maker, Top};
use super::sphere::{
    Cell, Point2, Point3, SEA, Tile, acos, area, cells, clip, dot, length, lerp, mul, sides, split, sub, unit,
};
use super::world::{Kind, World};
use crate::maths::cos;
use crate::{Joints, Only};

/// From far away: so much dark water lies between the land and a plate.
const OPEN: f64 = 2.8;
/// How much of a tile has to be frozen to show as ice from far away.
const FROZEN: f64 = 0.5;
/// Cells of ice for each step of n: 3.9 units wide, ten pixels in the close view.
const FINE: usize = 5;
/// An iceberg shows four pixels of its side.
const TABLE: f64 = 1.9;
/// A plate whose middle is closer to the land would be cut in half.
const CUT: f64 = 1.5;
/// A shelf keeps further away, so that the coast stays dark.
const GAP: f64 = 3.;
/// So far from the land a shelf is pale.
const PALE: f64 = 9.;
/// How far a shelf reaches along the coast and out from it.
const REACH: f64 = 34.;
const WIDE: f64 = 13.;
/// On a planet of `USUAL` tiles: bays with a shelf, icebergs.
const SHELVES: f64 = 10.;
const BERGS: f64 = 12.;
const USUAL: f64 = 642.;

/// What lies on a cell of the sea.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ice {
    /// Crowded in a bay. In the end its plates are thin or a shoal.
    Shelf,
    Shoal,
    Drift,
    Thin,
}

impl Ice {
    fn blue(self) -> bool {
        matches!(self, Ice::Shoal | Ice::Drift)
    }

    fn stuff(self) -> Stuff {
        match self {
            Ice::Shelf | Ice::Shoal => Stuff::Shoal,
            Ice::Drift => Stuff::Drift,
            Ice::Thin => Stuff::Thin,
        }
    }
}

/// The whole sea, for a layer of its own: ice makes room for what stands there at the start and stays as it is during
/// the match. Gives which tiles are frozen, for [`World::planet`].
pub fn sea(world: &World, maker: &mut Maker) -> Vec<bool> {
    let tiles = &world.tiles;
    for tile in tiles.iter().filter(|t| wet(world, t.id)) {
        let top = Top { mid: Some([0., 0., SEA]), ..Top::default() };
        maker.on(tile).face(&at(tile, &tile.outline, SEA), Stuff::Deep, top);
    }
    let cells = cells(FINE * world.n);
    let sea = Sea::new(world, &cells);
    let mut near = sea.freeze();
    sea.fill(maker, &mut near);
    let frozen = sea.plates(maker, &near);
    for (i, cell) in cells.iter().enumerate() {
        let Some(ice) = near[i] else { continue };
        let (number, z) = (maker.number(), SEA + 0.02);
        for (tile, piece) in pieces(tiles, &tiles[sea.tile[i]], cell) {
            if wet(world, tile.id) && area(&piece) >= 0.05 {
                let [x, y] = tile.ground.flatten(cell.up);
                let mid = Some([x, y, z]);
                let top = Top { number, joints: Joints::All, only: Only::Near, mid, ..Top::default() };
                maker.on(tile).face(&at(tile, &piece, z), ice.stuff(), top);
            }
        }
    }
    frozen
}

fn wet(world: &World, id: usize) -> bool {
    world.sites[id].kind == Kind::Sea
}

/// An outline of the ground at another height: tiles still meet without a gap.
fn at(tile: &Tile, outline: &[Point2], z: f64) -> Vec<Point3> {
    let k = (tile.ground.radius + z) / tile.ground.radius;
    outline.iter().map(|[x, y]| [x * k, y * k, z]).collect()
}

/// From cell to cell to the one under a direction.
fn walk(cells: &[Cell], u: Point3, mut from: usize) -> usize {
    loop {
        let nearer = |a: usize, b: usize| if dot(u, cells[b].up) > dot(u, cells[a].up) { b } else { a };
        let next = cells[from].beside.iter().copied().fold(from, nearer);
        if next == from {
            return from;
        }
        from = next;
    }
}

/// The direction of a side of a tile.
fn along((a, b): (Point2, Point2)) -> Point2 {
    let long = length(sub(b, a));
    [(b[0] - a[0]) / long, (b[1] - a[1]) / long]
}

struct Sea<'a> {
    world: &'a World,
    cells: &'a [Cell],
    /// For each cell: the tile below it, its distance from the land, the nearest tile of land.
    tile: Vec<usize>,
    shore: Vec<f64>,
    land: Vec<usize>,
}

impl<'a> Sea<'a> {
    fn new(world: &'a World, cells: &'a [Cell]) -> Self {
        let tiles = &world.tiles;
        let mut last = &tiles[0];
        let below = |cell: &Cell| {
            last = under(tiles, cell.up, last);
            last.id
        };
        let tile: Vec<usize> = cells.iter().map(below).collect();
        // Every cell learns the nearest point of the coast from its neighbours.
        let mut best = vec![(-1., [0.; 3], 0); cells.len()];
        let mut queue = Vec::new();
        let offer =
            |i: usize, u: Point3, land: usize, best: &mut [(f64, Point3, usize)], queue: &mut Vec<usize>| {
                let d = dot(cells[i].up, u);
                if d > best[i].0 {
                    best[i] = (d, u, land);
                    queue.push(i);
                }
            };
        let mut c = 0;
        for t in tiles.iter().filter(|t| wet(world, t.id)) {
            for (e, &k) in t.beside.iter().enumerate().filter(|(_, k)| !wet(world, **k)) {
                let (a, b) = (t.corners[e], t.corners[(e + 1) % t.corners.len()]);
                for i in 0..=6 {
                    let u = unit(lerp(a, b, f64::from(i) / 6.));
                    c = walk(cells, u, c);
                    offer(c, u, k, &mut best, &mut queue);
                }
            }
        }
        let mut next = 0;
        while next < queue.len() {
            let i = queue[next];
            let (_, u, land) = best[i];
            cells[i].beside.iter().for_each(|k| offer(*k, u, land, &mut best, &mut queue));
            next += 1;
        }
        let far = |(i, t): (usize, &usize)| {
            if wet(world, *t) { acos(best[i].0.min(1.)) * world.radius } else { 0. }
        };
        let shore = tile.iter().enumerate().map(far).collect();
        let land = best.iter().map(|b| b.2).collect();
        Self { world, cells, tile, shore, land }
    }

    /// Directions closer than this have a larger product.
    fn cosine(&self, units: f64) -> f64 {
        cos(units / self.world.radius)
    }

    /// 0 to 1, soft spots of that size in units.
    fn cloud(&self, u: Point3, size: f64, seed: i32) -> f64 {
        noise3(mul(u, self.world.radius / size), seed)
    }

    /// Whether the open sea is frozen at a place: wide fields of small plates with winding channels between them, and
    /// some open water.
    fn frozen(&self, u: Point3) -> bool {
        (self.cloud(u, 46., 31) - 0.5).abs() > 0.13 && self.cloud(u, 52., 32) < 0.66
    }

    /// Whether a place lies behind a drill or a base for a viewer in the south. White roofs would dissolve before pale
    /// ice, so there it stays blue.
    fn behind(&self, u: Point3) -> bool {
        let (drill, base) = (self.cosine(46.), self.cosine(56.));
        self.world.tiles.iter().zip(&self.world.sites).any(|(t, site)| {
            let near = match site.kind {
                Kind::Drill => drill,
                Kind::Base => base,
                _ => return false,
            };
            dot(u, t.ground.up) > near && dot(u, t.ground.north) > 0.
        })
    }

    /// The tiles of the sea with the best score above 0, none closer to another than `apart` units.
    fn pick(
        &self,
        from: &[&'a Tile],
        most: usize,
        apart: f64,
        score: impl Fn(&Tile) -> f64,
    ) -> Vec<&'a Tile> {
        let mut list: Vec<(f64, &Tile)> = from.iter().map(|t| (score(t), *t)).filter(|s| s.0 > 0.).collect();
        list.sort_by(|a, b| b.0.total_cmp(&a.0));
        let limit = self.cosine(apart);
        let mut out: Vec<&Tile> = Vec::new();
        for (_, tile) in list {
            if out.len() < most && out.iter().all(|o| dot(o.ground.up, tile.ground.up) < limit) {
                out.push(tile);
            }
        }
        out
    }

    fn water(&self) -> Vec<&'a Tile> {
        self.world.tiles.iter().filter(|t| wet(self.world, t.id)).collect()
    }

    /// How much of the usual planet this one is.
    fn share(&self) -> f64 {
        self.world.tiles.len() as f64 / USUAL
    }

    /// 0 to 1, more near a base.
    fn home(&self, tile: &Tile) -> f64 {
        let bases = self.world.tiles.iter().filter(|t| self.world.sites[t.id].kind == Kind::Base);
        bases.map(|t| (dot(t.ground.up, tile.ground.up) - 0.8) / 0.2).fold(0., f64::max)
    }

    /// On how many sides of a tile there is land.
    fn dry(&self, tile: &Tile) -> usize {
        tile.beside.iter().filter(|k| !wet(self.world, **k)).count()
    }

    /// Where shelves lie: in deep bays, first of all near the bases. Not in straits, or the ice would join two lands.
    fn bays(&self) -> Vec<&'a Tile> {
        let score = |t: &Tile| {
            let ends = |k: usize| {
                let next = t.beside[(k + 1) % t.beside.len()];
                !wet(self.world, t.beside[k]) && wet(self.world, next)
            };
            let land = self.dry(t);
            if land > 1 && (0..t.beside.len()).filter(|k| ends(*k)).count() == 1 && !self.behind(t.ground.up)
            {
                land as f64 + 3. * self.home(t) + hash([t.id as i32, 3])
            } else {
                0.
            }
        };
        self.pick(&self.water(), (SHELVES * self.share()).round() as usize, 62., score)
    }

    /// Whether a shelf may lie on a cell. A coast hides the water behind it from a viewer in the south, so there it has
    /// to start further out.
    fn free(&self, i: usize) -> bool {
        let lower = |a: usize, b: usize| if self.cells[b].up[1] < self.cells[a].up[1] { b } else { a };
        let south = self.cells[i].beside.iter().copied().reduce(lower).unwrap_or(i);
        self.shore[i] > GAP && self.shore[south] > GAP && !self.behind(self.cells[i].up)
    }

    /// How far each cell of a bay lies beyond the edge of its shelf, which comes closer to the land towards both ends.
    fn beyond(&self) -> Vec<Option<f64>> {
        let edge = self.cosine(REACH);
        let mut out: Vec<Option<f64>> = vec![None; self.cells.len()];
        let mut last = 0;
        for bay in self.bays() {
            last = walk(self.cells, bay.ground.up, last);
            let (mut all, mut seen, mut next) = (vec![last], HashSet::from([last]), 0);
            while next < all.len() {
                let i = all[next];
                next += 1;
                let up = self.cells[i].up;
                let v = (dot(bay.ground.up, up) - edge) / (1. - edge);
                if v < 0. {
                    continue;
                }
                all.extend(self.cells[i].beside.iter().filter(|k| seen.insert(**k)));
                if self.shore[i] > CUT {
                    let wide = WIDE * (v * 1.5).min(1.) * (0.75 + 0.5 * self.cloud(up, 16., 3));
                    out[i] = Some(out[i].unwrap_or(99.).min(self.shore[i] - wide));
                }
            }
        }
        out
    }

    /// Smooths the outline of a group: every cell follows most of its neighbours.
    fn calm(
        &self,
        near: &mut [Option<Ice>],
        list: &[usize],
        is: impl Fn(Ice) -> bool,
        ice: Ice,
        may: impl Fn(usize) -> bool,
    ) {
        let turns = |near: &[Option<Ice>], i: usize| {
            let n = self.cells[i].beside.iter().filter(|k| near[**k].is_some_and(&is)).count();
            if near[i].is_some_and(&is) { n < 3 } else { n > 3 && near[i].is_none() && may(i) }
        };
        let turned: Vec<usize> = list.iter().copied().filter(|i| turns(near, *i)).collect();
        for i in turned {
            near[i] = if near[i].is_some() { None } else { Some(ice) };
        }
    }

    /// The ice of the close view, but for what drifts alone.
    fn freeze(&self) -> Vec<Option<Ice>> {
        let mut near: Vec<Option<Ice>> = vec![None; self.cells.len()];
        let beside = |i: usize| self.cells[i].beside.iter().copied();
        let patch = |i: usize, size, seed| self.cloud(self.cells[i].up, size, seed);
        let shelf = |ice| ice == Ice::Shelf;
        let sea: Vec<usize> = (0..self.cells.len()).filter(|i| self.shore[*i] > CUT).collect();
        let out = self.beyond();
        let bay: Vec<usize> = sea.iter().copied().filter(|i| out[*i].is_some()).collect();
        let over = |i: usize| out[i].unwrap_or(0.);
        for &i in &bay {
            if over(i) < 0. && self.free(i) {
                near[i] = Some(Ice::Shelf);
            }
        }
        for _ in 0..3 {
            self.calm(&mut near, &bay, shelf, Ice::Shelf, |i| self.free(i));
        }
        // Blue: around the shelves, along some stretches of the coast, in a few groups out at sea. The sea stays black
        // before spires, whose floor is blue.
        for &i in &sea {
            let d = self.shore[i];
            if near[i].is_some() {
                continue;
            }
            if beside(i).any(|k| near[k].is_some_and(shelf)) {
                near[i] = Some(Ice::Shoal);
            } else if d < 19. && self.world.sites[self.land[i]].kind != Kind::Spires {
                let v = patch(i, 30., 11);
                if v > 0.55 && d < 3. + (v - 0.55) * 36. {
                    near[i] = Some(Ice::Shoal);
                }
            }
            let up = self.cells[i].up;
            let drifts =
                || d > 12. && patch(i, 28., 5) > 0.68 || d > 9. && self.frozen(up) && !self.behind(up);
            if near[i].is_none() && drifts() {
                near[i] = Some(Ice::Drift);
            }
        }
        for _ in 0..3 {
            self.calm(&mut near, &sea, Ice::blue, Ice::Drift, |_| true);
        }
        let coast: Vec<usize> =
            sea.iter().copied().filter(|i| self.shore[*i] < 15. && out[*i].is_none()).collect();
        for &i in &coast {
            let v = patch(i, 17., 12);
            if near[i].is_none() && v > 0.5 && self.shore[i] < 4. + (v - 0.5) * 18. {
                near[i] = Some(Ice::Shoal);
            }
        }
        for _ in 0..2 {
            self.calm(&mut near, &coast, Ice::blue, Ice::Shoal, |_| true);
        }
        for &i in &coast {
            if near[i] == Some(Ice::Shoal) && self.shore[i] < 9. && patch(i, 9., 21) > 0.73 {
                near[i] = Some(Ice::Thin);
            }
        }
        // Outside of a shelf the plates drift apart.
        for &i in &bay {
            let loose = hash([i as i32, 7]) > 0.45 + over(i).max(0.) / 23.;
            if loose && near[i] != Some(Ice::Shelf) && self.free(i) {
                for k in beside(i).chain([i]).filter(|k| out[*k].is_some()) {
                    near[k] = near[k].or(Some(Ice::Shoal));
                }
            }
        }
        for &i in &bay {
            if near[i] == Some(Ice::Shelf) {
                near[i] = Some(if self.shore[i] < PALE { Ice::Thin } else { Ice::Shoal });
            }
        }
        // No pale plate alone.
        for _ in 0..2 {
            let pale = |i: usize| near[i] == Some(Ice::Thin);
            let alone = |i: &usize| pale(*i) && beside(*i).filter(|k| pale(*k)).count() < 2;
            for i in sea.iter().copied().filter(alone).collect::<Vec<_>>() {
                near[i] = Some(Ice::Shoal);
            }
        }
        // No single hole, or the plates around it would be a flower.
        for &i in &sea {
            if near[i].is_none() && beside(i).all(|k| near[k].is_some()) {
                near[i] = Some(Ice::Shoal);
            }
        }
        // No crumbs: a group has at least six plates.
        let mut seen = vec![false; self.cells.len()];
        for &i in &sea {
            if near[i].is_none() || seen[i] {
                continue;
            }
            seen[i] = true;
            let (mut group, mut next) = (vec![i], 0);
            while next < group.len() {
                for k in beside(group[next]) {
                    if near[k].is_some() && !seen[k] {
                        seen[k] = true;
                        group.push(k);
                    }
                }
                next += 1;
            }
            if group.len() < 6 {
                group.into_iter().for_each(|i| near[i] = None);
            }
        }
        near
    }

    /// The open sea is no void: on every third empty tile there is an iceberg or a few plates.
    fn fill(&self, maker: &mut Maker, near: &mut [Option<Ice>]) {
        let mut full = vec![false; self.world.tiles.len()];
        for i in (0..near.len()).filter(|i| near[*i].is_some()) {
            full[self.tile[i]] = true;
        }
        let chance = |t: &Tile| hash([t.id as i32, 6]);
        let void = |t: &Tile| if t.beside.len() == 6 && !full[t.id] { chance(t) + 0.01 } else { 0. };
        let empty = self.pick(&self.water(), usize::MAX, 25., void);
        let far = |t: &Tile| if self.dry(t) > 0 { 0. } else { chance(t) + self.home(t) };
        let bergs = self.pick(&empty, (BERGS * self.share()).ceil() as usize, 50., far);
        for tile in empty {
            if bergs.iter().any(|t| t.id == tile.id) {
                iceberg(maker, tile);
            } else {
                self.drifting(tile).into_iter().for_each(|i| near[i] = Some(Ice::Drift));
            }
        }
        for i in 0..near.len() {
            let hole = near[i].is_none() && self.shore[i] > CUT;
            if hole && self.cells[i].beside.iter().all(|k| near[*k].is_some()) {
                near[i] = Some(Ice::Drift);
            }
        }
    }

    /// Four to seven plates that drift together near the middle of a tile.
    fn drifting(&self, tile: &Tile) -> Vec<usize> {
        let q = |k| hash([tile.id as i32, k, 9]);
        let mut group = vec![walk(self.cells, tile.ground.lift([8. * q(1) - 4., 8. * q(2) - 4.]), 0)];
        let size = 4 + (4. * q(3)) as usize;
        while group.len() < size {
            let close = |i: usize| {
                let beside = self.cells[i].beside.iter().filter(|k| group.contains(k)).count();
                beside as f64 + 2. * hash([i as i32, 10])
            };
            let around = group.iter().flat_map(|i| self.cells[*i].beside.iter().copied());
            let next = around
                .filter(|i| !group.contains(i) && self.shore[*i] > CUT)
                .reduce(|a, b| if close(b) > close(a) { b } else { a });
            let Some(next) = next else { break };
            group.push(next);
        }
        group
    }

    /// The ice from far away: one plate for each tile that is mostly frozen close up, so that nothing competes with the
    /// net of tiles. Gives which tiles have one.
    fn plates(&self, maker: &mut Maker, near: &[Option<Ice>]) -> Vec<bool> {
        let mut share = vec![(0, 0); self.world.tiles.len()];
        for (tile, ice) in self.tile.iter().zip(near) {
            share[*tile].0 += 1;
            share[*tile].1 += usize::from(ice.is_some());
        }
        let sea = self.water();
        let mostly = |(all, ice): (usize, usize)| ice as f64 > all as f64 * FROZEN;
        let mut order: Vec<&Tile> = sea.iter().copied().filter(|t| mostly(share[t.id])).collect();
        let mut frozen = vec![false; self.world.tiles.len()];
        order.iter().for_each(|t| frozen[t.id] = true);
        // Calm fields instead of a chessboard.
        for _ in 0..2 {
            let turns = |t: &&&Tile| {
                let n = t.beside.iter().filter(|k| frozen[**k]).count();
                if frozen[t.id] { n < 2 } else { n > 4 }
            };
            let turned: Vec<&Tile> = sea.iter().filter(turns).copied().collect();
            for tile in turned {
                frozen[tile.id] = !frozen[tile.id];
                if frozen[tile.id] {
                    order.push(tile);
                } else {
                    order.retain(|t| t.id != tile.id);
                }
            }
        }
        for tile in order {
            let z = SEA + 0.02;
            let outline = at(tile, &self.apart(tile), z);
            if outline.len() > 2 {
                let (number, mid) = (maker.number(), Some([0., 0., z]));
                let top = Top { number, only: Only::Far, mid, ..Top::default() };
                maker.on(tile).face(&outline, Stuff::Plate, top);
            }
        }
        frozen
    }

    /// The outline of a tile without a strip of open water along the land. The sea lies lower and is drawn a little
    /// further down the screen, so on the north side of a coast the strip has to be wider to be seen.
    fn apart(&self, tile: &Tile) -> Vec<Point2> {
        let mut rest = tile.outline.clone();
        for ((a, b), &k) in sides(&tile.outline).zip(&tile.beside) {
            let kind = self.world.sites[k].kind;
            if kind == Kind::Sea {
                continue;
            }
            let [u, v] = along((a, b));
            let north = (v * 0.5 + u * 3_f64.sqrt() / 2.).max(0.);
            // Spires are as dark as the ice.
            let wide = OPEN + if kind == Kind::Spires { 1.4 } else { 0. } + 3.4 * north;
            let moved = [a, b].map(|p| [p[0] - v * wide, p[1] + u * wide]);
            rest = clip(&rest, moved[0], moved[1]);
        }
        rest
    }
}

/// The pieces of a cell on the tiles below it. Most cells lie on one tile and need no cutting.
fn pieces<'a>(tiles: &'a [Tile], tile: &'a Tile, cell: &Cell) -> Vec<(&'a Tile, Vec<Point2>)> {
    let up = tile.ground.up;
    let inside = |u: &Point3| {
        let own = dot(*u, up) + 3e-5;
        tile.beside.iter().all(|k| dot(*u, tiles[*k].ground.up) < own)
    };
    if dot(cell.up, up) > cos((tile.room - 2.5) / tile.ground.radius) || cell.corners.iter().all(inside) {
        return vec![(tile, cell.corners.iter().map(|u| tile.ground.flatten(*u)).collect())];
    }
    split(tiles, &cell.corners, Some(tile))
}

/// A table with walls in the directions of its tile, and a piece that broke off.
fn iceberg(maker: &mut Maker, tile: &Tile) {
    let q = |k: usize| hash([tile.id as i32, k as i32, 5]);
    let ways: Vec<Point2> = sides(&tile.outline).map(along).collect();
    let mut table = |[x, y]: Point2, r: f64, seed: usize, high: f64| {
        let mut top = vec![[x + 9., y], [x, y + 9.], [x - 9., y], [x, y - 9.]];
        for (i, [u, v]) in ways.iter().enumerate() {
            let d = r * (0.85 + 0.35 * q(seed + i));
            let a = [x + v * d, y - u * d];
            top = clip(&top, a, [a[0] + u, a[1] + v]);
        }
        let ring = |z| top.iter().map(|[x, y]| [*x, *y, z]).collect();
        let look = Top { number: maker.number(), only: Only::Near, ..Top::default() };
        maker.on(tile).loft(&[ring(SEA), ring(SEA + high)], Stuff::Berg, Some(Stuff::Berg), look);
    };
    let way = ways[(q(1) * ways.len() as f64) as usize];
    table(way.map(|v| -v * 2.), 3.1, 10, TABLE);
    table(way.map(|v| v * 5.), 1.2, 20, 0.8);
}
