//! Sky: the chains are constellations around the planet. The one in front has names, a finger turns it there.

use std::f64::consts::{PI, TAU};

use kit::{Picture, Tone, text};

use super::{CHAINS, Ground, LETTERS, Label, Layout, NODES, Spot};

/// From one chain to the next, if all had the same room.
pub(super) const APART: f64 = TAU / CHAINS.len() as f64;
/// The one in front has more room, for its names.
const FRONT: f64 = 75.0 / 180.0 * PI;
/// So far a star stands beside the line of its constellation, from the first one out.
const ASIDE: [f64; 4] = [-4.0, 5.0, -3.0, 4.0];

/// From even room to that around the front, which is 0.
fn bent(angle: f64) -> f64 {
    let angle = (angle + PI).rem_euclid(TAU) - PI;
    let far = angle.abs();
    let out = if far < APART { far * FRONT / APART } else { FRONT + (far - APART) * (PI - FRONT) / (PI - APART) };
    out * angle.signum()
}

/// `turn`: the angle of the chain that is in front.
pub(super) fn layout([left, top, width, height]: [i32; 4], turn: f64) -> Layout {
    let x = left + width / 2;
    let tall = f64::from(height);
    let y = top + (tall * 0.54) as i32;
    let high = f64::from(y - top - 16);
    let wide = (f64::from(width / 2 - 15)).min(high * 1.5);
    let high = high.min(wide * 1.35);
    // Down there the others have to fit in too.
    let y = y.min(top + height - 14 - high as i32);
    let planet = (high * 0.2).clamp(13.0, 27.0);
    let radius = ((high - planet - 11.0) / 5.0).clamp(11.0, 17.0) as i32;
    let first = planet + f64::from(radius) + 7.0;
    let spot = |id: usize| {
        let node = &NODES[id];
        let angle = node.chain as f64 * APART - turn;
        let even = (angle + PI).rem_euclid(TAU) - PI;
        // 1 in front, 0 for the next one.
        let near = (1.0 - even.abs() / (APART * 0.5)).clamp(0.0, 1.0);
        let long = CHAINS[node.chain].max(3) as f64 - 1.0;
        let out = first + (high - first) * node.tier as f64 / long;
        let (sin, cos) = bent(angle).sin_cos();
        let beside = ASIDE[node.tier] * if near > 0.0 { 1.0 } else { 0.6 };
        let round = if high > wide { 1.0 - (1.0 - wide / high) * sin.abs() } else { 1.0 + (wide / high - 1.0) * sin.abs() };
        let at = [
            x + (sin * out * round + cos * beside).round() as i32,
            y - (cos * out - sin * beside).round() as i32,
        ];
        let small = radius.min(12);
        let radius = small + (f64::from(radius - small) * near).round() as i32;
        let label = (near > 0.9).then(|| Label { x: at[0] + radius + 5, y: at[1] - LETTERS / 2, room: i32::MAX });
        let reach = radius + 4;
        let name = label.as_ref().map_or(0, |_| text::width(node.name(), false) + 6);
        Spot { at, radius, label, place: [at[0] - reach, at[1] - reach, 2 * reach + name, 2 * reach] }
    };
    Layout {
        spots: std::array::from_fn(spot),
        planet: [x, y],
        ground: Ground { at: [x, y], radius: planet as i32 },
        cells: Vec::new(),
    }
}

/// The angle of a place around the planet, 0 above it.
pub(super) fn angle([x, y]: [i32; 2], [u, v]: [i32; 2]) -> f64 {
    f64::from(u - x).atan2(f64::from(y - v))
}

/// The stars go round with the sky. `rush`: how fast, they leave trails then.
pub(super) fn stars(picture: &mut Picture, [x, y]: [i32; 2], turn: f64, rush: f64, seconds: f64) {
    picture.clear(Tone::Night);
    let mut seed = 7_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(seed >> 12) / f64::from(1 << 20)
    };
    let far = f64::from(picture.width.max(picture.height) as i32);
    for i in 0..260 {
        let (angle, out) = (next() * TAU - turn, next().sqrt() * far);
        let bright = i % 7 == 0;
        let blinks = ((seconds * 2.0) as usize + i).is_multiple_of(5);
        let trail = (rush.abs() * out).min(26.0) as i32;
        for step in (0..=trail).rev() {
            let (sin, cos) = (angle + rush.signum() * f64::from(step) / out.max(1.0)).sin_cos();
            let tone = if bright && !blinks && step < 3 { Tone::Glacier } else { Tone::Shade };
            picture.set(x + (sin * out) as i32, y - (cos * out) as i32, tone);
        }
    }
}
