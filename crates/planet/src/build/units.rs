//! Squads: three figures each, solids. `shapes/squads.txt` is made from `art/source/squads/figure.json` by `shapes.py`
//! beside it: a line for each face with its tone, its part, the ranks that have it, and its points in pixels of the main
//! picture: forward, to his left, up; a fourth number says how much a point goes with the foot or the hand, if not all of
//! the way. `acts.rs` moves the parts.
//!
//! Striders, the units of a match: drawings in whole pixels that always face the viewer. `shapes/striders.txt` is made from
//! `art/planet-js/units-b-striders.json`, the large ones by hand and their walk by the rules of `art/units/export.py`
//! with steps of 3 pixels: a head `name width height x y`, then the rows; `x` and `y` say where the upper
//! left pixel is, right of and above the feet. The characters are those of `crates/kit/sprites`.

use std::collections::HashMap;
use std::sync::LazyLock;

use super::acts::{Part, Stance, pictures};
use super::city::seen;
use super::materials::Stuff;
use super::mesh::{Maker, Top};
use super::sphere::{self, Ground, Point2, Point3, add, length, lerp, mul, sides, sub};
use super::world::{Kind, Pose, Race, Unit, World};
use crate::maths::{cos, sin};
use crate::{Colour, Drawing, Head, Mesh, Only, Point};

/// Cosine and sine of 30 degrees, by which the frame of a tile is turned from the east.
const TURN: [f64; 2] = [0.866_025_403_784_438_6, 0.5];
/// In which layouts of a drill the free place lies in the west.
const WEST: [usize; 4] = [2, 4, 6, 8];

static DRAWINGS: LazyLock<Vec<(String, Drawing)>> = LazyLock::new(|| {
    let mut all: Vec<_> = include_str!("../../shapes/striders.txt").split("\n\n").map(parse).collect();
    let made: Vec<_> = CUTS.iter().flat_map(|(name, cuts)| moving(&all, name, cuts)).collect();
    all.extend(made);
    all
});

/// Where the columns of a unit are cut from each other.
const CUTS: [(&str, &[usize]); 18] = [
    ("large-1-ready", &[9]),
    ("large-2-ready", &[12]),
    ("large-3-ready", &[12, 25]),
    ("large-1-done", &[12]),
    ("large-2-done", &[14]),
    ("large-3-done", &[14, 27]),
    ("near-1-ready", &[6]),
    ("near-2-ready", &[8]),
    ("near-3-ready", &[8, 17]),
    ("near-1-done", &[8]),
    ("near-2-done", &[10]),
    ("near-3-done", &[11, 19]),
    ("far-1-ready", &[4]),
    ("far-2-ready", &[5]),
    ("far-3-ready", &[5, 12]),
    ("far-1-done", &[5]),
    ("far-2-done", &[6]),
    ("far-3-done", &[6, 12]),
];
/// So far to the side a column may fall.
const ASIDE: i32 = 4;

/// A unit as its columns rise, grow, go dark and fall: the same drawing in pieces, never a new one.
fn moving(all: &[(String, Drawing)], name: &str, cuts: &[usize]) -> Vec<(String, Drawing)> {
    let whole = &all.iter().find(|d| d.0 == format!("{name}-0")).expect("a drawing of this name").1;
    let high = (whole.pixels.len() / whole.width) as f64;
    let last = cuts.len() as i32;
    let down = |share: f64| (high * (1. - share.clamp(0., 1.))).round() as i32;
    // From the left, as the columns of a house do.
    let rising = |i: u8| {
        let share = f64::from(i + 1) / 5.;
        pieces(whole, cuts, true, |k| [0, down(1.5 * share - 0.25 * f64::from(k))])
    };
    // The second horn is the left one, the third the right one: the light keeps its place.
    let growing = |i: u8| {
        let new = if last == 1 { 0 } else { last };
        pieces(whole, cuts, true, |k| [0, if k == new { down(f64::from(i + 1) / 5.) } else { 0 }])
    };
    let breaking = |i: u8| {
        let fall = [0.15, 0.5, 0.8][usize::from(i)];
        let part =
            |k: i32| [(2 * k - last).signum() * i32::from(i + 1), down(1. - fall - 0.1 * f64::from(k % 2))];
        pieces(whole, cuts, false, part)
    };
    let mut made = vec![(format!("{name}-out"), pieces(whole, cuts, false, |_| [0, 0]))];
    made.extend((0..3).map(|i| (format!("{name}-breaking-{i}"), breaking(i))));
    if let Some(name) = name.strip_suffix("ready") {
        made.extend((0..4).map(|i| (format!("{name}rising-{i}"), rising(i))));
        made.extend((0..4).map(|i| (format!("{name}growing-{i}"), growing(i))));
    }
    made
}

