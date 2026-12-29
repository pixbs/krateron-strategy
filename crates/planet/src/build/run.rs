//! A squad on its way: where each of its figures is in a picture of the run, and where its feet are. A foot that is down
//! stays where it stands on the ground, whatever the body does. The numbers are those of
//! `art/source/squads/page/figure.js`, in units.

use std::f64::consts::{PI, TAU};

use super::acts::{Breeze, Gait, Stance, own};
use super::mesh::Maker;
use super::moving::Move;
use super::sphere::{Point3, Tile, add, atan2, cross, dot, length, lerp, mul, sub, tile_at, unit};
use super::units::{self, Feet};
use super::world::{Kind, World};
use crate::maths::{cos, sin};

/// How a unit goes over its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goes {
    /// To the end of it.
    Through,
    /// To the border of the last tile. There it strikes, then it runs in.
    Strikes,
    /// It may not: it is so far on its way, from 0 to 1, and comes back.
    Back(f64),
}

impl Goes {
    /// How far on a way of so many tiles a unit is in a picture, 0 to 1.
    pub fn share(self, tiles: usize, picture: u8) -> f64 {
        let times = Times::of(tiles, self == Goes::Strikes);
        let now = f64::from(picture) + 1.;
        let border = 1. - BORDER / (tiles as f64 - 1.);
        match self {
            Goes::Back(share) => share,
            Goes::Through => (now / f64::from(times.runs)).min(1.),
            Goes::Strikes => {
                let enters = now - f64::from(times.runs + times.strikes);
                border * (now / f64::from(times.runs)).min(1.)
                    + (1. - border) * (enters / f64::from(times.enters)).clamp(0., 1.)
            }
        }
    }
}

/// Pictures in which a unit runs, strikes, and runs in.
#[derive(Clone, Copy, Debug)]
pub struct Times {
    runs: u32,
    strikes: u32,
    enters: u32,
}

impl Times {
    /// For a way of so many tiles, the first one with it. The steps get longer on a longer way, not faster.
    pub fn of(tiles: usize, strikes: bool) -> Self {
        let more = tiles.saturating_sub(2).min(3);
        if strikes {
            Self { runs: [3, 4, 5, 5][more], strikes: 4, enters: 3 }
        } else {
            Self { runs: [6, 7, 8, 8][more], strikes: 0, enters: 0 }
        }
    }

    pub fn all(self) -> u32 {
        self.runs + self.strikes + self.enters
    }

    /// The first picture in which the strike is out: now falls whoever is struck.
    pub fn lands(self) -> u32 {
        self.runs + 1
    }
}

/// So much of a step from one tile to the next is left when he strikes.
const BORDER: f64 = 0.58;
/// Pictures for two steps.
const STEPS: f64 = 6.;
/// How far a foot reaches forward, and how much of two steps it is on the ground at most.
const REACH: f64 = 2.44;
const DOWN: f64 = 0.25;
/// How high a foot swings, and how high the body bounds.
const SWING: f64 = 2.3;
/// So much of two steps each figure is after the one before.
const APART: f64 = 0.3;
/// So far he turns in a picture, in radians.
const TURN: f64 = PI / 3.;
/// Where his feet stand, forward and to each side.
const STANDS: [f64; 2] = [0.26, 0.64];
/// In the air one foot is before him and one behind him, drawn up.
const TUCKED: [Point3; 2] = [[2.6, 0., 1.5], [-2.2, 0., 0.9]];
/// How high he leaps over the water.
const LEAP: f64 = 9.;

/// A place on the way: which way is up there, and which way ahead.
#[derive(Clone, Copy, Debug)]
struct Spot {
    at: Point3,
    up: Point3,
    ahead: Point3,
}

impl Spot {
    /// A point in his frame, forward, to his left and up, as one in space.
    fn out(&self, [f, l, up]: Point3) -> Point3 {
        let left = cross(self.up, self.ahead);
        add(self.at, add(add(mul(self.ahead, f), mul(left, l)), mul(self.up, up)))
    }

    fn into(self, p: Point3) -> Point3 {
        let way = sub(p, self.at);
        [dot(way, self.ahead), dot(way, cross(self.up, self.ahead)), dot(way, self.up)]
    }

    fn turned(self, ahead: Point3) -> Self {
        Self { ahead: flat(ahead, self.up), ..self }
    }
}

