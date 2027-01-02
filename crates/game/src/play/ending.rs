//! The end of a match: the planet as it is now, and before it a receipt. First whoever has a story line says it.

use std::cmp::Reverse;

use kit::column;
use kit::key::{self, Touch};
use kit::plate::Told;
use kit::sprite::{Paint, Sheet, Sprite};
use kit::{Picture, Tone, motion, shape, text};
use planet::Frame as Free;
use planet::build::marks::Marks;
use planet::build::world::{Looks, Race};
use rules::{
    Command, Cover, FREE, Figure, Goal, Level, Mood, Side, Skill, State, WEEK, galaxies, planets, sky, weekly,
};

use super::everybody::Everybody;
use super::figure::{self, Turns};
use super::hud::Zones;
use super::stage::{Room, Stage};
use super::{line, lost, people, sheet, skills};
use crate::ball;
use crate::favours::{self, Favour};
use crate::free::scenery;
use crate::match_::{EASIER, Match, PLAYER, Scenery, Terms, begin, begin_with, called, find, played};
use crate::place::{Frame, Go, Joined, Main, Place, Row, Shared, make_room, places};
use crate::save::{Save, Win};
use crate::scenes::Scene;
use crate::score::Score;
use crate::sound::Sound;
use crate::space::{cloud_of, of, within};
use crate::story::{self, Page};
use crate::week;
use crate::words::{self, word};
use crate::{Control, Input, Key, Player, Service, controls};

/// From the edges of the receipt to what is printed.
const EDGE: i32 = 16;
/// Between two things, the least where that does not fit, and the most where there is room.
const GAP: i32 = 13;
const TIGHT: i32 = 8;
const LEAST: i32 = 5;
const LOOSE: i32 = 24;
/// From the receipt to the air of the planet, and how far that air reaches, in radii.
const ROOM: i32 = 14;
const AIR: f64 = 1.09;
/// From a sign to its words.
const SIGN: i32 = 20;
/// Letters and figures, small and big.
const SMALL: i32 = 9;
const BIG: i32 = 18;
/// How wide a receipt is where the screen lies, at least.
const WIDE: i32 = 216;
/// Milliseconds until the paper comes, and from one line to the next.
const WAIT: f64 = 700.0;
const LINE: f64 = 400.0;
/// Degrees a second the planet turns by itself.
const TURNS: f64 = 14.0;
/// Seconds between two pictures of the stars and of the sign that a tap goes on.
const BEAT: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Again,
    /// The same match with more ore.
    Easier,
    /// With one more coin, if it was not won so before.
    Hard {
        coin: bool,
    },
    /// Another free planet.
    Other,
    /// Over to this planet, by its `Level::id`, and into its match.
    Next {
        level: u32,
        hard: bool,
    },
    Map,
    /// The leaderboard of the week.
    Board(Service),
    /// The page of what the planet gives.
    Guide(Skill),
}

/// What the match does after an input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ended {
    /// It is for the planet.
    Past,
    Held,
    /// Another match stands in `shared.save.playing`.
    Begun,
    Go(Go),
    Pause,
}

/// One thing on the receipt.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Line {
    /// Whose planet it is.
    Name(String),
    /// What was counted, and what it took.
    Count(String, String),
    Rule,
    Score(u32),
    /// Its sign, name, number and words. What is empty is not there.
    Thing {
        sign: &'static str,
        name: String,
        number: String,
        words: String,
        /// Its page in the guide.
        page: Option<Skill>,
    },
    /// A thing of a side, with its colour in the place of the sign.
    Side(Side, Box<Line>),
}

/// The end of a match.
pub(crate) struct Ending {
    /// `Level::id`.
    level: u32,
    hard: bool,
    /// How it begins again in free play.
    again: Option<Terms>,
    won: bool,
    state: State,
    /// What the receipt says.
    lines: Vec<Line>,
    /// What is said before it, one after the other, and how much of it is over.
    says: Vec<Page>,
    said: usize,
    turns: Turns,
    /// After the last planet of the game: the last picture.
    everybody: Option<Everybody>,
    /// From left to right, the last one is the next step.
    items: Vec<Item>,
    /// Whether the planet has been told.
    told: bool,
    /// Seconds since it began.
    seconds: f64,
    /// Somebody has turned the planet: it stays so.
    touched: bool,
    /// The part of a degree the planet has still to turn.
    part: f64,
    /// Milliseconds since the keys stand, and how many lines were heard.
    ms: f64,
    heard: usize,
    held: Option<(u32, Item, bool)>,
    over: Option<Item>,
}

/// What a planet gives, as its plate shows it.
pub(crate) struct Gift {
    #[allow(dead_code, reason = "the map shows it")]
    pub stands: &'static Sprite,
    /// It is a sign of one tone and no drawing.
    pub is_sign: bool,
    pub name: &'static str,
    pub line: &'static str,
}

fn sprite(sheet: Sheet, name: &str) -> &'static Sprite {
    sheet.sprite(name).expect("the file has this sprite")
}

/// By the word in `Level::gives`. The end gives the last look.
pub(crate) fn gift(word: &str) -> Option<Gift> {
    let thing = |sheet, stands, name, line| {
        let is_sign = matches!(sheet, Sheet::SignsBig);
        Some(Gift { stands: sprite(sheet, stands), is_sign, name, line })
    };
    if let Ok(skill) = word.parse() {
        let (sheet, stands) = match skill {
            Skill::Rank2 => (Sheet::Units, "unit-2"),
            Skill::Rank3 => (Sheet::Units, "unit-3"),
            Skill::Panels => (Sheet::Tiles, "panels"),
            Skill::Crossing => (Sheet::Figures, "skill-crossing"),
            Skill::Again => (Sheet::Figures, "skill-again"),
            Skill::Drill => (Sheet::Tiles, "drill"),
            Skill::Harvest => (Sheet::Figures, "skill-harvest"),
            Skill::Deep => (Sheet::Figures, "skill-deep"),
            Skill::Tower => (Sheet::Figures, "tower"),
            Skill::High => (Sheet::Figures, "high-tower"),
            _ => (Sheet::SignsBig, skills::drawing(skill)),
        };
        return thing(sheet, stands, skills::name(skill).text, skills::line(skill));
    }
    match word {
        "free" => thing(Sheet::Tiles, "plain", word!("gift.free"), word!("gift-text.free")),
        "size6" => thing(Sheet::Tiles, "plain", word!("gift.size-6"), word!("gift-text.size-6")),
        "rivals3" => thing(Sheet::Tiles, "plain", word!("gift.rivals-3"), word!("gift-text.rivals-3")),
        "sharp3" => thing(Sheet::Units, "unit-3", word!("gift.sharp"), word!("gift-text.sharp")),
        "fog" => thing(Sheet::Tiles, "plain", word!("gift.fog"), word!("gift-text.fog")),
        "hold" => thing(Sheet::Tiles, "base", word!("gift.hold"), word!("gift-text.hold")),
        "end" => thing(Sheet::Units, "unit-1", word!("gift.end"), word!("gift-text.end")),
        _ => None,
    }
}

/// The sign of what a planet gives, in one tone.
pub(crate) fn flat(word: &str) -> &'static str {
    match word {
        "end" => "key-rank-1",
        "rank2" => "key-rank-2",
        "rank3" | "sharp3" => "key-rank-3",
        "hold" => "base",
        "panels" => "panels",
        "crossing" => "crossing",
        "again" => "twice",
        "drill" => "drill",
        "harvest" => "harvest",
        "deep" => "deep",
        "tower" => "tower",
        "high" => "high-tower",
        _ => word.parse().map_or("free", skills::drawing),
    }
}

/// Turns as the goal counts them: who holds out for eight wins in the ninth, and that one is not told.
fn held(state: &State, turns: u32) -> u32 {
    match state.goal {
        Goal::Hold(rounds) if turns > rounds => turns - 1,
        _ => turns,
    }
}

/// The rows of the score.
fn counted(state: &State, score: &Score, par: u32) -> [Line; 5] {
    let Score { turns, units, bases, more } = *score;
    // Nothing was taken, nothing stands there: three zeros above the score read as no points.
    let takes = |less: u32| if less > 0 { format!("-{less}") } else { String::new() };
    let early = if more > 0 { format!("+{more}") } else { takes(turns.less) };
    [
        Line::Count(word!("end.turns-of", turns = held(state, turns.count), par = held(state, par)), early),
        Line::Count(word!("end.units-lost-of", units = units.count), takes(units.less)),
        Line::Count(word!("end.bases-lost-of", bases = bases.count), takes(bases.less)),
        Line::Rule,
        Line::Score(score.points()),
    ]
}

/// What would have given more: the row that took most.
fn more(score: &Score, par: u32) -> Option<String> {
    let Score { turns, units, bases, .. } = *score;
    Some(match turns.less.max(units.less).max(bases.less) {
        0 => return None,
        most if most == turns.less => word!("end.more-turns", turns = par),
        most if most == bases.less => word!("end.more-bases").into(),
        _ => word!("end.more-units").into(),
    })
}

/// Why the match is lost, and what to do better: `docs/play.md`, "Who speaks".
fn lesson(game: &Match, winner: Side) -> (String, &'static str) {
    let (state, tally) = (game.state(), game.tally());
    let alive = state.tiles.iter().any(|tile| tile.side == Some(PLAYER) && tile.cover == Cover::Base);
    let why = if state.shut && state.winner.is_some() {
        word!("end.stuck").into()
    } else if alive {
        let (percent, turns) = match state.goal {
            Goal::Land { percent, turns } => (percent, turns),
            // R-VIC-03.
            Goal::Energy(_) | Goal::Ore(_) | Goal::Hold(_) => (60, 3),
        };
        let land = state.tiles.iter().filter(|tile| tile.land).count();
        let wanted = (percent as usize * land).div_ceil(100);
        word!("end.held", side = line::side(state, winner), wanted = wanted, land = land, turns = turns)
    } else {
        // The land that fell with the base belongs to nobody. Who took it stands on the last one that has a side.
        let taken = game.lost().land.iter().rfind(|at| state.tiles[**at].side.is_some());
        let rank = taken.and_then(|at| state.tiles[*at].unit).map_or(2, |unit| unit.rank as u32);
        word!("end.last-base", turn = tally.turns, rank = rank)
    };
    let better = match () {
        () if tally.dark >= 2 => word!("advice.starved"),
        () if !alive => word!("advice.base"),
        () if tally.bought[winner as usize] > tally.bought[PLAYER as usize] => {
            word!("advice.units")
        }
        () if tally.ore >= 5 => word!("advice.ore"),
        () => word!("advice.faster"),
    };
    (why, better)
}

