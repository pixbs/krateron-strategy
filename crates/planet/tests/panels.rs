//! Fields of panels beside those of the original, and fields it never had.

#[allow(dead_code)]
mod load;

use planet::build::materials::Stuff;
use planet::build::mesh::Maker;
use planet::build::panels::panels;
use planet::build::sphere::{Tile, add, mul, sphere, tile_at};
use planet::build::world::{Kind, Race, Stand, World};
use planet::{Face, Mesh, Only, Painter, Scene, Vec3};

fn read(name: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scenes").join(name)).unwrap()
}

/// Our panels of a planet, all that the original built, and where its panels begin.
fn open(n: usize) -> (Mesh, load::World, usize) {
    let pan = |material: u8| material == Stuff::Melt.place() || material == Stuff::Algae.place();
    let world = load::state(&String::from_utf8(read(&format!("{n}.state"))).unwrap());
    let mut maker = Maker::default();
    panels(&world, &mut maker);
    let theirs = load::world(&read(&format!("{n}.mesh")));
    // From far away the original leaves some fields of one tile without light, or without anything. Ours never are.
    let (faces, lines) = (&theirs.layers[0].faces, &theirs.layers[0].lines);
    for tile in world.zones.iter().filter(|zone| zone.tiles.len() == 1).map(|zone| zone.tiles[0] as u16) {
        if !lines.iter().any(|line| line.field && line.net && line.tile == tile && line.only == Only::Far) {
            maker.mesh.lines.retain(|line| line.tile != tile || line.only != Only::Far);
        }
        if !faces.iter().any(|face| face.tile == tile && face.only == Only::Far && pan(face.material)) {
            maker.mesh.faces.retain(|face| face.tile != tile || face.only != Only::Far);
        }
    }
    let first = theirs.layers[0].faces.iter().position(|face| pan(face.material)).unwrap();
    (maker.mesh, theirs, first)
}

#[test]
fn fields_equal_the_original() {
    for n in [2, 3, 4, 6] {
        let (ours, theirs, first) = open(n);
        let theirs = &theirs.layers[0];
        let mut last = None;
        for (k, (a, b)) in ours.faces.iter().zip(&theirs.faces[first..]).enumerate() {
            let what = format!("planet {n}, face {k}");
            assert_eq!(
                (a.material, a.tile, a.only, a.count),
                (b.material, b.tile, b.only, b.count),
                "{what}"
            );
            assert!((a.mid - b.mid).length() < 1e-3, "{what}: its light");
            let whole = last.replace(a.number) == Some(a.number);
            assert_eq!(whole, k > 0 && theirs.faces[first + k - 1].number == b.number, "{what}: its number");
            for i in 0..u32::from(a.count) {
                let (p, q) = (ours.points[(a.first + i) as usize], theirs.points[(b.first + i) as usize]);
                assert!(
                    (p.at - q.at).length() < 1e-3 && (p.height - q.height).abs() < 3e-3,
                    "{what}, point {i}"
                );
            }
        }
        let lines: Vec<_> = theirs.lines.iter().filter(|line| line.field && line.net).collect();
        assert_eq!(ours.lines.len(), lines.len(), "planet {n}: lines");
        for (k, (a, b)) in ours.lines.iter().zip(lines).enumerate() {
            let what = format!("planet {n}, line {k}");
            assert_eq!((a.tile, a.side, a.only), (b.tile, b.side, b.only), "{what}");
            assert!((0..2).all(|i| (a.ends[i] - b.ends[i]).length() < 1e-3), "{what}");
        }
    }
}

