//! The places of the game, one at a time on the screen, and what they share.

use std::f64::consts::PI;

use kit::column::Place as Area;
use kit::plate::Told;
use kit::{Picture, Tone, key, text};
use planet::Frame as Space;
use rules::{FREE, Free, Level, Skill, campaign, planets, weekly};

use crate::match_::Match;
use crate::play::hud::Zones;
use crate::play::stage::Room;
use crate::save::Save;
use crate::story::Page;
use crate::tabs::Tabs;
use crate::week::{self, Tried};
use crate::words::word;
use crate::{
    Control, Input, Output, Player, Screen, Service, anew, favours, guide, languages, logbook, map, play,
    settings, speed, store, test, title,
};

/// One place: it takes touches, draws itself and says where to go next.
pub(crate) trait Place {
    fn input(&mut self, shared: &mut Shared, input: Input);

    /// Goes on by some seconds. Draws only if something changed or `shared.stale` says so.
    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame;

    fn controls(&self, shared: &Shared) -> Vec<Control>;

    /// The game speaks another language now: words that are kept are made anew. `again`: what was said last is said once
    /// more.
    fn reword(&mut self, _shared: &Shared, _again: bool) {}

    /// The words of another language have come, or not: `Game::bring`.
    fn brought(&mut self, _shared: &mut Shared, _came: bool) {}

    /// One of the controls is pressed by its name.
    fn press(&mut self, shared: &mut Shared, control: usize) {
        touch(self, shared, control);
    }

    /// `Game::goes_back`.
    fn goes_back(&self) -> bool {
        false
    }

    /// `Game::said`.
    fn said(&self, _shared: &Shared) -> Vec<String> {
        Vec::new()
    }

    /// The planet that a hand can turn here.
    #[cfg(test)]
    fn stands(&mut self) -> Option<&mut crate::play::stage::Stage> {
        None
    }
}

/// Presses a control with a finger.
pub(crate) fn touch(place: &mut (impl Place + ?Sized), shared: &mut Shared, control: usize) {
    if let Some(control) = place.controls(shared).get(control).filter(|control| control.on) {
        let (id, (x, y)) = (u32::MAX, control.finger(&shared.screen));
        place.input(shared, Input::Press { id, x, y });
        place.input(shared, Input::Release { id, x, y });
    }
}

/// After so many seconds without an input the light stops and nothing moves by itself, until the next one.
const REST: f64 = 30.0;

pub(crate) struct Shared {
    pub screen: Screen,
    /// Less motion, by the setting, by the system, or because nobody has touched the game for a while.
    pub still: bool,
    /// Seconds since the last input.
    pub quiet: f64,
    /// What the system asks for.
    pub calm: bool,
    pub away: bool,
    /// Something outside the place changed: it has to be drawn in any case.
    pub stale: bool,
    /// Sounds, taps and the text to keep are put here.
    pub output: Output,
    /// `Game::link`.
    pub link: Option<&'static str>,
    /// `Input::Service`.
    pub service: Option<(Service, Player)>,
    /// `Game::asks`.
    pub asks: Vec<String>,
    /// `Game::time`.
    pub now: f64,
    /// `Game::took`.
    pub took: Option<f64>,
    /// What lies outside belongs to somebody else: `Game::stranger`.
    pub stranger: bool,
    /// `Game::tester`.
    pub tester: bool,
    /// The player's own save, while that of the test menu is open.
    pub own: Option<test::Own>,
    /// A save from outside that waits for `Game::join`.
    pub comes: Option<String>,
    /// The test menu wants this said first in the next match.
    pub tale: Vec<Page>,
    /// How often something came from outside: who keeps what the save says looks again.
    pub came: u32,
    /// It brought planets that nobody was told of yet.
    pub news: Option<News>,
    /// The campaign, and behind it the free planet that is played.
    pub levels: Vec<Level>,
    /// What stays when the app ends. Whoever changes it puts its text into `output.save`.
    pub save: Save,
    /// The level that was played last, since the app was opened.
    pub last: Option<u32>,
    /// The cloud from which free play was opened.
    pub cloud: Option<usize>,
}

