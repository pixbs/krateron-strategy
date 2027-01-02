//! The settings: all a player can change, behind one key of both pauses. The keys stand on one grid of hexagons.

use kit::column::Place as Area;
use kit::key::{BELOW, Form, Key as Cap, SECOND, State, Touch};
use kit::plate::Told;
use kit::{Picture, Tone, motion, text};

use crate::place::{AIR, Frame, Go, LEAST, Main, Place, Row, Shared, places};
use crate::play::hud::Zones;
use crate::save::{Save, Settings};
use crate::scenes::Scene;
use crate::space::{Camera, draw_stars};
use crate::words::{Named, named, word};
use crate::{Control, Input, Key, Player, Service, Sound};

/// What a shell opens: `Game::link`.
pub(crate) const PRIVACY: &str = "https://krateron.com/privacy";

/// Large letters above the keys, and what is free below them.
const TITLE: i32 = 34;
/// From the head of a group to its hexagons.
const HEAD: i32 = 16;
/// The version.
const FOOT: i32 = 9;
/// Free between two rows, and above the version.
const GAP: [i32; 2] = [8, 16];
/// A hexagon where there is room, upright and lying.
const HIGH: [i32; 2] = [46, 38];
/// From one key to the next at least: their hexagons do not touch, and a finger has room.
const APART: i32 = 56;
/// Between two words side by side, however long they are.
const WORDS: i32 = 6;
/// Pictures a second of the star and the night.
const BEAT: f64 = 12.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Sound,
    Music,
    Motion,
    Rival,
    /// The camera goes along with the rivals.
    Follow,
    /// North comes up again, or the planet is a free ball.
    North,
    Language,
    /// Once, or at every visit.
    Talks,
    /// Everything counts as not heard.
    Unhear,
    /// Connected or not.
    Service(Service),
    /// All that was won goes.
    Anew,
    /// Out to the privacy policy, in the browser of the system.
    Privacy,
    Back,
}

/// What stands under one head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
    Picture,
    Words,
    Game,
    About,
}

/// Below all keys.
fn version() -> String {
    format!("{} {}", word!("key.title"), env!("CARGO_PKG_VERSION"))
}

/// A row, and how many half steps to the right of the first key. In the next row all stand half a step beside.
type Cell = [i32; 2];

/// A key and its places on the grid, upright and lying.
type Seat = (Item, Group, [Cell; 2]);

/// All keys but the star as Tab goes through them.
const KEYS: [Seat; 11] = [
    (Item::Sound, Group::Picture, [[0, 0], [0, 1]]),
    (Item::Music, Group::Picture, [[0, 2], [0, 3]]),
    (Item::Motion, Group::Picture, [[0, 4], [0, 5]]),
    (Item::Language, Group::Words, [[1, 1], [0, 9]]),
    (Item::Talks, Group::Words, [[1, 3], [0, 11]]),
    (Item::Unhear, Group::Words, [[1, 5], [0, 13]]),
    (Item::Rival, Group::Game, [[2, 0], [1, 0]]),
    (Item::Follow, Group::Game, [[2, 2], [1, 2]]),
    (Item::North, Group::Game, [[2, 4], [1, 4]]),
    (Item::Anew, Group::Game, [[2, 6], [1, 6]]),
    (Item::Privacy, Group::About, [[0, 6], [1, 10]]),
];

/// The same on a device with a [`Service`].
fn keys(service: Option<Service>) -> Vec<Seat> {
    let Some(service) = service else { return KEYS.into() };
    let [mut before @ .., privacy] = KEYS;
    // Upright it is the fourth in the row of the words: no room to stand half a key beside.
    before
        .iter_mut()
        .filter(|(_, group, _)| *group == Group::Words)
        .for_each(|(.., [[_, half], _])| *half -= 1);
    let more = [(Item::Service(service), Group::About, [[1, 6], [1, 8]]), privacy];
    before.into_iter().chain(more).collect()
}

impl Group {
    const ALL: [Group; 4] = [Group::Picture, Group::Words, Group::Game, Group::About];

    fn head(self) -> &'static str {
        match self {
            Group::Picture => word!("settings.picture"),
            Group::Words => word!("settings.words"),
            Group::Game => word!("settings.game"),
            Group::About => word!("settings.about"),
        }
    }
}

