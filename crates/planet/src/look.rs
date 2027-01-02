//! What each pixel shows of the solid faces. Every top and every wall has one flat tone, so a face is painted once,
//! and only if a pixel shows it.

use crate::maths::{floor, fract, mix, sin, smooth};
use crate::raster::Weights;
use crate::scene::{Joints, Part};
use crate::shadow::{ShadowMap, Sunspot};
use crate::sight::Sight;
use crate::solid::{Drawn, Needle, SMALL, Solids};
use crate::steps::Field;
use crate::{Colour, Face, Material, Mesh, Vec3};

/// One pixel. `is` holds the tone in its lowest four bits, the way the face looks in the next two, then the marks below.
/// Only the sky is 0: every top has a mark, every other face a way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Look {
    pub is: u16,
    /// Of the face; the pieces of one top on two tiles share it.
    pub number: u16,
    /// In 1/256 units, counted from 64 below the ground.
    pub height: u16,
    /// Tile in the lowest ten bits, material above.
    pub from: u16,
}

/// The bits of the tone.
pub const TONE: u16 = 15;
pub const WALL: u16 = 1 << 4;
pub const SLOPE: u16 = 2 << 4;
pub const WAY: u16 = 3 << 4;
pub const LIT: u16 = 1 << 6;
pub const JOINTS: u16 = 1 << 7;
pub const TOP: u16 = 1 << 8;
pub const OPEN: u16 = 1 << 9;
pub const RIM: u16 = 1 << 10;
pub const SHINES: u16 = 1 << 11;
pub const LOOSE: u16 = 1 << 12;
pub const NEAR: u16 = 1 << 13;
pub const HOT: u16 = 1 << 14;
/// A dark wall, or a top whose joints end open.
pub const DARK: u16 = 1 << 15;

/// A figure of a squad: no other thing has both marks, and nothing changes its pixels later.
const FIGURE: u16 = LOOSE | JOINTS;

impl Look {
    /// All of it in one number, so that two are compared at once: `is`, `number`, `height`, `from`, the first one lowest.
    pub fn whole(self) -> u64 {
        u64::from(self.is)
            | u64::from(self.number) << 16
            | u64::from(self.height) << 32
            | u64::from(self.from) << 48
    }

    pub fn is_figure(self) -> bool {
        self.is & FIGURE == FIGURE
    }

    pub fn has(self, mark: u16) -> bool {
        self.is & mark != 0
    }

    pub fn way(self) -> u16 {
        self.is & WAY
    }

    pub fn high(self) -> f32 {
        f32::from(self.height) / 256. - 64.
    }

    pub fn tile(self) -> usize {
        usize::from(self.from & 1023)
    }

    pub fn material(self) -> usize {
        usize::from(self.from >> 10)
    }
}

fn pack(height: f32) -> u16 {
    ((height + 64.).clamp(0., 255.) * 256.) as u16
}

/// Paints every pixel; `faces` keeps what has been painted, one list for each layer, and `planes` each triangle.
pub fn paint(
    sight: &Sight,
    sun: &ShadowMap,
    solids: &Solids,
    faces: &mut [Vec<Look>; 3],
    planes: &mut Vec<Plane>,
    out: &mut Field<Look>,
) {
    let camera = sight.camera;
    out.start(camera.width, camera.height, Look::default());
    for (list, mesh) in faces.iter_mut().zip(sight.scene.layers) {
        list.resize(mesh.faces.len(), Look::default());
    }
    // Only what is drawn is looked up.
    for drawn in &solids.drawn {
        faces[usize::from(drawn.layer)][drawn.face as usize] = Look::default();
    }
    planes.clear();
    planes.resize(solids.drawn.len(), Plane::default());
    for y in 0..camera.height as i32 {
        let from = solids.shows.at(0, y);
        let row = from..from + camera.width;
        let pixels = solids.shows.cells[row.clone()].iter().zip(&mut out.cells[row]);
        for (x, (shown, pixel)) in pixels.enumerate().filter(|(_, (shown, _))| **shown != 0) {
            let plane = &mut planes[*shown as usize - 1];
            if plane.looks[0].is == 0 {
                let drawn = &solids.drawn[*shown as usize - 1];
                let layer = usize::from(drawn.layer);
                let (mesh, place) = (sight.scene.layers[layer], drawn.face as usize);
                *plane = Plane::new(sight, sun, mesh, drawn, &mut faces[layer][place]);
            }
            if plane.even && !plane.asks {
                *pixel = plane.looks[0];
                continue;
            }
            let parts = plane.parts(x as i32, y);
            let lit = plane.asks && sun.mostly_lit(plane.sunspot(parts));
            *pixel = plane.looks[usize::from(lit)];
            if !plane.even {
                let [a, b, c] = plane.heights;
                pixel.height = pack(a * parts[0] + b * parts[1] + c * parts[2]);
            }
        }
    }
}

/// A triangle, ready to tell what lies in each of its pixels.
#[derive(Clone, Copy, Default)]
pub struct Plane {
    /// The second one where the sun reaches it, if each pixel has to ask for that.
    looks: [Look; 2],
    asks: bool,
    weights: Weights,
    near: [f32; 3],
    /// Its corners as the sun sees them, a little above the ground.
    points: [Sunspot; 3],
    heights: [f32; 3],
    even: bool,
}

