//! The planet of the map that is near: it comes and turns by itself until a finger takes it, and is painted before it has
//! to be there.

use kit::{Picture, Tone};
use planet::{Frame, View};

use crate::free::{RADIUS, Shot};
use crate::place::room;
use crate::play::hud::Zones;
use crate::play::stage::{Room, Stage};
use crate::{Input, Key};

/// Seconds it stands until it turns by itself, and how many degrees a second then.
const IDLE: f64 = 2.;
const TURN: f64 = 14.;

#[derive(Default)]
pub(crate) struct Near {
    /// One for each planet of the map that was painted.
    stages: Vec<(usize, Stage)>,
    /// The one that is near or on its way: it may take all of the picture.
    here: Option<usize>,
    /// The fingers on it.
    fingers: Vec<u32>,
    /// North comes up again after somebody has turned it.
    pub north_up: bool,
    /// Degrees to the east from how it opens, and how many more in a second.
    pub turned: f64,
    speed: f64,
    /// Seconds since it came.
    idle: f64,
    /// Seconds its last picture is old.
    passed: f64,
}

impl Near {
    /// Another planet comes, turned as it stood beside its sun.
    pub fn comes(&mut self, planet: Option<usize>, east: f64) {
        self.let_go();
        (self.here, self.turned, self.speed, self.idle) = (planet, east, -3. * east, 0.);
        if let Some(stage) = self.stage() {
            stage.restart();
        }
    }

    /// It goes away again, whole, and lies as it was turned.
    pub fn goes(&mut self) {
        self.let_go();
        if let Some(stage) = self.stage() {
            stage.out();
        }
    }

    /// No finger holds it any more.
    pub fn let_go(&mut self) {
        let fingers = std::mem::take(&mut self.fingers);
        if let Some(stage) = self.stage() {
            fingers.into_iter().for_each(|id| _ = stage.tap(Input::Cancel { id }));
        }
    }

    pub fn stage(&mut self) -> Option<&mut Stage> {
        let here = self.here?;
        self.stages.iter_mut().find(|(known, _)| *known == here).map(|(_, stage)| stage)
    }

    /// The one that is here looks another way. It stays as it was turned.
    pub fn dress(&mut self, mut new: Stage) {
        if let Some(stage) = self.stage() {
            if stage.is_taken() {
                new.lie(stage.view());
            }
            *stage = new;
        }
    }

    /// Only the one that is here stays.
    pub fn tidy(&mut self) {
        let here = self.here;
        self.stages.retain(|(known, _)| Some(*known) == here);
    }

    /// The one that is here and somebody touched: it does nothing by itself any more.
    fn taken(&mut self) -> Option<&mut Stage> {
        self.stage().filter(|stage| stage.is_taken())
    }

    /// Goes on by some seconds. True if it needs the next picture at once.
    pub fn step(&mut self, seconds: f64, still: bool) -> bool {
        self.passed += seconds;
        if let Some(stage) = self.taken() {
            return stage.next() == Some(0.);
        }
        if still {
            self.speed = 0.;
            return false;
        }
        let fades = (-3. * seconds).exp();
        self.turned += self.speed * (1. - fades) / 3.;
        self.speed *= fades;
        self.idle += seconds;
        if self.idle > IDLE {
            // It lingers where its land is.
            self.turned += seconds * TURN * (1. - 0.8 * self.turned.to_radians().cos());
        }
        self.turned = (self.turned + 180.).rem_euclid(360.) - 180.;
        self.speed.abs() > 2.
    }

    /// A finger comes down where nothing else lies.
    pub fn press(&mut self, input: Input, zones: &Zones) {
        if let (Input::Press { id, .. }, Some(stage)) = (input, self.stage()) {
            stage.touch(zones, input);
            self.fingers.push(id);
        }
    }

