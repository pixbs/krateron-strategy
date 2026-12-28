//! Space, where the map lies: the places of all suns and planets, where one stands to see them, and the flight between.

use std::f64::consts::TAU;

use kit::{Picture, Tone};
use rules::{Galaxy, Level, galaxies, planets};

use crate::place::{Laid, Main, Place, Row, places};
use crate::play::hud::Zones;
use crate::scenes::Scene;

/// Seconds a planet takes around its sun.
const ROUND: f64 = 150.;
/// From one rank of galaxies to the next, in pixels of a sun that is near.
const APART: f64 = 900.;
/// The disc of a sun.
const DISC: f64 = 17.;

/// The three distances.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum At {
    Galaxies,
    Sun(usize),
    Planet(usize),
}

/// What lies in the middle, and how large: 1 where a sun is seen with its planets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Camera {
    pub at: [f64; 2],
    pub zoom: f64,
}

/// A way from where one stands now. `over`: to another galaxy, out until all suns are seen, over, and down.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Flight {
    pub from: Camera,
    pub to: At,
    pub ms: f64,
    pub over: bool,
}

impl Flight {
    pub fn long(&self) -> f64 {
        match self.to {
            _ if self.over => 1500.,
            At::Planet(_) => 700.,
            _ => 800.,
        }
    }
}

/// Everything in its place on this screen.
pub(crate) struct Space {
    upright: bool,
    /// Of what the keys and the words leave free.
    middle: [f64; 2],
    /// The radii of the outermost orbit.
    field: [f64; 2],
    /// The radius of a planet that is near.
    grand: f64,
    small: f64,
    suns: Vec<[f64; 2]>,
    all: Camera,
    /// The part of the field and of a turn where each planet stands at the start.
    orbits: Vec<[f64; 2]>,
}

/// The galaxy of a planet of the map.
pub(crate) fn of(planet: usize) -> usize {
    let holds = |galaxy: &Galaxy| galaxy.planets.contains(&planets()[planet].id);
    galaxies().iter().position(holds).expect("every planet of the map has a galaxy")
}

/// The planets of a galaxy, by their place in the list of all.
pub(crate) fn within(galaxy: usize) -> impl Iterator<Item = usize> {
    let ids = &galaxies()[galaxy].planets;
    (0..planets().len()).filter(move |planet| ids.contains(&planets()[*planet].id))
}

/// How many have to be won one after the other before each of them.
fn ranks<T>(all: &[T], opens: impl Fn(&T, &T) -> bool) -> Vec<usize> {
    let mut ranks = vec![0; all.len()];
    for _ in all {
        for (i, one) in all.iter().enumerate() {
            let before = (0..all.len()).filter(|k| *k != i && opens(&all[*k], one));
            ranks[i] = before.map(|k| ranks[k] + 1).max().unwrap_or(0).min(all.len());
        }
    }
    ranks
}

fn mix(a: f64, b: f64, part: f64) -> f64 {
    a + (b - a) * part
}

fn soft(part: f64) -> f64 {
    let part = part.clamp(0., 1.);
    part * part * (3. - 2. * part)
}

impl Space {
    /// `low`: where the words begin that stand below an upright map.
    pub fn new(zones: &Zones, low: i32) -> Self {
        let upright = zones.upright;
        let window = if upright {
            let top = zones.top + 20;
            [0, top, zones.width, low - top]
        } else {
            [0, 8, zones.width - 126, zones.height - 12]
        };
        let [left, top, width, height] = window.map(f64::from);
        // A name of two rows and a score stand below the lowest planet, one row and a score where there is width.
        let (mut wide, mut high) = (width / 2. - 28., height / 2. - if upright { 66. } else { 48. });
        high = high.min(wide * 1.4);
        wide = wide.min(high * 2.);
        let mut new = Self {
            upright,
            middle: [left + width / 2., top + height / 2.],
            field: [wide, high],
            grand: (width * 0.37).min((height - 70.) * 0.44),
            small: if upright && !zones.low() { 10. } else { 8. },
            suns: Vec::new(),
            all: Camera { at: [0.; 2], zoom: 0.1 },
            orbits: planets().iter().map(|_| [0.6, 0.]).collect(),
        };
        new.lay_galaxies([width, height]);
        for galaxy in 0..galaxies().len() {
            new.lay_planets(galaxy);
        }
        new
    }

