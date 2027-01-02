//! Land and sea beside the original.

#[allow(dead_code)]
mod load;

use kit::Tone;
use planet::build::land::land;
use planet::build::materials::Stuff;
use planet::build::mesh::Maker;
use planet::build::sea::sea;
use planet::build::world::{Kind, Race, Stand, World};
use planet::{
    Camera, Colour, Detail, Face, Frame, Globe, Home, Line, Mesh, Painter, Planet, Scene, Vec3, View,
};

/// Units.
const APART: f32 = 1e-3;

fn file(name: String) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scenes").join(name)).unwrap()
}

/// The planet, its land and its sea.
fn build(world: &World) -> (Planet, Mesh, Mesh) {
    let (mut ground, mut water) = (Maker::default(), Maker::default());
    land(world, &mut ground);
    let ice = sea(world, &mut water);
    (world.planet(&ice), ground.mesh, water.mesh)
}

/// The original without the lines on its ground: the joints that run out beside the ice, and the crevasses.
fn bare(theirs: &Mesh, planet: &Planet) -> Mesh {
    let mut bare = Mesh::default();
    for face in theirs.faces.iter().filter(|face| face.material != Stuff::LandCrust.place()) {
        let first = bare.points.len() as u32;
        bare.points.extend(&theirs.points[face.first as usize..][..usize::from(face.count)]);
        bare.faces.push(Face { first, ..*face });
    }
    let crevasse = |line: &&Line| {
        let up = planet.tiles[usize::from(line.tile)].up;
        line.colour == Colour::Glacier && line.wall.is_some_and(|wall| wall.dot(up) > 0.9)
    };
    bare.lines = theirs.lines.iter().filter(|line| !crevasse(line)).copied().collect();
    bare.panes.clone_from(&theirs.panes);
    bare
}

/// The original goes on with buildings, so only the start of its lists is compared.
fn compare(ours: &Mesh, theirs: &Mesh, what: &str) {
    // Without the joints fewer numbers are given away: what has one number there has one here.
    let mut numbers = std::collections::HashMap::new();
    let near = |a: Vec3, b: Vec3, apart: f32| (a - b).dot(a - b).sqrt() <= apart;
    assert!(ours.faces.len() <= theirs.faces.len() && ours.lines.len() <= theirs.lines.len(), "{what}");
    for (i, (a, b)) in ours.faces.iter().zip(&theirs.faces).enumerate() {
        // A normal is kept in steps of 1/127, and where it lies between two the last bit decides.
        assert!(near(a.mid, b.mid, APART) && near(a.normal, b.normal, 0.01), "{what}: face {i}");
        let number = *numbers.entry(b.number).or_insert(a.number);
        let same = Face { mid: a.mid, normal: a.normal, number, ..*b };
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
        let (planet, ground, water) = build(&world);
        let land = bare(&theirs.layers[0], &planet);
        compare(&ground, &land, &format!("land {n}"));
        compare(&water, &theirs.layers[1], &format!("sea {n}"));
        assert_eq!(water.faces.len(), theirs.layers[1].faces.len(), "sea {n}");
        let own = [Stuff::Ice, Stuff::Clear, Stuff::LandLit].map(Stuff::place);
        let left = land.faces[ground.faces.len()..].iter().filter(|f| own.contains(&f.material));
        assert_eq!(left.count(), 0, "land {n}");
        assert_eq!(planet.borders.len(), theirs.planet.borders.len(), "{n}: other tiles are frozen");
    }
}

fn draw(planet: &Planet, layers: [&Mesh; 3], (camera, detail): &(Camera, Detail), time: f32) -> Vec<u8> {
    let scene = Scene { planet, layers, camera, detail, time, glow: true };
    Painter::default().draw(&scene).tones.iter().map(|tone| *tone as u8).collect()
}

#[test]
fn pictures_stay_the_same_with_our_land_and_sea() {
    for (n, views) in
        [(2, ["whole", "close"]), (3, ["whole", "close"]), (4, ["whole", "close"]), (6, ["wide", "close"])]
    {
        let world = load::state(&String::from_utf8(file(format!("{n}.state"))).unwrap());
        let mut theirs = load::world(&file(format!("{n}.mesh")));
        let (planet, ground, water) = build(&world);
        theirs.layers[0] = bare(&theirs.layers[0], &planet);
        let all = &mut theirs.layers[0];
        all.faces.splice(..ground.faces.len(), ground.faces);
        all.points.splice(..ground.points.len(), ground.points);
        all.lines.splice(..ground.lines.len(), ground.lines);
        for view in views {
            let shot = load::shot(&file(format!("{n}-{view}.view")));
            let (camera, detail) = &load::stand(&shot, &planet);
            let layers = [&theirs.layers[0], &water, &theirs.layers[2]];
            let scene = Scene { planet: &planet, layers, camera, detail, time: shot.time, glow: true };
            let tones = Painter::default().draw(&scene).tones;
            // Its ice is darker, and has lines beside it, also in the shade.
            let ice = |ours: Tone, theirs: u8| {
                [Tone::Frost, Tone::Snow, Tone::Shade].contains(&ours) && theirs == Tone::Glacier as u8
            };
            let both = tones.iter().zip(&shot.tones);
            let theirs: Vec<u8> = both.map(|(a, b)| if ice(*a, *b) { *a as u8 } else { *b }).collect();
            let differ = load::differ(&scene, &tones, &theirs);
            assert!(
                differ <= load::limit(view),
                "{n}-{view}: {differ:.3} % of the pixels differ from the original"
            );
        }
    }
}

#[test]
fn a_planet_of_one_kind_can_be_drawn() {
    for n in 2..=8 {
        for kind in [Kind::Sea, Kind::Empty] {
            let world = World::new(n, &vec![Stand { kind, side: 0, unit: None }; 10 * n * n + 2]);
            let (planet, ground, water) = build(&world);
            assert_eq!(
                (ground.faces.is_empty(), water.faces.is_empty()),
                (kind == Kind::Sea, kind != Kind::Sea)
            );
            for zoom in [0., 1.] {
                let frame = Frame { width: 260, height: 300, above: 0., below: 0., point: 2. };
                // Near, the ground north of the view lies in the middle, and at 50 degrees a floe swims on size 2.
                let lat = 20. - 20. * zoom;
                let camera = Camera::new(View { lon: 20., lat, zoom, roll: 0. }, planet.radius, frame, None);
                let mut detail = Detail::new(planet.tiles.len());
                detail.follow(&camera, &planet, false);
                let tones = draw(&planet, [&ground, &water, &Mesh::default()], &(camera, detail), 1.);
                let mid = tones[260 * 140 + 100..][..60].iter().filter(|t| **t == Tone::Snow as u8).count();
                assert_eq!(mid > 0, kind != Kind::Sea, "{n}, {kind:?}, {zoom}: snow in the middle");
            }
        }
    }
}

#[test]
fn lava_runs_and_with_less_motion_it_stands_still() {
    let stands = vec![Stand { kind: Kind::Sea, side: 0, unit: None }; 162];
    let mut globe = Globe::at_home(Home::Lava, 4, stands, [Race::Keep; 4]);
    let frame = Frame { width: 260, height: 300, above: 0., below: 0., point: 2. };
    let mut at = |time: f32, moves: bool| {
        globe.paint(View { zoom: 1., ..View::default() }, frame, time, moves, !moves).tones.clone()
    };
    assert!(at(0., true) != at(7., true));
    assert!(at(0., false) == at(7., false));
}
