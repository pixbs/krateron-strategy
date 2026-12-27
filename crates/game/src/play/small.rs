//! The small planet under the pause sign, and the way out to the whole planet and back.

use kit::Picture;
use planet::Vec3;

use super::hud::Zones;
use super::stage::Stage;
use crate::place::Shared;
use crate::scenes::Scene;
use crate::{Control, Input, Key};

#[derive(Default)]
pub(crate) struct Small {
    /// The view it was drawn for: `Stage::view`.
    view: Option<[Vec3; 3]>,
    /// The planet is seen whole.
    whole: bool,
}

impl Small {
    /// Goes on by some seconds. True if it has to be drawn anew.
    pub fn step(&mut self, _shared: &Shared, stage: &Stage, _seconds: f64) -> bool {
        let before = self.view.replace(stage.view());
        before != self.view
    }

    pub fn draw(&self, _picture: &mut Picture, _shared: &Shared, _zones: &Zones) {}

    /// True if it took the touch: then nobody else gets it. A finger that came down elsewhere is not for it.
    pub fn input(&mut self, _shared: &mut Shared, stage: &mut Stage, input: Input) -> bool {
        let taps = input == Input::Key(Key::Whole);
        if taps {
            self.whole = !self.whole;
            stage.whole(self.whole);
        }
        taps
    }

    /// Seconds until the next step is wanted.
    pub fn next(&self, _shared: &Shared) -> Option<f64> {
        None
    }

    pub fn controls(&self, _shared: &Shared, _zones: &Zones) -> Vec<Control> {
        Vec::new()
    }

    /// `Game::said`, behind what the match says.
    pub fn said(&self, _shared: &Shared) -> Vec<String> {
        Vec::new()
    }
}

pub(crate) const SCENES: &[Scene] = &[];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::place::Place;
    use crate::play::table::Table;

    #[test]
    fn m_leads_out_to_the_whole_planet_and_back() {
        let mut table = Table::new(17);
        let near = table.picture.tones.clone();
        let mut press = || {
            table.play.input(&mut table.shared, Input::Key(Key::Whole));
            table.wait();
            table.picture.tones.clone()
        };
        assert!(press() != near);
        assert!(press() == near);
    }
}
