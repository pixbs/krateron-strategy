//! What every sound is made of: tones that fade, noise, curves and filters. Written so that a compiler
//! can do several samples at a time. What many instruments call is not copied into each of them (`inline(never)`):
//! the program for the web would grow by it.

use std::f64::consts::{PI, TAU};

use crate::chance::Chance;

/// Samples a second.
pub const RATE: usize = 32_000;
/// Samples done at once.
const WIDE: usize = 8;
/// Samples between two points of a curve: half a millisecond.
const FINE: usize = 16;
/// What is softer than this is over.
const SILENT: f64 = 1e-5;

/// Room for a sound, silent, in whole steps of a curve.
#[inline(never)]
pub fn silence(seconds: f32) -> Vec<f32> {
    vec![0.0; ((seconds * RATE as f32) as usize).next_multiple_of(FINE)]
}

/// Eight hands of a clock, one for each sample of a step: where a tone stands and how loud it is.
struct Hands {
    sin: [f32; WIDE],
    cos: [f32; WIDE],
    turn: [f32; 2],
}

impl Hands {
    /// `long` is the time in which it falls to a third, in seconds.
    fn new(freq: f32, start: f32, loud: f32, long: f32) -> Hands {
        let at = |sample: f64| {
            let size = (-sample / (f64::from(long) * RATE as f64)).exp();
            let (sin, cos) = (TAU * f64::from(freq) * sample / RATE as f64).sin_cos();
            (size * sin, size * cos)
        };
        let (sin, cos) = f64::from(start).sin_cos();
        let (mut hands, (up, on)) =
            (Hands { sin: [0.0; WIDE], cos: [0.0; WIDE], turn: [0.0; 2] }, at(WIDE as f64));
        hands.turn = [up as f32, on as f32];
        for lane in 0..WIDE {
            let (s, c) = at(lane as f64);
            hands.sin[lane] = (f64::from(loud) * (s * cos + c * sin)) as f32;
            hands.cos[lane] = (f64::from(loud) * (c * cos - s * sin)) as f32;
        }
        hands
    }

    fn step(&mut self) {
        let [up, on] = self.turn;
        for lane in 0..WIDE {
            let (sin, cos) = (self.sin[lane], self.cos[lane]);
            self.sin[lane] = sin * on + cos * up;
            self.cos[lane] = cos * on - sin * up;
        }
    }
}

/// Adds a tone that fades.
pub fn tone(out: &mut [f32], freq: f32, start: f32, loud: f32, long: f32) {
    let heard = f64::from(long) * (f64::from(loud.abs()) / SILENT).ln().max(0.0) * RATE as f64;
    let mut hands = Hands::new(freq, start, loud, long);
    for part in out.as_chunks_mut::<WIDE>().0.iter_mut().take(heard as usize / WIDE + 1) {
        part.iter_mut().zip(hands.sin).for_each(|(sample, sin)| *sample += sin);
        hands.step();
    }
}

/// A tone that bends itself: sin(x + bend sin x), with a bend below 1.
pub fn bent(freq: f32, bend: &[f32]) -> Vec<f32> {
    let mut out = vec![0.0; bend.len()];
    let mut hands = Hands::new(freq, 0.0, 1.0, f32::INFINITY);
    for (part, bend) in out.as_chunks_mut::<WIDE>().0.iter_mut().zip(bend.as_chunks::<WIDE>().0) {
        for lane in 0..WIDE {
            let more = bend[lane] * hands.sin[lane];
            let two = more * more;
            let sin = more * (1.0 - two / 6.0 * (1.0 - two / 20.0 * (1.0 - two / 42.0)));
            let cos = 1.0 - two / 2.0 * (1.0 - two / 12.0 * (1.0 - two / 30.0));
            part[lane] = hands.sin[lane] * cos + hands.cos[lane] * sin;
        }
        hands.step();
    }
    out
}

/// `base` to the power of `by`. Few functions of the machine are used, for the web brings its own: they weigh.
pub fn power(base: f32, by: f32) -> f32 {
    (f64::from(by) * f64::from(base).ln()).exp() as f32
}

/// Sine and cosine of a part of a turn, without a branch.
pub fn turned(turn: f32) -> (f32, f32) {
    // To half a turn at most, then half of that: there the first terms of the series are enough.
    let x = (turn - (turn + turn.signum() / 2.0) as i32 as f32) * TAU as f32 / 2.0;
    let two = x * x;
    let sin = x * (1.0 - two / 6.0 * (1.0 - two / 20.0 * (1.0 - two / 42.0 * (1.0 - two / 72.0))));
    let cos = 1.0 - two / 2.0 * (1.0 - two / 12.0 * (1.0 - two / 30.0 * (1.0 - two / 56.0)));
    (2.0 * sin * cos, cos * cos - sin * sin)
}

/// Makes a sound follow a curve over time.
#[inline(never)]
pub fn shape(out: &mut [f32], curve: &dyn Fn(f32) -> f32) {
    let mut now = curve(0.0);
    for (point, part) in out.as_chunks_mut::<FINE>().0.iter_mut().enumerate() {
        let next = curve(((point + 1) * FINE) as f32 / RATE as f32);
        for (step, sample) in part.iter_mut().enumerate() {
            *sample *= now + (next - now) * (step as f32 / FINE as f32);
        }
        now = next;
    }
}

/// A slow line of chance between about -1 and 1, with a new aim every `every` seconds.
pub fn wander(chance: &mut Chance, seconds: f32, every: f32) -> impl Fn(f32) -> f32 + use<> {
    let aims: Vec<f32> = (0..(seconds / every) as usize + 4).map(|_| 0.6 * chance.normal()).collect();
    move |t| {
        let (at, part) = ((t / every) as usize, (t / every).fract());
        let part = part * part * (3.0 - 2.0 * part);
        aims[at] * (1.0 - part) + aims[at + 1] * part
    }
}

