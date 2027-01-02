//! Who speaks in a match. While somebody does, no sign hops and only he can be pressed.

use std::sync::Arc;

use kit::Picture;
use planet::View;
use planet::build::world::Race;
use rules::{
    Command, Cover, Figure, Goal, Level, MIDWAY, Midway, Mood, Rank, Say, Side, Store, Then, Tile, TileId,
    Unit, When, neighbours, planets,
};

use super::figure::{self, Turns};
use super::hand::Hand;
use super::hud::{self, Chosen, Zones};
use super::sheet::{self, Sheet};
use super::stage::Stage;
use super::{Begin, Play};
use crate::free::scenery;
use crate::match_::{Match, PLAYER, Terms, find};
use crate::place::{Frame, News, Place, Shared};
use crate::scenes::Scene;
use crate::sound::Sound;
use crate::story::{self, Page};
use crate::words::word;
use crate::{Control, Input, Key, Output, map, settings};

/// Half as wide as a base: so far from him and his sheet it stands free.
const ASIDE: i32 = 26;

/// What is said at one moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Speech {
    /// The words for it in `Save::heard`.
    pub keys: Vec<String>,
    /// One sheet after the other.
    pub pages: Vec<Page>,
    /// Where they look with each of them, if it speaks of something on the planet.
    pub at: Vec<Option<TileId>>,
}

#[derive(Default)]
pub(crate) struct Talk {
    speech: Option<Speech>,
    page: usize,
    /// Where the planet stood before he came.
    from: Option<View>,
    /// The planet has not turned yet for this page.
    turns_to: bool,
    /// Who comes.
    turns: Turns,
    /// The finger that came down while he stood there, and whether it came down on Skip.
    held: Option<(u32, bool)>,
    /// All that are down, whoever they are for.
    fingers: Vec<u32>,
    /// Where a finger came down while he was there.
    down: Option<(u32, f32, f32)>,
    /// He came in the middle of a turn.
    pub cuts_in: bool,
    /// What he said last ended with a tap on its star, and not with Skip.
    pub ended: bool,
}

impl Talk {
    pub fn speaks(&self) -> bool {
        self.speech.is_some()
    }