impl Shared {
    pub fn new(saved: Option<&str>) -> Self {
        let levels = campaign();
        let save = Save::read(saved.unwrap_or_default(), &levels);
        let mut new = Self {
            screen: Screen::default(),
            still: false,
            quiet: 0.0,
            calm: false,
            away: false,
            stale: true,
            output: Output::default(),
            link: None,
            service: None,
            asks: Vec::new(),
            now: 0.0,
            took: None,
            stranger: false,
            tester: false,
            own: None,
            comes: None,
            tale: Vec::new(),
            came: 0,
            news: None,
            levels,
            last: save.playing.as_ref().map(Match::level),
            cloud: None,
            save,
        };
        new.save.reach();
        new.set_free(new.last.and_then(Free::of));
        new.levels.extend(new.last.and_then(week::of).map(weekly));
        new.settle();
        new
    }

    /// Whether the way to the map leads to all galaxies this time: once, as soon as the weekly planet is open.
    pub fn shows_week(&mut self) -> bool {
        let is_new = self.free().is_none()
            && self.last.and_then(week::of).is_none()
            && self.save.given().contains(&"free")
            && self.save.heard.insert("week".into());
        if is_new {
            self.output.save = Some(self.save.to_string());
        }
        is_new
    }

    /// The try on the weekly planet gets the screen: the one that is open, else that of today. False: there is none now.
    pub fn go_on_trying(&mut self) -> bool {
        let is_there = self.save.bring(true) || self.save.begin_try(self.now);
        if is_there {
            self.set_free(None);
            self.levels
                .extend(self.save.playing.as_ref().and_then(|game| week::of(game.level())).map(weekly));
            self.output.save = Some(self.save.to_string());
        }
        is_there
    }

    /// The try has ended, or is given up. Its score is handed out.
    pub fn end_try(&mut self) -> Option<Tried> {
        self.save.bring(true);
        let tried = self.save.end_try(self.now)?;
        self.asks.extend(tried.told());
        self.output.save = Some(self.save.to_string());
        Some(tried)
    }

    /// An open try ends with its week, without a score.
    pub fn end_week(&mut self) {
        if self
            .save
            .trial()
            .and_then(|game| week::of(game.level()))
            .is_some_and(|at| at < week::week(self.now))
        {
            self.save.bring(true);
            self.save.playing = None;
            self.output.save = Some(self.save.to_string());
        }
    }

    /// The leaderboard of the weekly planet. Who is not connected is asked first, and led there.
    pub fn open_week(&mut self) -> Option<Go> {
        let is_on = self.save.settings.service == Some(true);
        if is_on {
            self.open(BOARD);
        }
        (!is_on).then_some(Go::Connect(Some(BOARD)))
    }

    /// Opens something that a [`Service`] keeps, and connects the player: he has read what that sends.
    pub fn open(&mut self, what: &str) {
        if self.save.settings.service != Some(true) {
            self.connect(true);
            self.output.save = Some(self.save.to_string());
        }
        self.asks.push(what.into());
    }

    /// Puts this free planet behind the campaign, or none.
    pub fn set_free(&mut self, free: Option<Free>) {
        self.levels.retain(|level| level.id < FREE);
        self.levels.extend(free.map(Free::level));
    }

    /// Whether the other devices of this player follow a new start.
    pub fn leads(&self) -> bool {
        self.save.outside && !self.stranger
    }

    /// As on the first start, but for the settings. Whoever is signed in now is the player from here on: what he has on
    /// other devices has never met this save.
    pub fn anew(&mut self) {
        if std::mem::take(&mut self.stranger) {
            (self.save.outside, self.save.round) = (false, 0);
        }
        self.save.anew();
        self.save.reach();
        self.news = None;
        self.output.save = Some(self.save.to_string());
        self.set_free(None);
        self.last = None;
        self.asks.push("anew".into());
    }

