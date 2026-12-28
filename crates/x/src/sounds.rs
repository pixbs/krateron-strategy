//! Writes the sound files, made by code. Sums and products only, no sine or power of the
//! machine: the same code gives the same bytes everywhere.

use std::f64::consts::TAU;
use std::fs;

use game::Sound;

use crate::{Outcome, root, voices};

/// Samples a second.
pub const RATE: f64 = 22_050.0;
/// How loud every file is made, and the peak none goes over. Full strength is 1.
const LOUD: f64 = 0.12;
const PEAK: f64 = 0.89;
/// Notes of a voice follow each other closely, and stay below what happens in the match.
const VOICE: f64 = 0.05;
/// The one scale of all tunes: five steps without a half tone.
pub const SCALE: [f64; 5] = [1.0, 9.0 / 8.0, 5.0 / 4.0, 3.0 / 2.0, 5.0 / 3.0];

pub fn run() -> Outcome {
    let folder = root().join("shell/sounds");
    fs::create_dir_all(&folder).map_err(|why| why.to_string())?;
    for sound in all() {
        let file = format!("{}.wav", sound.name());
        fs::write(folder.join(&file), file_of(sound)).map_err(|why| why.to_string())?;
        println!("shell/sounds/{file}");
    }
    Ok(())
}

fn all() -> impl Iterator<Item = Sound> {
    Sound::ALL.into_iter().chain(Sound::voices())
}

/// A voice has nothing high in it: half the samples are enough.
fn file_of(sound: Sound) -> Vec<u8> {
    let samples = samples(sound);
    if !matches!(sound, Sound::Voice(..)) {
        return wav(&samples, RATE as u32);
    }
    let half: Vec<i16> = samples.chunks(2).map(|pair| pair[0]).chain([0]).collect();
    wav(&half, RATE as u32 / 2)
}

/// Mono, 16 bit.
fn wav(samples: &[i16], rate: u32) -> Vec<u8> {
    let bytes = samples.len() as u32 * 2;
    let mut file = Vec::new();
    file.extend(b"RIFF");
    file.extend((36 + bytes).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16u32.to_le_bytes());
    file.extend(1u16.to_le_bytes());
    file.extend(1u16.to_le_bytes());
    file.extend(rate.to_le_bytes());
    file.extend((rate * 2).to_le_bytes());
    file.extend(2u16.to_le_bytes());
    file.extend(16u16.to_le_bytes());
    file.extend(b"data");
    file.extend(bytes.to_le_bytes());
    file.extend(samples.iter().flat_map(|sample| sample.to_le_bytes()));
    file
}

/// A sound as it stands in its file: silent at both ends, as loud as the others.
fn samples(sound: Sound) -> Vec<i16> {
    let mut tape = score(sound);
    let count = tape.len();
    for (step, sample) in tape.iter_mut().enumerate() {
        let start = step as f64 / (0.002 * RATE);
        let end = (count - 1 - step) as f64 / (0.01 * RATE);
        *sample *= start.min(end).min(1.0);
    }
    let gain = (loud(sound) / loudness(&tape)).min(PEAK / peak(&tape));
    tape.iter().map(|sample| (sample * gain * 32_767.0).round() as i16).collect()
}

fn loud(sound: Sound) -> f64 {
    if matches!(sound, Sound::Voice(..)) { VOICE } else { LOUD }
}

fn peak(tape: &[f64]) -> f64 {
    tape.iter().fold(0.0, |peak, sample| peak.max(sample.abs()))
}

/// The strength of the loudest twentieth of a second. Low tones count less, as the ear hears them.
fn loudness(tape: &[f64]) -> f64 {
    let keep = 1.0 / (1.0 + TAU * 500.0 / RATE);
    let (mut last, mut heard) = (0.0, 0.0);
    let squares: Vec<f64> = tape
        .iter()
        .map(|&sample| {
            heard = keep * (heard + sample - last);
            last = sample;
            heard * heard
        })
        .collect();
    let window = (RATE / 20.0) as usize;
    let loudest = squares.windows(window).map(|window| window.iter().sum::<f64>()).fold(0.0, f64::max);
    (loudest / window as f64).sqrt()
}

