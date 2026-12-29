//! From the state of a game to meshes. One file for each builder; `docs/engine.md` says what they owe the painter.

pub mod acts;
mod caps;
pub mod chance;
pub mod city;
mod contour;
mod crust;
mod dunes;
mod flow;
pub mod homes;
pub mod land;
pub mod lift;
pub mod marks;
pub mod materials;
pub mod mesh;
pub mod moving;
pub mod net;
pub mod panels;
mod pearl;
mod plans;
pub mod run;
pub mod sea;
pub mod sphere;
pub mod spires;
mod storm;
pub mod ticks;
pub mod tower;
pub mod units;
mod wind;
pub mod world;

use acts::{Acts, Stance};
use marks::{Marks, marks};
use materials::Stuff;
use mesh::{Maker, Top};
use moving::{Built, Move};
use net::Net;
use sphere::{Point3, SEA, inset, mul};
use storm::{Meadow, Rollers};
use world::{Kind, Races, Stand, World, small};

use crate::{
    Blanket, Camera, Control, Detail, Frame, Fresh, Home, Joints, Mesh, Only, Painter, Planet, Scene, Vec3,
    View,
};

/// A planet with all that stands on it and the picture of it. Builds and keeps the three layers.
pub struct Globe {
    stands: Vec<Stand>,
    races: Races,
    marks: Marks,
    moves: Vec<Move>,
    acts: Acts,
    /// How they stand in the last picture.
    stances: Vec<(usize, u8, [Stance; 3])>,
    /// What is shown is on the way from one state to the next.
    passing: bool,
    world: World,
    net: Net,
    ice: Vec<bool>,
    planet: Planet,
    ground: Maker,
    built: Built,
    /// The ground while something rises or falls on it.
    moved: Option<Mesh>,
    sea: Maker,
    top: Maker,
    /// Pixels per unit for which the top was built; none if it has to be built anew.
    scale: Option<f32>,
    /// None but on the planet of the tether, and for which second they were drawn.
    rollers: Rollers,
    meadow: Meadow,
    rolled: Option<f32>,
    painter: Painter,
    detail: Detail,
    /// Seconds until the tiles that a tap takes stand all the way up; none if they do.
    rising: Option<f32>,
    /// Some tiles went over to the other drawing since the last picture.
    changed: bool,
    camera: Option<Camera>,
}

/// How far inside the edge of a tile its places lie that count as seen or hidden, and how many of the seven suffice.
const INSIDE: f64 = 2.;
const ENOUGH: usize = 4;
/// A tile that leans farther away than this, as a sine, is too flat to point at.
const FACING: f32 = 0.22;
/// Units above the ground of what is flat, such as panels.
const LOW: f64 = 3.;
/// Views that are tried for one that hides nothing: so many degrees apart, so far away.
const STEP: f64 = 4.;
const STEPS: i32 = 15;

impl Globe {
    /// `stands` has one entry for each tile of a planet of size n, by id. Land and sea stay as they are here. All sides are
    /// basalt.
    pub fn new(n: usize, stands: Vec<Stand>) -> Self {
        Self::of(n, stands, Races::default())
    }

    /// The same with a race for each side.
    pub fn of(n: usize, stands: Vec<Stand>, races: Races) -> Self {
        Self::covered(Blanket::Snow, n, stands, races)
    }

    /// The same where something else lies on the ground and the buildings.
    pub fn covered(blanket: Blanket, n: usize, stands: Vec<Stand>, races: Races) -> Self {
        Self::laid(blanket, Home::Ice, n, stands, races)
    }

    /// The same on the planet of another race.
    pub fn at_home(home: Home, n: usize, stands: Vec<Stand>, races: Races) -> Self {
        Self::laid(if home == Home::Ice { Blanket::Snow } else { Blanket::Nothing }, home, n, stands, races)
    }

