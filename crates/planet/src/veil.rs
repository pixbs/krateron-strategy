//! The clouds over the tiles that nobody has seen yet. They lie over the ground and under all that stands before them,
//! and cost only for the pixels near them. Their edge is no border of tiles: it spills over, drifts and changes.

use std::sync::OnceLock;

use crate::build::chance::hash;
use crate::build::materials::Stuff;
use crate::build::mesh::{Maker, Top};
use crate::build::sphere::{Point3, inset};
use crate::build::world::{Kind, World};
use crate::look::Look;
use crate::maths::smooth;
use crate::sight::{Sight, meet};
use crate::steps::Field;
use crate::{Colour, Home, Vec3};

/// Whether there is fog at all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cloth {
    #[default]
    Off,
    Cloud,
}

/// How much is known of a tile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Known {
    #[default]
    Seen,
    /// As it was seen last: a step darker.
    Before,
    Never,
}

#[derive(Clone, Debug, Default)]
pub struct Veil {
    pub cloth: Cloth,
    /// By tile. Empty: all is seen.
    pub tiles: Vec<Known>,
    /// By tile, what lies around it.
    around: Vec<Around>,
    /// By cell of the picture: a cloud lies over what is on the ground there.
    covered: Vec<bool>,
}

/// What the clouds do over a tile.
#[derive(Clone, Debug)]
struct Around {
    /// They end near it.
    edge: bool,
    /// The directions of the tile and of those beside it, their numbers, and whether each is hidden.
    tiles: Vec<(Vec3, usize, bool)>,
}

/// Units above the ground where they float: what stands higher looks out of them.
const HIGH: f32 = 3.;
/// Units towards the sun from which their light is found, and where their shadow falls from.
const SLOPE: f32 = 3.4;
/// So far, in units, a tile counts for the clouds over the next one.
const REACH: f32 = 19.5;
/// How much of what lies around a place has to be hidden, at least and at most, that a cloud lies there. At the border of
/// two tiles it is a half and where three meet a third, so no hidden tile ever shows its outline.
const EDGE: [f32; 2] = [0.07, 0.3];

/// Cells of the noise along each side; after the last one the first comes again.
const SIDE: usize = 64;
/// Smooth noise in a cube, 0 to 1, made once: for each pixel it is only looked up.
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
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let row = |b, c| mix(cell(0, b, c), cell(1, b, c), x);
    mix(mix(row(0, 0), row(1, 0), y), mix(row(0, 1), row(1, 1), y), z)
}

impl Veil {
    pub fn new(cloth: Cloth, tiles: Vec<Known>) -> Self {
        Self { cloth, tiles, ..Self::default() }
    }

    /// `beside`: the tiles that touch each one.
    pub(crate) fn join(&mut self, world: &World) {
        let hidden = |id: &usize| self.hides(*id);
        let near = |id: usize| world.tiles[id].beside.iter().copied().chain([id]);
        let around = |id: usize| {
            let own = hidden(&id);
            let edge = near(id).flat_map(near).any(|other| hidden(&other) != own);
            let up = |id: usize| {
                let [x, y, z] = world.tiles[id].ground.up;
                Vec3::new(x as f32, y as f32, z as f32)
            };
            let all = [id].into_iter().chain(near(id).filter(|k| *k != id));
            Around { edge, tiles: all.map(|k| (up(k), k, hidden(&k))).collect() }
        };
        self.around = (0..world.tiles.len()).map(around).collect();
    }

    pub fn hides(&self, tile: usize) -> bool {
        self.cloth != Cloth::Off && self.tiles.get(tile) == Some(&Known::Never)
    }

    /// Whether a cloud lies over the ground at a cell of the last picture.
    pub(crate) fn covers(&self, cell: usize) -> bool {
        self.covered.get(cell) == Some(&true)
    }

    /// From dark to light: where they are thin, the body, what the light catches. Never the tone of the sky, of the water or
    /// of land that was seen before.
    fn tones(home: Home) -> [Colour; 3] {
        use Colour::{Dusk, Frost, Pale, Shade, Snow, Steel};
        match home {
            Home::Lava => [Dusk, Steel, Pale],
            Home::Moor => [Shade, Frost, Snow],
            _ => [Steel, Pale, Frost],
        }
    }

    /// How much of what lies around a place is hidden, 0 to 1. `near`: a tile close to it.
    fn hidden(&self, up: Vec3, near: usize, radius: f32) -> f32 {
        // near the rim of the planet a cloud may float over another tile than the one behind it
        let mut tile = near;
        for _ in 0..4 {
            let list = &self.around[tile].tiles;
            let next = list.iter().max_by(|a, b| a.0.dot(up).total_cmp(&b.0.dot(up))).map_or(tile, |tile| tile.1);
            if std::mem::replace(&mut tile, next) == next {
                break;
            }
        }
        let list = &self.around[tile].tiles;
        let (mut all, mut dark) = (1e-6, 0.);
        for (tile, _, hidden) in list {
            let away = (up - *tile) * (radius / REACH);
            let counts = (1. - away.dot(away)).max(0.).powi(2);
            all += counts;
            dark += if *hidden { counts } else { 0. };
        }
        dark / all
    }

