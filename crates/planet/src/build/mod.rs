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

use std::ops::Range;

use kit::Tone;

use acts::{Acts, Stance};
use marks::{Marks, marks};
use materials::Stuff;
use mesh::{Maker, Top};
use moving::{Built, Move};
use net::Net;

use sphere::{Point2, Point3, SEA, inset, mul};
use storm::Storm;
use tower::{Moments, Turning};
use world::{Kind, Look, Looks, Stand, World, small};

use crate::veil::Veil;
use crate::{
    Blanket, Camera, Colours, Control, Detail, Frame, Fresh, Ground, Home, Joints, Known, Mesh, Only,
    Painter, Planet, Scene, Vec3, View,
};

/// A planet with all that stands on it and the picture of it. Builds and keeps the three layers.
pub struct Globe {
    stands: Vec<Stand>,
    looks: Looks,
    marks: Marks,
    moves: Vec<Move>,
    acts: Acts,
    /// What turns of the towers, where they are in their loops, and those whose moving parts are in the last picture.
    turning: Turning,
    moments: Moments,
    towers: Vec<(usize, f64)>,
    /// None but on the planet of the tether, and how long it had blown in the last picture.
    storm: Option<Storm>,
    blown: Option<f64>,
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
    painter: Painter,
    detail: Detail,
    /// Some tiles went over to the other drawing since the last picture.
    changed: bool,
    camera: Option<Camera>,
}

/// How far inside the edge of a tile its places lie that count as seen or hidden, and how many of the seven suffice.
const INSIDE: f64 = 2.;
const ENOUGH: usize = 4;
/// A tile that leans farther away than this, as a sine, is too flat to point at.
const FACING: f32 = 0.22;
/// Of a tower that leans farther away than this nothing is seen.
const AWAY: f32 = -0.3;
/// Units above the ground of what is flat, such as panels.
const LOW: f64 = 3.;
/// Views that are tried for one that hides nothing: so many degrees apart, so far away.
const STEP: f64 = 4.;
const STEPS: i32 = 15;

impl Globe {
    /// `stands` has one entry for each tile of a planet of size n, by id. Land and sea stay as they are here. All sides are
    /// basalt.
    pub fn new(n: usize, stands: Vec<Stand>) -> Self {
        Self::of(n, stands, Looks::default())
    }

    /// The same with a look for each side.
    pub fn of(n: usize, stands: Vec<Stand>, looks: [impl Into<Look>; 4]) -> Self {
        Self::covered(Blanket::Snow, n, stands, looks)
    }

    /// The same where something else lies on the ground and the buildings.
    pub fn covered(blanket: Blanket, n: usize, stands: Vec<Stand>, looks: [impl Into<Look>; 4]) -> Self {
        Self::laid(blanket, Home::ICE, n, stands, looks.map(Into::into))
    }

    /// The same on the planet of another race.
    pub fn at_home(home: Home, n: usize, stands: Vec<Stand>, looks: [impl Into<Look>; 4]) -> Self {
        let blanket = if home.ground == Ground::Ice { Blanket::Snow } else { Blanket::Nothing };
        Self::laid(blanket, home, n, stands, looks.map(Into::into))
    }

    fn laid(blanket: Blanket, home: Home, n: usize, stands: Vec<Stand>, looks: Looks) -> Self {
        let world = World { blanket, home, ..World::of(n, &stands, looks) };
        let mut sea = Maker::default();
        let ice = homes::water(&world, &mut sea);
        let mut globe = Self::empty(world, ice);
        globe.sea = sea;
        globe.storm = (home.ground == Ground::Moor).then(|| Storm::new(&globe.world));
        (globe.stands, globe.looks) = (stands, looks);
        globe.lay();
        globe
    }

    /// The same planet in other colours from now on.
    pub fn recolour(&mut self, colours: Colours) {
        self.world.home.colours = colours;
        self.planet.home.colours = colours;
    }

