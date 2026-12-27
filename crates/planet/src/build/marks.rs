//! What the game says about tiles: whose land it is, what is chosen, where a tap does something. All of it is lines, for
//! a face knows only the side of its own tile; a stone has no side, and a tile flashes in the colour of its owner.

use super::materials::Stuff;
use super::mesh::{Maker, Stroke, Top};
use super::sphere::{Point2, inset, length, lerp, sub};
use super::units::{pair, spot};
use super::world::World;
use crate::Colour;

/// Tiles by their ids.
#[derive(Clone, Debug, Default)]
pub struct Marks {
    /// Two thin rings of night.
    pub chosen: Option<usize>,
    /// A tap does something: a ring in the colour of `side`.
    pub rings: Vec<usize>,
    pub side: u8,
    /// A tap takes something of a rival.
    pub hits: Vec<usize>,
    /// Beside the chosen unit and closed to it.
    pub guarded: Vec<usize>,
    /// Where a rival's chosen unit can go; `side` is his.
    pub theirs: Vec<usize>,
    /// Own land to walk to: a stone of shade.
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
const COS_30: f64 = 0.866_025_403_784_438_6;
/// Lines for three pixels, and how many of them go into one. Lines end on whole pixels, so fewer leave holes.
const WIDE: i32 = 17;
const FINE: f64 = 8.;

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
        for i in 0..wide {
            border(world, maker, id, BORDER + f64::from(i) / FINE / scale);
        }
    }
    let look = Stroke { side: marks.side, ..ground() };
    // On his own land he only walks.
    let (walked, taken): (Vec<usize>, Vec<usize>) =
        marks.theirs.iter().partition(|id| world.sites[**id].side == marks.side);
    let rings = marks.rings.iter().chain(&marks.hits).chain(&taken);
    for (&id, i) in rings.flat_map(|id| (0..WIDE).map(move |i| (id, i))) {
        ring(world, maker, id, RING + f64::from(i) / FINE / scale, look);
    }
    for &id in marks.stones.iter().chain(&walked) {
        stone(world, maker, id);
    }
    for (id, pixels) in marks.chosen.iter().flat_map(|id| [(*id, 0.), (*id, 2.2)]) {
        ring(world, maker, id, RING + pixels / scale, Stroke { colour: Colour::Night, ..ground() });
    }
}

/// A line on the ground, in the colour of the owner.
fn ground() -> Stroke {
    Stroke { wall: Some([0., 0., 1.]), hide: 1.2, ..Stroke::default() }
}

fn ring(world: &World, maker: &mut Maker, id: usize, inside: f64, look: Stroke) {
    let tile = &world.tiles[id];
    let line = inset(&tile.outline, inside);
    let points: Vec<_> = line.iter().chain(&line[..1]).map(|[x, y]| [*x, *y, HIGH]).collect();
    maker.on(tile).line(&points, look);
}

/// A stone of shade where a unit would stand.
fn stone(world: &World, maker: &mut Maker, id: usize) {
    let [near, far] = pair("stone");
    maker.on(&world.tiles[id]).stamp(spot(world, id), near, far);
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
