//! The voices of who speaks, a block for each. One file is one note: the game puts them together, letter by letter.
//! They follow `say` in `art/source/characters/template.html`, which the owner approved.

use kit::character::Who;

use crate::sounds::{RATE, SCALE, fade, tone};

/// The note as it sounds, counted from the lowest.
pub fn score(who: Who, note: u8) -> Vec<f64> {
    match who {
        Who::Ring => ring(note),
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
