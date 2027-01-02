//! Hive: one field of hexagons around the planet and its ore. What is learnt lights its neighbour.

use super::{Ground, Layout, NODES, Spot};

/// In halves of a cell to the right, and in rows from the middle. In the order of the skills.
const CELLS: [[i32; 2]; 20] = [
    // Rank
    [-2, 1],
    [-4, 1],
    // Energy
    [-2, -1],
    [-3, -2],
    [-4, -1],
    // Ore
    [0, -1],
    [-1, -2],
    [1, -2],
    // Towers
    [2, -1],
    [3, -2],
    [4, -1],
    // Ways
    [3, 0],
    [5, 0],
    [4, 1],
    // Care
    [2, 1],
    [3, 2],
    [1, 2],
    // Trade
    [0, 1],
    [-1, 2],
    [-3, 2],
];
/// Still free: a chain of two fits in.
const FREE: [[i32; 2]; 2] = [[-3, 0], [-5, 0]];

pub(super) fn layout([left, top, width, height]: [i32; 4]) -> Layout {
    // Six side by side, five rows.
    let radius = ((f64::from(width - 6) / 6.0 / 1.732) as i32).min((height - 4) / 8).min(29);
    let [x, y] = [left + width / 2, top + height / 2];
    let half = (f64::from(radius) * 0.866).round() as i32;
    let at = |[right, down]: [i32; 2]| [x + right * half, y + down * radius * 3 / 2];
    let spot = |id: usize| {
        debug_assert!(id < NODES.len());
        let [x, y] = at(CELLS[id]);
        let place = [x - half, y - radius * 3 / 4, 2 * half, radius * 3 / 2];
        Spot { at: [x, y], radius: radius - 1, label: None, place }
    };
    let planet = at([-1, 0]);
    Layout {
        spots: std::array::from_fn(spot),
        planet,
        ground: Ground { at: planet, radius: half - 4 },
        cells: FREE.map(at).into_iter().chain([at([1, 0])]).collect(),
        words: Vec::new(),
    }
}
