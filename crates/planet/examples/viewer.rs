//! The home planets on a page, to turn by hand: numbers in, numbers out, as in `crates/web`. `art/source/home-planets`
//! is the other side.
#![allow(unsafe_code)]

use std::cell::RefCell;

use planet::build::sphere::radius;
use planet::{Control, Frame, Globe, Home, View};

#[path = "shared/planets.rs"]
mod planets;

use planets::{N, RACES, globe};

/// Pictures a second while only light runs and rain falls.
const BEAT: f64 = 12.;

struct Viewer {
    globes: [Option<Globe>; 6],
    shown: usize,
    control: Control,
    frame: Frame,
    rgba: Vec<u8>,
    time: f64,
    stale: bool,
    still: bool,
}

thread_local! {
    static VIEWER: RefCell<Viewer> = RefCell::new(Viewer::new());
}

fn with<T>(work: impl FnOnce(&mut Viewer) -> T) -> T {
    VIEWER.with_borrow_mut(work)
}

impl Viewer {
    fn new() -> Self {
        let frame = Frame { width: 1, height: 1, above: 0., below: 0., point: 1. };
        let view = View { lon: 4., lat: -6., ..View::default() };
        Self {
            globes: [const { None }; 6],
            shown: 0,
            control: Control::new(view, radius(N) as f32, frame),
            frame,
            rgba: Vec::new(),
            time: 0.,
            stale: true,
            still: false,
        }
    }

    fn built(globes: &mut [Option<Globe>; 6], place: usize) -> &mut Globe {
        globes[place].get_or_insert_with(|| globe(N, Home::ALL[place].1, RACES[place]))
    }

    fn frame(&mut self, seconds: f64) -> bool {
        let beat = |time: f64| (time * BEAT + 1e-6).floor();
        let before = beat(self.time);
        self.time += seconds;
        let globe = Self::built(&mut self.globes, self.shown);
        let moves = self.control.step(seconds) | globe.step(seconds as f32);
        if !(moves || self.stale || !self.still && beat(self.time) != before) {
            return false;
        }
        self.stale = false;
        let time = (beat(self.time) / BEAT) as f32;
        let picture = globe.paint(self.control.view(), self.frame, time, !self.still, self.still);
        picture.rgba(&mut self.rgba);
        true
    }
}

/// In the order of `Home::ALL`.
#[unsafe(no_mangle)]
pub extern "C" fn choose(place: usize) {
    with(|viewer| (viewer.shown, viewer.stale) = (place.min(5), true));
}

/// Builds a planet before it is asked for.
#[unsafe(no_mangle)]
pub extern "C" fn warm(place: usize) {
    with(|viewer| {
        Viewer::built(&mut viewer.globes, place.min(5));
    });
}

/// Pixels of the picture, how many of them the keys cover below, and points for each pixel.
#[unsafe(no_mangle)]
pub extern "C" fn fit(width: usize, height: usize, above: f64, below: f64, point: f64) {
    with(|viewer| {
        viewer.frame = Frame { width, height, above, below, point };
        viewer.control.fit(viewer.frame);
        viewer.stale = true;
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn press(id: u32, x: f32, y: f32, finger: bool) {
    with(|viewer| viewer.control.press(id, x, y, finger));
}

#[unsafe(no_mangle)]
pub extern "C" fn shift(id: u32, x: f32, y: f32) {
    with(|viewer| viewer.control.shift(id, x, y));
}

#[unsafe(no_mangle)]
pub extern "C" fn release(id: u32) {
    with(|viewer| viewer.control.release(id));
}

#[unsafe(no_mangle)]
pub extern "C" fn wheel(x: f32, y: f32, notches: f32) {
    with(|viewer| viewer.control.wheel(x, y, notches));
}

#[unsafe(no_mangle)]
pub extern "C" fn turn(east: f64, north: f64) {
    with(|viewer| viewer.control.turn(east, north));
}

#[unsafe(no_mangle)]
pub extern "C" fn zoom(way: i32) {
    with(|viewer| viewer.control.zoom(way));
}

#[unsafe(no_mangle)]
pub extern "C" fn still(on: bool) {
    with(|viewer| (viewer.still, viewer.control.still) = (on, on));
}

/// Goes on by some seconds. True if there is a new picture.
#[unsafe(no_mangle)]
pub extern "C" fn frame(seconds: f64) -> bool {
    with(|viewer| viewer.frame(seconds))
}

#[unsafe(no_mangle)]
pub extern "C" fn picture() -> *const u8 {
    with(|viewer| viewer.rgba.as_ptr())
}

/// The colour of a planet with this number of the palette, as 0xrrggbb.
#[unsafe(no_mangle)]
pub extern "C" fn tone(place: usize, number: usize) -> u32 {
    let [r, g, b] = Home::ALL[place.min(5)].1.style().palette[number.min(11)].map(u32::from);
    r << 16 | g << 8 | b
}
