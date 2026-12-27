//! The large drawings of units, and the ticks between white tiles.

#[allow(dead_code)]
mod load;

use planet::build::mesh::Maker;
use planet::build::ticks::ticks;
use planet::build::units::units;
use planet::build::world::{Kind, Pose, Unit, World};
use planet::{Colour, Drawing};

fn open(n: usize) -> World {
    let file = format!("{}/tests/scenes/{n}.state", env!("CARGO_MANIFEST_DIR"));
    load::state(&std::fs::read_to_string(file).unwrap())
}

/// The large drawing.
fn large(world: &mut World, rank: u8, pose: Pose) -> &'static Drawing {
    world.sites.iter_mut().for_each(|site| site.unit = None);
    world.sites[0].unit = Some(Unit { rank, pose });
    let mut maker = Maker::default();
    units(world, &mut maker);
    maker.mesh.stamps[0].sizes[0]
}

/// Its pixels of light, right of and above the feet.
fn light(drawing: &Drawing) -> Vec<[i32; 2]> {
    let lit = drawing.pixels.iter().enumerate().filter(|(_, pixel)| **pixel == Some(Colour::Owner));
    let [x, y] = drawing.from;
    lit.map(|(i, _)| [x + (i % drawing.width) as i32, y - (i / drawing.width) as i32]).collect()
}

#[test]
fn the_rock_keeps_its_place_while_the_needles_walk() {
    let mut world = open(3);
    for rank in 1..=3 {
        let stands = light(large(&mut world, rank, Pose::Ready(0)));
        for picture in 0..6 {
            let rise = i32::from(picture % 3 == 1);
            let raised: Vec<_> = stands.iter().map(|[x, y]| [*x, y + rise]).collect();
            let walks = light(large(&mut world, rank, Pose::Walking(picture)));
            assert_eq!(walks, raised, "rank {rank}, picture {picture}");
        }
    }
}

#[test]
fn ticks_stand_where_three_white_tiles_meet() {
    let mut world = open(3);
    let count = |world: &World| {
        let mut maker = Maker::default();
        ticks(world, &mut maker);
        maker.mesh.lines.len()
    };
    for site in &mut world.sites {
        (site.kind, site.side) = (Kind::Empty, 0);
    }
    let corners: usize = world.tiles.iter().map(|tile| tile.beside.len()).sum::<usize>() / 3;
    assert_eq!(count(&world), 3 * corners);
    for kind in [Kind::Sea, Kind::Spires] {
        world.sites[0].kind = kind;
        assert_eq!(count(&world), 3 * (corners - world.tiles[0].beside.len()), "{kind:?}");
    }
}
