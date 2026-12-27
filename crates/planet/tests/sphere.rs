//! The tiles of a planet beside those of the rules, and shapes that lie on them.

use std::collections::BTreeSet;

use planet::build::sphere::{area, sphere, split};

#[test]
fn ids_are_those_of_the_rules() {
    for n in 2..=6 {
        for tile in sphere(n) {
            let ours: BTreeSet<usize> = tile.beside.iter().copied().collect();
            let theirs = rules::neighbours(n, tile.id).iter().copied().collect();
            assert_eq!(ours, theirs, "size {n}, tile {}", tile.id);
        }
    }
}

#[test]
fn a_shape_over_a_corner_is_cut_without_loss() {
    let tiles = sphere(3);
    let corner = tiles[40].corners[0];
    let ground = tiles[40].ground;
    let [x, y] = ground.flatten(corner);
    let square = [[-2., -2.], [2., -2.], [2., 2.], [-2., 2.]].map(|[i, j]| ground.lift([x + i, y + j]));
    let pieces = split(&tiles, &square, None);
    assert_eq!(pieces.len(), 3);
    let sum: f64 = pieces.iter().map(|(_, outline)| area(outline)).sum();
    assert!((sum - 16.).abs() < 0.5, "{sum}");
}
