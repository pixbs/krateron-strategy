//! The pause: the match stands still, or the map waits.

use std::collections::BTreeSet;

use kit::column;
use kit::key::{self as cap, Form, Key as Cap, State as Look, Touch};
use kit::plate::Told;
use kit::{Picture, motion, text};
use rules::{Level, campaign};

use super::Play;
use super::hud::Zones;
use super::line;
use super::stage::Room;
use crate::match_::{Match, find};
use crate::place::{Go, Main, Place, Row, Shared, places};
use crate::scenes::Scene;
use crate::story;
use crate::words::word;
use crate::{Control, Input, Key, Sound};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Settings,
    Guide,
    Again,
    Map,
    /// Goes on: with the match, or on the map.
    Play,
}

impl Item {
    /// As they stand and as Tab goes through them, the star last.
    const ALL: [Item; 5] = [Item::Settings, Item::Guide, Item::Again, Item::Map, Item::Play];
}

/// Milliseconds from one picture of the star to the next.
const PICTURE: f64 = 1000.0 / 12.0;

/// Between two words side by side, and where there is no room for it. Nearer than that a word breaks.
pub(crate) const AIR: i32 = 18;
pub(crate) const LEAST: i32 = 12;
/// From a word to the right edge, as from the pause sign.
const EDGE: i32 = 10;
/// The same in a match, lying.
const CLOSE: i32 = 4;
/// The same upright, to both sides, and half a hexagon.
const SIDE_FREE: i32 = 6;
const SIDE: i32 = 20;

/// From the edge of the air around the planet to the outer line of its bar.
const BAR: f64 = 9.;

/// Where all stands.
struct Laid {
    keys: Vec<(Item, column::Place)>,
    /// That of a plate with words.
    plate: column::Place,
    /// Every word stands in one row.
    whole: bool,
}

/// What the place does after an input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Paused {
    /// There is no pause, the input is for the match.
    Past,
    /// The match stands still.
    Held,
    /// It stands at its start, and whoever spoke begins anew.
    Again,
    /// Out of the match.
    Go(Go),
}

/// The keys of the pause. While it is open the match gets no input and no time.
#[derive(Default)]
pub(crate) struct Pause {
    open: bool,
    /// Opened on the map: there is no match to leave or to begin again.
    map: bool,
    /// The same in the store.
    store: bool,
    /// Milliseconds since it was opened.
    ms: f64,
    /// The finger that is down, its key, and whether it is still there.
    held: Option<(u32, Item, bool)>,
    over: Option<Item>,
    /// The keyboard has put it there, not the pointer.
    focus: bool,
    /// Milliseconds by which the star beats.
    clock: f64,
}

/// The level of the match that is played.
fn level(shared: &Shared) -> Option<&Level> {
    let id = shared.save.playing.as_ref()?.level();
    find(&shared.levels, id)
}

/// What wins this match, and in a row of its own how much of it the player has.
fn goal(game: &Match) -> String {
    line::wins(game).join("|")
}

impl Pause {
    pub fn open(&mut self) {
        *self = Pause { open: true, ..Pause::default() };
    }

    pub fn open_on_map(&mut self) {
        *self = Pause { open: true, map: true, ..Pause::default() };
    }

    pub fn open_in_store(&mut self) {
        *self = Pause { open: true, map: true, store: true, ..Pause::default() };
    }

    /// Open for long: nothing flaps any more.
    pub fn rests(map: bool) -> Self {
        Pause { open: true, map, ms: f64::INFINITY, ..Pause::default() }
    }

    /// What has a key, as Tab goes through them.
    fn items(&self) -> impl Iterator<Item = Item> + use<> {
        let map = self.map;
        Item::ALL.into_iter().filter(move |item| match item {
            Item::Map | Item::Again => !map,
            _ => true,
        })
    }

