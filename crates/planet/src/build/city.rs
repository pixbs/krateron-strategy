//! The base and the drills. Near they are models out of the tile kit, `shapes/cities.txt`, those of the five races out of
//! `shapes/races.txt`; from far away they are a few simple bodies at the same places. The frame of a tile is
//! that of the kit, so every one looks south as in its picture.

use std::ops::Range;
use std::sync::LazyLock;

use kit::packed;

use super::materials::Stuff;
use super::mesh::{Maker, Stroke, Top};
use super::sphere::{Point2, Point3, Tile, add, length, lerp, mul, sides};
use super::tower::{self, Step};
use super::world::{Kind, Race, Site, World};
use crate::maths::{cos, sin};
use crate::{Blanket, Colour, Joints, Only};

/// One pixel of the main picture of the kit.
const PIXEL: f64 = 0.375;
/// So high above the ground the light lies.
const LIE: f64 = 0.06;
/// What stays lower lies on the ground: it ends at the border of the tile and keeps its height on a small one.
const LOW: f64 = 0.1;

/// Builds all bases and drills of a planet.
pub fn build(world: &World, maker: &mut Maker) {
    for tile in &world.tiles {
        let site = &world.sites[tile.id];
        let coast = tile.beside.iter().any(|k| world.level(*k) < 0.);
        let key =
            format!("city {} {} {:?} {:?} {} {coast}", world.n, tile.id, site.race, site.kind, site.variant);
        if !matches!(site.kind, Kind::Base | Kind::Drill) {
            continue;
        }
        maker.keep(&key, |maker| {
            let (model, size) = (model(site, site.variant), size(world, tile, site.variant));
            let seal = if site.kind == Kind::Base { Stuff::Seal } else { Stuff::Box };
            near(maker.on(tile), tile, model, size, seal, false);
            let base = site.kind == Kind::Base;
            let foot = yard(world, tile.id, site.variant, Only::Far).foot;
            let draw = &mut Sketch { maker, size, foot };
            match site.race {
                Race::Basalt if base => far_base(draw.maker, tile),
                Race::Basalt | Race::Every => far_drill(draw.maker, model, size),
                Race::Shell => far_shell(draw, base),
                Race::Saucer => far_saucer(draw, base),
                Race::Keep => far_keep(draw, base),
                Race::Fortress => far_fortress(draw, base),
                Race::Tether => far_tether(draw, base),
            }
            if world.blanket == Blanket::Nothing {
                without_snow(maker, site.race);
            }
        });
    }
}

/// What lies on the house gets the tone of its race.
pub(super) fn without_snow(maker: &mut Maker, race: Race) {
    for stuff in [Stuff::Cover, Stuff::Snow] {
        let lies = maker.mesh.faces.iter_mut().filter(|face| face.material == stuff.place());
        lies.for_each(|face| face.material = stuff.without_snow(race).place());
    }
}

/// `layout` counts for the drills of basalt only.
fn model(site: &Site, layout: usize) -> &'static Model {
    let drill = usize::from(site.kind == Kind::Drill);
    if let Kind::Tower { high } = site.kind {
        return tower::model(site.race, high);
    }
    match site.race {
        Race::Basalt => &MODELS[drill * (1 + layout)],
        race => &RACES[(race as usize - 1) * 2 + drill],
    }
}

/// A tile that is too small for a house gets it a little smaller. Nothing of the five races hangs over its edge.
pub(super) fn size(world: &World, tile: &Tile, layout: usize) -> f64 {
    let (site, coast) = (&world.sites[tile.id], tile.beside.iter().any(|k| world.level(*k) < 0.));
    let model = model(site, layout);
    match (site.race, site.kind) {
        // No larger than its squad, which stands close before it.
        (_, Kind::Tower { .. }) => fit(tile, model.reach, 0.75).min(site.size),
        (Race::Basalt, Kind::Drill) => site.size,
        (Race::Basalt, _) => fit(tile, if coast { model.widest } else { model.reach }, 0.85),
        _ => fit(tile, model.reach, 0.75),
    }
}

/// The ground around a house, as a wire finds it. Lengths run as in [`seen`].
pub(super) struct Yard {
    /// Where the light of the house touches the ground.
    pub foot: Point2,
    /// What is built, from above, each with its height.
    pub solids: Vec<(Vec<Point2>, f64)>,
}

/// How many layouts of a drill there are.
pub(super) fn layouts(race: Race) -> usize {
    if race == Race::Basalt { MODELS.len() - 1 } else { 1 }
}