    pub(crate) fn draw(&mut self, sight: &Sight, looks: &Field<Look>, out: &mut Field<u8>) {
        let mut covered = std::mem::take(&mut self.covered);
        covered.clear();
        if self.cloth == Cloth::Off || self.tiles.iter().all(|known| *known == Known::Seen) {
            return;
        }
        covered.resize(looks.cells.len(), false);
        let (camera, time, style) = (sight.camera, sight.scene.time, sight.scene.planet.home.style());
        let [thin, body, bright] = Self::tones(sight.scene.planet.home).map(|tone| tone as u8);
        let noise = noise();
        // black ground cannot get a step darker: what was seen before lies under a thin haze
        let black = sight.scene.planet.home == Home::Lava;
        let radius = sight.radius + HIGH;
        let (half, middle) = (camera.width as f32 * 0.5, camera.height as f32 * 0.5 + camera.shift);
        let up = |x: f32, y: f32| {
            let ray = camera.right * (x + 0.5 - half) + camera.up * (y + 0.5 - middle) - camera.toward * camera.focal;
            meet(camera.eye, radius, ray.unit()).0
        };
        let height = |p: Vec3| at(noise, [p.x + time * 1.1, p.y + time * 0.25, p.z - time * 0.5]);
        // smaller than the clouds, and faster: their edge boils
        let limit = |p: Vec3| {
            let grain = at(noise, [p.x * 1.7 + time * 2.3, p.y * 1.7 - time * 1.2, p.z * 1.7 + time * 0.8]);
            EDGE[0] + (EDGE[1] - EDGE[0]) * smooth(0.34, 0.66, grain)
        };
        // how deep a place lies in a cloud, below 0 outside, and how high the cloud is there
        let cloud = |up: Vec3, tile: usize| {
            let p = up * radius;
            let inside = match self.hidden(up, tile, sight.radius) {
                part if part <= 0. => -1.,
                part if part >= 1. => 1.,
                part => part - limit(p),
            };
            (inside, height(p) + 0.3 * inside.clamp(0., 0.4))
        };
        // Clouds are large: they are found on a net of a few pixels, and only where one is wanted. Each knot holds how deep
        // it lies, here and a little towards the sun, how much higher it is here, how high, and the sun.
        let step = if camera.near { 4 } else { 2 };
        let wide = looks.width / step + 2;
        let mut net = vec![[f32::NAN; 5]; (wide * (looks.height / step + 2)) as usize];
        let knot = |net: &mut Vec<[f32; 5]>, x: i32, y: i32, tile: usize| {
            let knot = &mut net[(y * wide + x) as usize];
            if knot[0].is_nan() {
                let up = up((x * step) as f32, (y * step) as f32);
                let (here, now) = cloud(up, tile);
                let (there, before) = cloud((up * radius + camera.sun * SLOPE).unit(), tile);
                *knot = [here, there, now - before, now, up.dot(camera.sun)];
            }
            *knot
        };
        for y in 0..looks.height {
            let from = looks.at(0, y);
            let (row, v) = (y / step, (y % step) as f32 / step as f32);
            for x in 0..looks.width {
                let i = from + x as usize;
                let look = looks.cells[i];
                if look.is == 0 {
                    continue;
                }
                let (tile, own) = (look.tile(), self.hides(look.tile()));
                let edge = self.around[tile].edge;
                let ground = look.way() == 0 && look.high().abs() < 0.6;
                // what stands on a seen tile looks out of the clouds
                if own || edge && !look.is_figure() && look.high() < HIGH {
                    let (column, u) = (x / step, (x % step) as f32 / step as f32);
                    let [a, b, c, d] =
                        [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| knot(&mut net, column + i, row + j, tile));
                    let parts = [(1. - u) * (1. - v), u * (1. - v), (1. - u) * v, u * v];
                    let [here, there, rises, now, sun]: [f32; 5] = std::array::from_fn(|k| {
                        a[k] * parts[0] + b[k] * parts[1] + c[k] * parts[2] + d[k] * parts[3]
                    });
                    if own || here > 0. {
                        // they get lower towards their edge, and that catches the light
                        out.cells[i] = if here > 0.5 && now < 0.46 {
                            thin
                        } else if sun > sight.dusk && rises > 0.012 {
                            bright
                        } else {
                            body
                        };
                        covered[i] = true;
                        continue;
                    }
                    if there > 0. && ground && out.cells[i] == style.land as u8 {
                        out.cells[i] = style.shade as u8;
                        continue;
                    }
                }
                if black && ground && self.tiles[tile] == Known::Before && out.cells[i] == Colour::Night as u8 {
                    let p = up(x as f32, y as f32) * radius;
                    if at(noise, [p.x * 0.35 + time * 0.9, p.y * 2.1, p.z * 0.35]) > 0.52 {
                        out.cells[i] = Colour::Steel as u8;
                    }
                }
            }
        }
        self.covered = covered;
    }

    /// A lid over hidden water: steps would tell it from land.
    pub(crate) fn lay(&self, world: &World, maker: &mut Maker) {
        for tile in world.tiles.iter().filter(|tile| self.hides(tile.id)) {
            if world.sites[tile.id].kind == Kind::Sea {
                let lid: Vec<Point3> = inset(&tile.outline, -0.02).iter().map(|[x, y]| [*x, *y, 0.]).collect();
                maker.on(tile).face(&lid, Stuff::Ice, Top::default());
            }
        }
    }
}
