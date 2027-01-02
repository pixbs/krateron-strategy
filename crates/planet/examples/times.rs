//! Milliseconds for a picture and each of its steps, beside the most it may take. `cargo x times` runs it here and, as
//! a browser would, under Node.
#![allow(unsafe_code)]

#[allow(dead_code)]
#[path = "../tests/load/mod.rs"]
mod load;

use planet::build::acts::Acts;
use planet::build::materials::materials;
use planet::build::mesh::Maker;
use planet::build::units::squads;
use planet::build::world::{Kind, Looks, Pose, Race, Stand, Unit, World};
use planet::*;

/// Views around the whole planet.
const TURNS: usize = 30;
/// Each view is drawn so often, and the best time counts: others work on the machine, too.
const ROUNDS: usize = 5;
const FRAME: Frame = Frame { width: 260, height: 563, above: 0., below: 0., point: 2. };

const PLANETS: [(usize, &[u8]); 4] = [
    (2, include_bytes!("../tests/scenes/2.mesh")),
    (3, include_bytes!("../tests/scenes/3.mesh")),
    (4, include_bytes!("../tests/scenes/4.mesh")),
    (6, include_bytes!("../tests/scenes/6.mesh")),
];
/// The most for each planet, whole, near and nearest: here, then in the browser build.
const MOST: [[[f64; 3]; 4]; 2] = [
    [[3., 4., 5.], [4., 5., 6.], [5., 5., 7.], [5., 7., 8.]],
    [[4.5, 6., 7.5], [6., 7.5, 9.], [7., 8., 10.], [7., 10., 12.]],
];

/// The most for six high towers and the squads near, all land built on, the worst that a match shows: here, then in the
/// browser build.
const WORST: [f64; 2] = [14., 20.];

#[cfg(not(target_arch = "wasm32"))]
mod outside {
    use std::sync::LazyLock;
    use std::time::Instant;

    pub fn now() -> f64 {
        static START: LazyLock<Instant> = LazyLock::new(Instant::now);
        START.elapsed().as_secs_f64() * 1000.
    }

    pub fn say(line: &str) {
        println!("{line}");
    }
}

/// `crates/x/src/times.rs` holds the other side.
#[cfg(target_arch = "wasm32")]
mod outside {
    #[link(wasm_import_module = "node")]
    unsafe extern "C" {
        pub safe fn now() -> f64;
        safe fn print(text: *const u8, length: usize);
    }

    pub fn say(line: &str) {
        print(line.as_ptr(), line.len());
    }
}

fn main() {
    let browser = usize::from(cfg!(target_arch = "wasm32"));
    let (most, worst) = (MOST[browser], WORST[browser]);
    for ((n, mesh), most) in PLANETS.into_iter().zip(most) {
        let world = load::world(mesh);
        let nearest = Control::new(View::default(), world.planet.radius, FRAME).most();
        let zooms = [(0., "whole  "), (1., "near   "), (nearest, "nearest")];
        for ((zoom, view), most) in zooms.into_iter().zip(most) {
            let line = report(&world, zoom, most, |turn| [turn * 360., 20.]);
            outside::say(&format!("n{n} {view} {line}"));
        }
    }
    let breathe = |world: &World, maker: &mut Maker, time: f32| {
        squads(world, maker, &Acts::default().stances(world, Some(time), true));
    };
    let state = manned();
    let world = crowd(&state, |world, maker| breathe(world, maker, 0.));
    for ((zoom, view), most) in [(0., "whole"), (1., "near ")].into_iter().zip(most[2]) {
        let line = report(&world, zoom, most, |turn| [10. * turn - 5., -5.]);
        outside::say(&format!("n4 {view} {UNITS} squads {line}"));
    }
    let mut maker = Maker::default();
    let build = |picture: usize| {
        let before = outside::now();
        maker.clear();
        breathe(&state, &mut maker, picture as f32 / 12.);
        std::hint::black_box(&maker.mesh);
        outside::now() - before
    };
    let shortest = (0..TURNS * ROUNDS).map(build).fold(f64::INFINITY, f64::min);
    outside::say(&format!("n4 {UNITS} squads built again as they breathe: {shortest:.2} ms"));
    let mut races = Race::ALL.map(|(name, race)| (name, full(race)));
    for (zoom, view) in [(0., "whole"), (1., "near ")] {
        let around = |turn| [turn * 360., 20.];
        outside::say(&format!("n4 {view} all land built on {}", compare(&mut races, zoom, around)));
    }
    for (name, race) in Race::ALL {
        let [moves, whole] = turning(race);
        let word = if moves > whole || whole > worst { "TOO SLOW" } else { "" };
        outside::say(&format!(
            "n4 near  6 towers and {UNITS} squads, {name}: move {moves:.2}, whole {whole:.2}, most {worst:4.1} {word}"
        ));
    }
    let [rest, whole] = storm();
    let word = if rest > whole { "TOO SLOW" } else { "" };
    outside::say(&format!("n4 whole storm of the tether: at rest {rest:.2}, whole {whole:.2} {word}"));
    for (name, home) in [("ice", Home::ICE), ("lava", Home::LAVA), ("moor", Home::MOOR)] {
        for (zoom, view) in [(0., "whole"), (1., "near ")] {
            let [without, fog] = fogged(home, zoom);
            let word = if (0..2).any(|k| fog[k] > without[k] + CLOUDS) { "TOO SLOW" } else { "" };
            outside::say(&format!(
                "n4 {view} fog on {name}: turns {:.2}, without {:.2}; rests {:.2}, without {:.2} {word}",
                fog[0], without[0], fog[1], without[1]
            ));
        }
    }
    // the limit for each race: a fifth more than basalt
    let mut races = Race::ALL.map(|(name, race)| (name, squad_of(race)));
    for (zoom, view) in [(0., "whole"), (1., "near ")] {
        let front = |turn| [10. * turn - 5., -5.];
        outside::say(&format!("n4 {view} {UNITS} squads {}", compare(&mut races, zoom, front)));
        outside::say(&format!("n4 {view} {UNITS} squads breathe {}", breathing(&mut races, zoom, front)));
    }
}

