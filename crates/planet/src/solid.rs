//! The solid faces: which of them each pixel shows.

use crate::camera::Spot;
use crate::maths::{fract, mix, round, smooth};
use crate::raster::{Corner, quad, triangle};
use crate::scene::{Part, Run};
use crate::sight::{Ground, Sight};
use crate::steps::Field;
use crate::{Face, Mesh, Point, Vec3};

/// Below so many pixels per unit there is no room for a rim of snow around a roof.
pub const SMALL: f32 = 2.3;

/// A triangle in the picture: its corners, and which points of which face they are.
#[derive(Clone, Copy)]
pub struct Drawn {
    pub corners: [Corner; 3],
    pub layer: u8,
    pub face: u32,
    /// The second point of the triangle in its face; the first one is point 0, the third one follows.
    pub second: u8,
}

/// What each pixel shows: one over its distance, and one more than the place of its triangle in the list; 0 is the sky.
#[derive(Default)]
pub struct Solids {
    pub near: Field<f32>,
    pub shows: Field<u32>,
    pub drawn: Vec<Drawn>,
    /// Where in `drawn` the triangles of a tile begin. It may come more than once.
    groups: Vec<(usize, usize)>,
    corners: Vec<Corner>,
    /// The one whose faces are drawn right now.
    figure: Option<Figure>,
    /// `near` and `shows` without what moves, and how much of `drawn` belongs to them; none if nobody asked for them again.
    below: (Vec<f32>, Vec<u32>),
    count: Option<[usize; 2]>,
}

impl Solids {
    /// `again`: nothing but figures and what turns moved since the last picture. From the second time on the rest is not drawn anew.
    pub fn draw(&mut self, sight: &Sight, again: bool) {
        self.figure = None;
        if let Some([count, groups]) = self.count.filter(|_| again) {
            self.groups.truncate(groups);
            self.near.cells.copy_from_slice(&self.below.0);
            self.shows.cells.copy_from_slice(&self.below.1);
            self.drawn.truncate(count);
        } else {
            self.start(sight);
            self.count = again.then(|| {
                self.below.0.clone_from(&self.near.cells);
                self.below.1.clone_from(&self.shows.cells);
                [self.drawn.len(), self.groups.len()]
            });
        }
        self.faces(sight, sight.scene.layers.len() - 1, true);
    }

    /// The triangles that are drawn, tile by tile; `moves`: only what is drawn again without the rest.
    pub fn groups(&self, moves: bool) -> impl Iterator<Item = (usize, &[Drawn])> {
        let first = self.count.filter(|_| moves).map_or(0, |[_, groups]| groups);
        let ends = self.groups.iter().skip(first + 1).map(|group| group.1).chain([self.drawn.len()]);
        self.groups[first..].iter().zip(ends).map(|((tile, from), to)| (*tile, &self.drawn[*from..to]))
    }

    /// All but what moves.
    fn start(&mut self, sight: &Sight) {
        let (width, height) = (sight.camera.width, sight.camera.height);
        self.near.start(width, height, 0.);
        self.shows.start(width, height, 0);
        self.drawn.clear();
        self.groups.clear();
        for layer in 0..sight.scene.layers.len() {
            self.faces(sight, layer, false);
        }
    }

    /// The faces of a layer that move, or the others.
    fn faces(&mut self, sight: &Sight, layer: usize, moves: bool) {
        let mesh = sight.scene.layers[layer];
        let last = layer + 1 == sight.scene.layers.len();
        let there = |run: &&Run| {
            let tile = &sight.tiles[run.tile];
            run.moves == moves && tile.seen && (last || !tile.under) && !run.only.hides(tile.near)
        };
        let runs = mesh.runs(&sight.scene.planet.materials).iter().filter(there);
        for run in runs {
            let before = self.drawn.len();
            for i in run.first..run.first + run.count {
                let face = &mesh.faces[i];
                if self.place(sight, mesh, face, &sight.tiles[run.tile]) {
                    let last = self.corners.len() - 1;
                    // the parts of figures, fields and waves are small: with two triangles in one there are half as many short
                    // rows
                    let step = 1 + usize::from(run.figure || run.wave || face.shut);
                    for k in (1..last).step_by(step) {
                        self.fill(layer, i, k, step == 2 && k + 1 < last);
                    }
                }
            }
            if self.drawn.len() > before {
                self.groups.push((run.tile, before));
            }
        }
    }