/// All have the same light near and far but the base of basalt.
pub(super) fn yard(world: &World, id: usize, layout: usize, only: Only) -> Yard {
    let (tile, site) = (&world.tiles[id], &world.sites[id]);
    if site.kind == Kind::Base && site.race == Race::Basalt && only == Only::Far {
        let k = far_size(tile);
        let solid = |b: &Block| {
            let (x, y, right, back) = (b.x * k, b.y * k, (b.x + b.w) * k, (b.y + b.d) * k);
            (vec![[x, y], [right, y], [right, back], [x, back]], b.z)
        };
        return Yard { foot: vein(k), solids: BASE.iter().map(solid).collect() };
    }
    let (model, size) = (model(site, layout), size(world, tile, layout));
    let lights = || model.lines.iter().filter(|line| line.look.glows).map(|line| &line.points);
    // A vein in the ice ends at the wall where the light goes up.
    let vein = lights().filter_map(|points| points.last()).rfind(|p| p[2] < LOW);
    let foot = vein.or(lights().map(|points| &points[0]).find(|p| p[2] < LOW));
    let solid = |shape: &Shape| {
        let points: Vec<Point3> = shape.points.iter().map(|p| stand(*p, size)).collect();
        let high = points.iter().map(|p| p[2]).fold(0., f64::max);
        // The light may run under a bridge.
        let built = shape.stuff != Stuff::Deck && high > 0.3 && shape.group == 0;
        built.then(|| (points.iter().map(|p| view(*p)).collect(), high))
    };
    let turning = tower::swept(model).map(|r| {
        let corner = |k: i32| f64::from(30 * k).to_radians();
        ((0..12).map(corner).map(|a| [r * size * cos(a), r * size * sin(a)]).collect(), LOW + 1.)
    });
    Yard {
        foot: view(stand(*foot.expect("a house has a light"), size)),
        solids: model.faces.iter().filter_map(solid).chain(turning).collect(),
    }
}

fn fit(tile: &Tile, reach: f64, least: f64) -> f64 {
    ((tile.room - 0.1) / reach).clamp(least, 1.)
}

/// To the right and away from the viewer in the main picture, as a place on the tile.
pub(super) fn seen([u, v]: Point2, z: f64) -> Point3 {
    let cos30 = 3_f64.sqrt() / 2.;
    [u * cos30 - v * 0.5, u * 0.5 + v * cos30, z]
}

/// And back.
pub(super) fn view([x, y, _]: Point3) -> Point2 {
    let cos30 = 3_f64.sqrt() / 2.;
    [x * cos30 + y * 0.5, y * cos30 - x * 0.5]
}

fn middle(points: &[Point2]) -> Point2 {
    points.iter().fold([0.; 2], |sum, p| add(sum, mul(*p, 1. / points.len() as f64)))
}

// ---- the shapes

/// A file of `crates/planet/shapes`, as the build has packed it.
macro_rules! shapes {
    ($name:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".txt"))
    };
}
pub(super) use shapes;

/// The base, then the layouts of a drill.
static MODELS: LazyLock<Vec<Model>> = LazyLock::new(|| read(shapes!("cities")));
/// A base and a drill for each of the five races.
static RACES: LazyLock<Vec<Model>> = LazyLock::new(|| read(shapes!("races")));

#[derive(Default)]
pub(super) struct Model {
    /// How far its roofs reach from the middle, and how far all of it, with what leans and lies around.
    reach: f64,
    widest: f64,
    points: Vec<Point3>,
    /// Which of the points move together.
    pub groups: Vec<Group>,
    pub faces: Vec<Shape>,
    roofs: Vec<Roofs>,
    lines: Vec<Trace>,
    windows: Vec<(Point3, Point3)>,
}

pub(super) struct Group {
    pub number: usize,
    points: Range<usize>,
    /// The inmost first.
    pub steps: Vec<Step>,
}

pub(super) struct Shape {
    stuff: Stuff,
    /// Of the top it belongs to, 0 for a wall.
    number: usize,
    /// Of what moves with it, 0 for what stands.
    pub group: usize,
    /// As in [`crate::Face`].
    shut: bool,
    pub points: Vec<Point3>,
}

/// The roofs of one height of a house, as places in [`Model::faces`].
struct Roofs {
    house: usize,
    owned: Option<usize>,
    faces: Vec<usize>,
}

struct Trace {
    look: Stroke,
    points: Vec<Point3>,
    /// The group of each point: a cable hangs between what moves and what stands.
    groups: Vec<usize>,
}

/// The head of the file says what its lines mean.
pub(super) fn read(file: &'static [u8]) -> Vec<Model> {
    let file = packed::open(file);
    let mut models: Vec<Model> = Vec::new();
    for line in str::from_utf8(&file).expect("shapes are text").lines() {
        let words: Vec<&str> = line.split(' ').collect();
        if words[0] == "shape" {
            let [reach, widest] = [words[1], words[2]].map(units);
            models.push(Model { reach, widest, ..Model::default() });
            continue;
        }
        let model = models.last_mut().expect("a file begins with a shape");
        let points = |words: &[&str]| words.iter().map(|word| model.points[place(word)]).collect();
        let group = |word: &str| {
            let holds = |group: &&Group| group.points.contains(&place(word));
            model.groups.iter().find(holds).map_or(0, |group| group.number)
        };
        match words[0] {
            "p" => {
                let point = |three: &[&str]| [units(three[0]), units(three[1]), units(three[2])];
                model.points = words[1..].chunks(3).map(point).collect();
            }
            "f" | "s" => {
                let stuff = Stuff::named(words[1]).expect("a material");
                let number = place(words[2]);
                let group = group(words[3]);
                let shut = words[0] == "s";
                model.faces.push(Shape { stuff, number, group, shut, points: points(&words[3..]) });
            }
            "g" => {
                let first = place(words[2]);
                let points = first..first + place(words[3]);
                model.groups.push(Group { number: place(words[1]), points, steps: Vec::new() });
            }
            "m" => {
                let number = place(words[1]);
                let group = model.groups.iter_mut().find(|group| group.number == number);
                group.expect("a move follows its group").steps.push(Step::read(&words[2..]));
            }
            "r" => model.roofs.push(Roofs {
                house: place(words[1]),
                owned: words[2].parse().ok(),
                faces: words[3..].iter().map(|word| place(word)).collect(),
            }),
            "l" => {
                let mut way = words[5].split(',').map(units);
                let mut next = || way.next().unwrap_or(0.);
                let wall = (words[5] != "-").then(|| [next(), next(), next()]);
                let (colour, glows) = (colour(words[1]).expect("a line has a colour"), words[4] == "glows");
                // Of basalt a mast is the only black line that belongs to no wall.
                let mast = colour == Colour::Night && wall.is_none() && words[4] != "paint";
                let turns = words[4] == "turns";
                let hide = if mast { 3. } else { units(words[3]) };
                let below = self::colour(words[2]);
                let only = Only::Near;
                let look =
                    Stroke { colour, below, hide, glows, wall, mast, only, turns, ..Stroke::default() };
                let groups = words[6..].iter().map(|word| group(word)).collect();
                model.lines.push(Trace { look, points: points(&words[6..]), groups });
            }
            "w" => {
                let wall = [units(words[1]), units(words[2]), 0.];
                model.windows.extend(words[3..].iter().map(|word| (model.points[place(word)], wall)));
            }
            other => panic!("no line of a shape begins with {other}"),
        }
    }
    models
}