/// A picture with fog may take so much longer than the same without.
const CLOUDS: f64 = 1.;

/// Milliseconds without fog and with it, three tiles of four under clouds: for a picture of another view, and for one in
/// which nothing but the clouds move.
fn fogged(home: Home, zoom: f64) -> [[f64; 2]; 2] {
    let state = manned();
    let stand = |site: &build::world::Site| Stand { kind: site.kind, side: site.side, unit: site.unit };
    let mut globes = [false, true].map(|fog| {
        let stands: Vec<Stand> = state.sites.iter().map(stand).collect();
        let mut globe = Globe::at_home(home, 4, stands, Looks::default());
        let known = |id: usize| match globe.up(id).z {
            z if z > 0.93 => Known::Now,
            z if z > 0.85 => Known::Before,
            _ => Known::Never,
        };
        let tiles: Vec<Known> = (0..state.sites.len()).map(known).collect();
        globe.veil(if fog { &tiles } else { &[] });
        globe
    });
    let mut spent = [[0.; 2]; 2];
    for turn in 0..TURNS {
        let view = |aside: f64| View { lon: 10. * turn as f64 - 145. + aside, lat: -5., zoom, roll: 0. };
        let mut best = [[f64::MAX; 2]; 2];
        for beat in 0..ROUNDS {
            for (globe, best) in globes.iter_mut().zip(&mut best) {
                let time = beat as f32 / 6.;
                globe.paint(view(2.), FRAME, time, true, false);
                for (rests, best) in best.iter_mut().enumerate() {
                    let start = outside::now();
                    std::hint::black_box(globe.paint(
                        view(0.),
                        FRAME,
                        time + 0.08 * rests as f32,
                        true,
                        false,
                    ));
                    *best = best.min(outside::now() - start);
                }
            }
        }
        for (spent, best) in spent.iter_mut().flatten().zip(best.iter().flatten()) {
            *spent += best / TURNS as f64;
        }
    }
    spent
}

/// Six high towers side by side among the squads, panels on all other land.
fn towered(race: Race) -> Globe {
    let state = manned();
    let mut left = 6;
    let stand = |site: &build::world::Site| {
        let tower = site.unit.is_some() && left > 0;
        left -= i32::from(tower);
        let kind = match site.kind {
            _ if tower => Kind::Tower { high: true },
            Kind::Sea => Kind::Sea,
            _ => Kind::Panels,
        };
        Stand { kind, side: site.side.max(1), unit: site.unit }
    };
    Globe::of(4, state.sites.iter().map(stand).collect(), [race; 4])
}

