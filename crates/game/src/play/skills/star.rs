//! What is seen when a skill is learnt: a star falls onto the planet, and a small ring of light goes out.

use kit::{Picture, Tone, shape};

/// Milliseconds the star falls.
pub(super) const FALLS: f64 = 520.0;

/// The star on its way down, and its flash. `ms`: since it hit.
pub(super) fn draw(picture: &mut Picture, [x, y]: [i32; 2], ms: f64) {
    if ms >= 0.0 {
        let left = 1.0 - ms / 260.0;
        if left > 0.0 {
            shape::star(picture, [x, y], 26.0 * left, false, Tone::Snow);
        }
        return;
    }
    // From the upper right, where the sun stands.
    let [right, down] = [x, y].map(f64::from);
    let from = [right + 0.55 * (down + 20.0), -20.0];
    let at = |ms: f64| {
        let part = ((ms + FALLS) / FALLS).max(0.0).powf(1.6);
        [from[0] + (right - from[0]) * part, from[1] + (down - from[1]) * part].map(|at| at.round() as i32)
    };
    for step in (0..150).rev() {
        let [u, v] = at(ms - f64::from(step));
        let (wide, tone) = match step {
            0..30 => (3, Tone::Snow),
            30..80 => (2, Tone::Glacier),
            _ => (1, Tone::Shade),
        };
        picture.fill(u - wide / 2, v - wide / 2, wide, wide, tone);
    }
    shape::star(picture, at(ms), 11.0, false, Tone::Snow);
}

/// So far the light of the hit runs: never over the whole screen.
const REACH: f64 = 60.0;

/// The light of the hit runs over the sky.
pub(super) fn draw_ring(picture: &mut Picture, [x, y]: [i32; 2], ms: f64) {
    for (late, tone) in [(0.0, Tone::Snow), (90.0, Tone::Glacier), (180.0, Tone::Shade)] {
        let far = 10.0 + (ms - late) * 0.25;
        if ms < late || far > REACH {
            continue;
        }
        for step in 0..(far * 6.3) as i32 {
            let (sin, cos) = (f64::from(step) / far).sin_cos();
            picture.set(x + (sin * far).round() as i32, y - (cos * far).round() as i32, tone);
        }
    }
}

/// A hexagon of one line.
pub(super) fn ring(picture: &mut Picture, [x, y]: [i32; 2], radius: i32, tone: Tone) {
    let half = (f64::from(radius) * 0.866) as i32;
    let high = |aside: i32| radius - (f64::from(aside) * 0.5774) as i32;
    for aside in 0..half {
        for x in [x + aside, x - 1 - aside] {
            picture.set(x, y + high(aside) - 1, tone);
            picture.set(x, y - high(aside), tone);
        }
    }
    for x in [x + half, x - 1 - half] {
        picture.fill(x, y - high(half), 1, 2 * high(half), tone);
    }
}