/// Each column moved to the right and down. What gets below the feet is in the snow.
fn pieces(whole: &Drawing, cuts: &[usize], light: bool, by: impl Fn(i32) -> [i32; 2]) -> Drawing {
    let width = whole.width + 2 * ASIDE as usize;
    let mut pixels = vec![None; whole.pixels.len() / whole.width * width];
    for (i, pixel) in whole.pixels.iter().enumerate().filter(|(_, pixel)| pixel.is_some()) {
        let (x, y) = (i % whole.width, i / whole.width);
        let [right, down] = by(cuts.iter().filter(|cut| x >= **cut).count() as i32);
        let place = (y + down as usize) * width + (x as i32 + ASIDE + right) as usize;
        if let Some(to) = pixels.get_mut(place) {
            *to = if *pixel == Some(Colour::Owner) && !light { Some(Colour::Night) } else { *pixel };
        }
    }
    Drawing { from: [whole.from[0] - ASIDE, whole.from[1]], width, pixels }
}

fn parse(text: &'static str) -> (String, Drawing) {
    let (head, rows) = text.split_once('\n').expect("a head and rows");
    let (name, numbers) = head.split_once(' ').expect("a name and numbers");
    let numbers: Vec<i32> = numbers.split(' ').map(|n| n.parse().expect("a number")).collect();
    let [width, height, x, y] = numbers[..] else { panic!("{name}: four numbers") };
    let pixels: Vec<_> = rows.lines().flat_map(str::bytes).map(colour).collect();
    assert_eq!(pixels.len(), (width * height) as usize, "{name}: its size");
    (name.to_owned(), Drawing { from: [x, y], width: width as usize, pixels })
}

fn colour(character: u8) -> Option<Colour> {
    b"nsgwo".iter().position(|c| *c == character).map(|i| Colour::ALL[i])
}

/// The large, the near and the far drawing of a name.
pub(super) fn sizes(name: &str) -> [&'static Drawing; 3] {
    ["large", "near", "far"].map(|size| {
        let is =
            |d: &&(String, Drawing)| d.0.strip_prefix(size).and_then(|n| n.strip_prefix('-')) == Some(name);
        &DRAWINGS.iter().find(is).expect("a drawing of this name").1
    })
}

/// Where the feet stand on a tile: whatever is built leaves this place free.
pub(super) fn spot(world: &World, id: usize) -> Point2 {
    let site = &world.sites[id];
    let [east, south] = match site.kind {
        Kind::Drill if WEST.contains(&site.variant) => [-4.1, 5.2],
        Kind::Drill | Kind::Tower { .. } => [4.1, 5.2],
        Kind::Base => [3., 7.2],
        Kind::Spires => [0., 6.],
        Kind::Sea | Kind::Empty | Kind::Panels => [0., 0.],
    };
    let [c, s] = TURN;
    [(east * c + south * s) * site.size, (east * s - south * c) * site.size]
}

/// Where the feet of a unit stand on its tile, and how many pixels above them its drawing begins.
pub(super) fn head(world: &World, id: usize, size: usize) -> Option<(Point2, i32)> {
    Some((spot(world, id), drawings(world.sites[id].unit?)[size].from[1]))
}

