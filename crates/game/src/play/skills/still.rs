//! Four skies that stand still: a chart, trails, suns and meteors. What changes does so at its own place.

use std::f64::consts::TAU;

use kit::{Picture, Tone, text};

use super::{CHAINS, Ground, Label, Layout, NODES, Spot, chain};
use crate::trails::Trails;

/// What the chains are called.
const NAMES: [&str; CHAINS.len()] = ["Rank", "Energy", "Ore", "Towers", "Ways", "Care", "Trade"];

fn spot(at: [i32; 2], radius: i32) -> Spot {
    let reach = radius + 2;
    Spot { at, radius, label: None, place: [at[0] - reach, at[1] - reach, 2 * reach, 2 * reach] }
}

/// The stars of each constellation, from -1 to 1 in its part of the sky.
const FIGURES: [&[[f64; 2]]; CHAINS.len()] = [
    &[[-0.4, 0.7], [0.4, -0.7]],
    &[[-0.8, 0.8], [0.0, -1.0], [0.8, 0.5]],
    &[[-0.8, -0.8], [0.0, 1.0], [0.8, -0.5]],
    &[[-0.8, 1.0], [0.1, 0.4], [0.7, -1.0]],
    &[[-0.9, 0.0], [0.0, -0.8], [0.8, 0.9]],
    &[[-0.7, -1.0], [0.1, -0.2], [0.8, 1.0]],
    &[[-0.8, 0.6], [0.1, 1.0], [0.6, -0.9]],
];
/// The part of the sky each chain has. The planet has the one that is left.
const PARTS: [i32; CHAINS.len()] = [0, 1, 2, 4, 5, 6, 7];
const PLANET: i32 = 3;

/// Every chain is a figure of its own with its name, and the planet is among them.
pub(super) fn chart([left, top, width, height]: [i32; 4], hand: usize) -> Layout {
    let columns = if width * 10 > height * 13 { 4 } else { 2 };
    let (wide, high) = ((width - 8) / columns, height / (8 / columns));
    let radius = ((high - 14) / 4).min(wide / 7).clamp(9, 14);
    let middle = |part: i32| {
        let [column, row] = [part % columns, part / columns];
        [left + 4 + column * wide + wide / 2, top + row * high + (high - 12) / 2]
    };
    let spots = std::array::from_fn(|id| {
        let node = &NODES[id];
        let ([x, y], [u, v]) = (middle(PARTS[node.chain]), FIGURES[node.chain][node.tier]);
        let [far, tall] = [wide / 2 - radius, (high - 12) / 2 - radius - 4].map(f64::from);
        spot([x + (u * far) as i32, y + (v * tall) as i32], radius)
    });
    let words = (0..CHAINS.len()).map(|at| {
        let [x, y] = middle(PARTS[at]);
        (NAMES[at], [x - text::width(NAMES[at], false) / 2, y + (high - 12) / 2 + 2], at == hand)
    });
    let planet = middle(PLANET);
    Layout {
        spots,
        planet,
        ground: Ground { at: planet, radius: (high / 2 - 13).min(wide / 2 - 8).clamp(13, 30) },
        cells: Vec::new(),
        words: words.collect(),
    }
}

/// Every chain is the trail of a star around the planet, one outside the other. Light runs along it from below.
pub(super) fn trails([left, top, width, height]: [i32; 4]) -> Layout {
    let (x, y) = (left + 4, top + height / 2);
    let radius = ((width - 50) / 15).min((height - 8) / 7).clamp(10, 15);
    let planet = (height / 4).clamp(24, 40);
    // A clear gap between the air of the planet and the first trail.
    let first = planet + radius + 20;
    let apart = f64::from(width - 4 - radius - 13 - first) / (CHAINS.len() as f64 - 1.0);
    let spots = std::array::from_fn(|id| {
        let node = &NODES[id];
        let far = f64::from(first) + apart * node.chain as f64;
        // Three rows that open like a fan, each in the same zigzag: one trail a step up, the next a step down.
        let zigzag = f64::from(radius) * 0.7;
        let [near, wide] = [f64::from(first) * 0.62, f64::from(height / 2 - radius - 4) - zigzag];
        let part = node.chain as f64 / (CHAINS.len() as f64 - 1.0);
        let row = near.min(wide) + (wide - near.min(wide)) * part;
        let up = row * (node.tier as f64 - 1.0) + if node.chain % 2 == 0 { -zigzag } else { zigzag };
        spot([x + (far * far - up * up).sqrt().round() as i32, y - up.round() as i32], radius)
    });
    let far = (0..CHAINS.len()).map(|at| [(f64::from(first) + apart * at as f64).round() as i32, 0]);
    Layout {
        spots,
        planet: [x + planet / 2, y],
        ground: Ground { at: [x, y], radius: planet },
        cells: far.collect(),
        words: Vec::new(),
    }
}

