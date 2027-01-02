//! Several people at one device. Between their turns the planet is hidden, and it says whose turn it is until a tap.

use kit::key::{self, Form, Key as Cap, Touch};
use kit::plate::Told;
use kit::{Picture, Tone, shape, text};
use rules::{Command, Free, Side, State};

use super::hud::Zones;
use super::{Play, line};
use crate::free::scenery;
use crate::match_::{Match, PLAYER, Seat, Terms, called};
use crate::place::{Frame, Go, Main, Place, Row, Shared, places};
use crate::scenes::Scene;
use crate::settings::once;
use crate::space::draw_stars;
use crate::store::{house, looks_out};
use crate::words::word;
use crate::{Control, Input, Key, Sound, ball, free};

/// Seconds in which a tap is still the last one of the person before.
const LATE: f64 = 0.5;
/// Pictures a second: the star beats, and light blinks in the sky.
const BEAT: f64 = 12.;
/// The hexagon of a base, from its middle to its upper corner.
const RADIUS: i32 = 31;
/// Below the middle of that hexagon: the colour of the side, its name, what it says.
const ROWS: [i32; 3] = [RADIUS + 5, RADIUS + 20, RADIUS + 46];

/// A match, and what stands between the turns of its people. With one person it is the match alone.
pub(crate) struct People {
    play: Play,
    cover: Option<Cover>,
    /// The side whose person has the device.
    holds: Side,
    go: Option<Go>,
}

impl People {
    pub fn new(play: Play) -> Self {
        Self { play, cover: None, holds: PLAYER, go: None }
    }

    /// Whether the device waits for somebody. The pause stands before that.
    fn waits(&mut self, shared: &mut Shared) -> bool {
        self.play.ready(shared);
        // The last one stays after the end, when the match is no longer kept.
        let Some(game) = &shared.save.playing else { return false };
        self.holds = called(game.state(), PLAYER);
        if let Some(side) = game.rests().filter(|_| !self.play.pause.is_open()) {
            self.cover.get_or_insert_with(|| Cover::new(side, game));
        }
        self.cover.is_some()
    }

    fn sit(&mut self, shared: &mut Shared) {
        self.cover = None;
        let Some(game) = &mut shared.save.playing else { return };
        game.sit();
        self.play.sit(shared);
        shared.output.sounds.push(Sound::Tap);
        shared.stale = true;
    }
}

impl Place for People {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        if !self.waits(shared) {
            return self.play.input(shared, input);
        }
        if input == Input::Key(Key::Back) {
            shared.output.sounds.push(Sound::Tap);
            self.go = Some(Go::Map);
        } else if self.cover.as_mut().is_some_and(|cover| cover.taken(input)) {
            self.sit(shared);
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        if self.waits(shared)
            && let Some(cover) = &mut self.cover
        {
            let fresh = cover.step(seconds, shared.still) || shared.stale;
            if fresh {
                cover.draw(picture, &Zones::new(&shared.screen));
            }
            let next = (!shared.still).then_some(1. / BEAT);
            return Frame { fresh, next, go: self.go.take() };
        }
        let frame = self.play.frame(shared, seconds, picture);
        if frame.fresh {
            swap(picture, self.holds);
        }
        frame
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        match &self.cover {
            Some(cover) => vec![cover.control(&Zones::new(&shared.screen))],
            None => self.play.controls(shared),
        }
    }

    fn reword(&mut self, shared: &Shared, again: bool) {
        self.play.reword(shared, again);
    }

    fn press(&mut self, shared: &mut Shared, control: usize) {
        if self.cover.is_some() {
            return self.sit(shared);
        }
        self.play.press(shared, control);
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn said(&self, shared: &Shared) -> Vec<String> {
        match &self.cover {
            Some(cover) => vec![cover.said()],
            None => self.play.said(shared),
        }
    }
}

/// Each side has its own colour, whoever has the device and is red to the match.
fn swap(picture: &mut Picture, holds: Side) {
    let [red, own] = [PLAYER, holds].map(|side| Tone::side(side as u8));
    if own != red {
        for tone in &mut picture.tones {
            *tone = match *tone {
                one if one == red => own,
                one if one == own => red,
                one => one,
            };
        }
    }
}

/// The planet is hidden.
struct Cover {
    side: Side,
    name: &'static str,
    /// What a base of this side looks like.
    house: Picture,
    seconds: f64,
    pressed: bool,
}

impl Cover {
    fn new(side: Side, game: &Match) -> Self {
        let mut house = house(game.scenery().looks[side as usize].buildings);
        swap(&mut house, side);
        let name = line::side(game.state(), side).text;
        Self { side, name, house, seconds: 0., pressed: false }
    }

