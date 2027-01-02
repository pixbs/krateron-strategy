//! The pause: the match stands still, or the map waits.

use std::collections::BTreeSet;

use kit::column;
use kit::key::{self as cap, Form, Key as Cap, State as Look, Touch};
use kit::plate::Told;
use kit::sprite::{Paint, Sheet};
use kit::{Picture, Tone, motion, text};
use rules::{Level, campaign, weekly};

use super::Play;
use super::hud::Zones;
use super::line;
use super::stage::Room;
use crate::match_::{Match, find};
use crate::place::{AIR, Go, Joined, LEAST, Main, Place, Row, SIDE, Shared, comb, places};
use crate::scenes::Scene;
use crate::settings;
use crate::story;
use crate::test;
use crate::week;
use crate::words::{self, word};
use crate::{Control, Input, Key, Service, Sound};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    /// These two open what a `Service` keeps. Only on the map.
    Achievements,
    Leaderboards,
    Settings,
    Guide,
    /// Whom one has met and where one was. Only on the map.
    Logbook,
    Again,
    /// In its place in a try on the weekly planet.
    GiveUp,
    Map,
    /// The test menu. Only a tester has it.
    Test,
    /// Out to the privacy policy, beside the star. Only before the first tap on one of the first two.
    Privacy,
    /// Goes on: with the match, or on the map.
    Play,
}

impl Item {
    /// As they stand and as Tab goes through them, the star last.
    const ALL: [Item; 11] = [
        Item::Achievements,
        Item::Leaderboards,
        Item::Settings,
        Item::Guide,
        Item::Logbook,
        Item::Again,
        Item::GiveUp,
        Item::Map,
        Item::Test,
        Item::Privacy,
        Item::Play,
    ];
}

/// Milliseconds from one picture of the star to the next.
const PICTURE: f64 = 1000.0 / 12.0;

/// From a word to the right edge, as from the pause sign.
const EDGE: i32 = 10;
/// The same in a match, lying.
const CLOSE: i32 = 4;

/// From the edge of the air around the planet to the outer line of its bar.
const BAR: f64 = 9.;

/// From the head above the two keys of a service to their hexagons, and from the plate to it.
const HEAD: i32 = 16;
const ABOVE: i32 = 8;
/// From key to key at least where there are those two.
const APART: i32 = 66;
/// Upright, from one row of keys to the next.
const ROW: i32 = 66;
/// How wide their plate may be where the screen lies.
const WIDE: i32 = 196;

