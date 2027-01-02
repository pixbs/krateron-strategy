//! Favours: small things to do on the way, three at a time, each asked by a figure the player has met. No clock, and
//! nothing is lost by waiting. What they are: `favours.txt`.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

use kit::key::{ALONE, Form, Key as Cap, State as Look, Touch};
use kit::plate::{self, FREE, Told};
use kit::sprite::{Paint, Sheet};
use kit::{Picture, Tone, character, column, text};
use rules::{Command, Cover, Event, Figure, Goal, Mood, Purchase, Rank, Side, Skill, State, TileId, planets};

use crate::match_::PLAYER;
use crate::place::{Frame, Go, Main, Place, Row, Shared, places};
use crate::play::figure::{self, Portrait};
use crate::play::hud::Zones;
use crate::save::Save;
use crate::scenes::Scene;
use crate::settings::with;
use crate::space::{Camera, draw_stars};
use crate::words::{self, word};
use crate::{Control, Input, Key, Sound};

const LIST: &str = include_str!("../favours.txt");
/// So many stand open at a time.
const OPEN: usize = 3;

pub(crate) struct Favour {
    pub id: &'static str,
    pub who: Figure,
    /// What has to be found first, a word of `Level::gives`.
    after: Option<&'static str>,
    /// What is counted, and the least and the most it may be.
    asks: Vec<(&'static str, u32, u32)>,
}

/// How far a favour is. Of two devices the one that is farther counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stand {
    /// It was asked, and sent away so many times.
    Asked(u32),
    /// Done, and no receipt has said it yet.
    Done,
    /// A receipt has said it. The figure still wants to say thanks.
    Told,
    Thanked,
}

/// All of them, in their order. Whoever no level can name yet is left out.
pub(crate) fn all() -> &'static [Favour] {
    static ALL: OnceLock<Vec<Favour>> = OnceLock::new();
    ALL.get_or_init(|| {
        let lines = LIST.lines().filter(|line| !line.is_empty() && !line.starts_with('#'));
        lines.filter_map(Favour::read).collect()
    })
}

impl Favour {
    fn read(line: &'static str) -> Option<Self> {
        let mut words = line.split(' ');
        let (id, who, after) = (words.next()?, words.next()?.parse().ok()?, words.next()?);
        let ask = |ask: &'static str| {
            let Some(at) = ask.find(['<', '>', '=']) else { return (ask, 1, u32::MAX) };
            let (what, number) = ask.split_at(at);
            let sign = number.trim_end_matches(|letter: char| letter.is_ascii_digit());
            let number = number[sign.len()..].parse().expect("a favour asks for a number");
            match sign {
                ">=" => (what, number, u32::MAX),
                "<=" => (what, 0, number),
                _ => (what, number, number),
            }
        };
        let after = Some(after).filter(|after| *after != "-");
        Some(Self { id, who, after, asks: words.map(ask).collect() })
    }

    /// What the figure asks.
    pub fn line(&self) -> &'static str {
        words::seen(&format!("favour.{}", self.id)).expect("each favour has its line")
    }

    pub fn thanks(&self) -> &'static str {
        words::seen(&format!("favour.{}.thanks", self.id)).expect("each favour has its thanks")
    }

    /// Whether the map lets him speak who asks, and, with a save, whether the player has won a planet on which he does.
    fn is_met(&self, save: Option<&Save>) -> bool {
        let speaks = |planet: &&rules::Level| planet.says.iter().any(|say| say.who == self.who);
        planets().iter().filter(speaks).any(|planet| save.is_none_or(|save| save.has_won(planet)))
    }

    /// Whether this was done in a match that stands so now.
    pub fn is_done(&self, deeds: &Deeds, state: &State) -> bool {
        self.asks.iter().all(|(what, least, most)| (*least..=*most).contains(&deeds.count(what, state)))
    }
}

/// How many coins all favours pay that can be asked on this map.
pub(crate) fn coins() -> u32 {
    all().iter().filter(|favour| favour.is_met(None)).count() as u32
}

impl Save {
    fn stand(&self, favour: &Favour) -> Option<Stand> {
        self.favours.get(favour.id).copied()
    }

    /// Whether it was done, and its figure has not said thanks yet.
    pub(crate) fn is_favour_done(&self, favour: &Favour) -> bool {
        matches!(self.stand(favour), Some(Stand::Done | Stand::Told))
    }

