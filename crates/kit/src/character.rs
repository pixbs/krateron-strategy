//! The figures that speak: drawn poses, and over them a sound wave drawn live. Where they come from, and why each
//! number is what it is: `art/source/characters/README.md`.
//!
//! A new one is its file of poses (`crates/kit/sprites/characters.mjs`), its `_wave`, its `_moves` and a line in
//! [`Who`] and [`FIGURES`].

use std::sync::LazyLock;

use crate::{Picture, Tone};

pub const WIDTH: i32 = 208;
pub const HEIGHT: i32 = 256;
const SIZE: [i32; 2] = [WIDTH, HEIGHT];

/// The six peoples of free play, carved anew to sit around its planet: `art/source/interface/seated.mjs`.
const SEATED: [Who; 6] = [Who::Ring, Who::Hood, Who::Lid, Who::Hat, Who::Cap, Who::Harp];
pub const MIDDLE: [i32; 2] = [78, 96];
pub const SMALL: [i32; 2] = [52, 64];

macro_rules! seated {
    ($size:expr, $folder:literal: $($name:literal)*) => {
        [$(LazyLock::new(|| {
            Poses::sized($size, include_bytes!(concat!("../sprites/characters/", $folder, "/", $name, ".bin")))
        })),*]
    };
}
/// In the order of [`SEATED`].
static MIDDLES: [LazyLock<Poses>; 6] = seated!(MIDDLE, "middle": "ring" "hood" "lid" "hat" "cap" "harp");
static SMALLS: [LazyLock<Poses>; 6] = seated!(SMALL, "small": "ring" "hood" "lid" "hat" "cap" "harp");

/// In the order of [`FIGURES`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Ring,
    /// The ring of the other half of basalt: the same, in the light of its side.
    Other,
    Pilot,
    Hood,
    Siren,
    Knight,
    Lid,
    Hat,
    Cap,
    Ticket,
    Harp,
    Kettle,
    Lamp,
    Bellows,
    Level,
    Needle,
    Cage,
    Plug,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Calm,
    Glad,
    Low,
    Thinking,
    Surprised,
    Worried,
    Angry,
    Alarm,
}

impl Mood {
    pub const ALL: [Mood; 8] = [
        Mood::Calm,
        Mood::Glad,
        Mood::Low,
        Mood::Thinking,
        Mood::Surprised,
        Mood::Worried,
        Mood::Angry,
        Mood::Alarm,
    ];

    /// Seconds from one letter to the next.
    fn pace(self) -> f64 {
        [0.055, 0.048, 0.075, 0.072, 0.05, 0.054, 0.066, 0.043][self as usize]
    }
}

/// How far somebody is with a text.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Speech {
    /// So many letters stand there.
    pub letters: usize,
    /// So many words are begun: a head nods on some.
    pub words: usize,
    /// 0 to 1, how loud just now. None: silent, before the text and after it.
    pub loud: Option<f64>,
    /// Seconds until the next letter.
    pub next: Option<f64>,
}

impl Speech {
    /// `seconds` after the text began. A full stop gives a breath.
    pub fn of(text: &str, mood: Mood, seconds: f64) -> Speech {
        let mut speech = Speech::default();
        let (mut at, mut before) = (0.0, ' ');
        for letter in text.chars() {
            at += mood.pace() * if letter == ' ' { 0.4 } else { 1.0 };
            if (before, letter) == ('.', ' ') {
                at += 0.45;
            }
            if at <= seconds {
                speech.letters += 1;
                speech.words += usize::from(before == ' ');
                let sounds = seconds - at < 0.16 && letter != '.';
                speech.loud = Some(if sounds { 0.35 + 0.65 * chance((seconds * 10.0).floor()) } else { 0.0 });
            } else {
                speech.next = speech.next.or(Some(at - seconds));
            }
            before = letter;
        }
        if seconds < 0.0 || seconds >= at + 0.25 {
            speech.loud = None;
        } else {
            speech.loud = speech.loud.or(Some(0.0));
        }
        speech
    }
}

/// What a character is drawn from.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    /// Any clock that goes on.
    pub seconds: f64,
    pub mood: Mood,
    pub speech: Speech,
    /// Movement off: one pose for each mood, and the wave stands.
    pub still: bool,
}

/// What makes one character different from the others.
struct Figure {
    poses: LazyLock<Poses>,
    /// The calm pose while nothing moves.
    rest: usize,
    /// The wave goes so many columns to each side, `high` up and down in its middle, and its ends rise by `bend`.
    half: i32,
    high: f64,
    bend: f64,
    /// Moves the pattern along the wave. The pattern counts in steps of two columns.
    seed: i32,
    /// The wave stands on end: it cannot bend, its weight moves up and down instead.
    upright: bool,
    /// So many pixels higher while low, or it would lie on the edge of the glass.
    lifted: i32,
    /// It sits low in the face, like a mouth: angry, its ends hang.
    mouth: bool,
    ink: Tone,
    /// The pattern of the voice: 0 to 1 for a column and a time.
    wave: fn(f64, f64) -> f64,
    /// Calm: which of all poses. Glad and low: which of the loop.
    moves: fn(&mut Play, &Now) -> usize,
}

/// Two are drawn from it.
static RING: &[u8] = include_bytes!("../sprites/characters/ring.bin");

