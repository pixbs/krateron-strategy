//! Squads: three figures each, solids. `shapes/squads.txt` is made from `art/source/squads/figure.json` by `shapes.py`
//! beside it: a line for each face with its tone, its part, the ranks that have it, and its points in pixels of the main
//! picture: forward, to his left, up.
//!
//! Striders, the units of a match: drawings in whole pixels that always face the viewer. `shapes/striders.txt` is made from
//! `art/planet-js/units-b-striders.json`, the large ones by hand and their walk by the rules of `art/units/export.py`
//! with steps of 3 pixels: a head `name width height x y`, then the rows; `x` and `y` say where the upper
//! left pixel is, right of and above the feet. The characters are those of `crates/kit/sprites`.

use std::sync::LazyLock;

use super::materials::Stuff;
use super::mesh::{Maker, Top};
use super::sphere::{Point2, Point3};
use super::world::{Kind, Pose, Unit, World};
use crate::{Colour, Drawing, Only, State};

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
    maker.on(&world.tiles[id]).stamp(spot(world, id), drawings(unit));
}

/// Units for a pixel of `squads.txt`, on the ground and in height.
const PIXEL: [f64; 2] = [0.375, 0.459_28];
/// How high the neck of a figure ends, in pixels.
const NECK: f64 = 15.2;
/// Where the three stand, in pixels forward and to the left, and cosine and sine of how far each is turned to the left:
/// -16, -46 and 30 degrees.
const PLACES: [([f64; 2], [f64; 2]); 3] = [
    ([9.4, -5.2], [0.961_262, -0.275_637]),
    ([-7.6, -9.4], [0.694_658, -0.719_34]),
    ([-1., 12.], [0.866_025, 0.5]),
];

struct Side {
    stuff: Stuff,
    only: Only,
    ranks: &'static str,
    points: Vec<Point3>,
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
    // from far away these are less than a pixel
    let only = if matches!(part, "left-foot" | "right-foot" | "arm") { Only::Near } else { Only::Both };
    let point = |word: &str| {
        let mut numbers = word.split(',').map(|n| n.parse().expect("a number"));
        std::array::from_fn(|_| numbers.next().expect("three numbers"))
    };
    Side { stuff, only, ranks, points: words.map(point).collect() }
}

/// Every unit as a squad on its tile, looking to the front right.
pub fn squads(world: &World, maker: &mut Maker) {
    for (id, site) in world.sites.iter().enumerate() {
        let Some(Unit { rank, pose }) = site.unit else { continue };
        let state = match pose {
            Pose::Done => State::Done,
            Pose::Out { .. } | Pose::Breaking { .. } => State::Fallen,
            _ => State::Ready,
        };
        let [x, y] = spot(world, id);
        maker.on(&world.tiles[id]).keep(&format!("squad {id} {rank} {state:?} {x} {y}"), |maker| {
            for place in PLACES {
                figure(maker, [x, y], place, rank, state);
            }
        });
    }
}

fn figure(
    maker: &mut Maker,
    [x, y]: Point2,
    ([forward, left], [c, s]): ([f64; 2], [f64; 2]),
    rank: u8,
    state: State,
) {
    let [flat, high] = PIXEL;
    let ahead = |[f, l]: Point2| [TURN[0] * f + TURN[1] * l, TURN[0] * l - TURN[1] * f].map(|v| v * flat);
    let foot = ahead([forward, left]);
    let foot = [x + foot[0], y + foot[1]];
    maker.head(foot, NECK * high, rank, state);
    let rank = char::from(b'0' + rank);
    for side in FIGURE.iter().filter(|side| side.ranks.contains(rank)) {
        let place = |[f, l, up]: &Point3| {
            let [east, north] = ahead([f * c - l * s, f * s + l * c]);
            [foot[0] + east, foot[1] + north, up * high]
        };
        let points: Vec<Point3> = side.points.iter().map(place).collect();
        let top = Top { only: side.only, mid: Some([foot[0], foot[1], 0.]), ..Top::default() };
        maker.face(&points, side.stuff, top);
    }
}

/// The large, the near and the far drawing of a unit.
pub(super) fn drawings(Unit { rank, pose }: Unit) -> [&'static Drawing; 3] {
    let lies = |done| if done { "done" } else { "ready" };
    sizes(&match pose {
        Pose::Ready(i) => format!("{rank}-ready-{i}"),
        Pose::Done => format!("{rank}-done-0"),
        Pose::Walking(i) => format!("{rank}-walk-{i}"),
        Pose::Rising(i) => format!("{rank}-rising-{i}"),
        Pose::Growing(i) => format!("{rank}-growing-{i}"),
        Pose::Out { done } => format!("{rank}-{}-out", lies(done)),
        Pose::Breaking { done, picture } => format!("{rank}-{}-breaking-{picture}", lies(done)),
    })
}