    /// All that can be asked now, the next one first. What was asked already keeps its place, whoever is met meanwhile.
    /// What was sent away comes last.
    fn asks(&self) -> Vec<&'static Favour> {
        let (given, found) = (self.given(), self.found());
        let has = |word: &str| {
            given.contains(&word) || word.parse().is_ok_and(|skill: Skill| found.contains(&skill))
        };
        let can = |favour: &&Favour| favour.after.is_none_or(has) && favour.is_met(Some(self));
        let asked = |favour: &Favour| match self.stand(favour) {
            None => Some((0, true)),
            Some(Stand::Asked(sent)) => Some((sent, false)),
            _ => None,
        };
        let mut asks: Vec<_> = all().iter().filter(|favour| asked(favour).is_some()).filter(can).collect();
        asks.sort_by_key(|favour| asked(favour));
        asks
    }

    /// Those that stand open, and before them those that were done and wait for their thanks.
    pub(crate) fn favours(&self) -> Vec<&'static Favour> {
        let done = all().iter().filter(|favour| self.is_favour_done(favour));
        let mut open: Vec<_> = done.collect();
        open.extend(self.asks().into_iter().take(OPEN.saturating_sub(open.len())));
        open
    }

    /// Whether another one would come in the place of one that is sent away.
    pub(crate) fn has_other_favour(&self) -> bool {
        let open = self.favours().into_iter().filter(|favour| !self.is_favour_done(favour));
        self.asks().len() > open.count()
    }

    /// Notes that these three stand open, so that no one of them gives way to somebody who is met later.
    pub(crate) fn ask_favours(&mut self) {
        for favour in self.favours() {
            self.favours.entry(favour.id.into()).or_insert(Stand::Asked(0));
        }
    }

    /// Another one comes in its place.
    pub(crate) fn send_favour(&mut self, favour: &Favour) {
        self.ask_favours();
        if let Some(Stand::Asked(sent)) = self.favours.get_mut(favour.id) {
            *sent += 1;
        }
    }

    /// His thanks were read: the next one takes its place.
    pub(crate) fn thank_favour(&mut self, favour: &Favour) {
        if self.is_favour_done(favour) {
            self.favours.insert(favour.id.into(), Stand::Thanked);
        }
    }

    /// What a match has done by now, by the ids: of these only what stands open counts.
    pub(crate) fn do_favours(&mut self, done: &[&'static str]) {
        for favour in self.favours().into_iter().filter(|favour| done.contains(&favour.id)) {
            let stand = self.favours.entry(favour.id.into()).or_insert(Stand::Done);
            *stand = Stand::Done.max(*stand);
        }
    }

    /// Those that were done since the last receipt: this one says it.
    pub(crate) fn tell_favours(&mut self) -> Vec<&'static Favour> {
        let new: Vec<_> = all().iter().filter(|favour| self.stand(favour) == Some(Stand::Done)).collect();
        for favour in &new {
            self.favours.insert(favour.id.into(), Stand::Told);
        }
        new
    }

    /// The coins that favours have brought.
    pub(crate) fn favour_coins(&self) -> u32 {
        self.favours.values().filter(|stand| **stand >= Stand::Done).count() as u32
    }
}

impl fmt::Display for Stand {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Stand::Asked(sent) => write!(f, "{sent}"),
            Stand::Done => f.write_str("done"),
            Stand::Told => f.write_str("told"),
            Stand::Thanked => f.write_str("thanked"),
        }
    }
}

impl FromStr for Stand {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        Ok(match text {
            "done" => Stand::Done,
            "told" => Stand::Told,
            "thanked" => Stand::Thanked,
            sent => Stand::Asked(sent.parse().map_err(|_| ())?),
        })
    }
}

/// What the player has done in a match. It goes on with each command, and back with each one that is taken back.
#[derive(Clone, Debug, Default)]
pub(crate) struct Deeds {
    /// The rivals of the start.
    rivals: Vec<Side>,
    /// Own turns that are over, and the commands, entered things and uses of Again of the one that runs.
    turns: u32,
    commands: u32,
    struck: u32,
    agains: u32,
    /// Whom it has taken units of.
    called: Vec<Side>,
    /// The most of a turn.
    strike: u32,
    again: u32,
    lines: u32,
    /// The most that stood at one time.
    units: u32,
    fed: u32,
    drills: u32,
    towers: u32,
    /// By side: its units that were taken, and its tiles that were entered.
    taken: [u32; 4],
    entered: [u32; 4],
    /// The turn in which the first of these was.
    attack: Option<u32>,
    bases: u32,
    base_first: bool,
    /// Panels and drills of rivals that were entered.
    raided: u32,
    lost_bases: u32,
    passed: u32,
    idle: u32,
    /// The most units that one move has cut off.
    cut: u32,
    cleared: u32,
    rank_three: u32,
    /// Panels, drills and towers, and of them high ones.
    built: u32,
    high: u32,
    over_water: u32,
    /// By the tile where it stands: how many units one has taken.
    hunters: BTreeMap<TileId, u32>,
    /// The units that have not moved since the first turn.
    stayed: Vec<TileId>,
}

fn own(state: &State) -> impl Iterator<Item = (TileId, &rules::Tile)> {
    state.tiles.iter().enumerate().filter(|(_, tile)| tile.side == Some(PLAYER))
}