/// The notes of a sound: stone is struck, ice cracks, light opens.
fn score(sound: Sound) -> Vec<f64> {
    let seconds = match sound {
        Sound::Tap => 0.06,
        Sound::Choose => 0.12,
        Sound::Step => 0.14,
        Sound::Claim(_) | Sound::Turn => 0.2,
        Sound::No => 0.22,
        Sound::Take | Sound::Rival => 0.25,
        Sound::Build => 0.3,
        Sound::Rank => 0.35,
        Sound::Dark => 0.4,
        Sound::BaseTaken => 0.5,
        Sound::Loss => 1.0,
        Sound::Win => 1.7,
        Sound::Voice(who, note) => return voices::score(who, note),
    };
    let mut tape = vec![0.0; (seconds * RATE) as usize];
    let t = &mut tape[..];
    match sound {
        Sound::Tap => stone(t, 0.0, 392.0, 0.012, 1.0),
        Sound::No => {
            stone(t, 0.0, 165.0, 0.04, 1.0);
            stone(t, 0.07, 131.0, 0.04, 1.0);
        }
        Sound::Choose => ice(t, 0.0, 2349.0, 1.0),
        Sound::Step => stone(t, 0.0, 196.0, 0.035, 1.0),
        Sound::Claim(count) => stone(t, 0.0, 294.0 * SCALE[usize::from(count) % 5], 0.05, 1.0),
        Sound::Build => {
            stone(t, 0.0, 147.0, 0.06, 1.0);
            stone(t, 0.11, 220.0, 0.06, 1.0);
        }
        Sound::Rank => {
            light(t, 0.0, 587.0, 1.0, 0.22, 0.7);
            light(t, 0.1, 880.0, 1.0, 0.25, 1.0);
        }
        Sound::Take => {
            stone(t, 0.0, 110.0, 0.07, 1.0);
            ice(t, 0.0, 3136.0, 0.3);
        }
        Sound::Dark => light(t, 0.0, 523.0, 0.6, 0.4, 1.0),
        Sound::BaseTaken => {
            stone(t, 0.0, 98.0, 0.09, 1.0);
            ice(t, 0.0, 2093.0, 0.3);
            stone(t, 0.14, 65.0, 0.12, 1.0);
        }
        Sound::Turn => {
            ice(t, 0.0, 1976.0, 0.8);
            ice(t, 0.07, 2637.0, 1.0);
        }
        Sound::Rival => {
            stone(t, 0.0, 147.0, 0.04, 0.8);
            stone(t, 0.09, 147.0, 0.05, 1.0);
        }
        Sound::Win => {
            // Six lights go on, one above the other, and the last one stays.
            for (step, ratio) in SCALE.iter().enumerate() {
                light(t, 0.16 * step as f64, 523.0 * ratio, 1.0, 0.5, 0.7);
            }
            light(t, 0.8, 1046.0, 1.0, 0.9, 1.0);
        }
        Sound::Loss => {
            light(t, 0.0, 440.0, 0.94, 0.4, 1.0);
            light(t, 0.25, 367.0, 0.94, 0.4, 0.9);
            light(t, 0.5, 294.0, 0.85, 0.5, 0.8);
            stone(t, 0.55, 73.0, 0.12, 0.6);
        }
        Sound::Voice(..) => {}
    }
    tape
}

/// A struck pipe of basalt: three tones that do not fit each other, gone after `ring` seconds.
fn stone(tape: &mut [f64], at: f64, pitch: f64, ring: f64, strength: f64) {
    for (ratio, share) in [(1.0, 1.0), (2.76, 0.6), (5.4, 0.3)] {
        let ring = ring / ratio;
        tone(tape, at, ring * 8.0, |_| pitch * ratio, |seconds| strength * share * fade(seconds / ring));
    }
    hiss(tape, at, 0.02, 1.0, |seconds| {
        strength * 0.35 * fade(seconds / 0.003) * (seconds / 0.0005).min(1.0)
    });
}

/// Ice: high and over at once, with a crack in front.
fn ice(tape: &mut [f64], at: f64, pitch: f64, strength: f64) {
    for (ratio, share) in [(1.0, 1.0), (1.59, 0.6), (2.83, 0.35)] {
        let ring = 0.025 / ratio;
        tone(tape, at, ring * 8.0, |_| pitch * ratio, |seconds| strength * share * fade(seconds / ring));
    }
    hiss(tape, at, 0.01, -1.0, |seconds| strength * 0.4 * fade(seconds / 0.0015));
}

