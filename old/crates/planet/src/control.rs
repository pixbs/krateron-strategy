//! What a finger does to the planet: turn, swing out, come near, fly to a place, tap.
//! Places are pixels of the picture from the upper left, angles are degrees.

use crate::build::sphere::{acos, atan2};
use crate::maths::{cos, sin};
use crate::{Camera, Frame, Near, Vec3, View, camera};

/// Highest latitude of the ground in the middle of what is free.
const POLE: f64 = 84.;
/// Where the ground cannot stay under the finger, the planet turns at most 1 / SLIP times as fast as at the equator.
const SLIP: f64 = 0.35;
/// Faster than so many times the finger the planet does not turn: at the rim and at the poles it would run away.
const HASTE: f64 = 16.;
/// A press that moves less, in points, is a tap; a finger is less exact than a mouse.
const CLICK: f64 = 6.;
const TAP: f64 = 10.;
/// Seconds in which a swing falls to a third: gone after about one second.
const FADE: f64 = 0.27;
/// Points per second at which a swing starts and ends.
const FLICK: f64 = 60.;
const HALT: f64 = 12.;
/// Seconds before the end of a drag that give the swing its speed; so long after two fingers there is none.
const TRAIL: f64 = 0.1;
const PINCHED: f64 = 0.2;
/// Zoom of one step by keys and of one notch of a wheel.
const STEP: f64 = 1. / 3.;
const NOTCH: f64 = 1. / 6.;
/// How tightly the zoom follows its goal: there after a quarter of a second.
const SPRING: f64 = 20.;
/// An arrow key turns the planet by this part of the picture's shorter side.
const NUDGE: f64 = 1. / 8.;
/// From the middle of a tile to its corner and a little more, in units.
const WIDE: f64 = 14.;
/// Least height of the viewer over a tile that counts as in sight, as a sine.
const STEEP: f32 = 0.2;
/// The same for one that is seen well enough to say what happens there: half as wide as from right above.
const WELL: f32 = 0.5;

struct Finger {
    id: u32,
    at: [f64; 2],
}

/// A place in the picture and the ground that stays there.
struct Grip {
    at: [f64; 2],
    ground: Option<Vec3>,
}

/// A press that may still become a tap.
struct Press {
    at: [f64; 2],
    slop: f64,
    /// It only stopped the turning planet.
    stops: bool,
}

struct Flight {
    from: View,
    to: View,
    /// 0 to 1.
    done: f64,
    seconds: f64,
}

pub struct Control {
    view: View,
    radius: f32,
    frame: Frame,
    /// Points for each pixel of the picture.
    /// Less motion: nothing swings or glides.
    pub still: bool,
    /// So many of the places asked for, the first ones, have to be seen well and not only seen.
    pub well: usize,
    fingers: Vec<Finger>,
    grip: Option<Grip>,
    press: Option<Press>,
    /// Seconds, longitude and latitude of the last moments of a drag.
    trail: Vec<[f64; 3]>,
    clock: f64,
    pinched: f64,
    /// Longitude and latitude that are left to turn.
    swing: [f64; 2],
    goal: f64,
    /// How fast the zoom changes.
    rush: f64,
    flight: Option<Flight>,
    shown: View,
}

impl Control {
    /// `point`: points of the system for each pixel of the picture.
    pub fn new(view: View, radius: f32, frame: Frame) -> Self {
        Self {
            view,
            radius,
            frame,
            still: false,
            well: 0,
            fingers: Vec::new(),
            grip: None,
            press: None,
            trail: Vec::new(),
            clock: 0.,
            pinched: f64::NEG_INFINITY,
            swing: [0.; 2],
            goal: view.zoom,
            rush: 0.,
            flight: None,
            shown: view,
        }
    }

    /// Another size of the picture, or the interface covers another part of it.
    pub fn fit(&mut self, frame: Frame) {
        self.frame = frame;
        self.grab();
    }

    pub fn view(&self) -> View {
        self.view
    }

    /// A finger is on the planet, and whether it drags it.
    pub fn held(&self) -> bool {
        !self.fingers.is_empty()
    }

    pub fn dragged(&self) -> bool {
        self.held() && self.press.is_none()
    }

    /// Where it comes to rest if nobody touches it.
    pub fn heads(&self) -> View {
        self.flight.as_ref().map_or(View { zoom: self.goal, ..self.view }, |flight| flight.to)
    }

