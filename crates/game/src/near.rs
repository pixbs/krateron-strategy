//! The planet of the map that is near: it turns by itself or with a finger, and is painted before it has to be there.

use kit::{Picture, Tone};

use crate::free::{RADIUS, Shot};
use crate::place::room;
use crate::play::hud::Zones;
use crate::play::stage::Stage;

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
    }

    pub fn knows(&self, planet: usize) -> bool {
        self.stages.iter().any(|(known, _)| *known == planet)
    }

    /// The first picture of a planet takes longest: it is made while nobody waits for it.
    pub fn prepare(&mut self, planet: usize, stage: Stage, radius: f64, zones: &Zones) {
        self.stages.push((planet, stage));
        self.shot(planet, radius, [0.; 2], zones);
    }

    fn shot(&mut self, planet: usize, radius: f64, [east, north]: [f64; 2], zones: &Zones) -> Option<Shot> {
        let (_, stage) = self.stages.iter_mut().find(|(known, _)| *known == planet)?;
        stage.aside(east, 0.);
        stage.tilt(north);
        Some(Shot::take(stage, room(size(radius), zones)))
    }

    /// The sky of a planet by day.
    pub fn sky(&self, planet: usize) -> Tone {
        self.stages.iter().find(|(known, _)| *known == planet).map_or(Tone::Glacier, |(_, stage)| stage.sky())
    }

    pub fn draw(&mut self, picture: &mut Picture, planet: usize, at: [i32; 2], radius: f64, zones: &Zones) {
        // Not so exact that each picture is another one.
        let turned = self.turned.map(|far| (far * 2.).round() / 2.);
        if let Some(shot) = self.shot(planet, radius, turned, zones) {
            let half = size(radius) / 2;
            shot.draw(picture, at[0] - half, at[1] - half);
        }
    }
}

/// The square a planet with this radius lies in.
pub(crate) fn size(radius: f64) -> i32 {
    (radius / RADIUS).round() as i32
}
