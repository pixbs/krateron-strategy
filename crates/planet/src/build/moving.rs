//! What moves on the planet, one picture at a time. Whoever plays it says how far each move is; nothing here knows time.

use std::collections::HashMap;

use super::materials::{Stuff, materials};
use super::mesh::{Maker, Stroke, Top};
use super::run::{self, Goes};
use super::sphere::{Point2, Point3, add, clip, dot, length, lerp, mul, tile_at, unit};
use super::units::{self, spot};
use super::world::{Kind, Pose, Unit, World, small};
use crate::{Colour, Line, Mesh, Only, Stamp, Vec3};

/// Tiles by their ids; `share` runs from 0 to 1.
#[derive(Clone, Debug, PartialEq)]
pub enum Move {
    /// What is built here comes out of the snow, one column after the other.
    Rise { at: usize, share: f64 },
    /// The light leaves what is built here from above, then the columns fall.
    Fall { at: usize, share: f64 },
    /// The tile has no light.
    Dark { at: usize },
    /// The colour of its new owner runs over the tile, away from the land of that side.
    Claim { at: usize, share: f64 },
    /// The light of a side flies from tile to tile.
    Fly { from: usize, to: usize, side: u8, share: f64 },
    /// A unit that is not in the stands, on its way over these tiles. The last one need not be its own. Where two of
    /// them do not touch it goes over in an arc. The pictures count from 0.
    Walk { way: Vec<usize>, rank: u8, picture: u8, goes: Goes },
    /// A unit that is not in the stands.
    Stand { at: usize, unit: Unit },
}

impl Move {
    /// The same on other tiles.
    pub fn turned(mut self, place: impl Fn(usize) -> usize) -> Self {
        match &mut self {
            Move::Rise { at, .. }
            | Move::Fall { at, .. }
            | Move::Dark { at }
            | Move::Claim { at, .. }
            | Move::Stand { at, .. } => *at = place(*at),
            Move::Fly { from, to, .. } => (*from, *to) = (place(*from), place(*to)),
            Move::Walk { way, .. } => way.iter_mut().for_each(|at| *at = place(*at)),
        }
        self
    }
}

/// Where in the mesh of the ground begins what is built on it, and where it ends.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Built {
    faces: usize,
    lines: [usize; 2],
    panes: usize,
}

impl Built {
    pub fn begin(mesh: &Mesh) -> Self {
        Self { faces: mesh.faces.len(), lines: [mesh.lines.len(); 2], panes: mesh.panes.len() }
    }

    /// What comes later are the wires. They lie on the ground.
    pub fn end(&mut self, mesh: &Mesh) {
        self.lines[1] = mesh.lines.len();
    }
}

/// The last column in the east starts when the first one in the west has come so far.
const APART: f64 = 0.6;
/// In this part of a fall the light goes; at its end all still stands, dark.
pub const LEAVES: f64 = 0.25;
/// From this part of a rise on the wires reach what rises.
const LIT: f64 = 0.7;
/// What is lower than this lies in the snow.
const SNOW: f32 = 0.01;

/// The ground with what rises and falls on it. None if all of it stands.
pub(super) fn ground(mesh: &Mesh, mut built: Built, world: &World, moves: &[Move]) -> Option<Mesh> {
    let moves: Vec<_> = moves
        .iter()
        .filter_map(|step| match *step {
            Move::Rise { at, share } => Some((at, share, true)),
            Move::Fall { at, share } => Some((at, share, false)),
            _ => None,
        })
        .collect();
    if moves.is_empty() {
        return None;
    }
    let mut mesh = mesh.clone();
    for (at, share, rises) in moves {
        let site = Yard::new(&mesh, built, world, at);
        let mut light = f32::INFINITY;
        let share = if rises {
            share
        } else {
            light = site.high() * (1. - share / LEAVES) as f32;
            1. - ((share - LEAVES) / (1. - LEAVES)).max(0.).sqrt()
        };
        let wired = if rises { share >= LIT } else { light > 0. };
        built = site.lower(&mut mesh, built, share, light, wired);
    }
    mesh.faces.retain(|face| face.count > 0);
    Some(mesh)
}

