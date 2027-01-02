//! Squads, and the ticks between white tiles.

#[allow(dead_code)]
mod load;

use std::collections::HashSet;

use planet::build::acts::Acts;
use planet::build::materials::Stuff;
use planet::build::mesh::Maker;
use planet::build::moving::Move;
use planet::build::sphere::{Point2, Point3, dot, sides, sphere, sub};
use planet::build::ticks::ticks;
use planet::build::units::{settle, squad, squads};
use planet::build::world::{Dress, Kind, Look, Looks, Pose, Race, Stand, Unit, World};
use planet::build::{city, panels, spires, tower};
use planet::{Frame, Globe, Home, Only, View};

fn open(n: usize) -> World {
    let file = format!("{}/tests/scenes/{n}.state", env!("CARGO_MANIFEST_DIR"));
    load::state(&std::fs::read_to_string(file).unwrap())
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
    stands[front] = Stand { kind: Kind::Empty, side: 1, unit: Some(Unit { rank: 1, pose: Pose::Ready }) };
    let mut globe = Globe::of(4, stands, Looks::default());
    // its pixels, counted from the middle of its tile, which lies far from the middle of the picture
    let mut shape = |step: i32| {
        let view = View { lon: f64::from(step) * 0.1 - 18.8, lat: -48., zoom: 1., roll: 0. };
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
    for (name, race) in Race::ALL {
        let mut globes = [Pose::Ready, Pose::Out { done: false, picture: 2 }].map(|pose| {
            let mut stands = vec![Stand { kind: Kind::Empty, side: 0, unit: None }; 162];
            stands[front] = Stand { kind: Kind::Empty, side: 1, unit: Some(Unit { rank: 3, pose }) };
            Globe::of(4, stands, [race; 4])
        });
        // none of the three stands before another here
        for (lon, lat) in [(0., 0.), (-25., 0.), (25., 0.), (0., -25.), (0., 20.)] {
            for zoom in [0., 0.5, 1.] {
                let view = View { lon, lat, zoom, roll: 0. };
                let [ready, fallen] =
                    globes.each_mut().map(|globe| globe.paint(view, FRAME, 0., false, true));
                // nothing but the heads differs, and no pixel of a fallen one has a tone of the other
                let head = ready.tones.iter().zip(&fallen.tones).filter(|(a, b)| a != b).count();
                // 12 pixels wide from far away as from near
                let disc = 112;
                // where the line of the realm passes behind one it has an edge
                assert!(
                    (3 * disc..3 * (disc + 6)).contains(&head),
                    "{name} from {lon} {lat}, zoom {zoom}: {head}"
                );
            }
        }
    }
}

#[test]
fn cloth_flies_in_one_wind_and_covers_no_head() {
    let mut world = open(4);
    for (id, site) in world.sites.iter_mut().enumerate() {
        (site.kind, site.dress) = (Kind::Empty, Dress::Fortress);
        site.unit = (id % 9 == 0).then_some(Unit { rank: 3, pose: Pose::Ready });
    }
    // the way from the feet of each figure to the end of its scarf
    let scarves = |time: f32, windy: bool| {
        let mut maker = Maker::default();
        squads(&world, &mut maker, &Acts::default().stances(&world, Some(time), windy));
        let scarf = maker.mesh.faces.iter().filter(|face| face.material == Stuff::Blaze.place());
        let mut ends = std::collections::BTreeMap::new();
        for face in scarf {
            let ground = &world.tiles[usize::from(face.tile)].ground;
            for point in &maker.mesh.points[face.first as usize..][..face.count.into()] {
                let way = [point.at - face.mid].map(|p| [p.x, p.y, p.z].map(f64::from))[0];
                let way = [ground.east, ground.north].map(|axis| dot(way, axis));
                let end = ends.entry((face.tile, face.mid.x.to_bits())).or_insert(way);
                if way[0].hypot(way[1]) > end[0].hypot(end[1]) {
                    *end = way;
                }
            }
        }
        ends.into_values().collect::<Vec<_>>()
    };
    let moments = [0., 0.25, 0.5, 0.75].map(|time| scarves(time, true));
    for [east, north] in moments.iter().flatten() {
        // east and a little south, whatever way he looks
        assert!((0.94 * east - 0.34 * north) / east.hypot(*north) > 0.8, "{east:.2} {north:.2}");
    }
    let moved = |a: &[Point2], b: &[Point2]| {
        a.iter().zip(b).map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1])).fold(0., f64::max)
    };
    assert!(moments.windows(2).all(|two| moved(&two[0], &two[1]) > 0.3));
    // from far away only the body breathes
    assert!(moved(&scarves(0., false), &scarves(0.25, false)) < 0.3);

    const FRAME: Frame = Frame { width: 260, height: 563, above: 0., below: 0., point: 2. };
    let front = world.tiles.iter().max_by(|a, b| a.ground.up[2].total_cmp(&b.ground.up[2])).unwrap().id;
    let mut globes = [Pose::Ready, Pose::Out { done: false, picture: 2 }].map(|pose| {
        let mut stands = vec![Stand { kind: Kind::Empty, side: 0, unit: None }; 162];
        stands[front] = Stand { kind: Kind::Empty, side: 1, unit: Some(Unit { rank: 3, pose }) };
        Globe::of(4, stands, [Race::Fortress; 4])
    });
    for picture in 0..12 {
        let time = picture as f32 / 4.;
        let view = View { zoom: 1., ..View::default() };
        let [ready, fallen] = globes.each_mut().map(|globe| globe.paint(view, FRAME, time, false, false));
        let heads = ready.tones.iter().zip(&fallen.tones).filter(|(a, b)| a != b).count();
        assert!(heads >= 3 * 112, "{heads} pixels of the heads are seen in picture {picture}");
    }
}