#[test]
fn pictures_with_our_fields_equal_the_original() {
    for n in [2, 3, 4, 6] {
        let (ours, mut theirs, first) = open(n);
        let layer = &mut theirs.layers[0];
        let shift = layer.points.len() as u32;
        let number = layer.faces[first].number - ours.faces[0].number;
        layer.points.extend(&ours.points);
        for (k, face) in ours.faces.iter().enumerate() {
            let number = if face.number > 0 { face.number + number } else { 0 };
            layer.faces[first + k] = Face { first: face.first + shift, number, ..*face };
        }
        let lines = layer.lines.iter_mut().filter(|line| line.field && line.net);
        lines.zip(&ours.lines).for_each(|(theirs, ours)| *theirs = *ours);
        for name in ["whole", "close"] {
            let shot = load::shot(&read(&format!("{n}-{name}.view")));
            let (camera, detail) = load::stand(&shot, &theirs.planet);
            let [ground, sea, top] = &theirs.layers;
            let layers = [ground, sea, top];
            let (planet, time, glow) = (&theirs.planet, shot.time, shot.glow);
            let mut painter = Painter::default();
            let picture =
                painter.draw(&Scene { planet, layers, camera: &camera, detail: &detail, time, glow });
            let differ = picture.tones.iter().zip(&shot.tones).filter(|(a, b)| **a as u8 != **b).count();
            let differ = 100. * differ as f64 / shot.tones.len() as f64;
            assert!(
                differ <= load::limit(name),
                "{n}-{name}: {differ:.3} % of the pixels differ from the original"
            );
        }
    }
}

/// A planet with one field of so many tiles of a race, from one of them outwards, and the middle of a border that a wire crosses.
fn field(n: usize, from: usize, count: usize, race: Race) -> (World, Vec3) {
    let mut stands = vec![Stand { kind: Kind::Empty, side: 1, unit: None }; 10 * n * n + 2];
    stands[from].kind = Kind::Panels;
    let around = World::new(n, &stands).realm(from);
    around[..count].iter().for_each(|id| stands[*id].kind = Kind::Panels);
    let mut world = World::of(n, &stands, [race; 4]);
    let last = around[count - 1];
    let border = world.tiles[last].beside.iter().position(|id| world.sites[*id].kind == Kind::Empty).unwrap();
    world.sites[last].gates.push(border);
    let Tile { outline, ground, .. } = &world.tiles[last];
    let mid = mul(add(outline[border], outline[(border + 1) % outline.len()]), 0.5);
    let [x, y, z] = ground.at([mid[0], mid[1], 0.]);
    (world, Vec3::new(x as f32, y as f32, z as f32))
}

#[test]
fn fields_of_every_size_can_be_drawn() {
    for n in [3, 4, 6] {
        let tiles = sphere(n);
        let corner = tiles.iter().position(|tile| tile.beside.len() == 5).unwrap();
        let high = |id: &usize| tiles[*id].ground.up[1];
        let pole = (0..tiles.len()).max_by(|a, b| high(a).total_cmp(&high(b))).unwrap();
        let races = Race::ALL.map(|(_, race)| race);
        let fields = [corner, pole].into_iter().flat_map(|from| [1, 2, 5, 20].map(|count| (from, count)));
        for ((from, count), race) in fields.flat_map(|field| races.map(|race| (field, race))) {
            let what = format!("{race:?} on planet {n}, {count} tiles from {from}");
            let (world, border) = field(n, from, count, race);
            let mut maker = Maker::default();
            panels(&world, &mut maker);
            let Mesh { faces, lines, points, .. } = &maker.mesh;
            assert!(points.iter().all(|p| p.at.length().is_finite()), "{what}");
            for p in points.iter().filter(|_| race != Race::Basalt) {
                let under = tile_at(&world.tiles, [p.at.x, p.at.y, p.at.z].map(f64::from), None);
                assert_eq!(world.sites[under.id].kind, Kind::Panels, "{what}: a piece ends outside");
            }
            for (id, site) in world.sites.iter().enumerate() {
                let near = faces.iter().any(|face| usize::from(face.tile) == id && face.only == Only::Near);
                assert_eq!(near, site.kind == Kind::Panels, "{what}: pans on {id}");
            }
            for only in [Only::Near, Only::Far] {
                let gate = |p: &Vec3| (*p - border).length() < 0.1;
                let there = lines.iter().any(|line| line.only == only && line.ends.iter().any(gate));
                assert!(there, "{what}: the light reaches the border, {only:?}");
            }
        }
    }
}
