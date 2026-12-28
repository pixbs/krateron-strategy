//! Short lines where white tiles meet, so that one sees where a tile ends.

use super::mesh::{Maker, Stroke};
use super::sphere::{length, lerp, sub};
use super::world::{Kind, Race, World};
use crate::{Colour, Only};

/// Units along the border, and above the snow.
const LONG: f64 = 2.6;
const HIGH: f64 = 0.08;

/// The ticks at the corners of all tiles. They are part of the land: nothing that rises or falls takes them along.
pub fn ticks(world: &World, maker: &mut Maker) {
    let white = |id: usize| !matches!(world.sites[id].kind, Kind::Sea | Kind::Spires);
    let side = |id: usize| world.sites[id].side;
    let look = Stroke {
        colour: Colour::Glacier,
        only: Only::Near,
        wall: Some([0., 0., 1.]),
        hide: 1.2,
        ..Stroke::default()
    };
    for tile in world.tiles.iter().filter(|tile| white(tile.id)) {
        let n = tile.beside.len();
        let beside = |k: usize| tile.beside[k % n];
        // Two tiles share an edge: one of them draws it. Between two sides their borders show it already.
        let draws = |at: usize| tile.id < at && white(at) && side(tile.id) == side(at);
        let joined = |id: usize| {
            let (one, other) = (&world.sites[tile.id], &world.sites[id]);
            one.kind == Kind::Panels && other.kind == Kind::Panels && one.side == other.side
        };
        for k in (0..n).filter(|k| draws(beside(*k))) {
            let [a, b] = [k, k + 1].map(|i| tile.outline[i % n]);
            for (from, to, third) in [(a, b, beside(k + n - 1)), (b, a, beside(k + 1))] {
                // The rows of a field run on over the borders of its tiles. Pans leave room for the ticks.
                let runs_on = joined(beside(k)) && joined(third) && world.sites[tile.id].race != Race::Basalt;
                if white(third) && !runs_on {
                    let end = lerp(from, to, LONG / length(sub(to, from)));
                    maker.on(tile).line(&[from, end].map(|[x, y]| [x, y, HIGH]), look);
                }
            }
        }
    }
}
