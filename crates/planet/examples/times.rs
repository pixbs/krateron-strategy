//! Milliseconds for a picture and each of its steps: `cargo run --release -p planet --example times`.
#[allow(dead_code)]
#[path = "../tests/load/mod.rs"]
mod load;

use std::time::Instant;

use planet::*;

/// Views around the whole planet, each drawn once.
const TURNS: usize = 60;

fn main() {
    let folder = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/scenes"));
    for n in [2, 3, 4, 6] {
        let world =
            load::world(&std::fs::read(folder.join(format!("{n}.mesh"))).expect("a mesh of the original"));
        for (width, height) in [(480, 300), (260, 563)] {
            for zoom in [0., 1.] {
                report(&world, Frame { width, height, above: 0., below: 0. }, zoom, n);
            }
        }
    }
}

fn report(world: &load::World, frame: Frame, zoom: f64, n: usize) {
    let mut painter = Painter::default();
    let mut detail = Detail::new(world.planet.tiles.len());
    let [a, b, c] = &world.layers;
    let mut steps: Vec<(&str, f64)> = Vec::new();
    let mut whole = Vec::new();
    for turn in 0..TURNS {
        let view = View { lon: turn as f64 * 360. / TURNS as f64, lat: 20., zoom };
        let camera = Camera::new(view, world.planet.radius, frame, None);
        detail.follow(&camera, &world.planet, false);
        let scene = Scene {
            planet: &world.planet,
            layers: [a, b, c],
            camera: &camera,
            detail: &detail,
            time: turn as f32,
            glow: true,
        };
        let start = Instant::now();
        let mut last = start;
        let picture = painter.draw_timed(&scene, |step| {
            let spent = last.elapsed().as_secs_f64() * 1000. / TURNS as f64;
            match steps.iter_mut().find(|s| s.0 == step) {
                Some(s) => s.1 += spent,
                None => steps.push((step, spent)),
            }
            last = Instant::now();
        });
        std::hint::black_box(picture);
        whole.push(start.elapsed().as_secs_f64() * 1000.);
    }
    whole.sort_by(f64::total_cmp);
    print!(
        "n{n} {:3}x{:3} zoom {zoom}  {:5.2} ms, worst {:5.2} |",
        frame.width,
        frame.height,
        whole[TURNS / 2],
        whole[TURNS - 1]
    );
    for (step, spent) in steps {
        print!(" {step} {spent:.2}");
    }
    println!();
}
