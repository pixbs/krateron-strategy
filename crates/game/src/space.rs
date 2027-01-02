//! Space, where the map lies: the places of all suns and planets, where one stands to see them, and the flight between.

use std::f64::consts::TAU;

use kit::{Picture, Tone};
use rules::sky::{clouds, galaxies, planets};
use rules::{Galaxy, Level, Star};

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
/// So many clouds are made by hand. Behind them lies the open sky.
const MADE: usize = 4;
/// Where the suns of a cloud stand, from the first to the last, upright: right and down from its middle, both up to 1.
/// Lying all of it lies on its side. A ring around nothing. Two arms, each the other one turned round. A way that winds
/// from side to side. The first cloud has none: it lies as its galaxies open.
const FORMS: [[[f64; 2]; 6]; 3] = [
    [[0., 1.], [-0.95, 0.42], [0.95, 0.42], [-0.95, -0.42], [0.95, -0.42], [0., -1.]],
    [[-0.9, 0.72], [0.45, 1.], [0.75, 0.16], [-0.75, -0.2], [-0.45, -1.], [0.9, -0.76]],
    [[-0.7, 1.], [0.8, 0.72], [-0.05, 0.14], [-0.95, -0.36], [0.95, -0.42], [0., -1.]],
];
/// In the same way the sun of free play: it stands in every cloud.
const FREE: [[f64; 2]; 3] = [[0., 0.36], [-0.1, 0.46], [0.1, 1.]];
/// Where the weekly planet stands on its first day and on its last, in the first cloud and in those with a form: where it
/// keeps clear of their suns and names. Upright, in a low window, lying.
const WAYS: [[[[f64; 2]; 2]; 3]; 4] = [
    [[[-1.35, 0.8], [1.35, 1.2]], [[-1.2, -1.05], [0.9, -1.4]], [[-1.35, 0.6], [1.35, 1.2]]],
    [[[-1.2, 1.2], [0.9, -1.05]], [[-1.35, 0.], [1.25, 0.]], [[-1.2, 0.9], [1.35, -1.2]]],
    [[[-1.35, -0.3], [1.35, -0.15]], [[-1.2, -0.9], [0.6, -1.35]], [[-1.35, -0.6], [1.35, -1.2]]],
    [[[-1.35, 0.75], [0.9, -1.05]], [[-1.2, 0.9], [1.2, 1.5]], [[-1.35, 0.6], [1.35, -1.2]]],
];
/// So many days a week has.
const DAYS: u32 = 7;

/// The form of a cloud behind the first one, and whether it is mirrored: so six in a row differ.
fn form(cloud: usize) -> (usize, f64) {
    ((cloud - 1) % FORMS.len(), if cloud >= MADE && cloud / FORMS.len() % 2 == 1 { -1. } else { 1. })
}

/// The lines that make the form of a cloud of so many suns, by their places: both sides of the ring, or from one to the
/// next.
fn lines(cloud: usize, count: usize) -> Vec<[usize; 2]> {
    let steps = |far: usize| (far..count).map(move |to| [to - far, to]);
    match form(cloud).0 {
        0 if count > 2 => [[0, 1], [count - 2, count - 1]].into_iter().chain(steps(2)).collect(),
        _ => steps(1).collect(),
    }
}

/// The star of a galaxy, and its radius where there is room for it.
fn star(galaxy: usize) -> (Star, f64) {
    let (star, radius) = galaxies()[galaxy].star;
    (star, radius.into())
}

/// So many times its radius a star reaches, with rings and all.
fn reach(star: Star) -> f64 {
    match star {
        Star::Sun => 1.5,
        Star::Two => 3.2,
        Star::Hole => 2.62,
    }
}

/// The three distances.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum At {
    /// The galaxies of one cloud: what the player calls a galaxy.
    Cloud(usize),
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

/// A way from where one stands now. `over`: out until this is seen, over, and down.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Flight {
    pub from: Camera,
    pub to: At,
    pub ms: f64,
    pub over: Option<At>,
}

