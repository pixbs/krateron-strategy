//! The instruments, as `art/source/music/instruments.py` has them. Why each is as it is stands there.

use std::f32::consts::TAU;

use crate::chance::{Chance, WRITTEN};
use crate::list::{Kind, Who};
use crate::sound::{Filter, RATE, bent, power, shape, silence, tone, turned, wander};

/// One side for a sound that stands somewhere, two for a wide one.
pub type Sound = Vec<Vec<f32>>;

pub fn play(kind: &Kind) -> Sound {
    let chance = &mut kind.chance.clone();
    match kind.who {
        Who::Keys => vec![keys(kind)],
        Who::Stone => vec![stone(kind, chance)],
        Who::Glass => vec![glass(kind, chance)],
        Who::Breath => vec![breath(kind, chance)],
        Who::Halo => halo(kind, chance),
        Who::Pluck => vec![pluck(kind, chance)],
        Who::Hush => vec![hush(kind, chance)],
        Who::Stamp => vec![slowed(stamp(chance), kind.b)],
        Who::Clack => vec![slowed(clack(kind, chance), kind.b)],
        Who::Pour => vec![slowed(pour(kind, chance), kind.b)],
        Who::Speak => vec![slowed(speak(kind), kind.b)],
        Who::Vibes => vibes(kind, chance),
        Who::Page => page(kind, chance),
        Who::Desk => desk(chance),
        Who::Seal => seal(chance),
        Who::Harp => vec![harp(kind, chance)],
        Who::Horn => vec![horn(kind, chance)],
        Who::Skin => skin(kind, chance),
    }
}

/// The same sound, slower and lower. `speed` 200 leaves it as it is.
fn slowed(sound: Vec<f32>, speed: u8) -> Vec<f32> {
    if speed == 200 {
        return sound;
    }
    let step = f32::from(speed) / 200.0;
    let at = (0..((sound.len() - 1) as f32 / step) as usize).map(|sample| sample as f32 * step);
    at.map(|at| sound[at as usize] + (sound[at as usize + 1] - sound[at as usize]) * at.fract()).collect()
}

/// A height so many hundredths of a half tone higher.
#[inline(never)]
fn cents(value: f32) -> f32 {
    power(2.0, value / 1_200.0)
}

/// Up in `rise`, down in `fall` after `hold`, without a corner.
#[inline(never)]
fn swell(t: f32, rise: f32, hold: f32, fall: f32) -> f32 {
    up(t, rise) * (1.0 - up(t - hold, fall))
}

#[inline(never)]
fn add(out: &mut [f32], more: &[f32], loud: f32) {
    out.iter_mut().zip(more).for_each(|(sample, more)| *sample += loud * more);
}

/// Up from nothing within `rise`, without a corner.
#[inline(never)]
fn up(t: f32, rise: f32) -> f32 {
    turned((t / rise).clamp(0.0, 1.0) / 4.0).0.powi(2)
}

