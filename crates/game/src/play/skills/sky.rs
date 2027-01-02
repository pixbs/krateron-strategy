//! The sky of the skills: each chain is the trail of a star around the own planet, one outside the other. All of it
//! stands still.

use kit::column::Place;
use kit::{Picture, Tone};
use rules::Skill;

use crate::trails::Trails;

/// More height than this changes nothing, and less than this is too low for three rows.
pub(super) const HIGH: i32 = 330;
pub(super) const LOW: i32 = 104;
/// From the left edge to the middle of the planet.
const LEFT: i32 = 4;
/// From the edge of the planet to the first trail, without the hexagon on it, and from the last one to the edge.
const AFTER: i32 = 9;
const EDGE: i32 = 7;

/// How high the skills stand on each trail, from -1 to 1: no two beside each other stand in one line.
const HEIGHTS: [[f64; 3]; Skill::CHAINS.len()] = [
    [-0.94, 0.06, 1.0],
    [-0.98, -0.12, 0.84],
    [-0.76, 0.2, 1.0],
    [-1.0, -0.2, 0.72],
    [-0.74, 0.14, 0.96],
    [-0.98, -0.22, 0.7],
    [-0.72, 0.16, 1.0],
];

/// Where the planet, the trails and the skills stand.
pub(super) struct Sky {
    /// The middle of the planet and its radius.
    pub planet: [i32; 2],
    pub ground: i32,
    /// From the middle of a hexagon to its corner.
    pub radius: i32,
    /// How far out the first trail lies, and from one to the next.
    first: f64,
    apart: f64,
    /// Half the height of the field.
    half: i32,
}

impl Sky {
    pub fn new([left, top, width, height]: Place) -> Self {
        let many = Skill::CHAINS.len() as i32;
        // So that the one in hand, which is larger, does not touch those beside it.
        let radius = ((width - 62) / (2 * many + 1)).min((height - 8) / 7).clamp(10, 15);
        let ground = (height / 4).clamp(24, 44);
        let first = ground + AFTER + radius;
        let apart = f64::from(width - LEFT - EDGE - radius - first) / f64::from(many - 1);
        Self {
            planet: [left + LEFT, top + height / 2],
            ground,
            radius,
            first: first.into(),
            apart,
            half: height / 2,
        }
    }

    /// From the middle of the planet to the trail of a chain.
    pub fn far(&self, chain: usize) -> f64 {
        self.first + self.apart * chain as f64
    }

    /// So far below the middle of the planet a skill stands.
    pub fn down(&self, skill: Skill) -> i32 {
        let (chain, tier) = skill.place();
        let most = (self.far(chain) * 0.84).min(f64::from(self.half - self.radius - 4));
        -(most * HEIGHTS[chain][tier]).round() as i32
    }

    /// Where the trail of a chain begins, below its first skill.
    pub fn start(&self, chain: usize) -> i32 {
        self.down(Skill::CHAINS[chain][0]) + 2 * self.radius
    }

    /// The middle of its hexagon.
    pub fn spot(&self, skill: Skill) -> [i32; 2] {
        let (far, down) = (self.far(skill.place().0), self.down(skill));
        let right = (far * far - f64::from(down * down)).max(0.0).sqrt();
        [self.planet[0] + right.round() as i32, self.planet[1] + down]
    }

    /// Where a finger hits a skill.
    pub fn place(&self, skill: Skill) -> Place {
        let ([x, y], reach) = (self.spot(skill), self.radius + 2);
        [x - reach, y - reach, 2 * reach, 2 * reach]
    }

    /// The trails of all other stars behind it.
    pub fn night(&self, picture: &mut Picture) {
        picture.clear(Tone::Night);
        let trails = Trails {
            middle: self.planet.map(f64::from),
            radius: f64::from(self.ground) + 12.0,
            many: 170,
            tones: [Tone::Shade; 3],
            long: [0.02, 0.1],
            ..Trails::default()
        };
        trails.draw(picture);
    }

    /// The trail of a chain between two heights, from below up. `beside`: so far outside it. `tone`: how wide and of which tone it is so many pixels
    /// from its beginning.
    pub fn arc(
        &self,
        picture: &mut Picture,
        chain: usize,
        [low, high]: [i32; 2],
        beside: i32,
        tone: impl Fn(i32) -> Option<(i32, Tone)>,
    ) {
        let far = self.far(chain).round() + f64::from(beside);
        let angle = |down: i32| (f64::from(down) / far).clamp(-1.0, 1.0).asin();
        let (from, to) = (angle(low), angle(high));
        for step in 0..((from - to) * far).max(0.0) as i32 {
            let (sin, cos) = (from - f64::from(step) / far).sin_cos();
            if let Some((wide, tone)) = tone(step) {
                let [x, y] = [
                    self.planet[0] + (cos * far).round() as i32,
                    self.planet[1] + (sin * far).round() as i32,
                ];
                picture.fill(x - wide / 2, y - wide / 2, wide, wide, tone);
            }
        }
    }
}
