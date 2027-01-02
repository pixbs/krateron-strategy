//! What a finger does to the planet: turn, swing out, come near, fly to a place, tap.
//! Places are pixels of the picture from the upper left, angles are degrees.

use crate::build::sphere::{Point3, acos, atan2, length, mul};
use crate::maths::{cos, sin};
use crate::turn::{self, Axes, exact, rough};
use crate::{Camera, Frame, Near, Vec3, View, camera};

/// Faster than so many times the finger the planet does not turn: at the rim it would run away.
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
/// Seconds between both taps of a double tap at most, and how long two fingers lie there for a tap of two.
const TWICE: f64 = 0.3;
/// Points between both taps at most: less than half a tile, so two quick taps on two tiles stay two taps.
const SAME: f64 = 22.;
/// So many times larger a double tap makes the planet, and a slide after one for so many points.
const DOUBLE: f64 = 2.;
const SLIDE: f64 = 100.;
/// Degrees two fingers twist before the planet goes along: who pinches does not mean it.
const TWIST: f64 = 7.;
/// With north up: so many degrees from a pole north begins to let go, and nearer than the second it has let go.
const LETS: [f64; 2] = [38., 10.];
/// How tightly it comes up again there and elsewhere, and the most degrees a second.
const RIGHTS: [f64; 2] = [7., 47.];
const RUSH: f64 = 260.;
/// The same under a finger, and so few degrees are made good at once.
const HELD: f64 = 60.;
const LITTLE: f64 = 6.;
/// Seconds after two fingers on a trackpad have moved in which they still hold the planet.
const SLID: f64 = 0.15;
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
    /// Where it came down, and where it is.
    from: [f64; 2],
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
    /// It follows a tap at the same place: no tap of its own, but nearer, and with a slide as near as that goes.
    second: bool,
}