/// In the order of [`Who`], and its last one counts them: two that come at once are a conflict, no wrong number.
static FIGURES: [Figure; Who::Plug as usize + 1] = [
    Figure {
        poses: LazyLock::new(|| Poses::unpack(RING)),
        rest: 6,
        half: 50,
        high: 32.0,
        bend: 14.0,
        seed: 3,
        upright: false,
        lifted: 0,
        mouth: false,
        ink: Tone::Snow,
        wave: ring_wave,
        moves: ring_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(RING)),
        rest: 6,
        half: 50,
        high: 32.0,
        bend: 14.0,
        seed: 3,
        upright: false,
        lifted: 0,
        mouth: false,
        ink: Tone::Blue,
        wave: ring_wave,
        moves: ring_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/pilot.bin"))),
        rest: 2,
        half: 66,
        high: 26.0,
        bend: 10.0,
        seed: 5,
        upright: false,
        lifted: 10,
        mouth: false,
        ink: Tone::Snow,
        wave: pilot_wave,
        moves: pilot_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/hood.bin"))),
        rest: 8,
        half: 36,
        high: 14.0,
        bend: 6.0,
        seed: 2,
        upright: false,
        lifted: 6,
        mouth: false,
        ink: Tone::Snow,
        wave: hood_wave,
        moves: hood_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/siren.bin"))),
        rest: 3,
        half: 104,
        high: 30.0,
        bend: 20.0,
        seed: 7,
        upright: false,
        lifted: 0,
        mouth: false,
        ink: Tone::Snow,
        wave: siren_wave,
        moves: siren_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/knight.bin"))),
        rest: 2,
        half: 62,
        high: 14.0,
        bend: 18.0,
        seed: 4,
        upright: true,
        lifted: 0,
        mouth: false,
        ink: Tone::Snow,
        wave: knight_wave,
        moves: knight_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/lid.bin"))),
        rest: 3,
        half: 42,
        high: 16.0,
        bend: 6.0,
        seed: 4,
        upright: false,
        lifted: 0,
        mouth: false,
        ink: Tone::Snow,
        wave: lid_wave,
        moves: lid_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/hat.bin"))),
        rest: 2,
        half: 34,
        high: 18.0,
        bend: 6.0,
        seed: 5,
        upright: false,
        lifted: 0,
        mouth: true,
        ink: Tone::Snow,
        wave: hat_wave,
        moves: hat_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/cap.bin"))),
        rest: 2,
        half: 30,
        high: 26.0,
        bend: 10.0,
        seed: 5,
        upright: false,
        lifted: 0,
        mouth: true,
        ink: Tone::Snow,
        wave: cap_wave,
        moves: cap_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/ticket.bin"))),
        rest: 2,
        half: 60,
        high: 20.0,
        bend: 12.0,
        seed: 6,
        upright: true,
        lifted: 0,
        mouth: false,
        ink: Tone::Night,
        wave: ticket_wave,
        moves: ticket_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/harp.bin"))),
        rest: 2,
        half: 36,
        high: 40.0,
        bend: 14.0,
        seed: 9,
        upright: false,
        lifted: 0,
        mouth: false,
        ink: Tone::Snow,
        wave: harp_wave,
        moves: harp_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/kettle.bin"))),
        rest: 2,
        half: 44,
        high: 22.0,
        bend: 10.0,
        seed: 5,
        upright: true,
        lifted: 0,
        mouth: false,
        ink: Tone::Snow,
        wave: kettle_wave,
        moves: kettle_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/lamp.bin"))),
        rest: 2,
        half: 42,
        high: 20.0,
        bend: 9.0,
        seed: 3,
        upright: false,
        lifted: 0,
        mouth: false,
        ink: Tone::Snow,
        wave: lamp_wave,
        moves: lamp_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/bellows.bin"))),
        rest: 7,
        half: 48,
        high: 19.0,
        bend: 8.0,
        seed: 4,
        upright: false,
        lifted: 0,
        mouth: false,
        ink: Tone::Snow,
        wave: bellows_wave,
        moves: bellows_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/level.bin"))),
        rest: 2,
        half: 44,
        high: 13.0,
        bend: 6.0,
        seed: 0,
        upright: false,
        lifted: 0,
        mouth: false,
        ink: Tone::Snow,
        wave: level_wave,
        moves: level_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/needle.bin"))),
        rest: 6,
        half: 50,
        high: 20.0,
        bend: 12.0,
        seed: 3,
        upright: false,
        lifted: 0,
        mouth: false,
        ink: Tone::Snow,
        wave: needle_wave,
        moves: needle_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/cage.bin"))),
        rest: 4,
        half: 38,
        high: 32.0,
        bend: 10.0,
        seed: 4,
        upright: false,
        lifted: 0,
        mouth: false,
        ink: Tone::Snow,
        wave: cage_wave,
        moves: cage_moves,
    },
    Figure {
        poses: LazyLock::new(|| Poses::unpack(include_bytes!("../sprites/characters/plug.bin"))),
        rest: 2,
        half: 38,
        high: 30.0,
        bend: 8.0,
        seed: 3,
        upright: false,
        lifted: 0,
        mouth: false,
        ink: Tone::Snow,
        wave: plug_wave,
        moves: plug_moves,
    },
];

/// A clear tone: round standing waves.
fn ring_wave(q: f64, t: f64) -> f64 {
    (q * 0.42 - t * 7.0).sin().abs() * (0.45 + 0.55 * (q * 0.13 + t * 2.6).sin().abs())
}

/// It tilts, and its marks turn: five tilts × three turns.
fn ring_moves(play: &mut Play, now: &Now) -> usize {
    let speaks = now.speech.loud.is_some();
    let turns = |play: &mut Play, every| {
        play.turn += usize::from(play.count.is_multiple_of(every));
        play.turn % 3
    };
    match now.mood {
        Mood::Glad => {
            let up = (now.seconds / if speaks { 0.45 } else { 1.4 }) as usize % 2;
            up * 3 + turns(play, if speaks { 1 } else { 3 })
        }
        Mood::Low => swing(now.seconds / if speaks { 0.8 } else { 1.8 }, 3),
        _ => {
            let to = if speaks { pick(now.seconds / 0.9, 5) } else { 2 };
            let lean = play.lean(2, to, 2);
            lean * 3 + turns(play, if speaks { 2 } else { 6 })
        }
    }
}

/// A radio: dense, and cut off at the top.
fn pilot_wave(q: f64, t: f64) -> f64 {
    (0.16 + chance(q * 3.7 + (t * 11.0).floor() * 5.3)).min(0.72)
}

/// Its head turns and nods on some words: level and nodding × five turns.
fn pilot_moves(play: &mut Play, now: &Now) -> usize {
    let speaks = now.speech.loud.is_some();
    let beat = |fast, slow| now.seconds / if speaks { fast } else { slow };
    match now.mood {
        Mood::Glad => swing(beat(0.13, 0.5), 5),
        Mood::Low => swing(beat(0.7, 1.9), 3),
        _ => {
            let sways = whole((now.seconds * 0.6).sin() * 1.4) + 2;
            let to = if speaks { pick(now.seconds / 0.9, 5) } else { sways as usize };
            let nods = speaks && now.speech.words % 3 == 1;
            play.lean(2, to, if speaks { 2 } else { 4 }) + if nods { 5 } else { 0 }
        }
    }
}