/// Where all stands.
struct Laid {
    keys: Vec<(Item, column::Place)>,
    /// That of a plate with words.
    plate: column::Place,
    /// The middle of the head above the keys of a service, and its top.
    head: [i32; 2],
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
    /// The match is a try on the weekly planet.
    tries: bool,
    /// The word of the key to the test menu, if there is one.
    test: Option<&'static str>,
    /// What `Shared::joined` says, on the map.
    joined: Option<(Service, Joined)>,
    /// The words before the first tap have no room here: a question says them.
    asks: bool,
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
    pub fn open(&mut self, shared: &Shared) {
        *self = Pause { open: true, ..Pause::default() };
        self.know(shared);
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

    /// What the device has can change while it is open.
    pub fn know(&mut self, shared: &Shared) {
        self.joined = shared.joined().filter(|_| self.map && !self.store);
        self.tries = !self.map && shared.save.playing.as_ref().is_some_and(Match::is_try);
        self.test = test::word(shared).filter(|_| !self.store);
        self.fit(&Zones::new(&shared.screen));
    }

    fn fit(&mut self, zones: &Zones) {
        self.asks = false;
        if self.joined.is_some_and(|(_, joined)| joined == Joined::No) {
            let [_, y, _, high] = self.laid(zones, &Told::default()).plate;
            self.asks = y < zones.top || y + high > zones.height;
        }
    }

    /// What has a key, as Tab goes through them.
    fn items(&self) -> impl Iterator<Item = Item> + use<> {
        let (map, store, tries, asks) = (self.map, self.store, self.tries, self.asks);
        let tests = self.test.is_some();
        let joined = self.joined.map(|(_, joined)| joined);
        Item::ALL.into_iter().filter(move |item| match item {
            Item::Map => !map,
            Item::Logbook => map && !store,
            Item::Again => !map && !tries,
            Item::GiveUp => tries,
            Item::Test => tests,
            Item::Achievements | Item::Leaderboards => joined.is_some(),
            Item::Privacy => joined == Some(Joined::No) && !asks,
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
            Item::GiveUp => ("close", word!("key.give-up")),
            Item::Guide => ("guide", word!("key.guide")),
            Item::Logbook => ("logbook", word!("key.logbook")),
            Item::Test => ("lamp", self.test.unwrap_or_default()),
            Item::Settings => ("settings", word!("key.settings")),
            Item::Achievements => ("trophy", word!("key.achievements")),
            Item::Leaderboards => ("podium", word!("key.leaderboards")),
            Item::Privacy => ("privacy", word!("key.privacy")),
        };
        let (form, state) = match item {
            Item::Play => (Form::Star, Look::Next),
            _ if !self.is_on(item) => (Form::Beside, Look::Dear),
            _ => (Form::Beside, Look::Ready),
        };
        Cap { sign, word, form, state, ..Cap::default() }
    }

    /// With somebody else signed in nothing is opened.
    fn is_on(&self, item: Item) -> bool {
        !matches!(item, Item::Achievements | Item::Leaderboards)
            || self.joined.is_none_or(|(_, joined)| joined != Joined::Other)
    }

    /// The plate above the keys of a service: a name and words.
    fn news(&self) -> Option<(&'static str, String)> {
        match self.joined? {
            (_, Joined::Yes) => None,
            (_, Joined::No) if self.asks => None,
            (service, Joined::No) => {
                let words = [word!("service.tap"), &service.tells()].join("|");
                Some((word!("service.new"), words))
            }
            (_, Joined::Other) => Some((word!("service.other"), word!("service.other-text").into())),
        }
    }

    /// What a screen reader calls it.
    fn name(&self, item: Item) -> &'static str {
        if item == Item::Privacy { word!("pause.privacy") } else { self.key(item).word }
    }

    fn wide(&self, item: Item) -> i32 {
        text::width(self.key(item).word, false)
    }

    /// Each key with its place, and the place of a plate with these words.
    fn laid(&self, zones: &Zones, told: &Told) -> Laid {
        let main = if self.map { Main::Outside(1) } else { Main::Match(1) };
        // Upright Privacy stands beside the star, lying it is the last of the others.
        let aside = |item: &Item| *item == Item::Play || zones.upright && *item == Item::Privacy;
        let words: Vec<_> = self.items().filter(|item| !aside(item)).map(|item| self.wide(item)).collect();
        // Lying, the keys of a match stand close to the edge: beside them is the planet with its bar.
        let is_close = !self.map && !zones.upright;
        let least = if self.joined.is_some() { APART - AIR } else { 0 };
        let rooms: Vec<_> = words.iter().map(|word| least.max(*word)).collect();
        let laid = |rooms: &[i32]| comb(zones, main, rooms, if is_close { LEAST } else { AIR }, told);
        // Upright the two of a service have a row of their own, below their head.
        let (own, others) = rooms.split_at(if self.joined.is_some() && zones.upright { 2 } else { 0 });
        let mut all = laid(others);
        if !own.is_empty() {
            let (mut own, above) = (laid(own).row, all.row[0][1] - ROW);
            own.iter_mut().for_each(|place| place[1] = above);
            all.row.splice(..0, own);
        }
        if !zones.upright {
            let edge = if is_close { CLOSE } else { EDGE };
            let end = |([x, _, width, _], word): (&column::Place, &i32)| x + width / 2 + word / 2;
            let over = all.row.iter().zip(&words).map(end).max().unwrap_or(0) + edge - zones.width;
            all.row.iter_mut().for_each(|place| place[0] -= over.max(0));
            // The star stands below the middle of the keys.
            let across = all.row.iter().filter(|[_, y, ..]| *y == all.row[0][1]).count();
            let ([left, ..], [right, _, wide, _]) = (all.row[0], all.row[across - 1]);
            all.main[0][0] = (left + right + wide - all.main[0][2]) / 2;
        }
        if zones.upright && self.items().any(|item| item == Item::Privacy) {
            all.main.insert(0, places(zones, Main::Outside(2), Row::None, told).main[0]);
        }
        let keys: Vec<_> = self.items().zip(all.row.into_iter().chain(all.main)).collect();
        let ([left, top, ..], [right, _, wide, _]) = (keys[0].1, keys[1].1);
        let head = [(left + right + wide) / 2, top - HEAD];
        let plate = self.news().map_or(all.plate, |(name, words)| {
            Self::above(zones, head, &Told { name, words: &words, ..Told::default() }, &keys)
        });
        Laid { keys, plate, head }
    }

    /// The place of the plate above the head. Lying it may be wider, and where it has no room there it stands beside the
    /// keys, in the night.
    fn above(zones: &Zones, [x, y]: [i32; 2], told: &Told, keys: &[(Item, column::Place)]) -> column::Place {
        if zones.upright {
            let [wide, high] = told.size(zones.width - 28);
            return [(zones.width - wide) / 2, y - ABOVE - high, wide, high];
        }
        let [wide, high] = told.size(WIDE);
        let free = y - ABOVE - high;
        if free >= ABOVE {
            return [(x - wide / 2).min(zones.width - 12 - wide), ABOVE + (free - ABOVE) / 2, wide, high];
        }
        let left = keys.iter().map(|(_, [x, ..])| *x).min().unwrap_or(zones.width);
        // In a low window many words need more than that.
        let sizes = (WIDE..).step_by(40).map(|wide| (wide, told.size(wide.min(left - 2 * ABOVE))));
        let fits = |(wide, [_, high]): &(i32, [i32; 2])| high + 2 * ABOVE <= zones.height || *wide >= left;
        let [wide, high] = sizes.into_iter().find(fits).map_or([0; 2], |(_, size)| size);
        [(left - wide) / 2, (zones.height - high) / 2, wide, high]
    }

    /// Where the night begins that the map has to leave free above the keys of a service: at the plate, or at the head.
    pub fn roof(&self, zones: &Zones) -> Option<i32> {
        self.joined.filter(|_| self.open && zones.upright)?;
        let Laid { plate, head, .. } = self.laid(zones, &Told::default());
        Some(if self.news().is_some() { plate[1] } else { head[1] })
    }

    /// Whether the plate stands where the map would be.
    pub fn covers(&self, zones: &Zones) -> bool {
        let Laid { keys, plate: [x, _, wide, _], .. } = self.laid(zones, &Told::default());
        self.open && !zones.upright && self.news().is_some() && x + wide <= keys[0].1[0]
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
        let plate =
            self.news().filter(|_| !self.covers(zones)).map(|_| self.laid(zones, &Told::default()).plate[0]);
        keys.iter().map(left).chain(plate).min()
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
            self.open(shared);
            return Paused::Held;
        }
        self.know(shared);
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
        if !self.is_on(item) {
            shared.output.sounds.push(Sound::No);
            return Paused::Held;
        }
        shared.output.sounds.push(Sound::Tap);
        match item {
            Item::Map => return Paused::Go(Go::Map),
            Item::GiveUp => return Paused::Go(Go::GiveUp),
            Item::Settings => return Paused::Go(Go::Settings),
            Item::Guide => return Paused::Go(Go::Guide(None)),
            Item::Logbook => return Paused::Go(Go::Logbook),
            Item::Test => return Paused::Go(Go::Test),
            Item::Achievements | Item::Leaderboards => {
                let what = if item == Item::Achievements { "achievements" } else { "leaderboards" };
                if self.asks {
                    return Paused::Go(Go::Connect(Some(what)));
                }
                shared.open(what);
                return Paused::Held;
            }
            Item::Privacy => {
                shared.link = Some(settings::PRIVACY);
                return Paused::Held;
            }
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
        let all = motion::FLAP + motion::FLAP_NEXT * self.items().count() as f64;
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
        let mut words = shared.save.playing.as_ref().filter(|_| !self.map).map(goal).unwrap_or_default();
        if let Some(ago) = shared.save.week(shared.now).open.filter(|ago| self.tries && *ago > 0) {
            words = [word!("week.pause", ago = ago), words].join("|");
        }
        let title = level(shared).map(story::name).unwrap_or_default();
        let Laid { keys, plate, head } =
            self.laid(zones, &Told { name: &title, words: &words, ..Told::default() });
        if let Some((service, _)) = self.joined {
            draw_head(picture, service, head);
        }
        if let Some((name, words)) = self.news() {
            Told { name, words: &words, ..Told::default() }.draw(picture, plate);
        }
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
            Cap { touch, room: self.wide(item), ms: self.clock, ..self.key(item) }.appear(picture, place, ms);
        }
    }