/// Something of every kind on all tiles, or each on its own between open land, with a squad on every tile.
fn town(n: usize, kinds: &[Kind], looks: Looks, alone: bool, rank: u8) -> (World, Maker) {
    let tiles = sphere(n);
    let mut stands = vec![Stand { kind: Kind::Empty, side: 0, unit: None }; tiles.len()];
    let mut next = 0;
    for tile in &tiles {
        let free = tile.beside.iter().all(|k| stands[*k].kind == Kind::Empty);
        if free || !alone {
            let (kind, side) = (kinds[next % kinds.len()], (next / kinds.len() % 4) as u8 + 1);
            stands[tile.id] = Stand { kind, side, unit: None };
            next += 1;
        }
        stands[tile.id].unit = Some(Unit { rank, pose: Pose::Ready });
    }
    let (mut world, mut maker) = (World::of(n, &stands, looks), Maker::default());
    city::build(&world, &mut maker);
    panels::panels(&world, &mut maker);
    spires::spires(&world, &mut maker);
    tower::towers(&world, &mut maker);
    settle(&mut world, &maker.mesh);
    (world, maker)
}

const HOUSES: [Kind; 4] = [Kind::Base, Kind::Drill, Kind::Tower { high: false }, Kind::Tower { high: true }];
const FIELDS: [Kind; 3] = [Kind::Panels, Kind::Spires, Kind::Panels];
/// The buildings of each race with the units of each: 36 pairs, and basalt twice.
fn pairs() -> impl Iterator<Item = Looks> {
    const TOWNS: [[Race; 4]; 2] = [
        [Race::Basalt, Race::Shell, Race::Saucer, Race::Keep],
        [Race::Basalt, Race::Fortress, Race::Tether, Race::Basalt],
    ];
    let of = |units: Dress| TOWNS.map(|town| town.map(|buildings| Look { buildings, units }));
    Dress::ALL.into_iter().flat_map(move |(_, units)| of(units))
}

/// What flies in the wind.
const CLOTH: [Stuff; 7] = [
    Stuff::Blaze,
    Stuff::Lining,
    Stuff::Crest,
    Stuff::Fold,
    Stuff::Trough,
    Stuff::DarkCrest,
    Stuff::DarkFold,
];

