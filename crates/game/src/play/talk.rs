//! Who speaks in a match. While somebody does, no sign hops and only he can be pressed.

use kit::Picture;
use rules::{Command, Cover, Figure, Level, Mood, Rank, Say, Side, Store, Tile, TileId, Unit, neighbours};

use super::figure::{self, Turns};
use super::hand::Hand;
use super::hud::Zones;
use super::stage::Stage;
use super::{Begin, Play};
use crate::match_::{Match, PLAYER, find};
use crate::place::{Place, Shared};
use crate::scenes::Scene;
use crate::sound::Sound;
use crate::{Control, Input, Key, Output};

/// Half as wide as a base: so far from his plate it stands free.
const ASIDE: i32 = 26;
/// Seconds the sign that waits for a tap is there, and away.
const WAITS: f64 = 0.5;

/// What is said at one moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Speech {
    /// The words for it in `Save::heard`.
    pub keys: Vec<String>,
    /// One plate after the other.
    pub pages: Vec<Say>,
    /// Where they look.
    pub at: TileId,
}

#[derive(Default)]
pub(crate) struct Talk {
    speech: Option<Speech>,
    page: usize,
    /// Who comes and who goes.
    turns: Turns,
    /// Seconds since all his words stand there.
    time: f64,
    goes: bool,
    /// The finger that came down while his words stood there.
    held: Option<u32>,
    /// All that are down, whoever they are for.
    fingers: Vec<u32>,
    /// Where a finger came down while he was there.
    down: Option<(u32, f32, f32)>,
    /// He came in the middle of a turn.
    pub cuts_in: bool,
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
            Input::Press { id, x, y } => {
                self.fingers.push(id);
                self.down = self.speaks().then_some((id, x, y));
            }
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
        (self.speech, self.page, self.goes, self.held) = (Some(speech), 0, false, None);
        (self.turns, self.time) = Default::default();
    }

    /// The match began anew: nothing of what he spoke of is there.
    pub fn stop(&mut self) {
        self.speech = None;
    }

    /// His words stand there, and wait.
    fn stands(&self) -> bool {
        self.speaks() && !self.goes && self.turns.stands()
    }

    /// Goes on by some seconds. True if it has to be drawn anew.
    pub fn step(&mut self, output: &mut Output, seconds: f64, still: bool) -> bool {
        if !self.speaks() {
            return false;
        }
        let waited = self.waits();
        if !self.turns.tells() {
            self.time += seconds;
        }
        let Some(say) = self.speech.as_ref().map(|speech| &speech.pages[self.page]) else { return false };
        let fresh = self.turns.step(output, seconds, still, say.who, (!self.goes).then_some(say));
        if self.goes && self.turns.is_gone() {
            self.speech = None;
        }
        fresh || waited != self.waits()
    }

    fn waits(&self) -> bool {
        self.time.rem_euclid(2.0 * WAITS) < WAITS
    }

    pub fn draw(&mut self, picture: &mut Picture, zones: &Zones, still: bool) {
        let stands = self.stands();
        let Some(speech) = &self.speech else { return };
        let say = &speech.pages[self.page];
        let words = stands.then_some(say);
        self.turns.draw(picture, zones, (say.who, say.mood), words, [self.goes, still]);
        if stands {
            self.turns.say(picture, zones, say, still || self.waits());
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
        if self.turns.tells() {
            self.turns.tell();
            return None;
        }
        let speech = self.speech.as_ref()?;
        if let Some(next) = speech.pages.get(self.page + 1) {
            self.turns.go_on(&speech.pages[self.page], next);
            (self.page, self.time) = (self.page + 1, 0.0);
            return None;
        }
        (self.goes, self.turns) = (true, Turns::default());
        self.speech.clone()
    }

    /// Whether a finger lifts where it came down.
    pub fn lifts(&self, input: Input) -> bool {
        let Input::Release { id, x, y } = input else { return false };
        self.down.is_some_and(|(down, left, top)| down == id && (x - left).hypot(y - top) < 24.0)
    }

    /// He goes before all is said. None if he goes already.
    pub fn leave(&mut self) -> Option<Speech> {
        if self.goes {
            return None;
        }
        (self.goes, self.turns) = (true, Turns::default());
        self.speech.clone()
    }

    /// Whether a finger lifts beside his plate.
    pub fn is_beside(&self, zones: &Zones, input: Input) -> bool {
        let Input::Release { x, y, .. } = input else { return false };
        let ((x, y), [left, top, width, height]) =
            (zones.pixel(x, y), self.says().map_or([0; 4], |say| figure::place(zones, say)));
        !((left..left + width).contains(&x) && (top..top + height).contains(&y))
    }

    /// Seconds until the next step is wanted.
    pub fn next(&self, shared: &Shared) -> Option<f64> {
        if !self.speaks() {
            return None;
        }
        let blink = (!shared.still && !self.turns.tells()).then(|| WAITS - self.time.rem_euclid(WAITS));
        let moves = self.turns.next(shared.still);
        moves.into_iter().chain(blink).reduce(f64::min)
    }

    fn says(&self) -> Option<&Say> {
        self.speech.as_ref().filter(|_| !self.goes).map(|speech| &speech.pages[self.page])
    }

    pub fn controls(&self, zones: &Zones) -> Vec<Control> {
        let place = |say| Control { name: "Go on".into(), place: figure::place(zones, say), on: true };
        self.says().map(place).into_iter().collect()
    }

    /// `Game::said`, behind what the match says.
    pub fn said(&self) -> Option<String> {
        self.says().map(|say| format!("{}: {}", figure::name(say.who), say.words))
    }
}

