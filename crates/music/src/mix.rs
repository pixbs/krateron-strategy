//! From the notes to the song: `finish` in `art/source/music/studio.py`.

use crate::instruments;
use crate::list::{List, Stem};
use crate::room::{BLOCK, Room};
use crate::sound::{Filter, RATE};

/// The song begins before its first sample, so that what rings on at its end is heard there: six seconds, in whole blocks.
const LEAD: i64 = 4 * BLOCK as i64;
/// What the ear counts, ITU-R BS.1770 at 32,000 samples a second.
const EAR: [[f32; 5]; 2] = [
    [1.511_177_9, -2.464_889_4, 1.041_633_3, -1.539_045_1, 0.626_966_86],
    [1.0, -2.0, 1.0, -1.985_089_7, 0.985_145_3],
];
/// The levelling looks at a millisecond at a time.
const MOMENT: usize = RATE / 1_000;
/// No peak goes over it.
const TOP: f32 = 0.84;

type Sides = [Vec<f32>; 2];

fn quiet() -> Sides {
    [vec![0.0; BLOCK], vec![0.0; BLOCK]]
}

pub fn play(list: &List) -> Vec<i16> {
    let mut sounds: Vec<Vec<f32>> = list.kinds.iter().map(|_| Vec::new()).collect();
    let (mut room, mut desk) = (Room::new(), Desk::new(list));
    let mut song = Vec::with_capacity(2 * list.count);
    let mut from = -LEAD;
    while from < list.count as i64 {
        let (mut out, mut sent) = (quiet(), quiet());
        for note in &list.notes {
            // Once before the round begins, and once in it.
            for at in [note.at - list.count as i64 - from, note.at - from]
                .into_iter()
                .filter(|at| *at < BLOCK as i64)
            {
                let (kind, sound) = (&list.kinds[note.kind], &mut sounds[note.kind]);
                if sound.is_empty() {
                    *sound = instruments::play(kind, note.kind as u64);
                }
                let (skip, at) = ((-at).max(0) as usize, at.max(0) as usize);
                let Some(sound) = sound.get(skip..) else { continue };
                let Stem { volume, room } = list.stems[kind.stem];
                for (tracks, volume) in [(&mut out, volume), (&mut sent, volume * room)] {
                    for (track, side) in tracks.iter_mut().zip(note.sides) {
                        let loud = volume * side;
                        track[at..].iter_mut().zip(sound).for_each(|(sample, sound)| *sample += loud * sound);
                    }
                }
            }
        }
        room.answer(&sent, &mut out);
        desk.pass(&mut out);
        if from >= 0 {
            let part = 0..BLOCK.min(list.count - from as usize);
            song.extend(part.flat_map(|at| [out[0][at], out[1][at]]).map(|x| (x * 32_767.0).round() as i16));
        }
        from += BLOCK as i64;
    }
    song
}

/// The end of the way: the low is taken off, the high lifted, the loud held back.
struct Desk {
    low: Filter,
    high: Filter,
    ear: [Filter; 2],
    lift: f32,
    before: f32,
    after: f32,
    /// How far the levelling leans on it now, in decibels.
    lean: f32,
}

impl Desk {
    fn new(list: &List) -> Desk {
        Desk {
            low: Filter::well_above(60.0),
            high: Filter::above(1_500.0),
            ear: EAR.map(Filter::new),
            lift: list.lift - 1.0,
            before: list.before,
            after: list.after,
            lean: 0.0,
        }
    }

    fn pass(&mut self, [left, right]: &mut Sides) {
        for (left, right) in
            left.as_chunks_mut::<MOMENT>().0.iter_mut().zip(right.as_chunks_mut::<MOMENT>().0)
        {
            let mut power = 0.0;
            for (left, right) in left.iter_mut().zip(&mut *right) {
                for (side, sample) in [left, right].into_iter().enumerate() {
                    let x = self.low.pass(side, *sample);
                    *sample = self.before * (x + self.lift * self.high.pass(side, x));
                    let heard = self.ear[0].pass(side, *sample);
                    power += self.ear[1].pass(side, heard).powi(2);
                }
            }
            let level = -0.691 + 10.0 * (power / MOMENT as f32 + 1e-12).log10();
            // Slowly: 60 ms down, half a second back.
            let want = ((-21.0 - level) * (1.0 - 1.0 / 1.7)).min(0.0);
            let last = self.lean;
            self.lean = want + (last - want) * (-1.0 / if want < last { 60.0f32 } else { 500.0 }).exp();
            let [from, to] = [last, self.lean].map(|lean| self.after * 10f32.powf(lean / 20.0));
            let climb = (to - from) / MOMENT as f32;
            for (at, (left, right)) in left.iter_mut().zip(right).enumerate() {
                let loud = from + climb * at as f32;
                *left = soft(*left * loud);
                *right = soft(*right * loud);
            }
        }
    }
}

/// Straight up to two thirds, then round.
fn soft(x: f32) -> f32 {
    const KNEE: f32 = TOP * 0.66;
    if x.abs() <= KNEE {
        x
    } else {
        (KNEE + (TOP - KNEE) * ((x.abs() - KNEE) / (TOP - KNEE)).tanh()).copysign(x)
    }
}