fn units(state: &State) -> impl Iterator<Item = (TileId, rules::Unit)> {
    let units = state.tiles.iter().enumerate().filter_map(|(at, tile)| Some((at, tile.unit?)));
    units.filter(|(_, unit)| unit.side == PLAYER)
}

fn covers(state: &State, cover: &[Cover]) -> u32 {
    own(state).filter(|(_, tile)| cover.contains(&tile.cover)).count() as u32
}

impl Deeds {
    pub fn new(state: &State) -> Self {
        let rivals = state.sides.iter().copied().filter(|side| *side != PLAYER).collect();
        let mut new = Self { rivals, stayed: units(state).map(|(at, _)| at).collect(), ..Self::default() };
        new.stands(state);
        new
    }

    /// What stands now may be more than ever.
    fn stands(&mut self, state: &State) {
        self.units = self.units.max(units(state).count() as u32);
        self.drills = self.drills.max(covers(state, &[Cover::Drill]));
        self.towers = self.towers.max(covers(state, &[Cover::Tower, Cover::High]));
        self.stayed.retain(|at| state.tiles[*at].unit.is_some_and(|unit| unit.side == PLAYER));
    }

    /// One more command of any side, and the state after it.
    pub fn add(&mut self, command: Command, events: &[Event], (side, next): (Side, &State)) {
        let lost = |event: &&Event| matches!(event, Event::BaseTaken { side: PLAYER, .. });
        self.lost_bases += events.iter().filter(lost).count() as u32;
        if side == PLAYER {
            self.act(command, events, next);
        }
        self.stands(next);
    }

    fn act(&mut self, command: Command, events: &[Event], next: &State) {
        if command == Command::End {
            let dark = |event: &Event| matches!(event, Event::Dark { unit, .. } if unit.side == PLAYER);
            if !events.iter().any(dark) {
                self.fed = self.fed.max(units(next).count() as u32);
            }
            self.idle += u32::from(self.commands == 0);
            self.turns += 1;
            (self.commands, self.struck, self.agains) = (0, 0, 0);
            self.called.clear();
            return;
        }
        self.commands += 1;
        self.agains += u32::from(matches!(command, Command::Again(_)));
        self.again = self.again.max(self.agains);
        // Whose tile it is that was entered.
        let (mut rival, mut hunted, mut cut) = (None, 0, 0);
        for event in events {
            match event {
                Event::Taken { unit, .. } => {
                    self.taken[unit.side as usize] += 1;
                    self.attack.get_or_insert(self.turns + 1);
                    if !self.called.contains(&unit.side) {
                        self.called.push(unit.side);
                    }
                    (self.struck, hunted) = (self.struck + 1, hunted + 1);
                }
                Event::Claimed { before: Some(side), .. } if *side != PLAYER => {
                    self.entered[*side as usize] += 1;
                    self.attack.get_or_insert(self.turns + 1);
                    rival = Some(*side);
                }
                Event::Cleared { cover: Cover::Spires, .. } => self.cleared += 1,
                Event::Cleared { cover, .. } if rival.is_some() => {
                    self.struck += 1;
                    self.raided += u32::from(matches!(cover, Cover::Panels | Cover::Drill));
                }
                Event::BaseTaken { by: PLAYER, .. } => {
                    self.bases += 1;
                    self.struck += 1;
                    self.base_first |= self.taken == [0; 4];
                }
                Event::Fell { units, side, .. } if *side != PLAYER => cut += units.len() as u32,
                Event::BaseFounded { side: PLAYER, .. } => self.over_water += 1,
                Event::Made { at, what, .. } => match what {
                    Purchase::Unit => {
                        self.hunters.remove(at);
                        if self.turns == 0 {
                            self.stayed.push(*at);
                        }
                    }
                    Purchase::Rank2 | Purchase::Rank3 => {}
                    _ => {
                        self.built += 1;
                        self.high += u32::from(*what == Purchase::High);
                    }
                },
                Event::Ranked { rank: Rank::Three, .. } => self.rank_three += 1,
                _ => {}
            }
        }
        if let Command::Move { from, to } = command {
            let before = self.hunters.remove(&from).unwrap_or(0);
            self.hunters.insert(to, before + hunted);
        }
        self.cut = self.cut.max(cut);
        self.strike = self.strike.max(self.struck);
        self.lines = self.lines.max(self.called.len() as u32);
    }

    /// The turn that has just ended met the goal, and the player goes on.
    pub fn pass(&mut self) {
        self.passed += 1;
    }