    /// What else is for the planet: its fingers, and with one on it all others, the wheel and the arrows. True if it was.
    pub fn input(&mut self, input: Input, zones: &Zones) -> bool {
        let is_known = |id: &u32| self.fingers.contains(id);
        let is_mine = match input {
            Input::Press { .. } if !self.fingers.is_empty() => {
                self.press(input, zones);
                return true;
            }
            Input::Move { id, .. } | Input::Release { id, .. } | Input::Cancel { id } => is_known(&id),
            Input::Wheel { .. }
            | Input::Slide { .. }
            | Input::Key(Key::Left | Key::Right | Key::Up | Key::Down | Key::Whole) => true,
            _ => false,
        };
        if let Input::Release { id, .. } | Input::Cancel { id } = input {
            self.fingers.retain(|finger| *finger != id);
        }
        // Whether there is a mouse it knows from its pointer.
        if (is_mine || matches!(input, Input::Hover { .. }))
            && let Some(stage) = self.stage()
        {
            stage.touch(zones, input);
        }
        is_mine
    }

    pub fn is_here(&self, planet: usize) -> bool {
        self.here == Some(planet)
    }

    pub fn is_taken(&mut self) -> bool {
        self.taken().is_some()
    }

    /// Nearer than the whole planet, or about to be.
    pub fn is_close(&self) -> bool {
        let stage = self.stages.iter().find(|(known, _)| Some(*known) == self.here);
        stage.is_some_and(|(_, stage)| !stage.is_whole())
    }

    /// How the one that is here lies.
    pub fn view(&mut self) -> Option<View> {
        self.stage().map(|stage| stage.view())
    }

    /// They look another way now.
    pub fn forget(&mut self) {
        self.stages.clear();
        self.fingers.clear();
    }

    pub fn knows(&self, planet: usize) -> bool {
        self.stages.iter().any(|(known, _)| *known == planet)
    }

    /// The first picture of a planet takes longest: it is made while nobody waits for it.
    pub fn prepare(&mut self, planet: usize, stage: Stage, radius: f64, zones: &Zones) {
        self.stages.push((planet, stage));
        self.shot(planet, radius, zones);
    }

    fn shot(&mut self, planet: usize, radius: f64, zones: &Zones) -> Option<Shot> {
        // Not so exact that each picture is another one.
        let east = if self.here == Some(planet) { (self.turned * 2.).round() / 2. } else { 0. };
        let (_, stage) = self.stages.iter_mut().find(|(known, _)| *known == planet)?;
        stage.aside(east, 0.);
        Some(Shot::take(stage, room(size(radius), zones)))
    }

    /// The sky of a planet by day.
    pub fn sky(&self, planet: usize) -> Tone {
        self.stages.iter().find(|(known, _)| *known == planet).map_or(Tone::Glacier, |(_, stage)| stage.sky())
    }

    /// A planet that is far.
    pub fn draw(&mut self, picture: &mut Picture, planet: usize, at: [i32; 2], radius: f64, zones: &Zones) {
        if let Some(shot) = self.shot(planet, radius, zones) {
            let half = size(radius) / 2;
            shot.draw(picture, at[0] - half, at[1] - half);
        }
    }

    /// The planet that is here, as large as the player wants it.
    pub fn draw_here(&mut self, picture: &mut Picture, planet: usize, room: Room, still: bool) {
        if self.here != Some(planet) {
            self.comes(Some(planet), 0.);
        }
        let (seconds, east) = (std::mem::take(&mut self.passed), (self.turned * 2.).round() / 2.);
        let north_up = self.north_up;
        if let Some(stage) = self.stage() {
            stage.keep_north(north_up);
            stage.aside(east, 0.);
            stage.step(seconds, room, still);
            stage.draw_over(picture);
        }
    }
}

/// The square a planet with this radius lies in.
pub(crate) fn size(radius: f64) -> i32 {
    (radius / RADIUS).round() as i32
}

/// The place of a planet that is seen whole: left, top and size of its square.
pub(crate) fn square([x, y, size]: [i32; 3], zones: &Zones) -> Room {
    let Room { frame, .. } = room(size, zones);
    Room { x, y: y - frame.above as i32, frame }
}

/// All of the picture, with a planet of this radius there as the whole one: so it has room to come nearer.
pub(crate) fn full([x, y]: [i32; 2], radius: f64, zones: &Zones) -> Room {
    let half = size(radius) / 2;
    // As much on both sides of the planet.
    let width = 2 * x.max(zones.width - x);
    let frame = Frame {
        width: width as usize,
        height: zones.height as usize,
        above: (y - half).into(),
        below: (zones.height - y - half).into(),
        point: zones.points.into(),
    };
    Room { x: x - width / 2, y: 0, frame }
}