    /// Whether [`Control::step`] has to be called for the next picture.
    pub fn moves(&self) -> bool {
        !self.fingers.is_empty()
            || self.flight.is_some()
            || self.swing != [0.; 2]
            || self.view.zoom != self.goal
            || self.view != self.shown
    }

    // ------------------------------------------------------------ fingers

    /// `finger`: not a mouse.
    pub fn press(&mut self, id: u32, x: f32, y: f32, finger: bool) {
        let at = [x.into(), y.into()];
        let stops = self.speed() > FLICK;
        self.swing = [0.; 2];
        self.stay();
        self.fingers.retain(|f| f.id != id);
        self.fingers.push(Finger { id, at });
        let slop = if finger { TAP } else { CLICK };
        self.press = (self.fingers.len() == 1).then_some(Press { at, slop, stops });
        // Nothing turns away under a finger that is about to tap.
        self.flight = None;
        self.trail.clear();
        self.grab();
    }

    pub fn shift(&mut self, id: u32, x: f32, y: f32) {
        let spread = self.spread();
        let Some(finger) = self.fingers.iter_mut().find(|f| f.id == id) else { return };
        finger.at = [x.into(), y.into()];
        let at = finger.at;
        if let Some(press) = &self.press {
            if far(at, press.at) * self.frame.point < press.slop {
                return;
            }
            self.press = None;
            self.stay();
        }
        let wider = self.spread() / spread;
        let mut zoom = self.view.zoom;
        if self.fingers.len() > 1 && wider.is_finite() && wider > 0. {
            zoom = (zoom + wider.ln() / self.range()).clamp(0., self.most());
            self.goal = zoom;
        }
        self.carry(self.middle(), zoom);
    }

    /// Where the tap was, if it was one: [`crate::Painter::pick`] knows the tile.
    pub fn release(&mut self, id: u32) -> Option<[i32; 2]> {
        let press = self.press.take();
        if !self.lift(id) || !self.fingers.is_empty() {
            return None;
        }
        if let Some(press) = press {
            return (!press.stops).then(|| press.at.map(|v| v.floor() as i32));
        }
        if self.clock - self.pinched > PINCHED && !self.still {
            self.fling();
        }
        None
    }

    /// The system took the finger away.
    pub fn cancel(&mut self, id: u32) {
        self.press = None;
        self.lift(id);
    }

    fn lift(&mut self, id: u32) -> bool {
        let before = self.fingers.len();
        self.fingers.retain(|f| f.id != id);
        if self.fingers.len() == before {
            return false;
        }
        if !self.fingers.is_empty() {
            self.pinched = self.clock;
            self.trail.clear();
        }
        self.grab();
        true
    }

    /// The planet goes on as it turned during the last moments.
    fn fling(&mut self) {
        let recent = self.trail.iter().find(|t| self.clock - t[0] < TRAIL);
        if let (Some(a), Some(b)) = (recent, self.trail.last())
            && b[0] > a[0]
        {
            let part = FADE / (b[0] - a[0]);
            self.swing = [short(b[1] - a[1]) * part, (b[2] - a[2]) * part];
        }
        self.trail.clear();
        if self.speed() < FLICK {
            self.swing = [0.; 2];
        }
    }

    /// Points per second of the swing in the middle of the picture.
    fn speed(&self) -> f64 {
        let [east, south] = self.gear(0.);
        (self.swing[0] * east).hypot(self.swing[1] * south) / FADE * self.frame.point
    }

    fn middle(&self) -> [f64; 2] {
        let count = self.fingers.len() as f64;
        [0, 1].map(|i| self.fingers.iter().map(|f| f.at[i]).sum::<f64>() / count)
    }

    fn spread(&self) -> f64 {
        let middle = self.middle();
        self.fingers.iter().map(|f| far(f.at, middle)).sum()
    }

    // ------------------------------------------------------------ wheel and keys

    /// Up is nearer. The ground under the pointer stays.
    pub fn wheel(&mut self, x: f32, y: f32, notches: f32) {
        self.nearer(Some([x.into(), y.into()]), f64::from(notches) * NOTCH);
    }

    /// One step nearer, 1, or farther, -1, for a key. The planet does not turn.
    pub fn zoom(&mut self, way: i32) {
        self.nearer(None, f64::from(way) * STEP);
    }

