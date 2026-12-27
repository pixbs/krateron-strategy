//! Our pictures beside those of the original, `art/planet-js`, taken with the same meshes, view and time.

#[allow(dead_code)]
mod load;

use std::path::Path;
use std::sync::LazyLock;

use load::{Shot, World, shot, stand, world};
use planet::{Colour, Drawing, Mesh, Painter, Scene, Stamp};

/// Pixels that may differ, in per cent. Without any shadow a picture differs by .16 to .57, so 1 would prove nothing.
const LIMIT: f64 = 0.05;

fn open(name: &str) -> (World, Shot) {
    let file = |name: String| {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scenes");
        std::fs::read(folder.join(name)).unwrap()
    };
    let (size, _) = name.split_once('-').unwrap();
    (world(&file(format!("{size}.mesh"))), shot(&file(format!("{name}.view"))))
}

/// Draws a scene of the original; `then` gets the painter and how many pixels differ, in per cent.
fn draw(name: &str, then: impl FnOnce(&Painter, f64)) {
    let (world, shot) = open(name);
    let (camera, detail) = stand(&shot, &world.planet);
    assert_eq!(detail.near, shot.near, "{name}: other tiles are drawn for near");
    let [ground, sea, top] = &world.layers;
    let scene = Scene {
        planet: &world.planet,
        layers: [ground, sea, top],
        camera: &camera,
        detail: &detail,
        time: shot.time,
        glow: shot.glow,
    };
    let mut painter = Painter::default();
    let picture = painter.draw(&scene);
    let differ = picture.tones.iter().zip(&shot.tones).filter(|(a, b)| **a as u8 != **b).count();
    then(&painter, 100. * differ as f64 / shot.tones.len() as f64);
}

#[test]
fn pictures_equal_the_original() {
    let names = [
        "2-whole", "2-close", "3-whole", "3-close", "4-whole", "4-close", "6-whole", "6-wide", "6-change",
        "6-close",
    ];
    for name in names {
        draw(name, |_, differ| {
            println!("{name}: {differ:.3} %");
            assert!(differ <= LIMIT, "{name}: {differ:.3} % of the pixels differ from the original");
        });
    }
}

#[test]
fn a_tap_finds_the_tile_under_it() {
    let (world, shot) = open("2-whole");
    draw("2-whole", |painter, _| {
        assert_eq!(painter.pick(3, 3), None, "the sky");
        assert_eq!(painter.pick(-1, 900), None, "outside the picture");
        let (camera, _) = stand(&shot, &world.planet);
        let high = |id: &usize| world.planet.tiles[*id].up.dot(camera.toward);
        let nearest = (0..42).max_by(|a, b| high(a).total_cmp(&high(b))).unwrap();
        assert_eq!(painter.pick(240, 150), Some(nearest as u16), "the middle of the picture");
    });
}

#[test]
fn a_stamp_is_there_by_day_and_night_but_not_behind_the_planet() {
    static STONE: LazyLock<Drawing> =
        LazyLock::new(|| Drawing { from: [0, 6], width: 1, pixels: vec![Some(Colour::Glacier)] });
    let (world, shot) = open("4-whole");
    let (camera, detail) = stand(&shot, &world.planet);
    let [ground, sea, _] = &world.layers;
    let mut painter = Painter::default();
    let mut draw = |stamps| {
        let top = Mesh { stamps, ..Mesh::default() };
        let layers = [ground, sea, &top];
        painter.draw(&Scene {
            planet: &world.planet,
            layers,
            camera: &camera,
            detail: &detail,
            time: 0.,
            glow: false,
        })
    };
    let bare = draw(Vec::new());
    let mut seen = [0; 2];
    for (id, tile) in world.planet.tiles.iter().enumerate() {
        let picture = draw(vec![Stamp { at: tile.mid, tile: id as u16, near: &STONE, far: &STONE }]);
        let there = picture.tones != bare.tones;
        let front = tile.up.dot((camera.eye - tile.mid).unit()) > 0.;
        assert!(front || !there, "tile {id} lies behind the planet");
        seen[usize::from(tile.up.dot(camera.sun) < 0.15)] += usize::from(there);
    }
    assert!(seen.iter().all(|count| *count > 0), "by day and by night: {seen:?}");
}
