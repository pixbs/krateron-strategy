//! The name as an organ of letters, and the first start.

use kit::sprite::{Paint, Sheet};
use kit::{Picture, Tone, motion};
use planet::Frame as Free;
use rules::planets;

use crate::map::{self, Map};
use crate::match_::PLAYER;
use crate::place::{Frame, Go, Place, Shared, room};
use crate::play::hud::Zones;
use crate::play::stage::{Room, Stage};
use crate::scenes::Scene;
use crate::{Control, Input, Key, Sound};

const NAME: [&str; 8] = ["K", "R", "A", "T", "E", "R", "O", "N"];
/// How much higher than the lowest letter each one stands.
const HIGHER: [i32; 8] = [0, 14, 6, 26, 18, 4, 22, 10];
/// From one letter to the next, and the width of the name.
const STEP: i32 = 32;
const WIDTH: i32 = 248;
/// Rows of a letter before its side begins.
const TOP: i32 = 36;
/// The next letter begins to rise so many milliseconds later.
const NEXT: f64 = 50.;
/// Milliseconds until all letters stand.
const RISEN: f64 = 7. * NEXT + 160.;
/// Milliseconds until the very first start goes on by itself.
const FIRST: f64 = 1500.;
/// Milliseconds until the planet lies where the next place has it.
const AWAY: f64 = 400.;

pub(crate) struct Title {
    stage: Stage,
    /// The place of its planet on the map.
    map: Map,
    /// The campaign is done: every pipe has its light.
    done: bool,
    /// Where it leads.
    to: Go,
    /// Milliseconds since it stands here, and since it began to leave.
    time: f64,
    leaves: Option<f64>,
}

/// The game starts with the title, but a match that was left goes on at once.
pub(crate) fn start(shared: &Shared) -> Go {
    if shared.save.playing.is_some() { Go::Left } else { Go::Title }
}

impl Title {
    /// Under the planet that comes next. Nothing is won: the first start.
    pub fn new(shared: &Shared) -> Self {
        let first = !planets().iter().any(|planet| shared.save.has_won(planet));
        let to = if first { Go::Play { level: planets()[0].id, hard: false } } else { Go::Map };
        let map = Map::new(shared);
        let stage = Stage::new(map.rests(&Zones::new(&shared.screen)).0);
        let done = shared.save.given().contains(&"end");
        Self { stage, map, done, to, time: 0., leaves: None }
    }

    /// The letters, and light that climbs in the A, at the end in all.
    fn letters(&self, picture: &mut Picture, zones: &Zones, still: bool) {
        let left = (zones.width - WIDTH).div_euclid(2);
        let floor = zones.bottom + if zones.upright { 40 } else { 16 };
        let time = if still { f64::MAX } else { self.time };
        for (i, name) in NAME.into_iter().enumerate() {
            let letter = Sheet::Title.sprite(name).expect("the file has this letter");
            let (x, way) = (left + i as i32 * STEP, floor + HIGHER[i] + TOP);
            let high = match self.leaves {
                Some(ms) => motion::sink(ms, way),
                None => motion::rise(time - i as f64 * NEXT, way),
            };
            let y = zones.height - high;
            letter.draw(picture, x, y, Paint::default());
            for column in 0..letter.width {
                if let Some(tone) = letter.tone(column, letter.height - 1, Paint::default()) {
                    picture.fill(x + column, y + letter.height, 1, high - letter.height, tone);
                }
            }
            let after = RISEN + if self.done { i as f64 * motion::CLIMB_NEXT } else { 0. };
            let light = motion::climb(time - after, way - letter.height);
            let top = (zones.height - light).max(y + letter.height);
            let foot = |column: i32| letter.tone(column, letter.height - 1, Paint::default());
            let pipe =
                |column: &i32| foot(*column) == Some(Tone::Night) && foot(column - 1) != Some(Tone::Night);
            let lit = if self.done { usize::MAX } else { usize::from(name == "A") };
            for pipe in (0..letter.width).filter(pipe).take(lit) {
                picture.fill(x + pipe + 3, top, 2, zones.height - top, Tone::side(PLAYER as u8));
            }
        }
    }
}

/// Where the planet lies over the name.
fn over(zones: &Zones) -> Room {
    let below = if zones.upright { zones.bottom + 150 } else { 96 };
    let (width, height) = (zones.width as usize, zones.height as usize);
    let frame = Free {
        width,
        height,
        above: f64::from(zones.top + 6),
        below: below.into(),
        point: zones.points.into(),
    };
    Room { x: 0, y: 0, frame }
}

/// `part` of the way from one room to the other.
fn between(from: Room, to: Room, part: f64) -> Room {
    let way = |a: f64, b: f64| (a + (b - a) * part).round();
    let (a, b) = (from.frame, to.frame);
    let frame = Free {
        width: way(a.width as f64, b.width as f64) as usize,
        height: way(a.height as f64, b.height as f64) as usize,
        above: way(a.above, b.above),
        below: way(a.below, b.below),
        ..b
    };
    let place = |a: i32, b: i32| way(a.into(), b.into()) as i32;
    Room { x: place(from.x, to.x), y: place(from.y, to.y), frame }
}