    /// The switch of [`Service`]. Whoever turns it writes the save.
    pub fn connect(&mut self, on: bool) {
        self.save.settings.service = Some(on);
        self.asks.push(if on { "on" } else { "off" }.into());
    }

    /// How its keys stand. None: the device has nothing.
    pub fn joined(&self) -> Option<(Service, Joined)> {
        let (service, player) = self.service?;
        let joined = match (self.save.settings.service, player) {
            (Some(true), Player::Own) => Joined::Yes,
            (Some(true), Player::Other) => Joined::Other,
            _ => Joined::No,
        };
        Some((service, joined))
    }

    /// The free planet behind the campaign.
    pub fn free(&self) -> Option<Free> {
        self.levels.last().and_then(|level| Free::of(level.id))
    }

    /// Whether things move, by the setting or, as long as nobody touched it, by the system.
    pub fn motion(&self) -> bool {
        self.save.settings.motion.unwrap_or(!self.calm)
    }

    /// After the system or the player changed the motion, or time went by.
    pub fn settle(&mut self) {
        self.still = !self.motion() || self.quiet >= REST;
    }
}

/// Planets that were won on another device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum News {
    /// Nothing was won here before: a new device.
    First,
    More,
}

impl News {
    /// So many of all planets are won now.
    pub fn count(save: &Save) -> (usize, usize) {
        let all = planets();
        (all.iter().filter(|planet| save.has_won(planet)).count(), all.len())
    }
}

/// Whether the player is connected to a [`Service`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Joined {
    /// Nobody is, or the switch is off. The next tap connects.
    No,
    Yes,
    /// Somebody else is signed in.
    Other,
}

/// `leaderboard-week` of `Game::asks`.
const BOARD: &str = "leaderboard-week";

impl Service {
    /// What goes to whom from the first tap on, who sees it, and how it ends: each in a row of its own.
    pub(crate) fn tells(self) -> String {
        let sends = match self {
            Service::GameCenter => word!("service.apple"),
            Service::PlayGames => word!("service.google"),
        };
        [sends, word!("service.seen"), word!("service.ends")].join("|")
    }

    /// The sign of the leaderboards where they stand alone. Google wants its controller beside whatever leads to it.
    pub(crate) fn board(self) -> &'static str {
        match self {
            Service::GameCenter => "podium",
            Service::PlayGames => "controller",
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Service::GameCenter => word!("key.game-center"),
            Service::PlayGames => word!("key.play-games"),
        }
    }
}

#[derive(Default)]
pub(crate) struct Frame {
    pub fresh: bool,
    /// Seconds until the next frame is wanted. None: not before an input.
    pub next: Option<f64>,
    pub go: Option<Go>,
}

/// Where a place can lead to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Go {
    Title,
    /// Where a planet is chosen.
    Map,
    /// The same, with the planet that comes next near.
    Near,
    /// From the planet that was won to this one and into its match.
    Next {
        level: u32,
        hard: bool,
    },
    /// The same, out from the planet of free play to all galaxies. So many degrees it has turned.
    Far(i32),
    /// A planet without a name.
    Free,
    /// The same, out to all galaxies: the weekly planet is new there.
    All,
    /// The weekly planet, near on the map.
    Week,
    /// The match on it: the try that is open, else that of today.
    Try,
    /// The question before the player is connected, and what opens after a yes. The place it was opened from waits as it is.
    Connect(Option<&'static str>),
    /// The question before a try is given up. The place it was opened from waits as it is.
    GiveUp,
    /// A level from its start, by its number.
    Play {
        level: u32,
        hard: bool,
    },
    /// The match that was left.
    Left,
    /// The guide, at the page of a skill or at the newest one. The place it was opened from waits as it is.
    Guide(Option<Skill>),
    /// Whom one has met and where one was. The pause of the map waits as it is.
    Logbook,
    /// Where coins buy looks. The map waits as it is.
    Store,
    /// What the figures have asked. The map waits as it is.
    Favours,
    /// The settings. The pause they were opened from waits as it is.
    Settings,
    /// The test menu, and how fast the device draws. What they were opened from waits as it is.
    Test,
    Speed,
    /// The list of languages. The settings wait as they are.
    Languages,
    /// The questions before the game starts anew. The settings wait as they are.
    Anew,
    /// The question before all talks come anew. The settings wait as they are.
    Unhear,
    /// To the place that waits, the last one first.
    Back,
}