    fn nearer(&mut self, at: Option<[f64; 2]>, by: f64) {
        if !self.fingers.is_empty() {
            return;
        }
        self.flight = None;
        self.swing = [0.; 2];
        let most = self.most();
        self.goal = (self.goal + by).clamp(0., most);
        // Only on the way there: a slow wheel has to get away again.
        if by < 0. && self.goal < 0.02 {
            self.goal = 0.;
        } else if by > 0. && self.goal > most - 0.02 {
            self.goal = most;
        }
        self.grip = at.map(|at| Grip { at, ground: self.ground(at) });
        if self.still {
            self.carry(at.unwrap_or_default(), self.goal);
        }
    }

    /// An arrow key: the view goes `east` and `north`, each -1 to 1.
    pub fn turn(&mut self, east: f64, north: f64) {
        self.flight = None;
        let step = NUDGE * self.frame.side();
        let gear = self.gear(SLIP);
        for (i, way) in [east, north].into_iter().enumerate() {
            let most = step / gear[i];
            self.swing[i] = (self.swing[i] + way * most).clamp(-most, most);
        }
        if self.still {
            self.swung(1.);
        }
    }

    // ------------------------------------------------------------ flights

    /// Flies the shortest way to a view that has all these places in sight; `tiles`: their directions.
    pub fn fly_to(&mut self, tiles: &[Vec3]) {
        let to = self.sight(self.view, tiles).or_else(|| Some(self.facing(between(tiles)?, 0.)));
        self.fly(to.unwrap_or(self.view));
    }

    /// Flies the shortest way to this view, the longer the farther it is.
    pub fn fly(&mut self, to: View) {
        let from = self.view;
        let turn = acos(direction(from).dot(direction(to)).into()).to_degrees();
        let way = (turn / 90.).hypot((to.zoom - from.zoom) * 0.8);
        self.fly_in(to, 0.7 + 0.5 * way.min(1.));
    }

    /// The same in so many seconds.
    pub fn fly_in(&mut self, to: View, seconds: f64) {
        if self.held() {
            return; // the hand knows better
        }
        let from = self.view;
        if self.still || from == to {
            return self.jump(to);
        }
        self.rest();
        self.flight = Some(Flight { from, to, done: 0., seconds });
    }

    /// This view at once.
    pub fn jump(&mut self, to: View) {
        self.view = to;
        self.rest();
        self.grab();
    }

    /// The view so near that has this ground in the middle of what is free.
    pub fn facing(&self, ground: Vec3, zoom: f64) -> View {
        let near = View { zoom, ..self.view };
        self.bound(self.aim(near, self.free(), ground).unwrap_or(near))
    }

    /// The same view, but not over a pole.
    pub fn bound(&self, view: View) -> View {
        let rises = self.camera(view.zoom).rises;
        View { lat: view.lat.clamp(-POLE - rises, POLE - rises), ..view }
    }

    /// Ends all that the planet does by itself.
    fn rest(&mut self) {
        self.flight = None;
        self.swing = [0.; 2];
        self.stay();
    }

    /// Ends a zoom on its way.
    fn stay(&mut self) {
        self.goal = self.view.zoom;
        self.rush = 0.;
    }

    /// The view that has all these places in sight: as near as `from` if they fit, else farther out, and no farther
    /// around than needed. None if not even the whole planet has them.
    pub fn sight(&self, from: View, tiles: &[Vec3]) -> Option<View> {
        let middle = between(tiles)?;
        let zooms = (0..=20).map(|i| from.zoom * (1. - f64::from(i) / 20.));
        let to = zooms.map(|zoom| self.facing(middle, zoom)).find(|v| self.sees(*v, tiles))?;
        let part = |t: f64| {
            self.bound(View {
                lon: short(from.lon + short(to.lon - from.lon) * t),
                lat: from.lat + (to.lat - from.lat) * t,
                zoom: to.zoom,
            })
        };
        (0..50).map(|i| part(f64::from(i) / 50.)).find(|v| self.sees(*v, tiles)).or(Some(to))
    }

    /// Whether all these places lie in what the interface leaves free, and not at the rim of the planet.
    pub fn sees(&self, view: View, tiles: &[Vec3]) -> bool {
        let camera = Camera::new(view, self.radius, self.frame, None);
        let (w, h) = (self.frame.width as f64, self.frame.height as f64);
        tiles.iter().enumerate().all(|(i, up)| {
            let steep = if i < self.well { WELL } else { STEEP };
            let p = *up * self.radius;
            let spot = camera.place(p);
            let (x, y) = (f64::from(spot.x), h - f64::from(spot.y));
            // So near that a tile hardly fits, it does with its middle well inside.
            let edge = (WIDE * f64::from(camera.focal * spot.near)).min(self.frame.side() * 0.35);
            up.dot((camera.eye - p).unit()) > steep
                && x > edge
                && x < w - edge
                && y > self.frame.above + edge
                && y < h - self.frame.below - edge
        })
    }