/// A whisper: single needles, silence between them.
fn hood_wave(q: f64, t: f64) -> f64 {
    let high = chance(q * 2.3 + (t * 8.0).floor() * 3.1);
    if high > 0.56 { high } else { high * 0.16 }
}

/// Its cloth moves in the wind, its face turns in the shadow: three turns × eight steps of the wind.
fn hood_moves(play: &mut Play, now: &Now) -> usize {
    let every = if now.mood == Mood::Low { 4 } else { 2 };
    play.turn += usize::from(play.count.is_multiple_of(every));
    let wind = play.turn % 8;
    if now.mood != Mood::Calm {
        return wind;
    }
    let to = if now.speech.loud.is_some() { pick(now.seconds / 1.4, 3) } else { 1 };
    play.lean(1, to, 3) * 8 + wind
}

/// A siren: bursts that travel out of the horn.
fn siren_wave(q: f64, t: f64) -> f64 {
    (q * 0.9 + t * 17.0).sin().abs() * (0.14 + 0.86 * (q * 0.115 - t * 9.0).sin().max(0.0))
}

/// Its large horn sweeps from left to right, the small ones swing against it: seven turns.
fn siren_moves(play: &mut Play, now: &Now) -> usize {
    let speaks = now.speech.loud.is_some();
    let beat = |fast, slow| now.seconds / if speaks { fast } else { slow };
    match now.mood {
        Mood::Glad => swing(beat(0.11, 0.4), 5),
        Mood::Low => swing(beat(0.5, 1.5), 3),
        _ => {
            let sways = whole((now.seconds * 0.5).sin()) + 3;
            let to = if speaks { pick(now.seconds / 0.8, 7) } else { sways as usize };
            play.lean(3, to, if speaks { 1 } else { 4 })
        }
    }
}

/// Iron: few heavy blows.
fn knight_wave(q: f64, t: f64) -> f64 {
    (q * 0.33 + (t * 7.0).floor() * 1.9).sin().abs().powf(0.6) * (0.55 + 0.45 * (q * 1.6).sin().abs())
}

/// The helm turns, and nods on some words: level and nodding × five turns, or × three when glad.
fn knight_moves(play: &mut Play, now: &Now) -> usize {
    let speaks = now.speech.loud.is_some();
    let nods = |every| speaks && now.speech.words.is_multiple_of(every);
    match now.mood {
        Mood::Glad => {
            let to = if speaks { pick(now.seconds / 0.7, 3) } else { 1 };
            play.lean(1, to, 2) + if nods(2) { 3 } else { 0 }
        }
        Mood::Low => swing(now.seconds / if speaks { 1.0 } else { 2.4 }, 3),
        _ => {
            let sways = whole((now.seconds * 0.45).sin() * 1.2) + 2;
            let to = if speaks { pick(now.seconds / 1.3, 5) } else { sways as usize };
            play.lean(2, to, if speaks { 2 } else { 5 }) + if nods(3) { 5 } else { 0 }
        }
    }
}

/// A machine in a loop: one beat in eight steps, for ever. One step ahead, or it would stand at [`STILL`] in its
/// faintest.
fn lid_wave(q: f64, t: f64) -> f64 {
    let step = (t * 7.0 + 1.0) as usize % 8;
    ((q + step as f64 * 3.0) * 0.62).sin().abs() * [1.0, 0.5, 0.8, 0.5, 1.0, 0.25, 0.6, 0.25][step]
}

/// The lid tilts, and the dish turns without end: three tilts × three turns.
fn lid_moves(play: &mut Play, now: &Now) -> usize {
    let speaks = now.speech.loud.is_some();
    let every = match now.mood {
        Mood::Glad => 2,
        Mood::Low => return swing(now.seconds / if speaks { 0.8 } else { 1.8 }, 3),
        _ if speaks => 3,
        _ => 7,
    };
    play.turn += usize::from(play.count.is_multiple_of(every));
    let tilt = if now.mood == Mood::Glad { swing(now.seconds / 0.6, 2) } else { swing(now.seconds / 1.2, 3) };
    tilt * 3 + play.turn % 3
}

/// A moustache: thick and slow, it mumbles.
fn hat_wave(q: f64, t: f64) -> f64 {
    let hair = if (q * 2.0).rem_euclid(2.0) == 0.0 { 1.0 } else { 0.62 };
    hair * (0.4 + 0.6 * (q * 0.45 + (t * 5.0).sin() * 1.6).sin().abs() * (t * 8.0 + q * 0.07).sin().abs())
}

/// The head turns, and nods on some words: level and nodding × five turns.
fn hat_moves(play: &mut Play, now: &Now) -> usize {
    let speaks = now.speech.loud.is_some();
    let beat = |fast, slow| now.seconds / if speaks { fast } else { slow };
    match now.mood {
        Mood::Glad => swing(beat(0.15, 0.5), 5),
        Mood::Low => swing(beat(0.9, 2.2), 3),
        _ => {
            let sways = whole((now.seconds * 0.45).sin() * 1.2) + 2;
            let to = if speaks { pick(now.seconds / 1.3, 5) } else { sways as usize };
            let nods = speaks && now.speech.words % 3 == 1;
            play.lean(2, to, if speaks { 2 } else { 5 }) + if nods { 5 } else { 0 }
        }
    }
}

/// An office: neat, every second line, in short even bursts.
fn cap_wave(q: f64, t: f64) -> f64 {
    let line = if (q * 2.0).rem_euclid(2.0) == 0.0 { 1.0 } else { 0.22 };
    line * (0.55 + 0.45 * ((t * 6.0).floor() * 2.1 + q * 0.18).sin().abs())
}

/// The cap floats a little higher on some words: low and higher × five turns.
fn cap_moves(play: &mut Play, now: &Now) -> usize {
    if now.mood != Mood::Calm {
        // Glad and low go as with the pilot.
        return pilot_moves(play, now);
    }
    let higher = now.speech.loud.is_some() && now.speech.words.is_multiple_of(3);
    five_turns(play, now, 1.1, (now.seconds * 0.45).sin() * 1.3) + if higher { 5 } else { 0 }
}

