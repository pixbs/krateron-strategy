//! Squads: three figures each, solids. `shapes/squads.txt` is made from `art/source/squads/figure.json` by `shapes.py`
//! beside it: a line for each face with its tone, its part, the ranks that have it, and its points in pixels of the main
//! picture: forward, to his left, up; a fourth number says how much a point goes with the foot or the hand, if not all of
//! the way. `acts.rs` moves the parts. The other files there are the same for the five races, from
//! `art/source/races/squads`.

use std::collections::HashMap;
use std::sync::LazyLock;

use super::acts::{Part, Stance, fold};
use super::city::seen;
use super::materials::Stuff;
use super::mesh::{Maker, Top};
use super::sphere::{self, Ground, Point2, Point3, add, length, lerp, mul, sides, sub};
use super::world::{Dress, Kind, Pose, Race, World};
use crate::maths::{cos, sin};
use crate::{Head, Mesh, Only, Point};

/// Cosine and sine of 30 degrees, by which the frame of a tile is turned from the east.
const TURN: [f64; 2] = [0.866_025_403_784_438_6, 0.5];
/// Units for a pixel of `squads.txt`, on the ground and in height.
const PIXEL: [f64; 2] = [0.375, 0.459_28];
/// How high the neck of a figure ends, in pixels.
const NECK: f64 = 15.2;
/// How high the spears of basalt and of the keep end, in units.
const SPEAR: f64 = 11.8;
/// Where a figure of a squad stands on a tile of full size, to the right and away from the viewer in units as in
/// [`seen`], and how many degrees it is turned to its left from the front right of the tile.
type Place = (f64, f64, f64);
/// On open land.
const OPEN: [Place; 3] = [(0.07, -4.03, -16.), (-4.48, 0.71, -46.), (3.71, 2.58, 30.)];
/// Before a tower and a high one of each race: about where `art/source/races/towers/places.json` says, moved until no figure
/// of that race stands in what turns, at no moment and on no small tile.
const TOWERS: [[[Place; 3]; 2]; 6] = [
    [BEFORE, BEFORE],
    [
        [(-7.3, -5.4, -16.), (0.5, -9., 46.), (6.9, -5.6, -60.)],
        [(-8.4, -4.9, -16.), (0.9, -9.2, 46.), (7.7, -5.3, -46.)],
    ],
    [
        [(-5.5, -6.2, -46.), (-0.5, -9., 0.), (4.4, -7.1, 0.)],
        [(-7., -5.6, -30.), (-0.1, -9., 0.), (7.4, -5., -16.)],
    ],
    [BEFORE, BEFORE],
    [CLOSE, CLOSE],
    [
        [(-6.5, -5., -16.), (0.5, -9., 0.), (5.5, -6., 0.)],
        [(-5.3, -6.3, -16.), (-0.5, -9., 0.), (4.5, -6.5, 0.)],
    ],
];
const CLOSE: [Place; 3] = [(-5.5, -6., -46.), (-0.5, -9., 0.), (4.5, -6.5, 0.)];
const BEFORE: [Place; 3] = [(-5.5, -6., 0.), (-0.5, -9., 0.), (4.5, -6.5, 0.)];
/// For each race in the order of [`Race`], basalt first. Where the houses leave room: no head behind a wall, no light
/// behind a figure if it can be. The test in `tests/units.rs` says when one stands in a wall.
const BASES: [[Place; 3]; 6] = [
    [(4., -7., 16.), (-1.5, -7.5, 30.), (-6., -6.5, -60.)],
    [(1.5, -8., 0.), (-4., -7.5, -46.), (-7.4, -3., -60.)],
    [(-6., -6.8, -60.), (-8.5, 0., 30.), (-3., 8.5, 16.)],
    [(-0.5, -7.5, 46.), (-5.5, -7., -60.), (5.5, -5.5, 16.)],
    [(1.5, -8.5, -16.), (-4.5, -7., -60.), (6., -4., 16.)],
    [(4., -6.5, 0.), (-2., -6.5, 16.), (6.5, 2.5, 46.)],
];
/// The layouts of basalt.
const DRILLS: [[Place; 3]; 11] = [
    [(2.5, -6.5, -16.), (-4., -6., 0.), (-0.5, -1., 46.)],
    [(1., -7.5, -16.), (-2., -2.5, 16.), (5., -3., 30.)],
    [(-1.5, -7.5, -16.), (0., -2.8, 16.), (4., -7., 0.)],
    [(3.5, -6., 0.), (-1.5, -3., 46.), (5., 0., 16.)],
    [(2., -7.5, -30.), (-4.5, -5., -60.), (0.5, -2., -46.)],
    [(4., -6., 0.), (-3., -6.5, -30.), (0., -1.5, -16.)],
    [(-0.5, -8., -46.), (-4.5, -5., 0.), (0.5, -2.8, 16.)],
    [(-1.5, -7., 16.), (5., -6.5, 0.), (3., -1., 30.)],
    [(2.5, -7.5, 16.), (-2.5, -6.5, -16.), (0., -2.6, 0.)],
    [(-0.5, -7.5, -46.), (-2.5, -2., 0.), (3.5, -3., 16.)],
    [(1.5, -7.5, -30.), (-2.5, -3., 30.), (3.5, -2., 0.)],
];
/// The only layout of the five others.
const RACES: [[Place; 3]; 5] = [
    [(3., -7.5, 0.), (-1.5, -4., 16.), (6., -2.5, -16.)],
    [(2.5, -6.5, 0.), (-3.5, -7.5, -46.), (-3.6, -2., -60.)],
    [(-1.5, -7.5, -30.), (4., -6.5, 16.), (8., -1., 46.)],
    [(0.7, -7.2, 0.), (5.9, -4., 30.), (-6.3, -4., -60.)],
    [(2., -8., -16.), (-4., -7., -46.), (2., -3., 0.)],
];