pub(super) fn units(word: &str) -> f64 {
    word.parse::<f64>().expect("a length") / 1000.
}

fn place(word: &str) -> usize {
    word.parse().expect("a whole number")
}

fn colour(word: &str) -> Option<Colour> {
    Some(match word {
        "night" => Colour::Night,
        "shade" => Colour::Shade,
        "glacier" => Colour::Glacier,
        "snow" => Colour::Snow,
        "owner" => Colour::Owner,
        "dusk" => Colour::Dusk,
        "steel" => Colour::Steel,
        "pale" => Colour::Pale,
        "frost" => Colour::Frost,
        _ => return None,
    })
}

// ---- near

/// Where a point of a model lies on a tile that gets it `size` times as large.
fn stand([x, y, z]: Point3, size: f64) -> Point3 {
    [x * size, y * size, if z < LOW { z } else { z * size }]
}

/// Sets a model down on its tile, what stands or what turns. `seal` is what its owner's roofs carry.
pub(super) fn near(maker: &mut Maker, tile: &Tile, model: &Model, size: f64, seal: Stuff, turns: bool) {
    // Of each top its number and the middle of its first piece, whose light counts for all.
    let mut tops = vec![(0, None); model.faces.iter().map(|f| f.number + 1).max().unwrap_or(1)];
    for shape in model.faces.iter().filter(|shape| (shape.group > 0) == turns) {
        let (number, mid) = &mut tops[shape.number];
        let (only, group) = (Only::Near, shape.group as u8);
        let top = Top { mid: *mid, only, shut: shape.shut, group, ..Top::default() };
        if shape.number > 0 && *number == 0 {
            *number = maker.number();
            let share = 1. / shape.points.len() as f64;
            let middle = shape.points.iter().fold([0.; 3], |sum, p| add(sum, mul(stand(*p, size), share)));
            *mid = Some(middle);
        }
        let owned = shape.stuff == Stuff::Cap;
        let stuff = if owned && seal == Stuff::Box { Stuff::Rim } else { shape.stuff };
        let joints = if *number > 0 { Joints::All } else { Joints::None };
        let top = Top { number: *number, ..top };
        let points: Vec<Point3> = shape.points.iter().map(|p| stand(*p, size)).collect();
        maker.face(&points, stuff, Top { joints, ..top });
        if owned {
            // The owner's roof is a box of 4 x 2 pixels, level on the screen: a column's own outline would get a nub
            // or a notch wherever it does not meet the pixels as in the kit.
            let [u, v] = middle(&points.iter().map(|p| view(*p)).collect::<Vec<_>>());
            let (w, d) = (2. * PIXEL, 2. * PIXEL * (3_f64.sqrt() / 2.));
            let corners = [[u - w, v - d], [u + w, v - d], [u + w, v + d], [u - w, v + d]];
            maker.face(&corners.map(|p| seen(p, points[0][2] + 0.03)), seal, top);
        }
    }
    let there = |trace: &&Trace| trace.groups.iter().any(|group| *group > 0) == turns;
    for Trace { look, points, groups } in model.lines.iter().filter(there) {
        let mut points: Vec<Point3> = points.iter().map(|p| stand(*p, size)).collect();
        let from = maker.mesh.lines.len();
        if points[points.len() - 1][2] > LOW {
            if look.glows && points[0][2] < LOW {
                points[0][2] = LIE;
            }
            maker.line(&points, *look);
            for (line, pair) in maker.mesh.lines[from..].iter_mut().zip(groups.windows(2)) {
                line.groups = [pair[0] as u8, pair[1] as u8];
            }
        } else if !look.glows {
            // A light on the ground is a wire, and those come with the net.
            for part in points.windows(2).filter_map(|pair| cut(pair[0], pair[1], &tile.outline)) {
                maker.line(&part, *look);
            }
        }
    }
    // No window turns.
    for (at, wall) in model.windows.iter().filter(|_| !turns) {
        maker.window(stand(*at, size), *wall);
    }
}