/// Every unit on its tile.
pub fn units(world: &World, maker: &mut Maker) {
    for (id, site) in world.sites.iter().enumerate() {
        if let Some(standing) = site.unit {
            unit(world, maker, id, standing);
        }
    }
}

pub(super) fn unit(world: &World, maker: &mut Maker, id: usize, unit: Unit) {
    // three pictures of the fall are drawn, then nothing is left
    if matches!(unit.pose, Pose::Breaking { picture: 3.., .. } | Pose::Out { picture: 5.., .. }) {
        return;
    }
    maker.on(&world.tiles[id]).stamp(spot(world, id), drawings(unit));
}

/// Units for a pixel of `squads.txt`, on the ground and in height.
const PIXEL: [f64; 2] = [0.375, 0.459_28];
/// How high the neck of a figure ends, in pixels.
const NECK: f64 = 15.2;
/// How high a spear ends, in units.
const SPEAR: f64 = 11.8;
/// Where a figure of a squad stands on a tile of full size, to the right and away from the viewer in units as in
/// [`seen`], and how many degrees it is turned to its left from the front right of the tile.
type Place = (f64, f64, f64);
/// On open land.
const OPEN: [Place; 3] = [(0.07, -4.03, -16.), (-4.48, 0.71, -46.), (3.71, 2.58, 30.)];
/// Before the shaft of a tower, so that its rings stay in sight.
const TOWER: [Place; 3] = [(3.5, -6.5, 0.), (6.5, 0.5, 30.), (-4.5, -5.5, -30.)];
/// For each race in the order of [`Race`], basalt first. Where the houses leave room: no head behind a wall, no light
/// behind a figure if it can be. The test in `tests/units.rs` says when one stands in a wall.
const BASES: [[Place; 3]; 6] = [
    [(4., -7., 16.), (-1.5, -7.5, 30.), (-6., -6.5, -60.)],
    [(1.5, -8., 0.), (-4., -7.5, -46.), (-7., -2.5, -60.)],
    [(-5.5, -6., -60.), (-8.5, 0., 30.), (-3., 8.5, 16.)],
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
    [(2.5, -6.5, 0.), (-3.5, -7.5, -46.), (-3., -1.5, -60.)],
    [(-1.5, -7.5, -30.), (4., -6.5, 16.), (8., -1., 46.)],
    [(0.5, 5.5, 0.), (-3., 8.5, 30.), (-7.5, 4., 16.)],
    [(2., -8., -16.), (-4., -7., -46.), (2., -3., 0.)],
];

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
    site.squad.unwrap_or_else(|| {
        let places = match (site.kind, site.race) {
            (Kind::Base, race) => BASES[race as usize],
            (Kind::Drill, Race::Basalt) => DRILLS[site.variant],
            (Kind::Drill, race) => RACES[race as usize - 1],
            (Kind::Tower { .. }, _) => TOWER,
            (Kind::Sea | Kind::Empty | Kind::Panels | Kind::Spires, _) => OPEN,
        };
        stand(places, site.size)
    })
}

/// Pixels forward and to the left, and a radius: what of a figure must not be in a wall. His mantle, spear and shield.
const ROOM: [(Point2, f64); 4] = [([0., 0.], 5.4), ([3.2, -7.2], 1.8), ([4.6, 1.], 2.), ([4.6, 5.2], 2.6)];
/// Between the feet of two figures, and from there to the border of the tile.
const APART: f64 = 3.6;
const INSIDE: f64 = 1.7;
/// What is no higher lies on the ground.
const LIES: f64 = 0.1;
/// On what is so low he stands.
const STEP: f64 = 1.3;
/// So far he goes to the side, in how large steps, and the ways he may go.
const FAR: usize = 10;
const STRIDE: f64 = 0.6;
const WAYS: usize = 12;