/// The faces of a mesh by tile, seen from near, in the frame of the tile. Cloth may touch a wall and is left out.
fn faces(world: &World, maker: &Maker) -> Vec<Vec<Vec<Point3>>> {
    let mut all = vec![Vec::new(); world.tiles.len()];
    let cloth = CLOTH.map(Stuff::place);
    let there = |face: &&planet::Face| face.only != Only::Far && !cloth.contains(&face.material);
    for face in maker.mesh.faces.iter().filter(there) {
        let ground = &world.tiles[usize::from(face.tile)].ground;
        let points = &maker.mesh.points[face.first as usize..][..face.count.into()];
        let place = |p: &planet::Point| {
            let at = [p.at.x, p.at.y, p.at.z].map(f64::from);
            [dot(at, ground.x), dot(at, ground.y), dot(at, ground.up) - ground.radius]
        };
        all[usize::from(face.tile)].push(points.iter().map(place).collect());
    }
    all
}

/// How high a roof lies over a place; none beside it.
fn roof(face: &[Point3], [x, y]: Point2) -> Option<f64> {
    let beside = |k: usize, at: f64| face.iter().all(|p| p[k] < at) || face.iter().all(|p| p[k] > at);
    if beside(0, x) || beside(1, y) {
        return None;
    }
    let flat: Vec<Point2> = face.iter().map(|p| [p[0], p[1]]).collect();
    let left = |(a, b): (Point2, Point2)| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
    if !sides(&flat).all(|side| left(side) > 1e-6) {
        return None;
    }
    let [a, b] = [1, 2].map(|k| sub(face[k], face[0]));
    let normal = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let away = [x - face[0][0], y - face[0][1]];
    Some(face[0][2] - (normal[0] * away[0] + normal[1] * away[1]) / normal[2])
}

#[test]
fn no_figure_stands_in_a_wall() {
    let towns = [(3, &HOUSES[..], true), (5, &HOUSES, true), (3, &FIELDS, true), (4, &FIELDS, false)];
    let towns = towns.into_iter().flat_map(|town| pairs().map(move |looks| (town, looks)));
    for (((n, kinds, alone), looks), rank) in towns.flat_map(|town| [2, 3].map(|rank| (town, rank))) {
        let (world, ground) = town(n, kinds, looks, alone, rank);
        let mut top = Maker::default();
        squads(&world, &mut top, &Acts::default().stances(&world, None, false));
        let (walls, figures) = (faces(&world, &ground), faces(&world, &top));
        let mut seen = HashSet::new();
        for (id, site) in world.sites.iter().enumerate() {
            let house = kinds == HOUSES
                && !seen.insert(format!(
                    "{:?} {:?} {:?} {} {:.1}",
                    site.race, site.dress, site.kind, site.variant, site.size
                ));
            if house || site.kind == Kind::Empty {
                continue;
            }
            // he stands on or beside a pan, that is no wall
            let floor = if site.kind == Kind::Panels { 1.3 } else { 0.3 };
            let whole = |p: &Point3| p.map(|v| (v * 100.).round() as i32);
            let points: HashSet<[i32; 3]> = figures[id].iter().flatten().map(whole).collect();
            let inside = |p: &&[i32; 3]| {
                let [x, y, z] = p.map(|v| f64::from(v) / 100.);
                z >= floor
                    && walls[id].iter().any(|wall| roof(wall, [x, y]).is_some_and(|high| high > z + 0.05))
            };
            let share = points.iter().filter(inside).count() as f64 / points.len() as f64;
            let place = format!("{n} {id} {:?} {:?} {:?} {}", site.dress, site.race, site.kind, site.variant);
            // in a dense field there is no place with room for each guest
            let most =
                if kinds == FIELDS && Look::from(site.race).units != site.dress { 0.006 } else { 0.002 };
            assert!(share < most, "{place}, rank {rank}: {share:.4}");
        }
    }
}

