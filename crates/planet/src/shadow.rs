//! The view of the sun: how far towards it the first thing lies, on a grid that covers what the picture shows.

use crate::maths::floor;
use crate::raster::{Corner, quad, triangle};
use crate::scene::{Part, Run};
use crate::sight::{Ground, Sight};
use crate::solid::Solids;
use crate::{Head, Mesh, Point, Vec3};

/// So many more cells than pixels lie on a unit. With fewer the edges of the shadows get ragged.
const FINER: f32 = 1.2;

/// So many cells of a row are filled at a time, those behind its end without effect: most rows are shorter than ten, and
/// to stop at the right cell takes longer than to go on.
const BLOCK: usize = 4;
/// Farther than anything. Its four bytes are the same, so a map full of it is made at once.
const NOTHING: f32 = f32::from_bits(0xfefe_fefe);

/// Units from the middle of a face to the places where `look` asks for its light, and from the feet of a figure.
const ASKED: f32 = 0.7;
const ASKED_ABOVE: f32 = 7.5;

#[derive(Default)]
pub struct ShadowMap {
    /// Of a grid over all tiles that can be in the picture.
    width: i32,
    height: i32,
    /// The part of it that the picture asks for. Only that is kept.
    window: Window,
    cells: Vec<f32>,
    /// The same without what moves; empty if nobody asked for them again.
    below: Vec<f32>,
    /// Cells per unit.
    scale: f32,
    /// The lower left cell, counted from the middle of the planet.
    from: [f32; 2],
    right: Vec3,
    up: Vec3,
    sun: Vec3,
}

/// A place as the sun sees it: in cells, and how far towards the sun.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sunspot {
    pub x: f32,
    pub y: f32,
    pub high: f32,
}

/// Cells from the first to the one behind the last.
#[derive(Clone, Copy, Debug, Default)]
struct Window {
    from: [i32; 2],
    to: [i32; 2],
}

impl Window {
    fn width(&self) -> usize {
        (self.to[0] - self.from[0]) as usize
    }

    fn holds(&self, other: &Self) -> bool {
        (0..2).all(|i| self.from[i] <= other.from[i] && other.to[i] <= self.to[i])
    }

    /// Whether a shape with these corners may cover a cell that is kept.
    fn meets(&self, corners: &[Corner]) -> bool {
        let meets = |i: usize, at: fn(&Corner) -> f32| {
            // a cell of room, for a corner lies on a finer grid than a number
            let (from, to) = (self.from[i] as f32 - 1., self.to[i] as f32 + 1.);
            corners.iter().any(|c| at(c) > from) && corners.iter().any(|c| at(c) < to)
        };
        meets(0, |c| c.x) && meets(1, |c| c.y)
    }

    /// The nearest cell that is kept, with so many of them side by side.
    fn near(&self, x: i32, y: i32, wide: i32) -> (i32, i32) {
        (x.clamp(self.from[0], self.to[0] - wide), y.clamp(self.from[1], self.to[1] - wide))
    }

    /// The place of a cell of the grid among those that are kept.
    fn place(&self, x: i32, y: i32) -> usize {
        ((y - self.from[1]) * (self.to[0] - self.from[0]) + x - self.from[0]) as usize
    }

    /// Fills a row of the grid, as far as it is kept if not `all` of it is.
    fn fill(self, all: bool, cells: &mut [f32]) -> impl FnMut(i32, i32, f32, f32, usize) {
        move |y, x, start, step, count| {
            let (mut first, mut last) = (0, count as i32);
            if !all {
                (first, last) = (first.max(self.from[0] - x), last.min(self.to[0] - x));
                if first >= last || y < self.from[1] || y >= self.to[1] {
                    return;
                }
            }
            let (from, count) = (self.place(x + first, y), (last - first) as usize);
            // what lies farther from its tile than it may is left out
            let Some(row) = cells.get_mut(from..from + count.next_multiple_of(BLOCK)) else { return };
            let (blocks, _) = row.as_chunks_mut::<BLOCK>();
            let (mut at, last) = (first as f32, last as f32);
            let high = |at: f32, k: usize| start + step * (at + k as f32);
            let [blocks @ .., end] = blocks else { return };
            for block in blocks {
                for (k, cell) in block.iter_mut().enumerate() {
                    *cell = if high(at, k) > *cell { high(at, k) } else { *cell };
                }
                at += BLOCK as f32;
            }
            for (k, cell) in end.iter_mut().enumerate() {
                *cell = if (at + (k as f32) < last) & (high(at, k) > *cell) { high(at, k) } else { *cell };
            }
        }
    }
}