/// Where the receipt lies and what stands on it.
struct Paper {
    x: i32,
    width: i32,
    /// Its lower edge.
    low: i32,
    /// The upper edge of each line, from the first one, and its height.
    lines: Vec<[i32; 2]>,
    /// All of it.
    high: i32,
    /// The middle of the planet beside it and its radius.
    planet: [i32; 3],
}

impl Paper {
    /// How long each line is printed, in lines.
    fn long(high: i32) -> f64 {
        match high {
            ..3 => 0.2,
            3..=30 => 1.0,
            _ => 1.3,
        }
    }

    /// Milliseconds until all is printed.
    fn ends(&self) -> f64 {
        WAIT + LINE * (self.lines.iter().map(|[_, high]| Self::long(*high)).sum::<f64>() + 0.5)
    }

    /// How many lines are there, and how much of the paper.
    fn comes(&self, ms: f64) -> (usize, i32) {
        if ms >= self.ends() {
            return (self.lines.len(), self.high);
        }
        let (mut left, mut count, mut out) = ((ms - WAIT) / LINE, 0, 0.0);
        if left <= 0.0 {
            return (0, 0);
        }
        for [y, high] in &self.lines {
            if left <= 0.0 {
                break;
            }
            count += 1;
            out = f64::from(*y) + f64::from(*high) * (left * 1.6).min(1.0);
            left -= Self::long(*high);
        }
        let below = f64::from(EDGE) * (left * 2.0).clamp(0.0, 1.0);
        (count, (f64::from(EDGE) + out + below) as i32)
    }
}

impl Line {
    fn thing(sign: &'static str, name: &str, words: &str) -> Self {
        Line::Thing { sign, name: name.into(), number: String::new(), words: words.into(), page: None }
    }

    fn high(&self, room: i32) -> i32 {
        let row = text::line_height(false);
        match self {
            Line::Name(name) => {
                let rows = whose(name, room);
                text::step(&rows) * (rows.len() as i32 - 1) + BIG
            }
            Line::Score(_) => BIG,
            Line::Count(..) => SMALL,
            Line::Rule => 1,
            Line::Thing { words, .. } if words.is_empty() => SMALL,
            Line::Thing { sign, name, words, page, .. } => {
                let rows = text::rows(words, room - side(sign) - corner(*page)) * row;
                if name.is_empty() { rows + SMALL - row } else { SMALL + rows }
            }
            Line::Side(_, line) => line.high(room - SIGN),
        }
    }

    /// `lit`: its hexagon is under the finger.
    fn draw(&self, picture: &mut Picture, [x, y, room]: [i32; 3], lit: bool) {
        let mut right = |words: &str, big: bool| {
            text::line(picture, words, x + room - text::width(words, big), y, big, Tone::Night);
        };
        match self {
            Line::Name(name) => {
                let rows = whose(name, room);
                let step = text::step(&rows);
                for (row, name) in (0..).zip(rows) {
                    text::line(picture, &name, x, y + step * row, true, Tone::Night);
                }
            }
            Line::Count(what, less) => {
                right(less, false);
                text::line(picture, what, x, y, false, Tone::Night);
            }
            Line::Rule => picture.fill(x, y, room, 1, Tone::Night),
            Line::Score(score) => {
                right(&score.to_string(), true);
                text::line(picture, word!("end.score"), x, y + 5, false, Tone::Night);
            }
            Line::Thing { sign, name, number, words, page } => {
                right(number, false);
                let left = x + side(sign);
                if !sign.is_empty() {
                    let sign = sprite(Sheet::Signs, sign);
                    let paint = Paint { ink: Some(Tone::Night), ..Paint::default() };
                    sign.draw(picture, x + 6 - sign.width / 2, y + 5 - sign.height / 2, paint);
                }
                text::line(picture, name, left, y, false, Tone::Night);
                if !words.is_empty() {
                    let y = if name.is_empty() { y } else { y + text::line_height(false) };
                    let tone = if sign.is_empty() { Tone::Night } else { Tone::Shade };
                    text::words(picture, words, left, y, room + x - left - corner(*page), tone);
                }
                if page.is_some() {
                    let [face, ink] = if lit {
                        [picture.quiet(Tone::Night), Tone::Night]
                    } else {
                        [Tone::Shade, Tone::Snow]
                    };
                    let (x, y, sign) = (x + room - 8, y + 4, sprite(Sheet::Signs, "guide"));
                    shape::hexagon(picture, [x, y], 10, [face, Tone::Night]);
                    let paint = Paint { ink: Some(ink), ..Paint::default() };
                    sign.draw(picture, x - sign.width / 2, y - sign.height / 2, paint);
                }
            }
            Line::Side(side, line) => {
                shape::hexagon(picture, [x + 6, y + 5], 7, [Tone::side(*side as u8), Tone::Night]);
                line.draw(picture, [x + SIGN, y, room - SIGN], lit);
            }
        }
    }

    fn said(&self) -> String {
        match self {
            Line::Name(name) => words::whole(name),
            Line::Count(what, less) => {
                let less = if less.is_empty() { "0" } else { less.as_str() };
                word!("said.count", what = what.as_str(), less = less)
            }
            Line::Rule => String::new(),
            Line::Score(score) => word!("said.score", score = *score),
            Line::Thing { name, number, words, .. } => {
                words::said(&[name, number, words].map(|part| words::whole(part)))
            }
            Line::Side(_, line) => line.said(),
        }
    }

    /// Only what matters is heard.
    fn sound(&self) -> Option<Sound> {
        match self {
            Line::Name(_) => Some(Sound::Step),
            Line::Score(_) => Some(Sound::Claim(2)),
            Line::Thing { number, .. } if !number.is_empty() => Some(Sound::Claim(4)),
            Line::Thing { name, .. } if !name.is_empty() => Some(Sound::Rank),
            _ => None,
        }
    }
}

/// The name of a planet and whose it is, in one row or, where that is too wide, in two or three.
fn whose(name: &str, room: i32) -> Vec<String> {
    let row = words::whole(name);
    match name.split_once('|').filter(|_| text::width(&row, true) > room) {
        Some((planet, whose)) => {
            let (first, second) = text::broken(planet, room, true);
            let whose = text::split(whose, room, true).into_iter().map(Some);
            [Some(first), second].into_iter().chain(whose).flatten().map(str::to_owned).collect()
        }
        None => vec![row],
    }
}

/// How far the words stand to the right of a sign.
fn side(sign: &str) -> i32 {
    if sign.is_empty() { 0 } else { SIGN }
}

/// How far the words stay away from the hexagon that leads to a page.
fn corner(page: Option<Skill>) -> i32 {
    if page.is_some() { 20 } else { 0 }
}

/// Which galaxies are open, by their names.
fn open(shared: &Shared) -> Vec<&'static str> {
    let is_open = |galaxy: &&rules::Galaxy| shared.save.galaxies_won(galaxy) >= galaxy.needs;
    sky::galaxies().iter().filter(is_open).map(story::galaxy).collect()
}

/// Where the star leads after a win, by `Level::id`, and whether to a second visit: after the first win on a planet to the
/// next one that is open: in this solar system, in this galaxy, in the next one. After a second visit to the next second one.
/// A galaxy of the open sky that has just opened shows itself on the map first.
fn follows(save: &Save, won: u32, hard: bool) -> Option<Item> {
    use rules::sky::{clouds, galaxies, planets};
    let at = planets().iter().position(|planet| planet.id == won)?;
    let item = |planet: usize, hard| Item::Next { level: planets()[planet].id, hard };
    let here = || within(of(at)).filter(|i| *i > at).chain(within(of(at)).filter(|i| *i < at));
    let waits = |i: &usize| {
        let planet = &planets()[*i];
        planet.hard.is_some() && save.has_played(planet) && !save.hard.contains_key(&planet.id)
    };
    let all = (at + 1..planets().len()).chain(0..at);
    if hard && let Some(planet) = here().chain(all).find(waits) {
        return Some(item(planet, true));
    }
    let new = |i: &usize| save.is_open(&planets()[*i]) && !save.has_played(&planets()[*i]);
    // First those of this cloud, then of the clouds behind it, and what was left out before it comes last.
    let other = || {
        let far = |galaxy: &usize| (cloud_of(*galaxy) + clouds().len() - cloud_of(of(at))) % clouds().len();
        let ready = (0..galaxies().len()).filter(|galaxy| within(*galaxy).any(|planet| new(&planet)));
        ready.min_by_key(|galaxy| (far(galaxy), *galaxy)).and_then(|galaxy| within(galaxy).find(new))
    };
    let is_shown =
        |planet: &usize| planets()[*planet].id < sky::SKY || cloud_of(of(*planet)) == cloud_of(of(at));
    here().find(new).or_else(other).filter(is_shown).map(|planet| item(planet, false))
}

/// What a win brought beside its score: what is said of it on the receipt.
#[derive(Default)]
struct Brought {
    /// How the player's buildings looked.
    own: Race,
    /// The coins there are now, and all there can be.
    coins: [u32; 2],
    /// The galaxies that opened.
    opens: Vec<&'static str>,
    /// The end of its story is told.
    tells: bool,
    /// A hard win still gives a coin.
    coin: bool,
    /// Where the star leads, if a planet is left.
    next: Option<Item>,
}

/// Once, as soon as the first galaxy is won and nobody has tapped yet: where achievements can be kept.
fn ring_tells(shared: &mut Shared) -> Option<Page> {
    let (service, _) = shared.service?;
    let is_won = shared.save.has_won_number(galaxies()[0].last());
    let tells =
        is_won && shared.save.settings.service.is_none() && shared.save.heard.insert("service".into());
    tells.then(|| ring_on(service))
}

fn ring_on(service: Service) -> Page {
    Page {
        moment: "win".into(),
        who: Figure::Ring,
        mood: Mood::Calm,
        about: None,
        words: word!("service.ring", service = service.name()),
    }
}