/// Where the turns of the skin are too close he stands on them.
#[test]
fn nobody_sinks_into_the_skin_of_a_grove() {
    Dress::ALL.into_iter().for_each(|(_, units)| sinks(Home::PEARL, Look { buildings: Race::Shell, units }));
}

#[test]
fn a_squad_stands_on_the_rock() {
    Dress::ALL
        .into_iter()
        .for_each(|(_, units)| sinks(Home::SAND, Look { buildings: Race::Fortress, units }));
}

fn sinks(home: Home, look: Look) {
    let tiles = sphere(4);
    let mut wood = vec![40];
    for rank in [1, 3, 1, 3, 1, 3] {
        let unit = Some(Unit { rank, pose: Pose::Ready });
        let stand = |id: usize| match wood.contains(&id) {
            true => Stand { kind: Kind::Spires, side: 1, unit },
            false => Stand { kind: Kind::Empty, side: 0, unit: None },
        };
        let stands: Vec<Stand> = (0..tiles.len()).map(stand).collect();
        let mut world = World { home, ..World::of(4, &stands, [look; 4]) };
        let (mut grove, mut top) = (Maker::default(), Maker::default());
        spires::spires(&world, &mut grove);
        settle(&mut world, &grove.mesh);
        squads(&world, &mut top, &Acts::default().stances(&world, None, false));
        let (skin, figures) = (faces(&world, &grove), faces(&world, &top));
        for id in &wood {
            let covers = |face: &Vec<Point3>, [x, y, z]: Point3| {
                let most = face.iter().map(|p| p[2]).fold(0., f64::max);
                roof(face, [x, y]).is_some_and(|high| high.min(most) > z + 0.05)
            };
            let points: Vec<&Point3> = figures[*id].iter().flatten().filter(|p| p[2] > 0.3).collect();
            let inside = points.iter().filter(|p| skin[*id].iter().any(|face| covers(face, ***p))).count();
            let share = inside as f64 / points.len() as f64;
            // the round body of the saucer is the widest
            assert!(share < 0.065, "{:?}, tile {id} of {}, rank {rank}: {share:.3}", look.units, wood.len());
        }
        if rank == 3 {
            wood = wood.iter().flat_map(|id| [&tiles[*id].beside[..], &[*id]].concat()).collect();
            wood.sort_unstable();
            wood.dedup();
        }
    }
}

type Body<'a> = Vec<&'a Vec<Point3>>;

/// Faces that share corners.
fn bodies(faces: &[Vec<Point3>]) -> Vec<Body<'_>> {
    let key = |p: &Point3| p.map(|v| (v * 1e3).round() as i64);
    let mut bodies: Vec<(HashSet<[i64; 3]>, Body)> = Vec::new();
    for face in faces {
        let mut one = (face.iter().map(key).collect::<HashSet<_>>(), vec![face]);
        let (touch, rest): (Vec<_>, Vec<_>) =
            bodies.into_iter().partition(|(keys, _)| !keys.is_disjoint(&one.0));
        for (keys, faces) in touch {
            one.0.extend(keys);
            one.1.extend(faces);
        }
        bodies = rest;
        bodies.push(one);
    }
    bodies.into_iter().map(|(_, faces)| faces).collect()
}

/// Whether a point is above the lowest of a body and below its skin.
fn holds(body: &Body, [x, y, z]: Point3) -> bool {
    let low = body.iter().flat_map(|face| face.iter()).map(|p| p[2]).fold(f64::MAX, f64::min);
    z > low && body.iter().any(|face| roof(face, [x, y]).is_some_and(|high| high > z + 0.05))
}