    /// The sides look so from the next state on.
    pub fn wear(&mut self, looks: Looks) {
        (self.looks, self.passing) = (looks, true);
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
            looks: Looks::default(),
            marks: Marks::default(),
            moves: Vec::new(),
            acts: Acts::default(),
            turning: Turning::default(),
            moments: Moments::default(),
            towers: Vec::new(),
            storm: None,
            blown: None,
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
            painter: Painter::default(),
            changed: false,
            camera: None,
        }
    }

    /// What stands there now and what the game says about it. Units and marks are a layer of their own, so the ground is
    /// built anew only if something else changed.
    pub fn show(&mut self, stands: Vec<Stand>, marks: Marks) {
        self.set(stands, marks, Vec::new(), false);
    }

    /// The planet lies in fog: one entry for each tile, by id. Without any it does not.
    pub fn veil(&mut self, tiles: &[Known]) {
        if self.painter.veil.tiles != tiles {
            self.painter.veil = Veil::new(tiles, &self.world);
            (self.changed, self.scale) = (true, None);
        }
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
            if let Move::Walk { way, goes, .. } = step
                && let Some(to) = way.last()
                && stands[*to].unit.is_some()
                && self.stands[*to].unit.is_none()
            {
                self.acts.come(*to, run::came(&self.world, &self.moves, way, *goes));
            }
        }
        for (site, stand) in self.world.sites.iter_mut().zip(&stands) {
            site.unit = stand.unit;
        }
        (self.stands, self.marks, self.moves, self.scale) = (stands, marks, moves, None);
        self.passing = passing;
        if !same {
            let (blanket, home) = (self.world.blanket, self.world.home);
            self.world = World { blanket, home, ..World::of(self.world.n, &self.stands, self.looks) };
            self.planet = self.world.planet(&self.ice);
            self.lay();
        }
        let dark = |id: usize| self.moves.contains(&Move::Dark { at: id });
        for (id, tile) in self.planet.tiles.iter_mut().enumerate() {
            tile.owner = if dark(id) { 0 } else { self.world.sites[id].side };
        }
        let mut moves = self.moves.clone();
        for &at in &self.marks.idle {
            if !moves
                .iter()
                .any(|m| matches!(m, Move::Rise { at: on, .. } | Move::Fall { at: on, .. } if *on == at))
            {
                moves.push(Move::Fall { at, share: moving::LEAVES });
            }
        }
        let turning = |id: usize| {
            let mut mesh = Mesh::default();
            self.turning.pose(&self.world, id, self.moments.of(id), &mut mesh);
            mesh
        };
        self.moved = moving::ground(&self.ground.mesh, self.built, &self.world, &moves, turning);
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
        homes::land(world, maker);
        if let Some(storm) = &mut self.storm {
            storm.lay(world, maker);
        }
        ticks::ticks(world, maker);
        self.built = Built::begin(&maker.mesh);
        let before = maker.mesh.lines.len();
        city::build(world, maker);
        panels::panels(world, maker);
        spires::spires(world, maker);
        tower::towers(world, maker);
        self.turning.lay(world);
        for line in &mut maker.mesh.lines[before..] {
            line.colour = world.home.house(line.colour);
        }
        self.built.end(&maker.mesh);
        net::build(world, maker);
        units::settle(&mut self.world, &self.ground.mesh);
    }

    /// The picture of a view. `glow`: whether light runs and the sea sways. `still`: nothing changes little by little.
    pub fn paint(&mut self, view: View, frame: Frame, time: f32, glow: bool, still: bool) -> kit::Picture {
        let camera = Camera::new(view, self.planet.radius, frame, self.camera.as_ref());
        self.detail.follow(&camera, &self.planet, !still && self.camera.is_some());
        let same = !std::mem::take(&mut self.changed)
            && self.scale == Some(camera.scale)
            && self.camera.as_ref() == Some(&camera);
        let stances = self.acts.stances(&self.world, (!still).then_some(time), camera.near);
        let towers = self.turn(&camera, (!still).then_some(time));
        let blown = self.storm.as_mut().map(|storm| storm.go((!still).then_some(time)));
        let calm = stances == self.stances && towers == self.towers && blown == self.blown;
        let fresh = match (same, calm) {
            (false, _) => Fresh::All,
            (true, false) => Fresh::Figures,
            (true, true) => Fresh::Glow,
        };
        // the storm draws only the side that is seen
        if self.scale != Some(camera.scale) || !calm || blown.is_some() && !same {
            (self.stances, self.towers, self.blown) = (stances, towers, blown);
            self.scale = Some(camera.scale);
            self.top.clear();
            let claimed = |step: &Move| if let Move::Claim { at, .. } = step { Some(*at) } else { None };
            let open: Vec<usize> = self.moves.iter().filter_map(claimed).collect();
            marks(&self.world, &mut self.top, &self.marks, camera.scale.into(), &open);
            self.painter.veil.lay(&self.world, &mut self.top);
            let wind = (!still && camera.near).then_some(time);
            moving::top(&self.world, &mut self.top, &self.moves, wind);
            units::squads(&self.world, &mut self.top, &self.stances);
            for (id, moment) in &self.towers {
                self.turning.pose(&self.world, *id, *moment, &mut self.top.mesh);
            }
            if let (Some(storm), Some(blown)) = (&self.storm, blown) {
                let seen = [camera.toward.x, camera.toward.y, camera.toward.z].map(f64::from);
                storm.draw(&self.world, &mut self.top, blown, seen);
            }
        }
        let camera = self.camera.insert(camera);
        let layers = [self.moved.as_ref().unwrap_or(&self.ground.mesh), &self.sea.mesh, &self.top.mesh];
        let time = blown.map_or(time, |blown| blown as f32);
        let scene = Scene { planet: &self.planet, layers, camera, detail: &self.detail, time, glow };
        let mut picture = self.painter.draw_again(&scene, fresh);
        self.mark(&mut picture, time, still);
        picture
    }

    /// The near towers that this camera may show, each with its moment. One without light stands still, and one that rises
    /// or falls belongs to the ground until it is done.
    fn turn(&mut self, camera: &Camera, time: Option<f32>) -> Vec<(usize, f64)> {
        let moves = |id: usize| {
            self.moves.iter().find_map(|step| match *step {
                Move::Rise { at, .. } | Move::Fall { at, .. } if at == id => Some(false),
                Move::Dark { at } if at == id => Some(true),
                _ => None,
            })
        };
        let there = |id: usize| {
            let near = matches!(self.world.sites[id].kind, Kind::Tower { .. }) && self.detail.near[id];
            near && self.planet.tiles[id].up.dot(camera.toward) > AWAY
        };
        let all = 0..self.world.sites.len();
        self.moments.go(time, &self.world.tiles, |id| {
            there(id) && self.world.sites[id].side > 0 && moves(id).is_none()
        });
        let shown = all.filter(|id| there(*id) && moves(*id) != Some(false));
        shown.map(|id| (id, self.moments.of(id))).collect()
    }

    /// What is chosen and where it can go, over the last picture.
    fn mark(&self, picture: &mut kit::Picture, time: f32, still: bool) {
        let (marks, Some(camera)) = (&self.marks, &self.camera) else { return };
        let style = self.world.home.style();
        let fog = &self.painter.veil.tiles;
        if !marks.reach.is_empty() || fog.contains(&Known::Before) {
            let mut lit = vec![marks.reach.is_empty(); self.world.tiles.len()];
            marks.reach.iter().chain(&marks.chosen).for_each(|id| lit[*id] = true);
            lit.iter_mut().zip(fog).for_each(|(lit, known)| *lit &= *known == Known::Now);
            // the ground keeps its tone as long as nothing is chosen
            let reach = if marks.reach.is_empty() { style.land } else { style.reach };
            self.painter.darken(picture, &lit, &crate::Style { reach, ..style });
        }
        let tone = Tone::side(marks.side.max(1) - 1);
        let mut colour = |id: usize, lines: &dyn Fn(f32) -> Vec<Range<f32>>| {
            let tile = &self.world.tiles[id];
            let spot = |[x, y]: Point2| {
                let spot = camera.place(small(tile.ground.at([x, y, 0.])));
                [spot.x, camera.height as f32 - spot.y]
            };
            let (corners, mid): (Vec<_>, _) =
                (tile.outline.iter().map(|p| spot(*p)).collect(), spot([0.; 2]));
            let far = corners.iter().map(|c| (c[0] - mid[0]).hypot(c[1] - mid[1]));
            let room = far.fold(f32::MAX, f32::min) * 3_f32.sqrt() / 2.;
            let lines = lines(room);
            let on = |deep: f32| lines.iter().any(|line| line.contains(&(deep * room)));
            self.painter.colour(picture, id, (&corners, mid), (tone, &style), on);
        };
        if let Some(id) = marks.aim.filter(|id| Some(*id) != marks.chosen) {
            colour(id, &marks::rim);
        }
        if let Some(id) = marks.chosen {
            colour(id, &|room| marks::lines(room, (!still).then_some(time)));
        }
    }

    /// Moves the change between the near and the far drawing on; true if it needs a new picture.
    pub fn step(&mut self, seconds: f32) -> bool {
        let changed = self.detail.step(seconds);
        self.changed |= changed;
        changed
    }

    /// Whether [`Globe::step`] has something to do.
    pub fn changes(&self) -> bool {
        self.detail.changing()
    }

    /// The tile at a pixel of the last picture.
    pub fn pick(&self, x: i32, y: i32) -> Option<usize> {
        self.painter.pick(x, y).map(usize::from)
    }

    /// The tone of its sky.
    pub fn sky(&self) -> Tone {
        crate::steps::tone(self.world.home.style().sky as u8)
    }

    /// Whether a pixel of the last picture shows nothing but the sky and its clouds.
    pub fn is_sky(&self, x: i32, y: i32) -> bool {
        self.painter.is_sky(x, y)
    }

    /// Another sky behind the last picture.
    pub fn behind(&self, picture: &mut kit::Picture, sky: &kit::Picture) {
        self.painter.behind(picture, sky);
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
        self.pixel_in(self.camera.as_ref()?, id, place)
    }

    fn pixel_in(&self, camera: &Camera, id: usize, place: Point3) -> Option<[i32; 2]> {
        if self.up(id).dot(camera.toward) < FACING {
            return None;
        }
        let at = small(self.world.tiles[id].ground.at(place));
        let spot = camera.place(at);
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
        self.camera.as_ref().map_or(Vec::new(), |camera| self.squad(camera, id, *rank))
    }

    fn squad(&self, camera: &Camera, id: usize, rank: u8) -> Vec<[i32; 4]> {
        let (big, wide) = (f64::from(camera.big()), (camera.head() + 0.15) as i32);
        let heads = units::tops(&self.world, id, rank, &Default::default())[0];
        let pixel = |place| self.pixel_in(camera, id, place);
        let figure = |[x, y, z]: Point3| {
            let ([middle, head], [_, foot]) = (pixel([x, y, z * big])?, pixel([x, y, 0.])?);
            Some([middle - wide, head - wide, middle + wide, foot.max(head + wide)])
        };
        heads.into_iter().filter_map(figure).collect()
    }

    /// The first of these views in which these tiles, what is built there and the units on them lie above a row of pixels,
    /// and none of them is turned away.
    pub fn above(
        &self,
        mut views: impl Iterator<Item = View>,
        frame: Frame,
        tiles: &[usize],
        row: i32,
    ) -> Option<View> {
        let mesh = &self.ground.mesh;
        let faces = mesh.faces.iter().filter(|f| f.only != Only::Near && tiles.contains(&f.tile.into()));
        let points = faces.flat_map(|f| &mesh.points[f.first as usize..][..f.count.into()]);
        let points: Vec<Vec3> = points.map(|point| point.at).collect();
        views.find(|view| {
            let camera = Camera::new(*view, self.planet.radius, frame, None);
            let stands = |id: &usize| {
                let unit = self.world.sites[*id].unit;
                let squad = unit.map_or(Vec::new(), |unit| self.squad(&camera, *id, unit.rank));
                self.up(*id).dot(camera.toward) >= FACING && squad.iter().all(|[.., foot]| *foot < row)
            };
            let high = |at: &Vec3| camera.height as f32 - camera.place(*at).y < row as f32;
            tiles.iter().all(stands) && points.iter().all(high)
        })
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
        let view = |[i, j]: [i32; 2]| control.beside(from, f64::from(i) * STEP, f64::from(j) * STEP);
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
