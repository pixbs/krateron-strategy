//! SKETCH: each gesture that maps on a phone know.
use planet::{Camera, Control, Frame, Vec3, View, turn};

const R: f32 = 108.;
const T: f64 = 1. / 60.;
fn frame() -> Frame {
    Frame { width: 195, height: 422, above: 80., below: 110., point: 2. }
}
fn new(zoom: f64) -> Control {
    turn::FREE.store(true, std::sync::atomic::Ordering::Relaxed);
    Control::new(View { zoom, ..View::default() }, R, frame())
}
fn ground(c: &Control, x: f32, y: f32) -> Vec3 {
    Camera::new(c.view(), R, frame(), None).under(x, y, R).expect("the planet lies there")
}
fn wait(c: &mut Control, seconds: f64) {
    (0..(seconds / T).round() as usize).for_each(|_| drop(c.step(T)));
}
fn tap(c: &mut Control, x: f32, y: f32) -> Option<[i32; 2]> {
    c.press(1, x, y, true);
    wait(c, 0.05);
    c.release(1)
}
fn stays(c: &Control, before: Vec3, x: f32, y: f32) {
    let slip = (ground(c, x, y) - before).length() * R;
    assert!(slip < 1.5, "the ground slips by {slip}");
}

#[test]
fn a_tap_is_a_tap_at_once() {
    let mut c = new(0.5);
    assert_eq!(tap(&mut c, 90., 200.), Some([90, 200]));
    wait(&mut c, 1.);
    assert!(!c.moves(), "it sleeps again");
}
#[test]
fn a_double_tap_comes_nearer_where_it_is() {
    let mut c = new(0.3);
    let before = ground(&c, 110., 190.);
    tap(&mut c, 110., 190.);
    wait(&mut c, 0.1);
    assert_eq!(tap(&mut c, 112., 191.), None);
    wait(&mut c, 1.);
    assert!(c.view().zoom > 0.6, "{}", c.view().zoom);
    stays(&c, before, 111., 190.5);
}
#[test]
fn slow_or_distant_taps_are_two_taps() {
    let mut c = new(0.3);
    tap(&mut c, 110., 190.);
    wait(&mut c, 0.5);
    assert!(tap(&mut c, 110., 190.).is_some());
    wait(&mut c, 0.1);
    assert!(tap(&mut c, 133., 190.).is_some(), "the next tile");
    assert_eq!(c.view().zoom, 0.3);
}
#[test]
fn a_double_tap_that_slides_zooms_both_ways() {
    for (way, nearer) in [(1., true), (-1., false)] {
        let mut c = new(0.6);
        let before = ground(&c, 100., 200.);
        tap(&mut c, 100., 200.);
        wait(&mut c, 0.1);
        c.press(1, 100., 200., true);
        for i in 1..=40 {
            c.shift(1, 100., 200. + way * i as f32);
            c.step(T);
        }
        assert_eq!(c.release(1), None);
        let zoom = c.view().zoom;
        assert_eq!(zoom > 0.6, nearer, "{zoom}");
        assert!((zoom - 0.6).abs() > 0.2, "{zoom}");
        stays(&c, before, 100., 200.);
        wait(&mut c, 1.);
        assert_eq!(c.view().zoom, zoom, "no swing after it");
    }
}
#[test]
fn a_tap_of_two_fingers_goes_out() {
    let mut c = new(1.);
    c.press(1, 70., 200., true);
    wait(&mut c, 0.03);
    c.press(2, 130., 200., true);
    wait(&mut c, 0.08);
    c.release(1);
    wait(&mut c, 0.02);
    assert_eq!(c.release(2), None);
    wait(&mut c, 1.);
    assert!(c.view().zoom < 0.7, "{}", c.view().zoom);
}
#[test]
fn pinch_twist_and_two_fingers_that_drag() {
    let mut c = new(0.3);
    let before = ground(&c, 100., 200.);
    (c.press(1, 80., 200., true), c.press(2, 120., 200., true));
    for i in 0..=40 {
        let (far, angle) = (20. + i as f32 * 0.5, i as f32 / 40. * 1.2);
        let (x, y) = (far * angle.cos(), far * angle.sin());
        let (a, b) = (100. + i as f32 * 0.4, 200. + i as f32 * 0.3);
        c.shift(1, a - x, b - y);
        c.shift(2, a + x, b + y);
        c.step(T);
    }
    assert!(c.view().zoom > 0.8, "{}", c.view().zoom);
    assert!(c.tilt().abs() > 45., "{}", c.tilt());
    stays(&c, before, 116., 212.);
    c.release(1);
    c.release(2);
    let rests = c.view();
    wait(&mut c, 1.);
    assert_eq!(c.view(), rests, "what was turned stays");
}
#[test]
fn a_quick_drag_swings_and_a_finger_stops_it() {
    let mut c = new(0.5);
    c.press(1, 60., 200., true);
    for i in 1..=12 {
        c.shift(1, 60. + 5. * i as f32, 200.);
        c.step(T);
    }
    c.release(1);
    let before = c.view().lon;
    wait(&mut c, 0.1);
    assert!((c.view().lon - before).abs() > 2.);
    assert_eq!(tap(&mut c, 100., 200.), None, "it only stops");
    let rests = c.view();
    wait(&mut c, 0.5);
    assert_eq!(c.view(), rests);
}
