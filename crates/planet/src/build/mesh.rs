//! The maker of meshes: faces, lines, windows, and pieces kept from the last time.

use std::collections::HashMap;

use super::acts::Stance;
use super::materials::Stuff;
use super::sphere::{Ground, Point2, Point3, Tile, add, length, mul, sub, unit};
use super::world::small;
use crate::{Colour, Drawing, Face, Head, Joints, Line, Mesh, Only, Pane, Point, Stamp, Vec3};

/// More about a face, above all about a top.
#[derive(Clone, Copy, Debug, Default)]
pub struct Top {
    /// From [`Maker::number`].
    pub number: u16,
    pub joints: Joints,
    pub paving: bool,
    pub only: Only,
    /// Whose light counts for the whole face, if not that of its own middle.
    pub mid: Option<Point3>,
}

/// How a line looks. The words are those of [`Line`].
#[derive(Clone, Copy, Debug)]
pub struct Stroke {
    pub colour: Colour,
    pub side: u8,
    pub below: Option<Colour>,
    pub only: Only,
    pub hide: f64,
    pub least: f64,
    /// In the frame of the tile; `[0, 0, 1]` is a line on the ground.
    pub wall: Option<Point3>,
    /// How far it is from the start of a longer way.
    pub start: f64,
    pub glows: bool,
    pub mast: bool,
    pub field: bool,
    pub whole: bool,
    pub net: bool,
}

impl Default for Stroke {
    fn default() -> Self {
        Self {
            colour: Colour::Owner,
            side: 0,
            below: None,
            only: Only::Both,
            hide: 0.4,
            least: 0.,
            wall: None,
            start: 0.,
            glows: false,
            mast: false,
            field: false,
            whole: false,
            net: false,
        }
    }
}

/// Fills a mesh. Say [`Maker::on`] first; from then on points are in the frame of that tile, 0 is the height of its
/// ground, -3 that of the sea.
#[derive(Default)]
pub struct Maker {
    pub mesh: Mesh,
    tile: u16,
    ground: Ground,
    number: u16,
    kept: HashMap<String, Piece>,
    turn: u32,
}

struct Piece {
    mesh: Mesh,
    turn: u32,
}

impl Maker {
    /// Starts again with an empty mesh. A piece that was not used since the last start is forgotten.
    pub fn clear(&mut self) {
        self.mesh = Mesh::default();
        self.kept.retain(|_, piece| piece.turn == self.turn);
        self.turn += 1;
    }

    pub fn on(&mut self, tile: &Tile) -> &mut Self {
        self.tile = tile.id as u16;
        self.ground = tile.ground;
        self
    }

    /// The same tile from the ground of one who is on his way, which goes over its border little by little.
    pub(super) fn from(&mut self, ground: Ground) -> &mut Self {
        self.ground = ground;
        self
    }

    /// A new number for a top. Pieces of one top on two tiles share one.
    pub fn number(&mut self) -> u16 {
        self.number = self.number % 65_000 + 1;
        self.number
    }

    /// Runs `make`, or copies what it made the last time under the same key. The key names all that `make` looks at.
    pub fn keep(&mut self, key: &str, make: impl FnOnce(&mut Self)) {
        if let Some(piece) = self.kept.get_mut(key) {
            piece.turn = self.turn;
            append(&mut self.mesh, &piece.mesh);
            return;
        }
        let before = std::mem::take(&mut self.mesh);
        make(self);
        let mesh = std::mem::replace(&mut self.mesh, before);
        append(&mut self.mesh, &mesh);
        self.kept.insert(key.to_owned(), Piece { mesh, turn: self.turn });
    }

    /// One flat convex face, counter-clockwise from outside.
    pub fn face(&mut self, points: &[Point3], stuff: Stuff, top: Top) {
        let at: Vec<Point3> = points.iter().map(|p| self.ground.at(*p)).collect();
        let mut normal = [0.; 3];
        for (i, a) in at.iter().enumerate() {
            let b = at[(i + 1) % at.len()];
            for (k, v) in normal.iter_mut().enumerate() {
                let (l, m) = ((k + 1) % 3, (k + 2) % 3);
                *v += (a[l] - b[l]) * (a[m] + b[m]);
            }
        }
        if points.len() < 3 || length(normal) < 1e-9 {
            return;
        }
        let sum = at.iter().copied().reduce(add).unwrap_or_default();
        self.mesh.faces.push(Face {
            mid: small(top.mid.map_or(mul(sum, 1. / at.len() as f64), |mid| self.ground.at(mid))),
            normal: way(unit(normal)).unit(),
            material: stuff.place(),
            tile: self.tile,
            number: top.number,
            joints: top.joints,
            paving: top.paving,
            only: top.only,
            first: self.mesh.points.len() as u32,
            count: at.len() as u8,
        });
        // In steps of 1/512, as the original keeps it: tops within a step are of one height.
        let height = |z: f64| (z.clamp(-60., 60.) * 512. + 0.5).floor() as f32 / 512.;
        let points = at.iter().zip(points).map(|(at, p)| Point { at: small(*at), height: height(p[2]) });
        self.mesh.points.extend(points);
    }