/// Faces that hang together: a needle, a house. In a field all pans do, so there each face goes by itself.
struct Column {
    high: f32,
    east: f64,
}

/// What is built on one tile.
struct Yard {
    tile: usize,
    up: Vec3,
    radius: f32,
    /// Places in the mesh, and to which column each belongs.
    faces: Vec<(usize, usize)>,
    columns: Vec<Column>,
    /// Where the columns touch the ground, for what belongs to the nearest one.
    feet: Vec<(Only, Point2, usize)>,
    flat: [Point3; 2],
}

impl Yard {
    fn new(mesh: &Mesh, built: Built, world: &World, id: usize) -> Self {
        let ground = &world.tiles[id].ground;
        let flat = [ground.x, ground.y];
        let faces = built.faces..mesh.faces.len();
        let faces: Vec<usize> = faces.filter(|i| usize::from(mesh.faces[*i].tile) == id).collect();
        let mut site = Self {
            tile: id,
            up: small(ground.up),
            radius: world.radius as f32,
            faces: Vec::new(),
            columns: Vec::new(),
            feet: Vec::new(),
            flat,
        };
        // Two faces with a point of one plan belong together, near and far apart from each other.
        let mut firsts: HashMap<(u8, [i64; 2]), usize> = HashMap::new();
        let mut leads: Vec<usize> = (0..faces.len()).collect();
        for (i, face) in faces.iter().map(|i| &mesh.faces[*i]).enumerate() {
            for point in &mesh.points[face.first as usize..][..usize::from(face.count)] {
                let plan = site.plan(point.at);
                let key = (face.only as u8, plan.map(|v| (v * 40.).round() as i64));
                let other = *firsts.entry(key).or_insert(i);
                if world.sites[id].kind != Kind::Panels {
                    let (a, b) = (lead(&mut leads, i), lead(&mut leads, other));
                    leads[a.max(b)] = a.min(b);
                }
                site.feet.push((face.only, plan, i));
            }
        }
        let mut columns: HashMap<usize, usize> = HashMap::new();
        for (i, face) in faces.into_iter().enumerate() {
            let lead = lead(&mut leads, i);
            let column = *columns.entry(lead).or_insert_with(|| {
                site.columns.push(Column { high: 0., east: 0. });
                site.columns.len() - 1
            });
            site.faces.push((face, column));
            let face = &mesh.faces[face];
            let points = &mesh.points[face.first as usize..][..usize::from(face.count)];
            let column = &mut site.columns[column];
            column.high = points.iter().fold(column.high, |high, point| high.max(point.height));
            column.east = dot(wide(face.mid), ground.east);
        }
        site.feet.iter_mut().for_each(|(_, _, face)| *face = site.faces[*face].1);
        // A mast is a line, and higher than its house.
        for line in &mesh.lines[built.lines[0]..built.lines[1]] {
            if usize::from(line.tile) == id
                && let Some(column) = site.nearest(line.only, middle(line))
            {
                let high = site.height(line.ends[0]).max(site.height(line.ends[1]));
                site.columns[column].high = site.columns[column].high.max(high);
            }
        }
        site
    }

    /// The column at whose feet something stands that is no face.
    fn nearest(&self, only: Only, at: Vec3) -> Option<usize> {
        let plan = self.plan(at);
        let apart = |foot: &&(Only, Point2, usize)| length([foot.1[0] - plan[0], foot.1[1] - plan[1]]);
        let feet = self.feet.iter().filter(|foot| foot.0 == only || only == Only::Both);
        feet.min_by(|a, b| apart(a).total_cmp(&apart(b))).map(|foot| foot.2)
    }

    fn high(&self) -> f32 {
        self.columns.iter().fold(0., |high, column| high.max(column.high))
    }

    fn plan(&self, at: Vec3) -> Point2 {
        self.flat.map(|axis| dot(wide(at), axis))
    }

    fn height(&self, at: Vec3) -> f32 {
        at.dot(self.up) - self.radius
    }