    /// Whether the next person has taken the device.
    fn taken(&mut self, input: Input) -> bool {
        match input {
            Input::Press { .. } => self.pressed = self.seconds > LATE,
            Input::Release { .. } => return std::mem::take(&mut self.pressed),
            Input::Cancel { .. } => self.pressed = false,
            Input::Key(Key::Accept) => return self.seconds > LATE,
            _ => {}
        }
        false
    }

    fn step(&mut self, seconds: f64, still: bool) -> bool {
        let beat = |seconds: f64| (seconds * BEAT + 1e-6) as u64;
        let before = (beat(self.seconds), self.seconds == 0.);
        self.seconds += seconds;
        before.1 || !still && beat(self.seconds) != before.0
    }

    fn draw(&self, picture: &mut Picture, zones: &Zones) {
        draw_stars(picture, &free::HERE, self.seconds);
        let star = star(zones);
        let (top, low, x) = (zones.top + 12, star[1] - 14, zones.width / 2);
        // The planet with the base before its lower edge, and the words below.
        let below = ROWS[2] + 9;
        let radius = ((low - top - below) / 2).min(zones.width * 9 / 25).max(RADIUS);
        let y = top + (low - top - 2 * radius - below) / 2 + 2 * radius;
        ball::draw(picture, &ball::closed(radius), [x, y - radius]);
        let tone = Tone::side(self.side as u8);
        looks_out(picture, [x, y], RADIUS, Some(&self.house), tone);
        floor(picture, [x, y + ROWS[0]], RADIUS + 2, tone);
        text::centred(picture, self.name, x, y + ROWS[1], true, Tone::Snow);
        text::centred(picture, word!("over.text"), x, y + ROWS[2], false, Tone::Snow);
        let cap = Cap {
            form: Form::Star,
            state: key::State::Next,
            touch: if self.pressed { Touch::Pressed } else { Touch::None },
            word: word!("key.play"),
            ms: self.seconds * 1000.,
            ..Cap::default()
        };
        cap.draw(picture, star);
    }

    fn said(&self) -> String {
        format!("{}. {}", self.name, word!("over.text"))
    }

