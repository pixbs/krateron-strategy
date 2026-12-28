//! How a squad moves: what its figures do, for how long, and where each part of them is then. The numbers are those of
//! `art/source/squads/page/figure.js`, in units and seconds.

use std::collections::HashMap;
use std::f64::consts::TAU;

use super::chance::hash;
use super::sphere::{Point3, lerp};
use super::world::{Pose, Unit, World};
use crate::State;
use crate::maths::{cos, sin};

/// What a figure does. Each goes on from the end of the one before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    /// He gets up and is alive.
    Ready,
    /// He goes down on his knees.
    Done,
    /// He has no light, and stands as he is.
    Fallen,
}

/// One line of the table of movements.
struct Row {
    /// For one figure.
    seconds: f64,
    /// So much later each figure begins than the one before.
    later: f64,
    /// How he stands after a part of the seconds, 0 to 1.
    stance: fn(f64) -> Stance,
}

impl Act {
    fn of(pose: Pose) -> Self {
        match pose {
            Pose::Done => Self::Done,
            Pose::Out { .. } | Pose::Breaking { .. } => Self::Fallen,
            _ => Self::Ready,
        }
    }

    fn row(self) -> Row {
        match self {
            Self::Ready => {
                Row { seconds: 0.4, later: 0.08, stance: |t| Stance::knees(1. - smooth(0., 1., t)) }
            }
            Self::Done => Row { seconds: 0.55, later: 0.12, stance: |t| Stance::knees(smooth(0., 1., t)) },
            Self::Fallen => {
                Row { seconds: 0., later: 0., stance: |_| Stance { fallen: true, ..Stance::default() } }
            }
        }
    }
}

/// A part of a figure, `part` in `figure.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Foot,
    Hem,
    Chest,
    Arm,
    Spear,
}

/// How a figure stands at one moment: how far each movement has gone. A new movement is a field here and a line in
/// [`Stance::place`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stance {
    /// How much he moves by himself.
    calm: f64,
    /// 0 stands, 1 is on his knees.
    low: f64,
    fallen: bool,
    /// The chest to the left, in radians.
    turn: f64,
    /// The chest forward and to the left, and the hem after it.
    sway: [f64; 2],
    hem: f64,
    /// The chest up, and the spear.
    breath: f64,
    lift: f64,
    /// Pixels between the neck and the head.
    pub(super) floats: f64,
}

/// Up to this height the feet hold the coat.
const HIPS: f64 = 3.4;
/// Seconds from one stroke of the spear to the next.
const ROUND: f64 = 7.;

impl Stance {
    fn knees(low: f64) -> Self {
        Self { low, calm: 1. - low, ..Self::default() }
    }

    /// Breath, weight from leg to leg, a look around, and the stroke of the spear that the heads answer. `squad`: 0 to 1,
    /// another for each, so that not all move at once.
    fn alive(self, time: f64, squad: f64, figure: usize, rank: u8) -> Self {
        let calm = self.calm;
        let slow = |speed: f64, at: f64| sin(time * speed + squad * TAU + figure as f64 * 2.1 + at) * calm;
        let beat = (time + squad * ROUND).rem_euclid(ROUND);
        let first = figure == 0;
        let since = beat - 1. - figure as f64 * 0.42;
        let voice =
            if since < 0. { 0. } else { (since * 7.).min(1.) * (1. - since / 3.).max(0.).powi(3) * calm };
        // the one with the spear looks ahead
        let wide = if first && rank > 1 { 0.16 } else { 0.5 };
        Self {
            turn: slow(0.43, 0.) * slow(0.27, 1.) * wide,
            sway: [slow(0.41, 4.) * 0.22, slow(0.62, 2.) * 0.46],
            hem: slow(0.62, 1.1) * 0.34,
            breath: slow(1.75, 0.) * 0.24 + voice * 0.3,
            lift: if first {
                smooth(0., 0.55, beat) * (1. - smooth(0.85, 0.98, beat)) * 1.7 * calm
            } else {
                0.
            },
            floats: slow(1.75, -0.9) * 0.7 + voice * 1.2,
            ..self
        }
    }

