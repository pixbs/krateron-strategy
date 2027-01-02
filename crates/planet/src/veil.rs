//! The clouds over the tiles that nobody has seen yet. They lie over the ground and under all that stands before them,
//! and cost only for the pixels near them. Their edge is no border of tiles: it spills over, drifts and changes.

use std::sync::OnceLock;

use crate::build::chance::hash;
use crate::build::materials::Stuff;
use crate::build::mesh::{Maker, Top};
use crate::build::sphere::{Point3, inset};
use crate::build::world::{Kind, World};
use crate::look::Look;
use crate::maths::{mix, smooth};
use crate::sight::{Sight, meet};
use crate::steps::{Field, NIGHT};
use crate::{Colour, Ground, Vec3};

/// How much is known of a tile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Known {
    /// It is in sight.
    #[default]
    Now,
    /// As it was seen last: a step darker.
    Before,
    /// It lies under the clouds.
    Never,
}

#[derive(Debug, Default)]
pub(crate) struct Veil {
    /// By tile. Empty: no fog.
    pub tiles: Vec<Known>,
    around: Vec<Around>,
    /// By cell of the picture: a cloud lies over what is on the ground there.
    covered: Vec<bool>,
}

/// What the clouds do over a tile.
#[derive(Debug)]
struct Around {
    /// They end near it.
    edge: bool,
    /// The directions of the tile and of those beside it, their numbers, and whether each is hidden.
    tiles: Vec<(Vec3, usize, bool)>,
}

/// A corner of the net on which the clouds are found.
#[derive(Clone, Copy, Default)]
struct Knot {
    /// How deep it lies in a cloud, below 0 outside, here and a little towards the sun.
    here: f32,
    there: f32,
    /// How high the cloud is, and by how much higher than a little towards the sun.
    high: f32,
    rises: f32,
    /// How high the sun stands.
    sun: f32,
}

/// Units above the ground where they float: what stands higher looks out of them.
const HIGH: f32 = 3.;
/// What is no higher is ground.
const GROUND: f32 = 0.6;
/// Units towards the sun from which their light is found, and where their shadow falls from.
const SLOPE: f32 = 3.4;
/// So far, in units, a tile counts for the clouds over the next one.
const REACH: f32 = 19.5;
/// How much of what lies around a place has to be hidden, at least and at most, that a cloud lies there. At the border of
/// two tiles it is a half and where three meet a third, so no hidden tile ever shows its outline.
const EDGE: [f32; 2] = [0.07, 0.3];
/// They get lower towards their edge, by so much from this deep on, and that catches the light.
const LOWER: [f32; 2] = [0.3, 0.4];
/// Lower than this they are thin.
const THIN: f32 = 0.46;
/// The haze over black ground lies where the noise is higher than this.
const HAZE: f32 = 0.52;
/// Pixels from knot to knot, from afar and near.
const NET: [i32; 2] = [2, 4];

/// Cells of the noise along each side; after the last one the first comes again.
const SIDE: usize = 64;

/// Smooth noise in a cube, 0 to 1, made once: for each knot it is only looked up.
fn noise() -> &'static [f32] {
    static NOISE: OnceLock<Vec<f32>> = OnceLock::new();
    NOISE.get_or_init(|| {
        let layer = |p: [usize; 3], step: usize| {
            let count = (SIDE / step) as i32;
            let [(i, x), (j, y), (k, z)] = p.map(|v| {
                let t = (v % step) as f64 / step as f64;
                ((v / step) as i32, t * t * (3. - 2. * t))
            });
            let at = |a: i32, b: i32, c: i32| {
                hash([(i + a) % count, (j + b) % count, (k + c) % count, step as i32])
            };
            let mix = |a: f64, b: f64, t: f64| a + (b - a) * t;
            let row = |b, c| mix(at(0, b, c), at(1, b, c), x);
            let flat = |c| mix(row(0, c), row(1, c), y);
            mix(flat(0), flat(1), z)
        };
        let cell = |i: usize| {
            let p = [i % SIDE, i / SIDE % SIDE, i / SIDE / SIDE];
            (0.5 * layer(p, 16) + 0.33 * layer(p, 8) + 0.17 * layer(p, 4)) as f32
        };
        (0..SIDE * SIDE * SIDE).map(cell).collect()
    })
}

