//! The sky of a match: plain and still on the own turn, night with trails while a rival moves.

use kit::{Picture, Tone, bar};
use rules::Side;

use super::stage::Stage;
use crate::trails::Trails;

/// Seconds until the night is there, and until it is gone.
const DUSK: f64 = 0.6;
/// From the edge of the air to the innermost trail: the bar of land lies between them.
const GAP: f64 = 46.0;

#[derive(Default)]
pub(crate) struct Sky {
    /// How much of it is night, from 0 to 1.
    night: f64,
    /// Who moves, or moved last.
    side: Option<Side>,
    /// The clock of the trails.
    seconds: f64,
}

impl Sky {
    /// Goes on by some seconds. `rival`: who has the turn, if it is not the player. True while night falls or goes.
    pub fn step(&mut self, rival: Option<Side>, seconds: f64, still: bool) -> bool {
        self.side = rival.or(self.side);
        let (before, to) = (self.night, f64::from(u8::from(rival.is_some())));
        let far = if still { 1.0 } else { seconds / DUSK };
        self.night += (to - before).clamp(-far, far);
        if !still {
            // They rush while it changes.
            self.seconds += seconds * (1.0 + 9.0 * self.rush());
        }
        self.night != before
    }

    fn rush(&self) -> f64 {
        (self.night * std::f64::consts::PI).sin()
    }

    /// Words and signs on the sky have the tones of the night.
    fn is_dark(&self) -> bool {
        self.night > 0.5
    }

    /// What is as black as the night would be gone in it: a line of shade goes around it.
    fn edge(picture: &mut Picture, stage: &Stage) {
        let black = |picture: &Picture, x, y, sky| {
            picture.at(x, y) == Some(Tone::Night) && stage.is_sky([x, y]) == sky
        };
        for y in 0..picture.height as i32 {
            for x in 0..picture.width as i32 {
                if black(picture, x, y, false) {
                    for (x, y) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                        if black(picture, x, y, true) {
                            picture.set(x, y, Tone::Shade);
                        }
                    }
                }
            }
        }
    }

    /// Behind the planet, which is in the picture already.
    pub fn draw(&self, picture: &mut Picture, stage: &Stage) {
        // The planet comes with the sky of its day.
        if self.night == 0.0 {
            return;
        }
        let mut sky = picture.clone();
        if let Some([x, y, radius]) = stage.circle() {
            let radius = radius - bar::FAR;
            let [width, height] = [picture.width, picture.height].map(|long| long as f64);
            let corner = x.max(width - x).hypot(y.max(height - y));
            let part = self.night * self.night * (3.0 - 2.0 * self.night);
            let dusk = radius + part * (corner - radius + 2.0).max(0.0);
            for (row, tones) in sky.tones.chunks_exact_mut(picture.width).enumerate() {
                let half = (dusk * dusk - (row as f64 + 0.5 - y).powi(2)).max(0.0).sqrt();
                let [from, to] = [x - half, x + half].map(|at| at.round().clamp(0.0, width) as usize);
                tones[from..to].fill(Tone::Night);
            }
            let rush = self.rush();
            let trails = Trails {
                middle: [x, y],
                radius: radius + GAP,
                tones: [
                    Tone::Snow,
                    self.side.map_or(Tone::Glacier, |side| Tone::side(side as u8)),
                    Tone::Shade,
                ],
                long: [0.1 + rush, 0.3 + 2.0 * rush],
                fast: -0.22,
                seconds: self.seconds,
                within: dusk,
                ..Trails::default()
            };
            trails.draw(&mut sky);
        }
        stage.behind(picture, &sky);
        Self::edge(picture, stage);
        if self.is_dark() {
            picture.sky = Tone::Night;
        }
    }
}

#[cfg(test)]
mod tests {
    use rules::Command;

    use super::*;
    use crate::place::Place as _;
    use crate::play::table::Table;

    /// The planet with its sky, and which pixels show nothing but the sky.
    fn seen(table: &Table) -> (Picture, Vec<bool>) {
        let stage = table.play.stage.as_ref().unwrap();
        let (width, height) = (table.picture.width, table.picture.height);
        let mut picture = Picture::new(width, height, stage.sky());
        stage.draw(&mut picture);
        table.play.sky.draw(&mut picture, stage);
        let is_sky = |i: usize| stage.is_sky([(i % width) as i32, (i / width) as i32]);
        (picture, (0..width * height).map(is_sky).collect())
    }

    #[test]
    fn on_the_own_turn_the_sky_is_one_tone_also_while_a_unit_moves() {
        let mut table = Table::new(31);
        table.shared.still = false;
        let at = table.game().answers().useful.units[0];
        let to = table.game().answers().ways(at).unwrap().claim[0];
        let frame = |table: &mut Table| {
            table.play.frame(&mut table.shared, 0.1, &mut table.picture);
            seen(table)
        };
        let (before, sky) = frame(&mut table);
        table.play.act(&mut table.shared, Some(Command::Move { from: at, to }));
        for _ in 0..15 {
            let (after, still) = frame(&mut table);
            for i in (0..sky.len()).filter(|i| sky[*i] && still[*i]) {
                assert_eq!([before.tones[i], after.tones[i]], [Tone::Glacier; 2]);
            }
        }
        assert!(sky.iter().filter(|is| **is).count() > 50_000);
    }

    #[test]
    fn nothing_black_is_lost_in_the_night() {
        // Black land under a black sky.
        let mut table = Table::new(47);
        table.play.sky.step(Some(Side::Blue), 1.0, true);
        let (picture, sky) = seen(&table);
        let black = |i: usize| picture.tones[i] == Tone::Night;
        let touch = |i: usize| [i + 1, i + picture.width].into_iter().any(|j| black(j) && sky[i] != sky[j]);
        let inside = 0..sky.len() - picture.width;
        assert_eq!(inside.filter(|i| black(*i) && touch(*i)).count(), 0);
    }

    #[test]
    fn night_falls_in_dusk_and_at_once_with_less_motion() {
        let (mut sky, blue) = (Sky::default(), Some(Side::Blue));
        assert!(sky.step(blue, DUSK * 0.4, false) && !sky.is_dark());
        assert!(sky.step(blue, DUSK * 0.4, false) && sky.is_dark());
        sky.step(blue, DUSK, false);
        assert!(!sky.step(blue, 1.0, false), "it stays");
        assert!(sky.step(None, 0.0, true) && sky.night == 0.0);
        let clock = sky.seconds;
        assert!(sky.step(blue, 1.0, true) && sky.night == 1.0 && sky.seconds == clock);
    }
}
