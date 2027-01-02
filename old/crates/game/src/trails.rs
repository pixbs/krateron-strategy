//! Stars that run around a planet and leave trails, as on a picture of the sky that was exposed all night.

use std::f64::consts::TAU;

use kit::{Picture, Tone};

pub(crate) struct Trails {
    /// The middle of the planet, and the radius that no trail comes nearer than.
    pub middle: [f64; 2],
    pub radius: f64,
    pub many: usize,
    /// In front, behind it, and at the end. The colour of a side takes the place of one of them.
    pub tones: [Tone; 3],
    /// The shortest and the longest, in radians.
    pub long: [f64; 2],
    /// Radians a second. Below 0 they run the other way.
    pub fast: f64,
    /// The clock. With less motion whoever has it does not let it go on.
    pub seconds: f64,
    /// None lies farther out: for a night that still grows.
    pub within: f64,
}

impl Default for Trails {
    fn default() -> Self {
        Self {
            middle: [0.; 2],
            radius: 0.,
            many: 84,
            tones: [Tone::Snow, Tone::Glacier, Tone::Shade],
            long: [0.1, 0.6],
            fast: 0.06,
            seconds: 0.,
            within: f64::INFINITY,
        }
    }
}

impl Trails {
    pub fn draw(&self, picture: &mut Picture) {
        let ([x, y], size) = (self.middle, [picture.width, picture.height].map(|long| long as f64));
        let corner = x.max(size[0] - x).hypot(y.max(size[1] - y));
        let [short, long] = self.long;
        for i in 0..self.many {
            let [angle, out, own] = [0, 100, 200].map(|more| scattered(i + more));
            // As dense far out as near.
            let radius = self.radius + out.sqrt() * (corner - self.radius).max(40.);
            if radius > self.within {
                continue;
            }
            let angle = angle * TAU + self.seconds * self.fast * (0.8 + 0.4 * own);
            let pixels = ((short + (long - short) * own).min(TAU) * radius).ceil();
            // From its front to its end. A turn by the same angle each time is quicker than a sine for each pixel.
            let (sin, cos) = (-self.fast.signum() / radius).sin_cos();
            let (mut down, mut across) = angle.sin_cos();
            for pixel in 0..pixels as usize {
                let tone = match pixel as f64 / pixels {
                    part if part < 0.12 => self.tones[0],
                    part if part < 0.55 => self.tones[1],
                    _ => self.tones[2],
                };
                picture.set((x + across * radius).round() as i32, (y + down * radius).round() as i32, tone);
                (across, down) = (across * cos - down * sin, down * cos + across * sin);
            }
        }
    }
}

/// From 0 to 1, always the same for the same number.
fn scattered(i: usize) -> f64 {
    ((i as f64 * 127.1 + 3.7).sin() * 43_758.545_3).rem_euclid(1.)
}