impl Ending {
    fn new(level: &Level, winner: Side, state: State) -> Self {
        let name = word!("end.name", planet = story::name(level), side = controls::whose(&state, winner));
        Self {
            level: level.id,
            hard: false,
            again: None,
            won: winner == PLAYER,
            state,
            lines: vec![Line::Name(name)],
            says: Vec::new(),
            said: 0,
            turns: Turns::default(),
            everybody: None,
            items: Vec::new(),
            told: false,
            seconds: 0.0,
            touched: false,
            part: 0.0,
            ms: 0.0,
            heard: 0,
            held: None,
            over: None,
        }
    }

    /// The end of the match that is played, None as long as nobody has won. A win is saved here.
    pub fn of(shared: &mut Shared) -> Option<Self> {
        let mut new = Self::ended(shared)?;
        let done = shared.save.tell_favours();
        if !done.is_empty() {
            new.pays(&done);
            shared.output.save = Some(shared.save.to_string());
        }
        Some(new)
    }

    /// A row for the favours that the match has done, behind the coins of the planet.
    fn pays(&mut self, done: &[&Favour]) {
        let name = match done {
            [one] => word!("end.favour", who = figure::name(one.who)),
            more => word!("end.favours", favours = more.len()),
        };
        let number = format!("+{}", done.len());
        let line = Line::Thing { sign: "coin-flat", name, number, words: String::new(), page: None };
        let coins = |line: &Line| matches!(line, Line::Score(_) | Line::Thing { sign: "coin-flat", .. });
        let at = self.lines.iter().rposition(coins).map_or(self.lines.len(), |at| at + 1);
        self.lines.insert(at, line);
    }

    fn ended(shared: &mut Shared) -> Option<Self> {
        let game = shared.save.playing.as_ref()?;
        let (winner, hard) = (game.winner()?, game.is_hard());
        let level = find(&shared.levels, game.level())?.clone();
        if game.is_try() {
            return Self::tried(&level, winner, shared);
        }
        if game.is_shared() {
            let new = Self::shared(&level, game, winner);
            shared.save.playing = None;
            shared.output.save = Some(shared.save.to_string());
            shared.output.sounds.push(Sound::Win);
            return Some(new);
        }
        let again = (level.id >= FREE).then(|| game.terms().clone());
        if winner != PLAYER {
            shared.output.sounds.push(Sound::Loss);
            return Some(Self { again, ..Self::lost(&level, game, winner) });
        }
        let (state, looks) = (game.state().clone(), game.scenery().looks);
        let own = looks[PLAYER as usize].buildings;
        let known = match shared.save.unheard {
            Some(_) if level.id < FREE => !shared.save.heard.insert(format!("win{}", level.id)),
            _ => shared.save.has_played(&level),
        };
        let tells = !known || shared.save.retold().is_some();
        let before = open(shared);
        let win = shared.save.win(&level)?;
        let brought = Brought {
            own,
            coins: [shared.save.coins(), shared.save.all_coins()],
            opens: open(shared).into_iter().filter(|title| !before.contains(title)).collect(),
            tells,
            coin: level.id < sky::SKY && !shared.save.hard.contains_key(&level.id),
            next: follows(&shared.save, level.id, hard),
        };
        let more = ring_tells(shared);
        shared.output.save = Some(shared.save.to_string());
        shared.output.sounds.push(Sound::Win);
        let mut new = Self { again, ..Self::won(&level, state, win, hard, brought) };
        if level.gives.as_deref() == Some("end") {
            new.everybody = Everybody::of(&new.state, &new.says, looks);
        }
        new.says.extend(more);
        Some(new)
    }

    /// The end of a try on the weekly planet. It leaves the save, won or not.
    fn tried(level: &Level, winner: Side, shared: &mut Shared) -> Option<Self> {
        let game = shared.save.playing.as_ref()?;
        let (state, why) = (game.state().clone(), lesson(game, winner).0);
        let tried = shared.end_try()?;
        shared.output.sounds.push(if tried.score.is_some() { Sound::Win } else { Sound::Loss });
        let mut new = Self::new(level, winner, state);
        match (&tried.score, level.par) {
            (Some(score), Some(par)) => new.lines.extend(counted(&new.state, score, par)),
            _ => {
                let name = story::name(level);
                new.lines = vec![
                    Line::Name(word!("week.lost", planet = name)),
                    Line::thing("", "", &why),
                    Line::Rule,
                    Line::Score(0),
                ];
            }
        }
        if let Some(best) = tried.best {
            if tried.score.is_some() {
                new.lines.push(Line::Thing {
                    sign: "week",
                    name: word!("week.best-of").into(),
                    number: best.to_string(),
                    words: String::new(),
                    page: None,
                });
            }
            let hours = shared.save.hours(shared.now);
            new.lines.push(Line::thing("again", "", &word!("week.again", hours = hours)));
            let board = shared.joined().filter(|(_, joined)| *joined != Joined::Other);
            new.items.extend(board.map(|(service, _)| Item::Board(service)));
        } else {
            new.lines.push(Line::thing("", "", word!("week.over")));
        }
        new.items.push(Item::Map);
        Some(new)
    }

    /// The end of a match of several people: one receipt for all, and nothing of it is kept.
    fn shared(level: &Level, game: &Match, winner: Side) -> Self {
        let state = game.state();
        let tiles = |side: Side| state.tiles.iter().filter(|tile| tile.side == Some(side)).count();
        let mut sides = state.sides.clone();
        sides.sort_by_key(|side| (*side != winner, Reverse(tiles(*side))));
        let row = |side: Side| {
            let line = Line::Thing {
                sign: "",
                name: line::side(state, side).text.into(),
                number: word!("lost.tiles", tiles = tiles(side)),
                words: word!("end.units-lost-of", units = state.lost[side as usize]),
                page: None,
            };
            Line::Side(called(state, side), Box::new(line))
        };
        let name = Line::Name(word!("end.won", side = line::side(state, winner)));
        Self {
            again: Some(game.terms().clone()),
            won: true,
            lines: [name, Line::Rule].into_iter().chain(sides.into_iter().map(row)).collect(),
            items: vec![Item::Map, Item::Again],
            ..Self::new(level, winner, state.clone())
        }
    }

    fn won(level: &Level, state: State, win: Win, hard: bool, brought: Brought) -> Self {
        let level = played(level, hard);
        // Again is hard already after a hard one.
        let visit = level.hard.is_some().then_some(Item::Hard { coin: brought.coin });
        let items = match brought.next {
            Some(next) => vec![Item::Map, visit.filter(|_| brought.coin).unwrap_or(Item::Again), next],
            None => {
                let other = (level.id >= FREE).then_some(Item::Other);
                [Some(Item::Again), visit, other, Some(Item::Map)].into_iter().flatten().collect()
            }
        };
        let says =
            if brought.tells { story::pages(level, "win", brought.own, Vec::new()) } else { Vec::new() };
        let mut new = Self { hard, items, says, ..Self::new(level, PLAYER, state) };
        let Score { turns, units, bases, .. } = win.score;
        let Some(par) = level.par else {
            // Without a score they are only counted.
            let rows = [
                (word!("end.turns"), turns),
                (word!("end.units-lost"), units),
                (word!("end.bases-lost"), bases),
            ];
            new.lines.extend(rows.map(|(what, row)| Line::Count(what.into(), row.count.to_string())));
            return new;
        };
        new.lines.extend(counted(&new.state, &win.score, par));
        if win.coins > 0 {
            new.lines.push(Line::Thing {
                sign: "coin-flat",
                name: word!("end.coins", coins = win.coins),
                number: word!("end.of-all", now = brought.coins[0], all = brought.coins[1]),
                words: String::new(),
                page: None,
            });
        }
        let with: Vec<String> = win.with.iter().map(Skill::to_string).collect();
        for (word, gift) in
            with.iter().map(String::as_str).chain(win.gives).filter_map(|word| Some((word, gift(word)?)))
        {
            new.lines.push(Line::Thing {
                sign: flat(word),
                name: gift.name.into(),
                number: String::new(),
                words: gift.line.into(),
                page: word.parse().ok(),
            });
        }
        if win.gives == Some("free") {
            new.lines.push(Line::thing("week", word!("week.name"), word!("week.opens")));
        }
        match &brought.opens[..] {
            [] => {}
            [one] => new.lines.push(Line::thing("galaxy", &word!("end.opens", galaxy = *one), "")),
            more => {
                let name = word!("end.open-more", galaxies = more.len());
                new.lines.push(Line::thing(
                    "galaxy",
                    &name,
                    &word!("end.open-names", names = words::commas(more)),
                ));
            }
        }
        // The receipt that opens free play is full without it.
        let tip = more(&win.score, held(&new.state, par)).filter(|_| win.gives != Some("free"));
        new.lines.extend(tip.map(|words| Line::thing("again", "", &words)));
        new
    }

    fn lost(level: &Level, game: &Match, winner: Side) -> Self {
        let (why, better) = lesson(game, winner);
        let mut new = Self {
            hard: game.is_hard(),
            says: story::pages(level, "loss", game.scenery().looks[PLAYER as usize].buildings, Vec::new()),
            items: vec![Item::Map, Item::Easier, Item::Again],
            ..Self::new(level, winner, game.state().clone())
        };
        new.lines.extend([Line::thing("", "", &why), Line::thing("again", "", better)]);
        new
    }

    /// Whether somebody is there and speaks. Then there is neither paper nor key.
    fn speaks(&self) -> bool {
        self.said < self.says.len()
    }

    /// The last picture of the game stands there alone.
    fn rests(&self) -> Option<&Everybody> {
        self.everybody.as_ref().filter(|all| all.is_there((self.said, self.says.len())))
    }

    fn keys(&self, zones: &Zones) -> Vec<[i32; 4]> {
        if let [Item::Board(_), _] = self.items[..] {
            // It stands at the right of the star, as on the screen of the week.
            let mut main = places(zones, Main::Outside(3), Row::None, &Told::default()).main;
            main.remove(0);
            if let [board, star] = &mut main[..]
                && zones.upright
            {
                let words = [Item::Map, self.items[0]].map(|item| item.look().1);
                make_room((star, &words[0]), &mut [(board, &words[1])], zones.width);
            }
            return main;
        }
        places(zones, Main::Outside(self.items.len() as i32), Row::None, &Told::default()).main
    }

