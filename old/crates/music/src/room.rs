//! The small room every song is played in. What it answers was written down by `notes.py` at 8,000 samples a second.

use std::f32::consts::{PI, TAU};

use crate::sound::turned;

/// Samples of the song that go in and come out at once, and the samples of the room that makes.
pub const BLOCK: usize = FRESH * SLOW;
const FRESH: usize = 12_288;
/// So many samples of the song are one of the room.
const SLOW: usize = 4;
const SIZE: usize = 16_384;
const RATE: f32 = 8_000.0;
/// The time in which its answer falls to a third, taken out of the file.
const FADE: f32 = 0.083;
/// The way down to few samples and back up: how many samples each of them hears.
const HEARD: usize = 33;
/// Both ways make it late, by so many samples of the room. Nothing comes back so soon, so its answer starts later.
const LATE: usize = (HEARD - 1) / SLOW;

static ANSWER: &[u8] = include_bytes!("../notes/room.bin");

pub struct Room {
    /// What comes back at each height, of the side itself and of the other one.
    own: Wave,
    other: Wave,
    turns: Vec<[f32; 2]>,
    low: [f32; HEARD],
    /// The end of the last block: of the song, of what the room heard, of what comes out.
    sent: [Vec<f32>; 2],
    past: Wave,
    rest: [[f32; HEARD]; 2],
}

/// Left and right together, as the two parts of one number.
#[derive(Clone)]
struct Wave([Vec<f32>; 2]);

impl Room {
    pub fn new() -> Room {
        let (most, answer) = ANSWER.split_first_chunk().expect("the file of the room begins with a number");
        let most = f32::from_le_bytes(*most);
        let turns: Vec<[f32; 2]> = (0..SIZE).map(|k| turned(k as f32 / SIZE as f32).into()).collect();
        let mut wave = Wave([vec![0.0; SIZE], vec![0.0; SIZE]]);
        for (side, answer) in answer.chunks_exact(answer.len() / 2).enumerate() {
            for (at, byte) in answer.iter().enumerate().skip(LATE) {
                wave.0[side][at - LATE] =
                    most * f32::from(*byte as i8) * (-(at as f32) / RATE / FADE).exp() / SIZE as f32;
            }
        }
        wave.turn(&turns);
        let (mut own, mut other) = (wave.clone(), wave.clone());
        let [re, im] = &wave.0;
        for k in 0..SIZE {
            // The two answers come apart: left is what mirrors itself, right is the rest.
            let far = (SIZE - k) % SIZE;
            let left = [(re[k] + re[far]) / 2.0, (im[k] - im[far]) / 2.0];
            let right = [(im[k] + im[far]) / 2.0, (re[far] - re[k]) / 2.0];
            for part in 0..2 {
                own.0[part][k] = (left[part] + right[part]) / 2.0;
                other.0[part][k] = (left[part] - right[part]) / 2.0;
            }
        }
        let low: [f32; HEARD] = std::array::from_fn(|k| {
            let x = PI / SLOW as f32 * (k as f32 - (HEARD / 2) as f32);
            let step = if x == 0.0 { 1.0 } else { turned(x / TAU).0 / x };
            step / SLOW as f32 * (0.54 - 0.46 * turned(k as f32 / (HEARD - 1) as f32).1)
        });
        let empty = Wave([vec![0.0; SIZE - FRESH], vec![0.0; SIZE - FRESH]]);
        Room {
            own,
            other,
            turns,
            low,
            sent: [vec![0.0; HEARD - 1], vec![0.0; HEARD - 1]],
            past: empty,
            rest: [[0.0; HEARD]; 2],
        }
    }

