//! The large drawings of units, squads, and the ticks between white tiles.

#[allow(dead_code)]
mod load;

use planet::build::mesh::Maker;
use planet::build::ticks::ticks;
use planet::build::units::units;
use planet::build::world::{Kind, Pose, Races, Stand, Unit, World};
use planet::{Colour, Drawing, Frame, Globe, View};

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

#[test]
fn the_figures_of_a_squad_keep_their_shape_while_the_planet_turns() {
    const FRAME: Frame = Frame { width: 260, height: 563, above: 0., below: 0., point: 2. };
    const STEPS: i32 = 56;
    let mut stands = vec![Stand { kind: Kind::Empty, side: 0, unit: None }; 162];
    let front = open(4).tiles.iter().max_by(|a, b| a.ground.up[2].total_cmp(&b.ground.up[2])).unwrap().id;
    stands[front] = Stand { kind: Kind::Empty, side: 1, unit: Some(Unit { rank: 1, pose: Pose::Ready(0) }) };
    let mut globe = Globe::of(4, stands, Races::default()).with_squads();
    // its pixels, counted from the middle of its tile, which lies far from the middle of the picture
    let mut shape = |step: i32| {
        let view = View { lon: f64::from(step) * 0.1 - 18.8, lat: -20., zoom: 1. };
        globe.paint(view, FRAME, 0., false, true);
        let [x, y] = globe.at(front, 0.).unwrap();
        let around = (-60..60).flat_map(|down| (-60..60).map(move |right| [right, down]));
        around.filter(|[right, down]| globe.body(x + right, y + down) == Some(front)).collect::<Vec<_>>()
    };
    let mut last = shape(0);
    assert!(last.len() > 200, "{} pixels", last.len());
    let mut changed = 0;
    for step in 1..=STEPS {
        let next = shape(step);
        // each of the three moves by a pixel now and then, but as a whole
        for columns in [-60..-7, -7..5, 5..60] {
            let man: Vec<_> = last.iter().filter(|[x, _]| columns.contains(x)).collect();
            let lost = |[a, b]: [i32; 2]| man.iter().filter(|[x, y]| !next.contains(&[x + a, y + b])).count();
            changed += [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]].map(lost).into_iter().min().unwrap();
        }
        last = next;
    }
    // 2.7 in a thousand; 6.3 if a figure does not move by whole pixels
    let share = changed as f64 / last.len() as f64 / f64::from(STEPS);
    assert!(share < 0.0045, "{share:.4} of the pixels change with each step");
}

#[test]
fn the_heads_of_a_squad_are_whole_on_every_camera() {
    const FRAME: Frame = Frame { width: 260, height: 563, above: 0., below: 0., point: 2. };
    let tiles = open(4).tiles;
    let front = tiles.iter().max_by(|a, b| a.ground.up[2].total_cmp(&b.ground.up[2])).unwrap().id;
    let mut globes = [Pose::Done, Pose::Out { done: true }].map(|pose| {
        let mut stands = vec![Stand { kind: Kind::Empty, side: 0, unit: None }; 162];
        stands[front] = Stand { kind: Kind::Empty, side: 1, unit: Some(Unit { rank: 3, pose }) };
        Globe::of(4, stands, Races::default()).with_squads()
    });
    // none of the three stands before another here
    for (lon, lat) in [(0., 0.), (-25., 0.), (25., 0.), (0., -25.), (0., 20.)] {
        for zoom in [0., 0.5, 1.] {
            let view = View { lon, lat, zoom };
            let [done, fallen] = globes.each_mut().map(|globe| globe.paint(view, FRAME, 0., false, true));
            // nothing but the heads differs, and no pixel of a fallen one has a tone of the other
            let head = done.tones.iter().zip(&fallen.tones).filter(|(a, b)| a != b).count();
            assert_eq!(head, 3 * 37, "from {lon} {lat}, zoom {zoom}");
        }
    }
}