    /// Where a point of a part is now: forward, to his left, up. `follows`: how much a point of the arm goes with the hand.
    pub(super) fn place(&self, part: Part, p: Point3, follows: f64) -> Point3 {
        let high = (p[2] / HIPS).clamp(0., 1.);
        let mut q = match part {
            Part::Foot => p,
            Part::Spear => return [p[0], p[1], p[2] + self.lift],
            Part::Arm => lerp(self.body(p, high, 1.), [p[0], p[1], p[2] + self.lift], follows),
            Part::Chest => self.body(p, high, 1.),
            Part::Hem => self.body(p, high, smooth(0.8, 3.5, p[2])),
        };
        q[2] *= 1. - 0.2 * self.low;
        if part != Part::Foot {
            let wider = 1. + 0.1 * self.low * (1. - 0.6 * high);
            q = [q[0] * wider + 0.09 * q[2] * self.low, q[1] * wider, q[2]];
        }
        q
    }

    /// `share`: how much of the chest's movement a point has; the rest is that of the hem.
    fn body(&self, [f, l, up]: Point3, high: f64, share: f64) -> Point3 {
        let (c, s) = (cos(self.turn * share), sin(self.turn * share));
        let [ahead, left] = self.sway;
        let aside = left * high + self.hem * (1. - share);
        [c * f - s * l + ahead * high, s * f + c * l + aside, up + self.breath * share]
    }

    /// Where the neck ends that ends so high while he stands.
    pub(super) fn neck(&self, high: f64) -> Point3 {
        let [f, l, up] = self.place(Part::Chest, [0., 0., high], 1.);
        [f, l, up - 0.75 * self.low]
    }

    pub(super) fn state(&self) -> State {
        match self {
            Self { fallen: true, .. } => State::Fallen,
            Self { low, .. } if *low > 0.6 => State::Done,
            _ => State::Ready,
        }
    }
}

fn smooth(from: f64, to: f64, v: f64) -> f64 {
    let t = ((v - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// The squads of a planet and since when each does what it does.
#[derive(Default)]
pub struct Acts {
    /// Seconds of the picture in which it began, by tile. Who is not in it began long ago.
    since: HashMap<usize, f32>,
    /// Those that begin with the next picture.
    begin: Vec<usize>,
}

impl Acts {
    /// Another state on a tile: whoever stands there does something else from the next picture on.
    pub fn change(&mut self, id: usize, [before, now]: [Option<Unit>; 2]) {
        let act = |unit: Option<Unit>| unit.map(|unit| Act::of(unit.pose));
        if act(before) != act(now) {
            self.since.remove(&id);
            self.begin.retain(|begins| *begins != id);
            if before.is_some() && now.is_some() {
                self.begin.push(id);
            }
        }
    }

    /// How the three on each tile stand now. No time: nothing moves, and all that began is over.
    pub fn stances(&mut self, world: &World, time: Option<f32>) -> Vec<(usize, [Stance; 3])> {
        if time.is_none() {
            self.since.clear();
        }
        for id in self.begin.drain(..) {
            self.since.extend(time.map(|time| (id, time)));
        }
        let units = world.sites.iter().enumerate().filter_map(|(id, site)| Some((id, site.unit?)));
        let stance = |id: usize, unit: Unit, figure: usize| {
            let Row { seconds, later, stance } = Act::of(unit.pose).row();
            let since = time.zip(self.since.get(&id)).map(|(now, since)| f64::from(now - since));
            let part = since.map_or(1., |since| ((since - later * figure as f64) / seconds).clamp(0., 1.));
            let now = stance(part);
            time.map_or(now, |time| now.alive(time.into(), hash([id as i32, 7]), figure, unit.rank))
        };
        units.map(|(id, unit)| (id, [0, 1, 2].map(|figure| stance(id, unit, figure)))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_part_jumps_and_no_foot_slides() {
        let act = |act: Act, part: f64, time: f64| (act.row().stance)(part).alive(time, 0.3, 0, 2);
        let boot = [1., 0.6, 0.];
        let mut last = act(Act::Ready, 1., 0.);
        for beat in 1..200 {
            let time = f64::from(beat) / 12.;
            let now = act(Act::Ready, 1., time);
            assert_eq!(now.place(Part::Foot, boot, 1.), boot);
            let far = |part, p: Point3| {
                super::super::sphere::length(super::super::sphere::sub(
                    now.place(part, p, 1.),
                    last.place(part, p, 1.),
                ))
            };
            assert!(far(Part::Chest, [1., 1., 6.]) < 0.3, "{beat}");
            assert!(far(Part::Hem, [2., 1., 1.]) < 0.2, "{beat}");
            last = now;
        }
        // one goes on where the other ends
        for (one, other) in [(Act::Ready, Act::Done), (Act::Done, Act::Ready)] {
            assert_eq!(act(one, 1., 5.), act(other, 0., 5.));
        }
    }
}
