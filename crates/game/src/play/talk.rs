//! Whin, who speaks in a match. While he does, no sign hops and only he can be pressed.

use kit::Picture;

use super::hud::Zones;
use super::stage::Stage;
use crate::place::Shared;
use crate::scenes::Scene;
use crate::{Control, Input};

#[derive(Default)]
pub(crate) struct Talk {}

impl Talk {
    pub fn speaks(&self) -> bool {
        false
    }

    /// Goes on by some seconds. True if it has to be drawn anew.
    pub fn step(&mut self, _shared: &Shared, _stage: &Stage, _seconds: f64) -> bool {
        false
    }

    pub fn draw(&self, _picture: &mut Picture, _shared: &Shared, _zones: &Zones) {}

    /// True if it took the touch: then nobody else gets it. A finger that came down elsewhere is not for it.
    pub fn input(&mut self, _shared: &mut Shared, _stage: &mut Stage, _input: Input) -> bool {
        false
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