/// The part of a line on the ground that lies on the tile.
fn cut(p: Point3, q: Point3, outline: &[Point2]) -> Option<[Point3; 2]> {
    let (mut from, mut to) = (0_f64, 1_f64);
    for (a, b) in sides(outline) {
        let out = |p: Point3| (b[1] - a[1]) * (p[0] - a[0]) - (b[0] - a[0]) * (p[1] - a[1]);
        let (u, v) = (out(p), out(q));
        if u > 0. && v > 0. {
            return None;
        }
        if u > 0. {
            from = from.max(u / (u - v));
        } else if v > 0. {
            to = to.min(u / (u - v));
        }
    }
    (from < to).then(|| [lerp(p, q, from), lerp(p, q, to)])
}

// ---- from far away

/// A column that is wide enough for two pixels.
const WIDE: f64 = 2.1;
/// The corners at the back are cut by one pixel.
const CUT: f64 = 0.8;
/// Everything is so much taller than near.
const TALL: f64 = 1.25;
/// The ground of a column of the kit.
const COLUMN: f64 = 15. * PIXEL * PIXEL / 0.57735;

/// Columns under a white roof: a front row, black and blue in turn, and a back row that stands half a column aside, so
/// that no side is one straight edge. Lengths run as in [`seen`].
#[derive(Clone, Copy)]
struct Block {
    house: usize,
    /// Its front left corner.
    x: f64,
    y: f64,
    w: f64,
    d: f64,
    z: f64,
    /// How many columns its front has.
    pipes: usize,
    /// Whether the left one is blue.
    blue: bool,
    /// -1 if the back row stands further left, 1 further right, 0 for one row.
    lean: f64,
    /// The column with the owner's roof.
    owned: Option<usize>,
}

impl Block {
    fn holds(&self, [x, y]: Point2) -> bool {
        x > self.x - LOW && x < self.x + self.w + LOW && y > self.y - LOW && y < self.y + self.d + LOW
    }

    /// `all` are the blocks of the whole city.
    fn draw(&self, maker: &mut Maker, all: &[Block]) {
        let Block { x, y, w, d, z, pipes, blue, lean, owned, .. } = *self;
        let (right, back, two) = (x + w, y + d, lean != 0.);
        let step = if two { y + d / 2. } else { y };
        let (l, r) = (x + lean * WIDE / 2., right + lean * WIDE / 2.);
        let cut = if two { CUT } else { 0. };
        let far = Top { only: Only::Far, ..Top::default() };
        let roof = Top { number: maker.number(), ..far };
        let wide = w / pipes as f64;
        let wall = |maker: &mut Maker, a: Point2, b: Point2, stuff| {
            maker.face(&[seen(a, -LOW), seen(b, -LOW), seen(b, z), seen(a, z)], stuff, far);
        };
        for i in 0..pipes {
            let stuff = if (i % 2 == 1) != blue { Stuff::Flute } else { Stuff::Reed };
            wall(maker, [x + i as f64 * wide, y], [x + (i + 1) as f64 * wide, y], stuff);
        }
        wall(maker, [r, step], [r, back - cut], Stuff::Flute);
        wall(maker, [l, back - cut], [l, step], Stuff::Reed);
        let corners =
            [[r, step], [r, back - cut], [r - cut, back], [l + cut, back], [l, back - cut], [l, step]];
        maker.face(&corners.map(|p| seen(p, z)), Stuff::Reed, roof);
        if two {
            wall(maker, [right, y], [right, step], Stuff::Flute);
            wall(maker, [x, step], [x, y], Stuff::Reed);
            if lean < 0. {
                wall(maker, [l, step], [x, step], Stuff::Reed);
            } else {
                wall(maker, [right, step], [r, step], Stuff::Flute);
            }
            let front = [[x, y], [right, y], [right, step], [x, step]];
            maker.face(&front.map(|p| seen(p, z)), Stuff::Reed, roof);
        }
        if let Some(i) = owned {
            let a = x + i as f64 * wide;
            let (n, m) = if two { (y + 0.3, step + 0.3) } else { (y, back) };
            let own = Top { number: maker.number(), ..far };
            let corners = [[a, n], [a + wide, n], [a + wide, m], [a, m]];
            maker.face(&corners.map(|p| seen(p, z + 0.05)), Stuff::Glow, own);
        }
        let line = Stroke { only: Only::Far, ..Stroke::default() };
        if two && pipes > 2 && owned.is_none() {
            // A joint between the two rows of a large roof.
            let ends = [[x.max(l) + CUT, step], [right.min(r) - CUT, step]];
            let look = Stroke { colour: Colour::Glacier, least: 1.35, ..line };
            maker.line(&ends.map(|p| seen(p, z)), look);
        }
        // A blue edge around the white roof, but not where a wall stands behind it.
        let mut edge = |p: Point2, q: Point2| {
            let mid = mul(add(p, q), 0.5);
            if !all.iter().any(|b| b.z > z - LOW && !std::ptr::eq(b, self) && b.holds(mid)) {
                maker.line(&[seen(p, z), seen(q, z)], Stroke { colour: Colour::Shade, hide: 1., ..line });
            }
        };
        for pair in corners.windows(2) {
            edge(pair[0], pair[1]);
        }
        if lean < 0. {
            edge([right, y], [right, step]);
            edge([right, step], [r, step]);
        } else if two {
            edge([l, step], [x, step]);
            edge([x, step], [x, y]);
        }
    }
}