impl Plane {
    fn new(sight: &Sight, sun: &ShadowMap, mesh: &Mesh, drawn: &Drawn, look: &mut Look) -> Self {
        let face = &mesh.faces[drawn.face as usize];
        let first = face.first as usize;
        if look.is == 0 {
            *look = paint_face(sight, sun, face, mesh.points[first + usize::from(face.count) - 1].height);
        }
        if look.is_figure() {
            return Self { looks: [*look; 2], even: true, ..Self::default() };
        }
        let second = first + usize::from(drawn.second);
        let points = [first, second, second + 1].map(|k| mesh.points[k]);
        let even = points[0].height == points[1].height && points[0].height == points[2].height;
        let asks = look.has(OPEN) && face.normal.dot(sight.camera.sun) > 0.1;
        let looks = if look.has(OPEN) {
            let top = &sight.scene.planet.materials[look.material()].top;
            [false, true]
                .map(|lit| Look { is: look.is & !(LIT | TONE) | tone(top, lit) | mark(lit, LIT), ..*look })
        } else {
            [*look; 2]
        };
        if even && !asks {
            return Self { looks, even, ..Self::default() };
        }
        Self {
            looks,
            asks,
            weights: Weights::new(drawn.corners),
            near: drawn.corners.map(|c| c.value),
            points: points.map(|p| sun.place(p.at + face.normal * 0.18)),
            heights: points.map(|p| p.height),
            even,
        }
    }

    /// The part of each corner in the middle of a pixel, as seen by the eye.
    fn parts(&self, x: i32, y: i32) -> [f32; 3] {
        let [b, c] = self.weights.at(x, y);
        let parts = [(1. - b - c) * self.near[0], b * self.near[1], c * self.near[2]];
        let whole = 1. / (parts[0] + parts[1] + parts[2]);
        parts.map(|p| p * whole)
    }

    fn sunspot(&self, parts: [f32; 3]) -> Sunspot {
        let [a, b, c] = self.points;
        let mean = |a, b, c| a * parts[0] + b * parts[1] + c * parts[2];
        Sunspot { x: mean(a.x, b.x, c.x), y: mean(a.y, b.y, c.y), high: mean(a.high, b.high, c.high) }
    }
}

fn mark(on: bool, mark: u16) -> u16 {
    if on { mark } else { 0 }
}

fn tone(pair: &[Colour; 2], lit: bool) -> u16 {
    pair[usize::from(!lit)] as u16
}

/// Everything a face shows, whatever pixel it is.
fn paint_face(sight: &Sight, sun: &ShadowMap, face: &Face, height: f32) -> Look {
    let camera = sight.camera;
    let tile = &sight.tiles[usize::from(face.tile)];
    let m = &sight.scene.planet.materials[usize::from(face.material)];
    if m.part == Part::Figure {
        return paint_figure(sight, sun, face, m);
    }
    let (up, normal, mid) = (tile.up, face.normal, face.mid);
    let t = sight.towards(mid);
    let front = (t.along(up) - camera.up.along(up) * 0.15).unit();
    let side = up.cross(front);
    let nz = normal.dot(up);
    let to_sun = normal.dot(camera.sun);
    let way = if nz > 0.8 {
        0
    } else if nz < -0.3 {
        WAY
    } else if nz <= 0.3 {
        WALL
    } else {
        SLOPE
    };
    let small = tile.scale < SMALL;
    let boxed = matches!(m.part, Part::Box | Part::Seal);
    // no room for a rim of snow around the owner's roof: the roof is white and its box carries the colour
    let white = small && !boxed && m.framed && m.shines;
    let shines = m.shines && !white;
    let steep = t.dot(mid.unit());
    let framed = m.framed && if m.shines { !small } else { steep > if tile.near { 0.2 } else { 0.45 } };

    // what has one tone from every side asks for no light
    let plain = m.loose && !m.needle && m.top[0] == m.top[1] && m.top[0] != Colour::Glacier;
    let light = if m.needle || !plain && (way == 0 || way == SLOPE) && to_sun > -0.2 {
        // what turns over the frame of a tower does not make its tops blink
        most_lit(|p| if tile.turns && face.group == 0 { sun.lit_below(p) } else { sun.lit(p) }, mid, normal)
    } else {
        false
    };
    let mut lit = light && to_sun > 0.1;
    let mut tone_ = if white {
        m.rim[0] as u16
    } else if small && shines {
        Colour::Owner as u16
    } else {
        match way {
            0 => tone(&m.top, lit),
            WALL => m.walls[usize::from(looks_right(camera.right, normal, side, up, mid))] as u16,
            _ => Colour::Night as u16,
        }
    };
    if way == SLOPE {
        // slopes are wholly in light if they look towards the sun
        let sunny = front * 0.743 + camera.right.along(up) * 0.669;
        lit = light && normal.dot(sunny) > 0.5 * (1. - nz * nz).max(0.).sqrt();
        tone_ = tone(&m.top, lit);
    }
    if m.sways && way == 0 && sight.scene.glow && sinks(mid, face.number, sight.scene.time) {
        tone_ = m.walls[0] as u16;
    }
    if m.part == Part::Flow && sight.scene.glow && !hot(face.number, sight.scene.time) {
        tone_ = m.walls[0] as u16;
    }
    if m.needle && m.top[0] == Colour::Snow {
        let needle = Needle::new(sight, face, tile);
        let least = if tile.near { mix(3., 9., smooth(0.45, 0.12, needle.steep)) } else { 9. };
        if !light
            || tile.near && needle.steep < -0.05
            || needle.tall < least
            || needle.before_snow(sight, face, tile)
        {
            tone_ = Colour::Shade as u16;
        }
    }
    let top = way == 0 && !m.loose && (!shines || framed);
    let mut joints =
        top && face.joints != Joints::None && tile.near && steep > 0.3 && (t.dot(up) < 0.93 || height < 0.5);
    if joints && face.paving && t.dot(up) < 0.9 {
        joints = (mid - tile.mid).dot(t.along(up).unit()) > 0.5;
    }
    let dark = way == WALL && !m.loose && !shines;
    Look {
        is: tone_
            | way
            | mark(lit, LIT)
            | mark(joints, JOINTS)
            | mark(top, TOP)
            | mark(top && m.soft, OPEN)
            | mark(top && framed, RIM)
            | mark(shines, SHINES)
            | mark(m.loose, LOOSE)
            | mark(tile.near, NEAR)
            | mark(shines && way == WALL, HOT)
            | mark(dark || face.joints == Joints::Inner, DARK),
        number: face.number,
        height: pack(height),
        // Six bits are left for the material. Those behind the first 64 are loose: nobody asks for them again.
        from: face.tile | if face.material < 64 { u16::from(face.material) << 10 } else { 0 },
    }
}