/// Where the squads of the other races stand, if those places are too close for one of them.
fn guests(kind: Kind, race: Race, layout: usize) -> Option<[Place; 3]> {
    Some(match (kind, race, layout) {
        (Kind::Base, Race::Basalt, _) => [(4.25, -7.5, 30.), (-0.25, -9., 30.), (-4.25, -6.5, -30.)],
        (Kind::Base, Race::Saucer, _) => [(-6., -6.8, -60.), (-8.25, -2., 60.), (-3., 8.5, 16.)],
        (Kind::Base, Race::Keep, _) => [(1.25, -7.75, 46.), (-3.75, -8.25, -60.), (5.75, -5.5, -14.)],
        (Kind::Base, Race::Fortress, _) => [(1.5, -8.5, -16.), (-4.5, -7., -60.), (6.75, -4.25, 16.)],
        (Kind::Base, Race::Tether, _) => [(3.5, -6.75, 0.), (-2., -7., 16.), (6.75, 2.5, 46.)],
        (Kind::Drill, Race::Basalt, 3) => [(3.5, -6., 0.), (-0.75, -2.75, 46.), (5., 0., 16.)],
        (Kind::Drill, Race::Basalt, 6) => [(-0.5, -8., -46.), (-4.5, -5., 0.), (0., -2.55, 16.)],
        (Kind::Drill, Race::Basalt, 10) => [(1.5, -7.5, -30.), (-2.25, -2.5, 30.), (3.5, -2., 0.)],
        (Kind::Drill, Race::Keep, _) => [(-1.5, -7.5, -30.), (3.75, -6.5, 16.), (8.25, -1., 46.)],
        (Kind::Drill, Race::Fortress, _) => [(0.95, -7.7, 0.), (6.15, -4.5, 30.), (-7.05, -4.25, -60.)],
        (Kind::Drill, Race::Tether, _) => [(1.25, -8.5, -16.), (-4., -7., -46.), (2.25, -3.5, -14.)],
        (Kind::Tower { high: false }, Race::Shell, _) => {
            [(-7.3, -5.4, -30.), (0.5, -9., 16.), (6.9, -5.6, -14.)]
        }
        (Kind::Tower { high: false }, Race::Fortress, _) => {
            [(-5.5, -6., -46.), (-0.5, -9., 0.), (4.5, -6.5, -14.)]
        }
        (Kind::Tower { high: false }, Race::Tether, _) => {
            [(-7.25, -4.25, -16.), (0.5, -9., 0.), (5.5, -6., 0.)]
        }
        (Kind::Tower { high: true }, Race::Basalt, _) => {
            [(-5.5, -6., -46.), (-0.5, -9., 0.), (5.5, -5.75, -14.)]
        }
        (Kind::Tower { high: true }, Race::Shell, _) => {
            [(-8.4, -4.9, -30.), (0.9, -9.2, 0.), (7.7, -5.3, -16.)]
        }
        (Kind::Tower { high: true }, Race::Saucer, _) => {
            [(-7., -5.6, -60.), (-0.1, -9., 0.), (7.4, -5., -2.)]
        }
        (Kind::Tower { high: true }, Race::Fortress, _) => {
            [(-6.75, -5., -60.), (-2.75, -8., -30.), (2.25, -8., 14.)]
        }
        (Kind::Tower { high: true }, Race::Tether, _) => {
            [(-4.55, -6.8, -16.), (-0.25, -9., 0.), (4.5, -6.5, -14.)]
        }
        _ => return None,
    })
}

