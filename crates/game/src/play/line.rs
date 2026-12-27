//! The line below the store: what the chosen thing is, and why a tap did nothing.

use kit::{Picture, Tone, plate, text};

use super::hud::Zones;
use super::stage::Stage;
use crate::place::Shared;
use crate::scenes::Scene;
use crate::{Control, Input};

/// From the edge of the plate to its words.
const MARGIN: i32 = 7;

#[derive(Default)]
pub(crate) struct Line {
    shown: Option<String>,
}

impl Line {
    /// What is wanted there now. True if it has to be drawn anew.
    pub fn show(&mut self, wanted: Option<&str>) -> bool {
        let new = self.shown.as_deref() != wanted;
        if new {
            self.shown = wanted.map(str::to_owned);
        }
        new
    }

    pub fn draw(&self, picture: &mut Picture, zones: &Zones) {
        let Some(words) = &self.shown else { return };
        let [x, y, width] = place(zones);
        let room = width - 2 * MARGIN;
        let words = even(words, room);
        plate::plate(picture, [x, y, width, text::rows(&words, room) * text::line_height(false) + 10]);
        text::words(picture, &words, x + MARGIN, y + MARGIN, room, Tone::Night);
    }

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

/// The second sentence begins a row of its own where that takes no more rows.
fn even(words: &str, room: i32) -> String {
    let apart = words.replacen(". ", ".|", 1);
    if text::rows(&apart, room) > text::rows(words, room) { words.to_owned() } else { apart }
}

/// Its left upper corner and its width.
fn place(zones: &Zones) -> [i32; 3] {
    if zones.upright { [4, zones.top + 56, 190] } else { [4, 24, 178] }
}

pub(crate) const SCENES: &[Scene] = &[];

#[cfg(test)]
mod tests {
    use rules::campaign;

    use super::*;
    use crate::Screen;
    use crate::play::pause::HOLD;

    #[test]
    fn the_line_of_every_level_fits() {
        for (width, height, most) in [(780, 1688, 2), (1440, 900, 3)] {
            let zones = Zones::new(&Screen { width, height, density: 2.0, covered: [0.0; 4] });
            let room = place(&zones)[2] - 2 * MARGIN;
            for line in campaign().iter().filter_map(|level| level.line.as_deref()).chain([HOLD]) {
                assert!(text::rows(line, room) <= most, "{line}");
            }
        }
    }
}
