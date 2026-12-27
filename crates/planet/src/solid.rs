//! The solid faces: which of them each pixel shows.

use crate::camera::Spot;
use crate::maths::{fract, mix, round, smooth};
use crate::raster::{Corner, triangle};
use crate::scene::Part;
use crate::sight::{Ground, Sight};
use crate::steps::Field;
use crate::{Face, Mesh, Vec3};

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
    corners: Vec<Corner>,
}

impl Solids {
    pub fn draw(&mut self, sight: &Sight) {
        let (width, height) = (sight.camera.width, sight.camera.height);
        self.near.start(width, height, 0.);
        self.shows.start(width, height, 0);
        self.drawn.clear();
        for (layer, mesh) in sight.scene.layers.iter().enumerate() {
            for (i, face) in mesh.faces.iter().enumerate() {
                let tile = &sight.tiles[usize::from(face.tile)];
                if tile.seen && !face.only.hides(tile.near) && self.place(sight, mesh, face, tile) {
                    for k in 1..self.corners.len() - 1 {
                        self.fill(layer, i, k);
                    }
                }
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
        let top = face.normal.dot(tile.up) > 0.8;
        self.corners.extend(points.iter().map(|p| {
            let seen = sight.leaning(p.at, tile);
            let mut corner = corner(sight.spot(seen));
            if top && p.height > -2.996 && p.height < -2.3 {
                // ice lies on the water, however both lean
                corner.value = sight.spot(seen + sight.towards(face.mid) * 0.35).near;
            }
            corner
        }));
        true
    }

    fn fill(&mut self, layer: usize, face: usize, second: usize) {
        let corners = [self.corners[0], self.corners[second], self.corners[second + 1]];
        let id = self.drawn.len() as u32 + 1;
        let mut there = false;
        let (near, shows) = (&mut self.near, &mut self.shows);
        triangle(near.width, near.height, corners, |y, x, mut value, step, count| {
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
        });
        if there {
            self.drawn.push(Drawn { corners, layer: layer as u8, face: face as u32, second: second as u8 });
        }
    }
}

fn corner(spot: Spot) -> Corner {
    Corner { x: spot.x, y: spot.y, value: spot.near }
}

/// How a needle of a wood is drawn: upright on every side of the planet, black on its left and blue on its right, and
/// on whole pixels, so that each one looks like the next.
pub struct Needle {
    /// Its height in the kit, and as it is drawn.
    pub tall: f32,
    pub high: f32,
    /// How steeply the ground is seen.
    pub steep: f32,
    pub foot: Vec3,
    /// Where a unit of its height is drawn.
    pub one: Vec3,
    /// As a part of the main picture.
    pub size: f32,
    /// So many times three pixels it stands to the right in its bundle.
    aside: f32,
    /// Where its foot is sideways and its tip upwards.
    at: [f32; 2],
    on: [i32; 2],
    /// Less than 1 where a needle would be longer than in the kit.
    tip: f32,
}

impl Needle {
    pub fn new(sight: &Sight, face: &Face, tile: &Ground) -> Self {
        let (up, camera) = (tile.up, sight.camera);
        let tall = face.mid.dot(up) - (sight.radius + tile.raised - 0.8);
        let steep = sight.towards(face.mid).dot(up);
        let risen = Self::risen(sight, face, tall, steep, tile.near);
        let bundle = i32::from(face.number >> 8);
        let (aside, down) =
            if tile.near { ((bundle % 5 - 2) as f32, (bundle / 5 - 3) as f32) } else { (0., 0.) };
        let east = Vec3::new(up.z + 1e-6, 0., -up.x).unit();
        let right = camera.right.along(up).unit();
        let first = face.mid - up * (tall - 0.8) - east * (aside * 1.125) - east.cross(up) * (down * 0.65);
        let foot = first + right * (aside * 1.125) + right.cross(up) * (down * 0.65);
        let one = up + sight.aslant(foot);
        let [first, foot] = [first, foot].map(|p| sight.leaning(p, tile));
        let high = tall * risen;
        let (start, low, end) = (sight.spot(first), sight.spot(foot), sight.spot(foot + one * high));
        let unit =
            ((end.x - low.x) * (end.x - low.x) + (end.y - low.y) * (end.y - low.y)).sqrt() / high.max(0.1);
        Self {
            tall,
            high,
            steep,
            foot,
            one,
            size: camera.focal * low.near * 0.375,
            aside,
            at: [start.x, end.y],
            on: sight.whole(start.x, end.y - 0.67, tile),
            tip: if tile.near { risen.min(2.18 / unit) } else { risen },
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
        let drawn = if z < 0.01 { 0. } else { self.high - (self.tall - z) * self.tip };
        // the further right the nearer, so that the right one always stands before the left one
        let towards = sight.towards(self.foot) * (self.aside * 0.45);
        let q = sight.spot(self.foot + self.one * drawn + towards);
        let wide = aside.abs() * self.size.clamp(1. + sight.camera.upright * 0.15, 1.12);
        let half = if aside == 0. { 0 } else { round(wide) * if aside < 0. { -1 } else { 1 } };
        let step = self.aside * round(3. * self.size.max(1.)) as f32;
        Corner {
            x: (self.on[0] + half) as f32 + step,
            y: q.y + self.on[1] as f32 + 0.67 - self.at[1],
            value: q.near,
        }
    }

    /// Whether its tip lies before the snow just behind the wood, where a white one would lose its outline.
    pub fn before_snow(&self, sight: &Sight, face: &Face, tile: &Ground) -> bool {
        let p = self.foot + self.one * (self.high - 1.);
        let t = sight.towards(p);
        let ground = p - t * ((p.dot(tile.up) - sight.radius) / t.dot(tile.up).max(0.05));
        let far = tile.up.cross(ground - self.foot).length() * 8. - f32::from(face.number & 255);
        far > 0. && far < 142.
    }
}
