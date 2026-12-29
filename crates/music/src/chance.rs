//! The chance of the approved songs, number by number: the generator PCG64 and the normal numbers of numpy.
//! With other numbers the wind of Orbit and the valve of Routine would be others too.

use std::sync::LazyLock;

use crate::sound::{Filter, silence};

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
        Chance::bits(self.state)
    }

    fn bits(state: u128) -> u64 {
        ((state >> 64) as u64 ^ state as u64).rotate_right((state >> 122) as u32)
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
    pub fn normal(&mut self) -> f32 {
        let mut one = [0.0];
        self.normals(&mut one);
        one[0]
    }

    fn normals(&mut self, out: &mut [f32]) {
        let steps = &*STEPS;
        // The state is held here and not in memory: nearly all the time goes into these few lines.
        let mut state = self.state;
        for out in out {
            state = state.wrapping_mul(Chance::BY).wrapping_add(self.step);
            let (step, size, x) = Step::of(steps, Chance::bits(state));
            *out = if size < step.sure {
                x as f32
            } else {
                self.state = state;
                let x = self.edge(steps);
                state = self.state;
                x as f32
            };
        }
        self.state = state;
    }

    /// One number in a hundred lies at the edge of its step.
    #[cold]
    fn edge(&mut self, steps: &[Step; 256]) -> f64 {
        let mut bits = Chance::bits(self.state);
        loop {
            let (step, size, x) = Step::of(steps, bits);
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
            bits = self.next();
        }
    }

    /// Noise between two heights.
    pub fn air(&mut self, seconds: f32, low: f32, high: f32) -> Vec<f32> {
        self.noise(seconds, Filter::band(low, high, WRITTEN))
    }

    /// Noise that went through filters, which are made for `WRITTEN`.
    pub fn noise<const N: usize>(&mut self, seconds: f32, mut filters: [Filter; N]) -> Vec<f32> {
        const PART: usize = 256;
        let mut left = (f64::from(seconds) * WRITTEN as f64 + 1e-3) as usize;
        let mut out = silence(seconds);
        // The last five samples of the part before, and those of this one.
        let mut then = [0.0; 5 + 3 * PART];
        let first = left.min(3);
        self.normals(&mut then[2 + 3 * PART..][..first]);
        through(&mut filters, &mut then[2 + 3 * PART..][..first]);
        left -= first;
        for out in out.chunks_mut(2 * PART) {
            then.copy_within(3 * PART.., 0);
            let new = &mut then[5..];
            let drawn = left.min(new.len());
            left -= drawn;
            self.normals(&mut new[..drawn]);
            new[drawn..].fill(0.0);
            through(&mut filters, &mut new[..drawn]);
            // Where three samples were are two now: one as it is, one between the next two, found from six around it.
            for (out, near) in out.as_chunks_mut::<2>().0.iter_mut().zip(then.windows(7).step_by(3)) {
                let ends = 3.0 * (near[1] + near[6]) - 25.0 * (near[2] + near[5]);
                *out = [near[2], (ends + 150.0 * (near[3] + near[4])) / 256.0];
            }
        }
        out
    }
}

fn through(filters: &mut [Filter], sound: &mut [f32]) {
    for pair in filters.chunks_mut(2) {
        match pair {
            [one, two] => one.both(two, sound),
            [one] => one.along(sound),
            _ => {}
        }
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

impl Step {
    /// The step in which a number lies, where in it, and the number. Its sign is a bit like the others: nothing to decide.
    fn of(steps: &[Step; 256], bits: u64) -> (&Step, i64, f64) {
        let (step, size) = (&steps[(bits & 0xff) as usize], (bits >> 9 & ((1 << 52) - 1)) as i64);
        (step, size, f64::from_bits((size as f64 * step.wide).to_bits() | (bits >> 8 & 1) << 63))
    }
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
