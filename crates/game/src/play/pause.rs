//! Pause and the three settings.

use kit::column;
use kit::key::{Form, Key as Cap, State as Look, Touch};
use kit::{Picture, motion, plate};
use rules::{Goal, Level, campaign};

use super::Play;
use super::hand::Hand;
use super::hud::Zones;
use crate::match_::{Match, PLAYER, find};
use crate::place::{Frame, Go, Main, Place, Row, Shared, places};
use crate::save::Settings;
use crate::scenes::Scene;
use crate::{Control, Input, Key, Sound};

/// Between two rows of keys, upright.
const APART: i32 = 6;
/// Between two keys of the column, lying.
const NEAR: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Map,
    Again,
    Guide,
    Sound,
    Motion,
    Rival,
    /// Goes on: with the match, or on the map.
    Play,
}

impl Item {
    /// As Tab goes through them.
    const ALL: [Item; 7] =
        [Item::Map, Item::Again, Item::Guide, Item::Sound, Item::Motion, Item::Rival, Item::Play];
    const LEAVES: [Item; 3] = [Item::Map, Item::Again, Item::Guide];
    const SETTINGS: [Item; 3] = [Item::Sound, Item::Motion, Item::Rival];
}

/// What the place does after an input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Paused {
    /// There is no pause, the input is for the match.
    Past,
    /// The match stands still.
    Held,
    /// Out of the match.
    Go(Go),
}

/// The keys of the pause. While it is open the match gets no input and no time.
#[derive(Default)]
pub(crate) struct Pause {
    open: bool,
    /// Opened on the map: there is no match to leave or to begin again.
    map: bool,
    /// Milliseconds since it was opened.
    ms: f64,
    /// The finger that is down, its key, and whether it is still there.
    held: Option<(u32, Item, bool)>,
    over: Option<Item>,
    /// The keyboard has put it there, not the pointer.
    focus: bool,
    /// The setting that was changed, and for how many milliseconds.
    changed: Option<(Item, f64)>,
}

/// The level of the match that is played.
fn level(shared: &Shared) -> Option<&Level> {
    let id = shared.save.playing.as_ref()?.level();
    find(&shared.levels, id)
}

/// What wins this match, and in a row of its own how much of it the player has.
fn goal(game: &Match) -> String {
    let state = game.state();
    let comes = || Hand::default().view(game).comes();
    match state.goal {
        Goal::Land { percent, turns } => {
            let land = state.tiles.iter().filter(|tile| tile.land).count();
            let own = state.tiles.iter().filter(|tile| tile.side == Some(PLAYER)).count();
            let wanted = (percent as usize * land).div_ceil(100);
            let long = if turns > 1 { format!(" for {turns} turns") } else { String::new() };
            format!("Hold {wanted} of {land} tiles{long}.|You hold {own}.")
        }
        Goal::Ore(wanted) => format!("Make {wanted} ore a turn.|You make {}.", comes().ore),
        Goal::Energy(wanted) => format!("Make {wanted} energy a turn.|You make {}.", comes().energy),
    }
}

impl Pause {
    pub fn open(&mut self) {
        *self = Pause { open: true, ..Pause::default() };
    }

    pub fn open_on_map(&mut self) {
        *self = Pause { open: true, map: true, ..Pause::default() };
    }

    /// Open for long: nothing flaps any more.
    pub fn rests(map: bool) -> Self {
        Pause { open: true, map, ms: f64::INFINITY, ..Pause::default() }
    }

    /// What has a key, as Tab goes through them.
    fn items(&self) -> impl Iterator<Item = Item> + use<> {
        let map = self.map;
        Item::ALL.into_iter().filter(move |item| !map || !matches!(item, Item::Map | Item::Again))
    }

