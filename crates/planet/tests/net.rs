//! The net of wires: one piece of light on the ground for each realm, without a loose end.

#[allow(dead_code)]
mod load;

use std::collections::{HashMap, HashSet};

use planet::build::chance::Random;
use planet::build::materials::Stuff;
use planet::build::mesh::Maker;
use planet::build::net::{self, Net};
use planet::build::sphere::{Tile, sphere};
use planet::build::world::{Kind, Site, Stand, World};
use planet::build::{city, panels, tower};
use planet::{Mesh, Only, Vec3};

const SIZES: std::ops::RangeInclusive<usize> = 2..=8;

/// Four sides with some land each: panels, drills, spires, and one base in every realm.
fn random(tiles: &[Tile], n: usize, chance: &mut Random) -> Vec<Stand> {
    let mut one_of = |count: usize| (chance.draw() * count as f64) as usize;
    let mut stands = vec![Stand { kind: Kind::Sea, side: 0, unit: None }; tiles.len()];
    let empty = one_of(8);
    for side in 1..=4 {
        let mut own = vec![one_of(tiles.len())];
        for _ in 0..3 + one_of(tiles.len() / 4) {
            let beside = &tiles[own[one_of(own.len())]].beside;
            own.push(beside[one_of(beside.len())]);
        }
        for id in own {
            let tower = Kind::Tower { high: one_of(2) == 1 };
            let kinds = [Kind::Drill, Kind::Panels, Kind::Panels, Kind::Spires, tower];
            let kind = kinds.get(one_of(kinds.len() + empty)).copied().unwrap_or(Kind::Empty);
            stands[id] = Stand { kind, side, unit: None };
        }
    }
    let world = World::new(n, &stands);
    let mut seen = HashSet::new();
    for id in 0..tiles.len() {
        if world.sites[id].kind != Kind::Sea && !seen.contains(&id) {
            let realm = world.realm(id);
            let place = realm.iter().find(|id| world.sites[**id].kind != Kind::Spires);
            stands[*place.unwrap_or(&id)].kind = Kind::Base;
            seen.extend(realm);
        }
    }
    stands
}

/// The tiles the light of a base can reach: its own land without spires.
fn reach(world: &World, base: usize) -> Vec<usize> {
    let own = |id: &usize| {
        let Site { kind, side, .. } = world.sites[*id];
        side == world.sites[base].side && !matches!(kind, Kind::Sea | Kind::Spires)
    };
    let (mut all, mut next) = (vec![base], 0);
    while next < all.len() {
        for id in &world.tiles[all[next]].beside {
            if own(id) && !all.contains(id) {
                all.push(*id);
            }
        }
        next += 1;
    }
    all
}

/// An end of some wires.
struct End {
    at: Vec3,
    /// The tile and the side of each of its wires.
    wires: Vec<(usize, u8)>,
    /// Another end of the same piece, or itself.
    piece: usize,
}

/// The wires of one of the two drawings as points and what joins them.
struct Wires {
    ids: HashMap<[i32; 3], usize>,
    points: Vec<End>,
}

impl Wires {
    fn new(mesh: &Mesh, only: Only) -> Self {
        let mut wires = Self { ids: HashMap::new(), points: Vec::new() };
        for line in
            mesh.lines.iter().filter(|line| line.net && (line.only == Only::Both || line.only == only))
        {
            let [a, b] = line.ends.map(|end| wires.id(end));
            wires.points[a].wires.push((line.tile.into(), line.side));
            wires.points[b].wires.push((line.tile.into(), line.side));
            let (a, b) = (wires.piece(a), wires.piece(b));
            wires.points[a].piece = b;
        }
        wires
    }

    fn id(&mut self, at: Vec3) -> usize {
        let key = [at.x, at.y, at.z].map(|v| (v * 100.).round() as i32);
        *self.ids.entry(key).or_insert_with(|| {
            self.points.push(End { at, wires: Vec::new(), piece: self.points.len() });
            self.points.len() - 1
        })
    }

    fn piece(&self, mut id: usize) -> usize {
        while self.points[id].piece != id {
            id = self.points[id].piece;
        }
        id
    }
}

fn built(world: &World) -> Mesh {
    let mut maker = Maker::default();
    city::build(world, &mut maker);
    panels::panels(world, &mut maker);
    tower::towers(world, &mut maker);
    net::build(world, &mut maker);
    maker.mesh
}

/// Where the light of the houses touches the ground, or a lit rock stands on it.
fn feet(mesh: &Mesh, only: Only) -> Vec<Vec3> {
    let shown = |other: Only| other == Only::Both || other == only;
    let lights = mesh.lines.iter().filter(|line| !line.net && shown(line.only)).flat_map(|line| line.ends);
    let lit = [Stuff::Glow, Stuff::Fault, Stuff::Core].map(Stuff::place);
    let rocks = mesh.faces.iter().filter(|face| shown(face.only) && lit.contains(&face.material));
    let corners = rocks.flat_map(|face| &mesh.points[face.first as usize..][..usize::from(face.count)]);
    lights.chain(corners.map(|point| point.at)).collect()
}