    fn control(&self, zones: &Zones) -> Control {
        Control { name: format!("{}. {}", self.said(), word!("key.play")), place: star(zones), on: true }
    }
}

/// The seat of a side: a hexagon that lies flat, with its edge below.
fn floor(picture: &mut Picture, [x, y]: [i32; 2], half: i32, tone: Tone) {
    let high = half / 4 + 1;
    let inside = |across: f64, down: f64| {
        let narrow = down.abs() * f64::from(half) * 0.4 / f64::from(high);
        down.abs() <= f64::from(high) && across.abs() <= f64::from(half) - narrow
    };
    for (down, tone) in [(3, Tone::Shade), (0, tone)] {
        shape::trace(picture, [x - half, y - high + down, 2 * half, 2 * high], inside, [tone; 2]);
    }
}

fn star(zones: &Zones) -> [i32; 4] {
    places(zones, Main::Outside(1), Row::None, &Told::default()).main[0]
}

/// The planet of the scenes, and who plays there: two people, and a bot between them.
const PLANET: Free = Free { size: 5, rivals: 2, sharp: 1, planet: 471 };

/// `change`: what has happened there.
fn three(change: impl FnOnce(&mut State)) -> Match {
    let mut level = PLANET.level();
    change(&mut level.first);
    let seats = vec![Seat::Person, Seat::Rival(1), Seat::Person];
    Match::with(&level, Terms { seats, scenery: scenery(&level), ..Terms::default() })
}

/// Red has ended the turn, and so has the bot: it is the turn of green.
fn second() -> Match {
    let mut game = three(|_| {});
    game.sit();
    game.send(Command::End).expect("the turn can always end");
    while game.rival().is_some() {}
    game
}

/// The same on the planet that free play has chosen.
fn scene(game: Match) -> Box<dyn Place> {
    let place = People::new(Play::scene(game));
    once(Box::new(place), |shared| shared.set_free(Some(PLANET)))
}

pub(crate) const SCENES: &[Scene] = &[
    ("hand-over", || scene(second())),
    ("hand-over-first", || scene(three(|_| {}))),
    ("people-turn", || {
        let mut game = second();
        game.sit();
        scene(game)
    }),
    ("people-won", || {
        scene(three(|state| {
            let free: Vec<_> = (0..state.tiles.len())
                .filter(|at| state.tiles[*at].land && state.tiles[*at].side.is_none())
                .collect();
            for (at, tile) in free.into_iter().enumerate() {
                state.tiles[tile].side = Some(if at % 5 == 0 { Side::Red } else { Side::Green });
            }
            (state.lost, state.winner) = ([7, 4, 3, 0], Some(Side::Green));
        }))
    }),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;
    use crate::play::table::PHONE;

    struct Device {
        shared: Shared,
        place: People,
        picture: Picture,
    }

    impl Device {
        fn new(game: Match) -> Self {
            let mut shared = Shared::new(None);
            (shared.calm, shared.still, shared.screen) = (true, true, PHONE);
            shared.set_free(Some(PLANET));
            let picture = shared.screen.picture();
            let mut device = Self { shared, place: People::new(Play::scene(game)), picture };
            device.wait(1.);
            device
        }

        fn wait(&mut self, seconds: f64) {
            self.shared.stale = true;
            self.place.frame(&mut self.shared, seconds, &mut self.picture);
        }

        /// A finger in the middle of the screen.
        fn tap(&mut self) {
            let Screen { width, height, .. } = PHONE;
            let (id, x, y) = (1, width as f32 / 2., height as f32 / 3.);
            self.place.input(&mut self.shared, Input::Press { id, x, y });
            self.place.input(&mut self.shared, Input::Release { id, x, y });
        }

        fn game(&self) -> &Match {
            self.shared.save.playing.as_ref().unwrap()
        }

        fn has(&self, side: Side) -> bool {
            self.picture.tones.contains(&Tone::side(side as u8))
        }
    }

    #[test]
    fn the_planet_is_hidden_until_the_next_person_taps() {
        let mut device = Device::new(three(|_| {}));
        assert_eq!(device.place.said(&device.shared), ["Red. It is your turn"]);
        device.tap();
        assert_eq!((device.game().rests(), device.place.controls(&device.shared).len() > 3), (None, true));
        device.place.input(&mut device.shared, Input::Key(Key::End));
        for _ in 0..400 {
            device.wait(0.5);
        }
        assert_eq!(device.game().rests(), Some(Side::Green));
        assert!(device.has(Side::Green) && !device.has(Side::Red) && !device.has(Side::Yellow));
        assert_eq!(device.place.controls(&device.shared).len(), 1);

        // The last tap of the person before is none of the next one.
        device.place.cover = None;
        device.wait(0.1);
        device.tap();
        assert!(device.game().rests().is_some());
        device.wait(1.);
        device.tap();
        device.wait(1.);
        assert_eq!(called(device.game().state(), PLAYER), Side::Green);
        assert!(device.has(Side::Red) && device.has(Side::Green), "both keep their colour");
    }

    #[test]
    fn whoever_wins_the_end_is_one_for_all_and_begins_again_with_the_same_seats() {
        for winner in [Side::Red, Side::Yellow, Side::Green] {
            let game = three(|state| state.winner = Some(winner));
            let seats = game.terms().clone();
            let mut device = Device::new(game);
            for _ in 0..3 {
                device.wait(1.);
            }
            let name = line::side(&PLANET.level().first, winner).text;
            let said = device.place.said(&device.shared).join(" ");
            assert!(said.contains(&format!("{name} has won")), "{said}");
            let save = &device.shared.save;
            assert!(save.playing.is_none() && save.done.is_empty() && save.counts.is_empty());
            let again = device.place.controls(&device.shared).len() - 1;
            device.place.press(&mut device.shared, again);
            assert_eq!((device.game().terms(), device.game().rests()), (&seats, Some(Side::Red)));
        }
    }
}