pub(crate) fn open(go: Go, shared: &Shared) -> Box<dyn Place> {
    match go {
        Go::Title => Box::new(title::Title::new(shared)),
        Go::Free => Box::new(Tabs::new(shared)),
        // A free match leads back to where it was set up.
        Go::All => Box::new(map::Map::all(shared)),
        Go::Week => Box::new(map::Map::week(shared)),
        Go::Map if shared.last.and_then(week::of).is_some() => Box::new(map::Map::week(shared)),
        Go::Map if shared.free().is_some() => Box::new(Tabs::new(shared)),
        // Without a place that waits, as in a scene, back leads to the map.
        Go::Map | Go::Back => Box::new(map::Map::new(shared)),
        Go::Near => Box::new(map::Map::near(shared)),
        Go::Next { level, hard } => Box::new(map::Map::next(shared, level, hard)),
        Go::Far(east) => Box::new(map::Map::far(shared, east)),
        Go::Play { level, hard } => Box::new(play::Play::start(level, hard)),
        Go::Left | Go::Try => Box::new(play::Play::left()),
        Go::Connect(opens) => Box::new(anew::Page::connect(shared, opens)),
        Go::GiveUp => Box::new(anew::Page::give_up(shared)),
        Go::Guide(thing) => Box::new(guide::Guide::at(thing)),
        Go::Logbook => Box::new(logbook::Logbook::default()),
        Go::Store => Box::new(store::Store::default()),
        Go::Favours => Box::new(favours::Favours::new(shared)),
        Go::Settings => Box::new(settings::Page::default()),
        Go::Test => Box::new(test::Test::default()),
        Go::Speed => Box::new(speed::Speed::new()),
        Go::Languages => Box::new(languages::Languages::default()),
        Go::Anew => Box::new(anew::Page::new(shared)),
        Go::Unhear => Box::new(anew::Page::talks()),
    }
}

/// Upright, room for long words below the hexagons beside the star, on a picture so wide. The longest ends 4 before the
/// edge: all hexagons move in as far. Where one at the right reaches the word of the star, that one goes aside, and one at
/// the left moves only as far as there is room.
pub(crate) fn make_room(star: (&mut Area, &str), beside: &mut [(&mut Area, &str)], wide: i32) {
    let middle = |place: &Area| place[0] + place[2] / 2;
    let half = |word: &str| {
        let (first, second) = text::whole(word, key::ALONE);
        (text::width(first, false).max(second.map_or(0, |row| text::width(row, false))) + 1) / 2
    };
    let lacks = |(place, word): &(&mut Area, &str)| half(word) + 4 - middle(place).min(wide - middle(place));
    let far = beside.iter().map(lacks).max().unwrap_or(0).max(0);
    let (star, word) = star;
    let (at, reach) = (middle(star), text::width(word, true) / 2 + 4);
    // First those at the right: the ones at the left keep away from where the star then is.
    beside.sort_by_key(|(place, _)| -middle(place));
    for (place, word) in beside {
        if middle(place) > at {
            place[0] -= far;
            star[0] -= (middle(star) + reach - (middle(place) - half(word))).max(0);
        } else {
            let own = (half(word) + 4 - middle(place)).max(0);
            let room = middle(star) - reach - half(word) - middle(place);
            place[0] += far.min(room.max(own));
        }
    }
}

