//! What covers the tiles that nobody has seen yet. It lies over their ground and under all that stands before them, and
//! costs only for the pixels it covers.

use std::f64::consts::TAU;
use std::sync::OnceLock;

use crate::build::chance::hash;
use crate::build::materials::Stuff;
use crate::build::mesh::{Maker, Top};
use crate::build::sphere::{Point3, inset, lerp, sides};
use crate::build::world::{Kind, World};
use crate::look::{LIT, Look, TONE, WALL};
use crate::maths::{cos, sin};
use crate::sight::{Sight, meet};
use crate::steps::Field;
use crate::{Colour, Home, Vec3};

/// What it looks like.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cloth {
    /// Nothing is covered.
    #[default]
    Off,
    /// Ground without any light: only the tiles are there.
    Dark,
    /// Cloud from above, which drifts and is lit by the sun.
    Cloud,
    /// Streaks of dust, which one wind drives around the planet.
    Dust,
    /// Broad bands of dust around the whole planet, and above them clouds, which close as one comes near.
    Both,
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
    /// 0 for the whole planet, 1 for near.
    pub near: f32,
}

/// Cells of the noise along each side; after the last one the first comes again.
const SIDE: usize = 64;
/// Units from the sun that the height of a cloud is compared with.
const SLOPE: f32 = 2.6;
/// Units above the ground: the top of a cloud, and its belly.
const HIGH: f64 = 4.;
const LOW: f64 = 1.8;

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
    pub fn hides(&self, tile: usize) -> bool {
        self.cloth != Cloth::Off && self.tiles.get(tile) == Some(&Known::Never)
    }

    /// From dark to light: what lies lowest, the body, what the light catches.
    fn tones(&self, home: Home) -> [Colour; 3] {
        use Colour::{Dusk, Frost, Night, Pale, Shade, Snow, Steel};
        match (self.cloth, home) {
            // never the tone of the sky, of the water or of land that was seen before
            (Cloth::Dark, Home::Lava | Home::Moor) => [Shade, Night, Night],
            (Cloth::Dark, _) => [Dusk, Shade, Shade],
            (Cloth::Cloud, Home::Lava) => [Dusk, Steel, Pale],
            (Cloth::Cloud, Home::Moor) => [Shade, Frost, Snow],
            (Cloth::Cloud, _) => [Steel, Pale, Frost],
            (Cloth::Dust, Home::Lava) => [Dusk, Frost, Snow],
            (Cloth::Dust, Home::Moor) => [Shade, Frost, Snow],
            (Cloth::Dust, _) => [Steel, Pale, Frost],
            (Cloth::Both | Cloth::Off, _) => [Night; 3],
        }
    }

    /// Over the bands of dust the clouds have the two brightest tones, the bands those below. Never the tone of the sky.
    fn layers(home: Home) -> [Colour; 4] {
        use Colour::{Dusk, Frost, Glacier, Pale, Shade, Snow, Steel};
        match home {
            Home::Lava => [Dusk, Frost, Steel, Pale],
            Home::Moor => [Shade, Glacier, Frost, Snow],
            _ => [Shade, Steel, Pale, Frost],
        }
    }

    pub(crate) fn draw(&self, sight: &Sight, looks: &Field<Look>, out: &mut Field<u8>) {
        if self.cloth == Cloth::Off || self.tiles.iter().all(|known| *known == Known::Seen) {
            return;
        }
        let (camera, time) = (sight.camera, sight.scene.time);
        let [low, body, high] = self.tones(sight.scene.planet.home).map(|tone| tone as u8);
        let [gap, band, cloud, bright] = match self.cloth {
            Cloth::Both => Self::layers(sight.scene.planet.home).map(|tone| tone as u8),
            _ => [low, low, body, high],
        };
        // from far away the bands, then the clouds close over them
        let near = self.near.clamp(0., 1.);
        let thick = if self.cloth == Cloth::Both { 0.57 - 0.19 * near } else { 0.34 };
        let noise = noise();
        let black = sight.scene.planet.home == Home::Lava;
        let radius = sight.radius + self.height() as f32;
        let (half, middle) = (camera.width as f32 * 0.5, camera.height as f32 * 0.5 + camera.shift);
        for y in 0..looks.height {
            let from = looks.at(0, y);
            let line = camera.up * (y as f32 + 0.5 - middle) - camera.toward * camera.focal;
            for x in 0..looks.width {
                let i = from + x as usize;
                let look = looks.cells[i];
                if look.is == 0 {
                    continue;
                }
                if !self.hides(look.tile()) {
                    // black ground cannot get a step darker: what was seen before lies under a thin haze
                    if black && self.tiles[look.tile()] == Known::Before && look.way() == 0 && out.cells[i] == Colour::Night as u8 {
                        let ray = (line + camera.right * (x as f32 + 0.5 - half)).unit();
                        let p = sight.ground(ray) * sight.radius;
                        if at(noise, [p.x * 0.35 + time * 0.9, p.y * 2.1, p.z * 0.35]) > 0.52 {
                            out.cells[i] = Colour::Steel as u8;
                        }
                    }
                    continue;
                }
                if self.cloth == Cloth::Dark {
                    // one pixel between two tiles
                    let other = |n: usize| looks.cells[n].is != 0 && looks.cells[n].tile() != look.tile();
                    out.cells[i] = if other(i + 1) || other(i + looks.row) { low } else { body };
                    continue;
                }
                // what hangs over the edge: its two sides, and the dark below it
                let way = look.way();
                if way != 0 {
                    let lit = if way == WALL { look.is & TONE > 8 } else { look.has(LIT) };
                    out.cells[i] = if lit { cloud } else { gap };
                    continue;
                }
                if look.high() < LOW as f32 {
                    out.cells[i] = gap;
                    continue;
                }
                let up = meet(camera.eye, radius, (line + camera.right * (x as f32 + 0.5 - half)).unit()).0;
                let p = up * radius;
                let day = up.dot(camera.sun) > sight.dusk;
                // one wind drives both, the clouds faster than the dust below them
                let dust = |slow: f32, wide: f32, thin: f32| {
                    at(noise, [p.x * wide + time * slow, p.y * thin, p.z * wide])
                };
                if self.cloth == Cloth::Dust {
                    out.cells[i] = match dust(1.4, 0.3, 1.9) {
                        v if v < 0.45 => low,
                        v if v > 0.55 && day => high,
                        _ => body,
                    };
                    continue;
                }
                let gone = [time * 1.1, time * 0.25, time * -0.5];
                let high_at = |p: Vec3| at(noise, [p.x + gone[0], p.y + gone[1], p.z + gone[2]]);
                let (here, before) = (high_at(p), high_at(p + camera.sun * SLOPE));
                out.cells[i] = if here > thick {
                    if day && here - before > 0.012 { bright } else { cloud }
                } else if before > thick || self.cloth == Cloth::Cloud || dust(0.5, 0.25, 1.2) < 0.47 {
                    // the shadow of a cloud, or between two bands
                    gap
                } else {
                    band
                };
            }
        }
    }

    /// Units above the ground where it lies.
    pub fn height(&self) -> f64 {
        if matches!(self.cloth, Cloth::Off | Cloth::Dark) { 0. } else { HIGH }
    }

    /// The bodies of it: a lid on one level over each tile, or its steps would tell land from water, and where it ends
    /// heaps that hang a little over the next tile.
    pub(crate) fn lay(&self, world: &World, maker: &mut Maker) {
        let high = self.height();
        for tile in world.tiles.iter().filter(|tile| self.hides(tile.id)) {
            if high == 0. && world.sites[tile.id].kind != Kind::Sea {
                continue;
            }
            // higher up the same tile is wider, and no seam shows between two
            let wider = 1. + high / world.radius;
            let outline = inset(&tile.outline, -0.06);
            let lid: Vec<Point3> = outline.iter().map(|[x, y]| [x * wider, y * wider, high]).collect();
            maker.on(tile).face(&lid, Stuff::Facet, Top::default());
            if high == 0. {
                continue;
            }
            for (k, (a, b)) in sides(&tile.outline).enumerate().filter(|(k, _)| !self.hides(tile.beside[*k])) {
                let wall = [[a[0], a[1], LOW], [b[0], b[1], LOW], [b[0], b[1], high], [a[0], a[1], high]];
                maker.face(&wall, Stuff::Facet, Top::default());
                for (i, t) in [0.1, 0.38, 0.64, 0.9].into_iter().enumerate() {
                    let chance = |seed: i32| hash([tile.id as i32, k as i32, i as i32, seed]);
                    let wide = 1.5 + 1.5 * chance(311);
                    let mid = lerp(a, b, t + 0.1 * (chance(313) - 0.5));
                    let mid = [mid[0] * 0.97, mid[1] * 0.97];
                    let top = high + 0.3 + 0.9 * chance(317);
                    let ring = |share: f64, z: f64| -> Vec<Point3> {
                        let point = |n: i32| {
                            let angle = f64::from(n) * TAU / 9.;
                            [mid[0] + wide * share * cos(angle), mid[1] + wide * share * sin(angle), z]
                        };
                        (0..9).map(point).collect()
                    };
                    let rings = [ring(0.6, LOW), ring(1., (LOW + high) / 2.), ring(0.92, top - 0.5), ring(0.6, top)];
                    maker.loft(&rings, Stuff::Facet, Some(Stuff::Facet), Top::default());
                }
            }
        }
    }
}