fn check(world: &World, mesh: &Mesh, what: &str) {
    for only in [Only::Near, Only::Far] {
        let (wires, feet) = (Wires::new(mesh, only), feet(mesh, only));
        for base in (0..world.tiles.len()).filter(|id| world.sites[*id].kind == Kind::Base) {
            let what = format!("{what}, {only:?}, base {base}");
            let reach = reach(world, base);
            // The light goes past a tower, or to its foot if that lies in its way.
            let house = |id: &usize| !matches!(world.sites[*id].kind, Kind::Empty | Kind::Tower { .. });
            let lone = reach.iter().filter(|id| house(id)).count() == 1;
            let mut pieces = HashSet::new();
            for id in &reach {
                let own = (*id, world.sites[base].side);
                let on: Vec<usize> =
                    (0..wires.points.len()).filter(|k| wires.points[*k].wires.contains(&own)).collect();
                let panels = world.sites[*id].kind == Kind::Panels;
                assert!(lone || panels || !house(id) || !on.is_empty(), "{what}: no light on {id}");
                pieces.extend(on.iter().map(|k| wires.piece(*k)));
                let ends = on.iter().map(|k| &wires.points[*k]).filter(|end| end.wires.len() == 1);
                let foot = |at: &Vec3| feet.iter().any(|foot| (*foot - *at).length() < 0.8);
                match world.sites[*id].kind {
                    Kind::Panels => ends.for_each(|End { at, .. }| {
                        let gates = world.sites[*id].gates.iter().map(|k| middle(&world.tiles[*id], *k));
                        let left = gates.filter(|gate| (*gate - *at).length() < 0.2).count();
                        assert_eq!(left, 0, "{what}: a wire stops before the panels on {id}");
                    }),
                    Kind::Empty => assert_eq!(ends.count(), 0, "{what}: a loose end on {id}"),
                    Kind::Tower { .. } => {
                        let ends: Vec<_> = ends.collect();
                        // The light of panels beside it may cut a corner of its tile.
                        let most = usize::from(!world.sites[*id].gates.is_empty());
                        assert_eq!(ends.len(), most, "{what}: ends at the tower on {id}");
                        assert!(ends.iter().all(|End { at, .. }| foot(at)), "{what}: a loose end on {id}");
                    }
                    _ => {
                        let ends: Vec<_> = ends.collect();
                        assert!(ends.iter().all(|End { at, .. }| foot(at)), "{what}: a loose end on {id}");
                        assert!(lone || ends.len() == 1, "{what}: {} wires at the foot on {id}", ends.len());
                    }
                }
            }
            assert!(pieces.len() == 1 || lone, "{what}: {} pieces of light", pieces.len());
        }
    }
}

fn middle(tile: &Tile, k: usize) -> Vec3 {
    let (a, b) = (tile.outline[k], tile.outline[(k + 1) % tile.outline.len()]);
    let [x, y, z] = tile.ground.at([(a[0] + b[0]) / 2., (a[1] + b[1]) / 2., 0.]);
    Vec3::new(x as f32, y as f32, z as f32)
}

/// The borders the light crosses.
fn crossed(world: &World) -> HashSet<[usize; 2]> {
    let of = |tile: &Tile| {
        let gates = world.sites[tile.id].gates.iter().map(|k| tile.beside[*k]);
        gates.map(|other| [tile.id.min(other), tile.id.max(other)]).collect::<Vec<_>>()
    };
    world.tiles.iter().flat_map(of).collect()
}

#[test]
fn a_realm_has_one_piece_of_light() {
    let states = 43;
    std::thread::scope(|scope| {
        for n in SIZES {
            scope.spawn(move || {
                let (tiles, mut chance) = (sphere(n), Random(n as u32));
                for state in 0..states {
                    let stands = random(&tiles, n, &mut chance);
                    let (mut net, mut world) = (Net::default(), World::new(n, &stands));
                    net.plan(&mut world);
                    let what = format!("planet {n}, state {state}");
                    check(&world, &built(&world), &what);
                    change(&mut net, &world, stands, &mut chance, &what);
                }
            });
        }
    });
}

/// One tile of land changes: spires grow, or a drill, panels or nothing stands there now.
fn change(net: &mut Net, old: &World, mut stands: Vec<Stand>, chance: &mut Random, what: &str) {
    let free = |id: &usize| !matches!(old.sites[*id].kind, Kind::Sea | Kind::Base);
    let free: Vec<usize> = (0..stands.len()).filter(free).collect();
    let mut one_of = |count: usize| (chance.draw() * count as f64) as usize;
    if free.is_empty() {
        return;
    }
    let id = free[one_of(free.len())];
    stands[id].kind = [Kind::Spires, Kind::Drill, Kind::Panels, Kind::Empty][one_of(4)];
    let mut world = World::new(old.n, &stands);
    net.plan(&mut world);
    // Spires can cut a realm in two, and then its parts have one base: that is not this test's.
    check(&world, &built(&world), &format!("{what}, changed"));
    let (before, after) = (crossed(old), crossed(&world));
    match (old.sites[id].kind, stands[id].kind) {
        (Kind::Drill, Kind::Empty) => assert!(after.is_subset(&before), "{what}: new wires without {id}"),
        (Kind::Empty, Kind::Spires) if old.sites[id].gates.is_empty() => {
            assert_eq!(after, before, "{what}: spires on {id} are in no way");
        }
        _ => {}
    }
    for k in (0..stands.len()).filter(|k| *k != id && stands[*k].kind == Kind::Drill) {
        if world.sites[k].gates == old.sites[k].gates {
            assert_eq!(world.sites[k].variant, old.sites[k].variant, "{what}: drill {k} looks different");
        }
    }
}
