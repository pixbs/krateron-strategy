//! Space, where the map lies: the places of all suns and planets, where one stands to see them, and the flight between.

use std::f64::consts::TAU;

use kit::{Picture, Tone};
use rules::{EACH, Galaxy, Level, galaxies, planets};

use crate::play::hud::Zones;

/// Seconds a planet takes around its sun.
const ROUND: f64 = 150.;
/// From one rank of galaxies to the next, in pixels of a sun that is near.
const APART: f64 = 900.;
/// How far a planet and its ring reach over their orbit.
const REACH: f64 = 22.;
/// So many planets are seen around the sun of free play.
const BELT: usize = 26;
/// The planet of free play is one of these spots up to this radius.
pub(crate) const SMALL: f64 = 10.;
/// Where the suns of a galaxy of the sketch stand, from the first to the last, upright: right and down from its middle,
/// both up to 1. Lying all of it lies on its side.
type Form = [[f64; 2]; EACH];
/// Lost things: a ring around nothing. Swapped houses: two arms, each the other one turned round. Far out: a way that
/// winds from side to side.
const FORMS: [Form; 3] = [
    [[0., 1.], [-0.95, 0.42], [0.95, 0.42], [-0.95, -0.42], [0.95, -0.42], [0., -1.]],
    [[-0.9, 0.72], [0.45, 1.], [0.75, 0.16], [-0.75, -0.2], [-0.45, -1.], [0.9, -0.76]],
    [[-0.7, 1.], [0.8, 0.72], [-0.05, 0.14], [-0.95, -0.36], [0.95, -0.42], [0., -1.]],
];
/// The lines that make the form, by the places of the suns.
const LINES: [&[[usize; 2]]; 3] = [
    &[[0, 1], [0, 2], [1, 3], [2, 4], [3, 5], [4, 5]],
    &[[0, 1], [1, 2], [2, 3], [3, 4], [4, 5]],
    &[[0, 1], [1, 2], [2, 3], [3, 4], [4, 5]],
];
/// In the same way the suns of free play and of the weekly planet: they stand in every galaxy.
const OWN: [[[f64; 2]; 2]; 3] =
    [[[0., 0.36], [0., -0.3]], [[-0.1, 0.46], [0.1, -0.52]], [[-0.9, 0.34], [0.95, 0.14]]];
/// The first galaxy of the open sky, behind those made by hand.
pub(crate) const SKY: usize = 4;

/// So many galaxies there are, those nobody can see yet too.
pub(crate) fn count() -> usize {
    galaxies().len() / EACH
}

/// The form of a galaxy behind the first one, and whether it is mirrored: so six of the open sky differ.
fn form(one: usize) -> (usize, f64) {
    ((one - 1) % 3, if one > 3 && one / 3 % 2 == 1 { -1. } else { 1. })
}

/// The galaxy a solar system belongs to.
pub(crate) fn cluster(system: usize) -> usize {
    system / EACH
}

/// What burns in the middle of a galaxy.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Star {
    Sun,
    /// Two suns that circle each other.
    Two,
    /// A black hole.
    Hole,
}

/// The star of a galaxy, and its radius where there is room for it.
fn star(galaxy: usize) -> (Star, f64) {
    match galaxies()[galaxy].id.as_str() {
        "tuff" => (Star::Sun, 15.),
        "obsidian" => (Star::Hole, 16.),
        "galena" => (Star::Two, 10.),
        "flint" => (Star::Hole, 15.),
        "granite" | "marble" => (Star::Sun, 21.),
        "jet" | "chalk" => (Star::Sun, 12.),
        "slate" | "pumice" | "opal" | "jasper" | "coral" | "garnet" => (Star::Two, 10.),
        "mica" | "onyx" | "quartz" | "agate" => (Star::Hole, 15.),
        "krateron" => (Star::Sun, 23.),
        id if id.starts_with("sky-") => {
            [(Star::Sun, 17.), (Star::Two, 10.), (Star::Sun, 12.), (Star::Hole, 15.), (Star::Sun, 21.)]
                [galaxy * 7 % 5]
        }
        _ => (Star::Sun, 17.),
    }
}

impl Star {
    /// So many times its radius it reaches, with rings and all.
    fn reach(self) -> f64 {
        match self {
            Star::Sun => 1.5,
            Star::Two => 3.2,
            Star::Hole => 2.62,
        }
    }
}