    /// What he speaks of now.
    pub fn is_about(&self, tile: TileId) -> bool {
        self.speech.as_ref().is_some_and(|speech| speech.at[self.page] == Some(tile))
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

    pub fn begin(&mut self, speech: Speech, stage: &mut Stage, zones: &Zones) {
        (self.speech, self.page, self.held, self.turns) = (Some(speech), 0, None, Turns::default());
        self.from.get_or_insert(stage.heads());
        self.turns_to = true;
        self.ended = false;
        self.look(stage, zones);
    }

    /// The planet turns away before he comes: afterwards it goes back to here.
    pub fn leaves(&mut self, from: View) {
        self.from.get_or_insert(from);
    }

    /// The planet turns if what he speaks of now would lie under him or out of sight.
    pub fn look(&mut self, stage: &mut Stage, zones: &Zones) {
        if !std::mem::take(&mut self.turns_to) {
            return;
        }
        let Some(speech) = &self.speech else { return };
        let Some(at) = speech.at[self.page] else { return };
        let [left, top, right, low] = free(&speech.pages[..=self.page], zones);
        let lies = |[x, y]: [i32; 2]| (left..right).contains(&x) && (top..low).contains(&y);
        if stage.at(at, 0.0).is_some_and(lies) {
            stage.turn_to(at);
        } else {
            stage.bring(at, [left, top, right, low]);
        }
    }

    /// The match began anew: nothing of what he spoke of is there.
    pub fn stop(&mut self) {
        (self.speech, self.from) = (None, None);
    }

    /// It is said once more from its first page, in another language. The planet still goes back to where it was.
    pub fn again(&mut self) {
        self.speech = None;
    }

    /// All is said, or a tap has sent him away: the planet goes back to where it was.
    pub fn free(&mut self, stage: &mut Stage) {
        if let Some(from) = self.from.take() {
            stage.fly(from);
        }
    }

    /// Goes on by some seconds. True if it has to be drawn anew.
    pub fn step(&mut self, output: &mut Output, seconds: f64, still: bool) -> bool {
        let Some(speech) = &self.speech else { return false };
        self.turns.step(output, seconds, still, &speech.pages[self.page])
    }

    pub fn draw(&mut self, picture: &mut Picture, zones: &Zones, still: bool) {
        if let Some(speech) = &self.speech {
            self.turns.draw(picture, zones, (&speech.pages, self.page), still);
        }
    }

    /// He has the whole screen. Gives what he said once its last word was tapped away, or all of it was skipped.
    pub fn input(&mut self, shared: &mut Shared, zones: &Zones, input: Input) -> Option<Speech> {
        let skips = match input {
            Input::Press { id, x, y } => {
                let skips = self.skips() && sheet::is_skip(zones, zones.pixel(x, y));
                self.held = self.turns.stands().then_some((id, skips));
                return None;
            }
            Input::Release { id, .. } => self.held.take_if(|(held, _)| *held == id)?.1,
            Input::Key(Key::Accept | Key::End) if self.turns.stands() => false,
            Input::Cancel { .. } => {
                self.held = None;
                return None;
            }
            _ => return None,
        };
        shared.output.sounds.push(Sound::Tap);
        if skips {
            return self.speech.take();
        }
        if self.turns.tells() {
            self.turns.tell();
            return None;
        }
        let pages = &self.speech.as_ref()?.pages;
        if let Some(next) = pages.get(self.page + 1) {
            self.turns.go_on(&pages[self.page], next);
            self.page += 1;
            self.turns_to = true;
            return None;
        }
        self.ended = true;
        self.speech.take()
    }

    /// Not with the last message: a tap does the same there, but where the star leads away.
    fn skips(&self) -> bool {
        let is_more =
            |speech: &Speech| self.page + 1 < speech.pages.len() || speech.pages[self.page].is_news();
        self.speech.as_ref().is_some_and(is_more)
    }

    /// Whether a finger lifts where it came down.
    pub fn lifts(&self, input: Input) -> bool {
        let Input::Release { id, x, y } = input else { return false };
        self.down.is_some_and(|(down, left, top)| down == id && (x - left).hypot(y - top) < 24.0)
    }

    /// Where the finger came down that drags the planet beside him now, while he says how that is done.
    pub fn is_shown(&self, zones: &Zones, input: Input) -> Option<Input> {
        let (Input::Move { id, x, y }, Some((down, left, top))) = (input, self.down) else { return None };
        let speech = self.speech.as_ref().filter(|speech| self.page + 1 == speech.pages.len())?;
        let tells = self.page > 0 && speech.tells_how();
        let is_far = down == id && (x - left).hypot(y - top) >= 24.0;
        let beside = self.is_beside(zones, Input::Release { id, x: left, y: top });
        (tells && is_far && beside).then_some(Input::Press { id, x: left, y: top })
    }

    /// The planet stays where the player turns it.
    pub fn stay(&mut self) {
        self.from = None;
    }

    /// He goes before all is said.
    pub fn leave(&mut self) -> Option<Speech> {
        self.speech.take()
    }

    /// Whether a finger lifts where one sees the planet: above the sheet and beside him.
    pub fn is_beside(&self, zones: &Zones, input: Input) -> bool {
        let (Input::Release { x, y, .. }, Some(speech)) = (input, &self.speech) else { return false };
        let (x, y) = zones.pixel(x, y);
        let [from, to] = figure::free(zones, figure::is_right(&speech.pages[..=self.page]));
        (from..to).contains(&x) && y < Sheet::new(zones, &speech.pages[self.page].words).top
    }

    /// Seconds until the next step is wanted.
    pub fn next(&self, shared: &Shared) -> Option<f64> {
        if self.speaks() { self.turns.next(shared.still) } else { None }
    }

    fn says(&self) -> Option<&Page> {
        self.speech.as_ref().map(|speech| &speech.pages[self.page])
    }

    pub fn controls(&self, zones: &Zones) -> Vec<Control> {
        self.speech.as_ref().map_or(Vec::new(), |speech| {
            let mut controls = sheet::controls(zones, &speech.pages[self.page..]);
            controls.push(hud::control_pause(zones));
            controls
        })
    }

    /// `Game::said`, behind what the match says.
    pub fn said(&self) -> Option<String> {
        self.says().map(|say| word!("said.speaks", who = figure::name(say.who), words = say.words.as_str()))
    }
}

/// What the one who says the last of these leaves free: left, top, right and lower edge for the middle of a tile.
fn free(says: &[Page], zones: &Zones) -> [i32; 4] {
    let low = says.last().map_or(zones.height, |say| Sheet::new(zones, &say.words).top);
    let [left, right] = figure::free(zones, figure::is_right(says));
    [left + ASIDE, zones.top + 3 * ASIDE, right - ASIDE, low - ASIDE]
}

/// Where a tile and what stands around it lie free above a plate. In a low window as much space below it would be at
/// the upper rim.
pub(super) fn above(zones: &Zones, plate: i32) -> [i32; 4] {
    let below = if zones.low() { ASIDE } else { 3 * ASIDE };
    [ASIDE, zones.top + 3 * ASIDE, zones.width - ASIDE, plate - below]
}

/// A planet of the map after its first turn, in which blue does this.
fn told(planet: u32, change: fn(&mut Level), blue: Option<Command>) -> Box<dyn Place> {
    Box::new(Play::new(after(planet, change, blue), Hand::default()))
}

fn after(planet: u32, change: fn(&mut Level), blue: Option<Command>) -> Begin {
    let mut level = find(&[], planet).expect("a planet of the map").clone();
    change(&mut level);
    let mut game = Match::start(&level);
    for command in [Some(Command::End), blue].into_iter().flatten() {
        game.send(command).expect("a scene does what its level allows");
    }
    while game.rival().is_some() {}
    Begin::Told(Box::new(game))
}

/// The same on a planet that is no longer the one of the map, in what it says too.
fn other(planet: u32, change: fn(&mut Level), says: &[(Figure, Mood, &str)]) -> Box<dyn Place> {
    let mut level = find(&[], planet).expect("a planet of the map").clone();
    change(&mut level);
    let begin = after(planet, change, None);
    let play = if says.is_empty() { Play::new(begin, Hand::default()) } else { tells(begin, says) };
    settings::once(Box::new(play), move |shared| shared.levels.push(level))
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
fn tale(says: &[(Figure, Mood, &str)]) -> Play {
    tells(Begin::Level { level: planets()[0].id, hard: false }, says)
}

fn tells(begin: Begin, says: &[(Figure, Mood, &str)]) -> Play {
    let say = |&(who, mood, words): &_| Page {
        moment: "start".into(),
        who,
        mood,
        about: None,
        words: str::to_owned(words),
    };
    Play::new(Begin::Tale(Box::new(begin), says.iter().map(say).collect()), Hand::default())
}

/// A talk from this message on.
struct Answered(Play, usize);

impl Place for Answered {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        self.0.input(shared, input);
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let spoke = self.0.talk.speaks();
        let frame = self.0.frame(shared, seconds, picture);
        if spoke || !self.0.talk.speaks() {
            return frame;
        }
        (self.0.talk.page, self.0.talk.turns, self.0.changed) = (self.1, Turns::default(), true);
        self.0.frame(shared, 0.0, picture)
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        self.0.controls(shared)
    }
}

/// Somebody whose story is not written yet says words of another.
fn new(who: Figure) -> Box<dyn Place> {
    Box::new(tale(&[(who, Mood::Calm, story::line("planet.47.win.1.hood"))]))
}

fn two() -> [(Figure, Mood, &'static str); 3] {
    [
        (Figure::Hood, Mood::Calm, story::line("planet.47.start.1.hood")),
        (Figure::Ring, Mood::Calm, story::line("planet.47.start.2.ring")),
        (Figure::Hood, Mood::Thinking, story::line("planet.47.start.3.hood")),
    ]
}

pub(crate) const SCENES: &[Scene] = &[
    ("talk", || Box::new(Play::start(31, false))),
    ("progress", || {
        settings::once(Box::new(Play::start(31, false)), |shared| {
            shared.save = map::shown(9, 0).save;
            shared.news = Some(News::First);
        })
    }),
    ("talk-two", || Box::new(tale(&two()))),
    ("talk-answer", || Box::new(Answered(tale(&two()), 1))),
    ("talk-other", || {
        let words = story::line("planet.31.start.1.ring");
        let says = [Figure::Ring, Figure::Other].map(|who| (who, Mood::Calm, words));
        Box::new(Answered(tale(&says), 1))
    }),
    ("talk-bought", || {
        let level = find(&[], 52).expect("a planet of the map");
        let scenery = scenery(level).with(Race::Keep.into());
        let game = Match::with(level, Terms { scenery, ..Terms::default() });
        Box::new(Answered(Play::new(Begin::Told(Box::new(game)), Hand::default()), 3))
    }),
    ("talk-name", || {
        Box::new(tale(&[(Figure::Commander, Mood::Worried, story::line("galaxy.granite.begin.3.commander"))]))
    }),
    ("talk-siren", || new(Figure::Siren)),
    ("talk-knight", || new(Figure::Knight)),
    ("talk-pilot", || new(Figure::Pilot)),
    ("talk-lamp", || new(Figure::Lamp)),
    ("talk-bellows", || new(Figure::Bellows)),
    ("talk-needle", || new(Figure::Needle)),
    ("talk-long", || {
        let says = planets().iter().flat_map(|level| story::all(level, Race::Basalt));
        let long = says.max_by_key(|say| say.words.len()).expect("they speak");
        Box::new(tale(&[(long.who, long.mood, &long.words)]))
    }),
    ("talk-dark", || {
        let hungry = |level: &mut Level| {
            level.first.stores.values_mut().for_each(|store| store.energy = 0);
            let bare = |tile: &&mut Tile| tile.side == Some(PLAYER) && tile.cover == Cover::Empty;
            for tile in level.first.tiles.iter_mut().filter(bare) {
                tile.unit =
                    Some(Unit { side: Side::Red, rank: Rank::Two, born: 0, acted: false, ember: false });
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
                Some(Unit { side: Side::Blue, rank: Rank::Two, born: 0, acted: false, ember: false });
        };
        told(33, attack, Some(Command::Move { from, to }))
    }),
    ("talk-founds", || {
        let [from, to] = astray(find(&[], 47).expect("a planet of the map"));
        let alone = |level: &mut Level| {
            let [from, _] = astray(level);
            level.first.tiles[from].side = Some(Side::Blue);
            level.first.tiles[from].unit =
                Some(Unit { side: Side::Blue, rank: Rank::One, born: 0, acted: false, ember: false });
        };
        told(47, alone, Some(Command::Move { from, to }))
    }),
    ("midway", || {
        let joins = |level: &mut Level| {
            let state = &level.first;
            let free = |at: &TileId| state.tiles[*at].land && state.tiles[*at].side.is_none();
            let near =
                |at: &TileId| neighbours(state.n, *at).iter().any(|at| state.tiles[*at].side == Some(PLAYER));
            let at = (0..state.tiles.len()).find(|at| free(at) && near(at)).expect("free land beside his");
            let then = vec![Then::Units(PLAYER, Rank::One, vec![at])];
            level.first.midway = Arc::new(vec![Midway { when: When::Round(2), or: None, then }]);
            level.says.push(Say {
                moment: MIDWAY[0].into(),
                who: Figure::GUIDE,
                mood: Mood::Glad,
                about: None,
            });
        };
        let words = story::line("planet.32.win.2.ring");
        other(31, joins, &[(Figure::GUIDE, Mood::Glad, words)])
    }),
    // Two units of a wave come with the next round, and nobody speaks.
    ("hold-out", || {
        let asks = |level: &mut Level| {
            (level.first.goal, level.hard) = (Goal::Hold(8), None);
            let free: Vec<TileId> = (0..level.first.tiles.len())
                .filter(|at| level.first.tiles[*at].land && level.first.tiles[*at].side.is_none())
                .collect();
            let unit = |rank, at: usize| Then::Units(Side::Blue, rank, vec![free[at]]);
            let then = vec![unit(Rank::One, 0), unit(Rank::Two, free.len() / 2)];
            level.first.midway = Arc::new(vec![Midway { when: When::Wave(3), or: None, then }]);
        };
        other(34, asks, &[])
    }),
    // One of the day shift sleeps near the base, and a tap asks who it is.
    ("asleep", || {
        let mut level = find(&[], 54).expect("a planet of the map").clone();
        let (when, or) = (When::Land(40), Some(When::Round(12)));
        let then = vec![Then::Units(Side::Blue, Rank::Two, vec![66])];
        level.first.midway = Arc::new(vec![Midway { when, or, then }]);
        let hand = Hand { chosen: Some(Chosen::Tile(66)), ..Hand::default() };
        Box::new(Play::holding(Match::start(&level), hand))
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
    use super::*;
    use crate::Screen;
    use crate::play::hud::Press;

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };
    const LYING: Screen = Screen { width: 1688, height: 780, density: 2.0, covered: [0.0, 47.0, 21.0, 47.0] };
    const DESKTOP: Screen = Screen { width: 1440, height: 900, density: 1.0, covered: [0.0; 4] };

    #[test]
    fn a_tap_shows_all_letters_and_the_next_one_goes_on() {
        for (still, taps) in [(false, 2), (true, 1)] {
            let page = |words: &str| Page {
                moment: "start".into(),
                who: Figure::GUIDE,
                mood: Mood::Calm,
                about: None,
                words: words.repeat(9),
            };
            let speech = super::Speech {
                keys: Vec::new(),
                pages: vec![page("One. "), page("Two. ")],
                at: vec![None; 2],
            };
            let mut talk = Talk { speech: Some(speech), ..Talk::default() };
            talk.step(&mut Output::default(), 1.0, still);
            for tap in 0..taps {
                assert_eq!((talk.page, talk.turns.tells()), (0, tap + 1 < taps));
                talk.input(&mut Shared::new(None), &Zones::new(&PHONE), Input::Key(Key::Accept));
            }
            assert!(talk.page == 1 && talk.turns.tells());
        }
    }

    #[test]
    fn skip_ends_all_but_there_is_none_with_the_last_message() {
        let say = |words: &str| Page {
            moment: "start".into(),
            who: Figure::GUIDE,
            mood: Mood::Calm,
            about: None,
            words: words.into(),
        };
        let mut shared = Shared { screen: PHONE, still: true, ..Shared::new(None) };
        let zones = Zones::new(&PHONE);
        for (page, gone) in [(0, true), (1, false)] {
            let speech =
                super::Speech { keys: Vec::new(), pages: vec![say("One."), say("Two.")], at: vec![None; 2] };
            let mut talk = Talk { speech: Some(speech.clone()), page, ..Talk::default() };
            let names: Vec<_> = talk.controls(&zones).into_iter().map(|control| control.name).collect();
            assert_eq!(names.contains(&"Skip".into()), gone);
            talk.step(&mut Output::default(), 1.0, true);
            // The sign of the first page, also on the last one: there a tap goes on, as everywhere.
            let [_, skip] = &sheet::controls(&zones, &speech.pages)[..] else { panic!("no Skip") };
            let (x, y) = skip.finger(&PHONE);
            assert!(talk.input(&mut shared, &zones, Input::Press { id: 1, x, y }).is_none());
            let said = talk.input(&mut shared, &zones, Input::Release { id: 1, x, y });
            assert!(said == Some(speech) && !talk.speaks());
        }
    }

    #[test]
    fn what_he_speaks_of_stands_free() {
        for screen in [PHONE, LYING, DESKTOP] {
            let zones = Zones::new(&screen);
            for planet in [31, 32, 33, 47, 45] {
                let mut shared = Shared { screen, still: true, ..Shared::new(None) };
                let mut play = Play::start(planet, false);
                play.frame(&mut shared, 0.0, &mut screen.picture());
                let speech = play.talk.speech.clone().expect("he begins");
                for (page, at) in speech.at.iter().enumerate() {
                    play.frame(&mut shared, 0.1, &mut screen.picture());
                    if let Some(at) = at {
                        let [x, y] = play.stage.as_ref().unwrap().at(*at, 0.0).expect("it is in sight");
                        let [left, top, right, low] = free(&speech.pages[..=page], &zones);
                        let lies = (left - 1..=right).contains(&x) && (top - 1..=low).contains(&y);
                        let free = [left, top, right, low];
                        assert!(lies, "planet {planet}, {page}, {screen:?}: {x}, {y} in {free:?}");
                    }
                    play.input(&mut shared, Input::Key(Key::Accept));
                }
                play.frame(&mut shared, 0.1, &mut screen.picture());
                play.frame(&mut shared, 0.1, &mut screen.picture());
                let game = shared.save.playing.as_ref().unwrap();
                let place = play.lessons.place(&zones, play.view(game).low(&zones));
                if let (Some([_, top, ..]), [Some(Press::Go(at)), _]) = (place, play.lessons.leads()) {
                    let [_, y] = play.stage.as_ref().unwrap().at(at, 0.0).expect("it is in sight");
                    assert!(!zones.upright || y < top, "planet {planet}, {screen:?}: under the lesson");
                }
            }
        }
    }
}
