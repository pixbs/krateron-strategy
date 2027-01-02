//! What hands do with the planet, seen through the camera.

#[allow(dead_code)]
mod load;

use planet::build::sphere::{radius, sphere};
use planet::{Camera, Control, Detail, Frame, Painter, Scene, Vec3, View};

const PHONE: Frame = Frame { width: 390, height: 844, above: 80., below: 180., point: 2. };

fn open(n: usize, view: View) -> Control {
    Control::new(view, radius(n) as f32, PHONE)
}

fn camera(n: usize, control: &Control) -> Camera {
    Camera::new(control.view(), radius(n) as f32, PHONE, None)
}

/// The ground under a place, in units from the middle of the planet.
fn under(n: usize, control: &Control, [x, y]: [f32; 2]) -> Option<Vec3> {
    let radius = radius(n) as f32;
    camera(n, control).under(x, y, radius).map(|up| up * radius)
}

/// The middle of what is free.
const MIDDLE: [f32; 2] = [195., 372.];

/// The middle, and tiles around it: a tile is 11 units from its middle to a corner.
fn spots(n: usize, control: &Control) -> [[f32; 2]; 5] {
    let unit = camera(n, control).stride[1] as f32 * if n == 2 { 0.6 } else { 1. };
    let [left, top] = MIDDLE;
    [[0., 5.], [-18., -5.], [4., -10.], [-12., 19.], [16., 17.]]
        .map(|[x, y]| [left + x * unit, top + y * unit])
}

fn drag(control: &mut Control, a: [f32; 2], b: [f32; 2], steps: usize, seconds: f64) {
    control.press(1, a[0], a[1], true);
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        control.shift(1, a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
        control.step(seconds / steps as f64);
    }
}

/// Until nothing moves; the seconds it took.
fn settle(control: &mut Control, rate: f64) -> f64 {
    let mut seconds = 0.;
    while control.moves() {
        control.step(1. / rate);
        seconds += 1. / rate;
        assert!(seconds < 3., "it never stops");
    }
    seconds
}

#[test]
fn the_ground_stays_under_the_finger() {
    for n in 2..=6 {
        for zoom in [0., 0.25, 0.5, 0.75, 1.] {
            for (lat, roll) in
                [(-90., 0.), (-75., 30.), (-50., 180.), (0., 0.), (50., -90.), (75., 0.), (90., 0.)]
            {
                let start = || open(n, View { lon: 170., lat, zoom, roll });
                let spots = spots(n, &start());
                for (a, b) in spots.iter().flat_map(|a| spots.iter().map(move |b| (*a, *b))) {
                    let mut control = start();
                    let held = under(n, &control, a).unwrap();
                    drag(&mut control, a, b, 30, 0.5);
                    let off = (under(n, &control, b).unwrap() - held).length();
                    assert!(
                        off < 2.,
                        "size {n}, zoom {zoom}, latitude {lat}, {a:?} to {b:?}: {off} units off"
                    );
                }
            }
        }
    }
}

/// In pixels of the picture, with every step of the way.
#[test]
fn a_drag_goes_over_each_pole_and_the_ground_stays_under_the_finger() {
    for (zoom, way) in [0., 0.5, 1.].into_iter().flat_map(|zoom| [(zoom, 1.), (zoom, -1.)]) {
        let mut control = open(6, View::default());
        let scale = camera(6, &open(6, View { zoom, ..View::default() })).scale;
        // So far before the pole that half of the drag ends there.
        let (before, up) = (60. / (radius(6) as f32 * scale)).sin_cos();
        control.jump(control.upright(Vec3::new(0., up * way, before), zoom));
        let mut is_over = false;
        let ground = |control: &Control, [x, y]: [f32; 2]| control.ground([x.into(), y.into()]).unwrap();
        control.press(1, MIDDLE[0], MIDDLE[1] - 60. * way, true);
        let held = ground(&control, [MIDDLE[0], MIDDLE[1] - 60. * way]);
        for i in 1..=120 {
            let to = [MIDDLE[0] + i as f32 * 0.2, MIDDLE[1] + (i as f32 - 60.) * way];
            control.shift(1, to[0], to[1]);
            control.step(1. / 60.);
            let off = (ground(&control, to) - held).length() * radius(6) as f32 * scale;
            // Until it has gone ten points it may still be a tap.
            assert!(off < 1. || i < 6, "zoom {zoom}, {way}, step {i}: {off} pixels off");
            // It began on this side of the pole.
            is_over |= ground(&control, MIDDLE).z < 0.;
        }
        assert!(is_over, "zoom {zoom}, {way}: {:?}", control.view());
    }
}