    // ------------------------------------------------------------ the ground under a finger

    /// The middle of what the interface leaves free.
    fn free(&self) -> [f64; 2] {
        let Frame { width, height, above, below, .. } = self.frame;
        [width as f64 / 2., height as f64 / 2. - ((below - above) / 2. + 0.5).floor()]
    }

    /// The camera over longitude and latitude 0: all others are this one, turned.
    fn camera(&self, zoom: f64) -> Camera {
        Camera::new(View { zoom, ..View::default() }, self.radius, self.frame, None)
    }

    /// The logarithm of near by far scale: turns the spread of two fingers into zoom.
    fn range(&self) -> f64 {
        (Near::of(self.radius, self.frame).scale / camera::fit(self.radius, self.frame)).ln()
    }

    /// The zoom of the nearest view.
    pub fn most(&self) -> f64 {
        let near = Near::of(self.radius, self.frame);
        1. + (near.nearest / near.scale).ln() / self.range()
    }

    fn ground(&self, at: [f64; 2]) -> Option<Vec3> {
        let View { lon, lat, zoom } = self.view;
        let u = self.camera(zoom).under(at[0] as f32, at[1] as f32, self.radius)?;
        let ([sa, ca], [sb, cb]) = (turned(lon), turned(lat));
        let (y, z) = (u.y * cb + u.z * sb, u.z * cb - u.y * sb);
        Some(Vec3::new(u.x * ca + z * sa, y, z * ca - u.x * sa))
    }

    /// The view as near as `from` that has this ground at this place; none if no view has.
    fn aim(&self, from: View, at: [f64; 2], ground: Vec3) -> Option<View> {
        let u = self.camera(from.zoom).under(at[0] as f32, at[1] as f32, self.radius)?;
        let [x, y, z] = [u.x, u.y, u.z].map(f64::from);
        let high = f64::from(ground.y) / y.hypot(z);
        if high.abs() > 1. {
            return None;
        }
        // the ground of this height passes there twice: before the pole and behind it
        let (rise, lean) = (90. - acos(high).to_degrees(), atan2(y, z).to_degrees());
        let lat = [rise - lean, 180. - rise - lean]
            .map(short)
            .into_iter()
            .map(|lat| (lat, (lat - self.bound(View { lat, ..from }).lat).abs(), (lat - from.lat).abs()))
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2)))?
            .0;
        let [sb, cb] = turned(lat).map(f64::from);
        let lon = atan2(ground.x.into(), ground.z.into()) - atan2(x, z * cb - y * sb);
        Some(View { lon: short(lon.to_degrees()), lat, ..from })
    }

    /// Pixels that a degree of longitude and one of latitude go in the middle of what is free.
    fn gear(&self, least: f64) -> [f64; 2] {
        let camera = self.camera(self.view.zoom);
        let [east, north] = camera.stride.map(|stride| (stride * f64::from(self.radius)).to_radians());
        [east * cos((self.view.lat + camera.rises).to_radians()).max(least), north]
    }

    /// Takes hold of the ground under the fingers.
    fn grab(&mut self) {
        self.grip = (!self.fingers.is_empty()).then(|| {
            let at = self.middle();
            Grip { at, ground: self.ground(at) }
        });
    }

    /// Brings the ground that is held to another place of the picture, and the view to another zoom.
    fn carry(&mut self, to: [f64; 2], zoom: f64) {
        let from = self.view;
        self.view.zoom = zoom;
        let Some(Grip { at, ground }) = self.grip else {
            self.view = self.bound(self.view);
            return;
        };
        let gear = self.gear(SLIP);
        let way = far(at, to) + (zoom - from.zoom).abs() * self.frame.side();
        let most = HASTE * way / f64::from(self.camera(zoom).scale * self.radius).to_radians();
        let aimed = ground.and_then(|ground| self.aim(self.view, to, ground)).filter(|v| {
            self.bound(*v) == *v && (v.lat - from.lat).abs() <= most && short(v.lon - from.lon).abs() <= most
        });
        if let Some(view) = aimed {
            self.view = view;
            self.grip = Some(Grip { at: to, ground });
        } else {
            self.view.lon = short(from.lon - (to[0] - at[0]) / gear[0]);
            self.view.lat = from.lat + (to[1] - at[1]) / gear[1];
            self.view = self.bound(self.view);
            self.grip = Some(Grip { at: to, ground: self.ground(to) });
        }
    }

    // ------------------------------------------------------------ time

    /// Goes this part of what the swing has left.
    fn swung(&mut self, part: f64) {
        self.view.lon = short(self.view.lon + self.swing[0] * part);
        self.view.lat += self.swing[1] * part;
        self.view = self.bound(self.view);
        self.swing = self.swing.map(|left| left * (1. - part));
        if self.speed() < HALT {
            self.swing = [0.; 2];
        }
        if let Some(Grip { at, .. }) = self.grip {
            self.grip = Some(Grip { at, ground: self.ground(at) });
        }
    }

    /// Call it before each picture with the seconds since the last one. True if the view is another one.
    pub fn step(&mut self, seconds: f64) -> bool {
        self.clock += seconds;
        let seconds = seconds.clamp(0., 0.1); // after a pause a flight starts where it stands
        if let Some(mut flight) = self.flight.take() {
            flight.done = (flight.done + seconds / flight.seconds).min(1.);
            self.view = flight.view();
            self.goal = self.view.zoom;
            if flight.done < 1. {
                self.flight = Some(flight);
            }
            self.grab();
        }
        if self.swing != [0.; 2] {
            self.swung(1. - (-seconds / FADE).exp());
        }
        if self.view.zoom != self.goal {
            // a spring without swing, so that new steps join smoothly
            let (left, q) = (self.view.zoom - self.goal, (-SPRING * seconds).exp());
            let k = (self.rush + SPRING * left) * seconds;
            let mut zoom = (self.goal + (left + k) * q).clamp(0., self.most());
            self.rush = (self.rush - SPRING * k) * q;
            if (zoom - self.goal).abs() < 0.002 && self.rush.abs() < 0.05 {
                (zoom, self.rush) = (self.goal, 0.);
            }
            self.carry(self.grip.as_ref().map_or([0.; 2], |grip| grip.at), zoom);
        }
        if self.dragged() {
            self.trail.retain(|t| self.clock - t[0] < 2. * TRAIL);
            self.trail.push([self.clock, self.view.lon, self.view.lat]);
        }
        let fresh = self.view != self.shown;
        self.shown = self.view;
        fresh
    }
}