/// A figure on its tile: where its feet are, and cosine and sine of how far it is turned to its left.
#[derive(Clone, Copy, Debug)]
pub struct Feet {
    pub at: Point3,
    turned: Point2,
}

impl Feet {
    /// Where he looks to, as a direction in space.
    pub(super) fn ahead(&self, ground: &Ground) -> Point3 {
        let [x, y] = ahead(self.turned);
        add(mul(ground.x, x), mul(ground.y, y))
    }

    /// Of one who stands anywhere and looks anywhere, and the ground for it.
    pub(super) fn on(at: Point3, up: Point3, looks: Point3, radius: f64) -> (Self, Ground) {
        let left = sphere::cross(up, looks);
        let [c, s] = TURN;
        let (x, y) = (add(mul(looks, c), mul(left, s)), sub(mul(left, c), mul(looks, s)));
        let ground = Ground { up, x, y, ..Ground::new(up, radius) };
        let [right, away, high] = [x, y, up].map(|way| sphere::dot(at, way));
        (Self { at: [right, away, high - radius], turned: [1., 0.] }, ground)
    }
}

/// The three where nothing is built.
pub(super) fn open(size: f64) -> [Feet; 3] {
    stand(OPEN, size)
}

fn stand(places: [Place; 3], size: f64) -> [Feet; 3] {
    places.map(|(right, away, degrees)| {
        let angle = degrees.to_radians();
        Feet { at: seen(mul([right, away], size), 0.), turned: [cos(angle), sin(angle)] }
    })
}

/// The three on a tile.
pub fn squad(world: &World, id: usize) -> [Feet; 3] {
    let site = &world.sites[id];
    if site.unit.is_some_and(|unit| unit.pose == Pose::Alone) {
        // In the middle, and straight to the south: from there he is looked at.
        let ground = &world.tiles[id].ground;
        let south = [ground.x, ground.y].map(|way| -sphere::dot(ground.north, way));
        let turned = [[1., 0.], [0., 1.]].map(|way| {
            let [x, y] = ahead(way);
            x * south[0] + y * south[1]
        });
        return [Feet { at: seen([0., 0.], 0.), turned }; 3];
    }
    site.squad.unwrap_or_else(|| {
        let guests = if site.is_own() { None } else { guests(site.kind, site.race, site.variant) };
        let places = guests.unwrap_or_else(|| match (site.kind, site.race) {
            (Kind::Base, race) => BASES[race as usize],
            (Kind::Drill, Race::Basalt) => DRILLS[site.variant],
            (Kind::Drill, race) => RACES[race as usize - 1],
            (Kind::Tower { high }, race) => TOWERS[race as usize][usize::from(high)],
            (Kind::Sea | Kind::Empty | Kind::Panels | Kind::Spires, _) => OPEN,
        });
        stand(places, site.size)
    })
}

