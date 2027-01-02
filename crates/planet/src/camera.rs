//! Where the viewer stands, and which tiles are drawn for near.

use crate::maths::{cos, hash, mix, power, sin};
use crate::{Head, Planet, Vec3, turn};

/// Tangent of half the angle of the lens, which is 25 degrees.
const HALF_LENS: f64 = 0.221_694_662_642_939_88;
/// So much of the free width or height a planet of size 2 or 3 fills at least.
const FILLS: f64 = 0.68;
/// Points of the system to a unit of ground on a larger one: a tile is 93 wide.
const UNIT: f64 = 4.5;
/// What has to fit around the planet.
const AIR: f64 = 9.;
/// From so many pixels per unit the near drawing starts, and it stays until they fall below the second number.
const FINE: [f64; 2] = [1.3, 1.2];
const FIRST: [f64; 2] = [1.8, 1.62];
/// Near is at least so many times nearer than the whole planet, and the nearest view so many times nearer than Near.
const STEP: f64 = 1.5;
const NEAREST: f64 = 3.;
/// How far the light goes from the whole planet to that of the kit: on the smallest planet, and at least.
const SIDE: f64 = 0.62;
const LEAST: f64 = 0.35;
/// Near, the picture goes to a spot so many degrees above the middle of the planet, where all that stands is upright.
/// 0: the middle of the planet stays in the middle.
const RISES: f64 = 30.;
/// How far the smallest of the first planets moves down for the city on it.
const TALL: f64 = 6.;
/// So much of the net of tiles has gone when the near drawing starts.
const THIN: f64 = 0.66;
/// Seconds in which the change between the two drawings runs over the picture.
const WAVE: f32 = 0.55;
/// The sun of the kit: right, up, towards the viewer.
const SUN: Vec3 = Vec3::new(0.430_108_86, 0.349_681_16, 0.832_305);
/// For the whole planet it stands 18 degrees beside the viewer, so that the night side is a slim crescent.
const HIGH: Vec3 = Vec3::new(0.239_773, 0.194_936_93, 0.951_056_5);

/// How the ground is seen from near: the numbers of `docs/play.md`, "View".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Near {
    /// Pixels per unit.
    pub scale: f64,
    /// Height of the camera above the ground, degrees.
    pub pitch: f64,
    /// So far above the middle of the picture the tile in the middle lies, in heights of the picture.
    pub rise: f64,
    /// Pixels per unit where it comes no nearer.
    pub nearest: f64,
    /// The first planet: from straight above the whole ball the camera sinks to `pitch` as it comes near, and the near
    /// drawing starts later.
    pub sinks: bool,
}

impl Near {
    pub fn of(radius: f32, frame: Frame) -> Self {
        let whole = radius < 50.; // sizes 2 and 3
        let least = if whole { FILLS * frame.side() / 2. / f64::from(radius) } else { UNIT / frame.point };
        let least = least.max(3.);
        let scale = least.max(STEP * fit(radius, frame));
        Self { scale, pitch: 90., rise: 0., nearest: NEAREST * least, sinks: false }
    }
}

/// How high the edge of the air stands above the ground around a large planet, and so much more or less it is towards the
/// sun or away from it.
pub(crate) const AIRS: [f32; 2] = [2.7, 4.6];

/// The part of it that a planet of this radius has.
pub(crate) fn thick(radius: f32) -> f32 {
    mix(0.45, 1., (radius / 98.).min(1.))
}

/// Pixels per unit at which the whole planet fills what is free.
pub(crate) fn fit(radius: f32, frame: Frame) -> f64 {
    let (r, focal) = (f64::from(radius), frame.focal());
    let fit = frame.side() * 0.46 / focal;
    let away = (r + AIR) * (1. + fit * fit).sqrt() / fit - r;
    focal / away
}

/// Longitude and latitude in the middle of the planet in degrees; zoom 0 is the whole planet, 1 is [`Near`], and
/// it goes on beyond that.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct View {
    pub lon: f64,
    pub lat: f64,
    pub zoom: f64,
    /// Degrees by which the picture is turned to the left. 0: north is up.
    pub roll: f64,
}

/// Pixels of the picture, and how many of them the interface covers above and below.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub above: f64,
    pub below: f64,
    /// Points of the system for each pixel.
    pub point: f64,
}

impl Frame {
    /// The shorter side of what is free.
    pub(crate) fn side(&self) -> f64 {
        (self.width as f64).min(self.height as f64 - self.above - self.below)
    }