/// Printed: what was said stays on the paper and runs down with it, and every seventh line is a gap.
fn ticket_wave(q: f64, t: f64) -> f64 {
    let line = q - (t * 16.0).floor();
    (0.25 + 0.75 * chance(line * 1.7)) * if line.rem_euclid(7.0) < 1.0 { 0.1 } else { 1.0 }
}

/// The paper swings while the machine turns above it: to one side and to the other × five turns.
fn ticket_moves(play: &mut Play, now: &Now) -> usize {
    if now.mood != Mood::Calm {
        // Glad and low go as with the pilot.
        return pilot_moves(play, now);
    }
    let swings = (now.seconds / if now.speech.loud.is_some() { 0.35 } else { 1.2 }) as usize % 2;
    five_turns(play, now, 1.2, (now.seconds * 0.4).sin() * 1.2) + swings * 5
}

/// Strings that are plucked and ring out: three columns are one, the middle one full.
fn harp_wave(q: f64, t: f64) -> f64 {
    let string = (q / 3.0).floor();
    let plucks = t * 2.6 + chance(string * 7.3);
    let column = if q.rem_euclid(3.0) == 0.0 { 1.0 } else { 0.3 };
    column * (1.0 - plucks.fract()).powf(1.6) * (0.45 + 0.55 * chance(string + plucks.floor() * 3.7))
}

/// The harp turns on its foot, and leans on some words: upright and leaning × five turns.
fn harp_moves(play: &mut Play, now: &Now) -> usize {
    let speaks = now.speech.loud.is_some();
    let beat = |fast, slow| now.seconds / if speaks { fast } else { slow };
    match now.mood {
        Mood::Glad => swing(beat(0.18, 0.6), 5),
        Mood::Low => swing(beat(0.8, 2.0), 3),
        _ => {
            let leans = speaks && now.speech.words.is_multiple_of(4);
            five_turns(play, now, 1.2, (now.seconds * 0.5).sin() * 1.4) + if leans { 5 } else { 0 }
        }
    }
}

/// Steam: round puffs that rise, large ones among small ones, thin at the spout and where it ends.
fn kettle_wave(q: f64, t: f64) -> f64 {
    let puffs = q * 0.5 + t * 8.0;
    let ends = ((22.5 - (q - 5.0).abs()) / 6.0).clamp(0.0, 1.0).sqrt();
    ends * puffs.sin().abs().powf(0.7) * (0.35 + 0.65 * chance((puffs / std::f64::consts::PI).floor()))
}

/// The lid hops while it speaks, and once in a while when it is silent: closed and hopping × five turns.
fn kettle_moves(play: &mut Play, now: &Now) -> usize {
    if now.mood != Mood::Calm {
        // Glad and low go as with the pilot.
        return pilot_moves(play, now);
    }
    let (beat, of) = if now.speech.loud.is_some() { (0.2, 2) } else { (0.3, 14) };
    let hops = (now.seconds / beat) as usize % of == 1;
    five_turns(play, now, 1.2, (now.seconds * 0.4).sin() * 1.2) + if hops { 5 } else { 0 }
}

/// Light on fine lines of glass: they stand, and it swells along them.
fn lamp_wave(q: f64, t: f64) -> f64 {
    let line = (q * 1.05).sin();
    (0.06 + 0.94 * line * line) * (0.35 + 0.65 * (q * 0.11 - t * 3.0).sin().abs())
}

/// He looks up while he speaks, and bows again over what he reads: three steps of the nod × five turns.
fn lamp_moves(play: &mut Play, now: &Now) -> usize {
    if now.mood != Mood::Calm {
        // Glad and low go as with the pilot.
        return pilot_moves(play, now);
    }
    let to = if now.speech.loud.is_some() { 0 } else { 2 };
    if play.count.is_multiple_of(3) {
        play.turn = play.turn + usize::from(play.turn < to) - usize::from(play.turn > to);
    }
    play.turn * 5 + five_turns(play, now, 1.3, (now.seconds * 0.4).sin() * 1.2)
}

/// Gusts of air that run through the fold, and with each stroke the whole of it swells.
fn bellows_wave(q: f64, t: f64) -> f64 {
    (q * 0.9 - t * 13.0).sin().abs()
        * (q * 0.31 - t * 4.0).sin().abs()
        * (0.45 + 0.55 * (t * 3.2).sin().abs())
}

/// It breathes, three steps from narrow to wide × five turns.
fn bellows_moves(play: &mut Play, now: &Now) -> usize {
    if now.mood != Mood::Calm {
        // Glad and low go as with the pilot.
        return pilot_moves(play, now);
    }
    let stroke = if now.speech.loud.is_some() { 0.24 } else { 0.7 };
    swing(now.seconds / stroke, 3) * 5 + five_turns(play, now, 1.2, (now.seconds * 0.4).sin() * 1.2)
}

/// A rule: one column of three is a mark, every fifth a long one. They rise by quarters, from the middle to both ends
/// alike.
fn level_wave(q: f64, t: f64) -> f64 {
    let column = (q * 2.0).abs();
    if column % 3.0 != 0.0 {
        return 0.0;
    }
    let runs = (column * 0.25 - t * 6.0).sin().abs() * (0.65 + 0.35 * (column * 0.1 + t * 2.3).sin().abs());
    (runs * 4.0).ceil() / 4.0 * if column % 15.0 == 0.0 { 1.0 } else { 0.7 }
}

/// The glass turns, and tilts a little on some words until the bubble has run back: level and tilted × five turns.
fn level_moves(play: &mut Play, now: &Now) -> usize {
    if now.mood != Mood::Calm {
        // Glad and low go as with the pilot.
        return pilot_moves(play, now);
    }
    let tilts = now.speech.loud.is_some() && now.speech.words % 4 == 2;
    five_turns(play, now, 1.4, (now.seconds * 0.4).sin() * 1.2) + if tilts { 5 } else { 0 }
}