struct Flight {
    from: View,
    to: View,
    /// The shortest turn from one to the other.
    way: Point3,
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
    /// North comes up again by itself. Else the planet is a free ball.
    pub north_up: bool,
    /// So many of the places asked for, the first ones, have to be seen well and not only seen.
    pub well: usize,
    fingers: Vec<Finger>,
    grip: Option<Grip>,
    press: Option<Press>,
    /// Seconds, and how the planet lay, in the last moments of a drag.
    trail: Vec<(f64, Axes)>,
    clock: f64,
    pinched: f64,
    /// When a trackpad turned it last.
    slid: f64,
    /// Degrees that two fingers have twisted.
    twist: f64,
    /// When and where the last tap was.
    tapped: Option<(f64, [f64; 2])>,
    /// Where the slide after a tap began, and the zoom there.
    slides: Option<(f64, f64)>,
    /// Since when two fingers lie there and have not moved, and the middle of them.
    two: Option<(f64, [f64; 2])>,
    /// What is left to turn around each of the [`Control::lines`].
    swing: Point3,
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
            north_up: false,
            well: 0,
            fingers: Vec::new(),
            grip: None,
            press: None,
            trail: Vec::new(),
            clock: 0.,
            pinched: f64::NEG_INFINITY,
            slid: f64::NEG_INFINITY,
            twist: 0.,
            tapped: None,
            slides: None,
            two: None,
            swing: [0.; 3],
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
            || self.tapped.is_some()
            || self.flight.is_some()
            || self.swing != [0.; 3]
            || self.view.zoom != self.goal
            || self.leans().abs() > 0.05
            || self.view != self.shown
    }

    // ------------------------------------------------------------ fingers

    /// `finger`: not a mouse.
    pub fn press(&mut self, id: u32, x: f32, y: f32, finger: bool) {
        let at = [x.into(), y.into()];
        let stops = self.speed() > FLICK;
        self.swing = [0.; 3];
        self.stay();
        self.fingers.retain(|f| f.id != id);
        self.fingers.push(Finger { id, from: at, at });
        let slop = if finger { TAP } else { CLICK };
        let before = self.tapped.take().filter(|(when, _)| self.clock - when <= TWICE);
        let second = before.is_some_and(|(_, place)| far(at, place) * self.frame.point <= SAME);
        self.press = (self.fingers.len() == 1).then_some(Press { at, slop, stops, second });
        (self.slides, self.twist) = (None, 0.);
        self.two = (self.fingers.len() == 2).then(|| (self.clock, self.middle()));
        // Nothing turns away under a finger that is about to tap.
        self.flight = None;
        self.trail.clear();
        self.grab();
    }

    pub fn shift(&mut self, id: u32, x: f32, y: f32) {
        let (spread, slant) = (self.spread(), self.slant());
        let Some(finger) = self.fingers.iter_mut().find(|f| f.id == id) else { return };
        finger.at = [x.into(), y.into()];
        let at = finger.at;
        if far(at, finger.from) * self.frame.point > TAP {
            self.two = None;
        }
        if let Some(press) = &self.press {
            if far(at, press.at) * self.frame.point < press.slop {
                return;
            }
            if press.second {
                self.slides = Some((at[1], self.view.zoom));
            }
            self.press = None;
            self.stay();
        }
        if let Some((from, zoom)) = self.slides {
            // Down is nearer, as on every map. The ground that was tapped stays.
            let by = (at[1] - from) * self.frame.point / SLIDE * self.double();
            self.goal = (zoom + by).clamp(0., self.most());
            return self.carry(self.grip.as_ref().map_or(at, |grip| grip.at), self.goal);
        }
        let wider = self.spread() / spread;
        let mut zoom = self.view.zoom;
        if self.fingers.len() > 1 && wider.is_finite() && wider > 0. {
            zoom = (zoom + wider.ln() / self.range()).clamp(0., self.most());
            self.goal = zoom;
        }
        self.carry(self.middle(), zoom);
        if let Some((before, now)) = slant.zip(self.slant()).filter(|_| !self.north_up) {
            let more = atan2(sin(now - before), cos(now - before));
            self.twist += more.to_degrees();
            if self.twist.abs() > TWIST {
                // Around the ground between the fingers.
                let around = self.grip.as_ref().and_then(|grip| self.spot(grip.at));
                self.by(mul(around.unwrap_or(self.lines()[2]), more));
            }
        }
    }

    /// The angle of the line from one of two fingers to the other.
    fn slant(&self) -> Option<f64> {
        let [a, b] = &self.fingers[..] else { return None };
        Some(atan2(a.at[1] - b.at[1], b.at[0] - a.at[0]))
    }

    /// Where the tap was, if it was one: [`crate::Painter::pick`] knows the tile.
    pub fn release(&mut self, id: u32) -> Option<[i32; 2]> {
        let (press, slides) = (self.press.take(), self.slides.take());
        if !self.lift(id) || !self.fingers.is_empty() {
            return None;
        }
        if let Some((when, middle)) = self.two.take() {
            if self.clock - when <= TWICE {
                self.nearer(Some(middle), -self.double());
            }
            return None;
        }
        if let Some(press) = press {
            if press.second {
                self.nearer(Some(press.at), self.double());
            }
            if press.second || press.stops {
                return None;
            }
            self.tapped = Some((self.clock, press.at));
            return Some(press.at.map(|v| v.floor() as i32));
        }
        if slides.is_some() {
            return None;
        }
        if self.clock - self.pinched > PINCHED && !self.still {
            self.fling();
        }
        None
    }

    /// The system took the finger away.
    pub fn cancel(&mut self, id: u32) {
        (self.press, self.slides, self.two, self.tapped) = (None, None, None, None);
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
        let recent = self.trail.iter().find(|t| self.clock - t.0 < TRAIL);
        if let (Some(a), Some(b)) = (recent, self.trail.last())
            && b.0 > a.0
        {
            self.swing = mul(turn::parts(turn::way(a.1, b.1), self.lines()), FADE / (b.0 - a.0));
            if self.north_up {
                self.swing[2] = 0.;
            }
        }
        self.trail.clear();
        if self.speed() < FLICK {
            self.swing = [0.; 3];
        }
    }

    /// Points per second of the swing in the middle of the picture.
    fn speed(&self) -> f64 {
        let [across, up] = self.gear();
        (self.swing[1] * across).hypot(self.swing[0] * up) / FADE * self.frame.point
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

    /// The zoom that makes the planet so many times larger as a double tap does.
    fn double(&self) -> f64 {
        DOUBLE.ln() / self.range()
    }

    /// Up is nearer. The ground under the pointer stays.
    pub fn wheel(&mut self, x: f32, y: f32, notches: f32) {
        self.nearer(Some([x.into(), y.into()]), f64::from(notches) * NOTCH);
    }

    /// Two fingers on a trackpad: the planet goes along by so many pixels, to the right and down.
    pub fn slide(&mut self, right: f64, down: f64) {
        if !self.held() {
            self.rest();
            self.slid = self.clock;
            self.push(right, down);
            self.rights(0.);
        }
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
        self.swing = [0.; 3];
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

    /// An arrow key: the view goes to the `right` and `up`, each -1 to 1.
    pub fn turn(&mut self, right: f64, up: f64) {
        self.flight = None;
        let step = NUDGE * self.frame.side();
        let [across, high] = self.gear();
        for (i, way, gear) in [(0, up, high), (1, -right, across)] {
            let most = step / gear;
            self.swing[i] = (self.swing[i] + way * most).clamp(-most, most);
        }
        if self.still {
            self.swung(1.);
        }
    }

    // ------------------------------------------------------------ flights

    /// Flies the shortest way to a view that has all these places in sight; `tiles`: their directions.
    pub fn fly_to(&mut self, tiles: &[Vec3]) {
        let to = self.sight(self.view, tiles).or_else(|| Some(self.facing(self.view, between(tiles)?, 0.)));
        self.fly(to.unwrap_or(self.view));
    }

    /// Flies the shortest way to this view, the longer the farther it is.
    pub fn fly(&mut self, to: View) {
        let from = self.view;
        let way = (turn::apart(from, to) / 90.).hypot((to.zoom - from.zoom) * 0.8);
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
        let way = turn::way(turn::of(from), turn::of(to));
        self.flight = Some(Flight { from, to, way, done: 0., seconds });
    }

    /// This view at once.
    pub fn jump(&mut self, to: View) {
        self.view = to;
        self.rest();
        self.grab();
    }

    /// The view so near that has this ground in the middle of what is free, by the shortest turn from another one.
    pub fn facing(&self, from: View, ground: Vec3, zoom: f64) -> View {
        if self.north_up {
            return self.upright(ground, zoom);
        }
        let axes = turn::of(self.nearby(from, zoom));
        let way = turn::between(turn::parts(exact(ground), axes), self.free(zoom));
        turn::view(turn::turned(axes, way), zoom)
    }

    /// A view nearer or farther, with the same ground in the middle.
    fn nearby(&self, view: View, zoom: f64) -> View {
        if view.zoom == zoom {
            return view;
        }
        let rises = [view.zoom, zoom].map(|zoom| self.camera(zoom).rises.to_radians());
        turn::view(turn::turned(turn::of(view), [rises[0] - rises[1], 0., 0.]), zoom)
    }

    /// The same with north up.
    pub fn upright(&self, ground: Vec3, zoom: f64) -> View {
        let ([x, y, z], [_, high, deep]) = (exact(ground), self.free(zoom));
        let lat = atan2(y, x.hypot(z)) - atan2(high, deep);
        View { lon: atan2(x, z).to_degrees(), lat: lat.to_degrees(), zoom, roll: 0. }
    }

    /// The same ground in the middle, with north up.
    pub fn level(&self, view: View, zoom: f64) -> View {
        self.upright(rough(turn::sum(self.free(view.zoom), turn::of(view))), zoom)
    }

    /// A view so many degrees further to the right and up.
    pub fn beside(&self, view: View, right: f64, up: f64) -> View {
        if [right, up] == [0.; 2] {
            return view;
        }
        let way = turn::sum([up.to_radians(), -right.to_radians(), 0.], self.lines_at(view.zoom));
        self.righted(turn::view(turn::turned(turn::of(view), way), view.zoom))
    }

    /// This view as the setting has it: with north up, or as it is.
    fn righted(&self, view: View) -> View {
        if self.north_up { self.level(view, view.zoom) } else { view }
    }

    /// Ends all that the planet does by itself.
    fn rest(&mut self) {
        self.flight = None;
        self.swing = [0.; 3];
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
        let to = zooms.map(|zoom| self.facing(from, middle, zoom)).find(|v| self.sees(*v, tiles))?;
        let from = self.nearby(from, to.zoom);
        let part =
            |i: i32| if i == 0 { from } else { self.righted(turn::part(from, to, f64::from(i) / 50.)) };
        (0..50).map(part).find(|v| self.sees(*v, tiles)).or(Some(to))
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

    /// The direction of the ground at a place of the picture, along the axes of the view.
    fn spot(&self, at: [f64; 2]) -> Option<Point3> {
        self.camera(self.view.zoom).under(at[0] as f32, at[1] as f32, self.radius).map(exact)
    }

    /// The ground in the middle of what the interface leaves free, along the axes of a view so near.
    fn free(&self, zoom: f64) -> Point3 {
        let Frame { width, height, above, below, .. } = self.frame;
        let y = height as f64 / 2. - ((below - above) / 2. + 0.5).floor();
        self.camera(zoom).under(width as f32 / 2., y as f32, self.radius).map_or([0., 0., 1.], exact)
    }

    /// The direction of the ground at a place of the picture.
    pub fn ground(&self, at: [f64; 2]) -> Option<Vec3> {
        Some(rough(turn::sum(self.spot(at)?, turn::of(self.view))))
    }

    /// The lines to the right, up and towards the viewer, for the ground in the middle of what is free.
    fn lines_at(&self, zoom: f64) -> Axes {
        let rises = self.camera(zoom).rises.to_radians();
        [[1., 0., 0.], [0., cos(rises), -sin(rises)], [0., sin(rises), cos(rises)]]
    }

    fn lines(&self) -> Axes {
        self.lines_at(self.view.zoom)
    }

    /// Pixels that this ground goes for a turn of 1, across and up.
    fn gear(&self) -> [f64; 2] {
        self.camera(self.view.zoom).stride.map(|stride| stride * f64::from(self.radius))
    }

    fn by(&mut self, way: Point3) {
        self.view = turn::view(turn::turned(turn::of(self.view), way), self.view.zoom);
    }

    /// The ground in the middle goes by so many pixels, to the right and down.
    fn push(&mut self, right: f64, down: f64) {
        let [across, up] = self.gear();
        self.by(turn::sum([down / up, right / across, 0.], self.lines()));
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
        let Some(Grip { at, ground }) = self.grip else { return };
        let way = far(at, to) + (zoom - from.zoom).abs() * self.frame.side();
        let most = HASTE * way / f64::from(self.camera(zoom).scale * self.radius);
        let held = ground
            .zip(self.spot(to))
            .map(|(ground, to)| turn::between(turn::parts(exact(ground), turn::of(self.view)), to));
        if let Some(way) = held.filter(|way| length(*way) <= most) {
            self.by(way);
            self.grip = Some(Grip { at: to, ground });
        } else {
            self.push(to[0] - at[0], to[1] - at[1]);
            self.grip = Some(Grip { at: to, ground: self.ground(to) });
        }
        self.rights(0.);
    }

    /// Degrees by which north is turned away from above, and how many the nearer pole is from the middle.
    fn north(&self) -> [f64; 2] {
        let [x, up, middle] = turn::parts(turn::parts([0., 1., 0.], turn::of(self.view)), self.lines());
        [atan2(x, up).to_degrees(), acos(middle.abs().min(1.)).to_degrees()]
    }

    /// What has still to be turned until north is up. 0 on a free ball, and over a pole.
    fn leans(&self) -> f64 {
        let [leans, pole] = self.north();
        if self.north_up && pole > 0.5 { leans } else { 0. }
    }

    /// North comes up again. Under a finger only around the finger, so its ground stays; near a pole it waits until the
    /// finger has gone. That is why there is no stop, and nothing whirls.
    fn rights(&mut self, seconds: f64) {
        if !self.north_up || self.flight.is_some() {
            return;
        }
        let [_, pole] = self.north();
        let t = ((pole - LETS[1]) / (LETS[0] - LETS[1])).clamp(0., 1.);
        let (firm, still) = (t * t * (3. - 2. * t), self.still);
        // little is made good at once, much only so fast
        let goes = |leans: f64, tight: f64| {
            if still || leans.abs() < 0.05 || firm == 1. && leans.abs() < LITTLE {
                return leans;
            }
            let most = RUSH * seconds;
            (leans * (1. - (-seconds * tight).exp())).clamp(-most, most)
        };
        let [_, up, middle] = self.lines();
        if self.held() || self.clock - self.slid < SLID {
            let at = self.grip.as_ref().and_then(|grip| self.spot(grip.at)).unwrap_or(middle);
            let north = turn::parts([0., 1., 0.], turn::of(self.view));
            if let Some(angle) = turn::righting(at, north, up) {
                self.by(mul(at, goes(angle.to_degrees(), HELD * firm * firm).to_radians()));
            }
            if firm < 1. {
                return;
            }
        }
        let leans = self.leans();
        if leans != 0. {
            let tight = RIGHTS[0] + (RIGHTS[1] - RIGHTS[0]) * firm;
            self.by(mul(middle, goes(leans, tight).to_radians()));
        }
    }

    // ------------------------------------------------------------ time

    /// Goes this part of what the swing has left.
    fn swung(&mut self, part: f64) {
        self.by(turn::sum(mul(self.swing, part), self.lines()));
        self.rights(0.);
        self.swing = mul(self.swing, 1. - part);
        if self.speed() < HALT {
            self.swing = [0.; 3];
        }
        if let Some(Grip { at, .. }) = self.grip {
            self.grip = Some(Grip { at, ground: self.ground(at) });
        }
    }

    /// Call it before each picture with the seconds since the last one. True if the view is another one.
    pub fn step(&mut self, seconds: f64) -> bool {
        self.clock += seconds;
        self.tapped = self.tapped.filter(|(when, _)| self.clock - when <= TWICE);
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
        if self.swing != [0.; 3] {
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
        self.rights(seconds);
        if self.dragged() {
            self.trail.retain(|t| self.clock - t.0 < 2. * TRAIL);
            self.trail.push((self.clock, turn::of(self.view)));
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
        let axes = turn::turned(turn::of(from), mul(self.way, turn));
        turn::view(axes, from.zoom + (to.zoom - from.zoom) * zoom)
    }
}

/// 0 to 1: sets off quickly, lands softly.
fn ease(t: f64) -> f64 {
    let s = 1. - (1. - t) * (1. - t).sqrt();
    s * s * (3. - 2. * s)
}

fn far(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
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