/// How many main keys there are: the star, and up to two hexagons beside it. In a match a lying picture keeps its lower
/// left corner for the plate, and the hexagon stands above the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Main {
    Match(i32),
    Outside(i32),
}

/// What stands above the main keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Row {
    None,
    /// So many units and bases, `Form::Thing`. No more than [`THINGS`] have a place.
    Things(i32),
    /// So many things that can be bought, `Form::Price`.
    Buys(i32),
    /// So many hexagons with their word, `Form::Beside`: the pause, figures. Upright in so many rows at least.
    /// The last number: from the middle of one to the next it is so far at least. [`comb`] finds both.
    Comb(i32, i32, i32),
}

/// So many things have a place in a row, lying and upright.
pub(crate) const THINGS: [i32; 2] = [5, 6];

/// Where keys and plate stand: left, top, width, height in pixels of the picture.
#[derive(Clone, Debug)]
pub(crate) struct Places {
    /// The last one is the star.
    pub main: Vec<[i32; 4]>,
    pub row: Vec<[i32; 4]>,
    pub plate: [i32; 4],
}

/// The places on the screen of a match and of space: `docs/interface.md`, "Zones". `told`: what stands on the plate. It
/// never moves a key.
pub(crate) fn places(zones: &Zones, main: Main, row: Row, told: &Told) -> Places {
    let Zones { width, height, upright, .. } = *zones;
    // What a finger needs.
    let least = (44.0 / zones.points).ceil() as i32;
    let around = |x: i32, y: i32, wide: i32, high: i32| [x - wide / 2, y - high / 2, wide, high];
    // One with its word below, by the middle of the hexagon. `apart`: from it to the next one.
    let radius = if upright { 23 } else { 19 };
    let named = |x: i32, y: i32, apart: i32| {
        [x - (apart - 2) / 2, y - radius, apart - 2, (2 * radius + key::BELOW).max(least)]
    };
    let (Main::Match(count) | Main::Outside(count)) = main;
    let in_match = matches!(main, Main::Match(_));
    // Nothing lies under the bar at the lower edge of a phone.
    let low = height - (zones.bottom - 20).max(0);
    let mut keys: Vec<_> = (0..count - 1)
        .map(|i| match i {
            _ if !upright && in_match => named(width - 54, low - 196 - 2 * (least - 36).max(0), 54),
            _ if !upright => named(width - 54, low - 106 - i * 60, 54),
            0 => named(34, low - 62, 54),
            _ => named(width - 34, low - 62, 54),
        })
        .collect();
    let star = if upright { [62, low - 92, width - 124, 62] } else { [width - 100, low - 71, 92, 44] };
    keys.push(star);

    // The middle of one of so many side by side.
    let aside = |i: i32, count: i32, step: i32| (2 * i - count + 1) * step / 2;
    let row: Vec<_> = match row {
        Row::None => Vec::new(),
        Row::Things(count) | Row::Buys(count) => {
            let buys = matches!(row, Row::Buys(_));
            let [most, _] = THINGS;
            let count = if buys { count } else { count.min(THINGS[usize::from(upright)]) };
            let (radius, step) = match () {
                () if buys => (32, 61),
                () if count > most || !upright && count == most => (21, 39),
                () => (25, 47),
            };
            // Where a finger needs more, the arc is wider.
            let more = (least + 2 - step).max(0);
            let (high, step) = ((2 * radius).max(least), step + more);
            let place = |i| {
                let far = aside(i, count, step);
                // One thing to buy has room beside the star: in a low window its row would push the plate over the planet.
                if buys && count == 1 && zones.low() && in_match {
                    return around(width - 31, low - 62, step - 2, high);
                }
                if upright {
                    // It bends down a little to both sides.
                    let y = low - if buys { 124 } else { 120 } + far * far / 1400;
                    return around(width / 2 + far, y, (step - 2).min(high), high);
                }
                // On an arc around the lower right corner.
                let round = f64::from(135 + radius + 3 * more);
                // Three to buy leave the upper end to Undo.
                let middle = if buys && count > 2 { 0.75 } else { 0.83 };
                let angle = middle - PI + f64::from(far) / round;
                let [x, y] = [angle.cos() * round, angle.sin() * round].map(|far| far.round() as i32);
                around(width + 6 + x, low + 22 + y, (step - 2).min(high), high)
            };
            (0..count).map(place).collect()
        }
        Row::Comb(count, lines, apart) => {
            // Lying in pairs above the star, or where keys stand there at their left.
            let across = match () {
                () if upright => {
                    let lines = lines.max((count + 3) / 4);
                    (count + lines - 1) / lines
                }
                // In pairs, if they fit one above the other. On the map a head stands above them.
                () if low - 125 - (count - 1) / 2 * 54 >= if in_match { 2 } else { 18 } => 2,
                // A match keeps the planet in the middle, the map can move.
                () if in_match && low - 125 - (count - 1) / 3 * 54 >= 2 => 3,
                () => 4,
            };
            let lines = (count + across - 1) / across;
            let step = 56.min((width - 14) / across).max(apart);
            let named = |x: i32, y| named(x, y, step.min(2 * x.min(width - x)));
            let place = |i| {
                let (line, at) = (i / across, i % across);
                let far = aside(at, across.min(count - line * across), step);
                if upright {
                    return named(width / 2 + far, low - 140 - (lines - 1 - line) * 66);
                }
                let (x, y) = match keys.len() {
                    1 => ((width - 54).min(width - 1 - across * step / 2), low - 106),
                    _ => (width - 104 - across * step / 2, low - 44),
                };
                named(x + far, y - (lines - 1 - line) * 54)
            };
            (0..count).map(place).collect()
        }
    };

    let top = |places: &[[i32; 4]]| places.iter().map(|[_, y, ..]| *y).min();
    let plate = if upright {
        let [wide, high] = told.size(width - 28);
        [(width - wide) / 2, top(&row).unwrap_or(star[1] - 10) - 8 - high, wide, high]
    } else if in_match {
        let [wide, high] = told.size(128);
        [12, height - 12.max(zones.bottom) - high, wide, high]
    } else {
        // Beside the keys, where they leave it no room above them.
        let all = || row.iter().chain(&keys);
        let free = |high: i32| all().all(|[_, y, ..]| 12 + high <= *y);
        // More words make it wider before it stands beside the keys.
        let sizes = [142, 160, 178, 196].map(|most| told.size(most));
        let [wide, high] = sizes.into_iter().find(|[_, high]| free(*high)).unwrap_or(sizes[0]);
        let is_free = free(high);
        let right = if is_free { width - 34 } else { all().map(|[x, ..]| x - 8).min().unwrap_or(width) };
        [right - wide, 8, wide, high]
    };
    Places { main: keys, row, plate }
}

