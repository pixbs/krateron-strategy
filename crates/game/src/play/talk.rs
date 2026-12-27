//! Whin, who speaks in a match. While he does, no sign hops and only he can be pressed.

use kit::column::{self, Column};
use kit::sprite::Sheet;
use kit::{Picture, motion, plate, text};
use rules::{Command, Cover, Level, Rank, Side, Tile, TileId, Unit, neighbours};

use super::hand::Hand;
use super::hud::Zones;
use super::stage::Stage;
use super::{Begin, Play};
use crate::match_::{Match, PLAYER, find};
use crate::place::{Place, Shared};
use crate::scenes::Scene;
use crate::sound::Sound;
use crate::{Control, Input, Key};

/// Seconds until the other columns have sunk, and until his stands.
const SINKS: f64 = 0.12;
const RISES: f64 = 0.16;
/// So low nothing of him is seen.
const AWAY: i32 = -80;
/// Half as wide as a base: so far from his plate it stands free.
const ASIDE: i32 = 26;
/// Seconds the sign that waits for a tap is there, and away.
const WAITS: f64 = 0.5;

/// What he says at one moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Speech {
    /// The word for it in `Save::heard`.
    pub key: String,
    /// One plate after the other.
    pub pages: Vec<String>,
    /// Something was lost.
    pub low: bool,
    /// Where he looks.
    pub at: TileId,
}

#[derive(Default)]
pub(crate) struct Talk {
    speech: Option<Speech>,
    page: usize,
    /// Seconds since he began to come, or to go.
    time: f64,
    goes: bool,
    /// The finger that came down while his words stood there.
    held: Option<u32>,
    /// All that are down, whoever they are for.
    fingers: Vec<u32>,
}

impl Talk {
    pub fn speaks(&self) -> bool {
        self.speech.is_some()
    }

    /// What he speaks of now.
    pub fn is_about(&self, tile: TileId) -> bool {
        self.speech.as_ref().is_some_and(|speech| speech.at == tile)
    }

    /// Every input of the match: he does not come while a finger is down, for it would never be seen to lift.
    pub fn count(&mut self, input: Input) {
        match input {
            Input::Press { id, .. } => self.fingers.push(id),
            Input::Release { id, .. } | Input::Cancel { id } => self.fingers.retain(|finger| *finger != id),
            _ => {}
        }
    }

    pub fn is_touched(&self) -> bool {
        !self.fingers.is_empty()
    }

    /// He comes, and the planet turns if what he speaks of would lie under him or out of sight.
    pub fn begin(&mut self, speech: Speech, stage: &mut Stage, zones: &Zones) {
        let [left, top, right, low] = free(&speech, zones);
        let lies = |[x, y]: [i32; 2]| (left..right).contains(&x) && (top..low).contains(&y);
        if stage.at(speech.at, 0.0).is_some_and(lies) {
            stage.turn_to(speech.at);
        } else {
            stage.bring(speech.at, [left, top, right, low]);
        }
        (self.speech, self.page, self.time, self.goes, self.held) = (Some(speech), 0, 0.0, false, None);
    }

    /// The match began anew: nothing of what he spoke of is there.
    pub fn stop(&mut self) {
        self.speech = None;
    }

    /// His words stand there, and wait.
    fn stands(&self) -> bool {
        self.speaks() && !self.goes && self.time >= SINKS + RISES
    }

    /// Goes on by some seconds. True if it has to be drawn anew.
    pub fn step(&mut self, seconds: f64, still: bool) -> bool {
        if !self.speaks() {
            return false;
        }
        let before = (self.stands(), self.waits());
        self.time += seconds;
        if still {
            self.time = self.time.max(SINKS + RISES);
        }
        if self.goes && self.time >= SINKS {
            self.speech = None;
        }
        !self.stands() || before != (true, self.waits())
    }

    fn waits(&self) -> bool {
        (self.time - SINKS - RISES).rem_euclid(2.0 * WAITS) < WAITS
    }

