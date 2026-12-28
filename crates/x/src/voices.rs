//! The voices of who speaks, a block for each. One file is one note: the game puts them together, letter by letter.
//! They follow `say` in `art/source/characters/template.html`, which the owner approved.

use kit::character::Who;

use crate::sounds::{RATE, SCALE, fade, hiss, sine, tone};

/// The note as it sounds, counted from the lowest.
pub fn score(who: Who, note: u8) -> Vec<f64> {
    match who {
        Who::Ring => ring(note),
        Who::Hood => hood(note),
        Who::Pilot => pilot(note),
        who => unreachable!("{who:?} has no voice in game::sound"),
    }
}

/// So many seconds of silence.
fn tape(seconds: f64) -> Vec<f64> {
    vec![0.0; (seconds * RATE) as usize]
}

/// Adds the tape to itself again and again, `every` seconds later: `first` as strong, then each time `less`.
fn echo(tape: &mut [f64], every: f64, first: f64, less: f64) {
    let (dry, step) = (tape.to_vec(), (every * RATE) as usize);
    let mut strength = first;
    for start in (step..tape.len()).step_by(step) {
        for (sample, dry) in tape[start..].iter_mut().zip(&dry) {
            *sample += dry * strength;
        }
        strength *= less;
    }
}

/// Keeps what lies around `pitch`, the less of the rest the sharper it is.
fn band(tape: &mut [f64], pitch: f64, sharp: f64) {
    let speed = 2.0 * sine(pitch / RATE / 2.0);
    let (mut low, mut kept) = (0.0, 0.0);
    for sample in tape {
        low += speed * kept;
        kept += speed * (*sample - low - kept / sharp);
        *sample = kept / sharp;
    }
}

/// Glass: a clear tone and two faint ones above it, over at once, with an echo. 248 to 1100 Hz in the one scale.
fn ring(note: u8) -> Vec<f64> {
    let mut tape = tape(0.37);
    let step = usize::from(note) + 1;
    let pitch = 220.0 * f64::from(1 << (step / 5)) * SCALE[step % 5];
    for (ratio, share, length) in [(1.0, 1.0, 0.4), (2.01, 0.26, 0.18), (3.02, 0.12, 0.08)] {
        tone(
            &mut tape,
            0.0,
            length,
            |_| pitch * ratio,
            |t| share * (t / 0.006).min(1.0) * fade(t / length * 6.5),
        );
    }
    echo(&mut tape, 0.16, 0.35, 0.32);
    tape
}

/// A whisper: breath through a mouth that is wider open the higher the note, a low hum under it, and once an echo.
fn hood(note: u8) -> Vec<f64> {
    let mut tape = tape(0.33);
    let higher = |step: f64| (0..note).fold(1.0, |ratio, _| ratio * step);
    hiss(&mut tape, 0.0, 0.12, 0.0, |t| (t / 0.014).min(1.0) * fade(t / 0.1 * 4.0));
    band(&mut tape, 480.0 * higher(1.15), 5.5);
    tone(
        &mut tape,
        0.0,
        0.14,
        |_| 70.0 * higher(1.05),
        |t| 0.06 * (t / 0.02).min(1.0) * fade(t / 0.13 * 4.0),
    );
    echo(&mut tape, 0.19, 0.5, 0.42);
    tape
}

/// A radio: a rough tone in a narrow band, crackle in front of it and under it. The last note is the click of the key.
fn pilot(note: u8) -> Vec<f64> {
    let mut tape = tape(0.17);
    if note == 12 {
        hiss(&mut tape, 0.0, 0.07, 0.0, |t| (t / 0.004).min(1.0) * fade(t / 0.06 * 6.0));
    } else {
        let pitch = (0..note).fold(120.0, |pitch, _| pitch * 1.065);
        for order in 1..=20 {
            let above = f64::from(order);
            tone(
                &mut tape,
                0.0,
                0.12,
                |_| pitch * above,
                |t| 0.6 / above * (t / 0.006).min(1.0) * fade(t / 0.1 * 4.0),
            );
        }
        band(&mut tape, [620.0, 1750.0, 800.0, 2350.0, 1100.0][usize::from(note) % 5], 2.2);
        hiss(&mut tape, 0.0, 0.03, 0.0, |t| 0.3 * (t / 0.003).min(1.0) * fade(t / 0.028 * 6.0));
        hiss(&mut tape, 0.0, 0.17, 0.0, |_| 0.035);
    }
    band(&mut tape, 1140.0, 0.5);
    tape
}
