//! Land beside the original.

#[allow(dead_code)]
mod load;

use kit::Tone;
use planet::build::land::land;
use planet::build::materials::Stuff;
use planet::build::mesh::Maker;
use planet::build::world::{Kind, Stand, World};
use planet::{Camera, Detail, Face, Frame, Line, Mesh, Painter, Planet, Scene, Vec3, View};

/// Units.
const APART: f32 = 1e-3;

fn file(name: String) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scenes").join(name)).unwrap()
}

/// The planet and its land.
fn build(world: &World) -> (Planet, Mesh) {
    let mut ground = Maker::default();
    land(world, &mut ground);
    (world.planet(&vec![false; world.tiles.len()]), ground.mesh)
}

/// The original goes on with buildings, so only the start of its lists is compared.
fn compare(ours: &Mesh, theirs: &Mesh, what: &str) {
    let near = |a: Vec3, b: Vec3, apart: f32| (a - b).dot(a - b).sqrt() <= apart;
    assert!(ours.faces.len() <= theirs.faces.len() && ours.lines.len() <= theirs.lines.len(), "{what}");
    for (i, (a, b)) in ours.faces.iter().zip(&theirs.faces).enumerate() {
        // A normal is kept in steps of 1/127, and where it lies between two the last bit decides.
        assert!(near(a.mid, b.mid, APART) && near(a.normal, b.normal, 0.01), "{what}: face {i}");
        let same = Face { mid: a.mid, normal: a.normal, ..*b };
        assert_eq!(format!("{a:?}"), format!("{same:?}"), "{what}: face {i}");
    }
    for (i, (a, b)) in ours.points.iter().zip(&theirs.points).enumerate() {
        assert!(near(a.at, b.at, APART) && a.height == b.height, "{what}: point {i}, {a:?}, {b:?}");
    }
    for (i, (a, b)) in ours.lines.iter().zip(&theirs.lines).enumerate() {
        let ends = near(a.ends[0], b.ends[0], APART) && near(a.ends[1], b.ends[1], APART);
        assert!(ends && (a.along[1] - b.along[1]).abs() <= APART, "{what}: line {i}");
        let same = Line { ends: a.ends, along: a.along, wall: a.wall, ..*b };
        assert_eq!(format!("{a:?}"), format!("{same:?}"), "{what}: line {i}");
        assert!(near(a.wall.unwrap(), b.wall.unwrap(), 0.01), "{what}: the wall of line {i}");
    }
}

#[test]
fn faces_and_lines_equal_the_original() {
    for n in [2, 3, 4, 6] {
        let world = load::state(&String::from_utf8(file(format!("{n}.state"))).unwrap());
        let theirs = load::world(&file(format!("{n}.mesh")));
        let (_, ground) = build(&world);
        compare(&ground, &theirs.layers[0], &format!("land {n}"));
        let own = [Stuff::Ice, Stuff::Clear, Stuff::LandCrust, Stuff::LandLit].map(Stuff::place);
        let left = theirs.layers[0].faces[ground.faces.len()..].iter().filter(|f| own.contains(&f.material));
        assert_eq!(left.count(), 0, "land {n}");
    }
}

fn draw(planet: &Planet, layers: [&Mesh; 3], (camera, detail): &(Camera, Detail), time: f32) -> Vec<u8> {
    let scene = Scene { planet, layers, camera, detail, time, glow: true };
    Painter::default().draw(&scene).tones.iter().map(|tone| *tone as u8).collect()
}

#[test]
fn pictures_stay_the_same_with_our_land() {
    for (n, views) in
        [(2, ["whole", "close"]), (3, ["whole", "close"]), (4, ["whole", "close"]), (6, ["wide", "close"])]
    {
        let world = load::state(&String::from_utf8(file(format!("{n}.state"))).unwrap());
        let mut theirs = load::world(&file(format!("{n}.mesh")));
        let (_, ground) = build(&world);
        let all = &mut theirs.layers[0];
        all.faces.splice(..ground.faces.len(), ground.faces);
        all.points.splice(..ground.points.len(), ground.points);
        all.lines.splice(..ground.lines.len(), ground.lines);
        for view in views {
            let shot = load::shot(&file(format!("{n}-{view}.view")));
            let seen = load::stand(&shot, &theirs.planet);
            let [land, sea, top] = &theirs.layers;
            let tones = draw(&theirs.planet, [land, sea, top], &seen, shot.time);
            let differ = tones.iter().zip(&shot.tones).filter(|(a, b)| a != b).count();
            let differ = 100. * differ as f64 / tones.len() as f64;
            assert!(differ <= 0.05, "{n}-{view}: {differ:.3} % of the pixels differ from the original");
        }
    }
}

#[test]
fn a_planet_of_nothing_but_land_can_be_drawn() {
    for n in 2..=8 {
        let world = World::new(n, &vec![Stand { kind: Kind::Empty, side: 0, unit: None }; 10 * n * n + 2]);
        let (planet, ground) = build(&world);
        for zoom in [0., 1.] {
            let frame = Frame { width: 260, height: 300, above: 0., below: 0. };
            let camera = Camera::new(View { lon: 20., lat: 20., zoom }, planet.radius, frame, None);
            let mut detail = Detail::new(planet.tiles.len());
            detail.follow(&camera, &planet, false);
            let empty = Mesh::default();
            let tones = draw(&planet, [&ground, &empty, &empty], &(camera, detail), 1.);
            let middle = &tones[260 * 140 + 100..][..60];
            assert!(middle.contains(&(Tone::Snow as u8)), "{n}, {zoom}: snow in the middle");
        }
    }
}