impl ShadowMap {
    /// `again`: nothing but figures and what turns moved since the last picture. From the second time on the rest is not drawn anew.
    pub fn draw(&mut self, sight: &Sight, solids: &Solids, again: bool) {
        if again && !self.below.is_empty() && self.window.holds(&self.asked(sight, solids, true)) {
            self.cells.copy_from_slice(&self.below);
        } else {
            self.start(sight, solids);
            self.below.clear();
            if again || sight.tiles.iter().any(|tile| tile.turns) {
                self.below.extend_from_slice(&self.cells);
            }
        }
        if let Some(mesh) = sight.scene.layers.last() {
            self.throw(sight, mesh, true);
        }
    }

    /// The shadows of all but what moves.
    fn start(&mut self, sight: &Sight, solids: &Solids) {
        let camera = sight.camera;
        self.scale = camera.scale + FINER;
        self.sun = camera.sun;
        self.right = camera.up.cross(camera.sun).unit();
        self.up = camera.sun.cross(self.right);
        self.from = [0.; 2];

        let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
        for tile in sight.tiles.iter().filter(|t| t.seen && self.reaches(sight, t)) {
            let (spot, reach) = (self.place(tile.mid), tile.reach * self.scale);
            for (i, v) in [spot.x, spot.y].into_iter().enumerate() {
                low[i] = low[i].min(v - reach);
                high[i] = high[i].max(v + reach);
            }
        }
        let size = |i: usize| (high[i] - low[i]).max(2.) as i32;
        (self.from, self.width, self.height) = (low, size(0), size(1));
        self.window = self.asked(sight, solids, false);
        let rows = (self.window.to[1] - self.window.from[1]) as usize;
        self.cells.clear();
        self.cells.resize(self.window.width() * rows + BLOCK, NOTHING);

        for mesh in sight.scene.layers {
            self.throw(sight, mesh, false);
        }
    }

    /// The cells where `look` may ask for the light of what is drawn, or only of what moves.
    fn asked(&self, sight: &Sight, solids: &Solids, moves: bool) -> Window {
        let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
        let around = |p: Vec3, reach: f32| {
            let (spot, reach) = (self.place(p), reach * self.scale + 1.5);
            [[spot.x - reach, spot.y - reach], [spot.x + reach, spot.y + reach]]
        };
        for (tile, drawn) in solids.groups(moves) {
            // most tiles lie in the middle of what is known already, with all that they carry
            let tile = &sight.tiles[tile];
            let [from, to] = around(tile.mid, tile.reach + ASKED_ABOVE);
            if (0..2).all(|i| low[i] <= from[i] && to[i] <= high[i]) {
                continue;
            }
            let mut add = |p: Vec3, reach: f32| {
                let [from, to] = around(p, reach);
                (low, high) = ([0, 1].map(|i| low[i].min(from[i])), [0, 1].map(|i| high[i].max(to[i])));
            };
            for drawn in drawn {
                let mesh = sight.scene.layers[usize::from(drawn.layer)];
                let face = &mesh.faces[drawn.face as usize];
                let material = &sight.scene.planet.materials[usize::from(face.material)];
                add(face.mid, if material.part == Part::Figure { ASKED_ABOVE } else { ASKED });
                if material.soft {
                    let points = &mesh.points[face.first as usize..];
                    let second = usize::from(drawn.second);
                    [0, second, second + 1].iter().for_each(|k| add(points[*k].at, ASKED));
                }
            }
        }
        // two cells at least, for a place between them
        let size = [self.width, self.height];
        let from = std::array::from_fn(|i| (low[i] as i32).clamp(0, size[i] - 2));
        Window { from, to: std::array::from_fn(|i| (high[i] as i32 + 1).clamp(from[i] + 2, size[i])) }
    }

    /// Whether the sun reaches anything on a tile.
    fn reaches(&self, sight: &Sight, tile: &Ground) -> bool {
        tile.up.dot(self.sun) > -tile.reach / sight.radius
    }