    /// A skin over outlines with equally many points, the lowest first, and a lid if `lid` has something for it. `top`
    /// is about the lid; the sides take only its distance.
    pub fn loft(&mut self, rings: &[Vec<Point3>], sides: Stuff, lid: Option<Stuff>, top: Top) {
        for pair in rings.windows(2) {
            let (low, high) = (&pair[0], &pair[1]);
            for i in 0..low.len() {
                let j = (i + 1) % low.len();
                let four = [low[i], low[j], high[j], high[i]];
                let apart = |k: &usize| length(sub(four[*k], four[(k + 3) % 4])) > 1e-6;
                let wall: Vec<Point3> = (0..4).filter(apart).map(|k| four[k]).collect();
                self.face(&wall, sides, Top { only: top.only, ..Top::default() });
            }
        }
        if let (Some(lid), Some(ring)) = (lid, rings.last()) {
            self.face(ring, lid, top);
        }
    }

    /// A line from point to point, one pixel wide at every distance.
    pub fn line(&mut self, points: &[Point3], look: Stroke) {
        let wall = look.wall.map(|wall| way(self.turned(wall)));
        let mut start = look.start;
        for pair in points.windows(2) {
            let ends = [self.ground.at(pair[0]), self.ground.at(pair[1])];
            let end = start + length(sub(ends[0], ends[1]));
            self.mesh.lines.push(Line {
                ends: ends.map(small),
                colour: look.colour,
                side: look.side,
                below: look.below,
                only: look.only,
                tile: self.tile,
                hide: look.hide as f32,
                least: look.least as f32,
                wall,
                along: [start as f32, end as f32],
                glows: look.glows,
                mast: look.mast,
                field: look.field,
                whole: look.whole,
                net: look.net,
            });
            start = end;
        }
    }

    /// One pixel on a wall that looks along `normal`.
    pub fn window(&mut self, at: Point3, normal: Point3) {
        let (at, normal) = (small(self.ground.at(at)), small(self.turned(normal)));
        self.mesh.panes.push(Pane { at, normal, tile: self.tile });
    }

    /// A drawing that stands on a place of the ground: large, near and far.
    pub fn stamp(&mut self, [x, y]: Point2, sizes: [&'static Drawing; 3]) {
        let at = small(self.ground.at([x, y, 0.]));
        self.mesh.stamps.push(Stamp { at, tile: self.tile, sizes });
    }

    /// The head of a figure with its feet at a place, and where its neck ends.
    pub(super) fn head(&mut self, feet: Point3, neck: Point3, rank: u8, stance: &Stance) {
        let [feet, neck] = [feet, neck].map(|p| small(self.ground.at(p)));
        let (state, floats) = (stance.state(), stance.floats as f32);
        let (wide, sunk) = (1. + stance.wide as f32, stance.sunk as f32);
        self.mesh.heads.push(Head { feet, neck, tile: self.tile, rank, state, floats, wide, sunk });
    }

    /// A direction in the frame of the tile as one in space.
    fn turned(&self, [x, y, z]: Point3) -> Point3 {
        unit(add(add(mul(self.ground.x, x), mul(self.ground.y, y)), mul(self.ground.up, z)))
    }
}

/// A direction, each part rounded to 1/127 as the original keeps it, or some faces change at a limit.
fn way(v: Point3) -> Vec3 {
    let [x, y, z] = v.map(|v| (v * 127. + 0.5).floor() as f32 / 127.);
    Vec3::new(x, y, z)
}

fn append(to: &mut Mesh, piece: &Mesh) {
    let shift = to.points.len() as u32;
    to.points.extend_from_slice(&piece.points);
    to.faces.extend(piece.faces.iter().map(|face| Face { first: face.first + shift, ..*face }));
    to.lines.extend_from_slice(&piece.lines);
    to.panes.extend_from_slice(&piece.panes);
    to.stamps.extend_from_slice(&piece.stamps);
    to.heads.extend_from_slice(&piece.heads);
}
