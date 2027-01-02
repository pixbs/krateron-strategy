//! The view of the sun: how far towards it the first thing lies, on a grid that covers what the picture shows.

use crate::maths::floor;
use crate::raster::{Corner, quad, triangle};
use crate::scene::Run;
use crate::sight::{Ground, Sight};
use crate::{Head, Mesh, Point, Vec3};

/// So many more cells than pixels lie on a unit. With fewer the edges of the shadows get ragged.
const FINER: f32 = 1.2;

/// So many cells of a row are filled at a time, those behind its end without effect: most rows are shorter than ten, and
/// to stop at the right cell takes longer than to go on.
const BLOCK: usize = 4;
/// Farther than anything. Its four bytes are the same, so a map full of it is made at once.
const NOTHING: f32 = f32::from_bits(0xfefe_fefe);

#[derive(Default)]
pub struct ShadowMap {
    width: i32,
    height: i32,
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

/// Fills a row of a map so many cells wide.
fn fill(width: i32, cells: &mut [f32]) -> impl FnMut(i32, i32, f32, f32, usize) {
    move |y, x, start, step, count| {
        let from = y as usize * width as usize + x as usize;
        let (blocks, _) = cells[from..from + count.next_multiple_of(BLOCK)].as_chunks_mut::<BLOCK>();
        let mut at: [f32; BLOCK] = std::array::from_fn(|k| k as f32);
        for block in blocks {
            for (cell, at) in block.iter_mut().zip(&mut at) {
                let high = start + step * *at;
                *cell = if (*at < count as f32) & (high > *cell) { high } else { *cell };
                *at += BLOCK as f32;
            }
        }
    }
}

impl ShadowMap {
    /// `again`: nothing but figures and what turns moved since the last picture. From the second time on the rest is not drawn anew.
    pub fn draw(&mut self, sight: &Sight, again: bool) {
        if again && !self.below.is_empty() {
            self.cells.copy_from_slice(&self.below);
        } else {
            self.start(sight);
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
    fn start(&mut self, sight: &Sight) {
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
        self.cells.clear();
        self.cells.resize((self.width * self.height) as usize + BLOCK, NOTHING);

        for mesh in sight.scene.layers {
            self.throw(sight, mesh, false);
        }
    }

    /// Whether the sun reaches anything on a tile.
    fn reaches(&self, sight: &Sight, tile: &Ground) -> bool {
        tile.up.dot(self.sun) > -tile.reach / sight.radius
    }

    /// What the moving parts of a mesh throw, or what the rest does.
    fn throw(&mut self, sight: &Sight, mesh: &Mesh, moves: bool) {
        let (width, height) = (self.width as f32, self.height as f32);
        let throws: Vec<bool> = sight
            .tiles
            .iter()
            .map(|tile| {
                let (at, reach) = (self.place(tile.mid), tile.reach * self.scale);
                self.reaches(sight, tile)
                    && at.x > -reach
                    && at.x < width + reach
                    && at.y > -reach
                    && at.y < height + reach
            })
            .collect();
        let thrown = |run: &&Run| {
            run.moves == moves && throws[run.tile] && !run.only.hides(sight.tiles[run.tile].near)
        };
        let runs = mesh.runs(&sight.scene.planet.materials).iter().filter(thrown);
        let faces = |run: &Run| mesh.faces[run.first..][..run.count].iter();
        for (face, figure) in runs.flat_map(|run| faces(run).map(|face| (face, run.figure))) {
            let material = &sight.scene.planet.materials[usize::from(face.material)];
            // the faces of a closed body that look away from the sun throw its whole shadow; what is loose lies in its own
            let to_sun = face.normal.dot(self.sun);
            let needed = if face.shut { to_sun > 0. } else { material.soft || material.loose || to_sun < 0. };
            if !needed || material.ghost || material.needle {
                continue;
            }
            let points = &mesh.points[face.first as usize..][..usize::from(face.count)];
            let place = |p: &Point| if figure { sight.grown(p.at, face.mid) } else { p.at };
            if let (true, [a, b, c, d]) = (figure || face.shut, points) {
                let corners = [a, b, c, d].map(|p| self.corner(place(p)));
                quad(self.width, self.height, corners, fill(self.width, &mut self.cells));
                continue;
            }
            let (first, mut last) = (self.corner(place(&points[0])), self.corner(place(&points[1])));
            for point in &points[2..] {
                let next = self.corner(place(point));
                triangle(self.width, self.height, [first, last, next], fill(self.width, &mut self.cells));
                last = next;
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
        let mut row = fill(self.width, &mut self.cells);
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
        let (x, y) = ((at.x as i32).clamp(0, self.width - 1), (at.y as i32).clamp(0, self.height - 1));
        cells[(y * self.width + x) as usize] <= at.high
    }

    /// Whether more than half of the light arrives, between the four cells around the place.
    pub fn mostly_lit(&self, at: Sunspot) -> bool {
        let (x, y) = (at.x - 0.5, at.y - 0.5);
        let (i, j) = (floor(x).clamp(0, self.width - 2), floor(y).clamp(0, self.height - 2));
        let below = (j * self.width + i) as usize;
        let above = below + self.width as usize;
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