/// Needles and what stands in a field are not the same on two tiles, so there each figure goes to the nearest place that
/// is free. `ground` is the mesh of all that is built.
pub fn settle(world: &mut World, ground: &Mesh) {
    let mut things: HashMap<usize, Vec<(Vec<Point2>, f64)>> = HashMap::new();
    for face in ground.faces.iter().filter(|face| face.only != Only::Far) {
        let id = usize::from(face.tile);
        if !matches!(world.sites[id].kind, Kind::Panels | Kind::Spires) {
            continue;
        }
        let points = &ground.points[face.first as usize..][..face.count.into()];
        let high = points.iter().map(|p| f64::from(p.height)).fold(0., f64::max);
        if high > LIES {
            let up = |p: &Point| sphere::unit([p.at.x, p.at.y, p.at.z].map(f64::from));
            let outline = points.iter().map(|p| world.tiles[id].ground.flatten(up(p))).collect();
            things.entry(id).or_default().push((outline, high));
        }
    }
    for (id, things) in things {
        let mut free = squad(world, id);
        for k in 0..free.len() {
            free[k] = nearest(&world.tiles[id].outline, &things, free[k], &free[..k]);
        }
        world.sites[id].squad = Some(free);
    }
}

fn nearest(outline: &[Point2], things: &[(Vec<Point2>, f64)], feet: Feet, others: &[Feet]) -> Feet {
    let [x, y, _] = feet.at;
    let places = (0..=FAR).flat_map(|far| {
        (0..if far == 0 { 1 } else { WAYS }).map(move |way| {
            let angle = way as f64 / WAYS as f64 * std::f64::consts::TAU;
            let r = far as f64 * STRIDE;
            [x + r * cos(angle), y + r * sin(angle)]
        })
    });
    // How much is missing until all of him has room.
    let lacks = |p: Point2| {
        let border = sides(outline).map(|(a, b)| cross2(sub(b, a), sub(p, a)) / length(sub(b, a)) - INSIDE);
        let apart = others.iter().map(|other| length(sub(p, [other.at[0], other.at[1]])) - APART);
        let round = ROOM.map(|(at, r)| (add(p, mul(ahead(turned(at, feet.turned)), PIXEL[0])), r * PIXEL[0]));
        let walls = things.iter().filter(|(_, high)| *high > STEP);
        let walls = walls.flat_map(|(wall, _)| round.map(|(p, r)| gap(wall, p) - r));
        -border.chain(apart).chain(walls).fold(0., f64::min)
    };
    let mut best = ([x, y], f64::INFINITY);
    for place in places {
        let lack = lacks(place);
        if lack < best.1 {
            best = (place, lack);
        }
        if lack <= 0. {
            break;
        }
    }
    let [x, y] = best.0;
    let under = things.iter().filter(|(top, high)| *high <= STEP && gap(top, best.0) < BOOT);
    Feet { at: [x, y, under.map(|(_, high)| *high).fold(0., f64::max)], ..feet }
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

struct Side {
    stuff: Stuff,
    only: Only,
    part: Part,
    ranks: &'static str,
    /// In units, and how much each follows.
    points: Vec<(Point3, f64)>,
}

static FIGURE: LazyLock<Vec<Side>> =
    LazyLock::new(|| include_str!("../../shapes/squads.txt").lines().map(side).collect());

fn side(line: &'static str) -> Side {
    let mut words = line.split(' ');
    let [tone, part, ranks] = std::array::from_fn(|_| words.next().expect("tone, part and ranks"));
    let stuff = match tone {
        "coat" => Stuff::Coat,
        "shell" => Stuff::Armour,
        "black" => Stuff::Black,
        "boot" => Stuff::Boot,
        "light" => Stuff::Light,
        "white" => Stuff::Shield,
        _ => panic!("no tone is called {tone}"),
    };
    let part = match part {
        "left-foot" => Part::Left,
        "right-foot" => Part::Right,
        "hem" => Part::Hem,
        "chest" => Part::Chest,
        "arm" => Part::Arm,
        "spear" => Part::Spear,
        _ => panic!("no part is called {part}"),
    };
    // from far away these are less than a pixel
    let only = if matches!(part, Part::Left | Part::Right | Part::Arm) { Only::Near } else { Only::Both };
    let point = |word: &str| {
        let mut numbers = word.split(',').map(|n| n.parse().expect("a number"));
        let [f, l, up] = std::array::from_fn(|_| numbers.next().expect("three numbers"));
        ([f * PIXEL[0], l * PIXEL[0], up * PIXEL[1]], numbers.next().unwrap_or(1.))
    };
    Side { stuff, only, part, ranks, points: words.map(point).collect() }
}

/// Every unit as a squad on its tile, looking to the front right, each figure in its stance.
pub fn squads(world: &World, maker: &mut Maker, stances: &[(usize, u8, [Stance; 3])]) {
    for (id, rank, stances) in stances {
        maker.on(&world.tiles[*id]);
        for (feet, stance) in squad(world, *id).into_iter().zip(stances) {
            figure(maker, feet, *rank, stance);
        }
    }
}

pub(super) fn figure(maker: &mut Maker, feet: Feet, rank: u8, stance: &Stance) {
    if stance.away {
        return;
    }
    let rank = rank - u8::from(stance.before);
    let [x, y, z] = feet.at;
    let place = |[f, l, up]: Point3| {
        let [east, north] =
            ahead(turned(turned([f, l], feet.turned), [cos(stance.faces), sin(stance.faces)]));
        [x + east, y + north, z + up]
    };
    maker.head(feet.at, place(stance.neck(NECK * PIXEL[1])), rank, stance);
    if stance.small >= 1. {
        return;
    }
    let rank = char::from(b'0' + rank);
    for side in FIGURE.iter().filter(|side| side.ranks.contains(rank)) {
        let points: Vec<Point3> =
            side.points.iter().map(|(p, follows)| place(stance.place(side.part, *p, *follows))).collect();
        let top = Top { only: side.only, mid: Some(feet.at), ..Top::default() };
        let stuff = match side.stuff {
            Stuff::Coat | Stuff::Black if stance.glows => Stuff::Blaze,
            _ if stance.glows => Stuff::Light,
            stuff => stuff,
        };
        maker.face(&points, stuff, top);
    }
}

/// The middle of each head on a tile, and over the feet of each the end of his spear. Rank 1 has none.
pub(super) fn tops(world: &World, id: usize, rank: u8, stances: &[Stance; 3]) -> [[Point3; 3]; 2] {
    let feet = squad(world, id).map(|feet| feet.at);
    let over = |k: usize, high: f64| [feet[k][0], feet[k][1], feet[k][2] + high];
    let head = |k: usize| over(k, stances[k].neck(NECK * PIXEL[1])[2] + f64::from(Head::RADIUS));
    [[0, 1, 2].map(head), [0, 1, 2].map(|k| over(k, if rank == 1 { 0. } else { SPEAR }))]
}

/// The large, the near and the far drawing of a unit.
pub(super) fn drawings(Unit { rank, pose }: Unit) -> [&'static Drawing; 3] {
    let lies = |done| if done { "done" } else { "ready" };
    // of these there are four drawings
    let fourth = |i: u8| u32::from(i) * 4 / pictures(pose);
    sizes(&match pose {
        Pose::Ready(i) => format!("{rank}-ready-{i}"),
        Pose::Done => format!("{rank}-done-0"),
        Pose::Walking(i) => format!("{rank}-walk-{i}"),
        Pose::Rising(i) => format!("{rank}-rising-{}", fourth(i)),
        Pose::Growing(i) => format!("{rank}-growing-{}", fourth(i)),
        Pose::Out { done, picture: 0 | 1 } => format!("{rank}-{}-out", lies(done)),
        Pose::Out { done, picture } => format!("{rank}-{}-breaking-{}", lies(done), picture - 2),
        Pose::Breaking { done, picture } => format!("{rank}-{}-breaking-{picture}", lies(done)),
    })
}
