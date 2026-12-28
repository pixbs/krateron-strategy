//! What lies on top of the planet: borders beside those of the original, and a drawing for every unit.

#[allow(dead_code)]
mod load;

use planet::build::marks::{Marks, marks};
use planet::build::mesh::Maker;
use planet::build::units::units;
use planet::build::world::{Kind, Pose, Site, Stand, Unit, World};
use planet::{Frame, Globe, Line, View};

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

const FRAME: Frame = Frame { width: 260, height: 563, above: 60., below: 90., point: 2. };

fn globe(n: usize) -> (World, Vec<Stand>, Globe) {
    let (world, _) = open(n);
    let stand = |site: &Site| Stand { kind: site.kind, side: site.side, unit: site.unit };
    let stands: Vec<Stand> = world.sites.iter().map(stand).collect();
    (world, stands.clone(), Globe::new(n, stands))
}

fn above(globe: &Globe, id: usize) -> View {
    let up = globe.up(id);
    View { lon: f64::from(up.x.atan2(up.z)).to_degrees(), lat: f64::from(up.y.asin()).to_degrees(), zoom: 1. }
}

/// Which tile each pixel shows with these marks.
fn tiles(globe: &mut Globe, stands: &[Stand], view: View, marks: Marks) -> Vec<Option<usize>> {
    globe.show(stands.to_vec(), marks);
    globe.paint(view, FRAME, 0., false, true);
    let pixels = (0..FRAME.height as i32).flat_map(|y| (0..FRAME.width as i32).map(move |x| [x, y]));
    pixels.map(|[x, y]| globe.pick(x, y)).collect()
}

#[test]
fn a_raised_tile_has_no_hole_and_no_ground_of_another_tile() {
    let (world, stands, mut globe) = globe(3);
    for id in (0..stands.len()).filter(|id| stands[*id].kind != Kind::Sea) {
        let view = above(&globe, id);
        let before = tiles(&mut globe, &stands, view, Marks::default());
        let after = tiles(&mut globe, &stands, view, Marks { rings: vec![id], side: 1, ..Marks::default() });
        let own = before.iter().filter(|tile| **tile == Some(id)).count();
        let mut foot = 0;
        for (was, is) in before.iter().zip(&after).filter(|(was, is)| was != is && **is != Some(id)) {
            // along its foot a pixel may go to the ground beside it
            let beside = is.is_some_and(|is| world.tiles[id].beside.contains(&is));
            assert!(*was == Some(id) && beside, "{id}: {was:?} became {is:?}");
            foot += 1;
        }
        assert!(foot * 100 < own, "{id}: {foot} of {own}");
        assert!(after.iter().filter(|tile| **tile == Some(id)).count() > own, "{id} does not rise");
    }
}

#[test]
fn a_tap_finds_a_raised_tile_where_it_is_seen() {
    let (_, stands, mut globe) = globe(3);
    for id in (0..stands.len()).filter(|id| stands[*id].kind == Kind::Empty) {
        let marks = Marks { rings: vec![id], side: 1, ..Marks::default() };
        for (east, north) in [(0., 0.), (25., 0.), (-25., 0.), (0., 20.), (0., -30.)] {
            let above = above(&globe, id);
            let view = View { lon: above.lon + east, lat: (above.lat + north).clamp(-80., 80.), ..above };
            tiles(&mut globe, &stands, view, marks.clone());
            let [x, y] = globe.at(id, 0.).unwrap();
            let inside = (0..FRAME.width as i32).contains(&x) && (0..FRAME.height as i32).contains(&y);
            assert!(!inside || globe.pick(x, y) == Some(id), "{id} from {east}, {north}: {x}, {y}");
        }
    }
}

#[test]
fn what_is_closed_or_only_walked_on_stays_down() {
    let (_, stands, mut globe) = globe(3);
    let land: Vec<usize> = (0..stands.len()).filter(|id| stands[*id].kind != Kind::Sea).collect();
    let view = above(&globe, land[0]);
    let before = tiles(&mut globe, &stands, view, Marks::default());
    let marks =
        Marks { guarded: land.clone(), theirs: land.clone(), stones: land, side: 1, ..Marks::default() };
    assert!(tiles(&mut globe, &stands, view, marks) == before);
}

#[test]
fn it_rises_in_two_steps_and_falls_at_once() {
    let (_, stands, mut globe) = globe(3);
    let id = stands.iter().position(|stand| stand.kind == Kind::Empty).unwrap();
    let view = above(&globe, id);
    let marks = Marks { hits: vec![id], side: 1, ..Marks::default() };
    let paint = |globe: &mut Globe, still| globe.paint(view, FRAME, 0., false, still);
    let flat = paint(&mut globe, false);
    globe.show(stands.clone(), marks.clone());
    let half = paint(&mut globe, false);
    assert!(!globe.step(0.05) && globe.changes());
    assert!(globe.step(0.04) && !globe.changes());
    let whole = paint(&mut globe, false);
    assert!(flat != half && half != whole);
    globe.show(stands.clone(), Marks::default());
    assert!(paint(&mut globe, false) == flat, "down at once");
    globe.show(stands, marks);
    assert!(paint(&mut globe, true) == whole && !globe.changes(), "at once with less motion");
}
