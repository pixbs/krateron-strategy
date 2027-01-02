//! How a squad moves: what its figures do, for how long, and where each part of them is then. The numbers are those of
//! `art/source/squads/page/figure.js`, in units and seconds.

use std::collections::HashMap;
use std::f64::consts::TAU;

use super::chance::hash;
use super::moving::Move;
use super::sphere::{Point2, Point3, add, length, lerp, mul, sub};
use super::units::Outfit;
use super::world::{Pose, Stand, Unit, World};
use crate::State;
use crate::maths::{cos, sin};

/// What a figure does. Each goes on from the end of the one before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    /// He gets up and is alive.
    Ready,
    /// He goes down on his knees.
    Done,
    /// His head falls from above, then the coat grows up to it.
    Bought,
    /// He leaps, and lands in new armour.
    Ranked,
    /// The coat falls empty, the spear tips over, the head drops and goes out, and all sinks into the snow. `low`: he was
    /// on his knees.
    Lost { low: bool },
    /// The head goes out first, then he is lost.
    Dark { low: bool },
}

/// Pictures a second of a match.
const BEAT: f64 = 12.;

/// How many pictures a pose is shown that has a number, until all three are done with it.
pub fn pictures(pose: Pose) -> u32 {
    let Row { seconds, later, .. } = Act::of(pose).row();
    // the first one is a picture after the state before, the last one a picture before the state after
    ((seconds + 2. * later) * BEAT - 1e-6).ceil() as u32 - 1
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
            Pose::Rising(_) => Self::Bought,
            Pose::Growing(_) => Self::Ranked,
            Pose::Breaking { done, .. } => Self::Lost { low: done },
            Pose::Out { done, .. } => Self::Dark { low: done },
            Pose::Ready | Pose::Alone => Self::Ready,
        }
    }

    fn row(self) -> Row {
        match self {
            Self::Ready => {
                Row { seconds: 0.4, later: 0.08, stance: |t| Stance::knees(1. - smooth(0., 1., t)) }
            }
            Self::Done => Row { seconds: 0.55, later: 0.12, stance: |t| Stance::knees(smooth(0., 1., t)) },
            Self::Bought => Row { seconds: 0.78, later: 0.15, stance: Stance::bought },
            Self::Ranked => Row { seconds: 0.8, later: 0.14, stance: Stance::ranked },
            Self::Lost { low: false } => Row { seconds: 0.65, later: 0.09, stance: |t| Stance::lost(0., t) },
            Self::Lost { low: true } => Row { seconds: 0.65, later: 0.09, stance: |t| Stance::lost(1., t) },
            Self::Dark { low: false } => Row { seconds: 0.92, later: 0.08, stance: |t| Stance::dark(0., t) },
            Self::Dark { low: true } => Row { seconds: 0.92, later: 0.08, stance: |t| Stance::dark(1., t) },
        }
    }

    /// Seconds since a pose began that has a number.
    fn since(pose: Pose) -> Option<f64> {
        match pose {
            Pose::Rising(i) | Pose::Growing(i) => Some(i),
            Pose::Breaking { picture, .. } | Pose::Out { picture, .. } => Some(picture),
            Pose::Ready | Pose::Done | Pose::Alone => None,
        }
        .map(|i| (f64::from(i) + 1.) / BEAT)
    }
}

/// A part of a figure, `part` in `figure.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Left,
    Right,
    Hem,
    Chest,
    Arm,
    Spear,
    /// It flies in the wind: [`Stance::cloth`].
    Cloth,
    /// What he holds on his left, with that arm. When he strikes it goes ahead of him.
    Aims,
    /// The same on his right.
    Swings,
}