    /// What the moving parts of a mesh throw, or what the rest does.
    fn throw(&mut self, sight: &Sight, mesh: &Mesh, moves: bool) {
        let [from, to] = [self.window.from, self.window.to].map(|cell| cell.map(|v| v as f32));
        // whether a tile throws something on it, and whether all of that lies within
        let (throws, within): (Vec<bool>, Vec<bool>) = sight
            .tiles
            .iter()
            .map(|tile| {
                let (at, reach) = (self.place(tile.mid), tile.reach * self.scale);
                let at = [at.x, at.y];
                let some = (0..2).all(|i| at[i] > from[i] - reach && at[i] < to[i] + reach);
                let all = (0..2).all(|i| at[i] > from[i] + reach && at[i] < to[i] - reach);
                (some && self.reaches(sight, tile), all)
            })
            .unzip();
        let last = sight.scene.layers.last().is_some_and(|last| std::ptr::eq(*last, mesh));
        let thrown = |run: &&Run| {
            let under = !last && sight.tiles[run.tile].under;
            run.moves == moves && !under && throws[run.tile] && !run.only.hides(sight.tiles[run.tile].near)
        };
        let runs = mesh.runs(&sight.scene.planet.materials).iter().filter(thrown);
        let faces = |run: &Run| mesh.faces[run.first..][..run.count].iter();
        for (face, run) in runs.flat_map(|run| faces(run).map(move |face| (face, run))) {
            let figure = run.figure;
            let material = &sight.scene.planet.materials[usize::from(face.material)];
            // the faces of a closed body that look away from the sun throw its whole shadow; what is loose lies in its own
            let to_sun = face.normal.dot(self.sun);
            let needed = if face.shut { to_sun > 0. } else { material.soft || material.loose || to_sun < 0. };
            if !needed || material.ghost || material.needle {
                continue;
            }
            let points = &mesh.points[face.first as usize..][..usize::from(face.count)];
            let place = |p: &Point| if figure { sight.grown(p.at, face.mid) } else { p.at };
            let all = within[run.tile];
            if let (true, [a, b, c, d]) = (figure || face.shut, points) {
                let corners = [a, b, c, d].map(|p| self.corner(place(p)));
                if all || self.window.meets(&corners) {
                    quad(self.width, self.height, corners, self.window.fill(all, &mut self.cells));
                }
                continue;
            }
            let (first, mut last) = (self.corner(place(&points[0])), self.corner(place(&points[1])));
            for point in &points[2..] {
                let corners = [first, last, self.corner(place(point))];
                if all || self.window.meets(&corners) {
                    triangle(self.width, self.height, corners, self.window.fill(all, &mut self.cells));
                }
                last = corners[2];
            }
        }
        for head in mesh.heads.iter().filter(|head| moves && throws[usize::from(head.tile)]) {
            self.round(sight, head);
        }
    }

    /// A head throws a round shadow, as a ball does.
    fn round(&mut self, sight: &Sight, head: &Head) {
        let radius = Head::RADIUS * sight.big * head.wide;
        let up = sight.tiles[usize::from(head.tile)].up;
        let at = self.place(sight.grown(head.neck, head.feet) + up * radius * (1. - 2. * head.sunk));
        let reach = radius * self.scale;
        let mut row = self.window.fill(false, &mut self.cells);
        for y in floor(at.y - reach + 0.5).max(0)..floor(at.y + reach + 0.5).min(self.height) {
            let half = (reach * reach - (y as f32 + 0.5 - at.y).powi(2)).max(0.).sqrt();
            let from = floor(at.x - half + 0.5).max(0);
            let to = floor(at.x + half + 0.5).min(self.width);
            if from < to {
                row(y, from, at.high, 0., (to - from) as usize);
            }
        }
    }

    fn corner(&self, p: Vec3) -> Corner {
        let Sunspot { x, y, high } = self.place(p);
        Corner { x, y, value: high }
    }

    pub fn place(&self, p: Vec3) -> Sunspot {
        Sunspot {
            x: p.dot(self.right) * self.scale - self.from[0],
            y: p.dot(self.up) * self.scale - self.from[1],
            high: p.dot(self.sun),
        }
    }

    pub fn lit(&self, p: Vec3) -> bool {
        self.light(&self.cells, p)
    }

    /// Whether it would be lit without what moves. Only where a tower turns somewhere.
    pub fn lit_below(&self, p: Vec3) -> bool {
        self.light(&self.below, p)
    }

    fn light(&self, cells: &[f32], p: Vec3) -> bool {
        let at = self.place(p);
        let (x, y) = self.window.near(at.x as i32, at.y as i32, 1);
        cells[self.window.place(x, y)] <= at.high
    }

    /// Whether more than half of the light arrives, between the four cells around the place.
    pub fn mostly_lit(&self, at: Sunspot) -> bool {
        let (x, y) = (at.x - 0.5, at.y - 0.5);
        // cut, not rounded down: both are the same for a place that is kept
        let (i, j) = self.window.near(x as i32, y as i32, 2);
        let below = self.window.place(i, j);
        let above = below + self.window.width();
        let rows = [&self.cells[below..below + 2], &self.cells[above..above + 2]];
        let lit = [rows[0][0], rows[0][1], rows[1][0], rows[1][1]].map(|cell| cell <= at.high);
        if lit[0] == lit[1] && lit[1] == lit[2] && lit[2] == lit[3] {
            return lit[0];
        }
        let (u, v) = (x - i as f32, y - j as f32);
        let parts = [(1. - u) * (1. - v), u * (1. - v), (1. - u) * v, u * v];
        lit.iter().zip(parts).filter(|(lit, _)| **lit).map(|(_, part)| part).sum::<f32>() > 0.5
    }
}