    /// What has the focus.
    pub fn said(&self) -> Vec<String> {
        let focus = self.over.map_or(String::new(), |item| self.name(item).into());
        let service = self.joined.map(|(service, _)| service.name().into());
        let news = self.news().into_iter().flat_map(|(name, words)| [name.into(), words::whole(&words)]);
        [focus].into_iter().chain(service).chain(news).collect()
    }

    pub fn controls(&self, zones: &Zones) -> Vec<Control> {
        let keys = self.laid(zones, &Told::default()).keys;
        let place = |item| keys.iter().find(|(there, _)| *there == item).map(|(_, place)| *place);
        let control = |item| {
            let name = self.name(item).into();
            Some(Control { name, place: place(item)?, on: self.is_on(item) })
        };
        self.items().filter_map(control).collect()
    }
}

/// Where the two keys below lead. Google wants its controller beside its own.
fn draw_head(picture: &mut Picture, service: Service, [x, y]: [i32; 2]) {
    let sign = (service == Service::PlayGames).then(|| Sheet::Signs.sprite("controller")).flatten();
    let word = text::width(service.name(), false);
    let quiet = picture.quiet(Tone::Night);
    let wide = word + sign.map_or(0, |sign| sign.width + 5);
    let left = x - wide / 2;
    picture.fill(left - 3, y - 2, wide + 6, 14, Tone::Night);
    if let Some(sign) = sign {
        sign.draw(picture, left, y, Paint { ink: Some(quiet), ..Paint::default() });
    }
    text::line(picture, service.name(), left + wide - word, y, false, quiet);
}

