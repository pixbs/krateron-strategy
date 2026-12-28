//! The spires beside those of the original.

#[allow(dead_code)]
mod load;

use std::path::Path;

use planet::build::materials::Stuff;
use planet::build::mesh::Maker;
use planet::build::spires::spires;
use planet::build::world::{Kind, Stand, World};
use planet::*;

fn file(name: String) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scenes").join(name)).unwrap()
}

fn open(n: usize) -> (World, load::World) {
    let state = String::from_utf8(file(format!("{n}.state"))).unwrap();
    (load::state(&state), load::world(&file(format!("{n}.mesh"))))
}

fn built(world: &World) -> Mesh {
    let mut maker = Maker::default();
    spires(world, &mut maker);
    maker.mesh
}

fn is_ours(world: &World, face: &Face) -> bool {
    let needle =
        [Stuff::Needle, Stuff::NeedleLit, Stuff::NeedleCap].map(Stuff::place).contains(&face.material);
    needle || face.material == Stuff::Bare.place() && on_spires(world, face.tile)
}

fn on_spires(world: &World, tile: u16) -> bool {
    world.sites[usize::from(tile)].kind == Kind::Spires
}

fn points<'a>(mesh: &'a Mesh, face: &Face) -> &'a [Point] {
    &mesh.points[face.first as usize..][..usize::from(face.count)]
}

/// The drawing of a face, and its number if that says something by itself: for a needle.
fn about(face: &Face) -> String {
    let number = if face.material == Stuff::Bare.place() { 0 } else { face.number };
    format!("{:?} tile {} number {number} {:?}", face.only, face.tile, face.joints)
}

#[test]
fn faces_equal_the_original() {
    for n in [2, 3, 4, 6] {
        let (world, theirs) = open(n);
        let (ours, theirs) = (built(&world), &theirs.layers[0]);
        assert!(ours.faces.iter().all(|face| is_ours(&world, face)));
        for stuff in [Stuff::Bare, Stuff::Needle, Stuff::NeedleLit, Stuff::NeedleCap] {
            // The original lays the floor of all woods for far, then for near; we finish one wood after the other.
            let list = |mesh: &Mesh| {
                let mut faces: Vec<Face> = mesh.faces.to_vec();
                faces.retain(|face| is_ours(&world, face) && face.material == stuff.place());
                faces.sort_by_key(|face| face.only == Only::Near);
                faces
            };
            let (a, b) = (list(&ours), list(theirs));
            assert_eq!(a.len(), b.len(), "n = {n}, {stuff:?}: how many");
            for (i, (a, b)) in a.iter().zip(&b).enumerate() {
                assert_eq!(about(a), about(b), "n = {n}, {stuff:?} {i}");
                assert_eq!(a.count, b.count, "n = {n}, {stuff:?} {i}: corners");
                // One part of a normal that lies halfway between two steps of 1/127 may be rounded the other way.
                let turned = (a.normal - b.normal).length();
                assert!(turned < 1.5 / 127., "n = {n}, {stuff:?} {i}: turned by {turned}");
                let apart =
                    points(&ours, a).iter().zip(points(theirs, b)).map(|(p, q)| (p.at - q.at).length());
                let apart = apart.fold((a.mid - b.mid).length(), f32::max);
                assert!(apart <= 1e-3, "n = {n}, {stuff:?} {i}: {apart} apart");
            }
        }
    }
}

#[test]
fn pictures_equal_the_original() {
    for name in [
        "2-whole", "2-close", "3-whole", "3-close", "4-whole", "4-close", "6-whole", "6-wide", "6-change",
        "6-close",
    ] {
        let (n, _) = name.split_once('-').unwrap();
        let (world, mut theirs) = open(n.parse().unwrap());
        let ours = built(&world);
        let ground = &mut theirs.layers[0];
        let lines = ground.lines.len();
        ground.faces.retain(|face| !is_ours(&world, face));
        ground.lines.retain(|line| !(line.colour == Colour::Snow && on_spires(&world, line.tile)));
        assert_eq!(lines - ground.lines.len(), ours.lines.len(), "{name}: lines of the rim");
        let shift = ground.points.len() as u32;
        ground.points.extend(&ours.points);
        ground.faces.extend(ours.faces.iter().map(|face| Face { first: face.first + shift, ..*face }));
        ground.lines.extend(&ours.lines);
        let shot = load::shot(&file(format!("{name}.view")));
        let (camera, detail) = load::stand(&shot, &theirs.planet);
        let [ground, sea, top] = &theirs.layers;
        let scene = Scene {
            planet: &theirs.planet,
            layers: [ground, sea, top],
            camera: &camera,
            detail: &detail,
            time: shot.time,
            glow: shot.glow,
        };
        let picture = Painter::default().draw(&scene);
        let differ = picture.tones.iter().zip(&shot.tones).filter(|(a, b)| **a as u8 != **b).count();
        let differ = 100. * differ as f64 / shot.tones.len() as f64;
        assert!(differ <= load::limit(name), "{name}: {differ:.3} % of the pixels differ from the original");
    }
}