    fn key(&self, item: Item, shared: &Shared, zones: &Zones) -> Cap<'static> {
        let settings = &shared.save.settings;
        let (sign, word) = match item {
            Item::Play if !self.map => ("play", "Play"),
            Item::Map | Item::Play => ("map", "Map"),
            Item::Again => ("again", "Again"),
            Item::Guide => ("guide", "Guide"),
            Item::Sound if settings.sound => ("sound", "Sound on"),
            Item::Sound => ("sound-off", "Sound off"),
            Item::Motion if shared.motion() => ("motion", "Motion on"),
            Item::Motion => ("motion-off", "Motion off"),
            Item::Rival => match settings.rival {
                ..=1 => ("fast-1", "Rival 1"),
                2 => ("fast-2", "Rival 2"),
                3.. => ("fast-3", "Rival 3"),
            },
        };
        let above = match item {
            Item::Map | Item::Again => true,
            Item::Guide => !self.map,
            Item::Rival => zones.upright || !self.map,
            Item::Sound | Item::Motion => zones.upright,
            Item::Play => false,
        };
        let form = if above { Form::Above } else { Form::Beside };
        let state = if item == Item::Play { Look::Next } else { Look::Ready };
        Cap { sign, word, form, state, touch: Touch::None }
    }

    /// Each key with its place, and the place of a plate with these words.
    fn laid(&self, zones: &Zones, words: &str) -> (Vec<(Item, column::Place)>, column::Place) {
        let (main, items) = if self.map {
            (Main::Outside(2), &[Item::Guide, Item::Play][..])
        } else {
            (Main::Match(1), &[Item::Play][..])
        };
        let items = items.iter().copied();
        if zones.upright {
            let places = places(zones, main, Row::Buys(3), words);
            let mut keys: Vec<_> = items.zip(places.main).collect();
            let up = if self.map { 0 } else { places.row[0][3] + APART };
            let raised = |[x, y, width, height]: column::Place| [x, y - up, width, height];
            keys.extend(Item::SETTINGS.into_iter().zip(places.row.iter().copied().map(raised)));
            if !self.map {
                keys.extend(Item::LEAVES.into_iter().zip(places.row));
            }
            return (keys, raised(places.plate));
        }

        let mut keys: Vec<_> = items.zip(places(zones, main, Row::None, "").main).collect();
        // What a finger needs.
        let least = (44.0 / zones.points).ceil() as i32;
        let [left, mut y, width, _] = keys[0].1;
        let (right, high) = (left + width, 32.max(least));
        let x = right - width.max(2 * least + NEAR);
        let wide = right - x;
        let half = (wide - NEAR) / 2;
        y -= APART - NEAR;
        // From below. Short words stand two in a row.
        let rows: &[&[Item]] = if self.map {
            &[&[Item::Rival], &[Item::Motion], &[Item::Sound]]
        } else {
            &[&[Item::Map, Item::Again], &[Item::Guide, Item::Rival], &[Item::Motion], &[Item::Sound]]
        };
        for row in rows {
            y -= NEAR + high;
            match row {
                [one] => keys.push((*one, [x, y, wide, high])),
                [one, other] => {
                    keys.extend([(*one, [x, y, half, high]), (*other, [right - half, y, half, high])]);
                }
                _ => {}
            }
        }
        let floor = y - APART;
        // Where nothing fits above the keys it stands beside them.
        let above = (wide..zones.width / 2).step_by(8).find(|wide| 34 + plate::height(words, *wide) <= floor);
        let (right, wide) = above.map_or((x - APART, 160), |wide| (right, wide));
        (keys, [right - wide, 34, wide, plate::height(words, wide)])
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// The key at this place of the screen.
    fn under(&self, shared: &Shared, x: f32, y: f32) -> Option<Item> {
        let zones = Zones::new(&shared.screen);
        let (x, y) = zones.pixel(x, y);
        let (keys, _) = self.laid(&zones, "");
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
        let still = shared.still;
        let settings = &mut shared.save.settings;
        match item {
            Item::Map => return Paused::Go(Go::Map),
            Item::Guide => return Paused::Go(Go::Guide),
            Item::Play => {
                *self = Pause::default();
                return Paused::Held;
            }
            Item::Again => {
                let level = level(shared).cloned();
                if let (Some(level), Some(game)) = (level, &mut shared.save.playing) {
                    game.again(&level);
                }
                *self = Pause::default();
            }
            Item::Sound => settings.sound = !settings.sound,
            Item::Motion => settings.motion = Some(still),
            Item::Rival => settings.rival = settings.rival % 3 + 1,
        }
        shared.settle();
        shared.output.save = Some(shared.save.to_string());
        self.changed = Some((item, 0.0));
        Paused::Held
    }

    /// Goes on by some seconds. True while something moves.
    pub fn step(&mut self, seconds: f64, still: bool) -> bool {
        let ms = if still { f64::INFINITY } else { seconds * 1000.0 };
        self.ms += ms;
        self.changed =
            self.changed.map(|(item, before)| (item, before + ms)).filter(|(_, ms)| *ms < motion::FLAP);
        let all = motion::FLAP + motion::FLAP_NEXT * (Item::ALL.len() - 1) as f64;
        self.open && (self.ms < all || self.changed.is_some())
    }

    /// The keys, and in a match the plate, over whatever stands there.
    pub fn draw(&self, picture: &mut Picture, shared: &Shared, zones: &Zones) {
        let words = shared.save.playing.as_ref().filter(|_| !self.map).map(goal).unwrap_or_default();
        let (keys, place) = self.laid(zones, &words);
        if let Some(level) = level(shared).filter(|_| !self.map) {
            plate::tell(picture, place, &level.title, &words, &[]);
        }
        for (i, (item, place)) in keys.into_iter().enumerate() {
            let touch = match () {
                () if self.held.is_some_and(|(_, held, on)| on && held == item) => Touch::Pressed,
                () if self.over != Some(item) => Touch::None,
                () if self.focus => Touch::Focus,
                () => Touch::Over,
            };
            let changed = self.changed.filter(|(changed, _)| *changed == item);
            let ms = changed.map_or(self.ms - motion::FLAP_NEXT * i as f64, |(_, ms)| ms);
            let key = Cap { touch, ..self.key(item, shared, zones) };
            motion::flap(picture, place, ms, |picture| key.draw(picture, place));
        }
    }

    /// What has the focus.
    pub fn said(&self, shared: &Shared, zones: &Zones) -> Vec<String> {
        vec![self.over.map_or(String::new(), |item| self.key(item, shared, zones).word.into())]
    }

    pub fn controls(&self, shared: &Shared, zones: &Zones) -> Vec<Control> {
        let (keys, _) = self.laid(zones, "");
        let place = |item| keys.iter().find(|(there, _)| *there == item).map(|(_, place)| *place);
        let control = |item| {
            let name = self.key(item, shared, zones).word.into();
            Some(Control { name, place: place(item)?, on: true })
        };
        self.items().filter_map(control).collect()
    }
}