    /// So much room the longest row needs that does not break: words at the left, a number at the right.
    fn wide(&self) -> i32 {
        fn wide(line: &Line) -> i32 {
            match line {
                Line::Count(what, less) => text::width(what, false) + SIGN + text::width(less, false),
                Line::Thing { sign, name, number, page, .. } => {
                    let number = if number.is_empty() { 0 } else { SIGN + text::width(number, false) };
                    side(sign) + text::width(name, false) + number.max(corner(*page) + 4)
                }
                Line::Side(_, line) => SIGN + wide(line),
                _ => 0,
            }
        }
        self.lines.iter().map(wide).max().unwrap_or(0)
    }

    /// The receipt and the planet share what the keys leave free.
    fn paper(&self, zones: &Zones) -> Paper {
        let keys = self.keys(zones);
        let least = |side: usize| keys.iter().map(|place| place[side]).min().expect("an end has keys");
        let (left, top) = (least(0), least(1));
        // Lying it goes down to the edge of the screen, and that can be covered.
        let below = if zones.upright { EDGE } else { EDGE.max(zones.bottom + 4) };
        // The lines on a paper of this width, and how high it is.
        let rows = |width: i32, gap: i32| {
            let (mut y, mut lines) = (0, Vec::new());
            for (i, line) in self.lines.iter().enumerate() {
                let high = line.high(width - 2 * EDGE);
                lines.push([y, high]);
                y += high
                    + match (line, self.lines.get(i + 1)) {
                        (Line::Count(..), Some(Line::Count(..))) => text::line_height(false) - SMALL,
                        // The hexagon of its page is higher than the row.
                        (_, Some(Line::Thing { page: Some(_), .. })) => gap.max(TIGHT),
                        _ => gap,
                    };
            }
            (lines, EDGE + y - gap + below)
        };
        let (x, width, low) = if zones.upright {
            (12, zones.width - 24, top - 12)
        } else {
            // A long word moves the star away from the edge.
            let (_, word) = self.items[self.items.len() - 1].look();
            let left = left.min(zones.width - 12 - text::width(&word, false));
            // Wider only for the longest names: they have two rows.
            let Line::Name(name) = &self.lines[0] else { unreachable!("the name comes first") };
            let name = name.split_once('|').map_or(0, |(planet, _)| text::width(planet, true));
            let width = WIDE.max(name.max(self.wide()) + 2 * EDGE);
            // Or where it would be higher than the screen. Half of the picture stays for the planet.
            let most = width.max((left - 10) * 2 / 3);
            let fits = |width: &i32| rows(*width, LEAST).1 <= zones.height - 10;
            let width = (width..most).step_by(12).find(fits).unwrap_or(most);
            (left - 10 - width, width, zones.height)
        };
        let lay = |gap: i32| {
            let (lines, high) = rows(width, gap);
            Paper { x, width, low, lines, high, planet: [0; 3] }
        };
        let fits = |gaps: std::ops::RangeInclusive<i32>, most: i32| {
            let good = gaps.rev().map(lay).find(|paper| paper.high <= most);
            // Closer only where that is of use, or the name would leave the screen.
            let least = lay(LEAST);
            good.unwrap_or_else(|| {
                if least.high <= most && !zones.low() || lay(TIGHT).high >= low { least } else { lay(TIGHT) }
            })
        };
        if !zones.upright {
            let least = zones.height * 98 / 300;
            let radius = (x / 2 - 6).clamp(least, zones.height * 40 / 100);
            let planet = [(x / 2).max(radius + 6), zones.height / 2, radius];
            return Paper { planet, ..fits(TIGHT..=GAP, zones.height - 10) };
        }
        let air = |radius: i32| (f64::from(radius) * AIR).ceil() as i32;
        let all = low - zones.top - 8 - ROOM;
        let beside = |gap: i32| (f64::from(all - lay(gap).high) / 2.0 / AIR) as i32;
        // The gaps get smaller before the planet falls below this.
        let good = zones.width * 3 / 10;
        let radius = beside(GAP).max(beside(TIGHT).min(good)).clamp(good.min(58), zones.width * 4 / 10);
        // A long name takes some of the planet, not of the air around it.
        let small = !zones.low() && lay(LEAST).high > all - 2 * air(radius);
        let radius = if small { beside(LEAST).clamp(32, radius) } else { radius };
        let most = all - 2 * air(radius);
        let paper = fits(TIGHT..=LOOSE, most);
        // Little to print: it stays short, and the planet comes down to it. In a very low window it goes over its foot.
        let y = (low - paper.high - ROOM - air(radius)).max(zones.top + 8 + air(radius));
        // The highest one comes closer to the keys.
        let low = low.max(paper.high.min(low + 8));
        Paper { planet: [zones.width / 2, y, radius], low, ..paper }
    }

    /// All of the picture, so nothing is cut off while the camera goes out. The planet lies in what is left free.
    fn room(&self, zones: &Zones) -> Room {
        let [mut x, y, radius] = self.paper(zones).planet;
        if !zones.upright && !self.says.is_empty() {
            // Whoever speaks stands at the left: the planet goes there when the paper comes.
            let part = (self.ms / WAIT).min(1.0);
            let aside = f64::from(zones.width - radius - 20 - x).max(0.0);
            x += (aside * (1.0 - part * part * (3.0 - 2.0 * part))) as i32;
        }
        // The air and what stands on it need a quarter more.
        let half = radius * 5 / 4;
        let (above, below) = (y - half, zones.height - y - half);
        // As much on both sides of the planet.
        let width = 2 * x.max(zones.width - x);
        let frame = Free {
            width: width as usize,
            height: zones.height as usize,
            above: above.into(),
            below: below.into(),
            point: zones.points.into(),
        };
        let room = Room { x: x - width / 2, y: 0, frame };
        match &self.everybody {
            Some(all) if !self.speaks() => all.room(room, zones, self.ms / WAIT),
            _ => room,
        }
    }

    /// Degrees a second the planet turns by itself: slowly where its land is. 0 from the first touch on.
    fn rolls(&self, still: bool, stage: &Stage) -> f64 {
        if still || self.touched || stage.moves() {
            return 0.0;
        }
        TURNS * (1.0 - 0.8 * stage.away()[0].to_radians().cos())
    }

    /// Goes on by some seconds. True if there is a new picture.
    pub fn step(&mut self, seconds: f64, shared: &mut Shared, stage: &mut Stage) -> bool {
        let (zones, still) = (Zones::new(&shared.screen), shared.still);
        stage.keep_north(shared.save.settings.north);
        let beat = |seconds: f64| (seconds / BEAT) as u64;
        let before = beat(self.seconds);
        self.seconds += seconds;
        let paper = self.paper(&zones);
        let mut fresh = !still && before != beat(self.seconds) || self.ms <= paper.ends();
        if self.speaks() {
            fresh |= self.turns.step(&mut shared.output, seconds, still, &self.says[self.said]);
        } else if self.rests().is_none() {
            self.ms += if still { f64::INFINITY } else { seconds * 1000.0 };
            let (count, _) = paper.comes(self.ms);
            let new = self.lines[self.heard..count.max(self.heard)].iter().rev();
            // With less motion nothing is printed.
            shared.output.sounds.extend(new.filter_map(Line::sound).next().filter(|_| !still));
            self.heard = self.heard.max(count);
        }
        if !self.told {
            stage.show(&self.state, &Marks::default());
            stage.step(0.0, self.room(&zones), still);
            stage.home();
            self.told = true;
        }
        if let Some(all) = &mut self.everybody {
            let told = (self.said, self.says.len());
            fresh |= all.step(seconds, told, &self.state, stage, &mut shared.output.sounds, still);
        }
        self.part += self.rolls(still, stage) * seconds;
        if self.part >= 1.0 {
            // By whole degrees: so there are no more pictures than there is to see.
            stage.turn([self.part.floor(), 0.0]);
            self.part = self.part.fract();
        }
        stage.step(seconds, self.room(&zones), still) || fresh
    }

    /// Seconds until the next step is wanted.
    pub fn next(&self, shared: &Shared, stage: &Stage) -> Option<f64> {
        let still = shared.still;
        let prints = !self.speaks()
            && self.rests().is_none()
            && self.ms <= self.paper(&Zones::new(&shared.screen)).ends();
        let speaks = if self.speaks() { self.turns.next(still) } else { None };
        let beat = (!still).then(|| BEAT - self.seconds % BEAT);
        let rolls = Some(self.rolls(still, stage)).filter(|rolls| *rolls > 0.0);
        let rolls = rolls.map(|rolls| (1.0 - self.part) / rolls);
        // While the lights go on and the last picture stands each picture is another one.
        let lights = !still && self.everybody.as_ref().is_some_and(|all| all.runs(self.said));
        let prints = (prints || lights).then_some(1.0 / 60.0);
        [stage.next(), prints, speaks, beat, rolls].into_iter().flatten().reduce(f64::min)
    }

    /// All but the planet, around it and over it.
    pub fn draw(&mut self, picture: &mut Picture, stage: &Stage, zones: &Zones, still: bool) {
        let seconds = if still { 0.0 } else { self.seconds };
        ball::sky(picture, seconds, |x, y| stage.is_sky([x, y]));
        if let Some(all) = self.everybody.as_ref().filter(|_| !self.speaks()) {
            all.draw_trails(picture, zones, seconds, |x, y| stage.is_sky([x, y]));
        }
        if self.speaks() {
            self.turns.draw(picture, zones, (&self.says, self.said), still);
            return;
        }
        if let Some(all) = self.rests() {
            return all.draw(picture, zones, still);
        }
        self.print(picture, zones);
        let last = self.items.len() - 1;
        for (i, (item, place)) in self.items.iter().zip(self.keys(zones)).enumerate() {
            let touch = match self.held {
                Some((_, held, true)) if *item == held => Touch::Pressed,
                _ if self.over == Some(*item) => Touch::Over,
                _ => Touch::None,
            };
            let state = if i == last { key::State::Next } else { key::State::Ready };
            let (sign, word) = item.look();
            let form = if i == last { key::Form::Star } else { key::Form::Beside };
            let key = key::Key {
                sign,
                room: key::ALONE,
                word: &word,
                form,
                state,
                touch,
                ms: seconds * 1000.0,
                ..Default::default()
            };
            let ms = self.ms - motion::FLAP_NEXT * (last - i) as f64;
            key.appear(picture, place, ms);
        }
    }