fn at(noise: &[f32], p: [f32; 3]) -> f32 {
    let whole = p.map(f32::floor);
    let [x, y, z] = [p[0] - whole[0], p[1] - whole[1], p[2] - whole[2]];
    let [i, j, k] = whole.map(|v| v as i32 as usize & (SIDE - 1));
    let cell = |a: usize, b: usize, c: usize| {
        let [i, j, k] = [(i + a) & (SIDE - 1), (j + b) & (SIDE - 1), (k + c) & (SIDE - 1)];
        noise[(k * SIDE + j) * SIDE + i]
    };
    let row = |b, c| mix(cell(0, b, c), cell(1, b, c), x);
    mix(mix(row(0, 0), row(1, 0), y), mix(row(0, 1), row(1, 1), y), z)
}

/// From dark to light: where clouds are thin, their body, what the light catches. None is the tone of the sky, or a hole
/// in them would look through the planet, nor that of the ground.
fn tones(ground: Ground) -> [Colour; 3] {
    use Colour::{Dusk, Frost, Pale, Shade, Snow, Steel};
    match ground {
        Ground::Ice | Ground::Pearl => [Steel, Pale, Frost],
        Ground::Moss | Ground::Sand => [Steel, Pale, Snow],
        Ground::Lava => [Dusk, Steel, Pale],
        Ground::Moor => [Shade, Frost, Snow],
    }
}

/// A place among the clouds of this moment.
struct Clouds<'a> {
    veil: &'a Veil,
    noise: &'static [f32],
    time: f32,
    /// Of the planet.
    radius: f32,
}

impl Clouds<'_> {
    /// How deep a place lies in a cloud and how high that is. `tile`: one close to it.
    fn at(&self, up: Vec3, tile: usize) -> [f32; 2] {
        let (p, time) = (up * (self.radius + HIGH), self.time);
        let deep = match self.veil.hidden(up, tile, self.radius) {
            part if part <= 0. => -1.,
            part if part >= 1. => 1.,
            part => {
                // smaller than the clouds, and faster: their edge boils
                let grain = [p.x * 1.7 + time * 2.3, p.y * 1.7 - time * 1.2, p.z * 1.7 + time * 0.8];
                part - mix(EDGE[0], EDGE[1], smooth(0.34, 0.66, at(self.noise, grain)))
            }
        };
        let high = at(self.noise, [p.x + time * 1.1, p.y + time * 0.25, p.z - time * 0.5]);
        [deep, high + LOWER[0] * deep.clamp(0., LOWER[1])]
    }
}

impl Veil {
    pub fn new(tiles: &[Known], world: &World) -> Self {
        let hidden = |id: usize| tiles.get(id) == Some(&Known::Never);
        let near = |id: usize| world.tiles[id].beside.iter().copied().chain([id]);
        let around = |id: usize| {
            let up = |id: usize| {
                let [x, y, z] = world.tiles[id].ground.up;
                Vec3::new(x as f32, y as f32, z as f32)
            };
            Around {
                edge: near(id).flat_map(near).any(|other| hidden(other) != hidden(id)),
                tiles: near(id).map(|near| (up(near), near, hidden(near))).collect(),
            }
        };
        let around = if tiles.is_empty() { Vec::new() } else { (0..tiles.len()).map(around).collect() };
        Self { tiles: tiles.to_vec(), around, covered: Vec::new() }
    }

    pub fn hides(&self, tile: usize) -> bool {
        self.tiles.get(tile) == Some(&Known::Never)
    }

    /// Whether a cloud lies over the ground at a cell of the last picture.
    pub fn covers(&self, cell: usize) -> bool {
        self.covered.get(cell) == Some(&true)
    }

    /// How much of what lies around a place is hidden, 0 to 1. `tile`: one close to it.
    fn hidden(&self, up: Vec3, mut tile: usize, radius: f32) -> f32 {
        // far from the edge all is as the tile is
        if !self.around[tile].edge {
            return if self.hides(tile) { 1. } else { 0. };
        }
        // near the rim of the planet a cloud may float over another tile than the one behind it
        for _ in 0..4 {
            let tiles = self.around[tile].tiles.iter();
            let next = tiles.max_by(|a, b| a.0.dot(up).total_cmp(&b.0.dot(up))).map_or(tile, |tile| tile.1);
            if std::mem::replace(&mut tile, next) == next {
                break;
            }
        }
        let (mut all, mut dark) = (1e-6, 0.);
        for (tile, _, hidden) in &self.around[tile].tiles {
            let away = (up - *tile) * (radius / REACH);
            let counts = (1. - away.dot(away)).max(0.).powi(2);
            all += counts;
            dark += if *hidden { counts } else { 0. };
        }
        dark / all
    }