impl Flight {
    pub fn long(&self) -> f64 {
        match self.to {
            _ if self.over.is_some() => 1500.,
            // On from a finger that has let go.
            At::Cloud(_) if self.from.zoom < 0.5 => 450.,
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
    /// In each cloud the sun of free play, and the first and the last place of the weekly planet.
    frees: Vec<[f64; 2]>,
    ways: Vec<[[f64; 2]; 2]>,
    /// So many days the weekly planet is still there.
    pub days: u32,
    /// The cloud one is in: from there one comes to free play and to the weekly planet.
    pub here: usize,
    /// How far each cloud lies from the first one.
    hubs: Vec<[f64; 2]>,
    /// The same from one to the next, in pixels: a whole screen.
    page: f64,
    /// Where the planet of free play stands on its own screen, and its radius there.
    pub lands: ([i32; 2], f64),
    /// From where the first cloud is seen.
    all: Camera,
    /// The part of the field and of a turn where each planet stands at the start.
    orbits: Vec<[f64; 2]>,
}

/// The galaxy of a planet of the map.
pub(crate) fn of(planet: usize) -> usize {
    let holds = |galaxy: &Galaxy| galaxy.planets.contains(&planets()[planet].id);
    galaxies().iter().position(holds).expect("every planet of the map has a galaxy")
}

/// The cloud of a galaxy.
pub(crate) fn cloud_of(galaxy: usize) -> usize {
    clouds().iter().position(|cloud| cloud.galaxies.contains(&galaxy)).expect("every galaxy has a cloud")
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
    /// `ends`: how far a lying map goes to the right, and where the words begin that stand below an upright one. `plate`:
    /// where the plate of a lying one begins, and how far down it reaches.
    pub fn new(zones: &Zones, [right, low]: [i32; 2], plate: [i32; 2], stands: [i32; 2], grand: f64) -> Self {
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
            ways: Vec::new(),
            days: DAYS,
            here: 0,
            hubs: Vec::new(),
            page: f64::from(if upright { zones.height } else { zones.width }),
            lands: (stands, grand),
            all: Camera { at: [0.; 2], zoom: 0.1 },
            orbits: planets().iter().map(|_| [0.6, 0.]).collect(),
        };
        new.lay_galaxies([width, height]);
        new.lay_clouds([width, height], plate.map(f64::from));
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

    /// Those opened later lie farther on, those opened at the same time beside each other. So lies the first cloud.
    fn lay_galaxies(&mut self, [width, height]: [f64; 2]) {
        let first = &galaxies()[clouds()[0].galaxies.clone()];
        let ranks = ranks(first, |a, b| b.after.contains(&a.id));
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
        // A free place of the same grid.
        let sun = |id: &str| {
            let galaxy = galaxies().iter().position(|one| one.id == id);
            self.suns[galaxy.expect("the map has this galaxy")]
        };
        let [tuff, obsidian, galena, flint] = ["tuff", "obsidian", "galena", "flint"].map(sun);
        self.frees = vec![match () {
            () if !self.upright => [obsidian[0], flint[1]],
            () if self.name < 90 => [tuff[0], obsidian[1]],
            () => [galena[0], tuff[1]],
        }];
        // Their names lie below them.
        let (middle, name) = (count * APART / 2., self.name_below() / zoom);
        self.all.at = if self.upright { [0., name - middle] } else { [middle, name] };
        self.all.zoom = zoom;
    }

    /// So many pixels the names take below the suns.
    fn name_below(&self) -> f64 {
        if self.upright { 19. } else { 14. }
    }

    /// The other clouds, as large as the first one, each one screen behind the one before: upwards, lying to the right.
    fn lay_clouds(&mut self, [width, height]: [f64; 2], [plate, under]: [f64; 2]) {
        let (Camera { at: first, zoom }, name) = (self.all, self.name_below());
        let (upright, middle) = (self.upright, self.middle);
        let high = if upright { (height - 86.) / 2. } else { ((height - 80.) / 2.).min(92.) };
        let is_low = upright && high < 85.;
        for (cloud, one) in clouds().iter().enumerate() {
            let far = cloud as f64 * self.page / zoom;
            let hub = if upright { [0., -far] } else { [far, 0.] };
            self.hubs.push(hub);
            let (form, side) = if cloud == 0 { (None, 1.) } else { (Some(form(cloud).0), form(cloud).1) };
            // So many pixels from the middle of what one sees, where there is room as far as this to the right.
            let pixels = |[x, y]: [f64; 2], right: f64| {
                let x = x * side;
                if upright {
                    [x * ((width - 84.) / 2.).min(100.), y * high - name]
                } else {
                    [(right - width) / 2. - y * ((right - 100.) / 2.).min(195.), x * high - name]
                }
            };
            // A sun or the weekly planet that would stand at the plate moves all of them to its left.
            let is_hidden = |spot: &[f64; 2]| {
                let [x, y] = pixels(*spot, width);
                !upright && middle[0] + x > plate - 20. && middle[1] + y < under + 14.
            };
            let suns = form.map_or(&[][..], |form| &FORMS[form]);
            let lies = if upright { usize::from(is_low) } else { 2 };
            let way = WAYS[form.map_or(0, |form| form + 1)][lies];
            let right = if suns.iter().chain(&way).any(is_hidden) { plate } else { width };
            let spot = |at: [f64; 2]| {
                let [x, y] = pixels(at, right);
                [first[0] + hub[0] + x / zoom, first[1] + hub[1] + y / zoom]
            };
            self.ways.push(way.map(spot));
            let Some(form) = form else { continue };
            // Fewer suns leave out places between the first and the last one.
            let (count, last) = (one.galaxies.len(), suns.len() - 1);
            let steps = (count - 1).max(1);
            self.suns.extend((0..count).map(|i| spot(suns[(i * last + steps / 2) / steps])));
            self.frees.push(spot(match form {
                // Where a window is low it has no room there.
                0 if is_low => [-0.5, 1.2],
                1 if is_low => [-0.1, 0.52],
                2 if is_low => [-0.6, 0.],
                _ => FREE[form],
            }));
        }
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

    /// The sun of free play and the weekly planet in a cloud.
    pub fn own(&self, cloud: usize) -> [[f64; 2]; 2] {
        [self.frees[cloud], self.weekly(cloud)]
    }

    /// Where one of the countless planets around the sun of free play stands. The first one is the planet of its screen.
    pub fn belt(&self, i: usize, seconds: f64) -> [f64; 2] {
        let [x, y] = self.frees[self.here];
        let (far, turn) = ([1., 0.84, 1.12, 0.94][i % 4], i as f64 / BELT as f64 + seconds / ROUND);
        let (sin, cos) = (turn * TAU).sin_cos();
        [x + self.field[0] * far * cos, y + self.field[1] * far * sin]
    }

    /// The radius of a planet beside its sun.
    pub fn size(&self, planet: usize) -> f64 {
        self.small + planets()[planet].first.n as f64
    }

    /// Whether a planet is so near that it would lie behind the words and the keys of another one.
    pub fn is_gone(&self, planet: usize, zoom: f64) -> bool {
        self.size(planet) * zoom > self.grand / 2.
    }

    /// The same of a planet that is not on the map: of free play, of the week.
    pub fn size_free(&self) -> f64 {
        self.small + 5.
    }

    /// Where the weekly planet stands in a cloud: each day farther on its way, a little more or less where a sun or its
    /// name would lie on it.
    pub fn weekly(&self, cloud: usize) -> [f64; 2] {
        let ([from, to], day) = (self.ways[cloud], f64::from(DAYS - self.days.min(DAYS)));
        let spot = |by: f64| {
            let part = ((day + by) / f64::from(DAYS - 1)).clamp(0., 1.);
            [0, 1].map(|i| mix(from[i], to[i], part))
        };
        // So many pixels are free between it and the nearest of them.
        let room = |[x, y]: [f64; 2]| {
            let suns = self.suns[clouds()[cloud].galaxies.clone()].iter().chain([&self.frees[cloud]]);
            let far = suns.map(|sun| {
                let [right, down] = [x - sun[0], y - sun[1]].map(|far| far * self.all.zoom);
                (right.abs() - 24.).max(-12. - down).max(down - 40.)
            });
            far.fold(f64::MAX, f64::min)
        };
        let spots = [0., 0.1, -0.1, 0.2, -0.2, 0.3, -0.3, 0.4, -0.4].map(spot);
        let free = spots.into_iter().find(|spot| room(*spot) > 6.);
        free.or_else(|| spots.into_iter().max_by(|a, b| room(*a).total_cmp(&room(*b)))).unwrap_or(from)
    }

    /// The same camera, pulled so many pixels along the way from cloud to cloud.
    pub fn pulled(&self, camera: Camera, by: f64) -> Camera {
        let mut at = camera.at;
        at[usize::from(self.upright)] -= by / camera.zoom;
        Camera { at, ..camera }
    }

    /// Whether a cloud is seen from there, or the way from one to the next.
    pub fn is_out(&self, camera: &Camera) -> bool {
        (camera.zoom / self.all.zoom - 1.).abs() < 1e-6
    }

    /// Whether something of a cloud can be seen from there.
    pub fn sees(&self, camera: &Camera, cloud: usize) -> bool {
        let k = usize::from(self.upright);
        let far = (self.stand(At::Cloud(cloud), 0.).at[k] - camera.at[k]).abs();
        far < self.page / 2. * (1. / self.all.zoom + 1. / camera.zoom)
    }

    /// Whether the plate and the keys stand there: what is pulled along goes out of sight behind them.
    pub fn is_covered(&self, camera: &Camera, spot: [i32; 2]) -> bool {
        let k = usize::from(self.upright);
        self.is_out(camera) && spot[k] >= self.window[k] + self.window[k + 2]
    }

    /// Where one stands to see it.
    pub fn stand(&self, at: At, seconds: f64) -> Camera {
        let near = |at: [f64; 2], size: f64, (stands, grand): ([i32; 2], f64)| {
            let zoom = grand / size;
            let aside = |i: usize| (f64::from(stands[i]) - self.middle[i]) / zoom;
            Camera { at: [at[0] - aside(0), at[1] - aside(1)], zoom }
        };
        match at {
            At::Cloud(cloud) => {
                let [x, y] = self.hubs[cloud];
                Camera { at: [self.all.at[0] + x, self.all.at[1] + y], ..self.all }
            }
            At::Sun(galaxy) => Camera { at: self.suns[galaxy], zoom: 1. },
            At::Planet(planet) => {
                near(self.planet(planet, seconds), self.size(planet), (self.stands, self.grand))
            }
            At::Free => near(self.belt(0, seconds), self.size_free(), self.lands),
            At::Week => near(self.weekly(self.here), self.size_free(), (self.stands, self.grand)),
        }
    }

    /// Where one is on the way.
    pub fn flies(&self, flight: &Flight, seconds: f64) -> Camera {
        let (from, to) = (flight.from, self.stand(flight.to, seconds));
        let time = (flight.ms / flight.long()).clamp(0., 1.);
        let way = |k: f64| [0, 1].map(|i| mix(from.at[i], to.at[i], k));
        if let Some(over) = flight.over.filter(|_| !matches!(flight.to, At::Cloud(_))) {
            let top = self.stand(over, seconds);
            let out = soft(time.min(1. - time) / 0.36);
            let (over, k) = (way(soft((time - 0.3) / 0.4)), out.powi(6));
            let near = if time < 0.5 { from.zoom } else { to.zoom };
            let at = [0, 1].map(|i| mix(over[i], top.at[i], k));
            return Camera { at, zoom: near * (top.zoom / near).powf(out) };
        }
        // From cloud to cloud it goes on from the finger.
        let is_pulled = flight.over.is_none() && (from.zoom / to.zoom - 1.).abs() < 1e-6;
        let part = if is_pulled { 1. - (1. - time).powi(3) } else { soft(time) };
        let zoom = from.zoom * (to.zoom / from.zoom).powf(part);
        // What one flies to goes straight to the middle, however fast it grows.
        let whole = 1. / to.zoom - 1. / from.zoom;
        let part = if whole.abs() < 1e-6 { part } else { (1. / zoom - 1. / from.zoom) / whole };
        Camera { at: way(part), zoom }
    }

    /// The cloud that is seen, or is nearest.
    pub fn below(&self, camera: &Camera) -> usize {
        let k = usize::from(self.upright);
        let far = |cloud: &usize| (self.all.at[k] + self.hubs[*cloud][k] - camera.at[k]).abs();
        (0..self.hubs.len()).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(0)
    }

    /// The galaxy that is open: nearer than the middle of the flight from its cloud to a sun, and no other sun is nearer, nor
    /// the planet of free play.
    pub fn opened(&self, camera: &Camera, seconds: f64) -> Option<usize> {
        let far = |[x, y]: &[f64; 2]| (x - camera.at[0]).hypot(y - camera.at[1]);
        let near = self.belt(0, seconds);
        let suns = self.suns.iter().chain(&self.frees).chain([&near]).map(far).enumerate();
        let (sun, _) = suns.min_by(|a, b| a.1.total_cmp(&b.1))?;
        (camera.zoom > self.all.zoom.sqrt() && sun < self.suns.len()).then_some(sun)
    }

    /// The planet that is near: nearer than the middle of the flight from its sun, and no other one is nearer.
    pub fn approached(&self, camera: &Camera, seconds: f64) -> Option<usize> {
        let stand = |planet: usize| self.stand(At::Planet(planet), seconds);
        let far = |planet: usize| {
            let [x, y] = stand(planet).at;
            (x - camera.at[0]).hypot(y - camera.at[1])
        };
        let planet = within(self.opened(camera, seconds)?).min_by(|a, b| far(*a).total_cmp(&far(*b)))?;
        (camera.zoom > stand(planet).zoom.sqrt()).then_some(planet)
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
        (most.min(inner / reach(star)) * zoom).max(most * 0.24)
    }

    /// How far the star of a galaxy reaches with its rings.
    pub fn glow(&self, galaxy: usize, zoom: f64) -> f64 {
        self.radius(galaxy, zoom) * reach(star(galaxy).0) + 1.
    }

    /// All but the planets, in the clouds that are open. `sun` tells how each galaxy stands, the last two how free play
    /// and the weekly planet do.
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
        let start = |cloud: usize| clouds()[cloud].galaxies.start;
        let open = (0..clouds().len()).filter(|cloud| sun(start(*cloud)).open);
        let there: Vec<usize> = open.clone().filter(|cloud| self.sees(camera, *cloud)).collect();
        if zoom < 0.5 {
            for cloud in there.iter().filter(|cloud| **cloud >= MADE) {
                self.draw_sky(picture, camera, seconds, *cloud);
            }
        }
        for &cloud in &there {
            self.draw_wander(picture, camera, week.open, cloud);
        }
        if zoom < 0.8 {
            let is_end = |cloud: &usize| there.contains(cloud) || there.contains(&(cloud - 1));
            for cloud in open.filter(|cloud| *cloud > 0).filter(is_end) {
                self.draw_way(picture, camera, cloud);
            }
            for &cloud in &there {
                let own = clouds()[cloud].galaxies.clone();
                let all: Vec<[usize; 2]> = match cloud {
                    0 => {
                        let opens = |a: usize, b: usize| galaxies()[b].after.contains(&galaxies()[a].id);
                        let to = |b: usize| own.clone().filter(move |a| opens(*a, b)).map(move |a| [a, b]);
                        own.clone().flat_map(to).collect()
                    }
                    _ => lines(cloud, own.len()).iter().map(|two| two.map(|i| own.start + i)).collect(),
                };
                for [before, galaxy] in all {
                    let (tone, long) = if sun(before).won { (Tone::Glacier, 3) } else { (Tone::Shade, 1) };
                    line(picture, [at(before), at(galaxy)], tone, long, |spot| self.is_covered(camera, spot));
                }
            }
        }
        for galaxy in there.iter().flat_map(|cloud| clouds()[*cloud].galaxies.clone()) {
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
        for cloud in there {
            let [a, b] = self.own(cloud).map(|sun| !self.is_covered(camera, self.seen(camera, sun)));
            if a {
                self.draw_free(picture, camera, seconds, free, cloud);
            }
            if b {
                self.draw_week(picture, camera, week, cloud);
            }
        }
    }

    /// A spot on the way from the last sun of the cloud before to the first one of this one, 0 to 1: a smooth curve that
    /// leaves and comes the way the clouds lie.
    fn way(&self, camera: &Camera, cloud: usize, part: f64) -> [f64; 2] {
        let (k, first) = (usize::from(self.upright), clouds()[cloud].galaxies.start);
        let [from, to] = [first - 1, first]
            .map(|sun| [0, 1].map(|i| self.middle[i] + (self.suns[sun][i] - camera.at[i]) * camera.zoom));
        let (mut a, mut b) = (from, to);
        (a[k], b[k]) = (mix(from[k], to[k], 0.5), mix(from[k], to[k], 0.5));
        let rest = 1. - part;
        [0, 1].map(|i| {
            rest.powi(3) * from[i] + 3. * rest * part * (rest * a[i] + part * b[i]) + part.powi(3) * to[i]
        })
    }

    fn draw_way(&self, picture: &mut Picture, camera: &Camera, cloud: usize) {
        /// More than it has pixels.
        const STEPS: i32 = 3000;
        let (mut last, mut far) = (self.way(camera, cloud, 0.), 0.);
        for i in 1..=STEPS {
            let spot = self.way(camera, cloud, f64::from(i) / f64::from(STEPS));
            far += (spot[0] - last[0]).hypot(spot[1] - last[1]);
            last = spot;
            let [x, y] = spot.map(|far| far.round() as i32);
            if far % 6. < 3. && !self.is_covered(camera, [x, y]) {
                picture.set(x, y, Tone::Glacier);
            }
        }
    }

    /// Where the way to this cloud from the one before is so many pixels down, lying to the right, for who is at `here`.
    pub fn way_at(&self, here: usize, cloud: usize, along: i32) -> [i32; 2] {
        let (k, out) = (usize::from(self.upright), self.stand(At::Cloud(here), 0.));
        let spot = |part: f64| self.way(&out, cloud, part);
        let grows = spot(1.)[k] > spot(0.)[k];
        let (mut low, mut high) = (0., 1.);
        for _ in 0..16 {
            let middle = mix(low, high, 0.5);
            if (spot(middle)[k] < along.into()) == grows { low = middle } else { high = middle }
        }
        spot(low).map(|far| far.round() as i32)
    }

    /// Stars without a form behind a cloud of the open sky: nobody has made a map of them.
    fn draw_sky(&self, picture: &mut Picture, camera: &Camera, seconds: f64, cloud: usize) {
        let [x, y] = self.seen(camera, self.stand(At::Cloud(cloud), 0.).at);
        let size = [picture.width, picture.height].map(|long| long as f64);
        let mut next = random(77 + cloud as u32);
        for i in 0..90 {
            let spot = [x + ((next() - 0.5) * size[0]) as i32, y + ((next() - 0.5) * size[1]) as i32];
            let blinks = ((seconds * 2.) as usize + i).is_multiple_of(7);
            match i % 6 {
                0 if !blinks => draw_spark(picture, spot, i % 24 == 0),
                1..=3 => picture.set(spot[0], spot[1], Tone::Glacier),
                _ => picture.set(spot[0], spot[1], Tone::Shade),
            }
        }
    }

    /// The way of the weekly planet, from one edge of the screen to the other: dashes behind it, dots before it.
    fn draw_wander(&self, picture: &mut Picture, camera: &Camera, open: bool, cloud: usize) {
        let ([from, to], now) = (self.ways[cloud], self.weekly(cloud));
        let end = |part: f64| self.seen(camera, [0, 1].map(|i| mix(from[i], to[i], part)));
        for (end, long) in [(end(-0.5), if open { 3 } else { 1 }), (end(1.5), 1)] {
            let way = [self.seen(camera, now), end];
            line(picture, way, Tone::Shade, long, |spot| self.is_covered(camera, spot));
        }
    }

    /// The weekly planet, alone, with its night on the side it comes from.
    fn draw_week(
        &self,
        picture: &mut Picture,
        camera: &Camera,
        Sun { open, calls, aside, .. }: Sun,
        cloud: usize,
    ) {
        let [x, y] = self.seen(camera, self.weekly(cloud));
        // It grows until it is painted over it.
        let radius = (self.size_free() * camera.zoom).clamp(4., SMALL);
        disc(picture, [x + aside, y], radius + 3., Tone::Night);
        disc(picture, [x + aside, y], radius, Tone::Shade);
        let tone = match () {
            () if !open => return,
            () if calls => Tone::Snow,
            () => Tone::Glacier,
        };
        disc(picture, [x + aside + 1, y - 1], radius - 1., tone);
    }

    /// The sun of free play. It has no orbit: from its planets one can choose any.
    fn draw_free(
        &self,
        picture: &mut Picture,
        camera: &Camera,
        seconds: f64,
        Sun { open, aside, .. }: Sun,
        cloud: usize,
    ) {
        let (sun, here) = (self.frees[cloud], self.frees[self.here]);
        let (zoom, [x, y]) = (camera.zoom, self.seen(camera, sun));
        if zoom < 0.5 {
            disc(picture, [x, y], self.field[0].max(self.field[1]) * zoom + 4., Tone::Night);
        }
        // From far away they stay clear of it.
        let wide = [0, 1].map(|k| ([8., 4.][k] / (self.field[k] * zoom)).max(1.));
        for i in 0..BELT {
            let spot = self.belt(i, seconds);
            let at = [0, 1].map(|k| sun[k] + (spot[k] - here[k]) * wide[k]);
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

/// The same numbers every time, 0 to 1.
fn random(mut seed: u32) -> impl FnMut() -> f64 {
    move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(seed >> 12) / f64::from(1 << 20)
    }
}

/// A star with four points, a large one with rays.
fn draw_spark(picture: &mut Picture, [x, y]: [i32; 2], is_large: bool) {
    disc(picture, [x, y], 2.4, Tone::Night);
    for far in if is_large { vec![1, 3] } else { vec![1] } {
        picture.fill(x - far, y, 2 * far + 1, 1, Tone::Glacier);
        picture.fill(x, y - far, 1, 2 * far + 1, Tone::Glacier);
    }
}

/// Night with stars. They lie so far away that they hardly move.
pub(crate) fn draw_stars(picture: &mut Picture, camera: &Camera, seconds: f64) {
    picture.clear(Tone::Night);
    let mut next = random(1);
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

/// `long` pixels of six are there, but for those that are covered.
fn line(
    picture: &mut Picture,
    [[x, y], to]: [[i32; 2]; 2],
    tone: Tone,
    long: i32,
    is_covered: impl Fn([i32; 2]) -> bool,
) {
    let (across, down) = (to[0] - x, to[1] - y);
    let steps = across.abs().max(down.abs());
    for i in (0..=steps).filter(|i| i % 6 < long) {
        // Near the weekly planet its way is so long that both together are more than fits.
        let part = |far: i32| (i64::from(far) * i64::from(i) / i64::from(steps.max(1))) as i32;
        let spot = [x + part(across), y + part(down)];
        if !is_covered(spot) {
            picture.set(spot[0], spot[1], tone);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;

    #[test]
    fn galaxies_stand_apart_and_a_flight_goes_from_one_to_the_other() {
        for (width, height) in [(780, 1688), (640, 1136), (1640, 2360), (1440, 900), (2796, 1290)] {
            let density = if width == 1440 { 1. } else { 2.5 };
            let zones = Zones::new(&Screen { width, height, density, covered: [0.; 4] });
            let space =
                Space::new(&zones, [zones.width - 126, zones.height - 100], [zones.width, 0], [100; 2], 80.);
            let all = space.stand(At::Cloud(0), 0.);
            let suns = space.suns[clouds()[0].galaxies.clone()].iter().chain([&space.frees[0]]);
            let seen: Vec<_> = suns.map(|sun| space.seen(&all, *sun)).collect();
            for (i, [x, y]) in seen.iter().enumerate() {
                assert!(
                    (20..zones.width - 20).contains(x) && (20..zones.height - 20).contains(y),
                    "{x}, {y}"
                );
                // The two behind the galaxies stand closer in a low window: a finger still tells them apart.
                let least = if i < clouds()[0].galaxies.len() { 50 } else { 40 };
                let apart = |[a, b]: &[i32; 2]| (a - x).abs() > least || (b - y).abs() > least;
                assert!(seen[..i].iter().all(apart), "{seen:?} at {width} x {height}");
            }
            for galaxy in 0..galaxies().len() {
                let rings = space.glow(galaxy, 1.);
                let orbits = within(galaxy).flat_map(|planet| space.orbit(planet));
                assert!(orbits.fold(f64::MAX, f64::min) > rings, "an orbit lies in the rings of {galaxy}");
            }
            for (to, over) in [
                (At::Cloud(0), None),
                (At::Planet(5), None),
                (At::Planet(5), Some(At::Sun(1))),
                (At::Sun(4), Some(At::Cloud(0))),
                (At::Free, None),
            ] {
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

    /// One after the other on one way, a whole screen apart: at rest one sees all of one and nothing of the others.
    #[test]
    fn clouds_follow_one_another_and_each_has_a_screen() {
        crate::unwritten::on_whole_map(|| {
            for (width, height) in [(780, 1688), (1640, 2360), (585, 745), (1440, 900), (2796, 1290)] {
                let density = if width == 1440 || width == 585 { 1. } else { 2.5 };
                let zones = Zones::new(&Screen { width, height, density, covered: [0.; 4] });
                let space = Space::new(
                    &zones,
                    [zones.width - 126, zones.height - 155],
                    [zones.width, 0],
                    [100; 2],
                    80.,
                );
                let [left, top, wide, high] = space.window;
                let inside = |[x, y]: [i32; 2]| {
                    (left + 20..left + wide - 20).contains(&x) && (top..top + high - 20).contains(&y)
                };
                let is_far =
                    |[x, y]: [i32; 2]| !(-9..zones.width + 9).contains(&x) || y < -9 || y >= top + high;
                for cloud in 0..clouds().len() {
                    let out = space.stand(At::Cloud(cloud), 0.);
                    for other in 0..clouds().len() {
                        let suns = clouds()[other].galaxies.clone().map(|galaxy| space.sun(galaxy));
                        let [free, week] = space.own(other);
                        for sun in suns.chain([free]).chain((other != cloud).then_some(week)) {
                            let at = space.seen(&out, sun);
                            let fits = if other == cloud { inside(at) } else { is_far(at) };
                            assert!(fits, "{other} from {cloud} at {width} x {height}: {at:?}");
                        }
                    }
                }
            }
        });
    }

    /// On the first day it stands at one edge, on the last at another, and each day it has come farther.
    #[test]
    fn the_weekly_planet_passes_by_in_seven_days() {
        crate::unwritten::on_whole_map(|| {
            for (width, height) in [(780, 1688), (1640, 2360), (585, 745), (1440, 900), (2796, 1290)] {
                let density = if width == 1440 || width == 585 { 1. } else { 2.5 };
                let zones = Zones::new(&Screen { width, height, density, covered: [0.; 4] });
                let ends = [zones.width - 126, zones.height - 155];
                let mut space = Space::new(&zones, ends, [zones.width, 0], [100; 2], 80.);
                for cloud in 0..clouds().len() {
                    let out = space.stand(At::Cloud(cloud), 0.);
                    let days: Vec<[i32; 2]> = (1..=DAYS)
                        .rev()
                        .map(|days| {
                            space.days = days;
                            space.seen(&out, space.weekly(cloud))
                        })
                        .collect();
                    let far = |[x, y]: [i32; 2], [u, v]: [i32; 2]| f64::from(x - u).hypot(f64::from(y - v));
                    let place = format!("{cloud} at {width} x {height}: {days:?}");
                    assert!(
                        days.windows(3).all(|days| far(days[0], days[1]) < far(days[0], days[2])),
                        "{place}"
                    );
                    let suns = clouds()[cloud].galaxies.clone().map(|galaxy| space.sun(galaxy));
                    for sun in suns.chain([space.own(cloud)[0]]) {
                        let sun = space.seen(&out, sun);
                        assert!(days.iter().all(|day| far(*day, sun) > 14.), "{sun:?} in {place}");
                    }
                }
            }
        });
    }

    #[test]
    fn a_form_of_fewer_suns_still_holds_together() {
        assert_eq!(lines(1, 6), [[0, 1], [4, 5], [0, 2], [1, 3], [2, 4], [3, 5]]);
        assert_eq!(lines(4, 4), [[0, 1], [2, 3], [0, 2], [1, 3]]);
        assert_eq!(lines(2, 3), [[0, 1], [1, 2]]);
        assert!(lines(1, 1).is_empty());
    }
}