    /// Sets the columns down until a share of them is out of the snow; above `light` there is no light.
    /// Gives where the rest of the mesh is now.
    fn lower(&self, mesh: &mut Mesh, built: Built, share: f64, light: f32, wired: bool) -> Built {
        let east = || self.columns.iter().map(|column| column.east);
        let (west, wide) = (east().fold(f64::MAX, f64::min), east().fold(f64::MIN, f64::max));
        let drop = |column: &Column| {
            let late = APART * (column.east - west) / (wide - west).max(1.);
            let out = ((1. + APART) * share - late).clamp(0., 1.);
            column.high * ((1. - out) * (1. - out)) as f32
        };
        let drops: Vec<f32> = self.columns.iter().map(drop).collect();
        let owned: Vec<bool> = materials()
            .iter()
            .map(|m| [m.top, m.walls, m.rim].iter().flatten().any(|c| *c == Colour::Owner))
            .collect();
        for (face, column) in &self.faces {
            let drop = drops[*column];
            let face = &mut mesh.faces[*face];
            if owned[usize::from(face.material)] && self.height(face.mid) > light {
                face.material = Stuff::LandDark.place();
            }
            if drop == 0. {
                continue;
            }
            let points = &mut mesh.points[face.first as usize..][..usize::from(face.count)];
            // The painter wants to know the whole length of a needle, also of what is still in the snow.
            let needle = materials()[usize::from(face.material)].needle;
            let step = |height: f32| if needle { drop } else { drop.min(height.max(0.)) };
            if points.iter().all(|point| point.height - drop < SNOW) {
                face.count = 0;
                continue;
            }
            face.mid = face.mid - self.up * step(self.height(face.mid));
            for point in points {
                let step = step(point.height);
                (point.at, point.height) = (point.at - self.up * step, point.height - step);
            }
        }
        let drop = |only: Only, at: Vec3| self.nearest(only, at).map_or(0., |column| drops[column]);
        let (mut i, mut gone) = (0, 0);
        let [from, to] = built.lines;
        mesh.lines.retain_mut(|line| {
            i += 1;
            if usize::from(line.tile) != self.tile || i <= from {
                return true;
            }
            if i > to {
                return wired;
            }
            let mut high = line.ends.map(|end| self.height(end));
            if line.colour == Colour::Owner && high[0].max(high[1]) > light {
                let low = usize::from(high[1] < high[0]);
                if high[low] >= light {
                    gone += 1;
                    return false;
                }
                let left = (light - high[low]) / (high[1 - low] - high[low]);
                line.ends[1 - low] = line.ends[low] + (line.ends[1 - low] - line.ends[low]) * left;
                high[1 - low] = light;
            }
            let drop = drop(line.only, middle(line));
            if drop > 0. && high[0].max(high[1]) - drop < SNOW {
                gone += 1;
                return false;
            }
            for (end, high) in line.ends.iter_mut().zip(high) {
                *end = *end - self.up * drop.min(high.max(0.));
            }
            true
        });
        let mut i = 0;
        mesh.panes.retain_mut(|pane| {
            i += 1;
            if i <= built.panes || usize::from(pane.tile) != self.tile {
                return true;
            }
            let drop = drop(Only::Near, pane.at);
            let stays = drop == 0. || self.height(pane.at) > drop;
            pane.at = pane.at - self.up * drop;
            stays
        });
        Built { lines: [from, to - gone], ..built }
    }
}

fn lead(leads: &mut [usize], mut i: usize) -> usize {
    while leads[i] != i {
        leads[i] = leads[leads[i]];
        i = leads[i];
    }
    i
}

fn middle(line: &Line) -> Vec3 {
    (line.ends[0] + line.ends[1]) * 0.5
}

fn wide(v: Vec3) -> Point3 {
    [v.x.into(), v.y.into(), v.z.into()]
}

/// How high the plate of a claim lies: above the snow, below what is built.
const HIGH: f64 = 0.08;
/// The light that flies is so long, as a part of its way, and drawn in so many pieces.
const TAIL: f64 = 0.3;
const PIECES: usize = 6;

