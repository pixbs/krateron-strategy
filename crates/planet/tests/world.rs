//! The ground under all builders beside the original.

#[allow(dead_code)]
mod load;

use planet::build::chance::Random;
use planet::build::materials::{Stuff, materials};
use planet::build::mesh::{Maker, Top};
use planet::build::sphere::{SEA, sphere};
use planet::build::world::{Kind, Pose, Race, Stand, Unit, World};
use planet::{Blanket, Colour, Material, Mesh};

/// What stands on a planet of the original, and what it built from that.
fn open(n: usize) -> (World, load::World) {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scenes");
    let state = std::fs::read_to_string(folder.join(format!("{n}.state"))).unwrap();
    (load::state(&state), load::world(&std::fs::read(folder.join(format!("{n}.mesh"))).unwrap()))
}

/// Compared as text: most of what the painter is given has no other equality.
fn same<T: std::fmt::Debug>(ours: &[T], theirs: &[T], what: &str) {
    assert_eq!(ours.len(), theirs.len(), "{what}: how many");
    for (i, (a, b)) in ours.iter().zip(theirs).enumerate() {
        assert_eq!(format!("{a:?}"), format!("{b:?}"), "{what} {i}");
    }
}

#[test]
fn planets_equal_the_original() {
    for n in [2, 3, 4, 6] {
        let (world, theirs) = open(n);
        // Which tiles are frozen is up to the builder of the sea; the original lays a plate on each.
        let mut ice = vec![false; world.tiles.len()];
        let plates = theirs.layers[1].faces.iter().filter(|f| f.material == Stuff::Plate.place());
        plates.for_each(|f| ice[usize::from(f.tile)] = true);
        let ours = world.planet(&ice);
        assert_eq!(ours.radius, theirs.planet.radius);
        same(&ours.tiles, &theirs.planet.tiles, "tile");
        same(&ours.borders, &theirs.planet.borders, "border");
        // Our ice is lighter than its panels.
        let mut theirs = theirs;
        theirs.planet.materials[usize::from(Stuff::Clear.place())].top[0] = Colour::Frost;
        // The reader puts an empty one in place 0.
        // Those of the other races come after its own.
        let all = theirs.planet.materials.len();
        // It has no word for what is bare.
        let ours: Vec<_> = ours.materials.iter().map(|m| Material { bare: None, ..*m }).collect();
        same(&ours[1..all], &theirs.planet.materials[1..], "material");
    }
}

#[test]
fn a_planet_says_what_lies_on_a_top() {
    let top = |stuff: Stuff, blanket| materials()[usize::from(stuff.place())].under(blanket).top;
    let sand = Blanket::Tones([Colour::Pale, Colour::Steel]);
    assert_eq!(top(Stuff::Rock, Blanket::Snow), [Colour::Snow, Colour::Glacier]);
    assert_eq!(top(Stuff::Rock, sand), [Colour::Pale, Colour::Steel]);
    assert_eq!(top(Stuff::Rock, Blanket::Nothing), [Colour::Shade; 2]);
    // paint stays
    assert_eq!(top(Stuff::White, Blanket::Nothing), [Colour::Snow; 2]);
}

#[test]
fn faces_equal_the_original() {
    for n in [2, 3, 4, 6] {
        let (world, theirs) = open(n);
        let deep = (world.radius + SEA) / world.radius; // the water lies lower, so its tiles are smaller
        let mut maker = Maker::default();
        for tile in world.tiles.iter().filter(|t| world.sites[t.id].kind == Kind::Sea) {
            let points: Vec<_> = tile.outline.iter().map(|[x, y]| [x * deep, y * deep, SEA]).collect();
            let top = Top { mid: Some([0., 0., SEA]), ..Top::default() };
            maker.on(tile).face(&points, Stuff::Deep, top);
        }
        // The water is the first thing in its layer.
        let sea = &theirs.layers[1];
        same(&maker.mesh.faces, &sea.faces[..maker.mesh.faces.len()], "face");
        same(&maker.mesh.points, &sea.points[..maker.mesh.points.len()], "point");
    }
}

#[test]
fn a_kept_piece_is_copied_until_a_picture_goes_without_it() {
    let tiles = sphere(2);
    let (mut maker, mut made) = (Maker::default(), 0);
    let mut build = |keys: &[usize]| -> Mesh {
        maker.clear();
        for key in keys {
            maker.keep(&key.to_string(), |maker| {
                made += 1;
                let ring = |z| tiles[*key].outline.iter().map(|[x, y]| [*x, *y, z]).collect();
                maker.on(&tiles[*key]).loft(
                    &[ring(0.), ring(2.)],
                    Stuff::Rock,
                    Some(Stuff::Ice),
                    Top::default(),
                );
                maker.window([0., 0., 1.], [1., 0., 0.]);
            });
        }
        maker.mesh.clone()
    };
    let first = build(&[3, 4]);
    assert_eq!(first.faces.len(), 7 + 7);
    let again = build(&[4, 3]);
    same(&again.points[..first.points.len() / 2], &first.points[first.points.len() / 2..], "point");
    for face in &again.faces {
        let point = again.points[face.first as usize].at;
        assert!((point - face.mid).dot(face.normal).abs() < 0.2, "a face still lies on its own points");
    }
    build(&[4]);
    build(&[3, 4]);
    assert_eq!(made, 3, "two at first, and the one that was gone for a while");
}

#[test]
fn random_states_are_read() {
    let kinds = [Kind::Sea, Kind::Empty, Kind::Base, Kind::Panels, Kind::Drill, Kind::Spires];
    for n in 2..=8 {
        let mut chance = Random(n as u32);
        for _ in 0..200 {
            let mut one_of = |count: usize| (chance.draw() * count as f64) as usize;
            // Of few kinds and sides, so that some zones reach around the planet.
            let (few, sides) = (1 + one_of(kinds.len()), 1 + one_of(5));
            let first = one_of(kinds.len());
            let stands: Vec<Stand> = (0..10 * n * n + 2)
                .map(|_| Stand {
                    kind: kinds[(first + one_of(few)) % kinds.len()],
                    side: one_of(sides) as u8,
                    unit: (one_of(4) == 0).then_some(Unit { rank: 1 + one_of(3) as u8, pose: Pose::Done }),
                })
                .collect();
            let world = World::new(n, &stands);
            for (id, site) in world.sites.iter().enumerate() {
                let grouped = matches!(site.kind, Kind::Panels | Kind::Spires);
                let zone = site.zone.map(|zone| &world.zones[zone]);
                assert_eq!(grouped, zone.is_some_and(|zone| zone.tiles.contains(&id)));
            }
            world.planet(&vec![false; stands.len()]);
        }
    }
}

#[test]
fn what_is_taken_changes_its_race() {
    let races = [Race::Basalt, Race::Shell, Race::Saucer, Race::Keep];
    let stands = |side| vec![Stand { kind: Kind::Base, side, unit: None }; 42];
    let race = |side| World::of(2, &stands(side), races).sites[0].race;
    assert_eq!([0, 1, 2, 4].map(race), [Race::Basalt, Race::Basalt, Race::Shell, Race::Keep]);
}