/// The sky behind them: the trails of all other stars, as on a picture that was exposed all night.
pub(super) fn night(picture: &mut Picture, [x, y]: [i32; 2], radius: i32) {
    picture.clear(Tone::Night);
    Trails {
        middle: [x, y].map(f64::from),
        radius: f64::from(radius) + 12.0,
        many: 170,
        tones: [Tone::Shade; 3],
        long: [0.02, 0.1],
        ..Trails::default()
    }
    .draw(picture);
}

/// An arc around the planet, from below up to the top, between two heights under and over its middle.
pub(super) fn arc(
    picture: &mut Picture,
    [x, y]: [i32; 2],
    far: i32,
    [low, high]: [i32; 2],
    tone: impl Fn(i32) -> Option<(i32, Tone)>,
) {
    let angle = |down: i32| (f64::from(down) / f64::from(far)).clamp(-1.0, 1.0).asin();
    let (from, to) = (angle(low), angle(high));
    let long = ((from - to) * f64::from(far)).max(0.0) as i32;
    for step in 0..long {
        let (sin, cos) = (from - f64::from(step) / f64::from(far)).sin_cos();
        if let Some((wide, tone)) = tone(step) {
            let at = [x + (cos * f64::from(far)).round() as i32, y + (sin * f64::from(far)).round() as i32];
            picture.fill(at[0], at[1], wide, wide, tone);
        }
    }
}

/// Every chain is a sun. The one in hand is near, with its skills around it, the others are far away at both sides.
pub(super) fn suns([left, top, width, height]: [i32; 4], hand: usize) -> Layout {
    let side = 48.min(width / 5);
    let [x, y] = [left + width / 2, top + height / 2 - 4];
    let [across, down] = [f64::from((width - 2 * side).min(230)) / 172.0, f64::from(height.min(300)) / 250.0];
    let radius = (height / 12).clamp(12, 18);
    let places: Vec<usize> = (0..CHAINS.len()).filter(|at| *at != hand).collect();
    let small = |at: usize| {
        let place = places.iter().position(|one| *one == at).unwrap_or(0) as i32;
        let row = height / 3;
        let far = if place < 3 { left + side / 2 } else { left + width - side / 2 };
        [far, top + row * (place % 3) + row / 2 - 6]
    };
    // Farther out from skill to skill.
    const NEAR: [[f64; 2]; 3] = [[42.0, 38.0], [-44.0, 52.0], [14.0, -80.0]];
    const FAR: [[i32; 2]; 3] = [[11, 6], [-13, 3], [3, -13]];
    let spots = std::array::from_fn(|id| {
        let node = &NODES[id];
        if node.chain != hand {
            let [x, y] = small(node.chain);
            let [u, v] = FAR[node.tier];
            let place = [x - side / 2, y - height / 6 + 4, side, height / 3 - 2];
            return Spot { place, ..spot([x + u, y + v], 5) };
        }
        let [u, v] = NEAR[node.tier];
        let at = [x + (u * across) as i32, y + (v * down) as i32];
        let wide = text::width(node.name(), false);
        let label = Label { x: at[0] - wide / 2, y: at[1] + radius + 5, room: i32::MAX };
        Spot { label: Some(label), ..spot(at, radius) }
    });
    let words = places.iter().map(|at| {
        let ([x, y], wide) = (small(*at), text::width(NAMES[*at], false));
        (NAMES[*at], [(x - wide / 2).clamp(left + 3, left + width - 3 - wide), y + 17], false)
    });
    Layout {
        spots,
        planet: [x, y],
        ground: Ground { at: [x, y], radius: (height / 14).clamp(9, 17) },
        cells: (0..CHAINS.len()).map(|at| if at == hand { [x, y] } else { small(at) }).collect(),
        words: words.collect(),
    }
}

/// A point of the flat circle on which something goes around a sun.
pub(super) fn orbit(picture: &mut Picture, [x, y]: [i32; 2], [u, v]: [i32; 2], lit: bool) {
    const FLAT: f64 = 0.62;
    let [across, down] = [f64::from(u - x), f64::from(v - y) / FLAT];
    let far = across.hypot(down);
    let many = (far * TAU) as i32;
    for step in (0..many).filter(|step| lit || step % 4 == 0) {
        let (sin, cos) = (f64::from(step) / far).sin_cos();
        let at = [x + (cos * far).round() as i32, y + (sin * far * FLAT).round() as i32];
        picture.set(at[0], at[1], if lit { Tone::Glacier } else { Tone::Shade });
    }
}

