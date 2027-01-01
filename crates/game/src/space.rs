//! Space, where the map lies: the places of all suns and planets, where one stands to see them, and the flight between.

use std::f64::consts::TAU;
use std::sync::atomic::{AtomicU8, Ordering};

use kit::{Picture, Tone};
use rules::{EACH, GALAXIES, Galaxy, Level, SYSTEMS, galaxies, planets};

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
/// winds inwards to the last one.
const FORMS: [Form; 3] = [
    [[0., 1.], [-0.95, 0.42], [0.95, 0.42], [-0.95, -0.42], [0.95, -0.42], [0., -1.]],
    [[-0.9, 0.72], [0.45, 1.], [0.75, 0.16], [-0.75, -0.2], [-0.45, -1.], [0.9, -0.76]],
    [[-0.7, 1.], [0.8, 0.72], [0.95, -0.42], [0., -1.], [-0.95, -0.36], [-0.05, 0.14]],
];
/// The lines that make the form, by the places of the suns.
const LINES: [&[[usize; 2]]; 3] = [
    &[[0, 1], [0, 2], [1, 3], [2, 4], [3, 5], [4, 5]],
    &[[0, 1], [1, 2], [2, 3], [3, 4], [4, 5]],
    &[[0, 1], [1, 2], [2, 3], [3, 4], [4, 5]],
];
/// The open sky, behind the galaxies.
pub(crate) const SKY: usize = GALAXIES.len() - 1;
/// How all galaxies are drawn: 0 as their suns and the ways between them, 1 as clouds of stars.
static VERSION: AtomicU8 = AtomicU8::new(0);

