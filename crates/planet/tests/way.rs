//! SKETCH: how far the ground slips from a finger, and how fast the picture turns, over a pole.
use planet::{Camera, Control, Frame, Vec3, View, turn};
use std::sync::atomic::Ordering::Relaxed;

const R: f32 = 108.;
fn frame() -> Frame {
    Frame { width: 195, height: 422, above: 80., below: 110., point: 2. }
}
fn ground(v: View, x: f32, y: f32) -> Option<Vec3> {
    Camera::new(v, R, frame(), None).under(x, y, R)
}
#[test]
fn over_the_pole() {
    for free in [false, true] {
        turn::FREE.store(free, Relaxed);
        for zoom in [0., 1.] {
            for (start, dx, dy) in [(40., 0., 1.5), (60., 0.7, 1.5), (40., 2., 0.), (70., 2., 0.2)] {
                let mut c = Control::new(View::default(), R, frame());
                let at = [20_f64, start].map(f64::to_radians);
                let up = [at[1].cos() * at[0].sin(), at[1].sin(), at[1].cos() * at[0].cos()].map(|v| v as f32);
                c.jump(c.upright(Vec3::new(up[0], up[1], up[2]), zoom));
                let (mut slip, mut fast, mut x, mut y) = (0_f32, 0_f64, 60_f32, 150_f32);
                c.press(1, x, y, true);
                let held = ground(c.view(), x, y);
                let mut before = turn::of(c.view());
                let mut tilts = Vec::new();
                for i in 0..45 {
                    (x, y) = (x + dx, y + dy);
                    c.shift(1, x, y);
                    c.step(1. / 60.);
                    if let (Some(a), Some(b)) = (held, ground(c.view(), x, y)) {
                        slip = slip.max((a - b).length() * R);
                    }
                    let now = turn::of(c.view());
                    if i > 6 {
                        fast = fast.max(turn::long(turn::way(before, now)).to_degrees() * 60.);
                    }
                    before = now;
                    if i % 8 == 0 {
                        tilts.push(c.tilt().round());
                    }
                }
                c.release(1);
                let (mut loose, mut frames) = (0_f64, 0);
                while c.moves() && frames < 400 {
                    c.step(1. / 60.);
                    frames += 1;
                    let now = turn::of(c.view());
                    loose = loose.max(turn::long(turn::way(before, now)).to_degrees() * 60.);
                    before = now;
                }
                println!("{} zoom {zoom} from {start} by {dx},{dy}: slip {slip:.1}, held {fast:.0}/s, tilts {tilts:?}, after {loose:.0}/s in {frames}, rests {:.1}", if free { "B" } else { "A" }, c.tilt());
            }
        }
    }
}