    /// Those opened later lie farther on, those opened at the same time beside each other.
    fn lay_galaxies(&mut self, [width, height]: [f64; 2]) {
        let ranks = ranks(galaxies(), |a, b| b.after.contains(&a.id));
        let beside = |rank: usize| ranks.iter().filter(|one| **one == rank).count();
        let steps = |count: usize| count.max(2) as f64 - 1.;
        let most = (0..ranks.len()).map(beside).max().unwrap_or(1);
        let count = steps(ranks.iter().max().map_or(1, |last| last + 1));
        let (along, across) = if self.upright {
            ((height - 86.) / count, ((width - 84.) / steps(most)).min(100.))
        } else {
            (((width - 100.) / count).min(130.), ((height - 80.) / steps(most)).min(90.))
        };
        let zoom = along.min(130.) / APART;
        for (galaxy, &rank) in ranks.iter().enumerate() {
            let before = ranks[..galaxy].iter().filter(|one| **one == rank).count() as f64;
            // One alone stands aside, so that the line does not run through its name.
            let aside = match beside(rank) {
                1 if self.upright => 0.6 * [-1., 1.][rank % 2],
                all => before - (all as f64 - 1.) / 2.,
            };
            let (far, aside) = (rank as f64 * APART, aside * across / zoom);
            self.suns.push(if self.upright { [aside, -far] } else { [far, aside] });
        }
        // Their names lie below them.
        let (middle, name) = (count * APART / 2., if self.upright { 19. } else { 14. } / zoom);
        self.all.at = if self.upright { [0., name - middle] } else { [middle, name] };
        self.all.zoom = zoom;
    }

    /// The entrance inside, the final planet outside and across from it, those in any order on one orbit.
    fn lay_planets(&mut self, galaxy: usize) {
        let own: Vec<usize> = within(galaxy).collect();
        let levels: Vec<&Level> = own.iter().map(|planet| &planets()[*planet]).collect();
        let ranks = ranks(&levels, |a, b| b.after.contains(&a.id));
        let last = ranks.iter().max().copied().unwrap_or(0);
        let mut turns = own.clone();
        if let Some(end) = turns.pop() {
            turns.insert(own.len() / 2, end);
        }
        for (planet, rank) in own.iter().zip(ranks).filter(|_| last > 0) {
            let turn = turns.iter().position(|one| one == planet).unwrap_or(0);
            let part = mix(0.52, 1., rank as f64 / last as f64);
            self.orbits[*planet] = [part, 0.06 + turn as f64 / own.len() as f64];
        }
    }

    /// The radii of the orbit of a planet.
    fn orbit(&self, planet: usize) -> [f64; 2] {
        self.field.map(|far| far * self.orbits[planet][0])
    }

    /// Where a planet stands after so many seconds.
    pub fn planet(&self, planet: usize, seconds: f64) -> [f64; 2] {
        let ([wide, high], [x, y]) = (self.orbit(planet), self.suns[of(planet)]);
        let (sin, cos) = ((self.orbits[planet][1] + seconds / ROUND) * TAU).sin_cos();
        [x + wide * cos, y + high * sin]
    }

    /// The radius of a planet beside its sun.
    fn size(&self, planet: usize) -> f64 {
        self.small + planets()[planet].first.n as f64
    }

    /// Where one stands to see it.
    pub fn stand(&self, at: At, seconds: f64) -> Camera {
        match at {
            At::Galaxies => self.all,
            At::Sun(galaxy) => Camera { at: self.suns[galaxy], zoom: 1. },
            At::Planet(planet) => {
                Camera { at: self.planet(planet, seconds), zoom: self.grand / self.size(planet) }
            }
        }
    }

    /// Where one is on the way.
    pub fn flies(&self, flight: &Flight, seconds: f64) -> Camera {
        let (from, to) = (flight.from, self.stand(flight.to, seconds));
        let time = (flight.ms / flight.long()).clamp(0., 1.);
        let way = |k: f64| [0, 1].map(|i| mix(from.at[i], to.at[i], k));
        if flight.over {
            let out = soft(time.min(1. - time) / 0.36);
            let (over, k) = (way(soft((time - 0.3) / 0.4)), out.powi(6));
            let near = if time < 0.5 { from.zoom } else { to.zoom };
            let at = [0, 1].map(|i| mix(over[i], self.all.at[i], k));
            return Camera { at, zoom: near * (self.all.zoom / near).powf(out) };
        }
        let part = soft(time);
        let zoom = from.zoom * (to.zoom / from.zoom).powf(part);
        // What one flies to goes straight to the middle, however fast it grows.
        let whole = 1. / to.zoom - 1. / from.zoom;
        let part = if whole.abs() < 1e-6 { part } else { (1. / zoom - 1. / from.zoom) / whole };
        Camera { at: way(part), zoom }
    }

