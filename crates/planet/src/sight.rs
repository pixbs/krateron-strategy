//! Where things are drawn: heights lean up the picture, so that towers show more than their roofs from above.

use crate::camera::Spot;
use crate::maths::{cos, mix, round, sin, smooth};
use crate::{Camera, Scene, Vec3};

/// Everything about a tile that is the same for all it carries.
#[derive(Clone, Copy, Debug)]
pub struct Ground {
    pub up: Vec3,
    pub mid: Vec3,
    pub owner: u8,
    pub near: bool,
    /// All that it carries lies within so many units of its middle, seen from the side.
    pub reach: f32,
    /// Pixels per unit at its middle.
    pub scale: f32,
    /// From its middle towards the viewer.
    pub look: Vec3,
    /// Its middle in the picture, on whole pixels.
    pub pixel: [i32; 2],
    /// Whether any of it can be in the picture.
    pub seen: bool,
    /// Whether all that it carries lies far from the night side.
    pub day: bool,
    /// How much higher than usual it stands, and which way that moves it as it is drawn.
    pub raised: f32,
    pub lift: Vec3,
}

pub struct Sight<'a> {
    pub scene: &'a Scene<'a>,
    pub camera: &'a Camera,
    pub radius: f32,
    /// How low the sun stands where the night side begins.
    pub dusk: f32,
    pub tiles: Vec<Ground>,
    /// Pixels per unit where the middle of the picture meets the ground.
    pub nearness: f32,
}

/// From the middle of a tile to its corner, and a little more for what lies over its edge.
const WIDE: f32 = 14.;

/// How high things stand on each tile.
fn heights(scene: &Scene) -> Vec<f32> {
    let mut tall = vec![0_f32; scene.planet.tiles.len()];
    for mesh in scene.layers {
        for face in &mesh.faces {
            let tall = &mut tall[usize::from(face.tile)];
            let points = &mesh.points[face.first as usize..][..usize::from(face.count)];
            *tall = points.iter().fold(*tall, |tall, p| if p.height > tall { p.height } else { tall });
        }
        for line in &mesh.lines {
            let tile = usize::from(line.tile);
            let high = |p: Vec3| p.dot(scene.planet.tiles[tile].up) - scene.planet.radius;
            tall[tile] = tall[tile].max(high(line.ends[0])).max(high(line.ends[1]));
        }
    }
    tall
}

/// The direction of the ground that a ray meets, or of the place where it passes the planet; and whether it meets it.
fn meet(eye: Vec3, radius: f32, ray: Vec3) -> (Vec3, bool) {
    let s = -eye.dot(ray);
    let d = radius * radius - eye.dot(eye) + s * s;
    ((eye + ray * if d > 0. { s - d.sqrt() } else { s }).unit(), d > 0.)
}

impl Camera {
    /// The direction of the ground under a place of the picture, counted from the upper left; none in the sky.
    pub fn under(&self, x: f32, y: f32, radius: f32) -> Option<Vec3> {
        let aside = x - self.width as f32 * 0.5;
        let high = self.height as f32 * 0.5 - y - self.shift;
        let ray = (self.right * aside + self.up * high - self.toward * self.focal).unit();
        let (ground, met) = meet(self.eye, radius, ray);
        met.then_some(ground)
    }
}

impl Camera {
    /// So far along the ground a point goes for every unit of its height; `n`: its direction, `steep`: how steeply the
    /// ground there is seen. Every height is drawn at least .8 of its length up the picture, cliffs a little more from far
    /// away, where heights also lean less to the side.
    pub(crate) fn slant(&self, n: Vec3, steep: f32, deep: bool) -> Vec3 {
        let steep = smooth(0.15, 0.5, steep);
        let (least, part) = if deep {
            (mix(0.8, 1.15, self.upright / 0.75), steep)
        } else {
            (0.8, mix(steep, 1., self.upright))
        };
        let rise = (least - n.dot(self.up)).max(0.) * part;
        let aside = if deep { 0. } else { -n.dot(self.right) * self.upright * 1.3 };
        let shift = self.up * rise + self.right * aside;
        // along the ground, so that nothing low comes to lie before something high
        shift - self.toward * (shift.dot(n) / n.dot(self.toward).max(0.25))
    }
}

