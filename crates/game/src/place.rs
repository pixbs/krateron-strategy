//! The places of the game, one at a time on the screen, and what they share.

use kit::{Picture, Tone};
use rules::{Level, campaign};

use crate::save::Save;
use crate::{Control, Input, Output, Screen, levels, play, title};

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

pub(crate) struct Shared {
    pub screen: Screen,
    /// Less motion, by the setting or, as long as nobody touched it, by the system.
    pub still: bool,
    /// What the system asks for.
    pub calm: bool,
    pub away: bool,
    /// Something outside the place changed: it has to be drawn in any case.
    pub stale: bool,
    /// Sounds, taps and the text to keep are put here.
    pub output: Output,
    #[allow(dead_code, reason = "the places that read it come with their issues")]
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
            calm: false,
            away: false,
            stale: true,
            output: Output::default(),
            levels,
            save,
        };
        new.settle();
        new
    }

    /// After the system or the player changed the motion.
    pub fn settle(&mut self) {
        self.still = self.save.settings.motion.map_or(self.calm, |motion| !motion);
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
#[allow(dead_code, reason = "the places that lead there come with their issues")]
pub(crate) enum Go {
    Title,
    Levels,
    /// A level from its start, 0 is the first.
    Play(usize),
    /// The match that was left.
    Left,
}

pub(crate) fn open(go: Go, shared: &Shared) -> Box<dyn Place> {
    match go {
        Go::Title => Box::new(title::Title::new(shared)),
        Go::Levels => Box::new(levels::Levels::new(&shared.levels, &shared.save)),
        Go::Play(level) => Box::new(play::Play::start(level)),
        Go::Left => Box::new(play::Play::left()),
    }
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
