//! Space, where the map lies: the places of all suns and planets, where one stands to see them, and the flight between.

use std::f64::consts::TAU;

use kit::{Picture, Tone};
use rules::sky::{self, clouds, galaxies, planets};
use rules::{Cloud, Galaxy, Level, Star};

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
/// Where the four solar systems of a galaxy of the open sky stand, by the places of the first cloud. The next one has
/// another form.
const FORMS: [[usize; 4]; 3] = [[0, 2, 4, 5], [0, 1, 2, 5], [0, 3, 4, 5]];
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
    /// The suns that are no galaxies: free play, and the one of the weekly planet.
    free: [f64; 2],
    week: [f64; 2],
    /// How far these have gone from the first cloud: on the way from one to the next they stay where they are seen.
    pub along: [f64; 2],
    /// How far each cloud lies from the first one.
    pub hubs: Vec<[f64; 2]>,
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
pub(crate) fn ranks<T>(all: &[T], opens: impl Fn(&T, &T) -> bool) -> Vec<usize> {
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
    /// `ends`: how far a lying map goes to the right, and where the words begin that stand below an upright one. `goes_on`:
    /// there is more than one cloud, and the next one is seen at the edge.
    pub fn new(zones: &Zones, [right, low]: [i32; 2], stands: [i32; 2], grand: f64, goes_on: bool) -> Self {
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
            along: [0.; 2],
            hubs: Vec::new(),
            lands: (stands, grand),
            all: Camera { at: [0.; 2], zoom: 0.1 },
            orbits: planets().iter().map(|_| [0.6, 0.]).collect(),
        };
        new.lay_galaxies([width, height], goes_on);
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

    /// Those opened later lie farther on, those opened at the same time beside each other. So lies the first cloud, and
    /// in every other one the first, the second and so on stand where they do there. One begins where the other ends: its
    /// first one is the next step of the same way.
    fn lay_galaxies(&mut self, [width, height]: [f64; 2], goes_on: bool) {
        let first = &galaxies()[clouds()[0].galaxies.clone()];
        let ranks = ranks(first, |a, b| b.after.contains(&a.id));
        let beside = |rank: usize| ranks.iter().filter(|one| **one == rank).count();
        let steps = |count: usize| count.max(2) as f64 - 1.;
        let most = (0..ranks.len()).map(beside).max().unwrap_or(1);
        let count = steps(ranks.iter().max().map_or(1, |last| last + 1));
        // The step to the next cloud is seen too. It ends at the edge, beside coins and pause.
        let (seen, more) =
            if goes_on { (count + 1., if self.upright { 36. } else { 30. }) } else { (count, 0.) };
        let (along, across) = if self.upright {
            ((height - 86. + more) / seen, ((width - 84.) / steps(most)).min(100.))
        } else {
            (((width - 100. + more) / seen).min(130.), ((height - 80.) / steps(most)).min(90.))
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
        let (middle, name) =
            (seen * APART / 2. - more / 2. / zoom, if self.upright { 19. } else { 14. } / zoom);
        self.all.at = if self.upright { [0., name - middle] } else { [middle, name] };
        self.all.zoom = zoom;
        let far = |cloud: usize| cloud as f64 * (count + 1.) * APART;
        let hub = |cloud: usize| if self.upright { [0., -far(cloud)] } else { [far(cloud), 0.] };
        self.hubs = (0..clouds().len()).map(hub).collect();
        for (cloud, [x, y]) in clouds().iter().zip(&self.hubs).skip(1) {
            for place in 0..cloud.galaxies.len() {
                let form = sky::of_cloud(&cloud.id).map(|one| FORMS[one as usize % FORMS.len()]);
                let place = form.map_or(place, |form| form[place]);
                let [right, down] = self.suns[place];
                self.suns.push([x + right, y + down]);
            }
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

    /// The suns of free play and of the weekly planet.
    pub fn own(&self) -> [[f64; 2]; 2] {
        [self.free, self.week].map(|sun| [0, 1].map(|i| sun[i] + self.along[i]))
    }

    /// Where one of the countless planets around the sun of free play stands. The first one is the planet of its screen.
    pub fn belt(&self, i: usize, seconds: f64) -> [f64; 2] {
        let [[x, y], _] = self.own();
        let (far, turn) = ([1., 0.84, 1.12, 0.94][i % 4], i as f64 / BELT as f64 + seconds / ROUND);
        let (sin, cos) = (turn * TAU).sin_cos();
        [x + self.field[0] * far * cos, y + self.field[1] * far * sin]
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
        let [_, [x, y]] = self.own();
        let (sin, cos) = ((0.88 + seconds / ROUND) * TAU).sin_cos();
        [x + self.field[0] * cos, y + self.field[1] * sin]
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

    /// Whether what belongs to a cloud is out of sight there: behind the plate and the keys, and upright below the lowest
    /// sun, where the cloud before would begin at once.
    pub fn is_covered(&self, camera: &Camera, place: [f64; 2]) -> bool {
        let (at, k) = (self.seen(camera, place), usize::from(self.upright));
        let end = self.window[k] + self.window[k + 2] - 8;
        let below = self.seen(&self.all, [0., APART * 0.6])[1];
        self.is_out(camera) && at[k] >= if self.upright { end.min(below) } else { end }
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
            At::Week => near(self.weekly(seconds), self.size_free(), (self.stands, self.grand)),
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
        let part = soft(time);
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
    /// the planet of free play or that of the week.
    pub fn opened(&self, camera: &Camera, seconds: f64) -> Option<usize> {
        let far = |[x, y]: &[f64; 2]| (x - camera.at[0]).hypot(y - camera.at[1]);
        let [free, week] = self.own();
        let own = [free, week, self.belt(0, seconds), self.weekly(seconds)];
        let suns = self.suns.iter().chain(&own).map(far).enumerate();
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
        let is_there = |cloud: &&Cloud| sun(cloud.galaxies.start).open;
        let all: Vec<usize> =
            clouds().iter().filter(is_there).flat_map(|cloud| cloud.galaxies.clone()).collect();
        let at = |galaxy: usize| self.seen(camera, self.suns[galaxy]);
        let is_covered = |galaxy: usize| self.is_covered(camera, self.suns[galaxy]);
        for &galaxy in all.iter().filter(|galaxy| zoom < 0.8 && !is_covered(**galaxy)) {
            let after = &galaxies()[galaxy].after;
            for &before in all.iter().filter(|i| after.contains(&galaxies()[**i].id)) {
                let (tone, long) = if sun(before).won { (Tone::Glacier, 3) } else { (Tone::Shade, 1) };
                if cloud_of(before) == cloud_of(galaxy) {
                    line(picture, at(before), at(galaxy), tone, long);
                } else {
                    self.draw_way(picture, at(before), at(galaxy), tone);
                }
            }
        }
        for galaxy in all.into_iter().filter(|galaxy| !is_covered(*galaxy)) {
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
        self.draw_free(picture, camera, seconds, free);
        self.draw_week(picture, camera, seconds, week);
    }

    /// From the last sun of a cloud to the first one of the next: a smooth curve that leaves and comes the way the
    /// clouds lie.
    fn draw_way(&self, picture: &mut Picture, from: [i32; 2], to: [i32; 2], tone: Tone) {
        let k = usize::from(self.upright);
        let [from, to] = [from, to].map(|spot| spot.map(f64::from));
        let (mut a, mut b) = (from, to);
        (a[k], b[k]) = (mix(from[k], to[k], 0.5), mix(from[k], to[k], 0.5));
        let steps = ((to[0] - from[0]).hypot(to[1] - from[1]) * 3.).min(3000.) as i32;
        let (mut last, mut far) = (from, 0.);
        for i in 1..=steps {
            let part = f64::from(i) / f64::from(steps);
            let rest = 1. - part;
            let parts = [rest.powi(3), 3. * rest * rest * part, 3. * rest * part * part, part.powi(3)];
            let spot =
                [0, 1].map(|i| parts[0] * from[i] + parts[1] * a[i] + parts[2] * b[i] + parts[3] * to[i]);
            far += (spot[0] - last[0]).hypot(spot[1] - last[1]);
            last = spot;
            if far % 6. < 3. {
                picture.set(spot[0].round() as i32, spot[1].round() as i32, tone);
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
        let [_, sun] = self.own();
        let (zoom, [x, y]) = (camera.zoom, self.seen(camera, sun));
        // From far away it stays clear of its sun.
        let radii = [0, 1].map(|k| (self.field[k] * zoom).max([8., 4.][k]));
        if zoom < 0.5 {
            disc(picture, [x, y], radii[0].max(radii[1]) + 4., Tone::Night);
        }
        if radii[0] < 1600. {
            circle(picture, [x, y], radii, Tone::Shade, !open);
        }
        let spot = self.weekly(seconds);
        let at = [0, 1].map(|k| sun[k] + (spot[k] - sun[k]) * radii[k] / (self.field[k] * zoom));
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
        let [sun, _] = self.own();
        let (zoom, [x, y]) = (camera.zoom, self.seen(camera, sun));
        if zoom < 0.5 {
            disc(picture, [x, y], self.field[0].max(self.field[1]) * zoom + 4., Tone::Night);
        }
        // From far away they stay clear of it.
        let wide = [0, 1].map(|k| ([8., 4.][k] / (self.field[k] * zoom)).max(1.));
        for i in 0..BELT {
            let spot = self.belt(i, seconds);
            let at = [0, 1].map(|k| sun[k] + (spot[k] - sun[k]) * wide[k]);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;

    #[test]
    fn galaxies_stand_apart_and_a_flight_goes_from_one_to_the_other() {
        for (width, height) in [(780, 1688), (640, 1136), (1640, 2360), (1440, 900), (2796, 1290)] {
            let density = if width == 1440 { 1. } else { 2.5 };
            let zones = Zones::new(&Screen { width, height, density, covered: [0.; 4] });
            let space = Space::new(&zones, [zones.width - 126, zones.height - 100], [100; 2], 80., false);
            let all = space.stand(At::Cloud(0), 0.);
            let suns = space.suns[clouds()[0].galaxies.clone()].iter().chain([&space.free, &space.week]);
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
    /// One after the other on one way: of the next one only the first sun is seen, at the edge, of the one before nothing.
    #[test]
    fn clouds_follow_one_another_and_the_next_one_shows_at_the_edge() {
        crate::unwritten::on_whole_map(|| {
            for (width, height) in [(780, 1688), (1640, 2360), (585, 745), (1440, 900), (2796, 1290)] {
                let density = if width == 1440 || width == 585 { 1. } else { 2.5 };
                let zones = Zones::new(&Screen { width, height, density, covered: [0.; 4] });
                let ends = [zones.width - 126, zones.height - 155];
                let mut space = Space::new(&zones, ends, [100; 2], 80., true);
                let [left, top, wide, high] = space.window;
                let inside = |[x, y]: [i32; 2]| {
                    (left..left + wide).contains(&x) && (top - 14..top + high - 8).contains(&y)
                };
                for cloud in 0..clouds().len() {
                    space.along = space.hubs[cloud];
                    let out = space.stand(At::Cloud(cloud), 0.);
                    let sees = |galaxy: &usize| {
                        let sun = space.sun(*galaxy);
                        inside(space.seen(&out, sun)) && !space.is_covered(&out, sun)
                    };
                    let seen: Vec<usize> = (0..galaxies().len()).filter(sees).collect();
                    let here = clouds()[cloud].galaxies.clone();
                    let end = (here.end + 1).min(galaxies().len());
                    let name = format!("{cloud} at {width} x {height}");
                    assert_eq!(seen, (here.start..end).collect::<Vec<_>>(), "{name}");
                    // Free play and the weekly planet are where they are in the first one.
                    let own = space.own().map(|sun| space.seen(&out, sun));
                    assert!(own.iter().all(|sun| inside(*sun)), "{name}");
                    let first = space.stand(At::Cloud(0), 0.);
                    space.along = [0.; 2];
                    assert_eq!(own, space.own().map(|sun| space.seen(&first, sun)), "{name}");
                }
            }
        });
    }
}
