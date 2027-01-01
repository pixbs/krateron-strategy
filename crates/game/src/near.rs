//! The planet of the map that is near: it turns by itself or with a finger, and is painted before it has to be there.

use kit::{Picture, Tone};

use planet::{Frame, View};

use crate::Input;
use crate::Key;
use crate::free::{RADIUS, Shot};
use crate::place::room;
use crate::play::hud::Zones;
use crate::play::stage::{Room, Stage};

/// Seconds after a touch until it turns by itself, and how many degrees a second then.
const IDLE: f64 = 2.;
const TURN: f64 = 14.;
/// Degrees a second an arrow gives it.
pub(crate) const PUSH: f64 = 120.;
/// It is not turned farther to a pole.
const MOST: f64 = 65.;

#[derive(Default)]
pub(crate) struct Near {
    /// One for each planet of the map that was painted.
    stages: Vec<(usize, Stage)>,
    /// The one in the hand of the player, and the fingers on it.
    live: Option<usize>,
    fingers: Vec<u32>,
    /// Degrees to the east and up from how it opens, and how many more in a second.
    pub turned: [f64; 2],
    speed: [f64; 2],
    /// Seconds since a finger was on it.
    idle: f64,
    /// A finger is on it, and has gone so many pixels since the last picture.
    pub held: bool,
    pulled: [f64; 2],
}

impl Near {
    /// Another planet comes, turned as it stood beside its sun.
    pub fn comes(&mut self, east: f64) {
        (self.turned, self.speed) = ([east, 0.], [-3. * east, 0.]);
        (self.idle, self.held, self.pulled) = (0., false, [0.; 2]);
        self.live = None;
        self.fingers.clear();
    }

    pub fn push(&mut self, speed: [f64; 2]) {
        (self.speed, self.idle) = (speed, 0.);
    }

    pub fn pull(&mut self, across: i32, down: i32) {
        self.pulled = [self.pulled[0] + f64::from(across), self.pulled[1] + f64::from(down)];
    }

    /// `radius`: its own in pixels, so that the ground stays under the finger.
    pub fn step(&mut self, seconds: f64, radius: f64, still: bool) {
        let degrees = (1. / radius).to_degrees();
        let pulled = std::mem::take(&mut self.pulled);
        let way = [-pulled[0] * degrees, pulled[1] * degrees];
        if self.held {
            let most = |i: usize| (way[i] / seconds.max(0.008)).clamp(-400., 400.);
            self.speed = [0, 1].map(|i| self.speed[i] * 0.6 + most(i) * 0.4);
            self.idle = 0.;
        }
        let fades = (-3. * seconds).exp();
        for (i, way) in way.into_iter().enumerate() {
            self.turned[i] += way;
            if still {
                self.speed[i] = 0.;
            } else if !self.held {
                self.turned[i] += self.speed[i] * (1. - fades) / 3.;
                self.speed[i] *= fades;
            }
        }
        self.idle += seconds;
        if self.idle > IDLE && !still {
            // It lingers where its land is.
            self.turned[0] += seconds * TURN * (1. - 0.8 * self.turned[0].to_radians().cos());
            self.turned[1] *= (-0.6 * seconds).exp();
        }
        self.turned[0] = (self.turned[0] + 180.).rem_euclid(360.) - 180.;
        self.turned[1] = self.turned[1].clamp(-MOST, MOST);
    }

    /// Faster than by itself.
    pub fn moves(&self) -> bool {
        self.held || self.speed.iter().any(|speed| speed.abs() > 2.)
    }

    /// They look another way now.
    pub fn forget(&mut self) {
        self.stages.clear();
        self.live = None;
        self.fingers.clear();
    }

    pub fn knows(&self, planet: usize) -> bool {
        self.stages.iter().any(|(known, _)| *known == planet)
    }

    /// The first picture of a planet takes longest: it is made while nobody waits for it.
    pub fn prepare(&mut self, planet: usize, stage: Stage, radius: f64, zones: &Zones) {
        self.stages.push((planet, stage));
        self.shot(planet, radius, zones);
    }

    /// The same without a picture of it.
    pub fn add(&mut self, planet: usize, stage: Stage) {
        self.stages.push((planet, stage));
    }

    fn mine(&mut self) -> Option<&mut Stage> {
        let live = self.live?;
        self.stages.iter_mut().find(|(known, _)| *known == live).map(|(_, stage)| stage)
    }

    /// How the one in the hand lies.
    pub fn view(&self) -> Option<View> {
        let live = self.live?;
        self.stages.iter().find(|(known, _)| *known == live).map(|(_, stage)| stage.view())
    }

    pub fn is_zoomed(&self) -> bool {
        self.view().is_some_and(|view| view.zoom > 0.04)
    }

    /// This planet stands near and is in the hand of the player. Whether there is a new picture, and when it wants to go on.
    pub fn live(
        &mut self,
        planet: usize,
        (at, radius): ([i32; 2], f64),
        zones: &Zones,
        seconds: f64,
        still: bool,
    ) -> (bool, Option<f64>) {
        let (east, before) = (self.turned[0], self.live);
        let Some((_, stage)) = self.stages.iter_mut().find(|(known, _)| *known == planet) else {
            return (false, None);
        };
        if before != Some(planet) {
            stage.restart(east);
            self.live = Some(planet);
        }
        stage.roll(seconds, still, TURN);
        let fresh = stage.step(seconds, full(zones, at, radius), still);
        (fresh, [stage.next(), stage.rolls(still)].into_iter().flatten().reduce(f64::min))
    }