/// How a figure stands at one moment: how far each movement has gone. A new movement is a field here and a line in
/// [`Stance::place`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stance {
    /// How much he moves by himself.
    calm: f64,
    /// 0 stands, 1 is on his knees.
    low: f64,
    /// Nothing of him is there.
    pub(super) away: bool,
    /// He has no head: [`Pose::Alone`].
    pub(super) bare: bool,
    /// His head is out.
    out: bool,
    /// He is all in the colour of his side.
    pub(super) glows: bool,
    /// His head is snow.
    white: bool,
    /// He still has the armour of the rank before.
    pub(super) before: bool,
    /// How much is missing until the coat is full grown.
    pub(super) small: f64,
    /// Down before the leap, and units off the ground.
    crouch: f64,
    leap: f64,
    /// How far he has fallen, in seconds of the page.
    fall: f64,
    /// Units between the neck and the head.
    above: f64,
    /// How much larger the head is, and how much of it is in the snow.
    pub(super) wide: f64,
    pub(super) sunk: f64,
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
    pub(super) gait: Gait,
    /// How far he is turned to his left from where he looks on his tile.
    pub(super) faces: f64,
    pub(super) breeze: Breeze,
    /// How far his hem flies behind him in a run.
    trails: f64,
    /// So many units his head goes forward in a strike.
    lunge: f64,
}

/// The wind in one moment: where in its wave cloth is, and how strong it blows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Breeze {
    pub wave: f64,
    gust: f64,
}

/// The moment in which all cloth stands from far away and with less motion.
impl Default for Breeze {
    fn default() -> Self {
        Self { wave: -4.2, gust: 0.8 }
    }
}

impl Breeze {
    /// `squad`: 0 to 1, another for each, as in [`Stance::alive`].
    pub fn at(time: f64, squad: f64, figure: usize) -> Self {
        let (own, k) = (squad * 6., figure as f64);
        let gust = 0.75 + 0.35 * sin(time * 1.1 + own) + 0.2 * sin(time * 2.7 + k);
        Self { wave: (2. * k + own - 4.8 * time) % (2. * TAU), gust }
    }
}

/// How he runs, strikes and leaps: what [`super::run`] says of him.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Gait {
    /// 1 runs, 0 stands; where he is in his two steps, and how high he bounds, 0 to 1.
    pub run: f64,
    pub part: f64,
    pub bound: f64,
    /// The left and the right foot, from where they stand.
    pub steps: [Point3; 2],
    /// The strike: −1 draws back, 1 is out.
    pub hit: f64,
    /// Over the water: −1 goes up, 1 comes down.
    pub flies: f64,
}

/// Up to this height the feet hold the coat.
const HIPS: f64 = 3.4;
/// Where the hand holds the spear.
const HAND: Point3 = [1.2, -2.7, 4.317];
/// So far he leans forward for each unit of height while he runs, and so high he bounds.
const LEAN: f64 = 0.3;
const BOUND: f64 = 1.1;
/// So many pixels the head comes later than a bound.
const BOB: f64 = 0.8;
/// So far he turns what he holds, in radians, and puts it forward when he strikes.
const AIM: f64 = 1.25;
const PUTS: f64 = 1.3;
/// Seconds from one stroke of the spear to the next.
const ROUND: f64 = 7.;
/// The fall ends after so many seconds of the page. There he lies for a while before he sinks, here he does not.
const FALL: f64 = 2.;

impl Stance {
    fn knees(low: f64) -> Self {
        Self { low, calm: 1. - low, ..Self::default() }
    }

    fn bought(t: f64) -> Self {
        let t = t * 0.95;
        let grown = smooth(0.42, 0.95, t);
        Self {
            away: t <= 0.,
            calm: grown,
            glows: t < 0.62,
            small: 1. - grown,
            above: 15. * (1. - t / 0.42).max(0.).powi(2) + 0.7 * sin(((t - 0.42) * 7.).clamp(0., TAU / 2.)),
            ..Self::default()
        }
    }

    fn ranked(t: f64) -> Self {
        let light = (0.33..0.62).contains(&t);
        Self {
            calm: 1. - smooth(0., 0.2, t) * (1. - smooth(0.8, 1., t)),
            glows: light,
            white: light,
            before: t < 0.46,
            crouch: smooth(0., 0.3, t) * (1. - smooth(0.34, 0.5, t)),
            leap: 1.5 * smooth(0.34, 0.56, t) * (1. - smooth(0.62, 0.86, t)),
            wide: 0.2 * smooth(0.32, 0.5, t) * (1. - smooth(0.7, 1., t)),
            ..Self::default()
        }
    }

