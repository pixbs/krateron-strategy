//! Where things are drawn: all that stands goes straight out of its ground.

use crate::camera::Spot;
use crate::maths::{cos, mix, round, sin, smooth};
use crate::{Camera, Face, Scene, Vec3};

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
    /// Whether something turns on it.
    pub turns: bool,
    /// Whether all that it carries lies far from the night side.
    pub day: bool,
    /// Whether all that it carries keeps its whole height: `Sight::left` is 1 there.
    pub stands: bool,
    /// Clouds hide all of it: of what it carries only the last layer is drawn, where its lid is.
    pub under: bool,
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
    /// So much larger the figures of a squad are drawn: the farther away, the larger.
    pub big: f32,
}

/// From the middle of a tile to its corner, and a little more for what lies over its edge.
const WIDE: f32 = 14.;

/// A figure of a squad counts as so high, whatever it does: the view of the sun must not change because one breathes.
const FIGURE: f32 = 14.;
/// And a tower that turns so high.
const TOWER: f32 = 19.;

/// How steeply ground is seen that takes all of the height it can, and ground that takes nothing of it.
const STEEP: [f32; 2] = [0.1, 0.5];

/// How much of a height is lost at the rim from far away.
fn flat(radius: f32) -> f32 {
    0.65 * (1. - ((98. - radius) / 50.).clamp(0., 1.))
}

/// How high things stand on each tile.
fn heights(scene: &Scene) -> Vec<f32> {
    let mut tall = vec![0_f32; scene.planet.tiles.len()];
    for mesh in scene.layers {
        for run in mesh.runs(&scene.planet.materials) {
            let high = match (run.figure, run.moves) {
                (true, _) => FIGURE,
                (_, true) => TOWER,
                _ => run.tall,
            };
            tall[run.tile] = tall[run.tile].max(high);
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
pub(crate) fn meet(eye: Vec3, radius: f32, ray: Vec3) -> (Vec3, bool) {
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
                let day = tile.up.dot(camera.sun) > dusk + 0.12 + 36. / radius;
                // as far as its ground and the way to the viewer can turn away from those of its middle
                let turns = (WIDE + tall) / radius + (WIDE + tall) * scale / camera.focal;
                let steep = tile.up.dot(look) - turns > STEEP[1];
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
                    turns: tall == TOWER,
                    day,
                    stands: day && (camera.upright == 0. || flat(radius) == 0. || steep),
                    under: false,
                }
            })
            .collect();
        Self { scene, camera, radius, dusk, tiles, nearness, big: camera.big() }
    }

    pub fn towards(&self, p: Vec3) -> Vec3 {
        (self.camera.eye - p).unit()
    }

    /// 0 in the middle of the night side, 1 by day: what stands goes flat in between, so that the rim is smooth.
    pub fn day(&self, up: Vec3) -> f32 {
        smooth(self.dusk, self.dusk + 0.12, up.dot(self.camera.sun))
    }

    /// Where a point is drawn.
    pub fn leaning(&self, p: Vec3, tile: &Ground) -> Vec3 {
        let high = p.dot(tile.up) - self.radius;
        if tile.stands || high < 1e-3 {
            return p;
        }
        p - tile.up * (high * (1. - self.left(p, tile.day)))
    }

    /// A point of a figure as large as it is drawn, from its feet on.
    pub fn grown(&self, p: Vec3, feet: Vec3) -> Vec3 {
        feet + (p - feet) * self.big
    }

    /// How much is left of the height of what stands at a place.
    pub fn left(&self, p: Vec3, day: bool) -> f32 {
        let n = p.unit();
        // from far away less of a height is left towards the rim, and nothing on the night side
        let mut left = 1.;
        if self.camera.upright > 0. {
            let steep = n.dot(self.towards(p));
            let [from, to] = STEEP;
            left -= self.camera.upright / 0.75 * mix(flat(self.radius), 0., smooth(from, to, steep));
        }
        if day { left } else { self.day(n).min(left) }
    }

    /// Whether a face as it is drawn surely looks away from the viewer. What loses height leans back.
    pub fn looks_away(&self, face: &Face, tile: &Ground) -> bool {
        let (towards, high) = (self.camera.eye - face.mid, face.normal.dot(tile.up));
        let seen = towards.dot(face.normal);
        // from above a slope is seen the better the lower it is
        let least = -0.03 * self.camera.focal / tile.scale;
        if seen > least || high.abs() < 0.01 || tile.stands {
            return seen < least;
        }
        let left = self.left(face.mid, tile.day).max(0.01);
        seen + towards.dot(tile.up) * high * (1. / left - 1.) < least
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