    fn key(&self, item: Item) -> Cap<'static> {
        let (sign, word) = match item {
            Item::Play if self.store => ("", word!("key.store")),
            Item::Play if self.map => ("", word!("key.map")),
            Item::Play => ("", word!("key.go-on")),
            Item::Map => ("map", word!("key.map")),
            Item::Again => ("again", word!("key.again")),
            Item::Guide => ("guide", word!("key.guide")),
            Item::Settings => ("settings", word!("key.settings")),
        };
        let (form, state) = match item {
            Item::Play => (Form::Star, Look::Next),
            _ => (Form::Beside, Look::Ready),
        };
        Cap { sign, word, form, state, ..Cap::default() }
    }

    fn wide(&self, item: Item) -> i32 {
        text::width(self.key(item).word, false)
    }

    /// Each key with its place, and the place of a plate with these words.
    fn laid(&self, zones: &Zones, told: &Told) -> Laid {
        let main = if self.map { Main::Outside(1) } else { Main::Match(1) };
        let words: Vec<_> =
            self.items().filter(|item| *item != Item::Play).map(|item| self.wide(item)).collect();
        let comb = |wide, apart| places(zones, main, Row::Comb(words.len() as i32, wide, apart), told);
        let row = comb(0, 0).row;
        let beside = (1..words.len()).filter(|i| row[i - 1][1] == row[*i][1]);
        let pair = beside.map(|i| (words[i - 1] + words[i] + 1) / 2).max().unwrap_or(0);
        // Upright a row has the whole width, but for half of its first and of its last word.
        let across = row.iter().filter(|[_, y, ..]| *y == row[0][1]).count();
        let ends = words.chunks_exact(across).flat_map(|row| [row[0], row[across - 1]]).max().unwrap_or(0);
        let ends = ends.max(2 * SIDE);
        let most =
            if zones.upright { (zones.width - 2 * SIDE_FREE - ends) / (across as i32 - 1) } else { i32::MAX };
        // Even, or half a step loses a pixel.
        // Lying, the keys of a match stand close to the edge: beside them is the planet with its bar.
        let is_close = !self.map && !zones.upright;
        let air = if is_close { LEAST } else { AIR };
        let apart = (pair + air + 1).min(most) / 2 * 2;
        let whole = apart >= pair + LEAST;
        let mut all = if whole { comb(0, apart) } else { comb(words.iter().copied().max().unwrap_or(0), 0) };
        if !zones.upright {
            let edge = if is_close { CLOSE } else { EDGE };
            let end = |([x, _, width, _], word): (&column::Place, &i32)| x + width / 2 + word / 2;
            let over = all.row.iter().zip(&words).map(end).max().unwrap_or(0) + edge - zones.width;
            all.row.iter_mut().for_each(|place| place[0] -= over.max(0));
            // The star stands below the middle of the keys.
            let ([left, ..], [right, _, wide, _]) = (all.row[0], all.row[across - 1]);
            all.main[0][0] = (left + right + wide - all.main[0][2]) / 2;
        }
        let keys = self.items().zip(all.row.into_iter().chain(all.main)).collect();
        Laid { keys, plate: all.plate, whole }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Where the planet stands. While it is open none of its words lies on the planet.
    pub fn room(&self, zones: &Zones) -> Room {
        let mut room = Room::of(zones);
        if self.open && zones.upright {
            let keys = self.laid(zones, &Told::default()).keys;
            let [_, y, _, high] = keys[0].1;
            room.frame.below = room.frame.below.max(f64::from(zones.height - y - high + cap::BELOW));
        }
        if let Some(left) = self.left(zones) {
            // The bar ends 63 degrees beside the middle, BAR outside the air.
            let frame = &mut room.frame;
            let radius = (frame.height as f64 - frame.above - frame.below) / 2.;
            let most = f64::from(left - 2 - zones.width / 2) / 63_f64.to_radians().sin() - BAR;
            let less = (radius - most).max(0.);
            (frame.above, frame.below) = (frame.above + less, frame.below + less);
        }
        room
    }

    /// Lying, the left end of its keys and words: so much is free for the map. None: it is upright, or closed.
    pub fn left(&self, zones: &Zones) -> Option<i32> {
        let keys = (self.open && !zones.upright).then(|| self.laid(zones, &Told::default()).keys)?;
        let left =
            |(item, [x, _, wide, _]): &(Item, column::Place)| x + wide / 2 - (self.wide(*item) / 2).max(SIDE);
        keys.iter().map(left).min()
    }

    /// The key at this place of the screen.
    fn under(&self, shared: &Shared, x: f32, y: f32) -> Option<Item> {
        let zones = Zones::new(&shared.screen);
        let (x, y) = zones.pixel(x, y);
        let keys = self.laid(&zones, &Told::default()).keys;
        let hit = |[left, top, width, height]: column::Place| {
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        };
        keys.into_iter().find(|(_, place)| hit(*place)).map(|(item, _)| item)
    }

    /// Gets every input first. Escape and the back gesture open it, in a rival's turn too.
    pub fn input(&mut self, shared: &mut Shared, input: Input) -> Paused {
        if !self.open {
            if input != Input::Key(Key::Back) {
                return Paused::Past;
            }
            self.open();
            return Paused::Held;
        }
        match input {
            Input::Press { id, x, y } if self.held.is_none() => {
                self.over = None;
                self.held = self.under(shared, x, y).map(|item| (id, item, true));
            }
            Input::Move { id, x, y } => {
                let under = self.under(shared, x, y);
                if let Some((finger, item, on)) = &mut self.held
                    && *finger == id
                {
                    *on = under == Some(*item);
                }
            }
            Input::Release { id, x, y } => {
                if let Some((_, item, _)) = self.held.take_if(|(finger, ..)| *finger == id)
                    && self.under(shared, x, y) == Some(item)
                {
                    return self.tap(shared, item);
                }
            }
            Input::Cancel { id } => {
                self.held.take_if(|(finger, ..)| *finger == id);
            }
            Input::Hover { x, y } => (self.over, self.focus) = (self.under(shared, x, y), false),
            Input::Key(Key::Back) => return self.tap(shared, Item::Play),
            Input::Key(Key::Next) => {
                let next = self.items().skip_while(|item| self.over.is_some_and(|over| over != *item)).nth(1);
                self.over = next.filter(|_| self.over.is_some()).or(self.items().next());
                self.focus = true;
            }
            Input::Key(Key::Accept) => {
                if let Some(item) = self.over {
                    return self.tap(shared, item);
                }
            }
            _ => {}
        }
        Paused::Held
    }

    fn tap(&mut self, shared: &mut Shared, item: Item) -> Paused {
        shared.output.sounds.push(Sound::Tap);
        match item {
            Item::Map => return Paused::Go(Go::Map),
            Item::Settings => return Paused::Go(Go::Settings),
            Item::Guide => return Paused::Go(Go::Guide(None)),
            Item::Play => {}
            Item::Again => {
                let level = level(shared).cloned();
                if let (Some(level), Some(game)) = (level, &mut shared.save.playing) {
                    game.again(&level);
                }
                shared.save.told = Some(BTreeSet::new());
                shared.output.save = Some(shared.save.to_string());
                *self = Pause::default();
                return Paused::Again;
            }
        }
        *self = Pause::default();
        Paused::Held
    }

    /// Goes on by some seconds. True while something moves.
    pub fn step(&mut self, seconds: f64, still: bool) -> bool {
        let ms = if still { f64::INFINITY } else { seconds * 1000.0 };
        self.ms += ms;
        let all = motion::FLAP + motion::FLAP_NEXT * (Item::ALL.len() - 1) as f64;
        let before = self.clock;
        self.clock += if still { 0.0 } else { seconds * 1000.0 };
        let beats = (before / PICTURE).floor() != (self.clock / PICTURE).floor();
        self.open && (self.ms < all || beats)
    }

    /// Seconds until its star is another one.
    pub fn next(&self, still: bool) -> Option<f64> {
        (self.open && !still).then_some((PICTURE - self.clock % PICTURE) / 1000.0)
    }

    /// The keys, and in a match the plate, over whatever stands there.
    pub fn draw(&self, picture: &mut Picture, shared: &Shared, zones: &Zones) {
        let words = shared.save.playing.as_ref().filter(|_| !self.map).map(goal).unwrap_or_default();
        let title = level(shared).map(story::name).unwrap_or_default();
        let Laid { keys, plate, whole } =
            self.laid(zones, &Told { name: &title, words: &words, ..Told::default() });
        if level(shared).is_some() && !self.map {
            Told { name: &title, words: &words, ..Told::default() }.draw(picture, plate);
        }
        for (i, (item, place)) in keys.into_iter().enumerate() {
            let touch = match () {
                () if self.held.is_some_and(|(_, held, on)| on && held == item) => Touch::Pressed,
                () if self.over != Some(item) => Touch::None,
                () if self.focus => Touch::Focus,
                () => Touch::Over,
            };
            let ms = self.ms - motion::FLAP_NEXT * i as f64;
            let room = if whole { cap::ALONE } else { 0 };
            Cap { touch, room, ms: self.clock, ..self.key(item) }.appear(picture, place, ms);
        }
    }

    /// What has the focus.
    pub fn said(&self) -> Vec<String> {
        vec![self.over.map_or(String::new(), |item| self.key(item).word.into())]
    }

    pub fn controls(&self, zones: &Zones) -> Vec<Control> {
        let keys = self.laid(zones, &Told::default()).keys;
        let place = |item| keys.iter().find(|(there, _)| *there == item).map(|(_, place)| *place);
        let control = |item| {
            let name = self.key(item).word.into();
            Some(Control { name, place: place(item)?, on: true })
        };
        self.items().filter_map(control).collect()
    }
}