/// The three distances.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum At {
    /// One galaxy: its solar systems.
    Galaxy(usize),
    Sun(usize),
    Planet(usize),
    /// The planet of free play. There its own screen begins.
    Free,
    /// The weekly planet.
    Week,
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
            At::Galaxy(_) if self.from.zoom < 0.5 => 450.,
            At::Planet(_) | At::Free | At::Week => 700.,
            _ => 800.,
        }
    }
}

/// Everything in its place on this screen.
pub(crate) struct Space {
    upright: bool,
    /// A name that is wider stands in two rows.
    pub name: i32,
    /// What the keys and the words leave free: left, top, width, height.
    pub window: [i32; 4],
    middle: [f64; 2],
    /// The radii of the outermost orbit.
    field: [f64; 2],
    /// The middle and the radius of a planet that is near.
    pub stands: [i32; 2],
    pub grand: f64,
    small: f64,
    suns: Vec<[f64; 2]>,
    /// The suns that are no galaxies: free play, and the one of the weekly planet.
    pub frees: Vec<[f64; 2]>,
    pub weeks: Vec<[f64; 2]>,
    /// The galaxy one is in: free play and the weekly planet are near there.
    pub here: usize,
    /// Where the planet of free play stands on its own screen, and its radius there.
    pub lands: ([i32; 2], f64),
    /// From where each galaxy is seen.
    outs: Vec<Camera>,
    /// From one galaxy to the next, in pixels where one is seen: a whole screen.
    page: f64,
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
    /// `ends`: how far a lying map goes to the right, and where the words begin that stand below an upright one.
    pub fn new(zones: &Zones, [right, low]: [i32; 2], stands: [i32; 2], grand: f64) -> Self {
        let upright = zones.upright;
        let narrow = upright && !zones.low();
        let window = if upright {
            let top = zones.top + 20;
            [0, top, zones.width, low - top]
        } else {
            [0, 8, right, zones.height - 12]
        };
        let [left, top, width, height] = window.map(f64::from);
        // A name of two rows and a score stand below the lowest planet, one row and a score where there is width.
        let (mut wide, mut high) = (
            width / 2. - 28.,
            height / 2.
                - if narrow {
                    66.
                } else if upright {
                    63.
                } else {
                    48.
                },
        );
        high = high.min(wide * 1.4);
        wide = wide.min(high * 3.);
        let mut new = Self {
            upright,
            name: if narrow {
                60
            } else if upright {
                90
            } else {
                i32::MAX
            },
            window,
            middle: [left + width / 2., top + height / 2.],
            field: [wide, high],
            stands,
            grand,
            small: if narrow { 10. } else { 8. },
            suns: Vec::new(),
            frees: Vec::new(),
            weeks: Vec::new(),
            here: 0,
            lands: (stands, grand),
            outs: Vec::new(),
            page: f64::from(if upright { zones.height } else { zones.width }),
            orbits: planets().iter().map(|_| [0.6, 0.]).collect(),
        };
        new.lay_galaxies([width, height]);
        new.lay_more([width, height]);
        for galaxy in 0..galaxies().len() {
            new.lay_planets(galaxy);
        }
        new
    }

    /// The same between these two rows, as large as it was or smaller.
    pub fn above(mut self, top: i32, low: i32) -> Self {
        // A planet reaches beyond its orbit, a final one with a ring.
        let (top, low) = (f64::from(top) + REACH, f64::from(low) - REACH);
        self.field[1] = self.field[1].min((low - top) / 2.).max(1.);
        self.field[0] = self.field[0].min(self.field[1] * 3.);
        self.middle[1] = self.middle[1].min(low - self.field[1]);
        self
    }