/// The light on its last piece: over the roof to the foot of the mast and up to its tip. `high` is the mast without it.
fn sweep(maker: &mut Maker, from: Point2, to: Point2, z: f64, high: f64) {
    let light = Stroke { only: Only::Far, hide: 1.6, ..Stroke::default() };
    maker.line(&[seen(from, z), seen(to, z)], light);
    let mast = Stroke { colour: Colour::Night, mast: true, ..light };
    maker.line(&[seen(to, z), seen(to, z + high)], mast);
    maker.line(&[seen(to, z + high), seen(to, z + high + 1.15)], light);
}

const fn block(x: f64, y: f64, pipes: usize, d: f64, z: f64) -> Block {
    Block { house: 0, x, y, w: pipes as f64 * WIDE, d, z, pipes, blue: false, lean: 0., owned: None }
}

/// The cliff, its terrace, the summit, the calm block on the right and the low houses before it.
const BASE: [Block; 5] = [
    Block { blue: true, owned: Some(4), ..block(-9., -3., 5, 2.2, 15.) },
    Block { blue: true, ..block(-9., -0.8, 1, 3., 15.) },
    Block { lean: -1., ..block(-6.9, -0.8, 4, 4.4, 21.) },
    Block { lean: -1., owned: Some(2), ..block(1.5, -3., 3, 4.4, 10.) },
    Block { blue: true, owned: Some(2), ..block(-0.6, -5.2, 3, 2.2, 5.) },
];

fn far_size(tile: &Tile) -> f64 {
    let corner = |b: &Block| length([b.x.abs().max((b.x + b.w).abs()), b.y.abs().max((b.y + b.d).abs())]);
    fit(tile, BASE.iter().map(corner).fold(0., f64::max), 0.8)
}

/// Where the light of a base touches the ground far away.
fn vein(k: f64) -> Point2 {
    [-3.75 * k, BASE[0].y * k - 0.05]
}

fn far_base(maker: &mut Maker, tile: &Tile) {
    let k = far_size(tile);
    let all = BASE.map(|b| Block { x: b.x * k, y: b.y * k, w: b.w * k, d: b.d * k, ..b });
    for block in &all {
        block.draw(maker, &all);
    }
    let [cliff, _, summit, ..] = all;
    // The light climbs the cliff, wide, and goes on to the summit a little further left.
    let ([x, y], left, wide) = (vein(k), -4.8 * k, 1.3);
    let back = summit.y - 0.05;
    let (l, r) = ([x - wide / 2., y], [x + wide / 2., y]);
    let vein = [seen(l, 0.), seen(r, 0.), seen(r, cliff.z), seen(l, cliff.z)];
    maker.face(&vein, Stuff::Glow, Top { only: Only::Far, ..Top::default() });
    let way =
        [seen([x, y], LIE), seen([x, y], cliff.z), seen([left, back], cliff.z), seen([left, back], summit.z)];
    climb(maker, &way);
    sweep(maker, [left, back], [left + 1.8, summit.y + summit.d - 0.3], summit.z, 3.);
}

fn climb(maker: &mut Maker, way: &[Point3]) {
    maker.line(way, Stroke { only: Only::Far, hide: 1.6, glows: true, ..Stroke::default() });
}

/// The light climbs the front of the main house and goes on over the roof to the mast.
fn far_drill(maker: &mut Maker, model: &Model, size: f64) {
    let line = |is: fn(&Stroke) -> bool| {
        let line = model.lines.iter().find(|line| is(&line.look)).expect("a drill has a light and a mast");
        [0, 1].map(|i| stand(line.points[i], size))
    };
    let foot = view(line(|look| look.glows)[0]);
    let mast = line(|look| look.mast);
    let all = blocks(model, size, foot);
    for block in &all {
        block.draw(maker, &all);
    }
    let main = all[0];
    let x = foot[0].clamp(main.x + WIDE / 2., main.x + main.w - WIDE / 2.);
    let y = main.y - 0.05;
    climb(maker, &[seen([x, y], LIE), seen([x, y], main.z)]);
    let end = (x + view(mast[0])[0] - foot[0]).clamp(main.x + CUT, main.x + main.w - CUT);
    sweep(maker, [x, y], [end, main.y + main.d - 0.3], main.z, (mast[1][2] - mast[0][2]) * 0.7);
}

