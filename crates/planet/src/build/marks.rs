//! What the game says about tiles: whose land it is, what is chosen, where a tap does something. All of it is lines, for
//! a face knows only the side of its own tile; a tile flashes in the colour of its owner.

use super::lift::rises;
use super::materials::Stuff;
use super::mesh::{Maker, Stroke, Top};
use super::sphere::{Point2, add, inset, length, lerp, mul, sides, sub};
use super::world::World;
use crate::Colour;

/// Tiles by their ids.
#[derive(Clone, Debug, Default)]
pub struct Marks {
    /// Two thin rings of night.
    pub chosen: Option<usize>,
    /// What the key under a finger means: the same rings.
    pub named: Option<usize>,
    /// A tap takes it: the tile stands up, with a rim in the colour of `side`.
    pub rings: Vec<usize>,
    pub side: u8,
    /// A tap takes something of a rival: the same, and a tick from each edge inwards.
    pub hits: Vec<usize>,
    /// Beside the chosen unit and closed to it: lines of shade across the tile.
    pub guarded: Vec<usize>,
    /// Where a rival's chosen unit can go; `side` is his: the corners of a frame in his colour.
    pub theirs: Vec<usize>,
    /// Own land to walk to: the corners of a frame in shade.
    pub stones: Vec<usize>,
    /// The chosen realm: its border is 3 pixels wide.
    pub realm: Vec<usize>,
    /// Its ground takes the colour of its owner.
    pub flash: Vec<usize>,
    /// What is built here stands without its light.
    pub idle: Vec<usize>,
}

/// So high above the ground they lie.
const HIGH: f64 = 0.08;
/// How far inside the edge of a tile a border runs, and a ring.
const BORDER: f64 = 0.9;
const RING: f64 = 1.9;
/// The same for a frame.
const FRAME: f64 = 2.4;
/// So much of an edge each corner of a frame has.
const CORNER: f64 = 1. / 3.;
/// The way of a tick from the edge to the middle.
const TICK: f64 = 0.36;
/// Between two lines across a guarded tile, and from its edge to where they end.
const APART: f64 = 2.4;
const FREE: f64 = 1.6;
const COS_30: f64 = 0.866_025_403_784_438_6;
/// Lines for three pixels, and how many of them go into one. Lines end on whole pixels, so fewer leave holes.
const WIDE: i32 = 17;
const FINE: f64 = 8.;
/// Every other line of a rim lies so many pixels aside.
const ASIDE: f64 = 0.4;
/// Pixels from the edge of a raised tile to what lies within its rim.
const RIM: f64 = 5.;

/// Borders and marks. `scale`: pixels per unit, [`crate::Camera::scale`], for all that is wider than one pixel. `open`:
/// tiles whose border is still on its way.
pub fn marks(world: &World, maker: &mut Maker, marks: &Marks, scale: f64, open: &[usize]) {
    for &id in &marks.flash {
        let tile = &world.tiles[id];
        let plate: Vec<_> = tile.outline.iter().map(|[x, y]| [*x, *y, HIGH]).collect();
        maker.on(tile).face(&plate, Stuff::Glow, Top::default());
    }
    for id in (0..world.tiles.len()).filter(|id| world.sites[*id].side > 0 && !open.contains(id)) {
        let wide = if marks.realm.contains(&id) { WIDE } else { 1 };
        // on a raised tile the rim comes first
        let inside = if rises(marks, id) { RIM / scale } else { BORDER };
        for i in 0..wide {
            border(world, maker, id, inside + f64::from(i) / FINE / scale);
        }
    }
    let look = Stroke { side: marks.side, ..ground() };
    let shade = Stroke { colour: Colour::Shade, ..ground() };
    for &id in marks.rings.iter().chain(&marks.hits) {
        // or two rims side by side would be one
        ring(world, maker, id, 0., 0., shade);
        for i in 0..WIDE {
            // where a line jumps aslant to the next pixels it leaves holes; the one beside it does not
            let aside = f64::from(i % 2) * ASIDE / scale;
            ring(world, maker, id, (1. + f64::from(i) / FINE) / scale, aside, look);
        }
    }
    for &id in &marks.hits {
        sight(world, maker, id, scale, look);
    }
    for &id in &marks.guarded {
        hatch(world, maker, id, shade);
    }
    for (ids, look) in [(&marks.stones, shade), (&marks.theirs, look)] {
        ids.iter().for_each(|id| frame(world, maker, *id, look));
    }
    for (id, pixels) in marks.chosen.iter().chain(&marks.named).flat_map(|id| [(*id, 0.), (*id, 2.2)]) {
        ring(world, maker, id, RING + pixels / scale, 0., Stroke { colour: Colour::Night, ..ground() });
    }
}