impl Item {
    fn key(self, shared: &Shared) -> Cap<'static> {
        let settings = &shared.save.settings;
        let (sign, word, on) = match self {
            Item::Sound if settings.sound => ("sound", word!("key.sound"), true),
            Item::Sound => ("sound-off", word!("key.sound"), false),
            Item::Music if settings.music => ("music", word!("key.music"), true),
            Item::Music => ("music-off", word!("key.music"), false),
            Item::Motion if shared.motion() => ("motion", word!("key.motion"), true),
            Item::Motion => ("motion-off", word!("key.motion"), false),
            Item::Rival => match settings.rival {
                ..=1 => ("fast-1", word!("key.speed-1"), true),
                2 => ("fast-2", word!("key.speed-2"), true),
                3.. => ("fast-3", word!("key.speed-3"), true),
            },
            Item::Follow if settings.follow => ("follow", word!("key.follow"), true),
            Item::Follow => ("follow-off", word!("key.follow"), false),
            Item::North => ("north", word!("key.north"), settings.north),
            Item::Language => ("language", word!("key.language"), true),
            Item::Talks if settings.retold => ("talk", word!("key.talks-every"), true),
            Item::Talks => ("talk-once", word!("key.talks-once"), true),
            Item::Unhear => ("anew", word!("key.unhear"), !shared.save.is_unheard()),
            Item::Service(service) if settings.service == Some(true) => ("controller", service.name(), true),
            Item::Service(service) => ("controller-off", service.name(), false),
            Item::Anew => ("again", word!("key.anew"), true),
            Item::Privacy => ("privacy", word!("key.privacy"), true),
            Item::Back => ("", word!("key.back"), true),
        };
        let (form, state) = match self {
            Item::Back => (Form::Star, State::Next),
            _ => (Form::Beside, if on { State::Ready } else { State::Dear }),
        };
        Cap { sign, word, form, state, ..Cap::default() }
    }

    /// For people who do not see whether it is off.
    fn name(self, shared: &Shared) -> String {
        let Cap { word, state, .. } = self.key(shared);
        let what = match self {
            Item::Sound => named!("key.sound"),
            Item::Music => named!("key.music"),
            Item::Motion => named!("key.motion"),
            Item::Follow => named!("key.follow"),
            Item::North => named!("key.north"),
            Item::Service(service) => Named::new("", service.name()),
            Item::Unhear if state == State::Dear => return word!("said.unheard").into(),
            Item::Privacy => return word!("pause.privacy").into(),
            _ => return word.into(),
        };
        if state == State::Dear { word!("said.off", what = what) } else { word!("said.on", what = what) }
    }

    /// The widest word this key can have: no key moves when one is changed.
    fn widest(self) -> &'static str {
        let words: &[&str] = match self {
            Item::Sound => &[word!("key.sound")],
            Item::Music => &[word!("key.music")],
            Item::Motion => &[word!("key.motion")],
            Item::Rival => &[word!("key.speed-1"), word!("key.speed-2"), word!("key.speed-3")],
            Item::Follow => &[word!("key.follow")],
            Item::North => &[word!("key.north")],
            Item::Language => &[word!("key.language")],
            Item::Talks => &[word!("key.talks-once"), word!("key.talks-every")],
            Item::Unhear => &[word!("key.unhear")],
            Item::Service(service) => &[service.name()],
            Item::Anew => &[word!("key.anew")],
            Item::Privacy => &[word!("key.privacy")],
            Item::Back => &[word!("key.back")],
        };
        words.iter().copied().max_by_key(|word| text::width(word, false)).unwrap_or_default()
    }
}