/// The houses of a drill as blocks, one for each height. A block stands where its roofs stand near and is about as wide,
/// but less deep, so that it shows more front than roof. `foot`: where the light touches the front of the main house.
fn blocks(model: &Model, size: f64, foot: Point2) -> Vec<Block> {
    let mut all: Vec<Block> = Vec::new();
    for Roofs { house, owned, faces } in &model.roofs {
        let flat = |face: &usize| -> Vec<Point2> {
            model.faces[*face].points.iter().map(|p| view(stand(*p, size))).collect()
        };
        let points: Vec<Point2> = faces.iter().flat_map(flat).collect();
        let least = |i: usize| points.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min);
        let (x0, y0) = (least(0), least(1));
        let x1 = points.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
        let mid = middle(&points);
        let pipes = ((x1 - x0) * 0.85 / WIDE).round().max(2.);
        let w = pipes * WIDE;
        let mut block = Block {
            house: *house,
            x: mid[0] - w / 2.,
            // Its front lies where the fronts of the columns lie on the average.
            y: mid[1] - faces.len() as f64 * COLUMN * size * size / w / 2.,
            w,
            d: if all.is_empty() { 3. } else { 2.6 },
            z: model.faces[faces[0]].points[0][2] * size * TALL,
            pipes: pipes as usize,
            blue: false,
            lean: 0.,
            owned: None,
        };
        if let Some(on) = all.iter().find(|b| b.house == *house) {
            let (right, left) = (x1 - on.x - on.w, on.x - x0);
            if on.y - y0 > right.max(left) {
                // A lower part of a house leans on the higher one, before it ...
                block.x = block.x.clamp(on.x - 0.5, on.x + on.w - w + 0.5);
                block.y = block.y.min(on.y - 1.5);
                block.d = on.y - block.y;
            } else {
                // ... or beside it.
                let pipes = (right.max(left) / WIDE).round().max(1.);
                (block.pipes, block.w) = (pipes as usize, pipes * WIDE);
                block.blue = right <= left || on.pipes % 2 == 1;
                block.x = if right > left { on.x + on.w } else { on.x - block.w };
                block.y = on.y;
            }
        } else {
            // The middle of the roofs at the back, 1, or at the front, -1.
            let row = |side: f64| {
                let mids = faces.iter().map(|face| middle(&flat(face)));
                middle(&mids.filter(|p| side * (p[1] - mid[1]) > 0.).collect::<Vec<_>>())[0]
            };
            block.lean = if row(1.) > row(-1.) { 1. } else { -1. };
            if all.is_empty() {
                // The wire comes to the foot of the light.
                block.x = block.x.clamp(foot[0] - w + WIDE / 2., foot[0] - WIDE / 2.);
                block.y = foot[1] + 0.15;
            }
        }
        block.owned = owned.map(|face| {
            let column = ((middle(&flat(&face))[0] - block.x) / WIDE).floor();
            column.clamp(0., (block.pipes - 1) as f64) as usize
        });
        all.push(block);
    }
    all
}

/// Draws what a race builds from far away. Places are those of the near model, lengths run as in [`seen`].
pub(super) struct Sketch<'a> {
    pub maker: &'a mut Maker,
    pub size: f64,
    /// Where the wire ends, on the tile itself.
    pub foot: Point2,
}

/// An outline and the height it lies at.
pub(super) type Level<const N: usize> = (f64, [Point2; N]);

impl Sketch<'_> {
    pub fn at(&self, p: Point2, z: f64) -> Point3 {
        stand(seen(p, z), self.size)
    }

    /// A body over outlines with equally many points, the lowest first.
    pub fn body<const N: usize>(&mut self, walls: Stuff, lid: Stuff, levels: &[Level<N>]) {
        let top = Top { number: self.maker.number(), only: Only::Far, ..Top::default() };
        let rings: Vec<_> = levels.iter().map(|(z, ring)| ring.map(|p| self.at(p, *z)).to_vec()).collect();
        self.maker.loft(&rings, walls, Some(lid), top);
    }

    pub fn block<const N: usize>(&mut self, walls: Stuff, lid: Stuff, foot: [Point2; N], high: f64) {
        self.body(walls, lid, &[(0., foot), (high, foot)]);
    }

    /// The same, but it ends in a point, and each side has its own stuff.
    pub fn blade<const N: usize>(&mut self, walls: [Stuff; N], levels: &[Level<N>], tip: (Point2, f64)) {
        let top = Top { only: Only::Far, ..Top::default() };
        for (k, (z, ring)) in levels.iter().enumerate() {
            let (high, next) = levels.get(k + 1).copied().unwrap_or((tip.1, [tip.0; N]));
            for (i, stuff) in walls.into_iter().enumerate() {
                let j = (i + 1) % N;
                let [a, b] = [i, j].map(|i| self.at(ring[i], *z));
                let [c, d] = [j, i].map(|i| self.at(next[i], high));
                // Four corners would not lie in one plane, and a line on them would sink in.
                self.maker.face(&[a, b, c], stuff, top);
                self.maker.face(&[a, c, d], stuff, top);
            }
        }
    }

    /// The light from the end of the wire on.
    pub fn climb(&mut self, way: &[(Point2, f64)]) {
        let way = way.iter().map(|(p, z)| self.at(*p, *z));
        let way: Vec<Point3> = std::iter::once(seen(self.foot, LIE)).chain(way).collect();
        climb(self.maker, &way);
    }

    /// More light, all at one height.
    pub fn light(&mut self, z: f64, way: &[Point2]) {
        let way: Vec<Point3> = way.iter().map(|p| self.at(*p, z)).collect();
        self.maker.line(&way, Stroke { only: Only::Far, hide: 1.6, ..Stroke::default() });
    }
}

pub(super) fn round([x, y]: Point2, r: f64) -> [Point2; 8] {
    let (a, b) = (r * 0.924, r * 0.383);
    [[a, -b], [a, b], [b, a], [-b, a], [-a, b], [-a, -b], [-b, -a], [b, -a]].map(|p| add(p, [x, y]))
}