    /// Those opened later lie farther on, those opened at the same time beside each other.
    fn lay_galaxies(&mut self, [width, height]: [f64; 2]) {
        let ranks = ranks(&galaxies()[..EACH], |a, b| b.after.contains(&a.id));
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
                1 if self.upright => (if self.name < 90 { 0.6 } else { 0.5 }) * [-1., 1.][rank % 2],
                all => before - (all as f64 - 1.) / 2.,
            };
            let (far, aside) = (rank as f64 * APART, aside * across / zoom);
            self.suns.push(if self.upright { [aside, -far] } else { [far, aside] });
        }
        // Free places of the same grid.
        let sun = |id: &str| {
            let galaxy = galaxies().iter().position(|one| one.id == id);
            self.suns[galaxy.expect("the map has this galaxy")]
        };
        let ([tuff, obsidian, galena], [flint, granite]) =
            (["tuff", "obsidian", "galena"].map(sun), ["flint", "granite"].map(sun));
        let (free, week) = match () {
            () if !self.upright => ([obsidian[0], flint[1]], [granite[0], flint[1]]),
            () if self.name < 90 => ([tuff[0], obsidian[1]], [obsidian[0], tuff[1]]),
            () => ([galena[0], tuff[1]], [flint[0], tuff[1]]),
        };
        (self.frees, self.weeks) = (vec![free], vec![week]);
        // Their names lie below them.
        let (middle, name) = (count * APART / 2., if self.upright { 19. } else { 14. } / zoom);
        let at = if self.upright { [0., name - middle] } else { [middle, name] };
        self.outs.push(Camera { at, zoom });
    }

    /// The other galaxies, as large as the first one, each one screen behind the one before: upwards, lying to the
    /// right.
    fn lay_more(&mut self, [width, height]: [f64; 2]) {
        let zoom = self.outs[0].zoom;
        let first = self.outs[0].at;
        let name = (if self.upright { 19. } else { 14. }) / zoom;
        // Half of a galaxy, in pixels.
        let half = if self.upright {
            [((width - 84.) / 2.).min(100.), (height - 86.) / 2.]
        } else {
            [((width - 100.) / 2.).min(195.), ((height - 80.) / 2.).min(92.)]
        };
        for one in 1..count() {
            let far = one as f64 * self.page / zoom;
            let at = if self.upright { [first[0], first[1] - far] } else { [first[0] + far, first[1]] };
            let (form, side) = form(one);
            let spot = |[x, y]: [f64; 2]| {
                let x = x * side;
                let [x, y] = if self.upright { [x, y] } else { [-y, x] };
                [at[0] + x * half[0] / zoom, at[1] - name + y * half[1] / zoom]
            };
            self.suns.extend(FORMS[form].map(spot));
            let own = match form {
                // In a low window they have no room below each other.
                0 if self.upright && self.name > 60 => [[-0.38, 0.], [0.38, 0.]],
                _ => OWN[form],
            };
            let [free, week] = own.map(spot);
            self.frees.push(free);
            self.weeks.push(week);
            self.outs.push(Camera { at, zoom });
        }
    }

    /// Whether something of a galaxy can be seen from there.
    pub fn sees(&self, camera: &Camera, one: usize) -> bool {
        let (k, zoom) = (usize::from(self.upright), self.outs[0].zoom);
        let far = (self.outs[one].at[k] - camera.at[k]).abs();
        far < self.page / 2. * (1. / zoom + 1. / camera.zoom)
    }

    /// The same camera, moved by so many pixels along the way from galaxy to galaxy.
    pub fn pulled(&self, camera: Camera, by: f64) -> Camera {
        let mut at = camera.at;
        at[usize::from(self.upright)] -= by / camera.zoom;
        Camera { at, ..camera }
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
            let inner = if star(galaxy).0 == Star::Hole { 0.62 } else { 0.52 };
            let part = mix(inner, 1., rank as f64 / last as f64);
            self.orbits[*planet] = [part, 0.06 + turn as f64 / own.len() as f64];
        }
    }

    /// The radii of the orbit of a planet.
    pub fn orbit(&self, planet: usize) -> [f64; 2] {
        self.field.map(|far| far * self.orbits[planet][0])
    }

    /// Where a planet stands after so many seconds.
    pub fn planet(&self, planet: usize, seconds: f64) -> [f64; 2] {
        let ([wide, high], [x, y]) = (self.orbit(planet), self.suns[of(planet)]);
        let (sin, cos) = ((self.orbits[planet][1] + seconds / ROUND) * TAU).sin_cos();
        [x + wide * cos, y + high * sin]
    }

    pub fn sun(&self, galaxy: usize) -> [f64; 2] {
        self.suns[galaxy]
    }

    /// Where one of the countless planets around the sun of free play stands. The first one is the planet of its screen.
    pub fn belt(&self, i: usize, seconds: f64) -> [f64; 2] {
        let free = self.frees[self.here];
        let (far, turn) = ([1., 0.84, 1.12, 0.94][i % 4], i as f64 / BELT as f64 + seconds / ROUND);
        let (sin, cos) = (turn * TAU).sin_cos();
        [free[0] + self.field[0] * far * cos, free[1] + self.field[1] * far * sin]
    }

    /// The radius of a planet beside its sun.
    pub fn size(&self, planet: usize) -> f64 {
        self.small + planets()[planet].first.n as f64
    }

    /// The same of a planet that is not on the map: of free play, of the week.
    pub fn size_free(&self) -> f64 {
        self.small + 5.
    }

    /// Where the weekly planet stands, alone around its sun.
    pub fn weekly(&self, seconds: f64) -> [f64; 2] {
        let (sin, cos) = ((0.88 + seconds / ROUND) * TAU).sin_cos();
        let week = self.weeks[self.here];
        [week[0] + self.field[0] * cos, week[1] + self.field[1] * sin]
    }

    /// Where one stands to see it.
    pub fn stand(&self, at: At, seconds: f64) -> Camera {
        let near = |at: [f64; 2], size: f64, (stands, grand): ([i32; 2], f64)| {
            let zoom = grand / size;
            let aside = |i: usize| (f64::from(stands[i]) - self.middle[i]) / zoom;
            Camera { at: [at[0] - aside(0), at[1] - aside(1)], zoom }
        };
        match at {
            At::Galaxy(cluster) => self.outs[cluster],
            At::Sun(galaxy) => Camera { at: self.suns[galaxy], zoom: 1. },
            At::Planet(planet) => {
                near(self.planet(planet, seconds), self.size(planet), (self.stands, self.grand))
            }
            At::Free => near(self.belt(0, seconds), self.size_free(), self.lands),
            At::Week => near(self.weekly(seconds), self.size_free(), (self.stands, self.grand)),
        }
    }

    /// Where one is on the way.
    pub fn flies(&self, flight: &Flight, seconds: f64) -> Camera {
        let (from, to) = (flight.from, self.stand(flight.to, seconds));
        let time = (flight.ms / flight.long()).clamp(0., 1.);
        let way = |k: f64| [0, 1].map(|i| mix(from.at[i], to.at[i], k));
        if flight.over {
            let all = self.over(flight);
            let out = soft(time.min(1. - time) / 0.36);
            let (over, k) = (way(soft((time - 0.3) / 0.4)), out.powi(6));
            let near = if time < 0.5 { from.zoom } else { to.zoom };
            let at = [0, 1].map(|i| mix(over[i], all.at[i], k));
            return Camera { at, zoom: near * (all.zoom / near).powf(out) };
        }
        // From galaxy to galaxy it goes on from the finger.
        let is_page = (from.zoom / to.zoom - 1.).abs() < 1e-6;
        let part = if is_page { 1. - (1. - time).powi(3) } else { soft(time) };
        let zoom = from.zoom * (to.zoom / from.zoom).powf(part);
        // What one flies to goes straight to the middle, however fast it grows.
        let whole = 1. / to.zoom - 1. / from.zoom;
        let part = if whole.abs() < 1e-6 { part } else { (1. / zoom - 1. / from.zoom) / whole };
        Camera { at: way(part), zoom }
    }

    /// How far out a flight to another sun goes: until its galaxy is seen, or both.
    fn over(&self, flight: &Flight) -> Camera {
        let far = |sun: &[f64; 2]| (sun[0] - flight.from.at[0]).hypot(sun[1] - flight.from.at[1]);
        let from = (0..self.suns.len()).min_by(|a, b| far(&self.suns[*a]).total_cmp(&far(&self.suns[*b])));
        let to = match flight.to {
            At::Sun(to) => cluster(to),
            At::Galaxy(to) => to,
            _ => self.here,
        };
        let (from, to) = (self.outs[from.map_or(to, cluster)], self.outs[to]);
        if from == to {
            return from;
        }
        Camera { at: [0, 1].map(|i| mix(from.at[i], to.at[i], 0.5)), zoom: from.zoom * 0.48 }
    }

    /// The galaxy that is open: nearer than the middle of the flight from all of them to a sun, and no other sun is nearer.
    pub fn opened(&self, camera: &Camera) -> Option<usize> {
        let far = |[x, y]: &[f64; 2]| (x - camera.at[0]).hypot(y - camera.at[1]);
        let suns = self.suns.iter().chain(&self.frees).chain(&self.weeks).map(far).enumerate();
        let (sun, _) = suns.min_by(|a, b| a.1.total_cmp(&b.1))?;
        (camera.zoom > self.outs[0].zoom.sqrt() && sun < self.suns.len()).then_some(sun)
    }

    pub fn is_upright(&self) -> bool {
        self.upright
    }

    /// The pixel where this place is seen.
    pub fn seen(&self, camera: &Camera, [x, y]: [f64; 2]) -> [i32; 2] {
        let pixel = |i: usize, far: f64| (self.middle[i] + (far - camera.at[i]) * camera.zoom).round() as i32;
        [pixel(0, x), pixel(1, y)]
    }

    /// The radius of a star, seen from so far. No orbit lies in its rings.
    fn radius(&self, galaxy: usize, zoom: f64) -> f64 {
        let (star, most) = star(galaxy);
        let orbits = within(galaxy).flat_map(|planet| self.orbit(planet));
        let inner = orbits.fold(f64::MAX, f64::min) - 2.;
        // From far away it stays large enough to be told from the others.
        let small = (zoom / self.outs[0].zoom).min(1.);
        (most.min(inner / star.reach()) * zoom).max(most * 0.24 * small)
    }

    /// How far the star of a galaxy reaches with its rings.
    pub fn glow(&self, galaxy: usize, zoom: f64) -> f64 {
        self.radius(galaxy, zoom) * star(galaxy).0.reach() + 1.
    }

    /// All but the planets. `sun` tells how each galaxy stands, the last two how free play and the weekly planet do.
    pub fn draw(
        &self,
        picture: &mut Picture,
        camera: &Camera,
        seconds: f64,
        sun: impl Fn(usize) -> Sun,
        [free, week]: [Sun; 2],
    ) {
        draw_stars(picture, camera, seconds);
        let zoom = camera.zoom;
        let at = |galaxy: usize| self.seen(camera, self.suns[galaxy]);
        // What comes after a galaxy that is not complete is not there.
        let there: Vec<usize> =
            (0..count()).filter(|one| sun(one * EACH).open && self.sees(camera, *one)).collect();
        let is_there = |galaxy: &usize| there.contains(&cluster(*galaxy));
        for one in there.iter().filter(|one| **one >= SKY && zoom < 0.5) {
            self.draw_sky(picture, camera, seconds, *one);
        }
        let is_end = |one: &usize| there.contains(one) || there.contains(&(one - 1));
        for one in (1..count()).filter(|one| zoom < 0.8 && sun(one * EACH).open && is_end(one)) {
            self.draw_way(picture, camera, one);
        }
        for system in (1..galaxies().len()).filter(|i| zoom < 0.8 && is_there(i)) {
            let first = cluster(system) * EACH;
            if system == first {
                continue;
            }
            let before: Vec<usize> = match cluster(system) {
                0 => (0..EACH).filter(|i| galaxies()[system].after.contains(&galaxies()[*i].id)).collect(),
                one => {
                    let lines = LINES[form(one).0].iter().filter(|[_, to]| first + to == system);
                    lines.map(|[from, _]| first + from).collect()
                }
            };
            for before in before {
                let (tone, long) = if sun(before).won { (Tone::Glacier, 3) } else { (Tone::Shade, 1) };
                line(picture, at(before), at(system), tone, long, |spot| self.is_covered(camera, spot));
            }
        }
        for galaxy in (0..galaxies().len()).filter(is_there) {
            if self.is_covered(camera, at(galaxy)) {
                continue;
            }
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
            let reach = picture.width as i32 + picture.height as i32;
            if zoom < 3. && x.abs().max(y.abs()) < 2 * reach {
                let radius = self.radius(galaxy, zoom);
                draw_star(picture, star(galaxy).0, [x + aside, y], radius, seconds);
            }
        }
        for one in there {
            if !self.is_covered(camera, self.seen(camera, self.frees[one])) {
                self.draw_free(picture, camera, seconds, free, one);
            }
            if !self.is_covered(camera, self.seen(camera, self.weeks[one])) {
                self.draw_week(picture, camera, seconds, week, one);
            }
        }
    }

    /// Whether the plate and the keys stand there: what is pulled along goes out of sight behind them.
    pub fn is_covered(&self, camera: &Camera, spot: [i32; 2]) -> bool {
        let k = usize::from(self.upright);
        let is_page = (camera.zoom / self.outs[0].zoom - 1.).abs() < 1e-6;
        is_page && spot[k] >= self.window[k] + self.window[k + 2]
    }

    /// A spot on the way from the last sun of the galaxy before to the first one of this one, 0 to 1. It is one smooth
    /// curve that leaves and arrives in the direction in which the galaxies lie.
    fn way(&self, camera: &Camera, one: usize, part: f64) -> [f64; 2] {
        let k = usize::from(self.upright);
        let [from, to] = [one * EACH - 1, one * EACH]
            .map(|sun| [0, 1].map(|i| self.middle[i] + (self.suns[sun][i] - camera.at[i]) * camera.zoom));
        let half = mix(from[k], to[k], 0.5);
        let (mut a, mut b) = (from, to);
        (a[k], b[k]) = (half, half);
        let rest = 1. - part;
        [0, 1].map(|i| {
            rest.powi(3) * from[i] + 3. * rest * part * (rest * a[i] + part * b[i]) + part.powi(3) * to[i]
        })
    }

    fn draw_way(&self, picture: &mut Picture, camera: &Camera, one: usize) {
        const STEPS: i32 = 900;
        let (mut last, mut far) = (self.way(camera, one, 0.), 0.);
        for i in 1..=STEPS {
            let spot = self.way(camera, one, f64::from(i) / f64::from(STEPS));
            far += (spot[0] - last[0]).hypot(spot[1] - last[1]);
            last = spot;
            let [x, y] = spot.map(|far| far.round() as i32);
            if far % 6. < 3. && !self.is_covered(camera, [x, y]) {
                picture.set(x, y, Tone::Glacier);
            }
        }
    }

    /// Where the way to this galaxy from the one before is so many pixels down, lying to the right, while one is at
    /// `here`.
    pub fn way_at(&self, here: usize, one: usize, along: i32) -> [i32; 2] {
        let k = usize::from(self.upright);
        let spot = |part: f64| self.way(&self.outs[here], one, part);
        let grows = spot(1.)[k] > spot(0.)[k];
        let (mut low, mut high) = (0., 1.);
        for _ in 0..16 {
            let middle = mix(low, high, 0.5);
            if (spot(middle)[k] < along.into()) == grows { low = middle } else { high = middle }
        }
        spot(low).map(|far| far.round() as i32)
    }

    /// Stars without a form: nobody has made a map of them, and they have no end.
    fn draw_sky(&self, picture: &mut Picture, camera: &Camera, seconds: f64, one: usize) {
        let [x, y] = self.seen(camera, self.outs[one].at);
        let size = [f64::from(picture.width as u32), f64::from(picture.height as u32)];
        let mut next = random(77 + one as u32);
        for i in 0..90 {
            let spot = [x + ((next() - 0.5) * size[0]) as i32, y + ((next() - 0.5) * size[1]) as i32];
            let blinks = ((seconds * 2.) as usize + i).is_multiple_of(7);
            match i % 6 {
                0 if !blinks => draw_spark(picture, spot, Tone::Glacier, i % 24 == 0),
                1..=3 => picture.set(spot[0], spot[1], Tone::Glacier),
                _ => picture.set(spot[0], spot[1], Tone::Shade),
            }
        }
    }

    /// One orbit with one planet.
    fn draw_week(
        &self,
        picture: &mut Picture,
        camera: &Camera,
        seconds: f64,
        Sun { open, calls, aside, .. }: Sun,
        one: usize,
    ) {
        let week = self.weeks[one];
        let (zoom, [x, y]) = (camera.zoom, self.seen(camera, week));
        // From far away it stays clear of its sun.
        let radii = [0, 1].map(|k| (self.field[k] * zoom).max([8., 4.][k]));
        if zoom < 0.5 {
            disc(picture, [x, y], radii[0].max(radii[1]) + 4., Tone::Night);
        }
        if radii[0] < 1600. {
            circle(picture, [x, y], radii, Tone::Shade, !open);
        }
        let (spot, own) = (self.weekly(seconds), self.weeks[self.here]);
        let at = [0, 1].map(|k| week[k] + (spot[k] - own[k]) * radii[k] / (self.field[k] * zoom));
        // It grows until it is painted over it.
        let radius = (self.size_free() * zoom).clamp(1.6, SMALL);
        disc(picture, self.seen(camera, at), radius + 1., Tone::Night);
        let tone = match () {
            () if !open => Tone::Shade,
            () if calls => Tone::Snow,
            () => Tone::Glacier,
        };
        disc(picture, self.seen(camera, at), radius, tone);
        if zoom < 3. {
            draw_sun(picture, [x + aside, y], self.radius(0, zoom), seconds);
        }
    }

    /// The sun of free play. It has no orbit: from its planets one can choose any.
    fn draw_free(
        &self,
        picture: &mut Picture,
        camera: &Camera,
        seconds: f64,
        Sun { open, aside, .. }: Sun,
        one: usize,
    ) {
        let (free, own) = (self.frees[one], self.frees[self.here]);
        let (zoom, [x, y]) = (camera.zoom, self.seen(camera, free));
        if zoom < 0.5 {
            disc(picture, [x, y], self.field[0].max(self.field[1]) * zoom + 4., Tone::Night);
        }
        // From far away they stay clear of it.
        let wide = [0, 1].map(|k| ([8., 4.][k] / (self.field[k] * zoom)).max(1.));
        for i in 0..BELT {
            let spot = self.belt(i, seconds);
            let at = [0, 1].map(|k| free[k] + (spot[k] - own[k]) * wide[k]);
            let tone = match i % 3 {
                _ if !open => Tone::Shade,
                0 => Tone::Snow,
                _ => Tone::Glacier,
            };
            // The first one grows until its planet is painted over it.
            let first = self.size_free() * zoom * (zoom / 0.6).min(1.);
            let radius = if i == 0 { first.min(SMALL) } else { (zoom * 3.).min(3.) };
            disc(picture, self.seen(camera, at), radius, tone);
        }
        if zoom < 3. {
            draw_sun(picture, [x + aside, y], self.radius(0, zoom), seconds);
        }
    }
}