    /// As much of the receipt as is printed: it comes up from its lower edge.
    fn print(&self, picture: &mut Picture, zones: &Zones) {
        let paper = self.paper(zones);
        let (Paper { x, width, low, .. }, (count, high)) = (&paper, paper.comes(self.ms));
        let (x, width, low) = (*x, *width, *low);
        let from = low as usize * picture.width;
        let below = picture.tones[from..].to_vec();
        let held = self.held.filter(|(.., on)| *on).map(|(_, item, _)| item);
        let lit = matches!(held.or(self.over), Some(Item::Guide(_)));
        if high > 0 {
            let y = low - high;
            picture.fill(x, y, width, high, Tone::Snow);
            for i in 0..=(width - 1) / 6 {
                picture.fill(x + 6 * i, y, 3, 2, Tone::Night);
            }
            for (line, [top, _]) in self.lines.iter().zip(&paper.lines).take(count) {
                line.draw(picture, [x + EDGE, y + EDGE + top, width - 2 * EDGE], lit);
            }
        }
        picture.tones[from..].copy_from_slice(&below);
        if zones.upright {
            picture.fill(x, low - 1, width, 2, Tone::Shade);
        }
    }

    /// What can be tapped. Nothing as long as somebody speaks.
    fn items(&self, zones: &Zones) -> Vec<(Item, column::Place)> {
        if self.speaks() || self.rests().is_some() {
            return Vec::new();
        }
        let places = self.keys(zones).into_iter().map(|place| column::finger(place, zones.points));
        let mut items: Vec<_> = self.items.iter().copied().zip(places).collect();
        let paper = self.paper(zones);
        for (line, [y, high]) in self.lines.iter().zip(&paper.lines) {
            if let Line::Thing { page: Some(skill), .. } = line {
                let top = paper.low - paper.high + EDGE + y;
                let place = [paper.x + EDGE - 4, top - 6, paper.width - 2 * EDGE + 8, high + 12];
                items.push((Item::Guide(*skill), place));
            }
        }
        items
    }

    pub fn input(&mut self, shared: &mut Shared, input: Input) -> Ended {
        let zones = Zones::new(&shared.screen);
        let ended = self.touch(shared, &zones, input);
        // The finger of the last move lifts here, and the screen may change: that is no touch.
        let touches =
            matches!(input, Input::Press { .. } | Input::Wheel { .. } | Input::Slide { .. } | Input::Key(_));
        self.touched |= ended == Ended::Past && touches;
        ended
    }

    fn touch(&mut self, shared: &mut Shared, zones: &Zones, input: Input) -> Ended {
        let items = self.items(zones);
        let under = |x, y| {
            let (x, y) = zones.pixel(x, y);
            let inside = |&&(_, [left, top, width, height]): &&(Item, column::Place)| {
                (left..left + width).contains(&x) && (top..top + height).contains(&y)
            };
            items.iter().find(inside).map(|(item, _)| *item)
        };
        if matches!(input, Input::Press { .. } | Input::Key(_)) {
            if self.speaks() {
                let skips =
                    matches!(input, Input::Press { x, y, .. } if sheet::is_skip(zones, zones.pixel(x, y)));
                match self.says.get(self.said + 1) {
                    Some(_) if skips => self.said = self.says.len(),
                    _ if self.turns.tells() => self.turns.tell(),
                    Some(next) => {
                        self.turns.go_on(&self.says[self.said], next);
                        self.said += 1;
                    }
                    None => self.said += 1,
                }
                return Ended::Held;
            }
            if self.rests().is_none() && self.ms <= self.paper(zones).ends() {
                // The first tap shows all at once. On a key it does nothing else.
                self.ms = f64::MAX;
                if !matches!(input, Input::Press { x, y, .. } if under(x, y).is_none()) {
                    return Ended::Held;
                }
            }
        }
        if self.rests().is_some()
            && let Some(all) = &mut self.everybody
        {
            // All else is for the planet.
            return if all.input(input, zones) { Ended::Held } else { Ended::Past };
        }
        match input {
            Input::Press { id, x, y } => {
                self.over = None;
                match under(x, y) {
                    Some(item) if self.held.is_none() => self.held = Some((id, item, true)),
                    Some(_) => {}
                    None => {
                        let (Paper { x: left, width, low, high, .. }, (x, y)) =
                            (self.paper(zones), zones.pixel(x, y));
                        let on = (left..left + width).contains(&x) && (low - high..low).contains(&y);
                        return if on { Ended::Held } else { Ended::Past };
                    }
                }
            }
            Input::Move { id, x, y } => match &mut self.held {
                Some((finger, item, on)) if *finger == id => *on = under(x, y) == Some(*item),
                _ => return Ended::Past,
            },
            Input::Release { id, x, y } => match self.held.take_if(|(finger, ..)| *finger == id) {
                Some((_, item, _)) if under(x, y) == Some(item) => return self.tap(shared, item),
                Some(_) => {}
                None => return Ended::Past,
            },
            Input::Cancel { id } => {
                if self.held.take_if(|(finger, ..)| *finger == id).is_none() {
                    return Ended::Past;
                }
            }
            Input::Hover { x, y } => {
                self.over = under(x, y);
                return Ended::Past;
            }
            Input::Key(Key::Next) => {
                let now = items.iter().position(|(item, _)| self.over == Some(*item));
                self.over = Some(items[now.map_or(0, |now| (now + 1) % items.len())].0);
            }
            Input::Key(Key::Accept) => {
                let last = self.items[self.items.len() - 1];
                return self.tap(shared, self.over.unwrap_or(last));
            }
            Input::Key(Key::Back) => {
                // After a try there is no match to come back to.
                return if self.won || self.level >= WEEK { Ended::Go(Go::Map) } else { Ended::Pause };
            }
            _ => return Ended::Past,
        }
        Ended::Held
    }

    fn tap(&mut self, shared: &mut Shared, item: Item) -> Ended {
        shared.output.sounds.push(Sound::Tap);
        let begun = match item {
            Item::Map => false,
            Item::Next { level, hard } => return Ended::Go(Go::Next { level, hard }),
            Item::Board(_) => {
                return shared.open_week().map_or(Ended::Held, Ended::Go);
            }
            Item::Guide(skill) => return Ended::Go(Go::Guide(Some(skill))),
            Item::Other => {
                let next = rules::Free::of(self.level);
                let next = next.map(|free| rules::Free { planet: (free.planet + 1) % 10_000, ..free });
                shared.set_free(next);
                let next = next.zip(self.again.take());
                next.is_some_and(|(next, terms)| begin_with(shared, next.number(), terms))
            }
            Item::Hard { .. } => begin(shared, self.level, true, false),
            Item::Again | Item::Easier if let Some(terms) = self.again.take() => {
                begin_with(shared, self.level, Terms { easier: item == Item::Easier, ..terms })
            }
            Item::Again | Item::Easier => begin(shared, self.level, self.hard, item == Item::Easier),
        };
        if begun { Ended::Begun } else { Ended::Go(Go::Map) }
    }

    /// What has the focus, then all that stands there to read.
    pub fn said(&self, zones: &Zones) -> Vec<String> {
        let now = self.items(zones).iter().position(|(item, _)| self.over == Some(*item));
        let mut said = vec![now.map_or(String::new(), |now| self.controls(zones).swap_remove(now).name)];
        if let Some(say) = self.says.get(self.said) {
            said.extend([
                self.lines[0].said(),
                word!("said.speaks", who = figure::name(say.who), words = say.words.as_str()),
            ]);
        } else {
            said.extend(self.lines.iter().map(Line::said).filter(|line| !line.is_empty()));
        }
        said
    }

    pub fn controls(&self, zones: &Zones) -> Vec<Control> {
        if self.speaks() {
            return sheet::controls(zones, &self.says[self.said..]);
        }
        if let Some(all) = self.rests() {
            return all.controls(zones);
        }
        let items = self.items(zones).into_iter();
        items.map(|(item, place)| Control { name: item.name(), place, on: true }).collect()
    }
}

impl Item {
    fn name(self) -> String {
        match self {
            Item::Easier => word!("said.easier", ore = EASIER),
            Item::Hard { coin: true } => word!("said.hard-coin").into(),
            Item::Other => word!("said.another-planet").into(),
            Item::Next { level, hard: true } => words::commas(&[story::planet(level), word!("key.hard")]),
            _ => self.look().1,
        }
    }

    /// The sign and the word on its key.
    fn look(self) -> (&'static str, String) {
        let (sign, word) = match self {
            Item::Again => ("again", word!("key.again")),
            Item::Easier => return ("again", word!("key.easier", ore = EASIER)),
            Item::Hard { .. } => ("visit", word!("key.hard")),
            Item::Other => ("next", word!("key.next-planet")),
            Item::Map => ("map", word!("key.map")),
            Item::Next { level, .. } => ("", story::planet(level)),
            Item::Board(service) => (service.board(), word!("key.leaderboards")),
            Item::Guide(_) => ("guide", word!("key.guide")),
        };
        (sign, word.into())
    }
}

/// An end nobody has to play up to.
struct Shown {
    make: fn() -> Ending,
    scenery: Scenery,
    end: Option<(Ending, Stage)>,
}

impl Shown {
    fn scene(make: fn() -> Ending) -> Box<dyn Place> {
        Box::new(Shown { make, scenery: Scenery::default(), end: None })
    }

    fn end(&mut self) -> &mut (Ending, Stage) {
        self.end.get_or_insert_with(|| {
            let ending = (self.make)();
            let stage = Stage::of(&ending.state, self.scenery);
            (ending, stage)
        })
    }
}