    fn laid(blanket: Blanket, home: Home, n: usize, stands: Vec<Stand>, races: Races) -> Self {
        let world = World { blanket, home, ..World::of(n, &stands, races) };
        let mut sea = Maker::default();
        let ice = if home == Home::Ice { sea::sea(&world, &mut sea) } else { homes::water(&world, &mut sea) };
        let mut globe = Self::empty(world, ice);
        globe.sea = sea;
        if home == Home::Moor {
            globe.rollers = Rollers::new(&globe.world);
        }
        (globe.stands, globe.races) = (stands, races);
        globe.lay();
        globe
    }

    /// A planet nobody has seen yet: dark, nothing but its tiles.
    pub fn closed(n: usize) -> Self {
        let tiles = 10 * n * n + 2;
        let stands = vec![Stand { kind: Kind::Sea, side: 0, unit: None }; tiles];
        let mut globe = Self::empty(World::new(n, &stands), vec![true; tiles]);
        for tile in &globe.world.tiles {
            // Frozen all over: between two plates on the water the painter draws the border black.
            let deep = globe.world.radius + SEA;
            let plate: Vec<Point3> = tile
                .outline
                .iter()
                .map(|p| mul(*p, deep / globe.world.radius))
                .map(|[x, y]| [x, y, SEA])
                .collect();
            let number = globe.sea.number();
            let top = Top { number, joints: Joints::All, mid: Some([0., 0., SEA]), ..Top::default() };
            globe.sea.on(tile).face(&plate, Stuff::Plate, top);
        }
        globe
    }

    fn empty(world: World, ice: Vec<bool>) -> Self {
        Self {
            stands: Vec::new(),
            races: Races::default(),
            marks: Marks::default(),
            moves: Vec::new(),
            acts: Acts::default(),
            stances: Vec::new(),
            passing: false,
            planet: world.planet(&ice),
            detail: Detail::new(world.tiles.len()),
            world,
            net: Net::default(),
            ice,
            ground: Maker::default(),
            built: Built::default(),
            moved: None,
            sea: Maker::default(),
            top: Maker::default(),
            scale: None,
            rollers: Rollers::default(),
            meadow: Meadow::default(),
            rolled: None,
            painter: Painter::default(),
            rising: None,
            changed: false,
            camera: None,
        }
    }

    /// What stands there now and what the game says about it. Units and marks are a layer of their own, so the ground is
    /// built anew only if something else changed.
    pub fn show(&mut self, stands: Vec<Stand>, marks: Marks) {
        self.set(stands, marks, Vec::new(), false);
    }

    /// The same on the way from one state to the next, with what moves. It leaves no trace: the net of wires goes on from
    /// what [`Globe::show`] got last.
    pub fn play(&mut self, stands: Vec<Stand>, marks: Marks, moves: Vec<Move>) {
        self.set(stands, marks, moves, true);
    }

    fn set(&mut self, stands: Vec<Stand>, marks: Marks, moves: Vec<Move>, passing: bool) {
        let below = |s: &Stand| (s.kind, s.side);
        let same = stands.iter().map(below).eq(self.stands.iter().map(below)) && (passing || !self.passing);
        self.acts.change([&self.stands, &stands], &moves);
        for step in &self.moves {
            if let Move::Walk { way, rank, goes, .. } = step
                && let Some(to) = way.last()
                && stands[*to].unit.is_some()
                && self.stands[*to].unit.is_none()
            {
                self.acts.come(*to, run::came(&self.world, &self.moves, way, *rank, *goes));
            }
        }
        for (site, stand) in self.world.sites.iter_mut().zip(&stands) {
            site.unit = stand.unit;
        }
        (self.stands, self.marks, self.moves, self.scale) = (stands, marks, moves, None);
        self.passing = passing;
        if !same {
            let (blanket, home) = (self.world.blanket, self.world.home);
            self.world = World { blanket, home, ..World::of(self.world.n, &self.stands, self.races) };
            self.planet = self.world.planet(&self.ice);
            self.lay();
        }
        let dark = |id: usize| self.moves.contains(&Move::Dark { at: id });
        for (id, tile) in self.planet.tiles.iter_mut().enumerate() {
            tile.owner = if dark(id) { 0 } else { self.world.sites[id].side };
            tile.raised = match lift::rises(&self.marks, id) {
                true if tile.raised == lift::STEPS[1] => tile.raised,
                true => lift::STEPS[0],
                false => 0.,
            };
        }
        self.raise();
    }