impl Flight {
    fn view(&self) -> View {
        let (from, to) = (self.from, self.to);
        if self.done == 1. {
            return to;
        }
        // first over the place, then down; and up before it leaves
        let (soon, late) = (ease((self.done * 1.25).min(1.)), ease(self.done));
        let (turn, zoom) = if to.zoom > from.zoom { (soon, late) } else { (late, soon) };
        View {
            lon: short(from.lon + short(to.lon - from.lon) * turn),
            lat: from.lat + (to.lat - from.lat) * turn,
            zoom: from.zoom + (to.zoom - from.zoom) * zoom,
        }
    }
}

/// 0 to 1: sets off quickly, lands softly.
fn ease(t: f64) -> f64 {
    let s = 1. - (1. - t) * (1. - t).sqrt();
    s * s * (3. - 2. * s)
}

/// The shorter way round: -180 to 180.
fn short(degrees: f64) -> f64 {
    degrees - 360. * ((degrees + 180.) / 360.).floor()
}

fn far(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Sine and cosine of an angle.
fn turned(degrees: f64) -> [f32; 2] {
    [sin(degrees.to_radians()) as f32, cos(degrees.to_radians()) as f32]
}

fn direction(view: View) -> Vec3 {
    let ([sa, ca], [sb, cb]) = (turned(view.lon), turned(view.lat));
    Vec3::new(cb * sa, sb, cb * ca)
}

/// The middle of the smallest circle around all these places, nearly.
pub fn between(tiles: &[Vec3]) -> Option<Vec3> {
    let mut middle = *tiles.first()?;
    for i in 1..200 {
        let farthest = tiles.iter().min_by(|a, b| middle.dot(**a).total_cmp(&middle.dot(**b)))?;
        let next = middle + (*farthest - middle) * (1. / (i + 1) as f32);
        if next.length() > 0.01 {
            middle = next.unit();
        }
    }
    Some(middle)
}
