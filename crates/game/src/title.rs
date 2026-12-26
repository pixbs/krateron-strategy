//! The name as an organ of letters, and the first start.

use kit::Picture;

use crate::place::{Frame, Place, Shared};
use crate::scenes::Scene;
use crate::{Control, Input};

pub(crate) const SCENES: &[Scene] = &[];

pub(crate) struct Title;

impl Place for Title {
    fn input(&mut self, _shared: &mut Shared, _input: Input) {}

    fn frame(&mut self, shared: &mut Shared, _seconds: f64, _picture: &mut Picture) -> Frame {
        Frame { fresh: shared.stale, ..Frame::default() }
    }

    fn controls(&self, _shared: &Shared) -> Vec<Control> {
        Vec::new()
    }
}
