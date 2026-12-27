//! The places of the game, one at a time on the screen, and what they share.

use kit::{Picture, Tone};
use planet::Frame as Space;
use rules::{FREE, Free, Level, campaign};

use crate::play::hud::Zones;
use crate::play::stage::Room;
use crate::save::Save;
use crate::{Control, Input, Output, Screen, free, guide, levels, play, title};

/// One place: it takes touches, draws itself and says where to go next.
pub(crate) trait Place {
    fn input(&mut self, shared: &mut Shared, input: Input);

    /// Goes on by some seconds. Draws only if something changed or `shared.stale` says so.
    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame;

    fn controls(&self, shared: &Shared) -> Vec<Control>;

    /// One of the controls is pressed by its name.
    fn press(&mut self, shared: &mut Shared, control: usize) {
        touch(self, shared, control);
    }

    /// `Game::goes_back`.
    fn goes_back(&self) -> bool {
        false
    }

    /// `Game::said`.
    fn said(&self, _shared: &Shared) -> Vec<String> {
        Vec::new()
    }
}

/// Presses a control with a finger.
pub(crate) fn touch(place: &mut (impl Place + ?Sized), shared: &mut Shared, control: usize) {
    if let Some(control) = place.controls(shared).get(control).filter(|control| control.on) {
        let (id, (x, y)) = (u32::MAX, control.finger(&shared.screen));
        place.input(shared, Input::Press { id, x, y });
        place.input(shared, Input::Release { id, x, y });
    }
}

/// After so many seconds without an input the light stops and nothing moves by itself, until the next one.
const REST: f64 = 30.0;

pub(crate) struct Shared {
    pub screen: Screen,
    /// Less motion, by the setting, by the system, or because nobody has touched the game for a while.
    pub still: bool,
    /// Seconds since the last input.
    pub quiet: f64,
    /// What the system asks for.
    pub calm: bool,
    pub away: bool,
    /// Something outside the place changed: it has to be drawn in any case.
    pub stale: bool,
    /// Sounds, taps and the text to keep are put here.
    pub output: Output,
    /// The campaign, and behind it the free planet that is played.
    pub levels: Vec<Level>,
    /// What stays when the app ends. Whoever changes it puts its text into `output.save`.
    pub save: Save,
}

impl Shared {
    pub fn new(saved: Option<&str>) -> Self {
        let levels = campaign();
        let save = Save::read(saved.unwrap_or_default(), &levels);
        let mut new = Self {
            screen: Screen::default(),
            still: false,
            quiet: 0.0,
            calm: false,
            away: false,
            stale: true,
            output: Output::default(),
            levels,
            save,
        };
        let left = new.save.playing.as_ref().map(|game| game.level());
        new.set_free(left.and_then(Free::of));
        new.settle();
        new
    }

    /// Puts this free planet behind the campaign, or none.
    pub fn set_free(&mut self, free: Option<Free>) {
        self.levels.retain(|level| level.id < FREE);
        self.levels.extend(free.map(Free::level));
    }

    /// The free planet behind the campaign.
    pub fn free(&self) -> Option<Free> {
        self.levels.last().and_then(|level| Free::of(level.id))
    }

    /// Whether things move, by the setting or, as long as nobody touched it, by the system.
    pub fn motion(&self) -> bool {
        self.save.settings.motion.unwrap_or(!self.calm)
    }

    /// After the system or the player changed the motion, or time went by.
    pub fn settle(&mut self) {
        self.still = !self.motion() || self.quiet >= REST;
    }
}

#[derive(Default)]
pub(crate) struct Frame {
    pub fresh: bool,
    /// Seconds until the next frame is wanted. None: not before an input.
    pub next: Option<f64>,
    pub go: Option<Go>,
}

/// Where a place can lead to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Go {
    Title,
    /// Where a level is chosen.
    Map,
    /// A planet without a name.
    Free,
    /// A level from its start, by its number.
    Play {
        level: u32,
        hard: bool,
    },
    /// The match that was left.
    Left,
    /// The guide. The place it was opened from waits as it is.
    Guide,
    /// To the place that waits.
    Back,
}

