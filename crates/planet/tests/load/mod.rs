//! Reads the scenes that were taken from the original, `art/planet-js`: a mesh for each planet, a view for each picture.

use planet::build::world::{self, Kind, Pose, Stand, Unit};
use planet::*;

/// A planet with its three meshes.
pub struct World {
    pub planet: Planet,
    pub layers: [Mesh; 3],
}

/// One picture of the original and what it was drawn from.
pub struct Shot {
    pub view: View,
    pub frame: Frame,
    pub time: f32,
    pub glow: bool,
    /// Which tiles the original drew for near.
    pub near: Vec<bool>,
    /// Numbers of the palette, row by row, from the upper left.
    pub tones: Vec<u8>,
}

/// Per cent of the pixels that may differ from a picture of the original.
/// Without any shadow a picture differs by .16 to .57, so 1 would prove nothing.
pub fn limit(view: &str) -> f64 {
    if view.ends_with("close") { 0.15 } else { 0.05 }
}

/// Per cent of the pixels of our picture of a scene that differ from the original. Where our needles stand, and a
/// pixel around them, they do not count: those are thicker by now, only their faces are still the same.
pub fn differ(scene: &Scene, ours: &[kit::Tone], theirs: &[u8]) -> f64 {
    // a tone that nothing on ice has shows where they stand
    let mut planet = scene.planet.clone();
    for material in planet.materials.iter_mut().filter(|material| material.needle) {
        (material.walls, material.top) = ([Colour::Dusk; 2], [Colour::Dusk; 2]);
    }
    let marked = Painter::default().draw(&Scene { planet: &planet, ..*scene });
    let wide = marked.width;
    let needle = |i: usize| {
        let around =
            [i.wrapping_sub(wide), i, i + wide].into_iter().flat_map(|i| [i.wrapping_sub(1), i, i + 1]);
        around.filter_map(|i| marked.tones.get(i)).any(|tone| *tone == kit::Tone::Dusk)
    };
    let all = ours.iter().zip(theirs).enumerate();
    let count = all.filter(|(i, (a, b))| **a as u8 != **b && !needle(*i)).count();
    100. * count as f64 / theirs.len() as f64
}

struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (head, rest) = self.0.split_first_chunk().expect("the file ends too early");
        self.0 = rest;
        *head
    }
    fn u8(&mut self) -> u8 {
        self.take::<1>()[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.take())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take())
    }
    fn f32(&mut self) -> f32 {
        f32::from_le_bytes(self.take())
    }
    fn vec3(&mut self) -> Vec3 {
        Vec3::new(self.f32(), self.f32(), self.f32())
    }
    /// A direction in three small numbers.
    fn way(&mut self) -> Vec3 {
        let [x, y, z] = self.take::<3>().map(|b| f32::from(b as i8) / 127.);
        Vec3::new(x, y, z)
    }
    fn list<T>(&mut self, count: usize, mut one: impl FnMut(&mut Self) -> T) -> Vec<T> {
        (0..count).map(|_| one(self)).collect()
    }
}

fn only(near: bool, far: bool) -> Only {
    match (near, far) {
        (true, _) => Only::Near,
        (_, true) => Only::Far,
        _ => Only::Both,
    }
}

/// What stands on the tiles of a planet, wires included, from the text of a `.state` file.
pub fn state(text: &str) -> world::World {
    let lines: Vec<Vec<&str>> =
        text.lines().filter(|line| !line.starts_with('#')).map(|line| line.split(' ').collect()).collect();
    let number = |word: &str| word.parse::<usize>().expect("a number");
    let stand = |line: &Vec<&str>| {
        let kind = match line[0] {
            "sea" => return Stand { kind: Kind::Sea, side: 0, unit: None },
            "empty" => Kind::Empty,
            "base" => Kind::Base,
            "panels" => Kind::Panels,
            "drill" => Kind::Drill,
            "spires" => Kind::Spires,
            other => panic!("nothing is called {other}"),
        };
        let rank = number(line[2]) as u8;
        let unit = (rank > 0).then_some(Unit { rank, pose: Pose::Ready });
        Stand { kind, side: number(line[1]) as u8, unit }
    };
    let stands: Vec<Stand> = lines.iter().map(stand).collect();
    let n = (2..=8).find(|n| 10 * n * n + 2 == stands.len()).expect("a line for each tile");
    let mut world = world::World::new(n, &stands);
    for (id, line) in lines.iter().enumerate() {
        let gate = |word: &&str| world.tiles[id].beside.iter().position(|k| *k == number(word));
        world.sites[id].gates = line.iter().skip(3).map(|word| gate(word).expect("a neighbour")).collect();
    }
    world
}

pub fn world(file: &[u8]) -> World {
    let mut b = Bytes(file);
    assert_eq!(b.u32(), 0x4b52_4d31, "not a mesh");
    let radius = b.f32();
    let [tiles, materials, borders] = [b.u16(), b.u16(), b.u16()].map(usize::from);
    let mut all = vec![material(&mut Bytes(&[0; 6]))]; // the original counts them from 1
    all.extend(b.list(materials, material));
    let tiles = b.list(tiles, |b| Tile { up: b.vec3(), mid: b.vec3(), owner: b.u8(), wood: false });
    let borders = b.list(borders, |b| Border {
        ends: [b.vec3(), b.vec3()],
        tiles: [b.u16(), b.u16()],
        sea: b.u8() != 0,
    });
    let layers = std::array::from_fn(|_| mesh(&mut b));
    World { planet: Planet { home: Home::ICE, radius, tiles, borders, materials: all }, layers }
}