#[test]
fn nobody_stands_in_a_mushroom_or_a_splinter() {
    let tiles = sphere(4);
    let near = |ids: &[usize]| ids.iter().flat_map(|id| tiles[*id].beside.clone()).collect::<Vec<_>>();
    let wood = near(&near(&[40]));
    let unit = Some(Unit { rank: 3, pose: Pose::Ready });
    let stand = |id: usize| match wood.contains(&id) {
        true => Stand { kind: Kind::Spires, side: 1, unit },
        false => Stand { kind: Kind::Empty, side: 0, unit: None },
    };
    let stands: Vec<Stand> = (0..tiles.len()).map(stand).collect();
    for ((name, race), home) in
        Race::ALL.into_iter().flat_map(|race| [Home::MOSS, Home::LAVA].map(|home| (race, home)))
    {
        let mut world = World { home, ..World::of(4, &stands, [race; 4]) };
        let (mut caps, mut top) = (Maker::default(), Maker::default());
        spires::spires(&world, &mut caps);
        settle(&mut world, &caps.mesh);
        squads(&world, &mut top, &Acts::default().stances(&world, None, false));
        let (caps, figures) = (faces(&world, &caps), faces(&world, &top));
        for id in &wood {
            let caps = bodies(&caps[*id]);
            let points: Vec<&Point3> = figures[*id].iter().flatten().filter(|p| p[2] > 0.3).collect();
            let inside = points.iter().filter(|p| caps.iter().any(|cap| holds(cap, ***p))).count();
            let share = inside as f64 / points.len() as f64;
            assert!(share < 0.07, "{home:?}, {name} on tile {id}: {share:.3}");
        }
    }
}

#[test]
fn two_squads_stay_two() {
    let kinds = [&HOUSES[..], &FIELDS, &[Kind::Empty]].concat();
    for looks in pairs() {
        let (world, _) = town(5, &kinds, looks, false, 3);
        let feet = |id: usize| squad(&world, id).map(|feet| world.tiles[id].ground.at(feet.at));
        for tile in &world.tiles {
            for (a, b) in
                tile.beside.iter().flat_map(|k| feet(*k)).flat_map(|a| feet(tile.id).map(|b| (a, b)))
            {
                let [x, y, z] = sub(a, b);
                let apart = (x * x + y * y + z * z).sqrt();
                let site = &world.sites[tile.id];
                assert!(
                    apart > 3.2,
                    "{} {:?} {:?} {:?}: {apart:.1}",
                    tile.id,
                    site.kind,
                    site.race,
                    site.dress
                );
            }
        }
    }
}

#[test]
fn every_head_is_seen_from_above_and_from_the_south() {
    const NECK: f64 = 8.1;
    for (pitch, looks) in
        [90_f64, 62.].into_iter().flat_map(|pitch| pairs().map(move |looks| (pitch.to_radians(), looks)))
    {
        let (world, ground) = town(5, &HOUSES, looks, true, 3);
        let walls = faces(&world, &ground);
        for (id, site) in world.sites.iter().enumerate() {
            for feet in squad(&world, id) {
                let hidden = (1..80).map(|step| f64::from(step) * 0.25).any(|far| {
                    let south = far * pitch.cos();
                    // to the south in the frame of a tile
                    let at = [feet.at[0] + south * 0.5, feet.at[1] - south * 0.75_f64.sqrt()];
                    let high = walls[id].iter().filter_map(|face| roof(face, at)).fold(0., f64::max);
                    high > feet.at[2] + NECK + far * pitch.sin()
                });
                assert!(!hidden, "{id} {:?} {:?} {:?} {}", site.race, site.dress, site.kind, site.variant);
            }
        }
    }
}

