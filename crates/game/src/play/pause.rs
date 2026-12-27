//! Pause and the three settings.

use kit::column::{self, Column, Piece, State as Look, Tag};
use kit::sprite::Sheet;
use kit::{Picture, Tone, motion, text};
use rules::{Goal, Level, campaign};

use super::Play;
use super::hand::Hand;
use super::hud::Zones;
use crate::match_::{Match, PLAYER, find};
use crate::place::{Frame, Go, Place, Shared};
use crate::save::Settings;
use crate::scenes::Scene;
use crate::{Control, Input, Key, Sound};

/// What the levels say that teach nothing new.
/// Between `down` and `up`.
const SINK: i32 = 14;
/// Low enough that nothing of a column is seen.
const AWAY: i32 = -50;
/// So many pixels wide all columns fit side by side.
const ONE_ROW: i32 = 7 * column::WIDTH;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Map,
    Again,
    Guide,
    Sound,
    Motion,
    Rival,
    Play,
}

impl Item {
    /// From left to right, as they rise and as Tab goes through them.
    const ALL: [Item; 7] =
        [Item::Map, Item::Again, Item::Guide, Item::Sound, Item::Motion, Item::Rival, Item::Play];
    /// Those that stand behind come first.
    const DRAWN: [Item; 7] =
        [Item::Sound, Item::Motion, Item::Rival, Item::Map, Item::Again, Item::Guide, Item::Play];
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

/// The columns of the pause. While it is open the match gets no input and no time.
#[derive(Default)]
pub(crate) struct Pause {
    open: bool,
    /// Opened on the map: there is no match to leave or to begin again.
    map: bool,
    /// Milliseconds since it was opened, and since it was closed.
    ms: f64,
    leaves: Option<f64>,
    /// The finger that is down, its column, and whether it is still there.
    held: Option<(u32, Item, bool)>,
    over: Option<Item>,
    released: Option<(Item, f64)>,
    /// The setting that was changed, how high it stood before, and for how many milliseconds.
    changed: Option<(Item, i32, f64)>,
}

/// Left edge, height of a column that is up or neither, and its look.
fn stand(item: Item, shared: &Shared, zones: &Zones) -> (i32, i32, Column) {
    let width = zones.width;
    let two = width < ONE_ROW;
    let low = zones.bottom + if two { 12 } else { 0 } + if zones.upright { 8 } else { 0 };
    let up = column::up(zones.big, zones.bottom);
    let back = if two { low + 84 } else { up };
    let front = if two { low } else { column::down(zones.big, zones.bottom) };
    let first = if two { 52 } else { 156 + (width - ONE_ROW) / 2 };
    let settings = &shared.save.settings;
    let switch = |on, names: [&'static str; 2]| if on { (0, names[0]) } else { (SINK, names[1]) };
    let speed = usize::from(settings.rival.clamp(1, 3)) - 1;
    let (x, height, (sunk, sign), word) = match item {
        Item::Map => (0, front, (0, "planets"), None),
        Item::Again => (52, front, (0, "again"), None),
        Item::Guide => (104, front, (0, "guide"), None),
        Item::Sound => (first, back, switch(settings.sound, ["sound", "sound-off"]), Some("Sound")),
        Item::Motion => (first + 52, back, switch(shared.motion(), ["motion", "motion-off"]), Some("Motion")),
        Item::Rival => {
            let sign = ["fast-1", "fast-2", "fast-3"][speed];
            (first + 104, back, (SINK - 7 * speed as i32, sign), Some("Rival"))
        }
        Item::Play => (width - column::WIDTH, up, (0, "play"), None),
    };
    let off = sunk == SINK && item != Item::Rival;
    let plain = Sheet::Tiles.sprite("plain").expect("the file has a plain tile");
    let column = Column {
        sign: Sheet::SignsBig.sprite(sign),
        state: if off { Look::Dark } else { Look::Ready },
        ring: item == Item::Play,
        tag: word.map(|word| Tag { price: vec![Piece::small(word)], change: Vec::new() }),
        ..Column::new(plain, zones.big)
    };
    (x, height - sunk, column)
}

/// Where a finger hits it.
fn place(item: Item, shared: &Shared, zones: &Zones) -> column::Place {
    let (x, height, _) = stand(item, shared, zones);
    column::place(&Picture::new(0, zones.height as usize, Tone::Glacier), x, height)
}

/// The level of the match that is played.
fn level(shared: &Shared) -> Option<&Level> {
    let id = shared.save.playing.as_ref()?.level();
    find(&shared.levels, id)
}

/// What wins this match, and how much of it the player has.
fn goal(game: &Match) -> [String; 2] {
    let state = game.state();
    let comes = || Hand::default().view(game).comes();
    match state.goal {
        Goal::Land { percent, turns } => {
            let land = state.tiles.iter().filter(|tile| tile.land).count();
            let own = state.tiles.iter().filter(|tile| tile.side == Some(PLAYER)).count();
            let wanted = (percent as usize * land).div_ceil(100);
            let long = if turns > 1 { format!(" for {turns} turns") } else { String::new() };
            [format!("Hold {wanted} of {land} tiles{long}."), format!("You hold {own}.")]
        }
        Goal::Ore(wanted) => [format!("Make {wanted} ore a turn."), format!("You make {}.", comes().ore)],
        Goal::Energy(wanted) => {
            [format!("Make {wanted} energy a turn."), format!("You make {}.", comes().energy)]
        }
    }
}

/// The goal in one row, or in two where it is wider than `room`.
fn rows(game: &Match, room: i32) -> Vec<String> {
    let goal = goal(game);
    let row = goal.join(" ");
    if text::width(&row, false) <= room { vec![row] } else { goal.into() }
}

impl Pause {
    pub fn open(&mut self) {
        *self = Pause { open: true, ..Pause::default() };
    }

    pub fn open_on_map(&mut self) {
        *self = Pause { open: true, map: true, ..Pause::default() };
    }

    /// What has a column, from left to right.
    fn items(&self) -> impl DoubleEndedIterator<Item = Item> + use<> {
        let map = self.map;
        Item::ALL.into_iter().filter(move |item| !map || !matches!(item, Item::Map | Item::Again))
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// The column in front at this place of the screen.
    fn under(&self, shared: &Shared, x: f32, y: f32) -> Option<Item> {
        let zones = Zones::new(&shared.screen);
        let (x, y) = zones.pixel(x, y);
        Item::DRAWN.into_iter().rev().filter(|item| self.items().any(|there| there == *item)).find(|&item| {
            let [left, top, width, height] = place(item, shared, &zones);
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        })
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
        if self.leaves.is_some() {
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
                    self.released = Some((item, 0.0));
                    return self.tap(shared, item);
                }
            }
            Input::Cancel { id } => {
                self.held.take_if(|(finger, ..)| *finger == id);
            }
            Input::Hover { x, y } => self.over = self.under(shared, x, y),
            Input::Key(Key::Back) => return self.tap(shared, Item::Play),
            Input::Key(Key::Next) => {
                let next = self.items().skip_while(|item| self.over.is_some_and(|over| over != *item)).nth(1);
                self.over = next.filter(|_| self.over.is_some()).or(self.items().next());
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
        let before = stand(item, shared, &Zones::new(&shared.screen)).1;
        let still = shared.still;
        let settings = &mut shared.save.settings;
        match item {
            Item::Map => return Paused::Go(Go::Map),
            Item::Guide => return Paused::Go(Go::Guide),
            Item::Play => {
                self.leaves = Some(0.0);
                return Paused::Held;
            }
            Item::Again => {
                let level = level(shared).cloned();
                if let (Some(level), Some(game)) = (level, &mut shared.save.playing) {
                    game.again(&level);
                }
                self.leaves = Some(0.0);
            }
            Item::Sound => settings.sound = !settings.sound,
            Item::Motion => settings.motion = Some(still),
            Item::Rival => settings.rival = settings.rival % 3 + 1,
        }
        shared.settle();
        shared.output.save = Some(shared.save.to_string());
        self.changed = Some((item, before, 0.0));
        Paused::Held
    }

    /// Goes on by some seconds. True while something moves.
    pub fn step(&mut self, seconds: f64, still: bool) -> bool {
        let ms = if still { f64::INFINITY } else { seconds * 1000.0 };
        self.ms += ms;
        self.leaves = self.leaves.map(|before| before + ms);
        self.released = self.released.map(|(item, before)| (item, before + ms)).filter(|(_, ms)| *ms < 60.0);
        self.changed =
            self.changed.map(|(item, from, before)| (item, from, before + ms)).filter(|(.., ms)| *ms < 160.0);
        if self.leaves.is_some_and(|ms| ms >= 120.0) {
            *self = Pause::default();
            return true;
        }
        let risen = 160.0 + motion::RISE_NEXT * (Item::ALL.len() - 1) as f64;
        self.open
            && (self.ms < risen || self.leaves.is_some() || self.released.is_some() || self.changed.is_some())
    }

    /// The name, the line and the columns, over whatever stands there.
    pub fn draw(&self, picture: &mut Picture, shared: &Shared, zones: &Zones) {
        let middle = (zones.width + 1) / 2;
        let (name, line) = if zones.upright { (zones.top + 14, zones.top + 44) } else { (8, 32) };
        let level = level(shared).filter(|_| !self.map).map_or("Krateron", |level| &level.title);
        text::centred(picture, level, middle, name, true, Tone::Night);
        if let Some(game) = shared.save.playing.as_ref().filter(|_| !self.map) {
            for (row, words) in rows(game, zones.width - 20).iter().enumerate() {
                let y = line + row as i32 * text::line_height(false);
                text::centred(picture, words, middle, y, false, Tone::Night);
            }
        }
        for item in Item::DRAWN.into_iter().filter(|item| self.items().any(|there| there == *item)) {
            let (x, wanted, column) = stand(item, shared, zones);
            let place = Item::ALL.iter().position(|&other| other == item).unwrap_or(0);
            let mut height = match self.leaves {
                Some(ms) => AWAY + motion::sink(ms, wanted - AWAY),
                None => AWAY + motion::rise(self.ms - motion::RISE_NEXT * place as f64, wanted - AWAY),
            };
            if let Some((_, from, ms)) = self.changed.filter(|(changed, ..)| *changed == item) {
                height = if wanted > from {
                    from + motion::rise(ms, wanted - from)
                } else {
                    wanted + motion::sink(ms, from - wanted)
                };
            }
            height += match self.released {
                _ if self.held.is_some_and(|(_, held, on)| on && held == item) => column::PRESSED,
                Some((released, ms)) if released == item => motion::release(ms),
                _ if self.over == Some(item) => column::OVER,
                _ => 0,
            };
            column.draw(picture, x, height);
        }
    }

    /// What has the focus.
    pub fn said(&self, shared: &Shared, zones: &Zones) -> Vec<String> {
        let now = self.items().position(|item| self.over == Some(item));
        vec![now.map_or(String::new(), |now| self.controls(shared, zones).swap_remove(now).name)]
    }

    pub fn controls(&self, shared: &Shared, zones: &Zones) -> Vec<Control> {
        let settings = &shared.save.settings;
        let switch = |name, on| format!("{name} {}", if on { "on" } else { "off" });
        let control = |item| {
            let name = match item {
                Item::Sound => switch("Sound", settings.sound),
                Item::Motion => switch("Motion", shared.motion()),
                Item::Rival => format!("Rival {}", settings.rival),
                Item::Map | Item::Again | Item::Guide | Item::Play => format!("{item:?}"),
            };
            Control { name, place: place(item, shared, zones), on: true }
        };
        self.items().map(control).collect()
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
    // Open for long: nothing rises any more.
    play.pause = Pause { open: true, ms: f64::INFINITY, ..Pause::default() };
    Box::new(Shown(play))
})];

#[cfg(test)]
mod tests {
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
        // The upper part: what stands in front hides the lower one.
        let scale = game.scale() as i32;
        let (x, y) = (((x + width / 2) * scale) as f32, ((y + height.min(40) / 2) * scale) as f32);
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
    fn a_finger_finds_each_column() {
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
        let row = |level: usize| goal(&Match::start(&levels[level])).join(" ");
        assert_eq!(row(10), "Hold 18 of 30 tiles for 3 turns. You hold 9.");
        assert_eq!(row(0), "Hold 6 of 6 tiles. You hold 2.");
        assert!(row(5).starts_with("Make 5 ore a turn. You make "), "{}", row(5));
        // On the narrowest picture there is.
        let largest = rules::Free { size: 6, rivals: 3, sharp: 1, planet: 1 }.level();
        for level in levels.iter().chain([&largest]) {
            let rows = rows(&Match::start(level), 240);
            assert!(rows.iter().all(|row| text::width(row, false) <= 240), "{rows:?}");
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
    fn the_columns_sink_and_the_match_goes_on() {
        let mut shared = Shared::new(None);
        let mut pause = Pause::default();
        assert_eq!(pause.input(&mut shared, Input::Key(Key::End)), Paused::Past);
        pause.open();
        assert!(pause.step(0.1, false) && !pause.step(0.3, false));
        assert_eq!(pause.input(&mut shared, Input::Key(Key::End)), Paused::Held);
        pause.input(&mut shared, Input::Key(Key::Back));
        assert!(pause.step(0.1, false) && pause.is_open());
        pause.step(0.1, false);
        assert!(!pause.is_open());
    }
}