pub(crate) fn open(go: Go, shared: &Shared) -> Box<dyn Place> {
    match go {
        Go::Title => Box::new(title::Title::new(shared)),
        Go::Free => Box::new(free::FreePlay::new(shared)),
        // A free match leads back to where it was set up.
        Go::Map if shared.free().is_some() => Box::new(free::FreePlay::new(shared)),
        // Without a place that waits, as in a scene, back leads to the map.
        Go::Map | Go::Back => Box::new(levels::Levels::new(&shared.levels, &shared.save)),
        Go::Play { level, hard } => Box::new(play::Play::start(level, hard)),
        Go::Left => Box::new(play::Play::left()),
        Go::Guide => Box::new(guide::Guide::default()),
    }
}

/// Left, top and size of the square a planet lies in: right, left, in hand.
pub(crate) fn square(zones: &Zones, slot: usize) -> [i32; 3] {
    let Zones { width, height, top, bottom, upright, .. } = *zones;
    let part = |size: i32, percent: i32| (size * percent + 50) / 100;
    let size = if upright { (width - 60).min(height - top - bottom - 250) } else { height - 130 };
    let first = if upright { top + 34 } else { 6 };
    let small = part(size, if upright { 50 } else { 74 });
    let y = first + size - part(small, if upright { 20 } else { 80 });
    match (slot, upright) {
        (0, true) => [width - part(small, 58), y, small],
        (0, false) => [width / 2 + part(size, 62), y, small],
        (1, true) => [-part(small, 42), y, small],
        (1, false) => [width / 2 - part(size, 62) - small, y, small],
        _ => [width / 2 - size / 2, first, size],
    }
}

/// The picture of a planet that is seen whole, with a third more above it for what stands there.
pub(crate) fn room(size: i32, zones: &Zones) -> Room {
    let above = size / 3;
    let frame =
        Space { width: size as usize, height: (size + above) as usize, above: above.into(), below: 0. };
    Room { x: 0, y: 0, frame, point: zones.points.into() }
}

/// A picture that stands still: for scenes of single parts.
pub(crate) struct Still(pub fn(&mut Picture));

impl Place for Still {
    fn input(&mut self, _shared: &mut Shared, _input: Input) {}

    fn frame(&mut self, shared: &mut Shared, _seconds: f64, picture: &mut Picture) -> Frame {
        if shared.stale {
            picture.tones.fill(Tone::Glacier);
            (self.0)(picture);
        }
        Frame { fresh: shared.stale, ..Frame::default() }
    }

    fn controls(&self, _shared: &Shared) -> Vec<Control> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Game, Screen, scenes};

    /// Pictures that are drawn in so many seconds, by a shell that wakes the game when it wants to.
    fn drawn(game: &mut Game, seconds: f64) -> usize {
        let (mut time, mut pictures, mut wait) = (0.0, 0, 0.0);
        while time < seconds {
            let output = game.frame(wait);
            pictures += usize::from(output.fresh);
            let Some(next) = output.next else { break };
            wait = next.clamp(1.0 / 60.0, 0.1);
            time += wait;
        }
        pictures
    }

    fn scene(name: &str) -> Game {
        let mut game = Game::scene(name).unwrap();
        game.input(Input::Screen(Screen { width: 780, height: 1688, density: 2.0, covered: [0.0; 4] }));
        game
    }

    #[test]
    fn nobody_touches_the_levels_for_ten_minutes() {
        let mut game = scene("levels");
        game.frame(20.0);
        assert!(drawn(&mut game, 5.0) > 5, "the planet still turns");
        drawn(&mut game, 6.0);
        assert_eq!(drawn(&mut game, 570.0), 0);
        assert_eq!(game.frame(0.0).next, None, "it sleeps");
        game.input(Input::Hover { x: 1.0, y: 1.0 });
        assert!(drawn(&mut game, 5.0) > 5, "an input wakes it");
        game.input(Input::Away(true));
        let output = game.frame(1.0);
        assert!(!output.fresh && output.next.is_none(), "in the background");
    }

    #[test]
    fn every_scene_goes_to_rest() {
        for name in scenes() {
            let mut game = scene(name);
            game.frame(31.0);
            drawn(&mut game, 10.0);
            assert_eq!(game.frame(0.0).next, None, "{name}");
        }
    }

    #[test]
    fn motion_follows_the_system_until_it_is_touched() {
        let mut game = crate::Game::new(None);
        game.input(Input::Still(true));
        assert!(game.shared.still);
        for (word, still) in [("on", false), ("off", true)] {
            let mut game = crate::Game::new(Some(&format!("motion {word}")));
            assert_eq!(game.shared.still, still);
            game.input(Input::Still(!still));
            assert_eq!(game.shared.still, still);
        }
    }
}