    /// A word of `favours.txt`.
    fn count(&self, what: &str, state: &State) -> u32 {
        let sides =
            |list: &[u32; 4]| self.rivals.iter().filter(|side| list[**side as usize] == 0).count() as u32;
        let land = state.tiles.iter().filter(|tile| tile.land).count();
        match what {
            "won" => u32::from(state.winner == Some(PLAYER)),
            // At the start, and those whose land was never entered.
            "rivals" => self.rivals.len() as u32,
            "spared" => sides(&self.entered),
            // The most that stood at one time. Towers of both heights.
            "units" => self.units,
            "drills" => self.drills,
            "towers" => self.towers,
            // At the end of a turn in which none went dark.
            "fed" => self.fed,
            // By one move, in one turn, or by one unit.
            "cut" => self.cut,
            "strike" => self.strike,
            "again" => self.again,
            // Of so many rivals a unit was taken in one turn.
            "lines" => self.lines,
            "hunter" => self.hunters.values().copied().max().unwrap_or(0),
            "taken" => self.taken.iter().sum(),
            "bases" => self.bases,
            "raided" => self.raided,
            "lost-bases" => self.lost_bases,
            // The turn in which the first unit was taken or the first tile of a rival entered.
            "attack" => self.attack.unwrap_or(u32::MAX),
            // Before any unit.
            "base-first" => u32::from(self.base_first),
            "passed" => self.passed,
            "idle" => self.idle,
            "cleared" => self.cleared,
            "rank-three" => self.rank_three,
            "built" => self.built,
            "high" => self.high,
            // Bases that were founded by an own move: only over water there is land of its own.
            "over-water" => self.over_water,
            "stayed" => self.stayed.len() as u32,
            // As it stands now: units and the lowest rank of them, spires on own land, as many panels as drills, the
            // percent of the land, and how many tiles more or fewer than the goal asks.
            "standing" => units(state).count() as u32,
            "lowest" => units(state).map(|(_, unit)| unit.rank as u32).min().unwrap_or(0),
            "own-spires" => covers(state, &[Cover::Spires]),
            "pairs" => {
                let [panels, drills] = [Cover::Panels, Cover::Drill].map(|cover| covers(state, &[cover]));
                if panels == drills { drills } else { 0 }
            }
            "land" => (own(state).count() * 100 / land) as u32,
            "off" => match state.goal {
                Goal::Land { percent, .. } => {
                    own(state).count().abs_diff((percent as usize * land).div_ceil(100)) as u32
                }
                _ => u32::MAX,
            },
            _ => unreachable!("{what} is no word of `favours.txt`"),
        }
    }
}

/// Pictures a second of the star, the night and who stands there.
const BEAT: f64 = 12.;
/// So much of a figure is seen above its plate. The rest is its lower edge.
const ABOVE: i32 = 226;
/// Upright he stands so far over the side of the screen, as in a talk: some drawings end there.
const OVER: i32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    /// Another favour comes in the place of this one.
    Other,
    Next,
    Back,
}

/// Where all stands. It is the same for each of them, so nothing jumps.
struct Plan {
    /// The middle of the head, and the top of its letters. Lying, the page has all the height.
    head: Option<[i32; 2]>,
    plate: column::Place,
    /// The upper left corner of the figure behind the plate.
    figure: [i32; 2],
}

impl Plan {
    fn of(zones: &Zones) -> Self {
        let Zones { width, height, top, upright, .. } = *zones;
        let keys = places(zones, Main::Outside(3), Row::None, &Told::default()).main;
        let left = keys.iter().map(|[x, ..]| *x).min().unwrap_or(width);
        let above = keys.iter().map(|[_, y, ..]| *y).min().unwrap_or(height);
        let x = if upright { 12 } else { character::WIDTH - 20 };
        let wide = if upright { width - 2 * x } else { left - 8 - x };
        let texts = all().iter().flat_map(|favour| [favour.line(), favour.thanks()]);
        let high = texts.map(|words| plate::height(words, wide)).max().unwrap_or(0);
        let y = if upright { above - 8 - high } else { (height - high) / 2 };
        let figure = match upright {
            true => [-OVER, (y - ABOVE).max(top + 30)],
            false => [0, height - character::HEIGHT],
        };
        Self { head: upright.then_some([width / 2, top + 9]), plate: [x, y, wide, high], figure }
    }
}

/// Who wants something: a page for each favour that stands open, as if its figure stood there.
pub(crate) struct Favours {
    open: Vec<&'static Favour>,
    page: usize,
    who: Portrait,
    /// The finger, and the key it came down on.
    finger: Option<(u32, Item)>,
    over: Option<Item>,
    go: Option<Go>,
    /// Seconds since it was opened.
    time: f64,
}

impl Favours {
    pub fn new(shared: &Shared) -> Self {
        Self {
            open: shared.save.favours(),
            page: 0,
            who: Portrait::default(),
            finger: None,
            over: None,
            go: None,
            time: 0.,
        }
    }