/// A direction along the ground.
fn flat(way: Point3, up: Point3) -> Point3 {
    unit(sub(way, mul(up, dot(way, up))))
}

/// The way of one figure, from its place on each tile to its place on the next.
struct Way<'a> {
    tiles: &'a [Tile],
    points: Vec<Spot>,
    /// How far it is to each point.
    far: Vec<f64>,
    /// From where to where he is in the air.
    air: Option<[f64; 2]>,
    /// Where he strikes.
    border: f64,
}

impl<'a> Way<'a> {
    fn new(world: &'a World, moves: &[Move], way: &[usize], figure: usize, strikes: bool) -> Self {
        let side = world.sites[way[0]].side;
        let points: Vec<Spot> = way
            .iter()
            .enumerate()
            .map(|(i, id)| {
                let (site, tile) = (&world.sites[*id], &world.tiles[*id]);
                // what is in his way there is gone when he comes
                let falls = moves.iter().any(|step| matches!(step, Move::Fall { at, .. } if at == id));
                let clears = i + 1 == way.len() && (site.kind == Kind::Spires || site.side != side || falls);
                let feet = if clears { units::open(site.size) } else { units::squad(world, *id) }[figure];
                Spot { at: tile.ground.at(feet.at), up: tile.ground.up, ahead: feet.ahead(&tile.ground) }
            })
            .collect();
        let mut far = vec![0.];
        for ends in points.windows(2) {
            far.push(far[far.len() - 1] + length(sub(ends[1].at, ends[0].at)));
        }
        let last = way.len() - 1;
        let flies = last > 0 && !world.tiles[way[last - 1]].beside.contains(&way[last]);
        let before = far[last.saturating_sub(1)];
        // A little before its border there is room for a spear. Over the water he comes from two tiles away.
        let border = far[last] - (far[last] - before) * if flies { BORDER / 2. } else { BORDER };
        let air = flies.then_some([before, if strikes { border } else { far[last] }]);
        Self { tiles: &world.tiles, points, far, air, border }
    }

    fn long(&self) -> f64 {
        self.far[self.far.len() - 1]
    }

    /// How far through the air he is, from 0 to 1.
    fn flown(&self, far: f64) -> Option<f64> {
        let [from, to] = self.air?;
        (far > from && far < to).then(|| (far - from) / (to - from))
    }

    fn at(&self, far: f64) -> Spot {
        let i = self.far[1..].iter().take_while(|end| **end < far).count().min(self.points.len() - 2);
        let [a, b] = [i, i + 1].map(|i| self.points[i]);
        let part = ((far - self.far[i]) / (self.far[i + 1] - self.far[i]).max(1e-9)).clamp(0., 1.);
        let up = unit(lerp(a.up, b.up, part));
        let middle = unit(lerp(a.at, b.at, part));
        let ground = tile_at(self.tiles, middle, None).ground;
        let [x, y] = ground.flatten(middle);
        // what he stands on, such as a field, and the leap
        let high = |spot: Spot| dot(spot.at, spot.up) - ground.radius;
        let leap = self.flown(far).map_or(0., |t| 4. * LEAP * t * (1. - t));
        let at = add(ground.at([x, y, 0.]), mul(up, high(a) * (1. - part) + high(b) * part + leap));
        Spot { at, up, ahead: flat(sub(b.at, a.at), up) }
    }
}

/// A part of a way that he runs without a stop.
struct Leg<'a> {
    way: &'a Way<'a>,
    from: f64,
    to: f64,
    /// How often he takes two steps.
    gaits: f64,
    figure: usize,
}

