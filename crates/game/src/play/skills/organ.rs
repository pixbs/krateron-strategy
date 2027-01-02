//! Organ: each chain is a column on the planet that grows with what is learnt. The one in hand is wider and has names.

use kit::{Picture, Tone};

use super::{CHAINS, Ground, LETTERS, Label, Layout, NODES, Spot};

/// Half of a hexagon is so much narrower than it is high.
const NARROW: f64 = 0.866;

/// How far the ground lies below its highest place.
fn drop(radius: i32, aside: i32) -> i32 {
    let (radius, aside) = (f64::from(radius), f64::from(aside));
    (radius - (radius * radius - aside * aside).max(0.0).sqrt()) as i32
}

/// `wide`: for each chain how much of the room for names it has, 1 in all.
pub(super) fn layout([left, top, width, height]: [i32; 4], wide: &[f64; CHAINS.len()]) -> Layout {
    let many = CHAINS.len() as i32;
    let radius = ((width - 78) / many / 2).min((height - 40) / 7).clamp(11, 17);
    let each = 2 * (f64::from(radius) * NARROW) as i32 + 4;
    let width_all = (many * each + 84).min(width - 14);
    let room = width_all - many * each;
    let left = left + (width - width_all) / 2;
    let planet = (width * 5 / 4).max(260);
    let middle = left + width_all / 2;
    // Before a wide column lie all the others, and what they have of the room.
    let foot = |chain: usize| {
        let before: f64 = wide[..chain].iter().sum();
        let x = left + chain as i32 * each + each / 2 + (before * f64::from(room)).round() as i32;
        (x, drop(planet, x - middle))
    };
    let ground = top + height - 24;
    let step = ((height - 24 - 24 - 2 * radius) * 10 / 28).clamp(2 * radius + 3, 66);
    let spot = |id: usize| {
        let node = &NODES[id];
        let (x, low) = foot(node.chain);
        let y = ground + low - radius - 16 - node.tier as i32 * step;
        let has_names = wide[node.chain] > 0.9;
        let name = (wide[node.chain] * f64::from(room)) as i32;
        let label = has_names.then(|| Label { x: x + each / 2 + 2, y: y - LETTERS / 2, room: room - 4 });
        Spot { at: [x, y], radius, label, place: [x - each / 2, y - step / 2, each + name, step] }
    };
    let feet = (0..CHAINS.len()).map(|chain| {
        let (x, low) = foot(chain);
        [x, ground + low]
    });
    Layout {
        spots: std::array::from_fn(spot),
        planet: [middle, ground],
        ground: Ground { at: [middle, ground + planet], radius: planet },
        cells: feet.collect(),
        words: Vec::new(),
    }
}

/// A pillar of basalt from the ground up to `top`, where its cap is: two sides of it are seen.
pub(super) fn pillar(picture: &mut Picture, [x, foot]: [i32; 2], top: i32, radius: i32, lit: bool) {
    let half = (f64::from(radius) * NARROW) as i32;
    let (light, dark) = if lit { (Tone::Glacier, Tone::Shade) } else { (Tone::Shade, Tone::Night) };
    for aside in -half..half {
        // Its foot and its top are the lower edges of a hexagon.
        let far = if aside < 0 { -aside - 1 } else { aside };
        let edge = radius - (f64::from(far) * 0.5774) as i32;
        let tone = match aside {
            _ if far == half - 1 => {
                if lit {
                    Tone::Snow
                } else {
                    Tone::Shade
                }
            }
            _ if aside < 0 => light,
            _ => dark,
        };
        for y in top..foot - radius + edge {
            picture.set(x + aside, y, tone);
        }
    }
}