    fn now(&self) -> Option<&'static Favour> {
        self.open.get(self.page).copied()
    }

    /// Only what can be done has a key.
    fn keys(&self, save: &Save, zones: &Zones) -> Vec<(Item, column::Place)> {
        let places = places(zones, Main::Outside(3), Row::None, &Told::default()).main;
        let can_send = self.now().is_some_and(|now| !save.is_favour_done(now)) && save.has_other_favour();
        let keys = [(Item::Other, can_send), (Item::Next, self.open.len() > 1), (Item::Back, true)];
        keys.into_iter().zip(places).filter(|((_, on), _)| *on).map(|((item, _), at)| (item, at)).collect()
    }

    fn at(&self, save: &Save, zones: &Zones, (x, y): (i32, i32)) -> Option<Item> {
        let keys = self.keys(save, zones).into_iter();
        let is_there = |(_, [left, top, wide, high]): &(Item, column::Place)| {
            (*left..left + wide).contains(&x) && (*top..top + high).contains(&y)
        };
        keys.into_iter().find(is_there).map(|(item, _)| item)
    }

    fn tap(&mut self, shared: &mut Shared, item: Item) {
        shared.output.sounds.push(Sound::Tap);
        let Some(now) = self.now() else { return self.go = Some(Go::Back) };
        if item == Item::Other {
            shared.save.send_favour(now);
        } else {
            shared.save.thank_favour(now);
        }
        // The next one takes its place, if there is one.
        let open = shared.save.favours();
        if !open.iter().any(|favour| favour.id == now.id) {
            let new = open.into_iter().find(|favour| self.open.iter().all(|one| one.id != favour.id));
            self.open.splice(self.page..=self.page, new);
        }
        match item {
            // Nobody asks for anything more.
            _ if self.open.is_empty() => self.go = Some(Go::Back),
            Item::Other => {}
            Item::Next => self.page = (self.page + 1) % self.open.len(),
            Item::Back => self.go = Some(Go::Back),
        }
        shared.output.save = Some(shared.save.to_string());
        shared.stale = true;
    }

    /// "2 of 3".
    fn count(&self) -> String {
        word!("guide.page", page = self.page + 1, all = self.open.len())
    }

    fn draw(&mut self, shared: &Shared, zones: &Zones, picture: &mut Picture) {
        let (plan, save) = (Plan::of(zones), &shared.save);
        draw_stars(picture, &Camera { at: [0.; 2], zoom: 1. }, self.time);
        let Some(now) = self.now() else { return };
        let is_done = save.is_favour_done(now);
        let [x, y, wide, high] = plan.plate;
        let below = (y + high) as usize * picture.width;
        let night = picture.tones[below..].to_vec();
        let time = (!shared.still).then_some(self.time);
        let mood = if is_done { Mood::Glad } else { Mood::Calm };
        self.who.draw(picture, plan.figure, now.who, Some(mood), time);
        if zones.upright {
            // He ends behind the plate, also where it is lower than he is.
            picture.tones[below..].copy_from_slice(&night);
        }
        if let Some([x, y]) = plan.head {
            text::centred(picture, word!("key.favours"), x, y, true, Tone::Snow);
        }
        plate::bare(picture, plan.plate);
        let (left, top, right) = (x + FREE, y + FREE, x + wide - FREE);
        text::line(picture, figure::name(now.who), left, top, false, Tone::Night);
        let count = self.count();
        let words = if is_done {
            // As on the receipt: a coin, and that it is one more.
            let sign = Sheet::Signs.sprite("coin-flat").expect("the file has this sign");
            let left = right - text::width("+1", false);
            text::line(picture, "+1", left, top, false, Tone::Night);
            let ink = Paint { ink: Some(Tone::Night), ..Paint::default() };
            sign.draw(picture, left - 4 - sign.width, top, ink);
            now.thanks()
        } else {
            text::line(picture, &count, right - text::width(&count, false), top, false, Tone::Shade);
            now.line()
        };
        text::words(picture, words, left, top + text::line_height(false), right - left, Tone::Shade);
        for (item, place) in self.keys(save, zones) {
            let touch = match () {
                () if self.finger.is_some_and(|(_, held)| held == item) => Touch::Pressed,
                () if self.over == Some(item) => Touch::Over,
                () => Touch::None,
            };
            let (sign, word, form, state) = match item {
                Item::Other => ("again", word!("key.other-favour"), Form::Beside, Look::Ready),
                Item::Next => ("play", word!("key.next-page"), Form::Beside, Look::Ready),
                Item::Back => ("", word!("key.back"), Form::Star, Look::Next),
            };
            let ms = self.time * 1000.;
            Cap { sign, word, room: ALONE, form, state, touch, ms, ..Cap::default() }.draw(picture, place);
        }
    }
}