/// A blade that sweeps out to the right over a black hollow, with the light on its edge and along its foot: its pale side
/// is lost on snow. A drill is lower and has two small ones beside it.
fn far_shell(draw: &mut Sketch, base: bool) {
    let walls = [Stuff::Steel, Stuff::Ink, Stuff::Milk, Stuff::Pale, Stuff::Steel];
    if base {
        let levels = [
            (0., [[-8.2, -1.4], [-4., -6.2], [4.9, -3.9], [9.2, -1.8], [-1.8, 3.]]),
            (2., [[-6.6, -1.], [-3.6, -4.4], [1.8, -2.6], [6.4, -0.8], [-1.6, 3.]]),
            (6., [[-5., -0.6], [-3.2, -1.8], [-1.2, -1.4], [2.6, 0.4], [-1.4, 3.]]),
            (12., [[-3.8, 0.], [-2.8, -0.6], [-2., -0.4], [0.6, 1.], [-1.2, 2.8]]),
        ];
        let tip = ([-0.4, 1.5], 19.);
        draw.blade(walls, &levels, tip);
        draw.climb(&[([9.2, -1.8], 0.2), ([6.4, -0.8], 2.), ([2.6, 0.4], 6.), ([0.6, 1.], 12.), tip]);
        draw.light(0.2, &[[-8.2, -1.4], [-4., -6.2], [4.9, -3.9], [9.2, -1.8]]);
    } else {
        let levels = [
            (0., [[-8.2, 3.2], [-4.6, 0.], [1.6, -0.9], [4.1, -0.8], [-1., 7.7]]),
            (3., [[-7.2, 3.3], [-5., 1.4], [-2.4, 1.], [0., 1.2], [-1.8, 6.]]),
        ];
        let tip = ([-5.7, 3.5], 9.);
        draw.blade(walls, &levels, tip);
        draw.climb(&[([0., 1.2], 3.), tip]);
        draw.light(0.2, &[[-8.2, 3.2], [-4.6, 0.], [1.6, -0.9], [4.1, -0.8]]);
        for [x, y] in [[4.6, 4.], [-5.4, -3.4]] {
            let foot = [[x - 2.6, y - 0.4], [x + 3., y - 2.], [x + 0.8, y + 2.8]];
            draw.blade([Stuff::Steel, Stuff::Pale, Stuff::Steel], &[(0., foot)], ([x, y + 0.6], 4.6));
        }
    }
}

/// A round dish on a drum of light, a thin tower beside it.
fn far_saucer(draw: &mut Sketch, base: bool) {
    let (mid, r, z) = if base { ([1.7, -0.6], 7.5, 9.5) } else { ([1.7, 1.6], 4.6, 5.8) };
    let ([x, y], high) = if base { ([-6.56, 4.4], 15.) } else { ([-5.7, 4.8], 9.) };
    let (drum, neck) = (round(mid, r * 0.66), z * 0.6);
    draw.block(Stuff::Glow, Stuff::Glow, drum, neck);
    draw.body(Stuff::Shaft, Stuff::Pale, &[(neck, drum), (z, round(mid, r))]);
    draw.block(Stuff::Milk, Stuff::Milk, round(mid, r * 0.8), z + 0.1);
    let ring = round(mid, r / 2.);
    draw.light(z + 0.1, &ring);
    draw.light(z + 0.1, &[ring[7], ring[0]]);

    let (w, d) = (1.4, 1.1);
    draw.block(Stuff::Slab, Stuff::Steel, [[-w, -d], [w, -d], [w, d], [-w, d]].map(|p| add(p, [x, y])), high);
    let front = [x, y - d - 0.05];
    draw.climb(&[(front, LIE), (front, high)]);
    let [from, to] = [high, high + 2.].map(|z| draw.at([x, y], z));
    let mast = Stroke { colour: Colour::Night, mast: true, only: Only::Far, hide: 1.6, ..Stroke::default() };
    draw.maker.line(&[from, to], mast);
    draw.maker.line(&[to, add(to, [0., 0., 1.2])], Stroke { colour: Colour::Owner, mast: false, ..mast });
}

/// A low black body on one line of light. On a base a fin stands on it, and the light falls out of its gate.
fn far_keep(draw: &mut Sketch, base: bool) {
    if base {
        let foot = [[-8.6, -1.4], [-5.4, -3.8], [5., -3.6], [8.8, -1.4], [8.4, 4.2], [-0.4, 7.7], [-8., 4.4]];
        let less = |k: f64| foot.map(|p| mul(p, k));
        draw.body(Stuff::Shaft, Stuff::Gloom, &[(0., foot), (3., less(0.92)), (7., less(0.6))]);
        let fin = [[-7., -2.4], [-4.8, -3.4], [1.2, -1.8], [0., 6.6], [-6., 4.4]];
        let walls = [Stuff::Gloom, Stuff::Milk, Stuff::LandLit, Stuff::Ink, Stuff::Ink];
        draw.blade(walls, &[(0., fin)], ([-3.4, 1.], 20.));
        draw.blade([Stuff::Glow; 3], &[(0., [[-3.2, -5.6], [5.2, -5.4], [0.4, -2.]])], ([0.4, -2.], 7.5));
        draw.climb(&[([2., -3.6], 3.)]);
        draw.light(3., &[[-8.1, 4.], [-8.1, -1.3], [-5.1, -3.6], [4.7, -3.4], [8.2, -1.3], [7.9, 3.9]]);
    } else {
        let foot = [[-8.2, 2.6], [-3.8, -1.8], [2.2, -0.6], [3.7, 4.], [0.4, 7.7], [-5.6, 7.4]];
        let ridge = [[-5.4, 3.4], [-4.8, 3.2], [1.2, 4.2], [1.4, 4.8], [1.2, 5.], [-5., 4.8]];
        draw.body(Stuff::Shaft, Stuff::Milk, &[(0., foot), (3., foot), (7.4, ridge)]);
        for (mid, high) in [([6.2, 3.8], 4.), ([-6., -4.2], 2.6)] {
            let foot = [[-2.2, -1.4], [1.8, -1.8], [2.2, 1.4], [-1.8, 1.8]].map(|p| add(p, mid));
            draw.block(Stuff::Shaft, Stuff::LandLit, foot, high);
        }
        draw.climb(&[([-3.8, -1.9], 2.4)]);
        draw.light(2.4, &[[-8.3, 2.6], [-3.8, -1.9], [2.2, -0.7], [3.8, 4.]]);
    }
}

