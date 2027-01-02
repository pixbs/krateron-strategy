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
enum Around {
    /// Nothing near it is hidden, or all is.
    All(bool),
    /// They end near it: the directions of the tile and of those beside it, their numbers, and whether each is hidden.
    Edge(Vec<(Vec3, usize, bool)>),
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
            if near(id).flat_map(near).all(|other| hidden(&other) == own) {
                return Around::All(own);
            }
            let up = |id: usize| {
                let [x, y, z] = world.tiles[id].ground.up;
                Vec3::new(x as f32, y as f32, z as f32)
            };
            Around::Edge([id].into_iter().chain(near(id).filter(|k| *k != id)).map(|k| (up(k), k, hidden(&k))).collect())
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
        let list = match &self.around[near] {
            Around::All(hidden) => return f32::from(u8::from(*hidden)),
            Around::Edge(list) => list,
        };
        let nearest = list.iter().max_by(|a, b| a.0.dot(up).total_cmp(&b.0.dot(up))).map_or(near, |tile| tile.1);
        let list = match &self.around[nearest] {
            Around::All(hidden) => return f32::from(u8::from(*hidden)),
            Around::Edge(list) => list,
        };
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
        self.covered.clear();
        if self.cloth == Cloth::Off || self.tiles.iter().all(|known| *known == Known::Seen) {
            return;
        }
        self.covered.resize(looks.cells.len(), false);
        let (camera, time, style) = (sight.camera, sight.scene.time, sight.scene.planet.home.style());
        let [thin, body, bright] = Self::tones(sight.scene.planet.home).map(|tone| tone as u8);
        let noise = noise();
        // black ground cannot get a step darker: what was seen before lies under a thin haze
        let black = sight.scene.planet.home == Home::Lava;
        let radius = sight.radius + HIGH;
        let (half, middle) = (camera.width as f32 * 0.5, camera.height as f32 * 0.5 + camera.shift);
        let height = |p: Vec3| at(noise, [p.x + time * 1.1, p.y + time * 0.25, p.z - time * 0.5]);
        // smaller than the clouds, and faster: their edge boils
        let limit = |p: Vec3| {
            let grain = at(noise, [p.x * 1.7 + time * 2.3, p.y * 1.7 - time * 1.2, p.z * 1.7 + time * 0.8]);
            EDGE[0] + (EDGE[1] - EDGE[0]) * smooth(0.34, 0.66, grain)
        };
        for y in 0..looks.height {
            let from = looks.at(0, y);
            let line = camera.up * (y as f32 + 0.5 - middle) - camera.toward * camera.focal;
            for x in 0..looks.width {
                let i = from + x as usize;
                let look = looks.cells[i];
                if look.is == 0 {
                    continue;
                }
                let (tile, own) = (look.tile(), self.hides(look.tile()));
                let edge = match &self.around[tile] {
                    Around::All(_) => false,
                    Around::Edge(_) => true,
                };
                let haze = black && self.tiles[tile] == Known::Before && look.way() == 0;
                if !own && !edge && !haze {
                    continue;
                }
                let up = meet(camera.eye, radius, (line + camera.right * (x as f32 + 0.5 - half)).unit()).0;
                let p = up * radius;
                let sunny = p + camera.sun * SLOPE;
                // what stands on a seen tile looks out of the clouds
                let low = own || !look.is_figure() && look.high() < HIGH;
                let [here, there] = if edge && low {
                    [(up, p), (sunny.unit(), sunny)].map(|(up, p)| match self.hidden(up, tile, sight.radius) {
                        part if part <= 0. => -1.,
                        part if part >= 1. => 1.,
                        part => part - limit(p),
                    })
                } else {
                    [if own { 1. } else { -1. }; 2]
                };
                if own || here > 0. {
                    // they get lower towards their edge, and that catches the light
                    let high = |p: Vec3, inside: f32| height(p) + 0.3 * inside.clamp(0., 0.4);
                    let (now, before) = (high(p, here), high(sunny, there));
                    out.cells[i] = if here > 0.5 && now < 0.34 + 0.12 {
                        thin
                    } else if up.dot(camera.sun) > sight.dusk && now - before > 0.012 {
                        bright
                    } else {
                        body
                    };
                    self.covered[i] = true;
                } else if there > 0. && look.way() == 0 && out.cells[i] == style.land as u8 && look.high().abs() < 0.6 {
                    out.cells[i] = style.shade as u8;
                } else if haze
                    && out.cells[i] == Colour::Night as u8
                    && at(noise, [p.x * 0.35 + time * 0.9, p.y * 2.1, p.z * 0.35]) > 0.52
                {
                    out.cells[i] = Colour::Steel as u8;
                }
            }
        }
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