/// A line of letters: its text, its middle and its top.
type Line = (&'static str, [i32; 2]);

struct Plan {
    /// Some words have less than [`WORDS`] between them.
    is_tight: bool,
    /// Where there is room for it.
    title: Option<Line>,
    heads: Vec<Line>,
    /// The middle and the top of the version.
    version: [i32; 2],
    /// The star last. A word that is wider than the room behind its place gets a second row.
    keys: Vec<(Item, Area, i32)>,
}

impl Plan {
    fn of(zones: &Zones, service: Option<(Service, Player)>) -> Self {
        let plan = Self::laid(zones, service, false);
        // Lying, long words get the free places between the groups.
        if plan.is_tight && !zones.upright { Self::laid(zones, service, true) } else { plan }
    }

    fn laid(zones: &Zones, service: Option<(Service, Player)>, close: bool) -> Self {
        let star = places(zones, Main::Outside(1), Row::None, &Told::default()).main[0];
        let lying = usize::from(!zones.upright);
        let seats = keys(service.map(|(service, _)| service));
        let cells: Vec<Cell> = seats.iter().map(|(.., cells)| cells[lying]).collect();
        let nearer = |[row, half]: Cell| {
            let before = cells.iter().filter(|[one, at]| *one == row && *at < half).count() as i32;
            // The star has the end of the lower row, so the upper one stands to the right.
            if close { [row, 2 * before + 1 - row] } else { [row, half] }
        };
        let keys: Vec<_> =
            seats.into_iter().map(|(item, group, cells)| (item, group, nearer(cells[lying]))).collect();
        // Rows, and half steps from the first key to the last.
        let rows = keys.iter().map(|(.., [row, _])| row + 1).max().unwrap_or(0);
        let span = keys.iter().map(|(.., [_, half])| *half).max().unwrap_or(0);
        let wide = |item: Item| text::width(item.widest(), false);
        let beside = |[row, half]: Cell| {
            keys.iter().find(|(.., cell)| *cell == [row, half + 2]).map(|(item, ..)| *item)
        };
        let pairs = || keys.iter().filter_map(|(item, _, cell)| Some((*item, beside(*cell)?)));
        let pair = |(one, other)| (wide(one) + wide(other) + 1) / 2;

        // Lying, the star stands to the right of all, but close only to the right of the lower row.
        let (width, edge) = match () {
            () if zones.upright => (zones.width, 6),
            () if close => (star[0] + 32, 8),
            () => (star[0] + 12, 8),
        };
        // The widest row of a word that is broken in any case.
        let least_row = |item: Item| {
            let (first, second) = text::whole(item.widest(), 0);
            text::width(first, false).max(second.map_or(0, |row| text::width(row, false)))
        };
        // The name of a service takes no room from the others, nor do the words of Start anew.
        let breaks = |item: Item| matches!(item, Item::Service(_) | Item::Anew);
        let of_end = |item: Item| if breaks(item) { least_row(item) } else { wide(item) };
        let end =
            |half| keys.iter().filter(|(.., [_, at])| *at == half).map(|(item, ..)| of_end(*item)).max();
        // Lying the last word has room above the star.
        let last = if zones.upright { end(span) } else { None };
        let ends = end(0).max(last).unwrap_or(0).max(HIGH[lying]);
        let most = (width - 2 * edge - ends) * 2 / span;
        // Even, or half a step loses a pixel.
        let apart = (pairs().map(pair).max().unwrap_or(0) + AIR + 1).max(APART).min(most) / 2 * 2;
        // At the edge of the screen they break in any case.
        let is_edge = |half: i32| half == 0 || zones.upright && half == span;
        let at_edge = || keys.iter().filter(|(.., [_, half])| is_edge(*half)).map(|(item, ..)| *item);
        let names = at_edge().filter(|item| of_end(*item) < wide(*item));
        let apart = names.map(|item| (wide(item) + LEAST - 1) / 2 * 2).fold(apart, i32::min);
        let place = apart - LEAST;
        // Of two words that come too near the wider one breaks.
        let mut near: Vec<Item> = at_edge().filter(|item| of_end(*item) < wide(*item)).collect();
        let widest_row = |item: Item| match text::whole(item.widest(), place) {
            (first, Some(second)) => text::width(first, false).max(text::width(second, false)),
            _ => wide(item),
        };
        // A word that has broken can still be too near for the one on its other side.
        while let Some(item) = pairs().find_map(|(one, other)| {
            let now = |item: Item| if near.contains(&item) { widest_row(item) } else { wide(item) };
            let whole = [one, other].into_iter().filter(|item| !near.contains(item));
            whole.max_by_key(|item| wide(*item)).filter(|_| (now(one) + now(other) + 1) / 2 + LEAST > apart)
        }) {
            near.push(item);
        }
        let is_tight =
            pairs().any(|(one, other)| (least_row(one) + least_row(other) + 1) / 2 + WORDS > apart);
        let room = |item| if near.contains(&item) { place } else { wide(item).max(place) };
        let is_broken = |item| near.contains(&item) && text::whole(item.widest(), place).1.is_some();
        // What the second rows of words above this row take.
        let more = |row: i32| {
            let has_second = |one: &i32| keys.iter().any(|(item, _, [at, _])| at == one && is_broken(*item));
            (0..row).filter(has_second).count() as i32 * SECOND
        };

        let (top, low) = if zones.upright {
            (zones.top + 9, star[1] - 8)
        } else {
            (10, zones.height - zones.bottom.max(10))
        };
        // Where there is no room the title goes, then the hexagons get small.
        let fits = |(high, title): (i32, i32)| {
            let row = HEAD + high + BELOW;
            let free = low - top - title - rows * row - more(rows) - FOOT;
            let gap = free / (rows + i32::from(title > 0));
            (gap >= GAP[0]).then_some((high, title, row, gap.min(GAP[1])))
        };
        let tried = [(HIGH[lying], TITLE), (HIGH[lying], 0), (HIGH[1], TITLE), (HIGH[1], 0)];
        let least = (HIGH[1], 0, HEAD + HIGH[1] + BELOW, 4);
        let (high, title, row, gap) = tried.into_iter().find_map(fits).unwrap_or(least);
        let title_high = if title > 0 { title + gap } else { 0 };
        let from = top + (low - top - title_high - rows * (row + gap) - more(rows) - FOOT) / 2;
        let first = from + title_high;
        let x = |half: i32| (width - span * apart / 2) / 2 + half * apart / 2;
        let y = |line: i32| first + line * (row + gap) + more(line);

        let head = |group: Group| {
            let own = || keys.iter().filter(|(_, one, _)| *one == group).map(|(.., cell)| *cell);
            let [line, left] = own().min()?;
            let [_, right] = own().filter(|[row, _]| *row == line).max()?;
            Some((group.head(), [(x(left) + x(right)) / 2, y(line)]))
        };
        let key = |(item, _, [line, half]): (Item, Group, Cell)| {
            (item, [x(half) - place / 2, y(line) + HEAD, place, high + BELOW], room(item))
        };
        Self {
            is_tight,
            title: (title > 0).then_some((word!("key.settings"), [width / 2, from])),
            heads: Group::ALL.into_iter().filter_map(head).collect(),
            version: [width / 2, y(rows)],
            keys: keys.iter().copied().map(key).chain([(Item::Back, star, 0)]).collect(),
        }
    }

    fn at(&self, (x, y): (i32, i32)) -> Option<Item> {
        let hit = |[left, top, width, height]: Area| {
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        };
        self.keys.iter().find(|(_, place, _)| hit(*place)).map(|(item, ..)| *item)
    }
}

#[derive(Default)]
pub(crate) struct Page {
    /// The finger that is down, its key, and whether it is still there.
    held: Option<(u32, Item, bool)>,
    over: Option<Item>,
    /// The keyboard has put it there, not the pointer.
    focus: bool,
    /// What was changed, and for how many milliseconds.
    changed: Option<(Item, f64)>,
    /// Milliseconds since it was opened.
    ms: f64,
    /// Seconds of the star and the night.
    time: f64,
    go: Option<Go>,
}

impl Page {
    fn tap(&mut self, shared: &mut Shared, item: Item) {
        if item == Item::Unhear && shared.save.is_unheard() {
            return shared.output.sounds.push(Sound::No);
        }
        shared.output.sounds.push(Sound::Tap);
        let still = shared.still;
        let settings = &mut shared.save.settings;
        match item {
            Item::Service(_) if settings.service == Some(true) => shared.connect(false),
            Item::Service(_) => return self.go = Some(Go::Connect(None)),
            Item::Back => return self.go = Some(Go::Back),
            Item::Language => return self.go = Some(Go::Languages),
            Item::Unhear => return self.go = Some(Go::Unhear),
            Item::Anew => return self.go = Some(Go::Anew),
            Item::Privacy => return shared.link = Some(PRIVACY),
            Item::Sound => settings.sound = !settings.sound,
            Item::Music => settings.music = !settings.music,
            Item::Motion => settings.motion = Some(still),
            Item::Talks => settings.retold = !settings.retold,
            Item::Rival => settings.rival = settings.rival % 3 + 1,
            Item::Follow => settings.follow = !settings.follow,
            Item::North => settings.north = !settings.north,
        }
        shared.settle();
        shared.output.save = Some(shared.save.to_string());
        self.changed = Some((item, 0.));
    }

    /// A key flaps.
    fn moves(&self) -> bool {
        self.changed.is_some() || self.ms < motion::FLAP + motion::FLAP_NEXT * (KEYS.len() + 1) as f64
    }

    fn step(&mut self, seconds: f64, still: bool) {
        let ms = if still { f64::INFINITY } else { seconds * 1000. };
        self.ms += ms;
        self.changed =
            self.changed.map(|(item, before)| (item, before + ms)).filter(|(_, ms)| *ms < motion::FLAP);
        self.time += if still { 0. } else { seconds };
    }

    fn draw(&self, shared: &Shared, zones: &Zones, picture: &mut Picture) {
        draw_stars(picture, &Camera { at: [0.; 2], zoom: 1. }, self.time);
        let plan = Plan::of(zones, shared.service);
        if let Some((title, [x, y])) = plan.title {
            text::centred(picture, title, x, y, true, Tone::Snow);
        }
        let [x, y] = plan.version;
        text::centred(picture, &version(), x, y, false, Tone::Glacier);
        for (words, [x, y]) in plan.heads {
            text::centred(picture, words, x, y, false, Tone::Glacier);
        }
        for (i, (item, place, room)) in plan.keys.into_iter().enumerate() {
            let touch = match () {
                () if self.held.is_some_and(|(_, held, on)| on && held == item) => Touch::Pressed,
                () if self.over != Some(item) => Touch::None,
                () if self.focus => Touch::Focus,
                () => Touch::Over,
            };
            let changed = self.changed.filter(|(changed, _)| *changed == item);
            let ms = changed.map_or(self.ms - motion::FLAP_NEXT * i as f64, |(_, ms)| ms);
            Cap { touch, room, ms: self.time * 1000., ..item.key(shared) }.appear(picture, place, ms);
        }
    }
}

impl Place for Page {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        let zones = Zones::new(&shared.screen);
        let service = shared.service;
        let under = |x, y| Plan::of(&zones, service).at(zones.pixel(x, y));
        match input {
            Input::Press { id, x, y } if self.held.is_none() => {
                (self.over, self.held) = (None, under(x, y).map(|item| (id, item, true)));
            }
            Input::Move { id, x, y } => {
                if let Some((finger, item, on)) = &mut self.held
                    && *finger == id
                {
                    *on = under(x, y) == Some(*item);
                }
            }
            Input::Release { id, x, y } => {
                if let Some((_, item, _)) = self.held.take_if(|(finger, ..)| *finger == id)
                    && under(x, y) == Some(item)
                {
                    self.tap(shared, item);
                }
            }
            Input::Cancel { id } => {
                self.held.take_if(|(finger, ..)| *finger == id);
            }
            Input::Hover { x, y } => (self.over, self.focus) = (under(x, y), false),
            Input::Key(Key::Back) => self.tap(shared, Item::Back),
            Input::Key(Key::Next) => {
                let seats = keys(service.map(|(service, _)| service)).into_iter();
                let all = seats.map(|(item, ..)| item).chain([Item::Back]);
                let next = all.skip_while(|item| self.over.is_some_and(|over| over != *item)).nth(1);
                (self.over, self.focus) = (next.filter(|_| self.over.is_some()).or(Some(KEYS[0].0)), true);
            }
            Input::Key(Key::Accept) => {
                if let Some(item) = self.over {
                    self.tap(shared, item);
                }
            }
            _ => {}
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let (moved, beat) = (self.moves(), (self.time * BEAT) as u64);
        self.step(seconds, shared.still);
        let fresh = shared.stale || moved || (self.time * BEAT) as u64 != beat;
        if fresh {
            self.draw(shared, &Zones::new(&shared.screen), picture);
        }
        let next = if self.moves() { 0. } else { (1. - (self.time * BEAT).fract()) / BEAT + 1e-4 };
        Frame { fresh, next: (!shared.still).then_some(next), go: self.go.take() }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let keys = Plan::of(&Zones::new(&shared.screen), shared.service).keys.into_iter();
        keys.map(|(item, place, _)| Control { name: item.name(shared), place, on: true }).collect()
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn said(&self, shared: &Shared) -> Vec<String> {
        let focus = self.over.map_or(String::new(), |item| item.name(shared));
        vec![focus, word!("key.settings").into(), version()]
    }
}

/// What a scene changes.
type Change = Box<dyn FnOnce(&mut Shared)>;

/// A place with another save.
struct Shown {
    place: Box<dyn Place>,
    /// Until the first input.
    change: Option<Change>,
}

impl Place for Shown {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        if let Some(change) = self.change.take() {
            change(shared);
            shared.save.reach();
            shared.settle();
        }
        self.place.input(shared, input);
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        self.place.frame(shared, seconds, picture)
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        self.place.controls(shared)
    }

    fn reword(&mut self, shared: &Shared, again: bool) {
        self.place.reword(shared, again);
    }

    fn brought(&mut self, shared: &mut Shared, came: bool) {
        self.place.brought(shared, came);
    }

    fn goes_back(&self) -> bool {
        self.place.goes_back()
    }

    fn said(&self, shared: &Shared) -> Vec<String> {
        self.place.said(shared)
    }

    #[cfg(test)]
    fn stands(&mut self) -> Option<&mut crate::play::stage::Stage> {
        self.place.stands()
    }
}

/// For a scene.
pub(crate) fn with(place: Box<dyn Place>, change: impl FnOnce(&mut Save) + 'static) -> Box<dyn Place> {
    once(place, |shared| change(&mut shared.save))
}

/// The same with all that the places share.
pub(crate) fn once(place: Box<dyn Place>, change: impl FnOnce(&mut Shared) + 'static) -> Box<dyn Place> {
    Box::new(Shown { place, change: Some(Box::new(change)) })
}

/// The same on a device with this.
pub(crate) fn on(service: Service, player: Player, place: Box<dyn Place>) -> Box<dyn Place> {
    once(place, move |shared| shared.service = Some((service, player)))
}

fn switch(service: Service, switched: bool) -> Box<dyn Place> {
    let page = Box::new(Page { ms: f64::INFINITY, ..Page::default() });
    on(service, Player::Own, with(page, move |save| save.settings.service = Some(switched)))
}

pub(crate) const SCENES: &[Scene] = &[
    ("settings", || Box::new(Page { ms: f64::INFINITY, ..Page::default() })),
    ("settings-off", || {
        let settings = Settings {
            sound: false,
            music: false,
            motion: Some(false),
            rival: 3,
            follow: false,
            north: true,
            language: None,
            retold: true,
            service: None,
        };
        with(Box::new(Page::default()), move |save| save.settings = settings)
    }),
    ("switch", || switch(Service::GameCenter, true)),
    ("switch-off", || switch(Service::GameCenter, false)),
    ("switch-android", || switch(Service::PlayGames, true)),
    ("switch-android-off", || switch(Service::PlayGames, false)),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Game, Screen, words};

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };

    fn screens() -> impl Iterator<Item = Screen> {
        let sizes = [
            (780, 1688, 2.0),
            (1688, 780, 2.0),
            (1080, 2340, 3.0),
            (2532, 1170, 3.0),
            (640, 1136, 2.0),
            (1136, 640, 2.0),
            (585, 745, 1.0),
            (1640, 2360, 2.0),
            (1440, 900, 1.0),
            (1440, 420, 1.0),
        ];
        sizes.into_iter().map(|(width, height, density)| {
            let covered = if height > width { [47.0, 0.0, 34.0, 0.0] } else { [0.0, 0.0, 21.0, 0.0] };
            Screen { width, height, density, covered }
        })
    }

    fn opened(scene: &str, screen: Screen) -> Game {
        let mut game = Game::scene(scene).unwrap();
        // So that the star does not beat.
        game.input(Input::Still(true));
        game.input(Input::Screen(screen));
        game.frame(0.0);
        game
    }

    fn names(game: &Game) -> Vec<String> {
        game.controls().into_iter().map(|control| control.name).collect()
    }

    fn tap(game: &mut Game, name: &str) {
        let at = names(game).iter().position(|one| one.starts_with(name));
        game.input(Input::Control(at.unwrap_or_else(|| panic!("no {name} in {:?}", names(game)))));
        game.frame(0.1);
        game.frame(0.1);
    }

    #[test]
    fn every_setting_changes_with_keys_alone_and_is_kept() {
        let mut game = Game::scene("settings").unwrap();
        let mut press = |key| {
            game.input(Input::Key(key));
            game.frame(0.02).save.unwrap_or_default()
        };
        let mut lines = ["sound on", "music on", "motion system", "rival 1", "follow on", "north off"];
        // So many keys further on, and its line.
        let changed = [
            (1, 0, "sound off"),
            (1, 1, "music off"),
            (1, 2, "motion off"),
            (4, 3, "rival 2"),
            (1, 4, "follow off"),
            (1, 5, "north on"),
        ];
        for (on, at, words) in changed {
            (0..on).for_each(|_| _ = press(Key::Next));
            lines[at] = words;
            assert!(press(Key::Accept).starts_with(&lines.join("\n")), "{words}");
        }
        for words in ["north off", "north on"] {
            lines[5] = words;
            assert!(press(Key::Accept).starts_with(&lines.join("\n")), "{words}");
        }
    }

    #[test]
    fn talks_come_once_until_they_are_wanted_at_every_visit() {
        let mut game = opened("settings", PHONE);
        assert!(!Game::new(Some("sound on\nbest 31 90")).shared.save.settings.retold, "an old save");
        for (now, next, retold) in
            [("Talks once", "Talks each visit", true), ("Talks each visit", "Talks once", false)]
        {
            tap(&mut game, now);
            assert!(names(&game).iter().any(|name| name.starts_with(next)));
            let kept = Game::new(Some(&game.shared.save.to_string())).shared.save.settings;
            assert_eq!((kept, kept.retold), (game.shared.save.settings, retold));
        }
    }

    #[test]
    fn all_talks_come_anew_after_one_question_and_nothing_else_changes() {
        let mut shared = crate::map::bought();
        shared.save.settings = Settings { sound: false, rival: 3, retold: true, ..Settings::default() };
        shared.save.heard = ["start31", "claim", "did-land", "did-drag", "dear"].map(String::from).into();
        crate::match_::begin(&mut shared, 31, false, false);
        // As it is once it was read.
        let before = Game::new(Some(&shared.save.to_string())).shared.save.to_string();
        let mut game = Game::new(Some(&before));
        game.input(Input::Still(true));
        game.input(Input::Screen(PHONE));
        game.lead(Go::Settings);
        game.frame(0.1);
        for (key, left) in [("Back", true), ("Yes", false)] {
            tap(&mut game, "Talks anew");
            assert_eq!(names(&game), ["Yes", "Back"]);
            tap(&mut game, key);
            assert_eq!(game.shared.save.to_string() == before, left);
            assert_eq!(names(&game).contains(&"Talks anew".into()), left);
        }
        assert!(names(&game).contains(&word!("said.unheard").into()));
        let rest = |text: &str| {
            let heard = |line: &&str| {
                ["heard", "told", "unheard", "forgot"].contains(&line.split(' ').next().unwrap())
            };
            text.lines().filter(|line| !heard(line)).map(String::from).collect::<Vec<_>>()
        };
        let after = game.shared.save.to_string();
        assert_eq!(rest(&after), rest(&before));
        // Closed and opened, and nothing left that could come anew.
        let mut game = Game::new(Some(&after));
        assert!(game.shared.save.is_unheard() && game.shared.save.to_string() == after);
        game.lead(Go::Settings);
        game.frame(0.1);
        tap(&mut game, word!("said.unheard"));
        assert!(names(&game).len() > 2 && game.shared.save.to_string() == after);
    }

    #[test]
    fn after_talks_anew_the_key_again_tells_from_the_first_talk() {
        // Before the first command, and after it. Somebody speaks of a skill as the pause opens.
        for moved in [false, true] {
            let mut shared = Shared::new(Some("best 52 90\nheard start52 begin-flint claim ore rival"));
            crate::match_::begin(&mut shared, 52, false, false);
            let mut game = Game::new(Some(&shared.save.to_string()));
            game.input(Input::Still(true));
            game.input(Input::Screen(PHONE));
            game.lead(Go::Left);
            let wait = |game: &mut Game| (0..40).for_each(|_| drop(game.frame(0.1)));
            wait(&mut game);
            let first = &crate::story::pages(
                crate::match_::find(&[], 52).unwrap(),
                "start",
                Default::default(),
                Vec::new(),
            )[0];
            assert!(!game.said().contains(&first.words));
            if moved {
                while names(&game).iter().any(|name| name == word!("said.go-on")) {
                    tap(&mut game, word!("said.go-on"));
                }
                let playing = game.shared.save.playing.as_mut().unwrap();
                let command = rules::legal(playing.state())[0];
                playing.send(command).unwrap();
            }
            for key in ["Pause", "Settings", "Talks anew", "Yes", "Back", "Again"] {
                tap(&mut game, key);
            }
            wait(&mut game);
            assert!(game.said().contains(&first.words), "{moved}: {}", game.said());
        }
    }

    #[test]
    fn sound_and_music_leave_each_other_as_they_are() {
        for (name, left) in [("Sound", [false, true]), ("Music", [true, false])] {
            let mut game = opened("settings", PHONE);
            let at = names(&game).iter().position(|one| one.starts_with(name)).unwrap();
            game.input(Input::Control(at));
            let output = game.frame(0.02);
            assert_eq!((output.sounds.is_empty(), output.song.is_some()), (!left[0], left[1]));
            // Opened again.
            let mut game = Game::new(output.save.as_deref());
            let settings = game.shared.save.settings;
            assert_eq!([settings.sound, settings.music], left);
            assert_eq!(game.frame(0.02).song.is_some(), left[1]);
        }
    }

    #[test]
    fn opened_and_closed_in_a_match_they_change_no_command_and_no_state() {
        for screen in screens() {
            let mut game = opened("pause", screen);
            tap(&mut game, "Play");
            let playing = game.shared.save.playing.as_mut().unwrap();
            let first = rules::legal(playing.state())[0];
            playing.send(first).unwrap();
            tap(&mut game, "Pause");
            let kept = |game: &Game| {
                let playing = game.shared.save.playing.as_ref().unwrap();
                (playing.state().clone(), playing.kept().to_vec())
            };
            let (before, controls, picture) = (kept(&game), names(&game), game.picture().tones.clone());
            assert_eq!(before.1.len(), 1);
            tap(&mut game, "Settings");
            let all = [
                "Sound on",
                "Music on",
                "Motion off",
                "Language",
                "Talks once",
                word!("said.unheard"),
                "Speed 1",
                "Follow rivals on",
                "North up off",
                "Start anew",
                "Privacy policy",
                "Back",
            ];
            assert_eq!(names(&game), all);
            assert!(game.goes_back());
            // Two taps from the pause to the languages, and as many steps back.
            tap(&mut game, "Language");
            assert!(names(&game)[0].starts_with("System language"));
            game.input(Input::Key(Key::Back));
            game.frame(0.1);
            assert_eq!(names(&game), all);
            tap(&mut game, "Back");
            assert_eq!(names(&game), controls);
            assert!(kept(&game) == before && game.picture().tones == picture);
            tap(&mut game, "Settings");
            tap(&mut game, "Speed");
            tap(&mut game, "Back");
            tap(&mut game, "Play");
            assert!(kept(&game) == before && names(&game).contains(&"End turn".into()));
        }
    }

    #[test]
    fn privacy_asks_once_for_its_address_and_changes_nothing() {
        let mut game = opened("pause-map", PHONE);
        let map = names(&game);
        assert_eq!(map, ["Settings", "Guide", "Logbook", "Map"]);
        tap(&mut game, "Settings");
        let (picture, before) = (game.picture().tones.clone(), names(&game));
        let links: Vec<_> = game.controls().iter().map(Control::kind).collect();
        assert_eq!(links, [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1]);
        tap(&mut game, "Privacy");
        assert_eq!((game.link(), game.link()), (Some("https://krateron.com/privacy"), None));
        assert_eq!(game.frame(0.1).save, None);
        assert!(names(&game) == before && game.picture().tones == picture);
        (0..11).for_each(|_| game.input(Input::Key(Key::Next)));
        assert_eq!(game.said(), format!("Privacy policy\nSettings\n{}", version()));
        game.input(Input::Key(Key::Accept));
        assert_eq!(game.link(), Some(PRIVACY));
        game.input(Input::Key(Key::Back));
        game.frame(0.1);
        assert_eq!(names(&game), map);
    }

    #[test]
    fn all_fits_has_air_and_room_for_a_finger() {
        words::in_each(|| {
            let kinds = [
                (false, None),
                (true, None),
                (false, Some(Service::GameCenter)),
                (false, Some(Service::PlayGames)),
            ];
            for (screen, (retold, service)) in screens().flat_map(|screen| kinds.map(|kind| (screen, kind))) {
                let mut shared = Shared::new(None);
                shared.screen = screen;
                shared.service = service.map(|service| (service, Player::Own));
                shared.save.settings.retold = retold;
                let zones = Zones::new(&shared.screen);
                let name = format!("{} x {} in {}", screen.width, screen.height, words::spoken());
                let places: Vec<_> =
                    Plan::of(&zones, shared.service).keys.iter().map(|(_, place, _)| *place).collect();
                for (i, &[x, y, wide, high]) in places.iter().enumerate() {
                    assert!(wide.min(high) as f32 * zones.points >= 44.0, "{name}: {places:?}");
                    let apart =
                        |&[a, b, w, h]: &Area| x + wide <= a || a + w <= x || y + high <= b || b + h <= y;
                    assert!(places[..i].iter().all(apart), "{name}: {places:?}");
                }
                let mut picture = shared.screen.picture();
                let page = Page { ms: f64::INFINITY, ..Page::default() };
                // The star's own word is proven where stars are.
                let mut lines = text::written(|| page.draw(&shared, &zones, &mut picture));
                lines.retain(|(line, _)| line != word!("key.back"));
                // A word is written once more over its own edge.
                lines.dedup_by(|one, other| one.0 == other.0);
                // The made-up language is wider than the narrowest screens.
                if words::spoken() == "long" {
                    continue;
                }
                for (i, (line, [x, y, wide, high])) in lines.iter().enumerate() {
                    let inside = *x >= 4 && x + wide + 4 <= zones.width && *y >= zones.top;
                    assert!(inside && y + high <= zones.height - zones.bottom, "{name}: {line}");
                    let near = |(_, [a, b, w, h]): &(String, [i32; 4])| {
                        x + wide + 6 > *a && a + w + 6 > *x && y + high > *b && b + h > *y
                    };
                    let other = lines[..i].iter().find(|other| near(other));
                    assert!(other.is_none(), "{name}: {line} beside {other:?}");
                }
            }
        });
    }
}