    pub fn draw(&self, picture: &mut Picture, zones: &Zones, still: bool) {
        let Some(speech) = &self.speech else { return };
        let up = column::up(zones.big, zones.bottom);
        let ms = self.time * 1000.0;
        let high = match () {
            () if self.goes => motion::sink(ms, up - AWAY),
            () => motion::rise(ms - SINKS * 1000.0, up - AWAY),
        };
        let figure = Sheet::Figures.sprite(if speech.low { "whin-low" } else { "whin" });
        Column::new(figure.expect("he is drawn"), zones.big).draw(picture, 0, AWAY + high);
        if self.stands() {
            let [x, y, width, height] = place(zones, &speech.pages[self.page]);
            plate::beak(picture, [x, y + height, width], &speech.pages[self.page], still || self.waits());
        }
    }

    /// He has the whole screen. Gives what he said once its last word was tapped away.
    pub fn input(&mut self, shared: &mut Shared, input: Input) -> Option<Speech> {
        let on = match input {
            Input::Press { id, .. } => {
                self.held = self.stands().then_some(id);
                false
            }
            Input::Release { id, .. } => self.held.take_if(|held| *held == id).is_some(),
            Input::Cancel { .. } => {
                self.held = None;
                false
            }
            Input::Key(Key::Accept | Key::End) => self.stands(),
            _ => false,
        };
        if !on {
            return None;
        }
        shared.output.sounds.push(Sound::Tap);
        let speech = self.speech.as_ref()?;
        if self.page + 1 < speech.pages.len() {
            (self.page, self.time) = (self.page + 1, SINKS + RISES);
            return None;
        }
        (self.goes, self.time) = (true, 0.0);
        self.speech.clone()
    }

    /// Whether a finger lifts beside his plate.
    pub fn is_beside(&self, zones: &Zones, input: Input) -> bool {
        let Input::Release { x, y, .. } = input else { return false };
        let ((x, y), [left, top, width, height]) =
            (zones.pixel(x, y), self.words().map_or([0; 4], |words| place(zones, words)));
        !((left..left + width).contains(&x) && (top..top + height).contains(&y))
    }

    /// Seconds until the next step is wanted.
    pub fn next(&self, shared: &Shared) -> Option<f64> {
        match () {
            () if !self.speaks() => None,
            () if !self.stands() => Some(1.0 / 60.0),
            () => (!shared.still).then(|| WAITS - (self.time - SINKS - RISES).rem_euclid(WAITS)),
        }
    }

    fn words(&self) -> Option<&str> {
        self.speech.as_ref().filter(|_| !self.goes).map(|speech| speech.pages[self.page].as_str())
    }

    pub fn controls(&self, zones: &Zones) -> Vec<Control> {
        let place = |words| Control { name: "Go on".into(), place: place(zones, words), on: true };
        self.words().map(place).into_iter().collect()
    }

    /// `Game::said`, behind what the match says.
    pub fn said(&self) -> Option<String> {
        self.words().map(|words| format!("Whin: {words}"))
    }
}

/// The plate of his words, and its width on every screen.
fn place(zones: &Zones, words: &str) -> [i32; 4] {
    let width = width(zones);
    let height = plate::beak_rows(words, width) * text::line_height(false) + 11;
    let low = zones.height - column::up(zones.big, zones.bottom) - if zones.low() { 10 } else { 40 };
    [55, low - height, width, height]
}

/// What he leaves free with all his plates: left, top, right and lower edge for the middle of a tile.
fn free(speech: &Speech, zones: &Zones) -> [i32; 4] {
    let high = speech.pages.iter().map(|words| place(zones, words)[1]).min().unwrap_or(zones.height);
    let (top, right) = (zones.top + 3 * ASIDE, zones.width - ASIDE);
    if zones.upright {
        [ASIDE, top, right, high - ASIDE / 2]
    } else {
        [55 + width(zones) + ASIDE, top, right, zones.height - ASIDE]
    }
}

fn width(zones: &Zones) -> i32 {
    if zones.upright { zones.width - 61 } else { 152 }
}

