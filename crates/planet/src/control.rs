//! What a finger does to the planet: turn, swing out, come near, fly to a place, tap.
//! Places are pixels of the picture from the upper left, angles are degrees.

use crate::build::sphere::{acos, atan2};
use crate::maths::{cos, sin};
use crate::turn::{self, Axes, Point, exact, is_free, rough};
use crate::{Camera, Frame, Near, Vec3, View, camera};

/// So many degrees from a pole north begins to let go, and nearer than the second it has let go.
const LETS: [f64; 2] = [38., 10.];
/// How tightly the picture goes upright again, and the most degrees a second.
const RIGHTS: f64 = 7.;
const RUSH: f64 = 260.;
/// Degrees two fingers twist before the picture goes along: who pinches does not mean it.
const TWIST: f64 = 7.;
/// Seconds after two fingers on a trackpad have moved in which they still hold it.
const SLID: f64 = 0.15;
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
/// Seconds from a tap to the next one of a double tap, and how long two fingers may lie there for a tap of two.
const TWICE: f64 = 0.3;
/// Points between both taps at most: less than half a tile, so two quick taps on two tiles stay two taps.
const SAME: f64 = 22.;
/// The planet grows by so much with a double tap, and for so many points of a slide after one.
const DOUBLE: f64 = 2.;
const SLIDE: f64 = 100.;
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
    /// It follows a tap at the same place: no tap, but nearer, and a slide zooms.
    second: bool,
}