impl Place for Shown {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        let (ending, stage) = self.end();
        if ending.input(shared, input) == Ended::Past {
            stage.touch(&Zones::new(&shared.screen), input);
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let (ending, stage) = self.end();
        let fresh = ending.step(seconds, shared, stage) || shared.stale;
        if fresh {
            stage.draw(picture);
            ending.draw(picture, stage, &Zones::new(&shared.screen), shared.still);
        }
        Frame { fresh, next: ending.next(shared, stage), go: None::<Go> }
    }

    #[cfg(test)]
    fn stands(&mut self) -> Option<&mut Stage> {
        Some(&mut self.end().1)
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let zones = Zones::new(&shared.screen);
        self.end.as_ref().map_or(Vec::new(), |(ending, _)| ending.controls(&zones))
    }
}

/// Detunata, won in 11 turns with two units lost.
fn detunata(hard: bool, coins: u32, gives: Option<&'static str>, opens: Vec<&'static str>) -> Ending {
    let level = find(planets(), 40).expect("a planet of the map");
    let good = Level { par: Some(9), ..level.clone() };
    let score = Score::new(good.par, 11, 2, 0);
    // What Blue gets when nobody stops him, in the other colour.
    let state = swapped(idle(level).state());
    // As the hard one says it: it has no harder one.
    let good = Level { hard: good.hard.filter(|_| !hard), says: Vec::new(), ..good };
    let next = Some(Item::Next { level: 41, hard });
    let brought =
        Brought { coins: [9, 46], opens, tells: gives.is_some(), coin: !hard, next, own: Race::Basalt };
    Ending::won(&good, state, Win { score, coins, gives, with: Vec::new() }, hard, brought)
}

/// What Blue has is the player's, and the other way round.
fn swapped(state: &State) -> State {
    let mut state = state.clone();
    for tile in &mut state.tiles {
        let sides = [tile.side.as_mut(), tile.unit.as_mut().map(|unit| &mut unit.side)];
        sides
            .into_iter()
            .flatten()
            .for_each(|side| *side = if *side == PLAYER { Side::Blue } else { PLAYER });
    }
    state
}

/// With these lines before it.
fn said(ending: Ending, moment: &str, lines: &[(Figure, Mood, &str)]) -> Ending {
    let say = |&(who, mood, words): &(Figure, Mood, &str)| Page {
        moment: moment.to_owned(),
        who,
        mood,
        about: None,
        words: words.to_owned(),
    };
    Ending { says: lines.iter().map(say).collect(), ..ending }
}

/// A match in which the player does nothing. On every planet that is a loss long before the last turn here.
fn idle(level: &Level) -> Match {
    let mut game = Match::start(level);
    while game.winner().is_none() && game.state().turn < 40 {
        if game.rival().is_none() {
            game.send(Command::End).expect("the turn can always end");
        }
    }
    game
}

/// A win where the match began.
fn quick(level: &Level, gives: Option<&'static str>) -> Ending {
    let coins = if gives.is_some() { level.coins } else { 0 };
    let win = Win { score: Score::new(level.par, 14, 3, 0), coins, gives, with: Vec::new() };
    let brought = Brought { coins: [40, 46], tells: gives.is_some(), coin: true, ..Brought::default() };
    Ending::won(level, level.first.clone(), win, false, brought)
}

/// The last planet of the game: the line that turns the lights on, or the last picture.
fn everybody(rests: bool) -> Ending {
    let level = planets().iter().find(|planet| planet.gives.as_deref() == Some("end"));
    let last = quick(level.expect("the game has an end"), Some("end"));
    let all = Everybody::of(&last.state, &last.says, Looks::default()).expect("somebody turns them on");
    Ending { said: if rests { last.says.len() } else { all.at }, everybody: Some(all), ..last }
}

fn lost(id: u32) -> Ending {
    let level = find(planets(), id).expect("a planet of the map");
    let game = idle(level);
    Ending::lost(level, &game, game.winner().unwrap_or(Side::Blue))
}

/// A try on the weekly planet that ends so much later than it began, won or not.
fn tried(is_won: bool, later: f64) -> Ending {
    let mut shared = Shared::new(None);
    shared.now = week::SHOWN + later;
    (shared.service, shared.save.settings.service) = (Some((Service::GameCenter, Player::Own)), Some(true));
    shared.save.parts.insert("free");
    shared.save.begin_try(week::SHOWN);
    let mut level = weekly(week::week(week::SHOWN));
    let mut game = idle(&level);
    if is_won {
        shared.save.weeks.insert(week::week(week::SHOWN), 118);
        level.first = swapped(game.state());
        (level.first.winner, level.first.lost[PLAYER as usize]) = (Some(PLAYER), 1);
        game = Match::start(&level);
        game.set_turns(level.par.unwrap_or(0) - 2);
    }
    let winner = game.winner().expect("it has ended");
    shared.save.playing = Some(game);
    Ending::tried(&level, winner, &mut shared).expect("a try has ended")
}

pub(crate) const SCENES: &[Scene] = &[
    ("week-won", || Shown::scene(|| tried(true, 0.))),
    ("week-lost", || Shown::scene(|| tried(false, 0.))),
    ("week-over", || Shown::scene(|| tried(true, 7. * 86_400.))),
    ("week-opens", || {
        Shown::scene(|| {
            let mut shared = Shared::new(None);
            for planet in &planets()[..6] {
                shared.save.best.insert(planet.id, 90);
            }
            let mut level = find(planets(), 49).expect("a planet of the map").clone();
            (level.first.winner, level.first.lost[PLAYER as usize]) = (Some(PLAYER), 3);
            let mut game = Match::start(&level);
            game.set_turns(14);
            shared.save.playing = Some(game);
            Ending { says: Vec::new(), ..Ending::of(&mut shared).expect("it is won") }
        })
    }),
    ("win", || Shown::scene(|| detunata(false, 1, Some("tower"), Vec::new()))),
    ("win-all", || {
        Shown::scene(|| {
            detunata(
                false,
                2,
                Some("high"),
                vec![story::line("galaxy.obsidian"), story::line("galaxy.galena")],
            )
        })
    }),
    ("win-favour", || {
        Shown::scene(|| {
            let mut ending = detunata(false, 1, Some("tower"), Vec::new());
            ending.pays(&[&favours::all()[1]]);
            ending
        })
    }),
    ("win-two-skills", || {
        Shown::scene(|| {
            let level = find(planets(), 78).expect("a planet of the map");
            let score = Score::new(level.par, 6, 1, 0);
            let win =
                Win { score, coins: level.coins, gives: level.gives.as_deref(), with: vec![Skill::Salvage] };
            let brought = Brought { coins: [40, 46], coin: true, ..Brought::default() };
            Ending::won(level, level.first.clone(), win, false, brought)
        })
    }),
    ("win-again", || Shown::scene(|| detunata(false, 0, None, Vec::new()))),
    ("win-hard", || Shown::scene(|| detunata(true, 1, None, Vec::new()))),
    ("win-free", || {
        Shown::scene(|| quick(&rules::Free::of(4_110_007).expect("a free planet").level(), None))
    }),
    ("win-last", || Shown::scene(|| quick(planets().last().expect("the map has planets"), Some("end")))),
    // All lights go on, and the last picture.
    ("win-lights", || Shown::scene(|| everybody(false))),
    ("win-everybody", || Shown::scene(|| everybody(true))),
    ("win-talk", || {
        Shown::scene(|| {
            let ring = (Figure::Ring, Mood::Glad, story::line("planet.31.win.1.ring"));
            said(detunata(false, 1, Some("tower"), Vec::new()), "win", &[ring])
        })
    }),
    ("feats-told", || {
        Shown::scene(|| {
            let says = vec![ring_on(Service::GameCenter)];
            Ending { says, ..detunata(false, 1, Some("tower"), Vec::new()) }
        })
    }),
    ("win-bought", || {
        fn view() -> &'static Level {
            find(planets(), 45).expect("a planet of the map")
        }
        let make = || {
            let says = story::pages(view(), "win", Race::Keep, Vec::new());
            Ending { says, said: 4, ..quick(view(), None) }
        };
        Box::new(Shown { make, scenery: scenery(view()).with(Race::Keep.into()), end: None })
    }),
    ("loss-stuck", || {
        Shown::scene(|| {
            let mut level = find(planets(), 31).expect("a planet of the map").clone();
            level.first = State { winner: Some(Side::Blue), shut: true, ..lost::stuck() };
            Ending { says: Vec::new(), ..Ending::lost(&level, &Match::start(&level), Side::Blue) }
        })
    }),
    ("people-won", || {
        let make = || {
            let (level, game) = people::won();
            Ending { ms: f64::MAX, ..Ending::shared(&level, &game, Side::Green) }
        };
        Box::new(Shown { make, scenery: people::won().1.scenery(), end: None })
    }),
    ("loss", || Shown::scene(|| Ending { says: Vec::new(), ..lost(40) })),
    ("loss-base", || Shown::scene(|| Ending { says: Vec::new(), ..lost(33) })),
    ("loss-two", || {
        Shown::scene(|| {
            let machine = (Figure::Machine, Mood::Calm, story::line("galaxy.galena.loss.1.machine"));
            said(lost(40), "loss", &[machine, (Figure::Ring, Mood::Low, story::line("planet.40.win.2.ring"))])
        })
    }),
];

#[cfg(test)]
mod tests {
    use rules::{Free, campaign, read_levels};

