//! The planets for looking at the homes of the races: `homes.rs` makes pictures of them, `viewer.rs` a page.

use planet::build::chance::noise3;
use planet::build::sphere::{Tile, sphere, tile_at};
use planet::build::world::{Kind, Pose, Race, Stand, Unit};
use planet::{Globe, Home};

pub const N: usize = 4;

/// In the order of `Home::ALL`.
pub const RACES: [Race; 6] =
    [Race::Basalt, Race::Shell, Race::Saucer, Race::Keep, Race::Fortress, Race::Tether];

/// What lies around a place, in degrees to the east and to the north: a side and what it built.
const MAP: &[(f64, f64, u8, Kind, u8)] = &[
    // the race: a base, a drill, a field of three, a unit
    (4., 27., 4, Kind::Base, 0),
    (-14., 14., 4, Kind::Drill, 0),
    (24., 28., 4, Kind::Panels, 0),
    (14., 44., 4, Kind::Panels, 0),
    (36., 42., 4, Kind::Panels, 0),
    (30., 12., 4, Kind::Empty, 2),
    (10., 10., 4, Kind::Empty, 0),
    // basalt
    (-26., -36., 1, Kind::Base, 0),
    (-4., -38., 1, Kind::Drill, 0),
    (-12., -22., 1, Kind::Panels, 0),
    (-32., -54., 1, Kind::Panels, 0),
    (-34., -20., 1, Kind::Empty, 1),
    // woods
    (36., -6., 0, Kind::Spires, 0),
    (52., -2., 0, Kind::Spires, 0),
    (28., -22., 0, Kind::Spires, 0),
    (46., -20., 0, Kind::Spires, 0),
    (62., -16., 0, Kind::Spires, 0),
    (-42., 30., 0, Kind::Spires, 0),
    (-30., 46., 0, Kind::Spires, 0),
    (-58., 40., 0, Kind::Spires, 0),
    // open land
    (-20., 30., 0, Kind::Empty, 0),
    (-8., 46., 0, Kind::Empty, 0),
    (-34., 14., 0, Kind::Empty, 0),
    (0., -6., 0, Kind::Empty, 0),
    (18., -8., 0, Kind::Empty, 0),
    (8., -22., 0, Kind::Empty, 0),
    (20., -38., 0, Kind::Empty, 0),
    (0., -56., 0, Kind::Empty, 0),
    (30., -56., 0, Kind::Empty, 0),
    (56., 20., 0, Kind::Empty, 0),
    (-66., -30., 0, Kind::Empty, 0),
    (-70., -10., 0, Kind::Empty, 0),
];

/// A second realm of the race on the far side, and one of basalt.
const BEHIND: [(f64, f64, u8, Kind); 7] = [
    (176., 24., 4, Kind::Base),
    (194., 14., 4, Kind::Drill),
    (160., 12., 4, Kind::Panels),
    (166., 38., 4, Kind::Panels),
    (-150., -28., 1, Kind::Base),
    (-134., -18., 1, Kind::Panels),
    (-166., -34., 1, Kind::Drill),
];

fn place(tiles: &[Tile], east: f64, north: f64) -> usize {
    let [a, b] = [east, north].map(f64::to_radians);
    tile_at(tiles, [b.cos() * a.sin(), b.sin(), b.cos() * a.cos()], None).id
}

/// One planet for all races, so that only the style differs.
pub fn globe(n: usize, home: Home, race: Race) -> Globe {
    let (stands, races) = stands(n, race);
    Globe::at_home(home, n, stands, races)
}

/// What stands on it, and the race of each side.
pub fn stands(n: usize, race: Race) -> (Vec<Stand>, [Race; 4]) {
    let tiles = sphere(n);
    let mut stands = vec![Stand { kind: Kind::Sea, side: 0, unit: None }; tiles.len()];
    for &(east, north, side, kind, rank) in MAP {
        let at = place(&tiles, east, north);
        let unit = (rank > 0).then_some(Unit { rank, pose: Pose::Ready });
        stands[at] = Stand { kind, side, unit };
    }
    // Behind the horizon chance lays out the rest, so that there is something to see all around.
    for (tile, stand) in tiles.iter().zip(&mut stands).filter(|(tile, _)| tile.ground.up[2] < 0.12) {
        let noise = |size: f64, seed| noise3(tile.ground.up.map(|v| v * size), seed);
        stand.kind = match (noise(2.1, 7), noise(3.3, 12)) {
            (land, _) if land < 0.47 => Kind::Sea,
            (_, wood) if wood > 0.58 => Kind::Spires,
            _ => Kind::Empty,
        };
    }
    for (east, north, side, kind) in BEHIND {
        stands[place(&tiles, east, north)] = Stand { kind, side, unit: None };
    }
    (stands, [Race::Basalt, race, race, race])
}