impl Place for Favours {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        let zones = Zones::new(&shared.screen);
        let under = |x, y| self.at(&shared.save, &zones, zones.pixel(x, y));
        let item = match input {
            Input::Press { id, x, y } if self.finger.is_none() => {
                self.finger = under(x, y).map(|item| (id, item));
                self.over = None;
                return;
            }
            Input::Release { id, x, y } => {
                let under = under(x, y);
                let held = self.finger.take_if(|(finger, _)| *finger == id);
                held.map(|(_, item)| item).filter(|item| under == Some(*item))
            }
            Input::Cancel { id } => {
                self.finger.take_if(|(finger, _)| *finger == id);
                return;
            }
            Input::Hover { x, y } => return self.over = under(x, y),
            Input::Key(Key::Back) => Some(Item::Back),
            Input::Key(Key::Left | Key::Right | Key::Accept) if self.open.len() > 1 => Some(Item::Next),
            _ => return,
        };
        if let Some(item) = item {
            self.tap(shared, item);
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let beat = (self.time * BEAT) as u64;
        self.time += if shared.still { 0. } else { seconds };
        let fresh = shared.stale || (self.time * BEAT) as u64 != beat;
        if fresh {
            self.draw(shared, &Zones::new(&shared.screen), picture);
        }
        let next = (!shared.still).then(|| (1. - (self.time * BEAT).fract()) / BEAT + 1e-4);
        Frame { fresh, next, go: self.go.take() }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let name = |item| match item {
            Item::Other => word!("key.other-favour"),
            Item::Next => word!("said.next-page"),
            Item::Back => word!("key.back"),
        };
        let keys = self.keys(&shared.save, &Zones::new(&shared.screen));
        keys.into_iter().map(|(item, place)| Control { name: name(item).into(), place, on: true }).collect()
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn said(&self, shared: &Shared) -> Vec<String> {
        let Some(now) = self.now() else { return Vec::new() };
        let is_done = shared.save.is_favour_done(now);
        let words = if is_done { now.thanks() } else { now.line() };
        let name = words::commas(&[figure::name(now.who), &self.count()]);
        vec![word!("key.favours").into(), name, words.into()]
    }
}

/// A scene: this page after so many planets, and the first of these favours are done.
fn shown(won: usize, done: usize, page: usize) -> Box<dyn Place> {
    let mut shared = crate::map::shown(won, 0);
    for favour in shared.save.favours().into_iter().take(done) {
        shared.save.do_favours(&[favour.id]);
    }
    let new = Favours { page, ..Favours::new(&shared) };
    with(Box::new(new), move |save| *save = Save::read(&shared.save.to_string(), &[]))
}

pub(crate) const SCENES: &[Scene] = &[
    ("favours", || shown(7, 0, 0)),
    ("favours-hood", || shown(7, 0, 2)),
    ("favours-done", || shown(7, 1, 0)),
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use rules::{Level, read_levels};

    use super::*;
    use crate::{Game, Screen};

    /// Red, and up to three rivals who do nothing by themselves. Red wins with the 6 tiles he has.
    const LAND: [&str; 5] = [
        "level 900
planet 2
spread 0
skills rank2 rank3 panels crossing again drill tower high
learnt red rank2 rank3 panels crossing again drill tower high
allow unit
stock red 99 99
stock blue 99 99
red 0 1 3 4 6 9
blue 2 19 20 21 34
red rank2 4
blue rank1 2",
        "",
        "sides red blue
goal land 40 turns 1
land 0-6 8 9 12 19-21 34
base 0 21",
        "sides red yellow blue
goal land 30 turns 1
land 0-6 8 9 12 15 19-24 34
base 0 15 21
yellow 15 22-24",
        "sides red yellow green blue
goal land 27 turns 1
land 0-6 8-10 12 15 19-24 27 28 34
base 0 15 21 28
yellow 15 22-24
green 10 27 28",
    ];

    /// How many sides, the lines that take the place of others, what does it, and what just does not.
    type Case = (&'static str, usize, &'static str, &'static str, &'static str);

    const CASES: [Case; 30] = [
        ("cut-off", 2, "blue 2 8 19 20 21 34|blue rank1 2 8", "move 4 19", "move 4 21"),
        ("base-first", 2, "red rank2 3 4", "move 4 21, move 3 2", "move 3 2, move 4 21"),
        (
            "six-drills",
            2,
            "red 0 1 3 4 6 9 12",
            "drill 1, drill 3, drill 4, drill 6, drill 9, drill 12",
            "drill 1, drill 3, drill 4, drill 6, drill 9",
        ),
        (
            "lose-base",
            2,
            "base 4 21|blue 2 19 21|red rank2 3|blue rank2 2",
            "on, move 2 4, end, move 3 5, end",
            "on, end, move 3 5, end",
        ),
        ("build-nothing", 2, "", "unit 3, end", "panels 3, end"),
        (
            "three-bases",
            4,
            "base 0 10 15 21|red rank2 3 4 9",
            "move 4 21, move 3 15, move 9 10",
            "move 4 21, move 3 15",
        ),
        (
            "one-hunter",
            2,
            "red rank2 3 4|blue rank1 2 19 20",
            "move 4 2, again 2, move 2 19, again 19, move 19 20",
            "move 4 2, again 2, move 2 19, move 3 20",
        ),
        ("sweep-land", 2, "spires 6", "move 4 6, end", "end"),
        ("two-units", 2, "", "unit 3, end", "unit 3, unit 6, end"),
        (
            "three-taken",
            2,
            "red rank2 3 4 6|panels 19",
            "move 4 2, move 3 19, move 6 21",
            "move 4 2, move 3 19, on, end, move 6 21",
        ),
        ("play-on", 2, "", "on, end, on, end, end", "on, end, end"),
        ("no-tower", 2, "", "end", "tower 3, end"),
        ("rank-three", 2, "", "rank 4", "unit 3, on, end, rank 3"),
        ("spare-one", 3, "red rank2 3 4", "move 4 19, end", "move 4 19, move 3 15, end"),
        (
            "ten-fed",
            2,
            "red 0 1 3-6 8 9 12",
            "unit 1, unit 3, unit 5, unit 6, unit 8, unit 9, unit 12, unit 19 0, unit 34 0, end",
            "unit 1, unit 3, unit 5, unit 6, unit 8, unit 9, unit 12, unit 19 0, end",
        ),
        ("stay-put", 2, "", "end", "move 4 3, on, end, move 3 4, end"),
        (
            "second-base",
            2,
            "land 0-6 8 9 12 19-21 27 28 34",
            "move 4 27, on, end, move 27 28",
            "move 4 27, on, end, unit 5 0",
        ),
        (
            "equal-build",
            2,
            "",
            "panels 1, panels 3, drill 6, drill 9, end",
            "panels 1, panels 3, drill 6, end",
        ),
        ("take-none", 2, "", "move 4 19, end", "move 4 2, end"),
        ("again-twice", 2, "", "move 4 3, again 3, move 3 6, again 6", "move 4 3, again 3, move 3 6"),
        (
            "late-attack",
            2,
            "",
            "on, end, on, end, on, end, on, end, on, end, on, end, on, end, move 4 19, end",
            "on, end, on, end, on, end, on, end, on, end, on, end, move 4 19, end",
        ),
        (
            "two-lines",
            3,
            "base 0 21 23|red rank2 3 4|yellow rank1 15",
            "move 4 2, move 3 15",
            "move 4 2, on, end, end, move 3 15",
        ),
        ("high-tower", 2, "", "tower 3, high 3", "tower 3"),
        ("spare-spires", 2, "spires 5", "move 4 19, end", "move 4 5, end"),
        ("three-quarters", 2, "red 0-6 8 9 12|blue 20 21 34|blue rank1 20", "move 4 19, end", "end"),
        ("spare-buildings", 2, "panels 19", "move 4 2, end", "move 4 19, end"),
        ("three-rivals", 4, "", "end", "drill 1"),
        ("exact-tiles", 2, "", "end", "move 4 5, end"),
        ("idle-turn", 2, "", "end", "drill 1, end"),
        ("all-raised", 2, "red rank2 3 4", "end", "unit 1, end"),
    ];

    fn level(sides: usize, changes: &str) -> Level {
        // A unit does not take the place of land.
        let key = |line: &str| {
            let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
            (word.to_owned(), rest.starts_with("rank") && word != "skills")
        };
        let changes: Vec<&str> = changes.split('|').filter(|line| !line.is_empty()).collect();
        let base = [LAND[sides], LAND[0]].into_iter().flat_map(str::lines);
        let stays = base.filter(|line| changes.iter().all(|change| key(change) != key(line)));
        // First what makes the land, then what stands there.
        let mut lines: Vec<&str> = stays.chain(changes.iter().copied()).collect();
        lines.sort_by_key(|line| match key(line) {
            (word, false) if ["level", "planet"].contains(&&*word) => 0,
            (word, false) if ["sides", "land"].contains(&&*word) => 1,
            (word, false) if ["base", "panels", "spires"].contains(&&*word) => 3,
            (_, is_unit) => 2 + 2 * u8::from(is_unit),
        });
        read_levels(&lines.join("\n")).unwrap().remove(0)
    }

    /// The match after these commands, written as in a save, by a player to whom all favours are open.
    fn played(level: &Level, commands: &str) -> Save {
        let commands: String =
            commands.split_terminator(", ").map(|command| format!("{command}\n")).collect();
        Save::read(&format!("map 2\nrules 13\nmatch 900\n{commands}.\n"), std::slice::from_ref(level))
    }

    #[test]
    fn each_has_been_done_once() {
        let known: BTreeSet<_> = all().iter().map(|favour| favour.id).collect();
        for (id, sides, changes, does, not) in CASES {
            if !known.contains(id) {
                continue;
            }
            let level = level(sides, changes);
            for (commands, is_done) in [(does, true), (not, false)] {
                let save = played(&level, commands);
                let game = save.playing.expect("the match is there");
                assert_eq!(game.kept().len(), commands.split(", ").count(), "{id}: {commands}");
                assert_eq!(game.favours().contains(&id), is_done, "{id}: {commands}");
            }
        }
        for favour in all() {
            assert!(CASES.iter().any(|case| case.0 == favour.id), "{} was never done", favour.id);
            assert!(!favour.line().is_empty() && !favour.thanks().is_empty());
        }
    }

    /// So many planets are won.
    fn after(won: usize) -> Save {
        crate::map::shown(won, 0).save
    }

    fn ids(save: &Save) -> Vec<&'static str> {
        save.favours().iter().map(|favour| favour.id).collect()
    }

