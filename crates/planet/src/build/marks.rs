//! What the game says about tiles: whose land it is, what is chosen, where a tap does something. All of it is lines, for
//! a face knows only the side of its own tile; a tile flashes in the colour of its owner. What is chosen and the dark tiles
//! are colours over the picture: [`super::Globe::paint`].

use std::ops::Range;

use super::materials::Stuff;
use super::mesh::{Maker, Stroke, Top};
use super::sphere::{Point2, Tile, inset, length, lerp, sides, sub};
use super::world::World;
use crate::Colour;

/// Tiles by their ids.
#[derive(Clone, Debug, Default)]
pub struct Marks {
    /// Lines in the colour of `side` run from its border inwards.
    pub chosen: Option<usize>,
    pub side: u8,
    /// Where it can go: these tiles stay bright, with one outline around all of them. Unless there are none every other
    /// tile is dark.
    pub reach: Vec<usize>,
    /// The one of them under a finger or the pointer: a line within its border.
    pub aim: Option<usize>,
    /// What the key under a finger means, or where the keyboard is: two thin rings of night.
    pub named: Option<usize>,
    /// Their border is 3 pixels wide.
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

/// The lines in a chosen tile, as parts of the way from its border to its middle: how thick the first one is, the gap
/// between two, and where they end. On a small tile so many pixels at least.
const THICK: [f32; 2] = [0.08, 2.];
const GAP: [f32; 2] = [0.028, 1.];
const ENDS: [f32; 2] = [0.27, 6.];
/// Pixels of its border that always have the colour.
const EDGE: f32 = 2.;
/// Seconds until a line lies where the one before it lay, and in how many steps it goes there.
const PULSE: f32 = 0.8;
const STEPS: usize = 48;
/// How thick the line in the tile under a finger is. At the rim of the planet it still has to show beside the outline.
const AIM: [f32; 2] = [0.2, 4.];

/// The lines of a chosen tile in pixels from its border, thinner and thinner. `room`: pixels to its middle. `time`: they
/// go inwards; none: they stand still.
pub fn lines(room: f32, time: Option<f32>) -> Vec<Range<f32>> {
    let [thick, gap, ends] = [THICK, GAP, ENDS].map(|[part, least]| (part * room).max(least));
    let wide = |at: f32| (thick * (1. - at / ends)).max(1.);
    let gone = time.map_or(STEPS / 2, |time| ((time / PULSE).fract() * STEPS as f32) as usize);
    let mut lines = vec![0. ..EDGE];
    let mut at = 0.;
    for step in 1.. {
        // slower where they are thin, so that the gaps stay as they are
        at += (wide(at) + gap) / STEPS as f32;
        if at >= ends {
            break;
        }
        if step % STEPS == gone {
            let from = at - wide(at);
            // it leaves the border as a whole: no gap is narrower than a pixel
            lines.push(if from < EDGE + 1. { 0. } else { from }..at);
        }
    }
    lines
}

/// The line of the tile under a finger.
pub fn rim(room: f32) -> Vec<Range<f32>> {
    vec![0. ..(AIM[0] * room).max(AIM[1])]
}

/// Borders and marks. `scale`: pixels per unit, [`crate::Camera::scale`], for all that is wider than one pixel. `open`:
/// tiles whose border is still on its way.
pub fn marks(world: &World, maker: &mut Maker, marks: &Marks, scale: f64, open: &[usize]) {
    for &id in &marks.flash {
        let tile = &world.tiles[id];
        let plate: Vec<_> = tile.outline.iter().map(|[x, y]| [*x, *y, HIGH]).collect();
        maker.on(tile).face(&plate, Stuff::Glow, Top::default());
    }
    let lit = |id: usize| marks.reach.contains(&id) || marks.chosen == Some(id);
    // where the outline of all that is lit runs there is no second line
    let edge = |a: usize, b: usize| !marks.reach.is_empty() && lit(a) != lit(b);
    for id in (0..world.tiles.len()).filter(|id| world.sites[*id].side > 0 && !open.contains(id)) {
        let wide = if marks.realm.contains(&id) { WIDE } else { 1 };
        for i in 0..wide {
            border(world, maker, id, BORDER + f64::from(i) / FINE / scale, &|beside| !edge(id, beside));
        }
    }
    let look = Stroke { side: marks.side, ..ground() };
    for id in (0..world.tiles.len()).filter(|id| !marks.reach.is_empty() && lit(*id)) {
        for i in 0..WIDE {
            outline(world, maker, id, &lit, f64::from(i) / FINE / scale, look);
        }
        // One thin line where two of them meet, or white tiles would be one. Between two sides runs their border.
        let (tile, side) = (&world.tiles[id], |id: usize| world.sites[id].side);
        for (k, (a, b)) in sides(&tile.outline).enumerate() {
            let next = tile.beside[k];
            if id < next && lit(next) && side(id) == side(next) {
                let thin = Stroke { colour: Colour::Glacier, ..ground() };
                maker.on(tile).line(&[a, b].map(|[x, y]| [x, y, HIGH]), thin);
            }
        }
    }
    for (id, pixels) in marks.named.iter().flat_map(|id| [(*id, 0.), (*id, 2.2)]) {
        ring(world, maker, id, RING + pixels / scale);
    }
}

/// A line on the ground, in the colour of the owner.
fn ground() -> Stroke {
    Stroke { wall: Some([0., 0., 1.]), hide: 1.2, ..Stroke::default() }
}

/// A ring of night around a tile.
fn ring(world: &World, maker: &mut Maker, id: usize, inside: f64) {
    let tile = &world.tiles[id];
    maker.on(tile);
    for (a, b) in sides(&inset(&tile.outline, inside)) {
        let look = Stroke { colour: Colour::Night, ..ground() };
        maker.line(&[a, b].map(|[x, y]| [x, y, HIGH]), look);
    }
}

/// Each edge of a tile that is not shared with one of its own, so far inside, from where it meets the next to where it
/// ends.
fn edges(tile: &Tile, inside: f64, own: impl Fn(usize) -> bool) -> Vec<(usize, [Point2; 2])> {
    let (n, outline) = (tile.beside.len(), &tile.outline);
    let own = |k: usize| own(tile.beside[k % n]);
    let inner = inset(outline, inside);
    // where the next tile goes on, both meet on the border between them
    let meet = |a: Point2, b: Point2| lerp(a, b, inside / COS_30 / length(sub(b, a)));
    let edge = |k: usize| {
        let [before, a, b, after] = [k + n - 1, k, k + 1, k + 2].map(|i| outline[i % n]);
        let from = if own(k + n - 1) { meet(a, before) } else { inner[k] };
        let to = if own(k + 1) { meet(b, after) } else { inner[(k + 1) % n] };
        (tile.beside[k], [from, to])
    };
    (0..n).filter(|k| !own(*k)).map(edge).collect()
}

/// The piece of a tile in the outline of all that is lit.
fn outline(
    world: &World,
    maker: &mut Maker,
    id: usize,
    lit: &impl Fn(usize) -> bool,
    inside: f64,
    look: Stroke,
) {
    let tile = &world.tiles[id];
    maker.on(tile);
    for (_, ends) in edges(tile, inside, lit) {
        maker.line(&ends.map(|[x, y]| [x, y, HIGH]), look);
    }
}

/// The piece of a tile in the outline of its realm, each edge with as many cuts as the side has sides before it.
/// `shows`: whether there is one towards this tile.
fn border(world: &World, maker: &mut Maker, id: usize, inside: f64, shows: &impl Fn(usize) -> bool) {
    let (tile, side) = (&world.tiles[id], world.sites[id].side);
    let cuts = f64::from(side - 1);
    let gap = [0., 1. / 4., 1. / 6., 1. / 8.][usize::from(side - 1)];
    let piece = (1. - cuts * gap) / (cuts + 1.);
    maker.on(tile);
    let edges = edges(tile, inside, |beside| world.sites[beside].side == side);
    for (_, [from, to]) in edges.into_iter().filter(|(beside, _)| shows(*beside)) {
        for i in 0..side {
            let start = f64::from(i) * (piece + gap);
            let ends = [start, start + piece].map(|t| lerp(from, to, t)).map(|[x, y]| [x, y, HIGH]);
            maker.line(&ends, ground());
        }
    }
}