/// What moves on top of the ground. `right`: that of the picture, for a unit walks to the left or to the right.
pub(super) fn top(world: &World, maker: &mut Maker, moves: &[Move], right: Vec3, squads: bool) {
    for step in moves {
        match step {
            Move::Claim { at, share } => claim(world, maker, *at, *share),
            Move::Fly { from, to, side, share } => fly(world, maker, [*from, *to], *side, *share),
            Move::Walk { .. } if squads => run::squad(world, maker, moves, step),
            Move::Walk { way, rank, picture, goes } => {
                let feet: Vec<Point3> = way
                    .iter()
                    .map(|id| {
                        let [x, y] = spot(world, *id);
                        world.tiles[*id].ground.at([x, y, 0.])
                    })
                    .collect();
                let gone = goes.share(way.len(), *picture) * (way.len() - 1) as f64;
                let i = (gone as usize).min(way.len().saturating_sub(2));
                let (from, to) = (feet[i], feet[(i + 1).min(way.len() - 1)]);
                let left = small(to).dot(right) < small(from).dot(right);
                let picture = if left { 5 - picture % 6 } else { picture % 6 };
                let flies = way.get(i + 1).is_some_and(|to| !world.tiles[way[i]].beside.contains(to));
                let pose = if flies { Pose::Ready(0) } else { Pose::Walking(picture) };
                let sizes = units::drawings(Unit { rank: *rank, pose });
                let part = gone - i as f64;
                let ends = [i, (i + 1).min(way.len() - 1)].map(|i| world.tiles[way[i]].ground.up);
                let up = if flies { arc(world, ends, part) } else { 0. };
                let at = lerp(from, to, part);
                let at = small(add(at, mul(unit(at), up)));
                maker.mesh.stamps.push(Stamp { at, tile: way[i] as u16, sizes });
            }
            // a squad is drawn with all others
            Move::Stand { at, unit } if !squads => units::unit(world, maker, *at, *unit),
            Move::Stand { .. } => {}
            Move::Rise { .. } | Move::Fall { .. } | Move::Dark { .. } => {}
        }
    }
}

fn claim(world: &World, maker: &mut Maker, id: usize, share: f64) {
    let (tile, side) = (&world.tiles[id], world.sites[id].side);
    let n = tile.outline.len();
    let own = (0..n).filter(|k| world.sites[tile.beside[*k]].side == side);
    let from = own.map(|k| lerp(tile.outline[k], tile.outline[(k + 1) % n], 0.5)).fold([0.; 2], add);
    let mut plate = tile.outline.clone();
    let long = length(from);
    if long > 0.1 && share < 1. {
        let [x, y] = mul(from, -1. / long);
        let far = tile.outline.iter().map(|p| p[0] * x + p[1] * y).fold(0., f64::max);
        let front = far * (2. * share - 1.);
        plate = clip(&plate, [x * front, y * front], [x * front - y, y * front + x]);
    }
    let plate: Vec<Point3> = plate.iter().map(|[x, y]| [*x, *y, HIGH]).collect();
    maker.on(tile).face(&plate, Stuff::Glow, Top::default());
}

/// How high something is that flies from one place to another.
fn arc(world: &World, [from, to]: [Point3; 2], t: f64) -> f64 {
    let high = 8. + length(add(from, mul(to, -1.))) * world.radius * 0.3;
    4. * high * t * (1. - t)
}

fn fly(world: &World, maker: &mut Maker, ends: [usize; 2], side: u8, share: f64) {
    let [from, to] = ends.map(|id| world.tiles[id].ground.up);
    let place = |t: f64| (unit(lerp(from, to, t)), arc(world, [from, to], t) + 1.);
    let look = Stroke { side, hide: 2., ..Stroke::default() };
    for i in 0..PIECES {
        let [a, b] = [i, i + 1].map(|i| (share - TAIL * i as f64 / PIECES as f64).clamp(0., 1.));
        if a == b {
            continue;
        }
        let tile = tile_at(&world.tiles, place(a).0, None);
        let points = [a, b].map(|t| {
            let (up, high) = place(t);
            let [x, y] = tile.ground.flatten(up);
            [x, y, high]
        });
        maker.on(tile).line(&points, look);
    }
}