/// A planet of the map after its first turn, in which blue does this.
fn told(planet: u32, change: fn(&mut Level), blue: Option<Command>) -> Box<dyn Place> {
    let mut level = find(&[], planet).expect("a planet of the map").clone();
    change(&mut level);
    let mut game = Match::start(&level);
    for command in [Some(Command::End), blue].into_iter().flatten() {
        game.send(command).expect("a scene does what its level allows");
    }
    while game.rival().is_some() {}
    Box::new(Play::new(Begin::Told(Box::new(game)), Hand::default()))
}

/// The player's base on Fingal, and a tile of blue beside it.
fn besieged(level: &Level) -> [TileId; 2] {
    let state = &level.first;
    let base = |at: &TileId| state.tiles[*at].side == Some(PLAYER) && state.tiles[*at].cover == Cover::Base;
    let base = (0..state.tiles.len()).find(base).expect("the player has a base");
    let beside = |at: &&TileId| state.tiles[**at].land && state.tiles[**at].side.is_none();
    [*neighbours(state.n, base).iter().find(beside).expect("free land beside it"), base]
}

pub(crate) const SCENES: &[Scene] = &[
    ("talk", || Box::new(Play::start(31, false))),
    ("talk-dark", || {
        let hungry = |level: &mut Level| {
            level.first.stores.values_mut().for_each(|store| store.energy = 0);
            let bare = |tile: &&mut Tile| tile.side == Some(PLAYER) && tile.cover == Cover::Empty;
            for tile in level.first.tiles.iter_mut().filter(bare) {
                tile.unit = Some(Unit { side: Side::Red, rank: Rank::Two, born: 0, acted: false });
            }
        };
        told(32, hungry, None)
    }),
    ("talk-base", || {
        let [from, to] = besieged(find(&[], 33).expect("a planet of the map"));
        let attack = |level: &mut Level| {
            let [from, base] = besieged(level);
            // Red has the base and the tile of a unit, blue the way to them.
            for (at, tile) in level.first.tiles.iter_mut().enumerate().filter(|(_, tile)| tile.land) {
                if at != base && tile.unit.is_none() {
                    tile.side = Some(Side::Blue);
                }
            }
            level.first.tiles[from].unit =
                Some(Unit { side: Side::Blue, rank: Rank::Two, born: 0, acted: false });
        };
        told(33, attack, Some(Command::Move { from, to }))
    }),
];

#[cfg(test)]
mod tests {
    use rules::planets;

    use super::*;
    use crate::Screen;

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };
    const LYING: Screen = Screen { width: 1688, height: 780, density: 2.0, covered: [0.0, 47.0, 21.0, 47.0] };
    const DESKTOP: Screen = Screen { width: 1440, height: 900, density: 1.0, covered: [0.0; 4] };

    #[test]
    fn he_says_it_in_four_rows() {
        for screen in [PHONE, LYING, DESKTOP] {
            let width = width(&Zones::new(&screen));
            let says = planets().iter().flat_map(|planet| &planet.says).filter(|(moment, _)| moment != "win");
            let long: Vec<_> = says.filter(|(_, words)| plate::beak_rows(words, width) > 4).collect();
            assert!(long.is_empty(), "{width} wide: {long:?}");
        }
    }

    #[test]
    fn what_he_speaks_of_stands_free() {
        for screen in [PHONE, LYING, DESKTOP] {
            let zones = Zones::new(&screen);
            for planet in [31, 32, 34, 46] {
                let mut shared = Shared { screen, still: true, ..Shared::new(None) };
                let mut play = Play::start(planet, false);
                play.frame(&mut shared, 0.0, &mut screen.picture());
                let speech = play.talk.speech.as_ref().expect("he begins");
                let [x, y] = play.stage.as_ref().unwrap().at(speech.at, 0.0).expect("it is in sight");
                let [left, top, right, low] = free(speech, &zones);
                let lies = (left - 1..=right).contains(&x) && (top - 1..=low).contains(&y);
                assert!(lies, "planet {planet}, {screen:?}: {x}, {y} in {:?}", free(speech, &zones));
            }
        }
    }
}