/// A filter with two poles, for two sides, at so many samples a second.
pub struct Filter {
    /// Of the sample, of that and what was before it twice, of what was before it twice.
    by: [f32; 5],
    held: [[f32; 2]; 2],
}

impl Filter {
    pub const fn new([b0, b1, b2, a1, a2]: [f32; 5]) -> Filter {
        Filter { by: [b0, b1 - a1 * b0, b2 - a2 * b0, a1, a2], held: [[0.0; 2]; 2] }
    }

    #[inline(never)]
    fn corner(freq: f32, rate: usize) -> f64 {
        let (sin, cos) = (PI * f64::from(freq) / rate as f64).sin_cos();
        sin / cos
    }

    /// Takes off what is low, with one pole.
    pub fn above(freq: f32, rate: usize) -> Filter {
        let k = Filter::corner(freq, rate) as f32;
        Filter::new([1.0 / (1.0 + k), -1.0 / (1.0 + k), 0.0, (k - 1.0) / (k + 1.0), 0.0])
    }

    /// Takes off what is high, with one pole.
    pub fn below(freq: f32, rate: usize) -> Filter {
        let k = Filter::corner(freq, rate) as f32;
        Filter::new([k / (1.0 + k), k / (1.0 + k), 0.0, (k - 1.0) / (k + 1.0), 0.0])
    }

    /// Two poles, Butterworth. `through`: what the filter lets through.
    fn two(freq: f32, rate: usize, through: impl Fn(f32) -> [f32; 3]) -> Filter {
        let k = Filter::corner(freq, rate) as f32;
        let all = 1.0 + 2f32.sqrt() * k + k * k;
        let [b0, b1, b2] = through(k);
        Filter::new([b0, b1, b2, 2.0 * (k * k - 1.0), 1.0 - 2f32.sqrt() * k + k * k].map(|x| x / all))
    }

    /// Takes off what is low, with two poles.
    pub fn well_above(freq: f32, rate: usize) -> Filter {
        Filter::two(freq, rate, |_| [1.0, -2.0, 1.0])
    }

    /// Takes off what is high, with two poles.
    pub fn well_below(freq: f32, rate: usize) -> Filter {
        Filter::two(freq, rate, |k| [k * k, 2.0 * k * k, k * k])
    }

    /// Two filters with two poles each, Butterworth: they let through what lies between two heights.
    #[inline(never)]
    pub fn band(low: f32, high: f32, rate: usize) -> [Filter; 2] {
        let [low, high] = [low, high].map(|freq| Filter::corner(freq, rate));
        let (wide, middle) = ((high - low) / 2.0, low * high);
        // The pole of a low pass at 135 degrees becomes two, one near each end.
        let (re, im) = (-wide / 2f64.sqrt(), wide / 2f64.sqrt());
        let (square_re, square_im) = (re * re - im * im - middle, 2.0 * re * im);
        let size = (square_re * square_re + square_im * square_im).sqrt();
        let root = [((size + square_re) / 2.0).sqrt(), -((size - square_re) / 2.0).sqrt()];
        [1.0, -1.0].map(|sign| {
            let (re, im) = (re + sign * root[0], im + sign * root[1]);
            let far = re * re + im * im;
            let all = 1.0 - 2.0 * re + far;
            let by = [2.0 * wide, 0.0, -2.0 * wide, 2.0 * (far - 1.0), 1.0 + 2.0 * re + far];
            Filter::new(by.map(|x| (x / all) as f32))
        })
    }

    /// Over a whole sound with one side.
    #[inline(never)]
    pub fn over(mut self, sound: &mut [f32]) {
        self.along(sound);
    }

    /// Over a sound with one side that comes in parts.
    pub fn along(&mut self, sound: &mut [f32]) {
        let ([b0, b1, b2, a1, a2], [[mut one, _], [mut two, _]]) = (self.by, self.held);
        for sample in sound {
            let x = *sample;
            *sample = b0 * x + one;
            // The next sample waits for as little as possible: only for `one`.
            (one, two) = ((b1 * x + two) - a1 * one, b2 * x - a2 * one);
        }
        self.held = [[one, 0.0], [two, 0.0]];
    }

    /// Over a sound with one side that comes in parts, and through another filter after it: both work at the same time.
    pub fn both(&mut self, other: &mut Filter, sound: &mut [f32]) {
        let ([b0, b1, b2, a1, a2], [[mut one, _], [mut two, _]]) = (self.by, self.held);
        let ([d0, d1, d2, c1, c2], [[mut three, _], [mut four, _]]) = (other.by, other.held);
        for sample in sound {
            let x = *sample;
            let y = b0 * x + one;
            (one, two) = ((b1 * x + two) - a1 * one, b2 * x - a2 * one);
            *sample = d0 * y + three;
            (three, four) = ((d1 * y + four) - c1 * three, d2 * y - c2 * three);
        }
        self.held = [[one, 0.0], [two, 0.0]];
        other.held = [[three, 0.0], [four, 0.0]];
    }

    /// The next sample of both sides.
    #[inline]
    pub fn pass(&mut self, x: [f32; 2]) -> [f32; 2] {
        let ([b0, b1, b2, a1, a2], [one, two]) = (self.by, self.held);
        self.held = [
            std::array::from_fn(|side| (b1 * x[side] + two[side]) - a1 * one[side]),
            std::array::from_fn(|side| b2 * x[side] - a2 * one[side]),
        ];
        std::array::from_fn(|side| b0 * x[side] + one[side])
    }
}
