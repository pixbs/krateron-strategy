//! The base and the drills beside the original.

#[allow(dead_code)]
mod load;

use std::collections::HashMap;

use planet::build::mesh::Maker;
use planet::build::sphere::{dot, inset, sides};
use planet::build::world::{Kind, Race, Stand, World};
use planet::build::{Globe, city};
use planet::*;

fn file(name: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scenes").join(name)).unwrap()
}

/// What the original built for a planet, and ours, with the numbers of tops that the original has.
fn open(n: usize) -> (load::World, Mesh) {
    let world = load::state(&String::from_utf8(file(&format!("{n}.state"))).unwrap());
    let mut maker = Maker::default();
    city::build(&world, &mut maker);
    let theirs = load::world(&file(&format!("{n}.mesh")));
    let mut ours = maker.mesh;
    let from = first(&ours, &theirs.layers[0]);
    let mut numbers = HashMap::new();
    for (a, b) in ours.faces.iter_mut().zip(&theirs.layers[0].faces[from..]) {
        assert_eq!(*numbers.entry(a.number).or_insert(b.number), b.number, "one top, one number");
        a.number = b.number;
    }
    (theirs, ours)
}

/// The original builds all cities in one go: where that begins in its list of faces.
fn first(ours: &Mesh, theirs: &Mesh) -> usize {
    let face = &ours.faces[0];
    let same = |f: &Face| f.tile == face.tile && f.material == face.material && close(f.mid, face.mid);
    theirs.faces.iter().position(same).expect("the first face of ours")
}

fn first_line(ours: &Mesh, theirs: &Mesh) -> usize {
    theirs.lines.iter().position(|b| same(&ours.lines[0], b)).expect("the first line of ours")
}

fn same(a: &Line, b: &Line) -> bool {
    a.tile == b.tile && close(a.ends[0], b.ends[0]) && close(a.ends[1], b.ends[1])
}

fn close(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 1e-3
}

fn corners<'a>(mesh: &'a Mesh, face: &Face) -> &'a [Point] {
    &mesh.points[face.first as usize..][..face.count.into()]
}

#[test]
fn faces_lines_and_windows_equal_the_original() {
    for n in [2, 3, 4, 6] {
        let (theirs, ours) = open(n);
        let theirs = &theirs.layers[0];
        let from = first(&ours, theirs);
        for (i, (a, b)) in ours.faces.iter().zip(&theirs.faces[from..]).enumerate() {
            let what = |f: &Face| (f.tile, f.material, f.joints, f.paving, f.only, f.count);
            assert_eq!(what(a), what(b), "n {n}, face {i}");
            assert!(close(a.mid, b.mid) && close(a.normal, b.normal), "n {n}, face {i}: {a:?} {b:?}");
            for (p, q) in corners(&ours, a).iter().zip(corners(theirs, b)) {
                assert!(close(p.at, q.at) && p.height == q.height, "n {n}, face {i}: {p:?} {q:?}");
            }
        }
        // Nothing is left out: what follows stands on other tiles.
        let next = theirs.faces.get(from + ours.faces.len());
        assert!(
            !next.is_some_and(|b| ours.faces.iter().any(|a| a.tile == b.tile)),
            "n {n}: a face is missing"
        );

        let from = first_line(&ours, theirs);
        for (i, (a, b)) in ours.lines.iter().zip(&theirs.lines[from..]).enumerate() {
            let what = |l: &Line| {
                let marks = (l.glows, l.mast, l.field, l.whole, l.net);
                (l.colour, l.side, l.below, l.only, l.hide, l.least, marks, l.wall.is_some())
            };
            assert_eq!(what(a), what(b), "n {n}, line {i}");
            let near = a.along.iter().zip(b.along).all(|(a, b)| (a - b).abs() < 1e-3);
            let wall = close(a.wall.unwrap_or_default(), b.wall.unwrap_or_default());
            assert!(same(a, b) && near && wall, "n {n}, line {i}: {a:?} {b:?}");
        }

        let next = theirs.lines.get(from + ours.lines.len());
        assert!(
            !next.is_some_and(|l| ours.faces.iter().any(|f| f.tile == l.tile)),
            "n {n}: a line is missing"
        );

        assert_eq!(ours.panes.len(), theirs.panes.len(), "n {n}: only cities have windows");
        for (i, (a, b)) in ours.panes.iter().zip(&theirs.panes).enumerate() {
            assert!(a.tile == b.tile && close(a.at, b.at) && close(a.normal, b.normal), "n {n}, window {i}");
        }
    }
}