    #[test]
    fn three_stand_open_and_nobody_met_later_takes_a_place() {
        assert!(ids(&after(0)).is_empty());
        let mut save = after(4);
        assert_eq!(ids(&save), ["cut-off", "base-first", "lose-base"]);
        assert!(!save.has_other_favour(), "nobody else was met");
        save.ask_favours();
        let met = after(8);
        (save.best, save.won) = (met.best, met.won);
        assert_eq!(ids(&save), ["cut-off", "base-first", "lose-base"], "the machine waits");
        assert!(save.has_other_favour());
        save.send_favour(save.favours()[1]);
        assert_eq!(ids(&save), ["cut-off", "lose-base", "six-drills"]);
        // Once all others were asked it comes again.
        for _ in 0..all().len() {
            if ids(&save).contains(&"base-first") {
                return;
            }
            save.send_favour(save.favours()[2]);
        }
        panic!("it never came again");
    }

    #[test]
    fn what_was_done_stays_until_its_thanks_were_read() {
        let level = level(2, "blue 2 8 19 20 21 34|blue rank1 2 8");
        let mut save = after(4);
        let coins = save.coins();
        save.playing = played(&level, "").playing;
        let game = save.playing.as_mut().unwrap();
        game.send(Command::Move { from: 4, to: 19 }).unwrap();
        save.note();
        assert_eq!(save.coins(), coins, "it can still be taken back");
        save.playing.as_mut().unwrap().send(Command::End).unwrap();
        save.note();
        assert_eq!(save.coins(), coins + 1, "a loss takes nothing away");
        let cut = save.favours()[0];
        assert!(cut.id == "cut-off" && save.is_favour_done(cut));
        let mut save = Save::read(&save.to_string(), &[level]);
        assert_eq!(save.tell_favours().len(), 1);
        assert!(save.tell_favours().is_empty(), "one receipt says it");
        assert_eq!(ids(&save)[0], "cut-off");
        save.thank_favour(cut);
        assert_eq!(ids(&save), ["base-first", "lose-base"]);
        assert_eq!(save.coins(), coins + 1);
    }

