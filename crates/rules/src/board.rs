//! Which tile touches which: an icosahedron, each face cut into n² triangles, a tile on every corner.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::TileId;

/// The order of faces and corners fixes the ids and the order of neighbours, and with it the draws.
const FACES: [[usize; 3]; 20] = [
    [0, 11, 5],
    [0, 5, 1],
    [0, 1, 7],
    [0, 7, 10],
    [0, 10, 11],
    [1, 5, 9],
    [5, 11, 4],
    [11, 10, 2],
    [10, 7, 6],
    [7, 1, 8],
    [3, 9, 4],
    [3, 4, 2],
    [3, 2, 6],
    [3, 6, 8],
    [3, 8, 9],
    [4, 9, 5],
    [2, 4, 11],
    [6, 2, 10],
    [8, 6, 7],
    [9, 8, 1],
];

pub(crate) const SIZES: std::ops::RangeInclusive<usize> = 2..=12;

/// The tiles around a tile, on a planet of size 2 to 12, in the order the draws count on.
pub fn neighbours(n: usize, at: TileId) -> &'static [TileId] {
    static BOARDS: [OnceLock<Vec<Vec<TileId>>>; 13] = [const { OnceLock::new() }; 13];
    &BOARDS[n].get_or_init(|| build(n))[at]
}

fn build(n: usize) -> Vec<Vec<TileId>> {
    let mut ids = HashMap::new();
    let mut around: Vec<Vec<TileId>> = vec![Vec::new(); 10 * n * n + 2];
    for [a, b, c] in FACES {
        // A corner is known by its weights, so faces that share an edge share its tiles.
        let mut id = |i: usize, j: usize| {
            let mut key = [(a, n - i - j), (b, i), (c, j)];
            key.iter_mut().filter(|part| part.1 == 0).for_each(|part| part.0 = 0);
            key.sort_unstable();
            let next = ids.len();
            *ids.entry(key).or_insert(next)
        };
        let grid: Vec<Vec<TileId>> = (0..=n).map(|i| (0..=n - i).map(|j| id(i, j)).collect()).collect();
        for i in 0..n {
            for j in 0..n - i {
                touch(&mut around, [grid[i][j], grid[i + 1][j], grid[i][j + 1]]);
                if j + 1 < n - i {
                    touch(&mut around, [grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]]);
                }
            }
        }
    }
    around
}

fn touch(around: &mut [Vec<TileId>], triangle: [TileId; 3]) {
    for k in 0..3 {
        for other in [triangle[(k + 1) % 3], triangle[(k + 2) % 3]] {
            let list = &mut around[triangle[k]];
            if !list.contains(&other) {
                list.push(other);
            }
        }
    }
}
