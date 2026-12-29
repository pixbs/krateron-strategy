//! The chance of the approved songs, number by number: the generator PCG64 and the normal numbers of numpy.
//! With other numbers the wind of Orbit and the valve of Routine would be others too.

use std::sync::LazyLock;

use crate::sound::{Filter, RATE};

/// The songs were written at so many samples a second, and noise needs a number for each.
pub const WRITTEN: usize = 48_000;

#[derive(Clone)]
pub struct Chance {
    state: u128,
    step: u128,
    /// The second half of a number of which only one half was used.
    pub half: Option<u32>,
}

impl Chance {
    const BY: u128 = 0x2360_ED05_1FC6_5DA4_4385_DF64_9FCC_F645;

    pub fn new(state: u128, step: u128) -> Chance {
        Chance { state, step, half: None }
    }

    /// So many numbers later.
    pub fn after(&self, mut count: u32) -> Chance {
        let (mut state, mut by, mut step) = (self.state, Chance::BY, self.step);
        while count > 0 {
            if count & 1 == 1 {
                state = state.wrapping_mul(by).wrapping_add(step);
            }
            step = by.wrapping_add(1).wrapping_mul(step);
            by = by.wrapping_mul(by);
            count >>= 1;
        }
        Chance { state, ..self.clone() }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(Chance::BY).wrapping_add(self.step);
        ((self.state >> 64) as u64 ^ self.state as u64).rotate_right((self.state >> 122) as u32)
    }

    /// From 0 to 1.
    pub fn even(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn from(&mut self, low: f64, high: f64) -> f32 {
        (low + (high - low) * self.even()) as f32
    }

    /// -1 or 1.
    pub fn side(&mut self) -> f32 {
        let half = self.half.take().unwrap_or_else(|| {
            let whole = self.next();
            self.half = Some((whole >> 32) as u32);
            whole as u32
        });
        if half >> 31 == 1 { 1.0 } else { -1.0 }
    }

    /// Around 0, mostly within 1: the ziggurat of Marsaglia and Tsang.
    pub fn normal(&mut self) -> f64 {
        let steps = &*STEPS;
        loop {
            let bits = self.next();
            let (step, size) = (&steps[(bits & 0xff) as usize], (bits >> 9 & ((1 << 52) - 1)) as i64);
            // Its sign is a bit like the others: nothing to decide.
            let x = f64::from_bits((size as f64 * step.wide).to_bits() | (bits >> 8 & 1) << 63);
            if size < step.sure {
                return x;
            }
            if bits & 0xff == 0 {
                loop {
                    let far = -(1.0 - self.even()).ln() / LAST;
                    let high = -(1.0 - self.even()).ln();
                    if high + high > far * far {
                        return if size >> 8 & 1 == 1 { -LAST - far } else { LAST + far };
                    }
                }
            }
            if (step.above - step.high) * self.even() + step.high < (-0.5 * x * x).exp() {
                return x;
            }
        }
    }

    /// Noise between two heights.
    pub fn air(&mut self, seconds: f32, low: f32, high: f32) -> Vec<f32> {
        self.noise(seconds, Filter::band(low, high, WRITTEN))
    }

    /// Noise that went through filters, which are made for `WRITTEN`.
    pub fn noise<const N: usize>(&mut self, seconds: f32, mut filters: [Filter; N]) -> Vec<f32> {
        let count = ((seconds * RATE as f32) as usize).next_multiple_of(16);
        // A little more at both ends: a sample between two others is found from six.
        let mut then = vec![0.0; count / 2 * 3 + 5];
        for sample in &mut then[2..][..(f64::from(seconds) * WRITTEN as f64 + 1e-3) as usize] {
            // One sample through all filters, and not all through one: they work side by side.
            *sample = filters.iter_mut().fold(self.normal() as f32, |sample, filter| filter.pass(0, sample));
        }
        let mut out = vec![0.0; count];
        // Where three samples were are two now: one as it is, one between the next two.
        for (out, near) in out.as_chunks_mut::<2>().0.iter_mut().zip(then.windows(7).step_by(3)) {
            let ends = 3.0 * (near[1] + near[6]) - 25.0 * (near[2] + near[5]);
            *out = [near[2], (ends + 150.0 * (near[3] + near[4])) / 256.0];
        }
        out
    }
}

/// Where the last step of the ziggurat begins, and how large each step is.
const LAST: f64 = 3.654_152_885_361_009;
const AREA: f64 = 0.004_928_673_233_99;

#[derive(Clone, Copy)]
struct Step {
    /// Below this a number surely lies under the curve.
    sure: i64,
    wide: f64,
    high: f64,
    /// How high the step above it is.
    above: f64,
}

static STEPS: LazyLock<[Step; 256]> = LazyLock::new(|| {
    let (curve, whole) = (|x: f64| (-0.5 * x * x).exp(), (1u64 << 52) as f64);
    let base = AREA / curve(LAST);
    let mut steps =
        [Step { sure: (LAST / base * whole) as i64, wide: base / whole, high: 1.0, above: 0.0 }; 256];
    let mut x = LAST;
    for at in (1..256).rev() {
        let (high, next) = (curve(x), (-2.0 * (AREA / x + curve(x)).min(1.0).ln()).sqrt());
        steps[at] = Step { sure: (next / x * whole) as i64, wide: x / whole, high, above: curve(next) };
        x = next;
    }
    steps[1].sure = 0;
    steps
});