    /// The ground with what moves on it and what stands up.
    fn raise(&mut self) {
        let mut moves = self.moves.clone();
        for &at in &self.marks.idle {
            if !moves
                .iter()
                .any(|m| matches!(m, Move::Rise { at: on, .. } | Move::Fall { at: on, .. } if *on == at))
            {
                moves.push(Move::Fall { at, share: moving::LEAVES });
            }
        }
        self.moved = moving::ground(&self.ground.mesh, self.built, &self.world, &moves);
        let tiles = &self.planet.tiles;
        let waits = tiles.iter().any(|tile| tile.raised == lift::STEPS[0]);
        self.rising = waits.then(|| self.rising.unwrap_or(lift::PAUSE));
        if tiles.iter().any(|tile| tile.raised > 0.) {
            let mut maker = Maker::default();
            maker.mesh = self.moved.take().unwrap_or_else(|| self.ground.mesh.clone());
            lift::lift(&mut maker.mesh, tiles);
            lift::walls(&self.world, tiles, &mut maker);
            self.moved = Some(maker.mesh);
        }
    }

    /// The second step up.
    fn rise(&mut self) {
        self.planet
            .tiles
            .iter_mut()
            .filter(|tile| tile.raised > 0.)
            .for_each(|tile| tile.raised = lift::STEPS[1]);
        self.scale = None;
        self.raise();
    }

    /// The ground and what is built on it, in the order of the original.
    fn lay(&mut self) {
        if self.passing {
            self.net.clone().plan(&mut self.world);
        } else {
            self.net.plan(&mut self.world);
        }
        let (world, maker) = (&self.world, &mut self.ground);
        maker.clear();
        if world.home == Home::Ice {
            land::land(world, maker)
        } else {
            homes::land(world, maker)
        }
        if world.home == Home::Moor {
            self.meadow = Meadow::new(world, maker);
        }
        ticks::ticks(world, maker);
        self.built = Built::begin(&maker.mesh);
        let before = maker.mesh.lines.len();
        city::build(world, maker);
        panels::panels(world, maker);
        spires::spires(world, maker);
        tower::towers(world, maker);
        for line in &mut maker.mesh.lines[before..] {
            line.colour = world.home.house(line.colour);
        }
        self.built.end(&maker.mesh);
        net::build(world, maker);
        units::settle(&mut self.world, &self.ground.mesh);
    }

    /// The picture of a view. `glow`: whether light runs and the sea sways. `still`: nothing changes little by little.
    pub fn paint(&mut self, view: View, frame: Frame, time: f32, glow: bool, still: bool) -> kit::Picture {
        if still && self.rising.is_some() {
            self.rise();
        }
        let camera = Camera::new(view, self.planet.radius, frame, self.camera.as_ref());
        self.detail.follow(&camera, &self.planet, !still && self.camera.is_some());
        let same = !std::mem::take(&mut self.changed)
            && self.scale == Some(camera.scale)
            && self.camera.as_ref() == Some(&camera);
        let stances = self.acts.stances(&self.world, (!still).then_some(time));
        // the sea stands still where nothing moves
        let rolled = (!self.rollers.is_empty()).then_some(if glow { time } else { 0. });
        let calm = stances == self.stances && rolled == self.rolled;
        let fresh = match (same, calm) {
            (false, _) => Fresh::All,
            (true, false) => Fresh::Figures,
            (true, true) => Fresh::Glow,
        };
        if self.scale != Some(camera.scale) || !calm || rolled.is_some() && !same {
            self.stances = stances;
            self.rolled = rolled;
            self.scale = Some(camera.scale);
            self.top.clear();
            let claimed = |step: &Move| if let Move::Claim { at, .. } = step { Some(*at) } else { None };
            let open: Vec<usize> = self.moves.iter().filter_map(claimed).collect();
            marks(&self.world, &mut self.top, &self.marks, camera.scale.into(), &open);
            moving::top(&self.world, &mut self.top, &self.moves);
            units::squads(&self.world, &mut self.top, &self.stances);
            let seen = [camera.toward.x, camera.toward.y, camera.toward.z].map(f64::from);
            if let Some(time) = rolled {
                self.meadow.draw(&self.world, &mut self.top, time.into(), seen);
            }
            lift::lift(&mut self.top.mesh, &self.planet.tiles);
            if let Some(time) = rolled {
                self.rollers.draw(&self.world, &mut self.top, time.into(), seen);
            }
        }
        let camera = self.camera.insert(camera);
        let layers = [self.moved.as_ref().unwrap_or(&self.ground.mesh), &self.sea.mesh, &self.top.mesh];
        let scene = Scene { planet: &self.planet, layers, camera, detail: &self.detail, time, glow };
        self.painter.draw_again(&scene, fresh)
    }

