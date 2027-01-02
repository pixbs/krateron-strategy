//! Each gesture that the maps of a phone know.

use planet::{Camera, Control, Frame, Vec3, View};

const R: f32 = 108.;
const STEP: f64 = 1. / 60.;
const FRAME: Frame = Frame { width: 195, height: 422, above: 80., below: 110., point: 2. };

fn new(zoom: f64) -> Control {
    Control::new(View { zoom, ..View::default() }, R, FRAME)
}

fn ground(control: &Control, x: f32, y: f32) -> Vec3 {
    Camera::new(control.view(), R, FRAME, None).under(x, y, R).expect("the planet lies there")
}

fn wait(control: &mut Control, seconds: f64) {
    (0..(seconds / STEP).round() as usize).for_each(|_| _ = control.step(STEP));
}

fn tap(control: &mut Control, x: f32, y: f32) -> Option<[i32; 2]> {
    control.press(1, x, y, true);
    wait(control, 0.05);
    control.release(1)
}

fn stays(control: &Control, before: Vec3, x: f32, y: f32) {
    let off = (ground(control, x, y) - before).length() * R;
    assert!(off < 1.5, "the ground goes by {off}");
}

/// How far north is turned away from above.
fn leans(control: &Control) -> f32 {
    let camera = Camera::new(control.view(), R, FRAME, None);
    camera.right.y.atan2(camera.up.y).to_degrees()
}

#[test]
fn a_tap_is_a_tap_at_once() {
    let mut control = new(0.5);
    assert_eq!(tap(&mut control, 90., 200.), Some([90, 200]));
    wait(&mut control, 1.);
    assert!(!control.moves(), "it sleeps again");
}

#[test]
fn a_double_tap_comes_nearer_and_is_one_tap() {
    let mut control = new(0.3);
    let before = ground(&control, 110., 190.);
    assert!(tap(&mut control, 110., 190.).is_some());
    wait(&mut control, 0.1);
    assert_eq!(tap(&mut control, 112., 191.), None);
    wait(&mut control, 1.);
    assert!(control.view().zoom > 0.6, "{}", control.view().zoom);
    stays(&control, before, 111., 190.5);
}

#[test]
fn slow_or_distant_taps_are_two_taps() {
    let mut control = new(0.3);
    tap(&mut control, 110., 190.);
    wait(&mut control, 0.5);
    assert!(tap(&mut control, 110., 190.).is_some());
    wait(&mut control, 0.1);
    assert!(tap(&mut control, 133., 190.).is_some(), "the next tile");
    assert_eq!(control.view().zoom, 0.3);
}

#[test]
fn a_double_tap_that_slides_zooms_both_ways() {
    for way in [1., -1.] {
        let mut control = new(0.6);
        let before = ground(&control, 100., 200.);
        tap(&mut control, 100., 200.);
        wait(&mut control, 0.1);
        control.press(1, 100., 200., true);
        for i in 1..=40 {
            control.shift(1, 100., 200. + way * i as f32);
            control.step(STEP);
        }
        assert_eq!(control.release(1), None);
        let zoom = control.view().zoom;
        assert!((zoom - 0.6) * f64::from(way) > 0.2, "{way}: {zoom}");
        stays(&control, before, 100., 200.);
        wait(&mut control, 1.);
        assert_eq!(control.view().zoom, zoom, "no swing after it");
    }
}

#[test]
fn a_tap_of_two_fingers_goes_out() {
    let mut control = new(1.);
    control.press(1, 70., 200., true);
    wait(&mut control, 0.03);
    control.press(2, 130., 200., true);
    wait(&mut control, 0.08);
    control.release(1);
    wait(&mut control, 0.02);
    assert_eq!(control.release(2), None);
    wait(&mut control, 1.);
    assert!(control.view().zoom < 0.7, "{}", control.view().zoom);
}

#[test]
fn two_fingers_pinch_twist_and_drag_at_once() {
    let mut control = new(0.3);
    let before = ground(&control, 100., 200.);
    control.press(1, 80., 200., true);
    control.press(2, 120., 200., true);
    for i in 0..=40 {
        let (far, angle) = (20. + i as f32 * 0.5, i as f32 / 40. * 1.2);
        let (x, y) = (far * angle.cos(), far * angle.sin());
        let (a, b) = (100. + i as f32 * 0.4, 200. + i as f32 * 0.3);
        control.shift(1, a - x, b - y);
        control.shift(2, a + x, b + y);
        control.step(STEP);
    }
    assert!(control.view().zoom > 0.8, "{}", control.view().zoom);
    assert!(leans(&control).abs() > 45., "{}", leans(&control));
    stays(&control, before, 116., 212.);
    control.release(1);
    control.release(2);
    let rests = control.view();
    wait(&mut control, 1.);
    assert_eq!(control.view(), rests, "what was turned stays");
}

#[test]
fn who_only_pinches_does_not_twist() {
    let mut control = new(0.3);
    control.press(1, 80., 200., true);
    control.press(2, 120., 200., true);
    for i in 1..=20 {
        control.shift(2, 120. + i as f32, 200. + i as f32 * 0.2);
        control.step(STEP);
    }
    assert!(control.view().zoom > 0.4 && leans(&control).abs() < 1., "{}", leans(&control));
}

#[test]
fn a_finger_stops_the_swing_and_that_is_no_tap() {
    let mut control = new(0.5);
    control.press(1, 60., 200., true);
    for i in 1..=12 {
        control.shift(1, 60. + 5. * i as f32, 200.);
        control.step(STEP);
    }
    control.release(1);
    let before = control.view().lon;
    wait(&mut control, 0.1);
    assert!((control.view().lon - before).abs() > 2.);
    assert_eq!(tap(&mut control, 100., 200.), None, "it only stops");
    let rests = control.view();
    wait(&mut control, 0.5);
    assert_eq!(control.view(), rests);
}
