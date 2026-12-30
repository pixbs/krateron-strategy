//! What is said: a white sheet from edge to edge with a name, large letters and the star that goes on.

use kit::column::{self, finger};
use kit::sprite::Paint;
use kit::{Picture, Tone, motion, plate, shape, text};

use crate::story::Page;

use super::hud::{Zones, pause};
use crate::Control;
use crate::place::{Main, Row, places};
use crate::words::word;

/// Between the words and the left edge.
const LEFT: i32 = 16;
/// So many rows of large letters have room at least.
const ROWS: i32 = 3 * 23;

pub(super) struct Sheet<'a> {
    pub top: i32,
    rows: Vec<&'a str>,
    big: bool,
    /// From one row to the next.
    step: i32,
    upright: bool,
    /// The place of the star with its word.
    pub star: column::Place,
}

impl<'a> Sheet<'a> {
    pub fn new(zones: &Zones, words: &'a str) -> Self {
        let star = places(zones, Main::Outside(1), Row::None, &plate::Told::default()).main[0];
        let upright = zones.upright;
        let room = zones.width - if upright { 2 * LEFT } else { 150 };
        let large = text::split(words, room, true);
        let big = large.len() < 4 || upright && !zones.low();
        let rows = if big { large } else { text::split(words, room, false) };
        let step = if big { text::step(&rows) } else { text::line_height(false) };
        let high = rows.len() as i32 * step;
        // Below the words the star stands, lying it stands beside them.
        let above = if upright { 60 + high.max(ROWS) } else { 36 };
        Self { top: star[1] - above, rows, big, step, upright, star }
    }

    /// `last`: nothing is said after it. `ms`: the clock by which the star beats.
    pub fn draw(&self, picture: &mut Picture, name: &str, letters: usize, last: bool, ms: f64) {
        let (width, height) = (picture.width as i32, picture.height as i32);
        picture.fill(0, self.top, width, height - self.top, Tone::Snow);
        picture.fill(0, self.top, width, 1, Tone::Night);
        text::line(picture, name, LEFT, self.top + 14, false, Tone::Shade);
        let (y, step) = (self.top + if self.upright { 34 } else { 32 }, self.step);
        text::first(picture, &self.rows, letters, [LEFT, y, step], self.big, Tone::Night);

        // As `key::Form::Star`, but by day on white: night.
        let [x, y, width, height] = self.star;
        let (x, letters, size) =
            (x + width / 2, if self.upright { 18 } else { 9 }, if self.upright { 1.0 } else { 0.8 });
        let word = y + height - letters;
        text::centred(
            picture,
            if last { word!("key.go-on") } else { word!("key.next-line") },
            x,
            word,
            self.upright,
            Tone::Night,
        );
        let radius = (17.0 + motion::beat(ms)) * size;
        let y = word - 4 - radius.round() as i32;
        shape::star(picture, [x, y], radius * 0.6, true, Tone::Shade);
        shape::star(picture, [x, y], radius, false, Tone::Night);
    }
}

/// The sign that ends all that is said now, at the left of the pause.
fn skip(zones: &Zones) -> column::Place {
    let sign = zones.sign("twice");
    let [_, y, _, height] = pause(zones);
    [zones.width - 44 - sign.width, y + (height - sign.height) / 2, sign.width, sign.height]
}

/// Whether this pixel is meant for it.
pub(super) fn is_skip(zones: &Zones, (x, y): (i32, i32)) -> bool {
    let [left, top, width, height] = finger(skip(zones), zones.points);
    (left..left + width).contains(&x) && (top..top + height).contains(&y)
}

/// What can be pressed while the first of these is said.
pub(super) fn controls(zones: &Zones, says: &[Page]) -> Vec<Control> {
    let control = |name: &str, place| Control { name: name.into(), place, on: true };
    let on = says.first().map(|say| control(word!("said.go-on"), Sheet::new(zones, &say.words).star));
    on.into_iter().chain((says.len() > 1).then(|| control(word!("said.skip"), skip(zones)))).collect()
}

pub(super) fn draw_skip(picture: &mut Picture, zones: &Zones) {
    let [x, y, ..] = skip(zones);
    zones.sign("twice").draw(picture, x, y, Paint { ink: Some(picture.ink()[0]), ..Paint::default() });
}

#[cfg(test)]
mod tests {
    use planet::build::world::Race;
    use rules::planets;

    use super::*;
    use crate::{Screen, story};

    /// Every spoken line of the stories.
    fn lines() -> Vec<String> {
        let rows = include_str!("../../../../docs/story.md").lines();
        let cells = rows.map(|row| row.split(" | ").collect::<Vec<_>>());
        let lines = cells.filter_map(|cells| match cells[..] {
            ["| before" | "| match" | "| after" | "| loss", _, words] => {
                Some(words.trim_end_matches(" |").to_owned())
            }
            _ => None,
        });
        lines.collect()
    }

    #[test]
    fn every_message_fits_on_every_screen() {
        let told = lines();
        assert_eq!(told.len(), 180);
        let screen = |width, height, density| Screen { width, height, density, covered: [0.0; 4] };
        let covered = |screen, covered| Screen { covered, ..screen };
        for screen in [
            covered(screen(780, 1688, 2.0), [47.0, 0.0, 34.0, 0.0]),
            covered(screen(1688, 780, 2.0), [0.0, 47.0, 21.0, 47.0]),
            screen(640, 1136, 2.0),
            screen(1136, 640, 2.0),
            screen(585, 745, 1.0),
            screen(1440, 900, 1.0),
        ] {
            let zones = Zones::new(&screen);
            let shown = [Race::Basalt, Race::Shell].into_iter().flat_map(|own| {
                planets().iter().flat_map(move |level| story::all(level, own)).map(|page| page.words)
            });
            for words in shown.chain(told.iter().cloned()) {
                let sheet = Sheet::new(&zones, &words);
                let wide = sheet.rows.iter().map(|row| text::width(row, sheet.big)).max();
                let [left, star, ..] = sheet.star;
                let (right, low) = if zones.upright { (zones.width, star) } else { (left, zones.height) };
                assert!(Some(right - LEFT) >= wide.map(|wide| wide + LEFT), "{screen:?}: {words}");
                assert!(sheet.top + 30 + sheet.rows.len() as i32 * sheet.step <= low, "{screen:?}: {words}");
                // Enough of who says it, and the pause.
                assert!(sheet.top > zones.top + 90, "{screen:?}: {words}");
            }
        }
    }
}