impl Leg<'_> {
    fn far(&self, gait: f64) -> f64 {
        self.from + (self.to - self.from) * (gait / self.gaits).clamp(0., 1.)
    }

    fn down(&self) -> f64 {
        (2. * REACH * self.gaits / (self.to - self.from).max(1e-9)).min(DOWN)
    }

    /// Where a foot stands that came down so late, as he sees it from a spot.
    fn stands(&self, since: f64, side: f64, seen: Spot) -> Point3 {
        let place = [STANDS[0], STANDS[1] * side, 0.];
        let on = self.way.at(self.far(since + self.down() / 2.));
        sub(seen.into(on.out(place)), place)
    }

    /// The two feet, from where they are when he stands. `seen`: how he is turned now.
    fn feet(&self, gait: f64, seen: Spot) -> [Point3; 2] {
        [1., -1.].map(|side| {
            let part = (gait + self.gait(0.) + if side < 0. { 0.5 } else { 0. }).rem_euclid(1.);
            let (since, down) = (gait - part, self.down());
            if part < down {
                return self.stands(since, side, seen);
            }
            let u = (part - down) / (1. - down);
            let then = |gait: f64| self.way.at(self.far(gait));
            let left = self.stands(since, side, then(since + down));
            let next = self.stands(since + 1., side, then(since + 1.));
            let [f, l, up] = lerp(left, next, smooth(0.1, 1., u));
            [f, l, up + sin(u.powf(0.8) * PI) * SWING * (length(sub(next, left)) / REACH).min(1.)]
        })
    }

    /// Where he is in his two steps.
    fn gait(&self, gait: f64) -> f64 {
        gait + APART * self.figure as f64
    }

    /// Low while a foot is on the ground, high while none is.
    fn bound(&self, gait: f64) -> f64 {
        0.5 - 0.5 * cos(2. * TAU * (self.gait(gait) - 0.5 * self.down()))
    }
}