    /// The pixel where this place is seen.
    pub fn seen(&self, camera: &Camera, [x, y]: [f64; 2]) -> [i32; 2] {
        let pixel = |i: usize, far: f64| (self.middle[i] + (far - camera.at[i]) * camera.zoom).round() as i32;
        [pixel(0, x), pixel(1, y)]
    }

    /// How far a sun of this size reaches with its rings.
    fn glow(&self, zoom: f64) -> f64 {
        DISC.min(self.field[0] * 0.17) * zoom.max(0.24) * 1.5
    }

    /// All but the planets. `sun` tells how each galaxy stands.
    pub fn draw(&self, picture: &mut Picture, camera: &Camera, seconds: f64, sun: impl Fn(usize) -> Sun) {
        draw_stars(picture, camera, seconds);
        let (zoom, all) = (camera.zoom, 0..galaxies().len());
        let at = |galaxy: usize| self.seen(camera, self.suns[galaxy]);
        for (galaxy, one) in galaxies().iter().enumerate().filter(|_| zoom < 0.8) {
            for before in all.clone().filter(|i| one.after.contains(&galaxies()[*i].id)) {
                let (tone, long) = if sun(before).won { (Tone::Glacier, 3) } else { (Tone::Shade, 1) };
                line(picture, at(before), at(galaxy), tone, long);
            }
        }
        for galaxy in all {
            let ([x, y], Sun { open, aside, .. }) = (at(galaxy), sun(galaxy));
            for planet in within(galaxy) {
                let radii = self.orbit(planet).map(|far| far * zoom);
                if zoom < 0.5 {
                    // The lines end before a galaxy.
                    disc(picture, [x, y], radii[0].max(radii[1]) + 4., Tone::Night);
                }
            }
            for radii in within(galaxy).map(|planet| self.orbit(planet).map(|far| far * zoom)) {
                // Smaller is a spot, larger a line that nobody sees as an orbit.
                if (3.0..1600.).contains(&radii[0]) {
                    circle(picture, [x, y], radii, Tone::Shade, !open);
                }
            }
            let (glow, reach) = (self.glow(zoom), picture.width as i32 + picture.height as i32);
            if zoom < 3. && x.abs().max(y.abs()) < 2 * reach {
                draw_sun(picture, [x + aside, y], glow);
            }
        }
    }
}

/// How a galaxy stands.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sun {
    pub open: bool,
    pub won: bool,
    /// So many pixels to the side: it shakes.
    pub aside: i32,
}

/// Night with stars. They lie so far away that they hardly move.
fn draw_stars(picture: &mut Picture, camera: &Camera, seconds: f64) {
    picture.tones.fill(Tone::Night);
    let mut seed = 1_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(seed >> 12) / f64::from(1 << 20)
    };
    for i in 0..150 {
        let (bright, spot) = (i % 7 == 0, [next(), next()]);
        let far = if bright { 0.05 } else { 0.025 };
        let [x, y] = [(0, picture.width), (1, picture.height)].map(|(k, long)| {
            let long = long as f64;
            (spot[k] * long - camera.at[k] * far).rem_euclid(long) as i32
        });
        let blinks = ((seconds * 2.) as usize + i).is_multiple_of(5);
        picture.set(x, y, if bright && !blinks { Tone::Glacier } else { Tone::Shade });
    }
}

/// A disc of snow with two flat rings.
fn draw_sun(picture: &mut Picture, at: [i32; 2], glow: f64) {
    if glow >= 4.5 {
        disc(picture, at, glow, Tone::Shade);
        disc(picture, at, glow * 0.81, Tone::Glacier);
    }
    disc(picture, at, glow / 1.5, Tone::Snow);
}

