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
    let out =
        if far < APART { far * FRONT / APART } else { FRONT + (far - APART) * (PI - FRONT) / (PI - APART) };
    out * angle.signum()
}

/// `turn`: the angle of the chain that is in front.
pub(super) fn layout([left, top, width, height]: [i32; 4], turn: f64) -> Layout {
    let x = left + width / 2;
    // On a low screen the chain in front stands between the ore and the head, and those at the back are only spots.
    let low = height < 220;
    let (top, height) = if low { (top - 22, height + 22) } else { (top, height) };
    let tall = f64::from(height);
    let wide = f64::from(width / 2 - 15);
    let high = ((tall - 32.0) * if low { 0.62 } else { 0.515 }).min(wide * 1.35);
    let wide = wide.min(high * 1.5);
    // Down there the others have less room.
    let deep = (tall - 32.0 - high).min(high);
    let rest = ((tall - 32.0 - high - deep) / 2.0).max(0.0);
    let y = top + 17 + (high + rest) as i32;
    let planet = (high * 0.2).clamp(13.0, 40.0);
    let radius = ((high - planet - 11.0) / 5.0).clamp(11.0, 17.0) as i32;
    let first = planet + f64::from(radius) + if low { 4.0 } else { 7.0 };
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
        let round = if high > wide {
            1.0 - (1.0 - wide / high) * sin.abs()
        } else {
            1.0 + (wide / high - 1.0) * sin.abs()
        };
        let out = if cos < 0.0 { out * (1.0 + (deep / high - 1.0) * -cos) } else { out };
        let at = [
            x + (sin * out * round + cos * beside).round() as i32,
            y - (cos * out - sin * beside).round() as i32,
        ];
        let small =
            if low && even.abs() > 1.6 * APART { 7 } else { radius.min(if high > 170.0 { 14 } else { 12 }) };
        let radius = small + (f64::from(radius - small) * near).round() as i32;
        let wide = text::width(node.name(), false);
        let before = low && node.tier == 2;
        let beside = if before { at[0] - radius - 7 - wide } else { at[0] + radius + 5 };
        let label = (near > 0.9).then(|| Label { x: beside, y: at[1] - LETTERS / 2, room: i32::MAX });
        let reach = radius + 4;
        let name = if label.is_some() && !before { wide + 6 } else { 0 };
        Spot { at, radius, label, place: [at[0] - reach, at[1] - reach, 2 * reach + name, 2 * reach] }
    };
    Layout {
        spots: std::array::from_fn(spot),
        planet: [x, y],
        ground: Ground { at: [x, y], radius: planet as i32 },
        cells: Vec::new(),
        words: Vec::new(),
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
    for i in 0..420 {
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

/// The same, calmer: far from the planet no star ever moves. `glow`: how much of a trail each has, from 0 to 1, and its
/// sign says where the sky goes. `soft`: those near the planet go a quarter of the way, else none moves at all.
pub(super) fn calm(
    picture: &mut Picture,
    [x, y]: [i32; 2],
    (edge, soft): (f64, bool),
    (turn, glow): (f64, f64),
    seconds: f64,
) {
    picture.clear(Tone::Night);
    let mut seed = 7_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(seed >> 12) / f64::from(1 << 20)
    };
    let far = f64::from(picture.width.max(picture.height) as i32);
    for i in 0..510 {
        let (angle, out) = (next() * TAU, next().sqrt() * if i < 420 { far } else { edge });
        let near = (1.0 - out / edge).max(0.0);
        let angle = if soft { angle - turn * near * 0.25 } else { angle };
        let bright = i % 7 == 0;
        let blinks = ((seconds * 2.0) as usize + i).is_multiple_of(5);
        let long =
            glow.abs() * if soft { 16.0 * near.sqrt() } else { 11.0 * (1.0 - out / (edge * 2.0)).max(0.0) };
        // One that stands still grows to both sides.
        let first = if soft { 0 } else { -(long as i32) / 2 };
        for step in (first..=first + long as i32).rev() {
            let (sin, cos) = (angle + glow.signum() * f64::from(step) / out.max(1.0)).sin_cos();
            let light = if soft { step < 3 } else { step.abs() < 2 };
            let tone = if bright && !blinks && light { Tone::Glacier } else { Tone::Shade };
            picture.set(x + (sin * out) as i32, y - (cos * out) as i32, tone);
        }
    }
}
