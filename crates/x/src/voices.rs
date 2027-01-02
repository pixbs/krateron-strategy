//! The voices of who speaks, a block for each. One file is one note: the game puts them together, letter by letter.
//! They follow `say` in `art/source/characters/template.html`, which the owner approved.

use kit::character::Who;

use crate::sounds::{RATE, SCALE, fade, hiss, sine, tone};

/// The note as it sounds, counted from the lowest.
pub fn score(who: Who, note: u8) -> Vec<f64> {
    match who {
        Who::Ring | Who::Other => ring(note),
        Who::Hood => hood(note),
        Who::Pilot => pilot(note),
        Who::Siren => siren(note),
        Who::Knight => knight(note),
        Who::Lid => lid(note),
        Who::Hat => hat(note),
        Who::Cap => cap(note),
        Who::Ticket => ticket(note),
        Who::Harp => harp(note),
        Who::Kettle => kettle(note),
        Who::Lamp => lamp(note),
        Who::Bellows => bellows(note),
        Who::Level => level(note),
        Who::Needle => needle(note),
        Who::Cage => cage(note),
        Who::Plug => plug(note),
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

/// The highest tone a file can hold.
const HIGHEST: f64 = 5_000.0;

/// So many steps up: twelve heights are a little more than an octave.
fn steps(count: u8) -> f64 {
    (0..count).fold(1.0, |ratio, _| ratio * 1.09)
}

/// What is left of a pitch behind a horn that is open at `middle`. The larger `narrow`, the less of all others.
fn through(pitch: f64, middle: f64, narrow: f64) -> f64 {
    let off = narrow * (pitch / middle - middle / pitch);
    1.0 / (1.0 + off * off).sqrt()
}

/// A horn that glides while it sounds: the first twelve notes fall, the others rise. 157 to 404 Hz.
fn siren(note: u8) -> Vec<f64> {
    const LONG: f64 = 0.14;
    let mut tape = tape(LONG);
    let glide: f64 = if note < 12 { 0.76 } else { 1.36 };
    let low = 157.0 * steps(note % 12);
    for above in (1..).map(f64::from).take_while(|above| low * above * glide.max(1.0) < HIGHEST) {
        let pitch = |t: f64| low * above * (1.0 + (glide - 1.0) * t / LONG);
        let strength =
            |t: f64| (t / 0.008).min(1.0) * (1.0 - t / LONG) * through(pitch(t), 1150.0, 0.8) / above;
        tone(&mut tape, 0.0, LONG, pitch, strength);
    }
    tape
}

/// Iron, struck low, with a short echo as inside a helm. 56 to 143 Hz, and the same an octave below.
fn knight(note: u8) -> Vec<f64> {
    let mut tape = tape(0.3);
    let low = 28.0 * steps(note);
    // As a mouth opens and closes: no blow is like the one beside it.
    let open = [336.0, 735.0, 987.0, 430.0, 600.0][usize::from(note % 5)];
    for above in (1..=40).filter(|above| low * f64::from(*above) < 1_500.0 * 2.0) {
        let (pitch, own) = (low * f64::from(above), if above % 4 == 2 { 3.0 } else { 1.0 });
        let share = own / f64::from(above) * through(pitch, open, 1.6);
        tone(&mut tape, 0.0, 0.12, |_| pitch, |t| share * (t / 0.005).min(1.0) * fade(t / 0.12 * 6.0));
    }
    for ring in [2350.0, 2600.0, 2890.0] {
        tone(&mut tape, 0.0, 0.02, |_| ring, |t| 0.05 * (t / 0.002).min(1.0) * fade(t / 0.004));
    }
    echo(&mut tape, 0.034, 0.6, 0.55);
    tape
}

/// A machine: a hard flat tone and one an octave lower, cut short. Two for each height, 229 to 557 Hz.
fn lid(note: u8) -> Vec<f64> {
    const LONG: f64 = 0.07;
    let mut tape = tape(LONG);
    let height = [0.78, 0.84, 0.93, 1.0, 1.1, 1.2, 1.42][usize::from(note / 2)];
    let pitch = [294.0, 392.0][usize::from(note % 2)] * height;
    let strength = |t: f64| (t / 0.002).min(1.0) * fade(t / LONG * 4.0);
    tone(&mut tape, 0.0, LONG, |_| pitch / 2.0, |t| 0.4 * strength(t));
    // The odd ones above it make it hard, the high ones are softer.
    for above in (1..).step_by(2).map(f64::from).take_while(|above| pitch * above < HIGHEST) {
        let far = pitch * above / 2_400.0;
        let share = 0.3 / above / (1.0 + far * far * far * far).sqrt();
        tone(&mut tape, 0.0, LONG, |_| pitch * above, |t| share * strength(t));
    }
    tape
}

/// An old chest: low and rough behind a moustache, and its pitch is never quite steady. 59 to 123 Hz.
fn hat(note: u8) -> Vec<f64> {
    const LONG: f64 = 0.14;
    let mut tape = tape(LONG);
    let higher = |step: f64| (0..note).fold(1.0, |ratio, _| ratio * step);
    let (low, mouth) = (58.6 * higher(1.07), 420.0 * higher(1.08));
    let trembles = |t: f64| 1.0 + 0.03 * sine(5.9 * t + 0.3 * f64::from(note));
    for above in (1..).map(f64::from).take_while(|above| low * above * 1.03 < HIGHEST) {
        let far = low * above / 1_300.0;
        let share = through(low * above, mouth, 1.3) / above / (1.0 + far * far * far * far).sqrt();
        tone(
            &mut tape,
            0.0,
            LONG,
            |t| low * above * trembles(t),
            |t| share * (t / 0.01).min(1.0) * fade(t / LONG * 4.0),
        );
    }
    tape
}

/// An officer: dry, through the nose, a hard edge in front. 125 to 277 Hz. The last note is the stamp.
fn cap(note: u8) -> Vec<f64> {
    if note == 12 {
        let mut tape = tape(0.23);
        tone(&mut tape, 0.1, 0.12, |t| 95.0 - 330.0 * t, |t| (t / 0.002).min(1.0) * fade(t / 0.12 * 6.0));
        hiss(&mut tape, 0.1, 0.03, 0.0, |t| 0.5 * fade(t / 0.025 * 6.0));
        return tape;
    }
    let mut tape = tape(0.09);
    let low = (0..note).fold(125.0, |pitch, _| pitch * 1.075);
    for above in (1..).map(f64::from).take_while(|above| low * above < HIGHEST) {
        tone(&mut tape, 0.0, 0.08, |_| low * above, |t| (t / 0.004).min(1.0) * fade(t / 0.08 * 5.0) / above);
    }
    band(&mut tape, [900.0, 1660.0, 760.0, 2140.0, 1250.0][usize::from(note) % 5], 3.2);
    hiss(&mut tape, 0.0, 0.02, -1.0, |t| 0.12 * fade(t / 0.018 * 6.0));
    band(&mut tape, 1500.0, 0.6);
    tape
}

/// A printer: three needles on the paper, a beep and the feed under them. The last note is its bell.
fn ticket(note: u8) -> Vec<f64> {
    if note == 12 {
        let mut tape = tape(0.55);
        for (pitch, strength) in [(1975.0, 1.0), (3990.0, 0.35)] {
            tone(&mut tape, 0.0, 0.55, |_| pitch, |t| strength * (t / 0.002).min(1.0) * fade(t / 0.75 * 6.5));
        }
        return tape;
    }
    let higher = (0..note).fold(0.7, |ratio, _| ratio * 1.07);
    let mut tape = tape(0.075);
    for needle in 0..3 {
        hiss(&mut tape, f64::from(needle) * 0.0165, 0.012, 0.0, |t| 2.4 * fade(t / 0.011 * 5.0));
    }
    band(&mut tape, 2400.0 * higher, 4.0);
    for above in [1.0, 3.0, 5.0] {
        tone(&mut tape, 0.0, 0.03, |_| 550.0 * higher * above, |t| 0.2 / above * fade(t / 0.028 * 6.0));
    }
    tone(&mut tape, 0.0, 0.05, |_| 118.0, |t| 0.11 * (t / 0.002).min(1.0) * fade(t / 0.045 * 6.0));
    tape
}

/// A plucked string: a nail, the string and its octave, and once an echo. 220 to 990 Hz in the one scale.
fn harp(note: u8) -> Vec<f64> {
    let mut tape = tape(0.36);
    let step = usize::from(note);
    let pitch = 220.0 * f64::from(1 << (step / 5)) * SCALE[step % 5];
    // The odd tones of a triangle, and the octave.
    for (ratio, share, length) in [(1.0, 1.0, 0.65), (2.0, 0.31, 0.28), (3.0, 0.11, 0.65), (5.0, 0.04, 0.65)]
    {
        tone(
            &mut tape,
            0.0,
            0.36,
            |_| pitch * ratio,
            |t| share * (t / 0.002).min(1.0) * fade(t / length * 6.5),
        );
    }
    hiss(&mut tape, 0.0, 0.01, 0.0, |t| 0.2 * fade(t / 0.008 * 6.0));
    echo(&mut tape, 0.21, 0.4, 0.36);
    tape
}

/// Water that boils: a bubble jumps up as it bursts, a smaller one follows, a warm hum stays below. 165 to 365 Hz. The
/// last note is the whistle.
fn kettle(note: u8) -> Vec<f64> {
    if note == 12 {
        let mut tape = tape(0.36);
        hiss(&mut tape, 0.0, 0.36, 0.0, |t| 0.9 * (t / 0.06).min(1.0) * fade(t / 0.2));
        band(&mut tape, 1700.0, 5.0);
        let pitch = |t: f64| 1180.0 + 620.0 * (1.0 - fade(t / 0.07)) + 14.0 * sine(13.0 * t);
        let strength = |t: f64| (t / 0.05).min(1.0) * (1.0 - t / 0.36) * (1.0 - t / 0.36);
        tone(&mut tape, 0.0, 0.36, pitch, |t| 0.5 * strength(t));
        tone(&mut tape, 0.0, 0.36, |t| 2.0 * pitch(t), |t| 0.05 * strength(t));
        return tape;
    }
    let mut tape = tape(0.17);
    let low = (0..note).fold(165.0, |pitch, _| pitch * 1.075);
    for (at, higher, strength) in [(0.0, 1.0, 1.0), (0.066, 1.32, 0.55)] {
        for (above, share) in [(1.0, 1.0), (2.0, 0.3), (3.0, 0.1)] {
            tone(
                &mut tape,
                at,
                0.1,
                |t| low * higher * above * (1.0 + 9.0 * t),
                |t| strength * share * (t / 0.005).min(1.0) * fade(t / 0.028),
            );
        }
    }
    tone(&mut tape, 0.0, 0.17, |_| low / 2.0, |t| 0.3 * (t / 0.02).min(1.0) * fade(t / 0.05));
    tape
}

/// A mantle lamp: a low hum that swells and goes, and the gas under it. 110 to 495 Hz in the one scale. The last note is
/// the lens as it clicks on.
fn lamp(note: u8) -> Vec<f64> {
    if note == 12 {
        let mut tape = tape(0.16);
        for (at, pitch) in [(0.03, 1480.0), (0.075, 1110.0)] {
            tone(&mut tape, at, 0.05, |_| pitch, |t| (t / 0.001).min(1.0) * fade(t / 0.007));
            hiss(&mut tape, at, 0.01, -1.0, |t| 0.5 * fade(t / 0.002));
        }
        return tape;
    }
    const LONG: f64 = 0.2;
    let mut tape = tape(LONG);
    let step = usize::from(note);
    let pitch = 110.0 * f64::from(1 << (step / 5)) * SCALE[step % 5];
    let swell = |t: f64| sine(0.5 * t / LONG);
    for (ratio, share) in [(1.0, 1.0), (1.012, 0.4), (2.0, 0.5), (3.0, 0.14), (4.0, 0.09)] {
        tone(&mut tape, 0.0, LONG, |_| pitch * ratio, |t| share * swell(t));
    }
    hiss(&mut tape, 0.0, LONG, 1.0, |t| 0.08 * swell(t));
    tape
}

/// A forge: a stroke of air, and under it a bar of iron that rings low. 82 to 191 Hz, most of it in the tones above, for a
/// small speaker. The last note is the hammer on the anvil.
fn bellows(note: u8) -> Vec<f64> {
    if note == 12 {
        let mut tape = tape(0.42);
        for (pitch, share, length) in [(1865.0, 1.0, 0.42), (3010.0, 0.5, 0.25), (4480.0, 0.25, 0.12)] {
            tone(&mut tape, 0.0, 0.42, |_| pitch, |t| share * (t / 0.001).min(1.0) * fade(t / length * 6.5));
        }
        hiss(&mut tape, 0.0, 0.01, -1.0, |t| 0.5 * fade(t / 0.003));
        return tape;
    }
    const AIR: f64 = 0.15;
    let mut tape = tape(0.27);
    let higher = (0..note).fold(1.0, |ratio, _| ratio * 1.08);
    hiss(&mut tape, 0.0, AIR, 0.0, |t| 3.4 * sine(0.5 * t / AIR));
    band(&mut tape, 560.0 * higher, 1.6);
    // What sounds above the tone of a bar fits no scale.
    for (ratio, share, length) in
        [(1.0, 0.45, 0.6), (2.0, 0.25, 0.4), (2.76, 0.8, 0.6), (5.4, 0.5, 0.4), (8.93, 0.18, 0.2)]
    {
        tone(
            &mut tape,
            0.02,
            0.25,
            |_| 82.0 * higher * ratio,
            |t| 0.5 * share * (t / 0.003).min(1.0) * fade(t / length * 6.5),
        );
    }
    tape
}

/// A surveyor taps what he measures: the first twelve notes are wood, the others glass, an octave higher. 294 to 1323
/// Hz in the one scale, dry, and over at once.
fn level(note: u8) -> Vec<f64> {
    let (step, glass) = (usize::from(note % 12), note >= 12);
    let pitch = 294.0 * f64::from(1 << (step / 5)) * SCALE[step % 5];
    let mut tape = tape(if glass { 0.1 } else { 0.06 });
    // A stick that is struck in its middle, and the rim of a small glass.
    let parts = if glass {
        [(2.0, 1.0, 0.016), (4.64, 0.4, 0.009), (8.5, 0.12, 0.005)]
    } else {
        [(1.0, 1.0, 0.008), (2.76, 0.5, 0.004), (5.4, 0.2, 0.002)]
    };
    for (ratio, share, length) in parts.into_iter().filter(|(ratio, ..)| pitch * ratio < HIGHEST) {
        tone(
            &mut tape,
            0.0,
            length * 7.0,
            |_| pitch * ratio,
            |t| share * (t / 0.001).min(1.0) * fade(t / length),
        );
    }
    hiss(&mut tape, 0.0, 0.006, if glass { -1.0 } else { 0.0 }, |t| 0.3 * fade(t / 0.0015));
    tape
}

/// An old record: a short string out of a small horn, and dust in the groove. 165 to 742 Hz in the one scale. The last
/// note is the jump: the needle skids and falls into another groove.
fn needle(note: u8) -> Vec<f64> {
    if note == 12 {
        let mut tape = tape(0.15);
        hiss(&mut tape, 0.0, 0.08, 0.0, |t| (t / 0.05).min(1.0) * fade((t - 0.05).max(0.0) / 0.01));
        band(&mut tape, 1_700.0, 1.6);
        tone(&mut tape, 0.085, 0.06, |t| 150.0 - 700.0 * t, |t| (t / 0.002).min(1.0) * fade(t / 0.06 * 5.0));
        return tape;
    }
    const LONG: f64 = 0.2;
    let mut tape = tape(LONG);
    let step = usize::from(note);
    let pitch = 165.0 * f64::from(1 << (step / 5)) * SCALE[step % 5];
    for above in (1..=9).map(f64::from).take_while(|above| pitch * above < HIGHEST) {
        // The higher ones are gone first, as on a string that a finger damps.
        let length = 0.24 / above.sqrt();
        let share = through(pitch * above, 950.0, 1.1) / above;
        tone(
            &mut tape,
            0.0,
            LONG,
            |_| pitch * above,
            |t| share * (t / 0.002).min(1.0) * fade(t / length * 6.5),
        );
    }
    hiss(&mut tape, 0.0, 0.008, 0.0, |t| 0.3 * fade(t / 0.006 * 6.0));
    hiss(&mut tape, 0.0, LONG, 0.0, |_| 0.02);
    // Two grains of dust, for each note at another place.
    for grain in [0.05, 0.11] {
        hiss(&mut tape, grain + 0.011 * f64::from(note % 5), 0.003, 0.0, |t| 0.28 * fade(t / 0.002 * 4.0));
    }
    tape
}

/// Thin wire, touched in a whisper: a breath, a tone that beats, one above it that does not fit, and an echo. 412 to
/// 1980 Hz in the one scale.
fn cage(note: u8) -> Vec<f64> {
    let mut tape = tape(0.34);
    let step = usize::from(note) + 2;
    let pitch = 330.0 * f64::from(1 << (step / 5)) * SCALE[step % 5];
    hiss(&mut tape, 0.0, 0.14, 0.0, |t| 1.6 * (t / 0.02).min(1.0) * fade(t / 0.035));
    band(&mut tape, 1900.0, 2.5);
    for (ratio, share, length) in [(1.0, 0.5, 0.07), (2.76, 0.2, 0.035), (1.007, 0.3, 0.09)] {
        // Above that it would be shrill.
        if pitch * ratio < 3_600.0 {
            tone(
                &mut tape,
                0.01,
                0.33,
                |_| pitch * ratio,
                |t| share * (t / 0.004).min(1.0) * fade(t / length),
            );
        }
    }
    echo(&mut tape, 0.13, 0.35, 0.5);
    tape
}

/// A call that rings in the receiver: two tones so close that they beat, in short strokes. 262 to 676 Hz. The last note
/// is the plug that finds its socket.
fn plug(note: u8) -> Vec<f64> {
    if note == 12 {
        let mut tape = tape(0.12);
        for (at, pitch, strength) in [(0.0, 1900.0, 0.6), (0.045, 620.0, 1.0)] {
            tone(&mut tape, at, 0.03, |_| pitch, |t| strength * (t / 0.001).min(1.0) * fade(t / 0.006));
            hiss(&mut tape, at, 0.012, 0.0, |t| 0.8 * strength * fade(t / 0.003));
        }
        return tape;
    }
    const LONG: f64 = 0.13;
    let mut tape = tape(LONG);
    let low = 262.0 * steps(note);
    for (ratio, share) in [(1.0, 1.0), (1.09, 1.0), (2.0, 0.3), (2.18, 0.3), (3.0, 0.12)] {
        let strokes = |t: f64| 0.55 + 0.45 * sine(25.0 * t + 0.25);
        tone(
            &mut tape,
            0.0,
            LONG,
            |_| low * ratio,
            |t| share * strokes(t) * (t / 0.003).min(1.0) * fade(t / LONG * 2.5),
        );
    }
    tape
}