fn disc(picture: &mut Picture, [x, y]: [i32; 2], radius: f64, tone: Tone) {
    let most = radius * (radius + 0.8);
    let high = (most.sqrt() as i32).min(picture.width as i32 + picture.height as i32);
    for row in -high..=high {
        let half = (most - f64::from(row * row)).max(0.).sqrt() as i32;
        picture.fill(x - half, y + row, 2 * half + 1, 1, tone);
    }
}

fn circle(picture: &mut Picture, [x, y]: [i32; 2], [wide, high]: [f64; 2], tone: Tone, dots: bool) {
    let steps = (wide.max(high) * 6.6).ceil() as i32;
    for i in (0..steps).filter(|i| !dots || i % 9 < 4) {
        let (sin, cos) = (f64::from(i) * TAU / f64::from(steps)).sin_cos();
        picture.set(x + (wide * cos).round() as i32, y + (high * sin).round() as i32, tone);
    }
}

/// `long` pixels of six are there.
fn line(picture: &mut Picture, [x, y]: [i32; 2], to: [i32; 2], tone: Tone, long: i32) {
    let (across, down) = (to[0] - x, to[1] - y);
    let steps = across.abs().max(down.abs());
    for i in (0..=steps).filter(|i| i % 6 < long) {
        picture.set(x + across * i / steps.max(1), y + down * i / steps.max(1), tone);
    }
}

/// Space without its planets, the first galaxy won, the second open, seen from where `camera` says.
fn sky(picture: &mut Picture, zones: &Zones, camera: fn(&Space) -> Camera) {
    let space = Space::new(zones, places(zones, Main::Outside(1), Row::None, "").plate[1]);
    let sun = |galaxy| Sun { open: galaxy < 2, won: galaxy == 0, aside: 0 };
    space.draw(picture, &camera(&space), 0., sun);
}

/// A third of the way from the last planet of the first galaxy to the second one.
fn flies(space: &Space) -> Camera {
    let end = within(0).last().unwrap_or(0);
    let near =
        Flight { from: space.stand(At::Planet(end), 0.), to: At::Sun(of(end)), ms: f64::MAX, over: false };
    let over = Flight { from: space.flies(&near, 0.), to: At::Sun(1), ms: 0., over: true };
    space.flies(&Flight { ms: over.long() * 0.2, ..over }, 0.)
}

pub(crate) const SCENES: &[Scene] = &[
    ("sky-galaxies", || {
        Box::new(Laid(|picture, zones| sky(picture, zones, |space| space.stand(At::Galaxies, 0.))))
    }),
    ("sky-sun", || Box::new(Laid(|picture, zones| sky(picture, zones, |space| space.stand(At::Sun(1), 0.))))),
    ("sky-flight", || Box::new(Laid(|picture, zones| sky(picture, zones, flies))) as Box<dyn Place>),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;

    #[test]
    fn galaxies_stand_apart_and_a_flight_goes_from_one_to_the_other() {
        for (width, height) in [(780, 1688), (640, 1136), (1640, 2360), (1440, 900), (2796, 1290)] {
            let density = if width == 1440 { 1. } else { 2.5 };
            let zones = Zones::new(&Screen { width, height, density, covered: [0.; 4] });
            let space = Space::new(&zones, zones.height - 100);
            let all = space.stand(At::Galaxies, 0.);
            let seen: Vec<_> = space.suns.iter().map(|sun| space.seen(&all, *sun)).collect();
            for (i, [x, y]) in seen.iter().enumerate() {
                assert!(
                    (20..zones.width - 20).contains(x) && (20..zones.height - 20).contains(y),
                    "{x}, {y}"
                );
                let apart = |[a, b]: &[i32; 2]| (a - x).abs() > 50 || (b - y).abs() > 50;
                assert!(seen[..i].iter().all(apart), "{seen:?} at {width} x {height}");
            }
            for (to, over) in [(At::Galaxies, false), (At::Planet(5), false), (At::Sun(4), true)] {
                let from = space.stand(At::Sun(1), 9.);
                let flight = |ms| space.flies(&Flight { from, to, ms, over }, 9.);
                for (ms, camera) in [(0., from), (f64::MAX, space.stand(to, 9.))] {
                    let Camera { at: [x, y], zoom } = flight(ms);
                    let [a, b] = camera.at;
                    assert!((x - a).abs() + (y - b).abs() + (zoom - camera.zoom).abs() < 1e-6, "{to:?}");
                }
            }
        }
    }
}