/// A groove: each note bites at its front and fades behind it. It runs past the needle, and every two seconds it jumps
/// back and runs the same way again.
fn needle_wave(q: f64, t: f64) -> f64 {
    let line = q + (t * 15.0 - (t / 2.0).floor() * 9.0).floor();
    let (note, past) = ((line / 9.0).floor(), (line / 9.0).rem_euclid(1.0));
    let thread = if (q * 2.0).rem_euclid(2.0) == 0.0 { 1.0 } else { 0.4 };
    thread * (0.1 + 0.9 * (1.0 - past).powf(1.4) * (0.4 + 0.6 * chance(note * 2.7)))
}

/// The record turns without end, and the head sways over its needle: five turns × three of the label.
fn needle_moves(play: &mut Play, now: &Now) -> usize {
    let speaks = now.speech.loud.is_some();
    let every = match now.mood {
        Mood::Low => 5,
        _ if speaks => 2,
        _ => 3,
    };
    play.turn += usize::from(play.count.is_multiple_of(every));
    let sways = match now.mood {
        Mood::Glad => (now.seconds / if speaks { 0.4 } else { 1.2 }) as usize % 2,
        Mood::Low => 0,
        _ => five_turns(play, now, 1.2, (now.seconds * 0.4).sin() * 1.3),
    };
    sways * 3 + play.turn % 3
}

/// Chimes of thin wire side by side, every second line short. Each is touched for itself and rings out.
fn cage_wave(q: f64, t: f64) -> f64 {
    let chime = (q / 4.0).floor();
    let rings = t * 2.2 + chance(chime * 5.1);
    let line = if (q * 2.0).rem_euclid(2.0) == 0.0 { 1.0 } else { 0.4 };
    let round = ((q / 4.0).fract().abs() * std::f64::consts::PI).sin().sqrt();
    let loud = 0.25 + 0.75 * (1.0 - rings.fract()).powf(1.3);
    line * (0.15 + 0.85 * round) * loud * (0.55 + 0.45 * chance(chime + rings.floor() * 2.9))
}

/// The empty swing goes to and fro, faster while it speaks: three turns × three places of the swing.
fn cage_moves(play: &mut Play, now: &Now) -> usize {
    if now.mood != Mood::Calm {
        // Glad and low go as with the pilot.
        return pilot_moves(play, now);
    }
    let speaks = now.speech.loud.is_some();
    let sways = whole((now.seconds * 0.4).sin() * 0.8) + 1;
    let to = if speaks { pick(now.seconds / 1.4, 3) } else { sways as usize };
    play.lean(1, to, 4) * 3 + swing(now.seconds / if speaks { 0.25 } else { 0.7 }, 3)
}

/// A call: it rings along the wire from the socket to the plug, then nothing, then it rings again.
fn plug_wave(q: f64, t: f64) -> f64 {
    let rings = (q * 0.07 - t * 2.4).rem_euclid(1.0) < 0.6;
    if rings { 0.35 + 0.65 * (q * 1.7 + t * 23.0).sin().abs() } else { 0.04 }
}

/// The plug looks around on its cord, and reaches out on some words: five turns, drawn back and reaching.
fn plug_moves(play: &mut Play, now: &Now) -> usize {
    if now.mood != Mood::Calm {
        // Glad and low go as with the pilot.
        return pilot_moves(play, now);
    }
    let reaches = now.speech.loud.is_some() && now.speech.words % 3 == 1;
    five_turns(play, now, 0.8, (now.seconds * 0.6).sin() * 1.6) + if reaches { 5 } else { 0 }
}

/// One of the five turns of a figure, a new one every `turn` seconds of speech, or as it `sways` in silence.
fn five_turns(play: &mut Play, now: &Now, turn: f64, sways: f64) -> usize {
    let speaks = now.speech.loud.is_some();
    let to = if speaks { pick(now.seconds / turn, 5) } else { (whole(sways) + 2) as usize };
    play.lean(2, to, if speaks { 2 } else { 5 })
}

/// Where a character is in its movement.
#[derive(Clone, Debug, Default)]
struct Play {
    /// Poses so far.
    count: usize,
    turn: usize,
    /// None: the mood has just begun.
    lean: Option<usize>,
}

impl Play {
    /// From `first` one step nearer to `to` with every so many poses: it never jumps.
    fn lean(&mut self, first: usize, to: usize, every: usize) -> usize {
        let is = self.lean.unwrap_or(first);
        let next = if self.count.is_multiple_of(every) {
            is + usize::from(is < to) - usize::from(is > to)
        } else {
            is
        };
        self.lean = Some(next);
        next
    }
}

/// One of `n` by chance, the same for a whole `beat`.
fn pick(beat: f64, n: usize) -> usize {
    (chance(beat.floor()) * n as f64) as usize
}

/// 0 to `n` - 1 and back again, one with each beat.
fn swing(beat: f64, n: usize) -> usize {
    let k = beat as usize % (2 * n - 2);
    k.min(2 * n - 2 - k)
}

/// 0 to 1, always the same for the same `k`.
fn chance(k: f64) -> f64 {
    let v = (k * 12.9898).sin() * 43758.5453;
    v - v.floor()
}

/// Halves go up, as in the model.
fn whole(pixels: f64) -> i32 {
    (pixels + 0.5).floor() as i32
}

/// A pose changes after so many seconds, or later.
const POSE: f64 = 0.09;
/// The moment and the loudness at which the wave stands while nothing moves: all three humps of thinking are up, the
/// alarm is on.
const STILL: (f64, f64) = (4.25, 0.75);

#[derive(Clone, Debug)]
pub struct Character {
    who: Who,
    /// Width and height.
    size: [i32; 2],
    mood: Option<Mood>,
    /// The poses between two moods, the last one first.
    way: Vec<usize>,
    pose: usize,
    /// That pose with its sky, [`solid`].
    solid: Option<(usize, Vec<u8>)>,
    /// Which [`POSE`] of the clock it shows.
    beat: Option<i64>,
    /// When it began to speak, if it has.
    began: Option<f64>,
    spoke: bool,
    play: Play,
}

impl Character {
    pub fn new(who: Who) -> Character {
        Character {
            who,
            size: SIZE,
            mood: None,
            way: Vec::new(),
            pose: 0,
            solid: None,
            beat: None,
            began: None,
            spoke: false,
            play: Play::default(),
        }
    }