/// What the units of a look bring with them.
pub(super) struct Outfit {
    /// The faces of a figure.
    shapes: &'static str,
    /// How far a gown or a coat flies when he runs.
    pub trails: f64,
    /// Without legs: it glides.
    pub glides: bool,
    /// His cloth flies in the wind.
    pub flies: bool,
    /// From rank 2 on a spear stands over his head.
    spear: bool,
    /// Pixels forward and to the left, and a radius: what must not be in a wall. His body, then what he holds.
    room: &'static [(Point2, f64)],
}

const PLAIN: Outfit = Outfit { shapes: "", trails: 1., glides: false, flies: false, spear: false, room: &[] };

/// In the order of [`Dress`].
static OUTFITS: [Outfit; 6] = [
    Outfit {
        shapes: include_str!("../../shapes/squads.txt"),
        spear: true,
        room: &[([0., 0.], 5.4), ([3.2, -7.2], 1.8), ([4.6, 1.], 2.), ([4.6, 5.2], 2.6)],
        ..PLAIN
    },
    Outfit {
        shapes: include_str!("../../shapes/shell.txt"),
        // a gown that flies as far as a coat looks like one more figure
        trails: 0.25,
        room: &[([-1.1, 0.], 4.8), ([2.6, 6.2], 2.)],
        ..PLAIN
    },
    Outfit {
        shapes: include_str!("../../shapes/saucer.txt"),
        trails: 0.,
        glides: true,
        room: &[([0., 0.], 7.)],
        ..PLAIN
    },
    Outfit {
        shapes: include_str!("../../shapes/keep.txt"),
        spear: true,
        room: &[([-0.5, 0.], 5.4), ([-1., 5.], 2.4), ([3.2, -7.2], 1.8), ([5., 2.2], 4.4)],
        ..PLAIN
    },
    Outfit {
        shapes: include_str!("../../shapes/fortress.txt"),
        flies: true,
        room: &[([0., 0.], 4.8), ([5., 7.], 2.4), ([3.2, -7.4], 2.4)],
        ..PLAIN
    },
    Outfit {
        shapes: include_str!("../../shapes/tether.txt"),
        room: &[([-0.4, 0.], 5.4), ([3.6, -5.4], 2.), ([4., 3.], 2.), ([4.1, 7.4], 2.)],
        ..PLAIN
    },
];

impl Dress {
    /// Of one people: [`Dress::of`] comes first.
    pub(super) fn outfit(self) -> &'static Outfit {
        &OUTFITS[self as usize]
    }
}

/// Between the feet of two figures, and from there to the border of the tile.
const APART: f64 = 3.6;
const INSIDE: f64 = 1.7;
/// What is no higher lies on the ground.
const LIES: f64 = 0.1;
/// What begins so high above the ground is a crown.
const CROWN: f64 = 2.2;
/// So much may be missing until he has room.
const TIGHT: f64 = 0.3;
/// The top of a rock leans no more than this, its walls do.
const LEAN: f64 = 0.5;
/// On what is so low he stands.
const STEP: f64 = 1.3;
/// So far he goes to the side, in how large steps, and the ways he may go.
const FAR: usize = 10;
const STRIDE: f64 = 0.6;
const WAYS: usize = 12;

