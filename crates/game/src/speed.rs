//! How fast this device draws: a usual match near, then the worst that is known, ten seconds each, and how long their
//! pictures took. The game has no clock, the shell tells it: `Game::took`.

use std::f64::consts::TAU;

use kit::key::{Form, Key as Cap, State};
use kit::plate::Told;
use kit::{Picture, Tone, plate, text};
use planet::build::sphere::{dot, sphere};
use planet::build::world::{Kind, Pose, Race, Stand, Unit};
use planet::{Frame as Space, Globe, View};

use crate::ball::played;
use crate::place::{Frame, Go, Main, Place, Row, Shared, places};
use crate::play::hud::Zones;
use crate::play::stage::stand;
use crate::scenes::Scene;
use crate::words::word;
use crate::{Control, Input, Key, Sound};

/// Seconds for each of the two, and those at its start that do not count: a browser runs new code in haste first.
const LONG: f64 = 10.;
const WARM: f64 = 1.;
/// The most units a match shows side by side, and the high towers among them: as in `cargo x times`.
const UNITS: usize = 12;
const TOWERS: usize = 6;
/// Degrees the planet turns to both sides, and seconds until it is back.
const TURN: f64 = 5.;
const BACK: f64 = 5.;
/// The figures change so often in a second.
const BEAT: f64 = 2.;

/// From the right edge of one figure to that of the next, and the size of the plate.
const COLUMN: i32 = 62;
const PLATE: [i32; 2] = [232, 90];

#[derive(Default)]
struct Run {
    /// Milliseconds for each picture, and the seconds in which they came.
    took: Vec<f64>,
    seconds: f64,
}

impl Run {
    /// Milliseconds for a picture, usual and worst, and pictures a second.
    fn figures(&self) -> [String; 3] {
        let mut took = self.took.clone();
        took.sort_by(f64::total_cmp);
        let Some(worst) = took.last() else { return std::array::from_fn(|_| "-".into()) };
        let second = took.len() as f64 / self.seconds;
        let short = |ms: f64| if ms < 10. { format!("{ms:.1}") } else { format!("{ms:.0}") };
        [short(took[took.len() / 2]), short(*worst), format!("{second:.0}")]
    }
}

pub(crate) struct Speed {
    globes: [Globe; 2],
    runs: [Run; 2],
    figures: [[String; 3]; 2],
    /// Since the start. None: with less motion it begins with a tap.
    time: Option<f64>,
    /// Where one looks, in degrees to the east and to the north.
    at: [f64; 2],
    go: Option<Go>,
}

/// The star: back to where it was opened.
fn star(zones: &Zones) -> [i32; 4] {
    places(zones, Main::Outside(1), Row::None, &Told::default()).main[0]
}

impl Speed {
    pub fn new() -> Self {
        let state = played(11, 9);
        let tiles = sphere(state.n);
        let mut front: Vec<usize> = (0..tiles.len()).filter(|id| state.tiles[*id].land).collect();
        // The middle of all land: there the squads stand side by side, and there one looks.
        let middle = [0, 1, 2].map(|k| front.iter().map(|id| tiles[*id].ground.up[k]).sum::<f64>());
        let far = |id: &usize| -dot(tiles[*id].ground.up, middle);
        front.sort_by(|a, b| far(a).total_cmp(&far(b)));
        front.truncate(UNITS);
        let squad = |id: usize| {
            let at = front.iter().position(|one| *one == id)?;
            Some((at, Unit { rank: at as u8 % 3 + 1, pose: Pose::Ready }))
        };
        let all = 0..tiles.len();
        let usual = all.clone().map(|id| {
            let (stand, squad) = (stand(&state, id), squad(id));
            Stand {
                side: stand.side.max(u8::from(squad.is_some())),
                unit: squad.map(|(_, unit)| unit),
                ..stand
            }
        });
        let worst = all.map(|id| {
            let (stand, squad) = (stand(&state, id), squad(id));
            let kind = match stand.kind {
                Kind::Sea => Kind::Sea,
                _ if squad.is_some_and(|(at, _)| at < TOWERS) => Kind::Tower { high: true },
                _ => Kind::Panels,
            };
            Stand { kind, side: stand.side.max(1), unit: squad.map(|(_, unit)| unit) }
        });
        let globes = [
            Globe::of(state.n, usual.collect(), [Race::Basalt; 4]),
            Globe::of(state.n, worst.collect(), [Race::Shell; 4]),
        ];
        let runs = <[Run; 2]>::default();
        let [x, y, z] = middle;
        let at = [x.atan2(z), y.atan2(x.hypot(z))].map(f64::to_degrees);
        Self { at, globes, figures: runs.each_ref().map(Run::figures), runs, time: None, go: None }
    }