    /// One of the six peoples as large as [`MIDDLE`] or [`SMALL`].
    pub fn seated(who: Who, size: [i32; 2]) -> Character {
        Character { size, ..Character::new(who) }
    }

    pub fn is(&self, who: Who, size: [i32; 2]) -> bool {
        (self.who, self.size) == (who, size)
    }

    fn poses(&self) -> &'static Poses {
        let seat = SEATED.iter().position(|who| *who == self.who);
        match (self.size, seat) {
            (MIDDLE, Some(seat)) => &MIDDLES[seat],
            (SMALL, Some(seat)) => &SMALLS[seat],
            _ => &FIGURES[self.who as usize].poses,
        }
    }

    /// With its upper left corner at `x`, `y`. It is [`WIDTH`] × [`HEIGHT`] and stands on its lower edge. `left`: it
    /// looks to the left. `sky`: what one sees through it and around it.
    pub fn draw(&mut self, picture: &mut Picture, [x, y]: [i32; 2], left: bool, sky: Tone, now: &Now) {
        let figure = &FIGURES[self.who as usize];
        self.go(figure, now);
        let (poses, [wide, high]) = (self.poses(), self.size);
        let pixels = poses.pixels(self.pose);
        let (_, solid) = match self.solid.take_if(|(pose, _)| *pose == self.pose) {
            Some(solid) => self.solid.insert(solid),
            None => self.solid.insert((self.pose, solid(pixels, wide as usize, high as usize))),
        };
        let lamp = lamp(now);
        let across = |column: i32| x + if left { wide - 1 - column } else { column };
        for (row, line) in (y..).zip(solid.chunks_exact(wide as usize)) {
            for (column, number) in (0..).zip(line) {
                let tone = match *number {
                    LAMP if !lamp => Some(Tone::Shade),
                    // By night what is night in him would be lost.
                    EDGE if sky == Tone::Night => Some(Tone::Shade),
                    SKY | EDGE => Some(sky),
                    number => TONES[usize::from(number)],
                };
                if let Some(tone) = tone {
                    picture.set(across(column), row, tone);
                }
            }
        }
        let mut wave = Vec::new();
        figure.waves(poses, self.pose, now, |column, row| {
            let inside = (0..wide).contains(&column) && (0..high).contains(&row);
            if inside && stands(pixels[(row * wide + column) as usize]) {
                wave.push([column, row]);
            }
        });
        // In the open it has a line of sky as the figure has.
        for [column, row] in &wave {
            for (column, row) in AROUND.map(|[u, v]| (column + u, row + v)) {
                let inside = (0..wide).contains(&column) && (0..high).contains(&row);
                if inside && is_open(solid[(row * wide + column) as usize]) {
                    picture.set(across(column), y + row, sky);
                }
            }
        }
        for [column, row] in wave {
            picture.set(across(column), y + row, figure.ink);
        }
    }

    /// Takes the next pose if it is time for one.
    fn go(&mut self, figure: &Figure, now: &Now) {
        let speaks = now.speech.loud.is_some();
        if speaks && !self.spoke {
            self.began = Some(now.seconds);
        }
        self.spoke = speaks;
        let beat = (now.seconds / POSE) as i64;
        if now.still {
            self.way.clear();
            self.mood = Some(now.mood);
            self.pose = self.poses().steps(now.mood).map_or(figure.rest, |(step, _)| step + 2);
        } else if self.beat != Some(beat) {
            self.pose = self.next(figure, now);
        }
        self.beat = Some(beat);
    }

    /// From one mood to the next through the step between them.
    fn next(&mut self, figure: &Figure, now: &Now) -> usize {
        self.play.count += 1;
        let poses = self.poses();
        if let Some(before) = self.mood.replace(now.mood)
            && before != now.mood
        {
            let step = |mood| poses.steps(mood).map(|(step, _)| [step; 2]);
            self.way = [step(now.mood), step(before)].into_iter().flatten().flatten().collect();
            self.play.lean = None;
        }
        if let Some(pose) = self.way.pop() {
            return pose;
        }
        let Some((step, n)) = poses.steps(now.mood) else { return (figure.moves)(&mut self.play, now) };
        let t = now.seconds;
        let speaks = now.speech.loud.is_some();
        let beat = |fast, slow| t / if speaks { fast } else { slow };
        let of_loop = match now.mood {
            Mood::Calm | Mood::Glad | Mood::Low => (figure.moves)(&mut self.play, now),
            Mood::Thinking => swing(beat(0.7, 1.1), n),
            Mood::Surprised if self.began.is_none_or(|began| t - began < 0.55) => 0,
            Mood::Surprised if n > 2 => (t * 5.0) as usize,
            Mood::Surprised => 1,
            Mood::Worried if n > 2 => (t * 9.0) as usize,
            Mood::Worried => beat(1.0 / 9.0, 1.0 / 5.0) as usize,
            Mood::Angry => swing(beat(0.26, 0.9), n),
            Mood::Alarm if n > 5 => (t * 9.0) as usize,
            Mood::Alarm => swing(beat(1.0 / 11.0, 1.0 / 7.0), n),
        };
        step + 1 + of_loop % n
    }
}

/// Whether the lamps are on: with each letter, and mostly while it is silent.
fn lamp(now: &Now) -> bool {
    match now.speech.loud {
        _ if now.still => true,
        _ if now.mood == Mood::Alarm => now.seconds * 6.5 % 2.0 < 1.0,
        Some(loud) => loud > 0.25,
        None => now.seconds % 2.0 < 1.3,
    }
}

/// One column of the wave.
enum Column {
    /// So high to both sides of a middle that lies so much lower.
    Swing(f64, f64),
    /// The upper and the lower line of an O.
    Round(f64),
}