    use super::*;
    use crate::Screen;
    use crate::match_::Seat;

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };
    const WINDOW: Screen = Screen { width: 1100, height: 800, density: 1.0, covered: [0.0; 4] };

    fn planet(id: u32) -> &'static Level {
        find(planets(), id).unwrap()
    }

    /// The match on this level ends as it began, and this side has won.
    fn ended(shared: &mut Shared, level: &Level, hard: bool, winner: Side) -> Ending {
        shared.screen = PHONE;
        assert!(begin(shared, level.id, hard, false));
        let first = State { winner: Some(winner), ..level.first.clone() };
        let level = Level { first, hard: None, ..level.clone() };
        let terms = shared.save.playing.as_ref().unwrap().terms().clone();
        shared.save.playing = Some(Match::with(&level, terms));
        Ending::of(shared).unwrap()
    }

    fn press(ending: &mut Ending, shared: &mut Shared, item: Item) -> Ended {
        ending.said = ending.says.len();
        ending.ms = f64::MAX;
        let items = ending.items(&Zones::new(&PHONE));
        let [x, y, width, _] = items.iter().find(|(known, _)| *known == item).unwrap().1;
        // Three screen pixels for each of the picture, whose first row lies above the screen.
        let (x, y) = (((x + width / 2) * 3) as f32, ((y + 12) * 3) as f32);
        assert_eq!(ending.input(shared, Input::Press { id: 1, x, y }), Ended::Held);
        ending.input(shared, Input::Release { id: 1, x, y })
    }

    /// The names of the things on it, and the number beside them.
    fn things(ending: &Ending) -> Vec<String> {
        let name = |line: &Line| match line {
            Line::Thing { name, number, .. } if !name.is_empty() => Some(format!("{name} {number}")),
            _ => None,
        };
        ending.lines.iter().filter_map(name).collect()
    }

    #[test]
    fn a_coin_and_a_gift_come_once_and_a_hard_win_brings_the_second_coin() {
        let mut shared = Shared::new(None);
        let mut end = |hard| {
            let ending = ended(&mut shared, planet(31), hard, PLAYER);
            assert!(shared.output.save.as_ref().unwrap().starts_with(&shared.save.to_string()));
            assert!(ending.lines.contains(&Line::Score(100)));
            (things(&ending), ending.items)
        };
        // The next planet is open from the first win on, and none was won that could be visited again.
        let items = |more| vec![Item::Map, more, Item::Next { level: 32, hard: false }];
        let more = Item::Hard { coin: true };
        let all = planets().iter().map(|planet| planet.coins + 1).sum::<u32>() + favours::coins();
        let coin = |count: u32| format!("Coin {count} of {all}");
        assert_eq!(end(false), (vec![coin(1), "Rank 2 ".into()], items(more)));
        assert_eq!(end(false), (vec![], items(more)));
        assert_eq!(end(true), (vec![coin(2)], items(Item::Again)));
        assert_eq!(end(false), (vec![], items(Item::Again)));
    }

    #[test]
    fn a_galaxy_that_opens_is_named_once() {
        let mut shared = Shared::new(None);
        let gate = galaxies().iter().find(|galaxy| galaxy.needs == 1).expect("one opens after the first");
        let first = galaxies().iter().find(|galaxy| galaxy.id == gate.after[0]).unwrap();
        for id in &first.planets {
            let ending = ended(&mut shared, planet(*id), false, PLAYER);
            let opens = things(&ending).iter().any(|thing| thing.contains("open"));
            assert_eq!(opens, *id == first.last(), "{id}");
        }
        assert!(!things(&ended(&mut shared, planet(first.last()), false, PLAYER)).concat().contains("open"));
    }

    #[test]
    fn the_first_tap_shows_all_and_the_second_goes_on() {
        let mut shared = Shared::new(None);
        let mut ending = ended(&mut shared, planet(31), false, PLAYER);
        ending.says.clear();
        // Beside a key the same finger turns the planet.
        let sky = Input::Press { id: 1, x: 0.0, y: 0.0 };
        assert_eq!(ending.input(&mut shared, sky), Ended::Past);
        let paper = ending.paper(&Zones::new(&PHONE));
        assert_eq!(paper.comes(ending.ms), (ending.lines.len(), paper.high));
        ending.ms = 0.0;
        assert_eq!(ending.input(&mut shared, Input::Key(Key::Accept)), Ended::Held);
        let next = Go::Next { level: 32, hard: false };
        assert_eq!(ending.input(&mut shared, Input::Key(Key::Accept)), Ended::Go(next));
        assert_eq!(press(&mut ending, &mut shared, Item::Map), Ended::Go(Go::Map));
        assert_eq!(press(&mut ending, &mut shared, Item::Hard { coin: true }), Ended::Begun);
        assert!(shared.save.playing.as_ref().unwrap().is_hard());

        let mut ending = ended(&mut shared, &campaign()[0], false, PLAYER);
        assert_eq!(press(&mut ending, &mut shared, Item::Map), Ended::Go(Go::Map), "a level of 1.1 too");
    }

    #[test]
    fn the_star_alone_leads_from_the_first_planet_to_the_end_of_its_solar_system() {
        let (mut shared, mut level, mut been) = (Shared::new(None), planets()[0].id, Vec::new());
        while galaxies()[0].planets.contains(&level) {
            been.push(level);
            let mut ending = ended(&mut shared, planet(level), false, PLAYER);
            (ending.said, ending.ms) = (ending.says.len(), f64::MAX);
            let Ended::Go(go) = ending.input(&mut shared, Input::Key(Key::Accept)) else {
                panic!("the star of {level} leads on")
            };
            shared.last = Some(level);
            let (mut map, mut picture) = (crate::place::open(go, &shared), PHONE.picture());
            let begins = (0..300).find_map(|_| map.frame(&mut shared, 0.02, &mut picture).go);
            let Some(Go::Play { level: next, hard: false }) = begins else {
                panic!("{begins:?} after {level}")
            };
            level = next;
        }
        assert_eq!((been, level), (galaxies()[0].planets.clone(), galaxies()[1].planets[0]));
    }

    #[test]
    fn the_star_finishes_a_galaxy_and_leads_from_a_second_visit_to_the_next_one() {
        let next = |won: usize, hard: usize, from: usize, is_hard: bool| {
            let save = crate::map::shown(won, hard).save;
            let Item::Next { level, hard } = follows(&save, planets()[from].id, is_hard)? else {
                return None;
            };
            Some((planets().iter().position(|planet| planet.id == level).unwrap(), hard))
        };
        let begins = |galaxy: usize| within(galaxy).next().unwrap();
        assert_eq!(next(begins(1), 0, 0, false), Some((begins(1), false)));
        // Three open at once, and the last one when two of them are won: it waits until the third is won too.
        for galaxy in 2..=6 {
            let planet = begins(galaxy);
            assert_eq!(next(planet, 0, planet - 1, false), Some((planet, false)));
        }
        // Whoever has left one out by hand comes to it before the next cloud.
        let mut save = crate::map::shown(begins(6), 0).save;
        within(4).for_each(|planet| _ = save.best.remove(&planets()[planet].id));
        within(4).for_each(|planet| _ = save.won.remove(&planets()[planet].id));
        let level = planets()[begins(4)].id;
        let from = planets()[begins(6) - 1].id;
        assert_eq!(follows(&save, from, false), Some(Item::Next { level, hard: false }));
        assert_eq!(next(begins(1), 1, 0, true), Some((1, true)));
        assert_eq!(next(begins(1), begins(1), 2, true), Some((begins(1), false)));
        let all = planets().len();
        assert_eq!(next(all, 1, 0, true), Some((1, true)));
        assert_eq!([next(all, 0, 0, false), next(all, all, 0, true)], [None, None]);
    }

    #[test]
    fn it_is_printed_line_by_line_and_never_shrinks() {
        let ending = detunata(false, 1, Some("tower"), Vec::new());
        let paper = ending.paper(&Zones::new(&PHONE));
        let mut last = (0, 0);
        for ms in (0..paper.ends() as u32 + 20).step_by(16) {
            let now = paper.comes(ms.into());
            assert!(now.0 >= last.0 && now.0 <= last.0 + 1 && now.1 >= last.1, "{ms}: {last:?} {now:?}");
            last = now;
        }
        assert_eq!(last, (ending.lines.len(), paper.high));
    }

    #[test]
    fn a_story_ends_at_the_first_win_and_the_rival_speaks_first_at_a_loss() {
        let level = Level { gives: None, ..planet(38).clone() };
        let mut shared = Shared::new(None);
        shared.levels.push(level.clone());
        let mut words = |winner| {
            let says = ended(&mut shared, &level, false, winner).says;
            says.into_iter().map(|say| (say.moment, say.who)).collect::<Vec<_>>()
        };
        let say = |moment: &str, who| (moment.to_owned(), who);
        assert_eq!(words(Side::Blue), [say("loss", Figure::Machine)]);
        assert_eq!(
            words(PLAYER),
            [say("win", Figure::Machine), say("win", Figure::Ring), say("win", Figure::Hood)]
        );
        assert!(words(PLAYER).is_empty());
        shared.save.settings.retold = true;
        assert_eq!(ended(&mut shared, &level, false, PLAYER).says.len(), 3);
        shared.save.settings.retold = false;
        shared.save.unhear();
        let mut lines = || ended(&mut shared, &level, false, PLAYER).says.len();
        assert_eq!([lines(), lines()], [3, 0]);
    }

    #[test]
    fn a_loss_begins_again_as_it_was_or_with_more_ore() {
        let ore = |shared: &Shared| {
            let state = shared.save.playing.as_ref().unwrap().state().clone();
            let own = state.stores.iter().filter(|(at, _)| state.tiles[**at].side == Some(PLAYER));
            own.map(|(_, store)| store.ore).sum::<i32>()
        };
        let mut found = Vec::new();
        for item in [Item::Again, Item::Easier] {
            let mut shared = Shared::new(None);
            let mut ending = ended(&mut shared, planet(31), true, Side::Blue);
            assert!(shared.save.coins() == 0 && !shared.save.has_won(planet(31)));
            assert_eq!(press(&mut ending, &mut shared, item), Ended::Begun);
            let game = shared.save.playing.as_ref().unwrap();
            assert!(game.is_hard() && game.winner().is_none());
            found.push(ore(&shared));
        }
        assert_eq!(found[1], found[0] + 5);
    }

    #[test]
    fn a_loss_by_land_and_one_by_the_last_base_say_why() {
        // Red stands beside blue, or alone on an island.
        let lost = |own: u32| {
            let level = format!(
                "level 1\nplanet 3\nspread 0\ngoal land 60 turns 3\nrival blue short hostility 40\n\
                 land 0-19 {own}\nred {own}\nblue 13 15-18\nbase {own} 18\nblue rank2 13"
            );
            let game = idle(&read_levels(&level).unwrap()[0]);
            (lesson(&game, game.winner().unwrap()), game)
        };
        let ((why, better), game) = lost(14);
        assert_eq!(why, "Turn 1: rank 2 took your last base.|No free tile was left for a new one.");
        assert_eq!((game.tally().turns, game.tally().bases), (1, 1));
        assert!(better.starts_with("They came past rank 1."));

        let ((why, better), game) = lost(88);
        let state = game.state();
        let blue = state.tiles.iter().filter(|tile| tile.side == Some(Side::Blue)).count();
        assert_eq!(why, "Blue held 13 of 21 tiles for 3 turns.");
        assert!(blue >= 13 && state.streak[Side::Blue as usize] == 3, "{blue}");
        assert!(better.starts_with("They had more units."));
        assert!(game.tally().bought[Side::Blue as usize] > 0);
    }

    #[test]
    fn who_has_no_base_has_lost_though_two_rivals_go_on() {
        let state = "planet 3\nsides red yellow blue\nland 6 8 15 34 35 37 38 40-42 68\nred 68\nspires 68\n\
                     yellow 6 8\nblue 15 34 35\nbase 34 6\nturn 9 yellow";
        let mut shared = Shared::new(None);
        let level = Level { first: state.parse().unwrap(), ..campaign().swap_remove(15) };
        shared.save.playing = Some(Match::start(&level));
        let name = Line::Name(format!("{}|is blue", story::name(&level)));
        assert_eq!(Ending::of(&mut shared).unwrap().lines[0], name);
    }

    #[test]
    fn a_free_planet_leads_to_another_one() {
        let mut shared = Shared::new(None);
        let free = Free::of(4_119_999).unwrap();
        shared.set_free(Some(free));
        let mut ending = ended(&mut shared, &free.level(), false, PLAYER);
        // Its rows only count.
        assert!(ending.says.is_empty() && ending.lines.len() == 4);
        assert_eq!(press(&mut ending, &mut shared, Item::Other), Ended::Begun);
        assert_eq!(shared.save.playing.unwrap().level(), 4_110_000);
    }

    #[test]
    fn the_last_galaxy_leads_to_the_title() {
        // Its gift was found before, so all that is new is the end.
        let mut shared = Shared::new(None);
        shared.save.kept.insert(rules::Skill::High);
        shared.save.best =
            planets().iter().map(|planet| (planet.id, 90)).filter(|(id, _)| *id != 41).collect();
        let mut level = planet(41).clone();
        level.says.retain(|say| say.moment == "win");
        level.says.truncate(2);
        let said: Vec<_> = story::pages(&level, "win", Race::Basalt, Vec::new())
            .iter()
            .map(|page| format!("{}: {}", figure::name(page.who), page.words))
            .collect();
        shared.levels.push(level.clone());
        let mut ending = ended(&mut shared, &level, false, PLAYER);
        let zones = Zones::new(&PHONE);
        let names: Vec<_> = ending.controls(&zones).into_iter().map(|control| control.name).collect();
        assert_eq!(names, ["Go on", "Skip"]);
        ending.input(&mut shared, Input::Key(Key::Accept));
        assert_eq!(ending.said(&zones).last(), said.first());
        ending.input(&mut shared, Input::Key(Key::Accept));
        assert!(ending.said(&zones).last().unwrap().starts_with(&said[1]));
        // The letters that have not come yet, then he goes, then the paper is all there.
        for _ in 0..3 {
            assert_eq!(ending.input(&mut shared, Input::Key(Key::Accept)), Ended::Held);
            ending.step(1.0, &mut shared, &mut Stage::new(&level.first));
        }
        assert_eq!(ending.input(&mut shared, Input::Key(Key::Accept)), Ended::Go(Go::Map));
    }

    #[test]
    fn the_last_picture_stands_there_alone_until_a_tap() {
        let mut shared = Shared::new(None);
        shared.screen = PHONE;
        let (mut ending, zones) = (everybody(false), Zones::new(&PHONE));
        let mut stage = Stage::new(&ending.state);
        ending.step(30., &mut shared, &mut stage);
        assert!(ending.rests().is_none(), "the line that turns the lights on is not over");
        ending.said = ending.says.len();
        let alone =
            |ending: &Ending| ending.controls(&zones).iter().map(|one| one.name.clone()).collect::<Vec<_>>();
        assert_eq!(alone(&ending), ["Next"]);
        let hand = |ending: &mut Ending, shared: &mut Shared, to: f32| {
            ending.input(shared, Input::Press { id: 1, x: 300., y: 800. });
            ending.input(shared, Input::Move { id: 1, x: to, y: 800. });
            ending.input(shared, Input::Release { id: 1, x: to, y: 800. });
        };
        hand(&mut ending, &mut shared, 600.);
        assert!(ending.rests().is_some(), "a drag turns the planet");
        hand(&mut ending, &mut shared, 300.);
        ending.step(30., &mut shared, &mut stage);
        assert_eq!(alone(&ending).last().unwrap(), "Map");
    }

    #[test]
    fn what_a_planet_gives_leads_to_its_page() {
        let mut shared = Shared::new(None);
        let mut ending = ended(&mut shared, planet(31), false, PLAYER);
        let page = Skill::Rank2;
        assert_eq!(press(&mut ending, &mut shared, Item::Guide(page)), Ended::Go(Go::Guide(Some(page))));
        // It is still printed for who comes back.
        assert!(ending.ms > ending.paper(&Zones::new(&PHONE)).ends());
        // What belongs to free play has no page.
        let mut ending = detunata(false, 1, Some("size6"), Vec::new());
        ending.ms = f64::MAX;
        assert_eq!(ending.items(&Zones::new(&PHONE)).len(), 3);
    }

    /// Every line stands on the paper, in its width, and the paper on the screen.
    fn is_whole(ending: &Ending, zones: &Zones) {
        let paper = ending.paper(zones);
        let (name, room) = (ending.lines[0].said(), paper.width - 2 * EDGE);
        let ([y, _], last) = (paper.lines[0], paper.lines.last().unwrap());
        assert!(y == 0 && EDGE + last[0] + last[1] + EDGE <= paper.high, "{name}");
        assert!(paper.high <= paper.low, "{name}: {} of {}", paper.high, paper.low);
        assert!(paper.x >= 0 && paper.x + paper.width <= zones.width, "{name}");
        let wide = |words: &str| text::width(words, false);
        // The word of the star keeps away from those beside it, and lying from the paper.
        let ([x, _, star, _], word) =
            (ending.keys(zones).pop().unwrap(), ending.items.last().unwrap().look().1);
        let most = if zones.upright { star } else { zones.width - 12 - paper.x - paper.width };
        assert!(x >= 0 && wide(&word) <= most, "{word}: {} of {most}", wide(&word));
        for line in &ending.lines {
            let (line, room) =
                if let Line::Side(_, line) = line { (&**line, room - SIGN) } else { (line, room) };
            let widest = match line {
                Line::Side(..) => unreachable!("a side has one thing"),
                Line::Name(name) => whose(name, room).iter().map(|row| text::width(row, true)).max().unwrap(),
                Line::Count(what, less) => wide(what) + 6 + wide(less),
                Line::Rule | Line::Score(_) => 0,
                Line::Thing { sign, name, number, words, page } => {
                    let beside = wide(number) + if page.is_some() { 24 } else { 0 };
                    let row = side(sign) + wide(name) + beside;
                    let rows = text::split(words, room - side(sign), false);
                    rows.into_iter().map(|words| side(sign) + wide(words)).fold(row, i32::max)
                }
            };
            assert!(widest <= room, "{name}: {widest} of {room}, {line:?}");
        }
    }

    fn receipts_whole() {
        let titles: Vec<_> = galaxies().iter().map(story::galaxy).collect();
        let long = titles.iter().max_by_key(|title| text::width(title, false)).unwrap();
        let screen = |width, height| Screen { width, height, density: 1.0, covered: [0.0; 4] };
        for level in planets() {
            let score = Score::new(level.par, 14, 3, 1);
            let gives = level.gives.as_deref();
            let brought = || Brought {
                own: Race::Basalt,
                coins: [40, 46],
                opens: vec![long, long],
                tells: true,
                coin: true,
                next: Some(Item::Next { level: level.id, hard: false }),
            };
            let win = Win { score, coins: 2, gives, with: Vec::new() };
            let won = Ending::won(level, level.first.clone(), win, false, brought());
            let mut lost = Ending::lost(level, &Match::start(level), Side::Yellow);
            let why = "Turn 40: rank 3 took your last base.|No free tile was left for a new one.";
            let better = "They came past rank 1. Keep a rank 2 beside the base, or strike first.";
            lost.lines.splice(1.., [Line::thing("", "", why), Line::thing("again", "", better)]);
            for ending in [&won, &lost] {
                for screen in [PHONE, WINDOW, screen(585, 745), screen(390, 560), screen(1440, 900)] {
                    is_whole(ending, &Zones::new(&screen));
                }
                let paper = ending.paper(&Zones::new(&PHONE));
                let [_, y, radius] = paper.planet;
                let air = paper.low - paper.high - y - radius;
                assert!(air >= ROOM, "{}: {air}", level.id);
            }
        }
        let level = Free { size: 5, rivals: 3, sharp: 1, planet: 471 }.level();
        let terms = Terms { seats: Some([Seat::Person; 3]), ..Terms::default() };
        let several = Ending::shared(&level, &Match::with(&level, terms), Side::Yellow);
        for screen in [PHONE, WINDOW, screen(585, 745), screen(390, 560)] {
            is_whole(&several, &Zones::new(&screen));
        }
        for (is_won, later) in [(true, 0.), (false, 0.), (true, 7. * 86_400.)] {
            for screen in [PHONE, WINDOW, screen(585, 745), screen(390, 560)] {
                is_whole(&tried(is_won, later), &Zones::new(&screen));
            }
        }
    }

    #[test]
    fn who_holds_out_for_eight_turns_reads_eight() {
        let state = State { goal: Goal::Hold(8), ..campaign()[0].first.clone() };
        assert_eq!([4, 8, 9, 12].map(|turns| held(&state, turns)), [4, 8, 8, 11]);
        assert_eq!(held(&campaign()[0].first, 9), 9);
    }

    #[test]
    fn every_receipt_is_whole_and_leaves_the_planet_its_air() {
        crate::words::in_widest(receipts_whole);
    }

    #[test]
    #[ignore = "the end of a milestone"]
    fn every_receipt_is_whole_and_leaves_the_planet_its_air_in_every_language() {
        crate::words::in_each(receipts_whole);
    }
}
