//! The small planet under the pause sign, and the way out to the whole planet and back.

use kit::column::finger;
use kit::{Picture, Tone};
use planet::Vec3;
use rules::{State, Tile};

use super::hud::Zones;
use super::stage::Stage;
use super::{Hand, Play};
use crate::ball::{self, Ball, Spot};
use crate::match_::Match;
use crate::place::{Place, Shared};
use crate::scenes::Scene;
use crate::{Control, Input, Key};

/// Smaller planets are seen whole.
const LEAST: usize = 4;
/// From the edge of the ball to the ring around it.
const RING: i32 = 3;

#[derive(Default)]
pub(crate) struct Small {
    ball: Option<Ball>,
    /// What `spots` show.
    seen: Option<Seen>,
    spots: Vec<Spot>,
    /// The finger that came down on it.
    held: Option<u32>,
    /// The planet is seen whole.
    whole: bool,
}

#[derive(PartialEq)]
struct Seen {
    view: [Vec3; 3],
    tiles: Vec<Tile>,
    radius: i32,
}

impl Small {
    /// Goes on by some seconds. True if it has to be drawn anew.
    pub fn step(&mut self, shared: &Shared, stage: &Stage, _seconds: f64) -> bool {
        let Some(state) = state(shared) else { return false };
        let (view, [.., radius]) = (stage.view(), circle(&Zones::new(&shared.screen)));
        let same = |seen: &Seen| seen.view == view && seen.radius == radius && seen.tiles == state.tiles;
        if self.seen.as_ref().is_some_and(same) {
            return false;
        }
        let ball = self.ball.get_or_insert_with(|| Ball::new(state.n));
        self.spots = ring(radius);
        self.spots.extend(ball.spots(state, view, radius));
        self.seen = Some(Seen { view, tiles: state.tiles.clone(), radius });
        true
    }

    pub fn draw(&self, picture: &mut Picture, shared: &Shared, zones: &Zones) {
        if state(shared).is_some() {
            let [x, y, _] = circle(zones);
            ball::draw(picture, &self.spots, [x, y]);
        }
    }

    /// True if it took the touch: then nobody else gets it. A finger that came down elsewhere is not for it.
    pub fn input(&mut self, shared: &mut Shared, stage: &mut Stage, input: Input) -> bool {
        let zones = Zones::new(&shared.screen);
        let there = state(shared).is_some();
        let hits = |x, y| there && hits(&zones, zones.pixel(x, y));
        let taps = match input {
            Input::Key(Key::Whole) => true,
            Input::Press { id, x, y } if self.held.is_none() && hits(x, y) => {
                self.held = Some(id);
                false
            }
            Input::Move { id, .. } if self.held == Some(id) => false,
            Input::Release { id, x, y } if self.held == Some(id) => {
                self.held = None;
                hits(x, y)
            }
            Input::Cancel { id } if self.held == Some(id) => {
                self.held = None;
                false
            }
            _ => return false,
        };
        if taps {
            self.whole = !self.whole;
            stage.whole(self.whole);
        }
        true
    }

    /// Seconds until the next step is wanted.
    pub fn next(&self, _shared: &Shared) -> Option<f64> {
        None
    }

    pub fn controls(&self, shared: &Shared, zones: &Zones) -> Vec<Control> {
        let there =
            state(shared).map(|_| Control { name: "Small planet".into(), place: place(zones), on: true });
        there.into_iter().collect()
    }

    /// `Game::said`, behind what the match says.
    pub fn said(&self, _shared: &Shared) -> Vec<String> {
        Vec::new()
    }
}

/// The match, if its planet is so large that a small one stands beside it.
fn state(shared: &Shared) -> Option<&State> {
    shared.save.playing.as_ref().map(Match::state).filter(|state| state.n >= LEAST)
}

/// Its middle and its radius.
fn circle(zones: &Zones) -> [i32; 3] {
    if zones.upright { [zones.width - 29, zones.top + 75, 19] } else { [zones.width - 27, 41, 17] }
}

/// Where a finger hits it.
fn place(zones: &Zones) -> [i32; 4] {
    let [x, y, radius] = circle(zones);
    let far = radius + RING;
    finger([x - far, y - far, 2 * far + 1, 2 * far + 1], zones.points)
}

/// Round, so that the pause sign above it keeps its corners.
fn hits(zones: &Zones, (x, y): (i32, i32)) -> bool {
    let [left, top, wide, _] = place(zones);
    let (right, down) = (2 * (x - left) + 1 - wide, 2 * (y - top) + 1 - wide);
    right * right + down * down <= wide * wide
}

/// A line of night around the ball and the sky inside of it, so that the planet behind never touches it.
fn ring(radius: i32) -> Vec<Spot> {
    let sky = (radius + 2).pow(2) + 1;
    let night = (radius + RING).pow(2) + 2;
    let far = radius + RING;
    let all = (-far..=far).flat_map(|y| (-far..=far).map(move |x| (x, y)));
    let tone = |(x, y): (i32, i32)| match x * x + y * y {
        away if away <= sky => Some((x, y, Tone::Glacier)),
        away if away <= night => Some((x, y, Tone::Night)),
        _ => None,
    };
    all.filter_map(tone).collect()
}

fn small() -> Box<dyn Place> {
    let level = 17;
    let first = ball::played(level, 9);
    let game = Match::start(&rules::Level { first, ..rules::campaign().swap_remove(level - 1) });
    Box::new(Play::holding(game, Hand::default()))
}

pub(crate) const SCENES: &[Scene] = &[("small", small)];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::place::Place;
    use crate::play::table::Table;

    #[test]
    fn m_or_a_tap_on_it_leads_out_to_the_whole_planet_and_back() {
        let mut table = Table::new(17);
        let near = table.picture.tones.clone();
        let [x, y, _] = circle(&Zones::new(&table.shared.screen));
        for tap in [false, true] {
            let mut press = || {
                if tap {
                    table.tap(x, y);
                } else {
                    table.play.input(&mut table.shared, Input::Key(Key::Whole));
                    table.wait();
                }
                table.picture.tones.clone()
            };
            assert!(press() != near);
            assert!(press() == near);
        }
    }

    #[test]
    fn it_turns_in_the_same_picture_as_the_planet() {
        let mut table = Table::new(17);
        let zones = Zones::new(&table.shared.screen);
        let [x, y, radius] = circle(&zones);
        let ball = |picture: &Picture| -> Vec<Option<Tone>> {
            let row = |down| (-radius..=radius).map(move |right| (x + right, y + down));
            (-radius..=radius).flat_map(row).map(|(x, y)| picture.at(x, y)).collect()
        };
        let before = ball(&table.picture);
        let from = table.place([130, 300]);
        let to = table.place([190, 300]);
        table.play.input(&mut table.shared, Input::Press { id: 1, x: from.0, y: from.1 });
        table.play.input(&mut table.shared, Input::Move { id: 1, x: to.0, y: to.1 });
        table.play.frame(&mut table.shared, 1.0 / 60.0, &mut table.picture);
        let view = table.play.stage.as_ref().unwrap().view();
        assert!(ball(&table.picture) != before);
        assert!(table.play.small.seen.as_ref().is_some_and(|seen| seen.view == view));
    }

    #[test]
    fn a_planet_that_is_seen_whole_has_none() {
        let there = |level| Table::new(level).control("Small planet").is_some();
        assert_eq!([7, 11].map(there), [false, true]);
    }
}