impl Figure {
    /// Every pixel of the wave, from the upper left corner of the figure.
    fn waves(&self, poses: &Poses, pose: usize, now: &Now, mut put: impl FnMut(i32, i32)) {
        let (t, loud) = if now.still { (STILL.0, Some(STILL.1)) } else { (now.seconds, now.speech.loud) };
        let (fast, high, bend) = match now.mood {
            Mood::Glad => (1.15, 1.1, 1.0),
            Mood::Low => (0.55, 0.62, -1.0),
            _ => (1.0, 1.0, 0.0),
        };
        let swings = high * loud.map_or(0.05, |loud| 0.18 + 0.95 * loud);
        let k = f64::from(poses.size[0]) / f64::from(WIDTH);
        let (own_half, own_high, own_bend) = (whole(f64::from(self.half) * k), self.high * k, self.bend * k);
        let aside = if self.upright { -bend * own_bend } else { 0.0 };
        let lifted = if now.mood == Mood::Low { whole(f64::from(self.lifted) * k) } else { 0 };
        let (x, y, slope) = poses.waves[pose];
        let mut round = 0;
        for i in -own_half..=own_half {
            let (d, q) = (f64::from(i) / f64::from(own_half), f64::from(i) / 2.0 + f64::from(self.seed));
            let edge = 1.0 - (f64::from(i) - aside).abs() / (f64::from(own_half + 2) + aside.abs());
            let swing = own_high * 1.5 * edge.max(0.0).powf(0.7) * (self.wave)(q, t * fast) * swings;
            let middle = whole(f64::from(i) * slope) - lifted;
            let mut dot =
                |k| if self.upright { put(x + middle + k, y + i) } else { put(x + i, y + middle + k) };
            let column = match now.mood {
                Mood::Calm | Mood::Glad | Mood::Low if self.upright => Column::Swing(swing, 0.0),
                Mood::Calm | Mood::Glad | Mood::Low => {
                    Column::Swing(swing, -f64::from(whole(bend * own_bend * d * d)))
                }
                mood => self.form(mood, [d, k], q, t, swing, loud),
            };
            match column {
                Column::Swing(high, lower) => {
                    let (high, lower) = (whole(high), whole(if self.upright { lower * 0.25 } else { lower }));
                    (lower - high..=lower + high).for_each(&mut dot);
                    // Closes the O.
                    (1 - round..round).for_each(&mut dot);
                    round = 0;
                }
                Column::Round(high) => {
                    let high = whole(high);
                    for k in high.min(round)..=high.max(round - 1) {
                        dot(k);
                        dot(-k);
                    }
                    round = high;
                }
            }
        }
    }

    /// The moods that have a form of their own.
    fn form(&self, mood: Mood, [d, k]: [f64; 2], q: f64, t: f64, swing: f64, loud: Option<f64>) -> Column {
        let (speaks, loud) = (loud.is_some(), loud.unwrap_or(0.0));
        match mood {
            // Three humps, one after the other.
            Mood::Thinking => {
                let hump = |(middle, late): (f64, f64)| {
                    (-((d - middle) / 0.13).powi(2)).exp() * (t * 3.6 - late).sin().max(0.0)
                };
                let hump = [(-0.5, 0.0), (0.0, 1.15), (0.5, 2.3)].map(hump).into_iter().fold(0.0, f64::max);
                Column::Swing(hump * (self.high * k * (0.34 + 0.5 * loud) + swing * 0.4), 0.0)
            }
            Mood::Surprised => {
                let wide = 0.46 + 0.08 * loud;
                if d.abs() >= wide {
                    return Column::Swing(0.0, 0.0);
                }
                Column::Round((1.0 - (d / wide).powi(2)).sqrt() * self.high * k * (0.62 + 0.38 * loud))
            }
            // It trembles as a whole.
            Mood::Worried => {
                let trembles = (1.4 + 1.2 * loud) * (q * 0.8 + t * 31.0).sin();
                Column::Swing(swing * 0.5, self.bend * k * 0.45 * d * d + trembles)
            }
            // A V like drawn brows, with teeth. As a mouth it stands on its head.
            Mood::Angry => {
                let tooth = q.rem_euclid(5.0) / 4.0 * self.high * k * (1.0 - d.abs()) * (0.1 + 0.75 * loud);
                let brow = self.bend * k * (0.3 - 1.15 * d.abs());
                Column::Swing(swing * 0.35 + tooth, if self.mouth { -brow } else { brow })
            }
            // Full swing, on and off.
            _ => {
                let on = if (t * 6.5) as i64 % 2 == 1 { 0.95 } else { 0.2 };
                let rough = 0.35 + 0.65 * (q * 1.1 + t * 20.0).sin().abs();
                let high = (1.0 - d.abs()).powf(0.45) * self.high * k * on * rough;
                Column::Swing(if speaks { high } else { high * 0.45 }, 0.0)
            }
        }
    }
}

/// What the numbers in a pose are: `crates/kit/sprites/README.md`.
const TONES: [Option<Tone>; 11] = [
    Some(Tone::Night),
    Some(Tone::Shade),
    Some(Tone::Glacier),
    Some(Tone::Snow),
    None,
    None,
    Some(Tone::Night),
    Some(Tone::Shade),
    Some(Tone::Snow),
    None,
    Some(Tone::Snow),
];
const LAMP: u8 = 8;
/// As in the pose before.
const SAME: u8 = 9;

/// What is sky and not the planet. Not in a file.
const SKY: u8 = 11;
/// The same right beside a dark part of the figure.
const EDGE: u8 = 12;
/// The line around a figure: all that is so near.
const AROUND: [[i32; 2]; 12] =
    [[1, 0], [-1, 0], [0, 1], [0, -1], [2, 0], [-2, 0], [0, 2], [0, -2], [1, 1], [-1, 1], [1, -1], [-1, -1]];

fn is_open(number: u8) -> bool {
    matches!(number, 4 | 5)
}