/// What falls just now: the skill, how far it is, and how far those behind it have moved up.
pub(super) type Falls = Option<(usize, f64, f64)>;

/// Every chain falls onto the planet: what is learnt lies there, the next one hangs above it.
pub(super) fn meteors([left, top, width, height]: [i32; 4], learnt: &[usize], falls: Falls) -> Layout {
    let many = CHAINS.len() as i32;
    let each = (width - 22).min(330) / many;
    let radius = (each * 10 / 21).min((height - 30) / 10).clamp(10, 17);
    let small = radius.min(12);
    let round = (width * 8 / 5).max(300);
    let ground = top + height - 25;
    let heap = small * 3 / 2 + 1;
    let step = ((height - 40 - heap) / 4 + 4).clamp(2 * radius + 1, 70);
    let slant = (each / 5).min(step / 7);
    let foot = |at: usize| {
        let x = left + (width - each * many) / 2 + at as i32 * each + each / 2 - slant;
        let aside = f64::from(x - left - width / 2);
        let far = f64::from(round);
        [x, ground + (far - (far * far - aside * aside).sqrt()) as i32]
    };
    let lies = |at: usize, place: usize| {
        let [x, y] = foot(at);
        [x, y - small / 2 - place as i32 * heap]
    };
    // `place`: 0 for the next one. `many`: so many lie below it.
    let hangs = |at: usize, place: usize, many: usize| {
        let [x, y] = lies(at, many);
        let up = step / 2 + 6 + place as i32 * step;
        [x + slant * up / step, y - up]
    };
    let between = |[x, y]: [i32; 2], [u, v]: [i32; 2], part: f64| {
        [x + (f64::from(u - x) * part).round() as i32, y + (f64::from(v - y) * part).round() as i32]
    };
    let spots = std::array::from_fn(|id| {
        let node = &NODES[id];
        let (at, now) = (node.chain, learnt[node.chain]);
        let falling = falls.filter(|(other, ..)| NODES[*other].chain == at);
        let (place, radius) = match falling {
            Some((other, part, _)) if other == id => {
                let to = lies(at, node.tier);
                (between(hangs(at, 0, node.tier), to, part), if part < 1.0 { radius } else { small })
            }
            Some((other, _, part)) if id > other => {
                let [from, to] = [hangs(at, id - other, now - 1), hangs(at, id - other - 1, now)];
                (between(from, to, part), radius)
            }
            _ if node.tier < now => (lies(at, node.tier), small),
            _ => (hangs(at, node.tier - now, now), radius),
        };
        spot(place, radius)
    });
    Layout {
        spots,
        planet: [left + width / 2, ground],
        ground: Ground { at: [left + width / 2, ground + round], radius: round },
        cells: (0..CHAINS.len()).map(foot).collect(),
        words: Vec::new(),
    }
}

/// The tails of what hangs there, from skill to skill and away from the last one.
pub(super) fn tails(
    picture: &mut Picture,
    layout: &Layout,
    learnt: &[usize],
    bright: impl Fn(usize) -> bool,
) {
    for at in 0..CHAINS.len() {
        let hanging: Vec<usize> = chain(at).skip(learnt[at]).collect();
        for (i, id) in hanging.iter().enumerate() {
            let Spot { at: [x, y], radius, .. } = layout.spots[*id];
            let long = hanging.get(i + 1).map_or(54, |next| y - layout.spots[*next].at[1]);
            let light = if bright(*id) { [Tone::Snow, Tone::Glacier] } else { [Tone::Shade; 2] };
            for up in radius..long {
                let gone = f64::from(up - radius) / f64::from((long - radius).max(1));
                let wide = if i > 0 || gone > 0.6 { 1 } else { 2 };
                if gone > 0.75 && up % 3 > 0 {
                    continue;
                }
                let tone = if gone < 0.35 {
                    light[0]
                } else if gone < 0.75 {
                    light[1]
                } else {
                    Tone::Shade
                };
                for aside in if i == 0 { -1..2 } else { 0..1 } {
                    // Three streaks, those at the sides shorter.
                    if aside == 0 || gone < 0.4 {
                        picture.fill(x + up / 7 + aside * (radius / 2), y - up, wide, 1, tone);
                    }
                }
            }
        }
    }
}