/// A match with its pause, and settings that show all there is.
struct Shown(Play);

impl Place for Shown {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        if shared.save.playing.is_none() {
            shared.save.settings = Settings { sound: true, motion: Some(true), rival: 2 };
            shared.settle();
        }
        self.0.input(shared, input);
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        self.0.frame(shared, seconds, picture)
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        self.0.controls(shared)
    }
}

pub(crate) const SCENES: &[Scene] = &[("pause", || {
    let mut play = Play::scene(Match::start(&campaign().swap_remove(10)));
    play.pause = Pause::rests(false);
    Box::new(Shown(play))
})];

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
    fn every_setting_changes_with_keys_alone_and_is_kept() {
        let mut game = paused(PHONE);
        let mut press = |key, times| {
            (0..times).for_each(|_| game.input(Input::Key(key)));
            game.frame(0.02).save.unwrap_or_default()
        };
        press(Key::Next, 4);
        assert!(press(Key::Accept, 1).starts_with("sound off\nmotion on\nrival 2\n"));
        press(Key::Next, 1);
        assert!(press(Key::Accept, 1).starts_with("sound off\nmotion off\nrival 2\n"));
        press(Key::Next, 1);
        assert!(press(Key::Accept, 1).starts_with("sound off\nmotion off\nrival 3\n"));
        assert!(press(Key::Accept, 1).starts_with("sound off\nmotion off\nrival 1\n"));
        assert!(press(Key::Back, 1).is_empty());
        assert!(names(&game).contains(&"End turn".into()));
    }

    #[test]
    fn a_finger_finds_each_key() {
        let screen = |width, height, density| Screen { width, height, density, covered: [0.0; 4] };
        for screen in [PHONE, screen(1440, 900, 1.0), screen(640, 1136, 2.0), screen(400, 300, 1.0)] {
            let mut game = paused(screen);
            for name in ["Sound", "Motion", "Rival"] {
                tap(&mut game, name);
            }
            assert_eq!(names(&game), ["Map", "Again", "Guide", "Sound off", "Motion off", "Rival 3", "Play"]);
            tap(&mut game, "Play");
            game.frame(0.2);
            tap(&mut game, "Pause");
            assert_eq!(names(&game)[3], "Sound off");
        }
    }

    #[test]
    fn the_guide_leads_back_to_the_match_as_it_was() {
        let mut game = paused(PHONE);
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
        assert_eq!(names(&game), ["Back", "Page before", "Next page"]);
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
        let mut shared = Shared::new(None);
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
        ] {
            let screen = Screen { width, height, density, covered: [0.0, 0.0, 21.0, 0.0] };
            let zones = Zones::new(&screen);
            for (map, motion, sound) in [(false, true, false), (false, false, true), (true, false, false)] {
                shared.save.settings = Settings { sound, motion: Some(motion), rival: 3 };
                let pause = Pause { open: true, map, ..Pause::default() };
                let (keys, plate) = pause.laid(&zones, &words);
                assert_eq!(keys.len(), pause.items().count());
                let mut places = vec![plate];
                for (item, place) in keys {
                    let word = pause.key(item, &shared, &zones).word;
                    assert!(text::width(word, false) + 4 <= place[2], "{word} on {width} x {height}");
                    places.push(place);
                }
                for (i, &[x, y, wide, high]) in places.iter().enumerate() {
                    assert!(x >= 0 && y >= 0 && x + wide <= zones.width && y + high <= zones.height);
                    let apart = |&[left, top, w, h]: &column::Place| {
                        x + wide < left || left + w < x || y + high < top || top + h < y
                    };
                    assert!(places[..i].iter().all(apart), "{places:?} on {width} x {height}");
                }
            }
        }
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
        assert_eq!(pause.tap(&mut shared, Item::Again), Paused::Held);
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
        assert!(pause.step(0.1, false) && !pause.step(0.3, false));
        assert_eq!(pause.input(&mut shared, Input::Key(Key::End)), Paused::Held);
        pause.input(&mut shared, Input::Key(Key::Back));
        assert!(!pause.is_open());
    }
}