    /// Whether this one is in the hand of the player.
    pub fn is_live(&self, planet: usize) -> bool {
        self.live == Some(planet)
    }

    pub fn draw_live(&mut self, picture: &mut Picture, (at, radius): ([i32; 2], f64), zones: &Zones, still: bool) {
        if let Some(stage) = self.mine() {
            stage.step(0., full(zones, at, radius), still);
            stage.draw_over(picture);
            stage.draw_marks(picture);
        }
    }

    /// Fingers, wheel and arrows for the planet; `free`: nothing else lies under a finger that comes down. True if it was
    /// for the planet.
    pub fn input(&mut self, input: Input, zones: &Zones, free: bool) -> bool {
        let goes = match input {
            Input::Press { id, .. } if free || !self.fingers.is_empty() => {
                self.fingers.push(id);
                true
            }
            Input::Move { id, .. } => self.fingers.contains(&id),
            Input::Release { id, .. } | Input::Cancel { id } => {
                let before = self.fingers.len();
                self.fingers.retain(|finger| *finger != id);
                self.fingers.len() < before
            }
            Input::Wheel { .. } | Input::Slide { .. } => true,
            Input::Key(Key::Left | Key::Right | Key::Up | Key::Down) => true,
            Input::Hover { .. } => false,
            _ => return false,
        };
        if let (true, Some(stage)) = (goes || matches!(input, Input::Hover { .. }), self.mine()) {
            touch(stage, input, zones);
        }
        goes
    }

    fn shot(&mut self, planet: usize, radius: f64, zones: &Zones) -> Option<Shot> {
        let (east, live) = (self.turned[0], self.live == Some(planet));
        let (_, stage) = self.stages.iter_mut().find(|(known, _)| *known == planet)?;
        if live {
            stage.calm();
        } else {
            stage.restart(east);
        }
        Some(Shot::take(stage, room(size(radius), zones)))
    }

    /// The sky of a planet by day.
    pub fn sky(&self, planet: usize) -> Tone {
        self.stages.iter().find(|(known, _)| *known == planet).map_or(Tone::Glacier, |(_, stage)| stage.sky())
    }

    pub fn draw(&mut self, picture: &mut Picture, planet: usize, at: [i32; 2], radius: f64, zones: &Zones) {
        if let Some(shot) = self.shot(planet, radius, zones) {
            let half = size(radius) / 2;
            shot.draw(picture, at[0] - half, at[1] - half);
        }
    }
}

/// A touch in pixels of the screen, for a planet in the picture.
pub(crate) fn touch(stage: &mut Stage, input: Input, zones: &Zones) {
    let place = |x, y| {
        let (x, y) = zones.pixel(x, y);
        (x as f32, y as f32)
    };
    let input = match input {
        Input::Press { id, x, y } => {
            let (x, y) = place(x, y);
            Input::Press { id, x, y }
        }
        Input::Move { id, x, y } => {
            let (x, y) = place(x, y);
            Input::Move { id, x, y }
        }
        Input::Wheel { x, y, notches } => {
            let (x, y) = place(x, y);
            Input::Wheel { x, y, notches }
        }
        Input::Slide { right, down } => {
            Input::Slide { right: zones.length(right), down: zones.length(down) }
        }
        other => other,
    };
    stage.tap(input);
}

/// All of the picture, with a planet of this radius there: so it can come nearer than its place is large.
pub(crate) fn full(zones: &Zones, [x, y]: [i32; 2], radius: f64) -> Room {
    let half = size(radius) / 2;
    let width = 2 * x.max(zones.width - x);
    let frame = Frame {
        width: width as usize,
        height: zones.height as usize,
        above: (y - half).into(),
        below: (zones.height - y - half).into(),
        point: zones.points.into(),
    };
    Room { x: x - width / 2, y: 0, frame }
}

/// The planet on its way from where it is near to where the match opens, this part of it.
pub(crate) fn leave(
    stage: &mut Stage,
    picture: &mut Picture,
    zones: &Zones,
    (at, radius): ([i32; 2], f64),
    (view, part): (Option<View>, f64),
) {
    let (from, to) = (full(zones, at, radius), Room::of(zones));
    let way = |a: f64, b: f64| a + (b - a) * part;
    // As wide on both sides of its middle.
    let width = way(from.frame.width as f64, to.frame.width as f64).round();
    let middle = way(at[0].into(), zones.width as f64 / 2.);
    let frame = Frame {
        width: width as usize,
        above: way(from.frame.above, to.frame.above).round(),
        below: way(from.frame.below, to.frame.below).round(),
        ..to.frame
    };
    stage.begin_from(view.unwrap_or_default(), part);
    stage.step(0., Room { x: (middle - width / 2.).round() as i32, y: 0, frame }, true);
    stage.draw_over(picture);
}

/// The square a planet with this radius lies in.
pub(crate) fn size(radius: f64) -> i32 {
    (radius / RADIUS).round() as i32
}