fn in_match() -> Box<dyn Place> {
    let mut play = Play::scene(Match::start(&campaign().swap_remove(10)));
    play.pause = Pause::rests(false);
    Box::new(play)
}

pub(crate) const SCENES: &[Scene] = &[("pause", in_match)];

#[cfg(test)]
mod tests {
    use kit::text;

    use super::*;
    use crate::{Game, Screen};

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };

    fn paused(screen: Screen) -> Game {
        let mut game = Game::scene("pause").unwrap();
        game.input(Input::Screen(screen));
        game.frame(0.0);
        game
    }

    fn names(game: &Game) -> Vec<String> {
        game.controls().into_iter().map(|control| control.name).collect()
    }

    fn tap(game: &mut Game, name: &str) {
        let control = game.controls().into_iter().find(|control| control.name.starts_with(name)).unwrap();
        let [x, y, width, height] = control.place;
        let scale = game.scale() as i32;
        let (x, y) = (((x + width / 2) * scale) as f32, ((y + height / 2) * scale) as f32);
        game.input(Input::Press { id: 1, x, y });
        game.input(Input::Release { id: 1, x, y });
    }

    #[test]
    fn a_finger_finds_each_key() {
        let screen = |width, height, density| Screen { width, height, density, covered: [0.0; 4] };
        for screen in [PHONE, screen(1440, 900, 1.0), screen(640, 1136, 2.0), screen(400, 300, 1.0)] {
            let mut game = paused(screen);
            assert_eq!(names(&game), ["Settings", "Guide", "Again", "Map", "Play"]);
            tap(&mut game, "Play");
            game.frame(0.2);
            tap(&mut game, "Pause");
            assert_eq!(names(&game)[0], "Settings");
        }
    }

    #[test]
    fn all_words_have_air_around_them() {
        crate::words::in_each(|| {
            for (width, height, density) in [
                (780, 1688, 2.0),
                (1080, 2340, 3.0),
                (585, 745, 1.0),
                (1640, 2360, 2.0),
                (1440, 900, 1.0),
                (1688, 780, 2.0),
                (2532, 1170, 3.0),
                (1440, 420, 1.0),
            ] {
                let zones = Zones::new(&Screen { width, height, density, covered: [0.0; 4] });
                for map in [false, true] {
                    let Laid { mut keys, whole, .. } = Pause::rests(map).laid(&zones, &Told::default());
                    let name =
                        format!("{} on {width} x {height}, map {map}: {keys:?}", crate::words::spoken());
                    // Only the made-up language is so wide that its words break.
                    assert!(whole || crate::words::spoken() == "long", "{name}");
                    keys.pop();
                    let pause = Pause::rests(map);
                    let ends: Vec<_> = keys
                        .iter()
                        .filter(|_| whole)
                        .map(|(item, [x, y, wide, _])| {
                            let (middle, word) = (x + wide / 2, pause.wide(*item));
                            (*y, middle - (word + 1) / 2, middle + word / 2)
                        })
                        .collect();
                    let edge = match () {
                        () if zones.upright => SIDE_FREE - 1,
                        () if map => EDGE,
                        () => CLOSE,
                    };
                    assert!(
                        ends.iter().all(|(_, from, to)| *from >= edge && to + edge <= zones.width),
                        "{name}"
                    );
                    let apart =
                        |two: &[(i32, i32, i32)]| two[0].0 != two[1].0 || two[1].1 - two[0].2 >= LEAST;
                    assert!(ends.windows(2).all(apart), "{name}");
                }
            }
        });
    }

    #[test]
    fn the_guide_leads_back_to_the_match_as_it_was() {
        let mut game = paused(PHONE);
        // So that the star does not beat.
        game.input(Input::Still(true));
        let turn = |game: &mut Game| {
            game.input(Input::Press { id: 1, x: 390.0, y: 800.0 });
            game.input(Input::Move { id: 1, x: 200.0, y: 760.0 });
            game.input(Input::Release { id: 1, x: 200.0, y: 760.0 });
        };
        tap(&mut game, "Play");
        game.frame(0.2);
        turn(&mut game);
        game.frame(1.0);
        tap(&mut game, "Pause");
        game.frame(1.0);
        let (picture, controls) = (game.picture().clone(), names(&game));
        tap(&mut game, "Guide");
        game.frame(0.1);
        game.frame(1.0);
        assert_eq!(names(&game), ["Page before", "Next page", "Back"]);
        assert!(game.said().starts_with("Guide\n"));
        assert!(game.picture().tones != picture.tones);
        tap(&mut game, "Back");
        game.frame(1.0);
        game.frame(1.0);
        assert_eq!(names(&game), controls);
        assert!(game.picture().tones == picture.tones);
    }

    #[test]
    fn the_goal_is_told_in_real_numbers() {
        let levels = campaign();
        let row = |level: usize| goal(&Match::start(&levels[level]));
        assert_eq!(row(10), "Hold 18 of 30 tiles for 3 turns.|You hold 9.");
        assert_eq!(row(0), "Hold 6 of 6 tiles.|You hold 2.");
        assert!(row(5).starts_with("Make 5 ore a turn.|You make "), "{}", row(5));
    }

    #[test]
    fn all_fits_and_every_word_is_whole() {
        crate::words::in_each(|| {
            let levels = campaign();
            let largest = rules::Free { size: 6, rivals: 3, sharp: 1, planet: 1 }.level();
            let goals = levels.iter().chain([&largest]).map(|level| goal(&Match::start(level)));
            let words = goals.max_by_key(|goal| text::width(goal, false)).unwrap();
            for (width, height, density) in [
                (780, 1688, 3.0),
                (640, 1136, 2.0),
                (1440, 900, 1.0),
                (1334, 750, 2.0),
                (2532, 1170, 3.0),
                (400, 300, 1.0),
                (1440, 420, 1.0),
            ] {
                let screen = Screen { width, height, density, covered: [0.0, 0.0, 21.0, 0.0] };
                let zones = Zones::new(&screen);
                for map in [false, true] {
                    let pause = Pause { open: true, map, ..Pause::default() };
                    let Laid { keys, plate, whole } = pause
                        .laid(&zones, &Told { name: "The outer wall", words: &words, ..Told::default() });
                    assert_eq!(keys.len(), pause.items().count());
                    // The map has no plate.
                    let mut places = if map { vec![] } else { vec![plate] };
                    for (item, place) in keys {
                        let word = pause.key(item).word;
                        let room = if whole { cap::ALONE } else { place[2] };
                        let rows = text::split(word, room, false);
                        let fits = |row: &&str| text::width(row, false) <= room;
                        assert!(rows.len() <= 2 && rows.iter().all(fits), "{word} on {width} x {height}");
                        places.push(place);
                    }
                    for (i, &[x, y, wide, high]) in places.iter().enumerate() {
                        assert!(
                            x >= 0 && y >= 0 && x + wide <= zones.width && y + high <= zones.height,
                            "{places:?} on {width} x {height}"
                        );
                        let apart = |&[left, top, w, h]: &column::Place| {
                            x + wide < left || left + w < x || y + high < top || top + h < y
                        };
                        assert!(places[..i].iter().all(apart), "{places:?} on {width} x {height}");
                    }
                }
            }
        });
    }

    #[test]
    fn again_asks_nothing_and_undo_brings_the_match_back() {
        let mut shared = Shared::new(None);
        let mut pause = Pause::default();
        shared.save.playing = Some(Match::start(&shared.levels[10]));
        let game = shared.save.playing.as_mut().unwrap();
        let first = rules::legal(game.state())[0];
        game.send(first).unwrap();
        let left = game.state().clone();
        assert_eq!(pause.input(&mut shared, Input::Key(Key::Back)), Paused::Held);
        assert_eq!(pause.tap(&mut shared, Item::Again), Paused::Again);
        let game = shared.save.playing.as_mut().unwrap();
        assert_eq!(game.state(), &shared.levels[10].first);
        assert!(game.undo());
        assert_eq!(game.state(), &left);
    }

    #[test]
    fn the_keys_flap_open_and_the_match_goes_on() {
        let mut shared = Shared::new(None);
        let mut pause = Pause::default();
        assert_eq!(pause.input(&mut shared, Input::Key(Key::End)), Paused::Past);
        pause.open();
        assert!(pause.step(0.1, false) && !pause.step(0.3, true));
        assert_eq!(pause.input(&mut shared, Input::Key(Key::End)), Paused::Held);
        pause.input(&mut shared, Input::Key(Key::Back));
        assert!(!pause.is_open());
    }
}
