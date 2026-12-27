//! A match on the screen. Each part of it has its own file.

pub(crate) mod ending;
pub(crate) mod hand;
pub(crate) mod hud;
pub(crate) mod lost;
pub(crate) mod motion;
pub(crate) mod pause;
pub(crate) mod rival;
mod signs;
pub(crate) mod stage;
pub(crate) mod teach;

use kit::Picture;

use crate::place::{Frame, Place, Shared};
use crate::{Control, Input};

pub(crate) struct Play;

impl Play {
    /// A level from its start, 0 is the first.
    pub fn start(_level: usize) -> Self {
        Self
    }

    /// Goes on with the match in `Shared::save`.
    pub fn left() -> Self {
        Self
    }
}

impl Place for Play {
    fn input(&mut self, _shared: &mut Shared, _input: Input) {}

    fn frame(&mut self, shared: &mut Shared, _seconds: f64, _picture: &mut Picture) -> Frame {
        Frame { fresh: shared.stale, ..Frame::default() }
    }

    fn controls(&self, _shared: &Shared) -> Vec<Control> {
        Vec::new()
    }
}