#[test]
fn pictures_with_our_cities_equal_the_original() {
    for name in ["2-close", "3-whole", "3-close", "4-whole", "4-close", "6-whole", "6-close"] {
        let (mut world, ours) = open(name[..1].parse().unwrap());
        let theirs = &mut world.layers[0];
        let from = first(&ours, theirs);
        let shift = theirs.points.len() as u32;
        theirs.points.extend(&ours.points);
        let faces = ours.faces.iter().map(|f| Face { first: f.first + shift, ..*f });
        theirs.faces.splice(from..from + ours.faces.len(), faces);
        let from = first_line(&ours, theirs);
        theirs.lines.splice(from..from + ours.lines.len(), ours.lines);
        theirs.panes = ours.panes;

        let shot = load::shot(&file(&format!("{name}.view")));
        let (camera, detail) = load::stand(&shot, &world.planet);
        let [ground, sea, top] = &world.layers;
        let (time, glow) = (shot.time, shot.glow);
        let layers = [ground, sea, top];
        let scene = Scene { planet: &world.planet, layers, camera: &camera, detail: &detail, time, glow };
        let mut painter = Painter::default();
        let picture = painter.draw(&scene);
        let differ = picture.tones.iter().zip(&shot.tones).filter(|(a, b)| **a as u8 != **b).count();
        let differ = 100. * differ as f64 / shot.tones.len() as f64;
        assert!(differ <= load::limit(name), "{name}: {differ:.3} % of the pixels differ from the original");
    }
}

#[test]
fn nothing_of_the_five_races_hangs_over_the_edge_of_its_tile() {
    for (name, race) in &Race::ALL[1..] {
        for kind in [Kind::Base, Kind::Drill] {
            // Its smallest tiles are smaller than on any planet of the game.
            let world = World::of(8, &[Stand { kind, side: 1, unit: None }; 642], [*race; 4]);
            let mut maker = Maker::default();
            city::build(&world, &mut maker);
            for face in &maker.mesh.faces {
                let tile = &world.tiles[usize::from(face.tile)];
                let edge = inset(&tile.outline, -0.02);
                for point in corners(&maker.mesh, face) {
                    let at = [point.at.x, point.at.y, point.at.z].map(f64::from);
                    let (x, y) = (dot(at, tile.ground.x), dot(at, tile.ground.y));
                    let on = |(a, b): ([f64; 2], [f64; 2])| {
                        (b[0] - a[0]) * (y - a[1]) >= (b[1] - a[1]) * (x - a[0])
                    };
                    assert!(sides(&edge).all(on), "{name}, {kind:?}, tile {}", tile.id);
                }
            }
        }
    }
}

#[test]
fn a_sign_stands_above_the_line_of_the_tether() {
    let mut stands = vec![Stand { kind: Kind::Empty, side: 0, unit: None }; 162];
    stands[80] = Stand { kind: Kind::Base, side: 1, unit: None };
    let mut globe = Globe::of(4, stands, [Race::Tether; 4]);
    let up = globe.up(80);
    let (lon, lat) = (f64::from(up.x.atan2(up.z)).to_degrees(), f64::from(up.y.asin()).to_degrees());
    for lower in [0., 25., 45.] {
        let frame = Frame { width: 195, height: 422, above: 60., below: 60., point: 2. };
        globe.paint(View { lon, lat: lat - lower, zoom: 1. }, frame, 0., false, true);
        let ([_, sign], [_, crown]) = (globe.top(80).unwrap(), globe.at(80, 22.).unwrap());
        assert!(sign < crown, "{lower} degrees further down: {sign}, {crown}");
    }
}
