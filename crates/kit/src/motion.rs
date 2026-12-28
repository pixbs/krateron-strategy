//! How things move: whole pixels as plain functions of time. The numbers are those of
//! `docs/interface.md`, "Motion". Times are milliseconds, a picture is one of 12 a second.

use crate::Picture;
use crate::column::Place;

/// The light in the next letter begins to climb so much later.
pub const CLIMB_NEXT: f64 = 80.0;

fn part(ms: f64, long: f64) -> f64 {
    (ms / long).clamp(0.0, 1.0)
}

/// Halves go up, as in the model.
fn whole(pixels: f64) -> i32 {
    (pixels + 0.5).floor() as i32
}

/// A figure or a letter comes: how much of `way` it has behind it.
pub fn rise(ms: f64, way: i32) -> i32 {
    whole(f64::from(way) * (1.0 - (1.0 - part(ms, 160.0)).powi(3)))
}

/// It goes: how much of `way` it still has before it.
pub fn sink(ms: f64, way: i32) -> i32 {
    whole(f64::from(way) * (1.0 - part(ms, 120.0).powi(2)))
}

/// Tapped but too dear: pixels to the side.
pub fn shake(ms: f64) -> i32 {
    const ASIDE: [i32; 6] = [2, -2, 2, -2, 1, -1];
    if ms < 0.0 { 0 } else { ASIDE.get((ms / 40.0) as usize).copied().unwrap_or(0) }
}

/// How long a key swings back that was let go.
pub const SWING: f64 = 450.0;

/// How far it is still pressed: 1, then less, and a little too far.
pub fn swing(ms: f64) -> f64 {
    let t = ms / 1000.0;
    if ms >= SWING { 0.0 } else { (-6.5 * t).exp() * (14.7 * t).cos() }
}

/// Pixels a star that asks for a tap is larger or smaller.
pub fn beat(ms: f64) -> f64 {
    if ms.is_finite() { (ms / 200.0).sin() * 1.4 } else { 0.0 }
}

/// How long a key flaps over whose meaning changes.
pub const FLAP: f64 = 160.0;
/// The next key begins to flap so much later.
pub const FLAP_NEXT: f64 = 35.0;

/// A key flaps over: `draw` draws it in this place, and `ms` later as much of its height is there. Before 0 it is
/// not there, from [`FLAP`] on it is as `draw` has it.
pub fn flap(picture: &mut Picture, place: Place, ms: f64, draw: impl FnOnce(&mut Picture)) {
    if ms < 0.0 {
        return;
    }
    if ms >= FLAP {
        return draw(picture);
    }
    let [x, y, width, height] = place;
    let take = |picture: &Picture| -> Vec<_> {
        (0..width * height).map(|i| picture.at(x + i % width, y + i / width)).collect()
    };
    let behind = take(picture);
    draw(picture);
    let key = take(picture);
    let t = part(ms, FLAP);
    let open = (t * t * (3.0 - 2.0 * t)).max(0.12);
    let middle = f64::from(height) / 2.0;
    for row in 0..height {
        let from = ((f64::from(row) + 0.5 - middle) / open + middle).floor() as i32;
        let tones = if (0..height).contains(&from) {
            &key[(from * width) as usize..]
        } else {
            &behind[(row * width) as usize..]
        };
        for (column, tone) in (0..width).zip(tones) {
            if let Some(tone) = tone {
                picture.set(x + column, y + row, *tone);
            }
        }
    }
}

/// What the keys of a screen mean, and since when. `T` says what a key does.
#[derive(Debug)]
pub struct Flaps<T>(Vec<(T, f64)>);

impl<T> Default for Flaps<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T: PartialEq> Flaps<T> {
    /// What the keys mean at `now`, each at its own number: before each picture. `still`: less motion, all at once.
    pub fn turn(&mut self, now: f64, still: bool, keys: impl IntoIterator<Item = T>) {
        let mut begins = now;
        let mut old = std::mem::take(&mut self.0).into_iter();
        for key in keys {
            let before = old.next().filter(|(known, _)| *known == key);
            let since = match before {
                Some((_, since)) if !still => since,
                _ if still => f64::NEG_INFINITY,
                _ => {
                    begins += FLAP_NEXT;
                    begins - FLAP_NEXT
                }
            };
            self.0.push((key, since));
        }
    }

    /// The `ms` of [`flap`] for a key.
    pub fn ms(&self, key: usize, now: f64) -> f64 {
        self.0.get(key).map_or(f64::INFINITY, |(_, since)| now - since)
    }

    /// Whether one still flaps, so that another picture is wanted.
    pub fn moves(&self, now: f64) -> bool {
        self.0.iter().any(|(_, since)| now - since < FLAP)
    }
}

/// Light climbs from the lower edge to `height`.
pub fn climb(ms: f64, height: i32) -> i32 {
    whole(f64::from(height) * part(ms, 400.0))
}

/// Pixels a sign hops at most.
pub const HOP: i32 = 2;

/// Pixels upwards in a picture. `id` keeps signs from hopping all at once.
pub fn hop(picture: u32, id: u32) -> i32 {
    const UP: [i32; 5] = [0, 1, HOP, HOP, 1];
    UP.get(((picture % 12 + id % 12 * 5) % 12) as usize).copied().unwrap_or(0)
}

/// Whether a sign that flickers is there in a picture.
pub fn flicker(picture: u32) -> bool {
    !matches!(picture % 12, 3 | 5)
}

/// Where something that goes a third of the way in each picture is in the next one, 60 a second.
pub fn follow(now: f64, wanted: f64) -> f64 {
    if (wanted - now).abs() < 1.0 { wanted } else { now + (wanted - now) * 0.33 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tone;

    #[test]
    fn everything_ends_where_it_belongs() {
        assert_eq!([rise(-1.0, 80), rise(160.0, 80), rise(900.0, 80)], [0, 80, 80]);
        assert_eq!([sink(-1.0, 80), sink(120.0, 80)], [80, 0]);
        assert_eq!([shake(-1.0), shake(0.0), shake(239.0), shake(240.0)], [0, 2, -1, 0]);
        assert_eq!([swing(0.0), swing(SWING), beat(0.0)], [1.0, 0.0, 0.0]);
        assert_eq!([climb(-1.0, 80), climb(400.0, 80)], [0, 80]);
        let there = (0..15).fold(40.0, |now, _| follow(now, 114.0));
        assert_eq!(there, 114.0);
    }

    #[test]
    fn a_key_flaps_over_from_its_middle() {
        let flapped = |ms| {
            let mut picture = Picture::new(12, 22, Tone::Glacier);
            flap(&mut picture, [0, 0, 12, 22], ms, |picture| picture.fill(0, 0, 12, 22, Tone::Snow));
            picture.tones.iter().filter(|tone| **tone == Tone::Snow).count()
        };
        assert_eq!([flapped(-1.0), flapped(80.0), flapped(FLAP)], [0, 12 * 11, 12 * 22]);
    }

    #[test]
    fn only_a_key_with_a_new_meaning_flaps() {
        let mut flaps = Flaps::default();
        flaps.turn(0.0, false, ["end", "rank 1", "base"]);
        flaps.turn(1000.0, false, ["end", "tower", "drill"]);
        let ms = |flaps: &Flaps<_>| [0, 1, 2].map(|key| flaps.ms(key, 1100.0));
        assert_eq!(ms(&flaps), [1100.0, 100.0, 65.0]);
        assert!(flaps.moves(1100.0) && !flaps.moves(1195.0));
        flaps.turn(1100.0, true, ["end", "rank 1", "base"]);
        assert!(!flaps.moves(1100.0));
    }
}