impl<'a> Sight<'a> {
    pub fn new(scene: &'a Scene<'a>) -> Self {
        let (camera, radius) = (scene.camera, scene.planet.radius);
        let a = camera.eye.dot(camera.toward);
        let nearness =
            camera.focal / (a - (a * a - camera.eye.dot(camera.eye) + radius * radius).max(0.).sqrt());
        // a tile behind the horizon is seen only as far as something on it stands higher than the sea before it; the
        // corners of the flat tiles stand out over the sphere
        let away = camera.eye.length();
        let half_tile = f64::from(11.5 / radius);
        let (ca, sa) = (cos(half_tile) as f32, sin(half_tile) as f32);
        let sea = radius - 3.5;
        let rim = sea / away;
        let rim_side = (1. - rim * rim).sqrt();
        let horizon = |tall: f32| {
            let top = sea / (radius / ca + tall);
            let side = (1. - top * top).sqrt();
            (rim * top - rim_side * side) * ca - (rim_side * top + rim * side) * sa
        };
        let dusk = 0.15 - 1.2 * scene.detail.share();
        let tiles = scene
            .planet
            .tiles
            .iter()
            .zip(&scene.detail.near)
            .zip(heights(scene))
            .map(|((tile, near), tall)| {
                let spot = camera.place(tile.mid);
                let look = (camera.eye - tile.mid).unit();
                let scale = camera.focal / (camera.eye - tile.mid).length();
                let reach = (WIDE + 1.3 * tall) * camera.focal * spot.near.max(0.);
                let (w, h) = (camera.width as f32, camera.height as f32);
                let inside = spot.x > -reach && spot.x < w + reach && spot.y > -reach && spot.y < h + reach;
                let over = tile.up.dot(camera.eye) > horizon(tall) * away;
                Ground {
                    up: tile.up,
                    mid: tile.mid,
                    owner: tile.owner,
                    near: *near,
                    reach: WIDE + tall,
                    scale,
                    look,
                    pixel: [round(spot.x), round(spot.y)],
                    seen: inside && over,
                    day: tile.up.dot(camera.sun) > dusk + 0.12 + 36. / radius,
                    raised: tile.raised,
                    lift: Vec3::default(),
                }
            })
            .collect();
        let mut sight = Self { scene, camera, radius, dusk, tiles, nearness };
        for i in 0..sight.tiles.len() {
            let tile = sight.tiles[i];
            if tile.raised > 0. {
                sight.tiles[i].lift = sight.lean(tile.mid + tile.up * tile.raised, &tile) - tile.mid;
            }
        }
        sight
    }

    pub fn towards(&self, p: Vec3) -> Vec3 {
        (self.camera.eye - p).unit()
    }

    /// 0 in the middle of the night side, 1 by day: what stands goes flat in between, so that the rim is smooth.
    pub fn day(&self, up: Vec3) -> f32 {
        smooth(self.dusk, self.dusk + 0.12, up.dot(self.camera.sun))
    }

    pub fn aslant(&self, p: Vec3) -> Vec3 {
        let n = p.unit();
        self.camera.slant(n, n.dot(self.towards(p)), false)
    }

    /// Where a point is drawn. A raised tile moves as a whole, or what lies flat on it would sink into it.
    pub fn leaning(&self, p: Vec3, tile: &Ground) -> Vec3 {
        if tile.raised > 0. && p.dot(tile.up) > self.radius {
            return self.lean(p - tile.up * tile.raised, tile) + tile.lift;
        }
        self.lean(p, tile)
    }

    fn lean(&self, p: Vec3, tile: &Ground) -> Vec3 {
        let high = p.dot(tile.up) - self.radius;
        if high.abs() < 1e-3 {
            return p;
        }
        let n = p.unit();
        let steep = n.dot(self.towards(p));
        if high < 0. {
            return p + self.camera.slant(n, steep, true) * high;
        }
        // from far away less of a height is left towards the rim, and nothing on the night side
        let mut left = 1.;
        if self.camera.upright > 0. {
            let rim = 0.65 * (1. - ((98. - self.radius) / 50.).clamp(0., 1.));
            left -= self.camera.upright / 0.75 * mix(rim, 0., smooth(0.1, 0.5, steep));
        }
        if !tile.day {
            left = self.day(n).min(left);
        }
        if left == 1. {
            return p + self.camera.slant(n, steep, false) * high;
        }
        let p = p - tile.up * (high * (1. - left));
        p + self.aslant(p) * (high * left)
    }

    /// The whole pixels of a place, counted from the middle of its tile: so all that a tile carries keeps its shape
    /// while the planet turns.
    pub fn whole(&self, x: f32, y: f32, tile: &Ground) -> [i32; 2] {
        let mid = self.camera.place(tile.mid);
        [tile.pixel[0] + round(x - mid.x), tile.pixel[1] + round(y - mid.y)]
    }

    /// The way of the ground that lies behind a point: a tower that leans over the night side is dark there, too.
    pub fn behind(&self, p: Vec3) -> Vec3 {
        let ray = (p - self.camera.eye).unit();
        self.ground(ray)
    }

    /// The direction of the ground that a ray meets, or of the place where it passes the planet.
    pub fn ground(&self, ray: Vec3) -> Vec3 {
        meet(self.camera.eye, self.radius, ray).0
    }

    pub fn spot(&self, p: Vec3) -> Spot {
        self.camera.place(p)
    }
}