/// A base is two pale steps with a cut of light between them, the left one with a tower. A drill is one low square around
/// a dark court with a pool of light.
fn far_fortress(draw: &mut Sketch, base: bool) {
    let walls = Stuff::Bastion;
    if base {
        let left = [[-2.8, -5.6], [1.4, -3.1], [-3.8, 6.9], [-8.2, 4.6]];
        let tower = [[-5.2, 1.6], [-2.2, 3.2], [-3.9, 6.4], [-7.2, 4.4]];
        let right = [[5.4, -2.4], [9.2, -0.2], [4.2, 8.4], [0.4, 6.4]];
        let less = |ring: [Point2; 4]| ring.map(|p| lerp(middle(&ring), p, 0.88));
        draw.body(walls, Stuff::Pale, &[(0., left), (10., less(left))]);
        draw.block(walls, Stuff::Milk, tower, 15.);
        draw.body(walls, Stuff::Pale, &[(0., right), (7.5, less(right))]);
        draw.block(Stuff::Slot, Stuff::LandLit, [[2., -2.4], [5., -1.5], [0.6, 6.4], [-3.4, 6.8]], 3.);
        draw.climb(&[([3.3, -1.9], 3.), ([-1.2, 6.4], 3.1)]);
    } else {
        // Along the front and into the depth, as in the near model.
        let at = |t: f64, u: f64| [0.78 * t - 0.45 * u - 2.4, 0.45 * t + 0.78 * u - 5.8];
        let square = |[a, b]: Point2, [c, d]: Point2| [at(a, c), at(b, c), at(b, d), at(a, d)];
        draw.block(Stuff::Slot, Stuff::Slate, square([2.6, 9.], [1., 7.8]), 1.2);
        draw.block(walls, Stuff::Milk, square([0., 2.6], [0., 10.4]), 4.4);
        draw.block(walls, Stuff::Milk, square([2.6, 9.], [7.8, 10.4]), 5.2);
        draw.block(walls, Stuff::Pale, square([9., 11.6], [0., 10.4]), 3.5);
        draw.block(walls, Stuff::Pale, square([2.6, 4.6], [0., 2.2]), 2.6);
        draw.block(walls, Stuff::Pale, square([6.6, 9.], [0., 2.2]), 2.6);
        draw.block(walls, Stuff::Milk, square([8.2, 11.2], [6.9, 9.9]), 9.);
        draw.block(Stuff::Glow, Stuff::Glow, square([4.1, 6.9], [3.2, 6.]), 1.3);
        draw.climb(&[(at(5.5, 0.9), 1.3), (at(5.5, 3.4), 1.3)]);
    }
}

/// A ring, and the line straight up: on a base out of sight, on a drill just out of the ring.
fn far_tether(draw: &mut Sketch, base: bool) {
    let (mid, r, z, high) = if base { ([-1.3, 1.3], 5.4, 10.6, 32.) } else { ([-2.44, 0.6], 3.6, 6., 9.) };
    let walls = Stuff::Footing;
    draw.body(walls, Stuff::Pale, &[(0., round(mid, r * 1.12)), (z, round(mid, r))]);
    draw.block(Stuff::Ink, Stuff::Ink, round(mid, r * 0.62), z + 0.05);
    if base {
        // The brace leans on it.
        let foot = [[7.4, -4.8], [9., -2.6], [3.2, 0.8], [2.2, -1.2]];
        let knee = [[7.2, -4.4], [8.6, -2.6], [3.2, 0.8], [2.2, -1.2]];
        draw.body(
            walls,
            Stuff::Pale,
            &[(0., foot), (5., knee), (14., [[2.6, -1.4], [3.6, 0.2], [2.8, 0.7], [1.8, -0.9]])],
        );
    } else {
        // The wall that bends around its yard.
        draw.block(walls, Stuff::Pale, [[1., 2.4], [3.4, 4.2], [3., 6.2], [-0.4, 4.2]], 5.5);
        draw.block(walls, Stuff::Pale, [[6.2, -4.2], [7.8, -4.2], [7.4, 2.4], [3., 6.2]], 4.);
    }
    let front = |out: f64| [mid[0], mid[1] - r * out];
    draw.climb(&[(front(1.14), LIE), (front(1.), z), (mid, z), (mid, high)]);
}