#[test]
fn the_ground_between_two_fingers_and_under_the_wheel_stays() {
    for n in 2..=6 {
        let start = || open(n, View { lon: 20., lat: 10., zoom: 0.3, roll: 0. });
        let at = spots(n, &start())[4];
        let held = under(n, &start(), at).unwrap();
        let mut pinch = start();
        pinch.press(1, at[0] - 40., at[1], true);
        pinch.press(2, at[0] + 40., at[1], true);
        for i in 1..=20 {
            pinch.shift(1, at[0] - 40. - i as f32, at[1]);
            pinch.shift(2, at[0] + 40. + i as f32, at[1]);
        }
        let mut wheel = start();
        wheel.wheel(at[0], at[1], 2.);
        settle(&mut wheel, 60.);
        for (control, what) in [(pinch, "fingers"), (wheel, "wheel")] {
            assert!(control.view().zoom > 0.5, "size {n}, {what}: {:?}", control.view());
            let off = (under(n, &control, at).unwrap() - held).length();
            assert!(off < 2., "size {n}, {what}: {off} units off");
        }
    }
}

#[test]
fn nearer_only_makes_the_planet_larger() {
    for n in 2..=6 {
        let control = open(n, View::default());
        let see = |part: f64| camera(n, &open(n, View { zoom: control.most() * part, ..View::default() }));
        let near = camera(n, &open(n, View { zoom: 1., ..View::default() }));
        let mut last = see(0.);
        // Near is 3 pixels to a unit, and more on a small planet that nearly fits whole.
        let nearest = see(1.).scale;
        assert!(
            nearest > 8.99 && nearest / near.scale < 3.01 && near.scale / last.scale > 1.49,
            "{n}: {nearest}"
        );
        for step in 0..=300 {
            let camera = see(f64::from(step) / 300.);
            assert!(camera.scale >= last.scale && camera.scale < last.scale * 1.02, "size {n}, step {step}");
            assert_eq!(camera.toward, last.toward, "no tilt");
            // The middle of what is free goes up over the planet, from its middle to the spot, without a jump.
            let up = camera.under(MIDDLE[0], MIDDLE[1], radius(n) as f32).unwrap();
            let rises = f64::from(up.dot(camera.up).asin()).to_degrees();
            assert!((rises - camera.rises).abs() < 0.5, "size {n}, step {step}: {rises}");
            assert!(camera.rises >= last.rises && camera.rises < last.rises + 1., "size {n}, step {step}");
            last = camera;
        }
        assert_eq!((see(0.).rises, see(0.).shift, near.rises), (0., 50., last.rises));
    }
}

#[test]
fn a_tap_hits_the_tile_under_the_finger_at_every_zoom() {
    let world = load::world(include_bytes!("scenes/4.mesh"));
    let [a, b, c] = &world.layers;
    for part in [0., 0.25, 0.5, 0.75, 1.] {
        let mut control = open(4, View { lon: 30., lat: 20., ..View::default() });
        control.still = true;
        control.wheel(195., 372., (6. * control.most() * part) as f32);
        let camera = camera(4, &control);
        let mut detail = Detail::new(world.planet.tiles.len());
        detail.follow(&camera, &world.planet, false);
        let mut painter = Painter::default();
        let layers = [a, b, c];
        let scene =
            Scene { planet: &world.planet, layers, camera: &camera, detail: &detail, time: 0., glow: false };
        painter.draw(&scene);
        let (mut hits, mut hidden) = (0, 0);
        for (id, tile) in world.planet.tiles.iter().enumerate() {
            let way = tile.up * world.planet.radius - camera.eye;
            let near = -camera.focal / way.dot(camera.toward);
            let x = 195. + way.dot(camera.right) * near;
            let y = 422. - way.dot(camera.up) * near - camera.shift;
            if tile.up.dot(way.unit()) < -0.3 && (0. ..390.).contains(&x) && (0. ..844.).contains(&y) {
                let hit = painter.pick(x as i32, y as i32) == Some(id as u16);
                *if hit { &mut hits } else { &mut hidden } += 1;
            }
        }
        // What stands high hides the ground behind it.
        assert!(hits > 3 && hidden * 10 <= hits, "{part} of the way: {hits} tiles, {hidden} not");
    }
}

#[test]
fn a_swing_is_the_same_at_60_and_120_pictures() {
    let swing = |rate: f64| {
        let mut control = open(4, View::default());
        drag(&mut control, [150., 372.], [240., 372.], (0.2 * rate) as usize, 0.2);
        let left = control.view();
        control.release(1);
        let seconds = settle(&mut control, rate);
        (left.lon - control.view().lon, seconds)
    };
    let ((far, seconds), (far_too, seconds_too)) = (swing(60.), swing(120.));
    assert!(far > 20., "{far}");
    assert!((0.7..1.5).contains(&seconds), "{seconds}");
    assert!((far - far_too).abs() < 0.03 * far, "{far} and {far_too} degrees");
    assert!((seconds - seconds_too).abs() < 0.05, "{seconds} and {seconds_too}");
}