    fn lost(low: f64, t: f64) -> Self {
        let fall = t * FALL;
        Self {
            away: t >= 1.,
            out: fall > 0.95,
            calm: (1. - low) * (1. - smooth(0., 0.3, fall)),
            low,
            fall,
            sunk: smooth(1.4, FALL, fall),
            ..Self::default()
        }
    }

    fn dark(low: f64, t: f64) -> Self {
        const OUT: f64 = 0.3;
        Self { out: t > 0., ..Self::lost(low, (t - OUT).max(0.) / (1. - OUT)) }
    }

    /// On the way to another tile. The head comes after the body.
    pub(super) fn on_way(gait: Gait) -> Self {
        Self { gait, floats: gait.bound * BOB + 2. * gait.flies.max(0.), ..Self::default() }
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

    /// The same in these clothes.
    pub(super) fn worn(mut self, outfit: &Outfit, rank: u8) -> Self {
        let bare = rank == 1 || outfit.glides;
        self.lunge = if bare { 2.6 } else { 0.5 };
        self.trails = outfit.trails;
        if outfit.glides {
            self.floats -= BOB * self.gait.bound;
            (self.gait.part, self.gait.bound) = (0., 0.);
        }
        self
    }

    /// Where a point of a part is now: forward, to his left, up. `follows`: how much a point of the arm goes with the hand.
    pub(super) fn place(&self, part: Part, p: Point3, follows: f64) -> Point3 {
        let high = (p[2] / HIPS).clamp(0., 1.);
        let mut q = match part {
            Part::Left => self.leg(0, p, follows),
            Part::Right => self.leg(1, p, follows),
            Part::Spear => self.spear(p),
            Part::Arm => lerp(self.body(p, high, 1.), add(p, self.hand()), follows),
            Part::Chest | Part::Cloth => self.body(p, high, 1.),
            Part::Aims => self.body(self.held(p, -follows), high, 1.),
            Part::Swings => self.body(self.held(p, follows), high, 1.),
            Part::Hem => self.body(p, high, smooth(0.8, 3.5, p[2])),
        };
        if part != Part::Spear {
            q[2] *= 1. - 0.2 * self.low;
        }
        if !matches!(part, Part::Left | Part::Right | Part::Spear) {
            let wider = 1. + 0.1 * self.low * (1. - 0.6 * high);
            q = [q[0] * wider + 0.09 * q[2] * self.low, q[1] * wider, q[2]];
        }
        if self.fall > 0. {
            q = self.fallen(q, high, part == Part::Spear);
        }
        let wide = (1. + 0.1 * self.crouch) * (1. - 0.65 * self.small);
        [q[0] * wide, q[1] * wide, q[2] * (1. - 0.2 * self.crouch) * (1. - self.small) + self.leap]
    }

    /// Where a point of cloth is. The clothes are cut as if the wind blew to his left, `wind` says how far forward and to
    /// the left it does; behind him if he runs. `follows`: how much a point goes with it, 0 where the cloth is sewn on.
    pub(super) fn cloth(&self, p: Point3, follows: f64, wind: Point2) -> Point3 {
        let wind = lerp(wind, [-1., 0.], 0.75 * self.gait.run);
        let wind = mul(wind, 1. / length(wind));
        let turned = |[f, l, up]: Point3| [wind[1] * f + wind[0] * l, wind[1] * l - wind[0] * f, up];
        let Breeze { wave, gust } = self.breeze;
        let (at, more) = (fold(p) + wave, gust - 0.75);
        let flies = [0.62 * sin(at), 0.22 * sin(at * 0.5) + 0.5 * more, 0.8 * sin(at + 1.1) + 0.9 * more];
        let free = (1. - self.low) * (1. - self.small) * (1. - smooth(0., 0.3, self.fall));
        // he looks around, the wind does not
        let ahead = Self { turn: 0., ..*self };
        add(ahead.place(Part::Cloth, turned(p), 1.), mul(turned(flies), follows * gust * free))
    }

    /// The spear tips over to his right, all else falls together. Then it sinks.
    fn fallen(&self, [f, l, up]: Point3, high: f64, spear: bool) -> Point3 {
        let t = self.fall;
        let [f, l, up] = if spear {
            let back = 0.12 * sin(((t - 0.9) * 9.).clamp(0., TAU / 2.));
            let angle = 1.5 * ((t - 0.15) / 0.75).clamp(0., 1.).powi(2) - back;
            let (c, s) = (cos(angle), sin(angle));
            let aside = l - HAND[1];
            [f, HAND[1] + aside * c - up * s, (up * c + aside * s).max(0.) + 0.15]
        } else {
            let gone = ((t - 0.12) / 0.62).clamp(0., 1.).powf(1.6);
            let wide = 1. + 0.3 * gone * (1. - 0.5 * high);
            [f * wide + 0.5 * gone * high, l * wide, up * (1. - 0.93 * gone)]
        };
        [f, l, up - 1.3 * smooth(1.3, 1.8, t)]
    }

    /// `share`: how much of the chest's movement a point has; the rest is that of the hem.
    fn body(&self, [f, l, up]: Point3, high: f64, share: f64) -> Point3 {
        let (run, hang) = (self.gait.run, 1. - share);
        let angle = (self.turn + sin(self.gait.part * TAU) * 0.24 * run) * share;
        let (c, s) = (cos(angle), sin(angle));
        let [ahead, left] = self.sway;
        let ahead = ahead * high + run * LEAN * up + self.gait.hit * (0.35 + 0.16 * up);
        let aside = left * high + self.hem * hang + cos(self.gait.part * TAU) * 0.12 * run * high;
        // the hem flies behind him, and above him when he comes down
        let trails = hang * run * self.trails;
        let behind = (1.5 + 0.5 * self.gait.bound) * trails;
        let flies = trails * (1. + 0.7 * self.gait.bound - 0.25 * f + 1.2 * self.gait.flies);
        let high = up + self.breath * share + run * self.gait.bound * BOUND + flies.max(-0.8 * up);
        [(c * f - s * l + ahead) * (1. + 0.3 * trails) - behind, s * f + c * l + aside, high]
    }

    /// A leg hangs between the foot and the coat.
    fn leg(&self, side: usize, p: Point3, follows: f64) -> Point3 {
        let coat = mul([LEAN * p[2], 0., self.gait.bound * BOUND], self.gait.run * (1. - follows));
        let forward = if side == 1 { self.gait.hit.max(0.) * 1.5 } else { 0. };
        add(add(p, coat), mul(add(self.gait.steps[side], [forward, 0., 0.]), follows))
    }

    /// A point of what he holds in the strike: about his middle, to his left if `follows` is above 0, and forward.
    fn held(&self, [f, l, up]: Point3, follows: f64) -> Point3 {
        let angle = AIM * self.gait.hit * follows;
        let (c, s) = (cos(angle), sin(angle));
        [c * f - s * l + PUTS * self.gait.hit * follows.abs(), s * f + c * l, up]
    }

    /// How far the hand is from where it holds the spear while he stands.
    fn hand(&self) -> Point3 {
        let swings = LEAN * HAND[2] + 0.35 * sin(self.gait.part * TAU);
        let ahead = self.gait.run * swings + self.gait.hit * 1.7;
        [ahead, 0., self.gait.run * (self.gait.bound * BOUND + 0.3) + self.lift]
    }

    /// Carried low while he runs, with its points ahead.
    fn spear(&self, p: Point3) -> Point3 {
        let angle = 0.95 * self.gait.run + self.gait.hit * if self.gait.hit > 0. { 1.36 } else { 0.5 };
        let (c, s) = (cos(angle), sin(angle));
        let [f, l, up] = sub(p, HAND);
        add(add(HAND, [f * c + up * s, l, up * c - f * s]), self.hand())
    }

    /// Where the neck ends that ends so high while he stands.
    pub(super) fn neck(&self, high: f64) -> Point3 {
        let whole = Self { small: 0., fall: 0., ..*self };
        let [f, l, up] = whole.place(Part::Chest, [0., 0., high], 1.);
        let up = up - 0.75 * self.low + self.above;
        // the head drops later than the coat, to the front, and bounces once
        let t = (self.fall - 0.42).max(0.);
        let left = match t {
            t if t < 0.5 => 1. - 4. * t * t,
            t if t < 0.85 => 0.16 * (1. - ((t - 0.675) / 0.175).powi(2)),
            _ => 0.,
        };
        let [f, l, _] = lerp([f, l, 0.], [1.6, 0., 0.], (2. * t).min(1.));
        [f + self.gait.hit.max(0.) * self.lunge, l, up * left]
    }

    pub(super) fn state(&self) -> State {
        match self {
            Self { out: true, .. } => State::Fallen,
            Self { white: true, .. } => State::New,
            Self { low, .. } if *low > 0.6 => State::Done,
            _ => State::Ready,
        }
    }
}

/// Where a point of cloth is in the wave that runs along it. The clothes have their light and shade by it.
pub(super) fn fold([f, l, up]: Point3) -> f64 {
    3.1 * l - 1.1 * f + 0.5 * up
}

fn smooth(from: f64, to: f64, v: f64) -> f64 {
    let t = ((v - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// What is another number for each squad, 0 to 1, by its tile.
pub(super) fn own(id: usize) -> f64 {
    hash([id as i32, 7])
}

/// The squads of a planet and since when each does what it does.
#[derive(Default)]
pub struct Acts {
    /// Seconds of the picture in which it began, by tile. Who is not in it began long ago.
    since: HashMap<usize, f32>,
    /// Those that begin with the next picture.
    begin: Vec<usize>,
    /// Who is on a tile only while something happens there: [`Move::Stand`].
    guests: Vec<(usize, Unit)>,
    /// Who has come from another tile: how far each of the three is turned away from where he looks there, and since when.
    came: HashMap<usize, ([f64; 3], Option<f32>)>,
}

/// Seconds until the last of the three is on his knees.
const KNEELS: f64 = 0.8;
/// So far one who has come turns back in a second, in radians, and for so long he straightens up. Then he kneels.
const BACK: f64 = 2. * TAU;
const RISES: f64 = 0.17;

impl Acts {
    /// Another state on the tiles: whoever stands there does something else from the next picture on.
    pub fn change(&mut self, [before, now]: [&[Stand]; 2], moves: &[Move]) {
        let guest = |step: &Move| if let Move::Stand { at, unit } = step { Some((*at, *unit)) } else { None };
        let left = std::mem::replace(&mut self.guests, moves.iter().filter_map(guest).collect());
        for (id, (before, now)) in before.iter().zip(now).enumerate() {
            let guest = || left.iter().find(|(at, _)| *at == id).map(|(_, unit)| *unit);
            let act = |unit: Option<Unit>| unit.map(|unit| Act::of(unit.pose));
            let acts = [act(before.unit.or_else(guest)), act(now.unit)];
            if acts[0] != acts[1] {
                self.since.remove(&id);
                self.begin.retain(|begins| *begins != id);
                self.came.remove(&id);
                // whoever does not come from his knees is up already
                if let [Some(_), Some(Act::Done)] | [Some(Act::Done), Some(_)] = acts {
                    self.begin.push(id);
                }
            }
        }
    }

    /// A unit has come over the planet. What it does on its tile begins after it has stopped.
    pub(super) fn come(&mut self, id: usize, away: [f64; 3]) {
        self.came.insert(id, (away, None));
        self.begin.push(id);
    }

    /// The tile and the rank of each squad, and how the three stand now. No time: nothing moves, and all that began is over.
    /// `windy`: cloth moves too.
    pub fn stances(
        &mut self,
        world: &World,
        time: Option<f32>,
        windy: bool,
    ) -> Vec<(usize, u8, [Stance; 3])> {
        if time.is_none() {
            self.since.clear();
            self.came.clear();
        }
        for id in self.begin.drain(..) {
            let late = if self.came.contains_key(&id) { RISES as f32 } else { 0. };
            self.since.extend(time.map(|time| (id, time + late)));
        }
        self.came.values_mut().for_each(|(_, since)| *since = since.or(time));
        let units = world.sites.iter().enumerate().filter_map(|(id, site)| Some((id, site.unit?)));
        let stance = |id: usize, unit: Unit, figure: usize| {
            let Row { seconds, later, stance } = Act::of(unit.pose).row();
            let began = || time.zip(self.since.get(&id)).map(|(now, since)| f64::from(now - since));
            let since = Act::since(unit.pose).or_else(began);
            let part = since.map_or(1., |since| ((since - later * figure as f64) / seconds).clamp(0., 1.));
            let mut now = stance(part);
            now.bare = unit.pose == Pose::Alone;
            now.away |= now.bare && figure > 0;
            if let (Some(time), Some((away, Some(since)))) = (time, self.came.get(&id)) {
                // the first picture is one after the last of the run
                let gone = f64::from(time - since) + 1. / 12.;
                now.faces = away[figure].signum() * (away[figure].abs() - BACK * gone).max(0.);
                now.gait.run = (1. - gone / RISES).max(0.);
            }
            let Some(time) = time.map(f64::from) else { return now };
            let squad = own(id);
            // who kneels is still, and so is his cloth from then on
            let blows = match Act::of(unit.pose) {
                Act::Done => self.since.get(&id).map(|since| time.min(f64::from(*since) + KNEELS)),
                _ => Some(time),
            };
            if windy && world.sites[id].dress.of(unit.rank, figure).outfit().flies {
                now.breeze = blows.map_or_else(Breeze::default, |time| Breeze::at(time, squad, figure));
            }
            now.alive(time, squad, figure, unit.rank)
        };
        units
            .chain(self.guests.iter().copied())
            .map(|(id, unit)| (id, unit.rank, [0, 1, 2].map(|figure| stance(id, unit, figure))))
            .collect()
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
            assert_eq!(now.place(Part::Left, boot, 1.), boot);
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
        let chains = [
            (Act::Ready, Act::Done),
            (Act::Done, Act::Ready),
            (Act::Bought, Act::Done),
            (Act::Ranked, Act::Done),
            (Act::Ready, Act::Lost { low: false }),
            (Act::Done, Act::Lost { low: true }),
            (Act::Ready, Act::Dark { low: false }),
            (Act::Done, Act::Dark { low: true }),
        ];
        for (one, other) in chains {
            assert_eq!(act(one, 1., 5.), act(other, 0., 5.), "{one:?}, then {other:?}");
        }
        // up to the leap he wears what he had
        assert_eq!(act(Act::Ranked, 0., 5.), Stance { before: true, ..act(Act::Ready, 1., 5.) });
    }

    #[test]
    fn one_figure_begins_after_the_other_and_nothing_takes_longer_than_a_second() {
        let ends = [Pose::Rising(0), Pose::Growing(0)];
        let lost = [Pose::Breaking { done: false, picture: 0 }, Pose::Out { done: false, picture: 0 }];
        for pose in ends.into_iter().chain(lost) {
            assert!((8..=12).contains(&pictures(pose)), "{pose:?} takes {}", pictures(pose));
            assert!(Act::of(pose).row().later > 0.);
        }
        // who goes dark loses his light while he stands, who is struck when his head is down
        let falls = |act: Act| (1..100).map(move |i| (act.row().stance)(f64::from(i) / 100.));
        assert!(falls(Act::Dark { low: false }).any(|now| now.out && now.fall == 0.));
        assert!(falls(Act::Lost { low: false }).all(|now| !now.out || now.neck(7.)[2] < 1.5));
    }
}