struct Flight {
    from: View,
    way: Point,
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
    /// Seconds, and how it lay in the last moments of a drag.
    trail: Vec<(f64, Axes)>,
    clock: f64,
    pinched: f64,
    /// What is left to turn around the line to the right, the one up and the one towards the viewer.
    swing: Point,
    /// How far two fingers have twisted, in degrees, and when a trackpad slid last.
    twist: f64,
    /// The last tap: when and where.
    tapped: Option<(f64, [f64; 2])>,
    /// A finger that zooms by a slide: where it was, and the zoom there.
    slides: Option<(f64, f64)>,
    /// Since when two fingers lie there and have not moved.
    two: Option<(f64, [f64; 2])>,
    slid: f64,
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
            swing: [0.; 3],
            twist: 0.,
            tapped: None,
            slides: None,
            two: None,
            slid: f64::NEG_INFINITY,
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
        self.slides = None;
        self.two = (self.fingers.len() == 2).then(|| (self.clock, self.middle()));
        // Nothing turns away under a finger that is about to tap.
        self.flight = None;
        self.trail.clear();
        self.twist = 0.;
        self.grab();
    }

    pub fn shift(&mut self, id: u32, x: f32, y: f32) {
        let (spread, slant) = (self.spread(), self.slant());
        let Some(finger) = self.fingers.iter_mut().find(|f| f.id == id) else { return };
        finger.at = [x.into(), y.into()];
        let (at, moved) = (finger.at, far(finger.at, finger.from) * self.frame.point > TAP);
        self.two = self.two.filter(|_| !moved);
        if let Some((from, zoom)) = self.slides {
            // Down is nearer. The ground that was tapped stays where it is.
            let by = (at[1] - from) * self.frame.point / SLIDE * self.double();
            let (zoom, place) = ((zoom + by).clamp(0., self.most()), self.grip.as_ref().map(|grip| grip.at));
            self.goal = zoom;
            return self.carry(place.unwrap_or(at), zoom);
        }
        if let Some(press) = &self.press {
            if far(at, press.at) * self.frame.point < press.slop {
                return;
            }
            let second = press.second;
            self.press = None;
            self.stay();
            if second {
                self.slides = Some((at[1], self.view.zoom));
                return;
            }
        }
        let wider = self.spread() / spread;
        let mut zoom = self.view.zoom;
        if self.fingers.len() > 1 && wider.is_finite() && wider > 0. {
            zoom = (zoom + wider.ln() / self.range()).clamp(0., self.most());
            self.goal = zoom;
        }
        self.carry(self.middle(), zoom);
        if let (Some(before), Some(now)) = (slant, self.slant())
            && is_free()
        {
            let more = short(now - before);
            self.twist += more;
            if self.twist.abs() > TWIST {
                self.spin(more.to_radians());
            }
        }
    }

    /// Degrees of the line between two fingers.
    fn slant(&self) -> Option<f64> {
        let [a, b] = &self.fingers[..] else { return None };
        Some(atan2(a.at[1] - b.at[1], b.at[0] - a.at[0]).to_degrees())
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
        if slides.is_some() {
            return None;
        }
        if let Some(press) = press {
            if press.second {
                self.nearer(Some(press.at), self.double());
                return None;
            }
            if !press.stops {
                self.tapped = Some((self.clock, press.at));
            }
            return (!press.stops).then(|| press.at.map(|v| v.floor() as i32));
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
            let part = FADE / (b.0 - a.0);
            self.swing = turn::seen(self.lines(), turn::way(a.1, b.1)).map(|way| way * part);
            if !is_free() {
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
        let [east, north] = self.gear();
        (self.swing[1] * east).hypot(self.swing[0] * north) / FADE * self.frame.point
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

    /// The zoom at which the planet is twice as large.
    fn double(&self) -> f64 {
        DOUBLE.ln() / self.range()
    }

    /// A zoom is on its way.
    pub fn zooms(&self) -> bool {
        self.goal != self.view.zoom
    }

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

    /// An arrow key: the view goes `east` and `north`, each -1 to 1.
    pub fn turn(&mut self, east: f64, north: f64) {
        self.flight = None;
        let step = NUDGE * self.frame.side();
        let [wide, high] = self.gear();
        for (i, way, gear) in [(0, north, high), (1, -east, wide)] {
            let most = step / gear;
            self.swing[i] = (self.swing[i] + way * most).clamp(-most, most);
        }
        if self.still {
            self.swung(1.);
        }
    }

    /// Two fingers on a trackpad: the planet goes along by so many pixels, right and down.
    pub fn slide(&mut self, right: f64, down: f64) {
        if self.held() {
            return;
        }
        self.flight = None;
        self.swing = [0.; 3];
        self.stay();
        self.grip = None;
        self.slid = self.clock;
        self.push(right, down);
        self.rights(0.);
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
        let turn = turn::long(turn::way(turn::of(from), turn::of(to))).to_degrees();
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
        let way = turn::way(turn::of(from), turn::of(to));
        self.flight = Some(Flight { from, way, to, done: 0., seconds });
    }

    /// This view at once.
    pub fn jump(&mut self, to: View) {
        self.view = to;
        self.rest();
        self.grab();
    }

    /// The view so near that has this ground in the middle of what is free.
    pub fn facing(&self, ground: Vec3, zoom: f64) -> View {
        if is_free() { self.rolled(self.view, ground, zoom) } else { self.upright(ground, zoom) }
    }

    /// The same with north above.
    pub fn upright(&self, ground: Vec3, zoom: f64) -> View {
        let [x, y, z] = exact(ground);
        let lat = atan2(y, x.hypot(z)).to_degrees() - self.camera(zoom).rises;
        View { lon: atan2(x, z).to_degrees(), lat, zoom, roll: 0. }
    }

    /// This view so near, with north above.
    pub fn level(&self, view: View, zoom: f64) -> View {
        self.upright(rough(turn::sum(self.lines_at(view.zoom)[2], turn::of(view))), zoom)
    }

    /// The same by the shortest turn from a view.
    fn rolled(&self, from: View, ground: Vec3, zoom: f64) -> View {
        // what lies in the middle stays there while it comes nearer
        let rises = [from.zoom, zoom].map(|zoom| self.camera(zoom).rises.to_radians());
        let axes = turn::turned(turn::of(from), [rises[0] - rises[1], 0., 0.]);
        let middle = self.lines_at(zoom)[2];
        let way = turn::between(turn::seen(axes, exact(ground)), middle);
        turn::view(turn::turned(axes, way), zoom)
    }

    /// This view some degrees further to the right and up.
    pub fn beside(&self, view: View, right: f64, up: f64) -> View {
        let [x, t, middle] = self.lines_at(view.zoom);
        let way = turn::sum([up.to_radians(), -right.to_radians(), 0.], [x, t, middle]);
        let axes = turn::turned(turn::of(view), way);
        if right == 0. && up == 0. {
            view
        } else if is_free() {
            turn::view(axes, view.zoom)
        } else {
            self.upright(rough(turn::sum(middle, axes)), view.zoom)
        }
    }

    /// What was turned past a pole, as another way to say it.
    pub fn bound(&self, view: View) -> View {
        view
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
        let to = zooms.map(|zoom| self.facing(middle, zoom)).find(|v| self.sees(*v, tiles))?;
        let axes = turn::of(View { zoom: to.zoom, ..from });
        let way = turn::way(axes, turn::of(to));
        let part = |t: f64| {
            let axes = turn::turned(axes, way.map(|v| v * t));
            if is_free() {
                return turn::view(axes, to.zoom);
            }
            self.upright(rough(turn::sum(self.lines_at(to.zoom)[2], axes)), to.zoom)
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

    /// The direction of the ground at a place of the picture, as the picture has it.
    fn spot(&self, at: [f64; 2]) -> Option<Point> {
        self.camera(self.view.zoom).under(at[0] as f32, at[1] as f32, self.radius).map(exact)
    }

    fn ground(&self, at: [f64; 2]) -> Option<Vec3> {
        Some(rough(turn::sum(self.spot(at)?, turn::of(self.view))))
    }

    /// The lines to the right, up and towards the viewer, at the spot in the middle of what is free.
    fn lines_at(&self, zoom: f64) -> Axes {
        let rises = self.camera(zoom).rises.to_radians();
        [[1., 0., 0.], [0., cos(rises), -sin(rises)], [0., sin(rises), cos(rises)]]
    }

    fn lines(&self) -> Axes {
        self.lines_at(self.view.zoom)
    }

    /// Pixels that the ground goes there for a turn of 1, across and up.
    fn gear(&self) -> [f64; 2] {
        self.camera(self.view.zoom).stride.map(|stride| stride * f64::from(self.radius))
    }

    fn by(&mut self, way: Point) {
        self.view = turn::view(turn::turned(turn::of(self.view), way), self.view.zoom);
    }

    /// The ground in the middle goes by so many pixels, right and down.
    fn push(&mut self, right: f64, down: f64) {
        let [wide, high] = self.gear();
        self.by(turn::sum([down / high, right / wide, 0.], self.lines()));
    }

    /// The picture turns to the left around what is held, else around the middle.
    fn spin(&mut self, angle: f64) {
        let at = self.grip.as_ref().and_then(|grip| self.spot(grip.at)).unwrap_or(self.lines()[2]);
        self.by(at.map(|v| v * angle));
    }

    /// Degrees by which north is turned away from above, and how many the nearer pole is from the middle.
    fn north(&self) -> [f64; 2] {
        let [x, up, middle] = turn::seen(self.lines(), turn::seen(turn::of(self.view), [0., 1., 0.]));
        [atan2(x, up).to_degrees(), acos(middle.abs().min(1.)).to_degrees()]
    }

    /// What has still to be turned until north is above. 0 on a free ball.
    fn leans(&self) -> f64 {
        let [leans, pole] = self.north();
        if is_free() || pole < 0.5 { 0. } else { leans }
    }

    /// How far the picture is turned away from north.
    pub fn tilt(&self) -> f64 {
        self.north()[0]
    }

    /// North comes up again. Under a finger only around the finger, so that its ground stays; near a pole it waits until
    /// the finger has gone. That is why there is no stop and no swing.
    fn rights(&mut self, seconds: f64) {
        if is_free() || self.flight.is_some() {
            return;
        }
        let pole = self.north()[1];
        let t = ((pole - LETS[1]) / (LETS[0] - LETS[1])).clamp(0., 1.);
        let firm = t * t * (3. - 2. * t);
        // Little is made good at once, much only so fast.
        let still = self.still;
        let goes = |leans: f64, tight: f64| {
            if still || leans.abs() < 0.05 || firm == 1. && leans.abs() < 6. {
                return leans;
            }
            let most = RUSH * seconds;
            (leans * (1. - (-seconds * tight).exp())).clamp(-most, most)
        };
        let slides = self.clock - self.slid < SLID;
        if self.held() || slides {
            let [_, up, middle] = self.lines();
            let at = self.grip.as_ref().and_then(|grip| self.spot(grip.at)).unwrap_or(middle);
            let north = turn::seen(turn::of(self.view), [0., 1., 0.]);
            if let Some(angle) = turn::upright(at, north, up) {
                let angle = goes(angle.to_degrees(), 60. * firm * firm).to_radians();
                self.by(at.map(|v| v * angle));
            }
            if firm < 1. {
                return;
            }
        }
        let leans = self.leans();
        if leans != 0. {
            let angle = goes(leans, RIGHTS + 40. * firm).to_radians();
            self.by(self.lines()[2].map(|v| v * angle));
        }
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
        let axes = turn::of(self.view);
        let held = ground.zip(self.spot(to)).map(|(ground, to)| turn::between(turn::seen(axes, exact(ground)), to));
        if let Some(way) = held.filter(|way| turn::long(*way) <= most) {
            self.by(way);
            self.grip = Some(Grip { at: to, ground });
        } else {
            self.push(to[0] - at[0], to[1] - at[1]);
            self.grip = Some(Grip { at: to, ground: self.ground(to) });
        }
        self.rights(0.);
    }

    // ------------------------------------------------------------ time

    /// Goes this part of what the swing has left.
    fn swung(&mut self, part: f64) {
        self.by(turn::sum(self.swing.map(|way| way * part), self.lines()));
        self.rights(0.);
        self.swing = self.swing.map(|left| left * (1. - part));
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
        let axes = turn::turned(turn::of(from), self.way.map(|way| way * turn));
        turn::view(axes, from.zoom + (to.zoom - from.zoom) * zoom)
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