#[test]
fn a_flight_shows_both_bases() {
    for n in 2..=6 {
        for zoom in [0., 1.] {
            for turn in 0..8 {
                // two places 100 degrees apart, the first at the back
                let (s, c) = (f32::to_radians(45. * turn as f32)).sin_cos();
                let (far, near) = (f32::to_radians(100.)).sin_cos();
                let bases = [Vec3::new(0., 0., -1.), Vec3::new(far * s, far * c, -near)];
                let mut control = open(n, View { lon: 10., lat: 5., zoom, roll: 0. });
                control.fly_to(&bases);
                let mut jump = open(n, View { lon: 10., lat: 5., zoom, roll: 0. });
                jump.still = true;
                jump.fly_to(&bases);
                let seconds = settle(&mut control, 60.);
                assert_eq!(control.view(), jump.view());
                assert!(seconds < 1.3);
                let camera = camera(n, &control);
                let sky = |up: Vec3| up.dot((camera.eye - up * radius(n) as f32).unit());
                for base in bases {
                    assert!(sky(base) > 0.15, "size {n}, zoom {zoom}, turn {turn}: {:?}", control.view());
                }
                control.fly_to(&bases);
                assert!(!control.moves(), "what is in sight needs no flight");
            }
        }
    }
}

#[test]
fn a_flight_to_a_place_brings_it_to_the_middle() {
    for (n, zoom) in [(2, 0.), (4, 0.), (6, 0.45), (6, 1.)] {
        for tile in sphere(n).iter().filter(|t| t.ground.up[1].abs() < 0.7) {
            let up = Vec3::new(tile.ground.up[0] as f32, tile.ground.up[1] as f32, tile.ground.up[2] as f32);
            let mut control = open(n, View { lon: 20., lat: 10., ..View::default() });
            control.fly(control.facing(control.view(), up, zoom));
            settle(&mut control, 60.);
            let middle = under(n, &control, MIDDLE).expect("the planet lies in the middle");
            let apart = (middle - up * radius(n) as f32).length();
            assert!(apart < 1. && control.view().zoom == zoom, "n = {n}, tile {}: {apart}", tile.id);
        }
    }
}

#[test]
fn a_tap_on_a_tower_gives_the_tile_it_stands_on() {
    let world = load::world(include_bytes!("scenes/2.mesh"));
    let shot = load::shot(include_bytes!("scenes/2-close.view"));
    let [ground, sea, top] = &world.layers;
    let layers = [ground, sea, top];
    let (planet, frame) = (&world.planet, Frame { point: 1., ..shot.frame });
    let camera = Camera::new(shot.view, planet.radius, frame, None);
    let mut detail = Detail::new(planet.tiles.len());
    detail.follow(&camera, planet, false);
    let mut painter = Painter::default();
    painter.draw(&Scene { planet, layers, camera: &camera, detail: &detail, time: 0., glow: false });

    let mut control = Control::new(shot.view, planet.radius, frame);
    let tiles = sphere(2);
    let mut towers = 0;
    for y in (0..frame.height).step_by(4) {
        for x in (0..frame.width).step_by(4) {
            let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
            control.press(1, x, y, true);
            control.shift(1, x + 6., y - 6.);
            let [i, j] = control.release(1).expect("a finger that moved 8 points");
            control.cancel(1); // no double tap
            let (Some(tile), Some(behind)) = (painter.pick(i, j), camera.under(x, y, planet.radius)) else {
                continue;
            };
            let nearest = tiles.iter().max_by(|a, b| {
                let close = |t: &planet::build::sphere::Tile| planet.tiles[t.id].up.dot(behind);
                close(a).total_cmp(&close(b))
            });
            // the ground behind the tower is that of the tile it hides
            let nearest = nearest.unwrap();
            if nearest.id != usize::from(tile) {
                // at the rim it is as high as two tiles
                let close = |id: &usize| *id == usize::from(tile) || tiles[*id].beside.contains(&tile.into());
                assert!(nearest.beside.iter().any(close), "{tile} hides {}", nearest.id);
                towers += 1;
            }
        }
    }
    assert!(towers > 50, "{towers}");
    assert_eq!(control.view(), shot.view, "taps do not turn the planet");

    control.press(1, 100., 100., false);
    control.shift(1, 106., 100.);
    assert_eq!(control.release(1), None, "a mouse that moved 6 points");
}