/// This part of the way from one place to another.
pub(crate) fn between(from: Room, to: Room, part: f64) -> Room {
    let way = |a: f64, b: f64| (a + (b - a) * part).round();
    let pixels = |a: usize, b: usize| way(a as f64, b as f64) as usize;
    Room {
        x: way(from.x.into(), to.x.into()) as i32,
        y: way(from.y.into(), to.y.into()) as i32,
        frame: Frame {
            width: pixels(from.frame.width, to.frame.width),
            height: pixels(from.frame.height, to.frame.height),
            above: way(from.frame.above, to.frame.above),
            below: way(from.frame.below, to.frame.below),
            ..to.frame
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::place::{Place, Shared};
    use crate::{Screen, scenes};

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2., covered: [47., 0., 34., 0.] };

    /// A screen with a planet, and a hand.
    struct Hand {
        place: Box<dyn Place>,
        shared: Shared,
        picture: Picture,
    }

    impl Hand {
        fn of(scene: &str) -> Self {
            let mut shared = Shared::new(None);
            shared.screen = PHONE;
            let mut new = Self { place: scenes::open(scene).unwrap(), shared, picture: PHONE.picture() };
            // With the first input a scene gets its save.
            new.place.input(&mut new.shared, Input::Cancel { id: 9 });
            new.wait(3.);
            new
        }

        fn wait(&mut self, seconds: f64) {
            for _ in 0..(seconds * 30.) as usize {
                self.place.frame(&mut self.shared, 1. / 30., &mut self.picture);
            }
        }

        /// The ground there, in pixels from the middle of the planet.
        fn ground(&mut self, [x, y]: [f32; 2]) -> planet::Vec3 {
            let spot = Zones::new(&PHONE).pixel(x, y);
            self.place.stands().unwrap().ground(spot).expect("the planet lies there")
        }

        fn press(&mut self, id: u32, [x, y]: [f32; 2]) {
            self.place.input(&mut self.shared, Input::Press { id, x, y });
            self.wait(0.04);
        }

        fn lift(&mut self, id: u32, [x, y]: [f32; 2]) {
            self.place.input(&mut self.shared, Input::Release { id, x, y });
            self.wait(0.04);
        }

        /// Both fingers go round this place, from so far and at this angle to there.
        fn twist(&mut self, [x, y]: [f32; 2], from: [f32; 2], to: [f32; 2]) {
            let at = |part: f32, side: f32| {
                let [far, angle] = [0, 1].map(|i| from[i] + (to[i] - from[i]) * part);
                [x + far * angle.cos() * side, y - far * angle.sin() * side]
            };
            self.press(1, at(0., 1.));
            self.press(2, at(0., -1.));
            for i in 1..=15 {
                for (id, side) in [(1, 1.), (2, -1.)] {
                    let [x, y] = at(i as f32 / 15., side);
                    self.place.input(&mut self.shared, Input::Move { id, x, y });
                }
                self.wait(0.04);
            }
            self.lift(1, at(1., 1.));
            self.lift(2, at(1., -1.));
        }

        fn view(&mut self) -> View {
            self.wait(1.);
            self.place.stands().unwrap().view()
        }

        fn drag(&mut self, [x, y]: [f32; 2], [right, down]: [f32; 2]) {
            self.place.input(&mut self.shared, Input::Press { id: 1, x, y });
            for i in 1..=10 {
                let part = i as f32 / 10.;
                let (x, y) = (x + right * part, y + down * part);
                self.place.input(&mut self.shared, Input::Move { id: 1, x, y });
                self.wait(0.04);
            }
        }
    }

    const ALL: [&str; 4] = ["goal", "space-won", "week", "week-won"];
    const AT: [f32; 2] = [390., 520.];

    #[test]
    fn the_same_drag_does_the_same_on_every_screen() {
        for scene in ALL {
            let mut hand = Hand::of(scene);
            let held = hand.ground(AT);
            hand.drag(AT, [80., 60.]);
            let off = (hand.ground([AT[0] + 80., AT[1] + 60.]) - held).length();
            assert!(off < 1.5, "{scene}: {off} pixels off");
        }
    }

    #[test]
    fn a_match_and_a_planet_of_the_map_know_every_gesture() {
        for scene in ["goal", "space-won"] {
            let tap = |hand: &mut Hand| {
                hand.press(1, AT);
                hand.lift(1, AT);
            };
            let mut twice = Hand::of(scene);
            tap(&mut twice);
            tap(&mut twice);
            let near = twice.view().zoom;
            assert!(near > 0.4, "{scene}, a double tap: {near}");
            let aside = [AT[0] + 120., AT[1]];
            twice.press(1, AT);
            twice.press(2, aside);
            twice.lift(1, AT);
            twice.lift(2, aside);
            let out = twice.view().zoom;
            assert!(out < near - 0.3, "{scene}, a tap of two fingers: {near} to {out}");

            let mut slide = Hand::of(scene);
            tap(&mut slide);
            slide.drag(AT, [0., 300.]);
            slide.lift(1, [AT[0], AT[1] + 300.]);
            assert!(slide.view().zoom > 0.6, "{scene}, a slide after a tap: {:?}", slide.view());

            let mut pinch = Hand::of(scene);
            pinch.twist(AT, [60., 0.], [140., 0.]);
            let view = pinch.view();
            assert!(view.zoom > 0.4 && view.roll.abs() < 10., "{scene}, a pinch: {view:?}");

            let mut twist = Hand::of(scene);
            twist.twist(AT, [100., 0.], [100., 1.5]);
            let view = twist.view();
            assert!(view.zoom < 0.1 && view.roll.abs() > 45., "{scene}, a twist: {view:?}");
        }
    }

    #[test]
    fn a_trackpad_turns_the_planet_and_a_wheel_zooms() {
        for scene in ALL {
            let mut hand = Hand::of(scene);
            let before = hand.view();
            let middle = |hand: &mut Hand, [right, down]: [i32; 2]| {
                let stage = hand.place.stands().unwrap();
                let [x, y, _] = stage.circle().unwrap().map(|at| at as i32);
                stage.ground((x + right, y + down)).unwrap()
            };
            let held = middle(&mut hand, [0, 0]);
            for _ in 0..10 {
                hand.place.input(&mut hand.shared, Input::Slide { right: 3., down: 4.5 });
                hand.wait(0.04);
            }
            let view = hand.view();
            // The ground in the middle goes along: 30 and 45 points, a pixel has one and a half.
            let off = (middle(&mut hand, [20, 30]) - held).length();
            assert!(view.zoom == before.zoom && off < 5., "{scene}: {off}, {view:?}");
            hand.place.input(&mut hand.shared, Input::Wheel { x: AT[0], y: AT[1], notches: 3. });
            assert!(hand.view().zoom > before.zoom + 0.4, "{scene}");
        }
    }

    #[test]
    fn until_the_first_touch_it_turns_by_itself() {
        for scene in &ALL[1..] {
            let mut hand = Hand::of(scene);
            // The finger that led here lifts, and a phone is turned.
            hand.place.input(&mut hand.shared, Input::Release { id: 1, x: 390., y: 1400. });
            hand.place.input(&mut hand.shared, Input::Screen(PHONE));
            let before = hand.view().lon;
            assert!((hand.view().lon - before).abs() > 1., "{scene}");
            hand.press(1, AT);
            hand.lift(1, AT);
            let touched = hand.view();
            assert_eq!(hand.view(), touched, "{scene}");
        }
    }

    #[test]
    fn with_north_up_it_comes_up_again_on_every_screen() {
        for scene in ALL {
            let mut hand = Hand::of(scene);
            hand.shared.save.settings.north = true;
            hand.drag(AT, [150., 260.]);
            hand.place.input(&mut hand.shared, Input::Release { id: 1, x: AT[0] + 150., y: AT[1] + 260. });
            hand.wait(4.);
            let view = hand.view();
            assert!(view.roll.abs() < 0.5, "{scene}: {view:?}");
        }
    }

    #[test]
    fn what_was_turned_stays_so() {
        for scene in ALL {
            let mut hand = Hand::of(scene);
            hand.drag(AT, [-120., 100.]);
            hand.place.input(&mut hand.shared, Input::Release { id: 1, x: AT[0] - 120., y: AT[1] + 100. });
            hand.wait(2.);
            let view = hand.place.stands().unwrap().view();
            hand.wait(10.);
            assert_eq!(hand.place.stands().unwrap().view(), view, "{scene}");
        }
    }
}
