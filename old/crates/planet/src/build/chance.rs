//! Random numbers and noise, whole-number exact, the same on every machine.

/// The random generator mulberry32: 0 to 1, 1 never.
pub struct Random(pub u32);

impl Random {
    pub fn draw(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let a = self.0;
        let t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        let t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.
    }
}

/// 0 to 1 from up to four whole numbers.
pub fn hash<const N: usize>(parts: [i32; N]) -> f64 {
    let odd = [0x27d4_eb2d, 0x1656_67b1, 0x9e37_79b1, 0x85eb_ca6b_u32];
    let mut h = parts.iter().zip(odd).fold(0, |h, (part, odd)| h ^ (*part as u32).wrapping_mul(odd));
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    f64::from(h ^ (h >> 15)) / 4_294_967_296.
}

/// Smooth noise in space, 0 to 1. Give it a point divided by the size of the pattern.
pub fn noise3(p: [f64; 3], seed: i32) -> f64 {
    let whole = p.map(f64::floor);
    let [x, y, z] = std::array::from_fn(|k| {
        let t = p[k] - whole[k];
        t * t * (3. - 2. * t)
    });
    let [i, j, k] = whole.map(|v| v as i32);
    let mix = |a: f64, b: f64, t: f64| a + (b - a) * t;
    let row = |j, k| mix(hash([i, j, k, seed]), hash([i + 1, j, k, seed]), x);
    let layer = |k| mix(row(j, k), row(j + 1, k), y);
    mix(layer(k), layer(k + 1), z)
}