    /// Finds the corners of a face in the picture; false if it is not there.
    fn place(&mut self, sight: &Sight, mesh: &Mesh, face: &Face, tile: &Ground) -> bool {
        self.corners.clear();
        let material = &sight.scene.planet.materials[usize::from(face.material)];
        let points = &mesh.points[face.first as usize..][..usize::from(face.count)];
        let small = tile.scale < SMALL;
        if material.needle {
            let needle = Needle::new(sight, face, tile);
            if needle.high * needle.size < 2.1 {
                return false;
            }
            self.corners.extend(points.iter().map(|p| needle.corner(sight, face, tile, p.at)));
            return true;
        }
        if material.part == Part::Figure {
            return self.stand(sight, points, face, tile);
        }
        if face.shut && sight.looks_away(face, tile) {
            return false;
        }
        if material.part == Part::Seal && !small {
            return false;
        }
        if small && matches!(material.part, Part::Box | Part::Seal) {
            let t = sight.towards(face.mid);
            let front = (t.along(tile.up) - sight.camera.up.along(tile.up) * 0.15).unit();
            let side = tile.up.cross(front);
            let long = (0.585 / t.dot(tile.up).max(0.1)).min(1.7);
            self.corners.extend(points.iter().map(|p| {
                let d = p.at - face.mid;
                let wide = side * d.dot(side) + front * (d.dot(front) * long);
                corner(sight.spot(sight.leaning(face.mid + wide * (2.67 / tile.scale), tile)))
            }));
            return true;
        }
        self.corners.extend(points.iter().map(|p| corner(sight.spot(sight.leaning(p.at, tile)))));
        true
    }

    /// The same for a face of a figure, which is left out if it looks away.
    fn stand(&mut self, sight: &Sight, points: &[Point], face: &Face, tile: &Ground) -> bool {
        if self.figure.as_ref().is_none_or(|figure| figure.feet != face.mid) {
            self.figure = Some(Figure::new(sight, face.mid, tile));
        }
        let Some(figure) = self.figure.as_ref().filter(|figure| face.normal.dot(figure.seen) > 0.) else {
            return false;
        };
        self.corners.extend(points.iter().map(|p| figure.corner(sight, p.at, tile.up)));
        true
    }

    fn fill(&mut self, layer: usize, face: usize, second: usize, four: bool) {
        let corners = [self.corners[0], self.corners[second], self.corners[second + 1]];
        let id = self.drawn.len() as u32 + 1;
        let mut there = false;
        let (near, shows) = (&mut self.near, &mut self.shows);
        let (width, height) = (near.width, near.height);
        let row = |y, x, mut value: f32, step, count| {
            let from = near.at(x, y);
            let row = near.cells[from..from + count].iter_mut().zip(&mut shows.cells[from..from + count]);
            for (cell, shown) in row {
                if value >= *cell {
                    *cell = value;
                    *shown = id;
                    there = true;
                }
                value += step;
            }
        };
        if four {
            let [a, b, c] = corners;
            quad(width, height, [a, b, c, self.corners[second + 2]], row);
        } else {
            triangle(width, height, corners, row);
        }
        if there {
            self.drawn.push(Drawn { corners, layer: layer as u8, face: face as u32, second: second as u8 });
        }
    }
}

fn corner(spot: Spot) -> Corner {
    Corner { x: spot.x, y: spot.y, value: spot.near }
}

/// How a figure of a squad is drawn: all of it moves with its feet, from one whole pixel to another.
pub struct Figure {
    feet: Vec3,
    /// Its feet as they are drawn, and the way from there to a whole pixel.
    on: Vec3,
    aside: [f32; 2],
    /// How much of its height is lost.
    lost: f32,
    /// The way to the viewer, as if nothing were lost.
    seen: Vec3,
}