    #[test]
    fn every_text_fits_its_plate_and_the_plate_its_screen() {
        let screen = |width, height, density, covered| Screen { width, height, density, covered };
        words::in_each(|| {
            for screen in [
                screen(780, 1688, 2., [47., 0., 34., 0.]),
                screen(1688, 780, 2., [0., 47., 21., 47.]),
                screen(585, 745, 1., [0.; 4]),
                screen(520, 740, 2., [0.; 4]),
                screen(1640, 2360, 2., [24., 0., 20., 0.]),
                screen(1440, 900, 1., [0.; 4]),
            ] {
                let zones = Zones::new(&screen);
                let Plan { plate: [x, y, wide, high], .. } = Plan::of(&zones);
                assert!(x >= 0 && y >= zones.top + 90 && x + wide <= zones.width, "{screen:?}: {y}");
                for [left, top, ..] in places(&zones, Main::Outside(3), Row::None, &Told::default()).main {
                    assert!(y + high <= top || x + wide <= left, "{screen:?}");
                }
            }
        });
    }

    /// A tap on Next says thanks for what was done, and the next one has its place when the page comes round.
    #[test]
    fn who_said_thanks_gives_way_to_the_next() {
        let mut game = Game::scene("favours-done").unwrap();
        game.input(Input::Still(true));
        game.frame(0.);
        assert!(game.said().starts_with("Favours\nRing, 1 of 3\nOne tile did it."), "{}", game.said());
        assert!(!game.controls().iter().any(|control| control.name == "Another"));
        for name in ["Next", "Next", "Next"] {
            let at = game.controls().iter().position(|control| control.name.starts_with(name));
            game.input(Input::Control(at.expect("it has a key")));
            game.frame(0.);
        }
        assert!(game.said().starts_with("Favours\nRing, 1 of 3\nWin, and never have"), "{}", game.said());
    }
}