/// A pose without holes: its gaps are sky, and so is a line around it.
fn solid(pose: &[u8], wide: usize, high: usize) -> Vec<u8> {
    let (pixels, row) = (wide * high, wide as i32);
    let mut solid: Vec<u8> = pose.iter().map(|number| if is_open(*number) { SKY } else { *number }).collect();
    let rim = (0..wide).flat_map(|x| [x, pixels - 1 - x]);
    let mut open: Vec<usize> = rim.chain((0..high).flat_map(|y| [y * wide, y * wide + wide - 1])).collect();
    // From outside through all that is open.
    while let Some(at) = open.pop() {
        if solid[at] != SKY {
            continue;
        }
        solid[at] = pose[at];
        let x = at % wide;
        let beside = [(x > 0, 1), (at >= wide, wide)].into_iter().filter(|(is, _)| *is).map(|(_, n)| at - n);
        open.extend(beside);
        let beside = [(x + 1 < wide, 1), (at + wide < pixels, wide)];
        open.extend(beside.into_iter().filter(|(is, _)| *is).map(|(_, n)| at + n));
    }
    for at in (0..pixels).filter(|at| !is_open(pose[*at])) {
        let (x, y) = ((at % wide) as i32, (at / wide) as i32);
        for [u, v] in AROUND {
            let (x, y) = (x + u, y + v);
            if (0..row).contains(&x) && (0..high as i32).contains(&y) {
                let near = &mut solid[(y * row + x) as usize];
                if is_open(*near) {
                    *near = SKY;
                }
            }
        }
    }
    let dark = |at: usize| TONES[usize::from(pose[at])] == Some(Tone::Night);
    for at in (0..pixels).filter(|at| dark(*at)) {
        let beside =
            [(at % wide > 0, -1), ((at + 1) % wide > 0, 1), (at >= wide, -row), (at + wide < pixels, row)];
        for (_, way) in beside.into_iter().filter(|(is, _)| *is) {
            let near = &mut solid[at.strict_add_signed(way as isize)];
            if *near == SKY {
                *near = EDGE;
            }
        }
    }
    solid
}

/// The open air, the glass and the paper: where the wave may stand.
fn stands(number: u8) -> bool {
    matches!(number, 5..=7 | 10)
}

struct Poses {
    size: [i32; 2],
    /// The step on the way into each mood but calm, and how many poses its loop has after it.
    steps: [(usize, usize); 7],
    /// For each pose the middle of the wave and its slope.
    waves: Vec<(i32, i32, f64)>,
    pixels: Vec<u8>,
}

impl Poses {
    fn steps(&self, mood: Mood) -> Option<(usize, usize)> {
        (mood as usize).checked_sub(1).map(|i| self.steps[i])
    }

    fn pixels(&self, pose: usize) -> &[u8] {
        let all = (self.size[0] * self.size[1]) as usize;
        &self.pixels[pose * all..][..all]
    }

    fn unpack(file: &[u8]) -> Poses {
        Self::sized(SIZE, file)
    }

    fn sized(size: [i32; 2], file: &[u8]) -> Poses {
        let all = (size[0] * size[1]) as usize;
        let n = usize::from(file[0]);
        let (steps, rest) = file[1..].split_at(14);
        let (waves, runs) = rest.split_at(4 * n);
        let mut runs = runs.iter().copied();
        let mut pixels = vec![SAME; n * all];
        let mut at = 0;
        while let Some(run) = runs.next() {
            if at % all == 0 && at > 0 {
                pixels.copy_within(at - all..at, at);
            }
            let long = match run & 15 {
                0 => 16 + usize::from(runs.next().unwrap_or(0)),
                short => usize::from(short),
            };
            if run >> 4 != SAME {
                pixels[at..at + long].fill(run >> 4);
            }
            at += long;
        }
        Poses {
            size,
            steps: std::array::from_fn(|i| (steps[2 * i].into(), steps[2 * i + 1].into())),
            waves: (waves.as_chunks().0.iter())
                .map(|[x, y, low, high]| {
                    ((*x).into(), (*y).into(), f64::from(i16::from_le_bytes([*low, *high])) / 1000.0)
                })
                .collect(),
            pixels,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_is_whole() {
        for (number, figure) in FIGURES.iter().enumerate() {
            let poses = &figure.poses;
            assert!(poses.pixels.iter().all(|is| *is <= 10 && *is != SAME), "figure {number}");
            assert!(poses.steps.iter().all(|(step, n)| step + n < poses.waves.len()), "figure {number}");
        }
    }

    #[test]
    fn nothing_is_seen_through_a_figure_and_a_line_of_sky_runs_around_it() {
        let at = |x: usize, y: usize| y * WIDTH as usize + x;
        // A frame with a hole.
        let mut pose = vec![4; (WIDTH * HEIGHT) as usize];
        for (x, y) in (50..60).flat_map(|x| (50..60).map(move |y| (x, y))) {
            pose[at(x, y)] = if (52..58).contains(&x) && (52..58).contains(&y) { 5 } else { 0 };
        }
        let solid = solid(&pose, WIDTH as usize, HEIGHT as usize);
        assert_eq!([at(55, 55), at(48, 55), at(61, 55), at(49, 49)].map(|at| solid[at]), [SKY; 4]);
        assert_eq!([at(47, 55), at(62, 55), at(48, 48), at(50, 50)].map(|at| solid[at]), [4, 4, 4, 0]);
    }

    #[test]
    fn a_mood_begins_and_ends_with_its_step() {
        let mut ring = Character::new(Who::Ring);
        let mut picture = Picture::new(WIDTH as usize, HEIGHT as usize, Tone::Glacier);
        let mut poses = Vec::new();
        for i in 0..15 {
            let mood = [Mood::Glad, Mood::Low, Mood::Calm][i / 5];
            let now = Now { seconds: i as f64 * 0.1, mood, speech: Speech::default(), still: false };
            ring.draw(&mut picture, [0, 0], false, Tone::Glacier, &now);
            poses.push(ring.pose);
        }
        let [(glad, _), (low, _), ..] = FIGURES[0].poses.steps;
        assert!(poses[0] > glad && poses[0] < low);
        assert_eq!(poses[5..9], [glad, glad, low, low]);
        assert!(poses[9] > low);
        assert_eq!(poses[10..12], [low, low]);
        assert!(poses[12..].iter().all(|pose| *pose < glad));
    }

    #[test]
    fn a_text_comes_letter_by_letter() {
        let said = |seconds| Speech::of("One. Two", Mood::Calm, seconds);
        assert_eq!((said(-1.0).letters, said(-1.0).loud), (0, None));
        assert!(said(0.1).next.is_some_and(|next| next < 0.011) && said(2.0).next.is_none());
        assert_eq!((said(0.1).letters, said(0.1).words), (1, 1));
        assert!(said(0.1).loud > Some(0.3));
        assert_eq!((said(0.6).letters, said(0.6).loud), (4, Some(0.0)));
        assert_eq!((said(2.0).letters, said(2.0).words, said(2.0).loud), (8, 2, None));
    }
}