/// A line on the ground, in the colour of the owner.
fn ground() -> Stroke {
    Stroke { wall: Some([0., 0., 1.]), hide: 1.2, ..Stroke::default() }
}

/// Around a tile. `aside`: so far each side of it is moved along itself.
fn ring(world: &World, maker: &mut Maker, id: usize, inside: f64, aside: f64, look: Stroke) {
    let tile = &world.tiles[id];
    maker.on(tile);
    for (a, b) in sides(&inset(&tile.outline, inside)) {
        let by = mul(sub(b, a), aside / length(sub(b, a)));
        maker.line(&[a, b].map(|p| add(p, by)).map(|[x, y]| [x, y, HIGH]), look);
    }
}

/// A tick from the middle of each edge inwards, as wide as the rim.
fn sight(world: &World, maker: &mut Maker, id: usize, scale: f64, look: Stroke) {
    let tile = &world.tiles[id];
    maker.on(tile);
    for (a, b) in sides(&tile.outline) {
        let (mid, way) = (lerp(a, b, 0.5), mul(sub(b, a), 1. / length(sub(b, a))));
        for i in 0..WIDE {
            let aside = mul(way, f64::from(i - WIDE / 2) / FINE / scale);
            let ends = [mid, mul(mid, 1. - TICK)].map(|p| add(p, aside)).map(|[x, y]| [x, y, HIGH]);
            maker.line(&ends, look);
        }
    }
}

/// Lines across a tile.
fn hatch(world: &World, maker: &mut Maker, id: usize, look: Stroke) {
    let tile = &world.tiles[id];
    let line = inset(&tile.outline, FREE);
    maker.on(tile);
    for i in -5..=5 {
        let over = |[x, y]: Point2| x * 0.5 + y * COS_30 - f64::from(i) * APART;
        let cut = |(a, b): (Point2, Point2)| {
            let (from, to) = (over(a), over(b));
            ((from < 0.) != (to < 0.)).then(|| lerp(a, b, from / (from - to)))
        };
        let ends: Vec<_> = sides(&line).filter_map(cut).map(|[x, y]| [x, y, HIGH]).collect();
        maker.line(&ends, look);
    }
}

/// The corners of a frame.
fn frame(world: &World, maker: &mut Maker, id: usize, look: Stroke) {
    let tile = &world.tiles[id];
    let line = inset(&tile.outline, FRAME);
    let n = line.len();
    maker.on(tile);
    for k in 0..n {
        let [before, at, after] = [k + n - 1, k, k + 1].map(|i| line[i % n]);
        let ends = [lerp(at, before, CORNER), at, lerp(at, after, CORNER)];
        maker.line(&ends.map(|[x, y]| [x, y, HIGH]), look);
    }
}

/// The piece of a tile in the outline of its realm, each edge with as many cuts as the side has sides before it.
fn border(world: &World, maker: &mut Maker, id: usize, inside: f64) {
    let (tile, side) = (&world.tiles[id], world.sites[id].side);
    let (n, outline) = (tile.beside.len(), &tile.outline);
    let own = |k: usize| world.sites[tile.beside[k % n]].side == side;
    let inner = inset(outline, inside);
    // where the next tile goes on, both meet on the border between them
    let meet = |a: Point2, b: Point2| lerp(a, b, inside / COS_30 / length(sub(b, a)));
    let cuts = f64::from(side - 1);
    let gap = [0., 1. / 4., 1. / 6., 1. / 8.][usize::from(side - 1)];
    let piece = (1. - cuts * gap) / (cuts + 1.);
    maker.on(tile);
    for k in (0..n).filter(|k| !own(*k)) {
        let [before, a, b, after] = [k + n - 1, k, k + 1, k + 2].map(|i| outline[i % n]);
        let from = if own(k + n - 1) { meet(a, before) } else { inner[k] };
        let to = if own(k + 1) { meet(b, after) } else { inner[(k + 1) % n] };
        for i in 0..side {
            let start = f64::from(i) * (piece + gap);
            let ends = [start, start + piece].map(|t| lerp(from, to, t)).map(|[x, y]| [x, y, HIGH]);
            maker.line(&ends, ground());
        }
    }
}