    /// Moves the change between the near and the far drawing on, and what rises; true if it needs a new picture.
    pub fn step(&mut self, seconds: f32) -> bool {
        self.rising = self.rising.map(|left| left - seconds);
        let up = self.rising.is_some_and(|left| left <= 0.);
        if up {
            self.rise();
        }
        let changed = self.detail.step(seconds) || up;
        self.changed |= changed;
        changed
    }

    /// Whether [`Globe::step`] has something to do.
    pub fn changes(&self) -> bool {
        self.detail.changing() || self.rising.is_some()
    }

    /// The tile at a pixel of the last picture.
    pub fn pick(&self, x: i32, y: i32) -> Option<usize> {
        self.painter.pick(x, y).map(usize::from)
    }

    /// The tile of the unit whose body is seen at a pixel of the last picture.
    pub fn body(&self, x: i32, y: i32) -> Option<usize> {
        self.painter.body(x, y).map(usize::from)
    }

    /// Where the middle of a tile lies in the last picture, or a place so many units above it. None if it is turned away.
    pub fn at(&self, id: usize, high: f64) -> Option<[i32; 2]> {
        self.pixel(id, [0., 0., high])
    }

    fn pixel(&self, id: usize, place: Point3) -> Option<[i32; 2]> {
        let camera = self.camera.as_ref()?;
        if self.up(id).dot(camera.toward) < FACING {
            return None;
        }
        let (tile, at) = (&self.planet.tiles[id], small(self.world.tiles[id].ground.at(place)));
        let spot = camera.place(at + tile.up * tile.raised);
        Some([spot.x, camera.height as f32 - spot.y].map(|v| (v + 0.5).floor() as i32))
    }

    /// The highest pixel of what stands on a tile: of its unit first, for that is what one looks for.
    pub fn top(&self, id: usize) -> Option<[i32; 2]> {
        let camera = self.camera.as_ref()?;
        if let Some((_, rank, stances)) = self.stances.iter().find(|(at, ..)| *at == id) {
            let tops = units::tops(&self.world, id, *rank, stances);
            let place = |[x, y, z]: Point3| self.pixel(id, [x, y, z * f64::from(camera.big())]);
            let (heads, spears): (Vec<_>, Vec<_>) = (
                tops[0].into_iter().filter_map(place).collect(),
                tops[1].into_iter().filter_map(place).collect(),
            );
            let x = heads.iter().map(|[x, _]| x).sum::<i32>() / 3;
            // a head is a disc in the picture, from wherever one looks
            let heads = heads.iter().map(|[_, y]| y - camera.head().ceil() as i32);
            return Some([x, heads.chain(spears.iter().map(|[_, y]| *y)).min()?]);
        }
        let [x, y] = self.at(id, LOW)?;
        if !tall(self.world.sites[id].kind) {
            return Some([x, y]);
        }
        let roof = (0..y).find(|y| (-6..=6).any(|aside| self.pick(x + aside, *y) == Some(id)));
        Some([x, roof.unwrap_or(y)])
    }

