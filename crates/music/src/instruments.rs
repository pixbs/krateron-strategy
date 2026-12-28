//! The instruments, as `art/source/music/instruments.py` has them. Why each is as it is stands there.

use std::f32::consts::TAU;

use crate::list::{Kind, Who};
use crate::sound::{Chance, bent, shape, silence, tone};

/// Makes a sound. `take`: which of the many that chance makes of it.
pub fn play(kind: &Kind, take: u64) -> Vec<f32> {
    let chance = &mut Chance::new(take);
    match kind.who {
        Who::Keys => keys(kind),
        Who::Stone => stone(kind, chance),
        Who::Glass => glass(kind, chance),
    }
}

/// Up from nothing within `rise`, without a corner.
fn up(t: f32, rise: f32) -> f32 {
    ((t / rise).min(1.0) * TAU / 4.0).sin().powi(2)
}

/// A hand stops it after `seconds`.
fn stopped(t: f32, seconds: f32, long: f32) -> f32 {
    (-(t - seconds).max(0.0) / long).exp()
}

/// The last of it, so that it does not click.
fn end(t: f32, all: f32, long: f32) -> f32 {
    ((all - t) / long).clamp(0.0, 1.0)
}

fn keys(kind: &Kind) -> Vec<f32> {
    let (freq, strength, rise, ring) =
        (kind.freq, kind.strength, f32::from(kind.a) / 1_000.0, f32::from(kind.b) / 100.0);
    let high = ((freq - 90.0) / 300.0).clamp(0.12, 1.0);
    let long = 0.6 * ring * (350.0 / freq).powf(0.45).min(1.0);
    let all = (kind.seconds + 0.8).min(5.0 * long);
    let mut bend = silence(all);
    bend.fill(strength * high);
    shape(&mut bend, |t| 0.7 * (-t / 0.22).exp() + 0.75 * (-t / 0.9).exp());
    let mut out = bent(freq, &bend);
    shape(&mut out, |t| {
        strength
            * up(t, rise)
            * (1.0 - 0.2 * (-t / 0.1).exp())
            * (-t / long).exp()
            * stopped(t, kind.seconds, 0.09)
            * end(t, all, 0.05)
    });
    out
}

fn stone(kind: &Kind, chance: &mut Chance) -> Vec<f32> {
    let (freq, strength, ring) = (kind.freq, kind.strength, f32::from(kind.a) / 100.0);
    let long = 0.62 * ring * (220.0 / freq).powf(0.45);
    let all = 2.6 * ring;
    let mut out = silence(all);
    // The lowest tone always starts at the same place in its turn: `STARTS` in `notes.py`.
    for (ratio, share, less, hard) in [
        (1.0, 1.0, 1.0, 0.0),
        (2.0, 0.2, 1.5, 0.3),
        (2.76, 0.3, 3.2, 0.7),
        (5.4, 0.24, 7.0, 1.2),
        (8.93, 0.14, 12.0, 1.6),
        (13.3, 0.07, 18.0, 2.0f32),
    ] {
        if freq * ratio < 14_000.0 {
            let start = if ratio == 1.0 { 0.3 } else { 0.3 + 0.3 * chance.next() };
            tone(&mut out, freq * ratio, start, share * strength.powf(hard), long / less);
        }
    }
    tone(&mut out, freq * 2f32.powf(3.0 / 1_200.0), 0.0, 0.35, long * 1.3);
    let mut knock = chance.noise(0.06, 250.0, 7_000.0);
    shape(&mut knock, |t| 0.3 * strength * (-t / 0.005).exp());
    out.iter_mut().zip(knock).for_each(|(sample, knock)| *sample += knock);
    shape(&mut out, |t| strength * (t / 0.0015).min(1.0) * end(t, all, 0.1));
    out
}

fn glass(kind: &Kind, chance: &mut Chance) -> Vec<f32> {
    let all = kind.seconds + 0.6;
    let mut out = silence(all);
    for (ratio, share, long) in [(1.0, 1.0, 0.55), (2.01, 0.42, 0.4), (3.02, 0.22, 0.25), (5.43, 0.06, 0.1)] {
        if kind.freq * ratio < 14_000.0 {
            let start = if ratio == 1.0 { 0.0 } else { TAU / 2.0 * chance.next() };
            tone(&mut out, kind.freq * ratio, start, share, long / (kind.freq / 500.0).sqrt());
        }
    }
    shape(&mut out, |t| {
        kind.strength * stopped(t, kind.seconds, 0.09) * (t / 0.008).min(1.0) * end(t, all, 0.05)
    });
    out
}