fn smooth(from: f64, to: f64, v: f64) -> f64 {
    let t = ((v - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Back, out and home again, −1 to 1, so many pictures after he began.
fn thrust(pictures: f64) -> f64 {
    smooth(1., 1.6, pictures) * (1. - smooth(2.8, 4.4, pictures))
        - 0.55 * smooth(0., 0.8, pictures) * (1. - smooth(1., 1.5, pictures))
}

/// One figure in one picture.
fn figure(way: &Way, figure: usize, goes: Goes, picture: u8) -> (Spot, Stance) {
    let times = Times::of(way.points.len(), goes == Goes::Strikes);
    let [runs, strikes, enters] = [times.runs, times.strikes, times.enters].map(f64::from);
    let place = |now: f64| match goes {
        Goes::Back(share) => way.long() * share,
        Goes::Through => way.long() * (now / runs).min(1.),
        Goes::Strikes if now < runs + strikes => way.border * (now / runs).min(1.),
        Goes::Strikes => way.border + (way.long() - way.border) * ((now - runs - strikes) / enters).min(1.),
    };
    let now = f64::from(picture) + 1.;
    // He turns while he goes, picture by picture.
    let mut spot = way.points[0];
    for i in 1..=u32::from(picture) + 1 {
        let next = way.at(place(f64::from(i)));
        spot = next.turned(toward(flat(spot.ahead, next.up), next));
    }
    let leg = |from: f64, to: f64, pictures: f64| Leg { way, from, to, gaits: pictures / STEPS, figure };
    let struck = now - runs;
    let (leg, gait) = match goes {
        Goes::Back(share) => {
            return (spot, Stance::on_way(Gait { run: (share * 4.).min(1.), ..Gait::default() }));
        }
        Goes::Through => (leg(0., way.long(), runs), now / STEPS),
        Goes::Strikes if struck <= 0. => (leg(0., way.border, runs), now / STEPS),
        Goes::Strikes if struck <= strikes => {
            let hit = thrust(struck - 0.35 * figure as f64);
            return (spot, Stance::on_way(Gait { hit, ..Gait::default() }));
        }
        Goes::Strikes => (leg(way.border, way.long(), enters), (struck - strikes) / STEPS),
    };
    let flown = way.flown(place(now));
    let gait = Gait {
        run: 1.,
        part: leg.gait(gait),
        bound: if flown.is_some() { 0. } else { leg.bound(gait) },
        steps: if flown.is_some() { TUCKED } else { leg.feet(gait, spot) },
        flies: flown.map_or(0., |t| 2. * t - 1.),
        ..Gait::default()
    };
    (spot, Stance::on_way(gait))
}

/// As far as he turns in one picture from one direction to that of a spot.
fn toward(from: Point3, to: Spot) -> Point3 {
    let left = cross(to.up, from);
    let angle = atan2(dot(to.ahead, left), dot(to.ahead, from)).clamp(-TURN, TURN);
    add(mul(from, cos(angle)), mul(left, sin(angle)))
}

/// The three on their way in one picture. `wind`: the seconds, if cloth moves.
pub(super) fn squad(world: &World, maker: &mut Maker, moves: &[Move], step: &Move, wind: Option<f32>) {
    let Move::Walk { way, rank, picture, goes } = step else { return };
    let (rank, picture, goes) = (*rank, *picture, *goes);
    let (side, race) = (world.sites[way[0]].side, world.sites[way[0]].race);
    for k in 0..3 {
        let (spot, mut stance) =
            figure(&Way::new(world, moves, way, k, goes == Goes::Strikes), k, goes, picture);
        // that of the tile where they will stand
        stance.breeze =
            wind.map_or_else(Breeze::default, |time| Breeze::at(time.into(), own(way[way.len() - 1]), k));
        // the nearest one of his side gives him its colour
        let own = way.iter().map(|id| &world.tiles[*id]).filter(|tile| world.sites[tile.id].side == side);
        let near = |tile: &&Tile| dot(tile.ground.up, spot.at);
        let Some(tile) = own.max_by(|a, b| near(a).total_cmp(&near(b))) else { continue };
        maker.on(tile);
        let (feet, ground) = Feet::on(spot.at, spot.up, spot.ahead, world.radius);
        maker.from(ground);
        units::figure(maker, (feet, &ground), (race, rank), &stance, k == 0);
    }
}

/// How far each of the three is turned away from its place, to its left, when the unit has come.
pub(super) fn came(world: &World, moves: &[Move], way: &[usize], goes: Goes) -> [f64; 3] {
    let strikes = goes == Goes::Strikes;
    [0, 1, 2].map(|k| {
        let way = Way::new(world, moves, way, k, strikes);
        let last = Times::of(way.points.len(), strikes).all() as u8 - 1;
        let spot = figure(&way, k, goes, last).0;
        let stands = way.points[way.points.len() - 1].ahead;
        let left = cross(spot.up, stands);
        atan2(dot(spot.ahead, left), dot(spot.ahead, stands))
    })
}

#[cfg(test)]
mod tests {
    use super::super::acts::Acts;
    use super::super::world::{Pose, Races, Stand, Unit};
    use super::*;

    const SIDE: u8 = 1;

    /// A planet of the land of one side, and a tile of it.
    fn world() -> (World, usize) {
        let stands = vec![Stand { kind: Kind::Empty, side: SIDE, unit: None }; 162];
        (World::of(4, &stands, Races::default()), 60)
    }

    #[test]
    fn a_foot_that_is_down_stays_where_it_stands() {
        let (world, at) = world();
        let mut down = 0;
        for (to, k) in world.tiles[at].beside.iter().flat_map(|to| [(*to, 0), (*to, 1), (*to, 2)]) {
            let way = Way::new(&world, &[], &[at, to], k, false);
            let feet = |i: u8| {
                let (spot, stance) = figure(&way, k, Goes::Through, i);
                [0, 1].map(|side| {
                    let place = [STANDS[0], [1., -1.][side] * STANDS[1], 0.];
                    let part = (stance.gait.part + 0.5 * side as f64).rem_euclid(1.);
                    (part < 0.24, spot.out(add(stance.gait.steps[side], place)))
                })
            };
            for i in 1..Times::of(2, false).all() as u8 {
                for (before, now) in feet(i - 1).into_iter().zip(feet(i)).filter(|(a, b)| a.0 && b.0) {
                    down += 1;
                    assert!(length(sub(now.1, before.1)) < 0.01, "to {to}: {k} in picture {i}");
                }
            }
        }
        assert!(down > 0);
    }

    #[test]
    fn who_has_come_turns_back_and_kneels() {
        let (mut world, at) = world();
        let mut acts = Acts::default();
        world.sites[at].unit = Some(Unit { rank: 2, pose: Pose::Done });
        let away = came(&world, &[], &[world.tiles[at].beside[0], at], Goes::Through);
        acts.come(at, away);
        let mut stands = |i: u8| acts.stances(&world, Some(2. + f32::from(i) / 12.), true)[0].2;
        let first = stands(0);
        assert!(first.iter().all(|stance| stance.gait.run > 0. && stance.state() == crate::State::Ready));
        assert!(first.iter().zip(away).all(|(stance, away)| stance.faces.abs() < away.abs().max(1e-9)));
        let last = stands(14);
        assert!(last.iter().all(|stance| stance.faces == 0. && stance.state() == crate::State::Done));
    }
}