    /// Left, top, right and bottom of each figure of the unit on a tile, from the head to the feet, as it stands at rest:
    /// what keeps away from it does not tremble with its breath.
    pub fn figures(&self, id: usize) -> Vec<[i32; 4]> {
        let Some((_, rank, _)) = self.stances.iter().find(|(at, ..)| *at == id) else { return Vec::new() };
        let Some(camera) = &self.camera else { return Vec::new() };
        let (big, wide) = (f64::from(camera.big()), (camera.head() + 0.15) as i32);
        let heads = units::tops(&self.world, id, *rank, &Default::default())[0];
        let figure = |[x, y, z]: Point3| {
            let ([middle, head], [_, foot]) = (self.pixel(id, [x, y, z * big])?, self.pixel(id, [x, y, 0.])?);
            Some([middle - wide, head - wide, middle + wide, foot.max(head + wide)])
        };
        heads.into_iter().filter_map(figure).collect()
    }

    /// The direction of a tile.
    pub fn up(&self, id: usize) -> Vec3 {
        self.planet.tiles[id].up
    }

    /// The nearest view, as near as now, that has all these tiles in the picture and no base, drill or tower before them.
    pub fn clear_view(&self, control: &Control, frame: Frame, tiles: &[usize]) -> Option<View> {
        let ups: Vec<Vec3> = tiles.iter().map(|id| self.up(*id)).collect();
        let walls = self.walls(tiles);
        let from = control.view();
        let mut ways: Vec<[i32; 2]> =
            (-STEPS..=STEPS).flat_map(|i| (-STEPS..=STEPS).map(move |j| [i, j])).collect();
        ways.sort_by_key(|[i, j]| i * i + j * j);
        let level = crate::maths::cos(from.lat.to_radians()).max(0.2);
        let view = |[i, j]: [i32; 2]| {
            let (lon, lat) = (from.lon + f64::from(i) * STEP / level, from.lat + f64::from(j) * STEP);
            control.bound(View { lon, lat, ..from })
        };
        ways.into_iter().map(view).find(|view| {
            control.sees(*view, &ups) && {
                let eye = Camera::new(*view, self.planet.radius, frame, None).eye;
                tiles.iter().all(|id| self.shows(eye, *id, &walls))
            }
        })
    }

    /// The sides of the blocks that a base, a drill or a tower is from far away, for all that stand near these tiles.
    fn walls(&self, tiles: &[usize]) -> Vec<Wall> {
        let near = |id: usize| {
            tiles.iter().any(|t| self.up(*t).dot(self.up(id)) * self.planet.radius > self.planet.radius - 25.)
        };
        let hides = |id: usize| tall(self.world.sites[id].kind) && near(id);
        let mesh = &self.ground.mesh;
        let faces = mesh.faces.iter().filter(|f| f.only == Only::Far && hides(f.tile.into()));
        let wall = |f: &crate::Face| {
            let points = &mesh.points[f.first as usize..][..f.count.into()];
            Wall { tile: f.tile.into(), normal: f.normal, points: points.iter().map(|p| p.at).collect() }
        };
        faces.map(wall).collect()
    }

    fn shows(&self, eye: Vec3, id: usize, walls: &[Wall]) -> bool {
        let tile = &self.world.tiles[id];
        let ring = inset(&tile.outline, INSIDE);
        let places = ring.iter().chain([&[0.; 2]]).map(|[x, y]| small(tile.ground.at([*x, *y, 0.1])));
        let free = |p: &Vec3| !walls.iter().any(|wall| wall.tile != id && wall.stops(*p, eye));
        places.filter(free).count() >= ENOUGH
    }
}

/// Whether what stands there is high enough to hide a tile.
fn tall(kind: Kind) -> bool {
    matches!(kind, Kind::Base | Kind::Drill | Kind::Tower { .. })
}

struct Wall {
    tile: usize,
    normal: Vec3,
    points: Vec<Vec3>,
}

impl Wall {
    /// Whether it stands between a place and the eye.
    fn stops(&self, place: Vec3, eye: Vec3) -> bool {
        let way = eye - place;
        let t = (self.points[0] - place).dot(self.normal) / way.dot(self.normal);
        let hit = place + way * t;
        let ends = self.points.iter().zip(self.points.iter().cycle().skip(1));
        t > 0. && t < 1. && ends.clone().all(|(a, b)| (*b - *a).cross(hit - *a).dot(self.normal) >= 0.)
    }
}