    fn focal(&self) -> f64 {
        (self.height as f64).min(self.width as f64 * 1.25) / 2. / HALF_LENS
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    /// How the planet lies after snapping: the ground in the middle moves by whole pixels, so nothing crawls.
    axes: turn::Axes,
    pub right: Vec3,
    pub up: Vec3,
    pub toward: Vec3,
    pub eye: Vec3,
    /// Towards the sun.
    pub sun: Vec3,
    pub focal: f32,
    /// The picture is moved up by so many pixels.
    pub shift: f32,
    /// Degrees from the middle of the planet up to the spot in the middle of what is free.
    pub rises: f64,
    /// Pixels that a unit of ground takes there, to the east and to the north.
    pub stride: [f64; 2],
    /// Pixels per unit in the middle of the planet.
    pub scale: f32,
    /// Whether this is near enough for the near drawing.
    pub near: bool,
    pub(crate) upright: f32,
    pub(crate) net: f32,
    pub width: usize,
    pub height: usize,
}

impl Camera {
    /// Pixels from the middle of the head of a figure to its edge.
    pub(crate) fn head(&self) -> f32 {
        (Head::RADIUS * self.scale * self.big()).max(Head::LEAST)
    }

    /// `last`: the camera of the last picture, from which this one moves in whole pixels.
    pub fn new(view: View, radius: f32, frame: Frame, last: Option<&Camera>) -> Self {
        Self::with(Near::of(radius, frame), view, radius, frame, last)
    }

    /// The same with another near view, for the pictures of the first planet.
    pub fn with(near: Near, view: View, radius: f32, frame: Frame, last: Option<&Camera>) -> Self {
        let (h, r, focal) = (frame.height as f64, f64::from(radius), frame.focal());
        let far = near.scale.min(fit(radius, frame));
        let scale = far * power(near.scale / far, view.zoom);
        let t = ((view.zoom - 0.05) / 0.75).clamp(0., 1.);
        let down = if near.sinks { t * t * (3. - 2. * t) } else { 0. };
        let least = if near.sinks { 0. } else { LEAST };
        let turned = (SIDE * ((98. - r) / 50.).clamp(0., 1.)).max(least);
        let k = turned + (1. - turned) * down;
        let tilt = (90. - (90. - near.pitch) * k).to_radians();
        let (s, q) = (sin(tilt), cos(tilt));

        let near_by = view.zoom.clamp(0., 1.);
        let rises = if near.sinks { 0. } else { RISES * near_by * near_by * (3. - 2. * near_by) };
        let (high, wide) = (r * sin(rises.to_radians()), r * cos(rises.to_radians()));
        let away = r + focal / scale - wide;
        let stride = [focal / away, focal * (away * wide - high * high) / (away * away * r)];

        // it moves only when it is well past half a pixel, so nothing trembles
        let snap =
            |v: f64, step: f64| if v.abs() < 0.75 * step { 0. } else { (v / step + 0.5).floor() * step };
        let [east, north] = stride.map(|stride| 1. / (stride * r));
        let axes = match last {
            None => {
                let lat = snap(view.lat, north.to_degrees() / s);
                // Near a pole a step of longitude would turn all of the picture.
                let level = cos((lat + rises).to_radians());
                let lon = if level > 0.71 { snap(view.lon, east.to_degrees() / level) } else { view.lon };
                turn::of(View { lon, lat, ..view })
            }
            Some(last) => {
                // around the lines to the right, up and towards the viewer where the spot is
                let (sr, cr) = (sin(rises.to_radians()), cos(rises.to_radians()));
                let lines = [[1., 0., 0.], [0., cr, -sr], [0., sr, cr]];
                let edge = 1. / (scale * r).min(frame.width.max(frame.height) as f64);
                let way = turn::parts(turn::way(last.axes, turn::of(view)), lines);
                let steps = [north / s, east, edge];
                let way = std::array::from_fn(|i| snap(way[i], steps[i]));
                turn::turned(last.axes, turn::sum(way, lines))
            }
        };
        let [right, north, c] = axes.map(turn::rough);
        let toward = c * s as f32 - north * q as f32;
        let up = north * s as f32 + c * q as f32;
        let eye = c * (r * down) as f32 + toward * (r * (1. - down)) as f32 + toward * (focal / scale) as f32;
        let shift = (frame.below - frame.above) / 2. * (1. - down) + near.rise * h * down
            - high * stride[0]
            - if near.sinks { (1. - down) * turned * TALL * far } else { 0. };
        let fine = if near.sinks { FIRST } else { FINE };
        let from = (far * 1.06).max(fine[0] - 0.5);
        let gone = if from < fine[0] { ((scale - from) / (fine[0] - from)).clamp(0., 1.) } else { 1. };
        let light = HIGH + (SUN - HIGH) * k as f32;
        Self {
            axes,
            right,
            up,
            toward,
            eye,
            sun: (right * light.x + up * light.y + toward * light.z).unit(),
            focal: focal as f32,
            shift: (shift + 0.5).floor() as f32,
            rises,
            stride,
            scale: scale as f32,
            near: scale >= fine[usize::from(last.is_some_and(|c| c.near))],
            upright: (((1. - k) * 3.).clamp(0., 1.) * 0.75) as f32,
            net: (1. - THIN * gone) as f32,
            width: frame.width,
            height: frame.height,
        }
    }