/// Needles and what stands in a field are not the same on two tiles, so there each figure goes to the nearest place that
/// is free. `ground` is the mesh of all that is built.
pub fn settle(world: &mut World, ground: &Mesh) {
    let mut things: HashMap<usize, Vec<Thing>> = HashMap::new();
    for face in ground.faces.iter().filter(|face| face.only != Only::Far) {
        let id = usize::from(face.tile);
        if !matches!(world.sites[id].kind, Kind::Panels | Kind::Spires) {
            continue;
        }
        let points = &ground.points[face.first as usize..][..face.count.into()];
        let high = points.iter().map(|p| f64::from(p.height)).fold(0., f64::max);
        let low = points.iter().map(|p| f64::from(p.height)).fold(f64::MAX, f64::min);
        if high > LIES {
            let up = |p: &Point| sphere::unit([p.at.x, p.at.y, p.at.z].map(f64::from));
            let outline: Vec<Point2> = points.iter().map(|p| world.tiles[id].ground.flatten(up(p))).collect();
            let mid = mul(outline.iter().copied().fold([0.; 2], add), 1. / outline.len() as f64);
            let reach = outline.iter().map(|p| length(sub(*p, mid))).fold(0., f64::max);
            things.entry(id).or_default().push(Thing { outline, low, high, mid, reach });
        }
    }
    let mut things: Vec<_> = things.into_iter().collect();
    things.sort_unstable_by_key(|(id, _)| *id);
    for (id, things) in things {
        let (tile, mut free) = (&world.tiles[id], squad(world, id));
        let rock = world.home.ground == crate::Ground::Sand && world.sites[id].kind == Kind::Spires;
        // Who is not at home here also keeps away from the squads beside him.
        let around = if world.sites[id].is_own() { &[][..] } else { &tile.beside };
        let land = around.iter().filter(|k| world.sites[**k].kind != Kind::Sea);
        let feet = |k: &usize| squad(world, *k).map(|feet| world.tiles[*k].ground.at(feet.at));
        let mut others: Vec<Point2> =
            land.flat_map(feet).map(|at| tile.ground.flatten(sphere::unit(at))).collect();
        let rank = world.sites[id].unit.map_or(1, |unit| unit.rank);
        for (k, feet) in free.iter_mut().enumerate() {
            let room = world.sites[id].dress.of(rank, k).outfit().room;
            *feet = nearest(&tile.outline, (world.home.ground, rock), &things, room, *feet, &others);
            others.push([feet.at[0], feet.at[1]]);
        }
        world.sites[id].squad = Some(free);
    }
}

/// What stands or lies on a tile, seen from above: its outline, and a round that holds it.
struct Thing {
    outline: Vec<Point2>,
    low: f64,
    high: f64,
    mid: Point2,
    reach: f64,
}

fn nearest(
    outline: &[Point2],
    (ground, rock): (crate::Ground, bool),
    things: &[Thing],
    room: &[(Point2, f64)],
    feet: Feet,
    others: &[Point2],
) -> Feet {
    let [x, y, _] = feet.at;
    let places = (0..=FAR).flat_map(|far| {
        (0..if far == 0 { 1 } else { WAYS }).map(move |way| {
            let angle = way as f64 / WAYS as f64 * std::f64::consts::TAU;
            let r = far as f64 * STRIDE;
            [x + r * cos(angle), y + r * sin(angle)]
        })
    });
    // How much is missing until all of him has room; as soon as it is `most` or more, that is enough to know.
    // Under a crown he walks: on the planets of the races only what stands on the ground is in his way. A mushroom is too
    // low for that.
    let crowns = !matches!(ground, crate::Ground::Ice | crate::Ground::Moss);
    // On a rock he stands on one of its layers: only the walls between them are in his way.
    let stands = |thing: &&Thing| match rock {
        true => thing.high > thing.low + LEAN,
        false => thing.high > STEP && !(crowns && thing.low >= CROWN),
    };
    let walls: Vec<&Thing> = things.iter().filter(stands).collect();
    let lacks = |p: Point2, most: f64| {
        let border = sides(outline).map(|(a, b)| cross2(sub(b, a), sub(p, a)) / length(sub(b, a)) - INSIDE);
        let apart = others.iter().map(|other| length(sub(p, *other)) - APART);
        let mut lack = -border.chain(apart).fold(0., f64::min);
        let part =
            |(at, r): &(Point2, f64)| (add(p, mul(ahead(turned(*at, feet.turned)), PIXEL[0])), r * PIXEL[0]);
        let round: Vec<_> = room.iter().map(part).collect();
        for wall in &walls {
            if lack >= most {
                break;
            }
            // only what is within reach can take room from him
            for (p, r) in &round {
                let far = sub(*p, wall.mid);
                if dot2(far, far) < (wall.reach + r + 1e-6).powi(2) {
                    lack = lack.max(r - gap(&wall.outline, *p));
                }
            }
        }
        lack
    };
    let mut best = ([x, y], f64::INFINITY);
    for place in places {
        let lack = lacks(place, best.1);
        if lack < best.1 {
            best = (place, lack);
        }
        if lack <= 0. {
            break;
        }
    }
    // Between two turns of the shell's skin that are too close for him he would sink in: there he stands on them.
    let climbs = ground == crate::Ground::Pearl && best.1 > TIGHT;
    let [x, y] = if climbs { [x, y] } else { best.0 };
    let under =
        things.iter().filter(|top| (climbs || rock || top.high <= STEP) && gap(&top.outline, [x, y]) < BOOT);
    Feet { at: [x, y, under.map(|top| top.high).fold(0., f64::max)], ..feet }
}