/// Milliseconds for a picture in which only the wind of the tether moves something, and for one in which the planet
/// turns too. A quarter of the land is wood, more than on any planet of the game.
fn storm() -> [f64; 2] {
    let stands: Vec<Stand> = manned()
        .sites
        .iter()
        .enumerate()
        .map(|(id, site)| match site.kind {
            Kind::Sea => Stand { kind: Kind::Sea, side: 0, unit: None },
            _ => Stand {
                kind: if id.is_multiple_of(4) { Kind::Spires } else { Kind::Empty },
                side: 0,
                unit: None,
            },
        })
        .collect();
    [0., 2.].map(|turns| {
        let mut globe = Globe::at_home(Home::MOOR, 4, stands.clone(), Looks::default());
        let picture = |beat: u8| {
            let view = View { lon: f64::from(beat % 2) * turns, lat: -5., ..View::default() };
            let start = outside::now();
            std::hint::black_box(globe.paint(view, FRAME, f32::from(beat) / 12., true, false));
            outside::now() - start
        };
        (0..60).map(picture).skip(3).fold(f64::MAX, f64::min)
    })
}

/// Milliseconds for a picture in which only the towers and the squads move, and for one in which the planet turns too.
fn turning(race: Race) -> [f64; 2] {
    let mut globe = towered(race);
    let mut best = [f64::MAX; 2];
    for beat in 0..60 {
        for (k, best) in best.iter_mut().enumerate() {
            // a little to the side everything is drawn anew
            let view = |aside: f64| View { lon: aside, lat: -5., zoom: 1., roll: 0. };
            globe.paint(view(k as f64 * 2.), FRAME, beat as f32 / 12., true, false);
            let start = outside::now();
            std::hint::black_box(globe.paint(view(0.), FRAME, (beat + 1) as f32 / 12., true, false));
            *best = best.min(outside::now() - start);
        }
    }
    best
}

/// The planet of size 4 with panels on all land that is empty.
fn full(race: Race) -> Globe {
    let state = load::state(include_str!("../tests/scenes/4.state"));
    let stand = |site: &build::world::Site| match site.kind {
        Kind::Empty => Stand { kind: Kind::Panels, side: site.side.max(1), unit: None },
        kind => Stand { kind, side: site.side, unit: None },
    };
    Globe::of(4, state.sites.iter().map(stand).collect(), [race; 4])
}

/// The squads of [`manned`] in the clothes of a race, on land where nothing is built.
fn squad_of(race: Race) -> Globe {
    let state = manned();
    let stand = |site: &build::world::Site| {
        let kind = if site.kind == Kind::Sea { Kind::Sea } else { Kind::Empty };
        Stand { kind, side: site.side.max(1), unit: site.unit }
    };
    Globe::of(4, state.sites.iter().map(stand).collect(), [race; 4])
}

/// Milliseconds for each race, measured in turns, and how much more than basalt that is.
fn compare<const N: usize>(
    races: &mut [(&str, Globe); N],
    zoom: f64,
    at: impl Fn(f64) -> [f64; 2],
) -> String {
    let mut spent = [[f64::MAX; TURNS]; N];
    for _ in 0..ROUNDS {
        for turn in 0..TURNS {
            let [lon, lat] = at(turn as f64 / TURNS as f64);
            let view = View { lon, lat, zoom, roll: 0. };
            for ((_, globe), spent) in races.iter_mut().zip(&mut spent) {
                let start = outside::now();
                std::hint::black_box(globe.paint(view, FRAME, turn as f32, true, true));
                spent[turn] = spent[turn].min(outside::now() - start);
            }
        }
    }
    beside(races, spent)
}

/// The same for the pictures of a view that does not change, with all that moves by itself.
fn breathing<const N: usize>(
    races: &mut [(&str, Globe); N],
    zoom: f64,
    at: impl Fn(f64) -> [f64; 2],
) -> String {
    let mut spent = [[f64::MAX; TURNS]; N];
    for turn in 0..TURNS {
        let [lon, lat] = at(turn as f64 / TURNS as f64);
        let view = View { lon, lat, zoom, roll: 0. };
        races.iter_mut().for_each(|(_, globe)| _ = globe.paint(view, FRAME, 0., true, true));
        // from the third picture on only the figures are drawn again
        for picture in 0..ROUNDS + 2 {
            let time = (turn * ROUNDS + picture) as f32 / 12.;
            for ((_, globe), spent) in races.iter_mut().zip(&mut spent) {
                let start = outside::now();
                std::hint::black_box(globe.paint(view, FRAME, time, true, false));
                if picture > 1 {
                    spent[turn] = spent[turn].min(outside::now() - start);
                }
            }
        }
    }
    beside(races, spent)
}

