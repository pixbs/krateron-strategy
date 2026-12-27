//! What lies on top of the planet: borders beside those of the original, and a drawing for every unit.

#[allow(dead_code)]
mod load;

use planet::Line;
use planet::build::marks::{Marks, marks};
use planet::build::mesh::Maker;
use planet::build::units::units;
use planet::build::world::{Kind, Pose, Unit, World};

fn open(n: usize) -> (World, load::World) {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scenes");
    let state = std::fs::read_to_string(folder.join(format!("{n}.state"))).unwrap();
    (load::state(&state), load::world(&std::fs::read(folder.join(format!("{n}.mesh"))).unwrap()))
}

#[test]
fn borders_equal_the_original_but_for_the_cuts() {
    for n in [2, 3, 4, 6] {
        let (world, theirs) = open(n);
        let mut maker = Maker::default();
        marks(&world, &mut maker, &Marks::default(), 2., &[]);
        for side in 1..=4 {
            let of = |lines: &[Line]| -> Vec<Line> {
                lines.iter().filter(|l| world.sites[usize::from(l.tile)].side == side).copied().collect()
            };
            let (ours, theirs) = (of(&maker.mesh.lines), of(&theirs.layers[2].lines));
            assert_eq!(ours.len(), theirs.len() * usize::from(side), "n = {n}, side {side}");
            for (a, b) in ours.iter().zip(&theirs).filter(|_| side == 1) {
                let apart = [0, 1].map(|end| (a.ends[end] - b.ends[end]).length());
                assert!(a.tile == b.tile && apart.iter().all(|d| *d < 1e-3), "n = {n}: {a:?}, {b:?}");
            }
        }
    }
}

#[test]
fn every_rank_has_every_pose_on_every_kind_of_tile() {
    let (mut world, _) = open(6);
    let poses = (0..2).map(Pose::Ready).chain([Pose::Done]).chain((0..6).map(Pose::Walking));
    for (rank, pose) in (1..=3).flat_map(|rank| poses.clone().map(move |pose| (rank, pose))) {
        for site in world.sites.iter_mut().filter(|site| site.kind != Kind::Sea) {
            site.unit = Some(Unit { rank, pose });
        }
        let mut maker = Maker::default();
        units(&world, &mut maker);
        assert_eq!(maker.mesh.stamps.len(), world.sites.iter().filter(|s| s.kind != Kind::Sea).count());
    }
}
