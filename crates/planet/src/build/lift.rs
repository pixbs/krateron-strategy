//! Tiles that stand up because a tap takes them.

use super::land::{FOOT, at};
use super::marks::Marks;
use super::materials::Stuff;
use super::mesh::{Maker, Top};
use super::world::{Kind, World};
use crate::{Mesh, Tile};

/// How high they stand after the first step and after the second, and the seconds between the two.
pub const STEPS: [f32; 2] = [2., 4.];
pub const PAUSE: f32 = 0.083;

/// What is lower than this stays where it is: the foot of a cliff and the water before it.
const LOW: f32 = -1.;
/// So far a wall goes on below the ground beside it before it leans back to the foot of a cliff.
const UNDER: f64 = -0.4;

/// Whether a tap takes the tile.
pub fn rises(marks: &Marks, id: usize) -> bool {
    marks.rings.contains(&id) || marks.hits.contains(&id)
}

/// Walls of basalt from the ground up to the edge of each raised tile. A coast has its cliff, which [`lift`] pulls up; a
/// crack between the two is closed.
pub fn walls(world: &World, tiles: &[Tile], maker: &mut Maker) {
    for (tile, high) in world.tiles.iter().zip(tiles).map(|(tile, it)| (tile, f64::from(it.raised))) {
        let n = tile.outline.len();
        let coast = |k: usize| world.sites[tile.beside[k % n]].kind == Kind::Sea;
        maker.on(tile);
        for k in (0..n).filter(|k| high > 0. && !coast(*k)) {
            let ends = [k, (k + 1) % n].map(|k| tile.outline[k]);
            let [foot, ground, top] = [
                ends.map(|p| at(tile, p, FOOT)),
                ends.map(|[x, y]| [x, y, UNDER]),
                ends.map(|[x, y]| [x, y, high]),
            ];
            for (low, up) in [(foot, ground), (ground, top)] {
                maker.face(&[low[0], low[1], up[1], up[0]], Stuff::Rock, Top::default());
            }
            for (i, _) in [k + n - 1, k + 1].into_iter().enumerate().filter(|(_, side)| coast(*side)) {
                maker.face(&[foot[i], ground[i], top[i]], Stuff::LandDark, Top::default());
            }
        }
    }
}

/// Moves all that lies on the raised tiles up.
pub fn lift(mesh: &mut Mesh, tiles: &[Tile]) {
    if tiles.iter().all(|tile| tile.raised == 0.) {
        return;
    }
    let way = |tile: u16| {
        let tile = &tiles[usize::from(tile)];
        (tile.raised > 0.).then(|| (tile.up * tile.raised, tile.raised))
    };
    for face in &mut mesh.faces {
        let Some((up, by)) = way(face.tile) else { continue };
        let points = &mut mesh.points[face.first as usize..][..usize::from(face.count)];
        let mut risen = 0.;
        for point in points.iter_mut().filter(|point| point.height > LOW) {
            (point.at, point.height) = (point.at + up, point.height + by);
            risen += 1.;
        }
        face.mid = face.mid + up * (risen / points.len() as f32);
    }
    for line in &mut mesh.lines {
        let Some((up, _)) = way(line.tile) else { continue };
        let tile = &tiles[usize::from(line.tile)];
        // the water line at the foot of a cliff stays
        if line.ends[0].dot(tile.up) > tile.mid.dot(tile.up) + LOW {
            line.ends = line.ends.map(|end| end + up);
        }
    }
    for (at, tile) in mesh
        .panes
        .iter_mut()
        .map(|pane| (&mut pane.at, pane.tile))
        .chain(mesh.stamps.iter_mut().map(|stamp| (&mut stamp.at, stamp.tile)))
        .chain(
            mesh.heads.iter_mut().flat_map(|head| [(&mut head.feet, head.tile), (&mut head.neck, head.tile)]),
        )
    {
        if let Some((up, _)) = way(tile) {
            *at = *at + up;
        }
    }
}
