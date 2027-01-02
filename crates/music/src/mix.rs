//! From the notes to the song: `finish` in `art/source/music/studio.py`.

use crate::instruments::{self, Sound};
use crate::list::{List, Stem};
use crate::room::{BLOCK, Room};
use crate::sound::{self, Filter, RATE};

/// The song begins before its first sample, so that what rings on at its end is heard there: six seconds, in whole blocks.
const LEAD: i64 = 4 * BLOCK as i64;
/// No sound is longer, the winds of Orbit have nine seconds. So nothing is made before it is heard.
const LONGEST: i64 = 10 * RATE as i64;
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

/// A song on its way, one part after the other: left and right in turn, a second and a half each, the last one shorter. So
/// it can sound before all of it is made.
pub struct Parts {
    list: List,
    sounds: Vec<Option<Sound>>,
    /// When each of them is played for the last time.
    last: Vec<i64>,
    room: Room,
    desk: Desk,
    /// Where the next part begins.
    from: i64,
}

impl Parts {
    pub(crate) fn new(list: List) -> Parts {
        let mut last = vec![0; list.kinds.len()];
        list.notes.iter().for_each(|note| last[note.kind] = note.at);
        let (sounds, desk) = (vec![None; list.kinds.len()], Desk::new(&list));
        Parts { list, sounds, last, room: Room::new(), desk, from: -LEAD }
    }

    /// The samples of one round, those of both sides counted.
    pub(crate) fn samples(&self) -> usize {
        2 * self.list.count
    }

    fn block(&mut self) -> Sides {
        let Parts { list, sounds, last, from, .. } = self;
        let (mut out, mut sent) = (quiet(), quiet());
        for note in &list.notes {
            // Once before the round begins, and once in it.
            for at in [note.at - list.count as i64 - *from, note.at - *from]
                .into_iter()
                .filter(|at| (-LONGEST..BLOCK as i64).contains(at))
            {
                let kind = &list.kinds[note.kind];
                let sound = sounds[note.kind].get_or_insert_with(|| instruments::play(kind));
                let (skip, at) = ((-at).max(0) as usize, at.max(0) as usize);
                let Stem { volume, room } = list.stems[kind.stem];
                for (tracks, volume) in [(&mut out, volume), (&mut sent, volume * room)] {
                    // What is not wide is the same on both sides.
                    for ((track, side), sound) in tracks.iter_mut().zip(note.sides).zip(sound.iter().cycle())
                    {
                        let loud = volume * side;
                        let sound = sound.get(skip..).unwrap_or_default();
                        track[at..].iter_mut().zip(sound).for_each(|(sample, sound)| *sample += loud * sound);
                    }
                }
            }
        }
        // What nobody plays any more leaves nothing behind: the winds of Orbit are long.
        for (sound, last) in
            sounds.iter_mut().zip(last).filter_map(|(sound, last)| Some((sound.as_mut()?, *last)))
        {
            if sound.iter().any(|side| last + (side.len() as i64) < *from) {
                sound.clear();
            }
        }
        self.room.answer(&sent, &mut out);
        self.desk.pass(&mut out);
        self.from += BLOCK as i64;
        out
    }
}

impl Iterator for Parts {
    type Item = Vec<i16>;

    fn next(&mut self) -> Option<Vec<i16>> {
        while self.from < 0 {
            self.block();
        }
        let left = self.list.count.checked_sub(self.from as usize).filter(|left| *left > 0)?;
        let [one, two] = self.block();
        // To the nearest whole number.
        let whole = |x: f32| (x * 32_767.0 + 0.5f32.copysign(x)) as i16;
        Some(one.into_iter().zip(two).take(left).flat_map(|(one, two)| [whole(one), whole(two)]).collect())
    }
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
            low: Filter::well_above(60.0, RATE),
            high: Filter::above(1_500.0, RATE),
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
                let x = self.low.pass([*left, *right]);
                let high = self.high.pass(x);
                let out = [0, 1].map(|side| self.before * (x[side] + self.lift * high[side]));
                [*left, *right] = out;
                let first = self.ear[0].pass(out);
                let heard = self.ear[1].pass(first);
                power += heard[0] * heard[0] + heard[1] * heard[1];
            }
            let level = -0.691
                + 10.0 / std::f32::consts::LN_10 * f64::from(power / MOMENT as f32 + 1e-12).ln() as f32;
            // Slowly: 60 ms down, half a second back.
            let want = ((-21.0 - level) * (1.0 - 1.0 / 1.7)).min(0.0);
            let last = self.lean;
            self.lean = want + (last - want) * (-1.0 / if want < last { 60.0f32 } else { 500.0 }).exp();
            let [from, to] = [last, self.lean].map(|lean| self.after * sound::power(10.0, lean / 20.0));
            let climb = (to - from) / MOMENT as f32;
            for (at, (left, right)) in left.iter_mut().zip(right).enumerate() {
                let loud = from + climb * at as f32;
                *left = soft(*left * loud);
                *right = soft(*right * loud);
            }
        }
    }
}

/// Straight up to two thirds, then round: a hyperbolic tangent.
fn soft(x: f32) -> f32 {
    const KNEE: f32 = TOP * 0.66;
    if x.abs() <= KNEE {
        return x;
    }
    let back = (-2.0 * (x.abs() - KNEE) / (TOP - KNEE)).exp();
    (KNEE + (TOP - KNEE) * (1.0 - back) / (1.0 + back)).copysign(x)
}