/// A planet of size 3 with nothing but spires on some of its tiles.
fn planet(ids: &[usize]) -> World {
    let stand =
        |id| Stand { kind: if ids.contains(&id) { Kind::Spires } else { Kind::Empty }, side: 0, unit: None };
    World::new(3, &(0..92).map(stand).collect::<Vec<_>>())
}

/// A tile, one beside it, and the one behind that: three in a row.
fn row(world: &World) -> [usize; 3] {
    let beside = |id: usize| &world.tiles[id].beside;
    let next = beside(40)[0];
    let last = *beside(next).iter().find(|k| **k != 40 && !beside(40).contains(k)).unwrap();
    [40, next, last]
}

#[test]
fn a_wood_of_any_size_is_drawn() {
    let row = row(&planet(&[]));
    for ids in [&row[..1], &row, &(0..92).collect::<Vec<_>>()] {
        let world = planet(ids);
        let mesh = built(&world);
        let ours = world.planet(&[false; 92]);
        let empty = Mesh::default();
        for zoom in [0., 1.] {
            let frame = Frame { width: 260, height: 260, above: 0., below: 0., point: 2. };
            let up = world.tiles[row[0]].ground.up;
            let (lon, lat) = (up[0].atan2(up[2]).to_degrees(), up[1].asin().to_degrees());
            let camera = Camera::new(View { lon, lat, zoom }, ours.radius, frame, None);
            let mut detail = Detail::new(92);
            detail.follow(&camera, &ours, false);
            let layers = [&mesh, &empty, &empty];
            let scene =
                Scene { planet: &ours, layers, camera: &camera, detail: &detail, time: 0., glow: false };
            let picture = Painter::default().draw(&scene);
            for tone in [kit::Tone::Snow, kit::Tone::Shade] {
                assert!(picture.tones.contains(&tone), "{} tiles, zoom {zoom}: no {tone:?}", ids.len());
            }
        }
    }
}

/// From an angle on each side, and near from right above, where a needle has no length in the picture.
#[test]
fn no_wood_is_empty_from_above() {
    let frame = Frame { width: 260, height: 260, above: 0., below: 0., point: 2. };
    for id in [20, 40, 60] {
        let stand = |k| Stand { kind: if k == id { Kind::Spires } else { Kind::Empty }, side: 0, unit: None };
        let mut globe = planet::build::Globe::new(3, (0..92).map(stand).collect());
        let up = globe.up(id);
        for (east, north) in [(0., 0.), (20., 0.), (-20., 0.), (0., 20.), (0., -20.), (0., 30.)] {
            for zoom in [0., 1.] {
                let lon = f64::from(up.x.atan2(up.z)).to_degrees() + east;
                let radius = planet::build::sphere::radius(3) as f32;
                let rises = Camera::new(View { zoom, ..View::default() }, radius, frame, None).rises;
                let lat = (f64::from(up.y.asin()).to_degrees() + north - rises).clamp(-80., 80.);
                let picture = globe.paint(View { lon, lat, zoom }, frame, 0., false, true);
                let own = |i: &usize| globe.pick((i % 260) as i32, (i / 260) as i32) == Some(id);
                let black =
                    (0..260 * 260).filter(|i| picture.tones[*i] == kit::Tone::Night).filter(own).count();
                assert!(black > 40, "{id} from {east}, {north}, zoom {zoom}: {black} black pixels");
            }
        }
    }
}

#[test]
fn only_a_wood_that_changes_is_built_again() {
    let mut maker = Maker::default();
    let mut build = |ids: &[usize]| {
        maker.clear();
        spires(&planet(ids), &mut maker);
        let faces = maker.mesh.faces.iter().filter(|face| face.material == Stuff::Bare.place());
        faces.map(|face| (usize::from(face.tile), face.number)).collect::<std::collections::HashMap<_, _>>()
    };
    let [a, b, c] = row(&planet(&[]));
    // A piece that is built gets a new number for its floor.
    let (before, after) = (build(&[a, b, 0]), build(&[a, b, c, 0]));
    assert_eq!(before[&0], after[&0], "the other wood is kept");
    assert!(before[&a] != after[&a] && after[&a] == after[&b] && after[&b] == after[&c]);
}
