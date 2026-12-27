//! Milliseconds for a picture and each of its steps, beside the most it may take. `cargo x times` runs it here and, as
//! a browser would, under Node.
#![allow(unsafe_code)]

#[allow(dead_code)]
#[path = "../tests/load/mod.rs"]
mod load;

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
/// The most for each planet, whole and near: here, then in the browser build.
const MOST: [[[f64; 2]; 4]; 2] =
    [[[3., 4.], [4., 5.], [5., 5.], [5., 7.]], [[4.5, 6.], [6., 7.5], [7., 8.], [7., 10.]]];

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
    let most = MOST[usize::from(cfg!(target_arch = "wasm32"))];
    for ((n, mesh), most) in PLANETS.into_iter().zip(most) {
        let world = load::world(mesh);
        for ((zoom, view), most) in [(0., "whole"), (1., "near ")].into_iter().zip(most) {
            let line = report(&world, zoom, most);
            outside::say(&format!("n{n} {view} {line}"));
        }
    }
}

type Steps = Vec<(&'static str, f64)>;

/// The shortest time that each step took in all rounds.
fn best(painter: &mut Painter, scene: &Scene, only_glow: bool) -> Steps {
    let round = || {
        let mut last = outside::now();
        let mut spent = Vec::new();
        let done = |step| {
            let now = outside::now();
            spent.push((step, now - last));
            last = now;
        };
        std::hint::black_box(painter.draw_timed(scene, only_glow, done));
        spent
    };
    let shorter = |a: Steps, b: Steps| a.iter().zip(b).map(|(a, b)| (a.0, a.1.min(b.1))).collect();
    std::iter::repeat_with(round).take(ROUNDS).reduce(shorter).unwrap_or_default()
}

fn sum(steps: &Steps) -> f64 {
    steps.iter().map(|step| step.1).sum()
}

fn report(world: &load::World, zoom: f64, most: f64) -> String {
    let [a, b, c] = &world.layers;
    let mut painter = Painter::default();
    let mut detail = Detail::new(world.planet.tiles.len());
    let mut steps = Steps::new();
    let (mut whole, mut glow) = (Vec::new(), 0.);
    for turn in 0..TURNS {
        let view = View { lon: turn as f64 * 360. / TURNS as f64, lat: 20., zoom };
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
        let shortest = best(&mut painter, &scene, false);
        glow += sum(&best(&mut painter, &scene, true)) / TURNS as f64;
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
        "{usual:5.2} ms, worst {:5.2}, most {most:4.1} {word:8} |{steps} | glow alone {glow:.2}",
        whole[TURNS - 1]
    )
}