/// Between two words side by side, and where there is no room for it.
pub(crate) const AIR: i32 = 18;
pub(crate) const LEAST: i32 = 12;
/// From a word to the side of the screen upright, and half a hexagon.
pub(crate) const SIDE_FREE: i32 = 6;
pub(crate) const SIDE: i32 = 20;

/// The same with keys whose words are so wide, at best `air` apart. A word stays whole: the keys stand as far apart as two
/// words side by side need, and where a row has no room for that there are two rows with half of them.
pub(crate) fn comb(zones: &Zones, main: Main, words: &[i32], air: i32, told: &Told) -> Places {
    let placed = |lines, apart| places(zones, main, Row::Comb(words.len() as i32, lines, apart), told);
    let apart = |lines| {
        let row = placed(lines, 0).row;
        let beside = (1..words.len()).filter(|i| row[i - 1][1] == row[*i][1]);
        let pair = beside.map(|i| (words[i - 1] + words[i] + 1) / 2).max().unwrap_or(0);
        // Upright a row has the whole width, but for half of its first and of its last word.
        let across = row.iter().filter(|[_, y, ..]| *y == row[0][1]).count();
        let ends = words.chunks_exact(across).flat_map(|row| [row[0], row[across - 1]]).max().unwrap_or(0);
        let most = match across as i32 - 1 {
            steps if zones.upright && steps > 0 => (zones.width - 2 * SIDE_FREE - ends.max(2 * SIDE)) / steps,
            _ => i32::MAX,
        };
        // Even, or half a step loses a pixel.
        let apart = (pair + air + 1).min(most) / 2 * 2;
        (apart, apart >= pair + LEAST)
    };
    match [apart(1), apart(2)] {
        [(apart, true), _] => placed(1, apart),
        [_, (apart, _)] => placed(2, apart),
    }
}