/// A hand stops it after `seconds`.
#[inline(never)]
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
    let long = 0.6 * ring * power(350.0 / freq, 0.45).min(1.0);
    let all = (kind.seconds + 0.8).min(5.0 * long);
    let mut bend = silence(all);
    bend.fill(strength * high);
    shape(&mut bend, &|t| 0.7 * (-t / 0.22).exp() + 0.75 * (-t / 0.9).exp());
    let mut out = bent(freq, &bend);
    shape(&mut out, &|t| {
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
    let long = 0.62 * ring * power(220.0 / freq, 0.45);
    let all = 2.6 * ring;
    let mut out = silence(all);
    for (ratio, share, less, hard) in [
        (1.0, 1.0, 1.0, 0.0),
        (2.0, 0.2, 1.5, 0.3),
        (2.76, 0.3, 3.2, 0.7),
        (5.4, 0.24, 7.0, 1.2),
        (8.93, 0.14, 12.0, 1.6),
        (13.3, 0.07, 18.0, 2.0f32),
    ] {
        // Its two lowest tones are pure.
        let off = 2.5 * chance.normal();
        let height = freq * ratio * if ratio > 2.0 { cents(off) } else { 1.0 };
        if height < 14_000.0 {
            let start = chance.from(0.0, 0.6);
            tone(&mut out, height, start, share * power(strength, hard), long / less);
        }
    }
    tone(&mut out, freq * cents(3.0), 0.0, 0.35, long * 1.3);
    let mut knock = chance.air(0.06, 250.0, 7_000.0);
    shape(&mut knock, &|t| 0.3 * strength * (-t / 0.005).exp());
    add(&mut out, &knock, 1.0);
    shape(&mut out, &|t| strength * (t / 0.0015).min(1.0) * end(t, all, 0.1));
    if kind.b > 0 {
        Filter::well_below(f32::from(kind.b) * 100.0, RATE).over(&mut out);
    }
    out
}

fn glass(kind: &Kind, chance: &mut Chance) -> Vec<f32> {
    let all = kind.seconds + 0.6;
    let mut out = silence(all);
    for (ratio, share, long) in [(1.0, 1.0, 0.55), (2.01, 0.42, 0.4), (3.02, 0.22, 0.25), (5.43, 0.06, 0.1)] {
        if kind.freq * ratio < 14_000.0 {
            let start = chance.from(0.0, TAU.into());
            tone(&mut out, kind.freq * ratio, start, share, long / (kind.freq / 500.0).sqrt());
        }
    }
    shape(&mut out, &|t| {
        kind.strength * stopped(t, kind.seconds, 0.09) * (t / 0.008).min(1.0) * end(t, all, 0.05)
    });
    out
}

/// Air around a tone, always as strong.
fn pipe(freq: f32, seconds: f32, chance: &mut Chance) -> Vec<f32> {
    let mut air = chance.air(seconds, freq * 0.87, freq * 1.13);
    let power = air.iter().map(|x| x * x).sum::<f32>() / air.len() as f32;
    air.iter_mut().for_each(|sample| *sample /= power.sqrt());
    air
}

/// It comes and goes.
fn blown(out: &mut [f32], kind: &Kind) {
    let [rise, fall] = [kind.a, kind.b].map(|x| f32::from(x) / 10.0);
    shape(out, &|t| swell(t, rise, kind.seconds - fall, fall));
}

/// The air around the tone of a pipe, for one side: each has its own.
fn breath(kind: &Kind, chance: &mut Chance) -> Vec<f32> {
    let mut out = pipe(kind.freq, kind.seconds, chance);
    blown(&mut out, kind);
    out
}

/// What lies above the breath, much softer. Half of it is made and then heard backwards, on the other side the other way
/// round: nobody can tell, and it is a quarter of the work.
fn halo(kind: &Kind, chance: &mut Chance) -> Sound {
    let half = kind.seconds / 2.0;
    let mut there = chance.air(half, 500.0, 3_000.0);
    there.iter_mut().for_each(|sample| *sample *= 0.12);
    for (order, share) in [(2.0, 0.35), (3.0, 0.12)] {
        add(&mut there, &pipe(kind.freq * order, half, chance), share);
    }
    let back: Vec<f32> = there.iter().rev().copied().collect();
    let mut sides = vec![[&there[..], &back].concat(), [&back[..], &there].concat()];
    sides.iter_mut().for_each(|side| blown(side, kind));
    sides
}

fn pluck(kind: &Kind, chance: &mut Chance) -> Vec<f32> {
    let long = 0.2 * power(200.0 / kind.freq, 0.2);
    let all = 7.0 * long;
    let mut out = silence(all);
    for order in (1..9).map(|order| order as f32).filter(|order| kind.freq * order < 3_200.0) {
        let share = turned(order * 0.13).0 / power(order, 1.7 - 0.4 * kind.strength);
        tone(
            &mut out,
            kind.freq * order * cents(0.3 * order * order),
            0.0,
            share,
            long / (0.55 + 0.45 * order),
        );
    }
    let mut nail = chance.air(0.1, 120.0, 900.0);
    shape(&mut nail, &|t| 0.1 * (-t / 0.008).exp());
    add(&mut out, &nail, 1.0);
    shape(&mut out, &|t| kind.strength * (t / 0.004).min(1.0) * end(t, all, 0.05));
    out
}

fn hush(kind: &Kind, chance: &mut Chance) -> Vec<f32> {
    let mut out = chance.air(kind.seconds + 0.05, 1_500.0, 4_200.0);
    shape(&mut out, &|t| swell(t, 0.025, 0.03, kind.seconds - 0.03));
    out
}

/// A tone that falls: from `freq + over` to `freq` in about `long` seconds.
fn falling(seconds: f32, freq: f32, over: f32, long: f32, start: f32) -> Vec<f32> {
    let mut turn = silence(seconds);
    for (at, turn) in turn.iter_mut().enumerate() {
        let t = at as f32 / RATE as f32;
        *turn = start + freq * t + over * long * (1.0 - (-t / long).exp());
    }
    turn.iter().map(|turn| turned(*turn).0).collect()
}

fn stamp(chance: &mut Chance) -> Vec<f32> {
    let mut out = falling(0.5, 62.0, 40.0, 0.02, 0.0);
    shape(&mut out, &|t| (-t / 0.085).exp());
    tone(&mut out, 172.0, 0.0, 0.6, 0.03);
    tone(&mut out, 311.0, 0.0, 0.3, 0.016);
    let mut foot = chance.noise(0.5, &mut [Filter::well_below(420.0, WRITTEN)]);
    shape(&mut foot, &|t| 0.5 * (-t / 0.018).exp());
    add(&mut out, &foot, 1.0);
    shape(&mut out, &|t| (t / 0.003).min(1.0));
    out
}

fn clack(kind: &Kind, chance: &mut Chance) -> Vec<f32> {
    let mut out = silence(0.2);
    for (ratio, share, long) in [(1.0, 1.0, 0.026), (1.51, 0.5, 0.017), (2.13, 0.2, 0.01)] {
        tone(&mut out, kind.freq * ratio, 0.0, share, long);
    }
    let mut knock = chance.noise(0.2, &mut [Filter::well_below(1_300.0, WRITTEN)]);
    shape(&mut knock, &|t| 0.35 * (-t / 0.005).exp());
    add(&mut out, &knock, 1.0);
    shape(&mut out, &|t| (t / 0.002).min(1.0));
    out
}

fn pour(kind: &Kind, chance: &mut Chance) -> Vec<f32> {
    let [low, high] = Filter::band(350.0, 1_500.0, WRITTEN);
    let mut out = chance.noise(kind.seconds, &mut [low, high, Filter::well_below(1_500.0, WRITTEN)]);
    shape(&mut out, &|t| swell(t, 0.05, kind.seconds * 0.35, kind.seconds * 0.65));
    out
}

fn speak(kind: &Kind) -> Vec<f32> {
    let mut out = silence(kind.seconds + 0.04);
    for order in [1.0, 3.0, 5.0].into_iter().filter(|order| kind.freq * order < 700.0) {
        tone(&mut out, kind.freq * order, 0.0, 1.0 / order, f32::INFINITY);
    }
    Filter::well_below(520.0, RATE).over(&mut out);
    shape(&mut out, &|t| (t / 0.008).min(1.0) * end(t, kind.seconds + 0.03, 0.03));
    out
}

fn vibes(kind: &Kind, chance: &mut Chance) -> Sound {
    let all = kind.seconds + 0.5;
    let mut out = silence(all);
    tone(&mut out, kind.freq, 0.0, 1.0, f32::INFINITY);
    tone(&mut out, 2.0 * kind.freq, 0.0, 0.16 * kind.strength, 0.3);
    tone(&mut out, 4.0 * kind.freq, 0.0, 0.12, 0.06);
    let start = chance.even() as f32;
    let sides = [1.0, -1.0].map(|side| {
        let mut out = out.clone();
        shape(&mut out, &|t| {
            let fans = 0.2 * turned(4.4 * t + start).0 * (t / 0.25).min(1.0);
            let hand = stopped(t, kind.seconds, 0.08) * end(t, all, 0.05);
            kind.strength * (-t / 0.62).exp() * hand * up(t, 0.009) * (1.0 + side * fans)
        });
        out
    });
    sides.into()
}

/// Dull noise, each side its own.
fn both(chance: &mut Chance, seconds: f32, low: f32, high: f32) -> Sound {
    (0..2).map(|_| chance.air(seconds, low, high)).collect()
}

fn page(kind: &Kind, chance: &mut Chance) -> Sound {
    const ALL: f32 = 0.62;
    const FLAT: f32 = 0.37;
    let lift = |t: f32| swell(t, 0.05, 0.07, 0.09);
    let swing = |t: f32| if t > 0.13 { swell(t - 0.13, 0.1, 0.1, 0.12) } else { 0.0 };
    let fall = |t: f32| if t > FLAT { (-(t - FLAT) / 0.035).exp() } else { 0.0 };
    let mut out = silence(ALL);
    // Whether a fold clicks was asked for each sample of the approved song.
    let often = |t: f32| (420.0 * lift(t) + 130.0 * swing(t) + 650.0 * fall(t)) / WRITTEN as f32;
    // The coin of the first one may have been thrown with the last one of the page before.
    chance.half = [None, Some(0), Some(u32::MAX)][usize::from(kind.b)];
    let asked = (0..(ALL * WRITTEN as f32) as usize).map(|at| at as f32 / WRITTEN as f32);
    let folds: Vec<f32> = asked.filter(|t| chance.even() < often(*t).into()).collect();
    for t in folds {
        let at = (t * RATE as f32).round() as usize;
        let loud = chance.from(0.35, 1.0) * chance.side();
        let (height, long) = (chance.from(420.0, 1_350.0), chance.from(0.0012, 0.003));
        let here = at..out.len().min(at + 384);
        tone(&mut out[here], height, 0.0, loud, long);
    }
    shape(&mut out, &|t| 0.9 * (0.8 * lift(t) + 0.5 * swing(t) + fall(t + 1e-5)));
    let mut air = chance.air(ALL, 280.0, 950.0);
    shape(&mut air, &|t| 0.25 * lift(t) + 0.55 * swing(t));
    add(&mut out, &air, 1.0);
    Filter::well_below(1_900.0, RATE).over(&mut out);
    tone(&mut out[(FLAT * RATE as f32) as usize..], 165.0, 0.0, 0.5, 0.022);
    let way = if kind.a > 0 { 1.0 } else { -1.0 };
    let place = |t: f32| {
        let place =
            if t < 0.12 { -0.75 + 0.15 * t / 0.12 } else { -0.6 + 1.35 * ((t - 0.12) / 0.28).min(1.0) };
        turned((way * place + 1.0) / 8.0)
    };
    let mut right = out.clone();
    shape(&mut out, &|t| place(t).1 * end(t, ALL, 0.05));
    shape(&mut right, &|t| place(t).0 * end(t, ALL, 0.05));
    vec![out, right]
}

/// Tones that both sides have, on top of the noise of each: height, share, how long.
fn struck(mut noise: Sound, tones: &[(f32, f32, f32)], rise: f32) -> Sound {
    for side in &mut noise {
        for (freq, share, long) in tones {
            tone(side, *freq, 0.0, *share, *long);
        }
        shape(side, &|t| (t / rise).min(1.0));
    }
    noise
}

fn desk(chance: &mut Chance) -> Sound {
    let mut skin = both(chance, 0.4, 150.0, 850.0);
    skin.iter_mut().for_each(|side| shape(side, &|t| 0.5 * (-t / 0.022).exp()));
    struck(skin, &[(185.0, 0.48, 0.045), (291.0, 0.42, 0.032), (437.0, 0.21, 0.02)], 0.004)
}

fn seal(chance: &mut Chance) -> Sound {
    let noise = both(chance, 0.6, 60.0, 750.0);
    let mut out = vec![silence(0.6), silence(0.6)];
    for (start, part) in [(0.0, 0.22), (0.14, 1.0)] {
        let from = (start * RATE as f32) as usize;
        for (out, noise) in out.iter_mut().zip(&noise) {
            let mut hit = falling(0.6 - start, 78.0, 30.0, 0.02, 108.0 * start);
            shape(&mut hit, &|t| 0.8 * (-t / 0.075).exp());
            tone(&mut hit, 176.0, 0.0, 0.6, 0.04);
            tone(&mut hit, 283.0, 0.0, 0.4, 0.025);
            let mut soft = noise[from..].to_vec();
            shape(&mut soft, &|t| 0.8 * (-t / 0.04).exp());
            add(&mut hit, &soft, 1.0);
            shape(&mut hit, &|t| (t / 0.007).min(1.0));
            add(&mut out[from..], &hit, part);
        }
    }
    out
}

fn harp(kind: &Kind, chance: &mut Chance) -> Vec<f32> {
    let long = 0.5 * power(250.0 / kind.freq, 0.35);
    let all = (kind.seconds + 0.5).min(6.0 * long);
    let mut out = silence(all);
    for order in (1..7).map(|order| order as f32).filter(|order| kind.freq * order < 1_400.0) {
        let share = turned(order * 0.21).0 / power(order, 2.1 - 0.35 * kind.strength);
        let height = kind.freq * order * cents(0.25 * order * order);
        tone(&mut out, height, 0.3 * order, share, long / (0.7 + 0.3 * order));
    }
    let mut finger = chance.air(0.08, 200.0, 900.0);
    shape(&mut finger, &|t| 0.05 * (-t / 0.006).exp());
    add(&mut out, &finger, 1.0);
    shape(&mut out, &|t| {
        let hand = stopped(t, kind.seconds, f32::from(kind.a) / 1_000.0);
        kind.strength * hand * (t / 0.005).min(1.0) * end(t, all, 0.05)
    });
    out
}

fn horn(kind: &Kind, chance: &mut Chance) -> Vec<f32> {
    let all = kind.seconds + 0.25;
    let line = wander(chance, all, 0.16);
    let off = 2.0 * chance.normal();
    // How far it has turned: it finds its note from below, and does not hold it quite still.
    let mut turn = silence(all);
    turn.fill(kind.freq / RATE as f32);
    shape(&mut turn, &|t| cents(-45.0 * (-t / 0.035).exp() + 5.0 * line(t) + off));
    let mut now = 0.0;
    for turn in &mut turn {
        now = (now + *turn).fract();
        *turn = now;
    }
    let mut out = silence(all);
    for (order, share) in (1..)
        .zip([1.0, 0.3, 0.17, 0.08, 0.04, 0.02])
        .filter(|(order, _)| kind.freq * (*order as f32) < 1_100.0)
    {
        let order = order as f32;
        let mut part: Vec<f32> = turn.iter().map(|turn| turned(order * turn + 0.4 * order / TAU).0).collect();
        // Breath opens the tone and lets it close again. The lowest part is always there.
        if order > 1.0 {
            let open = |t: f32| (t / 0.05).min(1.0) * (0.55 + 0.45 * (-t / 0.35).exp());
            shape(&mut part, &|t| power(open(t), 0.8 * (order - 1.0)));
        }
        add(&mut out, &part, share);
    }
    let mut lips = chance.air(all, 250.0, 900.0);
    shape(&mut lips, &|t| 0.05 * (-t / 0.04).exp());
    add(&mut out, &lips, 1.0);
    Filter::below(520.0, RATE).over(&mut out);
    shape(&mut out, &|t| swell(t, 0.028, kind.seconds, 0.09) * (-t / 0.75).exp());
    out
}

fn skin(kind: &Kind, chance: &mut Chance) -> Sound {
    let low = kind.a > 0;
    let mut felt = both(chance, if low { 0.6 } else { 0.3 }, 120.0, if low { 700.0 } else { 900.0 });
    let long = if low { 0.025 } else { 0.018 };
    felt.iter_mut().for_each(|side| shape(side, &|t| 0.5 * (-t / long).exp()));
    if low {
        struck(
            felt,
            &[(94.0, 0.8, 0.1), (150.0, 0.4, 0.07), (201.0, 0.45, 0.055), (297.0, 0.35, 0.035)],
            0.004,
        )
    } else {
        struck(felt, &[(186.0, 0.5, 0.04), (283.0, 0.5, 0.03), (412.0, 0.25, 0.018)], 0.004)
    }
}
