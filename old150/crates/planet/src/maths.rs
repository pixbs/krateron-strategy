//! Numbers and points in space. Only sums, products and roots, so that every machine gets the same picture.

use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }

    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn unit(self) -> Self {
        self * (1. / self.length())
    }

    /// The part of it that lies along the ground of a tile.
    pub fn along(self, up: Self) -> Self {
        self - up * self.dot(up)
    }
}

impl Add for Vec3 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Mul<f32> for Vec3 {
    type Output = Self;
    fn mul(self, k: f32) -> Self {
        Self::new(self.x * k, self.y * k, self.z * k)
    }
}

impl Neg for Vec3 {
    type Output = Self;
    fn neg(self) -> Self {
        self * -1.
    }
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a * (1. - t) + b * t
}

/// 0 at `from`, 1 at `to`, soft at both ends; `from` may be the larger one.
pub fn smooth(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Not `f32::floor`: that is a call into the system on a plain x86 processor.
pub fn floor(v: f32) -> i32 {
    let i = v as i32;
    i - i32::from(v < i as f32)
}

pub fn round(v: f32) -> i32 {
    floor(v + 0.5)
}

pub fn fract(v: f32) -> f32 {
    v - floor(v) as f32
}

/// The sine from its series: that of the standard library differs from system to system.
pub fn sin(v: f64) -> f64 {
    let half_turns = (v / std::f64::consts::PI).round();
    let x = v - half_turns * std::f64::consts::PI;
    let (mut term, mut sum) = (x, x);
    for k in 1..10 {
        term *= -x * x / f64::from(2 * k * (2 * k + 1));
        sum += term;
    }
    if half_turns as i64 % 2 == 0 { sum } else { -sum }
}

pub fn cos(v: f64) -> f64 {
    sin(v + std::f64::consts::FRAC_PI_2)
}

/// `base` to the power of `t` from 0 on, by roots, for the same reason as [`sin`].
pub fn power(base: f64, t: f64) -> f64 {
    if t > 1. {
        return base * power(base, t - 1.);
    }
    let (mut root, mut left, mut out) = (base, t.max(0.), 1.);
    if left == 1. {
        return base;
    }
    for _ in 0..40 {
        root = root.sqrt();
        left *= 2.;
        if left >= 1. {
            left -= 1.;
            out *= root;
        }
    }
    out
}

/// 0 to 1 from two whole numbers.
pub fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x27d4_eb2d) ^ b.wrapping_mul(0x1656_67b1);
    h = (h ^ h >> 15).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ h >> 12).wrapping_mul(0x297a_2d39);
    ((h ^ h >> 15) as f64 / 4_294_967_296.) as f32
}