/// What they leave free with all their plates: left, top, right and lower edge for the middle of a tile.
fn free(speech: &Speech, zones: &Zones) -> [i32; 4] {
    let low = speech.pages.iter().map(|say| figure::top(zones, say)).min().unwrap_or(zones.height);
    [ASIDE, zones.top + 3 * ASIDE, zones.width - ASIDE, low - ASIDE / 2]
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

/// Two free tiles side by side, the second one apart from all land of a side.
fn astray(level: &Level) -> [TileId; 2] {
    let state = &level.first;
    let free = |at: TileId| state.tiles[at].land && state.tiles[at].side.is_none();
    let apart = |at: TileId| neighbours(state.n, at).iter().all(|at| state.tiles[*at].side.is_none());
    let pair = |to: TileId| Some([*neighbours(state.n, to).iter().find(|from| free(**from))?, to]);
    (0..state.tiles.len()).filter(|to| free(*to) && apart(*to)).find_map(pair).expect("land far from all")
}

/// The first planet, but these begin.
fn tale(says: &[(Figure, Mood, &str)]) -> Box<dyn Place> {
    let say =
        |&(who, mood, words): &_| Say { moment: "start".into(), who, mood, words: str::to_owned(words) };
    let level = find(&[], 31).expect("a planet of the map").clone();
    let level = Level { says: says.iter().map(say).collect(), ..level };
    Box::new(Play::new(Begin::Tale(Box::new(level)), Hand::default()))
}

pub(crate) const SCENES: &[Scene] = &[
    ("talk", || Box::new(Play::start(31, false))),
    ("talk-two", || {
        tale(&[
            (Figure::Hood, Mood::Calm, "Psst. Over here. No, do not look at me. Look normal."),
            (Figure::Ring, Mood::Calm, "Everybody can see you, Hood. You are black, and the snow is white."),
            (
                Figure::Hood,
                Mood::Thinking,
                "I need somebody good. Are you good? Fight my troop, just a little.",
            ),
        ])
    }),
    ("talk-name", || {
        tale(&[(
            Figure::Commander,
            Mood::Worried,
            "Would you attack us, please? A real attack, with everything you have.",
        )])
    }),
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
    ("talk-founds", || {
        let [from, to] = astray(find(&[], 47).expect("a planet of the map"));
        let alone = |level: &mut Level| {
            let [from, _] = astray(level);
            level.first.tiles[from].unit =
                Some(Unit { side: Side::Blue, rank: Rank::One, born: 0, acted: false });
        };
        told(47, alone, Some(Command::Move { from, to }))
    }),
    ("talk-poor", || {
        let rich = |level: &mut Level| {
            for (at, store) in &mut level.first.stores {
                if level.first.tiles[*at].side == Some(PLAYER) {
                    *store = Store { ore: 2, energy: 20 };
                }
            }
        };
        told(47, rich, None)
    }),
];

#[cfg(test)]
mod tests {
    use kit::plate;
    use rules::{planets, read_levels};

    use super::*;
    use crate::Screen;

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };
    const LYING: Screen = Screen { width: 1688, height: 780, density: 2.0, covered: [0.0, 47.0, 21.0, 47.0] };
    const DESKTOP: Screen = Screen { width: 1440, height: 900, density: 1.0, covered: [0.0; 4] };

    /// Every spoken line of the stories, as a level says it.
    fn story() -> Vec<Say> {
        let rows = include_str!("../../../../docs/story.md").lines();
        let cells = rows.map(|row| row.split(" | ").collect::<Vec<_>>());
        let lines = cells.filter_map(|cells| match cells[..] {
            [when, who, words] => {
                let moment = match when {
                    "| before" => "start",
                    "| match" => "claim",
                    "| after" => "win",
                    "| loss" => "loss",
                    _ => return None,
                };
                let who = who.replace(',', "").to_lowercase();
                Some(format!("say {moment} {who}: {}\n", words.trim_end_matches(" |")))
            }
            _ => None,
        });
        let level = format!("level 1 One\nplanet 2\nland 0\nred 0\nbase 0\n{}", lines.collect::<String>());
        read_levels(&level).unwrap().remove(0).says
    }

    #[test]
    fn the_stories_fit_their_plates_on_the_smallest_phone() {
        let (story, zones) = (story(), Zones::new(&PHONE));
        assert_eq!((story.len(), zones.width), (180, 260));
        for say in story {
            let [_, _, width, _] = figure::place(&zones, &say);
            assert!(plate::beak_rows(&say.words, width) <= 4, "{width} wide: {}", say.words);
        }
    }

    #[test]
    fn a_tap_shows_all_letters_and_the_next_one_goes_on() {
        for (still, taps) in [(false, 2), (true, 1)] {
            let page = |words: &str| Say {
                moment: "start".into(),
                who: Figure::GUIDE,
                mood: Mood::Calm,
                words: words.repeat(9),
            };
            let speech = super::Speech { keys: Vec::new(), pages: vec![page("One. "), page("Two. ")], at: 0 };
            let mut talk = Talk { speech: Some(speech), ..Talk::default() };
            talk.step(&mut Output::default(), 1.0, still);
            for tap in 0..taps {
                assert_eq!((talk.page, talk.turns.tells()), (0, tap + 1 < taps));
                talk.input(&mut Shared::new(None), Input::Key(Key::Accept));
            }
            assert!(talk.page == 1 && talk.turns.tells());
        }
    }

    #[test]
    fn he_says_it_in_four_rows() {
        for screen in [PHONE, LYING, DESKTOP] {
            let zones = Zones::new(&screen);
            let says = planets().iter().flat_map(|planet| &planet.says).filter(|say| say.moment != "win");
            let rows = |say: &Say| plate::beak_rows(&say.words, figure::place(&zones, say)[2]);
            let long: Vec<_> = says.filter(|say| rows(say) > 4).collect();
            assert!(long.is_empty(), "{screen:?}: {long:?}");
        }
    }

    #[test]
    fn what_he_speaks_of_stands_free() {
        for screen in [PHONE, LYING, DESKTOP] {
            let zones = Zones::new(&screen);
            for planet in [31, 32, 34, 45] {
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