    fn tell(&self, picture: &mut Picture, zones: &Zones) {
        let [wide, high] = PLATE;
        let x = if zones.upright { (zones.width - wide) / 2 } else { 14 };
        let star = star(zones);
        let low = if zones.upright { star[1] } else { zones.height - zones.bottom - 6 };
        let y = low - 8 - high;
        Cap { word: word!("key.back"), form: Form::Star, state: State::Next, ..Cap::default() }
            .draw(picture, star);
        plate::bare(picture, [x, y, wide, high]);
        let right = |column: usize| x + wide - plate::FREE - (2 - column as i32) * COLUMN;
        for (column, head) in ["ms", "worst", "a second"].into_iter().enumerate() {
            text::line(
                picture,
                head,
                right(column) - text::width(head, false),
                y + plate::FREE,
                false,
                Tone::Shade,
            );
        }
        for (row, (name, figures)) in ["Match", "Towers"].into_iter().zip(&self.figures).enumerate() {
            let y = y + plate::FREE + 20 + row as i32 * text::line_height(true);
            text::line(picture, name, x + plate::FREE, y + 9, false, Tone::Night);
            for (column, figure) in figures.iter().enumerate() {
                text::line(picture, figure, right(column) - text::width(figure, true), y, true, Tone::Night);
            }
        }
    }
}

impl Place for Speed {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        let zones = Zones::new(&shared.screen);
        let [left, top, wide, high] = star(&zones);
        let is_star = |(x, y)| (left..left + wide).contains(&x) && (top..top + high).contains(&y);
        match input {
            Input::Release { x, y, .. } if !is_star(zones.pixel(x, y)) => {
                (self.runs, self.time) = (Default::default(), Some(0.));
            }
            Input::Release { .. } | Input::Key(Key::Back | Key::Accept) => {
                shared.output.sounds.push(Sound::Tap);
                self.go = Some(Go::Back);
            }
            _ => {}
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let took = shared.took.take();
        let before = self.time;
        self.time = match before {
            Some(time) => Some((time + seconds).min(2. * LONG)),
            None => (!shared.still).then_some(0.),
        };
        let time = self.time.unwrap_or(0.);
        // The picture before this one, and the time until this one.
        if let Some((took, before)) = took.zip(before)
            && before % LONG >= WARM
            && before < 2. * LONG
        {
            let run = &mut self.runs[(before / LONG) as usize];
            run.took.push(took * 1000.);
            run.seconds += seconds;
        }
        let plays = self.time.is_some_and(|time| time < 2. * LONG);
        let moved = self.time != before;
        if !moved && !shared.stale {
            return Frame { go: self.go.take(), ..Frame::default() };
        }
        if !plays || before.is_none_or(|before| (before * BEAT).floor() != (time * BEAT).floor()) {
            self.figures = self.runs.each_ref().map(Run::figures);
        }
        let zones = Zones::new(&shared.screen);
        let frame = Space {
            width: picture.width,
            height: picture.height,
            above: 0.,
            below: 0.,
            point: zones.points.into(),
        };
        let [east, north] = self.at;
        let view =
            View { lon: east + TURN * (time / BACK * TAU).sin(), lat: north - TURN, zoom: 1., roll: 0. };
        let globe = &mut self.globes[usize::from(time >= LONG)];
        *picture = globe.paint(view, frame, time as f32, true, false);
        self.tell(picture, &zones);
        Frame { fresh: true, next: plays.then_some(0.), go: self.go.take() }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let place = star(&Zones::new(&shared.screen));
        vec![Control { name: word!("key.back").into(), place, on: true }]
    }

    fn goes_back(&self) -> bool {
        true
    }
}

pub(crate) const SCENES: &[Scene] = &[("speed", || Box::new(Speed::new()) as Box<dyn Place>)];

#[cfg(test)]
mod tests {
    use crate::{Game, Input};

    /// A device that needs 20 milliseconds for a picture, one in ten 30, and shows 50 a second.
    #[test]
    fn it_tells_what_the_shell_has_measured_and_rests_after_both() {
        let mut game = Game::scene("speed").unwrap();
        let run = |game: &mut Game| {
            let mut pictures = 0;
            while game.frame(0.02).next.is_some() {
                game.took(if pictures % 10 == 0 { 0.03 } else { 0.02 });
                pictures += 1;
            }
            pictures
        };
        assert!((1000..1003).contains(&run(&mut game)));
        let written = kit::text::written(|| {
            game.input(Input::Hover { x: 0., y: 0. });
            game.frame(0.02);
        });
        let figures: Vec<_> = written.iter().map(|(text, _)| text.as_str()).collect();
        let match_ = figures.iter().position(|text| *text == "Match").unwrap();
        assert_eq!(figures[match_..], ["Match", "20", "30", "50", "Towers", "20", "30", "50"]);
        game.input(Input::Release { id: 0, x: 0., y: 0. });
        assert!(run(&mut game) >= 1000, "a tap begins it again");
    }
}