impl Figure {
    pub fn new(sight: &Sight, feet: Vec3, tile: &Ground) -> Self {
        let on = sight.leaning(feet, tile);
        let spot = sight.spot(on);
        let whole = sight.whole(spot.x, spot.y, tile);
        // it stands up on the night side, too
        let left = sight.left(feet, true);
        let towards = sight.towards(feet);
        Self {
            feet,
            on,
            aside: [whole[0] as f32 - spot.x, whole[1] as f32 - spot.y],
            lost: 1. - left,
            seen: towards + tile.up * (towards.dot(tile.up) * (1. / left - 1.)),
        }
    }

    pub fn corner(&self, sight: &Sight, p: Vec3, up: Vec3) -> Corner {
        let d = (p - self.feet) * sight.big;
        let spot = sight.spot(self.on + d - up * (d.dot(up) * self.lost));
        Corner { x: spot.x + self.aside[0], y: spot.y + self.aside[1], value: spot.near }
    }
}

/// Pixels from the middle of the foot of a needle to its front edge, seen from above.
const FOOT: f32 = 2.;

/// The widest a needle gets while the planet comes near, and the size from which on its width and its tip grow with it.
const WIDE: f32 = 1.12;
const GROWS: f32 = 1.3;
/// So many times as thick as in the kit it is drawn, and so many times as long its point is, or a thick one would be blunt:
/// at the size of the main picture and at that size and a half. On the whole planet it is less of both, or the white of the
/// points would eat the dark of the wood.
const THICK: [f32; 2] = [1.35, 1.65];
const POINT: [f32; 2] = [1., 1.28];
/// So many units nearer than they are they count, that the ground does not come through at their feet.
const BEFORE: f32 = 1.8;
/// What is shorter in pixels of the main picture is short.
const SHORT: f32 = 8.;
/// So many pixels it is long at least.
const LEAST: f32 = 3.;

/// How a needle of a wood is drawn: straight out of its ground, black on its left and blue on its right, its foot
/// on a whole pixel like all that a tile carries.
pub struct Needle {
    /// Its height in the kit, and as it is drawn.
    pub tall: f32,
    pub high: f32,
    /// How steeply the ground is seen.
    pub steep: f32,
    pub foot: Vec3,
    /// As a part of the main picture.
    pub size: f32,
    /// So many times three pixels it stands to the right in its bundle.
    aside: f32,
    /// The pixel of its foot, and the way from there to its tip in pixels: not whole ones, or it would jerk while the
    /// planet turns.
    on: [i32; 2],
    way: [f32; 2],
    /// Less than 1 where a needle would be longer than in the kit.
    tip: f32,
}

impl Needle {
    pub fn new(sight: &Sight, face: &Face, tile: &Ground) -> Self {
        let (up, camera) = (tile.up, sight.camera);
        let tall = face.mid.dot(up) - (sight.radius - 0.8);
        let steep = sight.towards(face.mid).dot(up);
        let risen = Self::risen(sight, face, tall, steep, tile.near);
        let bundle = i32::from(face.number >> 8);
        let (aside, down) =
            if tile.near { ((bundle % 5 - 2) as f32, (bundle / 5 - 3) as f32) } else { (0., 0.) };
        let east = Vec3::new(up.z + 1e-6, 0., -up.x).unit();
        let right = camera.right.along(up).unit();
        let first = face.mid - up * (tall - 0.8) - east * (aside * 1.125) - east.cross(up) * (down * 0.65);
        let foot = first + right * (aside * 1.125) + right.cross(up) * (down * 0.65);
        let [first, foot] = [first, foot].map(|p| sight.leaning(p, tile));
        let high = tall * risen;
        let (start, low, end) = (sight.spot(first), sight.spot(foot), sight.spot(foot + up * high));
        let way = [end.x - low.x, end.y - low.y];
        let unit = (way[0] * way[0] + way[1] * way[1]).sqrt() / high.max(0.1);
        let size = camera.focal * low.near * 0.375;
        Self {
            tall,
            high,
            steep,
            foot,
            size,
            aside,
            on: sight.whole(start.x, low.y, tile),
            // from right above it still shows its point
            way: [way[0], way[1] + (LEAST - (way[0] * way[0] + way[1] * way[1]).sqrt()).max(0.)],
            tip: if tile.near { risen.min(2.18 * (size / GROWS).max(1.) / unit) } else { risen },
        }
    }