fn in_match() -> Box<dyn Place> {
    let mut play = Play::scene(Match::start(&campaign().swap_remove(10)));
    play.pause = Pause::rests(false);
    Box::new(play)
}

/// In a try on the weekly planet that began so many days ago.
fn in_try(ago: u32) -> Box<dyn Place> {
    let level = weekly(week::week(week::SHOWN));
    let mut play = Play::scene(Match::start(&level));
    play.pause = Pause { tries: true, ..Pause::rests(false) };
    settings::once(Box::new(play), move |shared| {
        shared.levels.push(level);
        shared.now = week::SHOWN;
        shared.save.days.insert(week::day(week::SHOWN) - ago);
    })
}

pub(crate) const SCENES: &[Scene] =
    &[("pause", in_match), ("week-try", || in_try(0)), ("week-try-old", || in_try(1))];

#[cfg(test)]
mod tests {
    use kit::text;

    use super::*;
    use crate::place::SIDE_FREE;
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

    /// In a match, on the map, and there with all that can stand above the keys of a service.
    fn pauses() -> impl Iterator<Item = Pause> {
        let joined = [Service::GameCenter, Service::PlayGames].into_iter().flat_map(|service| {
            [Joined::No, Joined::Yes, Joined::Other].map(|joined| Some((service, joined)))
        });
        let on_map = [None].into_iter().chain(joined).map(|joined| Pause { joined, ..Pause::rests(true) });
        let test = Some("Test save");
        let tested = [false, true].map(|map| Pause { test, ..Pause::rests(map) });
        // A tester on a phone has both.
        let joined = Some((Service::GameCenter, Joined::No));
        let both = Pause { test, joined, ..Pause::rests(true) };
        [Pause::rests(false), both].into_iter().chain(on_map).chain(tested)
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
                for mut pause in pauses() {
                    pause.fit(&zones);
                    let map = pause.map;
                    let Laid { mut keys, .. } = pause.laid(&zones, &Told::default());
                    let name =
                        format!("{} on {width} x {height}, map {map}: {keys:?}", crate::words::spoken());
                    keys.pop();
                    let ends: Vec<_> = keys
                        .iter()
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
    fn all_fits() {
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
                for mut pause in pauses() {
                    pause.fit(&zones);
                    let Laid { keys, plate, head } = pause
                        .laid(&zones, &Told { name: "The outer wall", words: &words, ..Told::default() });
                    assert_eq!(keys.len(), pause.items().count());
                    // The map has only that of a service.
                    let mut places = if pause.map && pause.news().is_none() { vec![] } else { vec![plate] };
                    if let Some((service, _)) = pause.joined {
                        let wide = text::width(service.name(), false) + 18;
                        places.push([head[0] - wide / 2, head[1], wide, 9]);
                    }
                    places.extend(keys.into_iter().map(|(_, place)| place));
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
        pause.open(&shared);
        assert!(pause.step(0.1, false) && !pause.step(0.3, true));
        assert_eq!(pause.input(&mut shared, Input::Key(Key::End)), Paused::Held);
        pause.input(&mut shared, Input::Key(Key::Back));
        assert!(!pause.is_open());
    }
}