/// Light: a clear tone that opens. `glide` is where the pitch ends, 1 holds it.
fn light(tape: &mut [f64], at: f64, pitch: f64, glide: f64, length: f64, strength: f64) {
    for order in 1..=4 {
        let above = f64::from(order);
        let pitch = |seconds: f64| pitch * above * (1.0 + (glide - 1.0) * seconds / length);
        tone(tape, at, length, pitch, |seconds| {
            let part = seconds / length;
            let rise = (part / 0.3).min(1.0);
            // The higher a tone, the later it comes: that is the opening.
            let open = (0..order).fold(1.0, |open, _| open * rise);
            strength * open * (1.0 - part) * (1.0 - part) / (above * above)
        });
    }
}

/// Adds a sine for `length` seconds from `at`. Pitch and strength follow the seconds since `at`.
pub fn tone(
    tape: &mut [f64],
    at: f64,
    length: f64,
    pitch: impl Fn(f64) -> f64,
    strength: impl Fn(f64) -> f64,
) {
    let mut turns = 0.0;
    for (step, sample) in
        tape.iter_mut().skip((at * RATE) as usize).take((length * RATE) as usize).enumerate()
    {
        let seconds = step as f64 / RATE;
        *sample += sine(turns) * strength(seconds);
        turns += pitch(seconds) / RATE;
    }
}

/// Adds a hiss. `tilt` 1 keeps its low part, -1 its high part.
pub fn hiss(tape: &mut [f64], at: f64, length: f64, tilt: f64, strength: impl Fn(f64) -> f64) {
    let (mut seed, mut last) = (0x2545_f491_u32, 0.0);
    for (step, sample) in
        tape.iter_mut().skip((at * RATE) as usize).take((length * RATE) as usize).enumerate()
    {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let white = f64::from(seed >> 8) / 8_388_608.0 - 1.0;
        *sample += (white + tilt * last) * 0.5 * strength(step as f64 / RATE);
        last = white;
    }
}

/// The sine of so many turns.
pub fn sine(turns: f64) -> f64 {
    let turn = turns - (turns + 0.5).floor();
    let fold = if turn > 0.25 {
        0.5 - turn
    } else if turn < -0.25 {
        -0.5 - turn
    } else {
        turn
    };
    let angle = fold * TAU;
    let square = angle * angle;
    let tail = 1.0 - square / 72.0 * (1.0 - square / 110.0);
    angle * (1.0 - square / 6.0 * (1.0 - square / 20.0 * (1.0 - square / 42.0 * tail)))
}

/// e to the power of minus `x`.
pub fn fade(x: f64) -> f64 {
    (0..10).fold((1.0 - x / 1024.0).max(0.0), |fade, _| fade * fade)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(samples: &[i16]) -> Vec<f64> {
        samples.iter().map(|&sample| f64::from(sample) / 32_767.0).collect()
    }

    #[test]
    fn the_files_are_what_the_code_makes() {
        let mut bytes = 0;
        for sound in all() {
            if matches!(sound, Sound::Voice(_, 0)) {
                bytes = 0;
            }
            let made = file_of(sound);
            let file = root().join("shell/sounds").join(format!("{}.wav", sound.name()));
            assert_eq!(fs::read(file).ok(), Some(made.clone()), "{}: run cargo x sounds", sound.name());
            bytes += made.len();
            let most = if matches!(sound, Sound::Voice(..)) { 100_000 } else { 300_000 };
            assert!(bytes < most, "{}: {bytes} bytes", sound.name());
        }
    }

    #[test]
    fn short_but_win_and_loss() {
        for sound in all() {
            let seconds = samples(sound).len() as f64 / RATE;
            let most = if matches!(sound, Sound::Win | Sound::Loss) { 3.0 } else { 0.6 };
            assert!(seconds <= most, "{}: {seconds} s", sound.name());
        }
    }

    #[test]
    fn none_clips_and_all_are_about_equally_loud() {
        for sound in all() {
            let tape = heard(&samples(sound));
            let (peak, loud) = (peak(&tape), loudness(&tape));
            assert!(peak <= PEAK + 0.001, "{}: peak {peak}", sound.name());
            assert!(
                loud > super::loud(sound) * 0.7 && loud < super::loud(sound) * 1.05,
                "{}: loudness {loud}",
                sound.name()
            );
        }
    }

    #[test]
    fn silent_at_both_ends() {
        for sound in all() {
            let samples = samples(sound);
            let ends = [samples[0], samples[samples.len() - 1]];
            let beside = [samples[1], samples[samples.len() - 2]];
            assert_eq!(ends, [0, 0], "{}", sound.name());
            assert!(beside.iter().all(|sample| sample.abs() < 1000), "{}: {beside:?}", sound.name());
        }
    }
}