pub fn show_version(version: u8) {
    VERSION.store(version, Ordering::Relaxed);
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

/// The four distances.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum At {
    /// All galaxies.
    All,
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
    pub free: [f64; 2],
    pub week: [f64; 2],
    /// Where the planet of free play stands on its own screen, and its radius there.
    pub lands: ([i32; 2], f64),
    /// From where each galaxy is seen, and all of them.
    outs: Vec<Camera>,
    pub top: Camera,
    /// The middle of each galaxy, and half of its width and height where all are seen.
    hubs: Vec<[f64; 2]>,
    pub half: [f64; 2],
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
            free: [0.; 2],
            week: [0.; 2],
            lands: (stands, grand),
            outs: Vec::new(),
            top: Camera { at: [0.; 2], zoom: 0.1 },
            hubs: Vec::new(),
            half: [0.; 2],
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
        (self.free, self.week) = match () {
            () if !self.upright => ([obsidian[0], flint[1]], [granite[0], flint[1]]),
            () if self.name < 90 => ([tuff[0], obsidian[1]], [obsidian[0], tuff[1]]),
            () => ([galena[0], tuff[1]], [flint[0], tuff[1]]),
        };
        // Their names lie below them.
        let (middle, name) = (count * APART / 2., if self.upright { 19. } else { 14. } / zoom);
        let at = if self.upright { [0., name - middle] } else { [middle, name] };
        self.outs.push(Camera { at, zoom });
    }

    /// The other galaxies, as large as the first one, and the place from which all are seen.
    fn lay_more(&mut self, [width, height]: [f64; 2]) {
        let zoom = self.outs[0].zoom;
        let name = (if self.upright { 19. } else { 14. }) / zoom;
        let middle = [self.outs[0].at[0], self.outs[0].at[1] - name];
        // Half of a galaxy, in pixels where it alone is seen.
        let half = if self.upright {
            [((width - 84.) / 2.).min(100.), (height - 86.) / 2.]
        } else {
            [((width - 100.) / 2.).min(170.), ((height - 80.) / 2.).min(92.)]
        };
        // Its name stands below it, in two rows.
        let under = 34.;
        let (small, hubs): (f64, [[f64; 2]; 5]) = if self.upright && height > 200. {
            // Two beside each other, each a step higher than the one before; the sky lies above.
            let high = ((height - 64. - 2. * under) / 4.).clamp(12., half[1] * 0.62);
            let small = (high / half[1]).min((width / 4. - 8.) / half[0]);
            let high = small * half[1];
            let row = 2. * high + under + 4.;
            let (side, low) = (width / 4., height / 2. - under - high);
            let step = (height - 2. * row).clamp(0., row) / 2.;
            let sky = 16. - height / 2.;
            (small, [[-side, low], [side, low - step], [-side, low - row], [side, low - row - step], [-side, sky]])
        } else {
            let small = ((width * 0.15) / half[0]).min((height / 2. - under - 8.) / 2. / half[1]).min(0.46);
            let step = ((width - 2. * (small * half[0] + 8.).max(36.)) / 4.).min(96.);
            let up = (height / 2. - under).min(2. * small * half[1] + under + 10.) / 2. + 6.;
            let at = |i: f64, up: f64| [(i - 2.) * step, up - 12.];
            (small, [at(0., up), at(1., -up), at(2., up), at(3., -up), at(4., up)])
        };
        self.half = half.map(|half| half * small);
        self.top.zoom = zoom * small;
        let far = |to: [f64; 2], i: usize| (to[i] - hubs[0][i]) / self.top.zoom + middle[i];
        self.hubs = hubs.iter().map(|hub| [far(*hub, 0), far(*hub, 1)]).collect();
        self.top.at = [far([0., 0.], 0), far([0., 0.], 1)];
        for (form, hub) in FORMS.iter().zip(&self.hubs[1..SKY]) {
            for &[x, y] in form {
                let [x, y] = if self.upright { [x, y] } else { [-y, x] };
                self.suns.push([hub[0] + x * half[0] / zoom, hub[1] + y * half[1] / zoom]);
            }
            self.outs.push(Camera { at: [hub[0], hub[1] + name], zoom });
        }
        self.suns.push(self.hubs[SKY]);
        self.outs.push(Camera { at: self.hubs[SKY], zoom });
    }

    /// Where the middle of a galaxy is seen.
    pub fn hub(&self, camera: &Camera, cluster: usize) -> [i32; 2] {
        self.seen(camera, self.hubs[cluster])
    }

    /// How near one is: 0 where all galaxies are seen, 1 where one is, and nearer.
    fn nearness(&self, zoom: f64) -> f64 {
        ((zoom / self.top.zoom).ln() / (self.outs[0].zoom / self.top.zoom).ln()).clamp(0., 1.)
    }

    /// The galaxy that is seen alone.
    pub fn alone(&self, camera: &Camera) -> Option<usize> {
        let far = |i: &usize| (self.hubs[*i][0] - camera.at[0]).hypot(self.hubs[*i][1] - camera.at[1]);
        let near = (0..self.hubs.len()).min_by(|a, b| far(a).total_cmp(&far(b)));
        near.filter(|_| self.nearness(camera.zoom) > 0.6)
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
        let (far, turn) = ([1., 0.84, 1.12, 0.94][i % 4], i as f64 / BELT as f64 + seconds / ROUND);
        let (sin, cos) = (turn * TAU).sin_cos();
        [self.free[0] + self.field[0] * far * cos, self.free[1] + self.field[1] * far * sin]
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
        [self.week[0] + self.field[0] * cos, self.week[1] + self.field[1] * sin]
    }

    /// Where one stands to see it.
    pub fn stand(&self, at: At, seconds: f64) -> Camera {
        let near = |at: [f64; 2], size: f64, (stands, grand): ([i32; 2], f64)| {
            let zoom = grand / size;
            let aside = |i: usize| (f64::from(stands[i]) - self.middle[i]) / zoom;
            Camera { at: [at[0] - aside(0), at[1] - aside(1)], zoom }
        };
        match at {
            At::All => self.top,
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
        let part = soft(time);
        let zoom = from.zoom * (to.zoom / from.zoom).powf(part);
        // What one flies to goes straight to the middle, however fast it grows.
        let whole = 1. / to.zoom - 1. / from.zoom;
        let part = if whole.abs() < 1e-6 { part } else { (1. / zoom - 1. / from.zoom) / whole };
        Camera { at: way(part), zoom }
    }

    /// How far out a flight to another sun goes: until its galaxy is seen, or all of them.
    fn over(&self, flight: &Flight) -> Camera {
        let far = |sun: &[f64; 2]| (sun[0] - flight.from.at[0]).hypot(sun[1] - flight.from.at[1]);
        let from = (0..self.suns.len()).min_by(|a, b| far(&self.suns[*a]).total_cmp(&far(&self.suns[*b])));
        match (from.map(cluster), flight.to) {
            (Some(from), At::Sun(to)) if from == cluster(to) => self.outs[from],
            _ => self.top,
        }
    }

    /// The galaxy that is open: nearer than the middle of the flight from all of them to a sun, and no other sun is nearer.
    pub fn opened(&self, camera: &Camera) -> Option<usize> {
        let far = |[x, y]: &[f64; 2]| (x - camera.at[0]).hypot(y - camera.at[1]);
        let suns = self.suns.iter().chain([&self.free, &self.week]).map(far).enumerate();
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
        let small = mix(0.5, 1., self.nearness(zoom));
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
        let (zoom, near, alone) = (camera.zoom, self.nearness(camera.zoom), self.alone(camera));
        let clouds = VERSION.load(Ordering::Relaxed) == 1;
        let at = |galaxy: usize| self.seen(camera, self.suns[galaxy]);
        let is_there = |galaxy: &usize| alone.is_none_or(|one| one == cluster(*galaxy));
        if alone.is_none() || alone == Some(SKY) && zoom < 0.5 {
            self.draw_sky(picture, camera, seconds, sun(SYSTEMS).open);
        }
        if clouds && near < 1. {
            for one in (0..SKY).filter(|one| alone.is_none_or(|alone| alone == *one)) {
                let suns = one * EACH..(one + 1) * EACH;
                let won = within_all(suns.clone()).map(|(galaxy, _)| sun(galaxy).part).sum::<f64>();
                let count = within_all(suns.clone()).count() as f64;
                self.draw_cloud(picture, camera, one, [won / count, near], seconds, sun(suns.start).open);
            }
        }
        // As clouds they are not told apart from far away.
        let is_cloud = clouds && near < 0.45;
        for system in (0..SYSTEMS).filter(|i| zoom < 0.8 && !is_cloud && is_there(i)) {
            let first = cluster(system) * EACH;
            let before: Vec<usize> = match cluster(system) {
                0 => (0..EACH).filter(|i| galaxies()[system].after.contains(&galaxies()[*i].id)).collect(),
                form => {
                    let lines = LINES[form - 1].iter().filter(|[_, to]| first + to == system);
                    lines.map(|[from, _]| first + from).collect()
                }
            };
            for before in before {
                let (tone, long) = match () {
                    () if sun(before).won => (Tone::Glacier, 3),
                    () => (Tone::Shade, if near < 0.5 { 2 } else { 1 }),
                };
                line(picture, at(before), at(system), tone, long);
            }
        }
        let orbits = near > 0.6;
        for galaxy in (0..galaxies().len()).filter(is_there) {
            let ([x, y], Sun { open, aside, won, .. }) = (at(galaxy), sun(galaxy));
            if galaxy == SYSTEMS && zoom < self.outs[0].zoom {
                continue;
            }
            if !orbits {
                let tone = match () {
                    () if won => Tone::Snow,
                    () if open => Tone::Glacier,
                    () => Tone::Shade,
                };
                if is_cloud {
                    continue;
                }
                let radius = self.radius(galaxy, zoom);
                disc(picture, [x, y], radius * star(galaxy).0.reach().min(2.) + 3., Tone::Night);
                if open {
                    draw_star(picture, star(galaxy).0, [x, y], radius.max(3.), seconds);
                } else {
                    disc(picture, [x, y], 1.5, tone);
                }
                continue;
            }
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
        if alone == Some(0) {
            self.draw_free(picture, camera, seconds, free);
            self.draw_week(picture, camera, seconds, week);
        }
    }

    /// Stars without a form: nobody has made a map of them.
    fn draw_sky(&self, picture: &mut Picture, camera: &Camera, seconds: f64, open: bool) {
        let [x, y] = self.hub(camera, SKY);
        let wide = mix(1., 3., self.nearness(camera.zoom));
        let size = [(self.half[0] * 1.1).max(26.), 11.].map(|half| half * wide);
        let mut next = random(77);
        for i in 0..46 {
            let (turn, far) = (next() * TAU, next().sqrt());
            let spot = [x + (turn.cos() * far * size[0]) as i32, y + (turn.sin() * far * size[1]) as i32];
            let blinks = ((seconds * 2.) as usize + i).is_multiple_of(7);
            match (open, i % 6) {
                (true, 0) if !blinks => draw_spark(picture, spot, Tone::Snow, i % 12 == 0),
                (true, 1..=3) => picture.set(spot[0], spot[1], Tone::Glacier),
                _ => picture.set(spot[0], spot[1], Tone::Shade),
            }
        }
    }

    /// A galaxy as a cloud of stars that turns slowly. So large a part of its stars shines as of its planets is won.
    fn draw_cloud(
        &self,
        picture: &mut Picture,
        camera: &Camera,
        cluster: usize,
        [won, near]: [f64; 2],
        seconds: f64,
        open: bool,
    ) {
        const STARS: usize = 420;
        let [x, y] = self.hub(camera, cluster);
        let size = camera.zoom / self.top.zoom * self.half[0].max(self.half[1]).min(self.half[0] * 1.5).min(40.);
        let mut next = random(11 + cluster as u32);
        // Near they part and make room for the suns.
        let count = (STARS as f64 * (1. - near)) as usize;
        for i in 0..count {
            let (a, b, c) = (next(), next(), next());
            let spread = (b + c - 1.) * 0.9;
            // From the middle outwards, and the turn: each galaxy has its own form.
            let (far, turn) = match cluster {
                // a round ball of stars, close together in the middle
                0 => (a * a, b * TAU),
                // a ring around nothing
                1 => (0.82 + spread * 0.2, a * TAU),
                // a bar with two arms
                2 if i % 7 < 3 => (a * 0.5, [0., TAU / 2.][i / 2 % 2] + spread * 0.5),
                2 => {
                    let arm = [0., TAU / 2.][i / 2 % 2];
                    (0.5 + a * 0.5 + spread * 0.22, arm + a * 2.6 + spread * 0.3)
                }
                // one long arm that winds to a bright middle
                _ if i % 5 == 0 => (a * 0.2, b * TAU),
                _ => (0.18 + a * 0.85 + spread * 0.17, a * TAU * 1.5 + spread * 0.5),
            };
            let (sin, cos) = (turn + seconds * 0.05 + cluster as f64).sin_cos();
            // It lies a little aslant.
            let (right, down) = (far * cos * size, far * sin * size * 0.74);
            let (right, down) = (right + down * 0.25, down - right * 0.18);
            let tone = match () {
                () if !open => Tone::Shade,
                () if (i as f64) < won * STARS as f64 => if i % 3 == 0 { Tone::Snow } else { Tone::Glacier },
                () => Tone::Shade,
            };
            if open || i % 2 == 0 {
                picture.set(x + right.round() as i32, y + down.round() as i32, tone);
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
    ) {
        let (zoom, [x, y]) = (camera.zoom, self.seen(camera, self.week));
        // From far away it stays clear of its sun.
        let radii = [0, 1].map(|k| (self.field[k] * zoom).max([8., 4.][k]));
        if zoom < 0.5 {
            disc(picture, [x, y], radii[0].max(radii[1]) + 4., Tone::Night);
        }
        if radii[0] < 1600. {
            circle(picture, [x, y], radii, Tone::Shade, !open);
        }
        let spot = self.weekly(seconds);
        let at = [0, 1].map(|k| self.week[k] + (spot[k] - self.week[k]) * radii[k] / (self.field[k] * zoom));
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
    fn draw_free(&self, picture: &mut Picture, camera: &Camera, seconds: f64, Sun { open, aside, .. }: Sun) {
        let (zoom, [x, y]) = (camera.zoom, self.seen(camera, self.free));
        if zoom < 0.5 {
            disc(picture, [x, y], self.field[0].max(self.field[1]) * zoom + 4., Tone::Night);
        }
        // From far away they stay clear of it.
        let wide = [0, 1].map(|k| ([8., 4.][k] / (self.field[k] * zoom)).max(1.));
        for i in 0..BELT {
            let spot = self.belt(i, seconds);
            let at = [0, 1].map(|k| self.free[k] + (spot[k] - self.free[k]) * wide[k]);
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

/// All planets of some systems, each with its system.
fn within_all(systems: std::ops::Range<usize>) -> impl Iterator<Item = (usize, usize)> {
    systems.flat_map(|system| within(system).map(move |planet| (system, planet)))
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
    /// So large a part of its planets is won, each counted: how many.
    pub part: f64,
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
fn line(picture: &mut Picture, [x, y]: [i32; 2], to: [i32; 2], tone: Tone, long: i32) {
    let (across, down) = (to[0] - x, to[1] - y);
    let steps = across.abs().max(down.abs());
    for i in (0..=steps).filter(|i| i % 6 < long) {
        picture.set(x + across * i / steps.max(1), y + down * i / steps.max(1), tone);
    }
}