    /// As a part of its height. The lowest ones come up one after the other on the way down; from far away only the
    /// tallest are there, and longer. Towards the rim they shrink, or a wood would stand on it like a crown.
    fn risen(sight: &Sight, face: &Face, tall: f32, steep: f32, near: bool) -> f32 {
        let chance = fract(face.mid.dot(Vec3::new(12.99, 78.23, 37.72)));
        let least = if near {
            mix(4.9, 3.5, ((sight.nearness - 1.92) / 0.28).clamp(0., 1.)) - 0.5 * chance
        } else {
            6.05
        };
        if tall < least {
            return 0.;
        }
        let upright = sight.camera.upright;
        let (long, less) = if near {
            let giant = upright / 0.75 * (0.0825 * tall - 0.5).max(0.);
            (1. + 0.4 * smooth(0.6, 0.95, steep) + giant, upright * 0.6)
        } else {
            (0.81 + 0.0825 * tall, 0.85)
        };
        long * (1. - mix(less, 0., smooth(0.1, 0.55, steep))).min(sight.day(face.mid.unit()))
    }

    fn corner(&self, sight: &Sight, face: &Face, tile: &Ground, p: Vec3) -> Corner {
        let d = p - face.mid;
        let aside = d.dot(tile.up.cross(face.normal)) / 0.375;
        let z = d.dot(tile.up) + self.tall - 0.8;
        // the same for all in a picture, or each would change its size at another moment while the planet turns
        let size = sight.nearness * 0.375;
        let [thick, long_point] = [THICK, POINT].map(|[whole, near]| mix(whole, near, smooth(1., 1.5, size)));
        let point = ((self.tall - z) * self.tip * long_point).min(0.8 * self.high);
        let drawn = if z < 0.01 { 0. } else { self.high - point };
        // All of it is as near as its foot: so of two that cross one stands before the other as a whole, and they do not cut
        // into each other. The further right in a bundle the nearer, and all a little, or the ground would come through.
        let towards = sight.towards(self.foot) * (BEFORE + self.aside * 0.45);
        let q = sight.spot(self.foot + towards);
        let [x, y] = self.way;
        // the front edge of its foot lies nearer to the viewer: from above one looks on it, not on nothing
        let long = (x * x + y * y).sqrt();
        let part = if z < 0.01 && aside.abs() < 0.01 {
            -FOOT * self.size.max(1.) * self.steep.max(0.) / long.max(1.)
        } else {
            drawn / self.high
        };
        // as wide across, whichever way it lies
        let widest = WIDE * (size / GROWS).max(1.);
        let wide = aside * thick * size.clamp(1. + sight.camera.upright * 0.15, widest);
        // a short one, seen from above, stands upright, or it would turn around while it passes below the viewer
        let upright = y + (SHORT * size.max(1.) - long).max(0.);
        let across = wide / (x * x + upright * upright).sqrt().max(0.01);
        let [right, up] = [upright * across, -x * across];
        let step = self.aside * round(3. * size.max(1.)) as f32;
        Corner {
            x: self.on[0] as f32 + right + step + x * part,
            y: self.on[1] as f32 + up + y * part,
            value: q.near,
        }
    }

    /// Whether its tip lies before the snow just behind the wood, where a white one would lose its outline.
    pub fn before_snow(&self, sight: &Sight, face: &Face, tile: &Ground) -> bool {
        let p = self.foot + tile.up * (self.high - 1.);
        let t = sight.towards(p);
        let ground = p - t * ((p.dot(tile.up) - sight.radius) / t.dot(tile.up).max(0.05));
        let far = tile.up.cross(ground - self.foot).length() * 8. - f32::from(face.number & 255);
        far > 0. && far < 142.
    }
}