#[test]
fn a_squad_moves_over_ground_that_is_not_drawn_again() {
    const FRAME: Frame = Frame { width: 260, height: 563, above: 0., below: 0., point: 2. };
    const VIEW: View = View { lon: 0., lat: -20., zoom: 1., roll: 0. };
    let state = open(4);
    let front = state.tiles.iter().max_by(|a, b| a.ground.up[2].total_cmp(&b.ground.up[2])).unwrap().id;
    let with = |pose| -> Vec<Stand> {
        let unit = |id| (id == front).then_some(Unit { rank: 2, pose });
        let stand = |(id, _)| Stand { kind: Kind::Empty, side: 1, unit: unit(id) };
        state.tiles.iter().enumerate().map(stand).collect()
    };
    let globe = |pose| Globe::of(4, with(pose), Looks::default());
    let mut moves = globe(Pose::Ready);
    let paint = |globe: &mut Globe, time: f32| globe.paint(VIEW, FRAME, time, true, false);
    let mut shown = Vec::new();
    for beat in 0..84 {
        let time = beat as f32 / 12.;
        let now = paint(&mut moves, time);
        assert!(now == paint(&mut globe(Pose::Ready), time), "picture {beat} is that of a new planet");
        shown.push(now);
    }
    assert!(shown.windows(2).filter(|two| two[0] != two[1]).count() > 40);

    // on his knees half a second later, and at once if nothing may move
    let still = |globe: &mut Globe| globe.paint(VIEW, FRAME, 0., true, true);
    let done = still(&mut globe(Pose::Done));
    let ready = still(&mut globe(Pose::Ready));
    moves.show(with(Pose::Done), Default::default());
    let kneels = (0..12).find(|beat| {
        let time = 8. + *beat as f32 / 12.;
        paint(&mut moves, time) == paint(&mut globe(Pose::Done), time)
    });
    assert!(matches!(kneels, Some(8..=10)), "{kneels:?}");
    moves.show(with(Pose::Ready), Default::default());
    assert!(still(&mut moves) == ready);
    moves.show(with(Pose::Done), Default::default());
    assert!(still(&mut moves) == done);
}

#[test]
fn a_head_is_seen_on_land_that_is_just_taken() {
    const FRAME: Frame = Frame { width: 260, height: 563, above: 0., below: 0., point: 2. };
    let tiles = open(4).tiles;
    let front = tiles.iter().max_by(|a, b| a.ground.up[2].total_cmp(&b.ground.up[2])).unwrap().id;
    let mut stands = vec![Stand { kind: Kind::Empty, side: 0, unit: None }; 162];
    stands[front] = Stand { kind: Kind::Empty, side: 1, unit: Some(Unit { rank: 1, pose: Pose::Ready }) };
    let mut globe = Globe::of(4, stands.clone(), Looks::default());
    globe.play(stands, Default::default(), vec![Move::Claim { at: front, share: 1. }]);
    let view = View { zoom: 1., ..View::default() };
    let picture = globe.paint(view, FRAME, 0., false, true);
    let [x, y] = globe.top(front).unwrap();
    // the topmost head, over which there is nothing but red
    let above =
        (y - 2..=y).flat_map(|y| (x - 30..=x + 30).map(move |x| y as usize * picture.width + x as usize));
    let edge = above.filter(|i| picture.tones[*i] == kit::Tone::Night).count();
    assert!(edge >= 3, "{edge} pixels");
}

#[test]
fn the_wind_stops_with_still_and_goes_on_from_there() {
    let sea = |id: usize| Stand {
        kind: if id.is_multiple_of(3) { Kind::Spires } else { Kind::Sea },
        side: 0,
        unit: None,
    };
    let stands = (0..sphere(4).len()).map(sea).collect();
    let mut globe = Globe::at_home(Home::MOOR, 4, stands, [Race::Tether; 4]);
    let view = View::default();
    let frame = Frame { width: 200, height: 200, above: 0., below: 0., point: 2. };
    let mut paint = |time: f32, still: bool| globe.paint(view, frame, time, !still, still).tones;
    let blows = [0., 0.1, 0.2].map(|time| paint(time, false));
    assert!(blows[0] != blows[1] && blows[1] != blows[2]);
    let rests = [30., 40.].map(|time| paint(time, true));
    assert!(rests.iter().all(|rest| *rest == blows[2]));
    assert!(paint(50., false) == blows[2], "after a rest it does not jump");
    assert!(paint(50.1, false) != blows[2]);
}