/// The picture of a planet that is seen whole, with a third more above it for what stands there.
pub(crate) fn room(size: i32, zones: &Zones) -> Room {
    let above = size / 3;
    let frame = Space {
        width: size as usize,
        height: (size + above) as usize,
        above: above.into(),
        below: 0.,
        point: zones.points.into(),
    };
    Room { x: 0, y: 0, frame }
}

/// A picture that stands still: for scenes of single parts.
pub(crate) struct Still(pub fn(&mut Picture));

impl Place for Still {
    fn input(&mut self, _shared: &mut Shared, _input: Input) {}

    fn frame(&mut self, shared: &mut Shared, _seconds: f64, picture: &mut Picture) -> Frame {
        if shared.stale {
            picture.clear(Tone::Glacier);
            (self.0)(picture);
        }
        Frame { fresh: shared.stale, ..Frame::default() }
    }

    fn controls(&self, _shared: &Shared) -> Vec<Control> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Game, Screen, scenes};

    /// Pictures that are drawn in so many seconds, by a shell that wakes the game when it wants to.
    fn drawn(game: &mut Game, seconds: f64) -> usize {
        let (mut time, mut pictures, mut wait) = (0.0, 0, 0.0);
        while time < seconds {
            let output = game.frame(wait);
            pictures += usize::from(output.fresh);
            let Some(next) = output.next else { break };
            wait = next.clamp(1.0 / 60.0, 0.1);
            time += wait;
        }
        pictures
    }

    fn scene(name: &str) -> Game {
        let mut game = Game::scene(name).unwrap();
        game.input(Input::Screen(Screen { width: 780, height: 1688, density: 2.0, covered: [0.0; 4] }));
        game
    }

    /// Upright and lying phones, one with 260 pixels, one with a point for each pixel, a tablet, a desktop.
    #[test]
    fn every_key_has_room_for_a_finger_and_for_itself() {
        let long = "Stops rank 1 and 2, here and beside it. Eats 1 energy.";
        for (width, height, density, top, bottom) in [
            (780, 1688, 2.0, 47.0, 34.0),
            (1080, 2340, 3.0, 24.0, 12.0),
            (1125, 2436, 3.0, 44.0, 34.0),
            (750, 1334, 2.0, 20.0, 0.0),
            (2532, 1170, 3.0, 0.0, 21.0),
            (1334, 750, 2.0, 0.0, 0.0),
            (1640, 2360, 2.0, 24.0, 20.0),
            (1440, 900, 1.0, 0.0, 0.0),
        ] {
            let zones = Zones::new(&Screen { width, height, density, covered: [top, 0.0, bottom, 0.0] });
            let told = Told { name: "You can win", words: long, ..Told::default() };
            let rows = (1..=9).map(Row::Things).chain((1..=3).map(Row::Buys)).chain([Row::None]);
            let combs = [Main::Match(1), Main::Outside(1), Main::Outside(3)].into_iter();
            let combs = combs.flat_map(|main| [4, 7, 8].map(|count| (main, Row::Comb(count, 1, 0))));
            for (main, row) in [Main::Match(2), Main::Match(1)]
                .into_iter()
                .flat_map(|main| rows.clone().map(move |row| (main, row)))
                .chain([(Main::Outside(3), Row::None)])
                .chain(combs)
            {
                let Places { main: keys, row: more, plate } = places(&zones, main, row, &told);
                let all: Vec<_> = keys.into_iter().chain(more).collect();
                let name = format!("{width} x {height}, {main:?}, {row:?}: {all:?}, {plate:?}");
                for (i, &[x, y, wide, high]) in all.iter().enumerate() {
                    assert!(wide.min(high) as f32 * zones.points >= 44.0, "too small: {name}");
                    assert!(x >= 1 && x + wide < zones.width && y + high <= zones.height - 6, "{name}");
                    for &[u, v, w, h] in all[..i].iter().chain([&plate]) {
                        // On an arc only the empty corners of two places lie over each other.
                        let far =
                            f64::from(2 * u + w - 2 * x - wide).hypot(f64::from(2 * v + h - 2 * y - high));
                        let apart = u >= x + wide + 2
                            || x >= u + w + 2
                            || v >= y + high + 2
                            || y >= v + h + 2
                            || matches!(row, Row::Things(_) | Row::Buys(_))
                                && far >= 1.7 * f64::from(high.min(h));
                        assert!(apart, "one over the other: {name}");
                    }
                }
            }
        }
    }

    /// The second one is the pause with `Einstellungen`.
    #[test]
    fn long_words_get_two_rows_and_stay_whole() {
        let screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };
        let zones = Zones::new(&screen);
        for (words, rows) in [([49, 24, 47, 31], 1), ([87, 24, 47, 31], 2), ([87, 87, 87, 87], 2)] {
            let row = comb(&zones, Main::Match(1), &words, AIR, &Told::default()).row;
            let mut heights: Vec<_> = row.iter().map(|[_, y, ..]| *y).collect();
            heights.dedup();
            assert_eq!(heights.len(), rows, "{words:?}: {row:?}");
            let ends = |i: usize| {
                let middle = row[i][0] + row[i][2] / 2;
                [middle - (words[i] + 1) / 2, middle + words[i] / 2]
            };
            assert!((0..4).all(|i| ends(i)[0] >= SIDE_FREE - 1 && ends(i)[1] < zones.width - 4), "{row:?}");
            let apart = |i: usize| row[i - 1][1] != row[i][1] || ends(i)[0] - ends(i - 1)[1] >= LEAST;
            assert!((1..4).all(apart), "{words:?}: {row:?}");
        }
    }

    #[test]
    fn nobody_touches_a_planet_that_turns_for_ten_minutes() {
        let mut game = scene("free");
        game.frame(20.0);
        assert!(drawn(&mut game, 5.0) > 5, "the planet still turns");
        drawn(&mut game, 6.0);
        assert_eq!(drawn(&mut game, 570.0), 0);
        assert_eq!(game.frame(0.0).next, None, "it sleeps");
        game.input(Input::Hover { x: 1.0, y: 1.0 });
        assert!(drawn(&mut game, 5.0) > 5, "an input wakes it");
        game.input(Input::Away(true));
        let output = game.frame(1.0);
        assert!(!output.fresh && output.next.is_none(), "in the background");
    }

    #[test]
    fn every_scene_goes_to_rest() {
        for name in scenes() {
            let mut game = scene(name);
            game.frame(31.0);
            drawn(&mut game, 10.0);
            assert_eq!(game.frame(0.0).next, None, "{name}");
        }
    }

    #[test]
    fn motion_follows_the_system_until_it_is_touched() {
        let mut game = crate::Game::new(None);
        game.input(Input::Still(true));
        assert!(game.shared.still);
        for (word, still) in [("on", false), ("off", true)] {
            let mut game = crate::Game::new(Some(&format!("motion {word}")));
            assert_eq!(game.shared.still, still);
            game.input(Input::Still(!still));
            assert_eq!(game.shared.still, still);
        }
    }
}