/// The same numbers from 0 to 1 each time.
fn random(mut seed: u32) -> impl FnMut() -> f64 {
    move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(seed >> 12) / f64::from(1 << 20)
    }
}

/// A bright star, with four rays if it is won.
fn draw_spark(picture: &mut Picture, [x, y]: [i32; 2], tone: Tone, rays: bool) {
    disc(picture, [x, y], 2.4, Tone::Night);
    picture.fill(x - 1, y, 3, 1, tone);
    picture.fill(x, y - 1, 1, 3, tone);
    if rays {
        picture.fill(x - 3, y, 7, 1, tone);
        picture.fill(x, y - 3, 1, 7, tone);
    }
}

/// How a galaxy stands.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sun {
    pub open: bool,
    pub won: bool,
    /// The weekly planet: something can be played there now.
    pub calls: bool,
    /// So many pixels to the side: it shakes.
    pub aside: i32,
}

/// Night with stars. They lie so far away that they hardly move.
pub(crate) fn draw_stars(picture: &mut Picture, camera: &Camera, seconds: f64) {
    picture.clear(Tone::Night);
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

fn draw_star(picture: &mut Picture, star: Star, [x, y]: [i32; 2], radius: f64, seconds: f64) {
    match star {
        Star::Sun => draw_sun(picture, [x, y], radius, seconds),
        Star::Hole => draw_hole(picture, [x, y], radius, seconds),
        Star::Two => {
            let (sin, cos) = (seconds * 0.25).sin_cos();
            for (radius, far) in [(radius, 1.7 * radius), (radius * 0.75, -1.7 * radius)] {
                let at = [x + (far * cos).round() as i32, y + (far * sin).round() as i32];
                draw_sun(picture, at, radius, seconds);
            }
        }
    }
}

/// Bands of light that flow around a disc with two flat rings.
fn draw_sun(picture: &mut Picture, at: [i32; 2], radius: f64, seconds: f64) {
    if radius >= 3. {
        let breath = if radius < 8. { 0. } else { (seconds * 1.2).sin().round() };
        disc(picture, at, radius * 1.5 + breath, Tone::Shade);
        disc(picture, at, radius * 1.22 + breath.max(0.), Tone::Glacier);
    }
    disc(picture, at, radius, Tone::Snow);
    if radius >= 6. {
        let bands = [
            (0.2, Tone::Snow),
            (0.36, Tone::Glacier),
            (0.56, Tone::Snow),
            (0.7, Tone::Shade),
            (0.86, Tone::Snow),
            (f64::MAX, Tone::Glacier),
        ];
        waves(picture, at, [radius * 0.3, radius * 0.98], &bands, 0.035, seconds * 0.8);
    }
}

/// Nothing in the middle, and all light runs around it.
fn draw_hole(picture: &mut Picture, at: [i32; 2], radius: f64, seconds: f64) {
    if radius < 5. {
        disc(picture, at, radius * 1.5, Tone::Snow);
        return disc(picture, at, radius * 0.8, Tone::Night);
    }
    let bands = [
        (0.13, Tone::Snow),
        (0.24, Tone::Night),
        (0.42, Tone::Glacier),
        (0.54, Tone::Snow),
        (0.72, Tone::Shade),
        (0.84, Tone::Glacier),
    ];
    waves(picture, at, [radius, radius * 2.], &bands, 0.04, seconds * 1.3);
    disc(picture, at, radius, Tone::Snow);
    disc(picture, at, radius - 1., Tone::Night);
    for ring in 0..5 {
        let i = f64::from(ring);
        let tone =
            [Tone::Snow, Tone::Glacier, Tone::Shade][if ring == 0 { 0 } else { 2 - ring as usize % 2 }];
        let far = (radius * (2.08 + i * 0.13)).round();
        let steps = (far * 6.6).ceil() as i32;
        for step in 0..steps {
            let turn = f64::from(step) / f64::from(steps);
            let dash = turn * f64::from(3 + ring % 3) + seconds * (0.22 - i * 0.025) + i * 0.37;
            if dash.fract() < 0.62 - i * 0.06 {
                let (sin, cos) = (turn * TAU).sin_cos();
                picture.set(at[0] + (far * sin).round() as i32, at[1] - (far * cos).round() as i32, tone);
            }
        }
    }
}

/// Bands between two radii: each has its tone and ends at a part of the way. Their edges swing by `much`.
fn waves(
    picture: &mut Picture,
    [x, y]: [i32; 2],
    [from, to]: [f64; 2],
    bands: &[(f64, Tone)],
    much: f64,
    time: f64,
) {
    /// So many directions have an edge of their own.
    const TURNS: usize = 512;
    let swing: Vec<f64> = (0..TURNS)
        .map(|turn| {
            let turn = turn as f64 / TURNS as f64 * TAU;
            ((turn * 9. + time).sin() + (turn * 14. - time * 1.6).sin() * 0.7) * much
        })
        .collect();
    let (left, right) = ((-to as i32).max(-x), (to as i32).min(picture.width as i32 - 1 - x));
    let (top, low) = ((-to as i32).max(-y), (to as i32).min(picture.height as i32 - 1 - y));
    for (down, aside) in (top..=low).flat_map(|down| (left..=right).map(move |aside| (down, aside))) {
        let (a, b) = (f64::from(aside), f64::from(down));
        let far = (a * a + b * b).sqrt();
        if far < from || far > to {
            continue;
        }
        let turn = (a.atan2(-b) / TAU + 1.) * TURNS as f64;
        let part = (far - from) / (to - from) + swing[turn as usize % TURNS];
        if let Some((_, tone)) = bands.iter().find(|(end, _)| part < *end) {
            picture.set(x + aside, y + down, *tone);
        }
    }
}

pub(crate) fn disc(picture: &mut Picture, [x, y]: [i32; 2], radius: f64, tone: Tone) {
    let most = radius * (radius + 0.8);
    let high = (most.sqrt() as i32).min(picture.width as i32 + picture.height as i32);
    for row in -high..=high {
        let half = (most - f64::from(row * row)).max(0.).sqrt() as i32;
        picture.fill(x - half, y + row, 2 * half + 1, 1, tone);
    }
}

pub(crate) fn circle(
    picture: &mut Picture,
    [x, y]: [i32; 2],
    [wide, high]: [f64; 2],
    tone: Tone,
    dots: bool,
) {
    let steps = (wide.max(high) * 6.6).ceil() as i32;
    for i in (0..steps).filter(|i| !dots || i % 9 < 4) {
        let (sin, cos) = (f64::from(i) * TAU / f64::from(steps)).sin_cos();
        picture.set(x + (wide * cos).round() as i32, y + (high * sin).round() as i32, tone);
    }
}

/// `long` pixels of six are there.
fn line(
    picture: &mut Picture,
    [x, y]: [i32; 2],
    to: [i32; 2],
    tone: Tone,
    long: i32,
    covered: impl Fn([i32; 2]) -> bool,
) {
    let (across, down) = (to[0] - x, to[1] - y);
    let steps = across.abs().max(down.abs());
    for i in (0..=steps).filter(|i| i % 6 < long) {
        let [x, y] = [x + across * i / steps.max(1), y + down * i / steps.max(1)];
        if !covered([x, y]) {
            picture.set(x, y, tone);
        }
    }
}