    /// The edge of the air as a circle in the picture: its middle, right and below of the upper left corner, and its
    /// radius. The air stands higher towards the sun, so the middle lies beside that of the planet.
    pub fn air(&self, radius: f32) -> [f64; 3] {
        let to = self.eye * -1.;
        let (x, y, deep) = (to.dot(self.right), to.dot(self.up), -to.dot(self.toward));
        let aside = x.hypot(y);
        // The rim of a ball, seen past its middle, lies farther out on the far side.
        let (lean, half) = ((aside / deep).atan(), (radius / to.length()).asin());
        let [near, far] = [lean - half, lean + half].map(|angle| angle.tan() * self.focal);
        let out = if aside > 0. { (near + far) / 2. / aside } else { 0. };
        let wide = (far - near) / 2.;
        let [low, high] = AIRS.map(|high| high * thick(radius) * wide / radius);
        let sun = |axis| self.sun.dot(axis) * high;
        let sinks = radius / to.length();
        let flat = (1. - sinks * sinks).sqrt();
        let (right, up) = (x * out + sun(self.right) * flat, y * out + sun(self.up) * flat);
        let (width, height) = (self.width as f32, self.height as f32);
        [width / 2. + right, height / 2. - self.shift - up, wide + low + sun(self.toward) * sinks]
            .map(f64::from)
    }

    /// The pixel of a place, counted from the lower left, and one over its distance.
    pub(crate) fn place(&self, p: Vec3) -> Spot {
        let v = p - self.eye;
        let near = -1. / v.dot(self.toward);
        let k = self.focal * near;
        Spot {
            x: v.dot(self.right) * k + self.width as f32 * 0.5,
            y: v.dot(self.up) * k + self.height as f32 * 0.5 + self.shift,
            near,
        }
    }

    /// So much larger the figures of a squad are drawn: the farther away, the larger.
    pub(crate) fn big(&self) -> f32 {
        (1.75 / self.scale).clamp(1., 1.5)
    }
}

/// A place in the picture. `near` is one over the distance: it is straight along every line of the picture.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Spot {
    pub x: f32,
    pub y: f32,
    pub near: f32,
}

/// Which tiles are drawn for near. The change runs over the picture tile by tile.
#[derive(Clone, Debug, Default)]
pub struct Detail {
    pub near: Vec<bool>,
    to: bool,
    time: f32,
    due: Vec<(usize, f32)>,
    all: usize,
}

impl Detail {
    pub fn new(tiles: usize) -> Self {
        Self { near: vec![false; tiles], ..Self::default() }
    }

    /// Call it before each picture. A change starts in the middle on the way down and ends there on the way up;
    /// tiles outside the picture change at once, and all of them if nothing may move.
    pub fn follow(&mut self, camera: &Camera, planet: &Planet, moving: bool) {
        if camera.near == self.to {
            return;
        }
        self.to = camera.near;
        self.time = 0.;
        self.due.clear();
        for (i, tile) in planet.tiles.iter().enumerate().filter(|(i, _)| self.near[*i] != camera.near) {
            let p = tile.up * planet.radius;
            let spot = camera.place(p);
            let (x, y) = (2. * spot.x - camera.width as f32, 2. * spot.y - camera.height as f32);
            let seen = tile.up.dot((camera.eye - p).unit()) > -0.1
                && x.abs() < camera.width as f32 + 40.
                && y.abs() < camera.height as f32 + 40.;
            if seen && moving {
                self.due.push((i, (x * x + y * y).sqrt()));
            }
        }
        let most = self.due.iter().fold(1_f32, |m, d| m.max(d.1));
        for (i, due) in &mut self.due {
            let way = if self.to { *due } else { most - *due };
            *due = WAVE * (0.12 * hash(*i as u32, 5) + 0.88 * way / most);
        }
        self.all = self.due.len();
        self.settle();
    }

    /// Moves the change on; true if the picture has to be drawn again.
    pub fn step(&mut self, seconds: f32) -> bool {
        let before = self.due.len();
        self.time += seconds;
        self.due.retain(|d| d.1 > self.time);
        self.settle();
        before != self.due.len()
    }

    fn settle(&mut self) {
        self.near.fill(self.to);
        for (i, _) in &self.due {
            self.near[*i] = !self.to;
        }
    }

    /// 0 for the drawing from far away, 1 for the near one.
    pub(crate) fn share(&self) -> f32 {
        let gone = if self.all == 0 { 1. } else { 1. - self.due.len() as f32 / self.all as f32 };
        if self.to { gone } else { 1. - gone }
    }

    pub(crate) fn changing(&self) -> bool {
        !self.due.is_empty()
    }
}