/// From the middle between his boots to their edge.
const BOOT: f64 = 0.9;

/// From a point to a flat outline, 0 inside it.
fn gap(outline: &[Point2], p: Point2) -> f64 {
    let turns = sides(outline).map(|(a, b)| cross2(sub(b, a), sub(p, a)));
    let (low, high) = turns.fold((0_f64, 0_f64), |(low, high), turn| (low.min(turn), high.max(turn)));
    if low * high == 0. && high - low > 0. {
        return 0.;
    }
    let to = |(a, b): (Point2, Point2)| {
        let way = sub(b, a);
        let t = dot2(sub(p, a), way) / dot2(way, way).max(1e-12);
        length(sub(p, lerp(a, b, t.clamp(0., 1.))))
    };
    sides(outline).map(to).fold(f64::INFINITY, f64::min)
}

fn cross2(a: Point2, b: Point2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn dot2(a: Point2, b: Point2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// Units forward and to the left of the front right, as a way on the tile.
fn ahead([f, l]: Point2) -> Point2 {
    [TURN[0] * f + TURN[1] * l, TURN[0] * l - TURN[1] * f]
}

fn turned([f, l]: Point2, [c, s]: Point2) -> Point2 {
    [f * c - l * s, f * s + l * c]
}

/// The faces of a figure, with their corners.
struct Clothes {
    sides: Vec<Side>,
    corners: Vec<Corner>,
}

/// A point that many sides share: it moves once for all.
struct Corner {
    part: Part,
    /// In units, and how much it follows.
    at: Point3,
    follows: f64,
    /// Which ranks have it, by their numbers.
    ranks: [bool; 4],
}

struct Side {
    stuff: Stuff,
    only: Only,
    part: Part,
    ranks: &'static str,
    /// Places in the corners.
    points: Vec<usize>,
    /// Of cloth: where its middle is in the wave.
    fold: f64,
}

/// In the order of [`Dress`].
static FIGURES: LazyLock<[Clothes; 6]> = LazyLock::new(|| {
    OUTFITS.each_ref().map(|outfit| {
        let mut corners = Vec::new();
        let mut places = HashMap::new();
        let sides = outfit.shapes.lines().map(|line| side(line, &mut corners, &mut places)).collect();
        Clothes { sides, corners }
    })
});

fn side(
    line: &'static str,
    corners: &mut Vec<Corner>,
    places: &mut HashMap<(&'static str, &'static str), usize>,
) -> Side {
    let mut words = line.split(' ');
    let [tone, part, ranks] = std::array::from_fn(|_| words.next().expect("tone, part and ranks"));
    let stuff = match tone {
        "coat" => Stuff::Coat,
        "shell" => Stuff::Armour,
        "black" => Stuff::Black,
        "boot" => Stuff::Boot,
        "light" => Stuff::Light,
        "white" => Stuff::Shield,
        "hull" => Stuff::Hull,
        "plate" => Stuff::Mail,
        "jacket" => Stuff::Jacket,
        "moor" => Stuff::Moor,
        "stone" => Stuff::Stone,
        "pearl" => Stuff::Pearl,
        "edge" => Stuff::Edge,
        _ => panic!("no tone is called {tone}"),
    };
    let name = part;
    let part = match part {
        "left-foot" => Part::Left,
        "right-foot" => Part::Right,
        "hem" => Part::Hem,
        "chest" => Part::Chest,
        "arm" => Part::Arm,
        "spear" => Part::Spear,
        "cloth" => Part::Cloth,
        "held-left" => Part::Aims,
        "held-right" => Part::Swings,
        _ => panic!("no part is called {part}"),
    };
    // from far away these are less than a pixel
    let only = if matches!(part, Part::Left | Part::Right | Part::Arm) { Only::Near } else { Only::Both };
    let mut mid = [0.; 3];
    let mut point = |word: &'static str| {
        let place = *places.entry((name, word)).or_insert_with(|| {
            let mut numbers = word.split(',').map(|n| n.parse().expect("a number"));
            let [f, l, up] = std::array::from_fn(|_| numbers.next().expect("three numbers"));
            let at = [f * PIXEL[0], l * PIXEL[0], up * PIXEL[1]];
            corners.push(Corner { part, at, follows: numbers.next().unwrap_or(1.), ranks: [false; 4] });
            corners.len() - 1
        });
        ranks.bytes().for_each(|rank| corners[place].ranks[usize::from(rank - b'0')] = true);
        mid = add(mid, corners[place].at);
        place
    };
    let points: Vec<usize> = words.map(&mut point).collect();
    let mid = mul(mid, 1. / points.len() as f64);
    Side { stuff, only, part, ranks, points, fold: fold(mid) }
}

/// Light and shade run along cloth with its folds, from one tone to the next. `high`: how high the wave is there, −1 to 1.
fn folded(stuff: Stuff, high: f64) -> Stuff {
    match (stuff, high) {
        (Stuff::Light, _) => Stuff::Blaze,
        (Stuff::Black, _) => Stuff::Lining,
        (Stuff::Mail, high) => {
            if high > 0.5 {
                Stuff::DarkCrest
            } else {
                Stuff::DarkFold
            }
        }
        (Stuff::Stone, high) if high > 0.5 => Stuff::Crest,
        (Stuff::Stone, high) if high < -0.3 => Stuff::Trough,
        (Stuff::Stone, _) => Stuff::Fold,
        _ => stuff,
    }
}

/// One wind blows over the whole planet, from the west and a little from the north. How far forward and to the left that
/// is for one who looks along `ahead`.
fn wind(ground: &Ground, ahead: Point3) -> Point2 {
    let wind = sphere::unit(sub(mul(ground.east, 0.94), mul(ground.north, 0.34)));
    [sphere::dot(wind, ahead), sphere::dot(wind, sphere::cross(ground.up, ahead))]
}

/// Every unit as a squad on its tile, looking to the front right, each figure in its stance.
pub fn squads(world: &World, maker: &mut Maker, stances: &[(usize, u8, [Stance; 3])]) {
    for (id, rank, stances) in stances {
        let ground = world.tiles[*id].ground;
        maker.on(&world.tiles[*id]);
        for (k, (feet, stance)) in squad(world, *id).into_iter().zip(stances).enumerate() {
            figure(maker, (feet, &ground), (world.sites[*id].dress.of(*rank, k), *rank), stance, k == 0);
        }
    }
}

pub(super) fn figure(
    maker: &mut Maker,
    (feet, ground): (Feet, &Ground),
    (dress, rank): (Dress, u8),
    stance: &Stance,
    leads: bool,
) {
    if stance.away {
        return;
    }
    let rank = rank - u8::from(stance.before);
    let stance = &stance.worn(dress.outfit(), rank);
    let [x, y, z] = feet.at;
    let looks = turned(feet.turned, [cos(stance.faces), sin(stance.faces)]);
    let place = |[f, l, up]: Point3| {
        let [east, north] = ahead(turned([f, l], looks));
        [x + east, y + north, z + up]
    };
    let wind = wind(ground, Feet { turned: looks, ..feet }.ahead(ground));
    if !stance.bare {
        maker.head(feet.at, place(stance.neck(NECK * PIXEL[1])), rank, stance, leads);
    }
    if stance.small >= 1. {
        return;
    }
    let Clothes { sides, corners } = &FIGURES[dress as usize];
    let now = |corner: &Corner| match corner.part {
        _ if !corner.ranks[usize::from(rank)] => [0.; 3],
        Part::Cloth => place(stance.cloth(corner.at, corner.follows, wind)),
        part => place(stance.place(part, corner.at, corner.follows)),
    };
    let corners: Vec<Point3> = corners.iter().map(now).collect();
    let rank = char::from(b'0' + rank);
    let mut points = Vec::new();
    for side in sides.iter().filter(|side| side.ranks.contains(rank)) {
        points.clear();
        points.extend(side.points.iter().map(|at| corners[*at]));
        let top = Top { only: side.only, mid: Some(feet.at), ..Top::default() };
        let stuff = match side.part {
            Part::Cloth => folded(side.stuff, sin(side.fold + stance.breeze.wave)),
            _ => side.stuff,
        };
        let stuff = match stuff {
            stuff if !stance.glows => stuff,
            Stuff::Light | Stuff::Armour | Stuff::Boot | Stuff::Shield => Stuff::Light,
            _ => Stuff::Blaze,
        };
        maker.face(&points, stuff, top);
    }
}

/// The middle of each head on a tile, and over the feet of each the end of his spear. Who has none ends below his head.
pub(super) fn tops(world: &World, id: usize, rank: u8, stances: &[Stance; 3]) -> [[Point3; 3]; 2] {
    let feet = squad(world, id).map(|feet| feet.at);
    let over = |k: usize, high: f64| [feet[k][0], feet[k][1], feet[k][2] + high];
    let head = |k: usize| over(k, stances[k].neck(NECK * PIXEL[1])[2] + f64::from(Head::RADIUS));
    let spear = |k| rank > 1 && world.sites[id].dress.of(rank, k).outfit().spear;
    [[0, 1, 2].map(head), [0, 1, 2].map(|k| over(k, if spear(k) { SPEAR } else { 0. }))]
}

#[cfg(test)]
mod tests {
    use super::super::acts::Breeze;
    use super::*;

    #[test]
    fn light_runs_along_the_folds_and_none_blinks() {
        let cloth = FIGURES[Dress::Fortress as usize].sides.iter().filter(|side| side.part == Part::Cloth);
        for side in cloth {
            let tone = |picture: u32| {
                let breeze = Breeze::at(f64::from(picture) / 12., 0.3, 1);
                folded(side.stuff, sin(side.fold + breeze.wave))
            };
            let tones: Vec<_> = (0..120).map(tone).collect();
            let blinks =
                |two: &[Stuff]| matches!(two, [Stuff::Crest, Stuff::Trough] | [Stuff::Trough, Stuff::Crest]);
            assert!(!tones.windows(2).any(blinks));
            // no tone for a single picture between two that are the same
            assert!(!tones.windows(3).any(|t| t[0] == t[2] && t[0] != t[1]), "{tones:?}");
            assert_eq!(tones.contains(&Stuff::Crest), side.stuff == Stuff::Stone);
        }
    }
}