/// Black on the left and blue on the right, as towers are, and white only in the sun.
fn paint_figure(sight: &Sight, sun: &ShadowMap, face: &Face, m: &Material) -> Look {
    let camera = sight.camera;
    let tile = &sight.tiles[usize::from(face.tile)];
    let (up, normal, feet) = (tile.up, face.normal, face.mid);
    let front = (sight.towards(feet).along(up) - camera.up.along(up) * 0.15).unit();
    let nz = normal.dot(up);
    // one answer for the whole figure
    let open =
        || [(7., 4.), (3., 5.)].iter().any(|(high, out)| sun.lit(feet + up * *high + camera.sun * *out));
    let tone = if nz > 0.3 {
        tone(&m.top, (nz > 0.8 || normal.dot(camera.sun) > 0.05) && open())
    } else if nz < -0.3 && !m.shines {
        Colour::Night as u16
    } else {
        m.walls[usize::from(normal.dot(up.cross(front)) + 0.3 * normal.dot(camera.right) > 0.1)] as u16
    };
    Look {
        is: tone | FIGURE | mark(tile.near, NEAR),
        // nobody asks for its material again, which may be behind the first 64
        from: face.tile,
        ..Look::default()
    }
}

/// Whether most points around the middle of a face are in the light.
fn most_lit(lit: impl Fn(Vec3) -> bool, mid: Vec3, normal: Vec3) -> bool {
    let other = if normal.y.abs() < 0.9 { Vec3::new(0., 1., 0.) } else { Vec3::new(1., 0., 0.) };
    let a = normal.cross(other).unit() * 0.45;
    let b = normal.cross(a);
    let o = mid + normal * 0.22;
    [o, o + a, o - a, o + b, o - b].iter().filter(|p| lit(**p)).count() > 2
}

/// So towers keep their stripes on every side of the planet. Of the walls that face the viewer every other column does,
/// about two units wide.
fn looks_right(right: Vec3, normal: Vec3, side: Vec3, up: Vec3, mid: Vec3) -> bool {
    let turned = normal.dot(side) + 0.3 * normal.dot(right) - 0.1;
    if turned.abs() < 0.32 { floor(mid.dot(up.cross(normal)) / 2.) & 1 != 0 } else { turned > 0. }
}

/// Whether the hottest lava is just at this place of a river, whose faces are numbered one after the other: some fourteen
/// glow, then eight do not, and that runs along the river.
fn hot(number: u16, time: f32) -> bool {
    fract(f32::from(number) * 0.045 - time * 0.1) < 0.64
}

/// A few long waves travel slowly over the planet; where one is highest, some of the plates sink.
fn sinks(mid: Vec3, number: u16, time: f32) -> bool {
    let chance = fract(f32::from(number) * 0.618);
    if chance >= 0.34 {
        return false;
    }
    let wave = |v: f32| sin(f64::from(v)) as f32;
    let p = mid + Vec3::new(1., 1., 1.) * (chance * 41.);
    let slow = wave(p.dot(Vec3::new(-0.031, 0.057, 0.024)) - time * 0.08);
    0.5 + 0.5 * wave(p.dot(Vec3::new(0.061, 0.043, 0.052)) + time * 0.21 + 2. * slow) > 0.97
}