    pub fn draw(&mut self, sight: &Sight, looks: &Field<Look>, out: &mut Field<u8>) {
        let mut covered = std::mem::take(&mut self.covered);
        covered.clear();
        if self.tiles.iter().all(|known| *known == Known::Now) {
            return;
        }
        covered.resize(looks.cells.len(), false);
        let (camera, home) = (sight.camera, sight.scene.planet.home);
        let style = home.style();
        let [thin, body, bright] = tones(home.ground).map(|tone| tone as u8);
        // black ground cannot get a step darker: what was seen before lies under a thin haze
        let hazes = style.land as u8 == NIGHT;
        let clouds = Clouds { veil: self, noise: noise(), time: sight.scene.time, radius: sight.radius };
        let (half, middle) = (camera.width as f32 * 0.5, camera.height as f32 * 0.5 + camera.shift);
        let up = |x: i32, y: i32| {
            let [x, y] = [x as f32 + 0.5 - half, y as f32 + 0.5 - middle];
            let ray = camera.right * x + camera.up * y - camera.toward * camera.focal;
            meet(camera.eye, sight.radius + HIGH, ray.unit()).0
        };
        // Clouds are large: they are found on a net of a few pixels, and only where one is wanted.
        let step = NET[usize::from(camera.near)];
        let wide = looks.width / step + 2;
        let mut net: Vec<Option<Knot>> = vec![None; (wide * (looks.height / step + 2)) as usize];
        let mut knot = |x: i32, y: i32, tile: usize| {
            *net[(y * wide + x) as usize].get_or_insert_with(|| {
                let up = up(x * step, y * step);
                let [here, high] = clouds.at(up, tile);
                let [there, before] =
                    clouds.at((up * (sight.radius + HIGH) + camera.sun * SLOPE).unit(), tile);
                Knot { here, there, high, rises: high - before, sun: up.dot(camera.sun) }
            })
        };
        for y in 0..looks.height {
            let from = looks.at(0, y);
            for x in 0..looks.width {
                let i = from + x as usize;
                let look = looks.cells[i];
                let own = look.is != 0 && self.hides(look.tile());
                // what stands on a seen tile looks out of the clouds
                let low = || self.around[look.tile()].edge && !look.is_figure() && look.high() < HIGH;
                let hazy = || hazes && self.tiles[look.tile()] == Known::Before && out.cells[i] == NIGHT;
                if look.is != 0 && !own && hazy() && look.high().abs() < GROUND {
                    let p = up(x, y) * (sight.radius + HIGH);
                    if at(clouds.noise, [p.x * 0.35 + clouds.time * 0.9, p.y * 2.1, p.z * 0.35]) > HAZE {
                        out.cells[i] = Colour::Steel as u8;
                    }
                }
                if look.is == 0 || !own && !low() {
                    continue;
                }
                let (column, row) = (x / step, y / step);
                let [u, v] = [x % step, y % step].map(|part| part as f32 / step as f32);
                let knots =
                    [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| knot(column + a, row + b, look.tile()));
                let between = |of: fn(&Knot) -> f32| {
                    let [a, b, c, d] = [0, 1, 2, 3].map(|k| of(&knots[k]));
                    mix(mix(a, b, u), mix(c, d, u), v)
                };
                let here = between(|knot| knot.here);
                if own || here > 0. {
                    out.cells[i] = if here > 0.5 && between(|knot| knot.high) < THIN {
                        thin
                    } else if between(|knot| knot.sun) > sight.dusk && between(|knot| knot.rises) > 0.012 {
                        bright
                    } else {
                        body
                    };
                    covered[i] = true;
                } else if out.cells[i] == style.land as u8
                    && look.way() == 0
                    && look.high().abs() < GROUND
                    && between(|knot| knot.there) > 0.
                {
                    out.cells[i] = style.shade as u8;
                }
            }
        }
        self.covered = covered;
    }

    /// A lid over hidden water: steps would tell it from land.
    pub fn lay(&self, world: &World, maker: &mut Maker) {
        let water = |id: &usize| self.hides(*id) && world.sites[*id].kind == Kind::Sea;
        for tile in world.tiles.iter().filter(|tile| water(&tile.id)) {
            let lid: Vec<Point3> = inset(&tile.outline, -0.02).iter().map(|[x, y]| [*x, *y, 0.]).collect();
            maker.on(tile).face(&lid, Stuff::Ice, Top::default());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Home;

    #[test]
    fn no_gap_of_the_clouds_looks_like_the_sky_or_the_ground() {
        for (name, ground) in Ground::ALL {
            let style = Home { ground, ..Home::ICE }.style();
            for tone in tones(ground) {
                assert!(tone != style.sky && tone != style.land, "{name}: {tone:?}");
            }
        }
    }
}