fn material(b: &mut Bytes) -> Material {
    let (ramp, joint, rim, marks, part) = (b.u16(), b.u8(), b.u8(), b.u8(), b.u8());
    let colour = |v: u16, i: u16| Colour::ALL[usize::from(v >> (4 * i) & 15)];
    let pair = |v: u8| [colour(v.into(), 0), colour(v.into(), 1)];
    let mark = |bit: u8| marks & bit != 0;
    Material {
        walls: [colour(ramp, 0), colour(ramp, 1)],
        top: [colour(ramp, 3), colour(ramp, 2)],
        joint: pair(joint),
        rim: pair(rim),
        soft: mark(1),
        framed: mark(2),
        loose: mark(4),
        shines: mark(8),
        sways: mark(16),
        needle: mark(64),
        ghost: mark(128),
        bare: None,
        part: [Part::Plain, Part::Mast, Part::Box, Part::Seal][usize::from(part)],
    }
}

fn mesh(b: &mut Bytes) -> Mesh {
    let count = b.u32() as usize;
    let shared = b.list(count, |b| Point { at: b.vec3(), height: f32::from(b.u16() as i16) / 512. });
    let mut points = Vec::new();
    let count = b.u32() as usize;
    let faces = b.list(count, |b| {
        let (mid, normal, material, marks) = (b.vec3(), b.way().unit(), b.u8(), b.u8());
        let (number, tile, count) = (b.u16(), b.u16(), b.u8());
        let first = points.len() as u32;
        points.extend(b.list(count.into(), |b| shared[usize::from(b.u16())]));
        let joints = match marks & 17 {
            0 => Joints::None,
            1 => Joints::All,
            _ => Joints::Inner,
        };
        let only = only(marks & 4 != 0, marks & 8 != 0);
        let paving = marks & 2 != 0;
        Face {
            mid,
            normal,
            material,
            tile,
            number,
            joints,
            paving,
            only,
            shut: false,
            group: 0,
            first,
            count,
        }
    });
    let count = b.u32() as usize;
    let lines = b.list(count, |b| {
        let (ends, along, hide, least) = ([b.vec3(), b.vec3()], [b.f32(), b.f32()], b.f32(), b.f32());
        let (colour, side, below, marks) = (b.u8(), b.u8(), b.u8(), b.u8());
        let mark = |bit: u8| marks & bit != 0;
        Line {
            ends,
            along,
            hide,
            least,
            side,
            colour: Colour::ALL[usize::from(colour)],
            below: Colour::ALL.get(usize::from(below)).copied(),
            only: only(mark(1), mark(2)),
            field: mark(4),
            whole: mark(8),
            mast: mark(16),
            glows: mark(32),
            net: mark(64),
            turns: false,
            groups: [0; 2],
            tile: b.u16(),
            wall: mark(128).then_some(b.way()),
        }
    });
    let count = b.u32() as usize;
    let panes = b.list(count, |b| Pane { at: b.vec3(), normal: b.vec3(), tile: b.u16() });
    Mesh { points, faces, lines, panes, heads: Vec::new(), runs: Runs::default() }
}

pub fn shot(file: &[u8]) -> Shot {
    let mut b = Bytes(file);
    assert_eq!(b.u32(), 0x4b52_5631, "not a view");
    let (width, height) = (b.u16().into(), b.u16().into());
    let [lon, lat, zoom] = [b.f32(), b.f32(), b.f32()].map(f64::from);
    let (time, glow) = (b.f32(), b.u8() != 0);
    b.take::<{ 1 + 8 + 15 * 4 + 6 * 4 }>(); // the camera of the original, which ours has to find by itself
    let tiles = b.u16().into();
    let near = b.list(tiles, |b| b.u8() != 0);
    let mut tones = Vec::new();
    while tones.len() < width * height {
        let run = b.u8();
        tones.extend(std::iter::repeat_n(run & 7, usize::from(run >> 3) + 1));
    }
    let frame = Frame { width, height, above: 0., below: 0., point: 2. };
    Shot { view: View { lon, lat, zoom, roll: 0. }, frame, time, glow, near, tones }
}

/// The near view of the first planet: 2.667 pixels to a unit, more where the planet is small, from 35.264 degrees.
fn first(shot: &Shot, planet: &Planet) -> Near {
    let whole = View { zoom: 0., ..shot.view };
    let least = Near { scale: 16. / 6., pitch: 35.264, rise: 0., nearest: 16. / 6., sinks: true };
    if shot.view == whole {
        return least;
    }
    let far = Camera::with(least, whole, planet.radius, shot.frame, None).scale;
    let scale = least.scale.max((f64::from(far) * 1.6).min(least.scale * 1.34));
    Near { scale, rise: (0.2 - 24. * scale / shot.frame.height as f64).max(0.), ..least }
}

/// Where the viewer stands and which tiles are near. A shot with tiles of both kinds was taken on the way down from the
/// whole planet, .3 seconds after the change began.
pub fn stand(shot: &Shot, planet: &Planet) -> (Camera, Detail) {
    let mut detail = Detail::new(planet.tiles.len());
    let halfway = shot.near.contains(&true) && shot.near.contains(&false);
    let above = View { zoom: 0., ..shot.view };
    let near = first(shot, planet);
    let last = halfway.then(|| Camera::with(near, above, planet.radius, shot.frame, None));
    let camera = Camera::with(near, shot.view, planet.radius, shot.frame, last.as_ref());
    detail.follow(&camera, planet, halfway);
    if halfway {
        detail.step(0.3);
    }
    (camera, detail)
}