    /// Adds to `out` what the room answers to `sent`. Both are one block, and blocks follow each other.
    pub fn answer(&mut self, sent: &[Vec<f32>; 2], out: &mut [Vec<f32>; 2]) {
        let mut wave = self.past.clone();
        for (side, sent) in sent.iter().enumerate() {
            let heard = &mut self.sent[side];
            heard.extend(sent);
            wave.0[side].extend(heard.windows(HEARD).step_by(SLOW).map(|near| dot(near, &self.low)));
            heard.drain(..BLOCK);
            self.past.0[side].copy_from_slice(&wave.0[side][FRESH..]);
        }
        wave.turn(&self.turns);
        let [re, im] = &wave.0;
        let mut back = Wave([vec![0.0; SIZE], vec![0.0; SIZE]]);
        for k in 0..SIZE {
            let far = (SIZE - k) % SIZE;
            let ([a, b], [c, d]) =
                ([self.own.0[0][k], self.own.0[1][k]], [self.other.0[0][k], self.other.0[1][k]]);
            // Turned round, so that the same way leads back.
            back.0[1][k] = re[k] * a - im[k] * b + re[far] * c + im[far] * d;
            back.0[0][k] = re[k] * b + im[k] * a + re[far] * d - im[far] * c;
        }
        back.turn(&self.turns);
        for ((out, rest), back) in out.iter_mut().zip(&mut self.rest).zip(back.0.iter().rev()) {
            // What still comes out of the last block, and room for what this one leaves over.
            out.extend([0.0; HEARD]);
            out.iter_mut().zip(&*rest).for_each(|(sample, rest)| *sample += rest);
            for (at, loud) in back[SIZE - FRESH..].iter().enumerate() {
                let near = &mut out[at * SLOW..at * SLOW + HEARD];
                near.iter_mut().zip(&self.low).for_each(|(sample, low)| *sample += loud * SLOW as f32 * low);
            }
            rest.copy_from_slice(&out[BLOCK..]);
            out.truncate(BLOCK);
        }
    }
}

/// The sum of the products, four at a time.
fn dot(a: &[f32], b: &[f32; HEARD]) -> f32 {
    let mut sums = [0.0; 4];
    for (a, b) in a[1..].as_chunks::<4>().0.iter().zip(b[1..].as_chunks::<4>().0) {
        for lane in 0..4 {
            sums[lane] += a[lane] * b[lane];
        }
    }
    a[0] * b[0] + sums[0] + sums[1] + sums[2] + sums[3]
}

impl Wave {
    /// From time to height: the fast Fourier transform of Stockham, four parts at a time, which leaves all in order.
    fn turn(&mut self, turns: &[[f32; 2]]) {
        let mut to = Wave([vec![0.0; SIZE], vec![0.0; SIZE]]);
        let (mut part, mut wide) = (SIZE / 4, 1);
        while part > 0 {
            let [re, im] = &self.0;
            let [to_re, to_im] = &mut to.0;
            let ends = to_re.chunks_exact_mut(4 * wide).zip(to_im.chunks_exact_mut(4 * wide));
            for (p, (to_re, to_im)) in ends.enumerate() {
                let from = [0, 1, 2, 3].map(|k| (p + k * part) * wide..(p + k * part + 1) * wide);
                let [a, b, c, d] = from.clone().map(|from| &re[from]);
                let [e, f, g, h] = from.map(|from| &im[from]);
                let [t1, t2, t3] = [1, 2, 3].map(|k| turns[k * p * wide]);
                let (re01, re23) = to_re.split_at_mut(2 * wide);
                let (im01, im23) = to_im.split_at_mut(2 * wide);
                let ((re0, re1), (re2, re3)) = (re01.split_at_mut(wide), re23.split_at_mut(wide));
                let ((im0, im1), (im2, im3)) = (im01.split_at_mut(wide), im23.split_at_mut(wide));
                for q in 0..wide {
                    let (sum, less) = ([a[q] + c[q], e[q] + g[q]], [a[q] - c[q], e[q] - g[q]]);
                    let (more, turned) = ([b[q] + d[q], f[q] + h[q]], [f[q] - h[q], d[q] - b[q]]);
                    let by = |[x, y]: [f32; 2], [sin, cos]: [f32; 2]| (x * cos + y * sin, y * cos - x * sin);
                    (re0[q], im0[q]) = (sum[0] + more[0], sum[1] + more[1]);
                    (re1[q], im1[q]) = by([less[0] + turned[0], less[1] + turned[1]], t1);
                    (re2[q], im2[q]) = by([sum[0] - more[0], sum[1] - more[1]], t2);
                    (re3[q], im3[q]) = by([less[0] - turned[0], less[1] - turned[1]], t3);
                }
            }
            std::mem::swap(self, &mut to);
            (part, wide) = (part / 4, wide * 4);
        }
    }
}
