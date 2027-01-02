//! What covers the tiles that nobody has seen yet. It lies over their ground and under all that stands before them, and
//! costs only for the pixels it covers.

use std::sync::OnceLock;

use crate::build::chance::hash;
use crate::look::Look;
use crate::sight::Sight;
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
}

/// Cells of the noise along each side; after the last one the first comes again.
const SIDE: usize = 64;
/// Units from the sun that the height of a cloud is compared with.
const SLOPE: f32 = 2.6;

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
        use Colour::{Dusk, Frost, Glacier, Night, Pale, Shade, Snow, Steel};
        match (self.cloth, home) {
            // never the tone of the sky, of the water or of land that was seen before
            (Cloth::Dark, Home::Lava | Home::Moor) => [Shade, Night, Night],
            (Cloth::Dark, _) => [Dusk, Shade, Shade],
            (Cloth::Cloud, Home::Lava) => [Dusk, Steel, Pale],
            (Cloth::Cloud, Home::Moor) => [Steel, Frost, Snow],
            (Cloth::Cloud, _) => [Steel, Pale, Frost],
            (Cloth::Dust, Home::Lava) => [Glacier, Frost, Snow],
            (Cloth::Dust, Home::Moor) => [Steel, Frost, Snow],
            (Cloth::Dust, _) => [Steel, Pale, Frost],
            (Cloth::Off, _) => [Night; 3],
        }
    }

    pub(crate) fn draw(&self, sight: &Sight, looks: &Field<Look>, out: &mut Field<u8>) {
        if self.cloth == Cloth::Off || !self.tiles.contains(&Known::Never) {
            return;
        }
        let (camera, time) = (sight.camera, sight.scene.time);
        let [low, body, high] = self.tones(sight.scene.planet.home).map(|tone| tone as u8);
        let noise = noise();
        let (half, middle) = (camera.width as f32 * 0.5, camera.height as f32 * 0.5 + camera.shift);
        for y in 0..looks.height {
            let from = looks.at(0, y);
            let line = camera.up * (y as f32 + 0.5 - middle) - camera.toward * camera.focal;
            for x in 0..looks.width {
                let i = from + x as usize;
                let look = looks.cells[i];
                if look.is == 0 || !self.hides(look.tile()) {
                    continue;
                }
                let ground = || sight.ground((line + camera.right * (x as f32 + 0.5 - half)).unit());
                out.cells[i] = match self.cloth {
                    Cloth::Dark => {
                        // one pixel between two tiles
                        let other = |n: usize| looks.cells[n].is != 0 && looks.cells[n].tile() != look.tile();
                        if other(i + 1) || other(i + looks.row) { low } else { body }
                    }
                    Cloth::Cloud => {
                        let up = ground();
                        let p = up * sight.radius;
                        let gone = [time * 1.1, time * 0.25, time * -0.5];
                        let high_at = |p: Vec3| at(noise, [p.x + gone[0], p.y + gone[1], p.z + gone[2]]);
                        let here = high_at(p);
                        let day = up.dot(camera.sun) > sight.dusk;
                        if here < 0.34 {
                            low
                        } else if day && here - high_at(p + camera.sun * SLOPE) > 0.012 {
                            high
                        } else {
                            body
                        }
                    }
                    Cloth::Dust => {
                        let up = ground();
                        let p = up * sight.radius;
                        // the wind blows around the planet: along it all is long, across it thin
                        let here = at(noise, [p.x * 0.3 + time * 1.4, p.y * 1.9, p.z * 0.3]);
                        let day = up.dot(camera.sun) > sight.dusk;
                        match here {
                            v if v < 0.45 => low,
                            v if v > 0.55 && day => high,
                            _ => body,
                        }
                    }
                    Cloth::Off => continue,
                };
            }
        }
    }
}