impl Place for Title {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        if self.leaves.is_none() && matches!(input, Input::Press { .. } | Input::Key(Key::Accept)) {
            shared.output.sounds.push(Sound::Tap);
            self.leaves = Some(0.);
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let (zones, still) = (Zones::new(&shared.screen), shared.still);
        let before = self.time;
        self.time += seconds * 1000.;
        match &mut self.leaves {
            Some(ms) => *ms += seconds * 1000.,
            None if self.to != Go::Map && self.time >= FIRST => self.leaves = Some(0.),
            None => {}
        }
        if still && self.leaves.is_some() {
            self.leaves = Some(AWAY);
        }
        let part = (self.leaves.unwrap_or(0.) / AWAY).min(1.);
        // Where the next place has the whole planet.
        let to = if self.to == Go::Map {
            let (_, [x, y, size]) = self.map.rests(&zones);
            let room = room(size, &zones);
            Room { x, y: y - room.frame.above as i32, ..room }
        } else {
            Room::of(&zones)
        };
        let part = part * part * (3. - 2. * part);
        self.stage.aside(0., 0.);
        let turned = self.stage.step(seconds, between(over(&zones), to, part), still);
        let moves = self.leaves.is_some() || !still && before < RISEN + 400. + 7. * motion::CLIMB_NEXT;
        let fresh = shared.stale || turned || moves;
        if fresh {
            picture.tones.fill(Tone::Glacier);
            self.stage.draw(picture);
            self.letters(picture, &zones, still);
        }
        let first = (self.to != Go::Map).then_some((FIRST - self.time).max(0.) / 1000.);
        let next =
            if moves { Some(0.) } else { [self.stage.next(), first].into_iter().flatten().reduce(f64::min) };
        Frame { fresh, next, go: (part >= 1.).then_some(self.to) }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let zones = Zones::new(&shared.screen);
        let name = if self.to == Go::Map { "Map" } else { "Play" };
        vec![Control { name: name.into(), place: [0, 0, zones.width, zones.height], on: true }]
    }
}

/// So many planets are won, all letters stand.
fn scene(won: usize) -> Box<dyn Place> {
    let title = Title::new(&map::shown(won, 0));
    Box::new(Title { time: RISEN + 400. + 7. * motion::CLIMB_NEXT, ..title })
}

pub(crate) const SCENES: &[Scene] = &[("title", || scene(3)), ("title-done", || scene(16))];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;

    const FRAME: f64 = 1. / 60.;

    fn begin(saved: &str) -> (Shared, Title, Picture) {
        let mut shared = Shared::new(Some(saved));
        shared.screen = Screen { width: 1170, height: 2532, density: 3., covered: [47., 0., 34., 0.] };
        let (title, picture) = (Title::new(&shared), shared.screen.picture());
        (shared, title, picture)
    }

    /// Seconds until it goes on, and where.
    fn wait((shared, title, picture): &mut (Shared, Title, Picture), most: f64) -> Option<(f64, Go)> {
        (0..(most / FRAME) as u32).find_map(|i| {
            let go = title.frame(shared, FRAME, picture).go;
            go.map(|go| (f64::from(i) * FRAME, go))
        })
    }

    fn won() -> String {
        format!("won 31\n{}.\n", planets()[0].first)
    }

    #[test]
    fn the_first_start_leads_to_stolpen_by_itself() {
        let mut first = begin("");
        assert_eq!(start(&first.0), Go::Title);
        let (seconds, go) = wait(&mut first, 3.).unwrap();
        assert_eq!(go, Go::Play { level: 31, hard: false });
        assert!((1.5..2.5).contains(&seconds), "{seconds}");
        // The match begins with a new stage: nothing may jump.
        let (shared, _, picture) = first;
        let mut stage = Stage::new(&planets()[0].first);
        stage.arrive();
        stage.step(0., Room::of(&Zones::new(&shared.screen)), false);
        let mut opened = shared.screen.picture();
        stage.draw(&mut opened);
        let differ = picture.tones.iter().zip(&opened.tones).filter(|(a, b)| a != b).count();
        assert!(differ < picture.tones.len() / 100, "{differ} pixels");
    }

    #[test]
    fn a_later_start_waits_for_a_tap() {
        let mut later = begin(&won());
        assert_eq!(wait(&mut later, 5.), None);
        later.1.input(&mut later.0, Input::Press { id: 0, x: 9., y: 9. });
        assert_eq!(wait(&mut later, 1.).unwrap().1, Go::Map);
    }

    #[test]
    fn a_match_that_was_left_goes_on_at_once() {
        assert_eq!(start(&begin("match 1\nend\n.\n").0), Go::Left);
    }
}
