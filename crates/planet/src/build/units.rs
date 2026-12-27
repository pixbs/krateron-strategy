//! Units: striders, drawings in whole pixels that always face the viewer. `shapes/striders.txt` is made from
//! `art/planet-js/units-b-striders.json`: a head `name width height x y`, then the rows; `x` and `y` say where the upper
//! left pixel is, right of and above the feet. The characters are those of `crates/kit/sprites`.

use std::sync::LazyLock;

use super::mesh::Maker;
use super::sphere::Point2;
use super::world::{Kind, Pose, Unit, World};
use crate::{Colour, Drawing};

/// Cosine and sine of 30 degrees, by which the frame of a tile is turned from the east.
const TURN: [f64; 2] = [0.866_025_403_784_438_6, 0.5];
/// In which layouts of a drill the free place lies in the west.
const WEST: [usize; 4] = [2, 4, 6, 8];

static DRAWINGS: LazyLock<Vec<(&str, Drawing)>> =
    LazyLock::new(|| include_str!("../../shapes/striders.txt").split("\n\n").map(parse).collect());

fn parse(text: &'static str) -> (&'static str, Drawing) {
    let (head, rows) = text.split_once('\n').expect("a head and rows");
    let (name, numbers) = head.split_once(' ').expect("a name and numbers");
    let numbers: Vec<i32> = numbers.split(' ').map(|n| n.parse().expect("a number")).collect();
    let [width, height, x, y] = numbers[..] else { panic!("{name}: four numbers") };
    let pixels: Vec<_> = rows.lines().flat_map(str::bytes).map(colour).collect();
    assert_eq!(pixels.len(), (width * height) as usize, "{name}: its size");
    (name, Drawing { from: [x, y], width: width as usize, pixels })
}

fn colour(character: u8) -> Option<Colour> {
    b"nsgwo".iter().position(|c| *c == character).map(|i| Colour::ALL[i])
}

/// The near and the far drawing of a name.
fn pair(name: &str) -> [&'static Drawing; 2] {
    ["near", "far"].map(|size| {
        let is =
            |d: &&(&str, Drawing)| d.0.strip_prefix(size).and_then(|n| n.strip_prefix('-')) == Some(name);
        &DRAWINGS.iter().find(is).expect("a drawing of this name").1
    })
}

/// Where the feet stand on a tile: whatever is built leaves this place free.
fn spot(world: &World, id: usize) -> Point2 {
    let site = &world.sites[id];
    let [east, south] = match site.kind {
        Kind::Drill if WEST.contains(&site.variant) => [-4.1, 5.2],
        Kind::Drill => [4.1, 5.2],
        Kind::Base => [3., 7.2],
        Kind::Spires => [0., 6.],
        Kind::Sea | Kind::Empty | Kind::Panels => [0., 0.],
    };
    let [c, s] = TURN;
    [(east * c + south * s) * site.size, (east * s - south * c) * site.size]
}

fn drawings(Unit { rank, pose }: Unit) -> [&'static Drawing; 2] {
    pair(&match pose {
        Pose::Ready(i) => format!("{rank}-ready-{i}"),
        Pose::Done => format!("{rank}-done-0"),
        Pose::Walking(i) => format!("{rank}-walk-{i}"),
    })
}

/// Where the feet of a unit stand on its tile, and how many pixels above them its drawing begins.
pub(super) fn head(world: &World, id: usize, near: bool) -> Option<(Point2, i32)> {
    let [close, away] = drawings(world.sites[id].unit?);
    Some((spot(world, id), if near { close } else { away }.from[1]))
}

/// Every unit on its tile.
pub fn units(world: &World, maker: &mut Maker) {
    for (tile, site) in world.tiles.iter().zip(&world.sites) {
        if let Some(unit) = site.unit {
            let [near, far] = drawings(unit);
            maker.on(tile).stamp(spot(world, tile.id), near, far);
        }
    }
}

/// A stone of shade where a unit would stand.
pub(super) fn stone(world: &World, maker: &mut Maker, id: usize) {
    let [near, far] = pair("stone");
    maker.on(&world.tiles[id]).stamp(spot(world, id), near, far);
}