fn beside<const N: usize>(races: &[(&str, Globe); N], spent: [[f64; TURNS]; N]) -> String {
    let usual = spent.map(|spent| spent.iter().sum::<f64>() / TURNS as f64);
    let line = races
        .iter()
        .zip(usual)
        .map(|((name, _), spent)| format!("| {name} {spent:.2} {:+.0} % ", (spent / usual[0] - 1.) * 100.));
    line.collect()
}

/// So many units side by side, all in one picture: the most a match shows.
const UNITS: usize = 12;

/// The planet of size 4 with these units and no others.
fn manned() -> World {
    let mut state = load::state(include_str!("../tests/scenes/4.state"));
    let far = |id: &usize| (state.tiles[*id].ground.up[2] * -1e6) as i64;
    let mut open: Vec<usize> =
        (0..state.tiles.len()).filter(|id| state.sites[*id].kind != Kind::Sea).collect();
    open.sort_by_key(far);
    state.sites.iter_mut().for_each(|site| site.unit = None);
    for (i, id) in open.into_iter().take(UNITS).enumerate() {
        state.sites[id].unit = Some(Unit { rank: i as u8 % 3 + 1, pose: Pose::Ready });
    }
    state
}

fn crowd(state: &World, build: impl Fn(&World, &mut Maker)) -> load::World {
    let mut world = load::world(PLANETS[2].1);
    let mut maker = Maker::default();
    build(state, &mut maker);
    let (all, new) = (&mut world.layers[2], maker.mesh);
    let shift = all.points.len() as u32;
    all.points.extend(new.points);
    all.faces.extend(new.faces.into_iter().map(|face| Face { first: face.first + shift, ..face }));
    all.heads.extend(new.heads);
    world.planet.materials = materials();
    world
}

type Steps = Vec<(&'static str, f64)>;

/// The shortest time that each step took in all rounds.
fn best(painter: &mut Painter, scene: &Scene, fresh: Fresh) -> Steps {
    let round = || {
        let mut last = outside::now();
        let mut spent = Vec::new();
        let done = |step| {
            let now = outside::now();
            spent.push((step, now - last));
            last = now;
        };
        std::hint::black_box(painter.draw_timed(scene, fresh, done));
        spent
    };
    let shorter = |a: Steps, b: Steps| a.iter().zip(b).map(|(a, b)| (a.0, a.1.min(b.1))).collect();
    std::iter::repeat_with(round).take(ROUNDS).reduce(shorter).unwrap_or_default()
}

fn sum(steps: &Steps) -> f64 {
    steps.iter().map(|step| step.1).sum()
}

/// `at`: longitude and latitude for each part of the way through all views.
fn report(world: &load::World, zoom: f64, most: f64, at: impl Fn(f64) -> [f64; 2]) -> String {
    let [a, b, c] = &world.layers;
    let mut painter = Painter::default();
    let mut detail = Detail::new(world.planet.tiles.len());
    let mut steps = Steps::new();
    let (mut whole, mut glow, mut figures) = (Vec::new(), 0., 0.);
    for turn in 0..TURNS {
        let [lon, lat] = at(turn as f64 / TURNS as f64);
        let view = View { lon, lat, zoom, roll: 0. };
        let camera = Camera::new(view, world.planet.radius, FRAME, None);
        detail.follow(&camera, &world.planet, false);
        let scene = Scene {
            planet: &world.planet,
            layers: [a, b, c],
            camera: &camera,
            detail: &detail,
            time: turn as f32,
            glow: true,
        };
        let shortest = best(&mut painter, &scene, Fresh::All);
        glow += sum(&best(&mut painter, &scene, Fresh::Glow)) / TURNS as f64;
        figures += sum(&best(&mut painter, &scene, Fresh::Figures)) / TURNS as f64;
        whole.push(sum(&shortest));
        if steps.is_empty() {
            steps = shortest.iter().map(|step| (step.0, 0.)).collect();
        }
        steps.iter_mut().zip(shortest).for_each(|(all, step)| all.1 += step.1 / TURNS as f64);
    }
    whole.sort_by(f64::total_cmp);
    let usual = whole[TURNS / 2];
    let word = if usual > most { "TOO SLOW" } else { "" };
    let steps: String = steps.iter().map(|(step, spent)| format!(" {step} {spent:.2}")).collect();
    format!(
        "{usual:5.2} ms, worst {:5.2}, most {most:4.1} {word:8} |{steps} | glow alone {glow:.2}, figures alone {figures:.2}",
        whole[TURNS - 1]
    )
}
